//! TK-1125, H-515: PS-1525 with its amendment 1 (PS-1527), the trade on OKX on two print series. Pure: no file, no clock. Times are ms of the
//! exchanges. dir = +1 a rise (we buy on OKX), -1 a fall (we sell). An OKX price times `st` (the standing difference) is in Binance's units.

use super::data::lag_of;
use super::sim::{calm_median, end_of, move_of, refs, standing, Prints, MOVE};
use std::collections::BTreeSet;

/// The order's way from Binance's trigger print.
pub const ARRIVE_MS: i64 = 60;
/// Past this lateness of the trigger print the order arrives at 5 ms plus the lateness.
pub const LATE_MS: f64 = 55.0;
/// OKX's tape is known up to this long before the arrival.
const OKX_FEED_MS: i64 = 20;
/// The first taker of our side strictly after the arrival and within this tells the fill.
pub const FILL_MS: i64 = 1_000;
/// From the print that calls the exit to the print that prices it.
const EXIT_MS: i64 = 60;
const GAP: f64 = 0.005;
const LIMIT: f64 = 0.005;
/// 0.05 % in and out, % of the deposit.
const FEE_PCT: f64 = 0.1;
/// Binance over OKX must lie this close to the unit the names say.
const UNIT_WIDE: f64 = 0.05;
const EPS: f64 = 1e-12;

/// The coins of Binance's name one of OKX's name stands for: the prefix Binance's name carries and OKX's does not, else one.
#[must_use]
pub fn unit_of(coin: &str, okx: &str) -> f64 {
    let base = coin.strip_suffix("USDT").unwrap_or(coin);
    let ob = okx.strip_suffix("-USDT-SWAP").unwrap_or(okx);
    [("1000000", 1e6), ("10000", 1e4), ("1000", 1e3)]
        .iter()
        .find(|(p, _)| base.strip_prefix(p) == Some(ob))
        .map_or(1.0, |x| x.1)
}

/// PS-1527 point 5: the standing difference is within 5 % of the unit, else it is another asset.
#[must_use]
pub fn same_asset(st: f64, unit: f64) -> bool {
    (st / unit - 1.0).abs() <= UNIT_WIDE
}

/// The two limits in OKX's price: Binance's price less 0.5 % (by the standing difference), and the nearer of that and OKX's own price
/// band around its price a second before the trigger.
#[must_use]
pub fn limits(dir: f64, le: f64, st: f64, okx_1s: f64, band: f64) -> (f64, f64) {
    let plain = le * (1.0 - dir * LIMIT) / st;
    let edge = okx_1s * (1.0 + dir * band);
    let cell = if dir > 0.0 {
        plain.min(edge)
    } else {
        plain.max(edge)
    };
    (plain, cell)
}

/// `p` is a price a taker of direction `dir` pays at the limit `lim` or better.
#[must_use]
pub fn inside(dir: f64, p: f64, lim: f64) -> bool {
    dir * (lim / p - 1.0) >= -1e-9
}

/// The files of one coin's day.
pub struct Day<'a> {
    /// Binance, the tick store
    pub bn: &'a Prints,
    /// Binance as the vendor received it (the trigger print's lateness)
    pub vbn: &'a Prints,
    pub okx: &'a Prints,
    /// the OKX hours the vendor has
    pub have: &'a BTreeSet<i64>,
    pub from: i64,
    pub to: i64,
    /// nothing at or after this ms is read
    pub cap: i64,
}

#[derive(Clone, Copy, Debug)]
pub struct Contract {
    pub band: f64,
    pub unit: f64,
}

/// Which walk: with OKX's band in the limit; and either every print of the tape with one order a coin and side at a time, or only the
/// moments of a given list (the check against the critic's count, whose list already had its own positions).
#[derive(Clone, Copy, Debug)]
pub struct Walk<'a> {
    pub banded: bool,
    pub only: Option<&'a BTreeSet<(i64, bool)>>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Counts {
    /// ms with a move and a gap whose standing difference is another asset's
    pub another_asset: usize,
    /// ms with a move and no standing difference
    pub no_standing: usize,
    /// triggers with no OKX price a second before
    pub no_okx_1s: usize,
}

impl std::ops::AddAssign for Counts {
    fn add_assign(&mut self, o: Counts) {
        self.another_asset += o.another_asset;
        self.no_standing += o.no_standing;
        self.no_okx_1s += o.no_okx_1s;
    }
}

/// One order and what became of it. `net` is the trade's result in %, held only for its spread.
#[derive(Clone, Copy, Debug)]
pub struct Order {
    pub t: i64,
    pub dir: f64,
    pub st: f64,
    pub le: f64,
    pub lim: f64,
    pub arrive: i64,
    pub late: f64,
    /// price (OKX's units) and ms after the arrival
    pub fill: Option<(f64, i64)>,
    pub net: f64,
}

fn side_price(p: &Prints, at: usize, sell: bool) -> Option<f64> {
    (0..at).rev().find(|&k| p.sell[k] == sell).map(|k| p.p[k])
}

/// The first taker of our side strictly after the arrival, within a second: his price if it is at the limit or better, else no trade.
#[must_use]
pub fn fill(okx: &Prints, dir: f64, lim: f64, arrive: i64) -> Option<(f64, i64)> {
    let want = dir < 0.0;
    let k = (okx.upto(arrive)..okx.upto(arrive + FILL_MS)).find(|&k| okx.sell[k] == want)?;
    inside(dir, okx.p[k], lim).then(|| (okx.p[k], okx.t[k] - arrive))
}

/// The page's exits on the prints of those who leave, made after our arrival: OKX reached Binance, or Binance is back at our entry, or OKX
/// stands as far against us as the gap was wide; priced at the first such OKX print 60 ms or more after the call. Returns (ms, OKX price).
#[must_use]
pub fn exit(d: &Day, dir: f64, st: f64, le: f64, e: f64, arrive: i64) -> (i64, f64) {
    let (bn, okx) = (d.bn, d.okx);
    let leave_sell = dir > 0.0;
    let eb = e * st;
    let gap = dir * (le / eb - 1.0);
    let end = end_of(arrive, d.have).min(d.cap);
    let (mut i, mut j) = (bn.upto(arrive), okx.upto(arrive));
    let (mut b, mut y): (Option<f64>, Option<f64>) = (None, None);
    loop {
        let nb = bn.t.get(i).copied().unwrap_or(i64::MAX);
        let ny = okx.t.get(j).copied().unwrap_or(i64::MAX);
        let now = nb.min(ny);
        if now >= end {
            break;
        }
        // whole ms at once: the state after the ms
        while bn.t.get(i) == Some(&now) {
            if bn.sell[i] == leave_sell {
                b = Some(bn.p[i]);
            }
            i += 1;
        }
        while okx.t.get(j) == Some(&now) {
            if okx.sell[j] == leave_sell {
                y = Some(okx.p[j]);
            }
            j += 1;
        }
        let back = b.is_some_and(|p| dir * (p / eb - 1.0) <= EPS);
        let reached = matches!((b, y), (Some(p), Some(q)) if dir * (p / (q * st) - 1.0) <= EPS);
        let stop = y.is_some_and(|q| dir * (q * st / eb - 1.0) <= -gap + EPS);
        if back || reached || stop {
            let from = okx.t.partition_point(|&t| t < now + EXIT_MS);
            if let Some(k) = (from..okx.len()).find(|&k| okx.sell[k] == leave_sell) {
                return (okx.t[k].min(end), okx.p[k]);
            }
            break;
        }
    }
    // closed at the last print of the file: the leaving side's, else any
    let (a, z) = (okx.upto(arrive), okx.upto(end - 1));
    let k = (a..z)
        .rev()
        .find(|&k| okx.sell[k] == leave_sell)
        .or_else(|| z.checked_sub(1));
    k.map_or((arrive, e), |k| (okx.t[k].max(arrive), okx.p[k]))
}

/// The orders of one coin's day.
#[must_use]
pub fn walk(d: &Day, c: Contract, w: Walk, counts: &mut Counts) -> Vec<Order> {
    let bn = d.bn;
    let rf = refs(bn);
    let mut out = Vec::new();
    // one order a coin and side; unfilled, none until the print has stood under 2.5 %; one trigger a ms
    let mut busy = [i64::MIN; 2];
    // (the unfilled order's ms, the first later ms with a print under 2.5 %)
    let mut wait = [None::<(i64, i64)>; 2];
    let mut done = [i64::MIN; 2];
    // a burst has thousands of prints: what a second, a ms or an index fixes is computed once
    let mut held: (i64, Option<f64>) = (i64::MIN, None);
    let mut calm: (i64, Option<f64>) = (i64::MIN, None);
    let mut lagged: ((i64, u64, bool), f64) = ((i64::MIN, 0, false), f64::NAN);
    let mut entering: ((usize, bool), Option<f64>) = ((usize::MAX, false), None);
    // the last price of Binance's takers who bought and who sold, up to print `i`
    let mut sides = [None::<f64>; 2];
    let mut told = [(i64::MIN, false); 2];
    for i in 0..bn.len() {
        let t = bn.t[i];
        sides[usize::from(bn.sell[i])] = Some(bn.p[i]);
        if t < d.from || t >= d.to {
            continue;
        }
        let Some(r) = rf[i] else { continue };
        let mv = move_of(bn, r, i);
        for (s, side) in [-1.0, 1.0].into_iter().enumerate() {
            if let Some((at, under)) = &mut wait[s] {
                if side * mv < MOVE - EPS && t > *at {
                    *under = (*under).min(t);
                }
            }
        }
        if mv.abs() < MOVE - EPS {
            continue;
        }
        let dir = mv.signum();
        let s = usize::from(dir > 0.0);
        // the print must have stood under 2.5 % before this ms: a ms is one moment
        if done[s] == t || wait[s].is_some_and(|x| x.1 >= t) || t <= busy[s] {
            continue;
        }
        if w.only.is_some_and(|x| !x.contains(&(t, dir > 0.0))) {
            continue;
        }
        let ref_second = bn.t[r].div_euclid(1_000);
        if held.0 != ref_second {
            held = (ref_second, standing(bn, d.okx, bn.t[r]));
        }
        let Some(st) = held.1 else {
            if told[s] != (t, false) {
                told[s] = (t, false);
                counts.no_standing += 1;
            }
            continue;
        };
        let second = t.div_euclid(1_000);
        if calm.0 != second {
            calm = (second, calm_median(d.vbn, second * 1_000));
        }
        let key = (t, bn.p[i].to_bits(), bn.sell[i]);
        if lagged.0 != key {
            lagged = (key, lag_of(d.vbn, t, bn.p[i], bn.sell[i]));
        }
        let late = calm.1.map_or(f64::NAN, |m| lagged.1 - m);
        let arrive = t + if late > LATE_MS {
            5 + late.round() as i64
        } else {
            ARRIVE_MS
        };
        let known = (d.okx.upto(arrive - OKX_FEED_MS), dir < 0.0);
        if entering.0 != known {
            entering = (known, side_price(d.okx, known.0, known.1));
        }
        let (Some(en), Some(le)) = (entering.1, sides[usize::from(dir > 0.0)]) else {
            continue;
        };
        if dir * (le / (en * st) - 1.0) < GAP - EPS {
            continue;
        }
        if !same_asset(st, c.unit) {
            if told[s] != (t, true) {
                told[s] = (t, true);
                counts.another_asset += 1;
            }
            continue;
        }
        let Some(k) = d.okx.upto(t - 1_000).checked_sub(1) else {
            counts.no_okx_1s += 1;
            done[s] = t;
            continue;
        };
        done[s] = t;
        let (plain, cell) = limits(dir, le, st, d.okx.p[k], c.band);
        let lim = if w.banded { cell } else { plain };
        let got = fill(d.okx, dir, lim, arrive);
        let mut net = f64::NAN;
        match got {
            None => wait[s] = Some((t, i64::MAX)),
            Some((e, _)) => {
                let (x, px) = exit(d, dir, st, le, e, arrive);
                net = dir * (px / e - 1.0) * 100.0 - FEE_PCT;
                if w.only.is_none() {
                    busy[s] = x;
                }
            }
        }
        out.push(Order {
            t,
            dir,
            st,
            le,
            lim,
            arrive,
            late,
            fill: got,
            net,
        });
    }
    out
}

/// PS-1527 point 2: the smaller of (B) the book's last state at or before the arrival less what takers of our side printed at the limit
/// between it and the arrival, not under zero, and (C) the first state after the arrival plus what they printed between the arrival and it.
#[must_use]
pub fn size(before: f64, printed_before: f64, after: Option<f64>, printed_after: f64) -> f64 {
    let b = (before - printed_before).max(0.0);
    after.map_or(b, |a| b.min(a + printed_after))
}

/// $ of the takers of our side at the limit or better in `(lo, hi]`. OKX's trade file counts contracts: `mult` coins in one.
#[must_use]
pub fn printed(okx: &Prints, dir: f64, mult: f64, lim: f64, lo: i64, hi: i64) -> f64 {
    let want = dir < 0.0;
    let contracts = (okx.upto(lo)..okx.upto(hi))
        .filter(|&k| okx.sell[k] == want && inside(dir, okx.p[k], lim))
        .map(|k| okx.usd[k])
        .sum::<f64>();
    contracts * mult + 0.0
}

/// Who went to whom after a fill: the gap at the arrival (Binance against the price paid), and at + 1 s and + 5 s how far OKX came our
/// way from that price and how far Binance came back, log %.
#[derive(Clone, Copy, Debug, Default)]
pub struct Who {
    pub gap: f64,
    pub okx: [f64; 2],
    pub bn: [f64; 2],
}

fn last(p: &Prints, at: i64) -> Option<f64> {
    p.upto(at).checked_sub(1).map(|k| p.p[k])
}

fn middle(p: &Prints, at: i64) -> Option<f64> {
    let n = p.upto(at);
    Some((side_price(p, n, false)? + side_price(p, n, true)?) / 2.0)
}

/// `mids`: by the middle of the two sides' last prints in place of the last print.
#[must_use]
pub fn who(d: &Day, o: &Order, mids: bool) -> Option<Who> {
    let price: fn(&Prints, i64) -> Option<f64> = if mids { middle } else { last };
    let e = o.fill?.0 * o.st;
    let l = |a: f64, b: f64| o.dir * (a / b).ln() * 100.0;
    let at_arrive = price(d.bn, o.arrive)?;
    let mut out = Who {
        gap: l(at_arrive, e),
        ..Who::default()
    };
    for (h, after) in [1_000, 5_000].into_iter().enumerate() {
        out.okx[h] = l(price(d.okx, o.arrive + after)? * o.st, e);
        out.bn[h] = l(at_arrive, price(d.bn, o.arrive + after)?);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tape(x: &[(i64, f64, bool)]) -> Prints {
        let mut p = Prints::default();
        for &(t, price, sell) in x {
            p.push(t, price, sell, price, 0.0);
        }
        p
    }

    const AT: i64 = 3_600_000 * 500_000;

    /// OKX stands at 1.00 for eleven minutes (both sides), Binance too; then Binance jumps.
    fn base(jump: &[(i64, f64)], after: &[(i64, f64, bool)]) -> (Prints, Prints) {
        let (mut bn, mut okx) = (Vec::new(), Vec::new());
        for k in 0..=660 {
            let t = AT + k * 1_000;
            bn.push((t, 1.0, k % 2 == 0));
            okx.push((t, 1.0, k % 2 == 0));
        }
        for &(t, p) in jump {
            bn.push((AT + t, p, true));
            bn.push((AT + t, p, false));
        }
        for &(t, p, sell) in after {
            okx.push((AT + t, p, sell));
        }
        (tape(&bn), tape(&okx))
    }

    fn run(bn: &Prints, okx: &Prints, unit: f64) -> (Vec<Order>, Counts) {
        let have: BTreeSet<i64> = [AT / 3_600_000].into();
        let d = Day {
            bn,
            vbn: &Prints::default(),
            okx,
            have: &have,
            from: AT + 660_001,
            to: AT + 86_400_000,
            cap: i64::MAX,
        };
        let mut counts = Counts::default();
        let c = Contract { band: 0.05, unit };
        let out = walk(
            &d,
            c,
            Walk {
                banded: true,
                only: None,
            },
            &mut counts,
        );
        (out, counts)
    }

    #[test]
    fn the_first_taker_after_the_arrival_tells_the_fill_and_an_unfilled_order_blocks() {
        // Binance jumps 3 % at 700 s; OKX's first buyer after the arrival pays 1.04, over the limit, the next one would have paid 1.00
        let jumps = [(700_000, 1.03), (700_000, 1.031), (700_500, 1.03)];
        let (bn, okx) = base(&jumps, &[(700_070, 1.04, false), (700_080, 1.0, false)]);
        let (got, _) = run(&bn, &okx, 1.0);
        // one trigger a ms, and none at 700.5 s: the move never stood under 2.5 %
        assert_eq!(got.len(), 1);
        assert!(got[0].fill.is_none() && got[0].arrive == AT + 700_060);
        // a print under 2.5 % in the new jump's own ms does not lift the block
        let jumps = [(700_000, 1.03), (703_000, 1.0), (703_000, 1.031)];
        let (bn, okx) = base(&jumps, &[(700_070, 1.04, false), (702_000, 1.0, false)]);
        assert_eq!(run(&bn, &okx, 1.0).0.len(), 1);
        // back under 2.5 % in between: a new order, filled by the first taker after its arrival
        let jumps = [(700_000, 1.03), (703_000, 1.0), (705_000, 1.031)];
        let after = [
            (700_070, 1.04, false),
            (702_000, 1.0, false),
            (705_090, 1.0, false),
        ];
        let (bn, okx) = base(&jumps, &after);
        let (got, _) = run(&bn, &okx, 1.0);
        assert_eq!(got.len(), 2);
        assert_eq!(got[1].fill, Some((1.0, 30)));
    }

    #[test]
    fn the_size_is_the_smaller_of_the_two_states() {
        assert!((size(900.0, 300.0, Some(100.0), 50.0) - 150.0).abs() < 1e-9);
        assert!((size(900.0, 300.0, Some(700.0), 0.0) - 600.0).abs() < 1e-9);
        assert!(size(200.0, 300.0, Some(700.0), 0.0).abs() < 1e-9);
        assert!((size(200.0, 0.0, None, 0.0) - 200.0).abs() < 1e-9);
        let okx = tape(&[
            (1, 1.0, false),
            (2, 1.2, false),
            (3, 1.0, true),
            (4, 0.9, false),
        ]);
        // buying at 1.0 or better in (1, 4]: the print at 4 only (2 is over, 3 is a seller's), 10 coins a contract
        assert!((printed(&okx, 1.0, 10.0, 1.0, 1, 4) - 9.0).abs() < 1e-9);
    }

    #[test]
    fn a_ratio_off_the_unit_of_the_names_is_another_asset() {
        assert!((unit_of("1000PEPEUSDT", "PEPE-USDT-SWAP") - 1_000.0).abs() < 1e-9);
        assert!((unit_of("1000000MOGUSDT", "MOG-USDT-SWAP") - 1e6).abs() < 1e-9);
        assert!((unit_of("BBUSDT", "BB-USDT-SWAP") - 1.0).abs() < 1e-9);
        assert!((unit_of("1000XUSDT", "1000X-USDT-SWAP") - 1.0).abs() < 1e-9);
        assert!(same_asset(1_003.0, 1_000.0) && same_asset(0.96, 1.0));
        assert!(!same_asset(0.001_03, 1.0) && !same_asset(1.06, 1.0));
        // the whole walk: the same jump, asked as a coin of 1000: out and counted, no order
        let (bn, okx) = base(&[(700_000, 1.03)], &[(700_070, 1.0, false)]);
        let (got, counts) = run(&bn, &okx, 1_000.0);
        assert!(got.is_empty() && counts.another_asset == 1);
    }
}
