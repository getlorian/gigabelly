use crate::guard::key;
use crate::tree::{NodeId, RawEntry, Tree, F_DENIED, F_DIR, F_SKIPPED, ROOT};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod portable;
#[cfg(target_os = "macos")]
use macos as backend;
#[cfg(not(target_os = "macos"))]
use portable as backend;

/// How much of the machine a scan may use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appetite {
    /// Two threads, for servers or to leave the machine free for other work.
    Nibble,
    #[default]
    Normal,
    /// All cores.
    Feast,
}

impl Appetite {
    pub fn threads(self) -> usize {
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        match self {
            Appetite::Nibble => 2.min(cores),
            Appetite::Normal => (cores / 2).clamp(2, 8),
            Appetite::Feast => cores,
        }
    }
}

pub struct ScanOptions {
    pub root: PathBuf,
    pub appetite: Appetite,
    /// Folders to leave out. The root itself is always scanned.
    pub skip: Vec<PathBuf>,
}
impl ScanOptions {
    pub fn new(root: impl Into<PathBuf>, appetite: Appetite) -> Self {
        ScanOptions { root: root.into(), appetite, skip: vec![] }
    }
}

/// Shared with the UI thread. Counters are atomics so polling does not slow the scan.
#[derive(Default)]
pub struct Progress {
    pub files: AtomicU64,
    pub dirs: AtomicU64,
    pub bytes: AtomicU64,
    pub denied: AtomicU64,
    pub cancel: AtomicBool,
    pub current: Mutex<String>,
}

struct Ctx<'a> {
    tree: Mutex<Tree>,
    progress: &'a Progress,
    volume: backend::Volume,
    skip: HashSet<String>,
}

pub fn scan(opts: &ScanOptions, progress: &Progress) -> io::Result<Tree> {
    let root = std::fs::canonicalize(&opts.root)?;
    let root = strip_verbatim(root);
    if !root.is_dir() {
        return Err(io::Error::new(io::ErrorKind::NotADirectory, "not a directory"));
    }
    let ctx = Ctx { tree: Mutex::new(Tree::new(root.clone())), progress, volume: backend::Volume::new(&root)?, skip: opts.skip.iter().map(|p| key(p)).collect() };
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(opts.appetite.threads())
        .thread_name(|i| format!("belly-scan-{i}"))
        .start_handler(|_| backend::prepare_thread())
        .build()
        .map_err(io::Error::other)?;
    pool.in_place_scope(|s| {
        let ctx = &ctx;
        s.spawn(move |s| visit(s, ctx, ROOT, root));
    });
    if progress.cancel.load(Relaxed) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
    }
    let mut tree = ctx.tree.into_inner().unwrap();
    tree.shared = ctx.volume.shared();
    tree.finish();
    tree.scanned_at = crate::now_secs();
    // Only skipped folders inside this root affect its size.
    let root = key(&tree.root_path);
    tree.skipped = ctx.skip.into_iter().filter(|s| *s != root && crate::guard::inside(s, &root)).collect();
    tree.skipped.sort_unstable();
    Ok(tree)
}

fn visit<'s>(s: &rayon::Scope<'s>, ctx: &'s Ctx<'s>, id: NodeId, path: PathBuf) {
    let p = ctx.progress;
    if p.cancel.load(Relaxed) {
        return;
    }
    if p.dirs.fetch_add(1, Relaxed).is_multiple_of(64) {
        if let Ok(mut c) = p.current.try_lock() {
            *c = path.to_string_lossy().into_owned();
        }
    }
    let mut entries: Vec<RawEntry> = Vec::new();
    let read = backend::list(&path, &ctx.volume, &mut entries);
    if !ctx.skip.is_empty() {
        for e in entries.iter_mut().filter(|e| e.flags & F_DIR != 0) {
            if ctx.skip.contains(&key(&path.join(&e.name))) {
                e.flags |= F_SKIPPED;
            }
        }
    }
    let (mut files, mut bytes) = (0, 0);
    for e in &entries {
        files += u64::from(e.flags & F_DIR == 0);
        bytes += e.size;
    }
    p.files.fetch_add(files, Relaxed);
    p.bytes.fetch_add(bytes, Relaxed);

    let start = {
        let mut tree = ctx.tree.lock().unwrap();
        let start = tree.add_children(id, &entries);
        // A partial listing keeps its entries but is marked as denied.
        if read.is_err() || start.is_none() {
            tree.set_flag(id, F_DENIED);
            p.denied.fetch_add(1, Relaxed);
        }
        start
    };
    let Some(start) = start else { return };
    for (i, e) in entries.iter().enumerate() {
        if e.flags & F_DIR != 0 && e.flags & F_SKIPPED == 0 {
            let child = path.join(&e.name);
            let cid = start + i as NodeId;
            s.spawn(move |s| visit(s, ctx, cid, child));
        }
    }
}

/// Returns `C:\x` instead of `\\?\C:\x`, which Explorer handles poorly and is
/// harder to read.
pub(crate) fn strip_verbatim(p: PathBuf) -> PathBuf {
    if cfg!(windows) {
        if let Some(s) = p.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
            if !s.starts_with("UNC\\") {
                return PathBuf::from(s);
            }
        }
    }
    p
}

/// Prevents scans, hashing and stat calls from downloading iCloud-only files.
pub fn dont_download_cloud_files() {
    backend::prepare_process();
}

pub fn is_scannable(p: &Path) -> bool {
    p.is_absolute() && p.is_dir()
}
