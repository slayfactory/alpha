//! The two drivers: `build_cache` (the tick store + the stored fills -> the per-window cache, once) and `walk` (the cache + the stored fills + the cells -> the exit rows and the drawdown rows of every cell).
//! Both split the coins over `threads` OS threads (a coin is the unit: its series of marks lives in one thread). The rows of the output are sorted by (cell, coin, D, ie): the run is deterministic whatever the thread count.

use super::cache::{self, WinCache};
use super::io::{read_cells, read_fills, write_f64, Cell, FillRow, FillsFile};
use super::kernel::{
    centre_tau, deepest_rung, grid_filter, stack_walk_off, tick_round, Fill, Window, P_OFFD, STEP,
};
use super::mtm::mtm_add;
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
            .entry((r.d as i64, r.src as i64))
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
    let phase = ff.meta_f64("phase")? as i64;
    let g = group(&ff);
    let mut coins: Vec<u32> = g
        .keys()
        .copied()
        .filter(|c| only.is_empty() || only.iter().any(|s| ff.syms.get(c).is_some_and(|x| x == s)))
        .collect();
    coins.sort_by_key(|c| std::cmp::Reverse(g[c].len()));
    let nwin: usize = coins.iter().map(|c| g[c].len()).sum();
    let tmp = out.with_extension("bin.tmp");
    let mut file = std::io::BufWriter::new(
        fs::File::create(&tmp).with_context(|| format!("create {}", tmp.display()))?,
    );
    cache::write_header(&mut file, nwin as u32)?;
    let sink = Mutex::new(file);
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    let fail: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    std::thread::scope(|sc| {
        for _ in 0..threads_of(threads, coins.len()) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= coins.len() || fail.lock().map(|f| f.is_some()).unwrap_or(true) {
                    break;
                }
                let coin = coins[i];
                match cache_coin(&ff, &g[&coin], coin, root, phase) {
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
                            "cache {k} / {} {}: windows {}, {:.0} s",
                            coins.len(),
                            ff.syms[&coin],
                            g[&coin].len(),
                            t0.elapsed().as_secs_f64()
                        );
                    }
                    Err(e) => {
                        *fail.lock().unwrap_or_else(|p| p.into_inner()) =
                            Some(e.context(format!("coin {}", ff.syms[&coin])))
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
    let sym = &ff.syms[&coin];
    let mut tape = CoinTape::new(root, sym);
    let mut buf = Vec::new();
    for (&(d, src), rows) in wins {
        let wend = ff.rows[rows[0]].wend as i64;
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
        let ns = ((sl.t[n - 1] - w0).div_euclid(STEP) + 1) as usize;
        let p: Vec<f64> = sl.pe8.iter().map(|&v| v as f64 / 1e8).collect();
        let i0 = sl.t.partition_point(|&v| v < d);
        let tick = tick_of(&sl.pe8[i0..]);
        let (y, c, sg) = grid_filter(&sl.t, &p, w0, ns);
        let k0 = rows.iter().map(|&i| ff.rows[i].ie).min().unwrap_or(0);
        if k0 >= n {
            bail!("{sym} window D {d}: first fill index {k0} is outside the slice of {n} prints");
        }
        let wc = WinCache {
            coin,
            d: d as f64,
            wend: wend as f64,
            src: src as f64,
            w0,
            tick,
            k0,
            t: sl.t[k0..].to_vec(),
            p: p[k0..].to_vec(),
            y,
            c,
            sg,
        };
        wc.encode(&mut buf);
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
}

pub(super) fn prepare<'a>(w: &'a WinCache, rows: &[&FillRow], lad: &[f64], maxm: f64) -> Result<Prep<'a>> {
    let mut rs: Vec<&FillRow> = rows.to_vec();
    rs.sort_by_key(|r| r.ie); // stable
    let tick = w.tick;
    let mut fills = Vec::with_capacity(rs.len());
    let mut natf = Vec::with_capacity(rs.len());
    let mut rg = Vec::with_capacity(rs.len());
    let mut ie_abs = Vec::with_capacity(rs.len());
    for r in rs {
        if r.ie < w.k0 {
            bail!("fill index {} before the cached tail {}", r.ie, w.k0);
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
            .get(r.rung as usize)
            .ok_or_else(|| anyhow!("rung {} outside the ladder", r.rung))?;
        let (deep, dd) = deepest_rung(jr, maxm, r.sd, r.level, r.unit, r.centre, tick);
        rg.push([deep, dd]);
        ie_abs.push(r.ie as f64);
    }
    Ok(Prep {
        w,
        fills,
        natf,
        rg,
        ie_abs,
        src: rows.first().map_or(0.0, |r| r.src),
    })
}

pub struct WalkOut {
    /// cell, coin, D, src, ie, then X (8)
    pub rows: Vec<Vec<f64>>,
    /// cell, coin, dd_mtm_usd, dd_real_usd, float_min_usd, n_marks, n_fills
    pub m: Vec<Vec<f64>>,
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
    };
    for (ci, cell) in cells.iter().enumerate() {
        let (mut lo, mut hi) = (usize::MAX, 0usize);
        let (mut nmarks, mut nfill) = (0usize, 0usize);
        let offd = cell.par[P_OFFD];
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
            stack_walk_off(
                &win,
                &pr.fills,
                natf,
                cap,
                &cell.par,
                Some(&pr.rg),
                &tin,
                &mut new_off,
                &mut x,
            );
            if offd > 0.0 {
                prev_off = tin;
                prev_off.extend(new_off);
            }
            // a fill that the ladder-off time drops never happens: it is no row of the cell
            let keep: Vec<usize> = (0..nc).filter(|&i| x[i][0] >= 0.0).collect();
            let ie: Vec<usize> = keep.iter().map(|&i| pr.fills[i].ie).collect();
            let kx: Vec<usize> = keep.iter().map(|&i| x[i][0] as usize).collect();
            let sd: Vec<f64> = keep.iter().map(|&i| pr.fills[i].sd).collect();
            let pin: Vec<f64> = keep.iter().map(|&i| pr.fills[i].ep).collect();
            let net: Vec<f64> = keep.iter().map(|&i| x[i][4]).collect();
            let (nm, l, h) = mtm_add(
                &w.t, &w.p, ms0, off, &ie, &kx, &sd, &pin, &net, ser_u, ser_s,
            );
            nmarks += nm;
            nfill += keep.len();
            lo = lo.min(l);
            hi = hi.max(h);
            for &i in &keep {
                let r = &x[i];
                let mut row = Vec::with_capacity(13);
                row.extend_from_slice(&[ci as f64, f64::from(coin), w.d, pr.src, pr.ie_abs[i]]);
                row.extend_from_slice(r);
                row[5] += w.k0 as f64;
                out.rows.push(row);
            }
        }
        // the drawdowns of the coin's series (the untouched seconds are zero: the running state is unchanged outside [lo, hi], one more step closes the series)
        let (mut cs, mut peak_m, mut best_m, mut peak_r, mut best_r, mut minu) =
            (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
        if lo <= hi {
            debug_assert!(hi + 1 < ns_series);
            for i in lo..=hi + 1 {
                cs += ser_s[i];
                let v = cs + ser_u[i];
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
                if ser_u[i] < minu {
                    minu = ser_u[i];
                }
            }
            ser_u[lo..=hi + 1].fill(0.0);
            ser_s[lo..=hi + 1].fill(0.0);
        }
        out.m.push(vec![
            ci as f64,
            f64::from(coin),
            best_m,
            best_r,
            minu,
            nmarks as f64,
            nfill as f64,
        ]);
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
    let maxm = lad.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let ms0 = ff.meta_f64("ms0")?;
    let ms1 = ff.meta_f64("ms1")?;
    let off = ff.meta_f64("off")? as i64;
    let ns_series = ((ms1 - ms0) / 1000.0).floor() as usize + 2 * off as usize;
    let cw = cache::read_all(
        &mut fs::File::open(cache_path)
            .with_context(|| format!("open {}", cache_path.display()))?,
    )?;
    let mut by_key: HashMap<(u32, i64, i64), &WinCache> = HashMap::with_capacity(cw.len());
    for w in &cw {
        by_key.insert((w.coin, w.d as i64, w.src as i64), w);
    }
    let g = group(&ff);
    let mut coins: Vec<u32> = g
        .keys()
        .copied()
        .filter(|c| only.is_empty() || only.iter().any(|s| ff.syms.get(c).is_some_and(|x| x == s)))
        .collect();
    coins.sort_by_key(|c| std::cmp::Reverse(g[c].values().map(Vec::len).sum::<usize>()));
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
                    if i >= coins.len() || fail.lock().map(|f| f.is_some()).unwrap_or(true) {
                        break;
                    }
                    let coin = coins[i];
                    let r: Result<WalkOut> = (|| {
                        let mut preps = Vec::new();
                        for (&(d, src), rows) in &g[&coin] {
                            let w = by_key.get(&(coin, d, src)).ok_or_else(|| {
                                anyhow!(
                                    "{}: window D {d} src {src} is not in the cache",
                                    ff.syms[&coin]
                                )
                            })?;
                            let rr: Vec<&FillRow> = rows.iter().map(|&i| &ff.rows[i]).collect();
                            preps.push(prepare(w, &rr, &lad, maxm)?);
                        }
                        let cap = ff.rows[g[&coin].values().next().map_or(0, |v| v[0])].cap;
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
    for o in results.into_inner().unwrap_or_else(|p| p.into_inner()) {
        rows.extend(o.rows);
        m.extend(o.m);
    }
    let cmp = |a: &Vec<f64>, b: &Vec<f64>, n: usize| {
        a[..n]
            .iter()
            .zip(&b[..n])
            .map(|(x, y)| x.total_cmp(y))
            .find(|o| o.is_ne())
            .unwrap_or(std::cmp::Ordering::Equal)
    };
    rows.sort_by(|a, b| cmp(a, b, 5));
    m.sort_by(|a, b| cmp(a, b, 2));
    fs::create_dir_all(out_dir)?;
    write_f64(&out_dir.join("rows.f64"), &rows)?;
    write_f64(&out_dir.join("m.f64"), &m)?;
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

/// The default tick store of the research.
pub fn default_root() -> PathBuf {
    PathBuf::from(super::tape::ROOT)
}
