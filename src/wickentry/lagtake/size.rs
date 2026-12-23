//! TK-1125, H-515 / PS-1525 with its amendment 1 (PS-1527), October's blind step: the fills of the cell's own walk on OKX, their size from
//! the book, who went to whom, and the spread of the net % with its mean hidden. The trade is `okx`; here the files, the book and the table.
//! Note: `kb/task/TK-1125/okx-late.md`. Owner: «ну оставляй окекс тогда».
//!
//! No net %, no $ of a result is printed or written: the trade's result is held in memory for its spread alone.

use super::data::{prints, Vendor, BINANCE};
use super::okx::{
    printed, size, unit_of, walk as orders, who, Contract, Counts, Day, Order, Walk, Who,
};
use super::sim::{move_of, refs, Prints, DAY_MS, HOUR_MS, MOVE};
use crate::wickentry::book::hour::{self, Table};
use crate::wickentry::tape::{CoinTape, ROOT};
use anyhow::{Context, Result};
use clap::Args as ClapArgs;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const OKX: &str = "okx_futures";
/// Book files asked at once by one worker.
const AT_ONCE: usize = 4;
/// The last readable day of the tick store here: 31 October, the word's days stay unread.
const LAST_DAY: i64 = 20_757;
const CAP: i64 = (LAST_DAY + 1) * DAY_MS;
/// 30 September: October's day n is this plus n.
const SEP_30: i64 = 20_726;
/// The four days step 1 was first counted on: they pass no gate.
const OLD: [i64; 4] = [2, 10, 18, 26];
/// The walks: the page's cell, the same without OKX's band, the critic's list (the check).
const CELL: usize = 0;
const PLAIN: usize = 1;
const LIST: usize = 2;
/// The word's days over October's, and the floor of the word: trades at least this many times the sd² of the net %.
const WORD_DAYS: f64 = 48.0 / 31.0;
const FLOOR: f64 = 87.0;

#[derive(ClapArgs, Debug)]
pub struct Args {
    /// the crypto list: `bybit \t binance` names
    #[arg(long)]
    pub symbols: PathBuf,
    /// OKX's public instrument list: `ctVal`, `ctMult`, `floatPxLmtPct`, `listTime`
    #[arg(long)]
    pub instruments: PathBuf,
    /// October's days
    #[arg(long, value_delimiter = ',')]
    pub days: Vec<i64>,
    /// the critic's triggers (`coin t dir ...`): the same code is run on his list, to be matched against his count
    #[arg(long)]
    pub critic: Option<PathBuf>,
    #[arg(long, default_value = ROOT)]
    pub tick_root: PathBuf,
    #[arg(long, default_value_t = 5)]
    pub workers: usize,
    #[arg(long)]
    pub out: PathBuf,
}

/// The resting contracts of one side by price (the bit order of positive floats is their numeric order).
type Side = BTreeMap<u64, f64>;

#[derive(Debug, Default)]
pub struct Book {
    pub bids: Side,
    pub asks: Side,
}

impl Book {
    /// The best price a taker of direction `dir` would take.
    #[must_use]
    pub fn best(&self, dir: f64) -> Option<f64> {
        if dir > 0.0 {
            self.asks.keys().next()
        } else {
            self.bids.keys().next_back()
        }
        .map(|&k| f64::from_bits(k))
    }

    /// $ a taker of direction `dir` could take at `lim` or better; `mult` = coins in a contract.
    #[must_use]
    pub fn money(&self, dir: f64, lim: f64, mult: f64) -> f64 {
        let at = lim.to_bits();
        let sum = |r: std::collections::btree_map::Range<'_, u64, f64>| {
            r.map(|(&p, &q)| f64::from_bits(p) * q * mult).sum::<f64>()
        };
        let got = if dir > 0.0 {
            sum(self.asks.range(..=at))
        } else {
            sum(self.bids.range(at..))
        };
        // an empty sum of floats is -0.0
        got + 0.0
    }
}

/// Each message's time: the running maximum of the transaction (else event) times.
#[must_use]
pub fn times(t: &Table) -> Vec<i64> {
    let mut run = i64::MIN;
    t.messages
        .iter()
        .map(|m| {
            run = run.max(m.tx);
            run
        })
        .collect()
}

/// Walk the hour once. For every moment of `at` (ascending) `see` gets the time of the last message at or before it and the book after it;
/// `None` = no snapshot by then.
pub fn walk(t: &Table, at: &[i64], mut see: impl FnMut(usize, Option<(i64, &Book)>)) {
    let time = times(t);
    let mut book = Book::default();
    let (mut known, mut last, mut start, mut in_snap, mut next) = (false, 0, 0, false, 0);
    for (m, &now) in t.messages.iter().zip(&time) {
        while next < at.len() && at[next] < now {
            see(next, known.then_some((last, &book)));
            next += 1;
        }
        if next == at.len() {
            return;
        }
        if m.snap && !in_snap {
            book = Book::default();
            known = true;
        }
        in_snap = m.snap;
        for l in &t.levels[start..m.end] {
            let price = l.price as f64 / 10f64.powi(i32::from(l.price_dp));
            let side = if l.bid {
                &mut book.bids
            } else {
                &mut book.asks
            };
            if l.qty == 0 {
                side.remove(&price.to_bits());
            } else {
                side.insert(
                    price.to_bits(),
                    l.qty as f64 / 10f64.powi(i32::from(l.qty_dp)),
                );
            }
        }
        start = m.end;
        last = now;
    }
    while next < at.len() {
        see(next, known.then_some((last, &book)));
        next += 1;
    }
}

#[derive(Clone, Copy, Debug)]
struct Inst {
    mult: f64,
    band: f64,
    listed: i64,
}

fn instruments(path: &Path) -> Result<BTreeMap<String, Inst>> {
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let mut out = BTreeMap::new();
    for i in v["data"].as_array().context("no data")? {
        let word = |k: &str| i[k].as_str().unwrap_or("");
        let num = |k: &str| word(k).parse::<f64>().unwrap_or(f64::NAN);
        let (mult, band) = (num("ctVal") * num("ctMult"), num("floatPxLmtPct"));
        if mult.is_finite() && band.is_finite() {
            let listed = word("listTime").parse().unwrap_or(0);
            out.insert(word("instId").to_string(), Inst { mult, band, listed });
        }
    }
    Ok(out)
}

/// OKX's name of a Binance contract: the coin without its 1000 first, as the critic read it.
fn okx_name(m: &BTreeMap<String, Inst>, coin: &str) -> Option<String> {
    let base = coin.strip_suffix("USDT")?;
    let plain = ["1000000", "10000", "1000"]
        .iter()
        .find_map(|p| base.strip_prefix(p).filter(|r| !r.is_empty()))
        .unwrap_or(base);
    [plain, base]
        .iter()
        .map(|b| format!("{b}-USDT-SWAP"))
        .find(|s| m.contains_key(s))
}

/// The critic's moments by coin.
fn listed(path: &Path) -> Result<BTreeMap<String, BTreeSet<(i64, bool)>>> {
    let text = std::fs::read_to_string(path)?;
    let mut out: BTreeMap<String, BTreeSet<(i64, bool)>> = BTreeMap::new();
    for l in text.lines().skip(1) {
        let mut x = l.split('\t');
        let (coin, t, dir) = (x.next(), x.next(), x.next());
        let (Some(coin), Some(t), Some(dir)) = (coin, t, dir) else {
            anyhow::bail!("a short row: {l}");
        };
        out.entry(coin.to_string())
            .or_default()
            .insert((t.parse()?, dir.parse::<f64>()? > 0.0));
    }
    Ok(out)
}

/// One order of a walk with what the book and the tapes say of it.
#[derive(Clone, Debug)]
struct Rec {
    walk: usize,
    coin: String,
    /// October's day
    day: i64,
    o: Order,
    mult: f64,
    /// the state at or before the arrival and the first one after it: (ms, $ at the limit or better)
    before: Option<(i64, f64)>,
    after: Option<(i64, f64)>,
    printed_before: f64,
    printed_after: f64,
    last: Option<Who>,
    mid: Option<Who>,
}

impl Rec {
    fn size(&self) -> Option<f64> {
        let (_, b) = self.before?;
        let c = self.after.map(|x| x.1);
        Some(size(b, self.printed_before, c, self.printed_after))
    }
}

/// What one coin gave.
#[derive(Default)]
struct Coin {
    recs: Vec<Rec>,
    /// by walk and October's day
    counts: BTreeMap<(usize, i64), Counts>,
    move_days: usize,
    unlisted_days: usize,
    hours: usize,
    hours_missing: usize,
}

/// The tick store's prints of `[lo, hi)`.
fn tick(tape: &mut CoinTape, lo: i64, hi: i64) -> Prints {
    let (s, _, sell) = tape.slice_usd_bm(lo, hi, lo);
    let mut bn = Prints::default();
    for ((&t, &p), &sell) in s.t.iter().zip(&s.pe8).zip(&sell) {
        bn.push(t, p as f64 / 1e8, sell, 0.0, f64::NAN);
    }
    bn
}

/// The hours the moves of `[from, to)` read: the standing difference before them, the exits after.
fn hours_of(bn: &Prints, from: i64, to: i64) -> BTreeSet<i64> {
    let mut out = BTreeSet::new();
    for (i, r) in refs(bn).into_iter().enumerate() {
        let t = bn.t[i];
        if t >= from && t < to && r.is_some_and(|r| move_of(bn, r, i).abs() >= MOVE - 1e-12) {
            out.extend((t - 800_000) / HOUR_MS..=(t + 360_000).min(CAP - 1) / HOUR_MS);
        }
    }
    out
}

/// The book states of one hour for its orders, the file walked once.
fn read_hour(t: &Table, list: &mut [&mut Rec]) {
    let time = times(t);
    let mut asks: Vec<(i64, usize, bool)> = Vec::new();
    for (k, r) in list.iter().enumerate() {
        asks.push((r.o.arrive, k, false));
        if let Some(&n) = time.get(time.partition_point(|&x| x <= r.o.arrive)) {
            asks.push((n, k, true));
        }
    }
    asks.sort_unstable();
    let at: Vec<i64> = asks.iter().map(|x| x.0).collect();
    walk(t, &at, |q, got| {
        let (_, k, next) = asks[q];
        let r = &mut list[k];
        let got = got.map(|(last, book)| (last, book.money(r.o.dir, r.o.lim, r.mult)));
        if next {
            r.after = got;
        } else {
            r.before = got;
        }
    });
}

fn books(vendor: &Vendor, sym: &str, list: &mut [Rec]) -> Result<()> {
    let mut hours: BTreeMap<i64, Vec<&mut Rec>> = BTreeMap::new();
    for r in list {
        hours.entry(r.o.arrive / HOUR_MS).or_default().push(r);
    }
    let keys: Vec<i64> = hours.keys().copied().collect();
    for chunk in keys.chunks(AT_ONCE) {
        let files = vendor.books(OKX, sym, chunk)?;
        for (h, f) in chunk.iter().zip(files) {
            let (Some(f), Some(list)) = (f, hours.get_mut(h)) else {
                continue;
            };
            let table = hour::rows(&f).with_context(|| format!("{sym} hour {h}"))?;
            read_hour(&table, list);
        }
    }
    Ok(())
}

struct Job<'a> {
    a: &'a Args,
    vendor: &'a Vendor,
    days: &'a [i64],
    critic: &'a BTreeMap<String, BTreeSet<(i64, bool)>>,
}

fn coin(job: &Job, name: &str, sym: &str, inst: Inst) -> Result<Coin> {
    let mut out = Coin::default();
    let mut tape = CoinTape::with_last_day(&job.a.tick_root, name, LAST_DAY);
    let contract = Contract {
        band: inst.band,
        unit: unit_of(name, sym),
    };
    for &day in job.days {
        let d = SEP_30 + day;
        let (from, to) = (d * DAY_MS, (d + 1) * DAY_MS);
        if inst.listed > from {
            out.unlisted_days += 1;
            continue;
        }
        let bn = tick(&mut tape, from - 800_000, (to + HOUR_MS).min(CAP));
        let hours: Vec<i64> = hours_of(&bn, from, to).into_iter().collect();
        if hours.is_empty() {
            continue;
        }
        out.move_days += 1;
        let files = job.vendor.files(OKX, sym, &hours)?;
        let have: BTreeSet<i64> = hours
            .iter()
            .zip(&files)
            .filter_map(|(&h, f)| f.is_some().then_some(h))
            .collect();
        out.hours += hours.len();
        out.hours_missing += hours.len() - have.len();
        let okx = prints(&files).with_context(|| format!("{sym} day {day}"))?;
        drop(files);
        if okx.is_empty() {
            continue;
        }
        let vbn = prints(&job.vendor.files(BINANCE, name, &hours)?)
            .with_context(|| format!("{name} day {day}"))?;
        let tapes = Day {
            bn: &bn,
            vbn: &vbn,
            okx: &okx,
            have: &have,
            from,
            to,
            cap: CAP,
        };
        let mut walks = vec![
            (
                CELL,
                Walk {
                    banded: true,
                    only: None,
                },
            ),
            (
                PLAIN,
                Walk {
                    banded: false,
                    only: None,
                },
            ),
        ];
        if OLD.contains(&day) {
            if let Some(list) = job.critic.get(name) {
                walks.push((
                    LIST,
                    Walk {
                        banded: true,
                        only: Some(list),
                    },
                ));
            }
        }
        let mut recs = Vec::new();
        for (k, w) in walks {
            let counts = out.counts.entry((k, day)).or_default();
            for o in orders(&tapes, contract, w, counts) {
                recs.push(Rec {
                    walk: k,
                    coin: name.to_string(),
                    day,
                    o,
                    mult: inst.mult,
                    before: None,
                    after: None,
                    printed_before: 0.0,
                    printed_after: 0.0,
                    last: who(&tapes, &o, false),
                    mid: who(&tapes, &o, true),
                });
            }
        }
        books(job.vendor, sym, &mut recs)?;
        for r in &mut recs {
            let o = r.o;
            if let Some((at, _)) = r.before {
                r.printed_before = printed(&okx, o.dir, r.mult, o.lim, at, o.arrive);
            }
            if let Some((at, _)) = r.after {
                r.printed_after = printed(&okx, o.dir, r.mult, o.lim, o.arrive, at);
            }
        }
        out.recs.append(&mut recs);
    }
    Ok(out)
}

/// The nearest-rank quantile, the critic's.
fn at_share(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(((v.len().saturating_sub(1)) as f64 * q).round() as usize)
        .copied()
        .unwrap_or(f64::NAN)
}

fn size_line(name: &str, v: &[&Rec], pick: fn(&Rec) -> Option<f64>) -> String {
    let mut x: Vec<f64> = v.iter().filter_map(|r| pick(r)).collect();
    let (hundred, five) = (
        x.iter().filter(|&&d| d >= 100.0).count(),
        x.iter().filter(|&&d| d >= 500.0).count(),
    );
    format!(
        "| {name} | {} | {} | {:.0} | {:.0} | {:.0} | {hundred} | {five} |\n",
        v.len(),
        v.len() - x.len(),
        at_share(&mut x, 0.25),
        at_share(&mut x, 0.5),
        at_share(&mut x, 0.75),
    )
}

/// The coin-day that holds the most fills.
fn largest(v: &[&Rec]) -> Option<(String, i64)> {
    let mut n: BTreeMap<(&str, i64), usize> = BTreeMap::new();
    for r in v {
        *n.entry((&r.coin, r.day)).or_default() += 1;
    }
    n.into_iter()
        .max_by_key(|x| x.1)
        .map(|((c, d), _)| (c.to_string(), d))
}

fn without<'a>(v: &[&'a Rec], cd: Option<&(String, i64)>) -> Vec<&'a Rec> {
    v.iter()
        .copied()
        .filter(|r| cd.is_none_or(|(c, d)| !(r.coin == *c && r.day == *d)))
        .collect()
}

fn coin_days(v: &[&Rec]) -> usize {
    v.iter()
        .map(|r| (&r.coin, r.day))
        .collect::<BTreeSet<_>>()
        .len()
}

/// Who went to whom at one horizon: OKX's and Binance's sums, and the coin-days either did more in.
#[derive(Clone, Copy, Debug, Default)]
struct Share {
    gap: f64,
    okx: f64,
    bn: f64,
    okx_days: usize,
    bn_days: usize,
}

impl Share {
    /// PS-1527 point 4: Binance's share the larger one by the sum or by coin-days.
    fn binance_came_back(&self) -> bool {
        self.bn > self.okx || self.bn_days > self.okx_days
    }
}

fn share(v: &[&Rec], h: usize, pick: Pick) -> Share {
    let mut out = Share::default();
    let mut days: BTreeMap<(&str, i64), (f64, f64)> = BTreeMap::new();
    for r in v {
        let Some(w) = pick(r) else { continue };
        out.gap += w.gap;
        out.okx += w.okx[h];
        out.bn += w.bn[h];
        let d = days.entry((&r.coin, r.day)).or_default();
        d.0 += w.okx[h];
        d.1 += w.bn[h];
    }
    out.okx_days = days.values().filter(|x| x.0 > x.1).count();
    out.bn_days = days.values().filter(|x| x.1 > x.0).count();
    out
}

/// Which of an order's two readings of the prices.
type Pick = fn(&Rec) -> Option<Who>;

fn who_lines(name: &str, v: &[&Rec]) -> String {
    let mut out = String::new();
    let picks: [(&str, Pick); 2] = [("last prints", |r| r.last), ("middle prices", |r| r.mid)];
    for (by, pick) in picks {
        for (h, after) in [1, 5].into_iter().enumerate() {
            let s = share(v, h, pick);
            let pct = |x: f64| 100.0 * x / s.gap;
            let _ = writeln!(
                out,
                "| {name} | {by} | + {after} s | {} | {:.0} | {:.0} | {:.0} | {} | {} |",
                v.len(),
                pct(s.okx),
                pct(s.bn),
                pct(s.gap - s.okx - s.bn),
                s.okx_days,
                s.bn_days
            );
        }
    }
    out
}

fn sd(v: &[f64]) -> f64 {
    let n = v.len() as f64;
    let mean = v.iter().sum::<f64>() / n;
    (v.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0)).sqrt()
}

/// The page's word from the gate's numbers, the first stop first.
fn word(median: f64, came_back: bool, trades: f64, floor: f64) -> String {
    if median < 100.0 || median.is_nan() {
        "stopped by point 3: «no size»".into()
    } else if came_back {
        "stopped by point 4: «Binance came back»".into()
    } else if trades < floor {
        "stopped by point 6: «too few to tell»".into()
    } else {
        format!("passed; the deposit is {:.0} $", median.min(500.0))
    }
}

fn report(all: &Coin) -> String {
    let fills = |walk: usize, keep: &dyn Fn(i64) -> bool| {
        all.recs
            .iter()
            .filter(|r| r.walk == walk && r.o.fill.is_some() && keep(r.day))
            .collect::<Vec<_>>()
    };
    let new = |d: i64| !OLD.contains(&d);
    let old = |d: i64| OLD.contains(&d);
    let mut out = String::from("| walk | days | orders | fills | late over 55 ms | contracts | coin-days with a fill | another asset | no standing difference | no OKX price 1 s before |\n|---|---|---|---|---|---|---|---|---|---|\n");
    for (walk, name) in [
        (CELL, "the cell"),
        (PLAIN, "no band"),
        (LIST, "the critic's list"),
    ] {
        let classes: [(&str, &dyn Fn(i64) -> bool); 3] = [
            ("27 days", &new),
            ("2, 10, 18, 26", &old),
            ("October", &|_| true),
        ];
        for (days, keep) in classes {
            let orders: Vec<&Rec> = all
                .recs
                .iter()
                .filter(|r| r.walk == walk && keep(r.day))
                .collect();
            let f = fills(walk, keep);
            let mut c = Counts::default();
            for (k, x) in &all.counts {
                if k.0 == walk && keep(k.1) {
                    c += *x;
                }
            }
            let _ = writeln!(
                out,
                "| {name} | {days} | {} | {} | {} | {} | {} | {} | {} | {} |",
                orders.len(),
                f.len(),
                orders
                    .iter()
                    .filter(|r| r.o.late > super::okx::LATE_MS)
                    .count(),
                f.iter().map(|r| &r.coin).collect::<BTreeSet<_>>().len(),
                coin_days(&f),
                c.another_asset,
                c.no_standing,
                c.no_okx_1s
            );
        }
    }
    let gate = fills(CELL, &new);
    let big = largest(&gate);
    let rest = without(&gate, big.as_ref());
    out += "\n| $ at the fills | fills | no book | 25 % | median | 75 % | >= 100 $ | >= 500 $ |\n|---|---|---|---|---|---|---|---|\n";
    out += &size_line(
        "**27 days, smaller of B and C (the gate)**",
        &gate,
        Rec::size,
    );
    out += &size_line("27 days without the largest coin-day", &rest, Rec::size);
    out += &size_line("27 days, the book before the arrival alone", &gate, |r| {
        r.before.map(|x| x.1)
    });
    out += &size_line(
        "27 days, no band (its own walk)",
        &fills(PLAIN, &new),
        Rec::size,
    );
    out += &size_line(
        "2, 10, 18, 26, the cell's walk",
        &fills(CELL, &old),
        Rec::size,
    );
    out += &size_line(
        "2, 10, 18, 26, the critic's list (check)",
        &fills(LIST, &old),
        Rec::size,
    );
    out += &size_line(
        "the same, the book before the arrival alone",
        &fills(LIST, &old),
        |r| r.before.map(|x| x.1),
    );
    if let Some((c, d)) = &big {
        let _ = writeln!(
            out,
            "\nLargest coin-day of the 27: {c}, {d} October, {} fills of {}.",
            gate.len() - rest.len(),
            gate.len()
        );
    }
    let waits = |v: &[&Rec]| {
        let dt: Vec<i64> = v.iter().filter_map(|r| r.o.fill.map(|x| x.1)).collect();
        format!(
            "{} under 5 ms, {} 5 - 100, {} over 100",
            dt.iter().filter(|&&x| x < 5).count(),
            dt.iter().filter(|&&x| (5..=100).contains(&x)).count(),
            dt.iter().filter(|&&x| x > 100).count()
        )
    };
    let _ = writeln!(out, "Wait for the fill's print, 27 days: {}.", waits(&gate));
    out += "\n| who | prices | after | fills | OKX % of the gap | Binance back % | left % | coin-days OKX more | Binance more |\n|---|---|---|---|---|---|---|---|---|\n";
    out += &who_lines("27 days", &gate);
    out += &who_lines("without the largest coin-day", &rest);
    out += &who_lines("2, 10, 18, 26, critic's list", &fills(LIST, &old));
    out += "\n| spread of the net %, mean hidden | fills | sd % | floor 87 x sd² | fills x 48 / 31 |\n|---|---|---|---|---|\n";
    let mut october = (f64::NAN, f64::NAN);
    for (name, v) in [
        ("October", fills(CELL, &|_| true)),
        ("27 days", gate.clone()),
    ] {
        let nets: Vec<f64> = v
            .iter()
            .map(|r| r.o.net)
            .filter(|x| x.is_finite())
            .collect();
        let s = sd(&nets);
        let (floor, scaled) = (FLOOR * s * s, nets.len() as f64 * WORD_DAYS);
        if name == "October" {
            october = (scaled, floor);
        }
        let _ = writeln!(
            out,
            "| {name} | {} | {s:.3} | {floor:.0} | {scaled:.0} |",
            nets.len()
        );
    }
    let mut x: Vec<f64> = gate.iter().filter_map(|r| r.size()).collect();
    let median = at_share(&mut x, 0.5);
    let came = share(&gate, 0, |r| r.last).binance_came_back();
    let _ = writeln!(
        out,
        "\nThe word by PS-1527: {}.",
        word(median, came, october.0, october.1)
    );
    let key = |r: &&Rec| (r.coin.clone(), r.o.t, r.o.dir > 0.0);
    let ours: BTreeSet<_> = fills(CELL, &old).iter().map(key).collect();
    let his: BTreeSet<_> = fills(LIST, &old).iter().map(key).collect();
    let _ = writeln!(
        out,
        "Old four days: fills in both walks {}, only in the cell's full walk {}, only on the critic's list {}.",
        ours.intersection(&his).count(),
        ours.difference(&his).count(),
        his.difference(&ours).count()
    );
    for k in ours.symmetric_difference(&his) {
        let side = if ours.contains(k) {
            "full walk only"
        } else {
            "list only"
        };
        let _ = writeln!(
            out,
            "- {side}: {} {} {}",
            k.0,
            k.1,
            if k.2 { "+1" } else { "-1" }
        );
    }
    out
}

fn rows(all: &[Rec]) -> String {
    let mut out = String::from(
        "walk\tcoin\tday\tt\tdir\tarrive\tlate\tst\tlim\tfill_ms\tbefore_ms\tbefore\tprinted_before\tafter_ms\tafter\tprinted_after\tsize\tgap\tokx1\tokx5\tbn1\tbn5\n",
    );
    let num = |x: Option<f64>| x.map_or_else(|| "-".into(), |x| format!("{x:.3}"));
    for r in all {
        let o = r.o;
        let ms =
            |x: Option<(i64, f64)>| x.map_or_else(|| "-".into(), |x| (x.0 - o.arrive).to_string());
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{}\t{}\t{:.2}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.walk,
            r.coin,
            r.day,
            o.t,
            o.dir,
            o.arrive - o.t,
            o.late,
            o.st,
            o.lim,
            o.fill.map_or_else(|| "-".into(), |x| x.1.to_string()),
            ms(r.before),
            num(r.before.map(|x| x.1)),
            r.printed_before,
            ms(r.after),
            num(r.after.map(|x| x.1)),
            r.printed_after,
            num(r.size()),
            num(r.last.map(|w| w.gap)),
            num(r.last.map(|w| w.okx[0])),
            num(r.last.map(|w| w.okx[1])),
            num(r.last.map(|w| w.bn[0])),
            num(r.last.map(|w| w.bn[1])),
        );
    }
    out
}

pub fn run(a: &Args) -> Result<()> {
    let inst = instruments(&a.instruments)?;
    let critic = match &a.critic {
        Some(p) => listed(p)?,
        None => BTreeMap::new(),
    };
    let text = std::fs::read_to_string(&a.symbols)?;
    let names: Vec<&str> = text
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|x| x.1.trim())
        .filter(|&c| c != "LYNUSDT")
        .collect();
    let list: Vec<(&str, String)> = names
        .iter()
        .filter_map(|&c| okx_name(&inst, c).map(|s| (c, s)))
        .collect();
    let days: Vec<i64> = if a.days.is_empty() {
        (1..=31).collect()
    } else {
        a.days.clone()
    };
    anyhow::ensure!(days.iter().all(|d| (1..=31).contains(d)), "October only");
    let vendor = Vendor::from_env()?;
    std::fs::create_dir_all(&a.out)?;
    let job = Job {
        a,
        vendor: &vendor,
        days: &days,
        critic: &critic,
    };
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Result<Coin>)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..a.workers.clamp(1, 5) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some((name, sym)) = list.get(k) else {
                    break;
                };
                let r = coin(&job, name, sym, inst[sym]);
                if r.is_err() {
                    next.store(list.len(), Ordering::Relaxed);
                }
                if let Ok(mut d) = done.lock() {
                    d.push((k, r));
                    if d.len() % 25 == 0 {
                        println!("coins done {} of {}", d.len(), list.len());
                    }
                }
            });
        }
    });
    let mut done = done
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    done.sort_by_key(|x| x.0);
    let mut all = Coin::default();
    for (_, c) in done {
        let c = c?;
        all.recs.extend(c.recs);
        for (k, x) in c.counts {
            *all.counts.entry(k).or_default() += x;
        }
        all.move_days += c.move_days;
        all.unlisted_days += c.unlisted_days;
        all.hours += c.hours;
        all.hours_missing += c.hours_missing;
    }
    std::fs::write(a.out.join("size.tsv"), rows(&all.recs))?;
    let text = report(&all);
    std::fs::write(a.out.join("size.md"), &text)?;
    println!(
        "crypto contracts {}, on OKX's list with a size {}; coin-days with a 2.5 % move {} (not yet listed {}); OKX hours {} (missing {}); vendor files asked {}, missing {}",
        names.len(),
        list.len(),
        all.move_days,
        all.unlisted_days,
        all.hours,
        all.hours_missing,
        vendor.asked(),
        vendor.missing(),
    );
    print!("{text}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wickentry::book::hour::{Level, Message};
    use crate::wickentry::lagtake::okx::limits;

    type Msg<'a> = (i64, bool, &'a [(bool, u64, u64)]);

    /// A table of messages (time, snapshot, levels as (bid, price in cents, contracts)).
    fn made(msgs: &[Msg]) -> Table {
        let mut t = Table {
            levels: Vec::new(),
            messages: Vec::new(),
        };
        for (n, (tx, snap, levels)) in msgs.iter().enumerate() {
            t.levels
                .extend(levels.iter().map(|&(bid, price, qty)| Level {
                    price,
                    qty,
                    price_dp: 2,
                    qty_dp: 0,
                    bid,
                }));
            t.messages.push(Message {
                tx: *tx,
                u: n as i64 + 1,
                pu: n as i64,
                snap: *snap,
                end: t.levels.len(),
            });
        }
        t
    }

    #[test]
    fn walk_gives_the_state_at_or_before_each_moment() {
        let t = made(&[
            (
                100,
                true,
                &[(false, 101, 5), (false, 103, 7), (true, 99, 4)],
            ),
            (200, false, &[(false, 101, 0), (false, 102, 2)]),
            (300, true, &[(false, 110, 1), (true, 90, 3)]),
        ]);
        let mut got = Vec::new();
        walk(&t, &[99, 100, 199, 200, 299, 300, 900], |q, s| {
            got.push((q, s.map(|(last, b)| (last, b.best(1.0), b.best(-1.0)))));
        });
        let want = [
            None,
            Some((100, Some(1.01), Some(0.99))),
            Some((100, Some(1.01), Some(0.99))),
            Some((200, Some(1.02), Some(0.99))),
            Some((200, Some(1.02), Some(0.99))),
            // the second snapshot clears what was there
            Some((300, Some(1.10), Some(0.90))),
            Some((300, Some(1.10), Some(0.90))),
        ];
        assert_eq!(got, want.into_iter().enumerate().collect::<Vec<_>>());
    }

    #[test]
    fn money_stands_at_the_limit_or_better_and_the_band_pulls_the_limit_in() {
        let t = made(&[(
            100,
            true,
            &[
                (false, 101, 5),
                (false, 103, 7),
                (true, 99, 4),
                (true, 97, 1),
            ],
        )]);
        // 10 coins a contract
        walk(&t, &[100], |_, s| {
            let Some((_, b)) = s else {
                unreachable!("a book")
            };
            assert!((b.money(1.0, 1.01, 10.0) - 1.01 * 50.0).abs() < 1e-9);
            assert!((b.money(1.0, 1.05, 10.0) - (1.01 * 50.0 + 1.03 * 70.0)).abs() < 1e-9);
            assert!(b.money(1.0, 1.0, 10.0).abs() < 1e-9);
            assert!((b.money(-1.0, 0.99, 10.0) - 0.99 * 40.0).abs() < 1e-9);
            assert!((b.money(-1.0, 0.96, 10.0) - (0.99 * 40.0 + 0.97 * 10.0)).abs() < 1e-9);
        });
        // a rise: Binance at 2000, standing difference 1000 (a 1000-coin contract), OKX 1.00 a second before, band 2 %
        let (plain, cell) = limits(1.0, 2000.0, 1000.0, 1.0, 0.02);
        assert!((plain - 1.99).abs() < 1e-9 && (cell - 1.02).abs() < 1e-9);
        // a fall inside the band
        let (plain, cell) = limits(-1.0, 970.0, 1000.0, 1.0, 0.05);
        assert!((plain - 0.974_85).abs() < 1e-9 && (cell - plain).abs() < 1e-12);
    }

    #[test]
    fn the_word_stops_at_the_first_of_size_return_and_count() {
        assert!(word(99.0, true, 0.0, 1.0).contains("no size"));
        assert!(word(200.0, true, 9.0, 1.0).contains("came back"));
        assert!(word(200.0, false, 9.0, 10.0).contains("too few"));
        assert!(word(200.0, false, 11.0, 10.0).contains("200 $"));
        assert!(word(900.0, false, 11.0, 10.0).contains("500 $"));
    }
}
