//! TK-1125 MACD exit combos, the tables (pre-registration `kb/task/TK-1125/macd-exit.md` § «Combos», the critic's FIX `docs/research/reviews/tk1125-critic-2026-12-21-macd-combos-prereg.md`; В-339: every number is computed
//! here, Python is not used).
//!
//! `alpha-wickentry retune combos-tables --dir <passes> --hosts H-J,H-H --out <dir>`: reads, per host and phase, `<dir>/<host>-p<phase>/{cellmap.tsv, out/risk.tsv, out/risk-days.tsv, out/fills.tsv}` (one pass = OFF + the stop
//! references + the combos at one phase) and writes
//! * `combos-cells-<host>.tsv`: one row per cell, the medians over the 4 phases (the mean of the two middle ones) of the risk metrics of `risk.rs`, the stop exits, the hold shares, the lots under -10 %, the distinct-book key, the
//!   paired day-block bootstrap band of the `calmar` difference against each reference, the axes B1 - B5 against each reference and the label of the reading rule;
//! * `combos.md`: the trials, the label counts, the headline table per combo, the ranking by return / max drawdown, the concentration.
//!
//! The reading rule (written before the run; the critic's Q3 text). Axes, each scale-free, cell against its reference (OFF; second reading: OFF + the same stop tail, and the combo without the stop):
//! B1 `calmar` (marked return / max drawdown in $) · B2 `hi_days` ≥ · B3 `gap_max_h` ≤ and `gap_over_15d` not worse · B4 `pos_months` ≥ and `pos_weeks_pct` ≥ · B5 `liq_iso2, 3, 5` each ≤ and `wipe_2500` ≤. B1 is «better» when the median-phase
//! `calmar` is above the reference's AND the 5 % end of the band of the difference is above 0 (paired day-block bootstrap, the same resampled days for the cell and the reference, the median over the four phases of the difference
//! per draw), «tie» when the band holds 0, «worse» when its 95 % end is below 0. **supports the owner's reading**: median marked `ret_pct` > 0, B1 better at the median phase AND on the other host (same row) AND in at least 2 of the
//! 3 months (the block's own `calmar`), and at least 3 of B2 - B5 at least as good at the median phase. **partly**: B1 as above with 1 - 2 of B2 - B5, or 3 - 4 of B2 - B5 without B1. **not on these axes**: the rest.
//!
//! The drawdown axis D (TK-1125 sabotage audit F1 / F2, owner: «в процентах, просадке и перехаях речь тут»): B1 is a ratio and a paired band of a ratio whose denominator is OFF's single drawdown episode is empty of power (a day is absent from a
//! path with p = 0.35, and the path has no episode). D reads the two parts on the same resampled days, without a ratio: per draw the median over the phases of `dd_usd(cell) - dd_usd(ref)`; **the share of draws in which the cell's drawdown
//! is lower** (`*_dd_lower_pct`), the 5 % - 95 % ends of that difference, **the return at the reference's max drawdown** (the fixed lot scaled until the drawdowns are equal, `ret x dd_ref / dd`) minus the reference's return (the same
//! draws, % of the account), and **the return per max drawdown without the book's own single worst day** (`*_cal_xw`, the cell and the reference). D is «lower» when the share of draws with a lower drawdown is at least 95 %, «higher» when the share with a higher one is (an equal drawdown is neither). The label:
//! a row the rule above calls «not» whose drawdown is lower (D «lower») on this host and on the other one, with a positive median return, is **dd-lower** (the $ axis alone cannot call a smaller drawdown «not better»); every other label is the rule's.

use super::risk::{compose, dd_episode_days, ret_at_dd, without_worst_day, DayRow};
use super::volcut::median;
use crate::wickentry::macd::RULE_P;
use crate::wickwalk::num::{f64_from_usize, i64_from_f64};
use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

/// The grid phases in ms.
pub const PHASES: [i64; 4] = [0, 250, 500, 750];
const NP: usize = 4;
/// The lot size of the book, $.
const POS: f64 = 500.0;
/// A lot under -10 % of its size.
const BAD_LOT: f64 = -0.10 * POS;
/// The `how` code of a stop exit.
const HOW_STOP: u8 = 4;
const EPS: f64 = 1e-9;

/// What `alpha-wickentry retune combos-tables` reads.
pub struct CombosTablesArgs {
    /// the pass roots (the first grid, the second grid): the cells of later roots whose identity is already there are repeats (compared, not added)
    pub dirs: Vec<PathBuf>,
    pub hosts: Vec<String>,
    pub out: PathBuf,
    pub d0: f64,
    /// bootstrap draws and the block length in days
    pub draws: usize,
    pub block: usize,
    pub seed: u64,
}

/// One cell of `cellmap.tsv` (`combos_cells.py`).
#[derive(Clone, Debug)]
struct Def {
    id: u32,
    role: String,
    combo: String,
    setting: String,
    stop: String,
}

impl Def {
    /// The identity of the row across hosts.
    fn ident(&self) -> String {
        format!(
            "{}|{}|{}|{}",
            self.role, self.combo, self.setting, self.stop
        )
    }
}

/// A TSV row by header name; a `|`-joined field is a list.
pub(super) type Rec = HashMap<String, Vec<f64>>;

#[derive(Clone, Debug, Default)]
pub struct FillStat {
    pub(super) lots: f64,
    pub(super) net: f64,
    pub(super) stop_n: f64,
    pub(super) stop_net: f64,
    pub(super) h10: f64,
    pub(super) h30: f64,
    pub(super) h60: f64,
    pub(super) bad_n: f64,
    pub(super) bad_usd: f64,
    pub(super) worst: f64,
    pub(super) hash: u64,
    /// the worst lot / position loss as a share of its notional (0.2 = 20 %), the losses of the lots stopped out (`how` 4) as % of the entry price: median, p90, max
    pub(super) lot_frac: f64,
    pub(super) pos_frac: f64,
    pub(super) sl_med: f64,
    pub(super) sl_p90: f64,
    pub(super) sl_max: f64,
    /// the largest loss in $ of one position (the sum of the net of its lots; 0 when no position lost)
    pub(super) pos_loss: f64,
    /// the lots whose stop never armed: closed before the end of the grace window of their own fill or of a later fill of their side (0 for a cell without a stop)
    pub(super) unarmed: f64,
    /// the adverse excursion of the lots from their fill (`mae_bps`, magnitude), the 90th percentile and the maximum (NaN when `fills.tsv` has no such column)
    pub(super) mae_p90: f64,
    pub(super) mae_max: f64,
    /// the stop order's gap, ms from the print that sent it to the print that filled it (`macd-shape.tsv`, `mx_stop_gap_ms`), median and maximum over the stop exits (NaN without them)
    pub(super) gap_med: f64,
    pub(super) gap_max: f64,
    /// rule P (В-354) exits of the cell (`mx_kind` 8) and their labels from `macd-shape.tsv`: the mean of `mx_brk` (the trend's breaks from the exit's on, each a P trigger), the % with `mx_brk_x1` 1 (the exit's
    /// break was a one-bar dip) and with `mx_brk_new` 1 (the trend made a new high after the exit), over the lots where the label is known (NaN without them)
    pub(super) p_n: f64,
    pub(super) p_brk: f64,
    pub(super) p_x1: f64,
    pub(super) p_new: f64,
    /// rule P's labels of PS-1455 amendment 1 (the critic's FIX F1 – F3)
    pub(super) pl: PLab,
}

/// Rule P's labels added by PS-1455 amendment 1, of one cell in one phase (the median of the 4 phases in the table); NaN for none.
/// F1, bar-free: `run_bars` the mean bars of the favourable run after the exit's break (the break bar to the run's end), `brk_bar` the breaks of all runs over the bars of all runs (the share of the run's bars that
/// were breaks), `brk_s` the breaks per second of the runs. F2: `sil_x` the % of P exits whose break bar had no print, `sil_brk` the % of the runs' breaks that fell on a bar without a print, `sil_n` their mean
/// number a run. F3, our readings, per lot: `trend1` the % of P exits that fired on the 2nd bar (a one-bar «trend»); `lots` the lots of the cell with a known entry colour, `fav` the % of them filled in the favourable
/// colour (P waits for a new cross), `fav_px` / `opp_px` the % of the favourable- / opposite-colour lots that left by P, `fav_hold` / `opp_hold` (s) and `fav_net` / `opp_net` (bps) their medians.
#[derive(Clone, Copy, Debug)]
pub(super) struct PLab {
    run_bars: f64,
    brk_bar: f64,
    brk_s: f64,
    sil_x: f64,
    sil_brk: f64,
    sil_n: f64,
    trend1: f64,
    lots: f64,
    fav: f64,
    fav_px: f64,
    opp_px: f64,
    fav_hold: f64,
    fav_net: f64,
    opp_hold: f64,
    opp_net: f64,
}

impl PLab {
    const NAN: PLab = PLab {
        run_bars: f64::NAN,
        brk_bar: f64::NAN,
        brk_s: f64::NAN,
        sil_x: f64::NAN,
        sil_brk: f64::NAN,
        sil_n: f64::NAN,
        trend1: f64::NAN,
        lots: f64::NAN,
        fav: f64::NAN,
        fav_px: f64::NAN,
        opp_px: f64::NAN,
        fav_hold: f64::NAN,
        fav_net: f64::NAN,
        opp_hold: f64::NAN,
        opp_net: f64::NAN,
    };

    /// The label columns in the order of the table.
    fn cols(&self) -> [f64; 15] {
        [
            self.run_bars,
            self.brk_bar,
            self.brk_s,
            self.sil_x,
            self.sil_brk,
            self.sil_n,
            self.trend1,
            self.lots,
            self.fav,
            self.fav_px,
            self.opp_px,
            self.fav_hold,
            self.fav_net,
            self.opp_hold,
            self.opp_net,
        ]
    }

    /// The median over the phases of every label (a phase without one does not count).
    fn med(v: &[FillStat]) -> PLab {
        let m = |f: fn(&PLab) -> f64| fmed_fin(v, |x| f(&x.pl));
        PLab {
            run_bars: m(|q| q.run_bars),
            brk_bar: m(|q| q.brk_bar),
            brk_s: m(|q| q.brk_s),
            sil_x: m(|q| q.sil_x),
            sil_brk: m(|q| q.sil_brk),
            sil_n: m(|q| q.sil_n),
            trend1: m(|q| q.trend1),
            lots: m(|q| q.lots),
            fav: m(|q| q.fav),
            fav_px: m(|q| q.fav_px),
            opp_px: m(|q| q.opp_px),
            fav_hold: m(|q| q.fav_hold),
            fav_net: m(|q| q.fav_net),
            opp_hold: m(|q| q.opp_hold),
            opp_net: m(|q| q.opp_net),
        }
    }
}

impl Default for PLab {
    fn default() -> PLab {
        PLab::NAN
    }
}

/// The `macd-shape.tsv` statistics of one cell in one phase.
#[derive(Clone, Copy)]
struct ShapeStat {
    gap_med: f64,
    gap_max: f64,
    p_n: f64,
    p_brk: f64,
    p_x1: f64,
    p_new: f64,
    pl: PLab,
}

/// The P exits' columns of one cell in one phase (one entry a lot that left by rule P).
#[derive(Default)]
struct PCols {
    brk: Vec<f64>,
    x1: Vec<f64>,
    new: Vec<f64>,
    bars: Vec<f64>,
    secs: Vec<f64>,
    sil: Vec<f64>,
    xsil: Vec<f64>,
    nrun: Vec<f64>,
}

/// One lot of a rule-P cell with a known entry colour: (filled in the favourable colour, left by rule P, hold s, net bps).
type PLot = (bool, bool, f64, f64);

/// The sum of `num` over the sum of `den` on the entries where both are finite; NaN for none.
fn pooled(num: &[f64], den: &[f64]) -> f64 {
    let (mut n, mut d) = (0.0, 0.0);
    for (a, b) in num.iter().zip(den) {
        if a.is_finite() && b.is_finite() {
            n += a;
            d += b;
        }
    }
    if d > 0.0 {
        n / d
    } else {
        f64::NAN
    }
}

/// The share of the lots in `g` that left by rule P (%) and the medians of their hold (s) and net (bps); NaN for an empty group.
fn plot_group(g: &[&PLot]) -> (f64, f64, f64) {
    if g.is_empty() {
        return (f64::NAN, f64::NAN, f64::NAN);
    }
    let med = |f: fn(&&PLot) -> f64| {
        let x: Vec<f64> = g.iter().map(f).filter(|y| y.is_finite()).collect();
        if x.is_empty() {
            f64::NAN
        } else {
            median(&x)
        }
    };
    (
        100.0 * f64_from_usize(g.iter().filter(|l| l.1).count()) / f64_from_usize(g.len()),
        med(|l| l.2),
        med(|l| l.3),
    )
}

/// The labels of PS-1455 amendment 1 of one cell in one phase from its P exits and its lots with a known entry colour.
fn plab_of(c: &PCols, lots: &[PLot]) -> PLab {
    let one_bar: Vec<f64> = c
        .nrun
        .iter()
        .map(|&n| {
            if n.is_finite() {
                f64::from(u8::from(n < 1.5))
            } else {
                f64::NAN
            }
        })
        .collect();
    let fav: Vec<&PLot> = lots.iter().filter(|l| l.0).collect();
    let opp: Vec<&PLot> = lots.iter().filter(|l| !l.0).collect();
    let (fav_px, fav_hold, fav_net) = plot_group(&fav);
    let (opp_px, opp_hold, opp_net) = plot_group(&opp);
    PLab {
        run_bars: mean_fin(&c.bars),
        brk_bar: pooled(&c.brk, &c.bars),
        brk_s: pooled(&c.brk, &c.secs),
        sil_x: pct_one(&c.xsil),
        sil_brk: 100.0 * pooled(&c.sil, &c.brk),
        sil_n: mean_fin(&c.sil),
        trend1: pct_one(&one_bar),
        lots: if lots.is_empty() {
            f64::NAN
        } else {
            f64_from_usize(lots.len())
        },
        fav: if lots.is_empty() {
            f64::NAN
        } else {
            100.0 * f64_from_usize(fav.len()) / f64_from_usize(lots.len())
        },
        fav_px,
        opp_px,
        fav_hold,
        fav_net,
        opp_hold,
        opp_net,
    }
}

/// The mean of the finite values and the % of them above one half (a 1 / 0 label); NaN for none.
fn mean_fin(v: &[f64]) -> f64 {
    let x: Vec<f64> = v.iter().copied().filter(|y| y.is_finite()).collect();
    if x.is_empty() {
        f64::NAN
    } else {
        x.iter().sum::<f64>() / f64_from_usize(x.len())
    }
}

fn pct_one(v: &[f64]) -> f64 {
    let x: Vec<f64> = v.iter().copied().filter(|y| y.is_finite()).collect();
    if x.is_empty() {
        f64::NAN
    } else {
        100.0 * f64_from_usize(x.iter().filter(|&&y| y > 0.5).count()) / f64_from_usize(x.len())
    }
}

/// One host: its cells and, per cell and phase, the risk record, the day rows and the fills statistics.
struct Host {
    name: String,
    defs: Vec<Def>,
    risk: Vec<Vec<Rec>>,
    days: Vec<Vec<Vec<DayRow>>>,
    fs: Vec<Vec<FillStat>>,
    /// repeated rows of a later root (identity already present): (compared, byte-equal in all 4 phases)
    repeats: (usize, usize),
}

pub(super) fn parse_f(s: &str) -> f64 {
    s.trim().parse::<f64>().unwrap_or(f64::NAN)
}

pub(super) fn read_tsv(p: &Path) -> Result<(Vec<String>, Vec<Vec<String>>)> {
    let text = std::fs::read_to_string(p).with_context(|| format!("read {}", p.display()))?;
    let mut lines = text.lines().filter(|l| !l.is_empty());
    let head: Vec<String> = lines
        .next()
        .ok_or_else(|| anyhow!("{} is empty", p.display()))?
        .split('\t')
        .map(str::to_string)
        .collect();
    let rows = lines
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect();
    Ok((head, rows))
}

fn read_cellmap(p: &Path) -> Result<Vec<Def>> {
    let (h, rows) = read_tsv(p)?;
    let ix = |n: &str| {
        h.iter()
            .position(|c| c == n)
            .ok_or_else(|| anyhow!("cellmap: no column {n}"))
    };
    let (i_id, i_role, i_combo, i_set, i_stop) = (
        ix("id")?,
        ix("role")?,
        ix("combo")?,
        ix("setting")?,
        ix("stop")?,
    );
    let g = |r: &Vec<String>, i: usize| r.get(i).cloned().unwrap_or_default();
    Ok(rows
        .iter()
        .map(|r| Def {
            id: g(r, i_id).parse().unwrap_or(0),
            role: g(r, i_role),
            combo: g(r, i_combo),
            setting: g(r, i_set),
            stop: g(r, i_stop),
        })
        .collect())
}

/// `risk.tsv` of one pass: the record of every cell by its id.
pub(super) fn read_risk(p: &Path) -> Result<HashMap<u32, Rec>> {
    let (h, rows) = read_tsv(p)?;
    let mut out = HashMap::new();
    for r in &rows {
        let rec: Rec = h
            .iter()
            .zip(r)
            .map(|(k, v)| {
                let xs = if v.is_empty() {
                    Vec::new()
                } else {
                    v.split('|').map(parse_f).collect()
                };
                (k.clone(), xs)
            })
            .collect();
        let id = rec
            .get("cell")
            .and_then(|v| v.first())
            .copied()
            .unwrap_or(f64::NAN);
        out.insert(id_of(id), rec);
    }
    Ok(out)
}

pub(super) fn id_of(x: f64) -> u32 {
    if x.is_finite() && x >= 0.0 {
        format!("{x:.0}").parse().unwrap_or(0)
    } else {
        0
    }
}

/// `risk-days.tsv` of one pass: the day rows of every cell in the order of the days.
pub(super) fn read_days(p: &Path) -> Result<HashMap<u32, Vec<DayRow>>> {
    let (h, rows) = read_tsv(p)?;
    let ix = |n: &str| {
        h.iter()
            .position(|c| c == n)
            .ok_or_else(|| anyhow!("risk-days: no column {n}"))
    };
    let (ic, ie, iu, id, idd) = (ix("cell")?, ix("e")?, ix("up")?, ix("dn")?, ix("dd_in")?);
    let g = |r: &Vec<String>, i: usize| parse_f(r.get(i).map_or("", String::as_str));
    let mut out: HashMap<u32, Vec<DayRow>> = HashMap::new();
    for r in &rows {
        out.entry(id_of(g(r, ic))).or_default().push(DayRow {
            e: g(r, ie),
            up: g(r, iu),
            dn: g(r, id),
            dd_in: g(r, idd),
        });
    }
    Ok(out)
}

/// The statistics of every cell of a pass from `fills.tsv` (streamed: the lots are not kept).
pub(super) fn read_fills(
    p: &Path,
    graces: &HashMap<u32, (i64, bool)>,
) -> Result<HashMap<u32, FillStat>> {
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
    let (ic, icoin, isd, irung, itin, ihow, inet, itout) = (
        ix("cell")?,
        ix("coin")?,
        ix("sd")?,
        ix("rung")?,
        ix("t_in_ms")?,
        ix("how")?,
        ix("net_usd")?,
        ix("t_out_ms")?,
    );
    let (ijob, ipos, ipin, ipout) = (ix("job")?, ix("pos")?, ix("p_in")?, ix("p_out")?);
    let imae = ix("mae_bps").ok();
    // the lots of the cells with a grace window: (the side's key, entry ms, exit ms), for the lots whose stop never armed
    let mut lifes: HashMap<u32, Vec<(u64, i64, i64)>> = HashMap::new();
    let mut maes: HashMap<u32, Vec<f64>> = HashMap::new();
    let mut out: HashMap<u32, FillStat> = HashMap::new();
    // per cell: the positions (job, coin, pos) -> (net, lots); the losses of the stopped lots in % of the entry price
    let mut poss: HashMap<(u32, u64), (f64, f64)> = HashMap::new();
    let mut sloss: HashMap<u32, Vec<f64>> = HashMap::new();
    let mut line = String::new();
    loop {
        line.clear();
        if rd.read_line(&mut line)? == 0 {
            break;
        }
        let f: Vec<&str> = line.trim_end().split('\t').collect();
        let g = |i: usize| f.get(i).copied().unwrap_or("");
        let net = parse_f(g(inet));
        let hold = (parse_f(g(itout)) - parse_f(g(itin))) / 1000.0;
        let how: u8 = g(ihow).parse().unwrap_or(0);
        let mut hs = std::collections::hash_map::DefaultHasher::new();
        (
            g(icoin),
            g(isd).starts_with('-'),
            g(irung),
            g(itin),
            g(itout),
            how,
            net.to_bits(),
        )
            .hash(&mut hs);
        let cid = id_of(parse_f(g(ic)));
        if graces.get(&cid).is_some_and(|&(gr, _)| gr > 0) {
            let mut sk = std::collections::hash_map::DefaultHasher::new();
            (g(ijob), g(icoin), g(isd).starts_with('-')).hash(&mut sk);
            lifes.entry(cid).or_default().push((
                sk.finish(),
                i64_from_f64(parse_f(g(itin))),
                i64_from_f64(parse_f(g(itout))),
            ));
        }
        if let Some(i) = imae {
            let m = parse_f(g(i));
            if m.is_finite() {
                maes.entry(cid).or_default().push(-m.min(0.0));
            }
        }
        let mut ph = std::collections::hash_map::DefaultHasher::new();
        (g(ijob), g(icoin), g(ipos)).hash(&mut ph);
        let e = poss.entry((cid, ph.finish())).or_insert((0.0, 0.0));
        e.0 += net;
        e.1 += 1.0;
        if how == HOW_STOP {
            let (pi, po) = (parse_f(g(ipin)), parse_f(g(ipout)));
            let sd = if g(isd).starts_with('-') { -1.0 } else { 1.0 };
            sloss
                .entry(cid)
                .or_default()
                .push(100.0 * sd * (pi - po) / pi);
        }
        let s = out.entry(cid).or_default();
        s.lots += 1.0;
        s.net += net;
        if how == HOW_STOP {
            s.stop_n += 1.0;
            s.stop_net += net;
        }
        s.h10 += f64::from(u8::from(hold > 10.0));
        s.h30 += f64::from(u8::from(hold > 30.0));
        s.h60 += f64::from(u8::from(hold > 60.0));
        if net < BAD_LOT {
            s.bad_n += 1.0;
            s.bad_usd += net;
        }
        s.worst = s.worst.min(net);
        // the sum of the lot hashes: independent of the order of the rows
        s.hash = s.hash.wrapping_add(hs.finish());
    }
    for ((cid, _), (net, n)) in poss {
        if let Some(s) = out.get_mut(&cid) {
            s.pos_frac = s.pos_frac.max(-net / (n * POS));
            s.pos_loss = s.pos_loss.max(-net);
        }
    }
    for (cid, v) in &mut lifes {
        let (grace, restart) = graces.get(cid).copied().unwrap_or((0, true));
        v.sort_unstable();
        let mut n = 0usize;
        for (i, &(key, t_in, t_out)) in v.iter().enumerate() {
            let mut arm = t_in.saturating_add(grace);
            if restart {
                for &(k2, t2, _) in v.iter().skip(i + 1) {
                    if k2 != key || t2 >= t_out {
                        break;
                    }
                    arm = arm.max(t2.saturating_add(grace));
                }
            }
            n += usize::from(t_out < arm);
        }
        if let Some(s) = out.get_mut(cid) {
            s.unarmed = f64_from_usize(n);
        }
    }
    for (cid, v) in &mut maes {
        v.sort_by(f64::total_cmp);
        if let Some(s) = out.get_mut(cid) {
            s.mae_p90 = v
                .get((v.len() * 9 / 10).min(v.len().saturating_sub(1)))
                .copied()
                .unwrap_or(f64::NAN);
            s.mae_max = v.last().copied().unwrap_or(f64::NAN);
        }
    }
    for (cid, s) in &mut out {
        if imae.is_none() {
            s.mae_p90 = f64::NAN;
            s.mae_max = f64::NAN;
        }
        s.lot_frac = (-s.worst / POS).max(0.0);
        if let Some(v) = sloss.get_mut(cid) {
            v.sort_by(f64::total_cmp);
            s.sl_med = median(v);
            s.sl_p90 = v
                .get((v.len() * 9 / 10).min(v.len().saturating_sub(1)))
                .copied()
                .unwrap_or(f64::NAN);
            s.sl_max = v.last().copied().unwrap_or(f64::NAN);
        }
    }
    Ok(out)
}

/// The stop order's gap of every cell from `macd-shape.tsv` (`mx_stop_gap_ms` of the lots whose `how` is 4): median and maximum in ms; rule P's exits and their labels (`mx_kind` 8: `mx_brk`, `mx_brk_x1`,
/// `mx_brk_new`, the columns are optional: a pass of an older binary has none); a cell with neither is absent, so is every cell of a pass without the file.
fn read_shape(p: &Path) -> Result<HashMap<u32, ShapeStat>> {
    let Ok(f) = std::fs::File::open(p) else {
        return Ok(HashMap::new());
    };
    let mut rd = BufReader::new(f);
    let mut head = String::new();
    rd.read_line(&mut head)?;
    let h: Vec<&str> = head.trim_end().split('\t').collect();
    let (Some(ic), Some(ihow), Some(ig)) = (
        h.iter().position(|c| *c == "cell"),
        h.iter().position(|c| *c == "how"),
        h.iter().position(|c| *c == "mx_stop_gap_ms"),
    ) else {
        return Ok(HashMap::new());
    };
    let col = |name: &str| h.iter().position(|c| *c == name);
    let (ik, ib, ix, inew) = (
        col("mx_kind"),
        col("mx_brk"),
        col("mx_brk_x1"),
        col("mx_brk_new"),
    );
    // amendment 1 (the columns are optional too): the run in bars and seconds, the silent breaks, the entry colour, the bars before the break; a lot's hold and net
    let (ibars, isecs, isil, ixsil) = (
        col("mx_brk_bars"),
        col("mx_brk_s"),
        col("mx_brk_silent"),
        col("mx_brk_x_silent"),
    );
    let (ifav, inrun, ihold, inet) = (
        col("mx_p_entry_fav"),
        col("mx_p_nrun"),
        col("mx_hold_s"),
        col("net_bps"),
    );
    let mut gaps: HashMap<u32, Vec<f64>> = HashMap::new();
    // per cell: the P exits' columns, and the lots whose entry colour is known
    let mut pl: HashMap<u32, PCols> = HashMap::new();
    let mut plots: HashMap<u32, Vec<PLot>> = HashMap::new();
    let mut line = String::new();
    loop {
        line.clear();
        if rd.read_line(&mut line)? == 0 {
            break;
        }
        let f: Vec<&str> = line.trim_end().split('\t').collect();
        let g = |i: usize| f.get(i).copied().unwrap_or("");
        let gi = |i: Option<usize>| i.map_or(f64::NAN, |i| parse_f(g(i)));
        let gap = parse_f(g(ig));
        let id = id_of(parse_f(g(ic)));
        if g(ihow).parse::<u8>().ok() == Some(HOW_STOP) && gap.is_finite() {
            gaps.entry(id).or_default().push(gap);
        }
        let is_p = ik.and_then(|i| g(i).parse::<u8>().ok()) == Some(RULE_P);
        if is_p {
            let e = pl.entry(id).or_default();
            for (v, i) in [
                (&mut e.brk, ib),
                (&mut e.x1, ix),
                (&mut e.new, inew),
                (&mut e.bars, ibars),
                (&mut e.secs, isecs),
                (&mut e.sil, isil),
                (&mut e.xsil, ixsil),
                (&mut e.nrun, inrun),
            ] {
                v.push(gi(i));
            }
        }
        let fav = gi(ifav);
        if fav.is_finite() {
            plots
                .entry(id)
                .or_default()
                .push((fav > 0.5, is_p, gi(ihold), gi(inet)));
        }
    }
    let mut out: HashMap<u32, ShapeStat> = HashMap::new();
    let none = ShapeStat {
        gap_med: f64::NAN,
        gap_max: f64::NAN,
        p_n: 0.0,
        p_brk: f64::NAN,
        p_x1: f64::NAN,
        p_new: f64::NAN,
        pl: PLab::NAN,
    };
    for (c, v) in gaps {
        let e = out.entry(c).or_insert(none);
        e.gap_med = median(&v);
        e.gap_max = v.iter().copied().fold(f64::NAN, f64::max);
    }
    let cells: std::collections::BTreeSet<u32> = pl.keys().chain(plots.keys()).copied().collect();
    for c in cells {
        let cols = pl.remove(&c).unwrap_or_default();
        let lots = plots.remove(&c).unwrap_or_default();
        let e = out.entry(c).or_insert(none);
        if !cols.brk.is_empty() {
            e.p_n = f64_from_usize(cols.brk.len());
            e.p_brk = mean_fin(&cols.brk);
            e.p_x1 = pct_one(&cols.x1);
            e.p_new = pct_one(&cols.new);
        }
        e.pl = plab_of(&cols, &lots);
    }
    Ok(out)
}

/// The grace window of a cell's stop in ms and whether it restarts at every fill of the side (`sp`, default yes): `None` for a cell without a stop tail.
fn grace_of(stop: &str) -> Option<(i64, bool)> {
    let (g, _) = tail_of(stop)?;
    let restart = !stop.split(';').any(|p| p == "sp=0");
    Some((i64_from_f64((g * 1000.0).round()), restart))
}

fn read_host(dir: &Path, name: &str) -> Result<Host> {
    let mut defs: Vec<Def> = Vec::new();
    let mut risk: Vec<Vec<Rec>> = Vec::new();
    let mut days: Vec<Vec<Vec<DayRow>>> = Vec::new();
    let mut fs: Vec<Vec<FillStat>> = Vec::new();
    for (pi, ph) in PHASES.iter().enumerate() {
        let d = dir.join(format!("{name}-p{ph}"));
        let dm = read_cellmap(&d.join("cellmap.tsv"))?;
        if pi == 0 {
            defs = dm;
            risk = vec![Vec::new(); defs.len()];
            days = vec![Vec::new(); defs.len()];
            fs = vec![Vec::new(); defs.len()];
        } else if dm.len() != defs.len() {
            return Err(anyhow!("{name}: the cellmap of phase {ph} differs"));
        }
        let rk = read_risk(&d.join("out/risk.tsv"))?;
        let dy = read_days(&d.join("out/risk-days.tsv"))?;
        let graces: HashMap<u32, (i64, bool)> = defs
            .iter()
            .filter_map(|d| grace_of(&d.stop).map(|g| (d.id, g)))
            .collect();
        let fl = read_fills(&d.join("out/fills.tsv"), &graces)?;
        let gp = read_shape(&d.join("out/macd-shape.tsv"))?;
        for (ci, def) in defs.iter().enumerate() {
            risk.get_mut(ci)
                .ok_or_else(|| anyhow!("cell index"))?
                .push(rk.get(&def.id).cloned().unwrap_or_default());
            days.get_mut(ci)
                .ok_or_else(|| anyhow!("cell index"))?
                .push(dy.get(&def.id).cloned().unwrap_or_default());
            fs.get_mut(ci).ok_or_else(|| anyhow!("cell index"))?.push({
                let mut f = fl.get(&def.id).cloned().unwrap_or_default();
                (f.gap_med, f.gap_max, f.p_brk, f.p_x1, f.p_new) =
                    (f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN);
                f.pl = PLab::NAN;
                if let Some(sh) = gp.get(&def.id) {
                    (f.gap_med, f.gap_max) = (sh.gap_med, sh.gap_max);
                    (f.p_n, f.p_brk, f.p_x1, f.p_new) = (sh.p_n, sh.p_brk, sh.p_x1, sh.p_new);
                    f.pl = sh.pl;
                }
                f
            });
        }
    }
    Ok(Host {
        name: name.to_string(),
        defs,
        risk,
        days,
        fs,
        repeats: (0, 0),
    })
}

/// Append the cells of `b` whose identity `a` does not have (ids + 1000); a row `a` already has is a repeat: its 4 phase books must equal `a`'s.
fn merge(mut a: Host, b: Host) -> Host {
    let have: HashMap<String, usize> = a
        .defs
        .iter()
        .enumerate()
        .map(|(i, d)| (d.ident(), i))
        .collect();
    let (mut n, mut ok) = a.repeats;
    for (((d, r), dy), f) in b.defs.into_iter().zip(b.risk).zip(b.days).zip(b.fs) {
        if let Some(&i) = have.get(&d.ident()) {
            n += 1;
            ok += usize::from(a.fs.get(i).is_some_and(|af| {
                af.iter()
                    .zip(&f)
                    .all(|(x, y)| x.hash == y.hash && x.lots.to_bits() == y.lots.to_bits())
            }));
        } else {
            let mut d = d;
            d.id += 1000;
            a.defs.push(d);
            a.risk.push(r);
            a.days.push(dy);
            a.fs.push(f);
        }
    }
    a.repeats = (n, ok);
    a
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the medians, the bootstrap, the axes

/// The value of a scalar column of a record (NaN when absent).
pub(super) fn sc(r: &Rec, k: &str) -> f64 {
    r.get(k)
        .and_then(|v| v.first())
        .copied()
        .unwrap_or(f64::NAN)
}

/// The per-phase risk records of cell `c` (none for an index outside the host).
fn risk_of(h: &Host, c: usize) -> &[Rec] {
    h.risk.get(c).map_or(&[][..], Vec::as_slice)
}

/// A block's `calmar` for the month rule: no drawdown in the block counts as above every finite value when the block's result is positive, below when it is not.
pub(super) fn month_cal(r: &Rec, b: usize) -> f64 {
    let c = r
        .get("calmar_month")
        .and_then(|v| v.get(b))
        .copied()
        .unwrap_or(f64::NAN);
    if c.is_nan() {
        let m = r
            .get("month_pct")
            .and_then(|v| v.get(b))
            .copied()
            .unwrap_or(0.0);
        if m > 0.0 {
            f64::INFINITY
        } else {
            f64::NEG_INFINITY
        }
    } else {
        c
    }
}

pub(super) fn cal_of(ret: f64, dd: f64) -> f64 {
    if dd > EPS {
        ret / dd
    } else if ret > EPS {
        1e6
    } else if ret < -EPS {
        -1e6
    } else {
        0.0
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// The resampled day indices of every draw: circular blocks of `block` days until `n` days.
pub(super) fn draws_of(n: usize, block: usize, draws: usize, seed: u64) -> Vec<Vec<usize>> {
    let mut rng = Rng(seed);
    let block = block.max(1);
    (0..draws)
        .map(|_| {
            let mut idx = Vec::with_capacity(n + block);
            while idx.len() < n {
                let s =
                    usize::try_from(rng.next() % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0);
                idx.extend((0..block).map(|j| (s + j) % n.max(1)));
            }
            idx.truncate(n);
            idx
        })
        .collect()
}

/// One bootstrap draw of one cell: per phase the `calmar`, the result and the max drawdown (both in $) of the resampled days.
#[derive(Clone, Copy, Debug, Default)]
struct Draw {
    cal: [f64; NP],
    ret: [f64; NP],
    dd: [f64; NP],
}

/// `draws[cell][draw]` of every cell on the resampled days.
fn boot_draws(h: &Host, a: &CombosTablesArgs) -> Vec<Vec<Draw>> {
    let n = h
        .days
        .iter()
        .flat_map(|c| c.iter().map(Vec::len))
        .filter(|&l| l > 0)
        .min()
        .unwrap_or(0);
    let idxs = draws_of(n, a.block, a.draws, a.seed);
    let mut buf: Vec<DayRow> = Vec::new();
    h.days
        .iter()
        .map(|per_phase| {
            idxs.iter()
                .map(|idx| {
                    let mut o = Draw::default();
                    // the arrays hold NP phases: the zip stops at the first NP phases
                    for (((ds, oc), or), od) in per_phase
                        .iter()
                        .zip(&mut o.cal)
                        .zip(&mut o.ret)
                        .zip(&mut o.dd)
                    {
                        buf.clear();
                        buf.extend(idx.iter().filter_map(|&i| ds.get(i).copied()));
                        let (ret, dd) = compose(&buf, a.d0);
                        *oc = cal_of(ret, dd);
                        *or = ret;
                        *od = dd;
                    }
                    o
                })
                .collect()
        })
        .collect()
}

/// The 5 % and 95 % ends of the median-over-phases difference of the `calmar` of two cells over the draws.
fn band(boot: &[Vec<Draw>], c: usize, r: usize) -> (f64, f64) {
    let (Some(bc), Some(br)) = (boot.get(c), boot.get(r)) else {
        return (f64::NAN, f64::NAN);
    };
    let d: Vec<f64> = bc
        .iter()
        .zip(br)
        .map(|(x, y)| {
            let v: Vec<f64> = x.cal.iter().zip(&y.cal).map(|(p, q)| p - q).collect();
            median(&v)
        })
        .collect();
    ends(d)
}

/// The 5 % and 95 % ends of the draws' values.
fn ends(mut d: Vec<f64>) -> (f64, f64) {
    d.sort_by(f64::total_cmp);
    let n = d.len();
    if n == 0 {
        return (f64::NAN, f64::NAN);
    }
    let lo = d.get(n * 5 / 100).copied().unwrap_or(f64::NAN);
    let hi = d
        .get((n * 95 / 100).min(n - 1))
        .copied()
        .unwrap_or(f64::NAN);
    (lo, hi)
}

/// The share of draws in which the cell's drawdown is lower for the drawdown to count as lower (and, mirrored, higher).
const DD_SHARE: f64 = 0.95;

/// The paired drawdown reading of a cell against a reference on the same resampled days (per draw the median over the phases): the 5 % / 95 % ends of `dd_usd(cell) - dd_usd(ref)` ($), the share of draws in which the cell's drawdown
/// is lower, and the 5 % / 95 % ends of the cell's return at the reference's drawdown of that draw minus the reference's return (% of the account).
#[derive(Clone, Copy, Debug)]
struct DdBand {
    lo: f64,
    hi: f64,
    lower: f64,
    /// the share of draws in which the cell's drawdown is higher (an equal drawdown is neither)
    higher: f64,
    eq_lo: f64,
    eq_hi: f64,
}

fn dd_band(boot: &[Vec<Draw>], c: usize, r: usize, d0: f64) -> DdBand {
    let none = DdBand {
        lo: f64::NAN,
        hi: f64::NAN,
        lower: f64::NAN,
        higher: f64::NAN,
        eq_lo: f64::NAN,
        eq_hi: f64::NAN,
    };
    let (Some(bc), Some(br)) = (boot.get(c), boot.get(r)) else {
        return none;
    };
    let (mut dd, mut eq): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    for (x, y) in bc.iter().zip(br) {
        let d: Vec<f64> = x.dd.iter().zip(&y.dd).map(|(p, q)| p - q).collect();
        dd.push(median(&d));
        let e: Vec<f64> = x
            .ret
            .iter()
            .zip(&x.dd)
            .zip(y.ret.iter().zip(&y.dd))
            .filter_map(|((&xr, &xd), (&yr, &yd))| {
                let v = ret_at_dd(xr, xd, yd) - yr;
                v.is_finite().then_some(v)
            })
            .collect();
        if !e.is_empty() {
            eq.push(100.0 * median(&e) / d0);
        }
    }
    if dd.is_empty() {
        return none;
    }
    let share = |hit: &dyn Fn(f64) -> bool| {
        f64_from_usize(dd.iter().filter(|&&v| hit(v)).count()) / f64_from_usize(dd.len())
    };
    let (lower, higher) = (share(&|v| v < -EPS), share(&|v| v > EPS));
    let (lo, hi) = ends(dd);
    let (eq_lo, eq_hi) = ends(eq);
    DdBand {
        lo,
        hi,
        lower,
        higher,
        eq_lo,
        eq_hi,
    }
}

/// The drawdown axis against one reference: the cell's drawdown is lower in at least `DD_SHARE` of the paired draws, higher in at least `DD_SHARE`, or neither (equal books are neither).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DdV {
    Lower,
    Tie,
    Higher,
}

impl DdV {
    /// From the shares of draws with a lower and with a higher drawdown: an equal drawdown counts for neither.
    fn of(lower: f64, higher: f64) -> DdV {
        if lower >= DD_SHARE {
            DdV::Lower
        } else if higher >= DD_SHARE {
            DdV::Higher
        } else {
            DdV::Tie
        }
    }

    fn word(self) -> &'static str {
        match self {
            DdV::Lower => "lower",
            DdV::Tie => "tie",
            DdV::Higher => "higher",
        }
    }
}

/// The median over the phases of the return per max drawdown of a cell without its own single worst day (a phase without a drawdown left out).
fn cal_ex_worst(h: &Host, c: usize, d0: f64) -> f64 {
    let v: Vec<f64> = h.days.get(c).map_or_else(Vec::new, |per_phase| {
        per_phase
            .iter()
            .filter(|d| !d.is_empty())
            .filter_map(|d| {
                let (ret, dd) = without_worst_day(d, d0);
                (dd > EPS).then_some(ret / dd)
            })
            .collect()
    });
    if v.is_empty() {
        f64::NAN
    } else {
        median(&v)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum B1 {
    Better,
    Tie,
    Worse,
}

impl B1 {
    fn word(self) -> &'static str {
        match self {
            B1::Better => "better",
            B1::Tie => "tie",
            B1::Worse => "worse",
        }
    }
}

/// The axes of a cell against one reference.
#[derive(Clone, Debug)]
struct Axes {
    /// the reference's cell id
    ref_id: u32,
    b1: B1,
    lo: f64,
    hi: f64,
    diff: f64,
    months_ok: usize,
    /// B2 .. B5 at the median phase
    ok: [bool; 4],
    /// B2 .. B5: the phases (of 4) in which the cell is at least as good as the reference
    ph: [usize; 4],
    /// the drawdown axis (see the module doc): the verdict, the paired band, the return at the reference's drawdown and the reference's return (% of the account, the medians over the phases), the return per max drawdown of
    /// the cell and of the reference without their own single worst day
    dd: DdV,
    ddb: DdBand,
    eq_pct: f64,
    ref_pct: f64,
    cal_xw: f64,
    cal_xw_ref: f64,
    /// the overshoot axis (printed, not in the label): the cell's adverse excursion from the fill (90th percentile, maximum) is at most the reference's; `None` when `fills.tsv` carries no `mae_bps`
    ovs: Option<bool>,
}

fn axes_ok(c: &Rec, r: &Rec) -> [bool; 4] {
    let le = |k: &str| sc(c, k) <= sc(r, k);
    let ge = |k: &str| sc(c, k) >= sc(r, k);
    [
        ge("hi_days"),
        le("gap_max_h") && le("gap_over_15d"),
        ge("pos_months") && ge("pos_weeks_pct"),
        le("liq_iso2") && le("liq_iso3") && le("liq_iso5") && le("wipe_2500"),
    ]
}

fn axes(
    h: &Host,
    (mc, mr): (&Rec, &Rec),
    (c, r): (usize, usize),
    ref_id: u32,
    boot: &[Vec<Draw>],
    d0: f64,
) -> Axes {
    let (lo, hi) = band(boot, c, r);
    let ddb = dd_band(boot, c, r, d0);
    let diff = sc(mc, "calmar") - sc(mr, "calmar");
    let b1 = if lo > 0.0 && diff > 0.0 {
        B1::Better
    } else if hi < 0.0 {
        B1::Worse
    } else {
        B1::Tie
    };
    // `read_host` gives every cell its risk records; a missing one reads as no phases
    let (rc, rr) = (risk_of(h, c), risk_of(h, r));
    let nb = rc
        .first()
        .and_then(|rec| rec.get("calmar_month"))
        .map_or(0, Vec::len);
    let months_ok = (0..nb)
        .filter(|&b| {
            let cm: Vec<f64> = rc.iter().map(|x| month_cal(x, b)).collect();
            let rm: Vec<f64> = rr.iter().map(|x| month_cal(x, b)).collect();
            median(&cm) >= median(&rm)
        })
        .count();
    let mut ph = [0usize; 4];
    for (pc, pr) in rc.iter().zip(rr) {
        for (n, ok) in ph.iter_mut().zip(axes_ok(pc, pr)) {
            *n += usize::from(ok);
        }
    }
    Axes {
        ref_id,
        b1,
        lo,
        hi,
        diff,
        months_ok,
        ok: axes_ok(mc, mr),
        ph,
        dd: DdV::of(ddb.lower, ddb.higher),
        ddb,
        eq_pct: ret_at_dd(sc(mc, "ret_pct"), sc(mc, "dd_usd"), sc(mr, "dd_usd")),
        ref_pct: sc(mr, "ret_pct"),
        cal_xw: cal_ex_worst(h, c, d0),
        cal_xw_ref: cal_ex_worst(h, r, d0),
        ovs: overshoot_ok(h, c, r),
    }
}

/// The median over the phases of a fills statistic, the phases without one (NaN) left out; NaN when none has it.
fn fmed_fin(v: &[FillStat], f: impl Fn(&FillStat) -> f64) -> f64 {
    let x: Vec<f64> = v.iter().map(f).filter(|y| y.is_finite()).collect();
    if x.is_empty() {
        f64::NAN
    } else {
        median(&x)
    }
}

/// The overshoot axis: the adverse excursion of the lots from their fill (the price going on against the position after a limit filled, `mae_bps`): the cell's 90th percentile and maximum are at most the reference's.
fn overshoot_ok(h: &Host, c: usize, r: usize) -> Option<bool> {
    let f = |ci: usize, g: fn(&FillStat) -> f64| {
        fmed_fin(h.fs.get(ci).map_or(&[][..], Vec::as_slice), g)
    };
    let (cp, rp) = (f(c, |s| s.mae_p90), f(r, |s| s.mae_p90));
    let (cm, rm) = (f(c, |s| s.mae_max), f(r, |s| s.mae_max));
    (cp.is_finite() && rp.is_finite() && cm.is_finite() && rm.is_finite())
        .then_some(cp <= rp && cm <= rm)
}

/// The medians over the phases of every scalar column, as one record per cell.
pub(super) fn medians(rs: &[Rec]) -> Rec {
    let mut m: Rec = HashMap::new();
    if let Some(first) = rs.first() {
        for k in first.keys() {
            let v: Vec<f64> = rs
                .iter()
                .map(|r| sc(r, k))
                .filter(|x| !x.is_nan())
                .collect();
            m.insert(
                k.clone(),
                vec![if v.is_empty() { f64::NAN } else { median(&v) }],
            );
        }
    }
    m
}

fn label_of(
    ret_med: f64,
    b1: B1,
    other_host_ok: bool,
    months_ok: usize,
    ok: &[bool; 4],
) -> &'static str {
    let n = ok.iter().filter(|&&x| x).count();
    let b1_ok = b1 == B1::Better && other_host_ok && months_ok >= 2;
    if ret_med > 0.0 && b1_ok && n >= 3 {
        "supports"
    } else if (b1_ok && (1..=2).contains(&n)) || (!b1_ok && n >= 3) {
        "partly"
    } else {
        "not"
    }
}

/// The drawdown reading of the label: a row the rule calls «not» whose drawdown is lower (D) on this host and on the other one, with a positive median return, is «dd-lower»; the $ band alone cannot call a book with a smaller
/// drawdown «not better». Every other label is the rule's.
fn label_dd(base: &'static str, dd: DdV, other_dd_lower: bool, ret_med: f64) -> &'static str {
    if base == "not" && dd == DdV::Lower && other_dd_lower && ret_med > 0.0 {
        "dd-lower"
    } else {
        base
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// one host

/// One output row: the cell, its medians, its fills statistics and its readings against the three references.
struct Row {
    ci: usize,
    /// the cell's definition and its per-phase fills statistics (copies of `Host::defs[ci]`, `Host::fs[ci]`)
    def: Def,
    fs: Vec<FillStat>,
    m: Rec,
    fs_med: FillStat,
    /// the reference kinds: 0 OFF, 1 OFF + the same stop tail, 2 the combo without the stop
    refs: [Option<(usize, Axes)>; 3],
    labels: [&'static str; 3],
    key: [u64; NP],
    same_as_twin: bool,
    /// the return per max drawdown of the cell without its own single worst day (median over the phases)
    cal_xw: f64,
}

fn fmed(v: &[FillStat], f: impl Fn(&FillStat) -> f64) -> f64 {
    median(&v.iter().map(f).collect::<Vec<f64>>())
}

fn fmax(v: &[FillStat], f: impl Fn(&FillStat) -> f64) -> f64 {
    v.iter()
        .map(f)
        .filter(|x| !x.is_nan())
        .fold(f64::NAN, f64::max)
}

fn host_rows(h: &Host, a: &CombosTablesArgs) -> Vec<Row> {
    let boot = boot_draws(h, a);
    let by_key: HashMap<(String, String, String, String), usize> = h
        .defs
        .iter()
        .enumerate()
        .map(|(i, d)| {
            (
                (
                    d.role.clone(),
                    d.combo.clone(),
                    d.setting.clone(),
                    d.stop.clone(),
                ),
                i,
            )
        })
        .collect();
    let find = |role: &str, combo: &str, setting: &str, stop: &str| {
        by_key
            .get(&(
                role.to_string(),
                combo.to_string(),
                setting.to_string(),
                stop.to_string(),
            ))
            .copied()
    };
    let off = h.defs.iter().position(|d| d.role == "off").unwrap_or(0);
    let meds: Vec<Rec> = h.risk.iter().map(|rs| medians(rs)).collect();
    let mut rows = Vec::new();
    // `read_host` / `merge` keep `defs`, `risk` (hence `meds`) and `fs` the same length: one entry per cell
    for (ci, ((d, mc), fsc)) in h.defs.iter().zip(&meds).zip(&h.fs).enumerate() {
        let twin = if d.role == "combo" {
            find("combo0", &d.combo, &d.setting, "-")
        } else if d.role == "stop" {
            Some(off)
        } else {
            None
        };
        let stop_ref = if d.role == "combo" {
            find("stop", "-", "-", &d.stop)
        } else {
            None
        };
        let rf = [if ci == off { None } else { Some(off) }, stop_ref, twin];
        let mut refs: [Option<(usize, Axes)>; 3] = [None, None, None];
        for (slot, r) in refs.iter_mut().zip(rf) {
            // a reference index is a position in `defs`, so it has its definition and medians
            if let Some((r, mr, rd)) = r.and_then(|r| Some((r, meds.get(r)?, h.defs.get(r)?))) {
                *slot = Some((r, axes(h, (mc, mr), (ci, r), rd.id, &boot, a.d0)));
            }
        }
        let fsc = fsc.as_slice();
        let key = {
            let mut k = [0u64; NP];
            for (s, f) in k.iter_mut().zip(fsc) {
                *s = f.hash ^ (f.lots.to_bits().rotate_left(17));
            }
            k
        };
        let same_as_twin = twin.is_some_and(|t| {
            h.fs.get(t).is_some_and(|tf| {
                tf.iter()
                    .zip(fsc)
                    .all(|(x, y)| x.hash == y.hash && x.lots.to_bits() == y.lots.to_bits())
            })
        });
        rows.push(Row {
            ci,
            def: d.clone(),
            fs: fsc.to_vec(),
            m: mc.clone(),
            fs_med: FillStat {
                lots: fmed(fsc, |f| f.lots),
                net: fmed(fsc, |f| f.net),
                stop_n: fmed(fsc, |f| f.stop_n),
                stop_net: fmed(fsc, |f| f.stop_net),
                h10: fmed(fsc, |f| 100.0 * f.h10 / f.lots.max(1.0)),
                h30: fmed(fsc, |f| 100.0 * f.h30 / f.lots.max(1.0)),
                h60: fmed(fsc, |f| 100.0 * f.h60 / f.lots.max(1.0)),
                bad_n: fmed(fsc, |f| f.bad_n),
                bad_usd: fmed(fsc, |f| f.bad_usd),
                worst: fmed(fsc, |f| f.worst),
                hash: 0,
                lot_frac: fmax(fsc, |f| f.lot_frac),
                pos_frac: fmax(fsc, |f| f.pos_frac),
                sl_med: fmed(fsc, |f| f.sl_med),
                sl_p90: fmed(fsc, |f| f.sl_p90),
                sl_max: fmax(fsc, |f| f.sl_max),
                pos_loss: fmax(fsc, |f| f.pos_loss),
                unarmed: fmed(fsc, |f| f.unarmed),
                mae_p90: fmed_fin(fsc, |f| f.mae_p90),
                mae_max: fmax(fsc, |f| f.mae_max),
                gap_med: fmed_fin(fsc, |f| f.gap_med),
                gap_max: fmax(fsc, |f| f.gap_max),
                p_n: fmed(fsc, |f| f.p_n),
                p_brk: fmed_fin(fsc, |f| f.p_brk),
                p_x1: fmed_fin(fsc, |f| f.p_x1),
                p_new: fmed_fin(fsc, |f| f.p_new),
                pl: PLab::med(fsc),
            },
            refs,
            labels: ["-", "-", "-"],
            key,
            same_as_twin,
            cal_xw: cal_ex_worst(h, ci, a.d0),
        });
    }
    rows
}

/// The readings of the other host a label needs: B1 and the drawdown axis of every row by its identity.
type OtherHost = HashMap<String, (B1, DdV)>;

fn ident_b1(rows: &[Row], kind: usize) -> OtherHost {
    rows.iter()
        .filter_map(|r| {
            r.refs
                .get(kind)
                .and_then(Option::as_ref)
                .map(|(_, ax)| (r.def.ident(), (ax.b1, ax.dd)))
        })
        .collect()
}

fn set_labels(rows: &mut [Row], other: Option<&OtherHost>, kind: usize) {
    for r in rows.iter_mut() {
        let Some((_, ax)) = r.refs.get(kind).and_then(Option::as_ref) else {
            continue;
        };
        let (other_ok, other_dd) = match other {
            None => (true, true),
            Some(m) => {
                let o = m.get(&r.def.ident());
                (
                    o.is_some_and(|x| x.0 == B1::Better),
                    o.is_some_and(|x| x.1 == DdV::Lower),
                )
            }
        };
        // a combo + stop row equal to its no-stop twin has nothing to compare with the twin: «same»
        let lab = if kind == 2 && r.same_as_twin {
            "same"
        } else {
            label_dd(
                label_of(sc(&r.m, "ret_pct"), ax.b1, other_ok, ax.months_ok, &ax.ok),
                ax.dd,
                other_dd,
                sc(&r.m, "ret_pct"),
            )
        };
        if let Some(l) = r.labels.get_mut(kind) {
            *l = lab;
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// output

const CELL_COLS: [&str; 30] = [
    "ret_pct",
    "ret_real_pct",
    "dd_pct",
    "dd_usd",
    "calmar",
    "hi_days",
    "gap_max_h",
    "gap_over_15d",
    "pos_months",
    "pos_weeks_pct",
    "liq_iso2",
    "liq_iso3",
    "liq_iso5",
    "liq_iso10",
    "wipe_2500",
    "wipe_2x",
    "wipe_5x",
    "liq_eq0",
    "liq_cross1",
    "peak_notional_usd",
    "in_market_pct",
    "open_end_usd",
    "top5_share_pct",
    "top5_dd_share_pct",
    "ret_ex_top1_pct",
    "lots",
    "dd_real_pct",
    "days",
    "weeks",
    "pos_weeks",
];

fn f2(x: f64) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else if x.is_infinite() {
        "inf".to_string()
    } else {
        format!("{x:.2}")
    }
}

fn f4(x: f64) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else {
        format!("{x:.4}")
    }
}

/// `ret_at_off_dd_pct`: the cell scaled to OFF's drawdown in $ (linear for the $ lines only; a label) and its peak open at that scale.
fn at_off_dd(r: &Row, off: &Row) -> (f64, f64) {
    let k = sc(&off.m, "dd_usd") / sc(&r.m, "dd_usd");
    if k.is_finite() && k > 0.0 {
        (sc(&r.m, "ret_pct") * k, sc(&r.m, "peak_notional_usd") * k)
    } else {
        (f64::NAN, f64::NAN)
    }
}

fn cells_tsv(h: &Host, rows: &[Row]) -> String {
    let off = rows.iter().find(|r| r.def.role == "off");
    let mut t = String::from("id\trole\tcombo\tsetting\tstop");
    for c in &CELL_COLS {
        let _ = write!(t, "\t{c}");
    }
    t.push_str("\tret_at_off_dd_pct\tpeak_open_at_off_dd\tnet_usd\tstop_exits\tstop_net_usd\tstop_binding\tsame_book_as_twin\thold_gt10_pct\thold_gt30_pct\thold_gt60_pct\tlots_lt10pct_n\tlots_lt10pct_usd\tworst_lot_usd\tstop_loss_med_pct\tstop_loss_p90_pct\tstop_loss_max_pct\tworst_lot_m2\tworst_lot_m3\tworst_lot_m5\tworst_lot_m10\tworst_pos_m2\tworst_pos_m3\tworst_pos_m5\tworst_pos_m10\tpos_gt_margin_5x\tpos_gt_margin_10x\tbook_key");
    for k in ["off", "stop", "twin"] {
        let _ = write!(t, "\t{k}_ref\t{k}_b1\t{k}_diff\t{k}_lo\t{k}_hi\t{k}_months\t{k}_b2\t{k}_b3\t{k}_b4\t{k}_b5\t{k}_ph_b2\t{k}_ph_b3\t{k}_ph_b4\t{k}_ph_b5\t{k}_label\t{k}_b6_mae\t{k}_dd\t{k}_dd_lower_pct\t{k}_dd_lo\t{k}_dd_hi\t{k}_eq_ret_pct\t{k}_ref_ret_pct\t{k}_eq_lo\t{k}_eq_hi\t{k}_cal_xw\t{k}_cal_xw_ref");
    }
    t.push_str("\tstop_never_armed\tstop_never_armed_pct\tstop_gap_med_ms\tstop_gap_max_ms\tmae_p90_bps\tmae_max_bps\tbar_gap_le_15d\tbar_all_months_pos\tp_exits\tp_brk_mean\tp_dip1_pct\tp_newhigh_pct\tp_run_bars\tp_brk_per_bar\tp_brk_per_s\tp_brk_silent_pct\tp_brk_silent_share_pct\tp_brk_silent_mean\tp_trend1_pct\tp_lots_known\tp_fav_entry_pct\tp_fav_pexit_pct\tp_opp_pexit_pct\tp_fav_hold_med_s\tp_fav_net_med_bps\tp_opp_hold_med_s\tp_opp_net_med_bps");
    t.push('\n');
    for r in rows {
        let d = &r.def;
        let _ = write!(
            t,
            "{}\t{}\t{}\t{}\t{}",
            d.id, d.role, d.combo, d.setting, d.stop
        );
        for c in &CELL_COLS {
            let _ = write!(t, "\t{}", f4(sc(&r.m, c)));
        }
        let (ra, pa) = off.map_or((f64::NAN, f64::NAN), |o| at_off_dd(r, o));
        let f = &r.fs_med;
        let _ = write!(
            t,
            "\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:016x}",
            f2(ra),
            f2(pa),
            f2(f.net),
            f2(f.stop_n),
            f2(f.stop_net),
            u8::from(r.fs.iter().any(|x| x.stop_n > 0.0)),
            u8::from(r.same_as_twin),
            f2(f.h10),
            f2(f.h30),
            f2(f.h60),
            f2(f.bad_n),
            f2(f.bad_usd),
            f2(f.worst),
            f2(f.sl_med),
            f2(f.sl_p90),
            f2(f.sl_max),
            f2(margin_pct(f.lot_frac, 2.0)),
            f2(margin_pct(f.lot_frac, 3.0)),
            f2(margin_pct(f.lot_frac, 5.0)),
            f2(margin_pct(f.lot_frac, 10.0)),
            f2(margin_pct(f.pos_frac, 2.0)),
            f2(margin_pct(f.pos_frac, 3.0)),
            f2(margin_pct(f.pos_frac, 5.0)),
            f2(margin_pct(f.pos_frac, 10.0)),
            u8::from(margin_pct(f.pos_frac, 5.0) > 100.0),
            u8::from(margin_pct(f.pos_frac, 10.0) > 100.0),
            r.key.iter().fold(0u64, |a, k| a.rotate_left(13) ^ k),
        );
        for (rf, lab) in r.refs.iter().zip(r.labels) {
            match rf {
                Some((_, ax)) => {
                    let _ = write!(
                        t,
                        "\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        ax.ref_id,
                        ax.b1.word(),
                        f4(ax.diff),
                        f4(ax.lo),
                        f4(ax.hi),
                        ax.months_ok,
                        u8::from(ax.ok[0]),
                        u8::from(ax.ok[1]),
                        u8::from(ax.ok[2]),
                        u8::from(ax.ok[3]),
                        ax.ph[0],
                        ax.ph[1],
                        ax.ph[2],
                        ax.ph[3],
                        lab,
                        ax.ovs.map_or("nan".to_string(), |b| u8::from(b).to_string()),
                        ax.dd.word(),
                        f2(100.0 * ax.ddb.lower),
                        f2(ax.ddb.lo),
                        f2(ax.ddb.hi),
                        f2(ax.eq_pct),
                        f2(ax.ref_pct),
                        f2(ax.ddb.eq_lo),
                        f2(ax.ddb.eq_hi),
                        f2(ax.cal_xw),
                        f2(ax.cal_xw_ref)
                    );
                }
                None => t.push_str(&"\t-".repeat(26)),
            }
        }
        // the fixed bars of the owner's own words (B3 / B4 against his numbers, not OFF's level): no gap over 15 days (В-120), every month positive
        let months = h
            .risk
            .get(r.ci)
            .and_then(|v| v.first())
            .and_then(|rec| rec.get("month_pct"))
            .map_or(0, Vec::len);
        let f = &r.fs_med;
        let _ = write!(
            t,
            "\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            f2(f.unarmed),
            f2(100.0 * f.unarmed / f.lots.max(1.0)),
            f2(f.gap_med),
            f2(f.gap_max),
            f2(f.mae_p90),
            f2(f.mae_max),
            u8::from(sc(&r.m, "gap_over_15d") == 0.0),
            u8::from(months > 0 && sc(&r.m, "pos_months") >= f64_from_usize(months)),
            f2(f.p_n),
            f2(f.p_brk),
            f2(f.p_x1),
            f2(f.p_new),
        );
        for v in f.pl.cols() {
            let _ = write!(t, "\t{}", f2(v));
        }
        t.push('\n');
    }
    t
}

/// The loss share of a notional as a % of the margin at leverage `l` (the margin = notional / l; above 100 % the margin is gone).
fn margin_pct(frac: f64, l: f64) -> f64 {
    100.0 * frac * l
}

/// `(G s, X %)` of a stop tail `ihs=X;sg=G`.
fn tail_of(stop: &str) -> Option<(f64, f64)> {
    let get = |k: &str| {
        stop.split(';')
            .find_map(|p| p.strip_prefix(k))
            .and_then(|v| v.parse::<f64>().ok())
    };
    Some((get("sg=")?, get("ihs=")?))
}

/// The flag of a row: its worst position loss against the margin at 5x / 10x.
fn flag_of(r: &Row) -> &'static str {
    match (
        margin_pct(r.fs_med.pos_frac, 5.0) > 100.0,
        margin_pct(r.fs_med.pos_frac, 10.0) > 100.0,
    ) {
        (true, _) => "!5x",
        (false, true) => "!10x",
        _ => "",
    }
}

/// Per stop tail: the stop exits, the loss of the stopped lots and the worst lot / position loss in % of the margin (OFF + stop rows), then the combos at the SAME tail.
fn md_tails(h: &Host, rows: &[Row]) -> String {
    let mut tails: Vec<(f64, f64, String)> = h
        .defs
        .iter()
        .filter_map(|d| tail_of(&d.stop).map(|(g, x)| (g, x, d.stop.clone())))
        .collect();
    tails.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    tails.dedup_by(|a, b| a.2 == b.2);
    let find = |role: &str, combo: &str, setting: &str, stop: &str| {
        rows.iter().find(|r| {
            let d = &r.def;
            d.role == role && d.combo == combo && d.setting == setting && d.stop == stop
        })
    };
    let mut t = String::from("### Stop tails: OFF + stop (median of 4 phases; worst = the worst of the 4 phases)\n\nLoss to the stop = the adverse move from the lot's entry price to its exit price on the lots stopped out (`how` 4), % of the entry price. Worst lot / position loss in % of the margin at leverage L (margin = notional / L; a position = the coin's lots of one side in one job; above 100 % the margin is gone). Flag: the worst position loss exceeds the margin at 5x (`!5x`) or at 10x (`!10x`).\n\n| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | stop exits | loss to stop % median / p90 / max | worst lot % of margin 2x / 3x / 5x / 10x | worst position % of margin 2x / 3x / 5x / 10x | flag | return % | max DD % | return / max DD |\n|---|---|---|---|---|---|---|---|---|---|\n");
    if let Some(r) = rows.iter().find(|r| r.def.role == "off") {
        t.push_str(&tail_row(r, "OFF (no stop)", "-", "-"));
    }
    for (g, x, stop) in &tails {
        if let Some(r) = find("stop", "-", "-", stop) {
            t.push_str(&tail_row(r, &f2(*g), &f2(*x), stop));
        }
    }
    for setting in ["best", "default"] {
        for (what, f) in [
            ("return / max drawdown", "calmar"),
            ("stop exits (median of 4 phases)", "stop_n"),
            ("worst position loss, % of the margin at 5x", "pos5"),
        ] {
            let _ = writeln!(t, "\n### At the same stop level, setting {setting}: {what}; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x\n");
            t.push_str(
                "| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |\n|---|---|---|---|---|---|---|\n",
            );
            for (g, x, stop) in &tails {
                let cell = |r: Option<&Row>| -> String {
                    r.map_or("-".to_string(), |r| {
                        let v = match f {
                            "calmar" => sc(&r.m, "calmar"),
                            "stop_n" => r.fs_med.stop_n,
                            _ => margin_pct(r.fs_med.pos_frac, 5.0),
                        };
                        let cp = if r.same_as_twin { " (=no stop)" } else { "" };
                        format!("{} {}{cp}", f2(v), flag_of(r))
                    })
                };
                let _ = write!(
                    t,
                    "| {} | {} | {} |",
                    f2(*g),
                    f2(*x),
                    cell(find("stop", "-", "-", stop))
                );
                for c in ["C1", "C2", "C3", "C4"] {
                    let _ = write!(t, " {} |", cell(find("combo", c, setting, stop)));
                }
                t.push('\n');
            }
        }
    }
    t.push('\n');
    t
}

fn tail_row(r: &Row, g: &str, x: &str, _stop: &str) -> String {
    let f = &r.fs_med;
    format!(
        "| {g} | {x} | {} | {} / {} / {} | {} / {} / {} / {} | {} / {} / {} / {} | {} | {} | {} | {} |\n",
        f2(f.stop_n),
        f2(f.sl_med),
        f2(f.sl_p90),
        f2(f.sl_max),
        f2(margin_pct(f.lot_frac, 2.0)),
        f2(margin_pct(f.lot_frac, 3.0)),
        f2(margin_pct(f.lot_frac, 5.0)),
        f2(margin_pct(f.lot_frac, 10.0)),
        f2(margin_pct(f.pos_frac, 2.0)),
        f2(margin_pct(f.pos_frac, 3.0)),
        f2(margin_pct(f.pos_frac, 5.0)),
        f2(margin_pct(f.pos_frac, 10.0)),
        flag_of(r),
        f2(sc(&r.m, "ret_pct")),
        f2(sc(&r.m, "dd_pct")),
        f2(sc(&r.m, "calmar")),
    )
}

fn name_of(d: &Def) -> String {
    match d.role.as_str() {
        "off" => "OFF".to_string(),
        "stop" => format!("OFF + stop {}", d.stop),
        "combo0" => format!("{} {} no stop", d.combo, d.setting),
        _ => format!("{} {} + stop {}", d.combo, d.setting, d.stop),
    }
}

/// One line of a markdown table.
fn md_row(r: &Row) -> String {
    let d = &r.def;
    let m = |k: &str| sc(&r.m, k);
    let lab = |i: usize| r.labels.get(i).copied().unwrap_or("-");
    format!(
        "| {} | {} | {} | {} | {} | {} / {} | {} / {} | {} | {} / {} / {} / {} | {} | {} | {} / {} / {} |\n",
        d.id,
        name_of(d),
        f2(m("ret_pct")),
        f2(m("dd_pct")),
        f2(m("calmar")),
        f2(m("pos_months")),
        f2(m("pos_weeks_pct")),
        f2(m("hi_days")),
        f2(m("gap_max_h")),
        f2(m("liq_iso2") + m("liq_iso3") + m("liq_iso5")),
        f2(m("liq_iso2")),
        f2(m("liq_iso3")),
        f2(m("liq_iso5")),
        f2(m("liq_iso10")),
        f2(m("wipe_2500")),
        f2(r.fs_med.stop_n),
        lab(0),
        lab(1),
        lab(2),
    )
}

const MD_HEAD: &str = "| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n";

/// The power of B1 against OFF (audit F1) and the drawdown verdicts, from the bands the run itself drew: a book needs a `calmar` gain of about `diff - lo5` before the paired band calls it better; the smallest gain called better is
/// the floor of what B1 can see on this sample.
fn md_power(h: &Host, rows: &[Row], block: usize, d0: f64) -> String {
    let mut seen = HashSet::new();
    let (mut gap, mut width, mut better, mut dd) =
        (Vec::new(), Vec::new(), Vec::new(), [0usize; 3]);
    let mut n = 0usize;
    for r in rows {
        let Some((ri, ax)) = r.refs.first().and_then(Option::as_ref) else {
            continue;
        };
        if !seen.insert((r.key, *ri)) {
            continue;
        }
        n += 1;
        if (ax.diff - ax.lo).is_finite() {
            gap.push(ax.diff - ax.lo);
        }
        if (ax.hi - ax.lo).is_finite() {
            width.push(ax.hi - ax.lo);
        }
        if ax.b1 == B1::Better {
            better.push(ax.diff);
        }
        let k = match ax.dd {
            DdV::Lower => 0,
            DdV::Tie => 1,
            DdV::Higher => 2,
        };
        if let Some(n) = dd.get_mut(k) {
            *n += 1;
        }
    }
    let rng = |v: &[f64]| {
        let mn = v.iter().copied().fold(f64::NAN, f64::min);
        let mx = v.iter().copied().fold(f64::NAN, f64::max);
        format!("{} ({} - {})", f2(median(v)), f2(mn), f2(mx))
    };
    let mut t = format!(
        "\n### Power of B1 and the drawdown axis, vs OFF ({n} distinct books, host {})\n\n",
        h.name
    );
    let _ = writeln!(
        t,
        "- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) {} before the paired band calls it better; the width of the band (95 % end - 5 % end) = {}; books called better {} of {n}, the smallest difference called better {}.",
        rng(&gap),
        rng(&width),
        better.len(),
        if better.is_empty() { "none".to_string() } else { f2(better.iter().copied().fold(f64::INFINITY, f64::min)) }
    );
    let _ = writeln!(
        t,
        "- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least {} % of the paired draws / neither / higher in at least {} %): {} / {} / {} of {n} books.",
        f2(100.0 * DD_SHARE),
        f2(100.0 * DD_SHARE),
        dd[0],
        dd[1],
        dd[2]
    );
    // the block of the bootstrap against OFF's drawdown episode: a block shorter than the episode cuts it, so in a draw the episode is whole or gone
    if let Some(o) = rows.iter().find(|r| r.def.role == "off") {
        let eps: Vec<usize> = h.days.get(o.ci).map_or_else(Vec::new, |ph| {
            ph.iter().map(|d| dd_episode_days(d, d0)).collect()
        });
        let e = eps.iter().copied().max().unwrap_or(0);
        let _ = writeln!(
            t,
            "- OFF's max-drawdown episode: {e} days (the longest of the 4 phases: {eps:?}) against the bootstrap block of {block} days{}.",
            if e > block {
                " - **the block is shorter than the episode: a draw cuts it**"
            } else {
                ""
            }
        );
    }
    t
}

const MD_DD_HEAD: &str = "| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |\n|---|---|---|---|---|---|---|---|---|---|\n";

/// The drawdown rows of the ranking against OFF: the share of paired draws with a lower drawdown, the return at OFF's drawdown, the return per drawdown without the book's single worst day.
fn md_dd(rows: &[Row], order: &[&Row]) -> String {
    let mut t = String::from("\n### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)\n\n");
    t.push_str(MD_DD_HEAD);
    let off = rows.iter().find(|r| r.def.role == "off");
    if let Some(o) = off {
        let _ = writeln!(
            t,
            "| {} | {} | {} | - | - | {} | - | {} | {} | - |",
            o.def.id,
            name_of(&o.def),
            f2(sc(&o.m, "dd_usd")),
            f2(sc(&o.m, "ret_pct")),
            f2(sc(&o.m, "calmar")),
            f2(o.cal_xw)
        );
    }
    for r in order.iter().take(25) {
        let Some((_, ax)) = r.refs.first().and_then(Option::as_ref) else {
            continue;
        };
        let _ = writeln!(
            t,
            "| {} | {} | {} | {} | {} .. {} | {} ({}) | {} .. {} | {} | {} ({}) | {} |",
            r.def.id,
            name_of(&r.def),
            f2(sc(&r.m, "dd_usd")),
            f2(100.0 * ax.ddb.lower),
            f2(ax.ddb.lo),
            f2(ax.ddb.hi),
            f2(ax.eq_pct),
            f2(ax.ref_pct),
            f2(ax.ddb.eq_lo),
            f2(ax.ddb.eq_hi),
            f2(sc(&r.m, "calmar")),
            f2(r.cal_xw),
            f2(off.map_or(f64::NAN, |o| o.cal_xw)),
            r.labels.first().copied().unwrap_or("-")
        );
    }
    t
}

fn md_host(h: &Host, rows: &[Row], block: usize, d0: f64) -> String {
    let mut t = format!("## Host {}\n\n", h.name);
    let ids: HashSet<String> = h.defs.iter().map(Def::ident).collect();
    // trials and distinct books
    let books: HashSet<[u64; NP]> = rows.iter().map(|r| r.key).collect();
    let copies = rows
        .iter()
        .filter(|r| r.same_as_twin && r.def.role == "combo")
        .count();
    let combo_stop = rows.iter().filter(|r| r.def.role == "combo").count();
    let not_binding = rows
        .iter()
        .filter(|r| r.def.role == "combo" && r.fs.iter().all(|x| x.stop_n == 0.0))
        .count();
    let _ = writeln!(
        t,
        "Rows a pass {} ({} distinct identities), cells = {} x 4 phases = {}; distinct books (the 4 phase hashes) {}; combo + stop rows {}: byte-equal to the no-stop twin in all 4 phases {}, with 0 stop exits in all 4 phases {} (printed once as the twin in the label counts).\n",
        h.defs.len(),
        ids.len(),
        h.defs.len(),
        h.defs.len() * NP,
        books.len(),
        combo_stop,
        copies,
        not_binding
    );
    if h.repeats.0 > 0 {
        let _ = writeln!(t, "Repeated rows of the second grid (OFF and the no-stop twins): {} of {} byte-equal to the first grid's in all 4 phases.\n", h.repeats.1, h.repeats.0);
    }
    let off = rows.iter().find(|r| r.def.role == "off");
    // headline: the references, per combo and setting the twin and the best stop row by calmar
    t.push_str("### Headline (median of the 4 phases)\n\n");
    t.push_str(MD_HEAD);
    if let Some(o) = off {
        t.push_str(&md_row(o));
    }
    let best = |sel: &dyn Fn(&Def) -> bool| {
        rows.iter()
            .filter(|r| sel(&r.def) && sc(&r.m, "calmar").is_finite())
            .max_by(|a, b| sc(&a.m, "calmar").total_cmp(&sc(&b.m, "calmar")))
    };
    if let Some(r) = best(&|d| d.role == "stop") {
        t.push_str(&md_row(r));
    }
    let mut notes = String::new();
    for combo in ["C1", "C2", "C3", "C4"] {
        for setting in ["best", "default"] {
            if let Some(r) =
                best(&|d| d.role == "combo0" && d.combo == combo && d.setting == setting)
            {
                t.push_str(&md_row(r));
            }
            // the best stop tail among the tails whose book differs from the no-stop twin («stop binding»)
            let tails: Vec<&Row> = rows
                .iter()
                .filter(|r| {
                    let d = &r.def;
                    d.role == "combo" && d.combo == combo && d.setting == setting
                })
                .collect();
            let binding: Vec<&Row> = tails.iter().copied().filter(|r| !r.same_as_twin).collect();
            let pick = binding
                .iter()
                .copied()
                .filter(|r| sc(&r.m, "calmar").is_finite())
                .max_by(|a, b| sc(&a.m, "calmar").total_cmp(&sc(&b.m, "calmar")));
            match pick {
                Some(r) => t.push_str(&md_row(r)),
                None => {
                    let _ = writeln!(notes, "- {combo} {setting}: the stop is not binding at any of the {} tails (byte-equal to the no-stop row in all 4 phases).", tails.len());
                }
            }
            if !binding.is_empty() {
                let _ = writeln!(notes, "- {combo} {setting}: {} of {} stop tails change the book (best by return / max drawdown shown above).", binding.len(), tails.len());
            }
        }
    }
    t.push_str("\nStop binding on the combos (a combo + stop row byte-equal to its no-stop twin is not a separate cell):\n\n");
    t.push_str(&notes);
    t.push('\n');
    t.push_str(&md_tails(h, rows));
    // the ranking by return / max drawdown
    t.push_str("\n### Ranking by return / max drawdown (top 25 distinct books; a combo + stop row equal to its no-stop twin is left out)\n\n");
    t.push_str(MD_HEAD);
    let mut order: Vec<&Row> = rows
        .iter()
        .filter(|r| sc(&r.m, "calmar").is_finite() && !r.same_as_twin)
        .collect();
    order.sort_by(|a, b| sc(&b.m, "calmar").total_cmp(&sc(&a.m, "calmar")));
    for r in order.iter().take(25) {
        t.push_str(&md_row(r));
    }
    // label counts among distinct books
    t.push_str("\n### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)\n\n| label | vs OFF | vs OFF + stop | vs twin |\n|---|---|---|---|\n");
    let mut seen: [HashSet<([u64; NP], usize)>; 3] =
        [HashSet::new(), HashSet::new(), HashSet::new()];
    let mut cnt: BTreeMap<&str, [usize; 3]> = BTreeMap::new();
    for r in rows {
        for (k, ((&lab, rf), sk)) in r
            .labels
            .iter()
            .zip(&r.refs)
            .zip(seen.iter_mut())
            .enumerate()
        {
            let ri = rf.as_ref().map_or(usize::MAX, |(ri, _)| *ri);
            if lab == "-" || lab == "same" || !sk.insert((r.key, ri)) {
                continue;
            }
            if let Some(n) = cnt.entry(lab).or_insert([0; 3]).get_mut(k) {
                *n += 1;
            }
        }
    }
    for (lab, c) in &cnt {
        let _ = writeln!(t, "| {lab} | {} | {} | {} |", c[0], c[1], c[2]);
    }
    t.push_str(&md_power(h, rows, block, d0));
    t.push_str(&md_dd(rows, &order));
    // concentration and the stop's cost, per combo with a stop
    t.push_str("\n### Concentration, hold and the stop's cost (median of the 4 phases)\n\n| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |\n|---|---|---|---|---|---|---|---|---|\n");
    let pick: Vec<&Row> = rows
        .iter()
        .filter(|r| matches!(r.def.role.as_str(), "off" | "stop") || (r.def.role == "combo0"))
        .chain(order.iter().take(10).copied())
        .collect();
    let mut shown = HashSet::new();
    for r in pick {
        if !shown.insert(r.ci) {
            continue;
        }
        let (ra, pa) = off.map_or((f64::NAN, f64::NAN), |o| at_off_dd(r, o));
        let m = |k: &str| sc(&r.m, k);
        let f = &r.fs_med;
        let _ = writeln!(
            t,
            "| {} | {} | {} | {} | {} | {} / {} / {} | {} / {} / {} | {} / {} | {} ({}) |",
            r.def.id,
            name_of(&r.def),
            f2(m("top5_share_pct")),
            f2(m("top5_dd_share_pct")),
            f2(m("ret_ex_top1_pct")),
            f2(f.h10),
            f2(f.h30),
            f2(f.h60),
            f2(f.bad_n),
            f2(f.bad_usd),
            f2(f.worst),
            f2(f.stop_n),
            f2(f.stop_net),
            f2(ra),
            f2(pa)
        );
    }
    t.push('\n');
    t
}

/// `alpha-wickentry retune combos-tables`.
pub fn cmd_combos_tables(a: &CombosTablesArgs) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let mut md = String::from("# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)\n\nThe reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: ");
    let _ = writeln!(
        md,
        "{} draws of circular day blocks of {} days (seed {}), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).\n",
        a.draws, a.block, a.seed
    );
    let hosts: Vec<Host> = a
        .hosts
        .iter()
        .map(|n| {
            let mut it = a.dirs.iter();
            let first = it.next().ok_or_else(|| anyhow!("no pass root"))?;
            let mut h = read_host(first, n)?;
            for d in it {
                h = merge(h, read_host(d, n)?);
            }
            Ok(h)
        })
        .collect::<Result<_>>()?;
    let mut all: Vec<Vec<Row>> = hosts.iter().map(|h| host_rows(h, a)).collect();
    for kind in 0..3 {
        let b1s: Vec<OtherHost> = all.iter().map(|rows| ident_b1(rows, kind)).collect();
        for (i, rows) in all.iter_mut().enumerate() {
            let other = if hosts.len() == 2 {
                b1s.get(1 - i)
            } else {
                None
            };
            set_labels(rows, other, kind);
        }
    }
    for (h, rows) in hosts.iter().zip(&all) {
        std::fs::write(
            a.out.join(format!("combos-cells-{}.tsv", h.name)),
            cells_tsv(h, rows),
        )?;
        md.push_str(&md_host(h, rows, a.block, a.d0));
    }
    std::fs::write(a.out.join("combos.md"), md)?;
    Ok(())
}

#[cfg(test)]
#[path = "combos_tables_tests.rs"]
mod tests;
