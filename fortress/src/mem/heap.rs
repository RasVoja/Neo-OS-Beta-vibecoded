//! Kernel heap: makes `alloc` (Box, Vec, String) work inside Fortress.
//!
//! A first-fit free list, kept sorted by address so that neighbouring free
//! blocks merge on release. Every block is a multiple of 16 bytes and
//! 16-byte aligned. The heap starts empty at `arch::HEAP_BASE` and grows by
//! mapping fresh frames, up to `MAX_HEAP`.
//!
//! Bedem (step 1174, English alias Mungwall): with `neo.mungwall` on the
//! kernel line (the boot menu's *Neo (debug)* entry), every block gets a
//! wall in front (its alignment, at least 16 bytes) and 16 bytes behind,
//! filled with `$BEDABEDA`; a new block is filled with `$ABADCAFE` and a
//! freed one with `$DEADBEEF`, so a read of memory not yet written or
//! already given back shows as these words. A wall written over is found
//! when the block is freed, counted and said in the log. The walls can
//! only be turned on while the heap is still empty (at the start), since
//! a block without walls must never be checked for them.
//! Inspired by: Mungwall (Ewout Walraven, Amiga, 1993).

use super::{frame, PAGE_SIZE};
use crate::sync::SpinLock;
use core::alloc::{GlobalAlloc, Layout};
use core::ptr::null_mut;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const MAX_HEAP: u64 = 256 * 1024 * 1024;
const UNIT: usize = 16;

struct FreeBlock {
    size: usize,
    next: *mut FreeBlock,
}

pub struct Heap {
    head: *mut FreeBlock,
    /// End of the mapped part of the heap.
    top: u64,
    free: usize,
}

unsafe impl Send for Heap {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub mapped: usize,
    pub free: usize,
    pub blocks: usize,
}

impl Heap {
    const fn new() -> Self {
        Heap { head: null_mut(), top: crate::arch::HEAP_BASE, free: 0 }
    }

    fn size_of(layout: &Layout) -> (usize, usize) {
        let size = layout.size().max(UNIT).next_multiple_of(UNIT);
        let align = layout.align().max(UNIT);
        (size, align)
    }

    /// Puts [addr, addr + size) on the free list, merging with neighbours.
    unsafe fn release(&mut self, addr: usize, size: usize) {
        self.free += size;
        let mut prev: *mut FreeBlock = null_mut();
        let mut cur = self.head;
        while !cur.is_null() && (cur as usize) < addr {
            prev = cur;
            cur = (*cur).next;
        }
        debug_assert!(cur.is_null() || addr + size <= cur as usize, "heap double free");

        let block = addr as *mut FreeBlock;
        block.write(FreeBlock { size, next: cur });
        // merge with the following block
        if !cur.is_null() && addr + size == cur as usize {
            (*block).size += (*cur).size;
            (*block).next = (*cur).next;
        }
        // link in, merging with the previous block
        if prev.is_null() {
            self.head = block;
        } else if prev as usize + (*prev).size == addr {
            (*prev).size += (*block).size;
            (*prev).next = (*block).next;
        } else {
            (*prev).next = block;
        }
    }

    unsafe fn take(&mut self, size: usize, align: usize) -> *mut u8 {
        let mut prev: *mut FreeBlock = null_mut();
        let mut cur = self.head;
        while !cur.is_null() {
            let start = cur as usize;
            let block_end = start + (*cur).size;
            let at = start.next_multiple_of(align);
            let end = at + size;
            if end <= block_end {
                let next = (*cur).next;
                let front = at - start; // 0 or a multiple of 16
                let back = block_end - end;
                // unlink cur, then give back the unused ends
                if prev.is_null() {
                    self.head = next;
                } else {
                    (*prev).next = next;
                }
                self.free -= (*cur).size;
                if front > 0 {
                    self.release(start, front);
                }
                if back > 0 {
                    self.release(end, back);
                }
                return at as *mut u8;
            }
            prev = cur;
            cur = (*cur).next;
        }
        null_mut()
    }

    /// Maps enough new pages for a block of `size` with `align`.
    unsafe fn grow(&mut self, size: usize, align: usize) -> bool {
        let want = (size + align) as u64;
        let pages = want.div_ceil(PAGE_SIZE).max(16); // at least 64 KiB at a time
        let base = crate::arch::HEAP_BASE;
        if self.top + pages * PAGE_SIZE > base + MAX_HEAP {
            return false;
        }
        let start = self.top;
        for _ in 0..pages {
            let Some(f) = frame::alloc() else { return false };
            crate::arch::map_kernel_page(self.top, f);
            self.top += PAGE_SIZE;
        }
        self.release(start as usize, (self.top - start) as usize);
        true
    }

    pub fn stats(&self) -> Stats {
        let mut blocks = 0;
        let mut cur = self.head;
        while !cur.is_null() {
            blocks += 1;
            cur = unsafe { (*cur).next };
        }
        Stats { mapped: (self.top - crate::arch::HEAP_BASE) as usize, free: self.free, blocks }
    }
}

/// Bedem: walls on, blocks walled so far, walls found broken.
static WALLS: AtomicBool = AtomicBool::new(false);
static WALLED: AtomicUsize = AtomicUsize::new(0);
static BROKEN: AtomicUsize = AtomicUsize::new(0);
const WALL: u32 = 0xBEDA_BEDA;
const FRESH: u32 = 0xABAD_CAFE;
const FREED: u32 = 0xDEAD_BEEF;
const BACK: usize = 16;

/// Fills `len` bytes at `p` with the 32-bit pattern, high byte first (so a
/// memory dump reads BE DA BE DA).
unsafe fn fill(p: *mut u8, len: usize, pattern: u32) {
    let b = pattern.to_be_bytes();
    for i in 0..len {
        p.add(i).write(b[i % 4]);
    }
}

unsafe fn whole(p: *const u8, len: usize) -> bool {
    let b = WALL.to_be_bytes();
    (0..len).all(|i| p.add(i).read() == b[i % 4])
}

/// Turns the walls on; only while nothing was taken from the heap yet.
pub fn walls_on() -> bool {
    let h = HEAP.0.lock();
    if h.top != crate::arch::HEAP_BASE {
        return false;
    }
    WALLS.store(true, Ordering::SeqCst);
    true
}

/// (on, blocks walled, walls broken).
pub fn walls() -> (bool, usize, usize) {
    (WALLS.load(Ordering::Relaxed), WALLED.load(Ordering::Relaxed), BROKEN.load(Ordering::Relaxed))
}

pub struct KernelHeap(SpinLock<Heap>);

unsafe impl GlobalAlloc for KernelHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let (size, align) = Heap::size_of(&layout);
        if WALLS.load(Ordering::Relaxed) {
            // SAFETY: the block is `align + size + BACK` bytes, taken whole
            // from the heap; the walls and the body lie inside it.
            let total = align + size + BACK;
            let mut h = self.0.lock();
            let mut p = h.take(total, align);
            if p.is_null() && h.grow(total, align) {
                p = h.take(total, align);
            }
            drop(h);
            if p.is_null() {
                return p;
            }
            fill(p, align, WALL);
            fill(p.add(align), size, FRESH);
            fill(p.add(align + size), BACK, WALL);
            WALLED.fetch_add(1, Ordering::Relaxed);
            return p.add(align);
        }
        let mut h = self.0.lock();
        let mut p = h.take(size, align);
        if p.is_null() && h.grow(size, align) {
            p = h.take(size, align);
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let (size, align) = Heap::size_of(&layout);
        if WALLS.load(Ordering::Relaxed) {
            // SAFETY: alloc gave out `ptr` = block + align for this layout,
            // so the block and its walls start `align` bytes before it.
            let base = ptr.sub(align);
            let front = whole(base, align);
            let back = whole(ptr.add(size), BACK);
            if !(front && back) {
                BROKEN.fetch_add(1, Ordering::Relaxed);
                crate::kprintln!(
                    "Bedem: the wall {} a heap block of {} bytes at {:#x} was written over",
                    if front { "behind" } else { "in front of" },
                    layout.size(),
                    ptr as usize
                );
            }
            fill(ptr, size, FREED);
            self.0.lock().release(base as usize, align + size + BACK);
            return;
        }
        self.0.lock().release(ptr as usize, size);
    }
}

#[global_allocator]
pub static HEAP: KernelHeap = KernelHeap(SpinLock::new(Heap::new()));

pub fn stats() -> Stats {
    HEAP.0.lock().stats()
}
