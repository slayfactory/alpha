//! The two drivers: `build_cache` (the tick store + the stored fills -> the per-window cache, once) and `walk` (the cache + the stored fills + the cells -> the exit rows and the drawdown rows of every cell).
//! Both split the coins over `threads` OS threads (a coin is the unit: its series of marks lives in one thread). The rows of the output are sorted by (cell, coin, D, ie): the run is deterministic whatever the thread count.

use super::cache::{self, WinCache};
use super::coin::{read_coin_cells, read_watch_q24, CoinGate, CoinPolicy};
use super::io::{read_cells, read_fills, write_f64, Cell, FillRow, FillsFile};
use super::kernel::{
    centre_tau, deepest_rung, grid_filter_fp, stack_walk_ext, tick_round, Ext, Fill, Window, NPAR,
    POS, P_NATRSZ, P_OFFD, P_RWT, P_SCUTR, STEP,
};
use super::mtm::{mtm_add_sized, mtm_tape_sized, WinTape};
use super::num::{f64_from_i64, f64_from_usize, i64_from_f64, usize_from_f64};
use super::position::{
    msgs_per_fill, msgs_per_position, pos_mtm_add, position_walk_with, write_exit_msgs, PosOut,
};
use super::tape::{tick_of, CoinTape};
use crate::wickentry::filter::FilterParams;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// `coin_fit.WARM`: the tape before the window start (the filter warm-up), ms.
pub const WARM: i64 = 7_200_000;
/// `coin_fit.TIMEOUT` + 60 s: the tape after the window end.
pub const AFTER: i64 = 600_000 + 60_000;
/// `coin_fit.LAT`: the order delay, ms.
pub const LAT: i64 = 4;

type Key = (i64, i64);

/// The windows of every coin: coin -> (D, src) -> the rows of the fills file of that window.
pub(super) fn group(f: &FillsFile) -> BTreeMap<u32, BTreeMap<Key, Vec<usize>>> {
    let mut g: BTreeMap<u32, BTreeMap<Key, Vec<usize>>> = BTreeMap::new();
    for (i, r) in f.rows.iter().enumerate() {
        g.entry(r.coin)
            .or_default()
            .entry((i64_from_f64(r.d), i64_from_f64(r.src)))
            .or_default()
            .push(i);
    }
    g
}

pub(super) fn threads_of(n: usize, work: usize) -> usize {
    n.clamp(1, work.max(1))
}

/// Build the cache of the windows of a fills file.
pub fn build_cache(
    fills: &Path,
    out: &Path,
    root: &Path,
    threads: usize,
    only: &[String],
) -> Result<()> {
    build_cache_fp(fills, out, root, threads, only, &FilterParams::LIVE)
}

/// `build_cache` with the filter constants of the base as arguments (the retune: the cache holds `y`, `c`, `sg` of THAT filter; a walk reads them as they are).
pub fn build_cache_fp(
    fills: &Path,
    out: &Path,
    root: &Path,
    threads: usize,
    only: &[String],
    fp: &FilterParams,
) -> Result<()> {
    let t0 = Instant::now();
    let ff = read_fills(fills)?;
    let phase = i64_from_f64(ff.meta_f64("phase")?);
    // a month that ends after 13.11.2026 (month C) reads the tape days up to its own last day; A and B read what they read before
    if let Ok(ms1) = ff.meta_f64("ms1") {
        super::tape::extend_last_day_to_month(i64_from_f64(ms1));
    }
    let g = group(&ff);
    let mut coins: Vec<u32> = g
        .keys()
        .copied()
        .filter(|c| only.is_empty() || only.iter().any(|s| ff.syms.get(c).is_some_and(|x| x == s)))
        .collect();
    let nwins = |c: &u32| g.get(c).map_or(0, BTreeMap::len);
    coins.sort_by_key(|c| std::cmp::Reverse(nwins(c)));
    let nwin: usize = coins.iter().map(nwins).sum();
    let tmp = out.with_extension("bin.tmp");
    let mut file = std::io::BufWriter::new(
        fs::File::create(&tmp).with_context(|| format!("create {}", tmp.display()))?,
    );
    cache::write_header(
        &mut file,
        u32::try_from(nwin).context("too many windows for the cache header")?,
    )?;
    let sink = Mutex::new(file);
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    let fail: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    std::thread::scope(|sc| {
        for _ in 0..threads_of(threads, coins.len()) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(&coin) = coins.get(i) else {
                    break;
                };
                if fail.lock().map(|f| f.is_some()).unwrap_or(true) {
                    break;
                }
                let (Some(wins), Some(sym)) = (g.get(&coin), ff.syms.get(&coin)) else {
                    *fail.lock().unwrap_or_else(|p| p.into_inner()) =
                        Some(anyhow!("coin {coin}: no windows or no symbol"));
                    break;
                };
                match cache_coin(&ff, wins, coin, root, phase, fp) {
                    Ok(buf) => {
                        if let Err(e) = sink
                            .lock()
                            .map_err(|_| anyhow!("sink poisoned"))
                            .and_then(|mut f| f.write_all(&buf).map_err(Into::into))
                        {
                            *fail.lock().unwrap_or_else(|p| p.into_inner()) = Some(e);
                        }
                        let k = done.fetch_add(1, Ordering::Relaxed) + 1;
                        eprintln!(
                            "cache {k} / {} {sym}: windows {}, {:.0} s",
                            coins.len(),
                            wins.len(),
                            t0.elapsed().as_secs_f64()
                        );
                    }
                    Err(e) => {
                        *fail.lock().unwrap_or_else(|p| p.into_inner()) =
                            Some(e.context(format!("coin {sym}")))
                    }
                }
            });
        }
    });
    if let Some(e) = fail.into_inner().unwrap_or_else(|p| p.into_inner()) {
        return Err(e);
    }
    sink.into_inner()
        .map_err(|_| anyhow!("sink poisoned"))?
        .flush()?;
    fs::rename(&tmp, out)?;
    println!(
        "{{\"stage\":\"cache\",\"coins\":{},\"windows\":{},\"wall_s\":{:.1}}}",
        coins.len(),
        nwin,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

fn cache_coin(
    ff: &FillsFile,
    wins: &BTreeMap<Key, Vec<usize>>,
    coin: u32,
    root: &Path,
    phase: i64,
    fp: &FilterParams,
) -> Result<Vec<u8>> {
    let sym = ff
        .syms
        .get(&coin)
        .ok_or_else(|| anyhow!("coin {coin} has no symbol"))?;
    let mut tape = CoinTape::new(root, sym);
    let mut buf = Vec::new();
    for (&(d, src), rows) in wins {
        let first_row = rows
            .first()
            .and_then(|&i| ff.rows.get(i))
            .ok_or_else(|| anyhow!("{sym} window D {d}: no fill rows"))?;
        let wend = i64_from_f64(first_row.wend);
        let a = d - WARM;
        let sl = tape.slice(a, wend + AFTER, d);
        if !sl.ok || sl.t.len() < 1000 {
            bail!(
                "{sym} window D {d}: the tape slice failed (ok {}, {} prints)",
                sl.ok,
                sl.t.len()
            );
        }
        let n = sl.t.len();
        let w0 = a.div_euclid(STEP) * STEP + phase;
        let t_last = sl.t.last().copied().unwrap_or(w0);
        let ns = usize::try_from((t_last - w0).div_euclid(STEP) + 1)
            .with_context(|| format!("{sym} window D {d}: the grid has no seconds"))?;
        let p: Vec<f64> = sl.pe8.iter().map(|&v| f64_from_i64(v) / 1e8).collect();
        let i0 = sl.t.partition_point(|&v| v < d);
        let tick = tick_of(sl.pe8.get(i0..).unwrap_or(&[]));
        let (y, c, sg) = grid_filter_fp(&sl.t, &p, w0, ns, fp);
        let k0 = rows
            .iter()
            .filter_map(|&i| ff.rows.get(i))
            .map(|r| r.ie)
            .min()
            .unwrap_or(0);
        if k0 >= n {
            bail!("{sym} window D {d}: first fill index {k0} is outside the slice of {n} prints");
        }
        let wc = WinCache {
            coin,
            d: f64_from_i64(d),
            wend: f64_from_i64(wend),
            src: f64_from_i64(src),
            w0,
            tick,
            k0,
            t: sl.t.get(k0..).unwrap_or(&[]).to_vec(),
            p: p.get(k0..).unwrap_or(&[]).to_vec(),
            y,
            c,
            sg,
        };
        wc.encode(&mut buf)?;
    }
    Ok(buf)
}

/// One window prepared for the walk: the fills (indices relative to the cached tail), their NATR, the deepest rungs, the absolute entry index.
#[derive(Clone)]
pub(super) struct Prep<'a> {
    pub(super) w: &'a WinCache,
    pub(super) fills: Vec<Fill>,
    pub(super) natf: Vec<f64>,
    pub(super) rg: Vec<[f64; 2]>,
    pub(super) ie_abs: Vec<f64>,
    pub(super) src: f64,
    /// The rung index of every fill in the ladder, the ladder length, the NATR size constant of the fills file (`natr_k`): the inputs of the size levers `P_NATRSZ` / `P_RWT`.
    pub(super) rung: Vec<f64>,
    pub(super) nrung: f64,
    pub(super) knat: f64,
    /// the order delay of the fills file, ms (`lat=` of its `#meta` line, `LAT` when it names none)
    pub(super) lat: i64,
}

/// The two sums of `natr_k` over a fills file: the number of fills that have a NATR and the sum of `1 / natf` over them (in file order).
pub(super) fn natr_sums(ff: &FillsFile) -> (f64, f64) {
    let (mut n, mut inv) = (0.0f64, 0.0f64);
    for r in &ff.rows {
        if r.natf.is_finite() && r.natf > 0.0 {
            n += 1.0;
            inv += 1.0 / r.natf;
        }
    }
    (n, inv)
}

/// The constant `K` of the NATR size lever: a fill of NATR fraction `n` is sized `K / n`, with `K = N / sum(1 / n)` over the `N` fills of the file that have a NATR, so the file's total exposure (the sum of the multipliers) is the base's `N`; fills without a NATR keep the base size. 1.0 when no fill has one.
pub(super) fn natr_k(ff: &FillsFile) -> f64 {
    let (n, inv) = natr_sums(ff);
    if inv > 0.0 {
        n / inv
    } else {
        1.0
    }
}

/// The size multiplier of every fill of a window for a cell (`P_NATRSZ`: `K / natf`; `P_RWT`: the rung weight `1 + a (1 - 2 j / (L - 1))`), `None` when the cell has neither lever.
pub(super) fn size_mults(par: &[f64; NPAR], pr: &Prep) -> Option<Vec<f64>> {
    let natr = par[P_NATRSZ] > 0.0;
    let tilt = par[P_RWT];
    if !natr && tilt == 0.0 {
        return None;
    }
    let last = pr.nrung - 1.0;
    Some(
        pr.natf
            .iter()
            .zip(&pr.rung)
            .map(|(&nf, &j)| {
                let mut m = 1.0;
                if natr && nf.is_finite() && nf > 0.0 {
                    m *= pr.knat / nf;
                }
                if tilt != 0.0 && last > 0.0 {
                    m *= 1.0 + tilt * (1.0 - 2.0 * j / last);
                }
                m
            })
            .collect(),
    )
}

pub(super) fn prepare<'a>(
    w: &'a WinCache,
    rows: &[&FillRow],
    lad: &[f64],
    maxm: f64,
    knat: f64,
) -> Result<Prep<'a>> {
    let mut rs: Vec<&FillRow> = rows.to_vec();
    rs.sort_by_key(|r| r.ie); // stable
    let tick = w.tick;
    let mut fills = Vec::with_capacity(rs.len());
    let mut natf = Vec::with_capacity(rs.len());
    let mut rg = Vec::with_capacity(rs.len());
    let mut ie_abs = Vec::with_capacity(rs.len());
    let mut rung = Vec::with_capacity(rs.len());
    for r in rs {
        if r.ie < w.k0 {
            bail!("fill index {} before the cached tail {}", r.ie, w.k0);
        }
        if r.ie - w.k0 >= w.t.len() {
            bail!(
                "fill index {} beyond the cached tail ({} prints from {})",
                r.ie,
                w.t.len(),
                w.k0
            );
        }
        let x = r.level + 1.0 * (r.centre - r.level);
        let tgt = tick_round(x, r.sd, tick);
        fills.push(Fill {
            sd: r.sd,
            ie: r.ie - w.k0,
            ep: r.p_in,
            level: r.level,
            tgt,
            sec: r.sec,
        });
        natf.push(r.natf);
        let jr = *lad
            .get(usize_from_f64(r.rung))
            .ok_or_else(|| anyhow!("rung {} outside the ladder", r.rung))?;
        let (deep, dd) = deepest_rung(jr, maxm, r.sd, r.level, r.unit, r.centre, tick);
        rg.push([deep, dd]);
        ie_abs.push(f64_from_usize(r.ie));
        rung.push(r.rung);
    }
    Ok(Prep {
        w,
        fills,
        natf,
        rg,
        ie_abs,
        src: rows.first().map_or(0.0, |r| r.src),
        rung,
        nrung: f64_from_usize(lad.len()),
        knat,
        lat: LAT,
    })
}

pub struct WalkOut {
    /// cell, coin, D, src, ie, then X (8)
    pub rows: Vec<Vec<f64>>,
    /// cell, coin, dd_mtm_usd, dd_real_usd, float_min_usd, n_marks, n_fills
    pub m: Vec<Vec<f64>>,
    /// The size levers of the cells that have one (`size.tsv`): cell, coin, fills, sum of the size multipliers, smallest, largest, fills cut, sum of the cut fractions of the cut fills, stacks cut, $-seconds held (every cell)
    pub sz: Vec<Vec<f64>>,
    /// the coin gates' report rows (`coin::CoinGate::report`); empty when no cell has a gate
    pub gate: Vec<Vec<f64>>,
    /// the coin gates' refusal blocks: cell, coin, kind, start ms, length ms (`coin::CoinGate::blocks`)
    pub blocks: Vec<Vec<f64>>,
    /// the positions of the `onepos` cells (`POS_COLS` columns, `position.rs`)
    pub pos: Vec<Vec<f64>>,
    /// the exit order messages when asked (`Causal::exit_msgs`): cell, coin, second index (`s + off`), places, amends
    pub msgs: Vec<(u32, u32, usize, u32, u32)>,
}

/// Columns of `pos.f64`: cell, coin, D, src, ie of the first lot, side, fills, largest units, first entry ms, last exit ms, average entry, average exit, gross $, fees $, net $, mfe bps, mae bps, exit events, taker lots, reduces, tape end.
pub const POS_COLS: usize = 21;

/// Overrides and recordings of the size-lever nulls (`sizenull`); `WalkExt::default()` is the plain walk.
#[derive(Default)]
pub(super) struct WalkExt<'a> {
    /// per window (in `preps` order): the size multiplier of every fill, replacing the cell's own `size_mults`
    pub(super) mult: Option<&'a [Vec<f64>]>,
    /// per window: the external size-cut triggers `(side, print)`, sorted, replacing the loss test of `P_SCUTR`
    pub(super) cut: Option<&'a [Vec<(usize, usize)>]>,
    /// when set, the walk of cell 0 records per window the stack lives (`kernel::Ext::lives`) and the fills it keeps
    pub(super) record: bool,
    pub(super) lives: Vec<Vec<[usize; 3]>>,
    pub(super) kept: Vec<Vec<bool>>,
    /// the capital the size-cut trigger reads (cells with `P_SCUTR`, and the external triggers) instead of the file's `cap`; 0 = the coin never triggers (the critic's S2: a capital known before the month)
    pub(super) cut_cap: Option<f64>,
    /// write the exit order messages of every cell (`Causal::exit_msgs`)
    pub(super) msgs: bool,
}

/// Inputs of the size levers that must be known before the month (the critic's S2); `Causal::default()` keeps the file's own values (the capital of the file's `cap`, `natr_k` over the file).
#[derive(Default)]
pub struct Causal {
    /// the constant `K` of the NATR size (`P_NATRSZ`)
    pub natr_k: Option<f64>,
    /// the capital of the size-cut trigger by coin symbol; a coin missing from the map never triggers
    pub cut_caps: Option<HashMap<String, f64>>,
    /// count the exit order messages of every cell: `msgs.csv`, `msgs-coin.csv` (`position.rs`)
    pub exit_msgs: bool,
}

/// Read a `symbol,capital` CSV (a header line and `#` comments are skipped).
pub fn read_cut_caps(path: &Path) -> Result<HashMap<String, f64>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut m = HashMap::new();
    for ln in text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let mut it = ln.split(',');
        let (Some(sym), Some(cap)) = (it.next(), it.next()) else {
            bail!("capital line {ln:?}: expected symbol,capital");
        };
        if let Ok(v) = cap.trim().parse::<f64>() {
            m.insert(sym.trim().to_string(), v);
        } else if !m.is_empty() {
            bail!("capital line {ln:?}: the capital is not a number");
        }
    }
    Ok(m)
}

/// Walk the cells over the cached windows of one coin (no coin gate).
pub(super) fn walk_coin(
    coin: u32,
    preps: &[Prep],
    cells: &[Cell],
    cap: f64,
    ms0: f64,
    off: i64,
    ns_series: usize,
    ser_u: &mut [f64],
    ser_s: &mut [f64],
) -> WalkOut {
    walk_coin_gate(
        coin,
        preps,
        cells,
        &[],
        None,
        cap,
        ms0,
        off,
        ns_series,
        ser_u,
        ser_s,
        &mut WalkExt::default(),
    )
}

/// `walk_coin` with the overrides and recordings of [`WalkExt`] (no coin gate).
pub(super) fn walk_coin_ext(
    coin: u32,
    preps: &[Prep],
    cells: &[Cell],
    cap: f64,
    ms0: f64,
    off: i64,
    ns_series: usize,
    ser_u: &mut [f64],
    ser_s: &mut [f64],
    ext: &mut WalkExt,
) -> WalkOut {
    walk_coin_gate(
        coin,
        preps,
        cells,
        &[],
        None,
        cap,
        ms0,
        off,
        ns_series,
        ser_u,
        ser_s,
        ext,
    )
}

/// `walk_coin` with the coin levers: `pols[i]` = the gate of cell `i` (`None` / missing = none), `q24` = the coin's trailing 24-h quote volume table; and the overrides and recordings of [`WalkExt`].
#[allow(clippy::too_many_arguments)]
pub(super) fn walk_coin_gate(
    coin: u32,
    preps: &[Prep],
    cells: &[Cell],
    pols: &[Option<CoinPolicy>],
    q24: Option<&[f64]>,
    cap: f64,
    ms0: f64,
    off: i64,
    ns_series: usize,
    ser_u: &mut [f64],
    ser_s: &mut [f64],
    ext: &mut WalkExt,
) -> WalkOut {
    let mut out = WalkOut {
        rows: Vec::new(),
        m: Vec::new(),
        sz: Vec::new(),
        gate: Vec::new(),
        blocks: Vec::new(),
        pos: Vec::new(),
        msgs: Vec::new(),
    };
    for (ci, cell) in cells.iter().enumerate() {
        // the coin gate of this cell, carried across the coin's windows
        let mut gate = pols
            .get(ci)
            .copied()
            .flatten()
            .map(|p| CoinGate::new(p, cap, q24));
        let (mut lo, mut hi) = (usize::MAX, 0usize);
        let (mut nmarks, mut nfill) = (0usize, 0usize);
        let offd = cell.par[P_OFFD];
        let mut sst = [0.0f64, 0.0, f64::INFINITY, 0.0, 0.0, 0.0, 0.0, 0.0]; // size statistics: fills, sum m, min m, max m, fills cut, sum of the cut fractions, stacks cut, $-seconds held
        let mut prev_off: Vec<f64> = Vec::new(); // the exit times of the stops that executed in the coin's earlier windows (ladder off for `offd` ms after each)
        for (wi, pr) in preps.iter().enumerate() {
            let w = pr.w;
            let nc = pr.fills.len();
            let gcx_tau: Vec<f64>;
            let (gcx, own): (&[f64], bool) = if cell.tau > 0.0 {
                gcx_tau = centre_tau(&w.y, &w.sg, 1.0 / cell.tau);
                (gcx_tau.as_slice(), false)
            } else {
                (w.c.as_slice(), true)
            };
            let win = Window {
                t: &w.t,
                p: &w.p,
                tick: w.tick,
                lat: pr.lat,
                gcx,
                own_gc: own,
                w0: w.w0,
            };
            let nat: Vec<f64>;
            let natf: &[f64] = if cell.use_natf {
                &pr.natf
            } else {
                nat = vec![f64::NAN; nc];
                &nat
            };
            let mut x = vec![[0.0f64; 8]; nc];
            // a stop whose off time ended before this window began blocks nothing
            let tin: Vec<f64> = if offd > 0.0 {
                prev_off
                    .iter()
                    .copied()
                    .filter(|&o| o + offd > w.d)
                    .collect()
            } else {
                Vec::new()
            };
            let mut new_off = Vec::new();
            let szin: Option<Vec<f64>> = match ext.mult {
                Some(m) => m.get(wi).cloned(),
                None => size_mults(&cell.par, pr),
            };
            let sized = szin.is_some() || cell.par[P_SCUTR] > 0.0 || ext.cut.is_some();
            let mut so: Vec<[f64; 4]> = if sized {
                vec![[1.0, -1.0, 1.0, 0.0]; nc]
            } else {
                Vec::new()
            };
            let record = ext.record && ci == 0;
            let cap_cell = if cell.par[P_SCUTR] > 0.0 || ext.cut.is_some() {
                ext.cut_cap.unwrap_or(cap)
            } else {
                cap
            };
            let mut life: Vec<[usize; 3]> = Vec::new();
            let mut hooks = Ext {
                scut_at: ext.cut.and_then(|c| c.get(wi)).map(Vec::as_slice),
                lives: if record { Some(&mut life) } else { None },
            };
            let mut pout = PosOut::default();
            if cell.onepos {
                position_walk_with(&win, &pr.fills, &mut x, &mut pout, cell.t1_floor);
            } else {
                stack_walk_ext(
                    &win,
                    &pr.fills,
                    natf,
                    cap_cell,
                    &cell.par,
                    Some(&pr.rg),
                    &tin,
                    &mut new_off,
                    szin.as_deref(),
                    &mut x,
                    &mut so,
                    &mut hooks,
                    gate.as_mut(),
                );
            }
            if record {
                ext.lives.push(life);
                ext.kept.push(x.iter().map(|r| r[0] >= 0.0).collect());
            }
            if offd > 0.0 {
                prev_off = tin;
                prev_off.extend(new_off);
            }
            // a fill that the ladder-off time drops never happens (its row starts with -1): it is no row of the cell
            let dropped = |r: &[f64; 8]| r[0] < 0.0;
            let kept: (Vec<Fill>, Vec<[f64; 8]>, Vec<[f64; 4]>);
            let (kf, kx, ks): (&[Fill], &[[f64; 8]], &[[f64; 4]]) = if offd == 0.0 && gate.is_none()
            {
                (&pr.fills, &x, &so)
            } else {
                let idx: Vec<usize> = x
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| !dropped(r))
                    .map(|(i, _)| i)
                    .collect();
                kept = (
                    idx.iter()
                        .filter_map(|&i| pr.fills.get(i).copied())
                        .collect(),
                    idx.iter().filter_map(|&i| x.get(i).copied()).collect(),
                    idx.iter().filter_map(|&i| so.get(i).copied()).collect(),
                );
                (&kept.0, &kept.1, &kept.2)
            };
            for i in 0..kf.len() {
                let z = ks.get(i).copied().unwrap_or([1.0, -1.0, 1.0, 0.0]);
                sst[0] += 1.0;
                sst[1] += z[0];
                sst[2] = sst[2].min(z[0]);
                sst[3] = sst[3].max(z[0]);
                if z[1] >= 0.0 {
                    sst[4] += 1.0;
                    sst[5] += 1.0 - z[2];
                }
            }
            // the exposure in $-seconds (the critic's S5, one measure for every cell): size x seconds held; a cut piece ends at the cut print, the last leg's exit stands for the fill
            for (i, (f, xr)) in kf.iter().zip(kx).enumerate() {
                let z = ks.get(i).copied().unwrap_or([1.0, -1.0, 1.0, 0.0]);
                let t_in = w.t.get(f.ie).map_or(f64::NAN, |&v| f64_from_i64(v));
                let t_cut = if z[1] >= 0.0 {
                    w.t.get(usize_from_f64(z[1]))
                        .map_or(xr[1], |&v| f64_from_i64(v))
                } else {
                    xr[1]
                };
                let secs = ((t_cut - t_in) + z[2] * (xr[1] - t_cut)) / 1000.0;
                if secs.is_finite() {
                    sst[7] += POS * z[0] * secs;
                }
            }
            // a stack is cut once: its cut fills share the side and the print of the cut
            let mut cuts: Vec<(bool, i64)> = kf
                .iter()
                .zip(ks)
                .filter(|(_, z)| z[1] >= 0.0)
                .map(|(f, z)| (f.sd < 0.0, i64_from_f64(z[1])))
                .collect();
            cuts.sort_unstable();
            cuts.dedup();
            sst[6] += f64_from_usize(cuts.len());
            let (nm, l, h) = if cell.onepos {
                pos_mtm_add(&w.t, &w.p, ms0, off, &pout, ser_u, ser_s)
            } else {
                mtm_add_sized(&w.t, &w.p, ms0, off, kf, kx, ks, ser_u, ser_s)
            };
            if cell.onepos {
                for pr_ in &pout.pos {
                    let ie0 = pout
                        .adds
                        .get(pr_.a0)
                        .and_then(|&f| pr.ie_abs.get(f))
                        .copied()
                        .unwrap_or(f64::NAN);
                    let tm = |k: usize| w.t.get(k).map_or(f64::NAN, |&v| f64_from_i64(v));
                    out.pos.push(vec![
                        f64_from_usize(ci),
                        f64::from(coin),
                        w.d,
                        pr.src,
                        ie0,
                        pr_.sd,
                        f64_from_usize(pr_.fills()),
                        f64_from_usize(pr_.units_max),
                        tm(pr_.k_in),
                        tm(pr_.k_out),
                        pr_.avg_entry,
                        pr_.avg_exit(),
                        pr_.gross,
                        pr_.fees,
                        pr_.net(),
                        pr_.mfe,
                        pr_.mae,
                        f64_from_usize(pr_.n_exit),
                        f64_from_usize(pr_.n_taker),
                        f64_from_usize(pr_.n_reduce),
                        if pr_.end_tape { 1.0 } else { 0.0 },
                    ]);
                }
            }
            if ext.msgs {
                let mut mrows: Vec<(i64, u32, u32)> = Vec::new();
                let ms0i = i64_from_f64(ms0);
                if cell.onepos {
                    msgs_per_position(&win, ms0i, &pout, &mut mrows);
                } else {
                    msgs_per_fill(&win, ms0i, kf, kx, &mut mrows);
                }
                for (s, pl, am) in mrows {
                    if let Ok(ix) = usize::try_from(s + off) {
                        if ix < ns_series {
                            out.msgs
                                .push((u32::try_from(ci).unwrap_or(0), coin, ix, pl, am));
                        }
                    }
                }
            }
            nmarks += nm;
            nfill += kf.len();
            lo = lo.min(l);
            hi = hi.max(h);
            let k0 = f64_from_usize(w.k0);
            for (ie_abs, r) in pr.ie_abs.iter().zip(&x).filter(|(_, r)| !dropped(r)) {
                let mut row = Vec::with_capacity(13);
                row.extend_from_slice(&[f64_from_usize(ci), f64::from(coin), w.d, pr.src, *ie_abs]);
                row.extend_from_slice(r);
                if let Some(kx) = row.get_mut(5) {
                    *kx += k0;
                }
                out.rows.push(row);
            }
        }
        // the drawdowns of the coin's series (the untouched seconds are zero: the running state is unchanged outside [lo, hi], one more step closes the series)
        let (mut cs, mut peak_m, mut best_m, mut peak_r, mut best_r, mut minu) =
            (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
        if lo <= hi {
            debug_assert!(hi + 1 < ns_series);
            let span = lo..=hi + 1;
            if let (Some(ss), Some(su)) = (ser_s.get(span.clone()), ser_u.get(span.clone())) {
                for (&s_i, &u_i) in ss.iter().zip(su) {
                    cs += s_i;
                    let v = cs + u_i;
                    if v > peak_m {
                        peak_m = v;
                    }
                    if peak_m - v > best_m {
                        best_m = peak_m - v;
                    }
                    if cs > peak_r {
                        peak_r = cs;
                    }
                    if peak_r - cs > best_r {
                        best_r = peak_r - cs;
                    }
                    if u_i < minu {
                        minu = u_i;
                    }
                }
            }
            if let Some(z) = ser_u.get_mut(span.clone()) {
                z.fill(0.0);
            }
            if let Some(z) = ser_s.get_mut(span) {
                z.fill(0.0);
            }
        }
        if let Some(g) = gate.as_mut() {
            out.gate.push(g.report(ci, coin));
            for (kind, start, len) in g.blocks() {
                out.blocks.push(vec![
                    f64_from_usize(ci),
                    f64::from(coin),
                    f64::from(kind),
                    f64_from_i64(start),
                    f64_from_i64(len),
                ]);
            }
        }
        out.m.push(vec![
            f64_from_usize(ci),
            f64::from(coin),
            best_m,
            best_r,
            minu,
            f64_from_usize(nmarks),
            f64_from_usize(nfill),
        ]);
        {
            out.sz.push(vec![
                f64_from_usize(ci),
                f64::from(coin),
                sst[0],
                sst[1],
                if sst[0] > 0.0 { sst[2] } else { 0.0 },
                sst[3],
                sst[4],
                sst[5],
                sst[6],
                sst[7],
            ]);
        }
    }
    out
}

/// One window of one coin walked for the size-cut null: what a draw needs of it (the money, the cuts, the tape of the marks), so a window that a draw leaves alone is walked once and replayed.
pub(super) struct WinWalk {
    /// the net bps (`x[4]`) of the rows the cell keeps, in row order
    pub(super) net: Vec<f64>,
    /// the stacks the cell cut in this window
    pub(super) cuts: usize,
    pub(super) tape: WinTape,
}

/// The walk of ONE window of a coin for one cell, as `walk_coin_ext` does it for a cell with no ladder-off time (`P_OFFD <= 0`: the windows of a coin do not depend on one another), with the external cut triggers `trig`
/// of this window (an empty list = none): the same calls in the same order, the marks as a tape instead of an addition to the series. `cap_cell` is the capital the walk takes (the null reads the file's `cap`).
pub(super) fn walk_window_null(
    pr: &Prep,
    cell: &Cell,
    cap_cell: f64,
    trig: &[(usize, usize)],
    ms0: f64,
    off: i64,
    ns_series: usize,
) -> WinWalk {
    walk_window(pr, cell, cap_cell, Some(trig), ms0, off, ns_series)
}

/// [`walk_window_null`] with the size-cut trigger choice of the walker: `trig` = `Some(list)` the external triggers (the null), `None` = the cell's own loss test of `P_SCUTR` (a cut cell walked as `walk_coin_ext` walks it with `cut_cap`
/// = `cap_cell`; TK-1125 per-coin records: one window re-walked, the others replayed from their tapes).
pub(super) fn walk_window(
    pr: &Prep,
    cell: &Cell,
    cap_cell: f64,
    trig: Option<&[(usize, usize)]>,
    ms0: f64,
    off: i64,
    ns_series: usize,
) -> WinWalk {
    let w = pr.w;
    let nc = pr.fills.len();
    let gcx_tau: Vec<f64>;
    let (gcx, own): (&[f64], bool) = if cell.tau > 0.0 {
        gcx_tau = centre_tau(&w.y, &w.sg, 1.0 / cell.tau);
        (gcx_tau.as_slice(), false)
    } else {
        (w.c.as_slice(), true)
    };
    let win = Window {
        t: &w.t,
        p: &w.p,
        tick: w.tick,
        lat: pr.lat,
        gcx,
        own_gc: own,
        w0: w.w0,
    };
    let nat: Vec<f64>;
    let natf: &[f64] = if cell.use_natf {
        &pr.natf
    } else {
        nat = vec![f64::NAN; nc];
        &nat
    };
    let mut x = vec![[0.0f64; 8]; nc];
    let tin: Vec<f64> = Vec::new();
    let mut new_off = Vec::new();
    let szin: Option<Vec<f64>> = size_mults(&cell.par, pr);
    let mut so: Vec<[f64; 4]> = vec![[1.0, -1.0, 1.0, 0.0]; nc];
    let mut hooks = Ext {
        scut_at: trig,
        lives: None,
    };
    stack_walk_ext(
        &win,
        &pr.fills,
        natf,
        cap_cell,
        &cell.par,
        Some(&pr.rg),
        &tin,
        &mut new_off,
        szin.as_deref(),
        &mut x,
        &mut so,
        &mut hooks,
        None,
    );
    let dropped = |r: &[f64; 8]| r[0] < 0.0;
    let kept: (Vec<Fill>, Vec<[f64; 8]>, Vec<[f64; 4]>);
    let (kf, kx, ks): (&[Fill], &[[f64; 8]], &[[f64; 4]]) = if cell.par[P_OFFD] == 0.0 {
        (&pr.fills, &x, &so)
    } else {
        let idx: Vec<usize> = x
            .iter()
            .enumerate()
            .filter(|(_, r)| !dropped(r))
            .map(|(i, _)| i)
            .collect();
        kept = (
            idx.iter()
                .filter_map(|&i| pr.fills.get(i).copied())
                .collect(),
            idx.iter().filter_map(|&i| x.get(i).copied()).collect(),
            idx.iter().filter_map(|&i| so.get(i).copied()).collect(),
        );
        (&kept.0, &kept.1, &kept.2)
    };
    let mut cuts: Vec<(bool, i64)> = kf
        .iter()
        .zip(ks)
        .filter(|(_, z)| z[1] >= 0.0)
        .map(|(f, z)| (f.sd < 0.0, i64_from_f64(z[1])))
        .collect();
    cuts.sort_unstable();
    cuts.dedup();
    let tape = mtm_tape_sized(&w.t, &w.p, ms0, off, kf, kx, ks, ns_series);
    let net = x.iter().filter(|r| !dropped(r)).map(|r| r[4]).collect();
    WinWalk {
        net,
        cuts: cuts.len(),
        tape,
    }
}

/// The coin levers of a walk (`coin.rs`): both `None` = the walker as it was.
#[derive(Default)]
pub struct CoinOpts<'a> {
    /// `--coin-cells`: the gated cells by name (`coin::read_coin_cells`).
    pub cells: Option<&'a Path>,
    /// `--watch`: an `alpha-wickfit watch` directory (`syms.txt`, `q24.f64`), needed by a cell with `floor_q24` > 0.
    pub watch: Option<&'a Path>,
}

/// Walk all cells over the cached windows of the fills files; write `rows.f64`, `m.f64`, `cells.txt` to `out_dir` (ONE fills file) or to `out_dir/<file stem>/` (several: the cache and the cells are read once and
/// every file is walked over the same resident windows; every window of every file must be in the cache, and no fill may sit before the cached tail of its window: a fills file whose windows are a subset of the
/// cache's, with first fills not earlier, such as an entry variant of the same base and phase with a cap, a re-entry or a narrower arm).
/// A cell named in `--coin-cells` is gated (`coin.rs`): its walk adds `gate.f64` and `blocks.f64` to the file's output; no gate = the walker as it was.
pub fn walk(
    fills: &[PathBuf],
    cache_path: &Path,
    cells_path: &Path,
    out_dir: &Path,
    threads: usize,
    only: &[String],
    only_cells: &[String],
    lev: &CoinOpts,
    causal: &Causal,
) -> Result<()> {
    if fills.is_empty() {
        bail!("no fills file");
    }
    let t0 = Instant::now();
    let all_cells = read_cells(cells_path)?;
    let mut cells = all_cells.clone();
    if !only_cells.is_empty() {
        cells.retain(|c| only_cells.contains(&c.name));
    }
    if cells.is_empty() {
        bail!("no cells to walk");
    }
    // the coin gates, by the index of the cell in the walked list
    let mut policies: HashMap<String, CoinPolicy> = match lev.cells {
        Some(p) => read_coin_cells(p)?,
        None => HashMap::new(),
    };
    if let Some(bad) = policies
        .keys()
        .find(|n| !all_cells.iter().any(|c| &c.name == *n))
    {
        bail!("coin cells name {bad}, which is not a cell of the cells file");
    }
    policies.retain(|_, p| !p.is_off());
    let pols: Vec<Option<CoinPolicy>> = cells
        .iter()
        .map(|c| policies.get(&c.name).copied())
        .collect();
    let cw = cache::read_all(
        &mut fs::File::open(cache_path)
            .with_context(|| format!("open {}", cache_path.display()))?,
    )?;
    let mut by_key: HashMap<(u32, i64, i64), &WinCache> = HashMap::with_capacity(cw.len());
    for w in &cw {
        by_key.insert((w.coin, i64_from_f64(w.d), i64_from_f64(w.src)), w);
    }
    let t_cache = t0.elapsed().as_secs_f64();
    for f in fills {
        let od = if fills.len() == 1 {
            out_dir.to_path_buf()
        } else {
            out_dir.join(
                f.file_stem()
                    .map_or_else(|| "fills".into(), |x| x.to_string_lossy().into_owned()),
            )
        };
        walk_one(
            f,
            &cells,
            &pols,
            lev,
            &by_key,
            cw.len(),
            t_cache,
            &od,
            threads,
            only,
            causal,
        )?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn walk_one(
    fills: &Path,
    cells: &[Cell],
    pols: &[Option<CoinPolicy>],
    lev: &CoinOpts,
    by_key: &HashMap<(u32, i64, i64), &WinCache>,
    n_cached: usize,
    t_cache: f64,
    out_dir: &Path,
    threads: usize,
    only: &[String],
    causal: &Causal,
) -> Result<()> {
    let t0 = Instant::now();
    let ff = read_fills(fills)?;
    let gated = pols.iter().any(Option::is_some);
    let need_q24 = pols.iter().flatten().any(|p| p.floor_q24 > 0.0);
    let lad = ff.lad()?;
    if cells.iter().any(|c| c.par[P_RWT] != 0.0)
        && lad.iter().zip(lad.iter().skip(1)).any(|(a, b)| a >= b)
    {
        bail!("the rung weights (P_RWT) need an ascending ladder: {lad:?}");
    }
    let knat = causal.natr_k.unwrap_or_else(|| natr_k(&ff));
    // a fills file of another order delay (`alpha-wickentry run --lat`) is walked with that delay
    let lat_ms = ff
        .meta
        .get("lat")
        .map_or(Ok(LAT), |v| v.parse::<i64>())
        .with_context(|| "meta lat")?;
    let maxm = lad.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let ms0 = ff.meta_f64("ms0")?;
    let ms1 = ff.meta_f64("ms1")?;
    let off = i64_from_f64(ff.meta_f64("off")?);
    let ns_series =
        usize_from_f64(((ms1 - ms0) / 1000.0).floor()) + 2 * usize::try_from(off).unwrap_or(0);
    let g = group(&ff);
    let mut coins: Vec<u32> = g
        .keys()
        .copied()
        .filter(|c| only.is_empty() || only.iter().any(|s| ff.syms.get(c).is_some_and(|x| x == s)))
        .collect();
    coins.sort_by_key(|c| {
        std::cmp::Reverse(
            g.get(c)
                .map_or(0, |m| m.values().map(Vec::len).sum::<usize>()),
        )
    });
    let q24s: HashMap<String, Vec<f64>> = if need_q24 {
        let dir = lev.watch.ok_or_else(|| {
            anyhow!("a coin cell has floor_q24 > 0: pass --watch <alpha-wickfit watch dir>")
        })?;
        let wanted: Vec<String> = coins
            .iter()
            .filter_map(|c| ff.syms.get(c).cloned())
            .collect();
        read_watch_q24(dir, &wanted)?
    } else {
        HashMap::new()
    };
    let t_read = t0.elapsed().as_secs_f64();
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<WalkOut>> = Mutex::new(Vec::new());
    let fail: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    let nwork = threads_of(threads, coins.len());
    std::thread::scope(|sc| {
        for _ in 0..nwork {
            sc.spawn(|| {
                let mut ser_u = vec![0.0f64; ns_series];
                let mut ser_s = vec![0.0f64; ns_series];
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&coin) = coins.get(i) else {
                        break;
                    };
                    if fail.lock().map(|f| f.is_some()).unwrap_or(true) {
                        break;
                    }
                    let r: Result<WalkOut> = (|| {
                        let wins = g
                            .get(&coin)
                            .ok_or_else(|| anyhow!("coin {coin} has no windows"))?;
                        let sym = ff
                            .syms
                            .get(&coin)
                            .ok_or_else(|| anyhow!("coin {coin} has no symbol"))?;
                        let mut preps = Vec::new();
                        for (&(d, src), rows) in wins {
                            let w = by_key.get(&(coin, d, src)).ok_or_else(|| {
                                anyhow!("{sym}: window D {d} src {src} is not in the cache")
                            })?;
                            let rr: Vec<&FillRow> =
                                rows.iter().filter_map(|&i| ff.rows.get(i)).collect();
                            let mut pr = prepare(w, &rr, &lad, maxm, knat)?;
                            pr.lat = lat_ms;
                            preps.push(pr);
                        }
                        let cap = wins
                            .values()
                            .next()
                            .and_then(|v| v.first())
                            .and_then(|&i| ff.rows.get(i))
                            .map_or(0.0, |r| r.cap);
                        let mut ext = WalkExt {
                            cut_cap: causal
                                .cut_caps
                                .as_ref()
                                .map(|m| m.get(sym).copied().unwrap_or(0.0)),
                            msgs: causal.exit_msgs,
                            ..WalkExt::default()
                        };
                        Ok(walk_coin_gate(
                            coin,
                            &preps,
                            cells,
                            pols,
                            q24s.get(sym.as_str()).map(Vec::as_slice),
                            cap,
                            ms0,
                            off,
                            ns_series,
                            &mut ser_u,
                            &mut ser_s,
                            &mut ext,
                        ))
                    })();
                    match r {
                        Ok(o) => results.lock().unwrap_or_else(|p| p.into_inner()).push(o),
                        Err(e) => *fail.lock().unwrap_or_else(|p| p.into_inner()) = Some(e),
                    }
                }
            });
        }
    });
    if let Some(e) = fail.into_inner().unwrap_or_else(|p| p.into_inner()) {
        return Err(e);
    }
    let mut rows = Vec::new();
    let mut m = Vec::new();
    let mut sz = Vec::new();
    let mut gate_rows = Vec::new();
    let mut block_rows = Vec::new();
    let mut pos_rows: Vec<Vec<f64>> = Vec::new();
    let mut msg_rows: Vec<(u32, u32, usize, u32, u32)> = Vec::new();
    for o in results.into_inner().unwrap_or_else(|p| p.into_inner()) {
        rows.extend(o.rows);
        m.extend(o.m);
        sz.extend(o.sz);
        gate_rows.extend(o.gate);
        block_rows.extend(o.blocks);
        pos_rows.extend(o.pos);
        msg_rows.extend(o.msgs);
    }
    let cmp = |a: &Vec<f64>, b: &Vec<f64>, n: usize| {
        a.iter()
            .zip(b)
            .take(n)
            .map(|(x, y)| x.total_cmp(y))
            .find(|o| o.is_ne())
            .unwrap_or(std::cmp::Ordering::Equal)
    };
    rows.sort_by(|a, b| cmp(a, b, 5));
    m.sort_by(|a, b| cmp(a, b, 2));
    fs::create_dir_all(out_dir)?;
    write_f64(&out_dir.join("rows.f64"), &rows)?;
    write_f64(&out_dir.join("m.f64"), &m)?;
    if !pos_rows.is_empty() {
        pos_rows.sort_by(|a, b| cmp(a, b, 5));
        write_f64(&out_dir.join("pos.f64"), &pos_rows)?;
    }
    if causal.exit_msgs {
        write_exit_msgs(out_dir, cells, &ff.syms, ms0, off, ns_series, &msg_rows)?;
    }
    if !sz.is_empty() {
        fs::write(out_dir.join("size.tsv"), size_table(cells, &sz))?;
        fs::write(out_dir.join("size-coin.tsv"), size_coin_table(cells, &sz))?;
    }
    if gated {
        gate_rows.sort_by(|a, b| cmp(a, b, 2));
        write_f64(&out_dir.join("gate.f64"), &gate_rows)?;
        block_rows.sort_by(|a, b| cmp(a, b, 2));
        write_f64(&out_dir.join("blocks.f64"), &block_rows)?;
    }
    fs::write(
        out_dir.join("cells.txt"),
        cells
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>()
            .join("\n")
            + "\n",
    )?;
    let wall = t0.elapsed().as_secs_f64();
    println!(
        "{{\"stage\":\"walk\",\"cells\":{},\"coins\":{},\"windows\":{},\"fill_rows\":{},\"threads\":{},\"read_s\":{:.2},\"walk_s\":{:.2},\"wall_s\":{:.2}}}",
        cells.len(),
        coins.len(),
        n_cached,
        rows.len(),
        nwork,
        t_read + t_cache,
        wall - t_read,
        wall + t_cache
    );
    Ok(())
}

/// `size-coin.tsv` (the critic's S8: the multiplier distribution per coin, read before any drawdown): per cell AND coin, the fills, mean / smallest / largest multiplier, the fills cut and the stacks cut.
fn size_coin_table(cells: &[Cell], sz: &[Vec<f64>]) -> String {
    let mut s = String::from(
        "cell\tcoin\tfills\tmean_size\tmin_size\tmax_size\tcut_fills\tcut_stacks\tdollar_seconds\n",
    );
    for r in sz {
        let g = |i: usize| r.get(i).copied().unwrap_or(0.0);
        let name = cells
            .get(usize_from_f64(g(0)))
            .map_or("?", |c| c.name.as_str());
        let mean = if g(2) > 0.0 { g(3) / g(2) } else { 0.0 };
        s.push_str(&format!(
            "{name}\t{}\t{}\t{mean:.6}\t{:.6}\t{:.6}\t{}\t{}\t{:.0}\n",
            g(1),
            g(2),
            g(4),
            g(5),
            g(6),
            g(8),
            g(9)
        ));
    }
    s
}

/// `size.tsv`: per cell with a size lever, over all coins: the fills, the mean size multiplier (exposure against the base's 1), the smallest and the largest multiplier, the fills cut, the mean cut fraction of the cut fills and the stacks cut.
fn size_table(cells: &[Cell], sz: &[Vec<f64>]) -> String {
    let mut s = String::from(
        "cell\tfills\tmean_size\tmin_size\tmax_size\tcut_fills\tmean_cut_fraction\tcut_stacks\tdollar_seconds\n",
    );
    for (ci, cell) in cells.iter().enumerate() {
        let (mut n, mut sm, mut lo, mut hi, mut nc, mut sc, mut ns, mut ds) = (
            0.0f64,
            0.0f64,
            f64::INFINITY,
            0.0f64,
            0.0f64,
            0.0f64,
            0.0f64,
            0.0f64,
        );
        let mut any = false;
        for r in sz
            .iter()
            .filter(|r| r.first().is_some_and(|&c| c == f64_from_usize(ci)))
        {
            let g = |i: usize| r.get(i).copied().unwrap_or(0.0);
            any = true;
            n += g(2);
            sm += g(3);
            if g(2) > 0.0 {
                lo = lo.min(g(4));
            }
            hi = hi.max(g(5));
            nc += g(6);
            sc += g(7);
            ns += g(8);
            ds += g(9);
        }
        if !any {
            continue;
        }
        let div = |a: f64, b: f64| if b > 0.0 { a / b } else { 0.0 };
        let lo = if lo.is_finite() { lo } else { 0.0 };
        s.push_str(&format!(
            "{}\t{}\t{:.6}\t{:.6}\t{:.6}\t{}\t{:.6}\t{}\t{:.0}\n",
            cell.name,
            n,
            div(sm, n),
            lo,
            hi,
            nc,
            div(sc, nc),
            ns,
            ds
        ));
    }
    s
}

/// The default tick store of the research.
pub fn default_root() -> PathBuf {
    PathBuf::from(super::tape::ROOT)
}
