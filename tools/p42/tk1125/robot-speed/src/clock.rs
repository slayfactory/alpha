//! Clocks, pinning, percentiles, the allocation counter.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

pub struct Counting;
pub static ALLOCS: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        System.realloc(p, l, n)
    }
}

pub fn allocs() -> u64 {
    ALLOCS.load(Relaxed)
}

/// `CLOCK_REALTIME` in ns: the clock of the kernel's receive stamp.
#[inline]
pub fn now() -> u64 {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe { libc::clock_gettime(libc::CLOCK_REALTIME, &mut t) };
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}

#[inline]
pub fn tsc() -> u64 {
    unsafe {
        std::arch::x86_64::_mm_lfence();
        let t = std::arch::x86_64::_rdtsc();
        std::arch::x86_64::_mm_lfence();
        t
    }
}

pub fn pin(cpu: usize) {
    allow(&[cpu]);
}

/// The cores this thread, and those it starts, may run on.
pub fn allow(cpus: &[usize]) {
    unsafe {
        let mut s: libc::cpu_set_t = std::mem::zeroed();
        cpus.iter().for_each(|&c| libc::CPU_SET(c, &mut s));
        assert_eq!(
            libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &s),
            0
        );
    }
}

/// ns per TSC tick, and the ticks an empty measurement costs (its median).
pub fn calibrate() -> (f64, u64) {
    let (a, t) = (now(), tsc());
    while now() - a < 200_000_000 {}
    let per = (now() - a) as f64 / (tsc() - t) as f64;
    let mut v: Vec<u32> = (0..100_000)
        .map(|_| {
            let s = tsc();
            (tsc() - s) as u32
        })
        .collect();
    v.sort_unstable();
    (per, u64::from(v[v.len() / 2]))
}

/// 50 / 99 / 99.9 of 100.
pub fn pct(v: &mut [u32]) -> [u32; 3] {
    v.sort_unstable();
    let at = |q: f64| v[((v.len() - 1) as f64 * q) as usize];
    [at(0.5), at(0.99), at(0.999)]
}

/// Percentiles of TSC samples as ns, the empty measurement taken off.
pub fn pct_ns(v: &mut [u32], (per, empty): (f64, u64)) -> [u32; 3] {
    pct(v).map(|x| (u64::from(x).saturating_sub(empty) as f64 * per).round() as u32)
}
