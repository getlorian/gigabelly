//! The entry in the context menu of Windows Explorer. The installer creates and removes it.

use std::path::PathBuf;

/// The folder to scan among the arguments of the app, without the program name.
/// Explorer passes a disk as `"D:\"`, where the backslash escapes the closing quote.
pub fn folder_argument(args: &[String]) -> Option<PathBuf> {
    let path = args.iter().find(|a| !a.starts_with("--"))?.trim_end_matches('"');
    let path = if path.len() == 2 && path.ends_with(':') { format!("{path}\\") } else { path.to_string() };
    Some(PathBuf::from(path)).filter(|p| p.is_absolute() && p.is_dir())
}

/// Sets the label. Does nothing if the installer has not created the entry.
#[cfg(windows)]
pub fn rename(label: &str) {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::*;
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let text = wide(label);
    for class in ["Directory", "Drive"] {
        let path = wide(&format!(r"Software\Classes\{class}\shell\GigaBelly"));
        let mut key = std::ptr::null_mut();
        // SAFETY: NUL-terminated strings, a valid out-pointer, the size in bytes, and the
        // key is closed once.
        unsafe {
            if RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_SET_VALUE, &mut key) == ERROR_SUCCESS {
                RegSetValueExW(key, std::ptr::null(), 0, REG_SZ, text.as_ptr().cast(), (text.len() * 2) as u32);
                RegCloseKey(key);
            }
        }
    }
}

/// Whether the taskbar is light. It has a setting of its own, apart from the one for apps.
#[cfg(windows)]
pub fn light_taskbar() -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let (mut light, mut bytes) = (0u32, 4u32);
    // SAFETY: both strings end with a zero, and `bytes` is the size of `light`.
    let e = unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), wide("SystemUsesLightTheme").as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&raw mut light).cast(), &mut bytes) };
    e == 0 && light != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().to_str().unwrap().to_string();
        let run = |a: &[&str]| folder_argument(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(run(&["--hidden", &dir]), Some(tmp.path().into()));
        assert_eq!(run(&[&format!("{dir}\"")]), Some(tmp.path().into()));
        assert_eq!((run(&[]), run(&["--hidden"]), run(&["relative"]), run(&[&format!("{dir}/none")])), (None, None, None, None));
    }
}
