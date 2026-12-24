//! GigaBelly engine. No UI, no network, no telemetry.
//!
//! The one rule that matters: nothing in here deletes a path handed over by a
//! caller. Callers name nodes of a finished scan; [`diet`] turns them into a
//! plan, and [`guard`] re-checks every path right before it goes to the trash.

pub mod apps;
pub mod cache;
pub mod cloud;
pub mod diet;
pub mod disks;
pub mod dupes;
pub mod guard;
pub mod history;
pub mod kind;
pub mod power;
pub mod report;
pub mod rules;
pub mod scan;
pub mod similar;
pub mod trash;
pub mod tree;
pub mod trouble;
pub mod undo;

pub use kind::Kind;
pub use scan::{scan, Appetite, Progress, ScanOptions};
pub use tree::{NodeId, Tree};

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
