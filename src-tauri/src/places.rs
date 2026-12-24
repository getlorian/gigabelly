//! Saved scans, one per scanned folder or disk, so that switching between disks
//! does not need a new scan.

use belly_core::{cache, disks::Disk, history::write_atomic, now_secs, Tree};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Number of scans kept. Each file holds the names of all scanned files.
const KEEP: usize = 5;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Place {
    /// `scanned_at` of the scan. Unique among saved scans.
    pub id: u64,
    pub root: PathBuf,
    pub size: u64,
    /// The disk is recognized by name and capacity, because mount points and drive
    /// letters are reused by other disks.
    disk: String,
    capacity: u64,
}

pub struct Places {
    dir: PathBuf,
    /// Most recently used last.
    list: Vec<Place>,
}

fn disk_at<'a>(root: &Path, disks: &'a [Disk]) -> Option<&'a Disk> {
    disks.iter().filter(|d| root.starts_with(&d.mount)).max_by_key(|d| d.mount.len())
}

impl Place {
    /// Returns true if the folder is there and on the same disk as during the scan.
    pub fn online(&self, disks: &[Disk]) -> bool {
        self.root.is_dir() && disk_at(&self.root, disks).is_none_or(|d| self.capacity == 0 || (d.total == self.capacity && d.name == self.disk))
    }
}

impl Places {
    /// `dir` is the data folder of the app.
    pub fn open(dir: &Path) -> Self {
        let list = std::fs::read(dir.join("scans.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Places { dir: dir.into(), list }
    }
    pub fn list(&self) -> &[Place] {
        &self.list
    }
    fn file(&self, id: u64) -> PathBuf {
        self.dir.join("scans").join(format!("{id}.bin"))
    }
    /// File of the single scan that versions before 0.11 kept.
    fn old_file(&self) -> PathBuf {
        self.dir.join("scan.bin")
    }

    /// Returns an id for a new scan: the current time, or later if that is taken.
    pub fn next_id(&self) -> u64 {
        self.list.iter().map(|p| p.id + 1).max().unwrap_or(0).max(now_secs())
    }

    /// Saves a scan and marks it as the most recently used one. It replaces an older
    /// scan of the same folder.
    pub fn save(&mut self, tree: &Tree, disks: &[Disk]) -> std::io::Result<()> {
        write_atomic(&self.file(tree.scanned_at), &cache::encode(tree)?)?;
        let disk = disk_at(&tree.root_path, disks);
        let place = Place {
            id: tree.scanned_at,
            root: tree.root_path.clone(),
            size: tree.node(belly_core::tree::ROOT).size,
            disk: disk.map(|d| d.name.clone()).unwrap_or_default(),
            capacity: disk.map_or(0, |d| d.total),
        };
        // The same path on another disk is another place.
        let same = |p: &Place| p.id == place.id || (p.root == place.root && p.disk == place.disk && p.capacity == place.capacity);
        let mut gone: Vec<u64> = self.list.iter().filter(|p| same(p) && p.id != place.id).map(|p| p.id).collect();
        self.list.retain(|p| !same(p));
        self.list.push(place);
        let extra = self.list.len().saturating_sub(KEEP);
        gone.extend(self.list.drain(..extra).map(|p| p.id));
        self.write()?;
        for id in gone {
            let _ = std::fs::remove_file(self.file(id));
        }
        let _ = std::fs::remove_file(self.old_file());
        Ok(())
    }
    /// Saves changes to a scan that is not the current one.
    pub fn rewrite(&self, tree: &Tree) -> std::io::Result<()> {
        write_atomic(&self.file(tree.scanned_at), &cache::encode(tree)?)
    }
    fn write(&self) -> std::io::Result<()> {
        write_atomic(&self.dir.join("scans.json"), &serde_json::to_vec(&self.list)?)
    }

    pub fn has(&self, id: u64) -> bool {
        self.list.iter().any(|p| p.id == id) && self.file(id).is_file()
    }
    pub fn load(&self, id: u64) -> Option<Tree> {
        cache::load(&self.file(id)).filter(|t| t.scanned_at == id)
    }
    /// The place that was scanned last, no matter which one is on screen.
    pub fn latest(&self) -> Option<&Place> {
        self.list.iter().max_by_key(|p| p.id)
    }
    /// Whether something on this disk has been scanned.
    pub fn knows(&self, d: &Disk) -> bool {
        self.list.iter().any(|p| p.disk == d.name && p.capacity == d.total)
    }
    /// Marks a scan as the most recently used one.
    pub fn touch(&mut self, id: u64) {
        if let Some(i) = self.list.iter().position(|p| p.id == id) {
            let p = self.list.remove(i);
            self.list.push(p);
            let _ = self.write();
        }
    }
    /// Loads the most recently used scan whose disk is connected.
    pub fn last(&self, disks: &[Disk]) -> Option<Tree> {
        let found = self.list.iter().rev().filter(|p| p.online(disks)).find_map(|p| self.load(p.id));
        found.or_else(|| self.list.is_empty().then(|| cache::load(&self.old_file()))?.filter(|t| t.root_path.is_dir()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn disk(name: &str, mount: &Path, total: u64) -> Disk {
        Disk { name: name.into(), mount: mount.to_string_lossy().into_owned(), fs: String::new(), total, free: 0, used: total, removable: true }
    }
    fn scan(root: &Path, id: u64) -> Tree {
        let mut t = belly_core::scan(&belly_core::ScanOptions::new(root, belly_core::Appetite::Nibble), &Default::default()).unwrap();
        t.scanned_at = id;
        t
    }

    #[test]
    fn one_scan_per_place() {
        let (data, d) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let mut p = Places::open(data.path());
        let dirs: Vec<PathBuf> = (0..7).map(|i| d.path().join(i.to_string())).collect();
        dirs.iter().for_each(|x| fs::create_dir(x).unwrap());
        p.save(&scan(&dirs[0], 1), &[]).unwrap();
        p.save(&scan(&dirs[0], 2), &[]).unwrap();
        assert_eq!(p.list().len(), 1);
        assert!(p.load(1).is_none() && p.load(2).is_some());
        for (i, x) in dirs.iter().enumerate().skip(1) {
            p.save(&scan(x, 10 + i as u64), &[]).unwrap();
        }
        assert_eq!(p.list().len(), KEEP);
        assert_eq!(fs::read_dir(data.path().join("scans")).unwrap().count(), KEEP);
        p.touch(12);
        let again = Places::open(data.path());
        assert_eq!(again.last(&[]).unwrap().scanned_at, 12);
        assert_eq!(again.latest().unwrap().id, 16);
        assert!(again.next_id() > 16);
    }

    #[test]
    fn another_disk_at_the_same_path_is_not_the_same_place() {
        let (data, d) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let mut p = Places::open(data.path());
        // The path as scans store it: links resolved, without the `\\?\` prefix of Windows.
        let mount = scan(d.path(), 1).root_path;
        let (a, b) = (disk("Photos", &mount, 500), disk("Photos", &mount, 900));
        p.save(&scan(d.path(), 5), std::slice::from_ref(&a)).unwrap();
        assert!(p.list()[0].online(std::slice::from_ref(&a)) && !p.list()[0].online(std::slice::from_ref(&b)));
        assert!(p.last(std::slice::from_ref(&b)).is_none());
        assert!(p.knows(&a) && !p.knows(&b));
        p.save(&scan(d.path(), 6), &[b]).unwrap();
        assert_eq!(p.list().len(), 2);
    }

    #[test]
    fn takes_over_the_old_file() {
        let (data, d) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        fs::write(data.path().join("scan.bin"), cache::encode(&scan(d.path(), 3)).unwrap()).unwrap();
        let mut p = Places::open(data.path());
        let t = p.last(&[]).unwrap();
        p.save(&t, &[]).unwrap();
        assert!(!data.path().join("scan.bin").exists());
        assert_eq!(p.last(&[]).unwrap().scanned_at, 3);
    }
}
