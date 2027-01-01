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
    /// Already in the trash.
    InTrash,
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
    /// A program looks for it at this place, so it cannot be moved elsewhere.
    Fixed,
    /// The file system of the other disk cannot hold a file of this size.
    TooBig,
    /// Only in the cloud, or something that cannot be copied faithfully.
    NoCopy,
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
    ".lrlibrary", ".lrdata", ".aplibrary", ".migratedphotolibrary",
];
/// Virtual machines: folders that only work as a whole, but can be kept anywhere.
const MACHINES: &[&str] = &[".pvm", ".vmwarevm", ".utm"];

/// Folders that hold what was moved to the trash, on any disk.
pub fn is_trash(name: &str) -> bool {
    [".Trash", ".Trashes", "$Recycle.Bin"].iter().any(|b| name.eq_ignore_ascii_case(b))
}

pub fn is_package(name: &str) -> bool {
    ends_with(name, PACKAGES) || is_machine(name)
}
pub fn is_machine(name: &str) -> bool {
    ends_with(name, MACHINES)
}
fn ends_with(name: &str, ends: &[&str]) -> bool {
    let n = name.to_lowercase();
    ends.iter().any(|p| n.len() > p.len() && n.ends_with(p))
}

/// Whether the path is inside the backup of a phone. One missing file makes it useless.
fn in_phone_backup(key: &str) -> bool {
    let parts: Vec<&str> = key.split(std::path::MAIN_SEPARATOR).collect();
    // The folder after these two is the backup itself.
    parts.windows(2).position(|w| w == ["mobilesync", "backup"]).is_some_and(|i| parts.len() > i + 3)
}

impl Default for Guard {
    fn default() -> Self {
        Self::new()
    }
}

impl Guard {
    pub fn new() -> Self {
        Self::for_home(home()).pin(crate::folders::personal()).pin(crate::folders::onedrive())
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
                ".npmrc", ".pypirc", ".cargo/credentials", ".cargo/credentials.toml", ".vault-token",
                ".terraform.d/credentials.tfrc.json", ".config/sops", "Library/Application Support/sops", "AppData/Roaming/sops",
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

    /// Protects these folders themselves, but not their contents.
    pub fn pin(mut self, folders: impl IntoIterator<Item = PathBuf>) -> Self {
        self.pinned.extend(folders.into_iter().map(|p| key(&p)));
        self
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
        if path.iter().any(|c| is_trash(&c.to_string_lossy())) {
            return Err(Refusal::InTrash);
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
        if in_phone_backup(&k) || path.parent().is_some_and(|p| p.iter().any(|c| is_package(&c.to_string_lossy()))) {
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
    /// Compares without the device number. Only for macOS, and only if both are known to be
    /// on the same volume.
    pub(crate) fn same_on_volume(&self, other: &Stamp) -> bool {
        (self.dir, self.id.1, self.changed) == (other.dir, other.id.1, other.changed)
    }
}

/// Returns true if a running process was started from inside `dir`.
#[cfg(target_os = "macos")]
pub fn in_use(dir: &Path) -> bool {
    open_in(dir)
}
/// Other systems refuse to move a running program themselves.
#[cfg(not(target_os = "macos"))]
pub fn in_use(_: &Path) -> bool {
    false
}
#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn open_in(dir: &Path) -> bool {
    let dir = key(dir);
    crate::running::programs().iter().any(|p| inside(&key(p), &dir))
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
    #[test]
    fn moved_personal_folders_stay() {
        let g = g().pin(["/Data/Me/Desktop".into()]);
        for p in ["/Data/Me/Desktop", "/data/me/desktop", "/Data/Me", "/Data"] {
            assert_eq!(g.check_location(Path::new(p)), Err(Refusal::Essential), "{p}");
        }
        for p in ["/Data/Me/Desktop/a.mov", "/Data/Me/Desktop2", "/Data/Other"] {
            assert_eq!(g.check_location(Path::new(p)), Ok(()), "{p}");
        }
    }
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
            ("/Users/ada/.npmrc", Refusal::Secrets),
            ("/Users/ada/.pypirc", Refusal::Secrets),
            ("/Users/ada/.cargo", Refusal::Secrets),
            ("/Users/ada/.cargo/credentials.toml", Refusal::Secrets),
            ("/Users/ada/.vault-token", Refusal::Secrets),
            ("/Users/ada/.terraform.d/credentials.tfrc.json", Refusal::Secrets),
            ("/Users/ada/.config/sops/age/keys.txt", Refusal::Secrets),
            ("/Users/ada/Library/Application Support/sops/age/keys.txt", Refusal::Secrets),
            ("/Users/ada/AppData/Roaming/GitHub CLI/hosts.yml", Refusal::Secrets),
            ("/Users/ada", Refusal::Secrets),
            ("/Users", Refusal::Secrets),
            ("/Users/ada/Documents", Refusal::Essential),
            ("/Users/ada/Library/Caches", Refusal::Essential),
            ("/Applications", Refusal::Essential),
            ("/Applications/X.app/Contents/big.bin", Refusal::InsidePackage),
            ("/Users/ada/Pictures/P.photoslibrary/originals/1.heic", Refusal::InsidePackage),
            ("/Users/ada/Parallels/Windows 11.pvm/harddisk.hdd", Refusal::InsidePackage),
            ("/Users/ada/VMs/Ubuntu.utm/Data/disk.qcow2", Refusal::InsidePackage),
            ("/Users/ada/Library/Application Support/MobileSync/Backup/0000-A/3d/3d0d", Refusal::InsidePackage),
            ("/Users/ada/x/../.ssh", Refusal::NotOurs),
            ("/Users/ada/.Trash", Refusal::InTrash),
            ("/Users/ada/.Trash/film.mov", Refusal::InTrash),
            ("/Volumes/USB/.Trashes/501/film.mov", Refusal::InTrash),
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
            "/Users/ada/.npm/_cacache",
            "/Users/ada/.cargo/registry",
            "/Users/ada/.cargo/git",
            "/Users/ada/Parallels/Windows 11.pvm",
            "/Users/ada/Library/Application Support/MobileSync/Backup/0000-A",
        ] {
            assert_eq!(g().check_location(Path::new(p)), Ok(()), "{p}");
        }
    }
}
