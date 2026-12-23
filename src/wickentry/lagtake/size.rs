//! TK-1125, H-515 / PS-1525 step 1, the size gate: what stood in OKX's book at our order's arrival, in $, on our side at our limit or better,
//! for the triggers the critic stored. Note: `kb/task/TK-1125/okx-late.md`. Owner: «ну оставляй окекс тогда».
//!
//! No R, no $ of a result, nothing said about what came after the arrival but the book itself at + 5, + 20, + 150 ms and its next state.

use super::data::{lag_of, prints, Vendor, BINANCE};
use super::sim::{calm_median, median, standing, Prints, DAY_MS, HOUR_MS};
use crate::wickentry::book::hour::{self, Table};
use crate::wickentry::tape::{CoinTape, ROOT};
use anyhow::{Context, Result};
use clap::Args as ClapArgs;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;

const OKX: &str = "okx_futures";
/// The order's way from Binance's trigger print.
const ARRIVE_MS: i64 = 60;
/// Past this lateness of the trigger print the order arrives at 5 ms plus the lateness.
const LATE_MS: f64 = 55.0;
const LIMIT: f64 = 0.005;
const GAP: f64 = 0.005;
/// OKX's tape is known up to this long before the arrival.
const OKX_FEED_MS: i64 = 20;
const MOVE: f64 = 0.025;
/// The states read: at the arrival and these ms later.
const AFTER: [i64; 4] = [0, 5, 20, 150];
/// Book files asked at once.
const AT_ONCE: usize = 4;
/// The last readable day of the tick store here: 31 October, the word's days stay unread.
const LAST_DAY: i64 = 20_757;

#[derive(ClapArgs, Debug)]
pub struct Args {
    /// the critic's triggers: `coin t dir ... filled stood ...`
    #[arg(long)]
    pub triggers: PathBuf,
    /// OKX's public instrument list: `ctVal`, `ctMult`, `floatPxLmtPct`
    #[arg(long)]
    pub instruments: PathBuf,
    #[arg(long, default_value = ROOT)]
    pub tick_root: PathBuf,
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

#[derive(Clone, Copy, Debug)]
struct Inst {
    mult: f64,
    band: f64,
}

fn instruments(path: &PathBuf) -> Result<BTreeMap<String, Inst>> {
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let mut out = BTreeMap::new();
    for i in v["data"].as_array().context("no data")? {
        let word = |k: &str| i[k].as_str().unwrap_or("");
        let num = |k: &str| word(k).parse::<f64>().unwrap_or(f64::NAN);
        let (mult, band) = (num("ctVal") * num("ctMult"), num("floatPxLmtPct"));
        if mult.is_finite() && band.is_finite() {
            out.insert(word("instId").to_string(), Inst { mult, band });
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

#[derive(Clone, Debug)]
struct Trigger {
    coin: String,
    t: i64,
    dir: f64,
    filled: bool,
    /// the critic's gap, %: the check that the same print was taken
    gap: f64,
    /// the critic's limit and fill price, % from Binance's price 1 s before (2 decimals)
    limx: f64,
    ex: f64,
}

fn triggers(text: &str) -> Result<Vec<Trigger>> {
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
    let col = |n: &str| {
        head.iter()
            .position(|&x| x == n)
            .with_context(|| format!("no column {n}"))
    };
    let g = col("gap")?;
    let (lx, e) = (col("limx")?, col("ex")?);
    let (c, t, d, f, s) = (
        col("coin")?,
        col("t")?,
        col("dir")?,
        col("filled")?,
        col("stood")?,
    );
    lines
        .map(|l| {
            let x: Vec<&str> = l.split('\t').collect();
            let at = |i: usize| x.get(i).copied().context("a short row");
            Ok(Trigger {
                coin: at(c)?.to_string(),
                t: at(t)?.parse()?,
                dir: at(d)?.parse()?,
                filled: at(f)? == "1" || at(s)? == "1",
                gap: at(g)?.parse()?,
                limx: at(lx)?.parse()?,
                ex: at(e)?.parse()?,
            })
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
struct State {
    age: i64,
    cell: f64,
    plain: f64,
    best: Option<f64>,
}

#[derive(Clone, Debug)]
struct Arrival {
    tr: Trigger,
    le: f64,
    gap: f64,
    okx_1s: f64,
    st: f64,
    late: f64,
    at: i64,
    mult: f64,
    plain: f64,
    cell: f64,
    /// Binance's price less 0.5 % lies inside OKX's band
    inside: bool,
    /// a fill of the critic's at a price the cell's limit takes
    taken: bool,
    /// at the arrival, + 5, + 20, + 150 ms, and the first state after it
    states: [Option<State>; 5],
    wait: Option<i64>,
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

/// The prints of the trigger's ms that are 2.5 % from the last print a second or more earlier, and that earlier print.
fn moved(bn: &Prints, t: i64, dir: f64) -> Option<(Vec<usize>, usize)> {
    let j = bn.upto(t - 1_000).checked_sub(1)?;
    let at = (bn.upto(t - 1)..bn.upto(t))
        .filter(|&i| dir * (bn.p[i] / bn.p[j] - 1.0) >= MOVE - 1e-12)
        .collect();
    Some((at, j))
}

/// The last price at or before print `i` of the takers `sell`.
fn side_price(p: &Prints, i: usize, sell: bool) -> Option<f64> {
    (0..=i).rev().find(|&k| p.sell[k] == sell).map(|k| p.p[k])
}

/// The `nth` of those prints whose gap is there: Binance's price of the one who leaves against OKX's price of the one who enters, as known
/// 20 ms before the arrival. Returns the print, Binance's price and the gap. The first print of a burst's ms often still has the old price
/// of the leaving side, and is no trigger.
fn trigger_print(
    bn: &Prints,
    okx: &Prints,
    at: &[usize],
    t: i64,
    dir: f64,
    st: f64,
    nth: usize,
) -> Option<(usize, f64, f64)> {
    let known = okx.upto(t + ARRIVE_MS - OKX_FEED_MS).checked_sub(1)?;
    let en = side_price(okx, known, dir < 0.0)?;
    at.iter()
        .filter_map(|&i| {
            let le = side_price(bn, i, dir > 0.0)?;
            let gap = dir * (le / (en * st) - 1.0);
            (gap >= GAP - 1e-12).then_some((i, le, gap * 100.0))
        })
        .nth(nth)
}

/// The trade hours a trigger reads: the ten minutes of the standing difference before its earlier print.
fn trade_hours(t: i64, out: &mut BTreeSet<i64>) {
    out.extend((t - 700_000) / HOUR_MS..=t / HOUR_MS);
}

/// The arrivals of one coin with their limits; the reasons of the ones that have none are counted in `out_of`.
fn arrivals(
    vendor: &Vendor,
    root: &PathBuf,
    sym: &str,
    inst: Inst,
    list: &[Trigger],
    out_of: &mut BTreeMap<&'static str, usize>,
) -> Result<Vec<Arrival>> {
    let coin = &list[0].coin;
    let mut hours = BTreeSet::new();
    list.iter().for_each(|x| trade_hours(x.t, &mut hours));
    let hours: Vec<i64> = hours.into_iter().collect();
    let get = |venue: &str, name: &str| -> Result<Prints> {
        let mut files = Vec::new();
        for h in hours.chunks(AT_ONCE) {
            files.extend(vendor.files(venue, name, h)?);
        }
        prints(&files).with_context(|| format!("{venue} {name}"))
    };
    let (okx, vbn) = (get(OKX, sym)?, get(BINANCE, coin)?);
    let mut tape = CoinTape::with_last_day(root, coin, LAST_DAY);
    let mut out = Vec::new();
    let mut seen: BTreeMap<(i64, bool), usize> = BTreeMap::new();
    for tr in list {
        let nth = seen.entry((tr.t, tr.dir > 0.0)).or_default();
        let bn = tick(&mut tape, tr.t - 800_000, tr.t + 1);
        let Some((prints_at, r)) = moved(&bn, tr.t, tr.dir).filter(|x| !x.0.is_empty()) else {
            *out_of.entry("no print in the tick store").or_default() += 1;
            continue;
        };
        let Some(st) = standing(&bn, &okx, bn.t[r]) else {
            *out_of.entry("no standing difference").or_default() += 1;
            continue;
        };
        let Some(k) = okx.upto(tr.t - 1_000).checked_sub(1) else {
            *out_of.entry("no OKX price a second before").or_default() += 1;
            continue;
        };
        let found = trigger_print(&bn, &okx, &prints_at, tr.t, tr.dir, st, *nth);
        *nth += 1;
        let Some((i, le, gap)) = found else {
            *out_of.entry("no print with the gap").or_default() += 1;
            continue;
        };
        let lag = lag_of(&vbn, tr.t, bn.p[i], bn.sell[i]);
        let late = calm_median(&vbn, tr.t).map_or(f64::NAN, |m| lag - m);
        let at = tr.t
            + if late > LATE_MS {
                5 + late.round() as i64
            } else {
                ARRIVE_MS
            };
        let (plain, cell) = limits(tr.dir, le, st, okx.p[k], inst.band);
        out.push(Arrival {
            tr: tr.clone(),
            le,
            gap,
            okx_1s: okx.p[k],
            st,
            late,
            at,
            mult: inst.mult,
            plain,
            cell,
            inside: tr.dir * (cell - plain) >= 0.0,
            taken: tr.filled && takes(tr, le, st, cell),
            states: [None; 5],
            wait: None,
        });
    }
    Ok(out)
}

/// Whether the cell's limit takes the critic's fill price. His columns give it through Binance's price 1 s before the trigger, to 0.01 %.
fn takes(tr: &Trigger, le: f64, st: f64, cell: f64) -> bool {
    let before = le * (1.0 - tr.dir * LIMIT) / (1.0 + tr.dir * tr.limx / 100.0);
    let paid = before * (1.0 + tr.dir * tr.ex / 100.0) / st;
    tr.dir * (cell - paid) >= -1e-4 * cell
}

/// The book states of one hour for its arrivals, the file walked once.
fn read_hour(t: &Table, list: &mut [&mut Arrival]) {
    let time = times(t);
    let mut asks: Vec<(i64, usize, usize)> = Vec::new();
    for (k, a) in list.iter_mut().enumerate() {
        for (s, d) in AFTER.iter().enumerate() {
            asks.push((a.at + d, k, s));
        }
        if let Some(&n) = time.get(time.partition_point(|&x| x <= a.at)) {
            a.wait = Some(n - a.at);
            asks.push((n, k, AFTER.len()));
        }
    }
    asks.sort_unstable();
    let at: Vec<i64> = asks.iter().map(|x| x.0).collect();
    walk(t, &at, |q, got| {
        let (when, k, s) = asks[q];
        let a = &mut list[k];
        a.states[s] = got.map(|(last, book)| State {
            age: when - last,
            cell: book.money(a.tr.dir, a.cell, a.mult),
            plain: book.money(a.tr.dir, a.plain, a.mult),
            best: book.best(a.tr.dir),
        });
    });
}

fn books(vendor: &Vendor, sym: &str, list: &mut [Arrival]) -> Result<()> {
    let mut hours: BTreeMap<i64, Vec<&mut Arrival>> = BTreeMap::new();
    for a in list {
        hours.entry(a.at / HOUR_MS).or_default().push(a);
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

fn at_share(v: &[f64], q: f64) -> f64 {
    v.get(((v.len().saturating_sub(1)) as f64 * q).round() as usize)
        .copied()
        .unwrap_or(f64::NAN)
}

/// One line of the table: the $ of the state at the arrival under one limit.
fn line(name: &str, v: &[&Arrival], pick: fn(&State) -> f64) -> String {
    let mut x: Vec<f64> = v
        .iter()
        .filter_map(|a| a.states[0].map(|s| pick(&s)))
        .collect();
    x.sort_by(f64::total_cmp);
    format!(
        "| {name} | {} | {} | {:.0} | {:.0} | {:.0} | {:.0} | {} | {} |\n",
        v.len(),
        v.len() - x.len(),
        median(x.clone()).unwrap_or(f64::NAN),
        at_share(&x, 0.25),
        at_share(&x, 0.75),
        at_share(&x, 0.9),
        x.iter().filter(|&&d| d >= 100.0).count(),
        x.iter().filter(|&&d| d >= 500.0).count(),
    )
}

fn table(all: &[Arrival]) -> String {
    let group = |f: &dyn Fn(&Arrival) -> bool| all.iter().filter(|a| f(a)).collect::<Vec<_>>();
    let mut groups: Vec<(String, Vec<&Arrival>)> = vec![
        ("all".into(), group(&|_| true)),
        ("fills".into(), group(&|a| a.tr.filled)),
        ("inside the band".into(), group(&|a| a.inside)),
        (
            "fills inside the band".into(),
            group(&|a| a.tr.filled && a.inside),
        ),
        ("fills the cell's limit takes".into(), group(&|a| a.taken)),
        (
            "the same without BTWUSDT".into(),
            group(&|a| a.taken && a.tr.coin != "BTWUSDT"),
        ),
        ("without BTWUSDT".into(), group(&|a| a.tr.coin != "BTWUSDT")),
        (
            "fills without BTWUSDT".into(),
            group(&|a| a.tr.filled && a.tr.coin != "BTWUSDT"),
        ),
    ];
    for d in all.iter().map(|a| a.tr.t / DAY_MS).collect::<BTreeSet<_>>() {
        // 20 727 = 1 October 2026
        let day = d - 20_726;
        groups.push((format!("{day} Oct"), group(&|a| a.tr.t / DAY_MS == d)));
        groups.push((
            format!("{day} Oct fills"),
            group(&|a| a.tr.filled && a.tr.t / DAY_MS == d),
        ));
    }
    let head = "| group | n | no book | median $ | 25 % | 75 % | 90 % | >= 100 $ | >= 500 $ |\n|---|---|---|---|---|---|---|---|---|\n";
    let mut out = String::new();
    for (title, pick) in [
        (
            "limit with OKX's band (the cell)",
            (|s: &State| s.cell) as fn(&State) -> f64,
        ),
        ("limit without the band", |s: &State| s.plain),
    ] {
        let _ = write!(out, "\n{title}\n\n{head}");
        for (name, v) in &groups {
            out += &line(name, v, pick);
        }
    }
    out += "\n| state | group | n with book | median $ cell | median $ no band | >= 100 $ cell | >= 500 $ cell |\n|---|---|---|---|---|---|---|\n";
    let names = ["arrival", "+ 5 ms", "+ 20 ms", "+ 150 ms", "first after"];
    for (s, name) in names.iter().enumerate() {
        for (g, v) in &groups[..2] {
            let st: Vec<State> = v.iter().filter_map(|a| a.states[s]).collect();
            let cell: Vec<f64> = st.iter().map(|x| x.cell).collect();
            let _ = writeln!(
                out,
                "| {name} | {g} | {} | {:.0} | {:.0} | {} | {} |",
                st.len(),
                median(cell.clone()).unwrap_or(f64::NAN),
                median(st.iter().map(|x| x.plain).collect()).unwrap_or(f64::NAN),
                cell.iter().filter(|&&d| d >= 100.0).count(),
                cell.iter().filter(|&&d| d >= 500.0).count(),
            );
        }
    }
    for (g, v) in &groups[..2] {
        let mut age: Vec<f64> = v
            .iter()
            .filter_map(|a| a.states[0].map(|s| s.age as f64))
            .collect();
        let mut wait: Vec<f64> = v.iter().filter_map(|a| a.wait.map(|w| w as f64)).collect();
        let mut gap: Vec<f64> = v
            .iter()
            .filter_map(|a| {
                let best = a.states[0]?.best?;
                Some(a.tr.dir * (a.le / (best * a.st) - 1.0) * 100.0)
            })
            .collect();
        for x in [&mut age, &mut wait, &mut gap] {
            x.sort_by(f64::total_cmp);
        }
        let _ = writeln!(
            out,
            "\n{g}: age of the state ms 25/50/75/90/max {:.0}/{:.0}/{:.0}/{:.0}/{:.0}; next state after, ms 50/90 {:.0}/{:.0}; best quote to Binance % 25/50/75 {:.2}/{:.2}/{:.2}, at or under 0.5 % {} of {}; trigger print over 55 ms late {}",
            at_share(&age, 0.25),
            at_share(&age, 0.5),
            at_share(&age, 0.75),
            at_share(&age, 0.9),
            at_share(&age, 1.0),
            at_share(&wait, 0.5),
            at_share(&wait, 0.9),
            at_share(&gap, 0.25),
            at_share(&gap, 0.5),
            at_share(&gap, 0.75),
            gap.iter().filter(|&&g| g <= 0.5).count(),
            gap.len(),
            v.iter().filter(|a| a.late > LATE_MS).count(),
        );
    }
    out
}

fn rows(all: &[Arrival]) -> String {
    let mut out = String::from(
        "coin\tt\tdir\tfilled\tarrive\tlate\tst\tle\tlim_plain\tlim_cell\tmult\tage\twait\tbest\tusd\tusd_noband\tusd5\tusd20\tusd150\tusd_first\tgap\tgap_critic\tokx_1s\n",
    );
    let num = |x: Option<f64>| x.map_or_else(|| "-".into(), |x| format!("{x:.2}"));
    for a in all {
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{:.1}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            a.tr.coin,
            a.tr.t,
            a.tr.dir,
            u8::from(a.tr.filled),
            a.at,
            a.late,
            a.st,
            a.le,
            a.plain,
            a.cell,
            a.mult,
            a.states[0].map_or_else(|| "-".into(), |s| s.age.to_string()),
            a.wait.map_or_else(|| "-".into(), |w| w.to_string()),
            a.states[0]
                .and_then(|s| s.best)
                .map_or_else(|| "-".into(), |b| b.to_string()),
            num(a.states[0].map(|s| s.cell)),
            num(a.states[0].map(|s| s.plain)),
            num(a.states[1].map(|s| s.cell)),
            num(a.states[2].map(|s| s.cell)),
            num(a.states[3].map(|s| s.cell)),
            num(a.states[4].map(|s| s.cell)),
        );
        out.pop();
        let _ = writeln!(out, "\t{:.3}\t{:.3}\t{}", a.gap, a.tr.gap, a.okx_1s);
    }
    out
}

pub fn run(a: &Args) -> Result<()> {
    let list = triggers(&std::fs::read_to_string(&a.triggers)?)?;
    let inst = instruments(&a.instruments)?;
    let vendor = Vendor::from_env()?;
    std::fs::create_dir_all(&a.out)?;
    let mut by: BTreeMap<&str, Vec<Trigger>> = BTreeMap::new();
    for t in &list {
        by.entry(&t.coin).or_default().push(t.clone());
    }
    let mut all = Vec::new();
    let mut out_of = BTreeMap::new();
    for (coin, list) in &by {
        let Some(sym) = okx_name(&inst, coin) else {
            *out_of.entry("no OKX contract").or_default() += list.len();
            continue;
        };
        let ins = inst[&sym];
        let mut got = arrivals(&vendor, &a.tick_root, &sym, ins, list, &mut out_of)?;
        books(&vendor, &sym, &mut got)?;
        all.append(&mut got);
    }
    std::fs::write(a.out.join("size.tsv"), rows(&all))?;
    let text = table(&all);
    let same = all
        .iter()
        .filter(|a| (a.gap - a.tr.gap).abs() <= 0.01)
        .count();
    std::fs::write(a.out.join("size.md"), &text)?;
    println!(
        "gap within 0.01 % of the critic's in {same} of {}\ntriggers {} (fills {}), read {}, out {out_of:?}; coins {}; vendor trade and book files asked {}, missing {}",
        all.len(),
        list.len(),
        list.iter().filter(|t| t.filled).count(),
        all.len(),
        by.len(),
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
}
