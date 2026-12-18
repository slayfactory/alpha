//! TK-1125 size levers (В-339): the two nulls of a size-lever cell, in the walker (critic S1, `docs/research/reviews/tk1125-critic-2026-12-18-size-levers.md`).
//!
//! Owner: «ты тестил стоп торговлю, шортлист, стоп лист, снижение объёма, смена весов в сетках трейлов, зависимость объёма от натра, цель по достижению прибыли рискревард» · «всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости».
//! The refusal null (`selnull`) removes fills: it is the wrong vessel for a size lever (it changes WHICH fills trade, and it is undefined when the lever adds money). A size lever keeps every stored fill and changes only how much of it is held, so:
//! * a re-weighting cell (`P_NATRSZ`, `P_RWT`): the cell's own multipliers are PERMUTED among the host's kept fills that have one (the same multiset, so the sum, the smallest and the largest multiplier are matched exactly; only the assignment of size to fills is random), pooled over the part;
//! * a size-cut cell (`P_SCUTR`): a RANDOM cut at the same count per coin: per coin, as many of the host's stacks as the cell cut, chosen at random among the stacks that lived long enough for the order to arrive, at a random print of the stack's life, with the cell's fraction and the same taker exit.
//!
//! One draw covers ALL the runs (the 8 parts are 2 bases x 4 grid phases of the same fills, so a null drawn per part would break the correlation the cell itself has and make `q_c` far too small). The random object of a draw is a function of
//! the draw's salt (`Pcg64` seeded `seed0 + draw`, as `selnull`) and of the IDENTITY of the fill or stack (coin, window, entry print), not of the position in a part's list: the same fill or stack gets the same key in every part that holds it.
//! A permutation is the keys' order (the fill of key rank `r` gets the `r`-th smallest multiplier), a cut is the `n` smallest keys of the coin's stacks and a key-derived print inside the stack's life.
//! Per draw and part the statistics of the thesis count are taken (`all`, `ex`, `w5` in % of the coin's one capital, money ex-UAI, how many of the host's five largest coins fell); the part COUNTS under the frozen rule (`counts`), the draw's `k` is the number of parts that count,
//! and `q_c` of the cell is the share of draws with `k` at or above the cell's own. The resident windows are prepared once per run; only the coins the draw changes are walked again (a flat queue of (draw, coin), the result is a function of (draw, coin) alone, so it does not depend on the thread count).

use super::cache;
use super::io::{read_cells, read_fills, Cell};
use super::kernel::{P_NATRSZ, P_RWT, P_SCUTF, P_SCUTR};
use super::num::{f64_from_usize, i64_from_f64, usize_from_f64};
use super::run::{size_mults, walk_coin_ext, Causal, WalkExt, LAT};
use super::selnull::{cell_of, cnt, par_map, resident, stat_of, CoinWork, Resident, Stat};
use crate::wicknull::rng::Pcg64;
use anyhow::{anyhow, bail, Context, Result};
use std::fs;
use std::path::Path;
use std::time::Instant;

/// The money share of the host a part must keep to count.
const MONEY_KEEP: f64 = 0.90;
/// The margin of the material count (percentage points of the coin's capital).
const MARGIN_PP: f64 = 1.0;
/// Coins of the host's five largest drawdowns that must fall for a part to count.
const CARRIERS: usize = 3;
/// Draws walked together (bounds the memory of the permuted multipliers).
const CHUNK: usize = 32;

/// What to run.
pub struct SizeParams {
    pub host: String,
    pub cell: String,
    pub draws: usize,
    pub seed0: u32,
    pub threads: usize,
    /// the constant K and the cut capital the cell was walked with
    pub causal: Causal,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Kind {
    Perm,
    Cut,
}

/// The statistics of one variant (the lever cell or one draw) in one part.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct PartStat {
    pub(super) stat: Stat,
    pub(super) money_ex: f64,
    /// of the host's five largest-drawdown coins (ex-UAI), how many have a lower drawdown here / lower by at least `MARGIN_PP`
    pub(super) low: usize,
    pub(super) low_mat: usize,
}

/// The host of a part: its statistics and its five largest-drawdown coins.
pub(super) struct HostRef {
    pub(super) stat: Stat,
    pub(super) money_ex: f64,
    /// indices into the part's coins
    pub(super) top: Vec<usize>,
}

/// One stack of the host a random cut may hit.
pub(super) struct StackInfo {
    pub(super) window: usize,
    pub(super) side: usize,
    /// first print at which a leg's order has arrived, and the last print a cut order sent there can still be sent from (it must arrive before the stack closes)
    pub(super) k_lo: usize,
    pub(super) k_hi: usize,
    pub(super) ident: u64,
}

/// Everything one part gives back.
pub(super) struct PartResult {
    pub(super) label: String,
    pub(super) host: HostRef,
    pub(super) observed: PartStat,
    pub(super) draws: Vec<PartStat>,
    /// the stacks the cell cut / the stacks the random cuts realised in each draw (cut kind)
    pub(super) cut_target: usize,
    pub(super) cut_realised: Vec<usize>,
    pub(super) walk_s: f64,
    pub(super) null_s: f64,
    pub(super) rewalks: usize,
}

fn kind_of(c: &Cell) -> Result<Kind> {
    let cut = c.par[P_SCUTR] > 0.0;
    let perm = c.par[P_NATRSZ] > 0.0 || c.par[P_RWT] != 0.0;
    match (cut, perm) {
        (true, false) => Ok(Kind::Cut),
        (false, true) => Ok(Kind::Perm),
        (true, true) => bail!(
            "cell {}: one lever per cell (a cut and a re-weighting)",
            c.name
        ),
        (false, false) => bail!("cell {} has no size lever", c.name),
    }
}

/// splitmix64: the key of an identity under a draw's salt.
pub(super) fn mix(z: u64) -> u64 {
    let z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The identity of a fill or a stack: the coin, the window start and the entry print (absolute), the side for a stack.
pub(super) fn ident(coin: u32, d: f64, k: f64, side: usize) -> u64 {
    let d = u64::try_from(i64_from_f64(d)).unwrap_or(0);
    let k = u64::try_from(i64_from_f64(k)).unwrap_or(0);
    let side = u64::try_from(side).unwrap_or(0);
    mix(mix(mix(u64::from(coin)) ^ d) ^ k) ^ side
}

/// A uniform number in [0, 1) from a key.
fn unit(h: u64) -> f64 {
    let top = u32::try_from(h >> 32).unwrap_or(0);
    f64::from(top) / 4_294_967_296.0
}

/// The salt of a draw: the first word of `Pcg64(seed0 + draw)` (the same in every part).
fn salt_of(seed0: u32, draw: usize) -> Result<u64> {
    let s = seed0.wrapping_add(u32::try_from(draw).context("draw number")?);
    Ok(Pcg64::new(s).next_u64())
}

fn pct_of(wk: &CoinWork, dd_usd: f64) -> Option<f64> {
    (wk.cap_pct > 0.0).then(|| dd_usd / wk.cap_pct * 100.0)
}

fn stat_of_coins(works: &[CoinWork], dd_usd: &[f64]) -> Stat {
    let v: Vec<(bool, f64)> = works
        .iter()
        .zip(dd_usd)
        .filter_map(|(wk, &d)| pct_of(wk, d).map(|p| (wk.uai, p)))
        .collect();
    stat_of(&v)
}

fn money_ex_of(works: &[CoinWork], money: &[f64]) -> f64 {
    works
        .iter()
        .zip(money)
        .filter(|(wk, _)| !wk.uai)
        .map(|(_, &m)| m)
        .sum()
}

fn host_ref(works: &[CoinWork], dd: &[f64], money: &[f64]) -> HostRef {
    let mut ranked: Vec<(usize, f64)> = works
        .iter()
        .zip(dd)
        .enumerate()
        .filter(|(_, (wk, _))| !wk.uai)
        .filter_map(|(i, (wk, &d))| pct_of(wk, d).map(|p| (i, p)))
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    HostRef {
        stat: stat_of_coins(works, dd),
        money_ex: money_ex_of(works, money),
        top: ranked.iter().take(5).map(|r| r.0).collect(),
    }
}

/// The statistics of a variant (per-coin drawdown in $ and money in $) against its host.
fn part_stat(works: &[CoinWork], h: &HostRef, hdd: &[f64], dd: &[f64], money: &[f64]) -> PartStat {
    let (mut low, mut low_mat) = (0usize, 0usize);
    for &ci in &h.top {
        let (Some(wk), Some(&hd), Some(&vd)) = (works.get(ci), hdd.get(ci), dd.get(ci)) else {
            continue;
        };
        if let (Some(hp), Some(vp)) = (pct_of(wk, hd), pct_of(wk, vd)) {
            low += usize::from(vp < hp);
            low_mat += usize::from(hp - vp >= MARGIN_PP);
        }
    }
    PartStat {
        stat: stat_of_coins(works, dd),
        money_ex: money_ex_of(works, money),
        low,
        low_mat,
    }
}

/// The frozen count of a part (prereg § 6 and the critic's S4): `all` and `ex` lower, `w5` lower, money ex-UAI at least 90 % of the host's (a host with no money does not count), at least 3 of the host's five largest coins lower.
/// `mat`: every «lower» by at least `MARGIN_PP` (the material count).
pub(super) fn counts(h: &HostRef, v: &PartStat, mat: bool) -> bool {
    let lower = |hv: f64, cv: f64| if mat { hv - cv >= MARGIN_PP } else { cv < hv };
    let carriers = if mat { v.low_mat } else { v.low };
    h.money_ex > 0.0
        && v.money_ex >= MONEY_KEEP * h.money_ex
        && lower(h.stat.all, v.stat.all)
        && lower(h.stat.ex, v.stat.ex)
        && lower(h.stat.w5, v.stat.w5)
        && carriers >= CARRIERS
}

/// The host's stacks of a coin that a random cut can hit: the stack lived long enough after its first arrived leg for an order sent there to arrive strictly before its last print.
pub(super) fn eligible_stacks(
    coin: u32,
    wk: &CoinWork,
    lives: &[Vec<[usize; 3]>],
) -> Vec<StackInfo> {
    let mut out = Vec::new();
    for (wi, (pr, lv)) in wk.preps.iter().zip(lives).enumerate() {
        let t = &pr.w.t;
        for &[side, k_arr, k_last] in lv {
            // the order sent at print k arrives at the first print at or after t[k] + lat; it must arrive strictly before the stack's last print (an exit order arriving there closes the stack first and the cut lapses)
            let (Some(&t_before_last), true) =
                (k_last.checked_sub(1).and_then(|i| t.get(i)), k_arr < k_last)
            else {
                continue;
            };
            let k_hi = t
                .partition_point(|&x| x <= t_before_last - LAT)
                .checked_sub(1);
            let Some(k_hi) = k_hi.filter(|&kh| kh >= k_arr) else {
                continue;
            };
            out.push(StackInfo {
                window: wi,
                side,
                k_lo: k_arr,
                k_hi,
                ident: ident(coin, pr.w.d, f64_from_usize(pr.w.k0 + k_arr), side),
            });
        }
    }
    out
}

/// The permutation of a draw: the pool entry of key rank `r` gets the `r`-th smallest multiplier; the key of an entry is its identity under the salt, so the same fill gets the same key in every part.
pub(super) fn assign_perm(pool_id: &[u64], sorted_m: &[f64], salt: u64) -> Vec<f64> {
    let mut order: Vec<(u64, usize)> = pool_id
        .iter()
        .enumerate()
        .map(|(i, &id)| (mix(salt ^ id), i))
        .collect();
    order.sort_unstable();
    let mut a = vec![1.0f64; pool_id.len()];
    for (&(_, pi), &mv) in order.iter().zip(sorted_m) {
        if let Some(slot) = a.get_mut(pi) {
            *slot = mv;
        }
    }
    a
}

/// The random cuts of a draw on one coin: the `n` stacks of the smallest key (all of them when fewer are eligible), each at the print of its life that a second key picks; per window the sorted `(side, print)` list.
pub(super) fn pick_cuts(
    stacks: &[StackInfo],
    n: usize,
    salt: u64,
    windows: usize,
) -> Vec<Vec<(usize, usize)>> {
    let mut per_win: Vec<Vec<(usize, usize)>> = vec![Vec::new(); windows];
    if n == 0 {
        return per_win;
    }
    let mut order: Vec<(u64, usize)> = stacks
        .iter()
        .enumerate()
        .map(|(i, s)| (mix(salt ^ s.ident), i))
        .collect();
    order.sort_unstable();
    for &(_, si) in order.iter().take(n) {
        let Some(s) = stacks.get(si) else {
            continue;
        };
        let span = s.k_hi - s.k_lo + 1;
        let off = usize_from_f64((unit(mix(!salt ^ s.ident)) * f64_from_usize(span)).floor())
            .min(span - 1);
        if let Some(w) = per_win.get_mut(s.window) {
            w.push((s.side, s.k_lo + off));
        }
    }
    for w in &mut per_win {
        w.sort_unstable();
        w.dedup();
    }
    per_win
}

/// What the observed walk of one coin gives back.
struct CoinObs {
    dd: [f64; 2],
    money: [f64; 2],
    cut_stacks: usize,
    lives: Vec<Vec<[usize; 3]>>,
    kept: Vec<Vec<bool>>,
}

/// One part: the observed walk of the host and the cell, then every draw.
pub(super) fn one_part(
    label: &str,
    ff: &super::io::FillsFile,
    cw: &[super::cache::WinCache],
    cells: &[Cell],
    kind: Kind,
    p: &SizeParams,
) -> Result<PartResult> {
    let t0 = Instant::now();
    let Resident {
        works,
        caps,
        coins,
        ms0,
        off,
        ns_series,
    } = resident(ff, cw, p.causal.natr_k)?;
    let cut_cap_of = |ci: usize| -> Option<f64> {
        let sym = coins.get(ci).and_then(|c| ff.syms.get(c))?;
        p.causal
            .cut_caps
            .as_ref()
            .map(|m| m.get(sym).copied().unwrap_or(0.0))
    };
    let pair: Vec<Cell> = cells.to_vec();
    let (Some(host_cell), Some(lever)) = (pair.first(), pair.get(1)) else {
        bail!("the host and the cell are expected");
    };
    let obs: Vec<CoinObs> = par_map(works.len(), p.threads, ns_series, |i, su, ss| {
        let (Some(wk), Some(&cap)) = (works.get(i), caps.get(i)) else {
            return CoinObs {
                dd: [0.0; 2],
                money: [0.0; 2],
                cut_stacks: 0,
                lives: Vec::new(),
                kept: Vec::new(),
            };
        };
        let mut ext = WalkExt {
            record: true,
            cut_cap: cut_cap_of(i),
            ..WalkExt::default()
        };
        let o = walk_coin_ext(
            0, &wk.preps, &pair, cap, ms0, off, ns_series, su, ss, &mut ext,
        );
        let (d0, _, m0) = cell_of(&o, 0);
        let (d1, _, m1) = cell_of(&o, 1);
        let cut_stacks =
            o.sz.iter()
                .filter(|r| r.first().is_some_and(|&c| c == 1.0))
                .filter_map(|r| r.get(8).copied())
                .map(usize_from_f64)
                .sum();
        CoinObs {
            dd: [d0, d1],
            money: [m0, m1],
            cut_stacks,
            lives: ext.lives,
            kept: ext.kept,
        }
    });
    let hdd: Vec<f64> = obs.iter().map(|o| o.dd[0]).collect();
    let hmoney: Vec<f64> = obs.iter().map(|o| o.money[0]).collect();
    let cdd: Vec<f64> = obs.iter().map(|o| o.dd[1]).collect();
    let cmoney: Vec<f64> = obs.iter().map(|o| o.money[1]).collect();
    let host = host_ref(&works, &hdd, &hmoney);
    let observed = part_stat(&works, &host, &hdd, &cdd, &cmoney);
    let cut_target: usize = obs.iter().map(|o| o.cut_stacks).sum();
    let walk_s = t0.elapsed().as_secs_f64();

    // what a draw needs of the host, per kind
    // permutation: the cell's own multipliers per coin / window / fill, the pool of the fills that carry one (in coin, window, fill order) and their sorted multiset
    let natr_cell = lever.par[P_NATRSZ] > 0.0;
    let mut cell_mult: Vec<Vec<Vec<f64>>> = Vec::new();
    let mut pool: Vec<(usize, usize, usize)> = Vec::new();
    let mut pool_id: Vec<u64> = Vec::new();
    let mut coin_pool: Vec<(usize, usize)> = vec![(0, 0); works.len()];
    let mut sorted_m: Vec<f64> = Vec::new();
    // cut: the eligible stacks per coin
    let mut stacks: Vec<Vec<StackInfo>> = Vec::new();
    match kind {
        Kind::Perm => {
            for (ci, (wk, o)) in works.iter().zip(&obs).enumerate() {
                let lo = pool.len();
                let mut per_win = Vec::with_capacity(wk.preps.len());
                for (wi, pr) in wk.preps.iter().enumerate() {
                    let m = size_mults(&lever.par, pr).unwrap_or_else(|| vec![1.0; pr.fills.len()]);
                    for (fi, (&mv, nf)) in m.iter().zip(&pr.natf).enumerate() {
                        let kept = o
                            .kept
                            .get(wi)
                            .and_then(|k| k.get(fi))
                            .copied()
                            .unwrap_or(false);
                        let has_one = !natr_cell || (nf.is_finite() && *nf > 0.0);
                        if kept && has_one {
                            pool.push((ci, wi, fi));
                            sorted_m.push(mv);
                            pool_id.push(ident(
                                coins.get(ci).copied().unwrap_or(0),
                                pr.w.d,
                                pr.ie_abs.get(fi).copied().unwrap_or(0.0),
                                0,
                            ));
                        }
                    }
                    per_win.push(m);
                }
                if let Some(cp) = coin_pool.get_mut(ci) {
                    *cp = (lo, pool.len());
                }
                cell_mult.push(per_win);
            }
            sorted_m.sort_by(f64::total_cmp);
        }
        Kind::Cut => {
            for (ci, (wk, o)) in works.iter().zip(&obs).enumerate() {
                stacks.push(eligible_stacks(
                    coins.get(ci).copied().unwrap_or(0),
                    wk,
                    &o.lives,
                ));
            }
        }
    }
    let mut null_cell = host_cell.clone();
    null_cell.par[P_SCUTF] = lever.par[P_SCUTF];
    let host_one = [host_cell.clone()];
    let null_one = [null_cell];

    let t1 = Instant::now();
    let mut draws: Vec<PartStat> = Vec::with_capacity(p.draws);
    let mut cut_realised: Vec<usize> = Vec::with_capacity(p.draws);
    let mut rewalks = 0usize;
    let mut first = 0usize;
    while first < p.draws {
        let n = CHUNK.min(p.draws - first);
        // the random object of each draw of the chunk
        let mut assign: Vec<Vec<f64>> = Vec::new(); // permutation: the multiplier of every pool entry
        let mut cuts: Vec<Vec<Vec<Vec<(usize, usize)>>>> = Vec::new(); // cut: per draw, per coin, per window, the (side, print) triggers
        for j in 0..n {
            let salt = salt_of(p.seed0, first + j)?;
            match kind {
                Kind::Perm => assign.push(assign_perm(&pool_id, &sorted_m, salt)),
                Kind::Cut => {
                    let mut per_coin = Vec::with_capacity(works.len());
                    for (wk, (st, o)) in works.iter().zip(stacks.iter().zip(&obs)) {
                        per_coin.push(pick_cuts(st, o.cut_stacks, salt, wk.preps.len()));
                    }
                    cuts.push(per_coin);
                }
            }
        }
        // the (draw, coin) tasks of the chunk: a coin the draw leaves alone keeps the host's walk
        let tasks: Vec<(usize, usize)> = (0..n)
            .flat_map(|j| (0..works.len()).map(move |ci| (j, ci)))
            .filter(|&(j, ci)| match kind {
                Kind::Perm => coin_pool.get(ci).is_some_and(|r| r.1 > r.0),
                Kind::Cut => cuts
                    .get(j)
                    .and_then(|c| c.get(ci))
                    .is_some_and(|w| w.iter().any(|x| !x.is_empty())),
            })
            .collect();
        let outs: Vec<(f64, f64, usize)> =
            par_map(tasks.len(), p.threads, ns_series, |i, su, ss| {
                let Some(&(j, ci)) = tasks.get(i) else {
                    return (0.0, 0.0, 0);
                };
                let (Some(wk), Some(&cap)) = (works.get(ci), caps.get(ci)) else {
                    return (0.0, 0.0, 0);
                };
                let mult: Vec<Vec<f64>>;
                let cut: Vec<Vec<(usize, usize)>>;
                let mut ext = WalkExt::default();
                let cells_here: &[Cell] = match kind {
                    Kind::Perm => {
                        let mut m = cell_mult.get(ci).cloned().unwrap_or_default();
                        let (lo, hi) = coin_pool.get(ci).copied().unwrap_or((0, 0));
                        let a = assign.get(j);
                        for (pi, &(_, wi, fi)) in pool.iter().enumerate().take(hi).skip(lo) {
                            if let (Some(v), Some(slot)) = (
                                a.and_then(|a| a.get(pi)),
                                m.get_mut(wi).and_then(|w| w.get_mut(fi)),
                            ) {
                                *slot = *v;
                            }
                        }
                        mult = m;
                        ext.mult = Some(mult.as_slice());
                        &host_one
                    }
                    Kind::Cut => {
                        cut = cuts
                            .get(j)
                            .and_then(|c| c.get(ci))
                            .cloned()
                            .unwrap_or_default();
                        ext.cut = Some(cut.as_slice());
                        &null_one
                    }
                };
                let o = walk_coin_ext(
                    0, &wk.preps, cells_here, cap, ms0, off, ns_series, su, ss, &mut ext,
                );
                let (dd, _, money) = cell_of(&o, 0);
                let realised =
                    o.sz.iter()
                        .filter_map(|r| r.get(8).copied())
                        .map(usize_from_f64)
                        .sum();
                (dd, money, realised)
            });
        rewalks += tasks.len();
        for j in 0..n {
            let mut dd = hdd.clone();
            let mut money = hmoney.clone();
            let mut realised = 0usize;
            for (&(tj, ci), &(d, m, r)) in tasks.iter().zip(&outs) {
                if tj != j {
                    continue;
                }
                if let (Some(a), Some(b)) = (dd.get_mut(ci), money.get_mut(ci)) {
                    *a = d;
                    *b = m;
                }
                realised += r;
            }
            draws.push(part_stat(&works, &host, &hdd, &dd, &money));
            cut_realised.push(realised);
        }
        first += n;
    }
    Ok(PartResult {
        label: label.to_string(),
        host,
        observed,
        draws,
        cut_target,
        cut_realised,
        walk_s,
        null_s: t1.elapsed().as_secs_f64(),
        rewalks,
    })
}

/// Run a list of parts (`label <TAB> fills file <TAB> cache file` per line) and write `size-null.csv`, `size-null-draws.csv` and `size-null-parts.csv` to `out`.
pub fn run(runs: &Path, cells_path: &Path, out: &Path, p: &SizeParams) -> Result<()> {
    let text = fs::read_to_string(runs).with_context(|| format!("read {}", runs.display()))?;
    fs::create_dir_all(out)?;
    let all = read_cells(cells_path)?;
    let pick = |name: &str| -> Result<Cell> {
        all.iter()
            .find(|c| c.name == name)
            .cloned()
            .ok_or_else(|| anyhow!("cell {name} is not in the cells file"))
    };
    let (host, lever) = (pick(&p.host)?, pick(&p.cell)?);
    let kind = kind_of(&lever)?;
    let pair = vec![host, lever];
    let t0 = Instant::now();
    let mut parts: Vec<PartResult> = Vec::new();
    for ln in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let f: Vec<&str> = ln.split('\t').collect();
        let [label, fills, cache_path] = f.as_slice() else {
            bail!("runs line {ln:?}: expected label, fills, cache (tab separated)");
        };
        let ff = read_fills(Path::new(fills))?;
        let cw = cache::read_all(
            &mut fs::File::open(cache_path).with_context(|| format!("open {cache_path}"))?,
        )?;
        let r = one_part(label, &ff, &cw, &pair, kind, p)?;
        println!(
            "{{\"stage\":\"sizenull\",\"part\":\"{}\",\"kind\":\"{:?}\",\"draws\":{},\"coin_walks\":{},\"threads\":{},\"walk_s\":{:.2},\"null_s\":{:.2}}}",
            r.label,
            kind,
            r.draws.len(),
            r.rewalks,
            p.threads,
            r.walk_s,
            r.null_s
        );
        parts.push(r);
    }
    if parts.is_empty() {
        bail!("no runs in {}", runs.display());
    }
    // the block: per draw, the number of parts that count
    let kd = |mat: bool| -> Vec<usize> {
        (0..p.draws)
            .map(|d| {
                parts
                    .iter()
                    .filter(|r| r.draws.get(d).is_some_and(|v| counts(&r.host, v, mat)))
                    .count()
            })
            .collect()
    };
    let (k_thesis, k_mat) = (kd(false), kd(true));
    let obs_k = |mat: bool| {
        parts
            .iter()
            .filter(|r| counts(&r.host, &r.observed, mat))
            .count()
    };
    let (ko, ko_mat) = (obs_k(false), obs_k(true));
    let ge = |v: &[usize], x: usize| v.iter().filter(|&&k| k >= x).count();
    let (n_ge, n_ge_mat) = (ge(&k_thesis, ko), ge(&k_mat, ko_mat));
    let nd = cnt(p.draws);
    let flags: String = parts
        .iter()
        .map(|r| {
            if counts(&r.host, &r.observed, false) {
                '1'
            } else {
                '0'
            }
        })
        .collect();
    let mut summary = String::from(
        "host,cell,kind,parts,draws,k_cell,n_draws_ge,q_c,q_c_plus1,k_cell_mat,n_draws_ge_mat,q_c_mat,parts_counted,cut_stacks_cell,cut_stacks_draw_mean,null_wall_s\n",
    );
    let cut_mean = if p.draws > 0 {
        parts
            .iter()
            .map(|r| cnt(r.cut_realised.iter().sum()))
            .sum::<f64>()
            / nd
    } else {
        0.0
    };
    let null_s: f64 = parts.iter().map(|r| r.null_s).sum();
    summary.push_str(&format!(
        "{},{},{:?},{},{},{},{},{:.5},{:.5},{},{},{:.5},{},{},{:.2},{:.1}\n",
        p.host,
        p.cell,
        kind,
        parts.len(),
        p.draws,
        ko,
        n_ge,
        cnt(n_ge) / nd,
        cnt(n_ge + 1) / (nd + 1.0),
        ko_mat,
        n_ge_mat,
        cnt(n_ge_mat) / nd,
        flags,
        parts.iter().map(|r| r.cut_target).sum::<usize>(),
        cut_mean,
        null_s
    ));
    fs::write(out.join("size-null.csv"), summary)?;
    let mut dcsv = String::from("draw,seed,k,k_mat\n");
    for (d, (k, km)) in k_thesis.iter().zip(&k_mat).enumerate() {
        dcsv.push_str(&format!(
            "{d},{},{k},{km}\n",
            p.seed0
                .wrapping_add(u32::try_from(d).context("draw number")?)
        ));
    }
    fs::write(out.join("size-null-draws.csv"), dcsv)?;
    let mut pcsv = String::from(
        "part,draw,dd_all,dd_ex,w5_ex,money_ex_usd,low5,low5_mat,counts,counts_mat,cut_realised,cut_target\n",
    );
    for r in &parts {
        let row = |tag: &str, v: &PartStat, realised: usize| {
            format!(
                "{},{tag},{:.6},{:.6},{:.6},{:.2},{},{},{},{},{realised},{}\n",
                r.label,
                v.stat.all,
                v.stat.ex,
                v.stat.w5,
                v.money_ex,
                v.low,
                v.low_mat,
                u8::from(counts(&r.host, v, false)),
                u8::from(counts(&r.host, v, true)),
                r.cut_target
            )
        };
        pcsv.push_str(&format!(
            "{},host,{:.6},{:.6},{:.6},{:.2},0,0,0,0,0,0\n",
            r.label, r.host.stat.all, r.host.stat.ex, r.host.stat.w5, r.host.money_ex
        ));
        pcsv.push_str(&row("cell", &r.observed, r.cut_target));
        for (d, v) in r.draws.iter().enumerate() {
            pcsv.push_str(&row(
                &d.to_string(),
                v,
                r.cut_realised.get(d).copied().unwrap_or(0),
            ));
        }
    }
    fs::write(out.join("size-null-parts.csv"), pcsv)?;
    let walks: usize = parts.iter().map(|r| r.rewalks).sum();
    println!(
        "{{\"stage\":\"sizenull\",\"kind\":\"{:?}\",\"parts\":{},\"draws\":{},\"k_cell\":{ko},\"q_c\":{:.5},\"coin_walks\":{walks},\"null_s\":{null_s:.2},\"draw_parts_per_s\":{:.2},\"coin_walks_per_s\":{:.1},\"wall_s\":{:.2}}}",
        kind,
        parts.len(),
        p.draws,
        cnt(n_ge) / nd,
        if null_s > 0.0 { nd * cnt(parts.len()) / null_s } else { 0.0 },
        if null_s > 0.0 { cnt(walks) / null_s } else { 0.0 },
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}
