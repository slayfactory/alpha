//! TK-1125 retune run M-MACD, the tables (pre-registration Chronicle PS-1443, amendments PS-1444 (the critic's F1 - F6), PS-1445 (the one-day blind spot), PS-1446 (the drawdown axis and the cost pass); text
//! `kb/task/TK-1125/retune/result/run-m-macd/{prereg,amendment-1,amendment-2,amendment-3}.md`; В-339: every number is computed here, Python is not used).
//!
//! * `alpha-wickentry retune ladder-mm-fillstat --pass <dir>` reduces `<dir>/out/fills.tsv` into `<dir>/out/fillstat.tsv` (per cell: the lot statistics of `combos_tables.rs`, the worst position loss in $, the number of lots
//!   closed before the stop arms) BEFORE the fills are removed (the disk rule of § 7).
//! * `alpha-wickentry retune ladder-mm-tables --dir <root> --cells cells-m-macd.tsv --out <dir> [--phases 0,250,500,750]` reads the passes `M<chunk>-p<phase>` and writes the cell medians, the reading by slice
//!   (combo × X = 20 slices) with the labels of § 4 as amended, the headline rows, the titration curves, the stop reach and the cost-pass pick. With `--phases 0` it is the provisional p0 table (labelled so, not the reading).
//! * `alpha-wickentry retune ladder-mm-equal ...` prints the equality of § 2 (1) and (2).
//!
//! The reading rule (§ 4 + PS-1444 + PS-1445 + PS-1446), a label per slice, never a winner. A host beats R1 (= host 111) in a slice when its `calmar` (median phase) is above R1's AND the 5 % end of the paired band of the
//! difference is above 0 AND its median `ret_pct` > 0 AND its `calmar_month` is at least R1's in ≥ 2 of 3 blocks. FAMILY BAND (F2): per draw the maximum over the hosts of (draw difference − observed difference); a beater above the 95 %
//! quantile of that maximum is family-wise. The best plateau host = the plateau-supported beater (≥ half of its one-axis grid neighbours also beat R1) with the highest `calmar`; «the ladder matters» = it is family-wise, (R1 weak: it also beats
//! the slice's median host), Q4 ≥ 4 of 5 (B2 liquidations, B3 15-day gaps, B4 positive months and weeks, B5 highs, B6 worst position loss in % of the deposit at 5×) and it holds outside November (October and December `calmar_month` at least R1's).

use super::book::LOT_USD;
use super::combos_tables::{
    cal_of, id_of, medians, month_cal, parse_f, read_days, read_fills, read_risk, read_tsv, sc,
    FillStat, Rec,
};
use super::risk::{compose, DayRow};
use super::volcut::median;
use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

/// The levels of the grid axes (run M's grid, § 1), the stop levels and the combos.
pub const LS: [f64; 5] = [0.45, 0.525, 0.6, 0.7, 0.8];
pub const LR: [f64; 4] = [1.1, 1.15, 1.2, 1.25];
pub const LN: [f64; 4] = [9.0, 11.0, 13.0, 15.0];
pub const XS: [&str; 5] = ["0.1", "0.3", "0.5", "0.7", "1"];
pub const COMBOS: [&str; 4] = ["C1", "C2", "C3", "C4"];
/// The leverages of the deposit-loss axis (F1): the deposit at L× = `peak_notional_usd` / L.
const LEV: [f64; 4] = [2.0, 3.0, 5.0, 10.0];
/// The index of 23 Oct 2026 in the 79-day series (1 Oct = day 0): the one day that carries the OFF rows' whole max drawdown (PS-1445).
pub const DAY_OCT23: usize = 22;
/// The stop's grace window G (s) of the registered rows.
pub const G_S: f64 = 10.0;
const EPS: f64 = 1e-9;

/// What `retune ladder-mm-tables` reads.
pub struct LadderMmArgs {
    pub dir: PathBuf,
    pub cells: PathBuf,
    pub out: PathBuf,
    pub d0: f64,
    pub draws: usize,
    pub block: usize,
    pub seed: u64,
    pub phases: Vec<i64>,
    /// the reference hosts: R1 (run L's best, 111) and R2 (the run J ladder, 0)
    pub r1: u32,
    pub r2: u32,
}

// ---------------------------------------------------------------------------------------------------------------------------------
// small helpers

fn nf(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}

/// The value at the `p` percent rank of a sorted list.
fn quant(sorted: &[f64], p: usize) -> f64 {
    let n = sorted.len();
    if n == 0 {
        f64::NAN
    } else {
        at(sorted, (n * p / 100).min(n - 1))
    }
}

fn med(v: &[f64]) -> f64 {
    let w: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    median(&w)
}

/// The net per lot in bps of the lot's notional: `book.rs`'s `net_bps_fill` over a whole run (sum of net $ / (LOT_USD x lots)).
pub fn net_bps_of(net_usd: f64, lots: f64) -> f64 {
    if lots > 0.0 {
        1e4 * net_usd / (LOT_USD * lots)
    } else {
        f64::NAN
    }
}

fn pct_of(num: f64, den: f64) -> f64 {
    if den > EPS {
        100.0 * num / den
    } else {
        f64::NAN
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the cell table and the passes

/// One row of `cells-m-macd.tsv` (the generator's output; `id` is the row's id inside its chunk's pass).
#[derive(Clone, Debug)]
pub struct Def {
    pub chunk: usize,
    pub id: u32,
    pub host: u32,
    pub ls: f64,
    pub lk: f64,
    pub ln: f64,
    pub lr: f64,
    pub cap: f64,
    pub role: String,
    pub combo: String,
    pub setting: String,
    pub x: String,
}

/// A row with its data per phase.
#[derive(Clone, Debug)]
pub struct RowD {
    pub def: Def,
    pub ok: bool,
    pub risk: Vec<Rec>,
    pub days: Vec<Vec<DayRow>>,
    pub fs: Vec<FillStat>,
    /// per phase: the lots closed before the stop arms
    pub arm: Vec<f64>,
    pub med: Rec,
}

pub struct Table {
    pub rows: Vec<RowD>,
    pub by_key: HashMap<String, usize>,
    pub hosts: Vec<u32>,
    pub np: usize,
}

pub fn row_key(host: u32, role: &str, combo: &str, setting: &str, x: &str) -> String {
    format!("{host}|{role}|{combo}|{setting}|{x}")
}

impl Table {
    pub fn assemble(rows: Vec<RowD>, np: usize) -> Table {
        let by_key = rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                (
                    row_key(
                        r.def.host,
                        &r.def.role,
                        &r.def.combo,
                        &r.def.setting,
                        &r.def.x,
                    ),
                    i,
                )
            })
            .collect();
        let mut hosts: Vec<u32> = rows.iter().map(|r| r.def.host).collect();
        hosts.sort_unstable();
        hosts.dedup();
        Table {
            rows,
            by_key,
            hosts,
            np,
        }
    }
    fn find(&self, host: u32, role: &str, combo: &str, setting: &str, x: &str) -> Option<usize> {
        self.by_key
            .get(&row_key(host, role, combo, setting, x))
            .copied()
            .filter(|&i| self.rows.get(i).is_some_and(|r| r.ok))
    }
    fn row(&self, i: usize) -> Option<&RowD> {
        self.rows.get(i)
    }
}

pub fn read_defs(p: &Path) -> Result<Vec<Def>> {
    let (h, rows) = read_tsv(p)?;
    let ix = |n: &str| {
        h.iter()
            .position(|c| c == n)
            .ok_or_else(|| anyhow!("cells: no column {n}"))
    };
    let (ic, ii, ih) = (ix("chunk")?, ix("id")?, ix("host")?);
    let (ils, ilk, iln, ilr, icap) = (ix("ls")?, ix("lk")?, ix("ln")?, ix("lr")?, ix("cap")?);
    let (iro, ico, ise, ix_) = (ix("role")?, ix("combo")?, ix("setting")?, ix("X_pct")?);
    let g = |r: &Vec<String>, i: usize| r.get(i).cloned().unwrap_or_default();
    Ok(rows
        .iter()
        .map(|r| Def {
            chunk: g(r, ic).parse().unwrap_or(0),
            id: g(r, ii).parse().unwrap_or(0),
            host: g(r, ih).parse().unwrap_or(0),
            ls: parse_f(&g(r, ils)),
            lk: parse_f(&g(r, ilk)),
            ln: parse_f(&g(r, iln)),
            lr: parse_f(&g(r, ilr)),
            cap: parse_f(&g(r, icap)),
            role: g(r, iro),
            combo: g(r, ico),
            setting: g(r, ise),
            x: g(r, ix_),
        })
        .collect())
}

// ---------------------------------------------------------------------------------------------------------------------------------
// fillstat.tsv

const FS_HEAD: &str = "cell\tlots\tnet\tstop_n\tstop_net\th10\th30\th60\tbad_n\tbad_usd\tworst\thash\tlot_frac\tpos_frac\tpos_loss\tsl_med\tsl_p90\tsl_max\tpre_arm";

/// The lots closed before the stop arms, per cell: a lot whose exit time is before (the latest fill time of its position at or before that exit) + `g_ms`; the stop exits (`how` 4) never count.
pub fn read_pre_arm(p: &Path, g_ms: i64) -> Result<HashMap<u32, f64>> {
    let f = std::fs::File::open(p).with_context(|| format!("open {}", p.display()))?;
    let mut rd = BufReader::new(f);
    let mut head = String::new();
    rd.read_line(&mut head)?;
    let h: Vec<&str> = head.trim_end().split('\t').collect();
    let ix = |n: &str| {
        h.iter()
            .position(|c| *c == n)
            .ok_or_else(|| anyhow!("fills.tsv: no column {n}"))
    };
    let (ic, ij, ico, ip) = (ix("cell")?, ix("job")?, ix("coin")?, ix("pos")?);
    let (iti, ito, iho) = (ix("t_in_ms")?, ix("t_out_ms")?, ix("how")?);
    // (cell, position key, t_in, t_out, stop exit)
    let mut lots: Vec<(u32, u64, i64, i64, bool)> = Vec::new();
    let mut line = String::new();
    loop {
        line.clear();
        if rd.read_line(&mut line)? == 0 {
            break;
        }
        let f: Vec<&str> = line.trim_end().split('\t').collect();
        let g = |i: usize| f.get(i).copied().unwrap_or("");
        let mut ph = std::collections::hash_map::DefaultHasher::new();
        (g(ij), g(ico), g(ip)).hash(&mut ph);
        lots.push((
            id_of(parse_f(g(ic))),
            ph.finish(),
            g(iti).parse().unwrap_or(0),
            g(ito).parse().unwrap_or(0),
            g(iho).parse::<u8>().unwrap_or(0) == 4,
        ));
    }
    lots.sort_unstable_by_key(|l| (l.0, l.1, l.2));
    let mut out: HashMap<u32, f64> = HashMap::new();
    let mut i = 0;
    while i < lots.len() {
        let mut j = i;
        while lots.get(j).is_some_and(|l| {
            l.0 == lots.get(i).map_or(0, |a| a.0) && l.1 == lots.get(i).map_or(0, |a| a.1)
        }) {
            j += 1;
        }
        let grp = lots.get(i..j).unwrap_or(&[]);
        let tins: Vec<i64> = grp.iter().map(|l| l.2).collect();
        let cell = grp.first().map_or(0, |l| l.0);
        let e = out.entry(cell).or_insert(0.0);
        for l in grp {
            let k = tins.partition_point(|&t| t <= l.3);
            let tl = if k == 0 {
                l.2
            } else {
                tins.get(k - 1).copied().unwrap_or(l.2)
            };
            if !l.4 && l.3 < tl + g_ms {
                *e += 1.0;
            }
        }
        i = j.max(i + 1);
    }
    Ok(out)
}

/// `fills.tsv` of a pass -> `fillstat.tsv` next to it; returns the number of cells.
pub fn cmd_fillstat(pass: &Path, g_s: f64) -> Result<usize> {
    let fills = pass.join("out/fills.tsv");
    let fs = read_fills(&fills, &HashMap::new())?;
    let g_ms: i64 = format!("{:.0}", g_s * 1000.0).parse().unwrap_or(10_000);
    let arm = read_pre_arm(&fills, g_ms)?;
    let mut ids: Vec<u32> = fs.keys().copied().collect();
    ids.sort_unstable();
    let mut s = String::new();
    s.push_str(FS_HEAD);
    s.push('\n');
    for id in &ids {
        if let Some(f) = fs.get(id) {
            let _ = writeln!(
                s,
                "{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                f.lots,
                f.net,
                f.stop_n,
                f.stop_net,
                f.h10,
                f.h30,
                f.h60,
                f.bad_n,
                f.bad_usd,
                f.worst,
                f.hash,
                f.lot_frac,
                f.pos_frac,
                f.pos_loss,
                f.sl_med,
                f.sl_p90,
                f.sl_max,
                arm.get(id).copied().unwrap_or(0.0)
            );
        }
    }
    std::fs::write(pass.join("out/fillstat.tsv"), s)?;
    Ok(ids.len())
}

/// `fillstat.tsv` of a pass: the statistics and the pre-arm lot count of every cell.
pub fn read_fillstat(p: &Path) -> Result<HashMap<u32, (FillStat, f64)>> {
    let (h, rows) = read_tsv(p)?;
    let ix = |n: &str| {
        h.iter()
            .position(|c| c == n)
            .ok_or_else(|| anyhow!("fillstat: no column {n}"))
    };
    let names = [
        "lots", "net", "stop_n", "stop_net", "h10", "h30", "h60", "bad_n", "bad_usd", "worst",
        "lot_frac", "pos_frac", "pos_loss", "sl_med", "sl_p90", "sl_max", "pre_arm",
    ];
    let cols: Vec<usize> = names.iter().map(|n| ix(n)).collect::<Result<_>>()?;
    let (icell, ihash) = (ix("cell")?, ix("hash")?);
    let mut out = HashMap::new();
    for r in &rows {
        let v: Vec<f64> = cols
            .iter()
            .map(|&i| parse_f(r.get(i).map_or("", String::as_str)))
            .collect();
        let g = |k: usize| at(&v, k);
        let f = FillStat {
            lots: g(0),
            net: g(1),
            stop_n: g(2),
            stop_net: g(3),
            h10: g(4),
            h30: g(5),
            h60: g(6),
            bad_n: g(7),
            bad_usd: g(8),
            worst: g(9),
            hash: r.get(ihash).and_then(|s| s.parse().ok()).unwrap_or(0),
            lot_frac: g(10),
            pos_frac: g(11),
            sl_med: g(13),
            sl_p90: g(14),
            sl_max: g(15),
            pos_loss: g(12),
            unarmed: 0.0,
            mae_p90: f64::NAN,
            mae_max: f64::NAN,
            gap_med: f64::NAN,
            gap_max: f64::NAN,
            ..FillStat::default()
        };
        out.insert(
            id_of(parse_f(r.get(icell).map_or("", String::as_str))),
            (f, g(16)),
        );
    }
    Ok(out)
}

/// The statistics of a pass: `fillstat.tsv` when it exists, else reduced from `fills.tsv` now.
fn pass_fs(pass: &Path) -> Result<HashMap<u32, (FillStat, f64)>> {
    let p = pass.join("out/fillstat.tsv");
    if p.exists() {
        return read_fillstat(&p);
    }
    cmd_fillstat(pass, G_S)?;
    read_fillstat(&p)
}

/// Every row of the table with its phases' data (a missing cell in any phase makes the row `ok = false`).
pub fn load(a: &LadderMmArgs) -> Result<Table> {
    let defs = read_defs(&a.cells)?;
    let nchunk = defs.iter().map(|d| d.chunk).max().map_or(0, |m| m + 1);
    // per (chunk, phase index): risk, days, fillstat
    type PassData = (
        HashMap<u32, Rec>,
        HashMap<u32, Vec<DayRow>>,
        HashMap<u32, (FillStat, f64)>,
    );
    let mut passes: HashMap<(usize, usize), PassData> = HashMap::new();
    for c in 0..nchunk {
        for (pi, ph) in a.phases.iter().enumerate() {
            let d = a.dir.join(format!("M{c}-p{ph}"));
            passes.insert(
                (c, pi),
                (
                    read_risk(&d.join("out/risk.tsv"))?,
                    read_days(&d.join("out/risk-days.tsv"))?,
                    pass_fs(&d)?,
                ),
            );
        }
    }
    let np = a.phases.len();
    let rows = defs
        .into_iter()
        .map(|def| {
            let mut risk = Vec::new();
            let mut days = Vec::new();
            let mut fs = Vec::new();
            let mut arm = Vec::new();
            let mut ok = true;
            for pi in 0..np {
                let pd = passes.get(&(def.chunk, pi));
                let r = pd.and_then(|p| p.0.get(&def.id)).cloned();
                let dy = pd.and_then(|p| p.1.get(&def.id)).cloned();
                let f = pd.and_then(|p| p.2.get(&def.id)).cloned();
                match (r, dy, f) {
                    (Some(r), Some(dy), Some(f)) => {
                        risk.push(r);
                        days.push(dy);
                        fs.push(f.0);
                        arm.push(f.1);
                    }
                    _ => ok = false,
                }
            }
            let med = if ok { medians(&risk) } else { Rec::new() };
            RowD {
                def,
                ok,
                risk,
                days,
                fs,
                arm,
                med,
            }
        })
        .collect();
    Ok(Table::assemble(rows, np))
}

// ---------------------------------------------------------------------------------------------------------------------------------
// metrics of a row

#[derive(Clone, Debug, Default)]
pub struct Mx {
    pub ret: f64,
    pub dd_usd: f64,
    pub dd_pct: f64,
    pub calmar: f64,
    pub ex23: f64,
    pub ex23_share: f64,
    pub pos_m: f64,
    pub pos_w: f64,
    pub hi: f64,
    pub gap_h: f64,
    pub gap15: f64,
    pub liq: [f64; 3],
    pub wipe: f64,
    pub peak: f64,
    pub pos_loss: f64,
    pub dep_loss: [f64; 4],
    pub dep_dd: [f64; 4],
    pub month: [f64; 3],
    pub calm_m: [f64; 3],
    pub arm_share: f64,
    pub lots: f64,
    pub stop_n: f64,
    pub net_bps: f64,
}

fn mlist(r: &RowD, key: &str, b: usize) -> f64 {
    med(&r
        .risk
        .iter()
        .map(|x| {
            x.get(key)
                .and_then(|v| v.get(b))
                .copied()
                .unwrap_or(f64::NAN)
        })
        .collect::<Vec<f64>>())
}

pub fn mx(r: &RowD, d0: f64) -> Mx {
    let m = &r.med;
    let peak = sc(m, "peak_notional_usd");
    let dd_usd = sc(m, "dd_usd");
    let pos_loss = med(&r.fs.iter().map(|f| f.pos_loss).collect::<Vec<f64>>());
    let mut o = Mx {
        ret: sc(m, "ret_pct"),
        dd_usd,
        dd_pct: sc(m, "dd_pct"),
        calmar: sc(m, "calmar"),
        pos_m: sc(m, "pos_months"),
        pos_w: sc(m, "pos_weeks_pct"),
        hi: sc(m, "hi_days"),
        gap_h: sc(m, "gap_max_h"),
        gap15: sc(m, "gap_over_15d"),
        liq: [sc(m, "liq_iso2"), sc(m, "liq_iso3"), sc(m, "liq_iso5")],
        wipe: sc(m, "wipe_2500"),
        peak,
        pos_loss,
        ..Mx::default()
    };
    for (k, l) in LEV.iter().enumerate() {
        let dep = peak / l;
        if let (Some(a), Some(b)) = (o.dep_loss.get_mut(k), o.dep_dd.get_mut(k)) {
            *a = pct_of(pos_loss, dep);
            *b = pct_of(dd_usd, dep);
        }
    }
    for b in 0..3 {
        if let (Some(a), Some(c)) = (o.month.get_mut(b), o.calm_m.get_mut(b)) {
            *a = mlist(r, "month_pct", b);
            *c = mlist(r, "calmar_month", b);
        }
    }
    // without 23 Oct (PS-1445 (b)): the day removed, the rest chained from D0, per phase
    let (mut ex, mut sh) = (Vec::new(), Vec::new());
    for (dy, rk) in r.days.iter().zip(&r.risk) {
        let kept: Vec<DayRow> = dy
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != DAY_OCT23)
            .map(|(_, d)| *d)
            .collect();
        let (ret, dd) = compose(&kept, d0);
        ex.push(cal_of(ret, dd));
        let full = sc(rk, "dd_usd");
        sh.push(
            dy.get(DAY_OCT23)
                .map_or(f64::NAN, |d| pct_of(d.dd_in, full)),
        );
    }
    o.ex23 = med(&ex);
    o.ex23_share = med(&sh);
    let lots = med(&r.fs.iter().map(|f| f.lots).collect::<Vec<f64>>());
    o.lots = lots;
    o.stop_n = med(&r.fs.iter().map(|f| f.stop_n).collect::<Vec<f64>>());
    o.arm_share = med(&r
        .arm
        .iter()
        .zip(&r.fs)
        .map(|(a, f)| pct_of(*a, f.lots))
        .collect::<Vec<f64>>());
    // the book's `net_bps_fill` over the whole run = 1e4 x the lots' net / (LOT_USD x lots); `risk.tsv` has no such column, the fill statistics carry both sums (the same $ as the book's blocks)
    o.net_bps = med(&r
        .fs
        .iter()
        .map(|f| net_bps_of(f.net, f.lots))
        .collect::<Vec<f64>>());
    o
}

/// A row's book key (per phase): the lots and the order-independent hash of the lots.
pub fn book_key(r: &RowD) -> Vec<u64> {
    r.fs.iter()
        .map(|f| f.hash ^ f.lots.to_bits().rotate_left(17))
        .collect()
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the bootstrap: (return $, max drawdown $) per draw and phase

pub type Bt = Vec<Vec<(f64, f64)>>;

pub fn boot_of(days: &[Vec<DayRow>], idxs: &[Vec<usize>], d0: f64) -> Bt {
    let mut buf: Vec<DayRow> = Vec::new();
    idxs.iter()
        .map(|idx| {
            days.iter()
                .map(|ds| {
                    buf.clear();
                    buf.extend(idx.iter().filter_map(|&i| ds.get(i).copied()));
                    compose(&buf, d0)
                })
                .collect()
        })
        .collect()
}

/// Per draw: the median over the phases of the difference of `calmar` (a minus b).
fn dcal(a: &Bt, b: &Bt) -> Vec<f64> {
    a.iter()
        .zip(b)
        .map(|(x, y)| {
            med(&x
                .iter()
                .zip(y)
                .map(|(p, q)| cal_of(p.0, p.1) - cal_of(q.0, q.1))
                .collect::<Vec<f64>>())
        })
        .collect()
}

/// Per draw: the median over the phases of the difference of the max drawdown in $ (a minus b).
fn ddd(a: &Bt, b: &Bt) -> Vec<f64> {
    a.iter()
        .zip(b)
        .map(|(x, y)| {
            med(&x
                .iter()
                .zip(y)
                .map(|(p, q)| p.1 - q.1)
                .collect::<Vec<f64>>())
        })
        .collect()
}

fn sorted(v: &[f64]) -> Vec<f64> {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    s
}

/// The 95 % quantile of the per-draw maximum over the hosts of (draw difference − observed difference): the family band (F2).
pub fn family_q95(dist: &[Vec<f64>], obs: &[f64]) -> f64 {
    let nd = dist.iter().map(Vec::len).min().unwrap_or(0);
    let mx: Vec<f64> = (0..nd)
        .map(|b| {
            dist.iter()
                .zip(obs)
                .map(|(d, o)| at(d, b) - o)
                .fold(f64::NEG_INFINITY, f64::max)
        })
        .collect();
    quant(&sorted(&mx), 95)
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the grid

/// The level index of `v` in `levels` (None when it is not a level).
fn lvl(levels: &[f64], v: f64) -> Option<usize> {
    levels.iter().position(|l| (l - v).abs() < 1e-9)
}

/// A grid host's coordinates (`ls`, `lr`, `ln` level indexes); the hosts 1 – 240 are the grid, the centre row 0 and the references are not.
pub fn grid_of(d: &Def) -> Option<(usize, usize, usize)> {
    if !(1..=240).contains(&d.host) {
        return None;
    }
    Some((lvl(&LS, d.ls)?, lvl(&LR, d.lr)?, lvl(&LN, d.ln)?))
}

fn coords(t: &Table) -> BTreeMap<u32, (usize, usize, usize)> {
    t.rows
        .iter()
        .filter_map(|r| grid_of(&r.def).map(|c| (r.def.host, c)))
        .collect()
}

/// The one-axis neighbours (one step in `ls`, `lr` or `ln`, the other two equal) of a grid host.
pub fn neighbours(cs: &BTreeMap<u32, (usize, usize, usize)>, h: u32) -> Vec<u32> {
    let Some(&(a, b, c)) = cs.get(&h) else {
        return Vec::new();
    };
    cs.iter()
        .filter(|(_, &(x, y, z))| {
            let d = x.abs_diff(a) + y.abs_diff(b) + z.abs_diff(c);
            d == 1
        })
        .map(|(k, _)| *k)
        .collect()
}

fn edge_of(c: (usize, usize, usize)) -> Vec<&'static str> {
    let mut v = Vec::new();
    if c.0 == 0 {
        v.push("ls 0.45 -> next 0.375");
    }
    if c.0 + 1 == LS.len() {
        v.push("ls 0.8 -> next 0.9");
    }
    if c.1 == 0 {
        v.push("lr 1.1 -> next 1.05");
    }
    if c.1 + 1 == LR.len() {
        v.push("lr 1.25 -> next 1.3");
    }
    if c.2 == 0 {
        v.push("ln 9 -> next 7");
    }
    if c.2 + 1 == LN.len() {
        v.push("ln 15 -> next 16 (the code's limit of 16 rungs)");
    }
    v
}

// ---------------------------------------------------------------------------------------------------------------------------------
// one slice

#[derive(Clone, Debug)]
pub struct HostRes {
    pub host: u32,
    pub row: usize,
    pub cal: f64,
    /// the observed difference of `calmar` against R1
    pub diff: f64,
    pub lo: f64,
    pub beat: bool,
    pub fw: bool,
    pub months_ok: usize,
    pub out_nov: bool,
    /// the share of the draws in which the row's max drawdown is below R1's / R2's (%)
    pub dd_lo_r1: f64,
    pub dd_lo_r2: f64,
}

#[derive(Clone, Debug)]
pub struct Plat {
    pub host: u32,
    pub row: usize,
    pub fw: bool,
    /// None when R1 is not weak
    pub med_ok: Option<bool>,
    pub q4: [bool; 5],
    pub out_nov: bool,
}

#[derive(Clone, Debug)]
pub struct SliceRes {
    pub combo: String,
    pub x: String,
    pub r1: usize,
    pub r2: Option<usize>,
    pub n_hosts: usize,
    pub r1_rank: usize,
    pub r1_weak: bool,
    pub n_beat: usize,
    pub n_fw: usize,
    pub q95: f64,
    pub hosts: Vec<HostRes>,
    pub best_any: Option<usize>,
    pub plat: Option<Plat>,
    pub label: &'static str,
    pub why: Vec<String>,
    pub edge: Vec<&'static str>,
    pub dd95_r1: (usize, usize),
    pub dd95_r2: (usize, usize),
}

fn months_ok(h: &RowD, r: &RowD) -> (usize, bool) {
    let mut n = 0;
    let mut ge = [false; 3];
    for (b, g) in ge.iter_mut().enumerate() {
        let hm: Vec<f64> = h.risk.iter().map(|x| month_cal(x, b)).collect();
        let rm: Vec<f64> = r.risk.iter().map(|x| month_cal(x, b)).collect();
        *g = median(&hm) >= median(&rm);
        n += usize::from(*g);
    }
    (
        n,
        ge.first().copied().unwrap_or(false) && ge.get(2).copied().unwrap_or(false),
    )
}

/// B2 – B6 of Q4 (F4) of a row against R1's.
pub fn q4_of(c: &Mx, cm: &Rec, r: &Mx, rm: &Rec) -> [bool; 5] {
    let b2 = c.liq.iter().zip(&r.liq).all(|(x, y)| x <= y) && c.wipe <= r.wipe;
    let b3 = c.gap15 <= r.gap15;
    let b4 = sc(cm, "pos_months") >= sc(rm, "pos_months") && c.pos_w >= r.pos_w;
    let b5 = c.hi >= r.hi && c.gap_h <= r.gap_h;
    let b6 = at(&c.dep_loss, 2) <= at(&r.dep_loss, 2);
    [b2, b3, b4, b5, b6]
}

pub fn read_slice(
    t: &Table,
    boots: &[Option<Bt>],
    combo: &str,
    x: &str,
    a: &LadderMmArgs,
    mxs: &[Option<Mx>],
) -> Option<SliceRes> {
    let find = |h: u32| t.find(h, "combo", combo, "default", x);
    let r1 = find(a.r1)?;
    let r2 = find(a.r2);
    let b1 = boots.get(r1).and_then(Option::as_ref)?;
    let m1 = mxs.get(r1).and_then(Option::as_ref)?;
    let r1d = t.row(r1)?;
    let cs = coords(t);
    let others: Vec<(u32, usize)> = t
        .hosts
        .iter()
        .filter(|&&h| h != a.r1)
        .filter_map(|&h| find(h).map(|i| (h, i)))
        .collect();
    let all_n = others.len() + 1;
    // the distributions against R1
    let dists: Vec<Vec<f64>> = others
        .iter()
        .map(|(_, i)| {
            boots
                .get(*i)
                .and_then(Option::as_ref)
                .map_or(Vec::new(), |b| dcal(b, b1))
        })
        .collect();
    let obs: Vec<f64> = others
        .iter()
        .map(|(_, i)| {
            mxs.get(*i)
                .and_then(Option::as_ref)
                .map_or(f64::NAN, |m| m.calmar - m1.calmar)
        })
        .collect();
    let q95 = family_q95(&dists, &obs);
    let r2b = r2.and_then(|i| boots.get(i).and_then(Option::as_ref));
    let mut hosts: Vec<HostRes> = Vec::new();
    for (((h, i), d), o) in others.iter().zip(&dists).zip(&obs) {
        let (Some(rd), Some(m)) = (t.row(*i), mxs.get(*i).and_then(Option::as_ref)) else {
            continue;
        };
        let lo = quant(&sorted(d), 5);
        let (mo, on) = months_ok(rd, r1d);
        let beat = *o > 0.0 && lo > 0.0 && m.ret > 0.0 && mo >= 2;
        let bh = boots.get(*i).and_then(Option::as_ref);
        let share = |other: Option<&Bt>| match (bh, other) {
            (Some(bh), Some(ob)) => {
                let dd = ddd(bh, ob);
                100.0 * nf(dd.iter().filter(|v| **v < 0.0).count()) / nf(dd.len().max(1))
            }
            _ => f64::NAN,
        };
        hosts.push(HostRes {
            host: *h,
            row: *i,
            cal: m.calmar,
            diff: *o,
            lo,
            beat,
            fw: beat && *o > q95,
            months_ok: mo,
            out_nov: on,
            dd_lo_r1: share(Some(b1)),
            dd_lo_r2: share(r2b),
        });
    }
    // R1 rank among all hosts by calmar (1 = best)
    let mut cals: Vec<(f64, u32)> = hosts.iter().map(|h| (h.cal, h.host)).collect();
    cals.push((m1.calmar, a.r1));
    cals.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)));
    let r1_rank = 1 + cals.iter().filter(|c| c.0 > m1.calmar).count();
    let r1_weak = r1_rank > all_n / 2;
    let med_host = cals.get(all_n / 2 - usize::from(all_n >= 2)).map(|c| c.1);
    let beat_set: HashSet<u32> = hosts.iter().filter(|h| h.beat).map(|h| h.host).collect();
    let n_beat = beat_set.len();
    let n_fw = hosts.iter().filter(|h| h.fw).count();
    // plateau: grid host that beats R1 and at least half of whose neighbours also beat R1
    let plateau = |h: u32| {
        let nb = neighbours(&cs, h);
        !nb.is_empty() && 2 * nb.iter().filter(|n| beat_set.contains(n)).count() >= nb.len()
    };
    let best_plat = hosts
        .iter()
        .filter(|h| h.beat && cs.contains_key(&h.host) && plateau(h.host))
        .max_by(|p, q| p.cal.total_cmp(&q.cal).then(q.host.cmp(&p.host)));
    let best_any = hosts
        .iter()
        .max_by(|p, q| p.cal.total_cmp(&q.cal).then(q.host.cmp(&p.host)))
        .map(|h| h.row);
    let plat = best_plat.and_then(|bp| {
        let bm = mxs.get(bp.row).and_then(Option::as_ref)?;
        let rd = t.row(bp.row)?;
        let med_ok = if r1_weak {
            med_host.and_then(|mh| {
                let mi = find(mh)?;
                let mb = boots.get(mi).and_then(Option::as_ref)?;
                let bb = boots.get(bp.row).and_then(Option::as_ref)?;
                let mm = mxs.get(mi).and_then(Option::as_ref)?;
                Some(bm.calmar > mm.calmar && quant(&sorted(&dcal(bb, mb)), 5) > 0.0)
            })
        } else {
            None
        };
        Some(Plat {
            host: bp.host,
            row: bp.row,
            fw: bp.fw,
            med_ok: if r1_weak {
                Some(med_ok.unwrap_or(false))
            } else {
                None
            },
            q4: q4_of(bm, &rd.med, m1, &r1d.med),
            out_nov: bp.out_nov,
        })
    });
    let mut why = Vec::new();
    let label = match (&plat, n_beat) {
        (_, 0) => "no",
        (None, _) => {
            why.push("no plateau-supported beater".to_string());
            "partly"
        }
        (Some(p), _) => {
            let k = p.q4.iter().filter(|&&b| b).count();
            if !p.fw {
                why.push("best plateau host is not family-wise".to_string());
            }
            if p.med_ok == Some(false) {
                why.push("R1 weak: not above the median host".to_string());
            }
            if k < 4 {
                why.push(format!("Q4 {k} of 5"));
            }
            if !p.out_nov {
                why.push("does not hold outside November".to_string());
            }
            if why.is_empty() {
                "the ladder matters"
            } else {
                "partly"
            }
        }
    };
    let edge = plat
        .as_ref()
        .and_then(|p| cs.get(&p.host))
        .map_or(Vec::new(), |c| edge_of(*c));
    let dd95 = |f: fn(&HostRes) -> f64| {
        let v: Vec<&HostRes> = hosts.iter().filter(|h| f(h) >= 95.0).collect();
        (v.len(), v.iter().filter(|h| h.diff > 0.0).count())
    };
    Some(SliceRes {
        combo: combo.to_string(),
        x: x.to_string(),
        r1,
        r2,
        n_hosts: all_n,
        r1_rank,
        r1_weak,
        n_beat,
        n_fw,
        q95,
        best_any,
        plat,
        label,
        why,
        edge,
        dd95_r1: dd95(|h| h.dd_lo_r1),
        dd95_r2: dd95(|h| h.dd_lo_r2),
        hosts,
    })
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the thesis label

/// The thesis label of § 4: from the slice labels and the best plateau hosts of the «matters» slices.
pub fn thesis_label(
    slices: &[(String, String, &'static str, Option<u32>)],
    cs: &BTreeMap<u32, (usize, usize, usize)>,
) -> &'static str {
    let matters: Vec<&(String, String, &'static str, Option<u32>)> = slices
        .iter()
        .filter(|s| s.2 == "the ladder matters")
        .collect();
    let partly = slices.iter().filter(|s| s.2 == "partly").count();
    let combos: HashSet<&str> = matters.iter().map(|s| s.0.as_str()).collect();
    let xs: HashSet<&str> = matters.iter().map(|s| s.1.as_str()).collect();
    let family = cs.keys().any(|&h| {
        let fam: HashSet<u32> = std::iter::once(h).chain(neighbours(cs, h)).collect();
        let cb: HashSet<&str> = matters
            .iter()
            .filter(|s| s.3.is_some_and(|p| fam.contains(&p)))
            .map(|s| s.0.as_str())
            .collect();
        cb.len() >= 2
    });
    if matters.len() >= 12 && combos.len() >= 3 && xs.len() >= 3 && family {
        "supported"
    } else if !matters.is_empty() || partly >= 8 {
        "partly"
    } else {
        "not on these axes"
    }
}

/// Pearson correlation of two vectors (NaN when one is constant).
pub fn pearson(a: &[f64], b: &[f64]) -> f64 {
    let n = nf(a.len().min(b.len()));
    if n < 2.0 {
        return f64::NAN;
    }
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        sab += (x - ma) * (y - mb);
        saa += (x - ma) * (x - ma);
        sbb += (y - mb) * (y - mb);
    }
    if saa < EPS || sbb < EPS {
        f64::NAN
    } else {
        sab / (saa * sbb).sqrt()
    }
}
