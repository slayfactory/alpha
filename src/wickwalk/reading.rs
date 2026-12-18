//! TK-1125 R7 (prereg PS-1418 § 4 – § 5, amendment PS-1419): the thesis counts a / b / c and the label L0 – L4 of the second month, decided by code (the walker runs of the three cells + the MTM selection null).
//!
//! `alpha-wick reading --runs RUNS.tsv --null mtm-null.csv --out DIR [--ctrl ctrl-live] [--base stk-rgk0.25] [--test stk-rgk0.25-offw]`: `RUNS.tsv` = the lines of `alpha-wick tables` (`label base phase_ms fills_path run_dir`), the labels are the
//! labels of the selnull rows. The null's own flags decide (strict `<` at full precision, `selnull::summary_row`); every number the module computes itself (the cells' largest MTM dd, the fills, the money ex-UAI) is checked against the null's
//! row and a mismatch stops the reading.
//!
//! * `n` = fills(`base`) − fills(`test`) of the part. L0 first: `n = 0` at ≥ 4 of 8 parts.
//! * `a` = parts with `n > 0` and the MTM dd of `test` (largest over the coins with a capital, UAIUSDT included) strictly below the null's p5.
//! * `b` = DISTINCT worst coins of `ctrl` (the coin with the largest MTM dd) at the parts counted in `a`, counted only where that coin's own MTM dd is lower under `test` than under `ctrl`.
//! * `c` = parts with money ex-UAI of `test` ≥ the null's p50 (`n = 0`: equal, counts).
//! * Beside, no label of its own: `a0` (dd of `test` below `ctrl`), `w5` against the null, the money of all coins, the fills kept, the worst coin of every cell, the coins that fall by ≥ 1 pp, the clusters (coin, window) `test` removes that change a coin's dd, the parts at which the rung stop (`how` 19) closed a fill of the worst coin of `ctrl` in `base`.

use super::io::{read_f64, read_fills, FillsFile};
use super::num::{f64_from_usize, i64_from_f64, u32_from_f64, usize_from_f64};
use super::tables::{read_runs, RunSpec, UAI};
use crate::wicknull::stats::percentile;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const POS: f64 = 500.0;
/// `how` of the rung stop (the stack stop at the stop level of a leg, `P_RGK`).
pub const HOW_RUNG: i64 = 19;
/// Every `how` of an exit stop of the walker.
const HOW_STOPS: [i64; 5] = [8, 9, 17, 19, 20];
/// The parts of the thesis: 2 bases × 4 phases.
pub const PARTS: usize = 8;
const DAY_MS: i64 = 86_400_000;

type Key = (u32, i64, i64, usize);

/// What one cell did to one coin in one part.
#[derive(Clone, Debug, Default)]
pub struct CoinRows {
    /// `(t_out ms, net bps, mfe bps, mae bps)` of every fill
    pub fills: Vec<(i64, f64, f64, f64)>,
    pub rung: usize,
    pub stopped: usize,
}

/// One cell of one part.
#[derive(Clone, Debug, Default)]
pub struct CellPart {
    pub fills: usize,
    pub money_ex: f64,
    pub money_all: f64,
    /// MTM drawdown in % of the coin's capital, the coins that have a capital
    pub dd: BTreeMap<String, f64>,
    pub coins: BTreeMap<String, CoinRows>,
    pub keys: HashMap<Key, usize>,
}

impl CellPart {
    /// The largest dd and its coin (a tie: the first by name).
    pub fn worst(&self) -> (f64, String) {
        let mut best = (f64::NEG_INFINITY, String::new());
        for (c, v) in &self.dd {
            if *v > best.0 {
                best = (*v, c.clone());
            }
        }
        if best.1.is_empty() {
            (0.0, "-".to_string())
        } else {
            best
        }
    }
    /// The sum of the five largest coin dd without UAIUSDT.
    pub fn w5(&self) -> f64 {
        let mut v: Vec<f64> = self
            .dd
            .iter()
            .filter(|(c, _)| c.as_str() != UAI)
            .map(|(_, x)| *x)
            .collect();
        v.sort_by(|a, b| b.total_cmp(a));
        v.iter().take(5).sum()
    }
}

/// The rows of one cell of a walk (`rows`: 13 columns, `m`: 7 columns) in the part of the fills file `ff`.
pub fn cell_part(
    ff: &FillsFile,
    names: &[String],
    rows: &[Vec<f64>],
    m: &[Vec<f64>],
    cell: &str,
) -> Result<CellPart> {
    let ci = names
        .iter()
        .position(|n| n == cell)
        .ok_or_else(|| anyhow!("the run has no cell {cell}"))?;
    let mut cap: HashMap<u32, f64> = HashMap::new();
    for r in &ff.rows {
        cap.entry(r.coin).or_insert(r.cap);
    }
    let sym = |c: u32| ff.syms.get(&c).cloned().unwrap_or_default();
    let mut out = CellPart::default();
    for r in rows {
        let [c, coin, d, src, ie, _kx, t_out, _p, how, net, mfe, mae, ..] = r.as_slice() else {
            continue; // `read_f64` hands over whole rows of 13 columns
        };
        if usize_from_f64(*c) != ci {
            continue;
        }
        let how = i64_from_f64(*how);
        if how < 0 {
            continue; // a fill the ladder-off drops is not a fill
        }
        let coin = u32_from_f64(*coin);
        let s = sym(coin);
        let money = POS * net / 1e4;
        out.fills += 1;
        out.money_all += money;
        if s != UAI {
            out.money_ex += money;
        }
        *out.keys
            .entry((
                coin,
                i64_from_f64(*d),
                i64_from_f64(*src),
                usize_from_f64(*ie),
            ))
            .or_default() += 1;
        let cr = out.coins.entry(s).or_default();
        cr.fills.push((i64_from_f64(*t_out), *net, *mfe, *mae));
        if HOW_STOPS.contains(&how) {
            cr.stopped += 1;
        }
        if how == HOW_RUNG {
            cr.rung += 1;
        }
    }
    for r in m {
        let [c, coin, dd_mtm, ..] = r.as_slice() else {
            continue; // `read_f64` hands over whole rows of 7 columns
        };
        if usize_from_f64(*c) != ci {
            continue;
        }
        let coin = u32_from_f64(*coin);
        let cp = cap.get(&coin).copied().unwrap_or(0.0);
        if cp <= 0.0 {
            continue; // a coin with no capital is in no ranking
        }
        let v = dd_mtm / cp * 100.0;
        let e = out.dd.entry(sym(coin)).or_insert(0.0);
        if v > *e {
            *e = v;
        }
    }
    Ok(out)
}

/// One row of `mtm-null.csv`: the label and every column by its header.
#[derive(Clone, Debug)]
pub struct NullRow {
    pub label: String,
    pub v: HashMap<String, f64>,
}

impl NullRow {
    pub fn get(&self, k: &str) -> Result<f64> {
        self.v
            .get(k)
            .copied()
            .ok_or_else(|| anyhow!("{}: the null has no column {k}", self.label))
    }
}

pub fn read_null(path: &Path) -> Result<Vec<NullRow>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("{} is empty", path.display()))?
        .split(',')
        .collect();
    let mut out = Vec::new();
    for ln in lines.filter(|l| !l.is_empty()) {
        let f: Vec<&str> = ln.split(',').collect();
        if f.len() != head.len() {
            bail!(
                "{}: a row has {} fields, the header {}",
                path.display(),
                f.len(),
                head.len()
            );
        }
        let mut v = HashMap::new();
        for (h, x) in head.iter().zip(&f).skip(1) {
            v.insert(
                (*h).to_string(),
                x.parse::<f64>()
                    .with_context(|| format!("column {h}: {x}"))?,
            );
        }
        out.push(NullRow {
            label: f.first().copied().unwrap_or_default().to_string(),
            v,
        });
    }
    Ok(out)
}

/// A coin whose own dd differs between two cells.
#[derive(Clone, Debug)]
pub struct CoinMove {
    pub coin: String,
    pub from: f64,
    pub to: f64,
    /// windows (D, src) of the coin that lost a fill (only for the `base` -> `test` move)
    pub windows: usize,
    pub removed: usize,
}

/// One part, read.
#[derive(Clone, Debug)]
pub struct PartRead {
    pub label: String,
    pub base: String,
    pub phase_ms: i64,
    pub ctrl: CellPart,
    pub stk: CellPart,
    pub off: CellPart,
    pub n: usize,
    pub added: usize,
    pub null_p5: f64,
    pub null_w5_p5: f64,
    pub null_money_p50: f64,
    pub a: bool,
    pub a0: bool,
    pub worst_coin: String,
    pub w_ctrl: f64,
    pub w_stk: f64,
    pub w_off: f64,
    pub rung_on_worst: usize,
    pub stopped_on_worst: usize,
    pub b_hit: bool,
    /// beside, not the label: the worst coin's own dd under `test` is lower than under `base` (the work of the ladder-off alone, the rung stop already in `base`)
    pub b_hit_stk: bool,
    pub c: bool,
    pub w5_below: bool,
    /// coins whose own dd under `test` is ≥ 1 pp lower than under `ctrl`
    pub falls: Vec<CoinMove>,
    /// coins whose dd under `test` differs from `base`'s, with the windows `test` removes
    pub clusters: Vec<CoinMove>,
}

/// The names of the three cells.
pub struct Names<'a> {
    pub ctrl: &'a str,
    pub base: &'a str,
    pub test: &'a str,
}

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

/// One part from its three cells and the null's row; every number the null also prints is checked.
pub fn read_part(
    spec: &RunSpec,
    ff: &FillsFile,
    names_of: &[String],
    rows: &[Vec<f64>],
    m: &[Vec<f64>],
    nm: &Names,
    nul: &NullRow,
) -> Result<PartRead> {
    let ctrl = cell_part(ff, names_of, rows, m, nm.ctrl)?;
    let stk = cell_part(ff, names_of, rows, m, nm.base)?;
    let off = cell_part(ff, names_of, rows, m, nm.test)?;
    let n = stk.fills.checked_sub(off.fills).ok_or_else(|| {
        anyhow!(
            "{}: `{}` has more fills than `{}`",
            spec.label,
            nm.test,
            nm.base
        )
    })?;
    let lb = &spec.label;
    let chk = |what: &str, mine: f64, theirs: f64, tol: f64| -> Result<()> {
        if near(mine, theirs, tol) {
            Ok(())
        } else {
            bail!("{lb}: {what} is {mine} here and {theirs} in the null: stop")
        }
    };
    chk(
        "fills of the base cell",
        f64_from_usize(stk.fills),
        nul.get("fills_base")?,
        0.0,
    )?;
    chk(
        "fills of the test cell",
        f64_from_usize(off.fills),
        nul.get("fills_test")?,
        0.0,
    )?;
    chk("fills removed", f64_from_usize(n), nul.get("removed")?, 0.0)?;
    let (dd_stk, _) = stk.worst();
    let (dd_off, _) = off.worst();
    chk(
        "dd (all coins) of the base cell",
        dd_stk,
        nul.get("dd_all_base")?,
        6e-5,
    )?;
    chk(
        "dd (all coins) of the test cell",
        dd_off,
        nul.get("dd_all_test")?,
        6e-5,
    )?;
    chk(
        "money ex-UAI of the test cell",
        off.money_ex,
        nul.get("money_ex_test_usd")?,
        6e-3,
    )?;
    chk(
        "money ex-UAI of the base cell",
        stk.money_ex,
        nul.get("money_ex_base_usd")?,
        6e-3,
    )?;
    chk("w5 of the test cell", off.w5(), nul.get("w5_test")?, 6e-5)?;
    let (dd_ctrl, worst_coin) = ctrl.worst();
    let own = |c: &CellPart| c.dd.get(&worst_coin).copied().unwrap_or(0.0);
    let (w_ctrl, w_stk, w_off) = (own(&ctrl), own(&stk), own(&off));
    let a = n > 0 && nul.get("test_below_p5_all")? > 0.5;
    let c_ok = n == 0 || nul.get("test_money_ge_null_p50")? > 0.5;
    let rung_on_worst = stk.coins.get(&worst_coin).map_or(0, |r| r.rung);
    let stopped_on_worst = stk.coins.get(&worst_coin).map_or(0, |r| r.stopped);
    // the coins that move
    let mut falls = Vec::new();
    for (coin, v_off) in &off.dd {
        let v_ctrl = ctrl.dd.get(coin).copied().unwrap_or(0.0);
        if *v_off <= v_ctrl - 1.0 {
            falls.push(CoinMove {
                coin: coin.clone(),
                from: v_ctrl,
                to: *v_off,
                windows: 0,
                removed: 0,
            });
        }
    }
    falls.sort_by(|x, y| (y.from - y.to).total_cmp(&(x.from - x.to)));
    let mut gone: BTreeMap<u32, (BTreeSet<(i64, i64)>, usize)> = BTreeMap::new();
    let mut added = 0usize;
    for (k, cnt) in &stk.keys {
        let kept = off.keys.get(k).copied().unwrap_or(0);
        if *cnt > kept {
            let e = gone.entry(k.0).or_default();
            e.0.insert((k.1, k.2));
            e.1 += cnt - kept;
        }
    }
    for (k, cnt) in &off.keys {
        added += cnt.saturating_sub(stk.keys.get(k).copied().unwrap_or(0));
    }
    let id_of: HashMap<&String, u32> = ff.syms.iter().map(|(i, s)| (s, *i)).collect();
    let mut clusters = Vec::new();
    for (coin, v_stk) in &stk.dd {
        let v_off = off.dd.get(coin).copied().unwrap_or(0.0);
        if (v_stk - v_off).abs() > 1e-9 {
            let g = id_of.get(coin).and_then(|i| gone.get(i));
            clusters.push(CoinMove {
                coin: coin.clone(),
                from: *v_stk,
                to: v_off,
                windows: g.map_or(0, |x| x.0.len()),
                removed: g.map_or(0, |x| x.1),
            });
        }
    }
    clusters.sort_by(|x, y| (y.from - y.to).total_cmp(&(x.from - x.to)));
    Ok(PartRead {
        label: spec.label.clone(),
        base: spec.base.clone(),
        phase_ms: spec.phase_ms,
        n,
        added,
        null_p5: nul.get("null_all_p5")?,
        null_w5_p5: nul.get("null_w5_p5")?,
        null_money_p50: nul.get("null_money_ex_p50")?,
        a,
        a0: dd_off < dd_ctrl,
        b_hit: a && w_off < w_ctrl,
        b_hit_stk: a && w_off < w_stk,
        c: c_ok,
        w5_below: n > 0 && nul.get("test_below_p5_w5")? > 0.5,
        worst_coin,
        w_ctrl,
        w_stk,
        w_off,
        rung_on_worst,
        stopped_on_worst,
        falls,
        clusters,
        ctrl,
        stk,
        off,
    })
}

/// The pre-registered label (§ 5, applied in this order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    L0,
    L4,
    L2,
    L3,
    L1,
}

impl Label {
    pub fn name(self) -> &'static str {
        match self {
            Label::L0 => "L0",
            Label::L1 => "L1",
            Label::L2 => "L2",
            Label::L3 => "L3",
            Label::L4 => "L4",
        }
    }
    /// The words of the prereg § 5 table.
    pub fn words(self) -> &'static str {
        match self {
            Label::L0 => "month B does not exercise the stop: the null equals the cell where n = 0, so a and the money leg read nothing about the cut",
            Label::L4 => "the dd cut below the null p5 does not repeat at this definition and size on month B",
            Label::L2 => "the cut repeats on one or two coins: the evidence is again one or two falls",
            Label::L3 => "the cut repeats on >= 3 coins and costs money against random refusal",
            Label::L1 => "the cut repeats on >= 3 coins at money not below random refusal: held out for the stop-cell choice",
        }
    }
}

/// `n0` = parts with n = 0, `a`, `b`, `c` as defined above.
pub fn label_of(n0: usize, a: usize, b: usize, c: usize) -> Label {
    if n0 >= 4 {
        Label::L0
    } else if a <= 4 {
        Label::L4
    } else if b <= 2 {
        Label::L2
    } else if c <= 5 {
        Label::L3
    } else {
        Label::L1
    }
}

/// The counts of a reading.
#[derive(Clone, Debug)]
pub struct Counts {
    pub n0: usize,
    pub a: usize,
    pub a0: usize,
    pub b: usize,
    pub b_coins: Vec<String>,
    pub b_stk: usize,
    pub b_stk_coins: Vec<String>,
    pub label_stk: Label,
    pub c: usize,
    pub c_all: usize,
    pub rung: usize,
    pub label: Label,
}

pub fn counts(parts: &[PartRead], money_all_p50: &[f64]) -> Counts {
    let n0 = parts.iter().filter(|p| p.n == 0).count();
    let a = parts.iter().filter(|p| p.a).count();
    let a0 = parts.iter().filter(|p| p.a0).count();
    let c = parts.iter().filter(|p| p.c).count();
    let rung = parts.iter().filter(|p| p.rung_on_worst > 0).count();
    let coins: BTreeSet<String> = parts
        .iter()
        .filter(|p| p.b_hit)
        .map(|p| p.worst_coin.clone())
        .collect();
    let coins_stk: BTreeSet<String> = parts
        .iter()
        .filter(|p| p.b_hit_stk)
        .map(|p| p.worst_coin.clone())
        .collect();
    let b_stk = coins_stk.len();
    let c_all = parts
        .iter()
        .zip(money_all_p50)
        .filter(|(p, m50)| p.n == 0 || p.off.money_all >= **m50)
        .count();
    let b = coins.len();
    Counts {
        n0,
        a,
        a0,
        b,
        b_coins: coins.into_iter().collect(),
        b_stk,
        b_stk_coins: coins_stk.into_iter().collect(),
        label_stk: label_of(n0, a, b_stk, c),
        c,
        c_all,
        rung,
        label: label_of(n0, a, b, c),
    }
}

/// The per-coin metric row of one cell of one part, all in % except the counts (owner 18.12 result-table rule); `cap` = the coin's one capital, $.
fn coin_row(cp: &CellPart, coin: &str, cap: f64) -> String {
    let Some(cr) = cp.coins.get(coin) else {
        return "0 | - | - | - | - | - | - | - | - | - | - | -".to_string();
    };
    let nf = f64_from_usize(cr.fills.len().max(1));
    let money = |bps: f64| POS * bps / 1e4 / cap * 100.0;
    let (mut gp, mut gl, mut net) = (0.0, 0.0, 0.0);
    let (mut wins, mut run, mut maxrun) = (0usize, 0usize, 0usize);
    let (mut best, mut worst) = (f64::NEG_INFINITY, f64::INFINITY);
    let mut ord = cr.fills.clone();
    ord.sort_by_key(|x| x.0);
    let mut days: BTreeMap<i64, f64> = BTreeMap::new();
    for (t, bps, _, _) in &ord {
        let r = money(*bps);
        net += r;
        if r > 0.0 {
            gp += r;
            wins += 1;
        } else if r < 0.0 {
            gl += r;
        }
        if *bps < 0.0 {
            run += 1;
            maxrun = maxrun.max(run);
        } else {
            run = 0;
        }
        best = best.max(bps / 100.0);
        worst = worst.min(bps / 100.0);
        *days.entry(t.div_euclid(DAY_MS)).or_default() += r;
    }
    let sharpe = match (days.keys().next(), days.keys().next_back()) {
        (Some(d0), Some(d1)) if d1 > d0 => {
            let nd = usize::try_from(d1 - d0).unwrap_or(0) + 1;
            let mut ser = vec![0.0; nd];
            for (d, v) in &days {
                if let Some(s) = ser.get_mut(usize::try_from(d - d0).unwrap_or(0)) {
                    *s += v;
                }
            }
            let mean = ser.iter().sum::<f64>() / f64_from_usize(nd);
            let var = ser.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / f64_from_usize(nd - 1);
            if var > 0.0 {
                format!("{:.2}", mean / var.sqrt() * 365f64.sqrt())
            } else {
                "-".to_string()
            }
        }
        _ => "-".to_string(),
    };
    let mfe: Vec<f64> = cr.fills.iter().map(|x| x.2 / 100.0).collect();
    let mae: Vec<f64> = cr.fills.iter().map(|x| x.3 / 100.0).collect();
    let mae_worst = mae
        .iter()
        .copied()
        .fold(0.0f64, |a, b| if b.abs() > a.abs() { b } else { a });
    format!(
        "{} | {:.2} | {:.2} / {:.2} | {} | {} | {:.1} / {:.1} | {} | {:.1} | {:.2} / {:.2} | {:.2} / {:.2} | {:.0}",
        cr.fills.len(),
        net,
        gp,
        gl,
        cp.dd.get(coin).map_or("-".to_string(), |v| format!("{v:.2}")),
        sharpe,
        best,
        worst,
        maxrun,
        f64_from_usize(wins) / nf * 100.0,
        percentile(&mfe, 50.0),
        mfe.iter().copied().fold(0.0, f64::max),
        percentile(&mae, 50.0),
        mae_worst,
        cr.fills.iter().map(|x| POS * x.1 / 1e4).sum::<f64>()
    )
}

fn mark(b: bool) -> &'static str {
    if b {
        "yes"
    } else {
        "no"
    }
}

/// The capital of a coin: the fills file's `cap` column.
fn cap_of(ff: &FillsFile, coin: &str) -> f64 {
    let id = ff
        .syms
        .iter()
        .find(|(_, s)| s.as_str() == coin)
        .map(|(i, _)| *i);
    ff.rows
        .iter()
        .find(|r| Some(r.coin) == id)
        .map_or(0.0, |r| r.cap)
}

/// Read every part of the runs file and write `reading.md` and `reading.csv` to `out`.
pub fn run(runs: &Path, null_csv: &Path, out: &Path, nm: &Names) -> Result<()> {
    let specs = read_runs(runs)?;
    let nulls = read_null(null_csv)?;
    if specs.len() != PARTS {
        bail!(
            "the thesis counts {PARTS} parts, the runs file has {}",
            specs.len()
        );
    }
    fs::create_dir_all(out)?;
    let draws = fs::read_to_string(null_csv.with_file_name("mtm-null-draws.csv")).ok();
    let mut parts: Vec<PartRead> = Vec::new();
    let mut ffs: Vec<FillsFile> = Vec::new();
    for spec in &specs {
        let nul = nulls
            .iter()
            .find(|r| r.label == spec.label)
            .ok_or_else(|| anyhow!("no null row for {}", spec.label))?;
        let ff = read_fills(Path::new(&spec.fills))?;
        let dir = Path::new(&spec.dir);
        let names_of: Vec<String> = fs::read_to_string(dir.join("cells.txt"))
            .with_context(|| format!("read {}/cells.txt", spec.dir))?
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect();
        let rows = read_f64(&dir.join("rows.f64"), 13)?;
        let m = read_f64(&dir.join("m.f64"), 7)?;
        parts.push(read_part(spec, &ff, &names_of, &rows, &m, nm, nul)?);
        ffs.push(ff);
    }
    // the null's money p50 over ALL coins (a description: the draws file carries `money_all_usd`)
    let mut all_p50 = Vec::new();
    for p in &parts {
        let v: Vec<f64> = draws
            .as_deref()
            .unwrap_or("")
            .lines()
            .skip(1)
            .filter_map(|l| {
                let f: Vec<&str> = l.split(',').collect();
                (f.first() == Some(&p.label.as_str()))
                    .then(|| f.get(7).and_then(|x| x.parse::<f64>().ok()))
                    .flatten()
            })
            .collect();
        all_p50.push(percentile(&v, 50.0));
    }
    let cn = counts(&parts, &all_p50);
    let mut md = String::new();
    writeln!(md, "# TK-1125 R7 month B: the reading by the pre-registered rule (PS-1418 / PS-1419), decided by `alpha-wick reading`\n")?;
    writeln!(md, "**a = {} of 8** (dd of `{}` below the null p5, n > 0) · **b = {}** distinct worst coins of `{}` ({}) · **c = {} of 8** (money ex-UAI ≥ null p50) · L0 test: n = 0 at **{}** of 8 parts\n", cn.a, nm.test, cn.b, nm.ctrl, cn.b_coins.join(", "), cn.c, cn.n0)?;
    writeln!(
        md,
        "**Label: {}** — «{}»\n",
        cn.label.name(),
        cn.label.words()
    )?;
    writeln!(md, "Beside, the alternative reading of «falls under `{}`» (not the label; the pre-registered text names no second cell): the worst coin's own dd under `{}` below its dd under `{}`: **b = {}** ({}) → would read **{}**.\n", nm.test, nm.test, nm.base, cn.b_stk, cn.b_stk_coins.join(", "), cn.label_stk.name())?;
    writeln!(md, "Beside (no label of its own): a0 = {} of 8 (dd of `{}` below `{}`); money of ALL coins ≥ the null's all-coin p50 at {} of 8; the rung stop (`how` {}) executed on the worst coin of `{}` at **{} of 8** parts.\n", cn.a0, nm.test, nm.ctrl, cn.c_all, HOW_RUNG, nm.ctrl, cn.rung)?;
    writeln!(md, "## Parts\n")?;
    writeln!(md, "| part | n | dd {c} % (coin) | dd {b} % (coin) | dd {t} % (coin) | null p5 | a | worst coin of {c}: own dd {c} / {b} / {t} % | b-hit | rung stops on it (any stop) | money ex-UAI {t} $ | null p50 | c | a0 | w5 {t} < null p5 | fills kept % |", c = nm.ctrl, b = nm.base, t = nm.test)?;
    writeln!(
        md,
        "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"
    )?;
    let mut csv = String::from("label,base,phase_ms,n,dd_ctrl,coin_ctrl,dd_base,coin_base,dd_test,coin_test,null_p5,a,worst_coin,w_ctrl,w_base,w_test,b_hit,rung_on_worst,stopped_on_worst,money_ex_test,null_money_p50,c,a0,w5_test,null_w5_p5,w5_below,money_all_ctrl,money_all_base,money_all_test,fills_ctrl,fills_base,fills_test,added\n");
    for p in &parts {
        let (dc, cc) = p.ctrl.worst();
        let (db, cb) = p.stk.worst();
        let (dt, ct) = p.off.worst();
        let kept = f64_from_usize(p.off.fills) / f64_from_usize(p.ctrl.fills.max(1)) * 100.0;
        writeln!(md, "| {} | {} | {:.2} ({}) | {:.2} ({}) | {:.2} ({}) | {:.2} | {} | {} {:.2} / {:.2} / {:.2} | {} | {} ({}) | {:.2} | {:.2} | {} | {} | {} | {:.1} |", p.label, p.n, dc, cc, db, cb, dt, ct, p.null_p5, mark(p.a), p.worst_coin, p.w_ctrl, p.w_stk, p.w_off, mark(p.b_hit), p.rung_on_worst, p.stopped_on_worst, p.off.money_ex, p.null_money_p50, mark(p.c), mark(p.a0), mark(p.w5_below), kept)?;
        writeln!(csv, "{},{},{},{},{:.4},{},{:.4},{},{:.4},{},{:.4},{},{},{:.4},{:.4},{:.4},{},{},{},{:.2},{:.2},{},{},{:.4},{:.4},{},{:.2},{:.2},{:.2},{},{},{},{}", p.label, p.base, p.phase_ms, p.n, dc, cc, db, cb, dt, ct, p.null_p5, u8::from(p.a), p.worst_coin, p.w_ctrl, p.w_stk, p.w_off, u8::from(p.b_hit), p.rung_on_worst, p.stopped_on_worst, p.off.money_ex, p.null_money_p50, u8::from(p.c), u8::from(p.a0), p.off.w5(), p.null_w5_p5, u8::from(p.w5_below), p.ctrl.money_all, p.stk.money_all, p.off.money_all, p.ctrl.fills, p.stk.fills, p.off.fills, p.added)?;
    }
    writeln!(
        md,
        "\nMoney of all coins (UAIUSDT included), $: {}\n",
        parts
            .iter()
            .map(|p| format!(
                "{} {:.0} / {:.0} / {:.0}",
                p.label, p.ctrl.money_all, p.stk.money_all, p.off.money_all
            ))
            .collect::<Vec<_>>()
            .join(" · ")
    )?;
    writeln!(
        md,
        "Fills `{}` / `{}` / `{}`; fills present in `{}` and not in `{}`: {}.\n",
        nm.ctrl,
        nm.base,
        nm.test,
        nm.test,
        nm.base,
        parts
            .iter()
            .map(|p| p.added.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    )?;
    writeln!(md, "## The coins that move (open the sum)\n")?;
    for p in &parts {
        let f: Vec<String> = p
            .falls
            .iter()
            .take(12)
            .map(|x| format!("{} {:.2}→{:.2}", x.coin, x.from, x.to))
            .collect();
        let k: Vec<String> = p
            .clusters
            .iter()
            .take(12)
            .map(|x| {
                format!(
                    "{} {:.2}→{:.2} ({} windows, {} fills removed)",
                    x.coin, x.from, x.to, x.windows, x.removed
                )
            })
            .collect();
        writeln!(md, "- **{}** (n {}): own dd falls by ≥ 1 pp `{}`→`{}`: {} · dd changes `{}`→`{}` with clusters: {}", p.label, p.n, nm.ctrl, nm.test, if f.is_empty() { "none".to_string() } else { f.join(", ") }, nm.base, nm.test, if k.is_empty() { "none".to_string() } else { k.join("; ") })?;
    }
    writeln!(md, "\n## The worst coin of `{}` at every part, three cells (all in % of the coin's capital except the counts; Sharpe = mean / std (ddof 1) of the daily net % over the calendar days from the first to the last exit × √365; MFE / MAE in % of the entry price, median / worst; last column = net $)\n", nm.ctrl)?;
    writeln!(md, "| part | coin | cell | trades | net % | gross profit % / loss % | max dd % | Sharpe | best / worst trade % | max losses in a row | win rate % | MFE med / max | MAE med / worst | net $ |")?;
    writeln!(
        md,
        "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"
    )?;
    for (p, ff) in parts.iter().zip(&ffs) {
        let cap = cap_of(ff, &p.worst_coin);
        for (nmc, cp) in [(nm.ctrl, &p.ctrl), (nm.base, &p.stk), (nm.test, &p.off)] {
            writeln!(
                md,
                "| {} | {} | {} | {} |",
                p.label,
                p.worst_coin,
                nmc,
                coin_row(cp, &p.worst_coin, cap)
            )?;
        }
    }
    fs::write(out.join("reading.md"), &md)?;
    fs::write(out.join("reading.csv"), &csv)?;
    println!(
        "{{\"stage\":\"reading\",\"a\":{},\"b\":{},\"c\":{},\"n0\":{},\"a0\":{},\"rung_on_worst\":{},\"b_coins\":\"{}\",\"b_stk\":{},\"label_stk\":\"{}\",\"label\":\"{}\"}}",
        cn.a,
        cn.b,
        cn.c,
        cn.n0,
        cn.a0,
        cn.rung,
        cn.b_coins.join(","),
        cn.b_stk,
        cn.label_stk.name(),
        cn.label.name()
    );
    Ok(())
}
