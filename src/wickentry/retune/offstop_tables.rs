//! TK-1125 OFF + tight stop vs MACD C2 / C4 at equal drawdown (pre-registration PS-1448 and its pre-run amendment, `kb/task/TK-1125/macd-exit/offstop-prereg.md`,
//! `offstop-amend-1.md`): the tables beside `combos-tables`. В-339: every number is computed here; Python only writes the cellmaps.
//!
//! `alpha-wickentry retune offstop-tables --dir <passes> --hosts H-J,H-H --drop-day 2026-10-23 --out <dir>` reads, per host and phase,
//! `<dir>/<host>-p<phase>/{cellmap.tsv, out/risk.tsv, out/risk-days.tsv, out/fills.tsv}` (`fills.tsv` optional) and writes
//! * `offstop-cells-<host>.tsv`: per cell the medians over the 4 phases of `ret_pct`, `dd_usd`, `calmar` (`risk.tsv`), the same `calmar` recomposed from the day
//!   tuples (`calmar_days`: the reconciliation of the day path with the book), the row without the drop day (`x_*`: the day taken out of the day path and the rest
//!   chained on, `risk::compose_without`), the new highs, the months, the taker exits and the realized exit slip against the zero-cost twin;
//! * `offstop-pairs-<host>.tsv`: per (cell, reference) of one cost row: the return at the reference's max drawdown minus the reference's return, the same without the
//!   drop day, the months, the new highs, each with the side it favours;
//! * `offstop.md`: the drop day and its index, the reconciliation, the counts.
//!
//! One drawdown everywhere: `dd_usd`, the marked worst-print drawdown in $. One aggregation: every quantity per phase first, then the median over the phases (the
//! mean of the two middle ones), as the paired band of `combos-tables` does. A difference within 1e-9 is a tie and counts for neither side.
//! The pairs of a cost row (`pair_plan`, amendment 3 of PS-1448): every row against OFF (role `off`); each OFF + stop row (role `stop`) against each MACD row
//! without a stop (role `combo0`); each MACD + stop row (role `combo`) against its no-stop twin (role `combo0`, the same combo and setting), against OFF + the same
//! stop and against S* (`S_STAR`). Nothing else is paired, so the pairs file holds exactly the counted comparisons. The zero-cost twin of a row is the row of cost
//! `c0` with the same role, combo, setting and stop; the slip of a taker exit is the exit price against the twin's exit price of the same lot (coin, side, rung,
//! entry time), both taker, in bps against the position.

use super::natr::days_from_civil;
use super::risk::{compose, compose_without, ret_at_dd, DayRow};
use super::volcut::median;
use crate::wickwalk::num::f64_from_usize;
use anyhow::{anyhow, Context, Result};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

/// The grid phases in ms.
pub const PHASES: [i64; 4] = [0, 250, 500, 750];
/// A difference at most this large is a tie.
pub const TIE: f64 = 1e-9;
/// S*, the one stop tail named before the run (PS-1448 § 3): X 0.1 %, G 10 s.
pub const S_STAR: &str = "ihs=0.1;sg=10";

/// What `alpha-wickentry retune offstop-tables` reads.
pub struct OffstopTablesArgs {
    pub dir: PathBuf,
    pub hosts: Vec<String>,
    pub out: PathBuf,
    pub d0: f64,
    /// the UTC day taken out of every day path, `YYYY-MM-DD`
    pub drop_day: String,
    /// the UTC day of the first day row (the first block's start), `YYYY-MM-DD`
    pub first_day: String,
}

/// The side a comparison favours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Cell,
    Ref,
    Tie,
    Na,
}

impl Side {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Side::Cell => "cell",
            Side::Ref => "ref",
            Side::Tie => "tie",
            Side::Na => "na",
        }
    }
}

/// `a` (the cell) against `b` (the reference), larger is better; a difference within `TIE` is a tie, a NaN is `Na`.
#[must_use]
pub fn side(a: f64, b: f64) -> Side {
    if a.is_nan() || b.is_nan() {
        Side::Na
    } else if a - b > TIE {
        Side::Cell
    } else if b - a > TIE {
        Side::Ref
    } else {
        Side::Tie
    }
}

/// The index of `day` in a day path that starts on `first` (both `YYYY-MM-DD`): negative or past the path = no day of it.
///
/// # Errors
/// a date that does not parse.
pub fn day_index(first: &str, day: &str) -> Result<i64> {
    Ok(days_from_civil(day)? - days_from_civil(first)?)
}

/// `(return $, max drawdown $)` of a day path without the day `idx` (the rest chained on); an index outside the path leaves the path whole.
#[must_use]
pub fn without_day(days: &[DayRow], d0: f64, idx: i64) -> (f64, f64) {
    match usize::try_from(idx) {
        Ok(i) if i < days.len() => compose_without(days, d0, i),
        _ => compose(days, d0),
    }
}

/// Return per max drawdown; NaN without a drawdown.
#[must_use]
pub fn cal(ret: f64, dd: f64) -> f64 {
    if dd > TIE {
        ret / dd
    } else {
        f64::NAN
    }
}

/// The cell's return at the reference's max drawdown (the fixed lot scaled linearly) minus the reference's return, in the unit of the returns.
#[must_use]
pub fn eq_ret(ret: f64, dd: f64, ret_ref: f64, dd_ref: f64) -> f64 {
    ret_at_dd(ret, dd, dd_ref) - ret_ref
}

/// A taker exit: 1 target through at the arrival, 3 end of the tape, 4 the stop, 30 / 31 / 32 the signal exits (MACD, timer, first lower close).
#[must_use]
pub fn is_taker(how: u8) -> bool {
    matches!(how, 1 | 3 | 4 | 30 | 31 | 32)
}

/// The slip of an exit at `p` against the same lot's exit at `p_ref`, bps against the position (`sd` +1 long: a lower exit costs).
#[must_use]
pub fn slip_bps(sd: i64, p_ref: f64, p: f64) -> f64 {
    let s = if sd < 0 { -1.0 } else { 1.0 };
    if p_ref > 0.0 {
        s * (p_ref - p) / p_ref * 1e4
    } else {
        f64::NAN
    }
}

/// The `q` quantile (nearest rank) of the finite values; NaN without any.
#[must_use]
pub fn quantile(v: &[f64], q: f64) -> f64 {
    let mut s: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    if s.is_empty() {
        return f64::NAN;
    }
    s.sort_by(f64::total_cmp);
    let n = s.len();
    let k = (q * f64_from_usize(n)).ceil();
    let i = (1..=n).find(|&i| f64_from_usize(i) >= k).unwrap_or(n);
    s.get(i.saturating_sub(1)).copied().unwrap_or(f64::NAN)
}

/// The median of the finite values; NaN without any.
fn med(v: &[f64]) -> f64 {
    let f: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    median(&f)
}

/// One row of the cellmap: its id, role (`off`, `stop`, `combo0`, `combo`), combo, setting, stop tail and cost row.
#[derive(Clone, Debug)]
pub struct Def {
    pub id: u32,
    pub role: String,
    pub combo: String,
    pub setting: String,
    pub stop: String,
    pub cost: String,
}

/// What a reference is to the cell it is paired with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefKind {
    /// OFF of the same cost row
    Off,
    /// a MACD row without a stop, the reference of an OFF + stop row (the E-labels of the C views)
    Macd,
    /// the no-stop twin of a MACD + stop row
    Twin,
    /// OFF + the same stop as a MACD + stop row
    OffStop,
    /// S*, against a MACD + stop row
    SStar,
}

impl RefKind {
    pub const ALL: [RefKind; 5] = [
        RefKind::Off,
        RefKind::Macd,
        RefKind::Twin,
        RefKind::OffStop,
        RefKind::SStar,
    ];

    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            RefKind::Off => "off",
            RefKind::Macd => "macd",
            RefKind::Twin => "twin",
            RefKind::OffStop => "off_stop",
            RefKind::SStar => "s_star",
        }
    }
}

/// The pairs `(cell, reference, kind)` of the cellmap, every pair inside one cost row, in the order of the cells: an OFF + stop row against OFF and each MACD row
/// without a stop; a MACD row without a stop against OFF; a MACD + stop row against OFF, its no-stop twin, OFF + the same stop and S*. A reference that is not
/// in the cellmap is left out.
#[must_use]
pub fn pair_plan(defs: &[Def]) -> Vec<(usize, usize, RefKind)> {
    let find =
        |cost: &str, f: &dyn Fn(&Def) -> bool| defs.iter().position(|r| r.cost == cost && f(r));
    let mut out = Vec::new();
    for (ci, d) in defs.iter().enumerate() {
        let off = find(&d.cost, &|r| r.role == "off");
        let mut refs: Vec<(Option<usize>, RefKind)> = Vec::new();
        match d.role.as_str() {
            "stop" => {
                refs.push((off, RefKind::Off));
                refs.extend(
                    defs.iter()
                        .enumerate()
                        .filter(|(_, r)| r.cost == d.cost && r.role == "combo0")
                        .map(|(ri, _)| (Some(ri), RefKind::Macd)),
                );
            }
            "combo0" => refs.push((off, RefKind::Off)),
            "combo" => {
                refs.push((off, RefKind::Off));
                refs.push((
                    find(&d.cost, &|r| {
                        r.role == "combo0" && r.combo == d.combo && r.setting == d.setting
                    }),
                    RefKind::Twin,
                ));
                refs.push((
                    find(&d.cost, &|r| r.role == "stop" && r.stop == d.stop),
                    RefKind::OffStop,
                ));
                refs.push((
                    find(&d.cost, &|r| r.role == "stop" && r.stop == S_STAR),
                    RefKind::SStar,
                ));
            }
            _ => {}
        }
        out.extend(
            refs.into_iter()
                .filter_map(|(r, k)| r.filter(|&r| r != ci).map(|r| (ci, r, k))),
        );
    }
    out
}

impl Def {
    fn name(&self) -> String {
        match self.role.as_str() {
            "off" => "OFF".to_string(),
            "stop" => format!("OFF + stop {}", self.stop),
            "combo0" => format!("{} {}", self.combo, self.setting),
            _ => format!("{} {} + stop {}", self.combo, self.setting, self.stop),
        }
    }

    fn twin_key(&self) -> RowKey {
        (
            self.role.clone(),
            self.combo.clone(),
            self.setting.clone(),
            self.stop.clone(),
        )
    }
}

/// The identity of a row inside one cost row: role, combo, setting, stop.
type RowKey = (String, String, String, String);

/// The key that pairs a lot with the same lot of another row: coin, side, rung, entry time.
type LotKey = (String, i64, String, i64);

#[derive(Clone, Debug)]
struct Lot {
    key: LotKey,
    p_out: f64,
    how: u8,
}

#[derive(Clone, Debug, Default)]
struct Ph {
    ret_pct: f64,
    dd_usd: f64,
    calmar: f64,
    hi_days: f64,
    gap_max_h: f64,
    month_pct: Vec<f64>,
    calmar_month: Vec<f64>,
    days: Vec<DayRow>,
    lots: Vec<Lot>,
    has_fills: bool,
}

struct Host {
    defs: Vec<Def>,
    /// `[cell][phase]`
    ph: Vec<Vec<Ph>>,
}

fn parse_f(s: &str) -> f64 {
    s.trim().parse::<f64>().unwrap_or(f64::NAN)
}

fn read_tsv(p: &Path) -> Result<(Vec<String>, Vec<Vec<String>>)> {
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

fn col(h: &[String], n: &str, what: &str) -> Result<usize> {
    h.iter()
        .position(|c| c == n)
        .ok_or_else(|| anyhow!("{what}: no column {n}"))
}

fn cell_of(s: &str) -> u32 {
    s.trim()
        .parse::<f64>()
        .ok()
        .filter(|x| x.is_finite() && *x >= 0.0)
        .and_then(|x| format!("{x:.0}").parse().ok())
        .unwrap_or(u32::MAX)
}

fn read_cellmap(p: &Path) -> Result<Vec<Def>> {
    let (h, rows) = read_tsv(p)?;
    let (ii, ir, ic, is, ist) = (
        col(&h, "id", "cellmap")?,
        col(&h, "role", "cellmap")?,
        col(&h, "combo", "cellmap")?,
        col(&h, "setting", "cellmap")?,
        col(&h, "stop", "cellmap")?,
    );
    let icost = h.iter().position(|c| c == "cost");
    let g = |r: &Vec<String>, i: usize| r.get(i).cloned().unwrap_or_default();
    Ok(rows
        .iter()
        .map(|r| Def {
            id: cell_of(&g(r, ii)),
            role: g(r, ir),
            combo: g(r, ic),
            setting: g(r, is),
            stop: g(r, ist),
            cost: icost.map_or_else(|| "c0".to_string(), |i| g(r, i)),
        })
        .collect())
}

fn list(v: &str) -> Vec<f64> {
    if v.is_empty() {
        Vec::new()
    } else {
        v.split('|').map(parse_f).collect()
    }
}

fn read_pass(d: &Path, ids: &HashMap<u32, usize>, n: usize) -> Result<Vec<Ph>> {
    let mut out = vec![Ph::default(); n];
    let (h, rows) = read_tsv(&d.join("out/risk.tsv"))?;
    let w = "risk.tsv";
    let ix = [
        col(&h, "cell", w)?,
        col(&h, "ret_pct", w)?,
        col(&h, "dd_usd", w)?,
        col(&h, "calmar", w)?,
        col(&h, "hi_days", w)?,
        col(&h, "gap_max_h", w)?,
        col(&h, "month_pct", w)?,
        col(&h, "calmar_month", w)?,
    ];
    let g = |r: &Vec<String>, i: usize| r.get(i).map_or("", String::as_str).to_string();
    for r in &rows {
        let Some(&ci) = ids.get(&cell_of(&g(r, ix[0]))) else {
            continue;
        };
        if let Some(p) = out.get_mut(ci) {
            p.ret_pct = parse_f(&g(r, ix[1]));
            p.dd_usd = parse_f(&g(r, ix[2]));
            p.calmar = parse_f(&g(r, ix[3]));
            p.hi_days = parse_f(&g(r, ix[4]));
            p.gap_max_h = parse_f(&g(r, ix[5]));
            p.month_pct = list(&g(r, ix[6]));
            p.calmar_month = list(&g(r, ix[7]));
        }
    }
    let (h, rows) = read_tsv(&d.join("out/risk-days.tsv"))?;
    let w = "risk-days.tsv";
    let (ic, ie, iu, idn, idd) = (
        col(&h, "cell", w)?,
        col(&h, "e", w)?,
        col(&h, "up", w)?,
        col(&h, "dn", w)?,
        col(&h, "dd_in", w)?,
    );
    for r in &rows {
        let Some(&ci) = ids.get(&cell_of(&g(r, ic))) else {
            continue;
        };
        if let Some(p) = out.get_mut(ci) {
            p.days.push(DayRow {
                e: parse_f(&g(r, ie)),
                up: parse_f(&g(r, iu)),
                dn: parse_f(&g(r, idn)),
                dd_in: parse_f(&g(r, idd)),
            });
        }
    }
    let fp = d.join("out/fills.tsv");
    if fp.exists() {
        read_fills(&fp, ids, &mut out)?;
    }
    Ok(out)
}

/// `fills.tsv` streamed: per lot the pairing key, the exit price and the exit code.
fn read_fills(p: &Path, ids: &HashMap<u32, usize>, out: &mut [Ph]) -> Result<()> {
    let f = std::fs::File::open(p).with_context(|| format!("open {}", p.display()))?;
    let mut lines = BufReader::new(f).lines();
    let head: Vec<String> = lines
        .next()
        .ok_or_else(|| anyhow!("fills.tsv is empty"))??
        .split('\t')
        .map(str::to_string)
        .collect();
    let w = "fills.tsv";
    let ix = [
        col(&head, "cell", w)?,
        col(&head, "coin", w)?,
        col(&head, "sd", w)?,
        col(&head, "rung", w)?,
        col(&head, "t_in_ms", w)?,
        col(&head, "p_out", w)?,
        col(&head, "how", w)?,
    ];
    for p in out.iter_mut() {
        p.has_fills = true;
    }
    for line in lines {
        let line = line?;
        let f: Vec<&str> = line.split('\t').collect();
        let g = |i: usize| f.get(i).copied().unwrap_or("");
        let Some(&ci) = ids.get(&cell_of(g(ix[0]))) else {
            continue;
        };
        let Some(ph) = out.get_mut(ci) else {
            continue;
        };
        ph.lots.push(Lot {
            key: (
                g(ix[1]).to_string(),
                g(ix[2]).trim().parse::<i64>().unwrap_or(0),
                g(ix[3]).to_string(),
                g(ix[4]).trim().parse::<i64>().unwrap_or(0),
            ),
            p_out: parse_f(g(ix[5])),
            how: g(ix[6]).trim().parse::<u8>().unwrap_or(0),
        });
    }
    Ok(())
}

fn read_host(dir: &Path, name: &str) -> Result<Host> {
    let defs = read_cellmap(&dir.join(format!("{name}-p0")).join("cellmap.tsv"))?;
    let ids: HashMap<u32, usize> = defs.iter().enumerate().map(|(i, d)| (d.id, i)).collect();
    let mut ph: Vec<Vec<Ph>> = vec![Vec::new(); defs.len()];
    for p in PHASES {
        let d = dir.join(format!("{name}-p{p}"));
        let dm = read_cellmap(&d.join("cellmap.tsv"))?;
        if dm.len() != defs.len() || dm.iter().zip(&defs).any(|(a, b)| a.id != b.id) {
            return Err(anyhow!("{name}: the cellmap of phase {p} differs"));
        }
        for (c, x) in ph.iter_mut().zip(read_pass(&d, &ids, defs.len())?) {
            c.push(x);
        }
    }
    Ok(Host { defs, ph })
}

/// The per-cell numbers: the medians over the phases.
#[derive(Clone, Debug, Default)]
struct Cell {
    ret_pct: f64,
    dd_usd: f64,
    calmar: f64,
    calmar_days: f64,
    x_ret_pct: f64,
    x_dd_usd: f64,
    x_calmar: f64,
    hi_days: f64,
    gap_max_h: f64,
    month_pct: Vec<f64>,
    month_cal: Vec<f64>,
    lots: f64,
    taker_n: f64,
    taker_pct: f64,
    slip_n: usize,
    slip_med: f64,
    slip_p95: f64,
}

/// A block's `calmar` for the month comparison: no drawdown in the block counts above every finite value when its result is positive, below when it is not.
fn month_value(cal: f64, pct: f64) -> f64 {
    if cal.is_nan() {
        if pct > 0.0 {
            f64::INFINITY
        } else {
            f64::NEG_INFINITY
        }
    } else {
        cal
    }
}

fn months_of(ps: &[Ph]) -> (Vec<f64>, Vec<f64>) {
    let nb = ps.iter().map(|p| p.month_pct.len()).max().unwrap_or(0);
    let pct: Vec<f64> = (0..nb)
        .map(|b| {
            med(&ps
                .iter()
                .filter_map(|p| p.month_pct.get(b).copied())
                .collect::<Vec<_>>())
        })
        .collect();
    let calv: Vec<f64> = (0..nb)
        .map(|b| {
            let v: Vec<f64> = ps
                .iter()
                .map(|p| {
                    month_value(
                        p.calmar_month.get(b).copied().unwrap_or(f64::NAN),
                        p.month_pct.get(b).copied().unwrap_or(0.0),
                    )
                })
                .collect();
            median(&v)
        })
        .collect();
    (pct, calv)
}

fn cell_stats(h: &Host, ci: usize, twin: Option<usize>, d0: f64, idx: i64) -> Cell {
    let ps = h.ph.get(ci).map_or(&[][..], Vec::as_slice);
    let m = |f: &dyn Fn(&Ph) -> f64| med(&ps.iter().map(f).collect::<Vec<_>>());
    let full: Vec<(f64, f64)> = ps.iter().map(|p| compose(&p.days, d0)).collect();
    let xs: Vec<(f64, f64)> = ps.iter().map(|p| without_day(&p.days, d0, idx)).collect();
    let (month_pct, month_cal) = months_of(ps);
    let mut taker = Vec::new();
    let mut tpct = Vec::new();
    let mut slips = Vec::new();
    for (pi, p) in ps.iter().enumerate() {
        if !p.has_fills {
            continue;
        }
        let n = p.lots.iter().filter(|l| is_taker(l.how)).count();
        taker.push(f64_from_usize(n));
        if !p.lots.is_empty() {
            tpct.push(100.0 * f64_from_usize(n) / f64_from_usize(p.lots.len()));
        }
        let Some(tp) = twin.and_then(|t| h.ph.get(t)).and_then(|v| v.get(pi)) else {
            continue;
        };
        let base: HashMap<&LotKey, &Lot> = tp.lots.iter().map(|l| (&l.key, l)).collect();
        for l in p.lots.iter().filter(|l| is_taker(l.how)) {
            if let Some(b) = base.get(&l.key).filter(|b| is_taker(b.how)) {
                slips.push(slip_bps(l.key.1, b.p_out, l.p_out));
            }
        }
    }
    Cell {
        ret_pct: m(&|p| p.ret_pct),
        dd_usd: m(&|p| p.dd_usd),
        calmar: m(&|p| p.calmar),
        calmar_days: med(&full.iter().map(|&(r, d)| cal(r, d)).collect::<Vec<_>>()),
        x_ret_pct: med(&xs.iter().map(|&(r, _)| 100.0 * r / d0).collect::<Vec<_>>()),
        x_dd_usd: med(&xs.iter().map(|&(_, d)| d).collect::<Vec<_>>()),
        x_calmar: med(&xs.iter().map(|&(r, d)| cal(r, d)).collect::<Vec<_>>()),
        hi_days: m(&|p| p.hi_days),
        gap_max_h: m(&|p| p.gap_max_h),
        month_pct,
        month_cal,
        lots: f64_from_usize(ps.first().map_or(0, |p| p.lots.len())),
        taker_n: med(&taker),
        taker_pct: med(&tpct),
        slip_n: slips.len(),
        slip_med: med(&slips),
        slip_p95: quantile(&slips, 0.95),
    }
}

/// The per-phase-then-median comparisons of a cell with a reference.
struct Pair {
    e_pt: f64,
    k_med: f64,
    x_e_pt: f64,
    x_side: Side,
    m_cell: usize,
    m_ref: usize,
    m_tie: usize,
    hi_side: Side,
    gap_side: Side,
}

fn pair(h: &Host, c: usize, r: usize, cs: &Cell, rs: &Cell, d0: f64, idx: i64) -> Pair {
    let (pc, pr) = (
        h.ph.get(c).map_or(&[][..], Vec::as_slice),
        h.ph.get(r).map_or(&[][..], Vec::as_slice),
    );
    let mut e = Vec::new();
    let mut k = Vec::new();
    let mut xe = Vec::new();
    for (a, b) in pc.iter().zip(pr) {
        e.push(eq_ret(a.ret_pct, a.dd_usd, b.ret_pct, b.dd_usd));
        if a.dd_usd > TIE {
            k.push(b.dd_usd / a.dd_usd);
        }
        let ((ra, da), (rb, db)) = (without_day(&a.days, d0, idx), without_day(&b.days, d0, idx));
        xe.push(100.0 * eq_ret(ra, da, rb, db) / d0);
    }
    let (mut m_cell, mut m_ref, mut m_tie) = (0, 0, 0);
    for (a, b) in cs.month_cal.iter().zip(&rs.month_cal) {
        match side(*a, *b) {
            Side::Cell => m_cell += 1,
            Side::Ref => m_ref += 1,
            Side::Tie => m_tie += 1,
            Side::Na => {}
        }
    }
    Pair {
        e_pt: med(&e),
        k_med: med(&k),
        x_e_pt: med(&xe),
        x_side: side(cs.x_calmar, rs.x_calmar),
        m_cell,
        m_ref,
        m_tie,
        hi_side: side(cs.hi_days, rs.hi_days),
        // a shorter longest gap between account highs is better
        gap_side: side(-cs.gap_max_h, -rs.gap_max_h),
    }
}

fn f4(x: f64) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else {
        format!("{x:.4}")
    }
}

fn join4(v: &[f64]) -> String {
    v.iter().map(|x| f4(*x)).collect::<Vec<_>>().join("|")
}

/// The new-high direction of a pair: both measures on one side, or split.
fn nh_side(p: &Pair) -> Side {
    match (p.hi_side, p.gap_side) {
        (a, b) if a == b => a,
        (Side::Tie, b) => b,
        (a, Side::Tie) => a,
        _ => Side::Na,
    }
}

/// The pairs per reference kind, in the order of `RefKind::ALL`.
type KindCounts = [usize; 5];

fn host_tables(h: &Host, a: &OffstopTablesArgs, idx: i64) -> (String, String, f64, KindCounts) {
    let by_key: HashMap<(RowKey, String), usize> = h
        .defs
        .iter()
        .enumerate()
        .map(|(i, d)| ((d.twin_key(), d.cost.clone()), i))
        .collect();
    let twins: Vec<Option<usize>> = h
        .defs
        .iter()
        .map(|d| {
            (d.cost != "c0")
                .then(|| by_key.get(&(d.twin_key(), "c0".to_string())).copied())
                .flatten()
        })
        .collect();
    let cells: Vec<Cell> = (0..h.defs.len())
        .map(|ci| cell_stats(h, ci, twins.get(ci).copied().flatten(), a.d0, idx))
        .collect();
    let mut recon = 0.0f64;
    let mut ct = String::from("id\tcost\trole\tcombo\tsetting\tstop\tname\tret_pct\tdd_usd\tcalmar\tcalmar_days\tx_ret_pct\tx_dd_usd\tx_calmar\thi_days\tgap_max_h\tmonth_pct\tmonth_calmar\tlots_p0\ttaker_n\ttaker_pct\tslip_twin\tslip_n\tslip_med_bps\tslip_p95_bps\n");
    for (i, (d, c)) in h.defs.iter().zip(&cells).enumerate() {
        if c.calmar.is_finite() && c.calmar_days.is_finite() {
            recon = recon.max((c.calmar - c.calmar_days).abs());
        }
        let tw = twins
            .get(i)
            .copied()
            .flatten()
            .and_then(|t| h.defs.get(t))
            .map_or_else(|| "-".to_string(), |t| t.id.to_string());
        let _ = writeln!(
            ct,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            d.id,
            d.cost,
            d.role,
            d.combo,
            d.setting,
            d.stop,
            d.name(),
            f4(c.ret_pct),
            f4(c.dd_usd),
            f4(c.calmar),
            f4(c.calmar_days),
            f4(c.x_ret_pct),
            f4(c.x_dd_usd),
            f4(c.x_calmar),
            f4(c.hi_days),
            f4(c.gap_max_h),
            join4(&c.month_pct),
            join4(&c.month_cal),
            c.lots,
            f4(c.taker_n),
            f4(c.taker_pct),
            tw,
            c.slip_n,
            f4(c.slip_med),
            f4(c.slip_p95)
        );
    }
    let mut pt = String::from("cost\tcell\tcell_name\tref\tref_name\tref_kind\te_pt_pct\tk_med\te_side\tx_e_pt_pct\tx_calmar_cell\tx_calmar_ref\tx_side\tmonths_cell\tmonths_ref\tmonths_tie\thi_days_cell\thi_days_ref\thi_side\tgap_max_h_cell\tgap_max_h_ref\tgap_side\tnew_highs_side\tnew_highs_vs_e\n");
    let mut counts: KindCounts = [0; 5];
    for (ci, ri, kind) in pair_plan(&h.defs) {
        let (Some(cd), Some(rd), Some(cs), Some(rs)) =
            (h.defs.get(ci), h.defs.get(ri), cells.get(ci), cells.get(ri))
        else {
            continue;
        };
        if let Some(n) = RefKind::ALL
            .iter()
            .position(|k| *k == kind)
            .and_then(|i| counts.get_mut(i))
        {
            *n += 1;
        }
        let p = pair(h, ci, ri, cs, rs, a.d0, idx);
        let es = side(p.e_pt, 0.0);
        let nh = nh_side(&p);
        let agree = match (nh, es) {
            (Side::Na, _) | (_, Side::Na) => "split",
            (x, y) if x == y => "agree",
            _ => "disagree",
        };
        let _ = writeln!(
            pt,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            cd.cost,
            cd.id,
            cd.name(),
            rd.id,
            rd.name(),
            kind.word(),
            f4(p.e_pt),
            f4(p.k_med),
            es.word(),
            f4(p.x_e_pt),
            f4(cs.x_calmar),
            f4(rs.x_calmar),
            p.x_side.word(),
            p.m_cell,
            p.m_ref,
            p.m_tie,
            f4(cs.hi_days),
            f4(rs.hi_days),
            p.hi_side.word(),
            f4(cs.gap_max_h),
            f4(rs.gap_max_h),
            p.gap_side.word(),
            nh.word(),
            agree
        );
    }
    (ct, pt, recon, counts)
}

/// `alpha-wickentry retune offstop-tables`.
///
/// # Errors
/// a missing or malformed input file, a bad date, an unwritable output.
pub fn cmd_offstop_tables(a: &OffstopTablesArgs) -> Result<()> {
    let idx = day_index(&a.first_day, &a.drop_day)?;
    std::fs::create_dir_all(&a.out)?;
    let mut md = format!(
        "# TK-1125 OFF + tight stop vs MACD: offstop-tables\n\nDrop day {} = day index {} of the path that starts {} (an index outside the path leaves every path whole: the `x_*` columns then equal the full path).\n\nPairs by reference kind (`pair_plan`, amendment 3): off = every row against OFF, macd = OFF + stop against each MACD row without a stop, twin / off_stop / s_star = each MACD + stop row against its no-stop twin, OFF + the same stop and S* ({}).\n\n| host | cells | pairs | off | macd | twin | off_stop | s_star | max abs(calmar - calmar_days) |\n|---|---|---|---|---|---|---|---|---|\n",
        a.drop_day, idx, a.first_day, S_STAR
    );
    for name in &a.hosts {
        let h = read_host(&a.dir, name)?;
        let (ct, pt, recon, [n_off, n_macd, n_twin, n_offstop, n_sstar]) = host_tables(&h, a, idx);
        std::fs::write(a.out.join(format!("offstop-cells-{name}.tsv")), &ct)?;
        std::fs::write(a.out.join(format!("offstop-pairs-{name}.tsv")), &pt)?;
        let _ = writeln!(
            md,
            "| {name} | {} | {} | {} | {} | {} | {} | {} | {} |",
            h.defs.len(),
            pt.lines().count().saturating_sub(1),
            n_off,
            n_macd,
            n_twin,
            n_offstop,
            n_sstar,
            f4(recon)
        );
    }
    std::fs::write(a.out.join("offstop.md"), md)?;
    println!(
        "offstop-tables: {} hosts -> {}",
        a.hosts.len(),
        a.out.display()
    );
    Ok(())
}
