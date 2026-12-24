//! Records of the Windows Recycle Bin. An item moved there becomes `$Rxxxxxx.ext`,
//! and a small file `$Ixxxxxx.ext` next to it holds the original path.
//!
//! The parser and the matching compile everywhere, so that they are tested everywhere.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub size: u64,
    /// Time of removal, 100 ns units since 1601.
    pub deleted: u64,
    pub path: String,
}

/// Header, 32,767 UTF-16 units (the longest Windows path) and the NUL.
const LONGEST: usize = 28 + 65_536;

/// Reads the contents of a `$I` file.
pub fn parse(b: &[u8]) -> Option<Record> {
    if b.len() > LONGEST {
        return None;
    }
    let number = |at: usize| Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?));
    let path = match number(0)? {
        // Windows Vista to 8.1: 260 units, padded with NULs. A missing NUL means a cut file.
        1 => b.get(24..b.len().min(544)).filter(|p| p.as_chunks::<2>().0.contains(&[0, 0]))?,
        // Windows 10 and later: length in units including the NUL, then the path.
        2 => {
            let units = u32::from_le_bytes(b.get(24..28)?.try_into().ok()?) as usize;
            b.get(28..)?.get(..units.checked_mul(2)?)?
        }
        _ => return None,
    };
    let units: Vec<u16> = path.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|&u| u != 0).collect();
    let path = String::from_utf16(&units).ok().filter(|p| !p.is_empty())?;
    Some(Record { size: number(8)?, deleted: number(16)?, path })
}

/// `$Rabc.txt` for `$Iabc.txt` and the other way round, in the same folder.
pub fn partner(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_str()?;
    let other = match name.get(..2)? {
        "$R" => "$I",
        "$I" => "$R",
        _ => return None,
    };
    Some(path.with_file_name(format!("{other}{}", &name[2..])))
}

#[cfg(windows)]
pub(crate) use bin::{find, forget};

#[cfg(windows)]
mod bin {
    use super::*;
    use crate::guard::{key, Stamp};
    use std::time::{Duration, SystemTime};

    /// Finds where the shell put `path`. `None` if it is in no Recycle Bin: the bin is
    /// switched off, the item was too big for it, or the drive has none.
    pub(crate) fn find(path: &Path, stamp: &Stamp, start: SystemTime) -> Option<PathBuf> {
        // The shell may record the long form of a path that was given with 8.3 names.
        let long = path.parent().and_then(|p| std::fs::canonicalize(p).ok()).zip(path.file_name()).map(|(p, n)| crate::scan::strip_verbatim(p.join(n)));
        let names: Vec<PathBuf> = [Some(path.to_path_buf()), long].into_iter().flatten().collect();
        let keys: Vec<String> = names.iter().map(|p| key(p)).collect();
        let mut roots: Vec<PathBuf> = names.iter().filter_map(|p| volume(p)).collect();
        roots.dedup();
        // FAT stores times in steps of 2 s.
        let start = start.checked_sub(Duration::from_secs(5))?;
        roots
            .iter()
            // One folder per user. Those of other users cannot be read, which skips them.
            .flat_map(|r| entries(&r.join("$Recycle.Bin")))
            .flat_map(|user| entries(&user.path()))
            .filter(|e| e.file_name().to_str().is_some_and(|n| n.starts_with("$I")))
            // The date comes with the listing, so older records are never opened.
            .filter(|e| e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t >= start))
            .filter_map(|e| {
                let record = parse(&std::fs::read(e.path()).ok()?)?;
                let item = partner(&e.path())?;
                let same = keys.contains(&key(Path::new(&record.path))) && Stamp::of(&item).is_ok_and(|s| s == *stamp);
                same.then_some((record.deleted, item))
            })
            .max_by_key(|(deleted, _)| *deleted)
            .map(|(_, item)| item)
    }

    /// Removes the record of an item that has been moved out of the bin.
    pub(crate) fn forget(item: &Path, original: &Path) {
        let in_bin = item.iter().any(|c| c.eq_ignore_ascii_case("$Recycle.Bin"));
        let is_item = item.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("$R"));
        let Some(record) = partner(item).filter(|_| in_bin && is_item && std::fs::symlink_metadata(item).is_err()) else { return };
        let name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().to_lowercase());
        let same = std::fs::read(&record).ok().and_then(|b| parse(&b)).is_some_and(|r| name(Path::new(&r.path)) == name(original));
        if same {
            let _ = std::fs::remove_file(record);
        }
    }

    fn entries(dir: &Path) -> impl Iterator<Item = std::fs::DirEntry> {
        std::fs::read_dir(dir).into_iter().flatten().flatten()
    }

    /// Root of the volume holding `path`. A volume can also be mounted in a folder.
    fn volume(path: &Path) -> Option<PathBuf> {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        let from: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let mut to = vec![0u16; from.len().max(4) + 260];
        // SAFETY: NUL-terminated input and an output buffer of the stated length.
        let ok = unsafe { windows_sys::Win32::Storage::FileSystem::GetVolumePathNameW(from.as_ptr(), to.as_mut_ptr(), to.len() as u32) };
        let end = to.iter().position(|&u| u == 0)?;
        (ok != 0).then(|| std::ffi::OsString::from_wide(&to[..end]).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf16(s: &str) -> Vec<u8> {
        s.encode_utf16().flat_map(u16::to_le_bytes).collect()
    }
    fn head(version: u64) -> Vec<u8> {
        [version, 5000, 133_700_000_000_000_000].iter().flat_map(|n| n.to_le_bytes()).collect()
    }
    fn old(path: &str) -> Vec<u8> {
        let mut b = head(1);
        b.extend(utf16(path));
        b.resize(544, 0);
        b
    }
    fn new(path: &str) -> Vec<u8> {
        let mut b = head(2);
        b.extend((path.encode_utf16().count() as u32 + 1).to_le_bytes());
        b.extend(utf16(path));
        b.extend([0, 0]);
        b
    }

    #[test]
    fn both_formats() {
        let path = r"C:\Users\ada\Belgeler\çöp 🗑.txt";
        for b in [old(path), new(path)] {
            assert_eq!(parse(&b), Some(Record { size: 5000, deleted: 133_700_000_000_000_000, path: path.into() }));
        }
        let long = format!(r"C:\{}", "x".repeat(4000));
        assert_eq!(parse(&new(&long)).unwrap().path, long);
    }

    #[test]
    fn garbage_is_refused() {
        let good = new(r"C:\a.txt");
        for cut in 0..good.len() - 2 {
            assert_eq!(parse(&good[..cut]), None, "{cut}");
        }
        let mut huge = head(2);
        huge.extend(u32::MAX.to_le_bytes());
        huge.extend(utf16("C:\\a"));
        let mut lone = head(2);
        lone.extend(2u32.to_le_bytes());
        lone.extend([0x00, 0xd8, 0, 0]);
        let mut open = old("");
        open[24..].fill(b'x');
        for b in [vec![], vec![0; 600], vec![0xff; 600], head(3), huge, lone, open, old(""), new(""), vec![2; LONGEST + 1]] {
            assert_eq!(parse(&b), None);
        }
    }

    #[test]
    fn partners() {
        let at = |n: &str| Path::new("bin").join(n);
        assert_eq!(partner(&at("$RAB12CD.txt")), Some(at("$IAB12CD.txt")));
        assert_eq!(partner(&at("$IAB12CD")), Some(at("$RAB12CD")));
        for no in ["desktop.ini", "$", "$X12", "é$R"] {
            assert_eq!(partner(&at(no)), None, "{no}");
        }
    }
}
