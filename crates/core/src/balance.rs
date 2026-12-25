//! Explains why the files found by a scan do not add up to what is in use on the disk. The parts always add up: `found - shared + unseen - spare == used`.

use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Balance {
    /// Total size of the files in the scan.
    pub found: u64,
    /// Counted more than once in `found`: copies that share their data on the disk.
    pub shared: u64,
    /// In use, but not in the scan: places outside of the scanned folder, folders without
    /// permission or left out, snapshots and volumes of the system.
    pub unseen: u64,
    /// In use, but reported as free, because the system clears it when space runs low.
    pub spare: u64,
    /// In use, as shown to the user.
    pub used: u64,
}

impl Balance {
    /// `occupied` includes what the system reports as free but still has to clear.
    pub fn new(found: u64, shared: u64, used: u64, occupied: u64) -> Self {
        let occupied = occupied.max(used);
        let mut shared = shared.min(found);
        // Not all sharing can be detected: copies that were changed later still share a part,
        // and hard links are not recognized on Windows.
        shared += (found - shared).saturating_sub(occupied);
        Balance { found, shared, unseen: occupied - (found - shared), spare: occupied - used, used }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_add_up() {
        for (found, shared, used, occupied) in [(907, 138, 760, 812), (500, 0, 735, 735), (900, 10, 700, 720), (0, 5, 10, 0), (100, 0, 100, 100)] {
            let b = Balance::new(found, shared, used, occupied);
            assert_eq!(b.found - b.shared + b.unseen - b.spare, b.used, "{b:?}");
        }
        assert_eq!(Balance::new(907, 138, 760, 812), Balance { found: 907, shared: 138, unseen: 43, spare: 52, used: 760 });
        assert_eq!(Balance::new(900, 10, 700, 720).unseen, 0);
    }
}
