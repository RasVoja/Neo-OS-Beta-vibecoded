//! TLSF, the Two-Level Segregated Fit allocator, step 777 (docs/MORPHOS.md,
//! S1): memory for the real-time paths of the Fortress (sound clips,
//! drivers, the compositor) where an allocation must take the same short
//! time every time. Every request is answered in a fixed number of steps
//! (two bitmap lookups and a split), never by walking a list, and a freed
//! block is merged with its neighbours at once, so the pool does not
//! crumble. The ordinary kernel heap (`heap.rs`) stays for everything else.
//!
//! A pool is one piece of memory; blocks carry a 16-byte header (size with
//! two flag bits, the offset of the block before) and free blocks keep
//! their list links where the data would go. Sizes fall into 16 second
//! level classes per power of two.
//!
//! Inspired by: TLSF (Miguel Masmano, Ismael Ripoll, Alfons Crespo, 2004),
//! the MorphOS kernel's TLSF memory pools (MorphOS 3.x, to be checked).

use crate::sync::SpinLock;

const HEADER: usize = 16;
const ALIGN: usize = 16;
const MIN_BLOCK: usize = 32;
const SL_LOG: u32 = 4;
const SL: usize = 1 << SL_LOG;
/// First-level classes: up to 2^(FL + 7) bytes per block.
const FL: usize = 24;
const NONE: u32 = u32::MAX;
const FREE: u32 = 1;
const PREV_FREE: u32 = 2;

pub struct Tlsf {
    base: *mut u8,
    len: usize,
    fl_bits: u32,
    sl_bits: [u32; FL],
    heads: [[u32; SL]; FL],
    pub used: usize,
    /// List steps (inserts, removes, a second bitmap look) since the
    /// last reset: the CI timing test checks that an allocation and a
    /// free take a fixed few, whatever the pool holds (step 777).
    pub steps: u32,
}

unsafe impl Send for Tlsf {}

/// Class of a block size (rounded down): (first level, second level).
fn mapping(size: usize) -> (usize, usize) {
    if size < 256 {
        (0, size / ALIGN)
    } else {
        let msb = usize::BITS - 1 - size.leading_zeros();
        ((msb - 7) as usize, (size >> (msb - SL_LOG)) & (SL - 1))
    }
}

/// Size rounded up to the start of the next class, so any block found
/// there is big enough.
fn round_up(size: usize) -> usize {
    if size < 256 {
        size
    } else {
        let msb = usize::BITS - 1 - size.leading_zeros();
        size + (1 << (msb - SL_LOG)) - 1
    }
}

impl Tlsf {
    pub const fn empty() -> Tlsf {
        Tlsf {
            base: core::ptr::null_mut(),
            len: 0,
            fl_bits: 0,
            sl_bits: [0; FL],
            heads: [[NONE; SL]; FL],
            used: 0,
            steps: 0,
        }
    }

    /// Makes a pool of `len` bytes at `base` (16-byte aligned).
    ///
    /// # Safety
    /// The memory is the pool's alone for as long as it is used.
    pub unsafe fn init(&mut self, base: *mut u8, len: usize) {
        self.fl_bits = 0;
        self.sl_bits = [0; FL];
        self.heads = [[NONE; SL]; FL];
        self.used = 0;
        self.base = base;
        // A last zero-size "used" header ends the pool, so merging stops.
        self.len = (len & !(ALIGN - 1)).min(u32::MAX as usize);
        let first = self.len - HEADER;
        self.set_size(0, first as u32, FREE);
        self.set_prev(0, NONE);
        self.set_size(first as u32, 0, PREV_FREE);
        self.set_prev(first as u32, 0);
        self.insert(0);
    }

    fn word(&self, at: u32, k: usize) -> u32 {
        unsafe { (self.base.add(at as usize + 4 * k) as *const u32).read() }
    }
    fn set_word(&mut self, at: u32, k: usize, v: u32) {
        unsafe { (self.base.add(at as usize + 4 * k) as *mut u32).write(v) }
    }
    fn size(&self, b: u32) -> usize {
        (self.word(b, 0) & !3) as usize
    }
    fn flags(&self, b: u32) -> u32 {
        self.word(b, 0) & 3
    }
    fn set_size(&mut self, b: u32, size: u32, flags: u32) {
        self.set_word(b, 0, size | flags);
    }
    fn set_flags(&mut self, b: u32, flags: u32) {
        let s = self.word(b, 0) & !3;
        self.set_word(b, 0, s | flags);
    }
    fn prev(&self, b: u32) -> u32 {
        self.word(b, 1)
    }
    fn set_prev(&mut self, b: u32, p: u32) {
        self.set_word(b, 1, p);
    }
    fn next_free(&self, b: u32) -> u32 {
        self.word(b, 4)
    }
    fn prev_free(&self, b: u32) -> u32 {
        self.word(b, 5)
    }
    fn next_phys(&self, b: u32) -> u32 {
        b + self.size(b) as u32
    }

    fn insert(&mut self, b: u32) {
        self.steps += 1;
        let (f, s) = mapping(self.size(b));
        let head = self.heads[f][s];
        self.set_word(b, 4, head);
        self.set_word(b, 5, NONE);
        if head != NONE {
            self.set_word(head, 5, b);
        }
        self.heads[f][s] = b;
        self.fl_bits |= 1 << f;
        self.sl_bits[f] |= 1 << s;
    }

    fn remove(&mut self, b: u32) {
        self.steps += 1;
        let (f, s) = mapping(self.size(b));
        let (n, p) = (self.next_free(b), self.prev_free(b));
        if n != NONE {
            self.set_word(n, 5, p);
        }
        if p != NONE {
            self.set_word(p, 4, n);
        } else {
            self.heads[f][s] = n;
            if n == NONE {
                self.sl_bits[f] &= !(1 << s);
                if self.sl_bits[f] == 0 {
                    self.fl_bits &= !(1 << f);
                }
            }
        }
    }

    /// A free block of at least `size` bytes, found with two bitmaps.
    fn find(&mut self, size: usize) -> Option<u32> {
        let (mut f, s) = mapping(round_up(size));
        if f >= FL {
            return None;
        }
        let mut sl = self.sl_bits[f] & (!0u32 << s);
        if sl == 0 {
            self.steps += 1;
            let fl = self.fl_bits & (!0u32).checked_shl(f as u32 + 1).unwrap_or(0);
            if fl == 0 {
                return None;
            }
            f = fl.trailing_zeros() as usize;
            sl = self.sl_bits[f];
        }
        Some(self.heads[f][sl.trailing_zeros() as usize])
    }

    /// `bytes` of memory, 16-byte aligned, in constant time; None when the
    /// pool has no block that big.
    pub fn alloc(&mut self, bytes: usize) -> Option<*mut u8> {
        if self.base.is_null() || bytes == 0 {
            return None;
        }
        let need = (bytes + HEADER).next_multiple_of(ALIGN).max(MIN_BLOCK);
        let b = self.find(need)?;
        self.remove(b);
        let size = self.size(b);
        let flags = self.flags(b) & PREV_FREE;
        if size - need >= MIN_BLOCK {
            // Split: the rest stays free.
            let rest = b + need as u32;
            self.set_size(b, need as u32, flags);
            self.set_size(rest, (size - need) as u32, FREE);
            self.set_prev(rest, b);
            let after = self.next_phys(rest);
            self.set_prev(after, rest);
            self.insert(rest);
        } else {
            self.set_size(b, size as u32, flags);
            let after = self.next_phys(b);
            let f = self.flags(after) & !PREV_FREE;
            self.set_flags(after, f);
        }
        self.used += self.size(b);
        Some(unsafe { self.base.add(b as usize + HEADER) })
    }

    /// Gives a block back and merges it with free neighbours.
    ///
    /// # Safety
    /// `p` came from `alloc` of this pool and is not used after.
    pub unsafe fn free(&mut self, p: *mut u8) {
        let mut b = (p as usize - self.base as usize - HEADER) as u32;
        self.used -= self.size(b);
        let mut size = self.size(b);
        let mut flags = self.flags(b) & PREV_FREE;
        // The block after.
        let after = self.next_phys(b);
        if self.flags(after) & FREE != 0 {
            self.remove(after);
            size += self.size(after);
        }
        // The block before.
        if flags & PREV_FREE != 0 {
            let before = self.prev(b);
            self.remove(before);
            size += self.size(before);
            flags = self.flags(before) & PREV_FREE;
            b = before;
        }
        self.set_size(b, size as u32, FREE | flags);
        let after = self.next_phys(b);
        self.set_prev(after, b);
        let f = self.flags(after) | PREV_FREE;
        self.set_flags(after, f);
        self.insert(b);
    }

    /// The largest free block now (for tests and `MEM`).
    pub fn largest_free(&self) -> usize {
        if self.fl_bits == 0 {
            return 0;
        }
        let f = 31 - self.fl_bits.leading_zeros() as usize;
        let s = 31 - self.sl_bits[f].leading_zeros() as usize;
        let mut b = self.heads[f][s];
        let mut best = 0;
        while b != NONE {
            best = best.max(self.size(b));
            b = self.next_free(b);
        }
        best.saturating_sub(HEADER)
    }
}

/// The processor's cycle counter (the time stamp counter on x86_64, the
/// virtual counter on AArch64).
fn cycles() -> u64 {
    #[cfg(target_arch = "x86_64")]
    {
        crate::arch::rdtsc()
    }
    #[cfg(target_arch = "aarch64")]
    {
        let v: u64;
        unsafe { core::arch::asm!("mrs {}, cntvct_el0", out(reg) v) };
        v
    }
}

/// The real-time pool: 2 MiB, for sound clips first (`hda::play_clip`).
const POOL: usize = 2 << 20;
#[repr(align(16))]
struct Pool([u8; POOL]);
static mut POOL_MEM: Pool = Pool([0; POOL]);
static RT: SpinLock<Tlsf> = SpinLock::new(Tlsf::empty());

fn pool() -> crate::sync::Guard<'static, Tlsf> {
    let mut p = RT.lock();
    if p.base.is_null() {
        // Safe: the static is handed to the pool once, under the lock.
        unsafe { p.init(core::ptr::addr_of_mut!(POOL_MEM.0) as *mut u8, POOL) };
    }
    p
}

/// A buffer from the real-time pool, given back when it goes.
pub struct RtBuf {
    ptr: *mut u8,
    len: usize,
}

impl RtBuf {
    pub fn new(len: usize) -> Option<RtBuf> {
        let ptr = pool().alloc(len.max(1))?;
        unsafe { core::ptr::write_bytes(ptr, 0, len) };
        Some(RtBuf { ptr, len })
    }
    pub fn bytes(&mut self) -> &mut [u8] {
        unsafe { core::slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}

impl Drop for RtBuf {
    fn drop(&mut self) {
        unsafe { pool().free(self.ptr) };
    }
}

/// The boot self-test: thousands of allocations of mixed sizes in a
/// private pool, freed in a scrambled order; every block is written and
/// checked, the pool must be whole again, and the worst time of one
/// allocation is measured against the kernel heap's.
pub fn self_test() -> (bool, alloc::string::String) {
    const N: usize = 512;
    const LEN: usize = 1 << 20;
    let mut mem = alloc::vec![0u8; LEN + ALIGN];
    let start = mem.as_mut_ptr().align_offset(ALIGN);
    // On the heap: the kernel's stack is small.
    let mut t = alloc::boxed::Box::new(Tlsf::empty());
    unsafe { t.init(mem.as_mut_ptr().add(start), LEN) };
    let whole = t.largest_free();
    let mut seed = 0x9E37_79B9u32;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut blocks = alloc::vec![(0usize, 0usize); N];
    let mut worst_tlsf = 0u64;
    // Step 777, the timing test that runs in CI: cycles mean little in an
    // emulator, so the steps are counted; TLSF's promise is a fixed few.
    let (mut worst_alloc, mut worst_free) = (0u32, 0u32);
    let mut ok = true;
    for round in 0..8 {
        for (k, slot) in blocks.iter_mut().enumerate() {
            let size = 1 + (rnd() as usize % if k % 16 == 0 { 8192 } else { 512 });
            let t0 = cycles();
            t.steps = 0;
            let p = t.alloc(size);
            worst_tlsf = worst_tlsf.max(cycles().wrapping_sub(t0));
            worst_alloc = worst_alloc.max(t.steps);
            let Some(p) = p else {
                ok = false;
                break;
            };
            ok &= p as usize % ALIGN == 0;
            unsafe { core::ptr::write_bytes(p, (k + round) as u8, size) };
            *slot = (p as usize, size);
        }
        // Every block still holds its own bytes (no overlaps).
        for (k, &(p, size)) in blocks.iter().enumerate() {
            if p != 0 {
                let s = unsafe { core::slice::from_raw_parts(p as *const u8, size) };
                ok &= s.iter().all(|&b| b == (k + round) as u8);
            }
        }
        // Freed in a scrambled order.
        for i in 0..N {
            let j = (i * 197 + round * 31) % N;
            let (p, _) = blocks[j];
            if p != 0 {
                t.steps = 0;
                unsafe { t.free(p as *mut u8) };
                worst_free = worst_free.max(t.steps);
                blocks[j] = (0, 0);
            }
        }
        let _ = blocks.iter().all(|b| b.0 == 0);
    }
    ok &= t.used == 0 && t.largest_free() == whole;
    // An allocation: at most a second bitmap look, a remove, an insert;
    // a free: two removes (both neighbours merged) and an insert.
    let fixed = worst_alloc <= 3 && worst_free <= 3;
    ok &= fixed;
    // The kernel heap, the same sizes once, for comparison.
    let mut worst_heap = 0u64;
    let mut keep = alloc::vec::Vec::with_capacity(N);
    for k in 0..N {
        let size = 1 + (rnd() as usize % if k % 16 == 0 { 8192 } else { 512 });
        let t0 = cycles();
        let v = alloc::vec![0u8; size];
        worst_heap = worst_heap.max(cycles().wrapping_sub(t0));
        keep.push(v);
    }
    drop(keep);
    // The real-time pool itself: a sound clip's buffer and back.
    let rt = RtBuf::new(48_000 * 2).map(|mut b| {
        b.bytes()[0] = 1;
        b.len
    });
    ok &= rt == Some(96_000) && pool().used == 0;
    (
        ok,
        alloc::format!(
            "{} blocks x 8 rounds, pool whole again, worst allocation {} cycles (kernel heap {}), {} steps per allocation and {} per free at most ({}), 2 MiB real-time pool",
            N,
            worst_tlsf,
            worst_heap,
            worst_alloc,
            worst_free,
            if fixed { "constant time" } else { "NOT constant time" }
        ),
    )
}
