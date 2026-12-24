//! Allocator that returns large blocks to the system. The macOS allocator keeps freed
//! blocks of any size for reuse, and they continue to count as memory of the app.

use std::alloc::{GlobalAlloc, Layout, System};
use std::ptr::null_mut;

/// Smallest block that gets its own pages, in bytes.
const LARGE: usize = 1 << 20;

pub struct Pages;

/// Both sides decide by the layout, which is the same when a block is freed.
fn own(l: &Layout) -> bool {
    l.size() >= LARGE && l.align() <= 4096
}

// SAFETY: small blocks are left to the system allocator. Large ones are private
// mappings, which are page aligned, zeroed and at least as large as requested.
unsafe impl GlobalAlloc for Pages {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if !own(&l) {
            return System.alloc(l);
        }
        let p = libc::mmap(null_mut(), l.size(), libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANON, -1, 0);
        if p == libc::MAP_FAILED { null_mut() } else { p.cast() }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        if own(&l) { self.alloc(l) } else { System.alloc_zeroed(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if own(&l) {
            libc::munmap(p.cast(), l.size());
        } else {
            System.dealloc(p, l);
        }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        let new = Layout::from_size_align_unchecked(size, l.align());
        if !own(&l) && !own(&new) {
            return System.realloc(p, l, size);
        }
        let q = self.alloc(new);
        if !q.is_null() {
            std::ptr::copy_nonoverlapping(p, q, l.size().min(size));
            self.dealloc(p, l);
        }
        q
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocks_keep_their_content_across_the_limit() {
        // SAFETY: every block is freed with the layout it was last given.
        unsafe {
            let l = |n| Layout::from_size_align(n, 8).unwrap();
            let mut p = Pages.alloc_zeroed(l(100));
            *p.add(99) = 7;
            let mut was = 100;
            for n in [LARGE - 1, LARGE, 3 * LARGE + 5, LARGE, 100] {
                p = Pages.realloc(p, l(was), n);
                assert_eq!((*p, *p.add(99)), (0, 7));
                was = n;
            }
            Pages.dealloc(p, l(was));
            let big = Pages.alloc_zeroed(l(2 * LARGE));
            assert!((0..2 * LARGE).step_by(4097).all(|i| *big.add(i) == 0));
            Pages.dealloc(big, l(2 * LARGE));
        }
    }
}
