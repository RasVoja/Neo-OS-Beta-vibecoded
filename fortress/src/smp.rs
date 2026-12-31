//! Every processor at work (step 124): the other processors are started
//! at boot and each gets a job queue of its own.
//!
//! A job is a function and a number. `parallel(n, f)` puts n jobs on the
//! queues, one after the other round the processors (the first processor
//! too), wakes the ones that got work with an interrupt and helps until
//! all are done. A processor whose queue is empty steals from the back of
//! another's queue (work stealing), so a long job on one processor does
//! not hold up the jobs queued behind it. With nothing to do a processor
//! halts until the next wake-up.
//!
//! Threads and programs still run on the first processor only: the
//! others run kernel jobs (no user mode, no thread switches there yet).
//! Since step 126 every processor has a block of its own
//! (`arch/x86_64/percpu.rs`: its number, its TSS, its `syscall` stack), so
//! a job knows where it runs and a program could enter the kernel on any
//! processor. Moving threads between processors still needs a scheduler
//! that keeps a current thread per processor and holds its lock across the
//! switch; that is the next step.

use crate::sync::SpinLock;
use alloc::collections::VecDeque;
use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// At most this many processors are used.
pub const MAX_CPUS: usize = 64;

/// A job: call `f(i, cpu)` and count it done.
#[derive(Clone, Copy)]
struct Job {
    f: *const (dyn Fn(usize, usize) + Sync),
    i: usize,
    left: *const AtomicUsize,
}

// The closure and the counter live until every job of `parallel` is done
// (it waits for that), so a job may run on any processor.
unsafe impl Send for Job {}

struct Cpu {
    queue: SpinLock<VecDeque<Job>>,
    /// Its local APIC ID (x86_64).
    apic: AtomicU64,
    /// Top of its own kernel stack (the one it started on).
    stack: AtomicU64,
    /// Jobs it ran, and how many of those it stole.
    ran: AtomicU64,
    stolen: AtomicU64,
    wakes: AtomicU64,
}

#[allow(clippy::declare_interior_mutable_const)]
const CPU: Cpu = Cpu {
    queue: SpinLock::new(VecDeque::new()),
    apic: AtomicU64::new(0),
    stack: AtomicU64::new(0),
    ran: AtomicU64::new(0),
    stolen: AtomicU64::new(0),
    wakes: AtomicU64::new(0),
};
static CPUS: [Cpu; MAX_CPUS] = [CPU; MAX_CPUS];

/// Processors running (the first one included).
static ONLINE: AtomicUsize = AtomicUsize::new(1);
/// Processors the ACPI tables list, and the ones that did not start.
static LISTED: AtomicUsize = AtomicUsize::new(1);
static FAILED: AtomicUsize = AtomicUsize::new(0);

/// Step 1481: processors whose APIC IDs agree above this many low bits
/// share one L3 cache (a CCX on Zen 2: four cores, eight threads).
static ISLAND_BITS: AtomicUsize = AtomicUsize::new(32);
/// Jobs that are few stay on the first island, and a processor looks for
/// work on its own island first.
pub static KEEP_NEAR: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(true);

fn island(cpu: usize) -> u64 {
    CPUS[cpu].apic.load(Ordering::Relaxed) >> ISLAND_BITS.load(Ordering::Relaxed)
}

/// (islands, the most processors on one).
pub fn islands() -> (usize, usize) {
    let mut seen: alloc::vec::Vec<(u64, usize)> = alloc::vec::Vec::new();
    for c in 0..online() {
        match seen.iter_mut().find(|s| s.0 == island(c)) {
            Some(s) => s.1 += 1,
            None => seen.push((island(c), 1)),
        }
    }
    (seen.len(), seen.iter().map(|s| s.1).max().unwrap_or(1))
}

/// Nanoseconds for a word to go from this processor to one on the same
/// island and back, and to one on another island (0: there is none).
pub fn ping() -> (u64, u64) {
    let me = island(0);
    let near = (1..online()).find(|&c| island(c) == me);
    let far = (1..online()).find(|&c| island(c) != me);
    (near.map_or(0, bounce), far.map_or(0, bounce))
}

fn bounce(cpu: usize) -> u64 {
    const TURNS: usize = 20_000;
    // Each on its own cache line.
    #[repr(align(128))]
    struct Line(AtomicUsize);
    let word = Line(AtomicUsize::new(0));
    let left = AtomicUsize::new(1);
    let answer = |_: usize, _: usize| {
        for t in 0..TURNS {
            while word.0.load(Ordering::Acquire) != 2 * t + 1 {
                core::hint::spin_loop();
            }
            word.0.store(2 * t + 2, Ordering::Release);
        }
    };
    let f: &(dyn Fn(usize, usize) + Sync) = &answer;
    // The closure and `left` live until the job is done: waited for below.
    let f: *const (dyn Fn(usize, usize) + Sync) = unsafe { core::mem::transmute(f) };
    PINNED.lock().replace((cpu, Job { f, i: 0, left: &left }));
    wake(cpu);
    // The first turn waits for the processor to wake; a few times more, it
    // may be halted just then.
    word.0.store(1, Ordering::Release);
    let mut spins = 0u64;
    while word.0.load(Ordering::Acquire) != 2 {
        core::hint::spin_loop();
        spins += 1;
        if spins % 1_000_000 == 0 {
            wake(cpu);
        }
    }
    let t0 = crate::iostat::now();
    for t in 1..TURNS {
        word.0.store(2 * t + 1, Ordering::Release);
        while word.0.load(Ordering::Acquire) != 2 * t + 2 {
            core::hint::spin_loop();
        }
    }
    let us = crate::iostat::now().saturating_sub(t0);
    while left.load(Ordering::Acquire) > 0 {
        core::hint::spin_loop();
    }
    (us * 1000 / TURNS as u64).max(1)
}

/// A job for one processor only (nobody steals it), for `ping`.
static PINNED: SpinLock<Option<(usize, Job)>> = SpinLock::new(None);

fn wake(cpu: usize) {
    #[cfg(target_arch = "x86_64")]
    crate::arch::smp::wake(CPUS[cpu].apic.load(Ordering::Relaxed) as u32);
    #[cfg(not(target_arch = "x86_64"))]
    let _ = cpu;
}

/// How many processors run jobs.
pub fn online() -> usize {
    ONLINE.load(Ordering::Acquire)
}

/// Starts every processor the ACPI tables list (x86_64). Returns a line
/// for the boot log.
#[cfg(target_arch = "x86_64")]
pub fn start_all(enabled: bool) -> alloc::string::String {
    use crate::arch::smp;
    let ids = crate::acpi::apic_ids();
    LISTED.store(ids.len().max(1), Ordering::Relaxed);
    let me = smp::apic_id();
    CPUS[0].apic.store(me as u64, Ordering::Relaxed);
    ISLAND_BITS.store(crate::arch::smp::l3_bits(), Ordering::Relaxed);
    if ids.len() <= 1 {
        return alloc::string::String::from("SMP: one processor.");
    }
    if !enabled {
        return alloc::format!("SMP: {} processors listed; only the first is used (neo.onecpu).", ids.len());
    }
    if let Some(why) = smp::unavailable() {
        return alloc::format!("SMP: {} processors listed; only the first is used: {}.", ids.len(), why);
    }
    let mut failed = alloc::vec::Vec::new();
    for &id in ids.iter().filter(|&&id| id != me) {
        let cpu = online();
        if cpu == MAX_CPUS {
            break;
        }
        // 16 KiB of stack each, from the heap, for as long as the system runs.
        let stack: &'static mut [u8] = alloc::vec![0u8; 16 * 1024].leak();
        let top = (stack.as_ptr() as u64 + stack.len() as u64) & !0xF;
        CPUS[cpu].apic.store(id as u64, Ordering::Relaxed);
        CPUS[cpu].stack.store(top, Ordering::Relaxed);
        if smp::start(id, cpu, top, ap_entry) {
            ONLINE.store(cpu + 1, Ordering::Release);
        } else {
            failed.push(id);
        }
    }
    FAILED.store(failed.len(), Ordering::Relaxed);
    let mut s = alloc::format!(
        "SMP: {} processors listed, {} running (local APIC IDs {})",
        ids.len(),
        online(),
        ids.iter().map(|i| alloc::format!("{}", i)).collect::<alloc::vec::Vec<_>>().join(",")
    );
    if !failed.is_empty() {
        s.push_str(&alloc::format!("; did not start: {:?}", failed));
    }
    s.push('.');
    s
}

#[cfg(target_arch = "x86_64")]
extern "C" fn ap_entry(cpu: u64) -> ! {
    crate::arch::smp::ap_init(cpu as usize);
    // Its own stack is where an interrupt from user mode would land.
    crate::arch::set_kernel_stack(CPUS[cpu as usize].stack.load(Ordering::Relaxed));
    worker(cpu as usize)
}

/// A processor other than the first: runs jobs, halts when there are none.
#[cfg(target_arch = "x86_64")]
fn worker(cpu: usize) -> ! {
    loop {
        if run_one(cpu) {
            continue;
        }
        // Interrupts off while looking, then sti; hlt in one go: a wake-up
        // that arrives after the look still ends the halt.
        crate::arch::irq_save();
        if has_work(cpu) {
            crate::arch::enable_interrupts();
            continue;
        }
        crate::arch::wait_for_interrupt();
        CPUS[cpu].wakes.fetch_add(1, Ordering::Relaxed);
    }
}

/// True if any queue holds a job (its own, or one to steal).
fn has_work(_cpu: usize) -> bool {
    PINNED.lock().as_ref().is_some_and(|p| p.0 == _cpu) || (0..online()).any(|c| !CPUS[c].queue.lock().is_empty())
}

/// Runs one job: from the front of this processor's queue, or stolen from
/// the back of another's. False if there was none.
fn run_one(cpu: usize) -> bool {
    let mut stolen = false;
    let mut job = {
        let mut p = PINNED.lock();
        if p.as_ref().is_some_and(|p| p.0 == cpu) {
            p.take().map(|p| p.1)
        } else {
            None
        }
    };
    if job.is_none() {
        job = CPUS[cpu].queue.lock().pop_front();
    }
    if job.is_none() {
        let n = online();
        let near = KEEP_NEAR.load(Ordering::Relaxed);
        // Its own island first: what the job needs may be in that cache.
        'look: for far in [false, true] {
            for k in 1..n {
                let other = (cpu + k) % n;
                if near && (island(other) != island(cpu)) != far {
                    continue;
                }
                if let Some(j) = CPUS[other].queue.lock().pop_back() {
                    job = Some(j);
                    stolen = true;
                    break 'look;
                }
            }
            if !near {
                break;
            }
        }
    }
    let Some(job) = job else { return false };
    let c = &CPUS[cpu];
    c.ran.fetch_add(1, Ordering::Relaxed);
    if stolen {
        c.stolen.fetch_add(1, Ordering::Relaxed);
    }
    unsafe {
        (*job.f)(job.i, cpu);
        (*job.left).fetch_sub(1, Ordering::AcqRel);
    }
    true
}

/// Runs `f(i, cpu)` for every i in 0..n, spread over all processors, and
/// returns when all are done. `cpu` is the number of the processor that
/// ran it (0 is the first). Call it from a thread (on the first
/// processor), not from an interrupt.
pub fn parallel(n: usize, f: &(dyn Fn(usize, usize) + Sync)) {
    let left = AtomicUsize::new(n);
    let cpus = online();
    let f: *const (dyn Fn(usize, usize) + Sync) = f;
    // Make the lifetime 'static for the queue; `left` reaching 0 ends it.
    let f: *const (dyn Fn(usize, usize) + Sync) = unsafe { core::mem::transmute(f) };
    let mut woken = [false; MAX_CPUS];
    // Fewer jobs than one island has processors: all of them there.
    let near: usize = (0..cpus).filter(|&c| island(c) == island(0)).count();
    let few = KEEP_NEAR.load(Ordering::Relaxed) && n <= near;
    let mut there = (0..cpus).filter(|&c| !few || island(c) == island(0)).cycle();
    for i in 0..n {
        let cpu = there.next().unwrap_or(0);
        CPUS[cpu].queue.lock().push_back(Job { f, i, left: &left });
        woken[cpu] = true;
    }
    #[cfg(target_arch = "x86_64")]
    for (cpu, _) in woken.iter().enumerate().skip(1).filter(|(_, &w)| w) {
        crate::arch::smp::wake(CPUS[cpu].apic.load(Ordering::Relaxed) as u32);
    }
    #[cfg(not(target_arch = "x86_64"))]
    let _ = woken;
    // Help, then wait for jobs others took.
    while left.load(Ordering::Acquire) > 0 {
        if !run_one(0) {
            core::hint::spin_loop();
        }
    }
}

/// One line per processor: jobs run, stolen, wake-ups (Neo DOS `CPU`).
pub fn listing() -> alloc::string::String {
    let mut s = alloc::format!(
        "{} processor{} running of {} listed{}\n",
        online(),
        if online() == 1 { "" } else { "s" },
        LISTED.load(Ordering::Relaxed),
        match FAILED.load(Ordering::Relaxed) {
            0 => alloc::string::String::new(),
            n => alloc::format!(", {} did not start", n),
        }
    );
    for (i, c) in CPUS.iter().enumerate().take(online()) {
        s.push_str(&alloc::format!(
            "CPU {:2} (APIC {:3}, L3 {}): {} jobs, {} stolen, {} wake-ups{}\n",
            i,
            c.apic.load(Ordering::Relaxed),
            island(i),
            c.ran.load(Ordering::Relaxed),
            c.stolen.load(Ordering::Relaxed),
            c.wakes.load(Ordering::Relaxed),
            if i == 0 { ", runs the threads" } else { "" }
        ));
    }
    #[cfg(target_arch = "x86_64")]
    {
        let own = (0..online()).filter(|&c| crate::arch::percpu::about(c).0 != 0).count();
        s.push_str(&alloc::format!("{} of {} with a block, TSS and syscall stack of their own\n", own, online()));
    }
    s
}

/// The boot test: 256 jobs that each sum a slice of numbers; the total
/// must be right, every job must run once, and with more than one
/// processor more than one must have done some of them.
pub fn self_test() -> (bool, alloc::string::String) {
    const N: usize = 256;
    // Enough work that a processor slow to wake (UEFI with GOP only, CI on
    // 3 December 2026: 256 jobs on 3 of 4) still finds jobs of its own
    // before the others have taken them all.
    const EACH: u64 = 200_000;
    let total = AtomicU64::new(0);
    let done = AtomicU64::new(0);
    let by = [const { AtomicU64::new(0) }; MAX_CPUS];
    // Jobs that found themselves on another processor than they were told.
    let lost = AtomicU64::new(0);
    parallel(N, &|i, cpu| {
        if crate::arch::cpu() != cpu {
            lost.fetch_add(1, Ordering::Relaxed);
        }
        let start = i as u64 * EACH;
        let sum: u64 = (start..start + EACH).fold(0u64, |a, x| a.wrapping_add(x ^ (x >> 3)));
        total.fetch_add(sum, Ordering::Relaxed);
        done.fetch_add(1, Ordering::Relaxed);
        by[cpu].fetch_add(1, Ordering::Relaxed);
    });
    let want = (0..N as u64 * EACH).fold(0u64, |a, x| a.wrapping_add(x ^ (x >> 3)));
    let used = by.iter().filter(|c| c.load(Ordering::Relaxed) > 0).count();
    let ok = total.load(Ordering::Relaxed) == want
        && done.load(Ordering::Relaxed) == N as u64
        && lost.load(Ordering::Relaxed) == 0
        && (online() == 1 || used > 1);
    (ok, alloc::format!("{} jobs on {} of {} processors", done.load(Ordering::Relaxed), used, online()))
}

/// The boot test for step 126: every processor has a block of its own,
/// with a TSS and a syscall stack no other processor shares.
#[cfg(target_arch = "x86_64")]
pub fn blocks_test() -> (bool, alloc::string::String) {
    use crate::arch::percpu::about;
    let n = online();
    let seen = AtomicU64::new(0);
    parallel(n * 8, &|i, cpu| {
        // Long enough (a few hundred microseconds) that every processor
        // wakes up and takes some.
        let sum = (0..200_000u64).fold(i as u64, |a, x| core::hint::black_box(a.wrapping_add(x)));
        core::hint::black_box(sum);
        seen.fetch_or(1 << (cpu as u64 & 63), Ordering::Relaxed);
    });
    let mut ok = n == 1 || seen.load(Ordering::Relaxed).count_ones() > 1;
    for a in 0..n {
        let (stack, tss, _) = about(a);
        // The first processor's stack is set by the first thread switch.
        ok &= tss != 0 && (stack != 0 || a == 0);
        for b in 0..a {
            let (s2, t2, _) = about(b);
            ok &= tss != t2 && (stack == 0 || stack != s2);
        }
    }
    (ok, alloc::format!("{} blocks, {} processors ran jobs", n, seen.load(Ordering::Relaxed).count_ones()))
}
