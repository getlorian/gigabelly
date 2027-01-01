//! When a file came to its place. Unpacking and copying can keep an old modification date,
//! so that date alone would make a new download look forgotten.

use std::path::Path;

/// Seconds. A file that arrived within this time is not old. It is kept short because
/// setting up a new computer makes every file arrive on the same day.
const SETTLED: u64 = 90 * 86_400;

/// Returns true if the file has been at its place for a while, or if that is unknown.
pub fn settled(path: &Path, now: u64) -> bool {
    before(path, now.saturating_sub(SETTLED))
}

/// Returns true if the file came to its place before `time`, or if that is unknown.
pub fn before(path: &Path, time: u64) -> bool {
    added(path).is_none_or(|t| t < time)
}

/// Unix seconds. The creation date is of no use on macOS: setting an older modification
/// date moves it back as well.
#[cfg(target_os = "macos")]
fn added(path: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    const ATTR_CMN_ADDEDTIME: u32 = 0x1000_0000;
    const FSOPT_NOFOLLOW: u32 = 1;
    let path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // Total length (4 bytes), then a timespec without padding before it.
    let mut buf = [0u8; 20];
    // SAFETY: attrlist is plain old data. All pointers outlive the call and the size is true.
    let rc = unsafe {
        let mut al: libc::attrlist = std::mem::zeroed();
        al.bitmapcount = 5;
        al.commonattr = ATTR_CMN_ADDEDTIME;
        libc::getattrlist(path.as_ptr(), (&raw mut al).cast(), buf.as_mut_ptr().cast(), buf.len(), FSOPT_NOFOLLOW)
    };
    let len = u32::from_ne_bytes(buf[..4].try_into().ok()?);
    if rc != 0 || len as usize != buf.len() {
        return None;
    }
    // Zero on file systems that do not record it.
    u64::try_from(i64::from_ne_bytes(buf[4..12].try_into().ok()?)).ok().filter(|t| *t > 0)
}

#[cfg(not(target_os = "macos"))]
fn added(path: &Path) -> Option<u64> {
    let time = std::fs::symlink_metadata(path).and_then(|m| m.created()).ok()?;
    time.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_date_does_not_make_a_new_file_old() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join("unpacked");
        std::fs::write(&file, "x").unwrap();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(5 * 31_557_600);
        std::fs::File::options().write(true).open(&file).unwrap().set_modified(old).unwrap();
        let now = crate::now_secs();
        if cfg!(any(windows, target_os = "macos")) {
            assert!(!settled(&file, now));
        }
        assert!(settled(&file, now + SETTLED + 60));
        assert!(settled(&d.path().join("missing"), now));
    }
}
