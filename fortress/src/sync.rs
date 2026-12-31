//! A minimal spin lock. Interrupts are off while it is held, so an interrupt
//! handler (or a thread switch it causes) can never wait for a lock the
//! interrupted code holds. On one core that is what makes it safe.

use core::cell::UnsafeCell;
use core::ops::{Deref, DerefMut};
use core::panic::Location;
use core::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

pub struct SpinLock<T> {
    locked: AtomicBool,
    /// Where it was last taken (the freeze finder, watchdog.rs): a
    /// `&'static Location` as a pointer, 0 before the first take.
    taken_at: AtomicPtr<Location<'static>>,
    value: UnsafeCell<T>,
}

unsafe impl<T: Send> Sync for SpinLock<T> {}

impl<T> SpinLock<T> {
    pub const fn new(value: T) -> Self {
        SpinLock {
            locked: AtomicBool::new(false),
            taken_at: AtomicPtr::new(core::ptr::null_mut()),
            value: UnsafeCell::new(value),
        }
    }

    #[track_caller]
    pub fn lock(&self) -> Guard<'_, T> {
        let irq = crate::arch::irq_save();
        let mut spins: u64 = 0;
        while self.locked.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            core::hint::spin_loop();
            spins += 1;
            if spins == crate::watchdog::stuck_spins() {
                // Never let go: say where (S-184 freeze finder), then
                // keep waiting, as before.
                let at = self.taken_at.load(Ordering::Relaxed);
                // Set only from `Location::caller()`, which is 'static.
                crate::watchdog::lock_stuck(Location::caller(), unsafe { at.as_ref() });
            }
        }
        self.mark();
        Guard { lock: self, irq }
    }

    #[track_caller]
    fn mark(&self) {
        let at: &'static Location<'static> = Location::caller();
        self.taken_at.store(at as *const _ as *mut _, Ordering::Relaxed);
    }

    /// The lock if it is free now, without waiting (for paths that must not
    /// hang, such as a restart).
    #[track_caller]
    pub fn try_lock(&self) -> Option<Guard<'_, T>> {
        let irq = crate::arch::irq_save();
        if self.locked.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_ok() {
            self.mark();
            return Some(Guard { lock: self, irq });
        }
        crate::arch::irq_restore(irq);
        None
    }
}

pub struct Guard<'a, T> {
    lock: &'a SpinLock<T>,
    irq: bool,
}

impl<T> Deref for Guard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { &*self.lock.value.get() }
    }
}

impl<T> DerefMut for Guard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.lock.value.get() }
    }
}

impl<T> Drop for Guard<'_, T> {
    fn drop(&mut self) {
        self.lock.locked.store(false, Ordering::Release);
        crate::arch::irq_restore(self.irq);
    }
}
