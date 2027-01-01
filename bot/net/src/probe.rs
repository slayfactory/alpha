//! Where the road's time goes: a wall-clock mark at the end of each stage, read by `bot/live/tests/road.rs`. Without the
//! feature `probe` a mark is nothing at all.

/// The kernel's receive stamp of the read's last bytes.
pub const STAMP: usize = 0;
/// The read has returned.
pub const READ: usize = 1;
/// The records are opened.
pub const OPENED: usize = 2;
/// The message is parsed.
pub const PARSED: usize = 3;
/// The core has judged the print.
pub const CORE: usize = 4;
/// The order's text is written: the frame is asked to go.
pub const TEXT: usize = 5;
/// Framed and sealed.
pub const SEALED: usize = 6;
/// The write has returned.
pub const SENT: usize = 7;
pub const N: usize = 8;

#[cfg(feature = "probe")]
static MARKS: [std::sync::atomic::AtomicI64; N] =
    [const { std::sync::atomic::AtomicI64::new(0) }; N];

#[inline(always)]
pub fn set(_at: usize, _ns: i64) {
    #[cfg(feature = "probe")]
    if let Some(m) = MARKS.get(_at) {
        m.store(_ns, std::sync::atomic::Ordering::Relaxed);
    }
}

#[inline(always)]
pub fn mark(_at: usize) {
    #[cfg(feature = "probe")]
    set(_at, crate::clock::now_ns());
}

#[cfg(feature = "probe")]
pub fn marks() -> [i64; N] {
    std::array::from_fn(|i| MARKS[i].load(std::sync::atomic::Ordering::Relaxed))
}
