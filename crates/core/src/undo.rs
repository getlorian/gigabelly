//! Takes the last cleanup back out of the trash. Works only where the system
//! says where it put things (macOS). It never overwrites and never guesses:
//! what comes back must be the very same file that went in.

use crate::diet::Failure;
use crate::guard::{real_parent, Stamp};
use crate::tree::NodeId;
use crate::trouble::{describe, named};
use serde::{Deserialize, Serialize};
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Moved {
    pub from: PathBuf,
    pub to: PathBuf,
    pub stamp: Stamp,
    pub size: u64,
    pub files: u64,
    pub id: Option<NodeId>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Batch {
    pub ts: u64,
    /// `scanned_at` of the tree the ids belong to.
    pub scan: u64,
    pub items: Vec<Moved>,
}

#[derive(Debug, Default, Serialize)]
pub struct Restored {
    pub count: usize,
    pub bytes: u64,
    pub failed: Vec<Failure>,
    #[serde(skip)]
    pub ids: Vec<NodeId>,
}

/// Still in the trash, as far as we can tell. No permission to look is not a no.
pub fn in_trash(m: &Moved) -> bool {
    match Stamp::of(&m.to) {
        Ok(s) => s == m.stamp,
        Err(e) => e.kind() == io::ErrorKind::PermissionDenied,
    }
}

/// What could not be restored but might be later stays in the batch.
pub fn restore(batch: &mut Batch) -> Restored {
    let mut out = Restored::default();
    batch.items.retain(|m| match put_back(m) {
        Ok(()) => {
            out.count += 1;
            out.bytes += m.size;
            out.ids.extend(m.id);
            false
        }
        Err(e) => {
            out.failed.push(Failure { path: m.from.to_string_lossy().into_owned(), error: describe(&e) });
            crate::trouble::word(&e) != "undo_lost"
        }
    });
    out
}

fn put_back(m: &Moved) -> io::Result<()> {
    // The trash reuses names. Another file may have taken this one's place.
    match Stamp::of(&m.to) {
        Ok(s) if s == m.stamp => {}
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => return Err(e),
        _ => return Err(named("undo_lost", "no longer in the trash")),
    }
    if std::fs::symlink_metadata(&m.from).is_ok() {
        return Err(named("undo_taken", "something new is in its place"));
    }
    let parent = m.from.parent().ok_or(io::ErrorKind::InvalidInput)?;
    if !parent.exists() {
        std::fs::create_dir_all(parent)?;
    }
    real_parent(&m.from).map_err(|_| named("undo_taken", "the folder is now a link"))?;
    rename_new(&m.to, &m.from)
}

/// Rename that fails when the target exists, even if it appeared just now.
#[cfg(target_os = "macos")]
fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let c = |p: &Path| std::ffi::CString::new(p.as_os_str().as_bytes());
    let (a, b) = (c(from)?, c(to)?);
    // SAFETY: two valid C strings.
    if unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_EXCL) } == 0 {
        return Ok(());
    }
    let e = io::Error::last_os_error();
    match e.raw_os_error() {
        Some(libc::EEXIST) => Err(named("undo_taken", "something new is in its place")),
        // exFAT and friends don't know the flag; the caller has just looked.
        Some(libc::ENOTSUP | libc::EINVAL) => std::fs::rename(from, to),
        _ => Err(e),
    }
}
#[cfg(not(target_os = "macos"))]
fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::rename(from, to)
}
