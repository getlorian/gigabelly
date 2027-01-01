//! Remembers which folders were cleaned, to tell which of them fill up again.

use crate::tree::{NodeId, Tree};
use crate::undo::Moved;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cleaned {
    pub path: PathBuf,
    /// Unix seconds.
    pub ts: u64,
    pub size: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Refill {
    /// Bytes that are there again.
    pub size: u64,
    /// Time of the last cleanup.
    pub since: u64,
}

const KEEP: usize = 500;
/// Smaller amounts are not worth a remark.
const MIN: u64 = 50_000_000;

pub fn read(json: &[u8]) -> Vec<Cleaned> {
    serde_json::from_slice(json).unwrap_or_default()
}

/// Adds the folders of a cleanup. Files are left out, because they rarely return.
pub fn add(all: &mut Vec<Cleaned>, trail: &[Moved], now: u64) {
    for m in trail.iter().filter(|m| m.stamp.dir && m.copy.is_none()) {
        all.retain(|c| c.path != m.from);
        all.push(Cleaned { path: m.from.clone(), ts: now, size: m.size });
    }
    let extra = all.len().saturating_sub(KEEP);
    all.drain(..extra);
}

/// Forgets folders that are back because the user restored them.
pub fn forget<'a>(all: &mut Vec<Cleaned>, restored: impl Iterator<Item = &'a Path>) {
    let paths: Vec<&Path> = restored.collect();
    all.retain(|c| !paths.contains(&c.path.as_path()));
}

/// What has come back among `items`. `None` if it is little compared to what was removed.
pub fn of(all: &[Cleaned], tree: &Tree, items: &[NodeId]) -> Option<Refill> {
    let (mut size, mut removed, mut since) = (0, 0, 0);
    // An older scan still shows the state before the cleanup.
    for c in all.iter().filter(|c| c.ts < tree.scanned_at) {
        if let Some(id) = tree.find(&c.path).filter(|id| items.contains(id)) {
            size += tree.node(id).size;
            removed += c.size;
            since = since.max(c.ts);
        }
    }
    (size >= MIN && size >= removed / 10).then_some(Refill { size, since })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guard::Stamp;

    #[test]
    fn folders_that_fill_up_again() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir(tmp.path().join("cache")).unwrap();
        std::fs::write(tmp.path().join("cache/a"), vec![1u8; MIN as usize + 1]).unwrap();
        let mut tree = crate::scan(&crate::ScanOptions::new(tmp.path(), crate::Appetite::Normal), &crate::Progress::default()).unwrap();
        tree.scanned_at = 100;
        // The scan may spell its root in another way.
        let root = tree.root_path.clone();
        let dir = root.join("cache");
        let id = tree.find(&dir).unwrap();
        let moved = |size| Moved { from: dir.clone(), to: root.join("t"), stamp: Stamp::of(&dir).unwrap(), size, files: 1, id: None, copy: None, volume: None };

        let mut all = vec![];
        add(&mut all, &[moved(MIN)], 40);
        add(&mut all, &[moved(MIN)], 50);
        assert_eq!(all.len(), 1);
        let r = of(&all, &tree, &[id]).unwrap();
        assert!(r.since == 50 && r.size > MIN);
        assert_eq!(of(&all, &tree, &[]), None);

        add(&mut all, &[moved(MIN * 100)], 60);
        assert_eq!(of(&all, &tree, &[id]), None, "little of it is back");
        add(&mut all, &[moved(MIN)], 100);
        assert_eq!(of(&all, &tree, &[id]), None, "scanned before the cleanup");
        forget(&mut all, [dir.as_path()].into_iter());
        assert!(all.is_empty());
    }
}
