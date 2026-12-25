//! Which programs run, and whether a cache belongs to one of them. Removing the cache
//! of a running program can make it fail or lose what it has not written yet.

use crate::guard::{inside, key};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Names of the running programs, in lower case and without punctuation.
#[derive(Debug, Default)]
pub struct Running {
    names: BTreeSet<String>,
    makers: BTreeSet<String>,
    /// Program files of all processes, as made by `key`.
    files: Vec<String>,
}

fn plain(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Last parts of bundle ids that say nothing about the program.
const VAGUE: &[&str] = &["app", "desktop", "mac", "macos", "osx", "client", "browser", "helper", "electron", "main", "launcher", "agent"];
pub(crate) fn is_vague(word: &str) -> bool {
    VAGUE.contains(&word.to_lowercase().as_str())
}
/// Folders inside a profile that Chromium and Firefox use as caches.
pub(crate) const CACHES: &[&str] = &["cache", "code cache", "gpucache", "cache2"];
const PLACES: &[&str] = &["library/caches", "library/application support", "appdata/local", "appdata/roaming"];

/// Folder names that tell whose cache `path` is, or `None` if it is not a cache.
fn owner(path: &str) -> Option<Vec<String>> {
    let path = path.replace('\\', "/");
    let (place, rest) = PLACES.iter().find_map(|p| Some((*p, path.split_once(&format!("/{p}/"))?.1)))?;
    let parts: Vec<&str> = rest.split('/').collect();
    let profile = parts.iter().position(|p| CACHES.contains(p));
    match (place, profile) {
        ("library/caches", _) => Some(parts.iter().take(2).map(|p| p.to_string()).collect()),
        // Data folders count only from the cache inside them.
        (_, Some(at)) if at > 0 => Some(parts[..at].iter().take(3).map(|p| p.to_string()).collect()),
        _ => None,
    }
}

impl Running {
    pub fn now() -> Self {
        let mut out = Running::default();
        #[cfg(any(windows, target_os = "macos"))]
        let files = programs();
        #[cfg(any(windows, target_os = "macos"))]
        out.files.extend(files.iter().map(|p| key(p)));
        #[cfg(target_os = "macos")]
        {
            let apps: BTreeSet<PathBuf> = files.iter().filter_map(|p| bundle(p)).filter(|p| !p.starts_with("/System")).collect();
            for app in apps {
                let info = plist::Value::from_file(app.join("Contents/Info.plist")).ok();
                let text = |k: &str| info.as_ref().and_then(|v| v.as_dictionary()?.get(k)?.as_string()).unwrap_or_default();
                let file = app.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                out.add(text("CFBundleIdentifier"), &[&file, text("CFBundleName")]);
            }
        }
        #[cfg(windows)]
        for p in &files {
            if let Some(name) = p.file_stem().and_then(|n| n.to_str()) {
                out.add("", &[if name.eq_ignore_ascii_case("msedge") { "edge" } else { name }]);
            }
        }
        out
    }

    fn add(&mut self, id: &str, names: &[&str]) {
        self.names.extend(names.iter().chain([&id]).map(|n| plain(n)));
        let parts: Vec<String> = id.split('.').map(plain).collect();
        if let [_, maker, .., last] = parts.as_slice() {
            if !VAGUE.contains(&last.as_str()) {
                self.names.insert(last.clone());
            }
            if maker != "apple" && maker.len() > 3 {
                self.makers.insert(maker.clone());
            }
        }
        // Shorter names would match by accident.
        self.names.retain(|n| n.chars().count() > 2);
    }

    /// Returns true if a running program was started from inside `dir`.
    pub fn within(&self, dir: &Path) -> bool {
        let dir = key(dir);
        self.files.iter().any(|f| inside(f, &dir))
    }

    /// Returns true if `path` is a cache of a running program. Errs toward yes.
    pub fn uses(&self, path: &Path) -> bool {
        let Some(parts) = owner(&key(path)) else { return false };
        let own = |part: &String| {
            let p = plain(part);
            // "com.maker.thing.helper" belongs to "com.maker.thing".
            self.names.iter().any(|n| p == *n || part.contains('.') && p.starts_with(n.as_str()) || n.len() > 4 && p.starts_with(n.as_str()))
        };
        // "google/chrome" or "bravesoftware/brave-browser", and the folder of the maker as a whole.
        parts.iter().any(own) || parts.len() == 1 && self.makers.iter().any(|m| plain(&parts[0]).starts_with(m.as_str()))
    }
}

/// The outermost app that contains a program file. Helpers sit in apps of their own.
#[cfg(target_os = "macos")]
fn bundle(program: &Path) -> Option<PathBuf> {
    program.ancestors().filter(|a| a.extension().is_some_and(|e| e.eq_ignore_ascii_case("app"))).last().map(Path::to_path_buf)
}

/// Program files of all processes that may be asked about.
#[cfg(target_os = "macos")]
pub(crate) fn programs() -> Vec<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    // SAFETY: a null buffer asks for the count; then the true size is passed.
    let pids = unsafe {
        let n = libc::proc_listallpids(std::ptr::null_mut(), 0).max(0) as usize + 64;
        let mut v = vec![0i32; n];
        let got = libc::proc_listallpids(v.as_mut_ptr().cast(), (n * 4) as i32).max(0) as usize;
        v.truncate(got);
        v
    };
    let mut buf = [0u8; 4096];
    pids.into_iter()
        .filter_map(|pid| {
            // SAFETY: the buffer is as long as stated.
            let n = unsafe { libc::proc_pidpath(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
            (n > 0).then(|| PathBuf::from(std::ffi::OsStr::from_bytes(&buf[..n as usize])))
        })
        .collect()
}

/// Program files of the processes in this login session. Services run in another
/// session. The user cannot close them, but uninstallers can.
#[cfg(windows)]
pub(crate) fn programs() -> Vec<PathBuf> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::{ProcessStatus::K32EnumProcesses, RemoteDesktop::ProcessIdToSessionId, Threading::*};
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
            return vec![];
        }
        // A completely filled buffer may have cut the list.
        if (bytes as usize) < pids.len() * 4 {
            break;
        }
        pids.resize(pids.len() * 2, 0);
    }
    pids.truncate(bytes as usize / 4);
    let mut buf = vec![0u16; 32_768];
    pids.into_iter()
        .filter(|&p| p != 0 && session(p) == own)
        .filter_map(|pid| {
            let mut len = buf.len() as u32;
            // SAFETY: the handle is checked and closed, and `len` is the size of the buffer.
            let ok = unsafe {
                let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                if h.is_null() {
                    return None;
                }
                let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len);
                CloseHandle(h);
                ok
            };
            (ok != 0).then(|| String::from_utf16_lossy(&buf[..len as usize]).into())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches_of_running_programs() {
        let mut r = Running::default();
        r.add("com.google.Chrome", &["Google Chrome", "Chrome"]);
        r.add("com.brave.Browser", &["Brave Browser"]);
        r.add("com.tinyspeck.slackmacgap", &["Slack"]);
        r.add("com.microsoft.VSCode", &["Visual Studio Code", "Code"]);
        let at = |p: &str| r.uses(Path::new(&format!("/Users/ada/{p}")));
        for yes in [
            "Library/Caches/Google", "Library/Caches/Google/Chrome", "Library/Caches/com.google.Chrome", "Library/Caches/com.google.Chrome.helper",
            "Library/Caches/BraveSoftware", "Library/Application Support/Slack/Code Cache", "Library/Application Support/Code/Cache",
            "AppData/Local/Google/Chrome/User Data/Default/Cache", "AppData/Roaming/Slack/GPUCache",
        ] {
            assert!(at(yes), "{yes}");
        }
        for no in [
            "Library/Caches/com.spotify.client", "Library/Caches/Firefox", "Library/Caches/com.apple.Safari", "Library/Application Support/discord/Cache",
            "Library/Application Support/Slack", "Library/Application Support/Slack/storage", "Documents/Slack/Cache", "dev/app/node_modules",
        ] {
            assert!(!at(no), "{no}");
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn helpers_count_as_their_app() {
        let p = "/Applications/A.app/Contents/Frameworks/A Helper.app/Contents/MacOS/A Helper";
        assert_eq!(bundle(Path::new(p)), Some("/Applications/A.app".into()));
        let me = std::env::current_exe().unwrap().canonicalize().unwrap();
        assert!(programs().contains(&me));
        let r = Running::now();
        assert!(r.within(me.parent().unwrap()) && !r.within(&me.with_file_name("other")));
    }
}
