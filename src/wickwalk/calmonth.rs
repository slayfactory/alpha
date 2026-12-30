//! TK-1125 (В-347): the CALENDAR-month table of the one-position walks.
//!
//! Owner: «МЕСЯЦ а не рандомный набор дат или не 30 ДНЕЙ» · «а че ноябрь есть декабря нет» · «декабрь по вчера».
//! Every result shown to the owner splits by calendar month (UTC, 1st to last day; a partial month is named with its days). The research slices (B 14.09 – 13.10, A 14.10 – 13.11, C 14.11 – 18.12.2026) are
//! joined here and re-cut by the calendar. Input: the run groups of the former `alpha-wick equity --fills-part <label>` (the command left in TK-1128) (`equity.json`, `fills-<cell>.tsv`, `episodes-<cell>.tsv` of the shown part); no walk, no tape.
//!
//! Definitions (all measured on the stored rows; nothing is fitted):
//! * a POSITION belongs to the month of its exit (`t_close`): its net $ is realised there; the day range of a month is the part of the calendar month inside the union of the run groups' `[ms0, ms1)`;
//! * deposit = ONE fixed number for every row: the PEAK open notional of the whole run (the most $ of lots open at one instant over all its days, every lot `pos_usd x mult`, from the entry print to the exit print), no leverage, or `--deposit`; the month's own peak is an extra column;
//! * month % = net $ / the fixed deposit; DD = the largest fall of the REALISED equity (positions in exit order, the month's start = 0, exits of one second together) in $ and in % of the same deposit; the mark-to-market
//!   drawdown is not here (the 1-s marks are stored per coin, not per month);
//! * Sharpe = mean / sample standard deviation of the DAILY net $ (UTC day of the exit, every day of the month, zero days included) x sqrt(365), none when the deviation is 0 (the definition of `equity`);
//! * перехай (`perehai`) = the most days between a daily-close P&L high and the next one (the month's start is the first high at 0; an open stretch to the month's end counts and is flagged);
//! * WR = positions with net $ > 0 / positions; losses in a row = the longest run of positions with net $ < 0 in exit order;
//! * add-on depth = the most lots of ONE coin open at one instant in the month (1 = the first lot only; the same lots as the leverage on the first lot).

use super::num::{f64_from_i64, f64_from_usize, i64_from_f64};
use anyhow::anyhow;
use anyhow::bail;
use anyhow::Context as _;
use anyhow::Result;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

pub const DAY_MS: i64 = 86_400_000;

/// One closed position (a row of `episodes-<cell>.tsv`).
#[derive(Clone, Debug)]
pub struct Pos {
    pub sym: String,
    pub t_close: i64,
    pub usd: f64,
}

/// One lot (a row of `fills-<cell>.tsv`): the notional in $ from the entry print to the exit print.
#[derive(Clone, Debug)]
pub struct Lot {
    pub sym: String,
    pub t_in: i64,
    pub t_out: i64,
    pub size: f64,
}

/// A day range `[lo, hi)` in epoch days and its name.
#[derive(Clone, Debug)]
pub struct Span {
    pub key: String,
    pub name: String,
    pub lo: i64,
    pub hi: i64,
}

/// The numbers of one span.
#[derive(Clone, Debug, Default)]
pub struct Row {
    pub key: String,
    pub name: String,
    pub days: i64,
    pub positions: usize,
    pub coins: usize,
    pub usd: f64,
    /// the deposit the % columns are taken on: ONE fixed number for all rows (the run's peak open notional unless given)
    pub deposit: f64,
    /// the month's own peak open notional (an extra column)
    pub peak: f64,
    pub pct: f64,
    pub dd_usd: f64,
    pub dd_pct: f64,
    pub wr: f64,
    pub sharpe: f64,
    pub loss_run: usize,
    pub max_lots: f64,
    pub max_lots_sym: String,
    pub perehai: i64,
    pub perehai_open: bool,
    pub best: f64,
    pub worst: f64,
    pub n_win: usize,
    pub usd_win: f64,
    pub n_loss: usize,
    pub usd_loss: f64,
    pub avg_win: f64,
    pub avg_loss: f64,
    pub rr: f64,
    pub best_coin: String,
    /// the month's net without its best coin / without its three best coins, $ and % of the deposit
    pub no_best: f64,
    pub no_best_pct: f64,
    pub no_top3: f64,
    pub no_top3_pct: f64,
}

/// `(year, month, day)` of an epoch day (proleptic Gregorian, H. Hinnant's `civil_from_days`).
pub fn civil_from_days(d: i64) -> (i64, i64, i64) {
    let z = d + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dd = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, dd)
}

/// The epoch day of `(year, month, day)`.
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

fn month_name(m: i64) -> &'static str {
    usize::try_from(m - 1)
        .ok()
        .and_then(|i| MONTHS.get(i))
        .copied()
        .unwrap_or("?")
}

/// The calendar months inside `[lo, hi)` (epoch days): a month cut by the range is named with its days (`November 14–30`).
pub fn calendar_spans(lo: i64, hi: i64) -> Vec<Span> {
    let mut out = Vec::new();
    if hi <= lo {
        return out;
    }
    let (mut y, mut m, _) = civil_from_days(lo);
    loop {
        let first = days_from_civil(y, m, 1);
        let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
        let next = days_from_civil(ny, nm, 1);
        if first >= hi {
            break;
        }
        let (a, b) = (first.max(lo), next.min(hi));
        if a < b {
            let whole = a == first && b == next;
            let name = if whole {
                format!("{} {y}", month_name(m))
            } else {
                let (_, _, d0) = civil_from_days(a);
                let (_, _, d1) = civil_from_days(b - 1);
                format!("{} {d0}–{d1} {y}", month_name(m))
            };
            out.push(Span {
                key: format!("{y:04}-{m:02}"),
                name,
                lo: a,
                hi: b,
            });
        }
        (y, m) = (ny, nm);
    }
    out
}

/// The peak of the sum of the open lots' notional over `[t_lo, t_hi)`, for the lots of `lots` (exits before entries at one ms).
pub fn peak_open(lots: &[&Lot], t_lo: i64, t_hi: i64) -> f64 {
    let mut level = 0.0f64;
    let mut ev: Vec<(i64, f64)> = Vec::new();
    for l in lots {
        if l.t_out <= t_lo || l.t_in >= t_hi || l.t_out <= l.t_in {
            continue;
        }
        if l.t_in <= t_lo {
            level += l.size;
        } else {
            ev.push((l.t_in, l.size));
        }
        if l.t_out < t_hi {
            ev.push((l.t_out, -l.size));
        }
    }
    ev.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut peak = level;
    for (_, d) in ev {
        level += d;
        peak = peak.max(level);
    }
    peak
}

/// The numbers of one span over all positions and lots (the positions of the span are the ones that exit inside it).
pub fn span_row(sp: &Span, pos: &[Pos], lots: &[Lot], deposit: Option<f64>) -> Row {
    let (t_lo, t_hi) = (sp.lo * DAY_MS, sp.hi * DAY_MS);
    let n_days = usize::try_from(sp.hi - sp.lo).unwrap_or(0);
    let mut mine: Vec<&Pos> = pos
        .iter()
        .filter(|p| p.t_close >= t_lo && p.t_close < t_hi)
        .collect();
    mine.sort_by_key(|p| p.t_close);
    let mut r = Row {
        key: sp.key.clone(),
        name: sp.name.clone(),
        days: sp.hi - sp.lo,
        positions: mine.len(),
        sharpe: f64::NAN,
        rr: f64::NAN,
        ..Row::default()
    };
    let mut daily = vec![0.0f64; n_days];
    let mut coins: BTreeSet<&str> = BTreeSet::new();
    let mut by_coin: BTreeMap<&str, f64> = BTreeMap::new();
    let (mut eq, mut peak, mut dd) = (0.0f64, 0.0f64, 0.0f64);
    let (mut wins, mut run) = (0usize, 0usize);
    for (i, p) in mine.iter().enumerate() {
        coins.insert(p.sym.as_str());
        r.usd += p.usd;
        *by_coin.entry(p.sym.as_str()).or_insert(0.0) += p.usd;
        r.best = if i == 0 { p.usd } else { r.best.max(p.usd) };
        r.worst = if i == 0 { p.usd } else { r.worst.min(p.usd) };
        if p.usd > 0.0 {
            wins += 1;
            r.usd_win += p.usd;
        }
        if p.usd < 0.0 {
            r.n_loss += 1;
            r.usd_loss += p.usd;
            run += 1;
            r.loss_run = r.loss_run.max(run);
        } else {
            run = 0;
        }
        if let Some(slot) = usize::try_from(p.t_close.div_euclid(DAY_MS) - sp.lo)
            .ok()
            .and_then(|k| daily.get_mut(k))
        {
            *slot += p.usd;
        }
        eq += p.usd;
        // exits of one second are applied together before the fall is measured
        let same_second = mine
            .get(i + 1)
            .is_some_and(|q| q.t_close.div_euclid(1000) == p.t_close.div_euclid(1000));
        if !same_second {
            peak = peak.max(eq);
            dd = dd.max(peak - eq);
        }
    }
    r.coins = coins.len();
    r.n_win = wins;
    if wins > 0 {
        r.avg_win = r.usd_win / f64_from_usize(wins);
    }
    if r.n_loss > 0 {
        r.avg_loss = r.usd_loss / f64_from_usize(r.n_loss);
    }
    if r.avg_loss < 0.0 {
        r.rr = r.avg_win / -r.avg_loss;
    }
    let mut nets: Vec<(&str, f64)> = by_coin.into_iter().collect();
    nets.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    r.best_coin = nets.first().map(|c| c.0.to_string()).unwrap_or_default();
    r.no_best = r.usd - nets.first().map_or(0.0, |c| c.1);
    r.no_top3 = r.usd - nets.iter().take(3).map(|c| c.1).sum::<f64>();
    r.dd_usd = dd;
    if !mine.is_empty() {
        r.wr = 100.0 * f64_from_usize(wins) / f64_from_usize(mine.len());
    }
    // the deposit and the add-on depth: the lots open at one instant, over the span's days
    let all: Vec<&Lot> = lots.iter().collect();
    r.peak = peak_open(&all, t_lo, t_hi);
    r.deposit = deposit.unwrap_or(r.peak);
    let mut by_sym: BTreeMap<&str, Vec<&Lot>> = BTreeMap::new();
    for l in lots {
        by_sym.entry(l.sym.as_str()).or_default().push(l);
    }
    let unit = lot_unit(lots);
    let mut best_pk = 0.0f64;
    for (sym, ls) in &by_sym {
        let pk = peak_open(ls, t_lo, t_hi);
        if pk > best_pk {
            best_pk = pk;
            r.max_lots = pk / unit;
            r.max_lots_sym = (*sym).to_string();
        }
    }
    if r.deposit > 0.0 {
        r.pct = 100.0 * r.usd / r.deposit;
        r.dd_pct = 100.0 * r.dd_usd / r.deposit;
        r.no_best_pct = 100.0 * r.no_best / r.deposit;
        r.no_top3_pct = 100.0 * r.no_top3 / r.deposit;
    }
    // Sharpe of the daily $, zero days included
    if n_days > 1 {
        let n = f64_from_usize(n_days);
        let mean = daily.iter().sum::<f64>() / n;
        let var = daily.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0);
        if var > 0.0 {
            r.sharpe = mean / var.sqrt() * 365.0f64.sqrt();
        }
    }
    // перехай: the longest stretch of days from a daily-close high to the next one; the start is the high 0 at day -1
    let (mut cum, mut high, mut at, mut best) = (0.0f64, 0.0f64, -1i64, 0i64);
    for (i, d) in daily.iter().enumerate() {
        cum += d;
        let day = i64::try_from(i).unwrap_or(0);
        if cum > high {
            best = best.max(day - at);
            high = cum;
            at = day;
        }
    }
    let tail = sp.hi - sp.lo - 1 - at;
    r.perehai_open = tail > best;
    r.perehai = best.max(tail);
    r
}

/// The size of one base lot: the smallest notional of the lots (every lot is `pos_usd x mult`, the base lot is `mult` 1).
fn lot_unit(lots: &[Lot]) -> f64 {
    let m = lots
        .iter()
        .map(|l| l.size)
        .filter(|s| *s > 0.0)
        .fold(f64::INFINITY, f64::min);
    if m.is_finite() {
        m
    } else {
        1.0
    }
}

fn read_tsv(path: &Path) -> Result<(Vec<String>, Vec<Vec<String>>)> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty());
    let head: Vec<String> = lines
        .next()
        .ok_or_else(|| anyhow!("{} is empty", path.display()))?
        .split('\t')
        .map(str::to_string)
        .collect();
    let rows = lines
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect();
    Ok((head, rows))
}

fn col(head: &[String], name: &str, path: &Path) -> Result<usize> {
    head.iter()
        .position(|h| h == name)
        .ok_or_else(|| anyhow!("{}: no column {name}", path.display()))
}

fn cell(row: &[String], i: usize) -> &str {
    row.get(i).map_or("", String::as_str)
}

fn num(row: &[String], i: usize, what: &str) -> Result<f64> {
    cell(row, i)
        .parse::<f64>()
        .with_context(|| format!("{what} {:?}", cell(row, i)))
}

/// A run group: the positions and lots of one `equity` output directory and its `[ms0, ms1)`.
pub struct Group {
    pub label: String,
    pub ms0: i64,
    pub ms1: i64,
    pub pos: Vec<Pos>,
    pub lots: Vec<Lot>,
}

pub fn read_group(label: &str, dir: &Path, cell_name: &str) -> Result<Group> {
    let doc: Value = serde_json::from_slice(
        &fs::read(dir.join("equity.json")).with_context(|| format!("{label}: equity.json"))?,
    )?;
    let ms = |k: &str| -> Result<i64> {
        let v = doc
            .get(k)
            .and_then(Value::as_f64)
            .ok_or_else(|| anyhow!("{label}: equity.json has no {k}"))?;
        Ok(i64_from_f64(v))
    };
    let pos_usd = doc.get("pos_usd").and_then(Value::as_f64).unwrap_or(500.0);
    let (ms0, ms1) = (ms("ms0")?, ms("ms1")?);
    let ep = dir.join(format!("episodes-{cell_name}.tsv"));
    let (h, rows) = read_tsv(&ep)?;
    let (c_sym, c_close, c_usd) = (
        col(&h, "sym", &ep)?,
        col(&h, "t_close", &ep)?,
        col(&h, "usd", &ep)?,
    );
    let mut pos = Vec::with_capacity(rows.len());
    for r in &rows {
        pos.push(Pos {
            sym: cell(r, c_sym).to_string(),
            t_close: i64_from_f64(num(r, c_close, "t_close")?),
            usd: num(r, c_usd, "usd")?,
        });
    }
    let fp = dir.join(format!("fills-{cell_name}.tsv"));
    let (h, rows) = read_tsv(&fp)?;
    let (c_sym, c_in, c_out, c_mult) = (
        col(&h, "sym", &fp)?,
        col(&h, "t_in", &fp)?,
        col(&h, "t_out", &fp)?,
        col(&h, "mult", &fp)?,
    );
    let mut lots = Vec::with_capacity(rows.len());
    for r in &rows {
        lots.push(Lot {
            sym: cell(r, c_sym).to_string(),
            t_in: i64_from_f64(num(r, c_in, "t_in")?),
            t_out: i64_from_f64(num(r, c_out, "t_out")?),
            size: pos_usd * num(r, c_mult, "mult")?,
        });
    }
    Ok(Group {
        label: label.to_string(),
        ms0,
        ms1,
        pos,
        lots,
    })
}

fn fmt_f(x: f64, d: usize) -> String {
    if x.is_nan() {
        "none".to_string()
    } else {
        format!("{x:.d$}")
    }
}

/// The row's net per 30 days in % of the deposit, `100 · net · 30 / days / deposit`: a partial month (December 1–18) on the same footing as a full one; equal to `pct` at 30 days (owner: «МЕСЯЦ а не рандомный набор дат или не 30 ДНЕЙ»).
pub fn pct_per30(r: &Row) -> f64 {
    if r.days <= 0 || r.deposit <= 0.0 {
        f64::NAN
    } else {
        100.0 * r.usd * 30.0 / (f64_from_i64(r.days) * r.deposit)
    }
}

/// The tables as Markdown (every number is measured on the stored rows) and as TSV; the Markdown ends with the line «months >= 3 % of deposit».
pub fn render(rows: &[Row]) -> (String, String) {
    let mut md = String::from(
        "| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    let mut md2 = String::from(
        "| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |\n|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    let mut tsv = String::from("key\tmonth\tdays\tdeposit_usd\tpeak_usd\tpct\tusd\tdd_usd\tdd_pct\twr\tsharpe\tloss_run\tpositions\tcoins\tmax_lots\tmax_lots_sym\tperehai\tperehai_open\tbest\tworst\tn_win\tusd_win\tn_loss\tusd_loss\tavg_win\tavg_loss\trr\tno_best\tno_best_pct\tno_top3\tno_top3_pct\tbest_coin\tpct30\n");
    for r in rows {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {}% | {}% | {} | {} | {}% | {} | {} | {} | {} | {} | ×{} ({}) | {}{} |\n",
            r.name,
            r.days,
            fmt_f(r.deposit, 0),
            fmt_f(r.peak, 0),
            fmt_f(r.pct, 2),
            fmt_f(pct_per30(r), 2),
            fmt_f(r.usd, 2),
            fmt_f(r.dd_usd, 2),
            fmt_f(r.dd_pct, 2),
            fmt_f(r.wr, 1),
            fmt_f(r.sharpe, 2),
            r.loss_run,
            r.positions,
            r.coins,
            fmt_f(r.max_lots, 0),
            r.max_lots_sym,
            r.perehai,
            if r.perehai_open { " (open at the end)" } else { "" },
        ));
        md2.push_str(&format!(
            "| {} | {} | {} | {}, {} | {}, {} | {} | {} | {} | {} ({}%) | {} ({}%) | {} |\n",
            r.name,
            fmt_f(r.best, 2),
            fmt_f(r.worst, 2),
            r.n_win,
            fmt_f(r.usd_win, 2),
            r.n_loss,
            fmt_f(r.usd_loss, 2),
            fmt_f(r.avg_win, 2),
            fmt_f(r.avg_loss, 2),
            fmt_f(r.rr, 2),
            fmt_f(r.no_best, 2),
            fmt_f(r.no_best_pct, 2),
            fmt_f(r.no_top3, 2),
            fmt_f(r.no_top3_pct, 2),
            r.best_coin,
        ));
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{:.0}\t{:.0}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.2}\t{}\t{}\t{}\t{}\t{:.0}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{}\t{:.4}\t{}\t{:.4}\t{:.4}\t{:.4}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{}\t{}\n",
            r.key,
            r.name,
            r.days,
            r.deposit,
            r.peak,
            r.pct,
            r.usd,
            r.dd_usd,
            r.dd_pct,
            r.wr,
            fmt_f(r.sharpe, 4),
            r.loss_run,
            r.positions,
            r.coins,
            r.max_lots,
            r.max_lots_sym,
            r.perehai,
            u8::from(r.perehai_open),
            r.best,
            r.worst,
            r.n_win,
            r.usd_win,
            r.n_loss,
            r.usd_loss,
            r.avg_win,
            r.avg_loss,
            fmt_f(r.rr, 4),
            r.no_best,
            r.no_best_pct,
            r.no_top3,
            r.no_top3_pct,
            r.best_coin,
            fmt_f(pct_per30(r), 4),
        ));
    }
    let cal: Vec<&Row> = rows.iter().filter(|r| r.key != "all").collect();
    let hit = cal.iter().filter(|r| r.pct >= 3.0).count();
    md.push('\n');
    md.push_str(&md2);
    md.push_str(&format!(
        "\nmonths ≥ 3 % of deposit: {hit} of {}\n",
        cal.len()
    ));
    (md, tsv)
}

/// The former `alpha-wick calmonth --group LABEL=DIR ... --cell <cell> --out DIR` (the command left in TK-1128).
pub fn run(
    groups: &[(String, PathBuf)],
    cell_name: &str,
    out: &Path,
    deposit: Option<f64>,
) -> Result<()> {
    if groups.is_empty() {
        bail!("calmonth: no --group");
    }
    let mut gs = Vec::new();
    for (label, dir) in groups {
        gs.push(read_group(label, dir, cell_name)?);
    }
    // the days of a group: its `[ms0, ms1)` and every day a position of it exits (a window that opens before `ms0` keeps its fills, so one position of B exits on 13.09)
    let mut covered: BTreeSet<i64> = BTreeSet::new();
    for g in &gs {
        let first = g.pos.iter().map(|p| p.t_close.div_euclid(DAY_MS)).min();
        let last = g.pos.iter().map(|p| p.t_close.div_euclid(DAY_MS)).max();
        let d0 = g.ms0.div_euclid(DAY_MS).min(first.unwrap_or(i64::MAX));
        let d1 = g
            .ms1
            .div_euclid(DAY_MS)
            .max(last.map_or(i64::MIN, |d| d + 1));
        for d in d0..d1 {
            covered.insert(d);
        }
    }
    let (Some(&lo), Some(&last_day)) = (covered.first(), covered.last()) else {
        bail!("calmonth: the groups cover no day");
    };
    let hi = last_day + 1;
    // the groups must tile the range: no day inside it is missing
    let missing: Vec<i64> = (lo..hi).filter(|d| !covered.contains(d)).collect();
    if !missing.is_empty() {
        bail!(
            "calmonth: {} days of {}..{} are in no group (first {})",
            missing.len(),
            lo,
            hi,
            missing.first().copied().unwrap_or(0)
        );
    }
    let pos: Vec<Pos> = gs.iter().flat_map(|g| g.pos.iter().cloned()).collect();
    let lots: Vec<Lot> = gs.iter().flat_map(|g| g.lots.iter().cloned()).collect();
    // ONE deposit for every row: the run's peak open notional over all its days, unless it is given
    let all_lots: Vec<&Lot> = lots.iter().collect();
    let dep = deposit.unwrap_or_else(|| peak_open(&all_lots, lo * DAY_MS, hi * DAY_MS));
    let mut rows: Vec<Row> = calendar_spans(lo, hi)
        .iter()
        .map(|s| span_row(s, &pos, &lots, Some(dep)))
        .collect();
    let all = Span {
        key: "all".into(),
        name: "all days".into(),
        lo,
        hi,
    };
    rows.push(span_row(&all, &pos, &lots, Some(dep)));
    let in_range = pos
        .iter()
        .filter(|p| p.t_close >= lo * DAY_MS && p.t_close < hi * DAY_MS)
        .count();
    let (md, tsv) = render(&rows);
    fs::create_dir_all(out)?;
    let mut head = String::new();
    for g in &gs {
        head.push_str(&format!(
            "- group {}: {} .. {} (exclusive), {} positions, {} lots\n",
            g.label,
            civil_text(g.ms0.div_euclid(DAY_MS)),
            civil_text(g.ms1.div_euclid(DAY_MS)),
            g.pos.len(),
            g.lots.len()
        ));
    }
    head.push_str(&format!(
        "- positions {}, of which exit inside the days of the table {}; Σ net $ of all positions {:.4}, Σ net $ of the `all days` row {:.4}\n",
        pos.len(),
        in_range,
        pos.iter().map(|p| p.usd).sum::<f64>(),
        rows.last().map_or(0.0, |r| r.usd)
    ));
    fs::write(out.join("calmonth.md"), format!("{head}\n{md}"))?;
    fs::write(out.join("calmonth.tsv"), tsv)?;
    println!(
        "{{\"stage\":\"calmonth\",\"groups\":{},\"rows\":{},\"positions\":{},\"in_range\":{in_range},\"lots\":{},\"first_day\":{lo},\"last_day_excl\":{hi}}}",
        gs.len(),
        rows.len(),
        pos.len(),
        lots.len()
    );
    Ok(())
}

fn civil_text(d: i64) -> String {
    let (y, m, dd) = civil_from_days(d);
    format!("{y:04}-{m:02}-{dd:02}")
}
