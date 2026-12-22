//! The replay of one hour file, row by row, in file order (the reference `obq_b.py`).
//!
//! A message = consecutive rows of one update id and one kind; its time = the running maximum of the messages' first transaction times. A moment
//! gets the state after every message with time <= moment. The book is cleared at the first message of every run of snapshot messages; before the
//! first snapshot of the hour nothing is known. A chain break = an update whose previous id is not the id of the message before it (and does not
//! bridge a snapshot before it).

use std::collections::BTreeMap;

use super::{Answer, Book, BANDS_PCT};

/// One row of an hour file.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    /// transaction time (event time where it is missing), ms
    pub tx: i64,
    /// final update id (last update id of a snapshot), 0 = none
    pub u: i64,
    /// previous final update id, -1 = none
    pub pu: i64,
    pub snap: bool,
    pub bid: bool,
    pub price: f64,
    pub qty: f64,
}

/// The message in hand.
#[derive(Clone, Copy)]
struct Msg {
    u: i64,
    snap: bool,
    t: i64,
}

pub struct Replay<'a> {
    /// the moments, ascending and distinct
    queries: &'a [i64],
    next: usize,
    /// price bits -> quantity (the bit order of positive floats is their numeric order)
    bids: BTreeMap<u64, f64>,
    asks: BTreeMap<u64, f64>,
    msg: Option<Msg>,
    have: bool,
    breaks: u32,
    last_break: Option<i64>,
    out: Vec<Answer>,
}

/// What one hour gives.
pub struct Replayed {
    pub answers: Vec<Answer>,
    pub breaks: u32,
    /// false = the hour holds no snapshot
    pub snapshot: bool,
}

impl<'a> Replay<'a> {
    pub fn new(queries: &'a [i64]) -> Self {
        Self {
            queries,
            next: 0,
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            msg: None,
            have: false,
            breaks: 0,
            last_break: None,
            out: Vec::with_capacity(queries.len()),
        }
    }

    pub fn push(&mut self, r: &Row) {
        let fresh = self.msg.is_none_or(|m| m.u != r.u || m.snap != r.snap);
        if fresh {
            let t = self.msg.map_or(r.tx, |m| m.t.max(r.tx));
            self.answer_before(t);
            if let Some(m) = self.msg {
                let chained = r.pu == m.u || (m.snap && r.u >= m.u && r.pu <= m.u);
                if !r.snap && r.pu >= 0 && !chained {
                    self.breaks += 1;
                    self.last_break = Some(t);
                }
            }
            if r.snap && !self.msg.is_some_and(|m| m.snap) {
                self.bids.clear();
                self.asks.clear();
                self.have = true;
            }
            self.msg = Some(Msg {
                u: r.u,
                snap: r.snap,
                t,
            });
        }
        // nothing is asked after the last moment: only the chain is still counted
        if self.next < self.queries.len() {
            let side = if r.bid {
                &mut self.bids
            } else {
                &mut self.asks
            };
            if r.qty > 0.0 {
                side.insert(r.price.to_bits(), r.qty);
            } else {
                side.remove(&r.price.to_bits());
            }
        }
    }

    pub fn finish(mut self) -> Replayed {
        while let Some(&q) = self.queries.get(self.next) {
            let book = self.book_at(q);
            self.out.push(Answer { t: q, book });
            self.next += 1;
        }
        Replayed {
            answers: self.out,
            breaks: self.breaks,
            snapshot: self.have,
        }
    }

    /// Answers the moments before `t` (the time of the message about to be applied).
    fn answer_before(&mut self, t: i64) {
        while let Some(&q) = self.queries.get(self.next) {
            if q >= t {
                break;
            }
            let book = self.book_at(q);
            self.out.push(Answer { t: q, book });
            self.next += 1;
        }
    }

    fn book_at(&self, q: i64) -> Option<Book> {
        let m = self.msg.filter(|_| self.have)?;
        let bid = f64::from_bits(*self.bids.keys().next_back()?);
        let ask = f64::from_bits(*self.asks.keys().next()?);
        let b = within(self.bids.iter().rev(), |p, x| {
            p >= bid * (1.0 - x) * (1.0 - 1e-12)
        });
        let a = within(self.asks.iter(), |p, x| {
            p <= ask * (1.0 + x) * (1.0 + 1e-12)
        });
        Some(Book {
            bid,
            ask,
            age: q - m.t,
            sgap: self.last_break.map_or(-1, |t| q - t),
            b,
            a,
        })
    }
}

/// The $ of the levels (best first) that lie within each band, `inside(price, band as a fraction)`; summed from the best level outward.
fn within<'a>(
    mut levels: impl Iterator<Item = (&'a u64, &'a f64)>,
    inside: impl Fn(f64, f64) -> bool,
) -> [f64; 14] {
    let mut out = [0.0; 14];
    let mut cum = 0.0;
    let mut level = levels.next();
    for (slot, pct) in out.iter_mut().zip(BANDS_PCT) {
        let x = pct / 100.0;
        while let Some((&bits, &q)) = level {
            let p = f64::from_bits(bits);
            if !inside(p, x) {
                break;
            }
            cum += p * q;
            level = levels.next();
        }
        *slot = cum;
    }
    out
}
