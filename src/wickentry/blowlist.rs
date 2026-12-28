//! TK-1125 «look for the blow elsewhere»: every blow of every crypto contract in the tick store, and the context directory (`windows.tsv`, `tk.tsv`, `rank.tsv`) of short windows around them that lets `retune run` take them all
//! (card `kb/task/TK-1125/blow-elsewhere.md`). The blow is the one of the engine (`blow.rs`: `ref_print`, `short_of`, `take_quiet`), with the cell's `be` / `bw` replaced by the widest net the grid can ask for: a move of
//! `MOVE_X` or more within one of `WINS_MS`. Each coin-day is decoded once, coins in parallel.
//!
//! Out: `blows.tsv` (one row per blow: coin, side, `t_blow_ms`, move %, the shortest window that has the move, price, reference price), `days.tsv` (traded $ per coin-day), `coins.tsv` (coin id, first print of a listing),
//! `ctx/<block>/` (the windows), the counts on stdout.

use super::blow::{ref_print, short_of, take_quiet, BlowCfg};
use super::retune::driver::parse_blocks;
use crate::wickwalk::month::Month;
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::{first_readable_day, last_day_for, CoinTape, DAY_MS};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// The smallest move the list keeps (a fraction) and the windows it is looked for in, shortest first.
pub const MOVE_X: f64 = 0.025;
pub const WINS_MS: [i64; 5] = [250, 500, 1_000, 2_000, 5_000];
/// A window opens this long before its first moving print and closes this long after its last one: orders lived at most 98 s and lots at most 65 s in the run over the 2 h windows (`blow-map/run/p0`), and the tape goes on past `wend` by the run's `--timeout-s` + 60 s.
pub const PRE_MS: i64 = 10_000;
pub const AFTER_MS: i64 = 300_000;

/// What `alpha-wickentry blow-list` reads.
#[derive(clap::Args, Debug)]
pub struct ListArgs {
    /// the tick store (`<root>/<SYM>/<SYM>-<day>.tk`)
    #[arg(long)]
    pub root: PathBuf,
    /// the crypto contracts, separated by commas or new lines
    #[arg(long)]
    pub symbols: PathBuf,
    #[arg(long, default_value = "LYNUSDT")]
    pub exclude: String,
    /// `key:first-day:last-day,...`, as `retune run --blocks`
    #[arg(long)]
    pub blocks: String,
    /// a context root whose coin numbers are kept (`<dir>/<block>/windows.tsv`); new coins follow them
    #[arg(long)]
    pub ids_ctx: Option<PathBuf>,
    /// `contracts.csv` (columns `symbol`, `onboard_date`), for the first print of a listing
    #[arg(long)]
    pub contracts: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 8)]
    pub threads: usize,
    /// the tape the run reads past a window's end, seconds: its `--timeout-s` + 60
    #[arg(long, default_value_t = 660)]
    pub tail_s: i64,
}

/// One blow of the list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    /// the side of the order against it: +1 buy (the price fell)
    pub sd: i8,
    pub t: i64,
    pub move_pct: f64,
    pub win_ms: i64,
    pub price: f64,
    pub ref_p: f64,
}

/// The blows of one coin's tape, fed day by day in time order.
pub struct Detector {
    /// the smallest move kept (a fraction) and the windows it is looked for in, shortest first
    x: f64,
    wins: &'static [i64],
    t: Vec<i64>,
    p: Vec<f64>,
    /// the last blow of each side (buy, sell)
    last: [Option<i64>; 2],
}

impl Default for Detector {
    fn default() -> Self {
        Detector::new(MOVE_X, &WINS_MS)
    }
}

impl Detector {
    /// The detector of moves of `x` or more within one of `wins` ms.
    #[must_use]
    pub fn new(x: f64, wins: &'static [i64]) -> Self {
        Detector {
            x,
            wins,
            t: Vec::new(),
            p: Vec::new(),
            last: [None; 2],
        }
    }

    /// A day without a file: nothing before it is a reference any more.
    pub fn gap(&mut self) {
        self.t.clear();
        self.p.clear();
    }

    /// The day `[.., day_end)` of the tape: the rows of the blows at or after `from` into `rows`, the time of every print that moved (either side, any window, the quiet time not asked) into `moved`.
    pub fn day(
        &mut self,
        t: &[i64],
        p: &[f64],
        day_end: i64,
        from: i64,
        rows: &mut Vec<Row>,
        moved: &mut Vec<i64>,
    ) {
        let start = self.t.len();
        self.t.extend_from_slice(t);
        self.p.extend_from_slice(p);
        let mut cur = vec![0usize; self.wins.len()];
        for i in start..self.t.len().min(self.p.len()) {
            let (Some(&ti), Some(&pi)) = (self.t.get(i), self.p.get(i)) else {
                break;
            };
            // the first (shortest) window that has the move, per side
            let mut hit: [Option<(i64, f64)>; 2] = [None, None];
            for (&w, j) in self.wins.iter().zip(cur.iter_mut()) {
                let Some(pj) = ref_print(&self.t, i, w, j).and_then(|k| self.p.get(k)) else {
                    continue;
                };
                for (sd, h) in [1.0, -1.0].into_iter().zip(hit.iter_mut()) {
                    if h.is_none() && !short_of(sd, pi, *pj, self.x) {
                        *h = Some((w, *pj));
                    }
                }
            }
            if hit.iter().any(Option::is_some) {
                moved.push(ti);
            }
            for ((sd, h), last) in [1i8, -1].into_iter().zip(hit).zip(self.last.iter_mut()) {
                let Some((win_ms, ref_p)) = h else {
                    continue;
                };
                if ti >= from && take_quiet(last, ti, BlowCfg::OFF.quiet_ms) {
                    rows.push(Row {
                        sd,
                        t: ti,
                        move_pct: (pi / ref_p - 1.0) * 100.0,
                        win_ms,
                        price: pi,
                        ref_p,
                    });
                }
            }
        }
        // the prints a reference of the next day can be: from the last one at or before the widest window back from midnight
        let widest = self.wins.iter().copied().max().unwrap_or(0);
        let keep = self
            .t
            .partition_point(|&x| x <= day_end.saturating_sub(widest))
            .saturating_sub(1);
        self.t.drain(..keep);
        self.p.drain(..keep);
    }
}

/// The windows `(D, wend)` of one block `[lo, hi)` around the moving prints `moved` (sorted): `[t - PRE_MS, t + AFTER_MS]`, overlapping ones merged, then cut so that every day the run needs from `D` to `wend + tail` exists
/// (`have`) and is at most `last_day` (the run's last readable day of the block). A window whose first moving print no longer fits is dropped.
#[must_use]
pub fn windows(
    moved: &[i64],
    (lo, hi): (i64, i64),
    tail: i64,
    last_day: i64,
    have: &dyn Fn(i64) -> bool,
) -> Vec<(i64, i64)> {
    // (D, wend, the first moving print)
    let mut merged: Vec<(i64, i64, i64)> = Vec::new();
    for &t in moved.iter().filter(|&&t| t >= lo && t < hi) {
        let (d, wend) = ((t - PRE_MS).max(lo), (t + AFTER_MS).min(hi - 1));
        match merged.last_mut() {
            Some(w) if d <= w.1 => w.1 = w.1.max(wend),
            _ => merged.push((d, wend, t)),
        }
    }
    merged
        .into_iter()
        .filter_map(|(d, wend, first)| {
            let end_day = (wend + tail - 1).div_euclid(DAY_MS);
            let bad = (d.div_euclid(DAY_MS)..=end_day).find(|&x| x > last_day || !have(x));
            let wend = bad.map_or(wend, |x| wend.min(x * DAY_MS - tail));
            (wend >= first).then_some((d, wend))
        })
        .collect()
}

/// The price step of a day's prints (x 1e8): the coarsest of 1 / 2 / 5 x 10^k, at most a tenth of the first price, that 80 % of them are multiples of; 0 without one. A gcd over every print is not it: the market prints off its
/// own step (a settlement; on some coins a few per cent of a whole day), and one such print makes the gcd finer. The days of the coins checked (AGT, AKE, IRYS, 1000000BOB, Oct - Dec) had either under 10 % or over 80 % of their
/// prints off the coarser grid (one day between), and on a true finer step a coarser one holds 50 % of the prints at most.
pub fn grid_step(prices: &[i64]) -> i64 {
    let Some(&first) = prices.first() else {
        return 0;
    };
    let (top, spare) = (first / 10, prices.len() / 5);
    let mut steps = Vec::new();
    let mut dec = 1i64;
    while dec <= top {
        steps.extend([dec, 2 * dec, 5 * dec]);
        dec *= 10;
    }
    steps
        .into_iter()
        .rev()
        .filter(|&c| c <= top)
        .find(|&c| prices.iter().filter(|&&p| p % c != 0).nth(spare).is_none())
        .unwrap_or(0)
}

/// What one coin gives.
#[derive(Default)]
struct Coin {
    rows: Vec<Row>,
    moved: Vec<i64>,
    have: BTreeSet<i64>,
    /// (day, traded $)
    usd: Vec<(i64, f64)>,
    /// day -> its price step x 1e8 (`grid_step`)
    step: BTreeMap<i64, i64>,
    first_print: i64,
}

fn day_of(date: &str) -> Result<i64> {
    Ok(Month::parse(&format!("{date}:{date}"))?
        .ms0
        .div_euclid(DAY_MS))
}

/// The first day with a file of a coin in the store.
fn first_file_day(root: &Path, sym: &str) -> Option<i64> {
    fs::read_dir(root.join(sym))
        .ok()?
        .filter_map(|e| {
            let name = e.ok()?.file_name().into_string().ok()?;
            let date = name
                .strip_prefix(sym)?
                .strip_prefix('-')?
                .strip_suffix(".tk")?;
            day_of(date).ok()
        })
        .min()
}

/// The coin's days `lo - 1 ..= hi` decoded once each; `listed` = the coin's listing day by the contracts table.
fn scan_coin(root: &Path, sym: &str, lo: i64, hi: i64, listed: Option<i64>) -> Coin {
    let mut c = Coin::default();
    let mut tape = CoinTape::with_last_day(root, sym, hi);
    let mut det = Detector::default();
    for d in lo - 1..=hi {
        let (sl, v) = tape.slice_usd(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS);
        if !sl.ok {
            det.gap();
            continue;
        }
        c.have.insert(d);
        c.usd.push((d, v.iter().sum()));
        c.step.insert(d, grid_step(&sl.pe8));
        let p: Vec<f64> = sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
        det.day(
            &sl.t,
            &p,
            (d + 1) * DAY_MS,
            lo * DAY_MS,
            &mut c.rows,
            &mut c.moved,
        );
    }
    // a listing: the store's first file is on the contract's onboard day (not the store's own first day)
    if let Some(first) = first_file_day(root, sym)
        .filter(|&f| f > first_readable_day() && listed.is_some_and(|on| (f - on).abs() <= 1))
    {
        let sl = CoinTape::with_last_day(root, sym, hi).slice(
            first * DAY_MS,
            (first + 1) * DAY_MS,
            first * DAY_MS,
        );
        c.first_print = sl.t.first().copied().unwrap_or(0);
    }
    c
}

/// `symbol -> onboard day` of the contracts table.
fn onboard_days(path: &Path) -> Result<HashMap<String, i64>> {
    let mut rd =
        csv::Reader::from_path(path).with_context(|| format!("read {}", path.display()))?;
    let h = rd.headers()?.clone();
    let col = |name: &str| {
        h.iter()
            .position(|x| x == name)
            .ok_or_else(|| anyhow!("{}: no column {name}", path.display()))
    };
    let (is, io) = (col("symbol")?, col("onboard_date")?);
    let mut m = HashMap::new();
    for r in rd.records() {
        let r = r?;
        if let (Some(sym), Some(Ok(day))) = (r.get(is), r.get(io).map(day_of)) {
            m.insert(sym.to_string(), day);
        }
    }
    Ok(m)
}

/// The coin numbers of an existing context root.
pub(crate) fn old_ids(root: &Path, keys: &[String]) -> Result<HashMap<String, u32>> {
    let mut m = HashMap::new();
    for key in keys {
        let path = root.join(key).join("windows.tsv");
        let text = fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        for ln in text.lines().skip(1) {
            let mut f = ln.split('\t');
            if let (Some(coin), Some(sym)) = (f.next(), f.next()) {
                m.insert(sym.to_string(), coin.parse()?);
            }
        }
    }
    Ok(m)
}

fn month_of(day: i64) -> String {
    let date = crate::breakout::xgrid::xcols::date_of_day(day);
    date.get(..7).unwrap_or_default().to_string()
}

/// `alpha-wickentry blow-list`.
pub fn run(a: &ListArgs) -> Result<()> {
    let blocks = parse_blocks(&a.blocks)?;
    let (Some(first), Some(last)) = (blocks.first(), blocks.last()) else {
        bail!("no blocks");
    };
    let (lo, hi) = (first.lo, last.hi - 1);
    let text =
        fs::read_to_string(&a.symbols).with_context(|| format!("read {}", a.symbols.display()))?;
    let syms: BTreeSet<String> = text
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty() && !a.exclude.split(',').any(|x| x == *s))
        .map(str::to_string)
        .collect();
    let syms: Vec<String> = syms.into_iter().collect();
    let listed = onboard_days(&a.contracts)?;
    let next = AtomicUsize::new(0);
    let done: Mutex<BTreeMap<usize, Coin>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|s| {
        for _ in 0..a.threads.max(1) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some(sym) = syms.get(k) else {
                    break;
                };
                let c = scan_coin(&a.root, sym, lo, hi, listed.get(sym).copied());
                if let Ok(mut m) = done.lock() {
                    m.insert(k, c);
                }
            });
        }
    });
    let done = done
        .into_inner()
        .map_err(|_| anyhow!("a coin job panicked"))?;
    if done.len() != syms.len() {
        bail!("{} coins of {} came back", done.len(), syms.len());
    }
    write_out(a, &blocks, &syms, &done, (lo, hi))
}

fn write_out(
    a: &ListArgs,
    blocks: &[super::retune::book::Block],
    syms: &[String],
    done: &BTreeMap<usize, Coin>,
    (lo, hi): (i64, i64),
) -> Result<()> {
    let keys: Vec<String> = blocks.iter().map(|b| b.key.clone()).collect();
    let mut ids = match &a.ids_ctx {
        Some(root) => old_ids(root, &keys)?,
        None => HashMap::new(),
    };
    let mut free = ids.values().copied().max().unwrap_or(0);
    for s in syms {
        ids.entry(s.clone()).or_insert_with(|| {
            free += 1;
            free
        });
    }
    let id = |s: &str| ids.get(s).copied().unwrap_or(0);

    let mut blows =
        String::from("coin\tsym\tsd\tt_blow_ms\tmove_pct\twindow_ms\tprice\tref_price\n");
    let mut days = String::from("coin\tsym\tday\tusd\tstep_e8\n");
    let mut coins = String::from("coin\tsym\tlisting_first_ms\n");
    // missing coin-days by month: before the coin's first file, after its last one, between
    let mut miss: BTreeMap<String, [u64; 3]> = BTreeMap::new();
    let mut n_read = 0u64;
    let mut by_month: BTreeMap<String, [u64; 2]> = BTreeMap::new();
    for (k, sym) in syms.iter().enumerate() {
        let Some(c) = done.get(&k) else {
            continue;
        };
        let coin = id(sym);
        for r in &c.rows {
            writeln!(
                blows,
                "{coin}\t{sym}\t{}\t{}\t{:.4}\t{}\t{}\t{}",
                r.sd, r.t, r.move_pct, r.win_ms, r.price, r.ref_p
            )?;
            let m = by_month
                .entry(month_of(r.t.div_euclid(DAY_MS)))
                .or_default();
            m[0] += 1;
            if r.move_pct.abs() >= 4.0 && r.win_ms <= 1_000 {
                m[1] += 1;
            }
        }
        for &(d, usd) in &c.usd {
            let step = c.step.get(&d).copied().unwrap_or(0);
            writeln!(days, "{coin}\t{sym}\t{d}\t{usd:.0}\t{step}")?;
        }
        writeln!(coins, "{coin}\t{sym}\t{}", c.first_print)?;
        let have = c.have.range(lo..=hi);
        n_read += u64::try_from(have.clone().count()).unwrap_or(0);
        let (first, last) = (have.clone().next(), have.clone().next_back());
        for d in (lo..=hi).filter(|d| !c.have.contains(d)) {
            let kind = match (first, last) {
                (Some(&f), _) if d < f => 0,
                (_, Some(&l)) if d > l => 1,
                (Some(_), _) => 2,
                _ => 0,
            };
            if let Some(x) = miss.entry(month_of(d)).or_default().get_mut(kind) {
                *x += 1;
            }
        }
    }
    fs::create_dir_all(&a.out)?;
    fs::write(a.out.join("blows.tsv"), blows)?;
    fs::write(a.out.join("days.tsv"), days)?;
    fs::write(a.out.join("coins.tsv"), coins)?;

    println!(
        "coins {} (excluded {}), coin-days read {n_read}",
        syms.len(),
        a.exclude
    );
    for (m, [before, after, hole]) in &miss {
        println!("missing coin-days {m}: before the first file {before}, after the last {after}, between {hole}");
    }
    for (m, [all, four]) in &by_month {
        println!("blows {m}: {all} (of them 4 % or more within 1 s {four})");
    }

    let tail = a.tail_s * 1_000;
    let mut order: Vec<(u32, usize)> = syms.iter().enumerate().map(|(k, s)| (id(s), k)).collect();
    order.sort_unstable();
    for b in blocks {
        let (t_lo, t_hi) = (b.t_lo(), b.t_hi());
        let dir = a.out.join("ctx").join(&b.key);
        fs::create_dir_all(&dir)?;
        let mut text = String::from("coin\tsym\tD\twend\tsrc\tdfl\n");
        let (mut n, mut secs, mut lost, mut all, mut n_coins) = (0u64, 0i64, 0u64, 0u64, 0u64);
        // one price step a coin and day (`ticks.tsv`: the exchange changes it inside a block), and the coins with more than one
        let mut ticks = String::new();
        let mut moved_step = 0u64;
        for &(coin, k) in &order {
            let (Some(sym), Some(c)) = (syms.get(k), done.get(&k)) else {
                continue;
            };
            let w = windows(&c.moved, (t_lo, t_hi), tail, last_day_for(t_hi), &|d| {
                c.have.contains(&d)
            });
            n_coins += u64::from(!w.is_empty());
            let mut steps = BTreeSet::new();
            for (day, &step) in c.step.range(b.lo..b.hi).filter(|x| *x.1 > 0) {
                writeln!(ticks, "{sym}\t{day}\t{}", f64_from_i64(step) / 1e8)?;
                steps.insert(step);
            }
            moved_step += u64::from(steps.len() > 1);
            for &(d, wend) in &w {
                writeln!(text, "{coin}\t{sym}\t{d}\t{wend}\t1\t0")?;
                n += 1;
                secs += (wend - d) / 1_000;
            }
            for r in c.rows.iter().filter(|r| r.t >= t_lo && r.t < t_hi) {
                all += 1;
                let k = w.partition_point(|&(d, _)| d <= r.t);
                let inside = k
                    .checked_sub(1)
                    .and_then(|k| w.get(k))
                    .is_some_and(|&(_, wend)| r.t <= wend);
                lost += u64::from(!inside);
            }
        }
        fs::write(dir.join("windows.tsv"), text)?;
        fs::write(dir.join("tk.tsv"), "")?;
        fs::write(dir.join("rank.tsv"), "")?;
        fs::write(dir.join("ticks.tsv"), ticks)?;
        println!(
            "price step {}: coins with more than one step among their days {moved_step}",
            b.key
        );
        println!(
            "windows {}: {n} of {n_coins} coins, {secs} s in all, blows outside them {lost} of {all}",
            b.key
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests;
