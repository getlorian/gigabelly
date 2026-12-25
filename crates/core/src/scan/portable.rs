//! Windows (and Linux for CI). On Windows `read_dir` already carries size, dates
//! and attributes for every entry, so there is no extra syscall per file.

use crate::tree::{RawEntry, F_DIR, F_SKIPPED, F_SPECIAL};
use std::io;
use std::path::Path;

#[cfg(windows)]
pub struct Volume {
    cluster: u64,
}
#[cfg(unix)]
pub struct Volume {
    dev: u64,
    seen_links: std::sync::Mutex<std::collections::HashSet<u64>>,
}

impl Volume {
    /// Bytes counted more than once. Not known here.
    pub fn shared(&self) -> u64 {
        0
    }
}

pub fn prepare_process() {}
pub fn prepare_thread() {}

#[cfg(windows)]
impl Volume {
    pub fn new(root: &Path) -> io::Result<Self> {
        use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceW;
        let drive = root.ancestors().last().unwrap_or(root);
        let w = wide(drive);
        let (mut spc, mut bps, mut free, mut total) = (0u32, 0u32, 0u32, 0u32);
        // SAFETY: NUL-terminated path and four valid out-pointers.
        let ok = unsafe { GetDiskFreeSpaceW(w.as_ptr(), &mut spc, &mut bps, &mut free, &mut total) };
        let cluster = if ok != 0 { spc as u64 * bps as u64 } else { 0 };
        Ok(Volume { cluster: if cluster == 0 { 4096 } else { cluster } })
    }
}

#[cfg(windows)]
fn wide(p: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    p.as_os_str().encode_wide().chain([0]).collect()
}

#[cfg(windows)]
pub fn list(path: &Path, vol: &Volume, out: &mut Vec<RawEntry>) -> io::Result<()> {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::*;
    // Cloud placeholders report a size but take no local space.
    const CLOUD: u32 =
        FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_OPEN | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS;
    for e in std::fs::read_dir(path)? {
        let e = e?;
        let Ok(m) = e.metadata() else { continue };
        let attr = m.file_attributes();
        // FILETIME (100 ns since 1601) to Unix seconds.
        let mtime = (m.last_write_time() / 10_000_000)
            .saturating_sub(11_644_473_600)
            .min(u32::MAX as u64) as u32;
        let mut flags = 0;
        let mut size = 0;
        if m.is_symlink() {
            flags |= F_SPECIAL;
        } else if attr & FILE_ATTRIBUTE_DIRECTORY != 0 {
            flags |= F_DIR;
            // Junctions and mount points lead elsewhere and are skipped. OneDrive
            // folders are also reparse points but are real folders, so they are entered.
            if attr & FILE_ATTRIBUTE_REPARSE_POINT != 0 && std::fs::read_link(e.path()).is_ok() {
                flags |= F_SKIPPED;
            }
        } else if attr & CLOUD != 0 {
            size = 0;
        } else if attr & (FILE_ATTRIBUTE_COMPRESSED | FILE_ATTRIBUTE_SPARSE_FILE) != 0 {
            let w = wide(&e.path());
            let mut high = 0u32;
            // SAFETY: NUL-terminated path and a valid out-pointer.
            let low = unsafe { GetCompressedFileSizeW(w.as_ptr(), &mut high) };
            size = if low == u32::MAX { m.len() } else { (high as u64) << 32 | low as u64 };
        } else {
            size = m.len().div_ceil(vol.cluster) * vol.cluster;
        }
        out.push(RawEntry { name: e.file_name().to_string_lossy().into_owned(), size, mtime, flags });
    }
    Ok(())
}

#[cfg(unix)]
impl Volume {
    pub fn new(root: &Path) -> io::Result<Self> {
        use std::os::unix::fs::MetadataExt;
        Ok(Volume { dev: std::fs::metadata(root)?.dev(), seen_links: Default::default() })
    }
}

#[cfg(unix)]
pub fn list(path: &Path, vol: &Volume, out: &mut Vec<RawEntry>) -> io::Result<()> {
    use crate::tree::F_HARDLINK;
    use std::os::unix::fs::MetadataExt;
    for e in std::fs::read_dir(path)? {
        let e = e?;
        let Ok(m) = e.metadata() else { continue };
        let mut flags = 0;
        let mut size = m.blocks() * 512;
        if m.is_dir() {
            flags |= F_DIR;
            size = 0;
            if m.dev() != vol.dev {
                flags |= F_SKIPPED;
            }
        } else {
            if !m.is_file() {
                flags |= F_SPECIAL;
            }
            if m.nlink() > 1 && !vol.seen_links.lock().unwrap().insert(m.ino()) {
                flags |= F_HARDLINK;
                size = 0;
            }
        }
        let mtime = m.mtime().clamp(0, u32::MAX as i64) as u32;
        out.push(RawEntry { name: e.file_name().to_string_lossy().into_owned(), size, mtime, flags });
    }
    Ok(())
}
