//! Two-step cleanup: build a plan the user can review, then execute exactly that
//! plan. The UI executes it with an unguessable token, not a list of paths.

use crate::sensitive::Sensitive;
use crate::dupes::CloneGroup;
use crate::guard::{in_use, Guard, Refusal, Stamp};
use crate::running::Running;
use crate::tree::{NodeId, Tree, ROOT};
use crate::undo::Moved;
use serde::Serialize;
use std::collections::HashSet;
use crate::kind::Kind;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize)]
pub struct PlanItem {
    /// Node in the scan, if any.
    pub id: Option<NodeId>,
    pub path: String,
    pub size: u64,
    pub files: u32,
    pub dir: bool,
    pub kind: Kind,
    /// The folder changed since the scan. `size` and `files` hold the new values.
    pub changed: bool,
    /// Sync service that would also remove it from other devices.
    pub cloud: Option<String>,
    /// Holds data that cannot be recreated, such as saved passwords.
    pub sensitive: Option<Sensitive>,
    /// Name of a password vault or wallet file found inside this folder.
    pub vault: Option<String>,
    /// Name of a git project in here with work that may exist nowhere else.
    pub unsent: Option<String>,
    /// Set for items found without a scan.
    #[serde(skip)]
    stamp: Option<Stamp>,
    /// Path of an item that must be removed before this one is.
    #[serde(skip)]
    after: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Blocked {
    pub path: String,
    pub reason: Refusal,
}
#[derive(Clone, Debug, Serialize)]
pub struct Plan {
    pub token: String,
    pub items: Vec<PlanItem>,
    pub blocked: Vec<Blocked>,
    pub total: u64,
    pub files: u64,
}
#[derive(Debug, Default, Serialize)]
pub struct Outcome {
    /// Number of items moved, whether or not they are in the scan.
    pub count: usize,
    pub moved: Vec<NodeId>,
    pub bytes: u64,
    pub files: u64,
    pub failed: Vec<Failure>,
    /// New locations of the moved items, used for undo.
    #[serde(skip)]
    pub trail: Vec<Moved>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Failure {
    pub path: String,
    pub error: String,
}

pub(crate) fn token() -> String {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("OS random source");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Returns the current size, file count and newest modification time of a folder.
pub type Measure<'a> = &'a dyn Fn(&Path) -> Option<(u64, u32, u32)>;

/// `measure` is passed when the scan is not fresh. Folders are then measured again,
/// because files may have been saved in them since.
pub fn plan(tree: &Tree, guard: &Guard, ids: &[NodeId], clones: Option<&[CloneGroup]>, measure: Option<Measure>) -> Plan {
    let mut ids: Vec<NodeId> = ids.iter().copied().filter(|&i| i != ROOT && tree.get(i).is_some()).collect();
    ids.sort_unstable();
    ids.dedup();
    // Parents sort before children: drop anything whose ancestor is also picked.
    let picked: HashSet<NodeId> = ids.iter().copied().collect();
    ids.retain(|&i| {
        let a = tree.ancestry(i);
        !a[..a.len() - 1].iter().any(|p| picked.contains(p))
    });

    // A copy also goes if a folder around it is picked.
    let goes = |f: NodeId| tree.ancestry(f).iter().any(|p| picked.contains(p));
    let mut spared: HashSet<NodeId> = HashSet::new();
    for g in clones.unwrap_or_default() {
        let survivor = g.files.iter().any(|&f| !goes(f) && still_there(tree, f));
        if !survivor {
            // Every copy is selected or missing. Keep the first one that was selected itself
            // and not as part of a folder, which would go anyway.
            spared.extend(g.files.iter().find(|&f| ids.binary_search(f).is_ok()));
        }
    }

    let running = Running::now();
    let mut plan = Plan { token: token(), items: vec![], blocked: vec![], total: 0, files: 0 };
    for id in ids {
        let check = if spared.contains(&id) { Err(Refusal::LastCopy) } else { idle(guard.check(tree, id), &running) };
        match check {
            Ok(path) => {
                let n = tree.node(id);
                let (mut size, mut files, mut changed) = (n.size, n.files, false);
                if let Some((s, f, newest)) = measure.filter(|_| n.is_dir()).and_then(|m| m(&path)) {
                    // Size is not compared: hard links into other folders can change it.
                    if f != n.files || newest > n.mtime {
                        (size, files, changed) = (s, f, true);
                    }
                }
                plan.total += size;
                plan.files += files as u64;
                plan.items.push(PlanItem {
                    id: Some(id), path: path.to_string_lossy().into_owned(), size, files, dir: n.is_dir(), kind: n.kind, changed, cloud: None, sensitive: None, vault: None, unsent: None,
                    stamp: None, after: None,
                });
            }
            Err(reason) => plan.blocked.push(Blocked { path: tree.path(id).to_string_lossy().into_owned(), reason }),
        }
    }
    plan.items.sort_by_key(|i| std::cmp::Reverse(i.size));
    plan
}

/// Refuses the cache of a running program.
fn idle(check: Result<PathBuf, Refusal>, running: &Running) -> Result<PathBuf, Refusal> {
    check.and_then(|p| if running.uses(&p) { Err(Refusal::Running) } else { Ok(p) })
}

/// An item to remove that does not come from the scanned tree.
pub struct Loose {
    pub path: PathBuf,
    pub size: u64,
    pub files: u32,
    pub stamp: Stamp,
    /// The app this item belongs to. It must not be running.
    pub app: Option<PathBuf>,
}

/// Preserves order: an app comes before its leftovers.
pub fn plan_loose(tree: Option<&Tree>, guard: &Guard, parts: &[Loose]) -> Plan {
    let mut plan = Plan { token: token(), items: vec![], blocked: vec![], total: 0, files: 0 };
    let picked: HashSet<&Path> = parts.iter().map(|p| p.path.as_path()).collect();
    for p in parts {
        let path = p.path.to_string_lossy().into_owned();
        let after = p.app.as_deref().filter(|a| *a != p.path && picked.contains(a));
        let busy = p.app.as_deref().is_some_and(in_use);
        match if busy { Err(Refusal::Running) } else { guard.check_path(&p.path, &p.stamp) } {
            Ok(()) => {
                plan.total += p.size;
                plan.files += p.files as u64;
                plan.items.push(PlanItem {
                    id: tree.and_then(|t| t.find(&p.path)).filter(|&i| i != ROOT),
                    size: p.size, files: p.files, dir: p.stamp.dir, kind: if p.stamp.dir { Kind::Folder } else { Kind::of_file(&path) }, path, changed: false, cloud: None, sensitive: None, vault: None, unsent: None,
                    stamp: Some(p.stamp.clone()), after: after.map(|a| a.to_string_lossy().into_owned()),
                });
            }
            Err(reason) => plan.blocked.push(Blocked { path, reason }),
        }
    }
    plan
}

/// Returns true if the file still exists on disk, unmodified.
fn still_there(tree: &Tree, id: NodeId) -> bool {
    if tree.is_gone(id) {
        return false;
    }
    std::fs::symlink_metadata(tree.path(id))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .is_some_and(|d| d.as_secs() as u32 == tree.node(id).mtime)
}

/// `progress` gets the number of items handled, the bytes moved so far and, if the item was
/// moved, where it is now.
pub fn execute(
    mut tree: Option<&mut Tree>, guard: &Guard, plan: &Plan,
    trash: impl Fn(&Path) -> std::io::Result<Option<PathBuf>>,
    mut progress: impl FnMut(usize, u64, Option<&Moved>),
) -> Outcome {
    let mut out = Outcome::default();
    let mut gone: HashSet<String> = HashSet::new();
    // Read again: a program may have been opened while the plan was on screen.
    let running = Running::now();
    for (i, item) in plan.items.iter().enumerate() {
        // App data is not a leftover while its app remains.
        if item.after.as_ref().is_some_and(|a| !gone.contains(a)) {
            out.failed.push(Failure { path: item.path.clone(), error: "app_stayed".into() });
            progress(i + 1, out.bytes, None);
            continue;
        }
        let check = match (&item.stamp, item.id, tree.as_deref()) {
            (Some(s), _, _) => guard.check_path(Path::new(&item.path), s).map(|_| PathBuf::from(&item.path)),
            (None, Some(id), Some(t)) => idle(guard.check(t, id), &running),
            _ => Err(Refusal::Gone),
        };
        let known = out.trail.len();
        match check.and_then(|p| Ok((Stamp::of(&p).map_err(|_| Refusal::Gone)?, p))) {
            Err(r) => out.failed.push(Failure { path: item.path.clone(), error: format!("{r:?}") }),
            Ok((stamp, path)) => match trash(&path) {
                Ok(to) => {
                    if let (Some(t), Some(id)) = (tree.as_deref_mut(), item.id) {
                        t.remove(id);
                        out.moved.push(id);
                    }
                    out.count += 1;
                    gone.insert(item.path.clone());
                    if let Some(to) = to {
                        let volume = crate::disks::volume(&to);
                        out.trail.push(Moved { from: path, to, stamp, size: item.size, files: item.files as u64, id: item.id, copy: None, volume });
                    }
                    out.bytes += item.size;
                    out.files += item.files as u64;
                }
                Err(e) => out.failed.push(Failure { path: item.path.clone(), error: crate::trouble::describe(&e) }),
            },
        }
        progress(i + 1, out.bytes, out.trail.get(known));
    }
    out
}
