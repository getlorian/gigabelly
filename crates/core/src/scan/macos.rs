//! `getattrlistbulk` returns names, sizes and dates for hundreds of entries per
//! syscall. The portable route (`readdir` + one `lstat` per file) needs one
//! syscall per file, which is what makes most disk analyzers slow on a Mac.

use crate::tree::{RawEntry, F_DIR, F_HARDLINK, F_SKIPPED, F_SPECIAL};
use std::cell::RefCell;
use std::collections::HashSet;
use std::ffi::CString;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;

const ATTR_CMN_NAME: u32 = 0x0000_0001;
const ATTR_CMN_DEVID: u32 = 0x0000_0002;
const ATTR_CMN_OBJTYPE: u32 = 0x0000_0008;
const ATTR_CMN_MODTIME: u32 = 0x0000_0400;
const ATTR_CMN_FILEID: u32 = 0x0200_0000;
const ATTR_CMN_ERROR: u32 = 0x2000_0000;
const ATTR_CMN_RETURNED_ATTRS: u32 = 0x8000_0000;
const ATTR_FILE_LINKCOUNT: u32 = 0x0000_0001;
const ATTR_FILE_ALLOCSIZE: u32 = 0x0000_0004;
/// Extended attributes, requested in place of the fork attributes.
const ATTR_CMNEXT_CLONEID: u32 = 0x0000_0100;
const ATTR_CMNEXT_CLONE_REFCNT: u32 = 0x0000_1000;
const FSOPT_ATTR_CMN_EXTENDED: u64 = 0x20;
const VREG: u32 = 1;
const VDIR: u32 = 2;

pub struct Volume {
    devs: Vec<i32>,
    whole_disk: bool,
    seen_links: Mutex<HashSet<(i32, u64)>>,
    /// The file system tells which files are clones. Cleared when it refuses to.
    clones: AtomicBool,
    seen_clones: Mutex<HashSet<(i32, u64)>>,
    shared: AtomicU64,
}

impl Volume {
    pub fn new(root: &Path) -> io::Result<Self> {
        let mut devs = vec![std::fs::metadata(root)?.dev() as i32];
        let whole_disk = root == Path::new("/");
        if whole_disk {
            // "/" is a sealed system volume. User data is on a sibling volume joined
            // through firmlinks. Both belong to the same disk.
            if let Ok(m) = std::fs::metadata("/System/Volumes/Data") {
                devs.push(m.dev() as i32);
            }
        }
        Ok(Volume { devs, whole_disk, seen_links: Mutex::default(), clones: AtomicBool::new(true), seen_clones: Mutex::default(), shared: AtomicU64::new(0) })
    }

    /// Bytes of clones whose data was already counted with another file.
    pub fn shared(&self) -> u64 {
        self.shared.load(Relaxed)
    }

    fn skip(&self, parent: &Path, name: &str, dev: i32) -> bool {
        if !self.devs.contains(&dev) {
            return true;
        }
        // These contain the same data a second time, or other disks.
        self.whole_disk
            && ((parent == Path::new("/") && matches!(name, "Volumes" | "dev" | ".vol"))
                || (parent == Path::new("/System") && name == "Volumes"))
    }
}

pub fn prepare_process() {
    extern "C" {
        fn setiopolicy_np(iotype: libc::c_int, scope: libc::c_int, policy: libc::c_int) -> libc::c_int;
    }
    const VFS_MATERIALIZE_DATALESS_FILES: libc::c_int = 3;
    const SCOPE_PROCESS: libc::c_int = 0;
    const MATERIALIZE_OFF: libc::c_int = 1;
    // SAFETY: plain integer arguments; failure only means the default policy stays.
    unsafe { setiopolicy_np(VFS_MATERIALIZE_DATALESS_FILES, SCOPE_PROCESS, MATERIALIZE_OFF) };
}

pub fn prepare_thread() {}

thread_local! {
    // `u64` elements keep the buffer aligned for the kernel.
    static BUF: RefCell<Vec<u64>> = RefCell::new(vec![0; 256 * 1024 / 8]);
}

pub fn list(path: &Path, vol: &Volume, out: &mut Vec<RawEntry>) -> io::Result<()> {
    let c = CString::new(path.as_os_str().as_bytes())?;
    // SAFETY: valid C string; the descriptor is owned right away.
    let fd = unsafe {
        let fd = libc::open(c.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC | libc::O_NOFOLLOW);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        OwnedFd::from_raw_fd(fd)
    };
    // SAFETY: attrlist is plain old data.
    let mut al: libc::attrlist = unsafe { std::mem::zeroed() };
    al.bitmapcount = 5;
    al.commonattr = ATTR_CMN_RETURNED_ATTRS
        | ATTR_CMN_ERROR
        | ATTR_CMN_NAME
        | ATTR_CMN_DEVID
        | ATTR_CMN_OBJTYPE
        | ATTR_CMN_MODTIME
        | ATTR_CMN_FILEID;
    al.fileattr = ATTR_FILE_LINKCOUNT | ATTR_FILE_ALLOCSIZE;
    let mut clones = vol.clones.load(Relaxed);

    BUF.with_borrow_mut(|buf| {
        let cap = buf.len() * 8;
        loop {
            al.forkattr = if clones { ATTR_CMNEXT_CLONEID | ATTR_CMNEXT_CLONE_REFCNT } else { 0 };
            // SAFETY: buffer and attrlist outlive the call and `cap` is its true size.
            let n = unsafe {
                libc::getattrlistbulk(
                    fd.as_raw_fd(),
                    (&raw mut al).cast(),
                    buf.as_mut_ptr().cast(),
                    cap,
                    if clones { FSOPT_ATTR_CMN_EXTENDED } else { 0 },
                )
            };
            match n {
                0 => return Ok(()),
                n if n < 0 => {
                    let err = io::Error::last_os_error();
                    match err.raw_os_error() {
                        Some(libc::EINTR) => continue,
                        Some(libc::ENOTSUP | libc::EINVAL) if out.is_empty() && clones => {
                            clones = false;
                            vol.clones.store(false, Relaxed);
                        }
                        // Some network and FUSE volumes don't implement it.
                        Some(libc::ENOTSUP | libc::EINVAL) if out.is_empty() => {
                            return list_slow(path, vol, out)
                        }
                        _ => return Err(err),
                    }
                }
                n => {
                    // SAFETY: reinterpreting initialised u64s as bytes.
                    let bytes = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), cap) };
                    let mut at = 0;
                    for _ in 0..n {
                        let Some(len) = rd_u32(bytes, at).map(|l| l as usize).filter(|&l| l >= 24) else {
                            return Err(io::ErrorKind::InvalidData.into());
                        };
                        let Some(rec) = bytes.get(at..at + len) else {
                            return Err(io::ErrorKind::InvalidData.into());
                        };
                        if let Some(e) = parse(rec, path, vol) {
                            out.push(e);
                        }
                        at += len;
                    }
                }
            }
        }
    })
}

fn rd_u32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_ne_bytes(b.get(at..at + 4)?.try_into().ok()?))
}
fn rd_u64(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_ne_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

/// Attributes are packed in bit order; only those flagged as returned are present.
fn parse(r: &[u8], parent: &Path, vol: &Volume) -> Option<RawEntry> {
    let common = rd_u32(r, 4)?;
    let file = rd_u32(r, 16)?;
    let mut at = 24;
    if common & ATTR_CMN_ERROR != 0 {
        at += 4;
    }
    let mut name = String::new();
    if common & ATTR_CMN_NAME != 0 {
        let off = rd_u32(r, at)? as i32;
        let len = rd_u32(r, at + 4)? as usize; // includes the trailing NUL
        let start = usize::try_from(at as i64 + off as i64).ok()?;
        let raw = r.get(start..start + len.checked_sub(1)?)?;
        name = String::from_utf8_lossy(raw).into_owned();
        at += 8;
    }
    if name.is_empty() {
        return None;
    }
    let mut dev = vol.devs[0];
    if common & ATTR_CMN_DEVID != 0 {
        dev = rd_u32(r, at)? as i32;
        at += 4;
    }
    let mut objtype = 0;
    if common & ATTR_CMN_OBJTYPE != 0 {
        objtype = rd_u32(r, at)?;
        at += 4;
    }
    let mut mtime = 0;
    if common & ATTR_CMN_MODTIME != 0 {
        mtime = clamp_time(rd_u64(r, at)? as i64);
        at += 16;
    }
    let mut ino = 0;
    if common & ATTR_CMN_FILEID != 0 {
        ino = rd_u64(r, at)?;
        at += 8;
    }
    let mut links = 1;
    if file & ATTR_FILE_LINKCOUNT != 0 {
        links = rd_u32(r, at)?;
        at += 4;
    }
    let mut size = 0;
    if file & ATTR_FILE_ALLOCSIZE != 0 {
        size = rd_u64(r, at)?;
        at += 8;
    }
    let extended = rd_u32(r, 20)?;
    let mut clone = 0;
    if extended & ATTR_CMNEXT_CLONEID != 0 {
        clone = rd_u64(r, at)?;
        at += 8;
    }
    let mut clones = 1;
    if extended & ATTR_CMNEXT_CLONE_REFCNT != 0 {
        clones = rd_u32(r, at)?;
    }
    let e = entry(name, dev, ino, links, size, mtime, objtype, parent, vol);
    if clones > 1 && clone != 0 && e.size > 0 && !vol.seen_clones.lock().unwrap().insert((dev, clone)) {
        vol.shared.fetch_add(e.size, Relaxed);
    }
    Some(e)
}

#[allow(clippy::too_many_arguments)]
fn entry(
    name: String, dev: i32, ino: u64, links: u32, mut size: u64, mtime: u32, objtype: u32,
    parent: &Path, vol: &Volume,
) -> RawEntry {
    let mut flags = 0;
    if objtype == VDIR {
        flags |= F_DIR;
        size = 0;
        if vol.skip(parent, &name, dev) {
            flags |= F_SKIPPED;
        }
    } else {
        if objtype != VREG {
            flags |= F_SPECIAL;
        }
        if links > 1 && !vol.seen_links.lock().unwrap().insert((dev, ino)) {
            flags |= F_HARDLINK;
            size = 0;
        }
    }
    RawEntry { name, size, mtime, flags }
}

fn clamp_time(t: i64) -> u32 {
    t.clamp(0, u32::MAX as i64) as u32
}

fn list_slow(path: &Path, vol: &Volume, out: &mut Vec<RawEntry>) -> io::Result<()> {
    for e in std::fs::read_dir(path)? {
        let e = e?;
        let Ok(m) = e.metadata() else { continue };
        let t = if m.is_dir() { VDIR } else if m.is_file() { VREG } else { 0 };
        out.push(entry(
            e.file_name().to_string_lossy().into_owned(),
            m.dev() as i32, m.ino(), m.nlink() as u32, m.blocks() * 512, clamp_time(m.mtime()), t, path, vol,
        ));
    }
    Ok(())
}
