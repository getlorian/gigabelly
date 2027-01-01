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

/// Smallest change that is reported, in bytes.
const SMALL: u64 = 10_000_000;

/// Folder sizes as if the trash did not exist. Otherwise every cleanup would be reported as
/// growth of the trash.
fn without_trash(folders: &[(String, u64)]) -> HashMap<String, u64> {
    let trash = |p: &str| p.split(['/', '\\']).any(crate::guard::is_trash);
    let mut out: HashMap<String, u64> = folders.iter().filter(|(p, _)| !trash(p)).cloned().collect();
    for (path, size) in folders.iter().filter(|(p, _)| trash(p)) {
        let up = path.rfind(['/', '\\']).map_or("", |i| &path[..i]);
        // Only the trash folder itself counts, its size includes what is below it.
        if trash(up) {
            continue;
        }
        for (i, _) in path.match_indices(['/', '\\']) {
            if let Some(s) = out.get_mut(&path[..i]) {
                *s = s.saturating_sub(*size);
            }
        }
    }
    out
}

/// Where the difference comes from. Folders are named as precisely as possible, and no
/// change is listed twice: not for a folder and again for the one around it.
pub fn diff(old: &Snapshot, new: &Snapshot) -> Vec<Change> {
    let sizes = |s: &Snapshot| without_trash(&s.folders);
    let (before, after) = (sizes(old), sizes(new));
    // Only the largest folders are stored. One that is missing from a full list may have
    // been anything up to the smallest one in it.
    let floor = |s: &Snapshot| if s.folders.len() < FOLDERS { 0 } else { s.folders.iter().map(|f| f.1).min().unwrap_or(0) };
    let (low_old, low_new) = (floor(old), floor(new));
    let change = |p: &str| {
        let (b, a) = (before.get(p).copied(), after.get(p).copied());
        let (b, a) = (b.unwrap_or(low_old.min(a.unwrap_or(0))), a.unwrap_or(low_new.min(b.unwrap_or(0))));
        Change { path: p.to_string(), before: b, after: a }
    };
    let mut inside: HashMap<String, Vec<String>> = HashMap::new();
    let mut top = vec![];
    let all: std::collections::BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    for p in &all {
        let parent = p.rfind(['/', '\\']).map(|i| p[..i].to_string()).filter(|d| before.contains_key(d) || after.contains_key(d));
        match parent {
            Some(d) => inside.entry(d).or_default().push(p.to_string()),
            None => top.push(p.to_string()),
        }
    }
    let mut out = vec![];
    while let Some(p) = top.pop() {
        let c = change(&p);
        let own = c.after.abs_diff(c.before);
        let kids = inside.get(&p).cloned().unwrap_or_default();
        let explained: u64 = kids.iter().map(|k| change(k)).map(|k| k.after.abs_diff(k.before)).sum();
        if explained >= SMALL && explained >= own / 4 * 3 {
            top.extend(kids);
        } else if own >= SMALL {
            out.push(c);
        }
    }
    out.sort_by(|a, b| b.after.abs_diff(b.before).cmp(&a.after.abs_diff(a.before)).then_with(|| a.path.cmp(&b.path)));
    out.truncate(30);
    out
}

/// The scan to compare the last one of `scans` with: the newest that is about a week older,
/// so that frequent scans do not hide slow growth. Otherwise the oldest.
pub fn week_before<'a>(scans: &[&'a Snapshot]) -> Option<&'a Snapshot> {
    // Slightly less than a week, because automatic scans do not run on the minute.
    const WEEK: u64 = 6 * 86_400 + 12 * 3600;
    let (last, older) = scans.split_last()?;
    older.iter().rev().find(|s| s.ts + WEEK <= last.ts).or(older.first()).copied()
}

/// A short name for a folder, for messages: the app for a folder in the app data, else
/// the folder itself.
pub fn short_name(path: &str) -> String {
    const APP_DATA: &[&str] = &["Containers", "Group Containers", "Caches", "Application Support", "Local", "Roaming"];
    let parts: Vec<&str> = path.split(['/', '\\']).filter(|p| !p.is_empty()).collect();
    let app = parts.windows(3).find(|w| matches!(w[0], "Library" | "AppData") && APP_DATA.contains(&w[1])).map(|w| w[2]);
    let name = app.or(parts.last().copied()).unwrap_or(path);
    let id: Vec<&str> = name.split('.').collect();
    // "com.docker.docker" is Docker and "com.spotify.client" is Spotify.
    if id.len() < 3 || id.iter().any(|p| p.is_empty() || p.contains(' ')) {
        return name.to_string();
    }
    let last = id[id.len() - 1];
    let word = if crate::running::is_vague(last) { id[1] } else { last };
    let mut c = word.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_with_the_scan_of_last_week() {
        const DAY: u64 = 86_400;
        let scans: Vec<Snapshot> = [0, 20, 29, 35, 36]
            .iter()
            .map(|d| Snapshot { ts: d * DAY, root: "/".into(), total: 0, files: 0, disk_used: 0, skipped: vec![], disk: String::new(), folders: vec![] })
            .collect();
        let all: Vec<&Snapshot> = scans.iter().collect();
        let found = |s: &[&Snapshot]| week_before(s).map(|s| s.ts / DAY);
        assert_eq!(found(&all), Some(29));
        // Only recent scans: the oldest of them.
        assert_eq!(found(&all[3..]), Some(35));
        assert_eq!((found(&all[..1]), found(&[])), (None, None));
    }
}
