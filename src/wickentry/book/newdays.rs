//! `book new-days` (TK-1125, `kb/task/TK-1125/new-days-freeze.md`): the look at a stretch of days given as arguments. § 5 counts (`--stage
//! counts`, no $), then § 3's three words in their order, the owner's full set of every cell named and the rows of § 4 that need only the
//! stored lots. Lots, prices, the charge of an exit without a book and the deposit are `book recheck`'s. The one date built in is the
//! lock: days outside the seen ones are read only with `--opened`, the file `run.sh` writes after the owner's page passed.
//!
//! Owner: «пока не надо делать форвард на другие месяцы. я еще почти не видел сделки мне надо провалидировать вообще то что у нас есть»

use anyhow::{ensure, Context, Result};
use chrono::{Datelike, NaiveDate};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use super::{
    drawdown_of, float, grant, load_pooled, load_priced, mean, num, quantile, read_days, resample,
    tsv, Lot, Pool, DAY_MS, DEPOSIT, GRIDS, R_USD,
};
use crate::wickentry::blowlist::Detector;
use crate::wickentry::blowmoney::{eaten, money, read_books, Books};
use crate::wickentry::book::meta::calm::blew;
use crate::wickentry::book::risktables::follow::rings::elsewhere::newlist::reinvest;
use crate::wickentry::tape::CoinTape;
use crate::wickentry::whoblow::Tape;
use crate::wickwalk::num::{f64_from_i64, i64_from_f64};

/// GMT+4: a trade's day and month of the full set are by its exit on the owner's clock, as `book flight` has them.
const GMT4: i64 = 4 * 3_600_000;
/// The price step of the day before over the entry price under this: the fine step.
const FINE: f64 = 0.0001;
/// The book before a blow is asked this long before the blow's print.
pub const BOOK_LAG_MS: i64 = 1_000;
/// § 3: a move of 4 % from 600 s to 1.5 s before the blow makes it a repeated one.
const MOVE_4: f64 = 4.0;
const REPEAT_FROM_MS: i64 = 600_000;
const REPEAT_TO_MS: i64 = 1_500;
/// § 3 word 2 and § 4: $ within 2 % on the eaten side; § 5: $ taken by the blow.
const DEEP: [f64; 3] = [100_000.0, 50_000.0, 200_000.0];
const TAKEN: f64 = 413_000.0;
/// § 5: the bounds.
const BLOWS_APART: f64 = 0.01;
const NO_WALK_STOP: f64 = 0.15;
const NO_BOOK_SWITCH: f64 = 0.15;
const KIND_FLOOR: f64 = 100.0;
/// § 4, the volume ceiling: the day before's turnover, $; and the fills soon after the print the move is seen at.
const VOL_HIGH: f64 = 850e6;
const VOL_LOW: f64 = 70e6;
const EARLY_MS: i64 = 1_000;
/// The blow of the live cell: 5 % within 1 s.
const BLOW: f64 = 0.05;
const BLOW_WIN: &[i64] = &[1_000];
const OUT: &str = "LYNUSDT";

#[derive(clap::Args, Debug)]
pub struct Args {
    /// the grids' run directories (`fills.tsv`, `blow-orders.tsv`, `rr-lots.tsv`, `cells.tsv`)
    #[arg(long = "run", num_args = 1.., required = true)]
    pub runs: Vec<PathBuf>,
    #[arg(long)]
    pub walk: PathBuf,
    /// `days.tsv` of `blow-list`
    #[arg(long)]
    pub days: PathBuf,
    /// `sym <tab> day <tab> step` of the day before (`ctx-db/*/ticks.tsv`)
    #[arg(long, num_args = 1.., required = true)]
    pub ticks: Vec<PathBuf>,
    /// the answers of `book quotes` at 1 s before every blow of the base cell
    #[arg(long)]
    pub books: PathBuf,
    #[arg(long, default_value = crate::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    /// first and last day, UTC, `YYYY-MM-DD`
    #[arg(long)]
    pub from: NaiveDate,
    #[arg(long)]
    pub to: NaiveDate,
    /// the live cell
    #[arg(long, default_value_t = 1504)]
    pub cell: u32,
    /// `counts` (§ 5, no $) or `read`
    #[arg(long, value_parser = ["counts", "read"])]
    pub stage: String,
    /// the share of blows with the last print outside the vendor's best bid / ask on the seen days (`outside_share` of their counts)
    #[arg(long)]
    pub outside_seen: Option<f64>,
    /// run directories of a stored cell whose walked lots join the live cell's in the charge of an exit without a book (the stored
    /// reading of the seen days pooled the list's cell 504 there); left out on any other days
    #[arg(long, num_args = 1.., requires = "charge_walk")]
    pub charge_run: Vec<PathBuf>,
    #[arg(long, requires = "charge_cell")]
    pub charge_walk: Option<PathBuf>,
    #[arg(long, requires = "charge_run")]
    pub charge_cell: Option<u32>,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 4000)]
    pub draws: usize,
    #[arg(long, default_value_t = 1)]
    pub seed: u64,
    #[arg(long, default_value_t = 6)]
    pub threads: usize,
    /// the file `run.sh` writes after the owner's page passed: its one line is «<from> <to>»; needed outside the seen days
    #[arg(long)]
    pub opened: Option<PathBuf>,
    /// the words are printed as rows: every reading beside the one of § 2 (§ 4)
    #[arg(long)]
    pub rows: bool,
    /// one row a lot of the live cell, for `book warm-diff`
    #[arg(long)]
    pub dump_lots: Option<PathBuf>,
    /// `book warm --broken`: the blows whose book stands on a warm-up with a break of the update numbers
    #[arg(long)]
    pub broken: Option<PathBuf>,
}

/// The seen days: 1 October - 18 December 2026.
const SEEN: [(i32, u32, u32); 2] = [(2026, 10, 1), (2026, 12, 18)];

/// Refuses days outside the seen ones without the opening of the same two dates.
pub fn locked(from: NaiveDate, to: NaiveDate, opened: Option<&Path>) -> Result<()> {
    let [a, b] = SEEN.map(|(y, m, d)| NaiveDate::from_ymd_opt(y, m, d));
    if a.is_some_and(|a| from >= a) && b.is_some_and(|b| to <= b) {
        return Ok(());
    }
    let text = opened
        .map(std::fs::read_to_string)
        .transpose()
        .context("--opened")?;
    ensure!(
        text.is_some_and(|t| t.trim() == format!("{from} {to}")),
        "REFUSED: {from} .. {to} leaves the seen days and is not opened (--opened)"
    );
    Ok(())
}

fn day_of_date(d: NaiveDate) -> i64 {
    i64::from(d.num_days_from_ce()) - 719_163
}

/// One blow of the live cell: coin, our side, the blow's print.
type BlowKey = (String, i8, i64);

/// What the tape and the book say of one blow.
#[derive(Clone, Copy, Debug, Default)]
struct Mark {
    repeated: bool,
    /// $ within 2 % on the eaten side; NaN = no book before the blow
    near: f64,
    /// $ taken by the blow's own side
    taken: f64,
    /// the last print at the book's moment (at most 1 s before it) against the book's bid / ask; `None` = no book or no print
    outside: Option<bool>,
}

/// The extremes of the cell's blows, from `blow-orders.tsv`, every order (filled or not), one row a blow.
fn blows_of(runs: &[PathBuf], cell: u32, first: i64, last: i64) -> Result<BTreeMap<BlowKey, f64>> {
    let mut out = BTreeMap::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("blow-orders.tsv"))?;
        let at = tsv::places(&head, ["cell", "coin", "sd", "t_blow_ms", "extreme"])?;
        for line in lines {
            let line = line?;
            let [c, coin, sd, t, ext] = tsv::fields(&line, &at)?;
            let t: i64 = tsv::parse(t)?;
            let day = t.div_euclid(DAY_MS);
            if tsv::parse::<u32>(c)? != cell || coin == OUT || day < first || day > last {
                continue;
            }
            out.entry((coin.to_string(), tsv::parse(sd)?, t))
                .or_insert(tsv::parse(ext)?);
        }
    }
    Ok(out)
}

/// § 3 word 3: whether the blow of `t0` is a repeated one - a move of 4 % from 600 s to 1.5 s before it (`t` ms, `p` e8).
pub fn repeated(t: &[i64], p: &[i64], t0: i64) -> bool {
    blew(t, p, t0 - REPEAT_FROM_MS, t0 - REPEAT_TO_MS, MOVE_4)
}

/// The marks of one coin's blows, off one tape.
fn coin_marks(
    root: &Path,
    coin: &str,
    last: i64,
    blows: &[(&BlowKey, f64)],
    books: &Books,
) -> Vec<(BlowKey, Mark)> {
    let mut tape = CoinTape::with_last_day(root, coin, last);
    blows
        .iter()
        .map(|&(k, ext)| {
            let (sd, t0) = (i64::from(k.1), k.2);
            let a = t0 - REPEAT_FROM_MS - 100_000;
            let (s, usd, bm) = tape.slice_usd_bm(a, t0 + 120_000, a);
            let q: Vec<i64> = usd
                .iter()
                .zip(&s.pe8)
                .map(|(&v, &p)| i64_from_f64((v / (f64_from_i64(p) / 1e8) * 1e6).round()))
                .collect();
            let tp = Tape {
                t: &s.t,
                p: &s.pe8,
                q: &q,
                bm: &bm,
            };
            let asked = t0 - BOOK_LAG_MS;
            let book = books.get(&(coin.to_string(), asked));
            let e = eaten(sd, ext, book);
            let n = s.t.partition_point(|&x| x <= asked);
            let outside = book.filter(|_| e.status == "ok").and_then(|b| {
                let i = n.checked_sub(1)?;
                let (&at, &p) = (s.t.get(i)?, s.pe8.get(i)?);
                let p = f64_from_i64(p) / 1e8;
                (at >= asked - BOOK_LAG_MS)
                    .then_some(p < b.bid * (1.0 - 1e-9) || p > b.ask * (1.0 + 1e-9))
            });
            let m = money(&tp, sd, t0, i64_from_f64((ext * 1e8).round()));
            let mark = Mark {
                repeated: repeated(&s.t, &s.pe8, t0),
                near: e.near_usd,
                taken: m.own_usd,
                outside,
            };
            (k.clone(), mark)
        })
        .collect()
}

/// `f` over `n` items on `threads` threads, the answers in any order.
fn pool<T: Send>(n: usize, threads: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let out = Mutex::new(Vec::with_capacity(n));
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                let x = f(i);
                if let Ok(mut v) = out.lock() {
                    v.push(x);
                }
            });
        }
    });
    out.into_inner().unwrap_or_default()
}

/// The blows of 5 % of one coin's raw prints over the days it has, one a minute and side.
fn raw_blows(root: &Path, coin: &str, days: &BTreeSet<i64>, last: i64) -> usize {
    let mut tape = CoinTape::with_last_day(root, coin, last);
    let mut det = Detector::new(BLOW, BLOW_WIN);
    let (mut rows, mut moved) = (Vec::new(), Vec::new());
    let mut before = None;
    for &d in days {
        if before.is_some_and(|b| b != d - 1) {
            det.gap();
        }
        before = Some(d);
        let (lo, hi) = (d * DAY_MS, (d + 1) * DAY_MS);
        let (s, _, _) = tape.slice_usd_bm(lo, hi, lo);
        let from = s.t.partition_point(|&x| x < lo);
        let to = s.t.partition_point(|&x| x < hi);
        let t = s.t.get(from..to).unwrap_or(&[]);
        let p: Vec<f64> = s
            .pe8
            .get(from..to)
            .unwrap_or(&[])
            .iter()
            .map(|&p| f64_from_i64(p) / 1e8)
            .collect();
        det.day(t, &p, hi, lo, &mut rows, &mut moved);
        moved.clear();
    }
    rows.len()
}

/// (coin) -> its days of the range that have a tape.
fn coin_days(path: &Path, first: i64, last: i64) -> Result<BTreeMap<String, BTreeSet<i64>>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["sym", "day"])?;
    let mut out: BTreeMap<String, BTreeSet<i64>> = BTreeMap::new();
    for line in lines {
        let line = line?;
        let [sym, day] = tsv::fields(&line, &at)?;
        let day: i64 = tsv::parse(day)?;
        if sym != OUT && day >= first && day <= last {
            out.entry(sym.to_string()).or_default().insert(day);
        }
    }
    Ok(out)
}

fn read_ticks(paths: &[PathBuf]) -> Result<HashMap<(String, i64), f64>> {
    let mut out = HashMap::new();
    for path in paths {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        for line in text.lines() {
            let mut f = line.split('\t');
            if let (Some(sym), Some(day), Some(step)) = (f.next(), f.next(), f.next()) {
                out.insert((sym.to_string(), tsv::parse(day)?), tsv::parse(step)?);
            }
        }
    }
    Ok(out)
}

/// A lot's key in `fills.tsv`: cell, grid, coin, side, fill.
type FillKey = (u32, u32, String, i8, i64);

/// (MFE, MAE) of every lot, %.
fn excursions(runs: &[PathBuf]) -> Result<HashMap<FillKey, (f64, f64)>> {
    let mut out = HashMap::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("fills.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell", "phase", "coin", "sd", "t_in_ms", "mfe_bps", "mae_bps",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [cell, phase, coin, sd, t, mfe, mae] = tsv::fields(&line, &at)?;
            out.insert(
                (
                    tsv::parse(cell)?,
                    tsv::parse(phase)?,
                    coin.to_string(),
                    tsv::parse(sd)?,
                    tsv::parse(t)?,
                ),
                (
                    tsv::parse::<f64>(mfe)? / 100.0,
                    tsv::parse::<f64>(mae)? / 100.0,
                ),
            );
        }
    }
    Ok(out)
}

/// What a lot is beside its money.
struct Item {
    lot: Lot,
    fine: bool,
    mark: Mark,
    mfe: f64,
    mae: f64,
    /// the book before its blow stands on a warm-up with a break
    broke: bool,
}

struct Span {
    first: i64,
    days: usize,
    draws: usize,
    seed: u64,
}

impl Span {
    /// The last ms of the range by the months' clock: the last day less the 4 hours of GMT+4.
    fn end(&self) -> i64 {
        (self.first + i64::try_from(self.days).unwrap_or(0)) * DAY_MS - GMT4 - 1
    }

    /// The block of `len` days of a fill, counted from the first day.
    fn block(&self, t_in: i64, len: usize) -> usize {
        let d = usize::try_from(t_in.div_euclid(DAY_MS) - self.first).unwrap_or(0);
        d.min(self.days - 1) / len
    }

    fn blocks<'a>(
        &self,
        v: impl IntoIterator<Item = &'a Item>,
        len: usize,
        f: impl Fn(&Item) -> f64,
    ) -> Vec<f64> {
        let mut out = vec![0.0; self.days.div_ceil(len)];
        for x in v {
            if let Some(s) = out.get_mut(self.block(x.lot.t_in, len)) {
                *s += f(x);
            }
        }
        out
    }

    fn band(&self, blocks: &[f64]) -> (f64, f64) {
        let mut s = resample(blocks, self.draws, self.seed);
        s.sort_by(f64::total_cmp);
        (quantile(&s, 25), quantile(&s, 975))
    }

    /// Mean R of `a` less mean R of `b` and its band: the same draw of 3-day blocks for both sums and both counts.
    fn diff(&self, a: &[&Item], b: &[&Item]) -> (f64, f64, f64) {
        let draw = |v: &[&Item], count: bool| {
            let blocks = self.blocks(v.iter().copied(), 3, |x| {
                if count {
                    1.0
                } else {
                    x.lot.usd() / R_USD
                }
            });
            resample(&blocks, self.draws, self.seed)
        };
        let (ra, na, rb, nb) = (draw(a, false), draw(a, true), draw(b, false), draw(b, true));
        let mut d: Vec<f64> = ra
            .iter()
            .zip(&na)
            .zip(rb.iter().zip(&nb))
            .filter(|((_, &n), (_, &m))| n > 0.0 && m > 0.0)
            .map(|((r, n), (s, m))| r / n - s / m)
            .collect();
        d.sort_by(f64::total_cmp);
        let r = |v: &[&Item]| mean(&v.iter().map(|x| x.lot.usd() / R_USD).collect::<Vec<_>>());
        (r(a) - r(b), quantile(&d, 25), quantile(&d, 975))
    }
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let at = |k: usize| v.get(k).copied().unwrap_or(f64::NAN);
    if n % 2 == 1 {
        at(n / 2)
    } else {
        at((n / 2).saturating_sub(1)).midpoint(at(n / 2))
    }
}

fn month_of(t: i64) -> u32 {
    chrono::DateTime::from_timestamp_millis(t + GMT4).map_or(0, |d| {
        u32::try_from(d.year()).unwrap_or(0) * 100 + d.month()
    })
}

/// The lots one 500 $ deposit a grid takes, out of `v`.
fn deposit<'a>(v: &[&'a Item]) -> Vec<&'a Item> {
    let lots: Vec<&Lot> = v.iter().map(|x| &x.lot).collect();
    let taken: BTreeSet<*const Lot> = grant(&lots).into_iter().map(std::ptr::from_ref).collect();
    v.iter()
        .filter(|x| taken.contains(&std::ptr::from_ref(&x.lot)))
        .copied()
        .collect()
}

const FULL: &str = "cell\tset\tside\tusd\tlo\thi\tpct_of_500\treinvest_usd\treinvest_dd_pct\ttrades\tusd_trade\tr_trade\twon\tmean_win_usd\tmean_loss_usd\twin_loss\tprofit_factor\tlosses_over_wins\tdd\tdd_pct\tsharpe\tworst_usd\tloss_row\tmfe_pct_median\tmae_pct_median\tweeks_below_zero\tmonths_above_zero\tmonths";

/// The owner's full set of the lots `t` the deposit took: sums are of the four grids / 4, the rest a grid's mean unless said.
fn full_line(span: &Span, head: &str, t: &[&Item]) -> String {
    let usd_of = |x: &Item| x.lot.usd();
    let blocks = span.blocks(t.iter().copied(), 3, |x| usd_of(x) / GRIDS);
    let usd: f64 = blocks.iter().sum();
    let (lo, hi) = span.band(&blocks);
    let mut grids: BTreeMap<u32, Vec<&Item>> = BTreeMap::new();
    for &x in t {
        grids.entry(x.lot.phase).or_default().push(x);
    }
    let (mut ends, mut falls, mut dd, mut sharpes) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut row, mut below) = (0, 0);
    for of in grids.values() {
        let taken: Vec<(i64, i64, f64)> = of
            .iter()
            .map(|x| (x.lot.t_in, x.lot.t_out, usd_of(x)))
            .collect();
        let r = reinvest(&taken, &[]);
        ends.push(r.end - DEPOSIT);
        falls.push(r.drawdown_pct);
        let mut exits: Vec<(i64, f64)> = of.iter().map(|x| (x.lot.t_out, usd_of(x))).collect();
        dd.push(drawdown_of(&mut exits).0);
        let mut daily = vec![0.0f64; span.days];
        let mut run = 0;
        let mut weeks: BTreeMap<i64, f64> = BTreeMap::new();
        for &(t_out, u) in &exits {
            let day = (t_out + GMT4).div_euclid(DAY_MS);
            let d = usize::try_from(day - span.first).unwrap_or(0);
            if let Some(x) = daily.get_mut(d.min(span.days - 1)) {
                *x += u / DEPOSIT;
            }
            run = if u > 0.0 { 0 } else { run + 1 };
            row = row.max(run);
            *weeks.entry((day + 3).div_euclid(7)).or_default() += u;
        }
        let m = mean(&daily);
        let var = daily.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / float(span.days - 1);
        sharpes.push(m / var.sqrt() * 365f64.sqrt());
        below += weeks.values().filter(|&&v| v < 0.0).count();
    }
    let all: Vec<f64> = t.iter().map(|x| usd_of(x)).collect();
    let wins: Vec<f64> = all.iter().copied().filter(|&u| u > 0.0).collect();
    let losses: Vec<f64> = all.iter().copied().filter(|&u| u <= 0.0).collect();
    let (gained, lost) = (wins.iter().sum::<f64>(), losses.iter().sum::<f64>());
    let mut months: BTreeMap<u32, f64> = BTreeMap::new();
    for x in t {
        // § 2a: the evening of the last day after 20:00 UTC is counted to the last month, not to one of its own
        *months
            .entry(month_of(x.lot.t_out.min(span.end())))
            .or_default() += usd_of(x) / GRIDS;
    }
    let trades = float(t.len()) / GRIDS;
    let mut line = head.to_string();
    for v in [
        usd,
        lo,
        hi,
        usd / DEPOSIT * 100.0,
        mean(&ends),
        mean(&falls),
        trades,
        usd / trades,
        usd / trades / R_USD,
        float(wins.len()) / float(all.len()),
        mean(&wins),
        mean(&losses),
        mean(&wins) / -mean(&losses),
        gained / -lost,
        -lost / gained,
        mean(&dd),
        mean(&dd) / DEPOSIT * 100.0,
        mean(&sharpes),
        all.iter().copied().fold(f64::NAN, f64::min),
        float(row),
        median(t.iter().map(|x| x.mfe).collect()),
        median(t.iter().map(|x| x.mae).collect()),
        float(below) / GRIDS,
    ] {
        let _ = write!(line, "\t{}", num(v));
    }
    let above = months.values().filter(|&&v| v > 0.0).count();
    let list: Vec<String> = months
        .iter()
        .map(|(m, v)| format!("{}-{:02}:{v:.1}", m / 100, m % 100))
        .collect();
    let _ = write!(line, "\t{above}/{}\t{}", months.len(), list.join(","));
    line
}

/// One row a lot: what two readings of the same lots are held against each other by (`book warm-diff`).
fn dump(lots: &[&Item]) -> String {
    let mut out =
        String::from("cell\tphase\tcoin\tsd\tt_in\tt_blow\tfine\tunknown\tusd\tbps\tnear\ttaken\n");
    for x in lots {
        let l = &x.lot;
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            l.cell,
            l.phase,
            l.coin,
            l.sd,
            l.t_in,
            l.t_blow,
            u8::from(x.fine),
            u8::from(l.unknown),
            l.usd(),
            l.own_bps,
            x.mark.near,
            x.mark.taken
        );
    }
    out
}

/// `list <tab> coin <tab> ms` of `book warm --broken`: the rows of the blows' list (`moments`).
fn read_broken(path: &Path) -> Result<BTreeSet<(String, i64)>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut out = BTreeSet::new();
    for l in text.lines().skip(1) {
        let mut f = l.split('\t');
        let (Some(list), Some(coin), Some(ms)) = (f.next(), f.next(), f.next()) else {
            anyhow::bail!("{}: not three columns: {l}", path.display());
        };
        if list == "moments" {
            out.insert((coin.to_string(), ms.parse()?));
        }
    }
    Ok(out)
}

/// The answer of one word by its band.
fn answer(lo: f64, hi: f64) -> &'static str {
    if lo > 0.0 {
        "yes"
    } else if hi < 0.0 {
        "the other way"
    } else {
        "not told apart"
    }
}

/// § 3 on the fine step, in order: word 1 is the $ of the lots the deposit took (`book`), words 2 and 3 are R a lot of every lot (`all`),
/// as the seen 0.55 and 0.41 R were counted; a later word is a word only while every one before it is above zero.
fn words(span: &Span, book: &[&Item], all: &[&Item], no_book_share: f64, rows: bool) -> String {
    let mut out = String::from("word\tvalue\tlo\thi\tlots_a_grid_in\tlots_a_grid_rest\tstatus\n");
    let blocks = span.blocks(book.iter().copied(), 3, |x| x.lot.usd() / GRIDS);
    let (lo, hi) = span.band(&blocks);
    let _ = writeln!(
        out,
        "1 the rule earns, $\t{}\t{}\t{}\t{}\t-\t{}",
        num(blocks.iter().sum()),
        num(lo),
        num(hi),
        num(float(book.len()) / GRIDS),
        if rows {
            "row".to_string()
        } else {
            format!("word: {}", answer(lo, hi))
        }
    );
    let mut open = lo > 0.0;
    let by_taken = no_book_share > NO_BOOK_SWITCH;
    let deep: Vec<&Item> = all
        .iter()
        .filter(|x| {
            if by_taken {
                x.mark.taken >= TAKEN
            } else {
                x.mark.near >= DEEP[0]
            }
        })
        .copied()
        .collect();
    let thin: Vec<&Item> = all
        .iter()
        .filter(|x| {
            if by_taken {
                x.mark.taken < TAKEN
            } else {
                x.mark.near < DEEP[0]
            }
        })
        .copied()
        .collect();
    let first: Vec<&Item> = all.iter().filter(|x| !x.mark.repeated).copied().collect();
    let again: Vec<&Item> = all.iter().filter(|x| x.mark.repeated).copied().collect();
    let second = if by_taken {
        "2 the blow that took 413 000 $ pays more, R"
    } else {
        "2 a deep book pays more, R"
    };
    for (name, a, b) in [
        (second, &deep, &thin),
        (
            "3 a first blow pays more than a repeated one, R",
            &first,
            &again,
        ),
    ] {
        let (d, lo, hi) = span.diff(a, b);
        let (na, nb) = (float(a.len()) / GRIDS, float(b.len()) / GRIDS);
        let status = if rows {
            "row".to_string()
        } else if !open {
            "row: the door is shut".to_string()
        } else if na < KIND_FLOOR || nb < KIND_FLOOR {
            "not read: under 100 lots a grid of a kind".to_string()
        } else {
            format!("word: {}", answer(lo, hi))
        };
        open = status == "word: yes";
        let _ = writeln!(
            out,
            "{name}\t{}\t{}\t{}\t{}\t{}\t{status}",
            num(d),
            num(lo),
            num(hi),
            num(na),
            num(nb)
        );
    }
    out
}

/// The rows of § 4 that need nothing but the stored lots of the live cell. `every` = every contract, `fine` = the fine step (before the
/// deposit).
fn rows(span: &Span, every: &[&Item], fine: &[&Item], broken: bool) -> String {
    let mut out = String::from("row\tset\tvalue\tlo\thi\tlots_a_grid_in\tlots_a_grid_rest\n");
    for (set, lots) in [("fine", fine), ("every", every)] {
        let book = deposit(lots);
        let mut sum = |name: &str, v: &[&Item], len: usize, f: &dyn Fn(&Item) -> f64| {
            let blocks = span.blocks(v.iter().copied(), len, |x| f(x) / GRIDS);
            let (lo, hi) = span.band(&blocks);
            let _ = writeln!(
                out,
                "{name}\t{set}\t{}\t{}\t{}\t{}\t-",
                num(blocks.iter().sum()),
                num(lo),
                num(hi),
                num(float(v.len()) / GRIDS)
            );
        };
        sum("$ on one deposit, blocks of 13 days", &book, 13, &|x| {
            x.lot.usd()
        });
        sum("$ at the model's price (the same lots)", &book, 3, &|x| {
            x.lot.model_bps * x.lot.size * 1e-4
        });
        sum(
            "$ at the worst of the three prices (the same lots)",
            &book,
            3,
            &|x| x.lot.worst_usd(),
        );
        let mut coins: BTreeMap<&str, f64> = BTreeMap::new();
        for x in &book {
            *coins.entry(x.lot.coin.as_str()).or_default() += x.lot.usd();
        }
        if let Some((coin, _)) = coins.iter().max_by(|a, b| a.1.total_cmp(b.1)) {
            let rest: Vec<&Item> = lots
                .iter()
                .filter(|x| x.lot.coin != *coin)
                .copied()
                .collect();
            sum(&format!("$ without {coin}"), &deposit(&rest), 3, &|x| {
                x.lot.usd()
            });
        }
        let mut split = |name: &str, keep: &dyn Fn(&Item) -> bool, of: &dyn Fn(&Item) -> bool| {
            let v: Vec<&Item> = lots.iter().filter(|x| of(x)).copied().collect();
            let a: Vec<&Item> = v.iter().filter(|x| keep(x)).copied().collect();
            let b: Vec<&Item> = v.iter().filter(|x| !keep(x)).copied().collect();
            let (d, lo, hi) = span.diff(&a, &b);
            let _ = writeln!(
                out,
                "{name}\t{set}\t{}\t{}\t{}\t{}\t{}",
                num(d),
                num(lo),
                num(hi),
                num(float(a.len()) / GRIDS),
                num(float(b.len()) / GRIDS)
            );
        };
        if broken {
            split(
                "R, a book on a warm-up with a break less the rest",
                &|x| x.broke,
                &|_| true,
            );
        }
        split(
            "R, $ taken by the blow 413 000 and more less the rest",
            &|x| x.mark.taken >= TAKEN,
            &|_| true,
        );
        split(
            "R, 100 000 $ in the book less the rest",
            &|x| x.mark.near >= DEEP[0],
            &|x| x.mark.near.is_finite(),
        );
        split(
            "R, 50 000 $ in the book less the rest",
            &|x| x.mark.near >= DEEP[1],
            &|x| x.mark.near.is_finite(),
        );
        split(
            "R, 200 000 $ in the book less the rest",
            &|x| x.mark.near >= DEEP[2],
            &|x| x.mark.near.is_finite(),
        );
        split(
            "R, first less repeated, rises alone",
            &|x| !x.mark.repeated,
            &|x| x.lot.sd < 0,
        );
        split("R, first less repeated", &|x| !x.mark.repeated, &|_| true);
        split(
            "R, the day before over 850 M$ less the rest",
            &|x| x.lot.vol.is_some_and(|v| v >= VOL_HIGH),
            &|_| true,
        );
        split(
            "R, the day before under 70 M$ less the rest",
            &|x| x.lot.vol.is_some_and(|v| v < VOL_LOW),
            &|_| true,
        );
        for (name, keep) in [
            (
                "$ with the day before over 850 M$",
                (&|v: f64| v >= VOL_HIGH) as &dyn Fn(f64) -> bool,
            ),
            ("$ with the day before under 70 M$", &|v| v < VOL_LOW),
            ("$ with the day before 70 - 850 M$", &|v| {
                (VOL_LOW..VOL_HIGH).contains(&v)
            }),
            ("$ without the lots over 850 M$", &|v| v < VOL_HIGH),
        ] {
            let v: Vec<&Item> = lots
                .iter()
                .filter(|x| x.lot.vol.is_some_and(keep))
                .copied()
                .collect();
            let book = deposit(&v);
            let blocks = span.blocks(book.iter().copied(), 3, |x| x.lot.usd() / GRIDS);
            let (lo, hi) = span.band(&blocks);
            let _ = writeln!(
                out,
                "{name}\t{set}\t{}\t{}\t{}\t{}\t-",
                num(blocks.iter().sum()),
                num(lo),
                num(hi),
                num(float(book.len()) / GRIDS)
            );
        }
        // § 4 «read first»: every lot before the deposit; the fill's clock starts at the print the 5 % move is seen at (`t_blow`), and
        // the row is read off the fine step apart
        let off: Vec<&Item> = every.iter().filter(|x| !x.fine).copied().collect();
        let apart: &[(&str, &[&Item])] = match set {
            "fine" => &[("fine", fine)],
            _ => &[("every", every), ("off the fine step", &off)],
        };
        for &(set, lots) in apart {
            let early = |x: &Item| x.lot.t_in - x.lot.t_blow <= EARLY_MS;
            let a: Vec<&Item> = lots.iter().filter(|x| early(x)).copied().collect();
            let b: Vec<&Item> = lots.iter().filter(|x| !early(x)).copied().collect();
            let (d, lo, hi) = span.diff(&a, &b);
            let _ = writeln!(
                out,
                "R, filled up to 1 s from the first print less later, before the deposit\t{set}\t{}\t{}\t{}\t{}\t{}",
                num(d),
                num(lo),
                num(hi),
                num(float(a.len()) / GRIDS),
                num(float(b.len()) / GRIDS)
            );
        }
    }
    out
}

/// The $ of another cell less the live cell's, both on one deposit, by 3-day blocks.
fn paired(span: &Span, out: &mut String, cell: u32, set: &str, v: &[&Item], live: &[&Item]) {
    let of = |v: &[&Item]| span.blocks(v.iter().copied(), 3, |x| x.lot.usd() / GRIDS);
    let d: Vec<f64> = of(v).iter().zip(of(live)).map(|(a, b)| a - b).collect();
    let (lo, hi) = span.band(&d);
    let _ = writeln!(
        out,
        "{cell}\t{set}\t{}\t{}\t{}",
        num(d.iter().sum()),
        num(lo),
        num(hi)
    );
}

fn share(a: usize, b: usize) -> f64 {
    float(a) / float(b)
}

pub fn run(a: &Args) -> Result<()> {
    locked(a.from, a.to, a.opened.as_deref())?;
    let (first, last) = (day_of_date(a.from), day_of_date(a.to));
    ensure!(
        first < last,
        "--from {} is not before --to {}",
        a.from,
        a.to
    );
    let span = Span {
        first,
        days: usize::try_from(last - first + 1)?,
        draws: a.draws,
        seed: a.seed,
    };
    let day_file = read_days(&a.days)?;
    let (names, _, mut lots) = match (&a.charge_walk, a.charge_cell) {
        (Some(walk), Some(cell)) => {
            let pool = Pool {
                runs: a.charge_run.clone(),
                walk: walk.clone(),
                cell,
            };
            load_pooled(&a.runs, &a.walk, day_file, a.cell, &pool)?
        }
        _ => load_priced(&a.runs, &a.walk, day_file, a.cell)?,
    };
    lots.retain(|l| {
        let d = l.t_in.div_euclid(DAY_MS);
        d >= first && d <= last
    });
    ensure!(
        lots.iter().any(|l| l.cell == a.cell),
        "no lot of cell {} in {} .. {}",
        a.cell,
        a.from,
        a.to
    );
    let blows = blows_of(&a.runs, a.cell, first, last)?;
    let books = read_books(&a.books)?;
    let mut by_coin: BTreeMap<&str, Vec<(&BlowKey, f64)>> = BTreeMap::new();
    for (k, &ext) in &blows {
        by_coin.entry(k.0.as_str()).or_default().push((k, ext));
    }
    // other cells' blows are the live cell's blows with another order: their marks are looked up by the blow
    let coins: Vec<_> = by_coin.into_iter().collect();
    let marks: HashMap<BlowKey, Mark> = pool(coins.len(), a.threads, |i| {
        coins
            .get(i)
            .map(|(coin, v)| coin_marks(&a.tape, coin, last, v, &books))
            .unwrap_or_default()
    })
    .into_iter()
    .flatten()
    .collect();
    let broken = a.broken.as_deref().map(read_broken).transpose()?;
    let ticks = read_ticks(&a.ticks)?;
    let excursion = excursions(&a.runs)?;
    let items: Vec<Item> = lots
        .into_iter()
        .map(|lot| {
            let day = lot.t_blow.div_euclid(DAY_MS);
            let fine = ticks
                .get(&(lot.coin.clone(), day))
                .is_some_and(|&s| s / lot.p_in < FINE);
            let mark = marks
                .get(&(lot.coin.clone(), lot.sd, lot.t_blow))
                .copied()
                .unwrap_or(Mark {
                    near: f64::NAN,
                    taken: f64::NAN,
                    ..Mark::default()
                });
            let (mfe, mae) = excursion
                .get(&(lot.cell, lot.phase, lot.coin.clone(), lot.sd, lot.t_in))
                .copied()
                .unwrap_or((f64::NAN, f64::NAN));
            let broke = broken
                .as_ref()
                .is_some_and(|b| b.contains(&(lot.coin.clone(), lot.t_blow - BOOK_LAG_MS)));
            Item {
                broke,
                lot,
                fine,
                mark,
                mfe,
                mae,
            }
        })
        .collect();
    let of = |cell: u32, fine: bool| -> Vec<&Item> {
        items
            .iter()
            .filter(|x| x.lot.cell == cell && (x.fine || !fine))
            .collect()
    };
    let live = of(a.cell, false);
    let no_walk = share(live.iter().filter(|x| x.lot.unknown).count(), live.len());
    let no_book = share(
        live.iter().filter(|x| !x.mark.near.is_finite()).count(),
        live.len(),
    );
    std::fs::create_dir_all(&a.out)?;
    let write = |name: &str, text: &str| {
        let path = a.out.join(name);
        std::fs::write(&path, text).with_context(|| path.display().to_string())
    };
    if a.stage == "counts" {
        let days = coin_days(&a.days, first, last)?;
        let list: Vec<_> = days.iter().collect();
        let raw: usize = pool(list.len(), a.threads, |i| {
            list.get(i)
                .map_or(0, |(coin, d)| raw_blows(&a.tape, coin, d, last))
        })
        .into_iter()
        .sum();
        let apart = (float(raw) - float(blows.len())).abs() / float(raw);
        let seen: Vec<bool> = marks.values().filter_map(|m| m.outside).collect();
        let outside = share(seen.iter().filter(|&&x| x).count(), seen.len());
        // a share that cannot be counted stops the look
        let pass = |stop: bool, x: f64| {
            if stop || !x.is_finite() {
                "STOP"
            } else {
                "pass"
            }
        };
        let seen_days = locked(a.from, a.to, None).is_ok();
        let mut out = String::from("count\tvalue\tbound\tverdict\n");
        let _ = writeln!(
            out,
            "blows_raw\t{raw}\t-\t-\nblows_engine\t{}\t-\t-",
            blows.len()
        );
        let _ = writeln!(
            out,
            "blows_apart_share\t{apart:.5}\t{BLOWS_APART}\t{}",
            pass(apart > BLOWS_APART, apart)
        );
        let _ = writeln!(
            out,
            "lots_without_walked_exit_share\t{no_walk:.5}\t{NO_WALK_STOP}\t{}",
            pass(no_walk > NO_WALK_STOP, no_walk)
        );
        let bound = a.outside_seen.map(|s| 2.0 * s);
        let _ = writeln!(
            out,
            "outside_share\t{outside:.5}\t{}\t{}",
            bound.map_or_else(|| "-".to_string(), |b| format!("{b:.5}")),
            match bound {
                Some(b) => pass(outside > b, outside),
                // the seen days are what the bound is made of
                None if seen_days && outside.is_finite() => "-",
                None => "STOP",
            }
        );
        let _ = writeln!(
            out,
            "lots_without_book_share\t{no_book:.5}\t{NO_BOOK_SWITCH}\t{}",
            if !no_book.is_finite() {
                "STOP"
            } else if no_book > NO_BOOK_SWITCH {
                "word 2 by the $ taken"
            } else {
                "word 2 by the book"
            }
        );
        let _ = writeln!(
            out,
            "lots_a_grid_every\t{:.2}\t-\t-\nlots_a_grid_fine\t{:.2}\t-\t-",
            float(live.len()) / GRIDS,
            float(of(a.cell, true).len()) / GRIDS
        );
        if broken.is_some() {
            let on = share(live.iter().filter(|x| x.broke).count(), live.len());
            let _ = writeln!(out, "lots_on_a_broken_warm_up_share\t{on:.5}\t-\t-");
        }
        write("counts.tsv", &out)?;
        print!("{out}");
        return Ok(());
    }
    let fine = of(a.cell, true);
    if let Some(path) = &a.dump_lots {
        std::fs::write(path, dump(&live)).with_context(|| path.display().to_string())?;
    }
    let text = words(&span, &deposit(&fine), &fine, no_book, a.rows);
    write("words.tsv", &text)?;
    print!("{text}");
    let mut full = format!("{FULL}\n");
    let mut pairs = String::from("cell\tset\tusd_less_live\tlo\thi\n");
    for &cell in names.keys() {
        for (set, fine) in [("fine", true), ("every", false)] {
            let book = deposit(&of(cell, fine));
            if book.is_empty() {
                continue;
            }
            for (side, sd) in [("all", 0i8), ("long", 1), ("short", -1)] {
                let v: Vec<&Item> = book
                    .iter()
                    .filter(|x| sd == 0 || x.lot.sd == sd)
                    .copied()
                    .collect();
                let head = format!("{cell}\t{set}\t{side}");
                let _ = writeln!(full, "{}", full_line(&span, &head, &v));
            }
            if cell != a.cell {
                paired(
                    &span,
                    &mut pairs,
                    cell,
                    set,
                    &book,
                    &deposit(&of(a.cell, fine)),
                );
            }
        }
    }
    write("full.tsv", &full)?;
    write("pairs.tsv", &pairs)?;
    write("rows.tsv", &rows(&span, &live, &fine, broken.is_some()))?;
    println!(
        "book new-days: {} .. {}, {} lots of {} cells -> {}",
        a.from,
        a.to,
        items.len(),
        names.len(),
        a.out.display()
    );
    Ok(())
}

#[cfg(test)]
#[path = "newdays_tests.rs"]
mod tests;
