//! Live's stored orders and which of their lots a rule takes. A rule sees only times, sides and $ of the orders.

use std::collections::BTreeMap;
use std::path::Path;

use alpha::wickwalk::num::f64_from_usize;
use anyhow::{ensure, Result};

use crate::exit_ahead::orders::{self, DEPOSIT, MAKER, TAKER};

pub const DAY_MS: i64 = 86_400_000;
/// 1 October, 1 November, 4 December and 18 December 2026 as epoch days.
pub const OCT1: i64 = 20_727;
pub const NOV1: i64 = 20_758;
pub const DEC4: i64 = 20_791;
pub const DEC18: i64 = 20_805;
pub const DAYS: usize = 79;
/// Our news of a fill and our order's way to the exchange, ms.
const NEWS: i64 = 4;
const FLIGHT: i64 = 4;
pub const GRIDS: [u32; 4] = [0, 250, 500, 750];
/// The gap that ends a chain of lots (one unit of the bands).
const CHAIN_GAP: i64 = 60_000;

/// One filled order.
#[derive(Clone, Debug)]
pub struct Lot {
    pub coin: String,
    pub sd: f64,
    pub t_send: i64,
    pub t_in: i64,
    pub t_out: i64,
    pub price: f64,
    pub usd: f64,
    /// the stored result, $
    pub live: f64,
    pub stop: f64,
    pub fine: bool,
}

impl Lot {
    pub fn long(&self) -> bool {
        self.sd > 0.0
    }
    /// The result in R: over the $ risked by this lot to its stop, fees in.
    pub fn r(&self) -> f64 {
        self.live / (self.usd * (self.stop + MAKER + TAKER))
    }
    pub fn day(&self) -> i64 {
        self.t_in.div_euclid(DAY_MS)
    }
}

/// An order that was sent: how long it rested.
#[derive(Clone, Copy, Debug)]
pub struct Rest {
    pub sd: f64,
    pub t_send: i64,
    pub t_gone: i64,
    pub fine: bool,
}

/// One grid: its filled lots by the fill's time and every order that rested.
pub struct Grid {
    pub lots: Vec<Lot>,
    pub rests: Vec<Rest>,
}

pub struct Book {
    pub grids: Vec<Grid>,
    pub rows: usize,
    pub left_out: usize,
}

impl Book {
    pub fn load(path: &Path) -> Result<Book> {
        let all = orders::read(path)?;
        let rows = all.len();
        let mut grids: BTreeMap<u32, Grid> = BTreeMap::new();
        let mut left_out = 0;
        for o in all {
            if o.coin == "LYNUSDT" {
                left_out += 1;
                continue;
            }
            let day = o.t_gone.div_euclid(DAY_MS);
            ensure!(
                (OCT1..=DEC18).contains(&day),
                "{} {}: a day outside the seen ones",
                o.coin,
                o.t_gone
            );
            let g = grids.entry(o.grid).or_insert_with(|| Grid {
                lots: Vec::new(),
                rests: Vec::new(),
            });
            g.rests.push(Rest {
                sd: o.sd,
                t_send: o.t_send,
                t_gone: o.t_gone,
                fine: o.fine,
            });
            if o.filled {
                ensure!(
                    o.t_out >= o.t_gone,
                    "{} {}: out before in",
                    o.coin,
                    o.t_gone
                );
                g.lots.push(Lot {
                    coin: o.coin,
                    sd: o.sd,
                    t_send: o.t_send,
                    t_in: o.t_gone,
                    t_out: o.t_out,
                    price: o.price,
                    usd: o.usd,
                    live: o.live,
                    stop: o.stop,
                    fine: o.fine,
                });
            }
        }
        ensure!(grids.keys().copied().eq(GRIDS), "not the four grids");
        let grids = grids
            .into_values()
            .map(|mut g| {
                g.lots
                    .sort_by(|a, b| (a.t_in, a.t_send, &a.coin).cmp(&(b.t_in, b.t_send, &b.coin)));
                g.rests.sort_by_key(|r| r.t_send);
                g
            })
            .collect();
        Ok(Book {
            grids,
            rows,
            left_out,
        })
    }
}

/// Which contracts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Set {
    /// live's own: the fine price step
    Fine,
    All,
}

impl Set {
    pub fn name(self) -> &'static str {
        match self {
            Set::Fine => "fine step (live's coins)",
            Set::All => "all contracts",
        }
    }
    pub fn holds(self, fine: bool) -> bool {
        self == Set::All || fine
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rule {
    Live,
    /// at most this many lots of one side at once
    Side(usize),
    /// at most this many lots of both sides at once
    Both(usize),
    /// the 5 $ of risk over the orders of the side that rest at the send
    Split,
}

impl Rule {
    pub fn name(self) -> String {
        match self {
            Rule::Live => "live".into(),
            Rule::Side(k) => format!("cap {k} a side"),
            Rule::Both(k) => format!("cap {k}, both sides together"),
            Rule::Split => "5 $ split over the side's resting orders".into(),
        }
    }
}

/// Orders of the lot's side resting at its send, the lot's own left out.
pub fn resting(g: &Grid, set: Set, lot: &Lot) -> usize {
    let end = g.rests.partition_point(|r| r.t_send <= lot.t_send);
    g.rests
        .iter()
        .take(end)
        .filter(|r| set.holds(r.fine) && (r.sd > 0.0) == lot.long() && r.t_gone > lot.t_send)
        .count()
        .saturating_sub(1)
}

/// For every lot of the grid: the share of its live $ the rule takes (0 = not taken). `deposit` = live's own refusal of a fill
/// that would stand over 500 $ (the stored fine lots have passed it already; with all contracts it is applied anew).
pub fn take(g: &Grid, set: Set, rule: Rule, deposit: bool) -> Vec<f64> {
    let mut size = vec![0.0; g.lots.len()];
    // taken lots that may still be open or unheard of: (t_in, t_out, long, $)
    let mut open: Vec<(i64, i64, bool, f64)> = Vec::new();
    // fills that brought the count to the cap: (t, long)
    let mut capped: Vec<(i64, bool)> = Vec::new();
    for (lot, slot) in g.lots.iter().zip(size.iter_mut()) {
        if !set.holds(lot.fine) {
            continue;
        }
        open.retain(|o| o.1 + 100_000 > lot.t_in);
        let long = lot.long();
        let (cap, one_side) = match rule {
            Rule::Side(k) => (Some(k), true),
            Rule::Both(k) => (Some(k), false),
            Rule::Live | Rule::Split => (None, true),
        };
        let mine = |l: bool| !one_side || l == long;
        if let Some(k) = cap {
            let known = open
                .iter()
                .filter(|o| mine(o.2) && o.0 + NEWS <= lot.t_send && lot.t_send < o.1 + NEWS)
                .count();
            let taken_back = capped
                .iter()
                .any(|c| mine(c.1) && c.0 + NEWS >= lot.t_send && c.0 + NEWS + FLIGHT < lot.t_in);
            if known >= k || taken_back {
                continue;
            }
        }
        let share = match rule {
            Rule::Split => 1.0 / f64_from_usize(resting(g, set, lot) + 1),
            _ => 1.0,
        };
        let usd = lot.usd * share;
        if deposit {
            let standing: f64 = open
                .iter()
                .filter(|o| o.0 <= lot.t_in && lot.t_in < o.1)
                .map(|o| o.3)
                .sum();
            if standing + usd > DEPOSIT {
                continue;
            }
        }
        *slot = share;
        open.push((lot.t_in, lot.t_out, long, usd));
        if let Some(k) = cap {
            let now = open
                .iter()
                .filter(|o| mine(o.2) && o.0 <= lot.t_in && lot.t_in < o.1)
                .count();
            if now >= k {
                capped.push((lot.t_in, long));
            }
        }
    }
    size
}

/// The chain each lot belongs to: fills of all grids by time, a gap of 60 s and more starts a new one.
pub struct Chains(Vec<(i64, i64)>);

impl Chains {
    pub fn new(book: &Book, set: Set) -> Chains {
        let mut t: Vec<i64> = book
            .grids
            .iter()
            .flat_map(|g| g.lots.iter().filter(|l| set.holds(l.fine)).map(|l| l.t_in))
            .collect();
        t.sort_unstable();
        let mut out: Vec<(i64, i64)> = Vec::new();
        for x in t {
            match out.last_mut() {
                Some(c) if x - c.1 < CHAIN_GAP => c.1 = x,
                _ => out.push((x, x)),
            }
        }
        Chains(out)
    }
    pub fn of(&self, t: i64) -> usize {
        self.0.partition_point(|c| c.0 <= t).saturating_sub(1)
    }
    pub fn span(&self, i: usize) -> (i64, i64) {
        self.0.get(i).copied().unwrap_or((0, 0))
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lot(t_send: i64, t_in: i64, sd: f64) -> Lot {
        Lot {
            coin: "A".into(),
            sd,
            t_send,
            t_in,
            t_out: t_in + 10_000,
            price: 1.0,
            usd: 200.0,
            live: 0.0,
            stop: 0.01,
            fine: true,
        }
    }

    #[test]
    fn a_cap_takes_back_only_after_news_and_flight() {
        // a fill at 1000: an order already out fills still at 1008 and no later; one sent at 1005 is never sent; the other side is free
        let g = Grid {
            lots: vec![
                lot(900, 1000, 1.0),
                lot(900, 1008, 1.0),
                lot(900, 1009, 1.0),
                lot(1005, 1100, 1.0),
                lot(900, 1100, -1.0),
            ],
            rests: Vec::new(),
        };
        let got = take(&g, Set::Fine, Rule::Side(1), false);
        assert_eq!(got, vec![1.0, 1.0, 0.0, 0.0, 1.0]);
        // the 500 $ rule alone: the third 200 $ on top is refused
        let got = take(&g, Set::Fine, Rule::Live, true);
        assert_eq!(got, vec![1.0, 1.0, 0.0, 0.0, 0.0]);
    }
}
