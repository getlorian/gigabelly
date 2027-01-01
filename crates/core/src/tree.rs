use crate::kind::{Kind, KIND_COUNT};
use std::path::{Path, PathBuf};

pub type NodeId = u32;
pub const ROOT: NodeId = 0;

pub const F_DIR: u8 = 1;
pub const F_REMOVED: u8 = 2;
/// Listing this directory failed (usually permissions).
pub const F_DENIED: u8 = 4;
/// Symlink or other special file. Counted, never followed.
pub const F_SPECIAL: u8 = 8;
/// Another hard link to data that was already counted.
pub const F_HARDLINK: u8 = 16;
/// A directory on another volume, or one that is deliberately not entered.
pub const F_SKIPPED: u8 = 32;

/// 40 bytes. A four-million-file disk fits in roughly 250 MB including names.
#[derive(Clone, Copy, Debug)]
pub struct Node {
    /// Space actually taken on disk (for a directory: the whole subtree).
    pub size: u64,
    pub(crate) name_off: u32,
    pub parent: NodeId,
    pub child_start: NodeId,
    pub child_count: u32,
    /// Files in the subtree (1 for a file).
    pub files: u32,
    /// Last modified, Unix seconds.
    pub mtime: u32,
    pub(crate) name_len: u16,
    pub kind: Kind,
    pub flags: u8,
}

impl Node {
    pub fn is_dir(&self) -> bool {
        self.flags & F_DIR != 0
    }
    /// A directory whose contents are in the tree.
    pub fn is_listed(&self) -> bool {
        self.is_dir() && self.flags & (F_REMOVED | F_DENIED | F_SKIPPED) == 0
    }
    pub fn is_removed(&self) -> bool {
        self.flags & F_REMOVED != 0
    }
    pub fn is_plain_file(&self) -> bool {
        self.flags & (F_DIR | F_REMOVED | F_SPECIAL | F_HARDLINK) == 0
    }
}

#[derive(Clone, Debug, Default)]
pub struct Filter {
    pub text: String,
    pub kind: Option<Kind>,
    pub min_size: u64,
    /// Last changed before / since this time, Unix seconds.
    pub before: Option<u32>,
    pub after: Option<u32>,
}
impl Filter {
    fn narrows(&self) -> bool {
        self.kind.is_some() || self.min_size > 0 || self.before.is_some() || self.after.is_some()
    }
}

/// Normalizes a name for comparison, ignoring case and accents. macOS may store
/// "ş" as "s" plus a combining cedilla, and users may type "sisko" for "şişko".
pub fn fold(s: &str) -> std::borrow::Cow<'_, str> {
    use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};
    if s.is_ascii() {
        return if s.bytes().any(|b| b.is_ascii_uppercase()) { s.to_ascii_lowercase().into() } else { s.into() };
    }
    s.nfd().filter(|c| !is_combining_mark(*c)).flat_map(char::to_lowercase).map(|c| if c == 'ı' { 'i' } else { c }).collect::<String>().into()
}

/// What a scanner backend reports for one directory entry.
pub struct RawEntry {
    pub name: String,
    pub size: u64,
    pub mtime: u32,
    pub flags: u8,
}

/// Arena tree. Children of a directory are contiguous and always come after
/// their parent, so totals are one reverse pass and no node needs a Vec.
pub struct Tree {
    /// Bytes counted more than once, because copies on APFS share their data.
    pub shared: u64,
    /// Set for a scan of a whole disk or the home folder.
    pub balance: Option<crate::balance::Balance>,
    pub root_path: PathBuf,
    /// When the scan finished, Unix seconds. Also distinguishes scans.
    pub scanned_at: u64,
    /// Folders the user excluded from the scan.
    pub skipped: Vec<String>,
    pub(crate) nodes: Vec<Node>,
    pub(crate) names: String,
}

impl Tree {
    pub fn new(root_path: PathBuf) -> Self {
        let mut t = Tree { root_path, scanned_at: 0, skipped: vec![], shared: 0, balance: None, nodes: Vec::with_capacity(1 << 16), names: String::with_capacity(1 << 20) };
        let label = t.root_path.to_string_lossy().into_owned();
        t.push(ROOT, &RawEntry { name: label, size: 0, mtime: 0, flags: F_DIR });
        t
    }

    fn push(&mut self, parent: NodeId, e: &RawEntry) {
        let mut len = e.name.len().min(u16::MAX as usize);
        while !e.name.is_char_boundary(len) {
            len -= 1;
        }
        let name_off = self.names.len() as u32;
        self.names.push_str(&e.name[..len]);
        let dir = e.flags & F_DIR != 0;
        self.nodes.push(Node {
            size: e.size,
            name_off,
            parent,
            child_start: 0,
            child_count: 0,
            files: u32::from(!dir),
            mtime: e.mtime,
            name_len: len as u16,
            kind: if dir { Kind::Folder } else { Kind::of_file(&e.name) },
            flags: e.flags,
        });
    }

    /// Appends the children of `parent` and returns the id of the first one.
    /// Returns `None` when the 32-bit arenas are full; the caller then marks the
    /// directory as unread instead of corrupting offsets.
    pub fn add_children(&mut self, parent: NodeId, entries: &[RawEntry]) -> Option<NodeId> {
        let bytes: usize = entries.iter().map(|e| e.name.len()).sum();
        if self.nodes.len() + entries.len() >= u32::MAX as usize
            || self.names.len() + bytes >= u32::MAX as usize
        {
            return None;
        }
        let start = self.nodes.len() as NodeId;
        for e in entries {
            self.push(parent, e);
        }
        let p = &mut self.nodes[parent as usize];
        p.child_start = start;
        p.child_count = entries.len() as u32;
        Some(start)
    }

    pub fn set_flag(&mut self, id: NodeId, flag: u8) {
        self.nodes[id as usize].flags |= flag;
    }

    /// Rolls up sizes, file counts and newest modification times to the root.
    pub fn finish(&mut self) {
        for i in (1..self.nodes.len()).rev() {
            let n = self.nodes[i];
            let p = &mut self.nodes[n.parent as usize];
            p.size += n.size;
            p.files = p.files.saturating_add(n.files);
            p.mtime = p.mtime.max(n.mtime);
        }
        self.nodes.shrink_to_fit();
        self.names.shrink_to_fit();
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.len() <= 1
    }
    pub fn get(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id as usize)
    }
    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id as usize]
    }
    pub fn name(&self, id: NodeId) -> &str {
        let n = &self.nodes[id as usize];
        &self.names[n.name_off as usize..n.name_off as usize + n.name_len as usize]
    }
    pub fn iter(&self) -> impl Iterator<Item = (NodeId, &Node)> {
        self.nodes.iter().enumerate().map(|(i, n)| (i as NodeId, n))
    }

    pub fn children(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let n = &self.nodes[id as usize];
        (n.child_start..n.child_start + n.child_count).filter(|&c| !self.node(c).is_removed())
    }
    pub fn children_by_size(&self, id: NodeId) -> Vec<NodeId> {
        let mut v: Vec<_> = self.children(id).collect();
        v.sort_unstable_by_key(|&c| std::cmp::Reverse(self.node(c).size));
        v
    }
    pub fn child_named(&self, id: NodeId, name: &str) -> Option<NodeId> {
        self.children(id).find(|&c| self.name(c) == name)
    }

    /// Root first, `id` last.
    pub fn ancestry(&self, id: NodeId) -> Vec<NodeId> {
        let mut v = vec![id];
        let mut cur = id;
        while cur != ROOT {
            cur = self.node(cur).parent;
            v.push(cur);
        }
        v.reverse();
        v
    }
    pub fn path(&self, id: NodeId) -> PathBuf {
        let mut p = self.root_path.clone();
        for &a in &self.ancestry(id)[1..] {
            p.push(self.name(a));
        }
        p
    }
    pub fn find(&self, path: &Path) -> Option<NodeId> {
        let rel = path.strip_prefix(&self.root_path).ok()?;
        let mut cur = ROOT;
        for part in rel.components() {
            cur = self.child_named(cur, part.as_os_str().to_str()?)?;
        }
        Some(cur)
    }
    /// True when `id` or something above it was removed.
    pub fn is_gone(&self, id: NodeId) -> bool {
        self.ancestry(id).iter().any(|&a| self.node(a).is_removed())
    }
    pub fn is_within(&self, id: NodeId, ancestor: NodeId) -> bool {
        // Parents have smaller ids, so the climb can stop early.
        let mut cur = id;
        while cur > ancestor {
            cur = self.node(cur).parent;
        }
        cur == ancestor
    }

    /// Removes a node after it was moved to the trash.
    pub fn remove(&mut self, id: NodeId) {
        if id == ROOT || self.is_gone(id) {
            return;
        }
        let n = self.nodes[id as usize];
        self.nodes[id as usize].flags |= F_REMOVED;
        let mut cur = id;
        while cur != ROOT {
            cur = self.nodes[cur as usize].parent;
            let p = &mut self.nodes[cur as usize];
            p.size = p.size.saturating_sub(n.size);
            p.files = p.files.saturating_sub(n.files);
        }
    }

    /// Restores a node that was taken back out of the trash.
    pub fn restore(&mut self, id: NodeId) {
        let Some(n) = self.nodes.get(id as usize).copied().filter(|n| id != ROOT && n.is_removed()) else { return };
        self.nodes[id as usize].flags &= !F_REMOVED;
        let mut cur = id;
        while cur != ROOT {
            cur = self.nodes[cur as usize].parent;
            let p = &mut self.nodes[cur as usize];
            p.size += n.size;
            p.files = p.files.saturating_add(n.files);
        }
    }

    /// Visits `id` and the live nodes below it. Return false from `f` to not descend.
    pub fn walk(&self, id: NodeId, f: &mut impl FnMut(NodeId, &Node) -> bool) {
        let mut stack = vec![id];
        while let Some(i) = stack.pop() {
            let n = self.node(i);
            if f(i, n) && n.is_dir() {
                stack.extend(self.children(i));
            }
        }
    }

    pub fn by_kind(&self, id: NodeId) -> [(u64, u32); KIND_COUNT] {
        let mut out = [(0u64, 0u32); KIND_COUNT];
        self.walk(id, &mut |_, n| {
            if !n.is_dir() {
                let e = &mut out[n.kind as usize];
                e.0 += n.size;
                e.1 += 1;
            }
            true
        });
        out
    }

    /// A trash folder below the root. Lists of what could go leave its contents out.
    fn is_trash(&self, id: NodeId, n: &Node) -> bool {
        id != ROOT && n.is_dir() && crate::guard::is_trash(self.name(id))
    }

    /// Returns all nodes matching the filter, largest first. An empty filter matches nothing.
    /// What is in the trash is left out.
    pub fn search(&self, q: &Filter) -> Vec<NodeId> {
        let needle = fold(q.text.trim()).into_owned();
        let mut found = Vec::new();
        if needle.is_empty() && !q.narrows() {
            return found;
        }
        self.walk(ROOT, &mut |i, n| {
            // A child is never larger than its folder, so the subtree can be pruned.
            if n.size < q.min_size || self.is_trash(i, n) {
                return false;
            }
            // Date filters skip folders, whose date is only that of the newest item inside.
            let fits = i != ROOT
                && q.kind.is_none_or(|k| k == n.kind)
                && (q.before.is_none() && q.after.is_none()
                    || !n.is_dir()
                        && n.mtime > 86_400
                        && q.before.is_none_or(|t| n.mtime < t)
                        && q.after.is_none_or(|t| n.mtime >= t))
                && (needle.is_empty() || fold(self.name(i)).contains(&needle));
            if fits {
                found.push(i);
            }
            true
        });
        found.sort_unstable_by_key(|&i| (std::cmp::Reverse(self.node(i).size), i));
        found
    }

    /// Returns the largest plain files outside of the trash, largest first, using a bounded heap.
    pub fn biggest(&self, limit: usize, keep: impl Fn(NodeId, &Node) -> bool) -> Vec<NodeId> {
        use std::{cmp::Reverse, collections::BinaryHeap};
        let mut heap: BinaryHeap<Reverse<(u64, NodeId)>> = BinaryHeap::with_capacity(limit + 1);
        self.walk(ROOT, &mut |i, n| {
            if self.is_trash(i, n) {
                return false;
            }
            if n.is_plain_file() && n.size > 0 {
                let full = heap.len() >= limit;
                if (!full || heap.peek().is_some_and(|m| n.size > m.0 .0)) && keep(i, n) {
                    heap.push(Reverse((n.size, i)));
                    if full {
                        heap.pop();
                    }
                }
            }
            true
        });
        let mut v: Vec<_> = heap.into_iter().map(|r| r.0).collect();
        v.sort_unstable_by(|a, b| b.cmp(a));
        v.into_iter().map(|(_, i)| i).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn e(name: &str, size: u64, flags: u8) -> RawEntry {
        RawEntry { name: name.into(), size, mtime: 5, flags }
    }
    #[test]
    fn rolls_up_and_removes() {
        let mut t = Tree::new("/r".into());
        let s = t.add_children(0, &[e("d", 1, F_DIR), e("f", 10, 0)]).unwrap();
        let c = t.add_children(s, &[e("ş.mp4", 100, 0)]).unwrap();
        t.finish();
        assert_eq!((t.node(0).size, t.node(0).files), (111, 2));
        assert_eq!(t.path(c), PathBuf::from("/r/d/ş.mp4"));
        assert_eq!(t.find(Path::new("/r/d/ş.mp4")), Some(c));
        assert_eq!(t.biggest(1, |_, _| true), vec![c]);
        assert_eq!(t.search(&Filter { text: " S.MP".into(), ..Default::default() }), vec![c]);
        assert!(t.search(&Filter { text: "  ".into(), ..Default::default() }).is_empty());
        assert_eq!(t.search(&Filter { min_size: 50, kind: Some(Kind::Media), ..Default::default() }), vec![c]);
        assert_eq!(fold("s\u{327}İŞKO ılık"), "sisko ilik");
        assert!(t.is_within(c, s) && !t.is_within(s + 1, s));
        t.remove(s);
        t.remove(c); // Already removed with its parent: must not subtract twice.
        assert_eq!((t.node(0).size, t.node(0).files), (10, 1));
        t.restore(s);
        t.restore(s); // A second restore must not count twice.
        assert_eq!((t.node(0).size, t.node(0).files), (111, 2));
    }
    #[test]
    fn node_stays_small() {
        assert!(std::mem::size_of::<Node>() <= 40);
    }
}
