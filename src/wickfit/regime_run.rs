//! TK-1125 trend filter, the file layer (`kb/task/TK-1125/trend-filter/SPEC.md` § 2, § 9, § 10): the 8 parts of ONE month in (fills files of the walker), per part and cell one filtered fills file out, the gate counts, the regime-run blocks (kind 4),
//! the overlap of the cells (E8), the common fills of the two entry bases, the Spearman of `Y` against `ER`, the causality check (E1) and the volatility-matched comparator R3. The measures and the grid are `regime.rs`.
//!
//! Gate time (spec § 2): `g = t_in - LAT`, `m = floor((g - T0_MS) / 60 000)`, the verdict of the minute `m` reads the bars `< m` only. A refused fill is dropped from the file; the walker is unchanged (the convention of the coin gate).
//!
//! Output, per part `LABEL` under `--out`: `LABEL/fills-<cell>.tsv` (the walker's input, every byte of the kept rows as read), `LABEL/gate-<cell>.csv`, `LABEL/blocks-<cell>.f64` (5 little-endian f64 per row: cell index in the run's cell list, coin id, kind 4,
//! start ms, length ms; one row per maximal run of consecutive refuse minutes that holds at least one refused print); per month `overlap.csv` (E8), `spearman.csv`, `common.csv`, `wall.txt`, `e1.txt`.

use super::bars::{read_minutes_into, Minutes};
use super::io::{read_fills, Fills};
use super::natr::w0_of;
use super::regime::{
    cells_tsv, ext_hours, sorted_finite, spearman, threshold, tie_at, verdict, Cell, Core, Feat,
    Kind, Res, Tri, CONSTS,
};
use super::regimeg::{feat_g, g_supported, read_g42, GRec};
use super::regimek::{read_k42, KMin};
use super::{DM, STEP, T0_MS};
use crate::wickwalk::month::Month;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, i64_from_f64};
use crate::wickwalk::run::LAT;
use anyhow::{anyhow, bail, Context, Result};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// What to run.
pub struct Opts {
    /// `(label, fills file)`: the parts of ONE month
    pub parts: Vec<(String, PathBuf)>,
    /// every cell of the run's list (the index of a cell here is its index in `blocks-*.f64`)
    pub cells: Vec<Cell>,
    /// only these cells (names; empty = all)
    pub only: Vec<String>,
    /// the volatility-matched comparator R3 for these cells (names); non-empty = R3 mode: only the R3 files are written
    pub r3: Vec<String>,
    /// the volatility-burst comparator R3b (names; the cells of the Y-based concepts); non-empty = R3b mode
    pub r3b: Vec<String>,
    pub m42: PathBuf,
    /// the Kalman store of spec v6 (`<SYM>.k42`, `alpha-wickfit kstore`); needed by the cells that read the centre (K1, K2)
    pub k42: Option<PathBuf>,
    /// the gate-instant records of spec v7 § 3a (`<SYM>.g42`, `alpha-wickfit kstore --from-fills`): the verdict of a fill reads the TICKS up to its gate instant `t_in - LAT` (and the decision second), not the last completed
    /// minute bar; the thresholds stay the quantiles of the bar-based features over the fit minutes
    pub g42: Option<PathBuf>,
    pub month: Month,
    pub out: PathBuf,
    pub threads: usize,
    /// causality check: every K-th fill is re-evaluated on a store cut at its gate minute (0 = off)
    pub e1: usize,
    /// the gate reads the regime at the DECISION second (`w0 + sec x 1000`, spec § 9 E5) instead of at the print; `e5.csv` counts both readings either way
    pub dec: bool,
    /// the coins of `source-fail.txt` (spec v8 EK5 (c)): in the tick gate every PRICE verdict of these coins is unknown (kept, counted in `missing.csv`); the Kalman cells are untouched
    pub price_unknown: std::collections::BTreeSet<String>,
}

struct Part {
    label: String,
    fills: Fills,
    sym: Vec<String>,
    coin: Vec<f64>,
    t_in: Vec<i64>,
    /// the decision second of the fill, ms (`w0 + sec x STEP`, the instant the NATR floors read)
    dec_t: Vec<i64>,
    sd: Vec<f64>,
    natf: Vec<f64>,
    base: String,
    /// sha256 of the fills file as read (written next to the verdict files; `fsrun` compares it, critic N2)
    sha: String,
}

/// One packed verdict: bits 0-1 verdict (0 keep, 1 refuse, 2 unknown), bits 2-3 sign (0 none, 1 up, 2 down), bit 4 edge (the gate time within `edge_ms` after a minute boundary), bit 5 flip (an edge fill whose refused status differs from the previous minute's).
fn pack(t: Tri, sign: i8, edge: bool) -> u8 {
    let v = match t {
        Tri::F => 0,
        Tri::T => 1,
        Tri::U => 2,
    };
    let s = match sign {
        1 => 1,
        -1 => 2,
        _ => 0,
    };
    v | (s << 2) | (u8::from(edge) << 4)
}

fn refused(b: u8) -> bool {
    b & 3 == 1
}

fn unknown(b: u8) -> bool {
    b & 3 == 2
}

fn edge(b: u8) -> bool {
    b & 16 != 0
}

fn flip(b: u8) -> bool {
    b & 32 != 0
}

/// The result of one coin: the packed verdicts per `(part, row)` and cell, the regime runs, the checks.
struct CoinOut {
    rows: Vec<(usize, usize)>,
    /// `verd[k * ncell + c]` = the packed verdict of row `rows[k]` for selected cell `c`
    verd: Vec<u8>,
    /// `(selected cell, part, start minute position, length minutes)`
    blocks: Vec<(usize, usize, usize, usize)>,
    /// `vals[k * ncell + c]` = `V_W` of the cell's window at the gate minute of row `rows[k]` (R3b mode; else empty)
    vals: Vec<f64>,
    /// per selected cell: no threshold for this coin in this month
    nothr: Vec<bool>,
    /// per selected cell: `(tie mass at Q, Q is the minimum of the fit values)`, the largest mass over the cell's thresholds and any-minimum; `None` without a threshold (spec v7 § 3)
    ties: Vec<Option<(f64, bool)>>,
    spear: Vec<(usize, usize, f64)>,
    e1_checked: usize,
    e1_differ: usize,
    e1_thr_differ: usize,
    /// E5, `[part * ncell + cell]`: fills refused at the print, at the decision second, at the print only, at the decision second only
    e5: Vec<[usize; 4]>,
    /// tick gate, `[part * ncell + cell]`: fills refused by the completed-minute-bar reading (a printed check column, no label), fills on which the tick reading and the bar reading differ
    ebar: Vec<[usize; 2]>,
    /// tick gate, `[part * ncell + cell]`: fills whose instant has no record, fills whose verdict is unknown (they are kept; counted so that a partial `g42` file is never silent, spec EK5 d)
    emiss: Vec<[usize; 2]>,
    /// E7, `[part * ncell + cell]` (cells of C7c / C8 / C8q): fills, unknown `S_W`, `S_W = 0`, `S_W >= s`
    e7: Vec<[usize; 4]>,
    /// the cells read the Kalman store and the coin has no file
    k_missing: bool,
    /// the gate reads the tick records and the coin has no `g42` file
    g_missing: bool,
    wall: f64,
}

fn meta_of(head: &str, key: &str) -> Option<String> {
    head.split_whitespace()
        .find_map(|kv| kv.strip_prefix(&format!("{key}=")).map(str::to_string))
}

fn pf(s: &str, what: &str) -> Result<f64> {
    s.parse::<f64>()
        .with_context(|| format!("float {what}: {s:?}"))
}

/// The sha256 of a file, lower-case hex (the identity of the base fills file a gate read).
pub fn file_sha256(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    Ok(Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

fn read_part(label: &str, path: &Path) -> Result<Part> {
    let fills = read_fills(path)?;
    let (is, ic, it, isd, inf) = (
        fills.col("sym")?,
        fills.col("coin")?,
        fills.col("t_in")?,
        fills.col("sd")?,
        fills.col("natf")?,
    );
    let (id, isec) = (fills.col("D")?, fills.col("sec")?);
    let (mut sym, mut coin, mut t_in, mut sd, mut natf, mut dec_t) = (
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    for r in &fills.rows {
        let g = |k: usize| r.get(k).ok_or_else(|| anyhow!("fills row too short"));
        sym.push(g(is)?.clone());
        coin.push(pf(g(ic)?, "coin")?);
        t_in.push(i64_from_f64(pf(g(it)?, "t_in")?));
        dec_t
            .push(w0_of(pf(g(id)?, "D")?, fills.phase) + i64_from_f64(pf(g(isec)?, "sec")?) * STEP);
        sd.push(pf(g(isd)?, "sd")?);
        natf.push(pf(g(inf)?, "natf")?);
    }
    let base = meta_of(&fills.head, "base").unwrap_or_default();
    Ok(Part {
        label: label.to_string(),
        fills,
        sym,
        coin,
        t_in,
        dec_t,
        sd,
        natf,
        base,
        sha: file_sha256(path)?,
    })
}

/// The gate instants of the fills files per coin (spec v7 § 3a): the print's `t_in - LAT` and the decision second of every fill, sorted and distinct.
pub fn instants_of_fills(files: &[PathBuf]) -> Result<BTreeMap<String, Vec<i64>>> {
    let mut m: BTreeMap<String, BTreeSet<i64>> = BTreeMap::new();
    for f in files {
        let p = read_part("-", f)?;
        for ((s, &t), &d) in p.sym.iter().zip(&p.t_in).zip(&p.dec_t) {
            let e = m.entry(s.clone()).or_default();
            e.insert(t - LAT);
            e.insert(d);
        }
    }
    Ok(m.into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect())
}

/// The gate position `i = m + DM` of a print and the edge flag.
fn gate_pos(t_in: i64) -> (i64, bool) {
    gate_pos_at(t_in - LAT)
}

/// The gate position of an instant (ms): the print's `t_in - LAT`, or the decision second.
fn gate_pos_at(at_ms: i64) -> (i64, bool) {
    let g = at_ms - T0_MS;
    let m = g.div_euclid(60_000);
    (
        m + i64::try_from(DM).unwrap_or(0),
        g.rem_euclid(60_000) < CONSTS.edge_ms,
    )
}

/// The positions of the month: `(fit_lo, fit_hi, pos_lo, pos_hi)`, `fit_hi` = the month start, `pos_*` the gate positions of the month with two minutes of margin.
fn ranges(month: &Month) -> Result<(usize, usize, usize, usize)> {
    let m0 = (month.ms0 - T0_MS).div_euclid(60_000);
    let m1 = (month.ms1 - T0_MS).div_euclid(60_000);
    let dm = i64::try_from(DM)?;
    let fit_len = i64::try_from(CONSTS.fit_days * 1440)?;
    let fit_hi = usize::try_from(dm + m0)?;
    let fit_lo = usize::try_from(dm + m0 - fit_len)
        .map_err(|_| anyhow!("the fit period of the month starts before the stored window"))?;
    let pos_lo = fit_hi.saturating_sub(2);
    let pos_hi = usize::try_from(dm + m1 + 2)?;
    Ok((fit_lo, fit_hi, pos_lo, pos_hi))
}

struct Shared<'a> {
    o: &'a Opts,
    parts: &'a [Part],
    sel: &'a [usize],
    ext: Vec<usize>,
}

fn coin_job(sh: &Shared, sym: &str, rows: &[(usize, usize)], buf: &mut Minutes) -> Result<CoinOut> {
    let t0 = Instant::now();
    let ncell = sh.sel.len();
    let nparts = sh.parts.len();
    let cells: Vec<&Cell> = sh.sel.iter().filter_map(|&c| sh.o.cells.get(c)).collect();
    let unk_all = || CoinOut {
        rows: rows.to_vec(),
        verd: vec![pack(Tri::U, 0, false); rows.len() * ncell],
        blocks: Vec::new(),
        vals: Vec::new(),
        nothr: vec![true; ncell],
        ties: vec![None; ncell],
        spear: Vec::new(),
        e1_checked: 0,
        e1_differ: 0,
        e1_thr_differ: 0,
        e5: vec![[0; 4]; nparts * ncell],
        ebar: vec![[0; 2]; nparts * ncell],
        emiss: vec![[0; 2]; nparts * ncell],
        e7: e7_unknown(&cells, rows, nparts),
        k_missing: false,
        g_missing: false,
        wall: t0.elapsed().as_secs_f64(),
    };
    let path = sh.o.m42.join(format!("{sym}.m42"));
    if !read_minutes_into(&path, buf)? {
        return Ok(unk_all());
    }
    let (fit_lo, fit_hi, pos_lo, pos_hi) = ranges(&sh.o.month)?;
    // the series of every feature a cell reads, over the fit period and the month
    let plans: Vec<_> = cells.iter().map(|c| c.plan()).collect();
    let mut feats: Vec<Feat> = plans.iter().flat_map(|p| p.feats()).collect();
    if !sh.o.r3b.is_empty() {
        feats.extend(cells.iter().map(|c| Feat::V(c.w)));
    }
    feats.sort_unstable();
    feats.dedup();
    let need_k = feats.iter().any(|f| f.is_kalman());
    let kd = match (&sh.o.k42, need_k) {
        (Some(dir), true) => read_k42(&dir.join(format!("{sym}.k42")))?,
        _ => None,
    };
    let k_missing = need_k && kd.is_none();
    let tick = sh.o.g42.is_some();
    let gst = match &sh.o.g42 {
        Some(dir) => read_g42(&dir.join(format!("{sym}.g42")))?,
        None => None,
    };
    let g_missing = tick && gst.is_none();
    let kmin: Option<KMin> = kd.as_ref().map(KMin::new);
    let core = match &kmin {
        Some(k) => Core::new(&buf.c, &buf.h, &buf.l, &sh.ext).with_kmin(k.clone()),
        None => Core::new(&buf.c, &buf.h, &buf.l, &sh.ext),
    };
    let series: HashMap<Feat, Vec<f64>> = feats
        .iter()
        .map(|&f| (f, core.series(f, fit_lo, pos_hi)))
        .collect();
    let fit_len = fit_hi - fit_lo;
    let sorted: HashMap<Feat, Vec<f64>> = feats
        .iter()
        .filter(|f| f.has_threshold())
        .filter_map(|f| {
            series
                .get(f)
                .map(|v| (*f, sorted_finite(v.get(..fit_len).unwrap_or(&[]))))
        })
        .collect();
    let thr_of = |t: Option<(Feat, u32)>| -> Option<f64> {
        let (f, q) = t?;
        threshold(sorted.get(&f)?, q)
    };
    let tie_of = |t: Option<(Feat, u32)>| -> Option<(f64, bool)> {
        let (f, q) = t?;
        tie_at(sorted.get(&f)?, q)
    };
    let empty: Vec<f64> = Vec::new();
    // the verdict vector of every cell over the positions [pos_lo, pos_hi)
    let mut states: Vec<Vec<u8>> = Vec::with_capacity(ncell);
    let mut nothr = Vec::with_capacity(ncell);
    let mut ties = Vec::with_capacity(ncell);
    let mut cell_thr: Vec<(Option<f64>, Option<f64>)> = Vec::with_capacity(ncell);
    for (cell, p) in cells.iter().zip(&plans) {
        let sv =
            |f: Option<Feat>| -> &Vec<f64> { f.and_then(|f| series.get(&f)).unwrap_or(&empty) };
        let res = Res {
            f1: sv(p.f1),
            f2: sv(p.f2),
            f3: sv(p.f3),
            sg: series.get(&p.sg).unwrap_or(&empty),
            t1: thr_of(p.t1),
            t2: thr_of(p.t2),
            off: fit_lo,
        };
        nothr.push((p.t1.is_some() && res.t1.is_none()) || (p.t2.is_some() && res.t2.is_none()));
        cell_thr.push((res.t1, res.t2));
        ties.push(match (tie_of(p.t1), tie_of(p.t2)) {
            (Some(a), Some(b)) => Some((a.0.max(b.0), a.1 || b.1)),
            (a, b) => a.or(b),
        });
        states.push(
            (pos_lo..pos_hi)
                .map(|i| {
                    let (t, s) = verdict(cell, &res, i);
                    pack(t, s, false)
                })
                .collect(),
        );
    }
    // the fills: the primary reading (the print, or the decision second with `--dec`) fills `verd`; E5 counts both readings
    let mut verd = vec![pack(Tri::U, 0, false); rows.len() * ncell];
    let mut gpos: Vec<Option<usize>> = Vec::with_capacity(rows.len());
    // tick gate (spec v7 § 3a): the record of the selected reading of every fill
    let mut sel_recs: Vec<Option<&GRec>> = Vec::with_capacity(rows.len());
    let price_unknown = sh.o.price_unknown.contains(sym);
    let gbyte = |c: usize, rec: Option<&GRec>| -> u8 {
        let (Some(r), Some(cell), Some(p), Some(&(t1, t2))) =
            (rec, cells.get(c), plans.get(c), cell_thr.get(c))
        else {
            return pack(Tri::U, 0, false);
        };
        // a coin of the source-fail list: every PRICE feature is unknown, the Kalman ones are read (a cell that mixes them, «flat with spikes», keeps its centre and loses its spikes)
        let x = |f: Option<Feat>| {
            f.filter(|f| !price_unknown || f.is_kalman())
                .map_or(f64::NAN, |f| feat_g(&core, f, r))
        };
        let a4 = if price_unknown && !p.sg.is_kalman() {
            f64::NAN
        } else {
            feat_g(&core, p.sg, r)
        };
        let (a1, a2, a3) = (x(p.f1), x(p.f2), x(p.f3));
        let res = Res {
            f1: &[a1],
            f2: &[a2],
            f3: &[a3],
            sg: &[a4],
            t1,
            t2,
            off: 0,
        };
        let (t, s) = verdict(cell, &res, 0);
        pack(t, s, false)
    };
    let mut e5 = vec![[0usize; 4]; nparts * ncell];
    let mut ebar = vec![[0usize; 2]; nparts * ncell];
    let mut emiss = vec![[0usize; 2]; nparts * ncell];
    let in_range = |i: i64| {
        usize::try_from(i)
            .ok()
            .filter(|&i| i >= pos_lo && i < pos_hi)
    };
    for (k, &(pi, ri)) in rows.iter().enumerate() {
        let part = sh.parts.get(pi);
        let t_in = part.and_then(|p| p.t_in.get(ri)).copied().unwrap_or(0);
        let dec_t = part.and_then(|p| p.dec_t.get(ri)).copied().unwrap_or(0);
        let (ip, edp) = gate_pos(t_in);
        let (id, edd) = gate_pos_at(dec_t);
        let (ixp, ixd) = (in_range(ip), in_range(id));
        let (ix, ed) = if sh.o.dec { (ixd, edd) } else { (ixp, edp) };
        let rec_p = gst.as_ref().and_then(|g| g.get(t_in - LAT));
        let rec_d = gst.as_ref().and_then(|g| g.get(dec_t));
        let rec_sel = if sh.o.dec { rec_d } else { rec_p };
        gpos.push(ix);
        sel_recs.push(rec_sel);
        for (c, st) in states.iter().enumerate() {
            let byte_at = |x: Option<usize>| {
                x.and_then(|i| st.get(i - pos_lo))
                    .copied()
                    .unwrap_or(pack(Tri::U, 0, false))
            };
            let (rp, rd) = if tick {
                (refused(gbyte(c, rec_p)), refused(gbyte(c, rec_d)))
            } else {
                (refused(byte_at(ixp)), refused(byte_at(ixd)))
            };
            if let Some(e) = e5.get_mut(pi * ncell + c) {
                e[0] += usize::from(rp);
                e[1] += usize::from(rd);
                e[2] += usize::from(rp && !rd);
                e[3] += usize::from(rd && !rp);
            }
            if tick {
                let rs = if sh.o.dec { rd } else { rp };
                let rb = refused(byte_at(ix));
                if let Some(e) = ebar.get_mut(pi * ncell + c) {
                    e[0] += usize::from(rb);
                    e[1] += usize::from(rs != rb);
                }
            }
        }
        if tick {
            // no minute lag, so no edge and no flip: the gate reads the prints up to the instant
            for c in 0..ncell {
                let b = gbyte(c, rec_sel);
                if let Some(slot) = verd.get_mut(k * ncell + c) {
                    *slot = b;
                }
                if let Some(e) = emiss.get_mut(pi * ncell + c) {
                    e[0] += usize::from(rec_sel.is_none());
                    e[1] += usize::from(unknown(b));
                }
            }
        } else if let Some(i) = ix {
            for (c, st) in states.iter().enumerate() {
                let b = st
                    .get(i - pos_lo)
                    .copied()
                    .unwrap_or(pack(Tri::U, 0, false));
                let prev = i
                    .checked_sub(pos_lo + 1)
                    .and_then(|x| st.get(x))
                    .copied()
                    .unwrap_or(b);
                let fl = ed && refused(prev) != refused(b);
                if let Some(slot) = verd.get_mut(k * ncell + c) {
                    *slot = b | if ed { 16 } else { 0 } | if fl { 32 } else { 0 };
                }
            }
        } else {
            for c in 0..ncell {
                if let Some(slot) = verd.get_mut(k * ncell + c) {
                    *slot = pack(Tri::U, 0, ed);
                }
            }
        }
    }
    // E7: the spike count of the window at the gate minute, for the cells that read it (C7c, C8, C8q)
    let mut e7 = vec![[0usize; 4]; nparts * ncell];
    for (c, cell) in cells.iter().enumerate() {
        let Some(s_req) = spike_need(cell) else {
            continue;
        };
        let Some(sv) = series.get(&Feat::S(cell.w)) else {
            continue;
        };
        for (k, &(pi, _)) in rows.iter().enumerate() {
            let x = if tick {
                sel_recs
                    .get(k)
                    .copied()
                    .flatten()
                    .map_or(f64::NAN, |r| feat_g(&core, Feat::S(cell.w), r))
            } else {
                gpos.get(k)
                    .copied()
                    .flatten()
                    .and_then(|i| sv.get(i - fit_lo))
                    .copied()
                    .unwrap_or(f64::NAN)
            };
            if let Some(e) = e7.get_mut(pi * ncell + c) {
                e[0] += 1;
                if !x.is_finite() {
                    e[1] += 1;
                } else if x < 0.5 {
                    e[2] += 1;
                } else if x >= s_req {
                    e[3] += 1;
                }
            }
        }
    }
    let vals: Vec<f64> = if sh.o.r3b.is_empty() {
        Vec::new()
    } else {
        let mut v = vec![f64::NAN; rows.len() * ncell];
        for (k, ix) in gpos.iter().enumerate() {
            for (c, cell) in cells.iter().enumerate() {
                let x = if tick {
                    sel_recs
                        .get(k)
                        .copied()
                        .flatten()
                        .map_or(f64::NAN, |r| feat_g(&core, Feat::V(cell.w), r))
                } else {
                    ix.and_then(|i| series.get(&Feat::V(cell.w)).and_then(|s| s.get(i - fit_lo)))
                        .copied()
                        .unwrap_or(f64::NAN)
                };
                if let Some(slot) = v.get_mut(k * ncell + c) {
                    *slot = x;
                }
            }
        }
        v
    };
    // the regime runs that hold a refused print, per (cell, part)
    let mut blocks = Vec::new();
    for (c, st) in states.iter().enumerate() {
        let mut by_part: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (k, &(pi, _)) in rows.iter().enumerate() {
            if verd.get(k * ncell + c).is_some_and(|&b| refused(b)) {
                if let Some(Some(i)) = gpos.get(k) {
                    by_part.entry(pi).or_default().push(*i);
                }
            }
        }
        for (pi, mut v) in by_part {
            v.sort_unstable();
            v.dedup();
            // tick gate: a regime minute is a minute that holds a refused fill (the bar-based states are not the verdicts)
            let held: HashSet<usize> = if tick {
                v.iter().copied().collect()
            } else {
                HashSet::new()
            };
            let mut end = 0usize;
            for i in v {
                if i < end {
                    continue;
                }
                let is_ref = |j: usize| {
                    if tick {
                        held.contains(&j)
                    } else {
                        j.checked_sub(pos_lo)
                            .and_then(|x| st.get(x))
                            .is_some_and(|&b| refused(b))
                    }
                };
                let mut a = i;
                while a > pos_lo && is_ref(a - 1) {
                    a -= 1;
                }
                let mut b = i;
                while b + 1 < pos_hi && is_ref(b + 1) {
                    b += 1;
                }
                blocks.push((c, pi, a, b + 1 - a));
                end = b + 1;
            }
        }
    }
    // Spearman of Y against ER on the fit period, per window
    let mut spear = Vec::new();
    let mut ws: Vec<usize> = feats
        .iter()
        .filter_map(|f| if let Feat::Y(w) = f { Some(*w) } else { None })
        .collect();
    ws.sort_unstable();
    for w in ws {
        if let (Some(y), Some(e)) = (series.get(&Feat::Y(w)), series.get(&Feat::Er(w))) {
            let (n, rho) = spearman(
                y.get(..fit_len).unwrap_or(&[]),
                e.get(..fit_len).unwrap_or(&[]),
            );
            spear.push((w, n, rho));
        }
    }
    // E1: the features at a gate minute from a store CUT at that minute, against the run's series; the thresholds from a store cut at the month start
    let (mut e1_checked, mut e1_differ, mut e1_thr_differ) = (0usize, 0usize, 0usize);
    if sh.o.e1 > 0 {
        let mut done: HashSet<usize> = HashSet::new();
        for (k, ix) in gpos.iter().enumerate() {
            let Some(i) = ix else {
                continue;
            };
            if k % sh.o.e1 != 0 || !done.insert(*i) {
                continue;
            }
            let cut = Core::new(
                buf.c.get(..*i).unwrap_or(&[]),
                buf.h.get(..*i).unwrap_or(&[]),
                buf.l.get(..*i).unwrap_or(&[]),
                &sh.ext,
            );
            let cut = match &kmin {
                Some(k) => cut.with_kmin(k.cut(*i)),
                None => cut,
            };
            e1_checked += 1;
            for f in &feats {
                let full = series
                    .get(f)
                    .and_then(|v| v.get(*i - fit_lo))
                    .copied()
                    .unwrap_or(f64::NAN);
                let part = cut.feat_at(*f, *i);
                if full.to_bits() != part.to_bits() && !(full.is_nan() && part.is_nan()) {
                    e1_differ += 1;
                }
            }
        }
        let cut = Core::new(
            buf.c.get(..fit_hi).unwrap_or(&[]),
            buf.h.get(..fit_hi).unwrap_or(&[]),
            buf.l.get(..fit_hi).unwrap_or(&[]),
            &sh.ext,
        );
        let cut = match &kmin {
            Some(k) => cut.with_kmin(k.cut(fit_hi)),
            None => cut,
        };
        for &f in feats.iter().filter(|f| f.has_threshold()) {
            let s2 = sorted_finite(&cut.series(f, fit_lo, fit_hi));
            let s1 = sorted.get(&f).map_or(&[][..], Vec::as_slice);
            let same =
                s1.len() == s2.len() && s1.iter().zip(&s2).all(|(a, b)| a.to_bits() == b.to_bits());
            e1_thr_differ += usize::from(!same);
        }
    }
    Ok(CoinOut {
        rows: rows.to_vec(),
        verd,
        blocks,
        vals,
        nothr,
        ties,
        spear,
        e1_checked,
        e1_differ,
        e1_thr_differ,
        e5,
        ebar,
        emiss,
        e7,
        k_missing,
        g_missing,
        wall: t0.elapsed().as_secs_f64(),
    })
}

/// The spike count a cell needs for its keep / cancel condition (E7): `s` for C8 / C8q, 1 for C7c (it cancels only the flat with NO spike); `None` for a cell that does not read `S_W`.
fn spike_need(cell: &Cell) -> Option<f64> {
    match cell.kind {
        Kind::C8 | Kind::C8q => Some(f64::from(cell.s)),
        Kind::C7c => Some(1.0),
        _ => None,
    }
}

/// E7 of a coin with no minute store: every fill of a cell that reads `S_W` is unknown.
fn e7_unknown(cells: &[&Cell], rows: &[(usize, usize)], nparts: usize) -> Vec<[usize; 4]> {
    let ncell = cells.len();
    let mut e7 = vec![[0usize; 4]; nparts * ncell];
    for (c, cell) in cells.iter().enumerate() {
        if spike_need(cell).is_none() {
            continue;
        }
        for &(pi, _) in rows {
            if let Some(e) = e7.get_mut(pi * ncell + c) {
                e[0] += 1;
                e[1] += 1;
            }
        }
    }
    e7
}

/// What a run printed (for the README and the tests).
#[derive(Debug, Default)]
pub struct Summary {
    pub fills: usize,
    pub cells: usize,
    pub coins: usize,
    pub gate_wall_s: f64,
    /// the sum of the per-coin times (thread seconds)
    pub coin_s: f64,
    pub e1_checked: usize,
    pub e1_differ: usize,
    pub e1_thr_differ: usize,
    /// coins whose cells read the Kalman store and that have no `k42` file (their K features are unknown)
    pub k_missing: usize,
    /// coins whose fills read the tick records and that have no `g42` file (all their verdicts are unknown)
    pub g_missing: usize,
}

fn write_f64s(path: &Path, v: &[f64]) -> Result<()> {
    let mut b = Vec::with_capacity(v.len() * 8);
    for x in v {
        b.extend_from_slice(&x.to_le_bytes());
    }
    fs::write(path, b).with_context(|| format!("write {}", path.display()))
}

fn write_fills_subset(p: &Part, lines: &[String], keep: &[bool], path: &Path) -> Result<()> {
    let mut s = String::with_capacity(lines.iter().map(String::len).sum::<usize>() + 512);
    s.push_str(&p.fills.head);
    s.push('\n');
    s.push_str(&p.fills.cols.join("\t"));
    s.push('\n');
    for (l, &k) in lines.iter().zip(keep) {
        if k {
            s.push_str(l);
        }
    }
    fs::write(path, s).with_context(|| format!("write {}", path.display()))
}

/// The comparator of a call: the gate itself, R3 (highest `natf`), R3b (highest `V_W`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Gate,
    R3,
    R3b,
}

impl Mode {
    fn suffix(self) -> &'static str {
        match self {
            Mode::Gate => "",
            Mode::R3 => "-r3",
            Mode::R3b => "-r3b",
        }
    }
}

/// Per coin counts of one (part, cell) for `gate-<cell>.csv`.
#[derive(Default, Clone)]
struct G {
    fills: usize,
    refused: usize,
    unknown: usize,
    with: usize,
    against: usize,
    nodir: usize,
    edge_ref: usize,
    edge_all: usize,
    flips: usize,
}

/// The run: the gate of the selected cells over the parts of one month.
pub fn run(o: &Opts) -> Result<Summary> {
    let t0 = Instant::now();
    if o.parts.is_empty() {
        bail!("no part");
    }
    if !o.price_unknown.is_empty() && o.g42.is_none() {
        bail!("--price-unknown-syms acts on the tick gate: it needs --g42");
    }
    let mode = if !o.r3b.is_empty() {
        Mode::R3b
    } else if !o.r3.is_empty() {
        Mode::R3
    } else {
        Mode::Gate
    };
    let want: &[String] = match mode {
        Mode::R3b => &o.r3b,
        Mode::R3 => &o.r3,
        Mode::Gate => &o.only,
    };
    let sel: Vec<usize> = o
        .cells
        .iter()
        .enumerate()
        .filter(|(_, c)| want.is_empty() || want.contains(&c.name))
        .map(|(i, _)| i)
        .collect();
    for n in want {
        if !o.cells.iter().any(|c| &c.name == n) {
            bail!("cell {n} is not in the cells list");
        }
    }
    if sel.is_empty() {
        bail!("no cell selected");
    }
    if o.k42.is_none()
        && sel
            .iter()
            .filter_map(|&c| o.cells.get(c))
            .any(|c| c.plan().feats().iter().any(|f| f.is_kalman()))
    {
        bail!("a selected cell reads the Kalman centre (K1, K2): give --k42 DIR (`alpha-wickfit kstore` writes it)");
    }
    if o.g42.is_some()
        && sel
            .iter()
            .filter_map(|&c| o.cells.get(c))
            .any(|c| c.plan().feats().iter().any(|f| !g_supported(*f)))
    {
        bail!("--g42: a selected cell reads a feature that has no tick record (only the price windows up to 30 min and the Kalman measures do)");
    }
    let parts: Vec<Part> = o
        .parts
        .iter()
        .map(|(l, p)| read_part(l, p))
        .collect::<Result<_>>()?;
    for p in &parts {
        for k in ["ms0", "ms1"] {
            let v = meta_of(&p.fills.head, k)
                .ok_or_else(|| anyhow!("part {}: no meta {k}", p.label))?;
            let want = if k == "ms0" { o.month.ms0 } else { o.month.ms1 };
            if i64_from_f64(pf(&v, k)?) != want {
                bail!("part {}: meta {k} = {v}, the month says {want}", p.label);
            }
        }
    }
    // the rows of every coin
    let mut by_sym: BTreeMap<&str, Vec<(usize, usize)>> = BTreeMap::new();
    for (pi, p) in parts.iter().enumerate() {
        for (ri, s) in p.sym.iter().enumerate() {
            by_sym.entry(s.as_str()).or_default().push((pi, ri));
        }
    }
    let jobs: Vec<(&str, &Vec<(usize, usize)>)> = by_sym.iter().map(|(s, r)| (*s, r)).collect();
    let all_cells: Vec<Cell> = sel
        .iter()
        .filter_map(|&c| o.cells.get(c).cloned())
        .collect();
    let sh = Shared {
        o,
        parts: &parts,
        sel: &sel,
        ext: ext_hours(&all_cells),
    };
    let next = AtomicUsize::new(0);
    let outs: Mutex<Vec<(String, CoinOut)>> = Mutex::new(Vec::new());
    let err: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..o.threads.max(1) {
            s.spawn(|| {
                let mut buf = Minutes::new();
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(sym, rows)) = jobs.get(i) else {
                        break;
                    };
                    match coin_job(&sh, sym, rows, &mut buf) {
                        Ok(c) => {
                            if let Ok(mut g) = outs.lock() {
                                g.push((sym.to_string(), c));
                            }
                        }
                        Err(e) => {
                            if let Ok(mut g) = err.lock() {
                                g.get_or_insert(e.context(format!("coin {sym}")));
                            }
                            break;
                        }
                    }
                }
            });
        }
    });
    if let Ok(mut g) = err.lock() {
        if let Some(e) = g.take() {
            return Err(e);
        }
    }
    let outs = outs.into_inner().unwrap_or_default();
    let ncell = sel.len();
    // verd[part][cell][row]; vval likewise (R3b); blocks[part][cell] = (symbol, start position, minutes)
    let mut verd: Vec<Vec<Vec<u8>>> = parts
        .iter()
        .map(|p| vec![vec![pack(Tri::U, 0, false); p.sym.len()]; ncell])
        .collect();
    let mut vval: Vec<Vec<Vec<f64>>> = parts
        .iter()
        .map(|p| vec![vec![f64::NAN; p.sym.len()]; ncell])
        .collect();
    let mut blocks: Vec<Vec<Vec<(String, usize, usize)>>> =
        parts.iter().map(|_| vec![Vec::new(); ncell]).collect();
    let mut thr = ThrStats {
        nothr: vec![0usize; ncell],
        with_thr: vec![0usize; ncell],
        degen: vec![0usize; ncell],
        rows: Vec::new(),
    };
    let mut e5 = vec![[0usize; 4]; parts.len() * ncell];
    let mut ebar = vec![[0usize; 2]; parts.len() * ncell];
    let mut emiss = vec![[0usize; 2]; parts.len() * ncell];
    let mut e7 = vec![[0usize; 4]; parts.len() * ncell];
    let mut spear: BTreeMap<(String, usize), (usize, f64)> = BTreeMap::new();
    let mut sm = Summary {
        cells: ncell,
        coins: outs.len(),
        ..Summary::default()
    };
    for (sym, co) in &outs {
        for (k, &(pi, ri)) in co.rows.iter().enumerate() {
            for c in 0..ncell {
                if let Some(slot) = verd
                    .get_mut(pi)
                    .and_then(|v| v.get_mut(c))
                    .and_then(|v| v.get_mut(ri))
                {
                    *slot = co.verd.get(k * ncell + c).copied().unwrap_or(2);
                }
                if let (Some(slot), Some(&x)) = (
                    vval.get_mut(pi)
                        .and_then(|v| v.get_mut(c))
                        .and_then(|v| v.get_mut(ri)),
                    co.vals.get(k * ncell + c),
                ) {
                    *slot = x;
                }
            }
        }
        for &(c, pi, a, l) in &co.blocks {
            if let Some(v) = blocks.get_mut(pi).and_then(|v| v.get_mut(c)) {
                v.push((sym.clone(), a, l));
            }
        }
        for (c, &nt) in co.nothr.iter().enumerate() {
            if let Some(x) = thr.nothr.get_mut(c) {
                *x += usize::from(nt);
            }
        }
        for (c, t) in co.ties.iter().enumerate() {
            if let Some((mass, degen)) = *t {
                if let Some(x) = thr.with_thr.get_mut(c) {
                    *x += 1;
                }
                if degen {
                    if let Some(x) = thr.degen.get_mut(c) {
                        *x += 1;
                    }
                }
                if degen || mass >= CONSTS.tie_report {
                    thr.rows.push((c, sym.clone(), mass, degen));
                }
            }
        }
        for &(w, n, rho) in &co.spear {
            spear.insert((sym.clone(), w), (n, rho));
        }
        for (dst, src) in [(&mut e5, &co.e5), (&mut e7, &co.e7)] {
            for (d, s) in dst.iter_mut().zip(src) {
                for (x, y) in d.iter_mut().zip(s) {
                    *x += *y;
                }
            }
        }
        for (dst, src) in [(&mut ebar, &co.ebar), (&mut emiss, &co.emiss)] {
            for (d, s) in dst.iter_mut().zip(src) {
                for (x, y) in d.iter_mut().zip(s) {
                    *x += *y;
                }
            }
        }
        sm.e1_checked += co.e1_checked;
        sm.e1_differ += co.e1_differ;
        sm.e1_thr_differ += co.e1_thr_differ;
        sm.k_missing += usize::from(co.k_missing);
        sm.g_missing += usize::from(co.g_missing);
        sm.coin_s += co.wall;
    }
    sm.fills = parts.iter().map(|p| p.sym.len()).sum();
    sm.gate_wall_s = t0.elapsed().as_secs_f64();
    fs::create_dir_all(&o.out)?;
    // the coin id of a symbol in a part (every row of a coin carries the same id)
    let mut id_of: HashMap<(usize, &str), f64> = HashMap::new();
    for (pi, p) in parts.iter().enumerate() {
        for (s, c) in p.sym.iter().zip(&p.coin) {
            id_of.entry((pi, s.as_str())).or_insert(*c);
        }
    }
    let mut r3short = String::from("mode,cell,part,coin_parts,short,missing_fills\n");
    let ms_of_pos = |pos: usize| -> f64 {
        f64_from_i64(
            T0_MS + (i64::try_from(pos).unwrap_or(0) - i64::try_from(DM).unwrap_or(0)) * 60_000,
        )
    };
    for (pi, p) in parts.iter().enumerate() {
        let dir = o.out.join(&p.label);
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("fills.sha256"), format!("{}\n", p.sha))?;
        let lines: Vec<String> = p
            .fills
            .rows
            .iter()
            .map(|r| {
                let mut l = r.join("\t");
                l.push('\n');
                l
            })
            .collect();
        for (c, &ci) in sel.iter().enumerate() {
            let Some(cell) = o.cells.get(ci) else {
                continue;
            };
            let vv = verd
                .get(pi)
                .and_then(|v| v.get(c))
                .cloned()
                .unwrap_or_default();
            let keep: Vec<bool> = match mode {
                Mode::Gate => vv.iter().map(|&b| !refused(b)).collect(),
                Mode::R3 | Mode::R3b => {
                    let v = vval
                        .get(pi)
                        .and_then(|v| v.get(c))
                        .cloned()
                        .unwrap_or_default();
                    let (keep, st) =
                        comparator_keep(p, &vv, if mode == Mode::R3 { &p.natf } else { &v });
                    let _ = writeln!(
                        r3short,
                        "{},{},{},{},{},{}",
                        if mode == Mode::R3 { "r3" } else { "r3b" },
                        cell.name,
                        p.label,
                        st.coin_parts,
                        st.short,
                        st.missing
                    );
                    keep
                }
            };
            let mut g: BTreeMap<&str, G> = BTreeMap::new();
            for (ri, &b) in vv.iter().enumerate() {
                let Some(sym) = p.sym.get(ri) else {
                    continue;
                };
                let e = g.entry(sym.as_str()).or_default();
                e.fills += 1;
                e.unknown += usize::from(unknown(b));
                e.flips += usize::from(flip(b));
                if refused(b) {
                    e.refused += 1;
                    e.edge_ref += usize::from(edge(b));
                    let sd = p.sd.get(ri).copied().unwrap_or(0.0);
                    match (b >> 2) & 3 {
                        s @ (1 | 2) if sd.abs() > 0.5 => {
                            if (s == 1) == (sd > 0.0) {
                                e.with += 1;
                            } else {
                                e.against += 1;
                            }
                        }
                        _ => e.nodir += 1,
                    }
                } else {
                    e.edge_all += usize::from(edge(b));
                }
            }
            if mode != Mode::Gate {
                // the comparator refuses the same count; print what it dropped
                for e in g.values_mut() {
                    e.refused = 0;
                }
                for (ri, &k) in keep.iter().enumerate() {
                    if !k {
                        if let Some(e) = p.sym.get(ri).and_then(|s| g.get_mut(s.as_str())) {
                            e.refused += 1;
                        }
                    }
                }
            }
            let suffix = mode.suffix();
            write_fills_subset(
                p,
                &lines,
                &keep,
                &dir.join(format!("fills-{}{suffix}.tsv", cell.name)),
            )?;
            let mut csv = String::from(
                "coin,sym,fills,refused,unknown,with_trend,against_trend,no_dir,edge_ref,edge_all,flips\n",
            );
            for (sym, e) in &g {
                let id = id_of.get(&(pi, *sym)).copied().unwrap_or(f64::NAN);
                csv.push_str(&format!(
                    "{id},{sym},{},{},{},{},{},{},{},{},{}\n",
                    e.fills,
                    e.refused,
                    e.unknown,
                    e.with,
                    e.against,
                    e.nodir,
                    e.edge_ref,
                    e.edge_all,
                    e.flips
                ));
            }
            fs::write(dir.join(format!("gate-{}{suffix}.csv", cell.name)), csv)?;
            if mode == Mode::Gate {
                // the per-fill verdict in the order of the part's fills file (critic F6): `K` kept (known), `R` refused, `U` unknown (kept)
                let vtxt: String = vv
                    .iter()
                    .map(|&b| {
                        if refused(b) {
                            'R'
                        } else if unknown(b) {
                            'U'
                        } else {
                            'K'
                        }
                    })
                    .chain(std::iter::once('\n'))
                    .collect();
                fs::write(dir.join(format!("verdict-{}.txt", cell.name)), vtxt)?;
                let mut b: Vec<f64> = Vec::new();
                if let Some(v) = blocks.get(pi).and_then(|v| v.get(c)) {
                    for (sym, a, l) in v {
                        b.extend_from_slice(&[
                            f64_from_usize(ci),
                            id_of.get(&(pi, sym.as_str())).copied().unwrap_or(f64::NAN),
                            4.0,
                            ms_of_pos(*a),
                            f64_from_usize(*l) * 60_000.0,
                        ]);
                    }
                }
                write_f64s(&dir.join(format!("blocks-{}.f64", cell.name)), &b)?;
            }
        }
    }
    if mode == Mode::Gate {
        write_month_files(o, &parts, &sel, &verd, &thr, &spear, &sm)?;
        write_e5_e7(o, &parts, &sel, &e5, &e7, [&ebar, &emiss])?;
    } else {
        fs::write(o.out.join("r3short.csv"), r3short)?;
    }
    sm.gate_wall_s = t0.elapsed().as_secs_f64();
    Ok(sm)
}

/// What a comparator could not do: the coin-parts with at least one refused fill, the ones where fewer than `n_c` fills have a finite rank (it refused fewer), the fills it lacked.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
struct ShortCount {
    coin_parts: usize,
    short: usize,
    missing: usize,
}

/// R3 / R3b: per coin of a part, drop the same number of fills as the cell refused, the ones with the HIGHEST `rank` value (R3: `natf`; R3b: `V_W`); ties: the earlier print, then the earlier row; a NaN value is never taken.
/// The second value is the `r3-short` count of spec § 6.
fn comparator_keep(p: &Part, vv: &[u8], rank: &[f64]) -> (Vec<bool>, ShortCount) {
    let mut keep = vec![true; p.sym.len()];
    let mut st = ShortCount::default();
    let mut by_coin: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (ri, s) in p.sym.iter().enumerate() {
        by_coin.entry(s.as_str()).or_default().push(ri);
    }
    for rows in by_coin.values() {
        let n_c = rows
            .iter()
            .filter(|&&ri| vv.get(ri).is_some_and(|&b| refused(b)))
            .count();
        let mut cand: Vec<usize> = rows
            .iter()
            .copied()
            .filter(|&ri| rank.get(ri).is_some_and(|x| x.is_finite()))
            .collect();
        cand.sort_by(|&a, &b| {
            let (na, nb) = (
                rank.get(a).copied().unwrap_or(f64::NAN),
                rank.get(b).copied().unwrap_or(f64::NAN),
            );
            nb.total_cmp(&na)
                .then(
                    p.t_in
                        .get(a)
                        .copied()
                        .unwrap_or(0)
                        .cmp(&p.t_in.get(b).copied().unwrap_or(0)),
                )
                .then(a.cmp(&b))
        });
        if n_c > 0 {
            st.coin_parts += 1;
            if cand.len() < n_c {
                st.short += 1;
                st.missing += n_c - cand.len();
            }
        }
        for &ri in cand.iter().take(n_c) {
            if let Some(k) = keep.get_mut(ri) {
                *k = false;
            }
        }
    }
    (keep, st)
}

/// E5 and E7 of the gate stage: `e5.csv` = per part and cell the fills refused at the print, at the decision second, at one reading only; `e7.csv` = per part and cell of C7c / C8 / C8q the shares of `S_W`.
fn write_e5_e7(
    o: &Opts,
    parts: &[Part],
    sel: &[usize],
    e5: &[[usize; 4]],
    e7: &[[usize; 4]],
    [ebar, emiss]: [&[[usize; 2]]; 2],
) -> Result<()> {
    let ncell = sel.len();
    // tick gate: the completed-minute-bar reading beside the tick reading, a check column (spec v7 § 3a), never a label
    let mut c = String::from("part,cell,fills,refused_tick,refused_completed_minute,differ\n");
    let mut mi = String::from("part,cell,fills,no_record,unknown_verdict\n");
    let mut a =
        String::from("part,cell,fills,refused_print,refused_decision,print_only,decision_only\n");
    let mut b = String::from("part,cell,fills,need_s,unknown,s_zero,s_between,s_ge\n");
    for (pi, p) in parts.iter().enumerate() {
        for (c, &ci) in sel.iter().enumerate() {
            let Some(cell) = o.cells.get(ci) else {
                continue;
            };
            if let Some(e) = e5.get(pi * ncell + c) {
                let _ = writeln!(
                    a,
                    "{},{},{},{},{},{},{}",
                    p.label,
                    cell.name,
                    p.sym.len(),
                    e[0],
                    e[1],
                    e[2],
                    e[3]
                );
            }
            if let (Some(need), Some(e)) = (spike_need(cell), e7.get(pi * ncell + c)) {
                let _ = writeln!(
                    b,
                    "{},{},{},{need},{},{},{},{}",
                    p.label,
                    cell.name,
                    e[0],
                    e[1],
                    e[2],
                    (e[0] - e[1]).saturating_sub(e[2] + e[3]),
                    e[3]
                );
            }
        }
    }
    if o.g42.is_some() {
        for (pi, p) in parts.iter().enumerate() {
            for (ci, &cell_ix) in sel.iter().enumerate() {
                let (Some(cell), Some(e), Some(b), Some(m)) = (
                    o.cells.get(cell_ix),
                    e5.get(pi * ncell + ci),
                    ebar.get(pi * ncell + ci),
                    emiss.get(pi * ncell + ci),
                ) else {
                    continue;
                };
                let _ = writeln!(
                    mi,
                    "{},{},{},{},{}",
                    p.label,
                    cell.name,
                    p.sym.len(),
                    m[0],
                    m[1]
                );
                let _ = writeln!(
                    c,
                    "{},{},{},{},{},{}",
                    p.label,
                    cell.name,
                    p.sym.len(),
                    if o.dec { e[1] } else { e[0] },
                    b[0],
                    b[1]
                );
            }
        }
        fs::write(o.out.join("ebar.csv"), c)?;
        fs::write(o.out.join("missing.csv"), mi)?;
    }
    fs::write(o.out.join("e5.csv"), a)?;
    fs::write(o.out.join("e7.csv"), b)?;
    Ok(())
}

/// Per cell over the coins of a month: no threshold, with a threshold, `Q` = the minimum of the fit values; and the `(cell, coin, tie mass, degenerate)` rows to report (spec v7 § 3).
struct ThrStats {
    nothr: Vec<usize>,
    with_thr: Vec<usize>,
    degen: Vec<usize>,
    rows: Vec<(usize, String, f64, bool)>,
}

/// The per-month files: the overlap of the cells (E8), the Spearman of `Y` against `ER`, the common fills of the two entry bases, the wall and the counts.
fn write_month_files(
    o: &Opts,
    parts: &[Part],
    sel: &[usize],
    verd: &[Vec<Vec<u8>>],
    thr: &ThrStats,
    spear: &BTreeMap<(String, usize), (usize, f64)>,
    sm: &Summary,
) -> Result<()> {
    // E8: a bitset of the refused fills (all parts of the month) per cell
    let total: usize = parts.iter().map(|p| p.sym.len()).sum();
    let words = total.div_ceil(64);
    let mut sets: Vec<Vec<u64>> = vec![vec![0u64; words]; sel.len()];
    let mut off = 0usize;
    for (pi, p) in parts.iter().enumerate() {
        for (c, set) in sets.iter_mut().enumerate() {
            if let Some(vv) = verd.get(pi).and_then(|v| v.get(c)) {
                for (ri, &b) in vv.iter().enumerate() {
                    if refused(b) {
                        let k = off + ri;
                        if let Some(w) = set.get_mut(k / 64) {
                            *w |= 1u64 << (k % 64);
                        }
                    }
                }
            }
        }
        off += p.sym.len();
    }
    let cnt = |a: &[u64]| -> usize { a.iter().map(|w| w.count_ones() as usize).sum() };
    let names: Vec<&str> = sel
        .iter()
        .filter_map(|&c| o.cells.get(c).map(|x| x.name.as_str()))
        .collect();
    let mut ov = String::from("cell_a,cell_b,n_a,n_b,inter,jaccard\n");
    for a in 0..sets.len() {
        for b in a + 1..sets.len() {
            let (Some(sa), Some(sb)) = (sets.get(a), sets.get(b)) else {
                continue;
            };
            let inter: usize = sa
                .iter()
                .zip(sb)
                .map(|(x, y)| (x & y).count_ones() as usize)
                .sum();
            let uni = cnt(sa) + cnt(sb) - inter;
            if uni > 0 {
                ov.push_str(&format!(
                    "{},{},{},{},{},{:.4}\n",
                    names.get(a).unwrap_or(&""),
                    names.get(b).unwrap_or(&""),
                    cnt(sa),
                    cnt(sb),
                    inter,
                    f64_from_usize(inter) / f64_from_usize(uni)
                ));
            }
        }
    }
    fs::write(o.out.join("overlap.csv"), ov)?;
    let mut sp = String::from("sym,w,n,spearman_y_er\n");
    for ((sym, w), (n, rho)) in spear {
        sp.push_str(&format!("{sym},{w},{n},{rho:.4}\n"));
    }
    fs::write(o.out.join("spearman.csv"), sp)?;
    // the common fills of the two entry bases at the same phase
    let key = |p: &Part, ri: usize| {
        format!(
            "{}|{}|{}",
            p.sym.get(ri).map_or("", String::as_str),
            p.t_in.get(ri).copied().unwrap_or(0),
            p.sd.get(ri).copied().unwrap_or(0.0)
        )
    };
    let mut cm = String::from("part_a,part_b,n_a,n_b,common,share_a,share_b\n");
    for (ia, a) in parts.iter().enumerate() {
        for b in parts.iter().skip(ia + 1) {
            if a.base == b.base || a.fills.phase != b.fills.phase {
                continue;
            }
            let ka: HashSet<String> = (0..a.sym.len()).map(|r| key(a, r)).collect();
            let kb: HashSet<String> = (0..b.sym.len()).map(|r| key(b, r)).collect();
            let c = ka.intersection(&kb).count();
            cm.push_str(&format!(
                "{},{},{},{},{},{:.4},{:.4}\n",
                a.label,
                b.label,
                ka.len(),
                kb.len(),
                c,
                f64_from_usize(c) / f64_from_usize(ka.len().max(1)),
                f64_from_usize(c) / f64_from_usize(kb.len().max(1))
            ));
        }
    }
    fs::write(o.out.join("common.csv"), cm)?;
    let mut w = format!(
        "gate stage: {:.2} s wall ({:.2} thread seconds) for {} cells x {} coins x {} fills, {} threads\n",
        sm.gate_wall_s,
        sm.coin_s,
        sm.cells,
        sm.coins,
        sm.fills,
        o.threads
    );
    w.push_str("cells with no threshold for a coin (coins):\n");
    for (c, n) in thr.nothr.iter().enumerate() {
        if *n > 0 {
            w.push_str(&format!("  {} {}\n", names.get(c).unwrap_or(&""), n));
        }
    }
    // spec v7 § 3: a cell is degenerate when >= `degen_share` of its coins with a threshold have Q = the minimum of the fit values
    w.push_str(&format!(
        "degenerate cells (>= {:.0} % of the coins with a threshold have Q = the minimum of the fit values; coins with Q = minimum / coins with a threshold):\n",
        CONSTS.degen_share * 100.0
    ));
    for (c, (&d, &n)) in thr.degen.iter().zip(&thr.with_thr).enumerate() {
        if d > 0 {
            let flag = f64_from_usize(d) >= CONSTS.degen_share * f64_from_usize(n.max(1));
            w.push_str(&format!(
                "  {} {}/{}{}\n",
                names.get(c).unwrap_or(&""),
                d,
                n,
                if flag { " DEGENERATE" } else { "" }
            ));
        }
    }
    let mut ts = String::from("cell,coin,tie_mass,degenerate\n");
    for (c, sym, mass, degen) in &thr.rows {
        ts.push_str(&format!(
            "{},{},{:.4},{}\n",
            names.get(*c).unwrap_or(&""),
            sym,
            mass,
            u8::from(*degen)
        ));
    }
    fs::write(o.out.join("ties.csv"), ts)?;
    if o.k42.is_some() {
        w.push_str(&format!(
            "coins without a k42 file (their K features are unknown): {}\n",
            sm.k_missing
        ));
    }
    if o.g42.is_some() {
        w.push_str(&format!(
            "tick gate (g42): the verdict reads the prints up to t_in - LAT; coins without a g42 file (all their verdicts unknown): {}\n",
            sm.g_missing
        ));
    }
    fs::write(o.out.join("wall.txt"), w)?;
    if o.e1 > 0 {
        fs::write(
            o.out.join("e1.txt"),
            format!(
                "E1 causality: {} gate minutes re-evaluated on a store cut at the minute, feature values that differ {} (expected 0); thresholds from a store cut at the month start: coin-features that differ {} (expected 0)\n",
                sm.e1_checked, sm.e1_differ, sm.e1_thr_differ
            ),
        )?;
    }
    fs::write(o.out.join("cells.tsv"), cells_tsv(&o.cells))?;
    Ok(())
}
