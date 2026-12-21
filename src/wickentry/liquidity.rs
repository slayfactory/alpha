//! TK-1125 liquidity labels (В-352): what the coin's prints looked like around every entry of a stored layer, written beside the lots and never used to remove one.
//!
//! Owner: «вот такие монеты мы не торгуем LYNUSDT посмотри они не двигаются там буквально не будет косаря или двух косарей объёма» · «по фильтру ликвидности - сразу видно гди ликвидности хуй и где не будет торговаться - где график рваный как LYN».
//! His notion is a look («рваный график», no volume) with no formula and no unit, so EVERY measure below is OUR reading of it; each is a LABEL of a lot (В-350: «ours» or «not checked» may only label).
//!
//! * turnover: the traded $ (`price x quantity` of the prints) in {1, 5, 15} min before the entry (`[t_in - W, t_in)`) and over the hold (`[t_in, t_out)`);
//! * raggedness over the same three windows before the entry: the share of 1-s bins and of 1-min bins with no print, the share of 1-min bins with prints whose high = low, the median and p90 jump between
//!   CONSECUTIVE DISTINCT print prices (% of the previous price and ticks), the distinct prices per 1-min bin (median over the bins; an empty bin is 0), and the tick as % of the entry price;
//!   bins start at the window's start (`t_in - W`), not on the clock minute; a tick is `tick_of` of the coin's day of the entry (the engine's definition).
//!
//! The input is the `fills.tsv` of `alpha-wickentry retune run --dump-fills` (one row per lot). The tape is the engine's (`wickwalk::tape`: the same slicer and day reader, one new accessor of the quantity). The output: `lots-turnover.tsv`
//! (every lot and every measure), `coins.tsv` (median, p10, p90 per coin and column), `curve.tsv` (per month, column and bar: lots, coins and $ the bar would remove, the focus coin's share), `realism.tsv` (our lot against the window's
//! turnover), `tables.md` (the tables of the README), `summary.json`. Python never computes any of it (В-339).

use super::retune::volcut::fmt_g;
use crate::breakout::xgrid::xcols::date_of_day;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use crate::wickwalk::tape::{extend_last_day_to_month, CoinTape, DAY_MS};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const MINUTE_MS: i64 = 60_000;
/// The look-back windows before the entry, in minutes.
pub const LOOK_MIN: [i64; 3] = [1, 5, 15];
/// The windows of the turnover: the look-backs and the hold.
pub const WIN: [&str; 4] = ["1m", "5m", "15m", "hold"];

/// Which side of a bar is the label: a low turnover and few distinct prices are `Below`, a big gap share and big jumps `AtLeast`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    Below,
    AtLeast,
}

/// One measure: the key of its columns, the words, the side of its bar, the bars of its curve (OURS, written before the run; the turnover's come from `--bars`) and how many windows it has (4 turnover, 3 raggedness, 1 the tick).
pub struct Meas {
    pub key: &'static str,
    pub text: &'static str,
    pub dir: Dir,
    pub bars: &'static [f64],
    pub wins: usize,
}

pub const MEAS: [Meas; 10] = [
    Meas {
        key: "to",
        text: "turnover, $ traded",
        dir: Dir::Below,
        bars: &[1000.0, 2000.0, 5000.0, 10_000.0],
        wins: 4,
    },
    Meas {
        key: "e1s",
        text: "share of 1-s bins with no print",
        dir: Dir::AtLeast,
        bars: &[0.5, 0.75, 0.9, 0.95],
        wins: 3,
    },
    Meas {
        key: "e1m",
        text: "share of 1-min bins with no print",
        dir: Dir::AtLeast,
        bars: &[0.1, 0.25, 0.5, 0.75],
        wins: 3,
    },
    Meas {
        key: "flat",
        text: "share of 1-min bins with prints that have high = low",
        dir: Dir::AtLeast,
        bars: &[0.25, 0.5, 0.75, 0.9],
        wins: 3,
    },
    Meas {
        key: "jmed_pct",
        text: "median jump between consecutive distinct print prices, % of price",
        dir: Dir::AtLeast,
        bars: &[0.02, 0.05, 0.1, 0.2],
        wins: 3,
    },
    Meas {
        key: "jp90_pct",
        text: "p90 jump between consecutive distinct print prices, % of price",
        dir: Dir::AtLeast,
        bars: &[0.1, 0.2, 0.5, 1.0],
        wins: 3,
    },
    Meas {
        key: "jmed_tk",
        text: "median jump between consecutive distinct print prices, ticks",
        dir: Dir::AtLeast,
        bars: &[2.0, 5.0, 10.0, 20.0],
        wins: 3,
    },
    Meas {
        key: "jp90_tk",
        text: "p90 jump between consecutive distinct print prices, ticks",
        dir: Dir::AtLeast,
        bars: &[10.0, 25.0, 50.0, 100.0],
        wins: 3,
    },
    Meas {
        key: "dist",
        text: "distinct prices per 1-min bin (median over the bins)",
        dir: Dir::Below,
        bars: &[2.0, 5.0, 10.0, 20.0],
        wins: 3,
    },
    Meas {
        key: "tick_pct",
        text: "tick as % of the entry price",
        dir: Dir::AtLeast,
        bars: &[0.01, 0.02, 0.05, 0.1],
        wins: 1,
    },
];

/// One output column: the measure, the window inside it, the name.
pub struct Col {
    pub m: usize,
    pub w: usize,
    pub name: String,
}

/// The columns in the file order: for each measure its windows.
pub fn columns() -> Vec<Col> {
    let mut v = Vec::new();
    for (m, ms) in MEAS.iter().enumerate() {
        for w in 0..ms.wins {
            let name = if ms.wins == 1 {
                ms.key.to_string()
            } else {
                format!("{}_{}", ms.key, WIN.get(w).copied().unwrap_or("?"))
            };
            v.push(Col { m, w, name });
        }
    }
    v
}

/// The index of column (measure `m`, window `w`) in [`columns`].
fn col_index(m: usize, w: usize) -> usize {
    MEAS.iter().take(m).map(|x| x.wins).sum::<usize>() + w
}

// ---------------------------------------------------------------------------------------------------------------------------------
// statistics

fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}

/// The linear-interpolation quantile of a SORTED slice (the median of an even count is the mean of the middle two); NaN for an empty slice.
pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return f64::NAN;
    }
    let pos = q * f64_from_usize(n - 1);
    let lo = usize_from_f64(pos.floor());
    let hi = usize_from_f64(pos.ceil());
    let (a, b) = (at(sorted, lo), at(sorted, hi));
    if lo == hi || a.to_bits() == b.to_bits() {
        return a;
    }
    a + (b - a) * (pos - pos.floor())
}

/// The finite-or-infinite (never NaN) values, sorted.
fn sorted_known(v: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut s: Vec<f64> = v.filter(|x| !x.is_nan()).collect();
    s.sort_by(f64::total_cmp);
    s
}

/// `x` is on the label side of `bar`; NaN never is.
pub fn caught(dir: Dir, x: f64, bar: f64) -> bool {
    match dir {
        Dir::Below => x < bar,
        Dir::AtLeast => x >= bar,
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the measures of one window

/// The raggedness of the prints of one look-back window (`t` ms and `p` price x 1e8, both sorted by time, all inside `[a, a + minutes x 60 s)`), NaN where a measure is undefined (no bin with a print, fewer than two distinct prices, no tick).
pub struct Rag {
    pub empty_1s: f64,
    pub empty_1m: f64,
    pub flat_1m: f64,
    pub jmed_pct: f64,
    pub jp90_pct: f64,
    pub jmed_tk: f64,
    pub jp90_tk: f64,
    pub dist_pm: f64,
}

pub fn ragged(t: &[i64], p: &[i64], a: i64, minutes: i64, tick_pe8: f64) -> Rag {
    // 1-s bins: the prints are sorted, so a new bin is a change of the bin number
    let n_s = minutes * 60;
    let (mut s_bins, mut last) = (0i64, i64::MIN);
    for &x in t {
        let b = (x - a).div_euclid(1000);
        if b != last {
            s_bins += 1;
            last = b;
        }
    }
    // 1-min bins
    let (mut empty, mut with_prints, mut flat) = (0i64, 0i64, 0i64);
    let mut dist: Vec<f64> = Vec::new();
    for k in 0..minutes {
        let (lo_t, hi_t) = (a + k * MINUTE_MS, a + (k + 1) * MINUTE_MS);
        let i = t.partition_point(|&x| x < lo_t);
        let j = t.partition_point(|&x| x < hi_t);
        let bin = p.get(i..j).unwrap_or(&[]);
        if bin.is_empty() {
            empty += 1;
            dist.push(0.0);
            continue;
        }
        with_prints += 1;
        let hi = bin.iter().copied().max().unwrap_or(0);
        let lo = bin.iter().copied().min().unwrap_or(0);
        if hi == lo {
            flat += 1;
        }
        let mut u = bin.to_vec();
        u.sort_unstable();
        u.dedup();
        dist.push(f64_from_usize(u.len()));
    }
    dist.sort_by(f64::total_cmp);
    // jumps between consecutive distinct print prices
    let (mut pct, mut tk): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    let tick_ok = tick_pe8.is_finite() && tick_pe8 > 0.0;
    let mut prev: Option<i64> = None;
    for &x in p {
        if let Some(q) = prev {
            if x != q {
                let d = f64_from_i64((x - q).abs());
                if q > 0 {
                    pct.push(d / f64_from_i64(q) * 100.0);
                }
                if tick_ok {
                    tk.push(d / tick_pe8);
                }
            }
        }
        prev = Some(x);
    }
    pct.sort_by(f64::total_cmp);
    tk.sort_by(f64::total_cmp);
    Rag {
        empty_1s: f64_from_i64(n_s - s_bins) / f64_from_i64(n_s),
        empty_1m: f64_from_i64(empty) / f64_from_i64(minutes),
        flat_1m: if with_prints > 0 {
            f64_from_i64(flat) / f64_from_i64(with_prints)
        } else {
            f64::NAN
        },
        jmed_pct: quantile(&pct, 0.5),
        jp90_pct: quantile(&pct, 0.9),
        jmed_tk: quantile(&tk, 0.5),
        jp90_tk: quantile(&tk, 0.9),
        dist_pm: quantile(&dist, 0.5),
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the lots

/// One lot of `fills.tsv` (the columns this pass reads).
#[derive(Clone, Debug)]
pub struct Lot {
    pub cell: String,
    pub phase: String,
    pub job: String,
    pub ep: String,
    pub coin: String,
    pub pos: String,
    pub lot: String,
    pub rung: String,
    pub how: String,
    pub t_in: i64,
    pub t_out: i64,
    pub p_in: f64,
    pub net_usd: f64,
    pub net_bps: f64,
}

pub fn read_fills(path: &Path) -> Result<Vec<Lot>> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("{}: empty", path.display()))?
        .split('\t')
        .collect();
    let col = |name: &str| -> Result<usize> {
        head.iter()
            .position(|h| *h == name)
            .ok_or_else(|| anyhow!("{}: no column `{name}`", path.display()))
    };
    let (c_cell, c_phase, c_job, c_ep, c_coin, c_pos, c_lot) = (
        col("cell")?,
        col("phase")?,
        col("job")?,
        col("ep")?,
        col("coin")?,
        col("pos")?,
        col("lot")?,
    );
    let (c_rung, c_how, c_in, c_out, c_p, c_usd, c_bps) = (
        col("rung")?,
        col("how")?,
        col("t_in_ms")?,
        col("t_out_ms")?,
        col("p_in")?,
        col("net_usd")?,
        col("net_bps")?,
    );
    let mut out = Vec::new();
    for (n, line) in lines.enumerate() {
        if line.is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let s = |c: usize| -> Result<String> {
            f.get(c)
                .map(|x| (*x).to_string())
                .ok_or_else(|| anyhow!("{}: row {} is short", path.display(), n + 2))
        };
        let num = |c: usize| -> Result<f64> {
            let x = s(c)?;
            x.parse::<f64>()
                .map_err(|e| anyhow!("{}: row {} column {c} `{x}`: {e}", path.display(), n + 2))
        };
        let int = |c: usize| -> Result<i64> {
            let x = s(c)?;
            x.parse::<i64>()
                .map_err(|e| anyhow!("{}: row {} column {c} `{x}`: {e}", path.display(), n + 2))
        };
        out.push(Lot {
            cell: s(c_cell)?,
            phase: s(c_phase)?,
            job: s(c_job)?,
            ep: s(c_ep)?,
            coin: s(c_coin)?,
            pos: s(c_pos)?,
            lot: s(c_lot)?,
            rung: s(c_rung)?,
            how: s(c_how)?,
            t_in: int(c_in)?,
            t_out: int(c_out)?,
            p_in: num(c_p)?,
            net_usd: num(c_usd)?,
            net_bps: num(c_bps)?,
        });
    }
    Ok(out)
}

/// What one lot's windows hold: the row of [`columns`] values (NaN = unread or undefined) and whether the tape of the look-back was fully read.
pub struct Measured {
    pub vals: Vec<f64>,
    pub read: bool,
}

/// The values of every window measure of the lot `(t_in, t_out)` (everything but `tick_pct`, which is the lot's own).
fn windows_of(tape: &mut CoinTape, t_in: i64, t_out: i64, tick_pe8: f64) -> Measured {
    let mut vals = vec![f64::NAN; MEAS.iter().map(|m| m.wins).sum()];
    let a15 = t_in - LOOK_MIN.iter().copied().max().unwrap_or(15) * MINUTE_MS;
    let (sl, usd) = tape.slice_usd(a15, t_in, a15);
    let read = sl.ok;
    let mut put = |m: usize, w: usize, x: f64| {
        if let Some(c) = vals.get_mut(col_index(m, w)) {
            *c = x;
        }
    };
    if read {
        for (w, &mins) in LOOK_MIN.iter().enumerate() {
            let a = t_in - mins * MINUTE_MS;
            let i = sl.t.partition_point(|&x| x < a);
            let (t, p, v) = (
                sl.t.get(i..).unwrap_or(&[]),
                sl.pe8.get(i..).unwrap_or(&[]),
                usd.get(i..).unwrap_or(&[]),
            );
            put(0, w, v.iter().sum());
            let r = ragged(t, p, a, mins, tick_pe8);
            put(1, w, r.empty_1s);
            put(2, w, r.empty_1m);
            put(3, w, r.flat_1m);
            put(4, w, r.jmed_pct);
            put(5, w, r.jp90_pct);
            put(6, w, r.jmed_tk);
            put(7, w, r.jp90_tk);
            put(8, w, r.dist_pm);
        }
    }
    let (hold, hold_ok) = tape.usd(t_in, t_out.max(t_in), t_in);
    put(0, 3, if hold_ok { hold } else { f64::NAN });
    Measured { vals, read }
}

/// Every lot's measures, one thread per coin at a time (`threads` workers), in the order of `lots`; the lots of one coin go in time order so the tape's day cache is walked forward.
pub fn measure(lots: &[Lot], root: &Path, threads: usize) -> Result<Vec<Measured>> {
    let mut by_coin: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        by_coin.entry(l.coin.as_str()).or_default().push(i);
    }
    let mut groups: Vec<(&str, Vec<usize>)> = by_coin.into_iter().collect();
    for g in &mut groups {
        g.1.sort_by_key(|&i| lots.get(i).map_or(0, |l| l.t_in));
    }
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Measured)>> = Mutex::new(Vec::new());
    let tcol = col_index(9, 0);
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let gi = next.fetch_add(1, Ordering::Relaxed);
                let Some((coin, idx)) = groups.get(gi) else {
                    break;
                };
                let mut tape = CoinTape::new(root, coin);
                let mut ticks: HashMap<i64, f64> = HashMap::new();
                let mut cache: HashMap<(i64, i64), (Vec<f64>, bool)> = HashMap::new();
                let mut part = Vec::with_capacity(idx.len());
                for &i in idx {
                    let Some(l) = lots.get(i) else { continue };
                    let day = l.t_in.div_euclid(DAY_MS);
                    let tick = *ticks
                        .entry(day)
                        .or_insert_with(|| tape.day_tick(day).unwrap_or(f64::NAN));
                    let tick_pe8 = tick * 1e8;
                    // the lots of one position share the entry and the exit second: the windows are read once
                    let key = (l.t_in, l.t_out);
                    let (mut vals, read) = match cache.get(&key) {
                        Some((v, r)) => (v.clone(), *r),
                        None => {
                            let m = windows_of(&mut tape, l.t_in, l.t_out, tick_pe8);
                            cache.insert(key, (m.vals.clone(), m.read));
                            (m.vals, m.read)
                        }
                    };
                    if let Some(c) = vals.get_mut(tcol) {
                        *c = if tick.is_finite() && l.p_in > 0.0 {
                            tick / l.p_in * 100.0
                        } else {
                            f64::NAN
                        };
                    }
                    part.push((i, Measured { vals, read }));
                }
                if let Ok(mut g) = done.lock() {
                    g.extend(part);
                }
            });
        }
    });
    let mut all = done
        .into_inner()
        .map_err(|_| anyhow!("a worker panicked"))?;
    all.sort_by_key(|x| x.0);
    if all.len() != lots.len() {
        bail!("measured {} of {} lots", all.len(), lots.len());
    }
    Ok(all.into_iter().map(|x| x.1).collect())
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the aggregates

/// One row of `curve.tsv`: the lots of a month group (`all` = the whole layer) that the bar of one column would label.
pub struct CurveRow {
    pub month: String,
    pub col: usize,
    pub bar: f64,
    pub lots: usize,
    pub undef: usize,
    pub removed: usize,
    pub coins: usize,
    pub coins_hit: usize,
    pub coins_all: usize,
    pub net: f64,
    pub net_removed: f64,
    pub focus_lots: usize,
    pub focus_removed: usize,
    pub focus_net_removed: f64,
}

/// The curve of every column at every bar (`bars[m]`) for every month of `months` and for `all`.
pub fn curve(
    lots: &[Lot],
    vals: &[Vec<f64>],
    months: &[String],
    bars: &[Vec<f64>],
    focus: &str,
) -> Vec<CurveRow> {
    let cols = columns();
    let mut groups: Vec<String> = months.to_vec();
    groups.push("all".to_string());
    let mut out = Vec::new();
    for g in &groups {
        let idx: Vec<usize> = (0..lots.len())
            .filter(|&i| g == "all" || lots.get(i).is_some_and(|l| &l.job == g))
            .collect();
        for (ci, c) in cols.iter().enumerate() {
            let Some(ms) = MEAS.get(c.m) else { continue };
            for &bar in bars.get(c.m).map_or(&[][..], |b| b.as_slice()) {
                let mut r = CurveRow {
                    month: g.clone(),
                    col: ci,
                    bar,
                    lots: idx.len(),
                    undef: 0,
                    removed: 0,
                    coins: 0,
                    coins_hit: 0,
                    coins_all: 0,
                    net: 0.0,
                    net_removed: 0.0,
                    focus_lots: 0,
                    focus_removed: 0,
                    focus_net_removed: 0.0,
                };
                let mut per_coin: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
                for &i in &idx {
                    let Some(l) = lots.get(i) else { continue };
                    let x = vals.get(i).map_or(f64::NAN, |v| at(v, ci));
                    let hit = caught(ms.dir, x, bar);
                    r.net += l.net_usd;
                    if x.is_nan() {
                        r.undef += 1;
                    }
                    let e = per_coin.entry(l.coin.as_str()).or_insert((0, 0));
                    e.0 += 1;
                    if l.coin == focus {
                        r.focus_lots += 1;
                    }
                    if hit {
                        r.removed += 1;
                        r.net_removed += l.net_usd;
                        e.1 += 1;
                        if l.coin == focus {
                            r.focus_removed += 1;
                            r.focus_net_removed += l.net_usd;
                        }
                    }
                }
                r.coins = per_coin.len();
                r.coins_hit = per_coin.values().filter(|e| e.1 > 0).count();
                r.coins_all = per_coin.values().filter(|e| e.1 == e.0).count();
                out.push(r);
            }
        }
    }
    out
}

/// One row of `coins.tsv`.
pub struct CoinRow {
    pub coin: String,
    pub lots: usize,
    pub net: f64,
    /// per column: median, p10, p90 over the coin's lots
    pub stats: Vec<[f64; 3]>,
}

pub fn coin_rows(lots: &[Lot], vals: &[Vec<f64>]) -> Vec<CoinRow> {
    let ncol = columns().len();
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        by.entry(l.coin.as_str()).or_default().push(i);
    }
    by.into_iter()
        .map(|(coin, idx)| {
            let stats = (0..ncol)
                .map(|ci| {
                    let s =
                        sorted_known(idx.iter().filter_map(|&i| vals.get(i).map(|v| at(v, ci))));
                    [quantile(&s, 0.5), quantile(&s, 0.1), quantile(&s, 0.9)]
                })
                .collect();
            CoinRow {
                coin: coin.to_string(),
                lots: idx.len(),
                net: idx
                    .iter()
                    .filter_map(|&i| lots.get(i))
                    .map(|l| l.net_usd)
                    .sum(),
                stats,
            }
        })
        .collect()
}

/// The realism of our fills: the share of our lot's notional in the window's turnover (`lot_usd / turnover`; no print at all is `inf`), per window, and for the hold also the share of the whole position's notional.
pub struct Realism {
    pub win: String,
    pub lots: usize,
    pub med: f64,
    pub p90: f64,
    pub p99: f64,
    /// lots whose share is above 1 %, 10 %, 50 %, 100 %
    pub above: [usize; 4],
}

pub fn realism(lots: &[Lot], vals: &[Vec<f64>], lot_usd: f64) -> Vec<Realism> {
    let mut pos_lots: HashMap<(&str, &str, &str), usize> = HashMap::new();
    for l in lots {
        *pos_lots
            .entry((l.job.as_str(), l.coin.as_str(), l.pos.as_str()))
            .or_insert(0) += 1;
    }
    let mut out = Vec::new();
    let mut one = |win: String, shares: Vec<f64>| {
        let s = sorted_known(shares.into_iter());
        let n = s.len();
        let cnt = |lim: f64| s.iter().filter(|&&x| x > lim).count();
        out.push(Realism {
            win,
            lots: n,
            med: quantile(&s, 0.5),
            p90: quantile(&s, 0.9),
            p99: quantile(&s, 0.99),
            above: [cnt(0.01), cnt(0.1), cnt(0.5), cnt(1.0)],
        });
    };
    for (w, name) in WIN.iter().enumerate() {
        let ci = col_index(0, w);
        let sh = (0..lots.len())
            .map(|i| lot_usd / vals.get(i).map_or(f64::NAN, |v| at(v, ci)))
            .collect();
        one(format!("{name} (our lot / turnover)"), sh);
    }
    let ci = col_index(0, 3);
    let sh = lots
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let n = pos_lots
                .get(&(l.job.as_str(), l.coin.as_str(), l.pos.as_str()))
                .copied()
                .unwrap_or(1);
            lot_usd * f64_from_usize(n) / vals.get(i).map_or(f64::NAN, |v| at(v, ci))
        })
        .collect();
    one("hold (the position's lots / turnover)".to_string(), sh);
    out
}

// ---------------------------------------------------------------------------------------------------------------------------------
// files

/// A number with `prec` significant digits: the files carry 10 (a recount differs by less than 1e-9 relative), the tables 6.
fn fnum_p(x: f64, prec: usize) -> String {
    if x.is_nan() {
        String::new()
    } else if x.is_infinite() {
        if x > 0.0 { "inf" } else { "-inf" }.to_string()
    } else {
        fmt_g(x, prec)
    }
}

fn fnum(x: f64) -> String {
    fnum_p(x, 10)
}

/// The number as the tables print it (6 significant digits).
fn fm(x: f64) -> String {
    fnum_p(x, 6)
}

fn money(x: f64) -> String {
    format!("{x:.0}")
}

fn month_label(job: &str) -> String {
    match job {
        "2026-10" => "Oct".to_string(),
        "2026-11" => "Nov".to_string(),
        "2026-12" => "Dec 1-18".to_string(),
        "all" => "all".to_string(),
        o => o.to_string(),
    }
}

/// What the run reads.
pub struct Args {
    pub fills: PathBuf,
    pub root: PathBuf,
    pub out: PathBuf,
    /// the turnover bars, $
    pub bars: Vec<f64>,
    /// our lot's notional, $
    pub lot_usd: f64,
    pub focus: String,
    /// the column the coins are ranked by (median of the coin's lots), ascending = the lowest
    pub rank_col: String,
    /// a coin enters the ranking only with this many lots (all coins stay in `coins.tsv`)
    pub min_lots: usize,
    pub threads: usize,
}

/// What the run counted.
pub struct Summary {
    pub lots: usize,
    pub coins: usize,
    pub unread: usize,
    pub notional_median: f64,
    pub focus_lots: usize,
}

pub fn run(a: &Args) -> Result<Summary> {
    let lots = read_fills(&a.fills)?;
    if lots.is_empty() {
        bail!("{}: no lots", a.fills.display());
    }
    let one: BTreeSet<(&str, &str)> = lots
        .iter()
        .map(|l| (l.cell.as_str(), l.phase.as_str()))
        .collect();
    if one.len() != 1 {
        bail!(
            "{}: {} (cell, phase) pairs, one expected",
            a.fills.display(),
            one.len()
        );
    }
    // the last day the tape may be read: the end of the last lot (a month after the stored window, as the retune driver lifts it)
    extend_last_day_to_month(lots.iter().map(|l| l.t_out).max().unwrap_or(0) + 1);
    let measured = measure(&lots, &a.root, a.threads)?;
    let unread = measured.iter().filter(|m| !m.read).count();
    let vals: Vec<Vec<f64>> = measured.into_iter().map(|m| m.vals).collect();
    let months: Vec<String> = lots
        .iter()
        .map(|l| l.job.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let bars: Vec<Vec<f64>> = MEAS
        .iter()
        .enumerate()
        .map(|(m, ms)| {
            if m == 0 {
                a.bars.clone()
            } else {
                ms.bars.to_vec()
            }
        })
        .collect();
    let cols = columns();
    let cv = curve(&lots, &vals, &months, &bars, &a.focus);
    let cr = coin_rows(&lots, &vals);
    let re = realism(&lots, &vals, a.lot_usd);
    std::fs::create_dir_all(&a.out)?;
    write_lots(&a.out, &lots, &vals, &cols)?;
    write_coins(&a.out, &cr, &cols)?;
    write_curve(&a.out, &cv, &cols)?;
    write_realism(&a.out, &re)?;
    let mut ratio: Vec<f64> = lots
        .iter()
        .filter(|l| l.net_bps.abs() >= 1.0)
        .map(|l| l.net_usd / (l.net_bps / 1e4))
        .collect();
    ratio.sort_by(f64::total_cmp);
    let notional_median = quantile(&ratio, 0.5);
    let focus_lots = lots.iter().filter(|l| l.coin == a.focus).count();
    let s = Summary {
        lots: lots.len(),
        coins: cr.len(),
        unread,
        notional_median,
        focus_lots,
    };
    let md = tables_md(a, &lots, &vals, &cr, &cv, &re, &cols, &bars, &months, &s)?;
    std::fs::write(a.out.join("tables.md"), md)?;
    std::fs::write(
        a.out.join("summary.json"),
        format!(
            "{{\"lots\":{},\"coins\":{},\"lots_with_unread_lookback\":{},\"notional_median_usd\":{},\"lot_usd_arg\":{},\"focus\":\"{}\",\"focus_lots\":{}}}\n",
            s.lots,
            s.coins,
            s.unread,
            fnum(s.notional_median),
            fnum(a.lot_usd),
            a.focus,
            s.focus_lots
        ),
    )?;
    Ok(s)
}

fn write_lots(out: &Path, lots: &[Lot], vals: &[Vec<f64>], cols: &[Col]) -> Result<()> {
    let mut pos_lots: HashMap<(&str, &str, &str), usize> = HashMap::new();
    for l in lots {
        *pos_lots
            .entry((l.job.as_str(), l.coin.as_str(), l.pos.as_str()))
            .or_insert(0) += 1;
    }
    let mut s = String::from("cell\tphase\tjob\tep\tcoin\tpos\tlot\trung\thow\tt_in_ms\tt_out_ms\tp_in\tnet_usd\tpos_lots");
    for c in cols {
        s.push('\t');
        s.push_str(&c.name);
    }
    s.push('\n');
    for (i, l) in lots.iter().enumerate() {
        let n = pos_lots
            .get(&(l.job.as_str(), l.coin.as_str(), l.pos.as_str()))
            .copied()
            .unwrap_or(0);
        write!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            l.cell,
            l.phase,
            l.job,
            l.ep,
            l.coin,
            l.pos,
            l.lot,
            l.rung,
            l.how,
            l.t_in,
            l.t_out,
            fnum(l.p_in),
            fnum(l.net_usd),
            n
        )?;
        for ci in 0..cols.len() {
            s.push('\t');
            s.push_str(&fnum(vals.get(i).map_or(f64::NAN, |v| at(v, ci))));
        }
        s.push('\n');
    }
    std::fs::write(out.join("lots-turnover.tsv"), s)?;
    Ok(())
}

fn write_coins(out: &Path, rows: &[CoinRow], cols: &[Col]) -> Result<()> {
    let mut s = String::from("coin\tlots\tnet_usd");
    for c in cols {
        write!(s, "\t{0}.med\t{0}.p10\t{0}.p90", c.name)?;
    }
    s.push('\n');
    for r in rows {
        write!(s, "{}\t{}\t{}", r.coin, r.lots, fnum(r.net))?;
        for st in &r.stats {
            write!(s, "\t{}\t{}\t{}", fnum(st[0]), fnum(st[1]), fnum(st[2]))?;
        }
        s.push('\n');
    }
    std::fs::write(out.join("coins.tsv"), s)?;
    Ok(())
}

fn write_curve(out: &Path, rows: &[CurveRow], cols: &[Col]) -> Result<()> {
    let mut s = String::from(
        "month\tcolumn\tside\tbar\tlots\tundefined\tremoved\tcoins\tcoins_hit\tcoins_all_lots\tnet_usd\tnet_usd_removed\tfocus_lots\tfocus_removed\tfocus_net_usd_removed\n",
    );
    for r in rows {
        let c = cols.get(r.col);
        let side = c
            .and_then(|c| MEAS.get(c.m))
            .map_or("?", |ms| match ms.dir {
                Dir::Below => "below",
                Dir::AtLeast => "at_least",
            });
        writeln!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.month,
            c.map_or("?", |c| c.name.as_str()),
            side,
            fnum(r.bar),
            r.lots,
            r.undef,
            r.removed,
            r.coins,
            r.coins_hit,
            r.coins_all,
            fnum(r.net),
            fnum(r.net_removed),
            r.focus_lots,
            r.focus_removed,
            fnum(r.focus_net_removed)
        )?;
    }
    std::fs::write(out.join("curve.tsv"), s)?;
    Ok(())
}

fn write_realism(out: &Path, rows: &[Realism]) -> Result<()> {
    let mut s = String::from("window\tlots\tmedian_share\tp90_share\tp99_share\tlots_above_1pct\tlots_above_10pct\tlots_above_50pct\tlots_above_100pct\n");
    for r in rows {
        writeln!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.win,
            r.lots,
            fnum(r.med),
            fnum(r.p90),
            fnum(r.p99),
            r.above[0],
            r.above[1],
            r.above[2],
            r.above[3]
        )?;
    }
    std::fs::write(out.join("realism.tsv"), s)?;
    Ok(())
}

/// The coins the tables show: the focus coin, the `n` lowest and the `n` highest by the median of the rank column (coins with at least `min_lots` lots), each once.
pub fn shown_coins(
    rows: &[CoinRow],
    rank_ci: usize,
    min_lots: usize,
    focus: &str,
    n: usize,
) -> Vec<(String, &'static str)> {
    let mut ranked: Vec<(&CoinRow, f64)> = rows
        .iter()
        .filter(|r| r.lots >= min_lots)
        .map(|r| (r, r.stats.get(rank_ci).map_or(f64::NAN, |s| s[0])))
        .filter(|x| !x.1.is_nan())
        .collect();
    ranked.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.coin.cmp(&b.0.coin)));
    let mut out: Vec<(String, &'static str)> = Vec::new();
    let mut add = |c: &str, tag: &'static str| {
        if !out.iter().any(|x| x.0 == c) {
            out.push((c.to_string(), tag));
        }
    };
    if rows.iter().any(|r| r.coin == focus) {
        add(focus, "focus");
    }
    for x in ranked.iter().take(n) {
        add(&x.0.coin, "lowest");
    }
    for x in ranked.iter().rev().take(n) {
        add(&x.0.coin, "highest");
    }
    out
}

fn cell_text(r: &CurveRow, with_focus: bool) -> String {
    let mut t = format!(
        "{}/{} lots · {}/{} coins ({} whole) · {} $",
        r.removed,
        r.lots,
        r.coins_hit,
        r.coins,
        r.coins_all,
        money(r.net_removed)
    );
    if r.undef > 0 {
        let _ = write!(t, " · undef {}", r.undef);
    }
    if with_focus {
        let _ = write!(t, " · LYN {}/{}", r.focus_removed, r.focus_lots);
    }
    t
}

fn tables_md(
    a: &Args,
    lots: &[Lot],
    vals: &[Vec<f64>],
    coins: &[CoinRow],
    cv: &[CurveRow],
    re: &[Realism],
    cols: &[Col],
    bars: &[Vec<f64>],
    months: &[String],
    s: &Summary,
) -> Result<String> {
    let rank_ci = cols
        .iter()
        .position(|c| c.name == a.rank_col)
        .ok_or_else(|| anyhow!("no column `{}` to rank by", a.rank_col))?;
    let shown = shown_coins(coins, rank_ci, a.min_lots, &a.focus, 5);
    let mut m = String::new();
    writeln!(
        m,
        "# Liquidity labels: {} lots, {} coins, {} lots with an unread look-back; our lot {} $ (median of net $ / net bps = {} $)\n",
        s.lots,
        s.coins,
        s.unread,
        fm(a.lot_usd),
        fm(s.notional_median)
    )?;
    writeln!(
        m,
        "Ranking: median of `{}` over a coin's lots, coins with at least {} lots. `focus` = {}; `lowest` / `highest` = the five lowest / highest. All coins: `coins.tsv`.\n",
        a.rank_col, a.min_lots, a.focus
    )?;
    // 1 turnover distribution
    writeln!(
        m,
        "## 1 Turnover ($ traded) around the entry: median / p10 over the coin's lots\n"
    )?;
    write!(m, "| coin | set | lots | net $ |")?;
    for w in WIN {
        write!(m, " {w} median | {w} p10 |")?;
    }
    writeln!(m)?;
    writeln!(m, "|---|---|---|---|{}", "---|".repeat(8))?;
    for (coin, tag) in &shown {
        let Some(r) = coins.iter().find(|r| &r.coin == coin) else {
            continue;
        };
        write!(
            m,
            "| {} | {} | {} | {} |",
            r.coin,
            tag,
            r.lots,
            money(r.net)
        )?;
        for w in 0..4 {
            let st = r
                .stats
                .get(col_index(0, w))
                .copied()
                .unwrap_or([f64::NAN; 3]);
            write!(m, " {} | {} |", money(st[0]), money(st[1]))?;
        }
        writeln!(m)?;
    }
    // 1b the focus coin by month, then lot by lot
    {
        let mut groups: Vec<String> = months.to_vec();
        groups.push("all".to_string());
        writeln!(m, "\n## 1b {} by month: turnover median / p10 ($) and the medians of the raggedness measures at the 5m window\n", a.focus)?;
        write!(m, "| month | lots | net $ |")?;
        for w in WIN {
            write!(m, " {w} median | {w} p10 |")?;
        }
        writeln!(
            m,
            " e1s | e1m | flat | jmed_pct | jp90_pct | jmed_tk | jp90_tk | dist | tick % |"
        )?;
        writeln!(m, "|---|---|---|{}{}", "---|".repeat(8), "---|".repeat(9))?;
        for g in &groups {
            let idx: Vec<usize> = (0..lots.len())
                .filter(|&i| {
                    lots.get(i)
                        .is_some_and(|l| l.coin == a.focus && (g == "all" || &l.job == g))
                })
                .collect();
            let st = |ci: usize, q: f64| {
                let v = sorted_known(idx.iter().filter_map(|&i| vals.get(i).map(|v| at(v, ci))));
                quantile(&v, q)
            };
            let net: f64 = idx
                .iter()
                .filter_map(|&i| lots.get(i))
                .map(|l| l.net_usd)
                .sum();
            write!(m, "| {} | {} | {} |", month_label(g), idx.len(), money(net))?;
            for w in 0..4 {
                write!(
                    m,
                    " {} | {} |",
                    money(st(col_index(0, w), 0.5)),
                    money(st(col_index(0, w), 0.1))
                )?;
            }
            for mi in 1..9 {
                write!(m, " {} |", fm(st(col_index(mi, 1), 0.5)))?;
            }
            writeln!(m, " {} |", fm(st(col_index(9, 0), 0.5)))?;
        }
        writeln!(m, "\n## 1c {} lot by lot (UTC, entry price, net $, turnover $ of the windows, raggedness at the 5m window, the tick as % of the price)\n", a.focus)?;
        writeln!(m, "| entry UTC | job | price | net $ | to 1m | to 5m | to 15m | to hold | e1s 5m | e1m 5m | dist 5m | jmed % 5m | tick % |")?;
        writeln!(m, "|---|---|---|---|---|---|---|---|---|---|---|---|---|")?;
        let mut idx: Vec<usize> = (0..lots.len())
            .filter(|&i| lots.get(i).is_some_and(|l| l.coin == a.focus))
            .collect();
        idx.sort_by_key(|&i| lots.get(i).map_or(0, |l| l.t_in));
        for i in idx {
            let (Some(l), Some(v)) = (lots.get(i), vals.get(i)) else {
                continue;
            };
            let day = l.t_in.div_euclid(DAY_MS);
            let ms = l.t_in.rem_euclid(DAY_MS);
            let g = |mi: usize, w: usize| at(v, col_index(mi, w));
            writeln!(
                m,
                "| {} {:02}:{:02} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                date_of_day(day),
                ms / 3_600_000,
                (ms % 3_600_000) / MINUTE_MS,
                month_label(&l.job),
                fm(l.p_in),
                money(l.net_usd),
                money(g(0, 0)),
                money(g(0, 1)),
                money(g(0, 2)),
                money(g(0, 3)),
                fm(g(1, 1)),
                fm(g(2, 1)),
                fm(g(8, 1)),
                fm(g(4, 1)),
                fm(g(9, 0))
            )?;
        }
    }
    // 2 raggedness beside it, per window
    for (w, name) in WIN.iter().take(3).enumerate() {
        writeln!(m, "\n## 2.{} Raggedness over the {name} before the entry: median over the coin's lots (turnover beside it)\n", w + 1)?;
        write!(m, "| coin | set | turnover $ |")?;
        for ms in MEAS.iter().skip(1).take(8) {
            write!(m, " {} |", ms.key)?;
        }
        writeln!(m, " tick % |")?;
        writeln!(m, "|---|---|---|{}", "---|".repeat(9))?;
        for (coin, tag) in &shown {
            let Some(r) = coins.iter().find(|r| &r.coin == coin) else {
                continue;
            };
            let med =
                |mi: usize, wi: usize| r.stats.get(col_index(mi, wi)).map_or(f64::NAN, |s| s[0]);
            write!(m, "| {coin} | {tag} | {} |", money(med(0, w)))?;
            for mi in 1..9 {
                write!(m, " {} |", fm(med(mi, w)))?;
            }
            writeln!(m, " {} |", fm(med(9, 0)))?;
        }
    }
    // 3 the detector curve per measure
    writeln!(
        m,
        "\n## 3 Detector curve per measure and bar (a LABEL, nothing removed): lots labelled / lots · coins with at least one labelled lot / coins (coins whose every lot is labelled) · net $ of the labelled lots · {} labelled / its lots\n",
        a.focus
    )?;
    let mut groups: Vec<String> = months.to_vec();
    groups.push("all".to_string());
    for (mi, ms) in MEAS.iter().enumerate() {
        let side = match ms.dir {
            Dir::Below => "below",
            Dir::AtLeast => "at least",
        };
        writeln!(
            m,
            "\n### {} (`{}`): labelled when the value is {side} the bar\n",
            ms.text, ms.key
        )?;
        write!(m, "| window | bar |")?;
        for g in &groups {
            write!(m, " {} |", month_label(g))?;
        }
        writeln!(m)?;
        writeln!(m, "|---|---|{}", "---|".repeat(groups.len()))?;
        for w in 0..ms.wins {
            let ci = col_index(mi, w);
            for &bar in bars.get(mi).map_or(&[][..], |b| b.as_slice()) {
                let win = if ms.wins == 1 {
                    "entry"
                } else {
                    WIN.get(w).copied().unwrap_or("?")
                };
                write!(m, "| {win} | {} |", fm(bar))?;
                for g in &groups {
                    let r = cv
                        .iter()
                        .find(|r| &r.month == g && r.col == ci && r.bar.to_bits() == bar.to_bits());
                    match r {
                        Some(r) => write!(m, " {} |", cell_text(r, true))?,
                        None => write!(m, " |")?,
                    }
                }
                writeln!(m)?;
            }
        }
    }
    // 4 realism
    writeln!(m, "\n## 4 Fill realism: our {} $ lot against the window's turnover (share = lot / turnover; no print in the window = inf)\n", fm(a.lot_usd))?;
    writeln!(
        m,
        "| window | lots | median | p90 | p99 | > 1 % | > 10 % | > 50 % | > 100 % |"
    )?;
    writeln!(m, "|---|---|---|---|---|---|---|---|---|")?;
    for r in re {
        writeln!(
            m,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            r.win,
            r.lots,
            fm(r.med),
            fm(r.p90),
            fm(r.p99),
            r.above[0],
            r.above[1],
            r.above[2],
            r.above[3]
        )?;
    }
    Ok(m)
}
