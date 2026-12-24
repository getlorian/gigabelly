use crate::tree::{NodeId, Tree, ROOT};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{self, Write};
use std::path::Path;

const KEEP: usize = 200;
const FOLDERS: usize = 200;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub ts: u64,
    pub root: String,
    pub total: u64,
    pub files: u64,
    /// Used bytes on the whole disk at scan time; 0 if unknown.
    #[serde(default)]
    pub disk_used: u64,
    /// Folders left out of this scan. Skipping a folder frees no space, so only
    /// scans with the same list are compared.
    #[serde(default)]
    pub skipped: Vec<String>,
    /// Tells apart disks that were mounted at the same path. Empty for the system disk,
    /// which is always the same, and in entries of older versions.
    #[serde(default)]
    pub disk: String,
    pub folders: Vec<(String, u64)>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Change {
    pub path: String,
    pub before: u64,
    pub after: u64,
}

impl Snapshot {
    pub fn take(tree: &Tree, ts: u64, disk_used: u64) -> Self {
        let mut folders: Vec<(NodeId, u64)> = Vec::new();
        let mut stack = vec![(ROOT, 0)];
        while let Some((id, depth)) = stack.pop() {
            for c in tree.children(id).filter(|&c| tree.node(c).is_dir()) {
                folders.push((c, tree.node(c).size));
                if depth < 4 {
                    stack.push((c, depth + 1));
                }
            }
        }
        folders.sort_unstable_by_key(|f| std::cmp::Reverse(f.1));
        folders.truncate(FOLDERS);
        let r = tree.node(ROOT);
        Snapshot {
            ts,
            root: tree.root_path.to_string_lossy().into_owned(),
            total: r.size,
            files: r.files as u64,
            disk_used,
            skipped: tree.skipped.clone(),
            disk: String::new(),
            folders: folders.into_iter().map(|(i, s)| (tree.path(i).to_string_lossy().into_owned(), s)).collect(),
        }
    }
}

impl Snapshot {
    pub fn comparable(&self, other: &Snapshot) -> bool {
        self.root == other.root && self.skipped == other.skipped && (self.disk == other.disk || self.disk.is_empty() || other.disk.is_empty())
    }
}

/// Compares only folders present in both snapshots. A missing folder may only
/// have dropped out of the stored largest folders.
pub fn diff(old: &Snapshot, new: &Snapshot) -> Vec<Change> {
    let before: HashMap<_, _> = old.folders.iter().map(|(p, s)| (p, *s)).collect();
    let mut v: Vec<Change> = new
        .folders
        .iter()
        .filter_map(|(p, after)| before.get(p).map(|b| Change { path: p.clone(), before: *b, after: *after }))
        .filter(|c| c.before != c.after)
        .collect();
    v.sort_by_key(|c| std::cmp::Reverse(c.after.abs_diff(c.before)));
    v.truncate(30);
    v
}

pub fn load(file: &Path) -> Vec<Snapshot> {
    std::fs::read(file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn append(file: &Path, snap: Snapshot) -> io::Result<()> {
    let mut all = load(file);
    all.push(snap);
    let extra = all.len().saturating_sub(KEEP);
    all.drain(..extra);
    write_atomic(file, &serde_json::to_vec(&all)?)
}

/// Writes to a temporary file and renames it, so a crash cannot leave a partial file.
pub fn write_atomic(file: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(d) = file.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = file.with_extension("tmp");
    // Remove the temporary file on failure so it does not take up space on a full disk.
    let write = || {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(data)?;
        // Without syncing, a power cut can keep the rename but lose the contents.
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, file)
    };
    write().inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}
