//! Personal folders whose place can change. On Windows, OneDrive backup and the
//! folder properties move Desktop, Documents and others away from the home folder.

use std::path::{Path, PathBuf};

/// Current places of the personal folders. Empty on systems that do not move them.
#[cfg(windows)]
pub fn personal() -> Vec<PathBuf> {
    use windows_sys::Win32::UI::Shell::*;
    [FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Pictures, FOLDERID_Music, FOLDERID_Videos]
        .iter()
        .filter_map(known)
        .collect()
}
#[cfg(not(windows))]
pub fn personal() -> Vec<PathBuf> {
    vec![]
}

/// Root folders of OneDrive accounts. Work accounts have names like "OneDrive - Company".
pub fn onedrive() -> Vec<PathBuf> {
    if !cfg!(windows) {
        return vec![];
    }
    let vars = ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"];
    vars.iter().filter_map(std::env::var_os).map(PathBuf::from).filter(|d| d.is_absolute()).collect()
}

/// Where screenshots are saved, and whether the folder is only for them.
pub fn screenshots(home: &Path) -> Vec<(PathBuf, bool)> {
    #[cfg(windows)]
    if crate::guard::home().is_some_and(|h| h == home) {
        use windows_sys::Win32::UI::Shell::*;
        return [(FOLDERID_Desktop, false), (FOLDERID_Pictures, false), (FOLDERID_Screenshots, true)].iter().filter_map(|(id, only)| Some((known(id)?, *only))).collect();
    }
    #[cfg(target_os = "macos")]
    let chosen = {
        let set = plist::Value::from_file(home.join("Library/Preferences/com.apple.screencapture.plist")).ok();
        let set = set.and_then(|v| v.as_dictionary()?.get("location")?.as_string().map(String::from));
        set.map(|s| s.strip_prefix("~/").map_or_else(|| PathBuf::from(&s), |r| home.join(r)))
    };
    #[cfg(not(target_os = "macos"))]
    let chosen: Option<PathBuf> = None;
    [Some(home.join("Desktop")), Some(home.join("Pictures")), chosen].into_iter().flatten().map(|d| (d, false)).collect()
}

/// Folders whose contents start at login: of the user, and of all users.
#[cfg(windows)]
pub(crate) fn startup() -> [Option<PathBuf>; 2] {
    use windows_sys::Win32::UI::Shell::{FOLDERID_CommonStartup, FOLDERID_Startup};
    [known(&FOLDERID_Startup), known(&FOLDERID_CommonStartup)]
}

/// The download folder that belongs to `home`.
pub fn downloads(home: &Path) -> PathBuf {
    #[cfg(windows)]
    if crate::guard::home().is_some_and(|h| h == home) {
        if let Some(d) = known(&windows_sys::Win32::UI::Shell::FOLDERID_Downloads) {
            return d;
        }
    }
    home.join("Downloads")
}

#[cfg(windows)]
fn known(id: &windows_sys::core::GUID) -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::{System::Com::CoTaskMemFree, UI::Shell::*};
    let mut text = std::ptr::null_mut();
    // SAFETY: a valid id and out-pointer. On success the text is NUL-terminated. It is
    // read before it is freed, and freeing null is allowed.
    let path = unsafe {
        // DONT_VERIFY: a folder on a network drive must not cause a connection.
        let ok = SHGetKnownFolderPath(id, KF_FLAG_DONT_VERIFY as u32, std::ptr::null_mut(), &mut text) >= 0 && !text.is_null();
        let path = ok.then(|| {
            let len = (0..).take_while(|&i| *text.add(i) != 0).count();
            PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(text, len)))
        });
        CoTaskMemFree(text.cast());
        path
    };
    path.filter(|p| p.is_absolute())
}
