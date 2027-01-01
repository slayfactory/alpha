//! The delay line of the dry run (L1): a print waits, and the waiting prints leave in the order of their stamps, then ids, so the
//! core is given them as the exchange made them whichever connection was late. Its room is made at the start.

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

/// Prints that may wait at once: ten seconds of the busiest market.
pub const ROOM: usize = 1 << 19;
/// A gap of a coin's ids holds the line this long, then it is lost.
pub const GAP_NS: i64 = 10_000_000_000;

#[derive(Clone, Copy, Debug)]
pub struct Waiting {
    pub t_ms: i64,
    pub coin: u16,
    pub id: u64,
    pub px: i64,
    pub qty: i64,
    pub slot: u8,
    pub flags: u8,
    pub gap: u32,
    /// The read's return.
    pub got_ns: i64,
    /// From the kernel's stamp, and from the read's return, to its place in the line.
    pub wait_ns: i64,
    pub own_ns: i64,
}

impl Waiting {
    fn key(&self) -> (i64, u16, u64) {
        (self.t_ms, self.coin, self.id)
    }
}

impl PartialEq for Waiting {
    fn eq(&self, other: &Waiting) -> bool {
        self.key() == other.key()
    }
}

impl Eq for Waiting {}

impl PartialOrd for Waiting {
    fn partial_cmp(&self, other: &Waiting) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Waiting {
    fn cmp(&self, other: &Waiting) -> Ordering {
        self.key().cmp(&other.key())
    }
}

pub struct Line {
    heap: BinaryHeap<Reverse<Waiting>>,
    room: usize,
    pub hold_ns: i64,
    /// A gap holds the line this long ([`GAP_NS`]; the tests shorten it).
    pub gap_ns: i64,
}

impl Line {
    pub fn new(hold_ms: i64, room: usize) -> Line {
        Line {
            heap: BinaryHeap::with_capacity(room + 1),
            room,
            hold_ns: hold_ms.saturating_mul(1_000_000),
            gap_ns: GAP_NS,
        }
    }

    /// `Some` = the line is full: the first of it must go now.
    pub fn push(&mut self, w: Waiting) -> Option<Waiting> {
        let out = if self.heap.len() >= self.room {
            self.heap.pop().map(|Reverse(w)| w)
        } else {
            None
        };
        self.heap.push(Reverse(w));
        out
    }

    pub fn first(&self) -> Option<&Waiting> {
        self.heap.peek().map(|Reverse(w)| w)
    }

    pub fn pop(&mut self) -> Option<Waiting> {
        self.heap.pop().map(|Reverse(w)| w)
    }

    pub fn len(&self) -> usize {
        self.heap.len()
    }

    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }
}
