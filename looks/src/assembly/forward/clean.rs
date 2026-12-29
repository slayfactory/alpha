//! TK-1125 `clean-2025/prereg.md`: one range, the frozen sets, the columns beside them, G (set 2 under the
//! brake, `clean/brake.rs`), under `--set-cells` H-633's sticks beside set 2 (rows SET and H) and the marks; no search. `--health` prints
//! the counts alone, before any $. The rules of the reading (empty book, open lot, 10 - 11 October, sends with no book) are
//! applied here to every set alike.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use anyhow::{ensure, Context, Result};
use chrono::NaiveDate;

mod brake;

use super::widths::{blocks, drawn, sets};
use super::{prepare, risk_reward, Part1, Set, DEPOSIT_USD};
use crate::assembly::read::{Cell, Range};
use crate::assembly::rows::{dealt, losing_run, sticks, trades, Prep};
use crate::assembly::{cells_at, Args, Beside};
use crate::fastturn::money::{count, month, stats, Stats};
use crate::riskset::lots::{Lot, DAY_MS, HOUR_MS};
use crate::riskset::money::{granted_in, scale, scale_by, Trade, GRIDS};

const DRAWS: usize = 4_000;
/// The draw in twenty of the bad case, per mille.
const BAD: usize = 950;
/// The third taken early at 1.5 R: the place in `read::PLACES`.
const THIRD: Part1 = Part1 {
    place: 5,
    share: 1.0 / 3.0,
};
/// The limit 0.25 % better, 100 ms: the sale in `read::STOPS`.
const LIMIT: usize = 3;
/// G's mark against set 2 (`clean-2025.md`, read from `g-widths.tsv` of the seen days): keep = largest fall and bad case at most
/// these parts of set 2's, $ per $ of bad case at least `G_PER_BAD` of set 2's, risk / reward not below by more; drop = fall not smaller, or $ per $ of bad case below set 2's.
const G_FALL: f64 = 0.9;
const G_BAD: f64 = 0.9;
const G_PER_BAD: f64 = 1.10;
const G_RR: f64 = 0.10;
/// Row H against G (`tk1125-critic-2026-12-29-small-sticks.md` § 7, word for word): keep = $ at least G's + 670, $ per $ of bad
/// case at least 1.10 of G's and risk / reward at least 1.8; drop = $ not above G's, or $ per $ of bad case below G's.
const H_USD_OVER_G: f64 = 670.0;
const H_PER_BAD_OF_G: f64 = 1.10;
const H_REWARD: f64 = 1.8;
/// The fills the owner doubts, ms from the arrival: their share of a row's $ and the row without them are printed, no mark.
const FAST: [i64; 2] = [1, 4];
/// February - July as the pages hold sets 1 - 5, $: other lots stop the run.
const GATE: (&str, [(&str, f64); 5]) = (
    "2026-02-01_2026-07-31",
    [
        ("live", 2_118.0),
        ("v4", 4_608.0),
        ("v4 limit 0.25", 4_687.0),
        ("autumn", 3_853.0),
        ("v4 third 1.5R", 4_630.0),
    ],
);

fn day_of(year: i32, month: u32, day: u32) -> i64 {
    NaiveDate::from_ymd_opt(year, month, day).map_or(0, crate::fastturn::load::day_of)
}

/// A lot of version 4's family: what it keeps of version 4 and what the steps add.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Version {
    pub still: bool,
    pub limit: bool,
    pub third: bool,
    /// both borders doubled, for every lot (mark F)
    pub wide: bool,
}

const fn version(still: bool, limit: bool, third: bool, wide: bool) -> Version {
    Version {
        still,
        limit,
        third,
        wide,
    }
}

/// Set 2 as frozen.
const V4: Version = version(true, false, false, false);

impl Version {
    /// The plan's name of the set or column.
    fn name(self) -> String {
        let n = match (self.still, self.limit, self.third) {
            (true, false, false) => "2",
            (false, false, false) => "2n",
            (true, true, false) => "3",
            (false, true, false) => "7",
            (true, false, true) => "5",
            (false, false, true) => "8",
            (true, true, true) => "6",
            (false, true, true) => "9",
        };
        match (self.wide, n) {
            (false, _) => n.to_string(),
            (true, "2") => "F".to_string(),
            (true, _) => format!("{n}F"),
        }
    }

    fn set(self, v4: Set) -> Set {
        let part = |own| if self.third { Some(THIRD) } else { own };
        Set {
            still: v4.still.filter(|_| self.still),
            stop: if self.limit { Some(LIMIT) } else { v4.stop },
            long: part(v4.long),
            short: part(v4.short),
            ..v4
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Column {
    Live,
    Autumn,
    V(Version),
    /// G: set 2 under the launch brake on the fixed 500 $
    Braked,
    /// H-633, under `--set-cells` alone: set 2 and S, the sticks of 3 - 5 %, in one deposit; `true` = row H, under the brake
    Beside(bool),
}

impl Column {
    fn name(self) -> String {
        match self {
            Column::Live => "1 live".to_string(),
            Column::Autumn => "4 autumn".to_string(),
            Column::V(v) => v.name(),
            Column::Braked => "G".to_string(),
            Column::Beside(braked) => if braked { "H" } else { "SET" }.to_string(),
        }
    }

    fn braked(self) -> bool {
        matches!(self, Column::Braked | Column::Beside(true))
    }

    /// Sets 1 - 5, the five columns beside them and F, F's border on each other version, then G; with the sticks, SET and H.
    fn all(beside: bool) -> Vec<Column> {
        let v = |still, limit, third, wide| Column::V(version(still, limit, third, wide));
        let mut out = vec![
            Column::Live,
            v(true, false, false, false),
            v(true, true, false, false),
            Column::Autumn,
            v(true, false, true, false),
        ];
        out.extend([
            v(false, false, false, false),
            v(true, true, true, false),
            v(false, true, false, false),
            v(false, false, true, false),
            v(false, true, true, false),
            v(true, false, false, true),
        ]);
        for (still, limit, third) in [
            (false, false, false),
            (true, true, false),
            (false, true, false),
            (true, false, true),
            (false, false, true),
            (true, true, true),
            (false, true, true),
        ] {
            out.push(v(still, limit, third, true));
        }
        out.push(Column::Braked);
        if beside {
            out.extend([Column::Beside(false), Column::Beside(true)]);
        }
        out
    }
}

/// What a reading leaves out.
#[derive(Clone, Copy, Default)]
struct Cut {
    /// an empty-book sale against us costs the lot's whole size; off: it is charged at the exit's print
    worst: bool,
    /// the lots filled on 10 and 11 October 2025 UTC
    liquidation: bool,
    /// the lots whose send had no picture of the book
    no_book: bool,
    /// every lot filled before 1 October 2025
    from_october: bool,
}

impl Cut {
    /// Whether a lot filled at `t_in`, its send with a picture of the book or none, stays.
    fn keeps(self, t_in: i64, book: bool) -> bool {
        let day = t_in.div_euclid(DAY_MS);
        let out = self.liquidation && (day_of(2025, 10, 10)..=day_of(2025, 10, 11)).contains(&day)
            || self.no_book && !book
            || self.from_october && day < day_of(2025, 10, 1);
        !out
    }
}

const AS_IS: Cut = Cut {
    worst: true,
    liquidation: false,
    no_book: false,
    from_october: false,
};

/// One lot's place in a book.
type Fill = (u32, String, i8, i64);

fn fill(l: &Lot) -> Fill {
    (l.grid, l.coin.clone(), l.sd, l.t_in)
}

struct Reading<'a> {
    range: &'a Range,
    flight: i64,
    /// version 4
    v4: Set,
    autumn: Set,
    /// the draws of the range's 3-day blocks, one for every set
    picks: Vec<Vec<i64>>,
    threads: usize,
    /// the flight that carries the marks
    main: i64,
    /// H-633: the sticks' cells, as `--set-cells` read them
    beside: Option<(&'a Range, Beside)>,
}

impl<'a> Reading<'a> {
    fn new(
        range: &'a Range,
        beside: Option<(&'a Range, Beside)>,
        (flight, main): (i64, i64),
        threads: usize,
    ) -> Result<Reading<'a>> {
        let named = sets();
        let get = |name: &str| {
            named
                .iter()
                .find(|s| s.0 == name)
                .map(|s| s.1)
                .with_context(|| format!("no set {name}"))
        };
        Ok(Reading {
            v4: get("v4")?,
            autumn: get("autumn")?,
            range,
            flight,
            main,
            // 28 June only warms: no lot of the first day is read
            picks: picks(range.first + 1, range.last),
            threads,
            beside,
        })
    }

    fn set(&self, c: Column) -> (Set, bool) {
        match c {
            Column::Live => (Set::default(), false),
            Column::Autumn => (self.autumn, false),
            Column::V(v) => (v.set(self.v4), v.wide),
            Column::Braked | Column::Beside(_) => (self.v4, false),
        }
    }

    fn cell(&self, near: bool) -> Result<&'a Cell> {
        let range: &'a Range = self.range;
        range
            .cell(self.flight, near, false)
            .with_context(|| format!("no cell at {} ms", self.flight))
    }

    /// A cell of the sticks' reading by its id.
    fn other(&self, id: u32) -> Result<&'a Cell> {
        let (range, _) = self.beside.context("no --set-cells")?;
        range
            .cells
            .iter()
            .find(|c| c.id == id)
            .with_context(|| format!("no cell {id} of the sticks' reading"))
    }

    /// S's cell at the reading's own flight.
    fn small_cell(&self) -> Result<&'a Cell> {
        let (_, cells) = self.beside.context("no --set-cells")?;
        ensure!(cells.s.0 == self.flight, "--set-cells: S at another flight");
        self.other(cells.s.1)
    }

    fn preps(&self, column: Column, cut: Cut) -> Result<Vec<Prep>> {
        let (set, wide) = self.set(column);
        if matches!(column, Column::Beside(_)) {
            return self.together(self.cell(set.near)?, self.small_cell()?, cut);
        }
        Ok(Self::preps_of(self.cell(set.near)?, &set, wide, cut))
    }

    /// Set 2's lots of one cell and S's of another: set 2's first, so at one ms on one coin it is taken before the stick.
    fn together(&self, v4: &Cell, s: &Cell, cut: Cut) -> Result<Vec<Prep>> {
        let mut out = Self::preps_of(v4, &self.v4, false, cut);
        out.extend(self.sticks(s, cut)?);
        Ok(out)
    }

    /// S's lots: version 4's order for list coins on the sticks' cell, sieved (`rows/sticks.rs`), under the same rules.
    fn sticks(&self, cell: &Cell, cut: Cut) -> Result<Vec<Prep>> {
        let set = Set {
            still: None,
            ..self.v4
        };
        let mut out = Vec::new();
        for mut p in Self::preps_of(cell, &set, false, cut) {
            if sticks::sieved(cell, p.at)? {
                p.stick = true;
                out.push(p);
            }
        }
        Ok(out)
    }

    fn preps_of(cell: &Cell, set: &Set, wide: bool, cut: Cut) -> Vec<Prep> {
        let mut out = prepare(cell, set, None);
        for p in &mut out {
            if let Some(read) = cell.reads.get(p.at) {
                if let Some(net) = read.open {
                    p.lot.net = net;
                }
                if let Some(e) = read.empty(set.stop) {
                    if cut.worst && e.against {
                        // isolated margin at 1x: the whole lot and nothing more
                        (p.lot.net, p.take) = (-1.0, None);
                    } else {
                        p.lot.net = e.at_print;
                    }
                }
            }
            if wide {
                p.size = p.lot.size * scale_by(&p.lot, 2.0);
            }
        }
        out.retain(|p| p.size > 0.0 && cut.keeps(p.lot.t_in, p.lot.book));
        out
    }

    /// A column's trades on its deposit: under the brake, with the sticks held apart, or as the deposit takes them.
    fn dealing<'p>(column: Column, prep: &'p [Prep]) -> Vec<Trade<'p>> {
        if column.braked() || matches!(column, Column::Beside(_)) {
            brake::Deposits::new(prep).trades(column.braked()).0
        } else {
            dealt(prep, 1.0)
        }
    }

    fn num(&self, column: Column, cut: Cut) -> Result<Num> {
        if column.braked() {
            return self.redealt(column, cut);
        }
        let prep = self.preps(column, cut)?;
        let book = Self::dealing(column, &prep);
        self.closed(&book)
    }

    /// The numbers of dealt trades, the bad case by drawing their 3-day blocks again.
    fn closed(&self, book: &[Trade<'_>]) -> Result<Num> {
        let s = stats(&self.cell(false)?.study.cases, book);
        let by_block = blocks(book);
        let mut falls: Vec<f64> = self.picks.iter().map(|p| drawn(&by_block, p)[1]).collect();
        falls.sort_by(f64::total_cmp);
        let bad = falls
            .get((falls.len() * BAD / 1_000).min(falls.len().saturating_sub(1)))
            .copied()
            .unwrap_or(f64::NAN);
        Ok(Num {
            usd: s.usd,
            fall: 100.0 * s.fall / DEPOSIT_USD,
            rr: risk_reward(&s),
            bad,
            cut: 0,
        })
    }

    /// The numbers of G and of the set it is against: the bad case with the deposit dealt again inside every draw, G's under the
    /// brake. The same draws for both.
    fn redealt(&self, column: Column, cut: Cut) -> Result<Num> {
        self.replayed(&self.preps(column, cut)?, column.braked())
    }

    fn replayed(&self, prep: &[Prep], braked: bool) -> Result<Num> {
        let deposits = brake::Deposits::new(prep);
        let (book, smaller) = deposits.trades(braked);
        let s = stats(&self.cell(false)?.study.cases, &book);
        Ok(Num {
            usd: s.usd,
            fall: 100.0 * s.fall / DEPOSIT_USD,
            rr: risk_reward(&s),
            bad: deposits.bad(braked, self.range.first + 1, &self.picks, self.threads)?,
            cut: smaller,
        })
    }
}

/// The 3-day blocks of the range's days, drawn again as many times as there are, [`DRAWS`] times.
fn picks(first: i64, last: i64) -> Vec<Vec<i64>> {
    let keys: Vec<i64> = (first..=last)
        .map(|d| d.div_euclid(3))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let n = u64::try_from(keys.len().max(1)).unwrap_or(1);
    let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
    (0..DRAWS)
        .map(|_| {
            (0..keys.len())
                .filter_map(|_| {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    keys.get(usize::try_from(x % n).unwrap_or(0)).copied()
                })
                .collect()
        })
        .collect()
}

/// What a mark compares: $, the largest fall and the bad case in % of 500 $, risk / reward; of G, the lots it sent smaller.
#[derive(Clone, Copy)]
pub(super) struct Num {
    usd: f64,
    fall: f64,
    rr: f64,
    bad: f64,
    cut: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mark {
    A,
    B,
    C,
    D,
    F,
    E,
    G,
    H,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Verdict {
    Keep,
    Drop,
    /// too few to say
    Few,
}

/// The $ bars of marks A - E at one road: `own` and `a` = mark A's two, `d` = how much lower D's $ may be.
#[derive(Debug)]
pub(super) struct Bars {
    own: f64,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
}

/// `prereg.md`: the half-widths of February - July's draws on each road's lots (`--forward --widths`), rounded to ten.
pub(super) const BARS_4: Bars = Bars {
    own: 820.0,
    a: 450.0,
    b: 390.0,
    c: 50.0,
    d: 40.0,
    e: 450.0,
};
pub(super) const BARS_7: Bars = Bars {
    own: 690.0,
    a: 410.0,
    b: 280.0,
    c: 60.0,
    d: 40.0,
    e: 450.0,
};

/// The bars of the road a pass is read at: `--flights`, which on the main pass is `--main-flight` (the srv script's `MAIN`).
pub(super) fn bars(flight: i64) -> &'static Bars {
    if flight == 4 {
        &BARS_4
    } else {
        &BARS_7
    }
}

/// The table of `prereg.md`, thresholds unrounded: `x` = the set the mark asks about, `y` = the one it is against.
pub(super) fn judge(mark: Mark, x: Num, y: Num, bar: &Bars) -> Verdict {
    let d = x.usd - y.usd;
    let (keep, drop) = match mark {
        Mark::A => (
            x.usd >= bar.own && d >= bar.a && x.fall <= y.fall && x.rr >= y.rr,
            x.usd <= 0.0 || d <= 0.0 || (x.fall - y.fall > 4.0 && x.rr < y.rr),
        ),
        Mark::B => (d >= bar.b && x.fall - y.fall <= 4.0, d <= 0.0),
        Mark::C => (d >= bar.c && x.fall <= y.fall, d <= 0.0),
        Mark::D => (
            x.rr > y.rr && x.fall <= y.fall && d >= -bar.d,
            x.rr < y.rr && x.fall > y.fall,
        ),
        // no «too few»: any one of the four fails and it is dropped
        Mark::F => {
            let keep = x.fall <= y.fall
                && x.bad <= y.bad
                && x.rr >= y.rr
                && x.usd * y.bad / x.bad >= y.usd;
            (keep, !keep)
        }
        Mark::E => (d >= bar.e, d <= 0.0),
        // a brake that never cut a lot has not been seen at work, and a ratio of losses says nothing
        Mark::G if x.cut == 0 || y.usd <= 0.0 => (false, false),
        Mark::G => (
            x.fall <= G_FALL * y.fall
                && x.bad <= G_BAD * y.bad
                && x.usd / x.bad >= G_PER_BAD * (y.usd / y.bad)
                && x.rr >= y.rr - G_RR,
            x.fall >= y.fall || x.usd / x.bad < y.usd / y.bad,
        ),
        // `x` = H, `y` = G: $ per $ of bad case, both bad cases in % of the same 500 $
        Mark::H => (
            x.usd >= y.usd + H_USD_OVER_G
                && x.usd / x.bad >= H_PER_BAD_OF_G * (y.usd / y.bad)
                && x.rr >= H_REWARD,
            x.usd <= y.usd || x.usd / x.bad < y.usd / y.bad,
        ),
    };
    if keep {
        Verdict::Keep
    } else if drop {
        Verdict::Drop
    } else {
        Verdict::Few
    }
}

/// A keep must hold in every one of `also` too; a drop or «too few» is read as it is.
pub(super) fn held(on: Verdict, also: &[Verdict]) -> Verdict {
    if on == Verdict::Keep && also.iter().any(|&v| v != Verdict::Keep) {
        Verdict::Few
    } else {
        on
    }
}

/// A mark that changes with the empty-book lots at their exit print is «too few to say».
pub(super) fn both_ways(on: Verdict, off: Verdict) -> Verdict {
    if on == off {
        on
    } else {
        Verdict::Few
    }
}

/// The version the steps B, C, D lead to: the still coin stays unless B drops it, C and D add only on a keep.
pub(super) fn led_to(b: Verdict, c: Verdict, d: Verdict) -> Version {
    version(
        b != Verdict::Drop,
        c == Verdict::Keep,
        d == Verdict::Keep,
        false,
    )
}

/// The mark's verdict by all its rules, and the lines that say how it came.
fn read_mark(
    r: &Reading<'_>,
    mark: Mark,
    x: Column,
    y: Column,
    out: &mut String,
) -> Result<Verdict> {
    let mut by_rule = [Verdict::Few; 2];
    for (worst, slot) in [true, false].into_iter().zip(&mut by_rule) {
        let mut said = Vec::new();
        let mut cuts = vec![
            ("as is", Cut { worst, ..AS_IS }),
            (
                "without 10 - 11 October",
                Cut {
                    worst,
                    liquidation: true,
                    ..AS_IS
                },
            ),
        ];
        if mark == Mark::A {
            cuts.push((
                "without sends with no book",
                Cut {
                    worst,
                    no_book: true,
                    ..AS_IS
                },
            ));
        }
        for (name, cut) in cuts {
            let (a, b) = if matches!(mark, Mark::G | Mark::H) {
                (r.redealt(x, cut)?, r.redealt(y, cut)?)
            } else {
                (r.num(x, cut)?, r.num(y, cut)?)
            };
            let v = judge(mark, a, b, bars(r.flight));
            said.push(v);
            let _ = writeln!(
                out,
                "{mark:?}\t{} - {}\tempty book {}\t{name}\t$ {:.2} / {:.2} ({:+.2})\tfall % {:.3} / {:.3}\trr {:.4} / {:.4}\tbad % {:.3} / {:.3}\t{v:?}",
                x.name(),
                y.name(),
                if worst { "at its worst" } else { "at the print" },
                a.usd,
                b.usd,
                a.usd - b.usd,
                a.fall,
                b.fall,
                a.rr,
                b.rr,
                a.bad,
                b.bad
            );
        }
        let (first, rest) = said.split_first().context("a mark with no reading")?;
        *slot = held(*first, rest);
    }
    let [on, off] = by_rule;
    let v = both_ways(on, off);
    let _ = writeln!(out, "{mark:?}\tmark\t{v:?}");
    Ok(v)
}

/// The word of a pass at another delay than the main one, read only after a dropped A: `a` = mark A there.
fn other_road(a: Verdict) -> &'static str {
    if a == Verdict::Keep {
        "too few to say: the road decides, nothing is adopted"
    } else {
        "the drop stands"
    }
}

fn marks(r: &Reading<'_>) -> Result<String> {
    let mut out = String::new();
    let v = Column::V;
    let a = read_mark(r, Mark::A, v(V4), Column::Live, &mut out)?;
    // another flight is read only after a dropped A, and for A alone: it can unsay the drop, never keep
    if r.flight != r.main {
        let _ = writeln!(out, "A at {} ms\t{}", r.flight, other_road(a));
        return Ok(out);
    }
    let without = version(false, false, false, false);
    let b = read_mark(r, Mark::B, v(V4), v(without), &mut out)?;
    let m1 = led_to(b, Verdict::Few, Verdict::Few);
    let with_limit = Version { limit: true, ..m1 };
    let c = read_mark(r, Mark::C, v(with_limit), v(m1), &mut out)?;
    let m2 = led_to(b, c, Verdict::Few);
    let with_third = Version { third: true, ..m2 };
    let d = read_mark(r, Mark::D, v(with_third), v(m2), &mut out)?;
    let wide = Version { wide: true, ..V4 };
    let f = read_mark(r, Mark::F, v(wide), v(V4), &mut out)?;
    let e = read_mark(r, Mark::E, Column::Autumn, Column::Live, &mut out)?;
    let _ = writeln!(
        out,
        "marks\tA {a:?}\tB {b:?}\tC {c:?}\tD {d:?}\tF {f:?}\tE {e:?} (decides nothing)"
    );
    if a == Verdict::Keep {
        let led = Version {
            wide: f == Verdict::Keep,
            ..led_to(b, c, d)
        };
        let again = read_mark(r, Mark::A, v(led), Column::Live, &mut out)?;
        let _ = writeln!(
            out,
            "steps lead to {}, A of it against live: {again:?}",
            led.name()
        );
        let robot = if again == Verdict::Keep { led } else { V4 };
        let _ = writeln!(out, "the robot is written to {}", robot.name());
    } else {
        let _ = writeln!(out, "A not kept: B, C, D, F change nothing");
    }
    // 1 October - 11 December alone: printed, no mark of its own
    for (mark, x, y) in [
        (Mark::A, v(V4), Column::Live),
        (Mark::B, v(V4), v(without)),
        (Mark::C, v(with_limit), v(m1)),
        (Mark::D, v(with_third), v(m2)),
        (Mark::E, Column::Autumn, Column::Live),
    ] {
        let cut = Cut {
            from_october: true,
            ..AS_IS
        };
        let (a, b) = (r.num(x, cut)?, r.num(y, cut)?);
        let _ = writeln!(
            out,
            "from 1 October\t{mark:?}\t{} - {}\t$ {:.2} / {:.2} ({:+.2})\tfall % {:.3} / {:.3}\trr {:.4} / {:.4}",
            x.name(),
            y.name(),
            a.usd,
            b.usd,
            a.usd - b.usd,
            a.fall,
            b.fall,
            a.rr,
            b.rr
        );
    }
    let (four, one) = (r.num(v(V4), AS_IS)?, r.num(Column::Live, AS_IS)?);
    let _ = writeln!(
        out,
        "said\tversion 4 $ {:.2}\tversion 4 - live $ {:+.2}\tfall over 20 % of 500: {}\trr under 1.6: {}\tlosing run over 12: {}",
        four.usd,
        four.usd - one.usd,
        four.fall > 20.0,
        four.rr < 1.6,
        losing_run(&dealt(&r.preps(v(V4), AS_IS)?, 1.0)) > 12
    );
    let g = braked(r, a, &mut out)?;
    if r.beside.is_some() {
        row_h(r, a, g, &mut out)?;
    }
    fast_fills(r, &mut out)?;
    Ok(out)
}

/// G's lines, after every other: its mark against set 2, read beside A alone, 1 October - 11 December, the switch-off line.
fn braked(r: &Reading<'_>, a: Verdict, out: &mut String) -> Result<Verdict> {
    let two = Column::V(V4);
    let g = read_mark(r, Mark::G, Column::Braked, two, out)?;
    let prep = r.preps(Column::Braked, AS_IS)?;
    let (book, smaller) = brake::Deposits::new(&prep).trades(true);
    let beside = if a != Verdict::Keep {
        "A not kept: G adopts nothing"
    } else if g == Verdict::Keep {
        "the robot is written with the brake"
    } else {
        "the robot is written without the brake"
    };
    let _ = writeln!(
        out,
        "G\tbeside A {a:?}\t{g:?}\t{beside}\tlots sent smaller {:.1} of {:.1} a grid",
        count(smaller) / 4.0,
        count(book.len()) / 4.0
    );
    let cut = Cut {
        from_october: true,
        ..AS_IS
    };
    let (x, y) = (r.redealt(Column::Braked, cut)?, r.redealt(two, cut)?);
    let _ = writeln!(
        out,
        "from 1 October\tG\tG - 2\t$ {:.2} / {:.2} ({:+.2})\tfall % {:.3} / {:.3}\trr {:.4} / {:.4}",
        x.usd,
        y.usd,
        x.usd - y.usd,
        x.fall,
        y.fall,
        x.rr,
        y.rr
    );
    out.push_str(&brake::switch_off(&book).1);
    Ok(g)
}

/// A row's numbers as one line without a mark: the asked, then what it is against.
fn said_beside(out: &mut String, name: &str, x: Num, y: Num) {
    let _ = writeln!(
        out,
        "{name}\t$ {:.2} / {:.2} ({:+.2})\tfall % {:.3} / {:.3}\trr {:.4} / {:.4}\tbad % {:.3} / {:.3}",
        x.usd,
        y.usd,
        x.usd - y.usd,
        x.fall,
        y.fall,
        x.rr,
        y.rr,
        x.bad,
        y.bad
    );
}

/// Row H (H-633): read last, its word only if A and G are kept; it changes no other mark. The same row at 6 ms and S's count
/// stand without a mark.
fn row_h(r: &Reading<'_>, a: Verdict, g: Verdict, out: &mut String) -> Result<()> {
    let h = Column::Beside(true);
    if a == Verdict::Keep && g == Verdict::Keep {
        let v = read_mark(r, Mark::H, h, Column::Braked, out)?;
        let then = match v {
            Verdict::Keep => "S into the robot's log as a confirmed row, not into the robot",
            Verdict::Drop => "S stays a count in the log",
            Verdict::Few => "too few to say",
        };
        let _ = writeln!(out, "H\tbeside A {a:?} and G {g:?}\t{v:?}\t{then}");
    } else {
        let _ = writeln!(out, "H\tnot read: A {a:?}, G {g:?}");
    }
    let x = r.redealt(h, AS_IS)?;
    said_beside(
        out,
        &format!("H - G, {} ms, no mark", r.flight),
        x,
        r.redealt(Column::Braked, AS_IS)?,
    );
    let cut = Cut {
        from_october: true,
        ..AS_IS
    };
    let (x, y) = (r.redealt(h, cut)?, r.redealt(Column::Braked, cut)?);
    said_beside(out, "from 1 October\tH - G, no mark", x, y);
    let cells = r.beside.context("no --set-cells")?.1;
    if let Some((_, v4, s)) = cells.slow {
        let (v4, s) = (r.other(v4)?, r.other(s)?);
        let both = r.together(v4, s, AS_IS)?;
        let alone = Reading::preps_of(v4, &r.v4, false, AS_IS);
        let (x, y) = (r.replayed(&both, true)?, r.replayed(&alone, true)?);
        said_beside(out, "H - G, the slower flight, no mark", x, y);
    }
    let s = r.sticks(r.small_cell()?, AS_IS)?;
    let _ = writeln!(out, "S\tlots a grid, no mark\t{:.1}", count(s.len()) / 4.0);
    Ok(())
}

/// Rows A (set 2), G and H: the share of their $ that lots filled 1 and 4 ms after the arrival carry, and each row with those
/// lots missing (dealt as it is, then thrown out: the deposit is not refilled). No mark: the tape cannot say whether they are real.
fn fast_fills(r: &Reading<'_>, out: &mut String) -> Result<()> {
    let mut rows = vec![("A (set 2)", Column::V(V4)), ("G", Column::Braked)];
    if r.beside.is_some() {
        rows.push(("H", Column::Beside(true)));
    }
    for (name, column) in rows {
        let prep = r.preps(column, AS_IS)?;
        let book = Reading::dealing(column, &prep);
        let whole = r.closed(&book)?;
        for ms in FAST {
            let (fast, rest): (Vec<Trade<'_>>, Vec<Trade<'_>>) = book
                .iter()
                .cloned()
                .partition(|t| t.l.t_in - t.l.t_arrive <= ms);
            let (fast, rest) = (r.closed(&fast)?, r.closed(&rest)?);
            let _ = writeln!(
                out,
                "fills\t{name}\tfilled <= {ms} ms\tshare of $ % {:.1}\twithout them: $ {:.2} fall % {:.3} rr {:.4} bad % {:.3}",
                100.0 * fast.usd / whole.usd,
                rest.usd,
                rest.fall,
                rest.rr,
                rest.bad
            );
        }
    }
    Ok(())
}

fn by_month(s: &Stats) -> String {
    s.months
        .iter()
        .map(|(m, usd)| format!("{m}:{usd:.1}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn columns(r: &Reading<'_>) -> Result<String> {
    let mut out = String::from(
        "set\tpart\tusd\tpct_of_500\tfall_usd\tfall_pct\trr\tlosing_run\tlots\tlots_without_book\tbad_fall_pct\tby_month\n",
    );
    let cases = &r.cell(false)?.study.cases;
    for column in Column::all(r.beside.is_some()) {
        let prep = r.preps(column, AS_IS)?;
        let line: BTreeSet<Fill> = prep
            .iter()
            .filter(|p| p.line)
            .map(|p| fill(&p.lot))
            .collect();
        let book = Reading::dealing(column, &prep);
        let bad = r.num(column, AS_IS)?.bad;
        for part in ["all", "long", "short", "list", "still"] {
            let mine: Vec<Trade<'_>> = book
                .iter()
                .filter(|t| match part {
                    "long" => t.l.sd > 0,
                    "short" => t.l.sd < 0,
                    "list" => !line.contains(&fill(t.l)),
                    "still" => line.contains(&fill(t.l)),
                    _ => true,
                })
                .cloned()
                .collect();
            let s = stats(cases, &mine);
            let _ = writeln!(
                out,
                "{}\t{part}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.3}\t{}\t{:.1}\t{:.1}\t{}\t{}",
                column.name(),
                s.usd,
                100.0 * s.usd / DEPOSIT_USD,
                s.fall,
                100.0 * s.fall / DEPOSIT_USD,
                risk_reward(&s),
                losing_run(&mine),
                s.trades,
                count(mine.iter().filter(|t| !t.l.book).count()) / 4.0,
                if part == "all" {
                    format!("{bad:.2}")
                } else {
                    String::new()
                },
                by_month(&s)
            );
        }
    }
    Ok(out)
}

fn utc(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms).map_or_else(String::new, |d| {
        d.format("%Y-%m-%d %H:%M:%S%.3f").to_string()
    })
}

/// The empty-book lots, their $ by set as charged; the lots with no exit.
fn listed_lots(r: &Reading<'_>) -> Result<(String, String)> {
    let mut books = Vec::new();
    for column in Column::all(r.beside.is_some()) {
        books.push((column, r.preps(column, AS_IS)?));
    }
    let mut empty = String::from(
        "grid\tcoin\tside\tfilled_utc\tsale\tsale_utc\tcharged_price\texit_print\tagainst_us\tusd_by_set\n",
    );
    let mut open = String::from("grid\tcoin\tside\tfilled_utc\tsold_utc\tnet_pct\n");
    let mut cells = vec![(r.cell(false)?, false), (r.cell(true)?, false)];
    if r.beside.is_some() {
        cells.push((r.small_cell()?, true));
    }
    for (cell, small) in cells {
        for (at, (l, read)) in cell.study.cases.lots.iter().zip(&cell.reads).enumerate() {
            // of the sticks' cell, S's lots alone
            if small && !sticks::sieved(cell, at)? {
                continue;
            }
            if let Some(x) = read.open {
                let _ = writeln!(
                    open,
                    "{}\t{}\t{}\t{}\t{}\t{:.3}",
                    l.grid,
                    l.coin,
                    l.sd,
                    utc(l.t_in),
                    utc(l.t_out),
                    100.0 * x
                );
            }
            let sales = [
                ("stored", read.empty_stored),
                ("after the limit", read.empty_rest),
            ];
            for (sale, e) in sales.into_iter().filter_map(|(k, e)| Some((k, e?))) {
                let mine = fill(l);
                let usd = books
                    .iter()
                    .filter_map(|(column, prep)| {
                        Reading::dealing(*column, prep)
                            .iter()
                            .find(|t| fill(t.l) == mine && t.l.t_arrive == l.t_arrive)
                            .map(|t| format!("{}:{:.2}", column.name(), t.pnl))
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                let _ = writeln!(
                    empty,
                    "{}\t{}\t{}\t{}\t{sale}\t{}\t{}\t{}\t{}\t{usd}",
                    l.grid,
                    l.coin,
                    l.sd,
                    utc(l.t_in),
                    utc(e.at),
                    e.price,
                    e.print,
                    e.against
                );
            }
        }
    }
    Ok((empty, open))
}

/// The ten worst lots version 4's full deposit turned away, and its fall in a deposit of 1 000 $ at the same sizes.
fn turned_away(r: &Reading<'_>) -> Result<String> {
    let prep = r.preps(Column::V(V4), AS_IS)?;
    let taken: BTreeSet<Fill> = dealt(&prep, 1.0).iter().map(|t| fill(t.l)).collect();
    let mut out: Vec<Trade<'_>> = trades(&prep, 1.0)
        .into_iter()
        .filter(|t| !taken.contains(&fill(t.l)))
        .collect();
    out.sort_by(|a, b| a.pnl.total_cmp(&b.pnl));
    let mut text = String::from("grid\tcoin\tside\tfilled_utc\tsize\tusd\n");
    for t in out.iter().take(10) {
        let _ = writeln!(
            text,
            "{}\t{}\t{}\t{}\t{:.1}\t{:.2}",
            t.l.grid,
            t.l.coin,
            t.l.sd,
            utc(t.l.t_in),
            t.size,
            t.pnl
        );
    }
    let cases = &r.cell(false)?.study.cases;
    for deposit in [500.0, 1_000.0] {
        let s = stats(cases, &granted_in(trades(&prep, 1.0), deposit));
        let _ = writeln!(
            text,
            "deposit {deposit:.0}\t$ {:.1}\tfall {:.1} $\tlots {:.1}",
            s.usd, s.fall, s.trades
        );
    }
    Ok(text)
}

/// A part of a whole, %.
fn pct(part: usize, whole: usize) -> f64 {
    100.0 * count(part) / count(whole.max(1))
}

/// The first day of each coin's files in the store: names only.
fn first_days(tape: &Path, coins: &BTreeSet<&str>) -> Result<BTreeMap<String, i64>> {
    let mut out = BTreeMap::new();
    for &coin in coins {
        let dir = tape.join(coin);
        let mut first = None::<NaiveDate>;
        for file in std::fs::read_dir(&dir).with_context(|| dir.display().to_string())? {
            let name = file?.file_name().to_string_lossy().into_owned();
            let day = name
                .strip_prefix(coin)
                .and_then(|x| x.strip_prefix('-'))
                .and_then(|x| x.strip_suffix(".tk"))
                .and_then(|x| x.parse::<NaiveDate>().ok());
            first = match (first, day) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
        }
        if let Some(d) = first {
            out.insert(coin.to_string(), crate::fastturn::load::day_of(d));
        }
    }
    Ok(out)
}

/// Month -> (blows, filled, days with a blow).
type Blows = BTreeMap<u32, (usize, usize, BTreeSet<i64>)>;

/// The blows of one cell by month of the blow: rows of `blow-orders.tsv`, those filled, and the days with a row.
fn blows(work: &Path, cell: u32) -> Result<Blows> {
    let mut out = Blows::new();
    for grid in GRIDS {
        let path = work.join(format!("sn/p{grid}/blow-orders.tsv"));
        let (head, lines) = tsv::open(&path)?;
        let at = tsv::places(&head, ["cell", "t_blow_ms", "gone"])?;
        for line in lines {
            let line = line?;
            let [c, t, gone] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(c)? != cell {
                continue;
            }
            let t: i64 = tsv::parse(t)?;
            let m = out.entry(month(t)).or_default();
            m.0 += 1;
            m.1 += usize::from(gone == "filled");
            m.2.insert(t.div_euclid(DAY_MS));
        }
    }
    Ok(out)
}

/// The counts of `prereg.md` «Health first», by month: no $.
fn health(a: &Args, r: &Reading<'_>) -> Result<String> {
    let mut out = String::from(
        "# seen: February - July / August - September / October - December 2026\n# sticks a grid a day 44.0 / 53.9 / 46.1; filled live, near % 40.6, 44.0 / 42.1, 47.1 / 38.9, 40.6; list share % 36-37 / 38-39 / 32-33\n# no book at the send % 2.4 / 0.13 / 0.12 (of sends: counts.tsv of the crossed stage); exits without a book % 0.5-0.6 / 0-0.06 / 0.12\ncount\tcell\tmonth\tvalue\n",
    );
    let cells = cells_at(r.flight);
    let mut days: BTreeMap<u32, BTreeSet<i64>> = BTreeMap::new();
    for d in r.range.first..=r.range.last {
        days.entry(month(d * DAY_MS + 12 * HOUR_MS))
            .or_default()
            .insert(d);
    }
    let mut rows = vec![
        ("live", r.range, cells.1, false),
        ("near", r.range, cells.2, true),
    ];
    if let Some((range, cells)) = r.beside {
        rows.push(("sticks 3-5", range, cells.s.1, true));
    }
    for (name, range, id, near) in rows {
        let small = name == "sticks 3-5";
        let by = blows(&range.work, id)?;
        for (m, all) in &days {
            let (rows, filled, with) = by.get(m).cloned().unwrap_or_default();
            let _ = writeln!(
                out,
                "sticks a grid a day\t{name}\t{m}\t{:.1}\norders filled %\t{name}\t{m}\t{:.1}\ndays without a stick\t{name}\t{m}\t{}",
                count(rows) / 4.0 / count(all.len().max(1)),
                pct(filled, rows),
                all.difference(&with).count()
            );
        }
        let cell = if small {
            r.small_cell()?
        } else {
            r.cell(near)?
        };
        let column = if near { Column::V(V4) } else { Column::Live };
        let c = &cell.study.cases;
        let mut sieve = vec![true; c.lots.len()];
        if small {
            for (at, x) in sieve.iter_mut().enumerate() {
                *x = sticks::sieved(cell, at)?;
            }
        }
        let coins: BTreeSet<&str> = c.lots.iter().map(|l| l.coin.as_str()).collect();
        let listed_from = first_days(&a.tape, &coins)?;
        let set = r.set(column).0;
        let prep = if small {
            r.sticks(cell, AS_IS)?
        } else {
            r.preps(column, AS_IS)?
        };
        let taken: BTreeSet<Fill> = dealt(&prep, 1.0).iter().map(|t| fill(t.l)).collect();
        for m in days.keys() {
            let at: Vec<usize> = (0..c.lots.len())
                .filter(|&i| {
                    sieve.get(i) == Some(&true)
                        && c.lots.get(i).is_some_and(|l| {
                            month(l.t_in).clamp(
                                days.keys().next().copied().unwrap_or(0),
                                days.keys().next_back().copied().unwrap_or(0),
                            ) == *m
                        })
                })
                .collect();
            let lots = || at.iter().filter_map(|&i| c.lots.get(i));
            let reads = || at.iter().filter_map(|&i| cell.reads.get(i));
            let mine: Vec<&Prep> = prep
                .iter()
                .filter(|p| at.binary_search(&p.at).is_ok())
                .collect();
            let listed: Vec<&&Prep> = mine.iter().filter(|p| !p.line).collect();
            let fine = lots().filter(|l| l.fine).count();
            let factors: Vec<f64> = listed.iter().map(|p| scale(&p.lot)).collect();
            let under = factors.iter().filter(|&&x| x < 1.0).count();
            // the still line is read of a long lot on a coin off the list
            let still_short = at
                .iter()
                .filter(|&&i| {
                    c.lots.get(i).is_some_and(|l| l.sd > 0 && !l.fine)
                        && cell.study.info.get(i).is_some_and(|x| x.minutes < 240)
                })
                .count();
            let new = lots()
                .filter(|l| {
                    listed_from
                        .get(&l.coin)
                        .is_some_and(|&d| l.t_in.div_euclid(DAY_MS) < d + 7)
                })
                .count();
            let n = at.len();
            for (what, value) in [
                ("lots, four grids", format!("{n}")),
                (
                    "lots on a coin of the list (step under 0.01 %) %",
                    format!("{:.1}", pct(fine, n)),
                ),
                (
                    "list lots under the border %",
                    if set.size {
                        format!("{:.1}", pct(under, listed.len()))
                    } else {
                        "-".into()
                    },
                ),
                (
                    "mean size factor of the list lots",
                    if set.size {
                        format!(
                            "{:.3}",
                            factors.iter().sum::<f64>() / count(factors.len().max(1))
                        )
                    } else {
                        "-".into()
                    },
                ),
                (
                    "lots whose send had no book %",
                    format!("{:.2}", pct(lots().filter(|l| !l.book).count(), n)),
                ),
                (
                    "exits without a book %",
                    format!("{:.2}", pct(reads().filter(|x| x.exit_no_book).count(), n)),
                ),
                (
                    "exits at a frozen book %",
                    format!("{:.2}", pct(reads().filter(|x| x.exit_frozen).count(), n)),
                ),
                (
                    "still-coin lots with fewer than 240 minute closes, a grid",
                    format!("{:.1}", count(still_short) / 4.0),
                ),
                (
                    "lots on a contract's first 7 days of the store, a grid",
                    format!("{:.1}", count(new) / 4.0),
                ),
                (
                    "lots the full deposit refuses, a grid",
                    format!(
                        "{:.1}",
                        count(
                            mine.iter()
                                .filter(|p| !taken.contains(&fill(&p.lot)))
                                .count()
                        ) / 4.0
                    ),
                ),
                (
                    "lots with no exit",
                    format!("{}", reads().filter(|x| x.open.is_some()).count()),
                ),
                (
                    "lots sold into an empty book",
                    format!(
                        "{}",
                        reads()
                            .filter(|x| x.empty_stored.is_some() || x.empty_rest.is_some())
                            .count()
                    ),
                ),
                (
                    "FAULT fills at or before the order's arrival",
                    format!("{}", lots().filter(|l| l.t_in <= l.t_arrive).count()),
                ),
                (
                    "FAULT exits without a print",
                    format!("{}", reads().filter(|x| x.no_print).count()),
                ),
            ] {
                let _ = writeln!(out, "{what}\t{name}\t{m}\t{value}");
            }
            if small {
                // the sieve's lots of all the orders of the 3 % cell: those that reach 5 % at the send are version 4's
                let orders = by.get(m).map_or(0, |x| x.0);
                let _ = writeln!(
                    out,
                    "orders filled within 20 ms under 5 % %\t{name}\t{m}\t{:.1}",
                    pct(n, orders)
                );
            }
        }
    }
    Ok(out)
}

/// The range's empty-book sales by name; then February - July's sets 1 - 5 as the pages hold them, before this reading's own
/// rules, so without the one lot the older readings leave out by hand.
fn gate(r: &Reading<'_>) -> Result<()> {
    for near in [false, true] {
        let cell = r.cell(near)?;
        for (l, read) in cell.study.cases.lots.iter().zip(&cell.reads) {
            for e in [read.empty_stored, read.empty_rest].into_iter().flatten() {
                println!(
                    "gate\tempty book\t{}\t{}\t{}\t{}\tcharged {} print {}",
                    l.grid,
                    l.coin,
                    l.sd,
                    utc(e.at),
                    e.price,
                    e.print
                );
            }
        }
    }
    // the pages' rows are of 4 ms: another flight has none to meet
    if r.range.name != GATE.0 || r.flight != 4 {
        return Ok(());
    }
    let cases = &r.cell(false)?.study.cases;
    let named = sets();
    for (name, usd) in GATE.1 {
        let set = named
            .iter()
            .find(|s| s.0 == name)
            .with_context(|| format!("no set {name}"))?
            .1;
        let cell = r.cell(set.near)?;
        let mut prep = prepare(cell, &set, None);
        prep.retain(|p| cell.study.cases.meta.get(p.at).is_some_and(|m| !m.broken));
        let got = stats(cases, &dealt(&prep, 1.0)).usd;
        println!("gate\t{name}\t{got:.2} $, the page {usd}");
        ensure!((got - usd).abs() < 1.5, "{name}: not the page's row");
    }
    Ok(())
}

pub fn write(a: &Args, ranges: &[Range], others: &[Range]) -> Result<()> {
    let [range] = ranges else {
        anyhow::bail!("--clean reads one range");
    };
    let flight = a.flights.first().copied().context("--flights")?;
    let beside = others.first().zip(a.set_cells()?);
    let r = Reading::new(range, beside, (flight, a.main_flight), a.threads)?;
    let counts = health(a, &r)?;
    print!("{counts}");
    std::fs::write(a.out.join("health.tsv"), counts)?;
    if a.health {
        return Ok(());
    }
    gate(&r)?;
    let marks = marks(&r)?;
    print!("{marks}");
    std::fs::write(a.out.join("marks.tsv"), marks)?;
    std::fs::write(a.out.join("sets.tsv"), columns(&r)?)?;
    let (empty, open) = listed_lots(&r)?;
    std::fs::write(a.out.join("empty-book.tsv"), empty)?;
    std::fs::write(a.out.join("open.tsv"), open)?;
    std::fs::write(a.out.join("turned-away.tsv"), turned_away(&r)?)?;
    let prep = r.preps(Column::Braked, AS_IS)?;
    let book = brake::Deposits::new(&prep).trades(true).0;
    std::fs::write(a.out.join("switch-off.tsv"), brake::switch_off(&book).0)?;
    Ok(())
}

/// `--widths`: G's mark over histories of 2025's length made of each seen range's set 2 (`g-widths.tsv`).
pub(super) fn brake_widths(a: &Args, ranges: &[Range]) -> Result<()> {
    let mut out = String::from("range\thistories\twhat\t5 %\t10 %\t20 %\t50 %\t80 %\t90 %\t95 %\n");
    let mut each =
        String::from("range\thistories\th\tset\tusd\tfall_pct\trr\tbad_pct\tlots_smaller\n");
    for range in ranges {
        let flight = a.flights.first().copied().context("--flights")?;
        let r = Reading::new(range, None, (flight, a.main_flight), a.threads)?;
        let prep = r.preps(Column::V(V4), AS_IS)?;
        let (said, rows) = brake::widths(&range.name, &prep, (range.first, range.last), a.threads)?;
        out.push_str(&said);
        each.push_str(&rows);
    }
    print!("{out}");
    for (file, body) in [("g-widths.tsv", out), ("g-histories.tsv", each)] {
        let path = a.out.join(file);
        std::fs::write(&path, body).with_context(|| path.display().to_string())?;
    }
    Ok(())
}

/// `--widths --set-cells`: the paired redraws of SET and H against set 2 and G on each seen range (`set-widths.tsv`).
pub fn set_widths(a: &Args, ranges: &[Range], others: &[Range]) -> Result<()> {
    let mut out = String::from(
        "range\trows\twhat\t5 %\t10 %\t20 %\t50 %\t80 %\t90 %\t95 %\thistories above 1, %\n",
    );
    let mut each = String::from("range\th\tset\tusd\tfall_pct\trr\tbad_pct\n");
    let cells = a.set_cells()?.context("--set-cells")?;
    for (range, other) in ranges.iter().zip(others) {
        let flight = a.flights.first().copied().context("--flights")?;
        let r = Reading::new(
            range,
            Some((other, cells)),
            (flight, a.main_flight),
            a.threads,
        )?;
        let two = r.preps(Column::V(V4), AS_IS)?;
        let set = r.preps(Column::Beside(false), AS_IS)?;
        let rows: [brake::Beside<'_>; 4] = [
            ("2", &two, false),
            ("G", &two, true),
            ("SET", &set, false),
            ("H", &set, true),
        ];
        let (said, lines) =
            brake::set_widths(&range.name, &rows, (range.first, range.last), a.threads)?;
        out.push_str(&said);
        each.push_str(&lines);
    }
    print!("{out}");
    for (file, body) in [("set-widths.tsv", out), ("set-histories.tsv", each)] {
        let path = a.out.join(file);
        std::fs::write(&path, body).with_context(|| path.display().to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
