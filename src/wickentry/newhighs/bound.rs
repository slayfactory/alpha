//! `new-highs bound`: TK-1125, H-503 (= PS-1532), step 1 — a count, no money. Does a blow stop at the exchange's own bound of a market order, `marketTakeBound` from the MARK price? The object is the list of 2.5 %
//! (`wide.tsv`), the blows of `min_size_pct` and more, LYNUSDT out. The mark price is the close of the public one-minute candle before the blow's minute (known at the blow); beside it the lowest and highest value of the
//! blow's own minute (the width of the error) and the price 60 s before (the old reference). `d` = how far the extreme lies beyond the bound's price, % of that price, plus = beyond. The one test: the steps within
//! 0.25 of the bound against the steps from 0.5 to 2 on both sides, p by a draw of 3-day blocks; the placebos are the same count at a bound the coin does not have.

use super::bound_look;
use super::event::DAY_MS;
use super::stats::{binomial_tail, Rng, SEED};
use super::tables::bounds;
use super::tsv;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use crate::wickwalk::tape::CoinTape;
use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const MIN_MS: i64 = 60_000;
/// The steps of the count: this wide, from `-SPAN` to `SPAN`, % of the bound's price.
const STEP: f64 = 0.25;
const SPAN: f64 = 4.0;
const STEPS: usize = 32;
/// The test: `|d|` under `NEAR` against `FAR_FROM <= |d| < FAR_TO`.
const NEAR: f64 = 0.25;
const FAR_FROM: f64 = 0.5;
const FAR_TO: f64 = 2.0;
const DRAWS: usize = 10_000;
const BLOCK_DAYS: i64 = 3;
/// The window of the prints of a blow is at least this long from its first moving print.
const WINDOW_MS: i64 = 1_000;

#[derive(clap::Args, Debug)]
pub struct BoundArgs {
    /// the list of 2.5 % (`wide.tsv` of `new-highs events`)
    #[arg(long)]
    pub events: PathBuf,
    /// the exchange's settings by coin (`{sym: [marketTakeBound, ..]}`)
    #[arg(long)]
    pub exinfo: PathBuf,
    /// the public one-minute mark-price candles, `<dir>/<SYM>-1m-<YYYY-MM-DD>.csv`
    #[arg(long)]
    pub mark: PathBuf,
    /// the tick store (`<root>/<SYM>/<SYM>-<day>.tk`)
    #[arg(long)]
    pub root: PathBuf,
    /// the last day the tape is read to, days since 1970 (20805 = 18.12.2026)
    #[arg(long)]
    pub last_day: i64,
    /// the smallest blow counted, %
    #[arg(long, default_value_t = 8.0)]
    pub min_size_pct: f64,
    #[arg(long)]
    pub out: PathBuf,
    /// step 2: the live rule's lots (`lots.tsv` of `book flight --lots`) ..
    #[arg(long, requires = "orders")]
    pub lots: Option<PathBuf>,
    /// .. and the `blow-orders.tsv` of the passes they come from
    #[arg(long, num_args = 1..)]
    pub orders: Vec<PathBuf>,
}

/// What a distance is measured from.
pub const REFS: [&str; 4] = ["mark", "mark_own_low", "mark_own_high", "p60s"];

#[derive(Clone, Copy, Debug)]
pub struct Candle {
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

/// `open_time,open,high,low,close,..` by the minute's start, ms; a header line is skipped.
pub fn parse_candles(text: &str, out: &mut HashMap<i64, Candle>) {
    for line in text.lines() {
        let mut c = line.split(',');
        let Some(Ok(t)) = c.next().map(str::parse::<i64>) else {
            continue;
        };
        let mut x = c.skip(1).map(str::parse::<f64>);
        let (Some(Ok(high)), Some(Ok(low)), Some(Ok(close))) = (x.next(), x.next(), x.next())
        else {
            continue;
        };
        out.insert(t.div_euclid(MIN_MS), Candle { high, low, close });
    }
}

/// The price a market order of the blow's way cannot pass: `sd` = +1 a fall (market sells), -1 a rise.
pub fn bound_price(reference: f64, bound: f64, sd: i8) -> f64 {
    reference * (1.0 - f64::from(sd) * bound)
}

/// How far `e` lies beyond the bound's price, % of it; plus = beyond.
pub fn beyond_pct(e: f64, reference: f64, bound: f64, sd: i8) -> f64 {
    let bp = bound_price(reference, bound, sd);
    f64::from(sd) * (bp - e) / bp * 100.0
}

/// The price 60 s before the blow from the extreme's distance to it, %.
pub fn p60_of(e: f64, dist_pct: f64, sd: i8) -> f64 {
    e / (1.0 - f64::from(sd) * dist_pct / 100.0)
}

/// The step of `d`, none outside the span.
pub fn step_of(d: f64) -> Option<usize> {
    (-SPAN..SPAN)
        .contains(&d)
        .then(|| usize_from_f64(((d + SPAN) / STEP).floor()).min(STEPS - 1))
}

/// (near, beside) of one distance: 1 in the part it falls into.
pub fn part_of(d: f64) -> (u32, u32) {
    let a = d.abs();
    (
        u32::from((-NEAR..NEAR).contains(&d)),
        u32::from((FAR_FROM..FAR_TO).contains(&a)),
    )
}

/// The density at the bound over the density beside it.
pub fn ratio(near: f64, beside: f64) -> Option<f64> {
    (beside > 0.0).then(|| (near / (2.0 * NEAR)) / (beside / (2.0 * (FAR_TO - FAR_FROM))))
}

/// The one-sided p of "no crowd": the share of draws of the blocks whose ratio is not over 1.
pub fn p_of_blocks(blocks: &[(f64, f64)]) -> Option<f64> {
    if blocks.is_empty() {
        return None;
    }
    let mut rng = Rng(SEED);
    let mut not_over = 0usize;
    for _ in 0..DRAWS {
        let (mut n, mut b) = (0.0, 0.0);
        for _ in 0..blocks.len() {
            if let Some(&(x, y)) = blocks.get(rng.below(blocks.len())) {
                n += x;
                b += y;
            }
        }
        // no print beside and some near is a crowd; nothing in either is not
        let over = ratio(n, b).map_or(n > 0.0, |r| r > 1.0);
        not_over += usize::from(!over);
    }
    Some(f64_from_usize(not_over + 1) / f64_from_usize(DRAWS + 1))
}

#[derive(Clone, Debug)]
pub struct Blow {
    pub sym: String,
    pub sd: i8,
    pub t_blow: i64,
    pub t_e: i64,
    pub e: f64,
    pub size_pct: f64,
    pub bound: f64,
    /// by `REFS`
    pub refs: [Option<f64>; 4],
}

impl Blow {
    pub fn d(&self, reference: usize, bound: f64) -> Option<f64> {
        let q = self.refs.get(reference).copied().flatten()?;
        Some(beyond_pct(self.e, q, bound, self.sd))
    }

    pub fn side(&self) -> &'static str {
        if self.sd > 0 {
            "long"
        } else {
            "short"
        }
    }
}

/// A count at a bound: the coin's own, or one it does not have. `None` = the blow is not of this count.
pub const CENTRES: [&str; 5] = ["own", "10_on_15", "15_on_10", "swap", "12.5_on_all"];

pub fn centre_bound(centre: &str, own: f64) -> Option<f64> {
    let is = |b: f64| (own - b).abs() < 1e-9;
    match centre {
        "own" => Some(own),
        "10_on_15" => is(0.15).then_some(0.10),
        "15_on_10" => is(0.10).then_some(0.15),
        "swap" => {
            if is(0.15) {
                Some(0.10)
            } else {
                is(0.10).then_some(0.15)
            }
        }
        "12.5_on_all" => Some(0.125),
        _ => None,
    }
}

fn candles(dir: &Path, sym: &str, days: &[i64]) -> HashMap<i64, Candle> {
    let mut out = HashMap::new();
    for &d in days {
        let path = dir.join(format!("{sym}-1m-{}.csv", date(d)));
        if let Ok(text) = std::fs::read_to_string(path) {
            parse_candles(&text, &mut out);
        }
    }
    out
}

/// `YYYY-MM-DD` of a day since 1970.
pub fn date(day: i64) -> String {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The blows of the list, their references filled; the counts of what fell out go to `left`.
fn blows(a: &BoundArgs, left: &mut BTreeMap<&'static str, usize>) -> Result<Vec<Blow>> {
    let table = tsv::read(&a.events)?;
    table.require(&["sym", "sd", "t_blow", "t_e", "e_e8", "size_pct", "dist_60s"])?;
    let bounds = bounds(&a.exinfo)?;
    let mut by_sym: BTreeMap<String, Vec<(Blow, Option<f64>)>> = BTreeMap::new();
    for r in table.rows() {
        let sym = r.str("sym");
        let size = r
            .f("size_pct")
            .ok_or_else(|| anyhow!("{sym}: no size_pct"))?;
        let out = if sym == "LYNUSDT" {
            Some("lynusdt")
        } else if size < a.min_size_pct {
            Some("under_min_size")
        } else if !bounds.contains_key(sym) {
            Some("no_bound")
        } else {
            None
        };
        if let Some(why) = out {
            *left.entry(why).or_default() += 1;
            continue;
        }
        let b = Blow {
            sym: sym.to_string(),
            sd: if r.i("sd") > 0 { 1 } else { -1 },
            t_blow: r.i("t_blow"),
            t_e: r.i("t_e"),
            e: f64_from_i64(r.i("e_e8")) / 1e8,
            size_pct: size,
            bound: bounds.get(sym).copied().unwrap_or(0.0),
            refs: [None; 4],
        };
        by_sym
            .entry(sym.to_string())
            .or_default()
            .push((b, r.f("dist_60s")));
    }
    let mut out = Vec::new();
    for (sym, list) in by_sym {
        let mut days: Vec<i64> = list
            .iter()
            .flat_map(|(b, _)| [b.t_blow - MIN_MS, b.t_blow].map(|t| t.div_euclid(DAY_MS)))
            .collect();
        days.sort_unstable();
        days.dedup();
        let marks = candles(&a.mark, &sym, &days);
        for (mut b, dist60) in list {
            let m = b.t_blow.div_euclid(MIN_MS);
            let own = marks.get(&m);
            b.refs = [
                marks.get(&(m - 1)).map(|c| c.close),
                own.map(|c| c.low),
                own.map(|c| c.high),
                dist60.map(|x| p60_of(b.e, x, b.sd)),
            ];
            if b.refs[0].is_none() {
                *left.entry("no_mark_minute").or_default() += 1;
                continue;
            }
            out.push(b);
        }
    }
    Ok(out)
}

/// The counts of the steps.
fn steps_table(blows: &[Blow]) -> String {
    let mut s = String::from("side\tbounds\treference\tcentre\tstep_from\tblows\n");
    for side in ["both", "long", "short"] {
        for group in ["all", "10", "15"] {
            for (k, reference) in REFS.iter().enumerate() {
                for centre in CENTRES {
                    let mut n = [0usize; STEPS];
                    for b in blows.iter().filter(|b| of(b, side, group)) {
                        let d = centre_bound(centre, b.bound).and_then(|c| b.d(k, c));
                        if let Some(slot) = d.and_then(step_of).and_then(|i| n.get_mut(i)) {
                            *slot += 1;
                        }
                    }
                    for (i, n) in n.iter().enumerate() {
                        let from = -SPAN + STEP * f64_from_usize(i);
                        let _ = writeln!(s, "{side}\t{group}\t{reference}\t{centre}\t{from}\t{n}");
                    }
                }
            }
        }
    }
    s
}

pub(super) fn of(b: &Blow, side: &str, group: &str) -> bool {
    let side_ok = side == "both" || side == b.side();
    let group_ok = match group {
        "10" => (b.bound - 0.10).abs() < 1e-9,
        "15" => (b.bound - 0.15).abs() < 1e-9,
        _ => true,
    };
    side_ok && group_ok
}

/// One row of the test.
pub(super) struct Test {
    pub(super) blows: usize,
    pub(super) near: usize,
    pub(super) beside: usize,
    pub(super) ratio: Option<f64>,
    pub(super) p: Option<f64>,
}

pub(super) fn test(
    blows: &[Blow],
    side: &str,
    group: &str,
    reference: usize,
    centre: &str,
) -> Test {
    let first = blows.iter().map(|b| b.t_blow).min().unwrap_or(0) / DAY_MS;
    let mut blocks: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
    let (mut count, mut near, mut beside) = (0usize, 0usize, 0usize);
    for b in blows.iter().filter(|b| of(b, side, group)) {
        let Some(d) = centre_bound(centre, b.bound).and_then(|c| b.d(reference, c)) else {
            continue;
        };
        let (n, w) = part_of(d);
        count += 1;
        near += usize::from(n == 1);
        beside += usize::from(w == 1);
        let slot = blocks
            .entry((b.t_blow / DAY_MS - first) / BLOCK_DAYS)
            .or_default();
        slot.0 += f64::from(n);
        slot.1 += f64::from(w);
    }
    let blocks: Vec<(f64, f64)> = blocks.into_values().collect();
    Test {
        blows: count,
        near,
        beside,
        ratio: ratio(f64_from_usize(near), f64_from_usize(beside)),
        p: p_of_blocks(&blocks),
    }
}

pub fn num(x: Option<f64>) -> String {
    x.map_or(String::new(), |x| format!("{x:.5}"))
}

fn tests_table(blows: &[Blow]) -> String {
    let mut s = String::from(
        "side\tbounds\treference\tcentre\tblows\tnear\tbeside\tratio\tp_blocks\tp_flat\n",
    );
    // under a flat density the near part is this share of the two
    let flat = 2.0 * NEAR / (2.0 * NEAR + 2.0 * (FAR_TO - FAR_FROM));
    for side in ["both", "long", "short"] {
        for group in ["all", "10", "15"] {
            for (k, reference) in REFS.iter().enumerate() {
                for centre in CENTRES {
                    let t = test(blows, side, group, k, centre);
                    let p_flat = binomial_tail(t.near, t.near + t.beside, flat);
                    let _ = writeln!(
                        s,
                        "{side}\t{group}\t{reference}\t{centre}\t{}\t{}\t{}\t{}\t{}\t{p_flat:.5}",
                        t.blows,
                        t.near,
                        t.beside,
                        num(t.ratio),
                        num(t.p)
                    );
                }
            }
        }
    }
    s
}

/// The rule written before the count: a ratio of 2 or more with p under 0.01 and both placebos under 1.3.
fn gate(blows: &[Blow]) -> String {
    let t = |centre| test(blows, "both", "all", 0, centre);
    let (own, swap, mid) = (t("own"), t("swap"), t("12.5_on_all"));
    let passes = own.ratio.is_some_and(|r| r >= 2.0)
        && own.p.is_some_and(|p| p < 0.01)
        && [swap.ratio, mid.ratio]
            .iter()
            .all(|r| r.is_some_and(|r| r < 1.3));
    format!(
        "ratio {} p {} swap {} 12.5 {} step2 {}\n",
        num(own.ratio),
        num(own.p),
        num(swap.ratio),
        num(mid.ratio),
        if passes { "goes" } else { "not built" }
    )
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let (a, b) = (v.get(n.checked_sub(1)? / 2)?, v.get(n / 2)?);
    Some(f64::midpoint(*a, *b))
}

/// The prints of the blows whose extreme lies beyond the bound: how many, their $, the first after how many ms, and whether the mark price of the blow's own minute covers the extreme.
fn beyond_table(a: &BoundArgs, blows: &[Blow]) -> String {
    let mut s = String::from(
        "sym\tsd\tt_blow\tbound\tsize_pct\td_pct\tprints\tprints_beyond\tusd\tusd_beyond\tfirst_beyond_ms\tmed_usd_beyond\tmed_usd_inside\ttaker_share_beyond\tmark_move_pct\td_pct_own_mark\n",
    );
    let mut tape: Option<(String, CoinTape)> = None;
    for b in blows {
        let Some(d) = b.d(0, b.bound) else { continue };
        if d <= 0.0 {
            continue;
        }
        if tape.as_ref().is_none_or(|t| t.0 != b.sym) {
            tape = Some((
                b.sym.clone(),
                CoinTape::with_last_day(&a.root, &b.sym, a.last_day),
            ));
        }
        let Some((_, tape)) = tape.as_mut() else {
            continue;
        };
        let end = b.t_e.max(b.t_blow + WINDOW_MS);
        let (sl, usd, bm) = tape.slice_usd_bm(b.t_blow, end + 1, b.t_blow);
        let mark = b.refs[0].unwrap_or(0.0);
        let bp = bound_price(mark, b.bound, b.sd);
        let (mut all, mut inside, mut over) = (0.0, Vec::new(), Vec::new());
        let (mut first, mut taker) = (None, 0.0);
        for ((&t, &p), (&v, &m)) in sl.t.iter().zip(&sl.pe8).zip(usd.iter().zip(&bm)) {
            all += v;
            if f64::from(b.sd) * (bp - f64_from_i64(p) / 1e8) > 0.0 {
                first.get_or_insert(t - b.t_blow);
                // the aggressor of the blow's way: a sell hit the bid (the buyer was the maker) on a fall
                if m == (b.sd > 0) {
                    taker += v;
                }
                over.push(v);
            } else {
                inside.push(v);
            }
        }
        let usd_over: f64 = over.iter().sum();
        // the own minute's mark in the blow's way, and what of the excess is left when the bound is counted from it
        let far = b.refs.get(if b.sd > 0 { 1 } else { 2 }).copied().flatten();
        let moved = far.map(|q| f64::from(b.sd) * (mark - q) / mark * 100.0);
        let d_own = far.map(|q| beyond_pct(b.e, q, b.bound, b.sd));
        let _ = writeln!(
            s,
            "{}\t{}\t{}\t{}\t{:.3}\t{d:.3}\t{}\t{}\t{all:.0}\t{usd_over:.0}\t{}\t{}\t{}\t{}\t{}\t{}",
            b.sym,
            b.sd,
            b.t_blow,
            b.bound,
            b.size_pct,
            sl.t.len(),
            over.len(),
            tsv::opt(first),
            num(median(over)),
            num(median(inside)),
            num((usd_over > 0.0).then(|| taker / usd_over)),
            num(moved),
            num(d_own),
        );
    }
    s
}

fn blows_table(blows: &[Blow]) -> String {
    let mut s = String::from(
        "sym\tsd\tt_blow\tbound\tsize_pct\td_mark\td_mark_own_low\td_mark_own_high\td_p60s\n",
    );
    for b in blows {
        let _ = write!(
            s,
            "{}\t{}\t{}\t{}\t{:.3}",
            b.sym, b.sd, b.t_blow, b.bound, b.size_pct
        );
        for k in 0..REFS.len() {
            let _ = write!(s, "\t{}", num(b.d(k, b.bound)));
        }
        s.push('\n');
    }
    s
}

pub fn run(a: &BoundArgs) -> Result<()> {
    let mut left = BTreeMap::new();
    let blows = blows(a, &mut left)?;
    std::fs::create_dir_all(&a.out).context("out dir")?;
    let mut counts = format!("counted\t{}\n", blows.len());
    for (why, n) in &left {
        let _ = writeln!(counts, "{why}\t{n}");
    }
    let gate = gate(&blows);
    for (name, text) in [
        ("counts", counts),
        ("blows", blows_table(&blows)),
        ("steps", steps_table(&blows)),
        ("test", tests_table(&blows)),
        ("gate", gate.clone()),
        ("beyond", beyond_table(a, &blows)),
    ] {
        std::fs::write(a.out.join(format!("bound-{name}.tsv")), text)?;
    }
    if let Some(lots) = &a.lots {
        for (name, text) in bound_look::tables(lots, &a.orders, &a.root, a.last_day, &blows)? {
            std::fs::write(a.out.join(format!("bound-{name}.tsv")), text)?;
        }
    }
    print!("counted {}: {gate}", blows.len());
    Ok(())
}

#[cfg(test)]
#[path = "bound_tests.rs"]
mod tests;
