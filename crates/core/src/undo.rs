//! Restores a cleanup from the trash. Items whose location in the trash is unknown
//! are never recorded. It never overwrites, and only restores the exact file that was
//! trashed.

use crate::diet::Failure;
use crate::disks::volume;
use crate::guard::{is_trash, real_parent, Stamp};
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
    /// Set if the item was moved to another disk before it went to the trash.
    #[serde(default)]
    pub copy: Option<crate::relocate::Copy>,
    /// `disks::volume` of the trash it is in.
    #[serde(default)]
    pub volume: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    InTrash,
    /// The disk is not connected, so nothing is known about the item.
    Away,
    Lost,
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

/// Looks for the item in the trash. Permission denied counts as present.
pub fn place(m: &Moved) -> Place {
    // The folder that holds the trash folder: the root of a disk, or the home folder.
    let root = m.to.ancestors().filter(|p| p.file_name().is_some_and(|n| is_trash(&n.to_string_lossy()))).last().and_then(Path::parent);
    if let Some(root) = root {
        // Another disk can be at the same path.
        if !root.exists() || m.volume.is_some() && volume(root) != m.volume {
            return Place::Away;
        }
    }
    let known = root.is_some() && m.volume.is_some();
    match Stamp::of(&m.to) {
        Ok(s) if s == m.stamp || known && s.same_on_volume(&m.stamp) => Place::InTrash,
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => Place::InTrash,
        _ => Place::Lost,
    }
}
pub fn in_trash(m: &Moved) -> bool {
    place(m) == Place::InTrash
}

/// Maximum number of cleanups that can be undone.
pub const KEEP: usize = 50;

/// Returns cleanups oldest first. Before 0.10.8 the file held a single cleanup.
pub fn read(json: &[u8]) -> Vec<Batch> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum File {
        Many(Vec<Batch>),
        One(Batch),
    }
    match serde_json::from_slice(json) {
        Ok(File::Many(v)) => v,
        Ok(File::One(b)) => vec![b],
        Err(_) => vec![],
    }
}

/// Adds a cleanup and returns its number, which is also its timestamp.
pub fn push(all: &mut Vec<Batch>, mut new: Batch) -> u64 {
    // Two cleanups within one second must not share a number.
    new.ts = all.last().map_or(new.ts, |b| new.ts.max(b.ts + 1));
    all.retain(|b| b.items.iter().any(|m| place(m) != Place::Lost));
    let ts = new.ts;
    all.push(new);
    let extra = all.len().saturating_sub(KEEP);
    all.drain(..extra);
    ts
}

/// Items that could not be restored but might be later stay in the batch. `newer`
/// holds the later cleanups. If one of them removed a parent folder, that folder
/// must be restored first; otherwise a new folder would take its place.
pub fn restore(batch: &mut Batch, newer: &[Batch]) -> Restored {
    let mut out = Restored::default();
    let around = |m: &Moved| newer.iter().flat_map(|b| &b.items).any(|n| m.from != n.from && m.from.starts_with(&n.from) && in_trash(n));
    let back = |m: &Moved| if around(m) { Err(named("undo_order", "a later cleanup took its folder")) } else { put_back(m) };
    batch.items.retain(|m| match back(m) {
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
    // The trash reuses names, so another file may be at this path.
    match place(m) {
        // Fails here if access is denied.
        Place::InTrash => {
            Stamp::of(&m.to)?;
        }
        Place::Away => return Err(named("undo_away", "its disk is not connected")),
        Place::Lost => return Err(named("undo_lost", "no longer in the trash")),
    }
    if std::fs::symlink_metadata(&m.from).is_ok() {
        return Err(named("undo_taken", "something new is in its place"));
    }
    let parent = m.from.parent().ok_or(io::ErrorKind::InvalidInput)?;
    if !parent.exists() {
        std::fs::create_dir_all(parent)?;
    }
    real_parent(&m.from).map_err(|_| named("undo_taken", "the folder is now a link"))?;
    rename_new(&m.to, &m.from)?;
    // Explorer would keep listing the item otherwise.
    #[cfg(windows)]
    crate::recycle::forget(&m.to, &m.from);
    Ok(())
}

/// Renames atomically, failing if the target exists.
#[cfg(target_os = "macos")]
pub(crate) fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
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
        // exFAT and similar file systems do not support the flag. The caller has
        // already checked that the target does not exist.
        Some(libc::ENOTSUP | libc::EINVAL) => std::fs::rename(from, to),
        _ => Err(e),
    }
}
#[cfg(windows)]
pub(crate) fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, ERROR_FILE_EXISTS};
    let wide = |p: &Path| -> Vec<u16> { p.as_os_str().encode_wide().chain([0]).collect() };
    let (a, b) = (wide(from), wide(to));
    // `std::fs::rename` replaces an existing file. Without flags this call neither
    // replaces nor copies to another volume.
    // SAFETY: two valid NUL-terminated strings.
    if unsafe { windows_sys::Win32::Storage::FileSystem::MoveFileExW(a.as_ptr(), b.as_ptr(), 0) } != 0 {
        return Ok(());
    }
    let e = io::Error::last_os_error();
    match e.raw_os_error().map(|c| c as u32) {
        Some(ERROR_ALREADY_EXISTS | ERROR_FILE_EXISTS) => Err(named("undo_taken", "something new is in its place")),
        _ => Err(e),
    }
}
#[cfg(not(any(windows, target_os = "macos")))]
pub(crate) fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::rename(from, to)
}
