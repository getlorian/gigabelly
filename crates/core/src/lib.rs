//! GigaBelly engine. No UI, no network, no telemetry.
//!
//! Cleanup goes through a plan: [`diet`] builds it from the selection, and
//! [`guard`] re-checks every path right before it is moved to the trash.

pub mod apps;
pub mod arrived;
pub mod balance;
pub mod cache;
pub mod cloud;
pub mod diet;
pub mod disks;
pub mod dupes;
pub mod erase;
pub mod explorer;
pub mod folders;
pub mod guard;
pub mod forgotten;
pub mod health;
pub mod startup;
pub mod history;
pub mod kind;
#[cfg(target_os = "macos")]
pub mod pages;
pub mod power;
pub mod programs;
pub mod recycle;
pub mod refill;
pub mod relocate;
pub mod report;
pub mod room;
pub mod rules;
pub mod running;
pub mod scan;
pub mod sensitive;
pub mod similar;
pub mod stores;
pub mod trash;
pub mod tree;
pub mod trouble;
pub mod undo;
pub mod unsent;

pub use kind::Kind;
pub use scan::{scan, Appetite, Progress, ScanOptions};
pub use tree::{NodeId, Tree};

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
