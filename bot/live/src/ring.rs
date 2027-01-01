//! A ring of fixed size between one writer and one reader. A full ring refuses at once: the writer never waits.

use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct Shared<T> {
    slots: Box<[UnsafeCell<MaybeUninit<T>>]>,
    /// Next slot to write, next to read: counts, not positions.
    head: AtomicUsize,
    tail: AtomicUsize,
}

// SAFETY: a slot is written only by the one producer while it is outside `tail..head`, and read only by the one consumer
// while it is inside; `head` and `tail` are published with release and read with acquire.
unsafe impl<T: Copy + Send> Sync for Shared<T> {}

pub struct Producer<T>(Arc<Shared<T>>);
pub struct Consumer<T>(Arc<Shared<T>>);

/// `size` is rounded up to a power of two.
pub fn ring<T: Copy + Send>(size: usize) -> (Producer<T>, Consumer<T>) {
    let n = size.next_power_of_two();
    let s = Arc::new(Shared {
        slots: (0..n)
            .map(|_| UnsafeCell::new(MaybeUninit::uninit()))
            .collect(),
        head: AtomicUsize::new(0),
        tail: AtomicUsize::new(0),
    });
    (Producer(s.clone()), Consumer(s))
}

impl<T: Copy + Send> Producer<T> {
    /// `false` = full, the value is lost.
    pub fn push(&mut self, v: T) -> bool {
        let s = &*self.0;
        let head = s.head.load(Ordering::Relaxed);
        if head.wrapping_sub(s.tail.load(Ordering::Acquire)) >= s.slots.len() {
            return false;
        }
        let Some(slot) = s.slots.get(head & (s.slots.len() - 1)) else {
            return false;
        };
        // SAFETY: the slot is outside `tail..head`, the consumer does not touch it.
        unsafe { (*slot.get()).write(v) };
        s.head.store(head.wrapping_add(1), Ordering::Release);
        true
    }
}

impl<T: Copy + Send> Consumer<T> {
    pub fn pop(&mut self) -> Option<T> {
        let s = &*self.0;
        let tail = s.tail.load(Ordering::Relaxed);
        if tail == s.head.load(Ordering::Acquire) {
            return None;
        }
        let slot = s.slots.get(tail & (s.slots.len() - 1))?;
        // SAFETY: the slot is inside `tail..head`: the producer wrote it and published `head` with release.
        let v = unsafe { (*slot.get()).assume_init_read() };
        s.tail.store(tail.wrapping_add(1), Ordering::Release);
        Some(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_refuses_and_order_is_kept() {
        let (mut p, mut c) = ring::<u32>(3);
        assert!((0..4).all(|i| p.push(i)));
        assert!(!p.push(9));
        assert_eq!(c.pop(), Some(0));
        assert!(p.push(4));
        assert_eq!(
            std::iter::from_fn(|| c.pop()).collect::<Vec<_>>(),
            [1, 2, 3, 4]
        );
    }

    #[test]
    fn two_threads() {
        let (mut p, mut c) = ring::<u64>(64);
        let t = std::thread::spawn(move || {
            for i in 0..100_000 {
                while !p.push(i) {
                    std::hint::spin_loop();
                }
            }
        });
        let mut next = 0;
        while next < 100_000 {
            if let Some(v) = c.pop() {
                assert_eq!(v, next);
                next += 1;
            }
        }
        t.join().unwrap();
    }
}
