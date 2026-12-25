//! Picks what to remove to gain a given amount of space, least costly first.

use crate::arrived;
use crate::guard::Guard;
use crate::rules::{Finding, Menu, Risk};
use crate::running::Running;
use crate::tree::{NodeId, Tree};
use std::path::PathBuf;

/// Safe rules by what they cost the user, cheapest first. Rules that are not listed
/// come last.
const EFFORT: &[&str] = &["logs", "temp", "app_cache", "build_output", "xcode_derived", "pkg_cache", "pods", "node_modules"];

/// Smallest file worth asking about, and how long it must be unchanged, in seconds.
const BIG: u64 = 100_000_000;
const OLD: u64 = 2 * 31_557_600;

#[derive(Debug, Default)]
pub struct Room {
    /// Enough safe items to reach the target, or all of them.
    pub picked: Vec<Finding>,
    /// What only the user can decide on. Never picked for them.
    pub yours: Vec<Finding>,
    /// Safe items that cannot be moved at the moment: in use, or refused before.
    pub stuck: Vec<NodeId>,
    /// Size of `picked`.
    pub size: u64,
}

/// `refused` holds the items that could not be moved in an earlier cleanup.
pub fn make(tree: &Tree, guard: &Guard, found: Vec<Finding>, target: u64, running: &Running, refused: &[PathBuf], now: u64) -> Room {
    let mut stuck = vec![];
    let mut safe: Vec<(usize, &'static str, Menu, NodeId, u64)> = vec![];
    let mut yours = vec![];
    for f in found {
        match f.risk {
            Risk::Safe => {
                let effort = EFFORT.iter().position(|r| *r == f.rule).unwrap_or(EFFORT.len());
                for &i in &f.items {
                    let path = tree.path(i);
                    // Removed by something else since the scan.
                    if std::fs::symlink_metadata(&path).is_err() {
                        continue;
                    }
                    // These would stay where they are, so their space must not be promised.
                    if running.uses(&path) || running.within(&path) || refused.contains(&path) {
                        stuck.push(i);
                    } else {
                        safe.push((effort, f.rule, f.menu, i, tree.node(i).size));
                    }
                }
            }
            Risk::Careful => yours.push(f),
            Risk::Info => {}
        }
    }
    safe.sort_by_key(|s| (s.0, std::cmp::Reverse(s.4)));
    let mut size = 0;
    let mut chosen = vec![];
    for s in safe {
        if size >= target {
            break;
        }
        size += s.4;
        chosen.push(s);
    }
    // A big last item can make earlier ones unnecessary. The costly ones go first.
    let mut i = chosen.len();
    while i > 0 {
        i -= 1;
        if size - chosen[i].4 >= target {
            size -= chosen.remove(i).4;
        }
    }
    let mut picked: Vec<Finding> = vec![];
    for (_, rule, menu, id, bytes) in chosen {
        match picked.iter_mut().find(|f| f.rule == rule) {
            Some(f) => {
                f.size += bytes;
                f.items.push(id);
            }
            None => picked.push(Finding { rule, menu, risk: Risk::Safe, size: bytes, items: vec![id] }),
        }
    }
    let taken: Vec<NodeId> = yours.iter().chain(&picked).flat_map(|f| f.items.iter().copied()).collect();
    let old = tree.biggest(20, |i, n| {
        n.size >= BIG && n.mtime > 86_400 && now.saturating_sub(n.mtime.into()) > OLD
            && !tree.ancestry(i).iter().any(|a| taken.contains(a)) && guard.check_location(&tree.path(i)).is_ok() && arrived::settled(&tree.path(i), now)
    });
    if !old.is_empty() {
        yours.push(Finding { rule: "old_files", menu: Menu::Junk, risk: Risk::Careful, size: old.iter().map(|&i| tree.node(i).size).sum(), items: old });
    }
    yours.sort_by_key(|f| std::cmp::Reverse(f.size));
    stuck.sort_by_key(|&i| std::cmp::Reverse(tree.node(i).size));
    Room { picked, yours, stuck, size }
}
