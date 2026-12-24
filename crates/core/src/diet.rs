//! Cleanup in two steps: make a plan the user can read, then execute exactly
//! that plan. The UI holds only an unguessable token, never a list of paths.

use crate::dupes::CloneGroup;
use crate::guard::{in_use, Guard, Refusal, Stamp};
use crate::tree::{NodeId, Tree, ROOT};
use crate::undo::Moved;
use serde::Serialize;
use std::collections::HashSet;
use crate::kind::Kind;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize)]
pub struct PlanItem {
    /// Its place in the scan, if it has one.
    pub id: Option<NodeId>,
    pub path: String,
    pub size: u64,
    pub files: u32,
    pub dir: bool,
    pub kind: Kind,
    /// The folder is not what the scan saw. `size` and `files` are the new ones.
    pub changed: bool,
    /// The service that would remove it from other devices, too.
    pub cloud: Option<String>,
    /// Set for things found without a scan.
    #[serde(skip)]
    stamp: Option<Stamp>,
    /// Goes only if this one went, too.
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
    /// How many things went, with or without a place in the scan.
    pub count: usize,
    pub moved: Vec<NodeId>,
    pub bytes: u64,
    pub files: u64,
    pub failed: Vec<Failure>,
    /// Where everything is now, so it can come back.
    #[serde(skip)]
    pub trail: Vec<Moved>,
}
#[derive(Debug, Serialize)]
pub struct Failure {
    pub path: String,
    pub error: String,
}

fn token() -> String {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("OS random source");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// What is in a folder right now: size, files, newest change.
pub type Measure<'a> = &'a dyn Fn(&Path) -> Option<(u64, u32, u32)>;

/// `measure` is given when the scan is not fresh: folders are then looked at again,
/// because something may have been saved in them since.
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

    let mut spared: HashSet<NodeId> = HashSet::new();
    for g in clones.unwrap_or_default() {
        let survivor = g.files.iter().any(|&f| !picked.contains(&f) && still_there(tree, f));
        if !survivor {
            // Keep the first one the user would otherwise have wiped out.
            spared.extend(g.files.iter().find(|&&f| picked.contains(&f)));
        }
    }

    let mut plan = Plan { token: token(), items: vec![], blocked: vec![], total: 0, files: 0 };
    for id in ids {
        let check = if spared.contains(&id) { Err(Refusal::LastCopy) } else { guard.check(tree, id) };
        match check {
            Ok(path) => {
                let n = tree.node(id);
                let (mut size, mut files, mut changed) = (n.size, n.files, false);
                if let Some((s, f, newest)) = measure.filter(|_| n.is_dir()).and_then(|m| m(&path)) {
                    // Sizes alone may differ because of hard links into other folders.
                    if f != n.files || newest > n.mtime {
                        (size, files, changed) = (s, f, true);
                    }
                }
                plan.total += size;
                plan.files += files as u64;
                plan.items.push(PlanItem {
                    id: Some(id), path: path.to_string_lossy().into_owned(), size, files, dir: n.is_dir(), kind: n.kind, changed, cloud: None,
                    stamp: None, after: None,
                });
            }
            Err(reason) => plan.blocked.push(Blocked { path: tree.path(id).to_string_lossy().into_owned(), reason }),
        }
    }
    plan.items.sort_by_key(|i| std::cmp::Reverse(i.size));
    plan
}

/// One thing to remove that does not come from the scanned tree.
pub struct Loose {
    pub path: PathBuf,
    pub size: u64,
    pub files: u32,
    pub stamp: Stamp,
    /// The app this belongs to. It must not be running.
    pub app: Option<PathBuf>,
}

/// The order is kept: an app comes before its leftovers.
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
                    size: p.size, files: p.files, dir: p.stamp.dir, kind: if p.stamp.dir { Kind::Folder } else { Kind::of_file(&path) }, path, changed: false, cloud: None,
                    stamp: Some(p.stamp.clone()), after: after.map(|a| a.to_string_lossy().into_owned()),
                });
            }
            Err(reason) => plan.blocked.push(Blocked { path, reason }),
        }
    }
    plan
}

/// The surviving copy must really still be there, unmodified.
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

pub fn execute(
    mut tree: Option<&mut Tree>, guard: &Guard, plan: &Plan,
    trash: impl Fn(&Path) -> std::io::Result<Option<PathBuf>>,
    mut progress: impl FnMut(usize, u64),
) -> Outcome {
    let mut out = Outcome::default();
    let mut gone: HashSet<String> = HashSet::new();
    for (i, item) in plan.items.iter().enumerate() {
        // Without its app gone, an app's data is not a leftover.
        if item.after.as_ref().is_some_and(|a| !gone.contains(a)) {
            out.failed.push(Failure { path: item.path.clone(), error: "app_stayed".into() });
            progress(i + 1, out.bytes);
            continue;
        }
        let check = match (&item.stamp, item.id, tree.as_deref()) {
            (Some(s), _, _) => guard.check_path(Path::new(&item.path), s).map(|_| PathBuf::from(&item.path)),
            (None, Some(id), Some(t)) => guard.check(t, id),
            _ => Err(Refusal::Gone),
        };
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
                        out.trail.push(Moved { from: path, to, stamp, size: item.size, files: item.files as u64, id: item.id });
                    }
                    out.bytes += item.size;
                    out.files += item.files as u64;
                }
                Err(e) => out.failed.push(Failure { path: item.path.clone(), error: crate::trouble::describe(&e) }),
            },
        }
        progress(i + 1, out.bytes);
    }
    out
}
