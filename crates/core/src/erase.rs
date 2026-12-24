//! Erases for good what this app moved to the trash, and nothing else in there.

use crate::diet::Failure;
use crate::guard::{real_parent, Guard, Refusal, Stamp};
use crate::trouble::{describe, named};
use crate::undo::Moved;
use serde::Serialize;
use std::io;
use std::path::Path;

#[derive(Debug, Default, Serialize)]
pub struct Erased {
    pub count: usize,
    pub bytes: u64,
    pub failed: Vec<Failure>,
}

/// Erases the items. Returns those that were not touched and can still be undone.
///
/// The caller must take the items off the undo list first: a folder that was erased
/// halfway must never be put back as if it were whole.
pub fn erase(items: Vec<Moved>, guard: &Guard, mut tell: impl FnMut(usize)) -> (Erased, Vec<Moved>) {
    let (mut out, mut left) = (Erased::default(), vec![]);
    for (i, m) in items.into_iter().enumerate() {
        let result = allowed(&m, guard).map_err(|e| (e, true)).and_then(|_| remove(&m.to, m.stamp.dir).map_err(|e| (e, !m.stamp.dir)));
        match result {
            Ok(()) => {
                out.count += 1;
                out.bytes += m.size;
                #[cfg(windows)]
                crate::recycle::forget(&m.to, &m.from);
            }
            Err((e, whole)) => {
                let gone = crate::trouble::word(&e) == "undo_lost";
                // Already erased by the user, which is what was asked for.
                if !gone {
                    out.failed.push(Failure { path: m.from.to_string_lossy().into_owned(), error: describe(&e) });
                }
                if whole && !gone {
                    left.push(m);
                }
            }
        }
        tell(i + 1);
    }
    (out, left)
}

fn allowed(m: &Moved, guard: &Guard) -> io::Result<()> {
    // The list is a file on disk, so its paths are not trusted.
    let bin = m.to.parent().is_some_and(|p| p.iter().any(|c| [".Trash", ".Trashes", "$Recycle.Bin"].iter().any(|b| c.eq_ignore_ascii_case(b))));
    let plain = !m.to.components().any(|c| matches!(c, std::path::Component::ParentDir));
    if !bin || !plain || !m.to.is_absolute() {
        return Err(named("erase_place", "not in a trash folder"));
    }
    match Stamp::of(&m.to) {
        Ok(s) if s == m.stamp => {}
        // Without permission nothing is known about it, so it stays on the list.
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => return Err(e),
        _ => return Err(named("undo_lost", "replaced or gone")),
    }
    real_parent(&m.to).map_err(|_| named("erase_place", "the trash folder is a link"))?;
    // Put on the list after it was removed: the user wants it back.
    if guard.check_location(&m.from) == Err(Refusal::Kept) {
        return Err(named("erase_kept", "on the hands-off list"));
    }
    // This may be the only other copy.
    if m.copy.as_ref().is_some_and(|c| !c.there()) {
        return Err(named("copy_away", "the moved copy cannot be checked"));
    }
    Ok(())
}

fn remove(path: &Path, dir: bool) -> io::Result<()> {
    if !dir {
        return std::fs::remove_file(path);
    }
    // Neither call follows links.
    match std::fs::remove_dir_all(path) {
        // Some caches, such as Go modules, consist of read-only folders.
        Err(e) if cfg!(unix) && e.kind() == io::ErrorKind::PermissionDenied => {
            open_up(path);
            std::fs::remove_dir_all(path)
        }
        r => r,
    }
}

#[cfg(unix)]
fn open_up(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        // The type comes from the listing, so links are not folders here.
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            open_up(&e.path());
        }
    }
}
#[cfg(not(unix))]
fn open_up(_: &Path) {}
