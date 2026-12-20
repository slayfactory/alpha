//! TK-1125 retune reducer, part 1 (SPEC `kb/task/TK-1125/retune/SPEC.md` § 4.4 item 4, § 5): the per-day BOOK of the retune driver and the exact calendar-month numbers composed from it.
//!
//! Owner: «МЕСЯЦ а не рандомный набор дат или не 30 ДНЕЙ» · «блять статистику мне нужно развернутую» · «обязательно прогоняй не по одному гиперпараметру а по много сразу тоже».
//! The driver keeps no fills (§ 4.3), it writes ONE ROW PER (cell, phase, UTC day) — `book.tsv` — so any calendar month is a cut of rows. This module reads that file in ONE pass
//! (header-driven, columns by name, an absent optional column makes its numbers `none`, never 0), and composes from the day rows the same numbers `calmonth::span_row` gives from positions
//! (the equality is a test: positions → day rows by [`book_from_positions`] → [`compose_span`] = `calmonth::span_row`).
//!
//! Day row (a position belongs to the day of its EXIT, `t_close`; the exposure columns are by the day of the instant):
//! `pos` positions exited, `fills` their fills, `fill_usd` the notional of those fills, `net` net $, `win_n` / `win_usd` positions with net > 0 and their $, `loss_n` / `loss_usd` (net < 0),
//! `best` / `worst` position net, `hi` / `lo` the highest / lowest REALISED equity of the day relative to its start (the start counts, equity read after all exits of one second),
//! `dd_in` the largest fall from the day's running high inside the day, `lr_head` / `lr_tail` / `lr_max` the losing positions in a row at the start / at the end / the longest inside the day (exit order),
//! `how3_fills` / `how3_net` end-of-tape exits (`how` = 3), `how21_fills` / `how21_net` / `ties` netted rows (`how` = 21) and the ties, `ovl_fills` fills in a coin's overlapping windows,
//! `open_usd_s` the integral of the open notional over the day in $·seconds, `peak_usd` its peak, `p99_usd` its time-weighted 99th percentile, `max_lots` / `max_sym` the most lots of ONE coin at one instant.

use super::calmonth::{peak_open, Lot, Pos, Row, Span, DAY_MS};
use super::num::{f64_from_i64, f64_from_usize, i64_from_f64, usize_from_f64};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// One row of the book.
#[derive(Clone, Debug)]
pub struct DayRow {
    pub day: i64,
    pub pos: f64,
    pub fills: f64,
    pub fill_usd: f64,
    pub net: f64,
    pub win_n: f64,
    pub win_usd: f64,
    pub loss_n: f64,
    pub loss_usd: f64,
    pub best: f64,
    pub worst: f64,
    pub hi: f64,
    pub lo: f64,
    pub dd_in: f64,
    pub lr_head: f64,
    pub lr_tail: f64,
    pub lr_max: f64,
    pub how3_fills: f64,
    pub how3_net: f64,
    pub how21_fills: f64,
    pub how21_net: f64,
    pub ties: f64,
    pub ovl_fills: f64,
    pub open_usd_s: f64,
    pub peak_usd: f64,
    pub p99_usd: f64,
    pub max_lots: f64,
    pub max_sym: String,
}

impl DayRow {
    /// A day with nothing in it (every column 0): the value of a day that has no row.
    pub fn zero(day: i64) -> DayRow {
        DayRow {
            day,
            pos: 0.0,
            fills: 0.0,
            fill_usd: 0.0,
            net: 0.0,
            win_n: 0.0,
            win_usd: 0.0,
            loss_n: 0.0,
            loss_usd: 0.0,
            best: 0.0,
            worst: 0.0,
            hi: 0.0,
            lo: 0.0,
            dd_in: 0.0,
            lr_head: 0.0,
            lr_tail: 0.0,
            lr_max: 0.0,
            how3_fills: 0.0,
            how3_net: 0.0,
            how21_fills: 0.0,
            how21_net: 0.0,
            ties: 0.0,
            ovl_fills: 0.0,
            open_usd_s: 0.0,
            peak_usd: 0.0,
            p99_usd: 0.0,
            max_lots: 0.0,
            max_sym: String::new(),
        }
    }
}

/// Which column groups the book has; a group that is absent makes its numbers `none`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Caps {
    pub fills: bool,
    pub fill_usd: bool,
    pub wl: bool,
    pub dd: bool,
    pub runs: bool,
    pub how: bool,
    pub ovl: bool,
    pub expo: bool,
    pub p99: bool,
    pub lots: bool,
}

/// The column positions of the book header.
#[derive(Clone, Debug, Default)]
struct Ix {
    cell: usize,
    phase: usize,
    day: usize,
    names: HashMap<String, usize>,
}

impl Ix {
    fn of(&self, name: &str) -> Option<usize> {
        self.names.get(name).copied()
    }
    fn all(&self, names: &[&str]) -> bool {
        names.iter().all(|n| self.names.contains_key(*n))
    }
}

/// The days of a `YYYY-MM-DD` string.
pub fn parse_date(s: &str) -> Result<i64> {
    let mut it = s.trim().splitn(3, '-');
    let bad = || anyhow!("date {s:?}: YYYY-MM-DD");
    let y: i64 = it.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
    let m: i64 = it.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
    let d: i64 = it.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err(bad());
    }
    Ok(super::calmonth::days_from_civil(y, m, d))
}

/// A number of a cell; empty, `none`, `nan` are NaN.
pub fn parse_num(s: &str) -> Result<f64> {
    let t = s.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("none") || t.eq_ignore_ascii_case("nan") {
        return Ok(f64::NAN);
    }
    t.parse::<f64>().with_context(|| format!("number {t:?}"))
}

/// The larger of two numbers where NaN is infectious (an absent column never reads as 0).
fn nan_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// Per (cell, phase, span) sums of the day rows: everything the selection reads.
#[derive(Clone, Debug)]
pub struct BlockStat {
    pub days: i64,
    pub pos: f64,
    pub fills: f64,
    pub fill_usd: f64,
    pub net: f64,
    pub how3_fills: f64,
    pub how3_net: f64,
    pub how21_fills: f64,
    pub how21_net: f64,
    pub ties: f64,
    pub ovl_fills: f64,
    pub open_usd_s: f64,
    pub peak: f64,
    pub p99: f64,
    pub rows: usize,
}

impl BlockStat {
    pub fn new(days: i64) -> BlockStat {
        BlockStat {
            days,
            pos: 0.0,
            fills: 0.0,
            fill_usd: 0.0,
            net: 0.0,
            how3_fills: 0.0,
            how3_net: 0.0,
            how21_fills: 0.0,
            how21_net: 0.0,
            ties: 0.0,
            ovl_fills: 0.0,
            open_usd_s: 0.0,
            peak: 0.0,
            p99: 0.0,
            rows: 0,
        }
    }
    pub fn add(&mut self, r: &DayRow) {
        self.rows += 1;
        self.pos += r.pos;
        self.fills += r.fills;
        self.fill_usd += r.fill_usd;
        self.net += r.net;
        self.how3_fills += r.how3_fills;
        self.how3_net += r.how3_net;
        self.how21_fills += r.how21_fills;
        self.how21_net += r.how21_net;
        self.ties += r.ties;
        self.ovl_fills += r.ovl_fills;
        self.open_usd_s += r.open_usd_s;
        self.peak = nan_max(self.peak, r.peak_usd);
        self.p99 = nan_max(self.p99, r.p99_usd);
    }
    /// The time average of the open notional over the block's days, idle time included.
    pub fn mean_open(&self) -> f64 {
        self.open_usd_s / (86_400.0 * f64_from_i64(self.days.max(1)))
    }
}

fn need(ix: &Ix, path: &Path, n: &str) -> Result<usize> {
    ix.of(n)
        .ok_or_else(|| anyhow!("{}: no column {n}", path.display()))
}

/// Reads the header and calls `f(cell, phase, row)` for every data row, in file order. `want_sym` keeps the `max_sym` text.
pub fn visit_book<F>(path: &Path, want_sym: bool, mut f: F) -> Result<(Caps, usize)>
where
    F: FnMut(&str, &str, DayRow) -> Result<()>,
{
    let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut lines = BufReader::with_capacity(1 << 20, file).lines();
    let head = loop {
        match lines.next() {
            Some(l) => {
                let l = l?;
                if !l.is_empty() && !l.starts_with('#') {
                    break l;
                }
            }
            None => bail!("{} is empty", path.display()),
        }
    };
    let mut ix = Ix::default();
    for (i, n) in head.split('\t').enumerate() {
        ix.names.insert(n.trim().to_string(), i);
    }
    ix.cell = need(&ix, path, "cell")?;
    ix.phase = need(&ix, path, "phase")?;
    ix.day = need(&ix, path, "day")?;
    for n in ["pos", "net"] {
        need(&ix, path, n)?;
    }
    let caps = Caps {
        fills: ix.all(&["fills"]),
        fill_usd: ix.all(&["fill_usd"]),
        wl: ix.all(&["win_n", "win_usd", "loss_n", "loss_usd", "best", "worst"]),
        dd: ix.all(&["hi", "lo", "dd_in"]),
        runs: ix.all(&["lr_head", "lr_tail", "lr_max"]),
        how: ix.all(&["how3_fills", "how3_net", "how21_fills", "how21_net"]),
        ovl: ix.all(&["ovl_fills"]),
        expo: ix.all(&["open_usd_s", "peak_usd"]),
        p99: ix.all(&["p99_usd"]),
        lots: ix.all(&["max_lots", "max_sym"]),
    };
    let mut n = 0usize;
    for (k, l) in lines.enumerate() {
        let l = l?;
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = l.split('\t').collect();
        let ctx = || format!("{} line {}", path.display(), k + 2);
        let v = |name: &str| -> Result<f64> {
            match ix.of(name) {
                None => Ok(f64::NAN),
                Some(i) => parse_num(parts.get(i).copied().unwrap_or("")).with_context(ctx),
            }
        };
        let cell = parts.get(ix.cell).copied().unwrap_or("");
        let phase = parts.get(ix.phase).copied().unwrap_or("");
        let day_s = parts.get(ix.day).copied().unwrap_or("").trim();
        let day = if day_s.contains('-') {
            parse_date(day_s).with_context(ctx)?
        } else {
            i64_from_f64(parse_num(day_s).with_context(ctx)?)
        };
        let max_sym = if want_sym {
            ix.of("max_sym")
                .and_then(|i| parts.get(i).copied())
                .unwrap_or("")
                .to_string()
        } else {
            String::new()
        };
        let row = DayRow {
            day,
            pos: v("pos")?,
            fills: v("fills")?,
            fill_usd: v("fill_usd")?,
            net: v("net")?,
            win_n: v("win_n")?,
            win_usd: v("win_usd")?,
            loss_n: v("loss_n")?,
            loss_usd: v("loss_usd")?,
            best: v("best")?,
            worst: v("worst")?,
            hi: v("hi")?,
            lo: v("lo")?,
            dd_in: v("dd_in")?,
            lr_head: v("lr_head")?,
            lr_tail: v("lr_tail")?,
            lr_max: v("lr_max")?,
            how3_fills: v("how3_fills")?,
            how3_net: v("how3_net")?,
            how21_fills: v("how21_fills")?,
            how21_net: v("how21_net")?,
            ties: v("ties")?,
            ovl_fills: v("ovl_fills")?,
            open_usd_s: v("open_usd_s")?,
            peak_usd: v("peak_usd")?,
            p99_usd: v("p99_usd")?,
            max_lots: v("max_lots")?,
            max_sym,
        };
        f(cell, phase, row)?;
        n += 1;
    }
    Ok((caps, n))
}

/// The block sums of one (cell, phase), one per span, and the last day read (the rows of a (cell, phase) must come in ascending day order).
#[derive(Clone, Debug)]
pub struct PhaseStat {
    pub blocks: Vec<BlockStat>,
    pub last_day: i64,
}

pub type StatMap = BTreeMap<String, BTreeMap<String, PhaseStat>>;

/// The block statistics of every (cell, phase) over `spans`, one pass over the file; a row whose day lies in no span is counted and skipped.
pub fn scan_stats(path: &Path, spans: &[Span]) -> Result<(StatMap, Caps, usize, usize)> {
    let mut out: StatMap = BTreeMap::new();
    let mut outside = 0usize;
    let (caps, n) = visit_book(path, false, |cell, phase, row| {
        let Some(si) = spans.iter().position(|s| row.day >= s.lo && row.day < s.hi) else {
            outside += 1;
            return Ok(());
        };
        if !out.contains_key(cell) {
            out.insert(cell.to_string(), BTreeMap::new());
        }
        let Some(phases) = out.get_mut(cell) else {
            return Ok(());
        };
        if !phases.contains_key(phase) {
            phases.insert(
                phase.to_string(),
                PhaseStat {
                    blocks: spans.iter().map(|s| BlockStat::new(s.hi - s.lo)).collect(),
                    last_day: i64::MIN,
                },
            );
        }
        let Some(ps) = phases.get_mut(phase) else {
            return Ok(());
        };
        // a (cell, phase, day) twice would be counted twice: the rows of one (cell, phase) are in strictly ascending day order
        if row.day <= ps.last_day {
            bail!(
                "book: {cell} / {phase}: day {} is not after {}",
                row.day,
                ps.last_day
            );
        }
        ps.last_day = row.day;
        if let Some(b) = ps.blocks.get_mut(si) {
            b.add(&row);
        }
        Ok(())
    })?;
    Ok((out, caps, n, outside))
}

/// The day rows of the wanted (cell, phase) pairs, sorted by day (the second, filtered pass).
pub fn scan_days(
    path: &Path,
    want: &dyn Fn(&str, &str) -> bool,
) -> Result<BTreeMap<(String, String), Vec<DayRow>>> {
    let mut out: BTreeMap<(String, String), Vec<DayRow>> = BTreeMap::new();
    visit_book(path, true, |cell, phase, row| {
        if want(cell, phase) {
            out.entry((cell.to_string(), phase.to_string()))
                .or_default()
                .push(row);
        }
        Ok(())
    })?;
    for v in out.values_mut() {
        v.sort_by_key(|r| r.day);
    }
    Ok(out)
}

/// The numbers of the § 5 table that `calmonth::Row` has no field for.
#[derive(Clone, Debug)]
pub struct Extra {
    pub fills: f64,
    pub mean_open: f64,
    pub how3_share_pct: f64,
    pub how3_net_share_pct: f64,
    pub how21_share_pct: f64,
    pub how21_net_share_pct: f64,
    pub ties: f64,
    pub ovl_share_pct: f64,
    pub lev_peak: f64,
    pub lev_p99: f64,
    pub depth_pct_d: f64,
    pub net_per_k_open: f64,
    pub bps_per_fill: f64,
    pub recovery_days: i64,
    pub recovery_open: bool,
    pub recovery_known: bool,
}

fn nan_if(ok: bool, x: f64) -> f64 {
    if ok {
        x
    } else {
        f64::NAN
    }
}

/// What a composition needs besides the rows: the columns the book has, D0 in $, the base lot in $ (`pos_usd`, the pyramid depth in % of D).
#[derive(Clone, Copy, Debug)]
pub struct Ctx {
    pub caps: Caps,
    pub deposit: f64,
    pub lot_usd: f64,
}

/// The calendar-month row of one (cell, phase) over `sp`, composed from its day rows (`rows` sorted by day, a day with no row is a zero day).
pub fn compose_span(sp: &Span, rows: &[DayRow], ctx: Ctx) -> (Row, Extra) {
    let (caps, deposit) = (ctx.caps, ctx.deposit);
    let n_days = usize::try_from(sp.hi - sp.lo).unwrap_or(0);
    let mine: Vec<&DayRow> = rows
        .iter()
        .filter(|r| r.day >= sp.lo && r.day < sp.hi)
        .collect();
    let mut r = Row {
        key: sp.key.clone(),
        name: sp.name.clone(),
        days: sp.hi - sp.lo,
        deposit,
        sharpe: f64::NAN,
        rr: f64::NAN,
        avg_win: f64::NAN,
        avg_loss: f64::NAN,
        best: f64::NAN,
        worst: f64::NAN,
        no_best: f64::NAN,
        no_best_pct: f64::NAN,
        no_top3: f64::NAN,
        no_top3_pct: f64::NAN,
        peak: f64::NAN,
        ..Row::default()
    };
    let mut daily = vec![0.0f64; n_days];
    let (mut pos, mut net, mut fills, mut fill_usd) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let (mut win_n, mut win_usd, mut loss_n, mut loss_usd) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let (mut best, mut worst) = (f64::NEG_INFINITY, f64::INFINITY);
    let (mut h3f, mut h3n, mut h21f, mut h21n, mut ties, mut ovl) =
        (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let (mut open_s, mut peak, mut p99) = (0.0f64, 0.0f64, 0.0f64);
    let (mut max_lots, mut max_sym) = (0.0f64, String::new());
    // the realised equity across days: start S, running high P, the largest fall; the losing run across days
    let (mut s_eq, mut p_eq, mut dd) = (0.0f64, 0.0f64, 0.0f64);
    let (mut carry, mut run_max) = (0.0f64, 0.0f64);
    for d in &mine {
        if let Some(slot) = usize::try_from(d.day - sp.lo)
            .ok()
            .and_then(|k| daily.get_mut(k))
        {
            *slot += d.net;
        }
        pos += d.pos;
        net += d.net;
        fills += d.fills;
        fill_usd += d.fill_usd;
        win_n += d.win_n;
        win_usd += d.win_usd;
        loss_n += d.loss_n;
        loss_usd += d.loss_usd;
        if d.pos > 0.0 {
            best = best.max(d.best);
            worst = worst.min(d.worst);
        }
        h3f += d.how3_fills;
        h3n += d.how3_net;
        h21f += d.how21_fills;
        h21n += d.how21_net;
        ties += d.ties;
        ovl += d.ovl_fills;
        open_s += d.open_usd_s;
        peak = nan_max(peak, d.peak_usd);
        p99 = nan_max(p99, d.p99_usd);
        if d.max_lots > max_lots {
            max_lots = d.max_lots;
            max_sym.clone_from(&d.max_sym);
        }
        if d.pos > 0.0 {
            dd = dd.max(dd_in_day(d, s_eq, p_eq));
            p_eq = p_eq.max(s_eq + d.hi);
            if d.loss_n >= d.pos {
                carry += d.pos;
                run_max = run_max.max(carry);
            } else {
                run_max = run_max.max(carry + d.lr_head).max(d.lr_max);
                carry = d.lr_tail;
            }
        }
        s_eq += d.net;
    }
    r.positions = usize_from_f64(pos);
    r.usd = net;
    let known_net = !net.is_nan();
    if caps.wl {
        r.n_win = usize_from_f64(win_n);
        r.usd_win = win_usd;
        r.n_loss = usize_from_f64(loss_n);
        r.usd_loss = loss_usd;
        if win_n > 0.0 {
            r.avg_win = win_usd / win_n;
        } else {
            r.avg_win = 0.0;
        }
        if loss_n > 0.0 {
            r.avg_loss = loss_usd / loss_n;
        } else {
            r.avg_loss = 0.0;
        }
        if r.avg_loss < 0.0 {
            r.rr = r.avg_win / -r.avg_loss;
        }
        if pos > 0.0 {
            r.wr = 100.0 * win_n / pos;
            r.best = best;
            r.worst = worst;
        }
    }
    r.loss_run = if caps.runs {
        usize_from_f64(run_max)
    } else {
        0
    };
    r.dd_usd = nan_if(caps.dd, dd);
    r.peak = nan_if(caps.expo, peak);
    r.max_lots = nan_if(caps.lots, max_lots);
    r.max_lots_sym = if caps.lots { max_sym } else { String::new() };
    if deposit > 0.0 {
        r.pct = 100.0 * net / deposit;
        r.dd_pct = 100.0 * r.dd_usd / deposit;
    }
    if n_days > 1 {
        let n = f64_from_usize(n_days);
        let mean = daily.iter().sum::<f64>() / n;
        let var = daily.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0);
        if var > 0.0 && known_net {
            r.sharpe = mean / var.sqrt() * 365.0f64.sqrt();
        }
    }
    let (ph, open) = perehai_of(&daily);
    r.perehai = ph;
    r.perehai_open = open;
    let (rec, rec_open, rec_known) = recovery_of(&daily);
    let nz = |x: f64, d: f64| if d > 0.0 { 100.0 * x / d } else { f64::NAN };
    let mean_open = nan_if(
        caps.expo,
        open_s / (86_400.0 * f64_from_usize(n_days.max(1))),
    );
    let ex = Extra {
        fills: nan_if(caps.fills, fills),
        mean_open,
        how3_share_pct: nan_if(caps.how && caps.fills, nz(h3f, fills)),
        how3_net_share_pct: nan_if(caps.how, nz(h3n.abs(), net.abs())),
        how21_share_pct: nan_if(caps.how && caps.fills, nz(h21f, fills)),
        how21_net_share_pct: nan_if(caps.how, nz(h21n.abs(), net.abs())),
        ties: nan_if(caps.how, ties),
        ovl_share_pct: nan_if(caps.ovl && caps.fills, nz(ovl, fills)),
        lev_peak: nan_if(caps.expo && deposit > 0.0, peak / deposit),
        lev_p99: nan_if(caps.p99 && deposit > 0.0, p99 / deposit),
        depth_pct_d: nan_if(
            caps.lots && deposit > 0.0,
            100.0 * max_lots * ctx.lot_usd / deposit,
        ),
        net_per_k_open: nan_if(caps.expo && mean_open > 0.0, 1000.0 * net / mean_open),
        bps_per_fill: nan_if(caps.fill_usd && fill_usd > 0.0, 1e4 * net / fill_usd),
        recovery_days: rec,
        recovery_open: rec_open,
        recovery_known: rec_known,
    };
    (r, ex)
}

/// The largest fall inside a day, from the previous running high `p` and the equity at the day's start `s`.
fn dd_in_day(d: &DayRow, s: f64, p: f64) -> f64 {
    (p - s - d.lo).max(d.dd_in)
}

/// The longest stretch of days between two daily-close highs (the start is the high 0 at day -1; an open stretch to the end counts), `calmonth`'s definition.
pub fn perehai_of(daily: &[f64]) -> (i64, bool) {
    let (mut cum, mut high, mut at, mut best) = (0.0f64, 0.0f64, -1i64, 0i64);
    for (i, d) in daily.iter().enumerate() {
        let day = i64::try_from(i).unwrap_or(0);
        cum += d;
        if cum > high {
            best = best.max(day - at);
            high = cum;
            at = day;
        }
    }
    let n = i64::try_from(daily.len()).unwrap_or(0);
    let tail = n - 1 - at;
    (best.max(tail), tail > best)
}

/// `perehai` of each span of a consecutive range with the high CARRIED over the spans: `daily` is the whole range, `cuts` the `[a, b)` day indices of the spans.
pub fn perehai_carried(daily: &[f64], cuts: &[(usize, usize)]) -> Vec<(i64, bool)> {
    let mut highs: Vec<i64> = vec![-1];
    let (mut cum, mut high) = (0.0f64, 0.0f64);
    for (i, d) in daily.iter().enumerate() {
        let day = i64::try_from(i).unwrap_or(0);
        cum += d;
        if cum > high {
            high = cum;
            highs.push(day);
        }
    }
    cuts.iter()
        .map(|&(a, b)| {
            let a = i64::try_from(a).unwrap_or(0);
            let b = i64::try_from(b).unwrap_or(0);
            // the previous high before the span starts the first stretch
            let mut at = highs
                .iter()
                .copied()
                .filter(|&h| h < a)
                .max()
                .unwrap_or(-1)
                .max(a - 1);
            let mut best = 0i64;
            for &h in highs.iter().filter(|&&h| h >= a && h < b) {
                best = best.max(h - at);
                at = h;
            }
            let tail = b - 1 - at;
            (best.max(tail), tail > best)
        })
        .collect()
}

/// Days from the deepest daily-close drawdown's trough to the next daily-close high; `(days, open, known)`; open = no new high inside the block.
pub fn recovery_of(daily: &[f64]) -> (i64, bool, bool) {
    let (mut cum, mut high, mut deepest) = (0.0f64, 0.0f64, 0.0f64);
    let (mut trough, mut high_at_trough) = (-1i64, 0.0f64);
    for (i, d) in daily.iter().enumerate() {
        let day = i64::try_from(i).unwrap_or(0);
        cum += d;
        if cum > high {
            high = cum;
        }
        if high - cum > deepest {
            deepest = high - cum;
            trough = day;
            high_at_trough = high;
        }
    }
    if trough < 0 {
        return (0, false, true);
    }
    let mut cum = 0.0f64;
    for (i, d) in daily.iter().enumerate() {
        let day = i64::try_from(i).unwrap_or(0);
        cum += d;
        if day > trough && cum > high_at_trough {
            return (day - trough, false, true);
        }
    }
    (
        i64::try_from(daily.len()).unwrap_or(0) - 1 - trough,
        true,
        true,
    )
}

/// The REFERENCE of the column definitions: positions and lots (as `calmonth` reads them) → the day rows of the book. A driver that writes the book must agree with this on the same positions.
pub fn book_from_positions(pos: &[Pos], lots: &[Lot]) -> Vec<DayRow> {
    let mut by_day: BTreeMap<i64, Vec<&Pos>> = BTreeMap::new();
    for p in pos {
        by_day
            .entry(p.t_close.div_euclid(DAY_MS))
            .or_default()
            .push(p);
    }
    let mut lot_days: BTreeSet<i64> = BTreeSet::new();
    for l in lots {
        if l.t_out > l.t_in {
            for d in l.t_in.div_euclid(DAY_MS)..=(l.t_out - 1).div_euclid(DAY_MS) {
                lot_days.insert(d);
            }
        }
    }
    let mut days: Vec<i64> = by_day.keys().chain(lot_days.iter()).copied().collect();
    days.sort_unstable();
    days.dedup();
    let all: Vec<&Lot> = lots.iter().collect();
    days.iter()
        .map(|&day| {
            let mut r = DayRow::zero(day);
            let mut mine: Vec<&Pos> = by_day.get(&day).cloned().unwrap_or_default();
            mine.sort_by_key(|p| p.t_close);
            r.pos = f64_from_usize(mine.len());
            r.fills = f64_from_usize(
                lots.iter()
                    .filter(|l| l.t_out.div_euclid(DAY_MS) == day)
                    .count(),
            );
            r.fill_usd = lots
                .iter()
                .filter(|l| l.t_out.div_euclid(DAY_MS) == day)
                .map(|l| l.size)
                .sum();
            let (mut eq, mut run, mut best_run) = (0.0f64, 0.0f64, 0.0f64);
            let (mut head, mut head_open) = (0.0f64, true);
            let mut running_hi = 0.0f64;
            for (i, p) in mine.iter().enumerate() {
                r.net += p.usd;
                if i == 0 {
                    r.best = p.usd;
                    r.worst = p.usd;
                } else {
                    r.best = r.best.max(p.usd);
                    r.worst = r.worst.min(p.usd);
                }
                if p.usd > 0.0 {
                    r.win_n += 1.0;
                    r.win_usd += p.usd;
                }
                if p.usd < 0.0 {
                    r.loss_n += 1.0;
                    r.loss_usd += p.usd;
                    run += 1.0;
                    best_run = best_run.max(run);
                    if head_open {
                        head += 1.0;
                    }
                } else {
                    run = 0.0;
                    head_open = false;
                }
                eq += p.usd;
                let same_second = mine
                    .get(i + 1)
                    .is_some_and(|q| q.t_close.div_euclid(1000) == p.t_close.div_euclid(1000));
                if !same_second {
                    r.hi = r.hi.max(eq);
                    r.lo = r.lo.min(eq);
                    running_hi = running_hi.max(eq);
                    r.dd_in = r.dd_in.max(running_hi - eq);
                }
            }
            r.lr_head = head;
            r.lr_tail = run;
            r.lr_max = best_run;
            let (t0, t1) = (day * DAY_MS, (day + 1) * DAY_MS);
            r.peak_usd = peak_open(&all, t0, t1);
            let (area, p99, max_lots, sym) = open_profile(lots, t0, t1);
            r.open_usd_s = area;
            r.p99_usd = p99;
            r.max_lots = max_lots;
            r.max_sym = sym;
            r
        })
        .collect()
}

/// The open-notional integral ($·s), its time-weighted 99th percentile, the most lots of one coin, its coin, over `[t0, t1)`.
fn open_profile(lots: &[Lot], t0: i64, t1: i64) -> (f64, f64, f64, String) {
    let mut ev: Vec<(i64, f64)> = Vec::new();
    for l in lots {
        if l.t_out <= t0 || l.t_in >= t1 || l.t_out <= l.t_in {
            continue;
        }
        ev.push((l.t_in.max(t0), l.size));
        ev.push((l.t_out.min(t1), -l.size));
    }
    ev.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let (mut level, mut last, mut area) = (0.0f64, t0, 0.0f64);
    let mut weights: Vec<(f64, i64)> = Vec::new();
    for (t, d) in &ev {
        weights.push((level, t - last));
        area += level * f64_from_i64(t - last) / 1000.0;
        level += d;
        last = *t;
    }
    weights.push((level, t1 - last));
    area += level * f64_from_i64(t1 - last) / 1000.0;
    weights.sort_by(|a, b| a.0.total_cmp(&b.0));
    let total = f64_from_i64(t1 - t0);
    let (mut acc, mut p99) = (0.0f64, 0.0f64);
    for (lv, w) in &weights {
        acc += f64_from_i64(*w);
        p99 = *lv;
        if acc >= 0.99 * total {
            break;
        }
    }
    let unit = lots
        .iter()
        .map(|l| l.size)
        .filter(|s| *s > 0.0)
        .fold(f64::INFINITY, f64::min);
    let mut by_sym: BTreeMap<&str, Vec<&Lot>> = BTreeMap::new();
    for l in lots {
        by_sym.entry(l.sym.as_str()).or_default().push(l);
    }
    let (mut best, mut sym) = (0.0f64, String::new());
    for (s, ls) in &by_sym {
        let pk = peak_open(ls, t0, t1);
        if pk > best {
            best = pk;
            sym = (*s).to_string();
        }
    }
    let lots_n = if unit.is_finite() { best / unit } else { 0.0 };
    (area, p99, lots_n, sym)
}
