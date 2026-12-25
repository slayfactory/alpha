//! H-549 step 1: can our own money be had against the mark's wave (`kb/task/TK-1125/mark-fade-book-draft.md`). Rule 1's lots of the open
//! half against the stored books and against a draw of the coin-hours the store lacks, and the recorder's arrival stamps of the same lots.
//! Nothing of the closed half is read (stage `open` of `mark-fade`), no rule is tried: a cost.

pub(super) mod arrive;
mod books;
mod tables;

use super::lots::{lot, one, price, rule1, Fill};
use super::rec::way;
use super::report::{table, HOLD1};
use super::stats::{self, Val};
use super::{read, Read, Stage};
use alpha::wickentry::book::Book;
use anyhow::{bail, Context, Result};
use std::collections::BTreeSet;
use std::path::PathBuf;

pub struct Args {
    pub fade: super::Args,
    /// the stored books
    pub store: PathBuf,
    /// an empty directory: the drawn hours are answered from memory, nothing is written there
    pub scratch: PathBuf,
    /// coin-hours drawn from those without a stored book
    pub draw: usize,
    /// only the counts, the draw and the weight of 10 of its hours: no price of a book
    pub plan: bool,
}

const SEED: u64 = 20_261_225;
/// Ways in after the stamp; the first is the rule's.
pub const IN: [i64; 5] = [250, 300, 400, 500, 750];
pub const OUT: i64 = 10_000;
/// Our order's flight, and the latest moment the news may be in for the order to stand at + 250 ms.
pub const FLIGHT: i64 = 4;
pub const BY: f64 = 246.0;
/// Moment places of a lot: the ways in, the way out, the late way in.
pub const AT_OUT: usize = 5;
pub const AT_LATE: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Stored,
    Drawn,
    Neither,
}

/// The recorder's arrivals after the stamp, ms: the mark's row, the last futures print up to + 200 ms, and the recorder's own distance.
#[derive(Clone, Copy)]
pub struct Arrival {
    pub row: f64,
    pub print: f64,
    pub dist: f64,
}

impl Arrival {
    /// When both are with us, by the recorder less its distance.
    pub fn need(&self) -> f64 {
        self.row.max(self.print) - self.dist
    }

    pub fn known(&self) -> bool {
        self.row.is_finite() && self.print.is_finite() && self.dist.is_finite()
    }
}

/// The book found at one moment.
#[derive(Clone, Copy)]
pub struct Seen {
    pub book: Option<Book>,
}

pub struct Lot {
    pub coin: String,
    /// the coin's number, for the bands
    pub id: i64,
    pub s: i64,
    /// the row's way
    pub w: f64,
    /// the last price before the stamp
    pub r: f64,
    pub fine: bool,
    /// a live lot of the same side already open at our way in
    pub open: bool,
    /// none open then, one comes within 10 s: known only afterwards
    pub later: bool,
    /// 500 $ by the prints: the way in and out (% of `r`) and the lot before fees
    pub print_in: f64,
    pub print_out: f64,
    pub print_lot: f64,
    pub src: Source,
    pub arr: Arrival,
    /// the moment of the late way in
    pub late: Option<i64>,
    pub got: [Option<Seen>; 7],
}

impl Lot {
    pub fn buy(&self) -> bool {
        self.w < 0.0
    }

    pub fn moment(&self, at: usize) -> Option<i64> {
        match at {
            AT_OUT => Some(self.s + OUT),
            AT_LATE => self.late,
            _ => IN.get(at).map(|h| self.s + h),
        }
    }

    pub fn hour(&self, t: i64) -> i64 {
        t.div_euclid(crate::markevent::HOUR_MS)
    }

    pub fn day(&self) -> i64 {
        self.s.div_euclid(crate::markevent::DAY_MS)
    }

    /// A value of this lot as the bands read it: coin-day and 3-day block.
    pub fn val(&self, x: f64) -> Val {
        let d = self.day();
        (
            x,
            self.id * 100_000 + d,
            (d - crate::markevent::FIRST_DAY) / 3,
        )
    }
}

/// The next whole ms.
#[allow(clippy::cast_possible_truncation)]
fn whole_ms(t: f64) -> i64 {
    t.ceil() as i64
}

fn lots(a: &Args, data: &Read) -> Result<Vec<Lot>> {
    let live = table::live(&a.fade.lots)?;
    let recs = &data.recs;
    let mut out = Vec::new();
    for i in one(recs, 0, rule1, HOLD1) {
        let r = recs.get(i).context("a lot without a record")?;
        let w = way(r.moved);
        let fill = Fill::Big(250, OUT);
        let coin = data.name(r.coin).to_string();
        let beside = |f: &dyn Fn(i64, i64) -> bool| {
            live.get(&coin).is_some_and(|v| {
                v.iter()
                    .any(|l| (l.1 + w).abs() < 0.5 && f(l.0 - r.s, l.2 - r.s))
            })
        };
        let open = beside(&|from, to| from <= IN[0] && to > IN[0]);
        let later = !open && beside(&|from, _| from > IN[0] && from <= 10_000);
        out.push(Lot {
            s: r.s,
            w,
            r: r.r,
            fine: table::fine(r),
            open,
            later,
            print_in: price(r, fill, w, false),
            print_out: price(r, fill, w, true),
            print_lot: lot(r, fill, w),
            coin,
            id: i64::from(r.coin),
            src: Source::Neither,
            arr: Arrival {
                row: f64::NAN,
                print: f64::NAN,
                dist: f64::NAN,
            },
            late: None,
            got: [None; 7],
        });
    }
    Ok(out)
}

/// The coin-hours of these lots' rows.
fn hours<'a>(lots: impl Iterator<Item = &'a Lot>) -> BTreeSet<(String, i64)> {
    lots.map(|l| (l.coin.clone(), l.hour(l.s))).collect()
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, count: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let count = u64::try_from(count.max(1)).unwrap_or(1);
        usize::try_from(self.0 % count).unwrap_or(0)
    }
}

/// `n` of `pool` without return, by the page's seed.
pub fn draw(pool: &BTreeSet<(String, i64)>, n: usize) -> Vec<(String, i64)> {
    let mut all: Vec<(String, i64)> = pool.iter().cloned().collect();
    let mut rng = Rng(SEED);
    let n = n.min(all.len());
    for i in 0..n {
        let j = i + rng.below(all.len() - i);
        all.swap(i, j);
    }
    all.truncate(n);
    all
}

/// The two lines the page asks first: rule 1 by the prints for lots with a stored book and without.
fn by_prints(out: &mut String, lots: &[Lot]) {
    use std::fmt::Write as _;
    let _ = writeln!(
        out,
        "## Rule 1 by the prints (500 $, + 250 ms, after 0.07 %), by stored book"
    );
    for (name, keep) in tables::GROUPS {
        for (has, src) in [("with a book", true), ("without one", false)] {
            let part: Vec<&Lot> = lots
                .iter()
                .filter(|l| keep(l) && (l.src == Source::Stored) == src)
                .collect();
            let v: Vec<Val> = part
                .iter()
                .map(|l| l.val(l.print_lot - super::lots::FEE))
                .collect();
            let _ = writeln!(
                out,
                "{name}, {has}: lots {} | {}",
                part.len(),
                stats::band(&v).text()
            );
        }
    }
}

pub fn run(a: &Args) -> Result<String> {
    let started = std::time::Instant::now();
    if !matches!(a.fade.stage, Stage::Open) {
        bail!("the closed half is not read here");
    }
    std::fs::create_dir_all(&a.fade.out).with_context(|| a.fade.out.display().to_string())?;
    let data = read(&a.fade)?;
    let mut lots = lots(a, &data)?;
    eprintln!(
        "book: {} lots, {} s",
        lots.len(),
        started.elapsed().as_secs()
    );
    let mut notes = String::new();
    books::stored(a, &mut lots, false)?;
    by_prints(&mut notes, &lots);
    let pool = hours(lots.iter().filter(|l| l.src != Source::Stored));
    let drawn = draw(&pool, a.draw);
    {
        use std::fmt::Write as _;
        let held = lots.iter().filter(|l| l.src == Source::Stored).count();
        let _ = writeln!(
            notes,
            "\nlots {} | with every moment in the store {held} | coin-hours of the others {} | drawn {}",
            lots.len(),
            pool.len(),
            drawn.len()
        );
    }
    if a.plan {
        books::weigh(a, &lots, &drawn, &mut notes)?;
        arrive::weigh(&lots, &mut notes)?;
        std::fs::write(a.fade.out.join("plan.txt"), &notes)?;
        return Ok(notes);
    }
    let set: BTreeSet<&(String, i64)> = drawn.iter().collect();
    for l in &mut lots {
        if l.src != Source::Stored && set.contains(&(l.coin.clone(), l.hour(l.s))) {
            l.src = Source::Drawn;
        }
    }
    arrive::arrivals(&mut lots, a.fade.threads, &mut notes)?;
    for l in &mut lots {
        let need = l.arr.need();
        if l.arr.known() && need > BY {
            // the late order: sent when both are in, at the exchange one flight later
            if need < 9_000.0 {
                l.late = Some(l.s + whole_ms(need) + FLIGHT);
            }
        }
    }
    books::stored(a, &mut lots, true)?;
    let held = books::drawn(a, &mut lots, &mut notes)?;
    let weight = crate::markevent::n(pool.len()) / crate::markevent::n(drawn.len().max(1));
    let text = tables::all(a, &lots, weight, held, &notes)?;
    std::fs::write(a.fade.out.join("book.txt"), &text)?;
    Ok(format!(
        "{} lots -> {}, {} s",
        lots.len(),
        a.fade.out.join("book.txt").display(),
        started.elapsed().as_secs()
    ))
}
