//! TK-1125 / H-542 (PS-1552): is the money before our stop still there when the price comes back (`alpha-look pulled`; owner «возможно
//! это работает алгос и нужно что то поискать в стакане», «порассуждать над отменой сценария», «таймер мне совсем не нравится»).
//!
//! Object: the live lots of cell 1504 (1700 in the stored run) with a mark `behind`, filled later than 24 ms after the send. `left` =
//! the $ between the extreme and the stop in the last book stamped at or before the fill less 4 ms and after the send, over `behind`.
//! One test: our stop hit within 1 s after the fill, lower third of `left` less the upper, `behind`, the depth, the side, the blow class,
//! the month and the time to the fill held. The first stage reads the books and writes what is known before the fill; the second joins
//! the exits to those rows.

mod books;
mod tables;

use crate::behind::{read_orders, read_stops, study_day};
use crate::spent::{grid, read_marks};
use alpha::wickentry::book::tsv;
use anyhow::{ensure, Context, Result};
use books::Seen;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const BIG: u32 = 1700;
const GRIDS: f64 = 4.0;
/// Filled later than this after the send: the order could be taken back.
const EARLY_MS: i64 = 24;
const HOUR_MS: i64 = 3_600_000;
/// 1 October 2026
const FIRST_DAY: i64 = 20_727;
/// 18 December 2026
const LAST_DAY: i64 = 20_805;

pub struct Args {
    pub runs: Vec<PathBuf>,
    /// the mended walk of cells 1700 and 1701
    pub walk: PathBuf,
    pub days: PathBuf,
    /// PS-1529's `passport-marks.tsv`: the marks of cell 1504
    pub b_marks: PathBuf,
    pub store: PathBuf,
    pub tape: PathBuf,
    pub out: PathBuf,
    pub threads: usize,
    /// join the exits to the rows of the first stage
    pub test: bool,
}

fn f(x: i64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let y = x as f64;
    y
}

fn n(x: usize) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let y = x as f64;
    y
}

#[derive(Clone, Debug)]
struct Lot {
    phase: u32,
    grid: usize,
    coin: String,
    sd: i8,
    send: i64,
    t_fill: i64,
    blow: f64,
    fine: bool,
    /// log10 $ between the extreme and the stop, as stored; `None` = no mark
    behind: Option<f64>,
    depth: f64,
    extreme: f64,
    price: f64,
    stop: f64,
    seen: Seen,
}

impl Lot {
    fn long(&self) -> bool {
        self.sd > 0
    }
    fn day(&self) -> i64 {
        study_day(self.t_fill)
    }
    fn month(&self) -> usize {
        let d = self.day() - FIRST_DAY;
        usize::from(d >= 31) + usize::from(d >= 61)
    }
    /// 3 - 3.5, 3.5 - 4, 4 - 5, 5 - 7, 7 % and more
    fn class(&self) -> usize {
        [3.5, 4.0, 5.0, 7.0]
            .iter()
            .filter(|&&x| self.blow >= x)
            .count()
    }
    /// up to 250 ms from the send, up to 1 s, later
    fn wait(&self) -> usize {
        let w = self.t_fill - self.send;
        usize::from(w > 250) + usize::from(w > 1_000)
    }
    fn late(&self) -> bool {
        self.t_fill - self.send > EARLY_MS
    }
    fn before(&self) -> Option<f64> {
        self.behind.map(|x| 10f64.powf(x))
    }
    /// log10 of the $ of `now` over the mark
    fn over(&self, now: f64) -> Option<f64> {
        let b = self.behind?;
        now.is_finite().then(|| now.max(1.0).log10() - b)
    }
    fn left(&self) -> Option<f64> {
        self.over(self.seen.now)
    }
    fn lowest(&self) -> Option<f64> {
        self.over(self.seen.lowest)
    }
}

/// (grid, coin, side, send) -> (behind, depth, fine)
type Marks = HashMap<(usize, String, i8, i64), (Option<f64>, f64, bool)>;

/// Every filled live lot of the seen days, with its mark where it has one.
fn build(a: &Args) -> Result<Vec<Lot>> {
    let orders = read_orders(&a.runs)?;
    let stops = read_stops(&a.runs, BIG)?;
    let marks: Marks = read_marks(&a.b_marks, BIG, "t_send")?
        .into_iter()
        .map(|((_, g, coin, sd, send), behind, depth, fine)| {
            ((g, coin, sd, send), (behind, depth, fine))
        })
        .collect();
    let mut out = Vec::new();
    for o in orders.iter().filter(|o| o.cell == BIG && o.filled) {
        if !(FIRST_DAY..=LAST_DAY).contains(&study_day(o.t_gone)) {
            continue;
        }
        let g = grid(&o.phase.to_string())?;
        let send = o.send();
        let mark = marks.get(&(g, o.coin.clone(), o.sd, send));
        let r_pct = stops
            .get(&(o.phase, o.coin.clone(), o.sd, o.t_gone))
            .with_context(|| format!("no stop for {} at {}", o.coin, o.t_gone))?;
        out.push(Lot {
            phase: o.phase,
            grid: g,
            coin: o.coin.clone(),
            sd: o.sd,
            send,
            t_fill: o.t_gone,
            blow: o.blow,
            fine: mark.is_some_and(|m| m.2),
            behind: mark.and_then(|m| m.0),
            depth: mark.map_or(0.0, |m| m.1),
            extreme: o.extreme,
            price: o.price,
            stop: o.price * (1.0 - f64::from(o.sd) * r_pct / 100.0),
            seen: Seen::default(),
        });
    }
    ensure!(!out.is_empty(), "no lot of the object");
    out.sort_by(|a, b| (a.send, &a.coin, a.phase).cmp(&(b.send, &b.coin, b.phase)));
    Ok(out)
}

const ROWS_HEAD: &str = "phase\tcoin\tsd\tsend\tstored\tbooks\tage\tbefore_book\tnow\tlowest\tlowest_at\tdepth_send\tdepth_now\tcalm0\tcalm1\tbounce\tbest_send\tbest_now\tprints\tusd\tbeyond\n";

fn write_rows(lots: &[&Lot]) -> String {
    let mut out = String::from(ROWS_HEAD);
    for l in lots {
        let s = &l.seen;
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            l.phase,
            l.coin,
            l.sd,
            l.send,
            u8::from(s.stored),
            s.books,
            s.age,
            s.before_book,
            s.now,
            s.lowest,
            s.lowest_at,
            s.depth_send,
            s.depth_now,
            s.calm.0,
            s.calm.1,
            s.bounce,
            s.best_send,
            s.best_now,
            s.prints,
            s.usd,
            s.beyond,
        );
    }
    out
}

/// The rows of the first stage back onto the late lots with a mark.
fn read_rows(path: &Path, lots: &mut [Lot]) -> Result<()> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "phase",
            "coin",
            "sd",
            "send",
            "stored",
            "books",
            "age",
            "before_book",
            "now",
            "lowest",
            "lowest_at",
            "depth_send",
            "depth_now",
            "calm0",
            "calm1",
            "bounce",
            "best_send",
            "best_now",
            "prints",
            "usd",
            "beyond",
        ],
    )?;
    let mut rows: HashMap<(u32, String, i8, i64), Seen> = HashMap::new();
    for line in lines {
        let line = line?;
        let [phase, coin, sd, send, stored, books, age, before_book, now, lowest, lowest_at, depth_send, depth_now, calm0, calm1, bounce, best_send, best_now, prints, usd, beyond] =
            tsv::fields(&line, &at)?;
        rows.insert(
            (
                tsv::parse(phase)?,
                coin.into(),
                tsv::parse(sd)?,
                tsv::parse(send)?,
            ),
            Seen {
                stored: stored == "1",
                books: tsv::parse(books)?,
                age: tsv::parse(age)?,
                before_book: tsv::parse(before_book)?,
                now: tsv::parse(now)?,
                lowest: tsv::parse(lowest)?,
                lowest_at: tsv::parse(lowest_at)?,
                depth_send: tsv::parse(depth_send)?,
                depth_now: tsv::parse(depth_now)?,
                calm: (tsv::parse(calm0)?, tsv::parse(calm1)?),
                bounce: tsv::parse(bounce)?,
                best_send: tsv::parse(best_send)?,
                best_now: tsv::parse(best_now)?,
                prints: tsv::parse(prints)?,
                usd: tsv::parse(usd)?,
                beyond: tsv::parse(beyond)?,
            },
        );
    }
    for l in lots.iter_mut().filter(|l| l.late() && l.behind.is_some()) {
        l.seen = *rows
            .get(&(l.phase, l.coin.clone(), l.sd, l.send))
            .with_context(|| format!("no row for {} at {}", l.coin, l.send))?;
    }
    Ok(())
}

/// The first stage writes `rows.tsv` and `blind.tsv`; the second `test.tsv`, `thirds.tsv`, `outside.tsv`, `hand.txt`.
pub fn run(a: &Args) -> Result<String> {
    let mut lots = build(a)?;
    std::fs::create_dir_all(&a.out)?;
    let save = |name: &str, text: String| std::fs::write(a.out.join(name), text);
    let rows = a.out.join("rows.tsv");
    let exits = tables::Exits::read(a)?;
    if a.test {
        read_rows(&rows, &mut lots)?;
        return tables::test(a, &lots, &exits);
    }
    let mut late: Vec<Lot> = lots
        .iter()
        .filter(|l| l.late() && l.behind.is_some())
        .cloned()
        .collect();
    let cost = books::read(a, &mut late)?;
    save("rows.tsv", write_rows(&late.iter().collect::<Vec<_>>()))?;
    // read back, so that the blind tables and the test read the same rows
    read_rows(&rows, &mut lots)?;
    let text = tables::blind(&lots, &cost, &exits)?;
    save("blind.tsv", text)?;
    Ok(format!(
        "{:.2} late lots a grid; coin-hours {} (store {}, fetched {}, absent {}), {:.0} MB",
        n(late.len()) / GRIDS,
        cost.hours,
        cost.stored,
        cost.fetched,
        cost.absent,
        f(i64::try_from(cost.bytes).unwrap_or(0)) / 1e6,
    ))
}
