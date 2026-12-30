//! One grid's 500 $ deposit dealt with a size that depends on the fall of its closed $, at any multiple of version 4's order.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::sync::OnceLock;

use sitecount::brake::{Brake, Form};
use sitecount::count::{alone, count, Lot as Book};

use crate::assembly::rows::{Prep, CAP};
use crate::exit_ahead::orders::DEPOSIT;
use crate::riskset::money::taking;

/// Sizes are priced on this step of the multiple.
pub const STEP: f64 = 0.01;
/// The largest multiple priced.
const TOP: f64 = 4.0;
/// The take's and the limit at the stop's share of each print (`size-plan.md`).
const SLICE: f64 = 0.10;
/// The share of the $ printed beyond our price an order may take.
const SHARE: f64 = 0.10;

/// Closed pieces: (ms, $ freed, $ result).
pub type Pieces = Vec<(i64, f64, f64)>;

/// An order priced at one multiple: its $ as filled and its pieces.
pub struct Priced {
    pub size: f64,
    pub pieces: Pieces,
}

/// One lot of the book: what it takes to price it at any size.
pub struct Item<'a> {
    pub prep: &'a Prep,
    /// the counter's view of it: the book at the exit, the prints; none = sold at the stored price at any size
    pub book: Option<Book>,
    pub send: i64,
    pub t_in: i64,
    pub long: bool,
    /// the coin and side of a lot of a mixed deposit; 0 = nothing is held apart
    pub key: u32,
    pub stick: bool,
    /// version 4's order, $
    pub base: f64,
    /// what the size by stop + slip makes of it, a multiple
    pub slip: f64,
    /// the multiples already priced
    pub at: Vec<OnceLock<Box<Priced>>>,
}

fn level(g: f64) -> usize {
    let n = (g / STEP).round().clamp(0.0, TOP / STEP);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let n = n as usize;
    n
}

/// The multiple of `level`.
fn multiple(n: usize) -> f64 {
    count(n) * STEP
}

impl<'a> Item<'a> {
    pub fn new(prep: &'a Prep, book: Option<Book>, key: u32, stick: bool) -> Self {
        let mut at = Vec::new();
        at.resize_with(level(TOP) + 1, OnceLock::new);
        Item {
            prep,
            book,
            send: prep.lot.send(),
            t_in: prep.lot.t_in,
            long: prep.lot.sd > 0,
            key,
            stick,
            base: prep.size.min(CAP),
            slip: 1.0,
            at,
        }
    }

    /// The stored run's pieces of an order of `size` $.
    fn stored(&self, size: f64) -> Pieces {
        let p = self.prep;
        let t = match &p.take {
            Some((price, share, quals)) => {
                taking(&p.lot, size, *price, *share, quals.iter().copied())
            }
            None => taking(&p.lot, size, p.lot.p_in, 0.0, std::iter::empty()),
        };
        t.pieces.iter().map(|x| (x.t, x.freed, x.pnl)).collect()
    }

    /// $ result per $ of an order of `size` $ by the counter's walk of the book.
    fn per_usd(&self, book: &Book, size: f64) -> f64 {
        let Some(body) = &book.body else { return 0.0 };
        let others = body.others * size / self.base;
        let half = self.prep.take.as_ref().map_or(0.0, |t| t.1);
        alone(book, size, others, half, SLICE)
            .iter()
            .map(|p| p.2)
            .sum::<f64>()
            / size
    }

    /// $ of the order asked at `g` times version 4's that the tape could have filled.
    fn filled(&self, g: f64) -> f64 {
        let asked = g * self.base;
        if g <= 1.0 {
            return asked;
        }
        let cap = self.book.as_ref().map_or(self.base, |b| {
            let scale = b.body.as_ref().map_or(1.0, |x| x.scale);
            (b.usd * scale).min(SHARE * b.past)
        });
        asked.min(cap).max(self.base)
    }

    /// What a larger order than version 4's meets, for `alpha-rows`' table: the most $ the tape could fill, and the walk of
    /// the book ($ per $) at `sizes` up to there and one size over. None = sold at the stored price at any size.
    pub fn walk(&self, sizes: &[f64]) -> Option<(f64, Vec<(f64, f64)>)> {
        let book = self.book.as_ref()?;
        let scale = book.body.as_ref().map_or(1.0, |x| x.scale);
        let cap = (book.usd * scale).min(SHARE * book.past);
        if book.body.is_none() {
            return Some((cap, Vec::new()));
        }
        let top = cap.max(self.base);
        let mut at: Vec<f64> = sizes
            .iter()
            .copied()
            .filter(|&s| s <= top + 250.0)
            .collect();
        at.extend([self.base, top]);
        at.sort_by(f64::total_cmp);
        at.dedup();
        Some((
            cap,
            at.into_iter().map(|s| (s, self.per_usd(book, s))).collect(),
        ))
    }

    /// The order at `g` times version 4's, at most `cap` $.
    pub fn priced_under(&self, g: f64, cap: f64) -> Option<&Priced> {
        let p = self.priced(level(g))?;
        if p.size <= cap + 1e-9 {
            return Some(p);
        }
        // the step below the ceiling, so that the order is never over it
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let under = (cap / self.base / STEP).floor().max(0.0) as usize;
        self.priced(under.min(level(g)))
    }

    /// The order at the multiple of step `n`.
    fn priced(&self, n: usize) -> Option<&Priced> {
        let slot = self.at.get(n)?;
        Some(&**slot.get_or_init(|| {
            let size = self.filled(multiple(n));
            let mut pieces = self.stored(size);
            // the larger order walks the book further: what the counter charges it above version 4's size
            if size > self.base + 1e-9 {
                if let Some(book) = &self.book {
                    let worse = self.per_usd(book, size) - self.per_usd(book, self.base);
                    if let Some(last) = pieces.iter_mut().max_by_key(|p| p.0) {
                        last.2 += size * worse;
                    }
                }
            }
            Box::new(Priced { size, pieces })
        }))
    }
}
