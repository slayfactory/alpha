//! TK-1125 gaps 5-6 follow-up (В-339): the MTM selection null of a ladder-off cell, in the walker.
//!
//! Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости».
//! Critic record `docs/research/reviews/tk1125-critic-2026-12-18-g56-stops.md` § 6: the realised-dd nulls of the stop cells cannot see the MTM cut (the stop acts on the OPEN excursion), so the headline
//! («the ladder-off cut the largest MTM dd 20.1 → 14.8 %») had no null. The test: the test cell (`-offw`) removes `n` fills of the base cell (the re-buys after a rung stop). Refuse `n` RANDOM fills of the base
//! cell instead, re-walk the coin (a refused fill never happens: the stop of the other fills, the marks and the series all follow from the walker, nothing is subtracted afterwards), take the same statistic.
//! If the removed fills are only a random part of the fills, the test cell's dd lies inside the null; below its p5 = the removed fills are not a random part.
//!
//! One resident pass per base-phase: the cached windows are prepared once; the base and the test cell are walked once (the same `walk_coin` as `alpha-wick walk`, so the observed dd is the walker's own);
//! then `seeds` draws; only the coins that lose a fill in a draw are walked again (the others keep the base cell's dd), the unit of work is (draw, coin) on a flat queue, and the result is a function of
//! (draw, coin) alone, so it does not depend on the thread count. The draws come from `Pcg64` seeded `seed0 + draw` (the refused set is drawn before any thread starts).
//!
//! Statistics (per draw and for the two observed cells; every coin's dd is % of that coin's ONE capital, coins without a capital are left out, as in `tables`):
//! * `all` — the largest MTM dd over all coins (the measure of the claim in the G56 README);
//! * `ex` — the same without UAIUSDT (the critic: «UAI out of both money and dd»);
//! * `w5` — the sum of the five largest coin dd ex-UAI (the tail, not one coin).

use super::cache::{self, WinCache};
use super::io::{read_cells, read_fills, Cell, FillRow, FillsFile};
use super::kernel::{POS, P_OFFD};
use super::num::{i64_from_f64, usize_from_f64};
use super::run::{group, natr_k, prepare, threads_of, walk_coin, Prep, WalkOut};
use super::tables::UAI;
use crate::wicknull::rng::Pcg64;
use crate::wicknull::stats::percentile;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// What to run.
#[derive(Clone, Debug)]
pub struct Params {
    /// the cell whose fills are thinned (no ladder-off of its own)
    pub base: String,
    /// the cell that removes fills (the ladder-off): the observed one
    pub test: String,
    pub seeds: usize,
    pub seed0: u32,
    pub threads: usize,
}

/// The three statistics, in % of a coin's capital.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stat {
    pub all: f64,
    pub ex: f64,
    pub w5: f64,
}

/// One null draw.
#[derive(Clone, Debug)]
pub struct Draw {
    pub seed: u32,
    pub stat: Stat,
    /// money in $ of the thinned cell: ex-UAI, all coins
    pub money_ex: f64,
    pub money_all: f64,
    /// coins that lost a fill in this draw
    pub coins_hit: usize,
}

/// The result of one base-phase.
#[derive(Clone, Debug)]
pub struct SelNull {
    pub label: String,
    pub fills_base: usize,
    pub fills_test: usize,
    /// `n`: the fills the test cell removes
    pub removed: usize,
    pub base: Stat,
    pub test: Stat,
    /// money in $ ex-UAI, all coins
    pub money_base: [f64; 2],
    pub money_test: [f64; 2],
    pub draws: Vec<Draw>,
    pub walk_s: f64,
    pub null_s: f64,
    /// (draw, coin) walks done
    pub rewalks: usize,
}

pub(super) struct CoinWork<'a> {
    pub(super) uai: bool,
    /// the capital of the dd % (the first fills row of the coin in file order, as `tables`)
    pub(super) cap_pct: f64,
    pub(super) preps: Vec<Prep<'a>>,
}

#[derive(Clone, Copy, Debug)]
struct CoinBase {
    dd: [f64; 2],
    n: [usize; 2],
    money: [f64; 2],
}

struct Task {
    draw: usize,
    coin: usize,
    refused: Vec<(usize, usize)>,
}

struct TaskOut {
    dd: f64,
    money: f64,
}

/// An exact `f64` of a count (the counts here are far below 2^32).
pub(super) fn cnt(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The series dimensions of a fills file, as in `walk`: (`ms0`, `off`, seconds in a series).
pub(super) fn dims(ff: &FillsFile) -> Result<(f64, i64, usize)> {
    let ms0 = ff.meta_f64("ms0")?;
    let ms1 = ff.meta_f64("ms1")?;
    let off = i64_from_f64(ff.meta_f64("off")?);
    let ns = usize_from_f64(((ms1 - ms0) / 1000.0).floor()) + 2 * usize::try_from(off).unwrap_or(0);
    Ok((ms0, off, ns))
}

/// Map `0..n` over `threads` OS threads (each with its own 1-s series buffers); the results come back in the order of the index, whatever the schedule.
pub(super) fn par_map<T, F>(n: usize, threads: usize, ns_series: usize, f: F) -> Vec<T>
where
    T: Send,
    F: Fn(usize, &mut [f64], &mut [f64]) -> T + Sync,
{
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<(usize, T)>> = Mutex::new(Vec::with_capacity(n));
    std::thread::scope(|sc| {
        for _ in 0..threads_of(threads, n) {
            sc.spawn(|| {
                let mut su = vec![0.0f64; ns_series];
                let mut ss = vec![0.0f64; ns_series];
                let mut local: Vec<(usize, T)> = Vec::new();
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    local.push((i, f(i, &mut su, &mut ss)));
                }
                out.lock().unwrap_or_else(|p| p.into_inner()).extend(local);
            });
        }
    });
    let mut v = out.into_inner().unwrap_or_else(|p| p.into_inner());
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

/// Take the base and the test cell out of the cells file, base first.
fn pick_cells(cells: Vec<Cell>, base: &str, test: &str) -> Result<Vec<Cell>> {
    if base == test {
        bail!("the base and the test cell are the same cell {base}");
    }
    let mut b = None;
    let mut t = None;
    for c in cells {
        if c.name == base {
            b = Some(c);
        } else if c.name == test {
            t = Some(c);
        }
    }
    match (b, t) {
        (Some(b), Some(t)) => Ok(vec![b, t]),
        (None, _) => bail!("cell {base} is not in the cells file"),
        (_, None) => bail!("cell {test} is not in the cells file"),
    }
}

/// `walk_coin` rows and m of the cell number `ci` of a `WalkOut`: (dd mtm $, fills, money $).
pub(super) fn cell_of(out: &WalkOut, ci: usize) -> (f64, usize, f64) {
    let (mut dd, mut nf) = (0.0, 0usize);
    for m in &out.m {
        if let [c, _, d, _, _, _, n, ..] = m.as_slice() {
            if usize_from_f64(*c) == ci {
                dd = *d;
                nf = usize_from_f64(*n);
            }
        }
    }
    let mut money = 0.0;
    for r in &out.rows {
        if r.first().is_some_and(|c| usize_from_f64(*c) == ci) {
            money += POS * r.get(9).copied().unwrap_or(0.0) / 1e4;
        }
    }
    (dd, nf, money)
}

/// The statistics of one set of coin dd (`uai`, dd in %).
pub(super) fn stat_of(dd: &[(bool, f64)]) -> Stat {
    let (mut all, mut ex) = (0.0f64, 0.0f64);
    let mut exv: Vec<f64> = Vec::new();
    for &(uai, d) in dd {
        all = all.max(d);
        if !uai {
            ex = ex.max(d);
            exv.push(d);
        }
    }
    exv.sort_by(|a, b| b.total_cmp(a));
    Stat {
        all,
        ex,
        w5: exv.iter().take(5).sum(),
    }
}

/// The window copies of a coin without the refused fills `(window, fill)`; a window left with no fill is dropped (it never walks).
pub(super) fn thinned<'a>(work: &CoinWork<'a>, refused: &[(usize, usize)]) -> Vec<Prep<'a>> {
    let mut out = Vec::with_capacity(work.preps.len());
    for (wi, pr) in work.preps.iter().enumerate() {
        if !refused.iter().any(|r| r.0 == wi) {
            out.push(pr.clone());
            continue;
        }
        let keep: Vec<usize> = (0..pr.fills.len())
            .filter(|fi| !refused.contains(&(wi, *fi)))
            .collect();
        if keep.is_empty() {
            continue;
        }
        out.push(Prep {
            w: pr.w,
            fills: keep
                .iter()
                .filter_map(|&i| pr.fills.get(i).copied())
                .collect(),
            natf: keep
                .iter()
                .filter_map(|&i| pr.natf.get(i).copied())
                .collect(),
            rg: keep.iter().filter_map(|&i| pr.rg.get(i).copied()).collect(),
            ie_abs: keep
                .iter()
                .filter_map(|&i| pr.ie_abs.get(i).copied())
                .collect(),
            src: pr.src,
            rung: keep
                .iter()
                .filter_map(|&i| pr.rung.get(i).copied())
                .collect(),
            nrung: pr.nrung,
            knat: pr.knat,
            lat: pr.lat,
        });
    }
    out
}

/// The refused sets of every draw: `k` distinct fills of the pool (a partial Fisher-Yates), per draw its own `Pcg64(seed0 + draw)`.
/// Result per draw: the refused pool indices, in the order drawn.
pub fn draw_sets(pool: usize, k: usize, seeds: usize, seed0: u32) -> Result<Vec<Vec<usize>>> {
    if k > pool {
        bail!("cannot refuse {k} fills of a pool of {pool}");
    }
    let mut sets = Vec::with_capacity(seeds);
    for s in 0..seeds {
        let mut rng = Pcg64::new(seed0.wrapping_add(u32::try_from(s).context("draw number")?));
        let mut idx: Vec<usize> = (0..pool).collect();
        for i in 0..k {
            let span = u64::try_from(pool - i).context("pool")?;
            let j = i + usize::try_from(rng.next_u64() % span).context("draw")?;
            idx.swap(i, j);
        }
        sets.push(idx.into_iter().take(k).collect());
    }
    Ok(sets)
}

/// The resident state of one base-phase: every coin's windows prepared once (the preps stay in memory for the whole null).
pub(super) struct Resident<'a> {
    pub(super) works: Vec<CoinWork<'a>>,
    /// the capital `walk` hands to the walker, per coin
    pub(super) caps: Vec<f64>,
    /// the coin ids, in the order of `works`
    pub(super) coins: Vec<u32>,
    pub(super) ms0: f64,
    pub(super) off: i64,
    pub(super) ns_series: usize,
}

/// Prepare every coin of the fills file over the cached windows; `knat` overrides the NATR size constant of the file (`natr_k`).
pub(super) fn resident<'a>(
    ff: &FillsFile,
    cw: &'a [WinCache],
    knat: Option<f64>,
) -> Result<Resident<'a>> {
    let lad = ff.lad()?;
    let maxm = lad.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let (ms0, off, ns_series) = dims(ff)?;
    let mut by_key: HashMap<(u32, i64, i64), &WinCache> = HashMap::with_capacity(cw.len());
    for w in cw {
        by_key.insert((w.coin, i64_from_f64(w.d), i64_from_f64(w.src)), w);
    }
    let mut cap_first: HashMap<u32, f64> = HashMap::new();
    for r in &ff.rows {
        cap_first.entry(r.coin).or_insert(r.cap);
    }
    // every coin of the fills file, in coin id order: the preps are built once and stay resident
    let g = group(ff);
    let knat = knat.unwrap_or_else(|| natr_k(ff));
    let mut works: Vec<CoinWork> = Vec::with_capacity(g.len());
    let mut caps: Vec<f64> = Vec::with_capacity(g.len());
    let mut coins: Vec<u32> = Vec::with_capacity(g.len());
    for (&coin, wins) in &g {
        let mut preps = Vec::with_capacity(wins.len());
        for (&(d, src), rows) in wins {
            let w = by_key.get(&(coin, d, src)).ok_or_else(|| {
                anyhow!("coin {coin}: window D {d} src {src} is not in the cache")
            })?;
            let rr: Vec<&FillRow> = rows.iter().filter_map(|&i| ff.rows.get(i)).collect();
            preps.push(prepare(w, &rr, &lad, maxm, knat)?);
        }
        let cap = wins
            .values()
            .next()
            .and_then(|v| v.first())
            .and_then(|&i| ff.rows.get(i))
            .map_or(0.0, |r| r.cap);
        caps.push(cap);
        coins.push(coin);
        works.push(CoinWork {
            uai: ff.syms.get(&coin).is_some_and(|s| s == UAI),
            cap_pct: cap_first.get(&coin).copied().unwrap_or(0.0),
            preps,
        });
    }
    Ok(Resident {
        works,
        caps,
        coins,
        ms0,
        off,
        ns_series,
    })
}

/// The selection null of one base-phase.
pub fn selection_null(
    label: &str,
    ff: &FillsFile,
    cw: &[WinCache],
    cells: Vec<Cell>,
    p: &Params,
) -> Result<SelNull> {
    let t0 = Instant::now();
    let cells = pick_cells(cells, &p.base, &p.test)?;
    let base_off = cells
        .first()
        .map_or(0.0, |c| c.par.get(P_OFFD).copied().unwrap_or(0.0));
    if base_off.abs() > 0.0 {
        bail!(
            "the base cell {} has a ladder-off time: its fills are not the whole pool",
            p.base
        );
    }
    let Resident {
        works,
        caps,
        ms0,
        off,
        ns_series,
        ..
    } = resident(ff, cw, None)?;
    // the observed cells: both walked together over the resident windows, as `alpha-wick walk` does
    let base_one = cells.get(..1).unwrap_or(&[]);
    let obs: Vec<CoinBase> = par_map(works.len(), p.threads, ns_series, |i, su, ss| {
        let (Some(wk), Some(&cap)) = (works.get(i), caps.get(i)) else {
            return CoinBase {
                dd: [0.0; 2],
                n: [0; 2],
                money: [0.0; 2],
            };
        };
        let o = walk_coin(0, &wk.preps, &cells, cap, ms0, off, ns_series, su, ss);
        let (d0, n0, m0) = cell_of(&o, 0);
        let (d1, n1, m1) = cell_of(&o, 1);
        CoinBase {
            dd: [d0, d1],
            n: [n0, n1],
            money: [m0, m1],
        }
    });
    let pct = |wk: &CoinWork, dd_usd: f64| -> Option<(bool, f64)> {
        (wk.cap_pct > 0.0).then(|| (wk.uai, dd_usd / wk.cap_pct * 100.0))
    };
    let observed = |which: usize| -> Stat {
        let v: Vec<(bool, f64)> = works
            .iter()
            .zip(&obs)
            .filter_map(|(wk, o)| pct(wk, o.dd.get(which).copied().unwrap_or(0.0)))
            .collect();
        stat_of(&v)
    };
    let money_sum = |which: usize| -> [f64; 2] {
        let (mut ex, mut all) = (0.0, 0.0);
        for (wk, o) in works.iter().zip(&obs) {
            let m = o.money.get(which).copied().unwrap_or(0.0);
            all += m;
            if !wk.uai {
                ex += m;
            }
        }
        [ex, all]
    };
    let fills_base: usize = obs.iter().map(|o| o.n[0]).sum();
    let fills_test: usize = obs.iter().map(|o| o.n[1]).sum();
    let mut pool: Vec<(usize, usize, usize)> = Vec::new(); // (coin, window, fill)
    for (ci, wk) in works.iter().enumerate() {
        for (wi, pr) in wk.preps.iter().enumerate() {
            for fi in 0..pr.fills.len() {
                pool.push((ci, wi, fi));
            }
        }
    }
    if pool.len() != fills_base {
        bail!(
            "the base cell {} keeps {} of {} fills: the pool of refusals is not its fills",
            p.base,
            fills_base,
            pool.len()
        );
    }
    let removed = fills_base
        .checked_sub(fills_test)
        .ok_or_else(|| anyhow!("the test cell {} has more fills than the base", p.test))?;
    let walk_s = t0.elapsed().as_secs_f64();
    // the draws: refused sets first (one thread, seeded), then (draw, coin) tasks
    let sets = draw_sets(pool.len(), removed, p.seeds, p.seed0)?;
    let mut tasks: Vec<Task> = Vec::new();
    for (draw, set) in sets.iter().enumerate() {
        let mut by_coin: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
        for &pi in set {
            if let Some(&(ci, wi, fi)) = pool.get(pi) {
                by_coin.entry(ci).or_default().push((wi, fi));
            }
        }
        for (coin, mut refused) in by_coin {
            refused.sort_unstable();
            tasks.push(Task {
                draw,
                coin,
                refused,
            });
        }
    }
    let t1 = Instant::now();
    let outs: Vec<TaskOut> = par_map(tasks.len(), p.threads, ns_series, |i, su, ss| {
        let Some(t) = tasks.get(i) else {
            return TaskOut {
                dd: 0.0,
                money: 0.0,
            };
        };
        let (Some(wk), Some(&cap)) = (works.get(t.coin), caps.get(t.coin)) else {
            return TaskOut {
                dd: 0.0,
                money: 0.0,
            };
        };
        let preps = thinned(wk, &t.refused);
        let o = walk_coin(0, &preps, base_one, cap, ms0, off, ns_series, su, ss);
        let (dd, _, money) = cell_of(&o, 0);
        TaskOut { dd, money }
    });
    let mut draws = Vec::with_capacity(p.seeds);
    for draw in 0..p.seeds {
        let mut dd: Vec<f64> = obs.iter().map(|o| o.dd[0]).collect();
        let mut money: Vec<f64> = obs.iter().map(|o| o.money[0]).collect();
        let mut hit = 0usize;
        for (t, o) in tasks.iter().zip(&outs).filter(|(t, _)| t.draw == draw) {
            if let (Some(d), Some(m)) = (dd.get_mut(t.coin), money.get_mut(t.coin)) {
                *d = o.dd;
                *m = o.money;
                hit += 1;
            }
        }
        let v: Vec<(bool, f64)> = works
            .iter()
            .zip(&dd)
            .filter_map(|(wk, &d)| pct(wk, d))
            .collect();
        let (mut ex, mut all) = (0.0, 0.0);
        for (wk, &m) in works.iter().zip(&money) {
            all += m;
            if !wk.uai {
                ex += m;
            }
        }
        draws.push(Draw {
            seed: p
                .seed0
                .wrapping_add(u32::try_from(draw).context("draw number")?),
            stat: stat_of(&v),
            money_ex: ex,
            money_all: all,
            coins_hit: hit,
        });
    }
    Ok(SelNull {
        label: label.to_string(),
        fills_base,
        fills_test,
        removed,
        base: observed(0),
        test: observed(1),
        money_base: money_sum(0),
        money_test: money_sum(1),
        draws,
        walk_s,
        null_s: t1.elapsed().as_secs_f64(),
        rewalks: tasks.len(),
    })
}

fn col(r: &SelNull, f: impl Fn(&Draw) -> f64) -> Vec<f64> {
    r.draws.iter().map(f).collect()
}

/// `n` draws strictly below `x` (how many random thinnings did better than the cell).
fn below(v: &[f64], x: f64) -> usize {
    v.iter().filter(|&&y| y < x).count()
}

/// The summary line of one base-phase: the observed, the null p5 / p50 / p95, the flags. `test < p5` is strict.
pub fn summary_row(r: &SelNull) -> String {
    let mut s = format!(
        "{},{},{},{},{}",
        r.label,
        r.fills_base,
        r.fills_test,
        r.removed,
        r.draws.len()
    );
    let stats: [(fn(&Stat) -> f64, fn(&Draw) -> f64); 3] = [
        (|s| s.all, |d| d.stat.all),
        (|s| s.ex, |d| d.stat.ex),
        (|s| s.w5, |d| d.stat.w5),
    ];
    for (pick, dpick) in stats {
        let v = col(r, dpick);
        let (p5, p50, p95) = (
            percentile(&v, 5.0),
            percentile(&v, 50.0),
            percentile(&v, 95.0),
        );
        let x = pick(&r.test);
        let xb = pick(&r.base);
        s.push_str(&format!(
            ",{xb:.4},{x:.4},{p5:.4},{p50:.4},{p95:.4},{},{}",
            u8::from(x < p5),
            below(&v, x)
        ));
    }
    let mv = col(r, |d| d.money_ex);
    let mp50 = percentile(&mv, 50.0);
    let mp5 = percentile(&mv, 5.0);
    let mp95 = percentile(&mv, 95.0);
    let hits = col(r, |d| cnt(d.coins_hit));
    s.push_str(&format!(
        ",{:.2},{:.2},{mp5:.2},{mp50:.2},{mp95:.2},{},{:.1}",
        r.money_base[0],
        r.money_test[0],
        u8::from(r.money_test[0] >= mp50),
        percentile(&hits, 50.0)
    ));
    s
}

pub const SUMMARY_HEADER: &str = "label,fills_base,fills_test,removed,seeds,\
dd_all_base,dd_all_test,null_all_p5,null_all_p50,null_all_p95,test_below_p5_all,null_draws_below_test_all,\
dd_ex_base,dd_ex_test,null_ex_p5,null_ex_p50,null_ex_p95,test_below_p5_ex,null_draws_below_test_ex,\
w5_base,w5_test,null_w5_p5,null_w5_p50,null_w5_p95,test_below_p5_w5,null_draws_below_test_w5,\
money_ex_base_usd,money_ex_test_usd,null_money_ex_p5,null_money_ex_p50,null_money_ex_p95,test_money_ge_null_p50,null_coins_hit_p50";

/// Run a list of base-phases (`label <TAB> fills file <TAB> cache file` per line) and write `mtm-null.csv` and `mtm-null-draws.csv` to `out`.
pub fn run(runs: &Path, cells_path: &Path, out: &Path, p: &Params) -> Result<()> {
    let text = fs::read_to_string(runs).with_context(|| format!("read {}", runs.display()))?;
    fs::create_dir_all(out)?;
    let mut summary = String::from(SUMMARY_HEADER);
    summary.push('\n');
    let mut draws_csv =
        String::from("label,draw,seed,dd_all,dd_ex,w5_ex,money_ex_usd,money_all_usd,coins_hit\n");
    let t0 = Instant::now();
    let mut total_draws = 0usize;
    for ln in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let f: Vec<&str> = ln.split('\t').collect();
        let [label, fills, cache_path] = f.as_slice() else {
            bail!("runs line {ln:?}: expected label, fills, cache (tab separated)");
        };
        let ff = read_fills(Path::new(fills))?;
        let cells = read_cells(cells_path)?;
        let cw = cache::read_all(
            &mut fs::File::open(cache_path).with_context(|| format!("open {cache_path}"))?,
        )?;
        let r = selection_null(label, &ff, &cw, cells, p)?;
        total_draws += r.draws.len();
        summary.push_str(&summary_row(&r));
        summary.push('\n');
        for (i, d) in r.draws.iter().enumerate() {
            draws_csv.push_str(&format!(
                "{},{},{},{:.6},{:.6},{:.6},{:.2},{:.2},{}\n",
                r.label,
                i,
                d.seed,
                d.stat.all,
                d.stat.ex,
                d.stat.w5,
                d.money_ex,
                d.money_all,
                d.coins_hit
            ));
        }
        println!(
            "{{\"stage\":\"selnull\",\"label\":\"{}\",\"fills_base\":{},\"fills_test\":{},\"removed\":{},\"draws\":{},\"rewalks\":{},\"threads\":{},\"walk_s\":{:.2},\"null_s\":{:.2}}}",
            r.label,
            r.fills_base,
            r.fills_test,
            r.removed,
            r.draws.len(),
            r.rewalks,
            p.threads,
            r.walk_s,
            r.null_s
        );
    }
    fs::write(out.join("mtm-null.csv"), summary)?;
    fs::write(out.join("mtm-null-draws.csv"), draws_csv)?;
    println!(
        "{{\"stage\":\"selnull-total\",\"draws\":{},\"threads\":{},\"wall_s\":{:.2}}}",
        total_draws,
        p.threads,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}
