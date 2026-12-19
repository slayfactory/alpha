//! Per-coin equity curves and metrics of walker cells (TK-1125; Rust, rule В-339; owner В-337: every per-coin table in % of the coin's capital with the metric set, dollars last; В-331 / В-334: per coin, no average).
//!
//! Input: a runs file (`label base phase_ms fills_path run_dir`, the format of `tables`) and the cell names to read from every run. The rows of a cell (`rows.f64`) are joined to the stored fills (`coin, D, src, ie`) for the entry
//! (time, price, side, rung, level, centre); the exit (time, price, `how`), the net bps (of the sized position: `$ = 500 x net / 1e4`, as `tables` and `agg` sum it), `mfe`, `mae` come from the row.
//! Definitions (all in the output header):
//! * capital of a coin = the `cap` column of the fills file (the stored one: the most `ctrl-live` positions open at one instant, over the parts, x 500 $); a coin that has trades but no stored capital gets the most positions of the FIRST cell open
//!   at one instant in this part x 500 $ (`cap_src` `own`);
//! * equity = the running sum of the coin's net $ at the exit of every trade, in % of the capital; the series has one point per trade (exit ms, % after it) from 0 at the start of the month;
//! * max drawdown % = the largest fall of that realised equity from its running peak (the peak starts at 0), the exits of one second taken together as the walker's `dd_real` takes them; `dd_real_usd` of `m.f64` is the stored value it is
//!   checked against; `dd_mtm_pct` = the stored `dd_mtm_usd` of `m.f64` in % of the same capital (at the 1-s marks, open positions included);
//! * Sharpe = mean / sample standard deviation of the coin's DAILY return (net $ exited that UTC day in % of the capital, every day of the month, zero days included) x sqrt(365); none when the deviation is 0;
//! * best / worst trade % = the net of one trade in % of ITS OWN position (500 $ x its size multiplier), the multiplier of a rung-weight cell `1 + a (1 - 2 j / (L - 1))` as the walker sizes it;
//! * gross profit % / gross loss % = the sum of the positive / negative trade $ in % of the capital; win rate = trades with net > 0; max losses in a row = the longest run of trades with net < 0 in exit order;
//! * MFE / MAE = the stored excursions of the trade in % of the entry price before fees (median and the extreme of each);
//! * forced closes = the trades with `how` 3: the walker's «end of the tape», the taker close of a position still open at the end of the window + 660 s (`AFTER` of `run.rs`, the 600-s constant of the entry engine; a hidden time-out):
//!   count, $ and % of the capital per coin (`forced_n`, `forced_usd`, `forced_pct`).
//!
//! Checks before anything is written (exit with an error when the first fails): the final equity of every coin = the plain sum of its rows `500 x net / 1e4` (to 0.005 $); printed, not gated: the total of the cell against `tables::aggregate`'s `money_all`,
//! the realised drawdown against the stored `dd_real_usd`, the number of trades against the stored `n_fills`.

use super::agg::{read_f64, M_COLS, ROW_COLS};
use super::capital::max_open;
use super::episodes::{group, is_stop, Episode, Fl};
use super::io::{read_cells, read_fills, FillsFile};
use super::kernel::{NPAR, POS, P_NATRSZ, P_RWT};
use super::num::{f64_from_i64, f64_from_usize, i64_from_f64, u32_from_f64, usize_from_f64};
use super::run::POS_COLS;
use super::tables::{aggregate, read_runs, RunSpec};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const DAY_MS: f64 = 86_400_000.0;

/// What to read.
pub struct EquityParams<'a> {
    /// the cell names, the first one is the capital cell of a coin with no stored capital
    pub cells: &'a [String],
    /// a cells file (`name tau natf p0 .. p25`) with the parameters of the cells named; needed only for a rung-weight cell
    pub cells_file: Option<&'a Path>,
    /// the label of the part whose fills are written as `fills-<cell>.tsv` (the trades of the tab)
    pub fills_part: Option<&'a str>,
}

#[derive(Clone, Debug)]
struct Trade {
    fill: usize,
    t_in: i64,
    t_out: i64,
    p_out: f64,
    how: i64,
    net: f64,
    mfe: f64,
    mae: f64,
    mult: f64,
}

/// One trade of a coin for the metrics: exit ms, entry ms, net bps of the sized position, size multiplier, mfe / mae bps.
#[derive(Clone, Copy, Debug)]
pub struct Tr {
    pub t_out: i64,
    pub t_in: i64,
    pub net: f64,
    pub mult: f64,
    pub mfe: f64,
    pub mae: f64,
    /// closed by the end of the tape (`how` 3)
    pub forced: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Metrics {
    /// trades = episodes (В-341): one position from net flat to net flat
    pub n: usize,
    /// the fills (the walker's rows) of those episodes
    pub n_fills: usize,
    pub usd: f64,
    pub net_pct: f64,
    pub gross_profit_pct: f64,
    pub gross_loss_pct: f64,
    pub max_dd_pct: f64,
    pub max_dd_usd: f64,
    pub sharpe: f64,
    pub best_pct: f64,
    pub worst_pct: f64,
    pub max_loss_run: usize,
    pub win_pct: f64,
    pub mfe_med: f64,
    pub mfe_max: f64,
    pub mae_med: f64,
    pub mae_worst: f64,
    pub forced_n: usize,
    pub forced_usd: f64,
}

fn jn(x: f64) -> Value {
    if x.is_finite() {
        json!((x * 1e6).round() / 1e6)
    } else {
        Value::Null
    }
}

fn median(v: &[f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    let (Some(a), Some(b)) = (s.get(n / 2), s.get((n - 1) / 2)) else {
        return f64::NAN;
    };
    (a + b) / 2.0
}

/// The size multiplier of a fill: the rung weight `1 + a (1 - 2 j / (L - 1))`, 1 for a cell with no tilt.
fn mult_of(tilt: f64, rung: f64, nrung: f64) -> f64 {
    let last = nrung - 1.0;
    if tilt != 0.0 && last > 0.0 {
        1.0 + tilt * (1.0 - 2.0 * rung / last)
    } else {
        1.0
    }
}

/// One episode for the metrics: its net $, its largest net size ($ notional) and its closing time.
#[derive(Clone, Copy, Debug)]
pub struct EpM {
    pub usd: f64,
    pub size: f64,
    pub t_close: i64,
}

/// The metrics and the equity series of ONE coin of one cell; `trades` are sorted here by exit. `ms0` / `n_days` frame the month for the daily Sharpe.
pub fn coin_metrics(
    trades: &mut [Tr],
    eps: &[EpM],
    cap: f64,
    ms0: f64,
    n_days: usize,
) -> (Metrics, Vec<(i64, f64)>) {
    trades.sort_by(|a, b| a.t_out.cmp(&b.t_out).then(a.t_in.cmp(&b.t_in)));
    let mut m = Metrics {
        n: eps.len(),
        n_fills: trades.len(),
        ..Metrics::default()
    };
    let mut series = Vec::with_capacity(trades.len());
    let mut cs = 0.0f64;
    let mut daily = vec![0.0f64; n_days];
    let (mut gp, mut gl, mut wins, mut run, mut best_run) =
        (0.0f64, 0.0f64, 0usize, 0usize, 0usize);
    let (mut best, mut worst) = (f64::NEG_INFINITY, f64::INFINITY);
    // the trade count, the wins, the gross sums, the best / worst % of the position and the loss run are over EPISODES in the order they closed
    let mut ev: Vec<EpM> = eps.to_vec();
    ev.sort_by_key(|e| e.t_close);
    for e in &ev {
        if e.usd > 0.0 {
            gp += e.usd;
            wins += 1;
            run = 0;
        } else if e.usd < 0.0 {
            gl += e.usd;
            run += 1;
            best_run = best_run.max(run);
        } else {
            run = 0;
        }
        if e.size > 0.0 {
            let pct = e.usd / e.size * 100.0;
            best = best.max(pct);
            worst = worst.min(pct);
        }
    }
    let (mut mfe, mut mae) = (Vec::new(), Vec::new());
    for t in trades.iter() {
        let usd = POS * t.net / 1e4;
        cs += usd;
        m.usd += usd;
        if t.forced {
            m.forced_n += 1;
            m.forced_usd += usd;
        }
        series.push((t.t_out, cs / cap * 100.0));
        let d = usize_from_f64(((f64_from_i64(t.t_out) - ms0) / DAY_MS).floor().max(0.0));
        if let Some(x) = daily.get_mut(d.min(n_days.saturating_sub(1))) {
            *x += usd / cap * 100.0;
        }
        if t.mfe.is_finite() {
            mfe.push(t.mfe / 100.0);
        }
        if t.mae.is_finite() {
            mae.push(t.mae / 100.0);
        }
    }
    // the drawdown of the second-grouped realised series
    let sec_of = |t: &Tr| i64_from_f64(((f64_from_i64(t.t_out) - ms0) / 1000.0).floor());
    let mut i = 0usize;
    let (mut c2, mut pk2, mut dd) = (0.0f64, 0.0f64, 0.0f64);
    while let Some(first) = trades.get(i) {
        let sec = sec_of(first);
        while let Some(t) = trades.get(i).filter(|t| sec_of(t) == sec) {
            c2 += POS * t.net / 1e4;
            i += 1;
        }
        pk2 = pk2.max(c2);
        dd = dd.max(pk2 - c2);
    }
    m.max_dd_usd = dd;
    m.max_dd_pct = dd / cap * 100.0;
    m.net_pct = m.usd / cap * 100.0;
    m.gross_profit_pct = gp / cap * 100.0;
    m.gross_loss_pct = gl / cap * 100.0;
    m.max_loss_run = best_run;
    m.win_pct = if m.n > 0 {
        f64_from_usize(wins) / f64_from_usize(m.n) * 100.0
    } else {
        f64::NAN
    };
    if m.n > 0 {
        m.best_pct = best;
        m.worst_pct = worst;
    } else {
        m.best_pct = f64::NAN;
        m.worst_pct = f64::NAN;
    }
    m.mfe_med = median(&mfe);
    m.mfe_max = mfe.iter().copied().fold(f64::NAN, f64::max);
    m.mae_med = median(&mae);
    m.mae_worst = mae.iter().copied().fold(f64::NAN, |a, b| {
        if a.is_nan() || b.abs() > a.abs() {
            b
        } else {
            a
        }
    });
    let nd = f64_from_usize(n_days);
    m.sharpe = if n_days > 1 {
        let mean = daily.iter().sum::<f64>() / nd;
        let var = daily.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (nd - 1.0);
        if var > 0.0 {
            mean / var.sqrt() * 365.0f64.sqrt()
        } else {
            f64::NAN
        }
    } else {
        f64::NAN
    };
    (m, series)
}

fn metrics_json(m: &Metrics, dd_mtm_pct: f64, cap: f64) -> Map<String, Value> {
    let mut o = Map::new();
    o.insert("n".into(), json!(m.n));
    o.insert("n_fills".into(), json!(m.n_fills));
    o.insert("net_pct".into(), jn(m.net_pct));
    o.insert("gross_profit_pct".into(), jn(m.gross_profit_pct));
    o.insert("gross_loss_pct".into(), jn(m.gross_loss_pct));
    o.insert("max_dd_pct".into(), jn(m.max_dd_pct));
    o.insert("dd_mtm_pct".into(), jn(dd_mtm_pct));
    o.insert("sharpe".into(), jn(m.sharpe));
    o.insert("best_pct".into(), jn(m.best_pct));
    o.insert("worst_pct".into(), jn(m.worst_pct));
    o.insert("max_loss_run".into(), json!(m.max_loss_run));
    o.insert("win_pct".into(), jn(m.win_pct));
    o.insert("mfe_med".into(), jn(m.mfe_med));
    o.insert("mfe_max".into(), jn(m.mfe_max));
    o.insert("mae_med".into(), jn(m.mae_med));
    o.insert("mae_worst".into(), jn(m.mae_worst));
    o.insert("forced_n".into(), json!(m.forced_n));
    o.insert("forced_pct".into(), jn(m.forced_usd / cap * 100.0));
    o.insert("forced_usd".into(), jn(m.forced_usd));
    o.insert("usd".into(), jn(m.usd));
    o
}

#[derive(Default)]
struct Recon {
    part_cells: usize,
    max_total_vs_tables: f64,
    max_final_vs_rows: f64,
    max_ep_vs_fills: f64,
    fills: usize,
    episodes: usize,
    coin_cells: usize,
    dd_equal: usize,
    max_dd_diff: f64,
    n_equal: usize,
    n_nan_rows: usize,
}

/// One fill of a coin for the join with the positions of an `onepos` cell: window key (D, src), `ie`, entry / exit ms, exit code.
#[derive(Clone, Copy, Debug)]
struct PFill {
    d: i64,
    src: i64,
    ie: usize,
    t_in: i64,
    t_out: i64,
    how: i64,
}

/// TK-1125 (В-341, «Центр, как сейчас»): the trades of an `onepos` cell are the POSITIONS the engine wrote (`pos.f64`: one coin, one window, flat to flat), not fills regrouped by the net book.
/// A window's fills sorted by `ie` are cut into consecutive blocks of the positions' `fills` counts (the walker adds them in that order); the first fill of a block must carry the position's `ie` of its first lot,
/// and every fill must land in a position, else the join stops. The position keeps the engine's numbers (average entry / exit, net $, largest size in lots x 500 $); the times are the fills' (first entry, last exit).
fn position_episodes(fl: &[PFill], pos: &[&Vec<f64>]) -> Result<Vec<Episode>> {
    let mut by_win: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
    for (i, f) in fl.iter().enumerate() {
        by_win.entry((f.d, f.src)).or_default().push(i);
    }
    for v in by_win.values_mut() {
        v.sort_by_key(|&i| (fl.get(i).map_or(0, |f| f.ie), i));
    }
    let mut next: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    let mut eps = Vec::with_capacity(pos.len());
    for r in pos {
        let [_, _, d, src, ie0, sd, nf, units, _, _, avg_in, avg_out, _, _, net, ..] = r.as_slice()
        else {
            bail!("a position row with {} columns", r.len());
        };
        let key = (i64_from_f64(*d), i64_from_f64(*src));
        let ids = by_win
            .get(&key)
            .ok_or_else(|| anyhow!("a position of window {key:?} has no fill"))?;
        let at = next.entry(key).or_insert(0);
        let n = usize_from_f64(*nf);
        let blk = ids.get(*at..*at + n).ok_or_else(|| {
            anyhow!("window {key:?}: the positions hold more fills than the walker rows")
        })?;
        *at += n;
        let first = blk
            .first()
            .and_then(|&i| fl.get(i))
            .ok_or_else(|| anyhow!("window {key:?}: an empty position"))?;
        if first.ie != usize_from_f64(*ie0) {
            bail!(
                "window {key:?}: the position starts at ie {ie0}, its first fill at ie {}",
                first.ie
            );
        }
        let mut e = Episode {
            sd: *sd,
            max_size: *units * POS,
            avg_in: *avg_in,
            avg_out: *avg_out,
            usd: *net,
            t_open: i64::MAX,
            t_close: i64::MIN,
            ..Episode::default()
        };
        let mut last = (i64::MIN, 0usize);
        for &i in blk {
            let f = fl.get(i).ok_or_else(|| anyhow!("fill {i}"))?;
            e.fills.push(i);
            e.t_open = e.t_open.min(f.t_in);
            e.t_close = e.t_close.max(f.t_out);
            e.n_forced += usize::from(f.how == 3);
            e.n_stop += usize::from(is_stop(f.how));
            if (f.t_out, i) >= last {
                last = (f.t_out, i);
            }
        }
        e.last_how = fl.get(last.1).map_or(0, |f| f.how);
        eps.push(e);
    }
    for (key, ids) in &by_win {
        if next.get(key).copied().unwrap_or(0) != ids.len() {
            bail!(
                "window {key:?}: {} fills, {} in positions",
                ids.len(),
                next.get(key).copied().unwrap_or(0)
            );
        }
    }
    eps.sort_by_key(|e| e.t_open);
    Ok(eps)
}

fn tilt_of(cell: &str, cells_file: Option<&Path>) -> Result<f64> {
    let Some(p) = cells_file else {
        return Ok(0.0);
    };
    let cs = read_cells(p)?;
    let c = cs
        .iter()
        .find(|c| c.name == cell)
        .ok_or_else(|| anyhow!("cells file {} has no cell {cell}", p.display()))?;
    if c.par.len() != NPAR {
        bail!("cell {cell}: {} parameters", c.par.len());
    }
    if c.par.get(P_NATRSZ).copied().unwrap_or(0.0) > 0.0 {
        bail!(
            "cell {cell} is a NATR-size cell: the equity reader does not rebuild its multipliers"
        );
    }
    Ok(c.par.get(P_RWT).copied().unwrap_or(0.0))
}

fn read_names(dir: &Path) -> Result<Vec<String>> {
    Ok(fs::read_to_string(dir.join("cells.txt"))
        .with_context(|| format!("read {}/cells.txt", dir.display()))?
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}

/// `episodes-<cell>.tsv` (one row per episode) and the map (coin, index of the fill among the coin's trades) -> episode number written in the `ep` column of `fills-<cell>.tsv`.
fn episodes_tsv(eps: &BTreeMap<String, Vec<Episode>>) -> (String, HashMap<(String, usize), usize>) {
    let mut all: Vec<(&String, &Episode)> = eps
        .iter()
        .flat_map(|(s, v)| v.iter().map(move |e| (s, e)))
        .collect();
    all.sort_by(|a, b| a.1.t_open.cmp(&b.1.t_open).then(a.0.cmp(b.0)));
    let mut s = String::from(
        "ep\tsym\tsd\tt_open\tt_close\tn_fills\tmax_size\tavg_in\tavg_out\tusd\thow\tn_forced\tn_stop\n",
    );
    let mut ids = HashMap::new();
    for (n, (sym, e)) in all.into_iter().enumerate() {
        for &fi in &e.fills {
            ids.insert((sym.clone(), fi), n);
        }
        let _ = writeln!(
            s,
            "{n}\t{sym}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            e.sd,
            e.t_open,
            e.t_close,
            e.fills.len(),
            e.max_size,
            e.avg_in,
            e.avg_out,
            e.usd,
            e.last_how,
            e.n_forced,
            e.n_stop
        );
    }
    (s, ids)
}

fn fills_tsv(
    ff: &FillsFile,
    lad: &[f64],
    coin_trades: &BTreeMap<String, Vec<Trade>>,
    ep_of: &HashMap<(String, usize), usize>,
) -> Result<String> {
    let mut all: Vec<(&String, usize, &Trade)> = coin_trades
        .iter()
        .flat_map(|(s, v)| v.iter().enumerate().map(move |(i, t)| (s, i, t)))
        .collect();
    all.sort_by(|a, b| {
        a.2.t_in
            .cmp(&b.2.t_in)
            .then(a.0.cmp(b.0))
            .then(a.2.fill.cmp(&b.2.fill))
    });
    let mut s = String::from("sym\tD\tsrc\tie\tt_in\tt_out\tsd\trung\trungm\tlevel\tcentre\tp_in\tp_out\thow\tnet_bps\tusd\tmult\tmfe\tmae\tep\n");
    for (sym, ti, t) in all {
        let ep = ep_of
            .get(&(sym.clone(), ti))
            .copied()
            .ok_or_else(|| anyhow!("{sym}: fill {ti} has no episode"))?;
        let f = ff
            .rows
            .get(t.fill)
            .ok_or_else(|| anyhow!("fill {} missing", t.fill))?;
        let rm = lad.get(usize_from_f64(f.rung)).copied().unwrap_or(f64::NAN);
        writeln!(
            s,
            "{sym}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{rm}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{ep}",
            f.d,
            f.src,
            f.ie,
            t.t_in,
            t.t_out,
            f.sd,
            f.rung,
            f.level,
            f.centre,
            f.p_in,
            t.p_out,
            t.how,
            t.net,
            POS * t.net / 1e4,
            t.mult,
            t.mfe,
            t.mae
        )?;
    }
    Ok(s)
}

/// Read the runs, write `equity.json` (and `fills-<cell>.tsv` of the `fills_part`) to `out`, print the reconcile.
pub fn run(runs_file: &Path, out: &Path, p: &EquityParams) -> Result<()> {
    let specs = read_runs(runs_file)?;
    let mut parts_json = Vec::new();
    let mut rec = Recon::default();
    let mut files: Vec<(String, String)> = Vec::new();
    let mut ms_frame: Option<(f64, f64)> = None;
    for spec in &specs {
        let (pj, fl) = one_part(spec, p, &mut rec, &mut ms_frame)?;
        parts_json.push(pj);
        files.extend(fl);
    }
    if rec.max_final_vs_rows > 0.005 {
        bail!(
            "the final equity of a coin differs from the sum of its rows by {:.6} $ (> 0.005): nothing written",
            rec.max_final_vs_rows
        );
    }
    fs::create_dir_all(out)?;
    let (ms0, ms1) = ms_frame.unwrap_or((f64::NAN, f64::NAN));
    let doc = json!({
        "v": 1,
        "pos_usd": POS,
        "ms0": ms0,
        "ms1": ms1,
        "cells": p.cells,
        "defs": {
            "capital": "the coin's stored capital (the most ctrl-live positions open at one instant over the parts x 500 $); own = the most positions of the first cell open at once in this part x 500 $ for a coin with no stored capital",
            "equity": "running sum of the coin's net $ at each exit, % of the capital",
            "max_dd_pct": "largest fall of the realised equity from its peak (peak starts at 0), exits of one second together, % of the capital",
            "dd_mtm_pct": "the walker's stored dd at the 1-s marks (m.f64), % of the same capital",
            "sharpe": "daily return (net $ exited that UTC day, % of the capital, zero days included) mean / sd x sqrt(365)",
            "best_worst": "one trade's net % of its own position",
            "mfe_mae": "stored excursions, % of the entry price before fees"
        },
        "parts": parts_json,
    });
    fs::write(out.join("equity.json"), serde_json::to_vec(&doc)?)?;
    for (name, text) in files {
        fs::write(out.join(name), text)?;
    }
    println!(
        "RECON part-cells {}: max |sum of coins - tables money_all| = {:.9} $; coin-cells {}: max |final equity - sum of rows| = {:.9} $; trades = stored n_fills at {} of {}; realised dd = stored dd_real within 0.01 $ at {} of {} (max diff {:.6} $); rows with no exit {}; fills {} = episodes {}, max |sum of episodes - sum of fills| = {:.9} $",
        rec.part_cells,
        rec.max_total_vs_tables,
        rec.coin_cells,
        rec.max_final_vs_rows,
        rec.n_equal,
        rec.coin_cells,
        rec.dd_equal,
        rec.coin_cells,
        rec.max_dd_diff,
        rec.n_nan_rows,
        rec.fills,
        rec.episodes,
        rec.max_ep_vs_fills
    );
    Ok(())
}

fn one_part(
    spec: &RunSpec,
    p: &EquityParams,
    rec: &mut Recon,
    ms_frame: &mut Option<(f64, f64)>,
) -> Result<(Value, Vec<(String, String)>)> {
    let ff = read_fills(Path::new(&spec.fills))?;
    let dir = Path::new(&spec.dir);
    let names = read_names(dir)?;
    let rows = read_f64(&dir.join("rows.f64"), ROW_COLS)?;
    let m = read_f64(&dir.join("m.f64"), M_COLS)?;
    // the positions of the `onepos` cells of the walk (absent when the walk has none)
    let pos_rows = if dir.join("pos.f64").exists() {
        read_f64(&dir.join("pos.f64"), POS_COLS)?
    } else {
        Vec::new()
    };
    let ms0 = ff.meta_f64("ms0")?;
    let ms1 = ff.meta_f64("ms1")?;
    *ms_frame = Some((ms0, ms1));
    let lad = ff.lad()?;
    let nrung = f64_from_usize(lad.len());
    let n_days = usize_from_f64(((ms1 - ms0) / DAY_MS).ceil());
    let agg = aggregate(spec, &ff, &names, &rows, &m);
    // fills by key
    type Key = (u32, i64, i64, usize);
    let mut by_key: HashMap<Key, Vec<usize>> = HashMap::new();
    for (i, r) in ff.rows.iter().enumerate().rev() {
        by_key
            .entry((r.coin, i64_from_f64(r.d), i64_from_f64(r.src), r.ie))
            .or_default()
            .push(i);
    }
    let mut cap: HashMap<u32, f64> = HashMap::new();
    for r in &ff.rows {
        cap.entry(r.coin).or_insert(r.cap);
    }
    let mut stored: HashMap<(usize, u32), (f64, f64, f64)> = HashMap::new();
    for r in &m {
        if let [ci, coin, dd_mtm, dd_real, _, _, n_fills] = r.as_slice() {
            stored.insert(
                (usize_from_f64(*ci), u32_from_f64(*coin)),
                (*dd_mtm, *dd_real, *n_fills),
            );
        }
    }
    let mut cell_json = Map::new();
    let mut files = Vec::new();
    let mut base_trades: Option<HashMap<u32, Vec<(i64, i64)>>> = None;
    for (k, cname) in p.cells.iter().enumerate() {
        let ci = names
            .iter()
            .position(|n| n == cname)
            .ok_or_else(|| anyhow!("{}: the run has no cell {cname}", spec.label))?;
        let tilt = tilt_of(cname, p.cells_file)?;
        let mut keys = by_key.clone();
        let mut coin_trades: BTreeMap<u32, Vec<Trade>> = BTreeMap::new();
        for r in &rows {
            let [c, coin, d, src, ie, _, t_out, p_out, how, net, mfe, mae, _] = r.as_slice() else {
                continue;
            };
            if usize_from_f64(*c) != ci {
                continue;
            }
            if !net.is_finite() || !t_out.is_finite() {
                rec.n_nan_rows += 1;
                continue;
            }
            let coin = u32_from_f64(*coin);
            let key = (
                coin,
                i64_from_f64(*d),
                i64_from_f64(*src),
                usize_from_f64(*ie),
            );
            let fi = keys.get_mut(&key).and_then(Vec::pop).ok_or_else(|| {
                anyhow!(
                    "{}: a {cname} row of coin {coin}, ie {ie} has no fill left",
                    spec.label
                )
            })?;
            let f = ff.rows.get(fi).ok_or_else(|| anyhow!("fill {fi}"))?;
            coin_trades.entry(coin).or_default().push(Trade {
                fill: fi,
                t_in: f.t_in,
                t_out: i64_from_f64(*t_out),
                p_out: *p_out,
                how: i64_from_f64(*how),
                net: *net,
                mfe: *mfe,
                mae: *mae,
                mult: mult_of(tilt, f.rung, nrung),
            });
        }
        if k == 0 {
            base_trades = Some(
                coin_trades
                    .iter()
                    .map(|(c, v)| (*c, v.iter().map(|t| (t.t_in, t.t_out)).collect()))
                    .collect(),
            );
        }
        let mut coins_json = Vec::new();
        let mut total = 0.0f64;
        let mut by_sym: BTreeMap<String, Vec<Trade>> = BTreeMap::new();
        let mut eps_by_sym: BTreeMap<String, Vec<Episode>> = BTreeMap::new();
        let mut ids: Vec<u32> = ff.syms.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            let sym = ff.syms.get(&id).cloned().unwrap_or_default();
            let trades = coin_trades.get(&id).cloned().unwrap_or_default();
            let (cap_usd, cap_src) = match cap.get(&id).copied() {
                Some(c) if c > 0.0 => (c, "stored"),
                _ => {
                    let own = base_trades
                        .as_ref()
                        .and_then(|b| b.get(&id))
                        .map_or(0, |v| max_open(v));
                    (POS * f64_from_usize(own), "own")
                }
            };
            let mut tv: Vec<Tr> = trades
                .iter()
                .map(|t| Tr {
                    t_out: t.t_out,
                    t_in: t.t_in,
                    net: t.net,
                    mult: t.mult,
                    mfe: t.mfe,
                    mae: t.mae,
                    forced: t.how == 3,
                })
                .collect();
            if cap_usd <= 0.0 {
                if tv.is_empty() {
                    // a coin with no trade and no capital: listed, nothing to measure
                    let mut o = Map::new();
                    o.insert("sym".into(), json!(sym));
                    o.insert("cap".into(), json!(0.0));
                    o.insert("cap_src".into(), json!("none"));
                    o.insert("n".into(), json!(0));
                    coins_json.push(Value::Object(o));
                    continue;
                }
                bail!(
                    "{}: coin {sym} has trades in {cname} but no capital",
                    spec.label
                );
            }
            // В-341: a trade = one position; the fills are regrouped, never re-priced. A cell of the `onepos` mode takes the positions of the engine (`pos.f64`), any other cell groups by the net book (net flat to net flat)
            let my_pos: Vec<&Vec<f64>> = pos_rows
                .iter()
                .filter(|r| {
                    r.first().is_some_and(|c| usize_from_f64(*c) == ci)
                        && r.get(1).is_some_and(|c| u32_from_f64(*c) == id)
                })
                .collect();
            let onepos = pos_rows
                .iter()
                .any(|r| r.first().is_some_and(|c| usize_from_f64(*c) == ci));
            let mut fls = Vec::with_capacity(trades.len());
            for t in &trades {
                let f = ff
                    .rows
                    .get(t.fill)
                    .ok_or_else(|| anyhow!("fill {} missing", t.fill))?;
                fls.push(Fl {
                    t_in: t.t_in,
                    t_out: t.t_out,
                    sd: f.sd,
                    size: POS * t.mult,
                    p_in: f.p_in,
                    p_out: t.p_out,
                    usd: POS * t.net / 1e4,
                    how: t.how,
                });
            }
            let eps = if onepos {
                let pf: Vec<PFill> = trades
                    .iter()
                    .zip(&fls)
                    .map(|(t, fl)| {
                        let f = ff.rows.get(t.fill);
                        PFill {
                            d: f.map_or(0, |f| i64_from_f64(f.d)),
                            src: f.map_or(0, |f| i64_from_f64(f.src)),
                            ie: f.map_or(0, |f| f.ie),
                            t_in: fl.t_in,
                            t_out: fl.t_out,
                            how: fl.how,
                        }
                    })
                    .collect();
                position_episodes(&pf, &my_pos)
                    .with_context(|| format!("{} {cname} {sym}", spec.label))?
            } else {
                group(&fls)
            };
            let epm: Vec<EpM> = eps
                .iter()
                .map(|e| EpM {
                    usd: e.usd,
                    size: e.max_size,
                    t_close: e.t_close,
                })
                .collect();
            let (mx, mut series) = coin_metrics(&mut tv, &epm, cap_usd, ms0, n_days);
            if onepos {
                // one point per position at its exit (the lots of a position leave at one print)
                let mut ex: Vec<(i64, f64)> = eps.iter().map(|e| (e.t_close, e.usd)).collect();
                ex.sort_by_key(|e| e.0);
                let mut cs = 0.0f64;
                series = ex
                    .into_iter()
                    .map(|(t, u)| {
                        cs += u;
                        (t, cs / cap_usd * 100.0)
                    })
                    .collect();
            }
            let plain: f64 = trades.iter().map(|t| POS * t.net / 1e4).sum();
            rec.max_final_vs_rows = rec.max_final_vs_rows.max((mx.usd - plain).abs());
            let ep_sum: f64 = eps.iter().map(|e| e.usd).sum();
            rec.max_ep_vs_fills = rec.max_ep_vs_fills.max((ep_sum - plain).abs());
            rec.fills += trades.len();
            rec.episodes += eps.len();
            total += mx.usd;
            rec.coin_cells += 1;
            let st = stored.get(&(ci, id)).copied();
            let (dd_mtm_pct, n_ok, dd_ok) = match st {
                Some((dm, dr, nf)) => {
                    let diff = (mx.max_dd_usd - dr).abs();
                    rec.max_dd_diff = rec.max_dd_diff.max(diff);
                    (
                        dm / cap_usd * 100.0,
                        usize_from_f64(nf) == mx.n_fills,
                        diff <= 0.01,
                    )
                }
                None => (f64::NAN, mx.n_fills == 0, mx.max_dd_usd <= 0.01),
            };
            rec.n_equal += usize::from(n_ok);
            rec.dd_equal += usize::from(dd_ok);
            let mut o = metrics_json(&mx, dd_mtm_pct, cap_usd);
            o.insert("sym".into(), json!(sym));
            o.insert("cap".into(), json!(cap_usd));
            o.insert("cap_src".into(), json!(cap_src));
            o.insert(
                "t".into(),
                Value::Array(series.iter().map(|s| json!(s.0)).collect()),
            );
            o.insert(
                "y".into(),
                Value::Array(series.iter().map(|s| jn(s.1)).collect()),
            );
            coins_json.push(Value::Object(o));
            eps_by_sym.insert(sym.clone(), eps);
            by_sym.insert(sym, trades);
        }
        let money_all = agg.cells.get(ci).map_or(f64::NAN, |c| c.money_all);
        rec.max_total_vs_tables = rec.max_total_vs_tables.max((total - money_all).abs());
        rec.part_cells += 1;
        println!(
            "{} {cname}: {} fills = {} episodes, {} coins, sum {total:.4} $ (tables money_all {money_all:.4})",
            spec.label,
            by_sym.values().map(Vec::len).sum::<usize>(),
            eps_by_sym.values().map(Vec::len).sum::<usize>(),
            coins_json.len()
        );
        if p.fills_part == Some(spec.label.as_str()) {
            let (etsv, ep_of) = episodes_tsv(&eps_by_sym);
            files.push((format!("episodes-{cname}.tsv"), etsv));
            files.push((
                format!("fills-{cname}.tsv"),
                fills_tsv(&ff, &lad, &by_sym, &ep_of)?,
            ));
        }
        cell_json.insert(cname.clone(), json!({ "coins": coins_json }));
    }
    Ok((
        json!({ "label": spec.label, "base": spec.base, "cells": cell_json }),
        files,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tr(t_out: i64, t_in: i64, net: f64, mult: f64, mfe: f64, mae: f64) -> Tr {
        Tr {
            t_out,
            t_in,
            net,
            mult,
            mfe,
            mae,
            forced: false,
        }
    }

    /// every fill its own episode (the metrics as they were per fill)
    fn cm(t: &mut [Tr], cap: f64, ms0: f64, nd: usize) -> (Metrics, Vec<(i64, f64)>) {
        let e: Vec<EpM> = t
            .iter()
            .map(|x| EpM {
                usd: POS * x.net / 1e4,
                size: POS * x.mult,
                t_close: x.t_out,
            })
            .collect();
        coin_metrics(t, &e, cap, ms0, nd)
    }

    #[test]
    fn two_overlapping_fills_are_one_trade_of_the_metrics_and_the_net_is_unchanged() {
        // two fills of 500 $ overlap: +10 $ and -4 $ are one episode of +6 $ on a 1 000 $ position at most
        let mut t = vec![
            tr(10_000, 0, 200.0, 1.0, 0.0, 0.0),
            tr(20_000, 5_000, -80.0, 1.0, 0.0, 0.0),
        ];
        let e = [EpM {
            usd: 6.0,
            size: 1000.0,
            t_close: 20_000,
        }];
        let (m, s) = coin_metrics(&mut t, &e, 1000.0, 0.0, 2);
        assert_eq!((m.n, m.n_fills), (1, 2));
        assert!(
            (m.usd - 6.0).abs() < 1e-9,
            "the net is the sum of the fills"
        );
        assert!(
            (s[1].1 - 0.6).abs() < 1e-9,
            "the curve stays on the fills' exits"
        );
        assert!((m.win_pct - 100.0).abs() < 1e-9);
        assert!((m.best_pct - 0.6).abs() < 1e-9);
    }

    #[test]
    fn forced_closes_are_counted_with_their_dollars_and_percent_of_capital() {
        // the second of three trades was closed at the end of the tape: -100 $ of 1 000 $ capital
        let mut t = vec![
            tr(10_000, 0, 1000.0, 1.0, 0.0, 0.0),
            Tr {
                forced: true,
                ..tr(20_000, 0, -2000.0, 1.0, 0.0, 0.0)
            },
            tr(30_000, 0, 400.0, 1.0, 0.0, 0.0),
        ];
        let (m, _) = cm(&mut t, 1000.0, 0.0, 2);
        assert_eq!(m.forced_n, 1);
        assert!((m.forced_usd - (-100.0)).abs() < 1e-9);
        let o = metrics_json(&m, 0.0, 1000.0);
        assert_eq!(o["forced_n"], 1);
        assert!((o["forced_pct"].as_f64().unwrap() - (-10.0)).abs() < 1e-9);
        assert!((o["forced_usd"].as_f64().unwrap() - (-100.0)).abs() < 1e-9);
    }

    #[test]
    fn equity_and_drawdown_of_three_trades() {
        // exits on the second 10, 20, 30 of a one-day frame: +50 $ (1 000 bps of 500 $), -100 $, +20 $; capital 1 000 $
        let ms0 = 0.0;
        let mut t = vec![
            tr(10_000, 0, 1000.0, 1.0, 5.0, -3.0),
            tr(20_000, 0, -2000.0, 1.0, 1.0, -9.0),
            tr(30_000, 0, 400.0, 1.0, 2.0, -1.0),
        ];
        let (m, s) = cm(&mut t, 1000.0, ms0, 2);
        assert_eq!(m.n, 3);
        assert!((m.usd - (-30.0)).abs() < 1e-9);
        assert!((m.net_pct - (-3.0)).abs() < 1e-9);
        assert!((m.max_dd_usd - 100.0).abs() < 1e-9, "peak 50 -> trough -50");
        assert!((m.max_dd_pct - 10.0).abs() < 1e-9);
        assert_eq!(m.max_loss_run, 1);
        assert!((m.win_pct - 200.0 / 3.0).abs() < 1e-9);
        assert!((m.best_pct - 10.0).abs() < 1e-9 && (m.worst_pct - (-20.0)).abs() < 1e-9);
        assert_eq!(s.len(), 3);
        assert!(
            (s[1].1 - (-5.0)).abs() < 1e-9,
            "after the second trade -50 $ of 1 000 $"
        );
        assert!((m.mae_worst - (-0.09)).abs() < 1e-9);
    }

    #[test]
    fn exits_of_one_second_are_one_step() {
        // +100 $ and -100 $ in the same second: no drawdown; in two seconds (loss first): 100 $
        let mut t = vec![
            tr(1_000, 0, 2000.0, 1.0, 0.0, 0.0),
            tr(1_500, 1, -2000.0, 1.0, 0.0, 0.0),
        ];
        assert!(cm(&mut t, 1000.0, 0.0, 1).0.max_dd_usd.abs() < 1e-9);
        let mut t = vec![
            tr(1_000, 0, -2000.0, 1.0, 0.0, 0.0),
            tr(2_500, 1, 2000.0, 1.0, 0.0, 0.0),
        ];
        assert!((cm(&mut t, 1000.0, 0.0, 1).0.max_dd_usd - 100.0).abs() < 1e-9);
    }

    #[test]
    fn rung_weight_multiplier() {
        assert!((mult_of(0.5, 0.0, 5.0) - 1.5).abs() < 1e-12);
        assert!((mult_of(0.5, 4.0, 5.0) - 0.5).abs() < 1e-12);
        assert!((mult_of(0.0, 2.0, 5.0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn sharpe_is_none_for_a_flat_series_and_signed_otherwise() {
        let day = i64_from_f64(DAY_MS);
        let mut t = vec![
            tr(1_000, 0, 100.0, 1.0, 0.0, 0.0),
            tr(day + 1_000, 0, 100.0, 1.0, 0.0, 0.0),
        ];
        assert!(
            cm(&mut t, 1000.0, 0.0, 2).0.sharpe.is_nan(),
            "two equal days: sd 0"
        );
        let mut t = vec![
            tr(1_000, 0, 100.0, 1.0, 0.0, 0.0),
            tr(day + 1_000, 0, 300.0, 1.0, 0.0, 0.0),
        ];
        // daily 0.5 % and 1.5 %: mean 1.0, sd sqrt(0.5), Sharpe = 1 / 0.7071 x sqrt(365)
        let want = 1.0 / 0.5f64.sqrt() * 365.0f64.sqrt();
        assert!((cm(&mut t, 1000.0, 0.0, 2).0.sharpe - want).abs() < 1e-9);
    }

    fn pf(d: i64, ie: usize, t_in: i64, t_out: i64, how: i64) -> PFill {
        PFill {
            d,
            src: 0,
            ie,
            t_in,
            t_out,
            how,
        }
    }

    #[test]
    fn positions_of_the_engine_are_the_trades_and_every_fill_lands_in_one() {
        // window 1: two fills (ie 5, 9) are ONE position that leaves at 300; the fill of ie 40 is a second position; window 2: one fill
        let fl = [
            pf(1, 9, 120, 300, 0),
            pf(1, 5, 100, 300, 0),
            pf(1, 40, 500, 620, 8),
            pf(2, 7, 150, 230, 0),
        ];
        let row = |d: f64, ie: f64, nf: f64, net: f64| -> Vec<f64> {
            vec![
                0.0, 1.0, d, 0.0, ie, 1.0, nf, nf, 0.0, 0.0, 10.0, 11.0, 0.0, 0.0, net, 0.0, 0.0,
                1.0, 0.0, 0.0, 0.0,
            ]
        };
        let rows = [
            row(1.0, 5.0, 2.0, 2.0),
            row(1.0, 40.0, 1.0, -3.0),
            row(2.0, 7.0, 1.0, 1.0),
        ];
        let refs: Vec<&Vec<f64>> = rows.iter().collect();
        let e = position_episodes(&fl, &refs).unwrap();
        assert_eq!(e.len(), 3);
        assert_eq!((e[0].t_open, e[0].t_close, e[0].fills.len()), (100, 300, 2));
        assert_eq!(e[0].fills, vec![1, 0]);
        assert!((e[0].max_size - 2.0 * POS).abs() < 1e-9);
        assert_eq!((e[1].t_open, e[1].last_how, e[1].n_stop), (150, 0, 0));
        assert_eq!((e[2].t_open, e[2].last_how, e[2].n_stop), (500, 8, 1));
        // a count that does not cover the fills stops the join; so does a first fill at another ie
        assert!(position_episodes(&fl, &refs[..2]).is_err());
        let bad = [row(1.0, 6.0, 2.0, 2.0), rows[1].clone(), rows[2].clone()];
        let br: Vec<&Vec<f64>> = bad.iter().collect();
        assert!(position_episodes(&fl, &br).is_err());
    }
}
