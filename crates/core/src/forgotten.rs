//! Old downloads and old screenshots.

use crate::kind::Kind;
use crate::tree::{fold, NodeId, Tree, F_SPECIAL};
use crate::{arrived, folders};
use std::collections::BTreeMap;
use std::path::Path;

/// Entries of the download folder, each judged as a whole, because a folder that was
/// unpacked there belongs together. Those that neither arrived nor changed within `age` seconds, largest first. `None` if
/// the download folder is not part of the scan or could not be read.
pub fn downloads(tree: &Tree, home: &Path, now: u64, age: u64) -> Option<Vec<NodeId>> {
    let folder = tree.find(&folders::downloads(home)).filter(|&f| tree.node(f).is_listed())?;
    let limit = now.saturating_sub(age);
    let is_old = |id: NodeId| {
        let mut old = true;
        tree.walk(id, &mut |_, n| {
            // A time of 0 means unknown. The dates of folders say nothing about their contents.
            old &= n.is_dir() || n.is_removed() || (n.mtime > 86_400 && u64::from(n.mtime) < limit);
            old
        });
        old
    };
    let hidden = |id: NodeId| tree.name(id).starts_with('.') || tree.name(id).eq_ignore_ascii_case("desktop.ini");
    let found = tree.children_by_size(folder).into_iter().filter(|&c| {
        let n = tree.node(c);
        !n.is_removed() && n.flags & F_SPECIAL == 0 && n.size > 0 && !hidden(c) && is_old(c) && arrived::before(&tree.path(c), limit)
    });
    Some(found.collect())
}

/// Pictures of the screen that are older than `age` seconds, largest first. Subfolders are
/// left out: what is in there was put away on purpose. `None` if no place for them is part
/// of the scan.
pub fn screenshots(tree: &Tree, home: &Path, now: u64, age: u64) -> Option<Vec<NodeId>> {
    let limit = now.saturating_sub(age);
    let places: BTreeMap<NodeId, bool> = folders::screenshots(home)
        .into_iter()
        .filter_map(|(dir, only)| Some((tree.find(&dir).filter(|&f| tree.node(f).is_listed())?, only)))
        .collect();
    let mut found: Vec<NodeId> = places
        .iter()
        .flat_map(|(&dir, &only)| tree.children(dir).map(move |c| (c, only)))
        .filter(|&(c, only)| {
            let n = tree.node(c);
            n.is_plain_file() && n.kind == Kind::Image && n.mtime > 86_400 && u64::from(n.mtime) < limit && {
                let path = tree.path(c);
                (only || named_like_one(tree.name(c)) || marked(&path)) && arrived::before(&path, limit)
            }
        })
        .map(|(c, _)| c)
        .collect();
    found.sort_unstable_by_key(|&c| std::cmp::Reverse(tree.node(c).size));
    (!places.is_empty()).then_some(found)
}

/// Names that macOS, Windows and common tools give to screenshots, as returned by `fold`.
/// They are followed by a date or a number.
const NAMES: &[&str] = &[
    "screenshot", "screen shot", "ekran resmi", "ekran goruntusu", "ekran alintisi", "bildschirmfoto", "capture d", "captura de", "schermafbeelding",
    "schermata", "istantanea", "снимок экрана", "スクリーンショット", "屏幕截图", "截屏", "스크린샷",
];
fn named_like_one(name: &str) -> bool {
    let name = fold(name);
    NAMES.iter().any(|n| name.starts_with(&*fold(n))) && name.chars().any(|c| c.is_ascii_digit())
}

/// macOS marks its screenshots, and the mark stays when they are renamed.
#[cfg(target_os = "macos")]
fn marked(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(path) = std::ffi::CString::new(path.as_os_str().as_bytes()) else { return false };
    let name = c"com.apple.metadata:kMDItemIsScreenCapture";
    // SAFETY: both strings are NUL-terminated. Without a buffer, only the size is returned.
    unsafe { libc::getxattr(path.as_ptr(), name.as_ptr(), std::ptr::null_mut(), 0, 0, libc::XATTR_NOFOLLOW) > 0 }
}
#[cfg(not(target_os = "macos"))]
fn marked(_: &Path) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::{RawEntry, F_DENIED, F_DIR, ROOT};

    const DAY: u64 = 86_400;
    const NOW: u64 = 1_800_000_000;

    fn entry(name: &str, age: u64, flags: u8) -> RawEntry {
        RawEntry { name: name.into(), size: if flags & F_DIR == 0 { 1000 } else { 0 }, mtime: (NOW - age * DAY) as u32, flags }
    }
    /// The paths do not exist, so the time of arrival is unknown and only the dates count.
    fn names(t: &Tree, home: &Path) -> Option<Vec<String>> {
        let mut v: Vec<_> = downloads(t, home, NOW, 90 * DAY)?.into_iter().map(|i| t.name(i).to_string()).collect();
        v.sort();
        Some(v)
    }

    #[test]
    fn lists_only_what_was_left_alone() {
        let home = std::env::temp_dir().join("belly-no-such-home");
        let mut t = Tree::new(home.clone());
        let downloads = t.add_children(ROOT, &[entry("Downloads", 0, F_DIR)]).unwrap();
        let first = t
            .add_children(
                downloads,
                &[
                    entry("old.zip", 200, 0),
                    entry("new.zip", 3, 0),
                    entry(".localized", 900, 0),
                    entry("unpacked", 1, F_DIR),
                    entry("in use", 400, F_DIR),
                    entry("empty", 400, F_DIR),
                    entry("link", 400, F_SPECIAL),
                ],
            )
            .unwrap();
        t.add_children(first + 3, &[entry("a", 300, 0), entry("b", 120, 0)]).unwrap();
        t.add_children(first + 4, &[entry("a", 300, 0), entry("b", 2, 0)]).unwrap();
        t.finish();
        assert_eq!(names(&t, &home).unwrap(), ["old.zip", "unpacked"]);
        t.remove(first);
        assert_eq!(names(&t, &home).unwrap(), ["unpacked"]);
    }

    #[test]
    fn finds_screenshots_that_were_not_put_away() {
        let home = std::env::temp_dir().join("belly-no-such-home");
        let mut t = Tree::new(home.clone());
        let first = t.add_children(ROOT, &[entry("Desktop", 0, F_DIR), entry("Documents", 0, F_DIR)]).unwrap();
        let desktop = t
            .add_children(
                first,
                &[
                    entry("Screenshot 2026-01-02 at 10.00.00.png", 200, 0),
                    entry("Ekran Görüntüsü (3).png", 200, 0),
                    entry("Ekran Resmi 2026-12-01.png", 3, 0),
                    entry("Screenshot guide.png", 200, 0),
                    entry("Screenshot 1.txt", 200, 0),
                    entry("holiday 1.png", 200, 0),
                    entry("sorted", 200, F_DIR),
                ],
            )
            .unwrap();
        t.add_children(first + 1, &[entry("Screenshot 2.png", 200, 0)]).unwrap();
        t.add_children(desktop + 6, &[entry("Screenshot 3.png", 200, 0)]).unwrap();
        t.finish();
        let mut found: Vec<_> = screenshots(&t, &home, NOW, 90 * DAY).unwrap().into_iter().map(|i| i - desktop).collect();
        found.sort();
        assert_eq!(found, [0, 1]);
        assert!(screenshots(&Tree::new(home.join("other")), &home, NOW, 0).is_none());
    }

    #[test]
    fn an_unread_folder_is_not_called_empty() {
        let home = std::env::temp_dir().join("belly-no-such-home");
        let mut t = Tree::new(home.clone());
        let id = t.add_children(ROOT, &[entry("Downloads", 0, F_DIR)]).unwrap();
        t.set_flag(id, F_DENIED);
        t.finish();
        assert!(names(&t, &home).is_none());
        assert!(names(&Tree::new(home.join("other")), &home).is_none());
    }
}
