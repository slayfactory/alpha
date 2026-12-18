//! The two drivers: `build_cache` (the tick store + the stored fills -> the per-window cache, once) and `walk` (the cache + the stored fills + the cells -> the exit rows and the drawdown rows of every cell).
//! Both split the coins over `threads` OS threads (a coin is the unit: its series of marks lives in one thread). The rows of the output are sorted by (cell, coin, D, ie): the run is deterministic whatever the thread count.

use super::cache::{self, WinCache};
use super::io::{read_cells, read_fills, write_f64, Cell, FillRow, FillsFile};
use super::kernel::{
    centre_tau, deepest_rung, grid_filter, stack_walk_sized, tick_round, Fill, Window, NPAR,
    P_NATRSZ, P_OFFD, P_RWT, P_SCUTR, STEP,
};
use super::mtm::mtm_add_sized;
use super::num::{f64_from_i64, f64_from_usize, i64_from_f64, usize_from_f64};
use super::tape::{tick_of, CoinTape};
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
    let t0 = Instant::now();
    let ff = read_fills(fills)?;
    let phase = i64_from_f64(ff.meta_f64("phase")?);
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
                match cache_coin(&ff, wins, coin, root, phase) {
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
        let (y, c, sg) = grid_filter(&sl.t, &p, w0, ns);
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
}

/// The constant `K` of the NATR size lever: a fill of NATR fraction `n` is sized `K / n`, with `K = N / sum(1 / n)` over the `N` fills of the file that have a NATR, so the file's total exposure (the sum of the multipliers) is the base's `N`; fills without a NATR keep the base size. 1.0 when no fill has one.
pub(super) fn natr_k(ff: &FillsFile) -> f64 {
    let (mut n, mut inv) = (0.0f64, 0.0f64);
    for r in &ff.rows {
        if r.natf.is_finite() && r.natf > 0.0 {
            n += 1.0;
            inv += 1.0 / r.natf;
        }
    }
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
    })
}

pub struct WalkOut {
    /// cell, coin, D, src, ie, then X (8)
    pub rows: Vec<Vec<f64>>,
    /// cell, coin, dd_mtm_usd, dd_real_usd, float_min_usd, n_marks, n_fills
    pub m: Vec<Vec<f64>>,
    /// The size levers of the cells that have one (`size.tsv`): cell, coin, fills, sum of the size multipliers, smallest, largest, fills cut, sum of the cut fractions of the cut fills
    pub sz: Vec<Vec<f64>>,
}

/// Walk the cells over the cached windows of one coin.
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
    let mut out = WalkOut {
        rows: Vec::new(),
        m: Vec::new(),
        sz: Vec::new(),
    };
    for (ci, cell) in cells.iter().enumerate() {
        let (mut lo, mut hi) = (usize::MAX, 0usize);
        let (mut nmarks, mut nfill) = (0usize, 0usize);
        let offd = cell.par[P_OFFD];
        let mut sst = [0.0f64, 0.0, f64::INFINITY, 0.0, 0.0, 0.0]; // size statistics: fills, sum m, min m, max m, fills cut, sum of the cut fractions
        let mut any_sized = false;
        let mut prev_off: Vec<f64> = Vec::new(); // the exit times of the stops that executed in the coin's earlier windows (ladder off for `offd` ms after each)
        for pr in preps {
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
                lat: LAT,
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
            let szin = size_mults(&cell.par, pr);
            let sized = szin.is_some() || cell.par[P_SCUTR] > 0.0;
            any_sized |= sized;
            let mut so: Vec<[f64; 4]> = if sized {
                vec![[1.0, -1.0, 1.0, 0.0]; nc]
            } else {
                Vec::new()
            };
            stack_walk_sized(
                &win,
                &pr.fills,
                natf,
                cap,
                &cell.par,
                Some(&pr.rg),
                &tin,
                &mut new_off,
                szin.as_deref(),
                &mut x,
                &mut so,
            );
            if offd > 0.0 {
                prev_off = tin;
                prev_off.extend(new_off);
            }
            // a fill that the ladder-off time drops never happens (its row starts with -1): it is no row of the cell
            let dropped = |r: &[f64; 8]| r[0] < 0.0;
            let kept: (Vec<Fill>, Vec<[f64; 8]>, Vec<[f64; 4]>);
            let (kf, kx, ks): (&[Fill], &[[f64; 8]], &[[f64; 4]]) = if offd == 0.0 {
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
            for z in ks {
                sst[0] += 1.0;
                sst[1] += z[0];
                sst[2] = sst[2].min(z[0]);
                sst[3] = sst[3].max(z[0]);
                if z[1] >= 0.0 {
                    sst[4] += 1.0;
                    sst[5] += 1.0 - z[2];
                }
            }
            let (nm, l, h) = mtm_add_sized(&w.t, &w.p, ms0, off, kf, kx, ks, ser_u, ser_s);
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
        out.m.push(vec![
            f64_from_usize(ci),
            f64::from(coin),
            best_m,
            best_r,
            minu,
            f64_from_usize(nmarks),
            f64_from_usize(nfill),
        ]);
        if any_sized {
            out.sz.push(vec![
                f64_from_usize(ci),
                f64::from(coin),
                sst[0],
                sst[1],
                if sst[0] > 0.0 { sst[2] } else { 0.0 },
                sst[3],
                sst[4],
                sst[5],
            ]);
        }
    }
    out
}

/// Walk all cells over the cached windows of a fills file; write `rows.f64`, `m.f64`, `cells.txt` to `out_dir`.
pub fn walk(
    fills: &Path,
    cache_path: &Path,
    cells_path: &Path,
    out_dir: &Path,
    threads: usize,
    only: &[String],
    only_cells: &[String],
) -> Result<()> {
    let t0 = Instant::now();
    let ff = read_fills(fills)?;
    let mut cells = read_cells(cells_path)?;
    if !only_cells.is_empty() {
        cells.retain(|c| only_cells.contains(&c.name));
    }
    if cells.is_empty() {
        bail!("no cells to walk");
    }
    let lad = ff.lad()?;
    if cells.iter().any(|c| c.par[P_RWT] != 0.0)
        && lad.iter().zip(lad.iter().skip(1)).any(|(a, b)| a >= b)
    {
        bail!("the rung weights (P_RWT) need an ascending ladder: {lad:?}");
    }
    let knat = natr_k(&ff);
    let maxm = lad.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let ms0 = ff.meta_f64("ms0")?;
    let ms1 = ff.meta_f64("ms1")?;
    let off = i64_from_f64(ff.meta_f64("off")?);
    let ns_series =
        usize_from_f64(((ms1 - ms0) / 1000.0).floor()) + 2 * usize::try_from(off).unwrap_or(0);
    let cw = cache::read_all(
        &mut fs::File::open(cache_path)
            .with_context(|| format!("open {}", cache_path.display()))?,
    )?;
    let mut by_key: HashMap<(u32, i64, i64), &WinCache> = HashMap::with_capacity(cw.len());
    for w in &cw {
        by_key.insert((w.coin, i64_from_f64(w.d), i64_from_f64(w.src)), w);
    }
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
                            preps.push(prepare(w, &rr, &lad, maxm, knat)?);
                        }
                        let cap = wins
                            .values()
                            .next()
                            .and_then(|v| v.first())
                            .and_then(|&i| ff.rows.get(i))
                            .map_or(0.0, |r| r.cap);
                        Ok(walk_coin(
                            coin, &preps, &cells, cap, ms0, off, ns_series, &mut ser_u, &mut ser_s,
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
    for o in results.into_inner().unwrap_or_else(|p| p.into_inner()) {
        rows.extend(o.rows);
        m.extend(o.m);
        sz.extend(o.sz);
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
    if !sz.is_empty() {
        fs::write(out_dir.join("size.tsv"), size_table(&cells, &sz))?;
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
        cw.len(),
        rows.len(),
        nwork,
        t_read,
        wall - t_read,
        wall
    );
    Ok(())
}

/// `size.tsv`: per cell with a size lever, over all coins: the fills, the mean size multiplier (exposure against the base's 1), the smallest and the largest multiplier, the fills cut and the mean cut fraction of the cut fills.
fn size_table(cells: &[Cell], sz: &[Vec<f64>]) -> String {
    let mut s =
        String::from("cell\tfills\tmean_size\tmin_size\tmax_size\tcut_fills\tmean_cut_fraction\n");
    for (ci, cell) in cells.iter().enumerate() {
        let (mut n, mut sm, mut lo, mut hi, mut nc, mut sc) =
            (0.0f64, 0.0f64, f64::INFINITY, 0.0f64, 0.0f64, 0.0f64);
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
        }
        if !any {
            continue;
        }
        let div = |a: f64, b: f64| if b > 0.0 { a / b } else { 0.0 };
        let lo = if lo.is_finite() { lo } else { 0.0 };
        s.push_str(&format!(
            "{}\t{}\t{:.6}\t{:.6}\t{:.6}\t{}\t{:.6}\n",
            cell.name,
            n,
            div(sm, n),
            lo,
            hi,
            nc,
            div(sc, nc)
        ));
    }
    s
}

/// The default tick store of the research.
pub fn default_root() -> PathBuf {
    PathBuf::from(super::tape::ROOT)
}
