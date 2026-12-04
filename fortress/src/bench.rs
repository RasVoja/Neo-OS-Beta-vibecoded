//! BENCH on every processor (step 419, docs/SYSINFO-BENCH.md): the same
//! integer work Neo DOS times on one processor, run as kernel jobs on
//! all of them at once (user threads still run on the first processor).
//! Inspired by: SysInfo's Dhrystones (Amiga, 1990s), sysbench `cpu`
//! threads (Linux, 2004).

use alloc::string::String;
use core::fmt::Write;
use core::sync::atomic::{AtomicU64, Ordering};

/// A Dhrystone-like round: adds, multiplies, shifts, a branch and a small
/// array, the mix ordinary programs have. 16 operations a round.
pub fn work(rounds: u64) -> u64 {
    let mut a = [1u32, 3, 5, 7, 11, 13, 17, 19];
    let mut x: u32 = 0x4E45_4F21;
    for r in 0..rounds {
        let i = (r & 7) as usize;
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        a[i] = a[i].wrapping_add(x >> 7) ^ a[(i + 3) & 7];
        if a[i] & 1 == 0 {
            x ^= a[i] << 3;
        } else {
            x = x.wrapping_sub(a[i] >> 2);
        }
        core::hint::black_box(&mut a);
    }
    a.iter().fold(x, |s, v| s.wrapping_add(*v)) as u64
}

/// Integer operations in each round of `work`.
pub const OPS_PER_ROUND: u64 = 16;

/// Microseconds `jobs` copies of `work(rounds)` take spread over the
/// processors.
fn timed(jobs: usize, rounds: u64) -> u64 {
    timed_with(jobs, &|| work(rounds))
}

/// Microseconds `jobs` runs of `job` take spread over the processors.
fn timed_with(jobs: usize, job: &(dyn Fn() -> u64 + Sync)) -> u64 {
    let sink = AtomicU64::new(0);
    let t0 = crate::arch::boot_us().unwrap_or(0);
    crate::smp::parallel(jobs, &|_, _| {
        sink.fetch_add(job(), Ordering::Relaxed);
    });
    let t1 = crate::arch::boot_us().unwrap_or(0);
    core::hint::black_box(sink.load(Ordering::Relaxed));
    (t1 - t0).max(1)
}

/// `BENCH`'s multi-core line: processors, millions of integer operations
/// a second on one and on all of them. Machine-readable first line.
pub fn cores() -> String {
    let cpus = crate::smp::online().max(1);
    // Enough rounds for about 60 ms on one processor.
    let mut rounds = 20_000u64;
    while timed(1, rounds) < 60_000 && rounds < 1 << 32 {
        rounds *= 2;
    }
    let one_us = timed(1, rounds);
    let all_us = timed(cpus, rounds);
    let ops = rounds * OPS_PER_ROUND;
    let one = ops / one_us;
    let all = ops * cpus as u64 / all_us;
    let mut out = String::new();
    let _ = writeln!(out, "cores={} one={} all={}", cpus, one, all);
    out
}

/// sysbench's `cpu` event (step 423): every number from 3 to `max` tested
/// for a prime by division up to its square root, as `sysbench cpu
/// --cpu-max-prime=10000` does. Returns the primes found (1228 for 10000).
pub fn primes(max: u32) -> u64 {
    let mut found = 0u64;
    for c in 3..=max {
        let mut l = 2u32;
        let mut prime = true;
        while l * l <= c {
            if c % l == 0 {
                prime = false;
                break;
            }
            l += 1;
        }
        if prime {
            found += 1;
        }
    }
    core::hint::black_box(found)
}

/// The limit sysbench uses by default.
pub const MAX_PRIME: u32 = 10_000;

/// `BENCH STANDARD`'s cpu line: events a second (times 100, for two
/// decimals as sysbench prints them) with one thread and with one thread
/// on each processor.
pub fn primes_events() -> String {
    let cpus = crate::smp::online().max(1);
    // Enough events for about 100 ms on one processor.
    let mut events = 2u64;
    let run = |n: u64| {
        move || {
            let mut s = 0;
            for _ in 0..n {
                s += primes(MAX_PRIME);
            }
            s
        }
    };
    while timed_with(1, &run(events)) < 100_000 && events < 1 << 20 {
        events *= 2;
    }
    let one_us = timed_with(1, &run(events));
    let all_us = timed_with(cpus, &run(events));
    let one = events * 100_000_000 / one_us;
    let all = events * cpus as u64 * 100_000_000 / all_us;
    let mut out = String::new();
    let _ = writeln!(out, "cores={} one={} all={}", cpus, one, all);
    out
}
