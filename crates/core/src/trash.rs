//! Moves items to the system trash using the OS API. There is no permanent delete
//! fallback: if the trash refuses, the operation fails.

use std::io;
use std::path::{Path, PathBuf};

/// Returns the new location in the trash, if the system reports it.
#[cfg(target_os = "macos")]
pub fn move_to_trash(path: &Path) -> io::Result<Option<PathBuf>> {
    use objc2::rc::autoreleasepool;
    use objc2_foundation::{NSFileManager, NSString, NSURL};
    let s = path.to_str().ok_or(io::ErrorKind::InvalidInput)?;
    autoreleasepool(|_| {
        let mut to = None;
        let url = NSURL::fileURLWithPath(&NSString::from_str(s));
        NSFileManager::defaultManager()
            .trashItemAtURL_resultingItemURL_error(&url, Some(&mut to))
            .map_err(|e| {
                // NSCocoaErrorDomain codes.
                let kind = match e.code() {
                    4 | 260 => io::ErrorKind::NotFound,
                    257 | 513 => io::ErrorKind::PermissionDenied,
                    640 => io::ErrorKind::StorageFull,
                    642 => io::ErrorKind::ReadOnlyFilesystem,
                    3328 => io::ErrorKind::Unsupported,
                    _ => io::ErrorKind::Other,
                };
                io::Error::new(kind, e.localizedDescription().to_string())
            })?;
        Ok(to.and_then(|u| u.path()).map(|p| PathBuf::from(p.to_string())))
    })
}

#[cfg(windows)]
pub fn move_to_trash(path: &Path) -> io::Result<Option<PathBuf>> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::*;
    // The API takes a double-NUL-terminated list and expands wildcards. NUL, `*`
    // and `?` cannot occur in a real file name, so they are refused.
    let mut from: Vec<u16> = path.as_os_str().encode_wide().collect();
    if !path.is_absolute() || from.iter().any(|&c| c == 0 || c == b'*' as u16 || c == b'?' as u16) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    from.extend([0, 0]);
    let stamp = crate::guard::Stamp::of(path).ok();
    let start = std::time::SystemTime::now();
    // SAFETY: zeroed is a valid initial state for this C struct.
    let mut op: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
    op.wFunc = FO_DELETE;
    op.pFrom = from.as_ptr();
    // WANTNUKEWARNING: if an item is too big for the Recycle Bin, Windows asks
    // before deleting it permanently, despite NOCONFIRMATION.
    op.fFlags = (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING | FOF_SILENT | FOF_NOERRORUI) as u16;
    // SAFETY: `op` and the buffer it points to live across the call.
    let rc = unsafe { SHFileOperationW(&mut op) };
    if rc != 0 {
        return Err(match rc {
            2 | 3 | 5 | 32 | 33 => io::Error::from_raw_os_error(rc),
            // DE_ACCESSDENIEDSRC, a legacy code predating the shared Win32 error codes.
            0x78 => io::ErrorKind::PermissionDenied.into(),
            _ => io::Error::other(format!("Recycle Bin refused (0x{rc:x})")),
        });
    }
    if op.fAnyOperationsAborted != 0 {
        return Err(io::ErrorKind::Interrupted.into());
    }
    // The API does not report the new location. Without a match the item cannot be
    // undone, but it was removed, so this is not an error.
    Ok(stamp.and_then(|s| crate::recycle::find(path, &s, start)))
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn move_to_trash(_: &Path) -> io::Result<Option<PathBuf>> {
    Err(io::ErrorKind::Unsupported.into())
}

/// Bytes in the trash, or `None` if it holds something but the OS denies access.
#[cfg(not(windows))]
pub fn trash_size() -> Option<u64> {
    let home = crate::guard::home()?;
    let dir = home.join(".Trash");
    #[allow(unused_mut)]
    let mut others: Vec<PathBuf> = vec![];
    #[cfg(target_os = "macos")]
    {
        // Finder shows the trash of iCloud Drive and of other disks as part of the same one.
        others.push(home.join("Library/Mobile Documents/com~apple~CloudDocs/.Trash"));
        // SAFETY: getuid has no preconditions and cannot fail.
        let user = unsafe { libc::getuid() }.to_string();
        others.extend(crate::disks::list().iter().filter(|d| d.mount != "/").map(|d| Path::new(&d.mount).join(".Trashes").join(&user)));
    }
    if is_empty(&dir) && others.iter().all(|d| is_empty(d)) {
        return Some(0);
    }
    // Reading this one needs Full Disk Access, so the others cannot cause a permission
    // prompt afterwards.
    std::fs::read_dir(&dir).ok()?;
    let size = |dir: PathBuf| crate::scan(&crate::ScanOptions::new(dir, crate::Appetite::Nibble), &Default::default()).ok().map(|t| t.node(0).size);
    let total = size(dir)?;
    Some(total + others.into_iter().filter_map(size).sum::<u64>())
}

/// Whether a trash folder is certainly empty. Works without permission to read it: APFS
/// and HFS+ count all entries of a folder as links, plus two for the folder itself.
#[cfg(not(windows))]
fn is_empty(dir: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match std::fs::symlink_metadata(dir) {
        Ok(m) => {
            // Written by Finder and not shown to the user.
            let hidden = u64::from(std::fs::symlink_metadata(dir.join(".DS_Store")).is_ok());
            cfg!(target_os = "macos") && m.nlink() == 2 + hidden
        }
        Err(e) => e.kind() == io::ErrorKind::NotFound,
    }
}

#[cfg(windows)]
pub fn trash_size() -> Option<u64> {
    use windows_sys::Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO};
    // SAFETY: cbSize is set as the API requires; null path means all drives.
    unsafe {
        let mut info: SHQUERYRBINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHQUERYRBINFO>() as u32;
        (SHQueryRecycleBinW(std::ptr::null(), &mut info) == 0).then_some(info.i64Size as u64)
    }
}

/// Empties the trash permanently. The UI must ask the user first.
#[cfg(target_os = "macos")]
pub fn flush() -> io::Result<()> {
    // Finder handles locked files and the trash of other volumes.
    let out = std::process::Command::new("/usr/bin/osascript")
        .args(["-e", "tell application \"Finder\" to if (count items of trash) > 0 then empty trash"])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(crate::trouble::from_finder(&String::from_utf8_lossy(&out.stderr)))
    }
}

#[cfg(windows)]
pub fn flush() -> io::Result<()> {
    use windows_sys::Win32::UI::Shell::*;
    if trash_size() == Some(0) {
        return Ok(());
    }
    // SAFETY: null window and null path (all drives) are documented values.
    let hr = unsafe {
        SHEmptyRecycleBinW(
            std::ptr::null_mut(),
            std::ptr::null(),
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
        )
    };
    if hr < 0 { Err(crate::trouble::named("flush_failed", format!("0x{hr:x}"))) } else { Ok(()) }
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn flush() -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::is_empty;
    use std::fs;

    #[test]
    fn an_empty_trash_is_recognized_without_reading_it() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let bin = d.path().join("bin");
        assert!(is_empty(&bin));
        fs::create_dir(&bin).unwrap();
        fs::write(bin.join(".DS_Store"), "x").unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o300)).unwrap();
        assert!(fs::read_dir(&bin).is_err() && is_empty(&bin));
        fs::write(bin.join("file"), "x").unwrap();
        assert!(!is_empty(&bin));
        fs::remove_file(bin.join("file")).unwrap();
        fs::create_dir(bin.join("folder")).unwrap();
        assert!(!is_empty(&bin));
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    }
}
