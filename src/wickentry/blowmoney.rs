//! TK-1125, H-505: the money of the blow against the book.
//! Owner: «возможно это работает алгос и нужно что то поискать в стакане» · «пока продолжай покать перекапывать».
//!
//! PS-1511 part A: BLIND by itself; with `--walk` R is joined after it (`blowmoney_read.rs`). One row per distinct blow `(coin, sd, t0, ref, E)` of the filled orders of the base (cell 1700 of the re-check map =
//! cell 1504): the $ taken from the first print after `ref` to the print that reaches `E`, inclusive (`whoblow::marks` gives that
//! print). Nothing after it is read. F = log10 of the own side's $, D = log10 of the $ within 2 % of the best on the side the blow eats in
//! the stored book 1 s before the blow's print, W = log10 of the $ that stood from the best price to `E` on that side in the same book
//! (a straight line between the stored bands), V = log10 of the $ of the day before. Prices are integers (×1e8), quantities (×1e6).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use anyhow::{ensure, Context, Result};

use crate::wickentry::book::tsv;
use crate::wickentry::book::walk::MAX_AGE_MS;
use crate::wickentry::book::BANDS_PCT;
use crate::wickentry::whoblow::{e8, marks, Tape, LAST_OPEN_DAY};
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, i64_from_f64};
use crate::wickwalk::tape::{CoinTape, DAY_MS};

/// the history reached back for `ref`, as `whoblow` has it, ms
const BACK_MS: i64 = 3_800_000;
/// the book is asked this long before the blow's print, ms
const LAG_MS: i64 = 1_000;
/// the older book of the attack, ms
const OLDER_MS: i64 = 5_000;
/// the price step of the day before over the entry price under this: a fine step
const FINE: f64 = 0.0001;
/// the base of the re-check map = cell 1504
const BASE: u32 = 1700;
/// $ within 2 % from which a book is called deep
const DEEP: f64 = 1e5;
const GRIDS: f64 = 4.0;

#[derive(clap::Args, Debug)]
pub struct Args {
    /// the grids of the re-check map: their `blow-orders.tsv`
    #[arg(long = "run", required = true, num_args = 1..)]
    pub runs: Vec<PathBuf>,
    /// `days.tsv` of `blow-list`: $ and price step of a day
    #[arg(long)]
    pub days: PathBuf,
    /// the stored answers of `book quotes`
    #[arg(long)]
    pub books: PathBuf,
    #[arg(long, default_value = "LYNUSDT")]
    pub drop: String,
    #[arg(long, default_value = crate::wickwalk::tape::ROOT)]
    pub root: PathBuf,
    #[arg(long, default_value_t = 3)]
    pub threads: usize,
    /// the directory of `blows.tsv`, `lots.tsv`, `blind.tsv`
    #[arg(long)]
    pub out: PathBuf,
    /// `walk.tsv` of the re-check map: join R and write `main.tsv`
    #[arg(long, requires_all = ["thin", "ages"])]
    pub walk: Option<PathBuf>,
    /// the stored `thin.tsv`: its row of D alone is the gate
    #[arg(long)]
    pub thin: Option<PathBuf>,
    /// `{"SYM": listing ms}`
    #[arg(long)]
    pub ages: Option<PathBuf>,
}

/// What names a blow.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key {
    pub coin: String,
    pub t0: i64,
    pub sd: i64,
    pub ref_col: String,
    pub ext_col: String,
}

/// A filled order; no result of it is read.
#[derive(Clone, Debug)]
pub struct Lot {
    pub cell: u32,
    pub phase: u32,
    pub job: String,
    pub key: Key,
    pub t_bounce: i64,
    pub t_order: i64,
    pub t_gone: i64,
    pub price: f64,
}

/// The money of one blow.
#[derive(Clone, Debug, PartialEq)]
pub struct Money {
    pub status: &'static str,
    pub t_first: i64,
    pub t_e: i64,
    /// the reference price read from the tape (×1e8)
    pub ref_tape: i64,
    pub way_pct: f64,
    pub own_usd: f64,
    pub other_usd: f64,
    /// own $ of the prints more than 2 % from `ref` the blow's way
    pub far_usd: f64,
    pub own_prints: usize,
    pub own_ms: usize,
    pub span_ms: i64,
    pub one: f64,
}

/// The money of the blow of our side `sd` with the first moving print `t0` and the extreme `ext` (×1e8).
pub fn money(tp: &Tape<'_>, sd: i64, t0: i64, ext: i64) -> Money {
    let dir = -sd;
    let mut m = Money {
        status: "ok",
        t_first: 0,
        t_e: 0,
        ref_tape: 0,
        way_pct: f64::NAN,
        own_usd: f64::NAN,
        other_usd: f64::NAN,
        far_usd: f64::NAN,
        own_prints: 0,
        own_ms: 0,
        span_ms: 0,
        one: f64::NAN,
    };
    let who = marks(tp, sd, t0, Some(ext));
    m.ref_tape = who.ref_tape;
    if who.status != "ok" {
        m.status = who.status;
        return m;
    }
    m.one = who.one;
    m.t_e = who.t_e;
    let rf = who.ref_tape;
    m.way_pct = 100.0 * f64_from_i64(dir * (ext - rf)) / f64_from_i64(rf);
    let first = tp.t.partition_point(|&x| x <= t0 - 1000);
    // $ x 1e6
    let (mut own, mut other, mut far, mut last_ms) = (0i64, 0i64, 0i64, i64::MIN);
    let prints = tp.t.iter().zip(tp.p).zip(tp.q.iter().zip(tp.bm));
    for ((&t, &p), (&q, &maker)) in prints.skip(first) {
        if m.t_first == 0 {
            m.t_first = t;
        }
        let usd = i64::try_from(i128::from(p) * i128::from(q) / 100_000_000).unwrap_or(0);
        // the maker sold to a buyer: a rise's own side
        if maker == (dir < 0) {
            own += usd;
            m.own_prints += 1;
            m.own_ms += usize::from(t != last_ms);
            last_ms = t;
            if dir * (p - rf) * 50 > rf {
                far += usd;
            }
        } else {
            other += usd;
        }
        // the print that reaches `E` is the last one read
        if dir * (p - ext) >= 0 {
            break;
        }
    }
    m.span_ms = m.t_e - m.t_first;
    m.own_usd = f64_from_i64(own) / 1e6;
    m.other_usd = f64_from_i64(other) / 1e6;
    m.far_usd = f64_from_i64(far) / 1e6;
    if own <= 0 {
        m.status = "no-own";
    }
    m
}

/// A stored book: its age, the best prices and the $ standing within each of `BANDS_PCT` of them.
#[derive(Clone, Copy, Debug)]
pub struct Stored {
    pub age: f64,
    pub bid: f64,
    pub ask: f64,
    pub bids: [f64; 14],
    pub asks: [f64; 14],
}

/// The $ that stood from the best price to `dist` % from it, a straight line between the bands (from nothing at the best); beyond the
/// last band, the last band. `dist` at or under zero: unknown.
pub fn upto(side: &[f64; 14], dist: f64) -> f64 {
    if dist.is_nan() || dist <= 0.0 {
        return f64::NAN;
    }
    let (mut at, mut usd) = (0.0, 0.0);
    for (&band, &v) in BANDS_PCT.iter().zip(side) {
        if dist <= band {
            return usd + (v - usd) * (dist - at) / (band - at);
        }
        (at, usd) = (band, v);
    }
    usd
}

/// What the stored book says of the side the blow eats.
#[derive(Clone, Copy, Debug)]
pub struct Eaten {
    pub status: &'static str,
    pub age: f64,
    /// $ within 2 % of the best
    pub near_usd: f64,
    /// how far `E` stands from the best, %
    pub dist_pct: f64,
    /// $ from the best to `E`
    pub upto_usd: f64,
}

/// The book's side the blow of our side `sd` with the extreme `ext` (a price) eats.
pub fn eaten(sd: i64, ext: f64, book: Option<&Stored>) -> Eaten {
    let mut out = Eaten {
        status: "not-stored",
        age: f64::NAN,
        near_usd: f64::NAN,
        dist_pct: f64::NAN,
        upto_usd: f64::NAN,
    };
    let Some(b) = book else {
        return out;
    };
    out.age = b.age;
    if !(b.age.is_finite() && b.age <= f64_from_i64(MAX_AGE_MS)) {
        out.status = "old-or-none";
        return out;
    }
    // a rise (our side -1) eats the asks
    let (side, best, dir) = if sd < 0 {
        (&b.asks, b.ask, 1.0)
    } else {
        (&b.bids, b.bid, -1.0)
    };
    let near = BANDS_PCT.iter().position(|&x| x >= 2.0).unwrap_or(8);
    let near = side.get(near).copied().unwrap_or(f64::NAN);
    if near.is_nan() || near <= 0.0 {
        out.status = "empty-side";
        return out;
    }
    out.status = "ok";
    out.near_usd = near;
    out.dist_pct = 100.0 * dir * (ext - best) / best;
    out.upto_usd = upto(side, out.dist_pct);
    out
}

/// log10 of a positive number, else NaN.
fn lg(x: f64) -> f64 {
    if x > 0.0 {
        x.log10()
    } else {
        f64::NAN
    }
}

fn read_lots(runs: &[PathBuf], drop: &str) -> Result<Vec<Lot>> {
    let mut out = Vec::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "phase",
                "job",
                "coin",
                "sd",
                "t_blow_ms",
                "t_bounce_ms",
                "t_order_ms",
                "t_gone_ms",
                "gone",
            ],
        )?;
        let px = tsv::places(&head, ["price", "ref_price", "extreme"])?;
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, sd, t0, t_bounce, t_order, t_gone, gone] =
                tsv::fields(&line, &at)?;
            let cell: u32 = tsv::parse(cell)?;
            if gone != "filled" || coin == drop || cell != BASE {
                continue;
            }
            let [price, ref_col, ext_col] = tsv::fields(&line, &px)?;
            out.push(Lot {
                cell,
                phase: tsv::parse(phase)?,
                job: job.to_string(),
                key: Key {
                    coin: coin.to_string(),
                    t0: tsv::parse(t0)?,
                    sd: tsv::parse(sd)?,
                    ref_col: ref_col.to_string(),
                    ext_col: ext_col.to_string(),
                },
                t_bounce: tsv::parse(t_bounce)?,
                t_order: tsv::parse(t_order)?,
                t_gone: tsv::parse(t_gone)?,
                price: tsv::parse(price)?,
            });
        }
    }
    Ok(out)
}

/// (coin, day) -> ($ of the day, price step x 1e8)
type Days = HashMap<(String, i64), (f64, i64)>;
/// (coin, moment) -> the stored book
pub(crate) type Books = HashMap<(String, i64), Stored>;

fn read_days(path: &Path) -> Result<Days> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["sym", "day", "usd", "step_e8"])?;
    let mut out = Days::new();
    for line in lines {
        let line = line?;
        let [sym, day, usd, step] = tsv::fields(&line, &at)?;
        out.entry((sym.to_string(), tsv::parse(day)?))
            .or_insert((tsv::parse(usd)?, tsv::parse(step)?));
    }
    Ok(out)
}

pub(crate) fn read_books(path: &Path) -> Result<Books> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["T", "age", "bid", "ask", "coin"])?;
    let side = |letter: char| -> Result<[usize; 14]> {
        let mut out = [0; 14];
        for (slot, pct) in out.iter_mut().zip(BANDS_PCT) {
            let [i] = tsv::places(&head, [format!("{letter}{pct}").as_str()])?;
            *slot = i;
        }
        Ok(out)
    };
    let (bids, asks) = (side('b')?, side('a')?);
    let mut out = Books::new();
    for line in lines {
        let line = line?;
        let [t, age, bid, ask, coin] = tsv::fields(&line, &at)?;
        let usd = |at: &[usize; 14]| -> Result<[f64; 14]> {
            let mut out = [0.0; 14];
            for (slot, v) in out.iter_mut().zip(tsv::fields(&line, at)?) {
                *slot = tsv::parse(v)?;
            }
            Ok(out)
        };
        let book = Stored {
            age: tsv::parse(age)?,
            bid: tsv::parse(bid)?,
            ask: tsv::parse(ask)?,
            bids: usd(&bids)?,
            asks: usd(&asks)?,
        };
        out.insert((coin.to_string(), tsv::parse(t)?), book);
    }
    Ok(out)
}

/// The blows of one coin, in time order, off one tape.
fn coin_money(root: &Path, coin: &str, keys: &[&Key]) -> Vec<Money> {
    let mut tape = CoinTape::with_last_day(root, coin, LAST_OPEN_DAY);
    keys.iter()
        .map(|k| {
            let a = k.t0 - BACK_MS;
            // `E` stands at most two minutes after `t0`; the print that reaches it ends the reading
            let (s, usd, bm) = tape.slice_usd_bm(a, k.t0 + 120_000, a);
            let q: Vec<i64> = usd
                .iter()
                .zip(&s.pe8)
                .map(|(&v, &p)| i64_from_f64((v / (f64_from_i64(p) / 1e8) * 1e6).round()))
                .collect();
            let tp = Tape {
                t: &s.t,
                p: &s.pe8,
                q: &q,
                bm: &bm,
            };
            let mut m = money(&tp, k.sd, k.t0, e8(&k.ext_col).unwrap_or(0));
            if s.t.is_empty() {
                m.status = "no-tape";
            }
            m
        })
        .collect()
}

/// The money of every key, coins in parallel; the order of `keys` (sorted by coin) is kept.
fn all_money(root: &Path, keys: &[&Key], threads: usize) -> Vec<Money> {
    let coins: Vec<&[&Key]> = keys.chunk_by(|a, b| a.coin == b.coin).collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<BTreeMap<usize, Vec<Money>>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(of) = coins.get(i) else {
                    break;
                };
                let Some(first) = of.first() else { continue };
                let got = coin_money(root, &first.coin, of);
                if let Ok(mut d) = done.lock() {
                    d.insert(i, got);
                }
            });
        }
    });
    let done = done.into_inner().unwrap_or_default();
    done.into_values().flatten().collect()
}

/// One distinct blow with everything known at the send.
struct Blow {
    key: Key,
    m: Money,
    book: Eaten,
    day_usd: f64,
    step_e8: Option<i64>,
}

impl Blow {
    fn f(&self) -> f64 {
        if self.m.status == "ok" {
            lg(self.m.own_usd)
        } else {
            f64::NAN
        }
    }
    fn d(&self) -> f64 {
        lg(self.book.near_usd)
    }
    fn w(&self) -> f64 {
        lg(self.book.upto_usd)
    }
    fn v(&self) -> f64 {
        lg(self.day_usd)
    }
}

const BLOW_HEAD: &str = "blow\tcoin\tsd\tt0\tref\text\tstatus\tt_first\tt_e\tref_tape\tway_pct\town_usd\tother_usd\tfar_usd\town_prints\town_ms\tspan_ms\tone\tday_usd\tstep_e8\td_status\tbook_age\tbook_usd\te_dist_pct\tw_usd\tF\tD\tW\tV";

fn blow_line(i: usize, b: &Blow) -> String {
    let (k, m) = (&b.key, &b.m);
    let step = b
        .step_e8
        .map_or_else(|| "NaN".to_string(), |s| s.to_string());
    format!(
        "{i}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.6}\t{:.2}\t{:.2}\t{:.2}\t{}\t{}\t{}\t{:.6}\t{:.0}\t{step}\t{}\t{:.0}\t{:.2}\t{:.6}\t{:.2}\t{:.6}\t{:.6}\t{:.6}\t{:.6}",
        k.coin,
        k.sd,
        k.t0,
        k.ref_col,
        k.ext_col,
        m.status,
        m.t_first,
        m.t_e,
        f64_from_i64(m.ref_tape) / 1e8,
        m.way_pct,
        m.own_usd,
        m.other_usd,
        m.far_usd,
        m.own_prints,
        m.own_ms,
        m.span_ms,
        m.one,
        b.day_usd,
        b.book.status,
        b.book.age,
        b.book.near_usd,
        b.book.dist_pct,
        b.book.upto_usd,
        b.f(),
        b.d(),
        b.w(),
        b.v(),
    )
}

/// The value at the share `q` of the sorted values, linear between neighbours.
pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    let Some(last) = sorted.len().checked_sub(1) else {
        return f64::NAN;
    };
    let at = q * f64_from_usize(last);
    let lo = usize::try_from(i64_from_f64(at.floor())).unwrap_or(0);
    let a = sorted.get(lo).copied().unwrap_or(f64::NAN);
    let b = sorted.get(lo + 1).copied().unwrap_or(a);
    a + (b - a) * (at - at.floor())
}

pub fn pearson(a: &[f64], b: &[f64]) -> f64 {
    let n = f64_from_usize(a.len());
    let (x, y) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let ab: f64 = a.iter().zip(b).map(|(a, b)| (a - x) * (b - y)).sum();
    let aa: f64 = a.iter().map(|a| (a - x) * (a - x)).sum();
    let bb: f64 = b.iter().map(|b| (b - y) * (b - y)).sum();
    ab / (aa * bb).sqrt()
}

/// The ranks from 1, ties take their mean.
pub fn ranks(v: &[f64]) -> Vec<f64> {
    let mut order: Vec<(f64, usize)> = v.iter().copied().zip(0..).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = vec![0.0; v.len()];
    let mut before = 0usize;
    for g in order.chunk_by(|a, b| a.0.total_cmp(&b.0).is_eq()) {
        let rank = f64_from_usize(2 * before + g.len() + 1) / 2.0;
        for &(_, i) in g {
            if let Some(x) = out.get_mut(i) {
                *x = rank;
            }
        }
        before += g.len();
    }
    out
}

/// The subsets of a set's lots.
const PARTS: [&str; 4] = ["every", "fine step", "long", "short"];

fn in_part(part: &str, l: &Lot, b: &Blow) -> bool {
    match part {
        "fine step" => b
            .step_e8
            .is_some_and(|s| f64_from_i64(s) / 1e8 / l.price < FINE),
        "long" => b.key.sd > 0,
        "short" => b.key.sd < 0,
        _ => true,
    }
}

struct Counts(String);

impl Counts {
    fn put(&mut self, set: &str, part: &str, what: &str, value: f64) {
        // writing to a String cannot fail
        let _ = writeln!(self.0, "{set}\t{part}\t{what}\t{value:.4}");
    }

    fn statuses(&mut self, set: &str, part: &str, unit: &str, v: &[&Blow]) {
        let mut by: BTreeMap<String, usize> = BTreeMap::new();
        for b in v {
            *by.entry(format!("{unit} with F {}", b.m.status))
                .or_default() += 1;
            *by.entry(format!("{unit} with D {}", b.book.status))
                .or_default() += 1;
        }
        for (what, n) in by {
            self.put(set, part, &what, f64_from_usize(n));
        }
        let share = |unknown: &dyn Fn(&Blow) -> bool| {
            f64_from_usize(v.iter().filter(|b| unknown(b)).count()) / f64_from_usize(v.len())
        };
        let (f, d, w, s) = (
            share(&|b| b.f().is_nan()),
            share(&|b| b.d().is_nan()),
            share(&|b| b.w().is_nan()),
            share(&|b| b.step_e8.is_none()),
        );
        self.put(set, part, &format!("{unit}: share F unknown"), f);
        self.put(set, part, &format!("{unit}: share D unknown"), d);
        self.put(set, part, &format!("{unit}: share W unknown"), w);
        self.put(set, part, &format!("{unit}: share step unknown"), s);
        let over = v.iter().filter(|b| b.book.dist_pct > 10.0).count();
        self.put(
            set,
            part,
            &format!("{unit} with E over 10 % from the best"),
            f64_from_usize(over),
        );
    }

    /// Quantiles, the shares of F against W by deep and thin books and the correlations, over distinct blows.
    fn shape(&mut self, set: &str, part: &str, v: &[&Blow]) {
        type Of = (&'static str, fn(&Blow) -> f64);
        let marks: [Of; 7] = [
            ("F", Blow::f),
            ("D", Blow::d),
            ("W", Blow::w),
            ("V", Blow::v),
            ("way %", |b| b.m.way_pct),
            ("F-W", |b| b.f() - b.w()),
            ("E from the best %", |b| b.book.dist_pct),
        ];
        for (name, of) in marks {
            let mut x: Vec<f64> = v.iter().map(|b| of(b)).filter(|x| x.is_finite()).collect();
            x.sort_by(f64::total_cmp);
            self.put(
                set,
                part,
                &format!("{name}: blows"),
                f64_from_usize(x.len()),
            );
            for (q, at) in [
                ("p5", 0.05),
                ("p25", 0.25),
                ("p50", 0.5),
                ("p75", 0.75),
                ("p95", 0.95),
            ] {
                self.put(set, part, &format!("{name}: {q}"), quantile(&x, at));
            }
        }
        for (kind, deep) in [("deep", true), ("thin", false)] {
            let gap: Vec<f64> = v
                .iter()
                .filter(|b| (b.book.near_usd >= DEEP) == deep && b.d().is_finite())
                .map(|b| b.f() - b.w())
                .filter(|x| x.is_finite())
                .collect();
            let n = f64_from_usize(gap.len());
            let share = |keep: &dyn Fn(f64) -> bool| {
                f64_from_usize(gap.iter().filter(|x| keep(**x)).count()) / n
            };
            let (under, over) = (share(&|x| x < 0.0), share(&|x| x > 3f64.log10()));
            self.put(set, part, &format!("{kind}: blows with F and W"), n);
            self.put(set, part, &format!("{kind}: share with F < W"), under);
            self.put(set, part, &format!("{kind}: share with F > 3 W"), over);
        }
        let pairs: Vec<(Of, Of)> = marks
            .iter()
            .take(5)
            .enumerate()
            .flat_map(|(i, &a)| marks.iter().take(5).skip(i + 1).map(move |&b| (a, b)))
            .collect();
        for ((na, fa), (nb, fb)) in pairs {
            let (a, b): (Vec<f64>, Vec<f64>) = v
                .iter()
                .map(|x| (fa(x), fb(x)))
                .filter(|(a, b)| a.is_finite() && b.is_finite())
                .unzip();
            let plain = pearson(&a, &b);
            let rank = pearson(&ranks(&a), &ranks(&b));
            self.put(set, part, &format!("corr {na} ~ {nb}: plain"), plain);
            self.put(set, part, &format!("corr {na} ~ {nb}: rank"), rank);
        }
    }
}

/// `blind.tsv`: counts of the base's lots and blows by part.
fn blind(lots: &[Lot], blows: &[Blow], of: &[usize]) -> String {
    let mut c = Counts("set\tpart\twhat\tvalue\n".to_string());
    for part in PARTS {
        let set = "base";
        let got: Vec<(&Lot, &Blow, usize)> = lots
            .iter()
            .zip(of)
            .filter_map(|(l, &i)| blows.get(i).map(|b| (l, b, i)))
            .filter(|(l, b, _)| in_part(part, l, b))
            .collect();
        let by_lot: Vec<&Blow> = got.iter().map(|x| x.1).collect();
        let ids: BTreeSet<usize> = got.iter().map(|x| x.2).collect();
        let distinct: Vec<&Blow> = ids.iter().filter_map(|&i| blows.get(i)).collect();
        let n = f64_from_usize(got.len());
        c.put(set, part, "lots, all grids", n);
        c.put(set, part, "lots a grid", n / GRIDS);
        c.put(set, part, "distinct blows", f64_from_usize(distinct.len()));
        // `E` printed after the order was sent or after the bounce would not be known at the send
        let late = |limit: &dyn Fn(&Lot) -> i64| {
            let n = got.iter().filter(|(l, b, _)| b.m.t_e > limit(l)).count();
            f64_from_usize(n)
        };
        c.put(
            set,
            part,
            "lots with E after the order",
            late(&|l| l.t_order),
        );
        c.put(
            set,
            part,
            "lots with E after the bounce",
            late(&|l| l.t_bounce),
        );
        c.statuses(set, part, "lots", &by_lot);
        c.statuses(set, part, "blows", &distinct);
        c.shape(set, part, &distinct);
    }
    c.0
}

pub fn run(args: &Args) -> Result<()> {
    let lots = read_lots(&args.runs, &args.drop)?;
    ensure!(!lots.is_empty(), "no filled order of the base");
    let days = read_days(&args.days)?;
    let books = read_books(&args.books)?;
    let keys: BTreeSet<&Key> = lots.iter().map(|l| &l.key).collect();
    let keys: Vec<&Key> = keys.into_iter().collect();
    let got = all_money(&args.root, &keys, args.threads);
    ensure!(
        got.len() == keys.len(),
        "{} blows, {} read",
        keys.len(),
        got.len()
    );
    let blows: Vec<Blow> = keys
        .iter()
        .zip(got)
        .map(|(&k, m)| {
            let at = days.get(&(k.coin.clone(), k.t0.div_euclid(DAY_MS) - 1));
            let ext = f64_from_i64(e8(&k.ext_col).unwrap_or(0)) / 1e8;
            let book = eaten(k.sd, ext, books.get(&(k.coin.clone(), k.t0 - LAG_MS)));
            Blow {
                key: k.clone(),
                m,
                book,
                day_usd: at.map_or(f64::NAN, |x| x.0),
                step_e8: at.map(|x| x.1).filter(|&s| s > 0),
            }
        })
        .collect();
    let index: HashMap<&Key, usize> = keys.iter().copied().zip(0..).collect();
    let of: Vec<usize> = lots
        .iter()
        .map(|l| index.get(&l.key).copied().context("a lot without its blow"))
        .collect::<Result<_>>()?;
    std::fs::create_dir_all(&args.out)?;
    let write = |name: &str, text: &str| {
        let path = args.out.join(name);
        std::fs::write(&path, text).with_context(|| path.display().to_string())
    };
    let mut text = format!("{BLOW_HEAD}\n");
    for (i, b) in blows.iter().enumerate() {
        writeln!(text, "{}", blow_line(i, b))?;
    }
    write("blows.tsv", &text)?;
    let mut text = String::from("cell\tphase\tjob\tcoin\tsd\tt_in\tt_blow\tt_order\tprice\tblow\n");
    for (l, i) in lots.iter().zip(&of) {
        writeln!(
            text,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{i}",
            l.cell, l.phase, l.job, l.key.coin, l.key.sd, l.t_gone, l.key.t0, l.t_order, l.price
        )?;
    }
    write("lots.tsv", &text)?;
    write("blind.tsv", &blind(&lots, &blows, &of))?;
    if args.walk.is_some() {
        let day_of = |k: &Key| k.t0.div_euclid(DAY_MS);
        // D of the older book, and the step as the stored row asks for it (the day before, else the day)
        let d5: Vec<f64> = blows
            .iter()
            .map(|b| {
                let k = &b.key;
                let ext = f64_from_i64(e8(&k.ext_col).unwrap_or(0)) / 1e8;
                eaten(k.sd, ext, books.get(&(k.coin.clone(), k.t0 - OLDER_MS))).near_usd
            })
            .collect();
        let step_any: Vec<bool> = blows
            .iter()
            .map(|b| {
                let (coin, day) = (&b.key.coin, day_of(&b.key));
                days.contains_key(&(coin.clone(), day - 1))
                    || days.contains_key(&(coin.clone(), day))
            })
            .collect();
        let inputs = read::Inputs {
            lots: &lots,
            blows: &blows,
            of: &of,
            d5: &d5,
            step_any: &step_any,
        };
        write("main.tsv", &read::table(args, &inputs)?)?;
    }
    let off = blows
        .iter()
        .filter(|b| b.m.ref_tape != 0 && e8(&b.key.ref_col) != Some(b.m.ref_tape))
        .count();
    println!(
        "blow-money: {} lots, {} distinct blows, {off} with a `ref` other than the list's",
        lots.len(),
        blows.len()
    );
    Ok(())
}

#[path = "blowmoney_read.rs"]
mod read;

#[cfg(test)]
#[path = "blowmoney_tests.rs"]
mod tests;
