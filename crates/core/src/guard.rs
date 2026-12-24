//! Path safety checks. Every path is checked when a plan is made and again right
//! before it is moved to the trash.

use crate::tree::{Node, NodeId, Tree, F_SKIPPED, ROOT};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// Belongs to the operating system.
    System,
    /// A folder other things depend on, such as home, Documents or `~/Library`.
    Essential,
    /// Keys and credentials.
    Secrets,
    /// Inside an app or photo library. The package can only be removed as a whole.
    InsidePackage,
    /// No longer matches what the scan saw.
    Changed,
    Gone,
    /// The only remaining copy of a duplicate group.
    LastCopy,
    /// Mount point, link target on another disk, or the scan root.
    NotOurs,
    /// On the user's "hands off" list, or a folder containing an entry of it.
    Kept,
    /// A program inside is currently running.
    Running,
    /// Owned by the administrator. Only Finder can prompt for the password.
    Admin,
    /// Registered as not removable by its maker or an administrator.
    NoRemove,
}

pub fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

pub struct Guard {
    /// Protected, including all contents.
    sealed: Vec<(String, Refusal)>,
    /// Exceptions inside sealed areas.
    open: Vec<String>,
    /// The folder itself is protected; its contents are not.
    pinned: Vec<String>,
}

/// macOS and Windows both ignore case in file names by default.
pub(crate) fn key(p: &Path) -> String {
    let mut s = p.to_string_lossy().to_lowercase();
    if cfg!(windows) {
        s = s.replace('/', "\\");
    }
    while s.len() > 1 && s.ends_with(std::path::MAIN_SEPARATOR) {
        s.pop();
    }
    s
}
pub(crate) fn inside(path: &str, dir: &str) -> bool {
    path == dir
        || dir == "/"
        || path.strip_prefix(dir).is_some_and(|r| r.starts_with(std::path::MAIN_SEPARATOR))
}

const PACKAGES: &[&str] = &[
    ".app", ".framework", ".bundle", ".photoslibrary", ".musiclibrary", ".tvlibrary", ".fcpbundle",
    ".logicx", ".band", ".imovielibrary", ".sparsebundle", ".plugin", ".kext", ".xcarchive",
];

pub fn is_package(name: &str) -> bool {
    let n = name.to_lowercase();
    PACKAGES.iter().any(|p| n.len() > p.len() && n.ends_with(p))
}

impl Default for Guard {
    fn default() -> Self {
        Self::new()
    }
}

impl Guard {
    pub fn new() -> Self {
        Self::for_home(home())
    }

    pub fn for_home(home: Option<PathBuf>) -> Self {
        let mut g = Guard { sealed: vec![], open: vec![], pinned: vec![] };
        let mut seal = |p: PathBuf, r| g.sealed.push((key(&p), r));
        if cfg!(windows) {
            let sys = std::env::var_os("SystemDrive").map_or("C:".into(), |s| s.to_string_lossy().into_owned());
            for d in [
                "Windows", "Program Files", "Program Files (x86)", "ProgramData", "Recovery", "Boot", "EFI",
                "System Volume Information", "$Recycle.Bin", "$WinREAgent", "Config.Msi", "pagefile.sys",
                "hiberfil.sys", "swapfile.sys", "bootmgr",
            ] {
                seal(PathBuf::from(format!("{sys}\\{d}")), Refusal::System);
            }
            for v in ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData"] {
                if let Some(p) = std::env::var_os(v).filter(|p| !p.is_empty()) {
                    seal(p.into(), Refusal::System);
                }
            }
            g.pinned.push(key(Path::new(&format!("{sys}\\Users"))));
        } else {
            for d in [
                "/System", "/Library", "/usr", "/bin", "/sbin", "/private", "/etc", "/var", "/dev", "/cores",
                "/boot", "/lib", "/lib64", "/proc", "/sys", "/.vol", "/opt/homebrew/Cellar",
            ] {
                seal(d.into(), Refusal::System);
            }
            for d in ["/usr/local", "/private/tmp", "/private/var/folders", "/Library/Caches", "/Library/Logs", "/var/tmp"] {
                g.open.push(d.to_lowercase());
                g.pinned.push(d.to_lowercase());
            }
            g.pinned.extend(["/applications", "/applications/utilities", "/users", "/users/shared", "/volumes", "/opt", "/opt/homebrew", "/home"].map(String::from));
        }
        if let Some(h) = home {
            for d in [
                ".ssh", ".gnupg", ".aws", ".kube", ".azure", ".docker/config.json", ".password-store", ".netrc", ".git-credentials",
                ".config/gh", ".config/gcloud", ".config/op", ".config/rclone", "Library/Keychains",
                "AppData/Roaming/Microsoft/Credentials", "AppData/Roaming/Microsoft/Protect", "AppData/Local/Microsoft/Credentials",
                "AppData/Roaming/GitHub CLI", "AppData/Roaming/gcloud", "AppData/Roaming/rclone",
            ] {
                g.sealed.push((key(&h.join(d)), Refusal::Secrets));
            }
            g.sealed.push((key(&h.join("Library/Preferences")), Refusal::Essential));
            for d in [
                "", "Desktop", "Documents", "Downloads", "Movies", "Music", "Pictures", "Videos", "Public", "OneDrive",
                "Library", "Library/Application Support", "Library/Caches", "Library/Containers", "Library/Group Containers",
                "Library/Mobile Documents", "Library/CloudStorage", "Library/Logs", "Library/Mail", "Library/Messages",
                "Library/Developer", ".Trash", ".config", ".local", "AppData", "AppData/Local", "AppData/LocalLow",
                "AppData/Roaming", "AppData/Local/Temp", "AppData/Local/Microsoft", "AppData/Roaming/Microsoft",
            ] {
                g.pinned.push(key(&h.join(d)));
            }
        }
        g
    }

    /// Protects the paths on the user's "hands off" list.
    pub fn keep(mut self, paths: impl IntoIterator<Item = PathBuf>) -> Self {
        self.sealed.extend(paths.into_iter().map(|p| (key(&p), Refusal::Kept)));
        self
    }

    /// Checks by location only whether the path may be removed.
    pub fn check_location(&self, path: &Path) -> Result<(), Refusal> {
        let k = key(path);
        if path.parent().is_none() || !path.is_absolute() {
            return Err(Refusal::System);
        }
        if path.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
            return Err(Refusal::NotOurs);
        }
        // An ancestor of a protected path is also protected.
        if let Some((_, r)) = self.sealed.iter().find(|(s, _)| inside(s, &k)) {
            return Err(*r);
        }
        if self.pinned.iter().any(|p| inside(p, &k)) {
            return Err(Refusal::Essential);
        }
        let sealed = self.sealed.iter().filter(|(s, _)| inside(&k, s)).max_by_key(|(s, _)| s.len());
        if let Some((s, r)) = sealed {
            if !self.open.iter().any(|o| o.len() > s.len() && inside(&k, o)) {
                return Err(*r);
            }
        }
        if path.parent().is_some_and(|p| p.iter().any(|c| is_package(&c.to_string_lossy()))) {
            return Err(Refusal::InsidePackage);
        }
        Ok(())
    }

    /// Checks a scanned node against the current state on disk.
    pub fn check(&self, tree: &Tree, id: NodeId) -> Result<PathBuf, Refusal> {
        let node = tree.get(id).ok_or(Refusal::Gone)?;
        if id == ROOT || node.flags & F_SKIPPED != 0 {
            return Err(Refusal::NotOurs);
        }
        if tree.is_gone(id) {
            return Err(Refusal::Gone);
        }
        let path = tree.path(id);
        self.check_location(&path)?;
        same_on_disk(&path, node)?;
        if node.is_dir() && in_use(&path) {
            return Err(Refusal::Running);
        }
        Ok(path)
    }

    /// Same as `check`, for an item found without a scan.
    pub fn check_path(&self, path: &Path, seen: &Stamp) -> Result<(), Refusal> {
        self.check_location(path)?;
        match Stamp::of(path) {
            Ok(now) if now == *seen => {}
            Ok(_) => return Err(Refusal::Changed),
            Err(_) => return Err(Refusal::Gone),
        }
        real_parent(path)?;
        if seen.dir && in_use(path) {
            return Err(Refusal::Running);
        }
        Ok(())
    }
}

/// Identifies a file or folder, to detect whether it was moved or replaced. Survives a
/// move within a volume, such as into the trash. The default matches nothing real.
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamp {
    pub dir: bool,
    /// Device and inode, or creation time on Windows.
    id: (u64, u64),
    /// Modification time in milliseconds. Files only, because folder times change often.
    changed: Option<u64>,
}
impl Stamp {
    pub fn of(path: &Path) -> std::io::Result<Self> {
        let m = std::fs::symlink_metadata(path)?;
        #[cfg(unix)]
        let id = {
            use std::os::unix::fs::MetadataExt;
            (m.dev(), m.ino())
        };
        #[cfg(windows)]
        let id = {
            use std::os::windows::fs::MetadataExt;
            (m.creation_time(), 0)
        };
        let changed = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64);
        Ok(Stamp { dir: m.is_dir(), id, changed: changed.filter(|_| !m.is_dir()) })
    }
}

/// Returns true if a running process was started from inside `dir`.
#[cfg(target_os = "macos")]
pub fn in_use(dir: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let dir = key(dir);
    // SAFETY: a null buffer asks for the count; then the true size is passed.
    let pids = unsafe {
        let n = libc::proc_listallpids(std::ptr::null_mut(), 0).max(0) as usize + 64;
        let mut v = vec![0i32; n];
        let got = libc::proc_listallpids(v.as_mut_ptr().cast(), (n * 4) as i32).max(0) as usize;
        v.truncate(got);
        v
    };
    let mut buf = [0u8; 4096];
    pids.into_iter().any(|pid| {
        // SAFETY: the buffer is as long as stated.
        let n = unsafe { libc::proc_pidpath(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
        n > 0 && inside(&key(Path::new(std::ffi::OsStr::from_bytes(&buf[..n as usize]))), &dir)
    })
}
/// Other systems refuse to move a running program themselves.
#[cfg(not(target_os = "macos"))]
pub fn in_use(_: &Path) -> bool {
    false
}

/// Returns true if a process started from inside `dir` runs in this login session.
/// Services run in another session. The user cannot close them, but uninstallers can.
#[cfg(windows)]
pub(crate) fn open_in(dir: &Path) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::{ProcessStatus::K32EnumProcesses, RemoteDesktop::ProcessIdToSessionId, Threading::*};
    let dir = key(dir);
    let session = |pid: u32| {
        let mut s = u32::MAX;
        // SAFETY: valid out-pointer.
        (unsafe { ProcessIdToSessionId(pid, &mut s) } != 0).then_some(s)
    };
    let own = session(std::process::id());
    let mut pids = vec![0u32; 1024];
    let mut bytes = 0;
    loop {
        // SAFETY: the buffer is as long as stated.
        if unsafe { K32EnumProcesses(pids.as_mut_ptr(), (pids.len() * 4) as u32, &mut bytes) } == 0 {
            return false;
        }
        // A completely filled buffer may have cut the list.
        if (bytes as usize) < pids.len() * 4 {
            break;
        }
        pids.resize(pids.len() * 2, 0);
    }
    pids.truncate(bytes as usize / 4);
    let mut buf = vec![0u16; 32_768];
    pids.into_iter().filter(|&p| p != 0 && session(p) == own).any(|pid| {
        let mut len = buf.len() as u32;
        // SAFETY: the handle is checked and closed, and `len` is the size of the buffer.
        let ok = unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return false;
            }
            let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len);
            CloseHandle(h);
            ok
        };
        ok != 0 && inside(&key(Path::new(&String::from_utf16_lossy(&buf[..len as usize]))), &dir)
    })
}

fn same_on_disk(path: &Path, node: &Node) -> Result<(), Refusal> {
    let meta = std::fs::symlink_metadata(path).map_err(|_| Refusal::Gone)?;
    if meta.is_dir() != node.is_dir() {
        return Err(Refusal::Changed);
    }
    if !node.is_dir() {
        let now = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs().min(u32::MAX as u64) as u32);
        if now != node.mtime {
            return Err(Refusal::Changed);
        }
    }
    real_parent(path)
}

/// Rejects a path if a parent folder was replaced by a symlink since the scan.
/// Following the link would trash a file the user never saw.
pub(crate) fn real_parent(path: &Path) -> Result<(), Refusal> {
    let parent = path.parent().ok_or(Refusal::NotOurs)?;
    let real = std::fs::canonicalize(parent).map_err(|_| Refusal::Gone)?;
    let real = key(&real);
    let real = real.strip_prefix(r"\\?\").unwrap_or(&real);
    if real != key(parent) {
        return Err(Refusal::Changed);
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    fn g() -> Guard {
        Guard::for_home(Some("/Users/ada".into()))
    }
    #[test]
    fn refuses_the_scary_stuff() {
        for (p, r) in [
            ("/", Refusal::System),
            ("/System/Library/x", Refusal::System),
            ("/usr/bin/ls", Refusal::System),
            ("/USR/bin", Refusal::System),
            ("/private/etc/hosts", Refusal::System),
            ("/Library/Fonts/a.ttf", Refusal::System),
            ("/Users/ada/.ssh/id_ed25519", Refusal::Secrets),
            ("/Users/ada/.config/gh/hosts.yml", Refusal::Secrets),
            ("/Users/ada/.config/gcloud", Refusal::Secrets),
            ("/Users/ada/.azure/msal_token_cache.json", Refusal::Secrets),
            ("/Users/ada/.docker", Refusal::Secrets),
            ("/Users/ada/.netrc", Refusal::Secrets),
            ("/Users/ada/AppData/Roaming/GitHub CLI/hosts.yml", Refusal::Secrets),
            ("/Users/ada", Refusal::Secrets),
            ("/Users", Refusal::Secrets),
            ("/Users/ada/Documents", Refusal::Essential),
            ("/Users/ada/Library/Caches", Refusal::Essential),
            ("/Applications", Refusal::Essential),
            ("/Applications/X.app/Contents/big.bin", Refusal::InsidePackage),
            ("/Users/ada/Pictures/P.photoslibrary/originals/1.heic", Refusal::InsidePackage),
            ("/Users/ada/x/../.ssh", Refusal::NotOurs),
        ] {
            assert_eq!(g().check_location(Path::new(p)), Err(r), "{p}");
        }
    }
    #[test]
    fn kept_places_protect_what_is_around_them() {
        let g = g().keep(["/Users/ada/dev/Thesis".into()]);
        for p in ["/Users/ada/dev/thesis", "/Users/ada/dev/thesis/a/b", "/Users/ada/dev"] {
            assert_eq!(g.check_location(Path::new(p)), Err(Refusal::Kept), "{p}");
        }
        assert_eq!(g.check_location(Path::new("/Users/ada/dev/thesis2")), Ok(()));
    }
    #[test]
    fn allows_ordinary_junk() {
        for p in [
            "/Users/ada/Downloads/a.dmg",
            "/Users/ada/Library/Caches/com.x",
            "/Users/ada/dev/app/node_modules",
            "/Applications/X.app",
            "/usr/local/big",
            "/Library/Caches/thing",
            "/Users/ada/.sshfoo",
        ] {
            assert_eq!(g().check_location(Path::new(p)), Ok(()), "{p}");
        }
    }
}
