//! Duplicate finder: size, then first and last 16 KB, then full BLAKE3. Each
//! stage only reads files that matched in the previous one.

use crate::guard::{is_package, Guard};
use crate::tree::{Node, NodeId, Tree, F_SKIPPED, ROOT};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::HashMap;
use std::fs::File;
use std::hash::Hash;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

const EDGE: u64 = 16 * 1024;

#[derive(Clone, Debug, Serialize)]
pub struct CloneGroup {
    /// Exact length in bytes of each copy. For similar photos, of the first one.
    pub size: u64,
    /// Duplicates: oldest first, so the first is most likely the original.
    /// Similar photos: highest resolution first.
    pub files: Vec<NodeId>,
    /// Bytes freed by removing all copies but one.
    pub waste: u64,
}

#[derive(Default)]
pub struct DupeProgress {
    pub stage: AtomicU64,
    pub done: AtomicU64,
    pub total: AtomicU64,
    pub cancel: AtomicBool,
}

struct Candidate {
    id: NodeId,
    len: u64,
}

pub fn find(tree: &Tree, guard: &Guard, min_size: u64, threads: usize, p: &DupeProgress) -> Vec<CloneGroup> {
    let mut nodes: Vec<NodeId> = Vec::new();
    tree.walk(ROOT, &mut |id, n: &Node| {
        if n.is_dir() {
            let name = tree.name(id);
            // Duplicates in these folders are required by the software.
            return id == ROOT
                || !(n.flags & F_SKIPPED != 0
                    || is_package(name)
                    || matches!(name, "node_modules" | ".git" | ".Trash" | "$Recycle.Bin"));
        }
        if n.is_plain_file() && n.size >= min_size {
            nodes.push(id);
        }
        true
    });
    let Ok(pool) = rayon::ThreadPoolBuilder::new().num_threads(threads).build() else { return vec![] };
    pool.install(|| {
        let files: Vec<Candidate> = nodes
            .into_par_iter()
            .filter(|_| !p.cancel.load(Relaxed))
            .filter_map(|id| {
                let path = tree.path(id);
                guard.check_location(&path).ok()?;
                let m = std::fs::symlink_metadata(path).ok()?;
                (m.is_file() && m.len() >= min_size).then_some(Candidate { id, len: m.len() })
            })
            .collect();
        let groups = regroup(vec![files], |c| Some(c.len));

        p.stage.store(1, Relaxed);
        p.total.store(groups.iter().map(|g| g.len() as u64).sum(), Relaxed);
        let groups = regroup(groups, |c| {
            let r = hash_edges(&tree.path(c.id), c.len, p).ok();
            p.done.fetch_add(1, Relaxed);
            r
        });

        p.stage.store(2, Relaxed);
        p.done.store(0, Relaxed);
        p.total.store(groups.iter().flatten().map(|c| c.len).sum(), Relaxed);
        let groups = regroup(groups, |c| hash_all(&tree.path(c.id), c.len, p).ok());

        let mut out: Vec<CloneGroup> = groups
            .into_iter()
            .filter_map(|mut g| {
                let size = g[0].len;
                g.sort_by_key(|c| (tree.node(c.id).mtime, c.id));
                // APFS copy-on-write clones share their blocks. Removing one frees
                // nothing, so clones count as a single copy.
                let mut stored: Vec<Option<u64>> = g.iter().map(|c| clone_id(&tree.path(c.id))).collect();
                stored.sort_unstable();
                stored.dedup_by(|a, b| a.is_some() && a == b);
                let copies = stored.len() as u64;
                (copies > 1).then(|| CloneGroup {
                    size,
                    waste: size * (copies - 1),
                    files: g.into_iter().map(|c| c.id).collect(),
                })
            })
            .collect();
        out.sort_by_key(|g| std::cmp::Reverse(g.waste));
        if p.cancel.load(Relaxed) { vec![] } else { out }
    })
}

/// Splits every group by a new key, dropping singletons and unreadable files.
fn regroup<K: Hash + Eq + Send>(groups: Vec<Vec<Candidate>>, key: impl Fn(&Candidate) -> Option<K> + Sync) -> Vec<Vec<Candidate>> {
    let keyed: Vec<((usize, K), Candidate)> = groups
        .into_iter()
        .enumerate()
        .flat_map(|(i, g)| g.into_iter().map(move |c| (i, c)))
        .collect::<Vec<_>>()
        .into_par_iter()
        .filter_map(|(i, c)| key(&c).map(|k| ((i, k), c)))
        .collect();
    let mut map: HashMap<(usize, K), Vec<Candidate>> = HashMap::new();
    for (k, c) in keyed {
        map.entry(k).or_default().push(c);
    }
    map.into_values().filter(|g| g.len() > 1).collect()
}

fn cancelled() -> io::Error {
    io::ErrorKind::Interrupted.into()
}

fn hash_edges(path: &Path, len: u64, p: &DupeProgress) -> io::Result<[u8; 32]> {
    if p.cancel.load(Relaxed) {
        return Err(cancelled());
    }
    let mut f = File::open(path)?;
    let mut h = blake3::Hasher::new();
    let mut buf = Vec::with_capacity(EDGE as usize);
    (&mut f).take(EDGE).read_to_end(&mut buf)?;
    h.update(&buf);
    if len > EDGE {
        f.seek(SeekFrom::Start(len.saturating_sub(EDGE).max(EDGE)))?;
        buf.clear();
        f.take(EDGE).read_to_end(&mut buf)?;
        h.update(&buf);
    }
    Ok(*h.finalize().as_bytes())
}

fn hash_all(path: &Path, len: u64, p: &DupeProgress) -> io::Result<[u8; 32]> {
    let mut f = File::open(path)?;
    let mut h = blake3::Hasher::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut read = 0;
    loop {
        if p.cancel.load(Relaxed) {
            return Err(cancelled());
        }
        match f.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                h.update(&buf[..n]);
                read += n as u64;
                p.done.fetch_add(n as u64, Relaxed);
            }
            // Retry on EINTR. Cancellation returns above and is never retried.
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    if read != len {
        return Err(io::Error::other("file changed while reading"));
    }
    Ok(*h.finalize().as_bytes())
}

#[cfg(target_os = "macos")]
fn clone_id(path: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    const ATTR_CMNEXT_CLONEID: u32 = 0x0000_0100;
    const FSOPT_NOFOLLOW: u32 = 0x1;
    const FSOPT_ATTR_CMN_EXTENDED: u32 = 0x20;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: attrlist is plain data; the buffer length passed is its real size.
    unsafe {
        let mut al: libc::attrlist = std::mem::zeroed();
        al.bitmapcount = 5;
        al.forkattr = ATTR_CMNEXT_CLONEID;
        let mut buf = [0u32; 3]; // length, then the u64 id
        let rc = libc::getattrlist(
            c.as_ptr(), (&raw mut al).cast(), buf.as_mut_ptr().cast(), 12,
            (FSOPT_NOFOLLOW | FSOPT_ATTR_CMN_EXTENDED) as _,
        );
        let id = u64::from(buf[1]) | u64::from(buf[2]) << 32;
        (rc == 0 && buf[0] == 12 && id != 0).then_some(id)
    }
}
#[cfg(not(target_os = "macos"))]
fn clone_id(_: &Path) -> Option<u64> {
    None
}
