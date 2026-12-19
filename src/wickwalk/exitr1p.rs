//! TK-1125 exit T1, critic F4 (c) (`alpha-wick exitr1p`, decision В-345): the R1′ control (the touched positions exit at the live centre, the order placed `d` ms after the base exit, `d` drawn from T1's own extensions) read on the RAW
//! tick store. The cache holds prints only inside the windows, so a touched position whose delayed centre exit does not come inside its base window is carried over the later windows at the centre alone on the cache
//! (booked at the next window's price when the centre moves across a gap), and the T1 side of the comparison was already read on the tape (`exittape`). This module walks the same carried R1′ legs on the continuous tape and redraws
//! the R1′ distribution with the very draws of `exitt1` (the same seed per (part, margin, coin), the same pool, the same one splitmix per position per draw): only the table entries of the carried legs change.
//!
//! Checks printed with the result: the draws of the cache tables rebuilt here equal the stored `r1p_mean / p5 / p95` of `exitt1.csv` and `z` / `bar` of the cache (a reproduction of the stored run); the table entries of the positions
//! that are NOT carried (the exit inside the base window) are not read again (the raw walk of the 590 control rows of `exittape` reproduced the cache to 0.00 `$`).

use super::cache::read_all;
use super::exitarith::T1_M;
use super::exitaudit::{build_part, parse_eps, parse_fills, Tsv};
use super::exitcarry::{r1p_draw, r1p_prepare, r1p_table_on, splitmix, R1p, Tape, Touched};
use super::exitt1::{carry_all, dist, label_of, z_and_bar, WinIx, N_DRAWS, SEED};
use super::exittape::{phase_of, read_span};
use super::io::read_fills;
use super::kernel::{grid_filter, STEP};
use super::num::{f64_from_i64, f64_from_usize, i64_from_f64, usize_from_f64};
use super::run::WARM;
use super::tape::DAY_MS;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// One touched position of one (part, margin).
struct Item {
    cell: usize,
    sym: String,
    sd: f64,
    avg_in: f64,
    n_fills: usize,
    t_close: i64,
    tick: f64,
    base_usd: f64,
    /// per sorted delay: the cache's exit lies beyond the base window or never comes (the carried leg)
    beyond: Vec<bool>,
    /// per sorted delay: the `$` on the raw tape (the carried positions only)
    tape: Option<Vec<f64>>,
    /// epoch days without a file inside the walked span
    missing: usize,
}

/// The touched positions of one coin of one (part, margin): the draws walk them in this order with one rng.
struct Group {
    rng: u64,
    items: Vec<usize>,
    pre: R1p,
}

/// One (part, margin).
struct Cell {
    label: String,
    choice: String,
    mi: usize,
    m: i64,
    ms1: i64,
    phase: i64,
    sorted: Vec<i64>,
    groups: Vec<Group>,
    n_touched: usize,
    /// the draws of the stock `r1p_draw` on the cache tables (the stored run, rebuilt)
    stock: Vec<f64>,
}

/// One R1′ draw over the positions of ONE coin on the given tables (the formula of `exitcarry::r1p_draw`, tables given per position).
pub fn draw_tables(base: &[f64], ranks: &[usize], tabs: &[&[f64]], rng: &mut u64) -> f64 {
    if ranks.is_empty() {
        return 0.0;
    }
    let m = u64::try_from(ranks.len()).unwrap_or(1);
    base.iter()
        .zip(tabs)
        .map(|(b, tab)| {
            let r = usize::try_from(splitmix(rng) % m)
                .ok()
                .and_then(|i| ranks.get(i))
                .and_then(|&r| tab.get(r))
                .copied()
                .unwrap_or(f64::NAN);
            r - b
        })
        .sum()
}

/// The rng state of a coin group, as `exitt1` seeds it.
pub fn group_rng(label: &str, j: usize, ci: usize) -> u64 {
    let mut rng = SEED
        ^ (u64::try_from(j).unwrap_or(0) + 1).wrapping_mul(0xD1B5_4A32_D192_ED03)
        ^ (u64::try_from(ci).unwrap_or(0) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for b in label.bytes() {
        rng = rng.wrapping_mul(31).wrapping_add(u64::from(b));
    }
    let _ = splitmix(&mut rng);
    rng
}

/// The cells and items of the parts: the R1′ set-up of `exitt1`, repeated with the tables kept.
fn build(
    parts: &[(String, String, String, String)],
    cell: &str,
    ms: &[i64],
) -> Result<(Vec<Cell>, Vec<Item>)> {
    let mut ks: Vec<usize> = Vec::new();
    for m in ms {
        ks.push(
            T1_M.iter()
                .position(|x| x.to_bits() == f64_from_i64(*m).to_bits())
                .ok_or_else(|| anyhow!("margin {m}: only {T1_M:?} are in the spec"))?,
        );
    }
    let (mut cells, mut items) = (Vec::new(), Vec::new());
    for (label, fills, cache, eq) in parts {
        let (_, choice) = label
            .split_once('-')
            .ok_or_else(|| anyhow!("part label {label}: <month>-<choice>"))?;
        let ff = read_fills(Path::new(fills))?;
        let ms1 = i64_from_f64(ff.meta_f64("ms1")?);
        let phase = phase_of(label)?;
        let coin_of: HashMap<String, u32> = ff.syms.iter().map(|(c, s)| (s.clone(), *c)).collect();
        let eqd = Path::new(eq);
        let rd = |name: &str| -> Result<(Vec<_>, Vec<_>)> {
            let eps = parse_eps(&Tsv::parse(&fs::read_to_string(
                eqd.join(format!("episodes-{name}.tsv")),
            )?)?)?;
            let fl = parse_fills(&Tsv::parse(&fs::read_to_string(
                eqd.join(format!("fills-{name}.tsv")),
            )?)?)?;
            Ok((eps, fl))
        };
        let (eps, base_fl) = rd(cell)?;
        let mut f = fs::File::open(cache).with_context(|| format!("open {cache}"))?;
        let wins = read_all(&mut f)?;
        let pos = build_part(label, &eps, &base_fl, &wins, &coin_of)?.pos;
        let ix = WinIx::new(&wins);
        for (j, (m, k)) in ms.iter().zip(&ks).enumerate() {
            let mf = f64_from_i64(*m);
            let (eps1, fl1) = rd(&format!("{cell}-t1m{m}"))?;
            let forced = carry_all(&eps1, &fl1, mf, &ix, &coin_of)?;
            let touched: Vec<_> = pos
                .iter()
                .filter(|p| p.t1.get(*k).is_some_and(|r| r.touched))
                .collect();
            let fmap: HashMap<(&str, i64), _> =
                forced.iter().map(|x| ((x.sym.as_str(), x.d), x)).collect();
            let mut pool = Vec::<i64>::new();
            for p in &touched {
                let Some(r) = p.t1.get(*k) else { continue };
                pool.push(match r.ret_ms {
                    Some(v) => v,
                    None => match fmap.get(&(p.sym.as_str(), p.d)) {
                        Some(x) => (x.cr.t_end - p.t_close).max(0),
                        None => r.forced_ms,
                    },
                });
            }
            let mut sorted = pool.clone();
            sorted.sort_unstable();
            let mut by_coin: BTreeMap<&str, Vec<_>> = BTreeMap::new();
            for p in &touched {
                by_coin.entry(p.sym.as_str()).or_default().push(*p);
            }
            let ci_cell = cells.len();
            let mut stock = vec![0.0f64; N_DRAWS];
            let mut groups = Vec::new();
            for (ci, (sym, ps)) in by_coin.iter().enumerate() {
                let Some(&coin) = coin_of.get(*sym) else {
                    continue;
                };
                let mut ts: Vec<Touched> = Vec::new();
                for p in ps {
                    let Some(w) = ix.get(coin, p.d) else {
                        continue;
                    };
                    let later: Vec<Tape> =
                        ix.later(coin, w.w0).iter().map(|x| Tape::of(x)).collect();
                    ts.push(Touched {
                        sd: p.sd,
                        avg_in: p.avg_in,
                        n_fills: p.n_fills,
                        t_close: p.t_close,
                        base_usd: p.usd,
                        win: w,
                        later,
                    });
                }
                let rng = group_rng(label, j, ci);
                let pre = r1p_prepare(&ts, &pool);
                let mut ids = Vec::new();
                for t in &ts {
                    let mut ws: Vec<Tape> = Vec::with_capacity(1 + t.later.len());
                    ws.push(Tape::of(t.win));
                    ws.extend(t.later.iter().copied());
                    let beyond: Vec<bool> = r1p_table_on(
                        &ws, t.sd, t.avg_in, t.n_fills, t.t_close, t.win.tick, &sorted,
                    )
                    .into_iter()
                    .map(|x| x.1)
                    .collect();
                    ids.push(items.len());
                    items.push(Item {
                        cell: ci_cell,
                        sym: (*sym).to_string(),
                        sd: t.sd,
                        avg_in: t.avg_in,
                        n_fills: t.n_fills,
                        t_close: t.t_close,
                        tick: t.win.tick,
                        base_usd: t.base_usd,
                        beyond,
                        tape: None,
                        missing: 0,
                    });
                }
                let mut r = rng;
                for slot in &mut stock {
                    *slot += r1p_draw(&ts, &pre, &mut r);
                }
                groups.push(Group {
                    rng,
                    items: ids,
                    pre,
                });
            }
            cells.push(Cell {
                label: label.clone(),
                choice: choice.to_string(),
                mi: j,
                m: *m,
                ms1,
                phase,
                sorted,
                groups,
                n_touched: touched.len(),
                stock,
            });
        }
    }
    Ok((cells, items))
}

/// One coin and month: read the raw tape once, run the live centre per phase, walk the carried legs of every listed item.
fn tape_job(
    ids: &[usize],
    items: &[Item],
    cells: &[Cell],
    root: &Path,
) -> Vec<(usize, Vec<f64>, usize)> {
    let Some(first) = ids.first().and_then(|&i| items.get(i)) else {
        return Vec::new();
    };
    let Some(c0) = cells.get(first.cell) else {
        return Vec::new();
    };
    let ms1 = c0.ms1;
    let lo = ids
        .iter()
        .filter_map(|&i| items.get(i))
        .map(|x| x.t_close)
        .min()
        .unwrap_or(0);
    let a = lo - WARM;
    let (t, p, missing) = read_span(root, &first.sym, a, ms1);
    let mut grids: BTreeMap<i64, (i64, Vec<f64>)> = BTreeMap::new();
    for &i in ids {
        let Some(c) = items.get(i).and_then(|x| cells.get(x.cell)) else {
            continue;
        };
        grids.entry(c.phase).or_insert_with(|| {
            let w0 = a.div_euclid(STEP) * STEP + c.phase;
            let ns = usize_from_f64(f64_from_i64((ms1 - w0).div_euclid(STEP) + 1));
            let (_, cg, _) = grid_filter(&t, &p, w0, ns);
            (w0, cg)
        });
    }
    let mut out = Vec::new();
    for &i in ids {
        let Some(it) = items.get(i) else { continue };
        let Some(c) = cells.get(it.cell) else {
            continue;
        };
        let Some((w0, cg)) = grids.get(&c.phase) else {
            continue;
        };
        let j0 = t.partition_point(|&x| x < it.t_close);
        let (Some(ts), Some(ps)) = (t.get(j0..), p.get(j0..)) else {
            continue;
        };
        if ts.is_empty() {
            continue;
        }
        let tp = Tape {
            t: ts,
            p: ps,
            c: cg,
            w0: *w0,
        };
        let tab: Vec<f64> = r1p_table_on(
            &[tp],
            it.sd,
            it.avg_in,
            it.n_fills,
            it.t_close,
            it.tick,
            &c.sorted,
        )
        .into_iter()
        .map(|x| x.0)
        .collect();
        let d0 = it.t_close.div_euclid(DAY_MS);
        let d1 = (ms1 - 1).div_euclid(DAY_MS);
        let miss = missing.iter().filter(|&&d| d >= d0 && d <= d1).count();
        out.push((i, tab, miss));
    }
    out
}

/// Walk the carried legs on the raw tape, one job per coin and month, on `threads` threads.
fn read_items(items: &mut [Item], cells: &[Cell], root: &Path, threads: usize) {
    let mut by: BTreeMap<(String, i64), Vec<usize>> = BTreeMap::new();
    for (i, it) in items.iter().enumerate() {
        if it.beyond.iter().any(|b| *b) {
            if let Some(c) = cells.get(it.cell) {
                by.entry((it.sym.clone(), c.ms1)).or_default().push(i);
            }
        }
    }
    let jobs: Vec<Vec<usize>> = by.into_values().collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Vec<f64>, usize)>> = Mutex::new(Vec::new());
    let shared: &[Item] = items;
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some(ids) = jobs.get(k) else { break };
                let res = tape_job(ids, shared, cells, root);
                if let Ok(mut g) = done.lock() {
                    g.extend(res);
                }
            });
        }
    });
    for (i, tab, miss) in done.into_inner().unwrap_or_default() {
        if let Some(it) = items.get_mut(i) {
            it.tape = Some(tab);
            it.missing = miss;
        }
    }
}

pub(super) fn load_csv(path: &Path) -> Result<Vec<HashMap<String, String>>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text.lines().filter(|l| !l.is_empty());
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("empty table {}", path.display()))?
        .split(['\t', ','])
        .collect();
    Ok(lines
        .map(|l| {
            head.iter()
                .zip(l.split(['\t', ',']))
                .map(|(h, v)| ((*h).to_string(), v.trim_start_matches('+').to_string()))
                .collect()
        })
        .collect())
}

pub(super) fn num(r: &HashMap<String, String>, k: &str) -> f64 {
    r.get(k)
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(f64::NAN)
}

/// The reader: parts as `LABEL=FILLS:CACHE:EQUITYDIR`, the T1 margins, the tick store, the stored `exitt1.csv` (the cache's change, z, bar, R1′ mean) and `exittape-sums.tsv` (T1's change on the tape); writes `exitr1p-parts.tsv`,
/// `exitr1p-carried.tsv`, `exitr1p-z.tsv` and `exitr1p-check.txt` in `out`.
#[allow(clippy::too_many_arguments)]
pub fn run_exitr1p(
    parts: &[(String, String, String, String)],
    cell: &str,
    ms: &[i64],
    root: &Path,
    threads: usize,
    t1_csv: &Path,
    tape_sums: &Path,
    out: &Path,
) -> Result<()> {
    fs::create_dir_all(out)?;
    let (cells, mut items) = build(parts, cell, ms)?;
    if cells.is_empty() {
        bail!("no part");
    }
    read_items(&mut items, &cells, root, threads);
    let stored: HashMap<(String, i64), HashMap<String, String>> = load_csv(t1_csv)?
        .into_iter()
        .map(|r| {
            (
                (
                    r.get("part").cloned().unwrap_or_default(),
                    i64_from_f64(num(&r, "m")),
                ),
                r,
            )
        })
        .collect();
    let tape_chg: HashMap<(String, i64), f64> = load_csv(tape_sums)?
        .into_iter()
        .map(|r| {
            (
                (
                    r.get("part").cloned().unwrap_or_default(),
                    i64_from_f64(num(&r, "m")),
                ),
                num(&r, "change_tape"),
            )
        })
        .collect();
    // draws per cell: the stock (stored run), the same on the rebuilt tables, the raw-tape tables
    let mut mine: Vec<Vec<f64>> = Vec::new();
    let mut tape: Vec<Vec<f64>> = Vec::new();
    for c in &cells {
        let (mut dm, mut dt) = (vec![0.0f64; N_DRAWS], vec![0.0f64; N_DRAWS]);
        for g in &c.groups {
            let base: Vec<f64> = g
                .items
                .iter()
                .filter_map(|&i| items.get(i))
                .map(|x| x.base_usd)
                .collect();
            let cache_tabs: Vec<&[f64]> = g.pre.tables.iter().map(Vec::as_slice).collect();
            let tape_tabs: Vec<&[f64]> = g
                .items
                .iter()
                .zip(&cache_tabs)
                .map(|(&i, &ct)| items.get(i).and_then(|x| x.tape.as_deref()).unwrap_or(ct))
                .collect();
            let (mut r1, mut r2) = (g.rng, g.rng);
            for (a, b) in dm.iter_mut().zip(dt.iter_mut()) {
                *a += draw_tables(&base, &g.pre.ranks, &cache_tabs, &mut r1);
                *b += draw_tables(&base, &g.pre.ranks, &tape_tabs, &mut r2);
            }
        }
        mine.push(dm);
        tape.push(dt);
    }
    // per part and margin
    let mut parts_tsv = String::from("part\tm\ttouched\tcarried_positions\tcarried_entries_share\tpositions_changed_over_0.5\tmissing_day_items\tstock_mean\tstock_p5\tstock_p95\tstored_mean\tmax_abs_draw_diff_rebuilt_vs_stock\ttape_mean\ttape_sd\ttape_p5\ttape_p95\n");
    let mut carried_tsv = String::from("part\tm\tsym\tside\tlots\tt_close\tpool\tcarried_entries\tcache_mean_carried\ttape_mean_carried\ttape_min_carried\tentries_changed_over_0.5\tmissing_days\n");
    let mut check = String::new();
    let mut worst_mean = 0.0f64;
    let mut worst_draw = 0.0f64;
    for (ci, c) in cells.iter().enumerate() {
        let its: Vec<&Item> = c
            .groups
            .iter()
            .flat_map(|g| g.items.iter())
            .filter_map(|&i| items.get(i))
            .collect();
        let n_carried = its.iter().filter(|x| x.beyond.iter().any(|b| *b)).count();
        let (n_ent, n_bey) = its.iter().fold((0usize, 0usize), |a, x| {
            (
                a.0 + x.beyond.len(),
                a.1 + x.beyond.iter().filter(|b| **b).count(),
            )
        });
        let mut changed = 0usize;
        let mut miss_items = 0usize;
        for g in &c.groups {
            for (k, &i) in g.items.iter().enumerate() {
                let Some(it) = items.get(i) else { continue };
                let (Some(tab), Some(ct)) = (it.tape.as_ref(), g.pre.tables.get(k)) else {
                    continue;
                };
                let idx: Vec<usize> = it
                    .beyond
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| **b)
                    .map(|(r, _)| r)
                    .collect();
                let nb = idx.len();
                let pick = |v: &Vec<f64>| -> Vec<f64> {
                    idx.iter().filter_map(|&r| v.get(r).copied()).collect()
                };
                let (cv, tv) = (pick(ct), pick(tab));
                let mean = |v: &[f64]| v.iter().sum::<f64>() / f64_from_usize(v.len().max(1));
                let ch = cv
                    .iter()
                    .zip(&tv)
                    .filter(|(a, b)| (**a - **b).abs() > 0.5)
                    .count();
                changed += usize::from(ch > 0);
                miss_items += usize::from(it.missing > 0);
                let _ = writeln!(
                    carried_tsv,
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{nb}\t{:.2}\t{:.2}\t{:.2}\t{ch}\t{}",
                    c.label,
                    c.m,
                    it.sym,
                    if it.sd > 0.0 { "long" } else { "short" },
                    it.n_fills,
                    it.t_close,
                    c.sorted.len(),
                    mean(&cv),
                    mean(&tv),
                    tv.iter().copied().fold(f64::INFINITY, f64::min),
                    it.missing
                );
            }
        }
        let (sm, _, s5, s95) = dist(&c.stock);
        let (tm, tsd, t5, t95) = dist(tape.get(ci).map_or(&[][..], Vec::as_slice));
        let sm_stored = stored
            .get(&(c.label.clone(), c.m))
            .map_or(f64::NAN, |r| num(r, "r1p_mean"));
        worst_mean = worst_mean.max((sm - sm_stored).abs());
        let dd = c
            .stock
            .iter()
            .zip(mine.get(ci).map_or(&[][..], Vec::as_slice))
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f64, f64::max);
        worst_draw = worst_draw.max(dd);
        let _ = writeln!(
            parts_tsv,
            "{}\t{}\t{}\t{}\t{:.3}\t{changed}\t{miss_items}\t{sm:.4}\t{s5:.4}\t{s95:.4}\t{sm_stored:.4}\t{dd:.6}\t{tm:.4}\t{tsd:.2}\t{t5:.4}\t{t95:.4}",
            c.label,
            c.m,
            c.n_touched,
            n_carried,
            f64_from_usize(n_bey) / f64_from_usize(n_ent.max(1)),
        );
    }
    let _ = writeln!(
        check,
        "cells {} (parts {}, margins {ms:?}); touched positions {}; positions with a carried R1′ leg {}; of them read on the raw tape {}",
        cells.len(),
        parts.len(),
        items.len(),
        items.iter().filter(|x| x.beyond.iter().any(|b| *b)).count(),
        items.iter().filter(|x| x.tape.is_some()).count(),
    );
    let _ = writeln!(
        check,
        "the stock draws rebuilt: max |mean − stored r1p_mean| over the cells {worst_mean:.4} `$` (the stored table is rounded to 4 decimals); max |draw (rebuilt tables) − draw (stock r1p_draw)| {worst_draw:.6} `$`"
    );
    let _ = writeln!(
        check,
        "carried positions with no raw print after t_close (cache table kept): {}; items with a missing day file inside the span: {}",
        items
            .iter()
            .filter(|x| x.beyond.iter().any(|b| *b) && x.tape.is_none())
            .count(),
        items.iter().filter(|x| x.missing > 0).count()
    );
    // z per choice and margin: pooled over the months, the draws added draw by draw
    let choices: BTreeSet<&str> = cells.iter().map(|c| c.choice.as_str()).collect();
    let stock_s: Vec<&[f64]> = cells.iter().map(|c| c.stock.as_slice()).collect();
    let tape_s: Vec<&[f64]> = tape.iter().map(Vec::as_slice).collect();
    let mut z_tsv = String::from("choice\tm\tt1_cache\tt1_tape\tr1p_cache_mean\tr1p_tape_mean\tr1p_cache_sd\tr1p_tape_sd\tz_cache\tbar_cache\tstored_z\tstored_bar\tz_t1tape_r1pcache\tz_t1tape_r1ptape\tbar_tape\tlow_bar_tape\tabove_cache\tabove_t1tape_r1pcache\tabove_t1tape_r1ptape\tneeds_factor\tboth_months_positive_tape\n");
    let mut lab = String::new();
    let mut count = vec![(0usize, 0usize, 0usize, 0usize, 0usize, 0usize); ms.len()];
    let (mut worst_z, mut worst_bar) = (0.0f64, 0.0f64);
    for ch in &choices {
        let mine_c: Vec<(usize, &Cell)> = cells
            .iter()
            .enumerate()
            .filter(|(_, c)| c.choice == *ch)
            .collect();
        let pool = |src: &[&[f64]], mi: usize| -> Vec<f64> {
            let mut v = vec![0.0f64; N_DRAWS];
            for (ci, _) in mine_c.iter().filter(|(_, c)| c.mi == mi) {
                for (a, b) in v.iter_mut().zip(src.get(*ci).copied().unwrap_or(&[])) {
                    *a += b;
                }
            }
            v
        };
        let real = |f: &dyn Fn(&Cell) -> f64, mi: usize| -> f64 {
            mine_c
                .iter()
                .filter(|(_, c)| c.mi == mi)
                .map(|(_, c)| f(c))
                .sum()
        };
        let t1c = |c: &Cell| {
            stored
                .get(&(c.label.clone(), c.m))
                .map_or(f64::NAN, |r| num(r, "change_usd"))
        };
        let t1t = |c: &Cell| {
            tape_chg
                .get(&(c.label.clone(), c.m))
                .copied()
                .unwrap_or(f64::NAN)
        };
        let reals_c: Vec<f64> = (0..ms.len()).map(|mi| real(&t1c, mi)).collect();
        let reals_t: Vec<f64> = (0..ms.len()).map(|mi| real(&t1t, mi)).collect();
        let d_cache: Vec<Vec<f64>> = (0..ms.len()).map(|mi| pool(&stock_s, mi)).collect();
        let d_tape: Vec<Vec<f64>> = (0..ms.len()).map(|mi| pool(&tape_s, mi)).collect();
        let (zc, hic, _) = z_and_bar(&reals_c, &d_cache);
        let (ztc, _, _) = z_and_bar(&reals_t, &d_cache);
        let (ztt, hit, lot) = z_and_bar(&reals_t, &d_tape);
        for (mi, m) in ms.iter().enumerate() {
            let g = |v: &[f64]| v.get(mi).copied().unwrap_or(f64::NAN);
            let (st_z, st_bar) = mine_c
                .iter()
                .find(|(_, c)| c.mi == mi)
                .and_then(|(_, c)| stored.get(&(c.label.clone(), c.m)))
                .map_or((f64::NAN, f64::NAN), |r| (num(r, "z"), num(r, "bar")));
            worst_z = worst_z.max((g(&zc) - st_z).abs());
            worst_bar = worst_bar.max((hic - st_bar).abs());
            let both_t = mine_c
                .iter()
                .filter(|(_, c)| c.mi == mi)
                .all(|(_, c)| t1t(c) > 0.0);
            let (mc, sdc, _, _) = dist(d_cache.get(mi).map_or(&[][..], Vec::as_slice));
            let (mt, sdt, _, _) = dist(d_tape.get(mi).map_or(&[][..], Vec::as_slice));
            let need = if g(&ztt) > 0.0 {
                hit / g(&ztt)
            } else {
                f64::NAN
            };
            let _ = writeln!(
                z_tsv,
                "{ch}\t{m}\t{:.2}\t{:.2}\t{mc:.2}\t{mt:.2}\t{sdc:.1}\t{sdt:.1}\t{:.4}\t{hic:.4}\t{st_z:.4}\t{st_bar:.4}\t{:.4}\t{:.4}\t{hit:.4}\t{lot:.4}\t{}\t{}\t{}\t{need:.3}\t{both_t}",
                g(&reals_c),
                g(&reals_t),
                g(&zc),
                g(&ztc),
                g(&ztt),
                g(&zc) > hic,
                g(&ztc) > hic,
                g(&ztt) > hit
            );
            if let Some(cn) = count.get_mut(mi) {
                cn.0 += usize::from(g(&zc) > hic);
                cn.1 += usize::from(g(&ztc) > hic);
                cn.2 += usize::from(g(&ztt) > hit);
                cn.3 += usize::from(g(&ztt) > hit && both_t);
                cn.4 += usize::from(g(&ztt) < lot);
                cn.5 += 1;
            }
        }
    }
    let _ = writeln!(
        check,
        "reproduction of the stored cache z / bar: max |z − stored z| {worst_z:.4}, max |bar − stored bar| {worst_bar:.4}"
    );
    for (mi, m) in ms.iter().enumerate() {
        if let Some(&(a, b, c, d, e, k)) = count.get(mi) {
            let _ = writeln!(
                lab,
                "m = {m}: choices above the bar (of {k}): cache {a}; T1 on the tape against the cache R1′ {b}; T1 on the tape against the R1′ on the tape (own bar) {c}, with both months positive {d}, below the low bar {e}; label {} (the registered rule on the last column)",
                label_of(k, d, e)
            );
        }
    }
    check.push_str(&lab);
    fs::write(out.join("exitr1p-parts.tsv"), parts_tsv)?;
    fs::write(out.join("exitr1p-carried.tsv"), carried_tsv)?;
    fs::write(out.join("exitr1p-z.tsv"), z_tsv)?;
    fs::write(out.join("exitr1p-check.txt"), check)?;
    Ok(())
}
