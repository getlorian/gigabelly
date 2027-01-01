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
    if trash_count() == Some(0) {
        return Some(0);
    }
    // Reading the first one needs Full Disk Access, so the others cannot cause a
    // permission prompt afterwards.
    let all = folders()?;
    std::fs::read_dir(&all[0]).ok()?;
    let mut sizes = all.into_iter().map(|d| crate::scan(&crate::ScanOptions::new(d, crate::Appetite::Nibble), &Default::default()).ok().map(|t| t.node(0).size));
    let first = sizes.next()??;
    Some(first + sizes.flatten().sum::<u64>())
}

/// Number of items in the trash, or `None` if it cannot be told.
#[cfg(not(windows))]
pub fn trash_count() -> Option<u64> {
    folders()?.iter().map(|d| entries(d)).sum()
}

/// The trash folders of this user. The one in the home folder comes first.
#[cfg(not(windows))]
fn folders() -> Option<Vec<PathBuf>> {
    let home = crate::guard::home()?;
    #[allow(unused_mut)]
    let mut all = vec![home.join(".Trash")];
    #[cfg(target_os = "macos")]
    {
        // Finder shows the trash of iCloud Drive and of other disks as part of the same one.
        all.push(home.join("Library/Mobile Documents/com~apple~CloudDocs/.Trash"));
        // SAFETY: getuid has no preconditions and cannot fail.
        let user = unsafe { libc::getuid() }.to_string();
        all.extend(crate::disks::list().iter().filter(|d| d.mount != "/").map(|d| Path::new(&d.mount).join(".Trashes").join(&user)));
    }
    Some(all)
}

/// Finds an item that was moved to the trash after `since`, in seconds since 1970, when its
/// new location was not noted.
#[cfg(not(windows))]
pub fn find(from: &Path, stamp: &crate::guard::Stamp, _since: u64) -> Option<PathBuf> {
    let same = |p: &PathBuf| crate::guard::Stamp::of(p).is_ok_and(|s| s == *stamp);
    let name = from.file_name()?;
    // Usually it keeps its name, and then no permission to read the folder is needed.
    folders()?.into_iter().find_map(|d| {
        Some(d.join(name)).filter(same).or_else(|| std::fs::read_dir(&d).ok()?.flatten().map(|e| e.path()).find(same))
    })
}
#[cfg(windows)]
pub fn find(from: &Path, stamp: &crate::guard::Stamp, since: u64) -> Option<PathBuf> {
    crate::recycle::find(from, stamp, std::time::UNIX_EPOCH + std::time::Duration::from_secs(since))
}

/// Counts the items in a trash folder. Works without permission to read it: APFS and
/// HFS+ count all entries of a folder as links, plus two for the folder itself.
#[cfg(not(windows))]
fn entries(dir: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    match std::fs::symlink_metadata(dir) {
        Ok(m) => {
            // Written by Finder and not shown to the user.
            let hidden = u64::from(std::fs::symlink_metadata(dir.join(".DS_Store")).is_ok());
            match m.nlink() {
                _ if !cfg!(target_os = "macos") => None,
                // FAT and exFAT do not count links.
                0 | 1 => listed(dir),
                n => n.checked_sub(2 + hidden),
            }
        }
        Err(e) => (e.kind() == io::ErrorKind::NotFound).then_some(0),
    }
}

/// Counts by reading the folder, which needs permission.
#[cfg(not(windows))]
fn listed(dir: &Path) -> Option<u64> {
    let names = std::fs::read_dir(dir).ok()?.map(|e| e.map(|e| e.file_name())).collect::<io::Result<Vec<_>>>().ok()?;
    // `._` files hold the extended attributes of the file next to them.
    Some(names.iter().filter(|n| *n != ".DS_Store" && !n.to_string_lossy().starts_with("._")).count() as u64)
}

#[cfg(windows)]
pub fn trash_size() -> Option<u64> {
    query().map(|q| q.0)
}
#[cfg(windows)]
pub fn trash_count() -> Option<u64> {
    query().map(|q| q.1)
}
/// Size and number of items in the Recycle Bins of all drives.
#[cfg(windows)]
fn query() -> Option<(u64, u64)> {
    use windows_sys::Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO};
    // SAFETY: cbSize is set as the API requires; null path means all drives.
    unsafe {
        let mut info: SHQUERYRBINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHQUERYRBINFO>() as u32;
        (SHQueryRecycleBinW(std::ptr::null(), &mut info) == 0).then_some((info.i64Size as u64, info.i64NumItems as u64))
    }
}

/// Empties the trash permanently. The UI must ask the user first.
#[cfg(target_os = "macos")]
pub fn flush() -> io::Result<()> {
    // Finder handles locked files and the trash of other volumes.
    let out = std::process::Command::new("/usr/bin/osascript")
        // Finder replies when it is done. Without a limit of its own, the request would
        // fail after two minutes, while a large trash is still being emptied.
        .args(["-e", "with timeout of 7200 seconds", "-e", "tell application \"Finder\" to if (count items of trash) > 0 then empty trash", "-e", "end timeout"])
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
    use super::entries;
    use std::fs;

    #[test]
    fn items_are_counted_without_reading_the_folder() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let bin = d.path().join("bin");
        assert_eq!(entries(&bin), Some(0));
        fs::create_dir(&bin).unwrap();
        fs::write(bin.join(".DS_Store"), "x").unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o300)).unwrap();
        assert!(fs::read_dir(&bin).is_err() && entries(&bin) == Some(0));
        fs::write(bin.join("file"), "x").unwrap();
        fs::create_dir(bin.join("folder")).unwrap();
        assert_eq!(entries(&bin), Some(2));
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    }

    #[test]
    fn a_trash_without_link_counts_is_counted_by_name() {
        let d = tempfile::tempdir().unwrap();
        for name in [".DS_Store", "a", "._a", ".hidden"] {
            std::fs::write(d.path().join(name), "x").unwrap();
        }
        std::fs::create_dir(d.path().join("b")).unwrap();
        assert_eq!(super::listed(d.path()), Some(3));
        assert_eq!(super::listed(&d.path().join("none")), None);
    }
}
