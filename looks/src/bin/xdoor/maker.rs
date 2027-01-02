//! TK-1129 `kb/task/TK-1129/maker-exit.md` (H-661): the colour exit asks a maker's price first. A post-only limit at our side's
//! best price for `ms`, the rest by market; the stop on the exchange stands all the time. Registered: `P-42` PS-1581.
//!
//! The arms are the money pass's scenario `maker` (`xdoor money ... 4,11,294:maker`), beside the untouched `lim`.
//! `xdoor maker-sum maker-*.tsv` - by arm, set, span and side: what the colour lots met.

use std::collections::BTreeMap;

use anyhow::{bail, ensure, Context, Result};

use super::late::{Left, Plan};
use super::{Sale, MAKER, TAKER, WORD_MS};

#[cfg(test)]
#[path = "maker_tests.rs"]
mod tests;

/// A print stamped this long before the decision is known at it (the news of a print).
const KNOWN_MS: i64 = 2;
/// The order's $ is the lot's, at most version 4's ceiling (`alpha-rows` deals no more).
const CAP: f64 = 500.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Maker {
    /// how long the order rests before the market sale
    pub ms: i64,
    /// steps from our side's best price towards the other side
    pub nearer: i64,
    /// the upper bound: a print AT the price fills, not a step past it
    pub at_price: bool,
}

/// What the order met.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) struct Met {
    /// post-only would have taken
    pub refused: bool,
    /// the stop was reached first
    pub stopped: bool,
    /// the share of the order's coins the maker's price took
    pub filled: f64,
    /// our price, and the price of the market sale of what was left (0 where there was none)
    pub price: f64,
    pub rest_price: f64,
}

/// The last print of a taker who would meet our resting order (long: a buying taker), known at the decision `t`: (print, price).
pub(super) fn quote(sale: &Sale, t: i64) -> Option<(usize, f64)> {
    let (tape, sold) = (sale.tape, sale.e.sd > 0);
    let end = tape.at(t - KNOWN_MS + 1);
    (0..end)
        .rev()
        .find(|&j| tape.maker(j) != sold)
        .map(|j| (j, tape.px(j)))
}

/// The other side's last print after print `q`, not after `until` ms: long, the bid as the book meets our order.
fn other_side(sale: &Sale, q: usize, until: i64) -> Option<f64> {
    let (tape, sold) = (sale.tape, sale.e.sd > 0);
    (q + 1..tape.at(until + 1))
        .rev()
        .find(|&j| tape.maker(j) == sold)
        .map(|j| tape.px(j))
}

/// The coins of the order: the lot's less what the take had by `at`.
fn coins(sale: &Sale, from: i64, at: i64) -> f64 {
    let e = sale.e;
    let size = e.size.min(CAP);
    let (_, share, quals) = sale.take(from, at);
    let all = size / (e.p_in / super::E8);
    let taken: f64 = quals.iter().map(|q| q.1).sum();
    all - taken.min(all * share)
}

/// Takers who meet our price in `arrive..until`: the share of `want` coins they took, and the last one's ms.
fn fills(sale: &Sale, m: Maker, price: f64, arrive: i64, until: i64, want: f64) -> (f64, i64) {
    let (tape, sold) = (sale.tape, sale.e.sd > 0);
    let sd = f64::from(sale.e.sd);
    let need = if m.at_price { 0.0 } else { sale.step };
    let (mut j, mut got, mut last) = (tape.at(arrive), 0.0, arrive);
    while j < tape.t.len() && tape.ms(j) < until && got < want {
        if tape.maker(j) != sold && sd * (tape.px(j) - price) >= need - 1e-6 {
            got += tape.usd(j) / (tape.px(j) / super::E8);
            last = tape.ms(j);
        }
        j += 1;
    }
    if want <= 0.0 {
        return (1.0, arrive);
    }
    ((got / want).min(1.0), last)
}

/// The colour exit with the maker's order first. `from` = when the take may first fill.
pub(super) fn exit(plan: &Plan, sale: &Sale, m: Maker, from: i64) -> (Left, Met) {
    let (tape, level, decide) = (sale.tape, sale.level(), sale.decide);
    let sd = f64::from(sale.e.sd);
    let arrive = decide + plan.door.wait(tape, decide);
    let mut met = Met::default();
    let market = |send: i64, share: f64| {
        let (t, price) = sale.market(send + plan.door.wait(tape, send), share);
        (t, price, sale.net(price, TAKER))
    };
    let Some((q, best)) = quote(sale, decide) else {
        let (t, price) = sale.market(arrive, 1.0);
        met.rest_price = price;
        return (Left::at(t, sale.net(price, TAKER), false, false), met);
    };
    let price = best - sd * sale.step * alpha::wickwalk::num::f64_from_i64(m.nearer);
    met.price = price;
    if other_side(sale, q, arrive).is_some_and(|x| sd * (x - price) >= 0.0) {
        met.refused = true;
        let (t, p, net) = market(arrive + WORD_MS, 1.0);
        met.rest_price = p;
        return (Left::at(t, net, false, false), met);
    }
    let until = arrive + m.ms;
    let stop = sale.touch(tape.at(decide + 1), level, until);
    let end = stop.map_or(until, |i| tape.ms(i));
    let want = coins(sale, from, arrive);
    let (share, last) = fills(sale, m, price, arrive, end, want);
    met.filled = share;
    let made = share * sale.net(price, MAKER);
    if share >= 1.0 {
        return (Left::at(last, made, false, false), met);
    }
    match stop {
        Some(i) => {
            met.stopped = true;
            let (x, unfilled) = plan.stop_exit(sale, tape.ms(i) + 1);
            let net = made + (1.0 - share) * x.net;
            (Left::at(x.t, net, true, unfilled), met)
        }
        None => {
            let (t, p, net) = market(until, (1.0 - share) * want / coins_all(sale));
            met.rest_price = p;
            (Left::at(t, made + (1.0 - share) * net, false, false), met)
        }
    }
}

fn coins_all(sale: &Sale) -> f64 {
    sale.e.size / (sale.e.p_in / super::E8)
}

/// The upper end of the gain: every colour lot filled at once at our side's best price with the maker's fee.
pub(super) fn ceiling(plan: &Plan, sale: &Sale) -> (Left, Met) {
    let decide = sale.decide;
    match quote(sale, decide) {
        Some((q, best)) => {
            let bid = other_side(sale, q, decide).unwrap_or(0.0);
            let met = Met {
                filled: 1.0,
                price: best,
                rest_price: bid,
                ..Met::default()
            };
            (Left::at(decide, sale.net(best, MAKER), false, false), met)
        }
        None => {
            let arrive = decide + plan.door.wait(sale.tape, decide);
            let (t, price) = sale.market(arrive, 1.0);
            let left = Left::at(t, sale.net(price, TAKER), false, false);
            (left, Met::default())
        }
    }
}

/// The spread at the decision, a share of the price: our side's last print against the other side's.
pub(super) fn spread(sale: &Sale) -> Option<f64> {
    let (tape, sold) = (sale.tape, sale.e.sd > 0);
    let (_, ours) = quote(sale, sale.decide)?;
    let end = tape.at(sale.decide - KNOWN_MS + 1);
    let theirs = (0..end)
        .rev()
        .find(|&j| tape.maker(j) == sold)
        .map(|j| tape.px(j))?;
    Some(f64::from(sale.e.sd) * (ours - theirs) / ours)
}

/// What the colour lots of an arm, a set and a side met; sums over lots of the four grids.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Tally {
    /// all lots, and those that left by the colour
    pub lots: f64,
    pub colour: f64,
    pub full: f64,
    pub part: f64,
    pub refused: f64,
    pub stopped: f64,
    /// the shares filled and missed, added up
    pub filled: f64,
    pub missed: f64,
    /// bps against today's market sale: lost on the missed shares, gained on the filled ones (fee difference in)
    pub lost_bps: f64,
    pub gain_bps: f64,
    /// $ of the colour lots (the order, at most 500)
    pub usd: f64,
    /// the spreads at the decision, bps, and their number
    pub spread_bps: f64,
    pub spreads: f64,
}

const FIELDS: usize = 13;

impl Tally {
    fn fields(&self) -> [f64; FIELDS] {
        [
            self.lots,
            self.colour,
            self.full,
            self.part,
            self.refused,
            self.stopped,
            self.filled,
            self.missed,
            self.lost_bps,
            self.gain_bps,
            self.usd,
            self.spread_bps,
            self.spreads,
        ]
    }

    fn of(f: [f64; FIELDS]) -> Self {
        let [lots, colour, full, part, refused, stopped, filled, missed, lost_bps, gain_bps, usd, spread_bps, spreads] =
            f;
        Tally {
            lots,
            colour,
            full,
            part,
            refused,
            stopped,
            filled,
            missed,
            lost_bps,
            gain_bps,
            usd,
            spread_bps,
            spreads,
        }
    }

    pub fn add(&mut self, o: &Tally) {
        let mut f = self.fields();
        for (a, b) in f.iter_mut().zip(o.fields()) {
            *a += b;
        }
        *self = Tally::of(f);
    }

    /// One colour lot. `base` = today's market sale's price.
    pub fn colour_lot(&mut self, sale: &Sale, met: &Met, base: f64) {
        let sd = f64::from(sale.e.sd);
        let bps = |x: f64| sd * (x - base) / sale.e.p_in * 1e4;
        self.colour += 1.0;
        self.usd += sale.e.size.min(CAP);
        self.refused += f64::from(u8::from(met.refused));
        self.stopped += f64::from(u8::from(met.stopped));
        self.full += f64::from(u8::from(met.filled >= 1.0));
        self.part += f64::from(u8::from(met.filled > 0.0 && met.filled < 1.0));
        self.filled += met.filled;
        self.missed += 1.0 - met.filled;
        if met.filled > 0.0 {
            self.gain_bps += met.filled * (bps(met.price) + (TAKER - MAKER) * 1e4);
        }
        if met.filled < 1.0 && met.rest_price > 0.0 {
            self.lost_bps -= (1.0 - met.filled) * bps(met.rest_price);
        }
        if let Some(s) = spread(sale) {
            self.spread_bps += s * 1e4;
            self.spreads += 1.0;
        }
    }
}

/// `ground arm set side fields...`.
pub fn lines(ground: &str, tally: &BTreeMap<String, Tally>) -> String {
    let mut text = String::new();
    for (key, t) in tally {
        text.push_str(ground);
        text.push('\t');
        text.push_str(key);
        for x in t.fields() {
            text.push_str(&format!("\t{x:.6}"));
        }
        text.push('\n');
    }
    text
}

fn add(by: &mut BTreeMap<(String, &'static str), Tally>, line: &str) -> Result<()> {
    let f: Vec<&str> = line.split('\t').collect();
    let [ground, arm, set, side, nums @ ..] = f.as_slice() else {
        bail!("a short line: {line}");
    };
    ensure!(nums.len() == FIELDS, "not {FIELDS} numbers: {line}");
    let mut x = [0.0; FIELDS];
    for (a, n) in x.iter_mut().zip(nums) {
        *a = n.parse().context("a number")?;
    }
    for span in ["year", super::span(ground)] {
        for side in ["all", side] {
            by.entry((format!("{arm}\t{set}\t{side}"), span))
                .or_default()
                .add(&Tally::of(x));
        }
    }
    Ok(())
}

/// A quarter of the four grids' lots and $.
pub fn sum(files: &[String]) -> Result<()> {
    let mut by = BTreeMap::new();
    for path in files {
        for line in std::fs::read_to_string(path)
            .with_context(|| path.clone())?
            .lines()
        {
            add(&mut by, line)?;
        }
    }
    println!("arm\tset\tside\tspan\tlots\tcolour\tfull\tpart\trefused\tstopped\tfilled_pct\tlost_bps\tgain_bps\tnotional\tspread_bps");
    for ((key, span), t) in by {
        let q = |x: f64| x / 4.0;
        let per = |x: f64, n: f64| if n > 0.0 { x / n } else { 0.0 };
        println!(
            "{key}\t{span}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.2}\t{:.2}\t{:.0}\t{:.3}",
            q(t.lots),
            q(t.colour),
            q(t.full),
            q(t.part),
            q(t.refused),
            q(t.stopped),
            100.0 * per(t.filled, t.colour),
            per(t.lost_bps, t.missed),
            per(t.gain_bps, t.filled),
            q(t.usd),
            per(t.spread_bps, t.spreads),
        );
    }
    Ok(())
}
