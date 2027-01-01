//! Moves files to another disk: copy, read the copy back, compare, and only then move
//! the original to the trash. The original is not touched if anything goes wrong.
//!
//! The copy is written into a `.part-` folder and gets its real name when it is
//! complete, so an interrupted copy is never mistaken for a finished one.

use crate::diet::{token, Blocked, Plan};
use crate::disks::Disk;
use crate::guard::{home, inside, is_machine, is_package, key, Refusal, Stamp};
use crate::trouble::named;
use crate::undo::rename_new;
use serde::{Deserialize, Serialize};
use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

/// Folder on the other disk that everything is moved into.
pub const FOLDER: &str = "GigaBelly";
const PART: &str = ".part-";
const CHUNK: usize = 1 << 20;
/// Space that stays free on the other disk.
const SPARE: u64 = 500_000_000;
/// Largest file on FAT32.
const FAT_MAX: u64 = u32::MAX as u64;

/// Where the copy of a moved item is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Copy {
    pub path: PathBuf,
    /// `Disk::id` and name of the disk.
    pub disk: String,
    pub name: String,
    bytes: u64,
    files: u64,
}
impl Copy {
    /// Whether the copy is still complete. False if its disk is not connected.
    pub fn there(&self) -> bool {
        list(&self.path).is_ok_and(|l| l.bytes >= self.bytes && l.files >= self.files)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum What {
    Dir,
    File,
    Link(PathBuf),
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    /// Path inside the item. Empty for the item itself.
    path: PathBuf,
    what: What,
    len: u64,
    /// Not compared for folders, which change when Finder looks at them.
    time: Option<std::time::SystemTime>,
}
/// Contents of an item, folders before what is in them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Listing {
    entries: Vec<Entry>,
    /// Logical size. Sparse files take less on disk, but maybe not on the other one.
    bytes: u64,
    files: u64,
    biggest: u64,
}

fn list(root: &Path) -> io::Result<Listing> {
    let mut out = Listing::default();
    let mut todo = vec![PathBuf::new()];
    while let Some(rel) = todo.pop() {
        let path = if rel.as_os_str().is_empty() { root.to_path_buf() } else { root.join(&rel) };
        let m = std::fs::symlink_metadata(&path)?;
        let kind = m.file_type();
        let what = if kind.is_symlink() {
            What::Link(std::fs::read_link(&path)?)
        } else if kind.is_dir() {
            What::Dir
        } else if kind.is_file() {
            What::File
        } else {
            return Err(named("no_copy", "a socket or device"));
        };
        if what != What::Dir && !copyable(&m) {
            return Err(named("no_copy", "not on this computer, or locked"));
        }
        if what == What::Dir {
            // Sorted, so that two listings can be compared.
            let mut names = std::fs::read_dir(&path)?.map(|e| e.map(|e| e.file_name())).collect::<io::Result<Vec<_>>>()?;
            // Finder can rewrite its view settings at any time, so a change in them is ignored.
            names.retain(|n| n != ".DS_Store");
            names.sort_unstable_by(|a, b| b.cmp(a));
            todo.extend(names.into_iter().map(|n| rel.join(n)));
        }
        let len = if what == What::File { m.len() } else { 0 };
        out.bytes += len;
        out.files += u64::from(what != What::Dir);
        out.biggest = out.biggest.max(len);
        let time = if what == What::File { m.modified().ok() } else { None };
        out.entries.push(Entry { path: rel, what, len, time });
    }
    Ok(out)
}

/// False for files that are only in the cloud and for locked ones.
fn copyable(m: &Metadata) -> bool {
    #[cfg(target_os = "macos")]
    {
        use std::os::macos::fs::MetadataExt;
        const DATALESS: u32 = 0x4000_0000;
        m.st_flags() & (DATALESS | libc::UF_IMMUTABLE | libc::SF_IMMUTABLE) == 0
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // OFFLINE, RECALL_ON_OPEN and RECALL_ON_DATA_ACCESS
        m.file_attributes() & (0x1000 | 0x4_0000 | 0x40_0000) == 0
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = m;
        true
    }
}

/// Whether moving from `from` to `to` frees space and can be trusted.
pub fn suitable(from: &Disk, to: &Disk) -> bool {
    let fs = |d: &Disk| d.fs.to_lowercase();
    // Volumes in one APFS container share their free space.
    let shared = fs(from) == "apfs" && fs(to) == "apfs" && from.total == to.total && from.free.abs_diff(to.free) <= from.total / 100;
    // Network drives confirm writes that have not reached a disk.
    let network = ["smbfs", "nfs", "afpfs", "webdav", "cifs"].contains(&fs(to).as_str()) || to.mount.starts_with("\\\\");
    from.mount != to.mount && !shared && !network && to.free > SPARE
}

#[derive(Clone, Debug, Serialize)]
pub struct Item {
    pub path: String,
    /// Bytes to copy.
    pub bytes: u64,
    /// Space it takes now.
    pub size: u64,
    pub files: u32,
    pub dir: bool,
    pub cloud: Option<String>,
    #[serde(skip)]
    pub stamp: Stamp,
    #[serde(skip)]
    listing: Listing,
}
#[derive(Clone, Debug, Serialize)]
pub struct Job {
    pub token: String,
    pub items: Vec<Item>,
    pub blocked: Vec<Blocked>,
    pub bytes: u64,
    pub size: u64,
    /// Fits on the other disk.
    pub fits: bool,
    pub disk: Disk,
}

/// Prepares a move. `plan` has already passed the checks for the trash.
pub fn prepare(plan: Plan, disk: &Disk) -> Job {
    let home = home().map(|h| key(&h));
    let fat = matches!(disk.fs.to_lowercase().as_str(), "msdos" | "fat32" | "fat" | "vfat");
    let mut job = Job { token: token(), items: vec![], blocked: plan.blocked, bytes: 0, size: 0, fits: false, disk: disk.clone() };
    for p in plan.items {
        let path = PathBuf::from(&p.path);
        let refuse = |r| Blocked { path: p.path.clone(), reason: r };
        if fixed(&path, home.as_deref()) {
            job.blocked.push(refuse(Refusal::Fixed));
            continue;
        }
        let (Ok(stamp), Ok(listing)) = (Stamp::of(&path), list(&path)) else {
            job.blocked.push(refuse(Refusal::NoCopy));
            continue;
        };
        if fat && listing.biggest > FAT_MAX {
            job.blocked.push(refuse(Refusal::TooBig));
            continue;
        }
        job.bytes += listing.bytes;
        job.size += p.size;
        job.items.push(Item { path: p.path, bytes: listing.bytes, size: p.size, files: p.files, dir: p.dir, cloud: p.cloud, stamp, listing });
    }
    job.fits = job.bytes.saturating_add(SPARE) <= disk.free;
    job
}

/// Programs look for these at their place: apps, libraries, app data and hidden folders.
fn fixed(path: &Path, home: Option<&str>) -> bool {
    let k = key(path);
    let within = |d: &str| home.is_some_and(|h| inside(&k, &format!("{h}{}{d}", std::path::MAIN_SEPARATOR)));
    let hidden = path.iter().any(|c| c.to_str().is_some_and(|c| c.starts_with('.')));
    let tool = path.file_name().is_some_and(|n| ["node_modules", "target", "build", "venv"].iter().any(|t| n == *t));
    hidden || tool || within("library") || within("appdata") || k.starts_with("/applications/") || path.iter().map(|c| c.to_string_lossy()).any(|c| is_package(&c) && !is_machine(&c))
}

#[derive(Default)]
pub struct Progress {
    /// Bytes read, each byte twice: once to copy it and once to check the copy.
    pub done: AtomicU64,
    pub cancel: AtomicBool,
}
impl Progress {
    fn add(&self, n: usize) -> io::Result<()> {
        self.done.fetch_add(n as u64, Relaxed);
        if self.cancel.load(Relaxed) { Err(io::ErrorKind::Interrupted.into()) } else { Ok(()) }
    }
}

/// Copies one item and verifies the copy. The caller moves the original
/// to the trash afterwards. `from` is the mount point of the disk the item is on.
pub fn copy(item: &Item, from: &str, disk: &Disk, p: &Progress) -> io::Result<Copy> {
    let source = Path::new(&item.path);
    if Stamp::of(source)? != item.stamp || list(source)? != item.listing {
        return Err(named("move_changed", "changed since it was chosen"));
    }
    let base = own_folder(Path::new(&disk.mount))?;
    let part = base.join(format!("{PART}{}", token()));
    std::fs::create_dir(&part)?;
    let result = fill(item, source, &part.join("copy"), p).and_then(|_| {
        // Written to while it was copied: the copy may be a mix of old and new.
        if Stamp::of(source)? != item.stamp || list(source)? != item.listing {
            return Err(named("move_changed", "changed during the copy"));
        }
        settle(&part.join("copy"), &base, &inner(source, from))
    });
    // Contains only an unfinished copy.
    let _ = std::fs::remove_dir_all(&part);
    let path = result?;
    Ok(Copy { path, disk: disk.id(), name: disk.name.clone(), bytes: item.listing.bytes, files: item.listing.files })
}

/// Removes copies that were cut off by a crash. Fails if the disk cannot be written to.
/// Must not be called during a move.
pub fn sweep(disk: &Disk) -> io::Result<()> {
    let base = own_folder(Path::new(&disk.mount))?;
    for e in std::fs::read_dir(&base)?.flatten() {
        if e.file_name().to_string_lossy().starts_with(PART) && e.file_type().is_ok_and(|t| t.is_dir()) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
    let probe = base.join(format!("{PART}{}", token()));
    std::fs::create_dir(&probe)?;
    std::fs::remove_dir(&probe)?;
    // Only succeeds if the folder is empty: the user may still change their mind.
    let _ = std::fs::remove_dir(&base);
    Ok(())
}

/// Creates our folder on the disk. A link there could lead anywhere, so it is refused.
fn own_folder(mount: &Path) -> io::Result<PathBuf> {
    let dir = mount.join(FOLDER);
    folder(&dir)?;
    Ok(dir)
}
fn folder(dir: &Path) -> io::Result<()> {
    match std::fs::create_dir(dir) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => Err(e),
        _ if std::fs::symlink_metadata(dir)?.is_dir() => Ok(()),
        _ => Err(named("not_folder", "a file or link is in the way")),
    }
}

/// Path below our folder: as it was in the home folder, or on its disk.
fn inner(source: &Path, from: &str) -> PathBuf {
    let rest = home().and_then(|h| source.strip_prefix(h).ok().map(Path::to_path_buf)).or_else(|| source.strip_prefix(from).ok().map(Path::to_path_buf));
    rest.filter(|r| r.components().all(|c| matches!(c, std::path::Component::Normal(_)))).unwrap_or_else(|| source.file_name().map(PathBuf::from).unwrap_or_default())
}

fn fill(item: &Item, source: &Path, copy: &Path, p: &Progress) -> io::Result<()> {
    let place = |root: &Path, rel: &Path| if rel.as_os_str().is_empty() { root.to_path_buf() } else { root.join(rel) };
    for e in &item.listing.entries {
        let (a, b) = (place(source, &e.path), place(copy, &e.path));
        match &e.what {
            // Fails if the name exists, which happens when two names differ only in case.
            What::Dir => std::fs::create_dir(&b)?,
            What::Link(to) => link(to, &a, &b)?,
            What::File => {
                let wrote = write(&a, &b, p)?;
                if read_back(&b, p)? != wrote {
                    return Err(named("move_differs", "the copy does not match"));
                }
            }
        }
    }
    // Last, because writing into a folder changes its date.
    for e in item.listing.entries.iter().rev().filter(|e| e.what == What::Dir) {
        dress_folder(&place(source, &e.path), &place(copy, &e.path));
    }
    Ok(())
}

fn write(from: &Path, to: &Path, p: &Progress) -> io::Result<blake3::Hash> {
    let mut a = open(from)?;
    let mut b = OpenOptions::new().write(true).create_new(true).open(to)?;
    let mut hash = blake3::Hasher::new();
    let mut buf = vec![0u8; CHUNK];
    let mut len = 0;
    loop {
        let n = a.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
        // Leaves holes in sparse files such as disk images.
        if n == CHUNK && buf.iter().all(|&x| x == 0) {
            b.seek(SeekFrom::Current(n as i64))?;
        } else {
            b.write_all(&buf[..n])?;
        }
        len += n as u64;
        p.add(n)?;
    }
    b.set_len(len)?;
    dress(&a, &b);
    if let Ok(t) = a.metadata()?.modified() {
        let _ = b.set_modified(t);
    }
    // On macOS this also flushes the cache of the disk itself.
    b.sync_all()?;
    Ok(hash.finalize())
}

fn read_back(path: &Path, p: &Progress) -> io::Result<blake3::Hash> {
    let mut f = open(path)?;
    // Bypasses the file cache, so that the data on the disk is verified.
    #[cfg(target_os = "macos")]
    {
        use std::os::fd::AsRawFd;
        // SAFETY: a valid descriptor and an integer argument. Failure is harmless.
        unsafe { libc::fcntl(f.as_raw_fd(), libc::F_NOCACHE, 1) };
    }
    let mut hash = blake3::Hasher::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            return Ok(hash.finalize());
        }
        hash.update(&buf[..n]);
        p.add(n)?;
    }
}

fn open(path: &Path) -> io::Result<File> {
    let mut o = OpenOptions::new();
    o.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut o, libc::O_NOFOLLOW);
    // Fails while another program has it open for writing.
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::share_mode(&mut o, 1);
    o.open(path)
}

#[cfg(unix)]
fn link(to: &Path, _: &Path, at: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(to, at)
}
#[cfg(windows)]
fn link(to: &Path, old: &Path, at: &Path) -> io::Result<()> {
    if old.is_dir() { std::os::windows::fs::symlink_dir(to, at) } else { std::os::windows::fs::symlink_file(to, at) }
}

/// Copies tags, comments and permissions. File systems without them ignore this.
#[cfg(target_os = "macos")]
fn dress(a: &File, b: &File) {
    use std::os::fd::AsRawFd;
    // SAFETY: two open files and no state object.
    unsafe { libc::fcopyfile(a.as_raw_fd(), b.as_raw_fd(), std::ptr::null_mut(), libc::COPYFILE_METADATA) };
}
#[cfg(not(target_os = "macos"))]
fn dress(a: &File, b: &File) {
    if let Ok(m) = a.metadata() {
        let _ = b.set_permissions(m.permissions());
    }
}

fn dress_folder(a: &Path, b: &Path) {
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::ffi::OsStrExt;
        let c = |p: &Path| std::ffi::CString::new(p.as_os_str().as_bytes());
        if let (Ok(a), Ok(b)) = (c(a), c(b)) {
            // SAFETY: two valid C strings and no state object. Permissions are left out:
            // a read-only folder could not be renamed.
            unsafe { libc::copyfile(a.as_ptr(), b.as_ptr(), std::ptr::null_mut(), libc::COPYFILE_XATTR | libc::COPYFILE_NOFOLLOW) };
        }
    }
    #[cfg(unix)]
    if let (Ok(t), Ok(f)) = (std::fs::metadata(a).and_then(|m| m.modified()), File::open(b)) {
        let _ = f.set_modified(t);
    }
    #[cfg(not(unix))]
    let _ = (a, b);
}

/// Gives a finished copy its name. Never replaces anything: a taken name gets a number.
fn settle(copy: &Path, base: &Path, inner: &Path) -> io::Result<PathBuf> {
    let mut dir = base.to_path_buf();
    for c in inner.parent().into_iter().flat_map(Path::components) {
        dir.push(c);
        folder(&dir)?;
    }
    let name = inner.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let (stem, end) = match (Path::new(name).file_stem(), Path::new(name).extension()) {
        (Some(s), Some(e)) if !copy.is_dir() => (s.to_string_lossy().into_owned(), format!(".{}", e.to_string_lossy())),
        _ => (name.to_string_lossy().into_owned(), String::new()),
    };
    for n in 1..1000 {
        let at = if n == 1 { dir.join(name) } else { dir.join(format!("{stem} ({n}){end}")) };
        if std::fs::symlink_metadata(&at).is_ok() {
            continue;
        }
        match rename_new(copy, &at) {
            Err(e) if crate::trouble::word(&e) == "undo_taken" => continue,
            r => r?,
        }
        // The new name must be on the disk before the original goes.
        #[cfg(unix)]
        File::open(&dir)?.sync_all()?;
        return Ok(at);
    }
    Err(named("undo_taken", "too many items of this name"))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::{diet, guard::Guard, scan, Appetite, ScanOptions};
    use std::fs;

    struct Set {
        _dir: tempfile::TempDir,
        root: PathBuf,
        disk: Disk,
    }
    fn set() -> Set {
        // The default name starts with a dot, and hidden folders are not moved.
        let dir = tempfile::Builder::new().prefix("move").tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        fs::create_dir_all(root.join("a/film/sub")).unwrap();
        fs::create_dir(root.join("b")).unwrap();
        fs::write(root.join("a/film/one.mov"), vec![7u8; 3_000_000]).unwrap();
        fs::write(root.join("a/film/sub/two.txt"), "two").unwrap();
        fs::write(root.join("a/film/empty"), "").unwrap();
        // A hole of 5 MB between two bytes.
        let f = File::create(root.join("a/film/disk.img")).unwrap();
        f.set_len(5 << 20).unwrap();
        (&f).write_all(b"x").unwrap();
        std::os::unix::fs::symlink("one.mov", root.join("a/film/link")).unwrap();
        let disk = Disk { name: "Other".into(), mount: root.join("b").to_string_lossy().into(), fs: "exfat".into(), total: 1 << 40, free: 1 << 39, used: 1 << 39, removable: true };
        Set { _dir: dir, root, disk }
    }
    fn job(s: &Set, what: &str) -> Job {
        let t = scan(&ScanOptions::new(s.root.join("a"), Appetite::Nibble), &Default::default()).unwrap();
        prepare(diet::plan(&t, &Guard::new(), &[t.find(&s.root.join(what)).unwrap()], None, None), &s.disk)
    }
    fn run(s: &Set, j: &Job) -> io::Result<Copy> {
        copy(&j.items[0], &s.root.join("a").to_string_lossy(), &s.disk, &Progress::default())
    }

    #[test]
    fn a_folder_arrives_complete() {
        let s = set();
        let j = job(&s, "a/film");
        assert!(j.fits && j.blocked.is_empty());
        let c = run(&s, &j).unwrap();
        assert_eq!(c.path, s.root.join("b/GigaBelly/film"));
        let bare = |l: Listing| l.entries.into_iter().map(|e| (e.path, e.what, e.len, e.time)).collect::<Vec<_>>();
        assert_eq!(bare(list(&c.path).unwrap()), bare(list(&s.root.join("a/film")).unwrap()));
        assert_eq!(fs::read(c.path.join("disk.img")).unwrap(), fs::read(s.root.join("a/film/disk.img")).unwrap());
        assert!(c.there());
        // Moving never removes the original by itself, and nothing unfinished stays behind.
        assert!(s.root.join("a/film/one.mov").exists());
        assert_eq!(fs::read_dir(s.root.join("b/GigaBelly")).unwrap().count(), 1);

        // The same name again: nothing is replaced.
        fs::write(c.path.join("sub/two.txt"), "mine").unwrap();
        assert_eq!(run(&s, &j).unwrap().path, s.root.join("b/GigaBelly/film (2)"));
        assert_eq!(fs::read_to_string(c.path.join("sub/two.txt")).unwrap(), "mine");
        fs::remove_file(c.path.join("one.mov")).unwrap();
        assert!(!c.there());
    }

    #[test]
    fn a_file_keeps_its_ending() {
        let s = set();
        let j = job(&s, "a/film/one.mov");
        assert_eq!(run(&s, &j).unwrap().path, s.root.join("b/GigaBelly/film/one.mov"));
        assert_eq!(run(&s, &j).unwrap().path, s.root.join("b/GigaBelly/film/one (2).mov"));
    }

    #[test]
    fn nothing_half_done() {
        let s = set();
        let j = job(&s, "a/film");
        let p = Progress::default();
        p.cancel.store(true, Relaxed);
        assert!(copy(&j.items[0], "/", &s.disk, &p).is_err());
        assert_eq!(fs::read_dir(s.root.join("b/GigaBelly")).unwrap().count(), 0);

        fs::write(s.root.join("a/film/sub/new.txt"), "new").unwrap();
        assert_eq!(crate::trouble::word(&run(&s, &j).unwrap_err()), "move_changed");
        assert_eq!(fs::read_dir(s.root.join("b/GigaBelly")).unwrap().count(), 0);

        // Cut off by a crash.
        fs::create_dir(s.root.join("b/GigaBelly/.part-x")).unwrap();
        fs::write(s.root.join("b/GigaBelly/mine.txt"), "").unwrap();
        sweep(&s.disk).unwrap();
        assert_eq!(fs::read_dir(s.root.join("b/GigaBelly")).unwrap().count(), 1);

        // A link in place of the folder leads somewhere else.
        fs::remove_dir_all(s.root.join("b/GigaBelly")).unwrap();
        std::os::unix::fs::symlink(s.root.join("a"), s.root.join("b/GigaBelly")).unwrap();
        assert!(run(&s, &job(&s, "a/film")).is_err());
    }

    #[test]
    fn what_cannot_be_moved() {
        let home = Some("/users/ada");
        for no in ["/Users/ada/Library/Caches/x", "/Users/ada/.lmstudio/models", "/Applications/X.app", "/Users/ada/Pictures/P.photoslibrary", "/Users/ada/dev/a/node_modules"] {
            assert!(fixed(Path::new(no), home), "{no}");
        }
        assert!(!fixed(Path::new("/Users/ada/Movies/Wedding"), home));

        let s = set();
        let _socket = std::os::unix::net::UnixListener::bind(s.root.join("a/s")).unwrap();
        fs::create_dir(s.root.join("a/odd")).unwrap();
        fs::rename(s.root.join("a/s"), s.root.join("a/odd/s")).unwrap();
        assert_eq!(job(&s, "a/odd").blocked[0].reason, Refusal::NoCopy);
        let big = File::create(s.root.join("a/big.iso")).unwrap();
        big.set_len(FAT_MAX + 1).unwrap();
        let fat = Set { disk: Disk { fs: "msdos".into(), ..s.disk.clone() }, root: s.root.clone(), _dir: tempfile::tempdir().unwrap() };
        assert_eq!(job(&fat, "a/big.iso").blocked[0].reason, Refusal::TooBig);
        let small = Set { disk: Disk { free: SPARE, ..s.disk.clone() }, root: s.root.clone(), _dir: tempfile::tempdir().unwrap() };
        assert!(!job(&small, "a/film").fits);
    }

    /// Needs a second disk: `BELLY_DISK=/Volumes/X cargo test -- --ignored to_another_disk`.
    #[test]
    #[ignore]
    fn to_another_disk() {
        let mount = std::env::var("BELLY_DISK").unwrap();
        let to = crate::disks::list().into_iter().find(|d| d.mount == mount).unwrap();
        let s = Set { disk: to, ..set() };
        std::process::Command::new("xattr").args(["-w", "com.example.note", "hi"]).arg(s.root.join("a/film/one.mov")).status().unwrap();
        sweep(&s.disk).unwrap();
        let j = job(&s, "a/film");
        let c = run(&s, &j).unwrap();
        assert!(c.there() && c.path.starts_with(&mount), "{c:?}");
        for f in ["one.mov", "disk.img", "sub/two.txt"] {
            assert_eq!(fs::read(c.path.join(f)).unwrap(), fs::read(s.root.join("a/film").join(f)).unwrap());
        }
        let time = |p: PathBuf| fs::metadata(p).unwrap().modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        assert!(time(c.path.join("one.mov")).abs_diff(time(s.root.join("a/film/one.mov"))) <= 2);
        fs::remove_dir_all(&c.path).unwrap();
        sweep(&s.disk).unwrap();
        assert!(!Path::new(&mount).join(FOLDER).exists());
    }

    #[test]
    fn which_disks() {
        let d = |mount: &str, fs: &str, total: u64, free: u64| Disk { name: String::new(), mount: mount.into(), fs: fs.into(), total, free, used: total - free, removable: false };
        let main = d("/", "apfs", 1000 << 30, 200 << 30);
        assert!(suitable(&main, &d("/Volumes/B", "exfat", 1000 << 30, 200 << 30)) && suitable(&main, &d("/Volumes/B", "apfs", 2000 << 30, 200 << 30)));
        for no in [main.clone(), d("/Volumes/Data", "apfs", 1000 << 30, 201 << 30), d("/Volumes/N", "smbfs", 1 << 40, 1 << 39), d("/Volumes/F", "exfat", 1 << 40, SPARE)] {
            assert!(!suitable(&main, &no), "{}", no.mount);
        }
    }
}
