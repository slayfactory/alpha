//! TK-1125, H-505, PS-1511 part B: the open interest over the blow - who had to trade. Owner: «возможно это работает алгос и нужно что
//! то поискать в стакане» · «рост со зверским импульсным подходом».
//!
//! Input: the lots of the base (cell 1700 of the re-check map = cell 1504, `book::load`), the stored book 1 s before the blow
//! (`book quotes`), the exchange's daily `metrics` files and its daily 1-minute mark price files. No tape, no engine.
//!
//! **What time a row carries** is settled file by file, because it is not one: `sum_open_interest_value / sum_open_interest` is the mark
//! price of the snapshot, and it is held against the mark price at the stamp and at the stamp + 5 min. Most files stamp the snapshot's
//! own moment (the END of the interval); the files of about 30 Oct - 13 Nov 2026 stamp 5 minutes early (the START). Every row is moved
//! to its snapshot's moment; a file that does not tell, or tells both, is not read.
//!
//! `--need` lists the coin-days and stops; `--blind` reads no R.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{ensure, Context, Result};

use super::book::read::{drawdown_of, quantile};
use super::book::tsv;
use super::book::walk::MAX_AGE_MS;
use super::book::{grant, load, slope, Lot, Obs};
use super::retune::natr::Rng;
use crate::breakout::feat::pdcompat::{date_str, parse_datetime_ms, parse_f64};
use crate::breakout::feat::trades::Csv;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};

const DAY_MS: i64 = 86_400_000;
/// a row of the file every 5 minutes
pub const STEP: i64 = 300_000;
/// 1 Oct 2026
const FIRST_DAY: i64 = 20_727;
/// 18 Dec 2026: no later day is opened
pub const LAST_DAY: i64 = 20_805;
/// 1 Nov 2026, ms
const NOV_MS: i64 = 1_793_491_200_000;
/// a snapshot stamped less than this before the blow's print holds the blow (the critic's rule)
pub const LATE: i64 = 1_000;
const BLOCKS: usize = 27;
const BASE: u32 = 1700;
const DEEP: f64 = 1e5;
const FINE: f64 = 0.0001;
const GRIDS: f64 = 4.0;
const R_USD: f64 = 5.0;
const MAX_UNKNOWN: f64 = 0.15;
const SHUFFLES: usize = 4_000;
/// «refuted»: the upper edge of MAIN B's band under this
const REFUTED: f64 = 0.15;

#[derive(clap::Args, Debug)]
pub struct Args {
    /// the grids of the re-check map
    #[arg(long = "run", required = true, num_args = 1..)]
    pub runs: Vec<PathBuf>,
    #[arg(long)]
    pub walk: PathBuf,
    /// `days.tsv` of `blow-list`: $ and price step of a day
    #[arg(long)]
    pub days: PathBuf,
    /// the stored answers of `book quotes`
    #[arg(long)]
    pub books: PathBuf,
    /// directories of `<COIN>-<day>.zip` metrics files; the FIRST is the store the critic read
    #[arg(long = "metrics", required = true, num_args = 1..)]
    pub metrics: Vec<PathBuf>,
    /// the directory of `<COIN>-<day>.zip` 1-minute mark price files
    #[arg(long)]
    pub marks: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    /// write `need.tsv` (the coin-days) and stop
    #[arg(long)]
    pub need: bool,
    /// read no R
    #[arg(long)]
    pub blind: bool,
    #[arg(long, default_value_t = 4_000)]
    pub draws: usize,
    #[arg(long, default_value_t = 1)]
    pub seed: u64,
}

/// One row of a metrics file: (stamp ms, open interest, its $).
pub type Row = (i64, f64, f64);
/// snapshot moment -> open interest
pub type Series = BTreeMap<i64, f64>;
/// minute number -> the mark price at its start
pub type Marks = HashMap<i64, f64>;

/// The rows of a metrics file, in the file's order.
pub fn rows_of(csv: &Csv) -> Result<Vec<Row>> {
    let c = csv.columns(&[
        "create_time",
        "sum_open_interest",
        "sum_open_interest_value",
    ])?;
    let [t, oi, val] = c.as_slice() else {
        anyhow::bail!("three columns");
    };
    t.iter()
        .zip(oi.iter().zip(val))
        .map(|(t, (o, v))| Ok((parse_datetime_ms(t)?, parse_f64(o)?, parse_f64(v)?)))
        .collect()
}

pub(crate) fn marks_of(csv: &Csv) -> Result<Marks> {
    let c = csv.columns(&["open_time", "open"])?;
    let [t, p] = c.as_slice() else {
        anyhow::bail!("two columns");
    };
    t.iter()
        .zip(p)
        .map(|(t, p)| {
            let ms = crate::breakout::feat::pdcompat::parse_i64(t)?;
            Ok((ms.div_euclid(60_000), parse_f64(p)?))
        })
        .collect()
}

/// The stamp's meaning of a file: ms from the stamp to the snapshot (0 or 5 min), and the rows that voted for each.
/// `None` = fewer than 10 rows tell, the minority is over a fifth, or the price fits neither.
pub fn lag_of(rows: &[Row], marks: &Marks) -> (Option<i64>, usize, usize) {
    let (mut own, mut late): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    for &(t, oi, val) in rows {
        let m = t.div_euclid(60_000);
        let (Some(&a), Some(&b)) = (marks.get(&m), marks.get(&(m + STEP / 60_000))) else {
            continue;
        };
        // only a price that moved over the 5 minutes tells the two apart
        if !(oi > 0.0 && val > 0.0 && a > 0.0 && b > 0.0) || (b / a - 1.0).abs() < 0.001 {
            continue;
        }
        let x = val / oi;
        let (e0, e5) = ((x / a - 1.0).abs(), (x / b - 1.0).abs());
        if e0 <= e5 {
            own.push(e0);
        } else {
            late.push(e5);
        }
    }
    let (n0, n5) = (own.len(), late.len());
    let (lag, mut fit) = if n0 >= n5 { (0, own) } else { (STEP, late) };
    fit.sort_by(f64::total_cmp);
    let told = n0 + n5 >= 10
        && f64_from_usize(n0.min(n5)) <= 0.2 * f64_from_usize(n0 + n5)
        && quantile(&fit, 500) < 0.003;
    (told.then_some(lag), n0, n5)
}

/// The change of the open interest over the blow.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Measure {
    /// % over the interval that holds the blow's print
    pub change: Option<f64>,
    /// % over the interval before it
    pub prev: Option<f64>,
    /// the end of that interval, ms
    pub end: Option<i64>,
}

/// The interval of `t`: from the last snapshot at least `late` before `t` to the one 5 minutes after it. A missing row = unknown.
pub fn measure(series: &Series, t: i64, late: i64) -> Measure {
    let Some((&a, &from)) = series.range(..=t - late).next_back() else {
        return Measure::default();
    };
    let Some(&to) = series.get(&(a + STEP)) else {
        return Measure::default();
    };
    Measure {
        change: Some((to / from - 1.0) * 100.0),
        prev: series.get(&(a - STEP)).map(|&z| (from / z - 1.0) * 100.0),
        end: Some(a + STEP),
    }
}

/// The critic's reading (`k3.py`): the stamp taken as the moment, rows of the day before and of the day, 13 rows of history, an
/// interval of 11 minutes at most. `rows` = the two files' rows.
pub fn critic_measure(rows: &[Row], t: i64) -> Measure {
    let mut v: Vec<(i64, f64)> = rows
        .iter()
        .filter(|r| r.1 > 0.0)
        .map(|r| (r.0, r.1))
        .collect();
    v.sort_by_key(|r| r.0);
    let Some(a) = v.partition_point(|r| r.0 <= t - LATE).checked_sub(1) else {
        return Measure::default();
    };
    let (Some(&(sa, oa)), Some(&(se, oe))) = (v.get(a), v.get(a + 1)) else {
        return Measure::default();
    };
    if a < 13 || se - sa > 660_000 {
        return Measure::default();
    }
    Measure {
        change: Some((oe / oa - 1.0) * 100.0),
        prev: a
            .checked_sub(1)
            .and_then(|i| v.get(i))
            .map(|&(_, z)| (oa / z - 1.0) * 100.0),
        end: Some(se),
    }
}

/// The days whose files a blow at `t` needs: its own, the day before in its first 16 minutes, the next in its last 11.
pub fn needed_days(t: i64) -> Vec<i64> {
    let (day, of) = (t.div_euclid(DAY_MS), t.rem_euclid(DAY_MS));
    let mut out = vec![day];
    if of < 16 * 60_000 {
        out.push(day - 1);
    }
    if of >= DAY_MS - 11 * 60_000 {
        out.push(day + 1);
    }
    out.retain(|&d| d <= LAST_DAY);
    out
}

/// One blow of the base: its first lot stands for it.
#[derive(Clone, Debug)]
struct Blow {
    coin: String,
    sd: i8,
    t: i64,
    t_in: i64,
    /// $ within 2 % on the side the blow eats; `None` = no book
    eat: Option<f64>,
    fine: Option<bool>,
    own: Measure,
    critic: Measure,
}

impl Blow {
    fn deep(&self) -> Option<bool> {
        self.eat.map(|x| x >= DEEP)
    }
}

type Key = (String, i8, i64);

fn key(l: &Lot) -> Key {
    (l.coin.clone(), l.sd, l.t_blow)
}

/// (coin, moment) -> (bids, asks) $ within 2 % of a known book.
fn read_books(path: &Path) -> Result<HashMap<(String, i64), (f64, f64)>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["T", "age", "b2", "a2", "coin"])?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [t, age, b2, a2, coin] = tsv::fields(&line, &at)?;
        let age: f64 = tsv::parse(age)?;
        if age.is_finite() && age <= f64_from_i64(MAX_AGE_MS) {
            out.insert(
                (coin.to_string(), tsv::parse(t)?),
                (tsv::parse(b2)?, tsv::parse(a2)?),
            );
        }
    }
    Ok(out)
}

/// The file `<dir>/<coin>-<day>.zip` of the first directory that holds it.
fn file_of(dirs: &[PathBuf], coin: &str, day: i64) -> Option<PathBuf> {
    let name = format!("{coin}-{}.zip", date_str(day));
    dirs.iter().map(|d| d.join(&name)).find(|p| p.is_file())
}

fn metrics_of(path: &Path, coin: &str, day: i64) -> Result<Vec<Row>> {
    let csv = Csv::from_zip(path, &format!("{coin}-metrics-{}.csv", date_str(day)))?;
    rows_of(&csv).with_context(|| path.display().to_string())
}

/// What the files of one day say about themselves.
#[derive(Default)]
struct DayFiles {
    files: usize,
    own: usize,
    late: usize,
    untold: usize,
    no_marks: usize,
    off_grid: usize,
    repeated: usize,
    missing_rows: usize,
}

#[derive(Default)]
struct Store {
    /// by coin: the snapshots of the files that tell their stamp
    series: HashMap<String, Series>,
    /// by (coin, day): the rows of the critic's store
    stored: HashMap<(String, i64), Vec<Row>>,
    days: BTreeMap<i64, DayFiles>,
    absent: Vec<(String, i64)>,
    /// two files give one moment two values
    clash: usize,
    /// 5 rows of the stamp's proof for each meaning
    shown: Vec<String>,
}

fn read_store(args: &Args, need: &BTreeSet<(String, i64)>) -> Result<Store> {
    let mut s = Store::default();
    let first = args.metrics.get(..1).unwrap_or_default();
    let mut shown = [0usize; 2];
    for (coin, day) in need {
        let Some(path) = file_of(&args.metrics, coin, *day) else {
            s.absent.push((coin.clone(), *day));
            continue;
        };
        let rows = metrics_of(&path, coin, *day)?;
        if file_of(first, coin, *day).is_some() {
            s.stored.insert((coin.clone(), *day), rows.clone());
        }
        let d = s.days.entry(*day).or_default();
        d.files += 1;
        let stamps: BTreeSet<i64> = rows.iter().map(|r| r.0).collect();
        d.off_grid += stamps.iter().filter(|&&t| t.rem_euclid(STEP) != 0).count();
        d.repeated += rows.len() - stamps.len();
        d.missing_rows += 288usize.saturating_sub(stamps.len());
        let Some(mp) = file_of(std::slice::from_ref(&args.marks), coin, *day) else {
            d.no_marks += 1;
            continue;
        };
        let marks = marks_of(&Csv::from_zip(
            &mp,
            &format!("{coin}-1m-{}.csv", date_str(*day)),
        )?)?;
        let (lag, _, _) = lag_of(&rows, &marks);
        let Some(lag) = lag else {
            d.untold += 1;
            continue;
        };
        let kind = usize::from(lag != 0);
        if kind == 0 {
            d.own += 1;
        } else {
            d.late += 1;
        }
        let series = s.series.entry(coin.clone()).or_default();
        for &(t, oi, val) in &rows {
            if oi.is_nan() || oi <= 0.0 {
                continue;
            }
            let was = series.entry(t + lag).or_insert(oi);
            s.clash += usize::from((*was - oi).abs() > 1e-9 * oi);
            let m = t.div_euclid(60_000);
            if let (Some(n), Some(&a), Some(&b)) =
                (shown.get_mut(kind), marks.get(&m), marks.get(&(m + 5)))
            {
                if *n < 5 && (b / a - 1.0).abs() > 0.02 {
                    *n += 1;
                    s.shown.push(format!(
                        "{coin}\t{}\t{}\t{:.8}\t{a}\t{b}\t{}",
                        date_str(*day),
                        t.rem_euclid(DAY_MS) / 60_000,
                        val / oi,
                        lag / 60_000
                    ));
                }
            }
        }
    }
    Ok(s)
}

fn blows_of(lots: &[&Lot], args: &Args, days: &super::book::Days) -> Result<BTreeMap<Key, Blow>> {
    let books = read_books(&args.books)?;
    let mut out = BTreeMap::new();
    for &l in lots {
        out.entry(key(l)).or_insert_with(|| {
            let day = l.t_in.div_euclid(DAY_MS);
            let before = (day > FIRST_DAY)
                .then(|| days.get(&(l.coin.clone(), day - 1)))
                .flatten()
                .or_else(|| days.get(&(l.coin.clone(), day)));
            Blow {
                coin: l.coin.clone(),
                sd: l.sd,
                t: l.t_blow,
                t_in: l.t_in,
                eat: books
                    .get(&(l.coin.clone(), l.t_blow - LATE))
                    .map(|&(b, a)| if l.sd < 0 { a } else { b })
                    .filter(|&x| x > 0.0),
                fine: before.map(|x| f64_from_i64(x.1) / 1e8 / l.p_in < FINE),
                own: Measure::default(),
                critic: Measure::default(),
            }
        });
    }
    Ok(out)
}

fn num(x: f64) -> String {
    if x.is_finite() {
        format!("{x:.4}")
    } else {
        "-".to_string()
    }
}

fn write(dir: &Path, name: &str, head: &str, rows: &[String]) -> Result<()> {
    let path = dir.join(name);
    let mut text = head.replace(' ', "\t");
    text.push('\n');
    for r in rows {
        let _ = writeln!(text, "{r}");
    }
    std::fs::write(&path, text).with_context(|| format!("write {}", path.display()))
}

fn sorted(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v
}

fn share(v: &[f64], f: impl Fn(f64) -> bool) -> f64 {
    f64_from_usize(v.iter().filter(|&&x| f(x)).count()) / f64_from_usize(v.len())
}

/// (ratio, 2.5 %, 97.5 %) of `sum(y) / sum(n)` over 3-day blocks drawn with replacement.
fn ratio_band(items: &[(usize, f64)], draws: usize, seed: u64) -> (f64, f64, f64) {
    let mut blocks = [(0.0, 0.0); BLOCKS];
    for &(b, y) in items {
        if let Some(x) = blocks.get_mut(b) {
            x.0 += y;
            x.1 += 1.0;
        }
    }
    let point = items.iter().map(|x| x.1).sum::<f64>() / f64_from_usize(items.len());
    let mut rng = Rng(seed);
    let got = sorted(
        (0..draws)
            .map(|_| {
                let (mut y, mut n) = (0.0, 0.0);
                for _ in 0..BLOCKS {
                    let b = blocks.get(rng.below(BLOCKS)).copied().unwrap_or((0.0, 0.0));
                    y += b.0;
                    n += b.1;
                }
                y / n
            })
            .filter(|x: &f64| x.is_finite())
            .collect(),
    );
    (point, quantile(&got, 25), quantile(&got, 975))
}

fn block(t_in: i64) -> usize {
    usize::try_from((t_in.div_euclid(DAY_MS) - FIRST_DAY) / 3).unwrap_or(0)
}

type Keep = fn(&Blow) -> bool;

const GROUPS: [(&str, Keep); 17] = [
    ("all", |_| true),
    ("deep", |b| b.deep() == Some(true)),
    ("thin", |b| b.deep() == Some(false)),
    ("fine", |b| b.fine == Some(true)),
    ("coarse", |b| b.fine == Some(false)),
    ("fine deep", |b| {
        b.fine == Some(true) && b.deep() == Some(true)
    }),
    ("fine thin", |b| {
        b.fine == Some(true) && b.deep() == Some(false)
    }),
    ("coarse deep", |b| {
        b.fine == Some(false) && b.deep() == Some(true)
    }),
    ("coarse thin", |b| {
        b.fine == Some(false) && b.deep() == Some(false)
    }),
    ("long (a fall)", |b| b.sd > 0),
    ("short (a rise)", |b| b.sd < 0),
    ("long deep", |b| b.sd > 0 && b.deep() == Some(true)),
    ("long thin", |b| b.sd > 0 && b.deep() == Some(false)),
    ("short deep", |b| b.sd < 0 && b.deep() == Some(true)),
    ("short thin", |b| b.sd < 0 && b.deep() == Some(false)),
    ("October", |b| b.t_in < NOV_MS),
    ("November - December", |b| b.t_in >= NOV_MS),
];

/// The critic's table: the share of blows whose open interest fell, by group, for one reading.
fn blind_rows(
    reading: &str,
    blows: &[&Blow],
    of: fn(&Blow) -> Measure,
    args: &Args,
) -> Vec<String> {
    GROUPS
        .iter()
        .map(|(name, keep)| {
            let known: Vec<(&Blow, f64, Option<f64>)> = blows
                .iter()
                .filter(|b| keep(b))
                .filter_map(|b| of(b).change.map(|c| (*b, c, of(b).prev)))
                .collect();
            let change = sorted(known.iter().map(|x| x.1).collect());
            let prev = sorted(known.iter().filter_map(|x| x.2).collect());
            let items: Vec<(usize, f64)> = known
                .iter()
                .map(|x| (block(x.0.t_in), f64::from(u8::from(x.1 < 0.0))))
                .collect();
            let (p, lo, hi) = ratio_band(&items, args.draws, args.seed);
            let mut row = format!("{reading}\t{name}\t{}", known.len());
            for x in [
                p,
                lo,
                hi,
                quantile(&change, 250),
                quantile(&change, 500),
                quantile(&change, 750),
                share(&prev, |x| x < 0.0),
                quantile(&prev, 500),
                share(&change, |x| x < -1.0),
                share(&change, |x| x > 1.0),
            ] {
                let _ = write!(row, "\t{}", num(x));
            }
            row
        })
        .collect()
}

/// How late a snapshot is taken after its stamp: the interval that ENDS at the last 5-minute mark before the blow, by the seconds from
/// that mark to the blow. A row taken late would hold the blows of the first seconds and show their fall here.
fn late_rows(store: &Store, blows: &[&Blow]) -> Vec<String> {
    [(0, 1), (1, 10), (10, 30), (30, 60), (60, 150), (150, 300)]
        .iter()
        .map(|&(a, b)| {
            let (mut ends, mut holds) = (Vec::new(), Vec::new());
            for x in blows {
                let s = x.t.rem_euclid(STEP);
                if s < a * 1000 || s >= b * 1000 {
                    continue;
                }
                let mark = x.t - s;
                let Some(series) = store.series.get(&x.coin) else {
                    continue;
                };
                let at = |t: i64| series.get(&t).copied();
                if let (Some(p), Some(q), Some(r)) = (at(mark - STEP), at(mark), at(mark + STEP)) {
                    ends.push((q / p - 1.0) * 100.0);
                    holds.push((r / q - 1.0) * 100.0);
                }
            }
            let (ends, holds) = (sorted(ends), sorted(holds));
            format!(
                "{a}-{b}\t{}\t{}\t{}\t{}\t{}",
                ends.len(),
                num(share(&ends, |x| x < 0.0)),
                num(quantile(&ends, 500)),
                num(share(&holds, |x| x < 0.0)),
                num(quantile(&holds, 500))
            )
        })
        .collect()
}

fn blind(store: &Store, blows: &BTreeMap<Key, Blow>, args: &Args) -> Result<()> {
    let out = &args.out;
    let all: Vec<&Blow> = blows.values().collect();
    let days: Vec<String> = store
        .days
        .iter()
        .map(|(d, f)| {
            format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                date_str(*d),
                f.files,
                f.own,
                f.late,
                f.untold,
                f.no_marks,
                f.off_grid,
                f.repeated,
                f.missing_rows
            )
        })
        .collect();
    write(
        out,
        "oi-stamps.tsv",
        "day files stamp_is_snapshot stamp_5_min_early untold no_mark_file off_grid repeated missing_rows",
        &days,
    )?;
    write(
        out,
        "oi-stamp-rows.tsv",
        "coin day minute_of_day value_over_oi mark_at_stamp mark_5_min_later lag_min",
        &store.shown,
    )?;
    let absent: Vec<String> = store
        .absent
        .iter()
        .map(|(c, d)| format!("{c}\t{}", date_str(*d)))
        .collect();
    write(out, "oi-absent.tsv", "coin day", &absent)?;

    let mut table = blind_rows("snapshot moment", &all, |b| b.own, args);
    table.extend(blind_rows(
        "critic (stored, stamp = moment)",
        &all,
        |b| b.critic,
        args,
    ));
    // the critic's own 603, read at the right moment
    let same: Vec<&Blow> = all
        .iter()
        .copied()
        .filter(|b| b.critic.change.is_some())
        .collect();
    table.extend(blind_rows(
        "snapshot moment, the critic's blows",
        &same,
        |b| b.own,
        args,
    ));
    write(
        out,
        "oi-blind.tsv",
        "reading group blows falls falls_lo falls_hi q25 median q75 prev_falls prev_median fall_over_1 rise_over_1",
        &table,
    )?;
    write(
        out,
        "oi-late.tsv",
        "seconds_after_mark blows ending_falls ending_median holding_falls holding_median",
        &late_rows(store, &all),
    )?;

    let rows: Vec<String> = all
        .iter()
        .map(|b| {
            let opt = |x: Option<f64>| x.map_or_else(|| "-".to_string(), num);
            format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                b.coin,
                b.sd,
                b.t,
                opt(b.own.change),
                opt(b.own.prev),
                b.own.end.map_or(-1, |e| (e - b.t_in) / 1000),
                opt(b.critic.change),
                opt(b.eat),
                b.fine.map_or(-1, i32::from),
                b.t_in
            )
        })
        .collect();
    write(
        out,
        "oi-blows.tsv",
        "coin sd t_blow_ms change prev end_after_entry_s critic_change eat2 fine t_in_ms",
        &rows,
    )?;

    let differ = |late: i64| {
        all.iter()
            .filter(|b| {
                store
                    .series
                    .get(&b.coin)
                    .is_some_and(|s| measure(s, b.t, late).end != measure(s, b.t, LATE).end)
            })
            .count()
    };
    let known = all.iter().filter(|b| b.own.change.is_some()).count();
    println!(
        "open-int: {} blows, {known} with a value ({} without), {} without a book, {} coin-days without a file, {} moments with two values, interval moves with late 0 s: {}, 30 s: {}",
        all.len(),
        all.len() - known,
        all.iter().filter(|b| b.eat.is_none()).count(),
        store.absent.len(),
        store.clash,
        differ(0),
        differ(30_000)
    );
    Ok(())
}

/// One lot with its blow's marks.
struct Item<'a> {
    lot: &'a Lot,
    blow: &'a Blow,
}

impl Item<'_> {
    fn usd(&self) -> f64 {
        self.lot.own_bps * self.lot.size * 1e-4
    }
    fn r(&self) -> f64 {
        self.usd() / R_USD
    }
    fn change(&self) -> f64 {
        self.blow.own.change.unwrap_or(f64::NAN)
    }
    fn fell(&self) -> f64 {
        f64::from(u8::from(self.change() < 0.0))
    }
    fn depth(&self) -> f64 {
        self.blow.eat.unwrap_or(f64::NAN).log10()
    }
    /// the lot's end of the interval, ms after its entry
    fn end_after(&self) -> i64 {
        self.blow.own.end.unwrap_or(i64::MAX) - self.lot.t_in
    }
}

type Label = fn(&Item<'_>) -> bool;

struct Fits<'a> {
    args: &'a Args,
    rows: Vec<String>,
}

impl Fits<'_> {
    /// The slope on the first of `x` (the constant is added) over the lots kept.
    fn put(
        &mut self,
        name: &str,
        items: &[Item<'_>],
        keep: impl Fn(&Item<'_>) -> bool,
        x: impl Fn(&Item<'_>) -> Vec<f64>,
        note: &str,
    ) -> (f64, f64, f64, f64) {
        let obs: Vec<Obs> = items
            .iter()
            .filter(|i| keep(i))
            .map(|i| {
                let mut v = vec![1.0];
                v.extend(x(i));
                (block(i.lot.t_in), v, i.r())
            })
            .collect();
        if obs.is_empty() {
            self.row(name, 0.0, [f64::NAN; 5], note);
            return (f64::NAN, f64::NAN, f64::NAN, f64::NAN);
        }
        let (point, lo, hi, se28, all) = slope(&obs, self.args.draws, self.args.seed);
        let low = all.iter().filter(|&&v| v <= 0.0).count();
        let p = f64_from_usize(low + 1) / f64_from_usize(all.len() + 1);
        self.row(
            name,
            f64_from_usize(obs.len()) / GRIDS,
            [point, lo, hi, se28, p],
            note,
        );
        (point, lo, hi, se28)
    }

    fn row(&mut self, name: &str, lots: f64, v: [f64; 5], note: &str) {
        let mut s = format!("{name}\t{}", num(lots));
        for x in v {
            let _ = write!(s, "\t{}", num(x));
        }
        let _ = write!(s, "\t{note}");
        self.rows.push(s);
    }
}

fn main_x(i: &Item<'_>) -> Vec<f64> {
    vec![i.fell(), i.depth()]
}

/// lots a grid, mean R with its band, sum R; then the same lots on one 500 $ deposit: lots, $, drawdown.
fn cell_row(name: &str, items: &[&Item<'_>], args: &Args) -> String {
    let n = f64_from_usize(items.len()) / GRIDS;
    let per: Vec<(usize, f64)> = items.iter().map(|i| (block(i.lot.t_in), i.r())).collect();
    let (mean, lo, hi) = ratio_band(&per, args.draws, args.seed);
    let lots: Vec<&Lot> = items.iter().map(|i| i.lot).collect();
    let held = grant(&lots);
    let usd = |l: &Lot| l.own_bps * l.size * 1e-4;
    let mut by: BTreeMap<u32, Vec<(i64, f64)>> = BTreeMap::new();
    for l in &held {
        by.entry(l.phase).or_default().push((l.t_out, usd(l)));
    }
    let dd = by.values_mut().map(|v| drawdown_of(v).0).sum::<f64>() / GRIDS;
    let mut s = format!("{name}\t{}", num(n));
    for x in [
        mean,
        lo,
        hi,
        items.iter().map(|i| i.r()).sum::<f64>() / GRIDS,
        f64_from_usize(held.len()) / GRIDS,
        held.iter().map(|l| usd(l)).sum::<f64>() / GRIDS,
        dd,
    ] {
        let _ = write!(s, "\t{}", num(x));
    }
    s
}

/// `v` moved among the blows of one day.
fn shuffled(days: &[i64], v: &[f64], rng: &mut Rng) -> Vec<f64> {
    let mut by: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (i, d) in days.iter().enumerate() {
        by.entry(*d).or_default().push(i);
    }
    let mut out = v.to_vec();
    for units in by.values() {
        let mut from = units.clone();
        rng.shuffle(&mut from);
        for (&to, &f) in units.iter().zip(&from) {
            if let (Some(x), Some(y)) = (out.get_mut(to), v.get(f)) {
                *x = *y;
            }
        }
    }
    out
}

/// The slope of MAIN B with the mark moved within the day, `SHUFFLES` times, sorted.
fn shuffle(items: &[Item<'_>], seed: u64) -> Vec<f64> {
    let mut unit: BTreeMap<(&str, i8, i64), usize> = BTreeMap::new();
    let (mut days, mut fell) = (Vec::new(), Vec::new());
    let of: Vec<usize> = items
        .iter()
        .map(|i| {
            *unit
                .entry((i.blow.coin.as_str(), i.blow.sd, i.blow.t))
                .or_insert_with(|| {
                    days.push(i.blow.t.div_euclid(DAY_MS));
                    fell.push(i.fell());
                    fell.len() - 1
                })
        })
        .collect();
    let mut obs: Vec<Obs> = items
        .iter()
        .map(|i| (block(i.lot.t_in), vec![1.0, i.fell(), i.depth()], i.r()))
        .collect();
    let mut rng = Rng(seed);
    sorted(
        (0..SHUFFLES)
            .map(|_| {
                let new = shuffled(&days, &fell, &mut rng);
                for (o, &u) in obs.iter_mut().zip(&of) {
                    if let (Some(x), Some(v)) = (o.1.get_mut(1), new.get(u)) {
                        *x = *v;
                    }
                }
                // one draw: only the point is wanted
                slope(&obs, 1, seed).0
            })
            .filter(|x| x.is_finite())
            .collect(),
    )
}

fn results(lots: &[&Lot], blows: &BTreeMap<Key, Blow>, args: &Args) -> Result<()> {
    let level = lots
        .iter()
        .map(|l| l.own_bps * l.size * 1e-4 / R_USD)
        .sum::<f64>()
        / f64_from_usize(lots.len());
    let n = f64_from_usize(lots.len()) / GRIDS;
    println!("open-int: the base {n:.2} lots a grid, mean R {level:.4}");
    ensure!(
        (n - 1318.0).abs() < 2.0 && (level - 0.22).abs() < 0.006,
        "the base's level did not come out: {n} lots a grid, {level} R"
    );
    let items: Vec<Item<'_>> = lots
        .iter()
        .filter_map(|&lot| {
            let blow = blows.get(&key(lot))?;
            (blow.own.change.is_some() && blow.eat.is_some()).then_some(Item { lot, blow })
        })
        .collect();
    let unknown = 1.0 - f64_from_usize(items.len()) / f64_from_usize(lots.len());
    let mut f = Fits {
        args,
        rows: Vec::new(),
    };
    f.row(
        "base level: mean R",
        n,
        [level, f64::NAN, f64::NAN, f64::NAN, f64::NAN],
        "",
    );
    let all = |_: &Item<'_>| true;
    let (point, lo, hi, se28) = f.put(
        "MAIN B: fell less the rest, beside D",
        &items,
        all,
        main_x,
        &format!("share of lots unknown {unknown:.4}"),
    );
    let word = if unknown > MAX_UNKNOWN {
        "not read: too many lots unknown".to_string()
    } else if lo > 0.0 {
        "closing pays".to_string()
    } else if hi < REFUTED {
        "refuted".to_string()
    } else {
        format!("not told apart (sees from {se28:.2} R)")
    };
    f.row("word", 0.0, [point, lo, hi, se28, f64::NAN], &word);
    println!("open-int: MAIN B {point:+.4} [{lo:.4}..{hi:.4}], 2.8 SE {se28:.4}: {word}");

    f.put(
        "limit: interval ends within 60 s after the entry",
        &items,
        |i| i.end_after() <= 60_000,
        main_x,
        "",
    );
    f.put(
        "limit: it ends later",
        &items,
        |i| i.end_after() > 60_000,
        main_x,
        "",
    );
    f.put(
        "fell less the rest, nothing beside",
        &items,
        all,
        |i| vec![i.fell()],
        "label",
    );
    let labels: [(&str, Label); 6] = [
        ("long (a fall)", |i| i.lot.sd > 0),
        ("short (a rise)", |i| i.lot.sd < 0),
        ("fine step", |i| i.blow.fine == Some(true)),
        ("coarse step", |i| i.blow.fine == Some(false)),
        ("October", |i| i.lot.t_in < NOV_MS),
        ("November - December", |i| i.lot.t_in >= NOV_MS),
    ];
    for (name, keep) in labels {
        f.put(name, &items, keep, main_x, "label");
    }
    f.put(
        "the change in %, beside D (a slope)",
        &items,
        all,
        |i| vec![i.change(), i.depth()],
        "label",
    );
    f.put(
        "D alone on the same lots (R a tenfold)",
        &items,
        all,
        |i| vec![i.depth()],
        "label",
    );
    // the coin whose removal takes the slope furthest towards zero
    let coins: BTreeSet<&str> = items.iter().map(|i| i.lot.coin.as_str()).collect();
    let best = coins
        .iter()
        .map(|&c| {
            let obs: Vec<Obs> = items
                .iter()
                .filter(|i| i.lot.coin != c)
                .map(|i| (block(i.lot.t_in), vec![1.0, i.fell(), i.depth()], i.r()))
                .collect();
            (c, slope(&obs, 1, args.seed).0)
        })
        .max_by(|a, b| (a.1 * -point.signum()).total_cmp(&(b.1 * -point.signum())));
    if let Some((coin, _)) = best {
        f.put(
            "attack: without the coin that adds most",
            &items,
            |i| i.lot.coin != coin,
            main_x,
            coin,
        );
    }
    let before = |i: &Item<'_>| f64::from(u8::from(i.blow.own.prev.unwrap_or(0.0) < 0.0));
    f.put(
        "attack: the interval BEFORE in place of its own (known at the send)",
        &items,
        |i| i.blow.own.prev.is_some(),
        |i| vec![before(i), i.depth()],
        "",
    );
    f.put(
        "attack: its own beside the interval before",
        &items,
        |i| i.blow.own.prev.is_some(),
        |i| vec![i.fell(), before(i), i.depth()],
        "",
    );
    let got = shuffle(&items, args.seed);
    let low = got.partition_point(|&v| v <= point);
    f.row(
        "attack: the mark shuffled within the day",
        f64_from_usize(items.len()) / GRIDS,
        [
            got.iter().sum::<f64>() / f64_from_usize(got.len()),
            quantile(&got, 25),
            quantile(&got, 975),
            f64::NAN,
            f64::NAN,
        ],
        &format!(
            "share of shuffles at or below the real slope {:.4}",
            f64_from_usize(low) / f64_from_usize(got.len())
        ),
    );
    write(
        &args.out,
        "oi-main.tsv",
        "name lots point lo hi se28 p_one_sided note",
        &f.rows,
    )?;
    cells(&items, args)
}

/// The labels in cells: the four of deep / thin by fell / rose, the sides, the thirds of the change.
fn cells(items: &[Item<'_>], args: &Args) -> Result<()> {
    let mut rows = Vec::new();
    let mut put = |name: &str, keep: &dyn Fn(&Item<'_>) -> bool| {
        let v: Vec<&Item<'_>> = items.iter().filter(|i| keep(i)).collect();
        rows.push(cell_row(name, &v, args));
    };
    put("every", &|_| true);
    put("fell", &|i| i.change() < 0.0);
    put("rose or flat", &|i| i.change() >= 0.0);
    for (book, deep) in [("deep", true), ("thin", false)] {
        for (way, fell) in [("fell", true), ("rose", false)] {
            let cell =
                move |i: &Item<'_>| i.blow.deep() == Some(deep) && (i.change() < 0.0) == fell;
            put(&format!("{book}, {way}"), &cell);
            put(&format!("{book}, {way}, a rise (short)"), &|i| {
                cell(i) && i.lot.sd < 0
            });
            put(&format!("{book}, {way}, a fall (long)"), &|i| {
                cell(i) && i.lot.sd > 0
            });
            put(&format!("{book}, {way}, fine step"), &|i| {
                cell(i) && i.blow.fine == Some(true)
            });
        }
    }
    put("thin, a rise, over 1 % new positions", &|i| {
        i.blow.deep() == Some(false) && i.lot.sd < 0 && i.change() > 1.0
    });
    let by_change = sorted(items.iter().map(Item::change).collect());
    let (a, b) = (quantile(&by_change, 333), quantile(&by_change, 667));
    put(&format!("third 1: change under {a:.2} %"), &|i| {
        i.change() < a
    });
    put(&format!("third 2: {a:.2} to {b:.2} %"), &|i| {
        i.change() >= a && i.change() < b
    });
    put(&format!("third 3: {b:.2} % and more"), &|i| i.change() >= b);
    write(
        &args.out,
        "oi-cells.tsv",
        "name lots mean_r mean_lo mean_hi sum_r deposit_lots deposit_usd deposit_dd",
        &rows,
    )
}

pub fn run(args: &Args) -> Result<()> {
    let (_, days, lots) = load(&args.runs, &args.walk, &args.days)?;
    let mut base: Vec<&Lot> = lots.iter().filter(|l| l.cell == BASE).collect();
    base.sort_by(|a, b| (a.phase, a.t_in, &a.coin, a.sd).cmp(&(b.phase, b.t_in, &b.coin, b.sd)));
    let mut need = BTreeSet::new();
    for l in &base {
        for d in needed_days(l.t_blow) {
            need.insert((l.coin.clone(), d));
        }
    }
    std::fs::create_dir_all(&args.out)?;
    if args.need {
        let rows: Vec<String> = need
            .iter()
            .map(|(c, d)| format!("{c}\t{}", date_str(*d)))
            .collect();
        println!("open-int: {} coin-days", rows.len());
        return write(&args.out, "need.tsv", "coin day", &rows);
    }
    let mut blows = blows_of(&base, args, &days)?;
    let store = read_store(args, &need)?;
    for b in blows.values_mut() {
        if let Some(s) = store.series.get(&b.coin) {
            b.own = measure(s, b.t, LATE);
        }
        let day = b.t.div_euclid(DAY_MS);
        // the critic: no file of the day itself = unknown
        if let Some(own) = store.stored.get(&(b.coin.clone(), day)) {
            let mut rows = own.clone();
            if let Some(before) = store.stored.get(&(b.coin.clone(), day - 1)) {
                rows.extend_from_slice(before);
            } else if let Some(p) =
                file_of(args.metrics.get(..1).unwrap_or_default(), &b.coin, day - 1)
            {
                rows.extend(metrics_of(&p, &b.coin, day - 1)?);
            }
            b.critic = critic_measure(&rows, b.t);
        }
    }
    blind(&store, &blows, args)?;
    if args.blind {
        return Ok(());
    }
    results(&base, &blows, args)
}

#[cfg(test)]
#[path = "openint_tests.rs"]
mod tests;
