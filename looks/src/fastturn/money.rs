//! The 500 $ rows: which lots a cut keeps, the deposit dealt again over them, the numbers of a row.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use alpha::wickentry::book::read::drawdown_of;
use chrono::Datelike;

use super::load::{Cases, Meta};
use crate::riskset::money::{band, granted, trade, Span, Trade, GRIDS};

pub const GMT4: i64 = 4 * 3_600_000;
const DAY_MS: i64 = 86_400_000;
const DEPOSIT: f64 = 500.0;
/// The planned risk of a lot, $.
pub const R_USD: f64 = 5.0;

/// What a row keeps of the lots and what it does with them.
#[derive(Clone, Copy)]
pub struct Pick {
    /// no order when the bounce came later than this after the 5 % print
    pub x: Option<i64>,
    /// the order taken back this long after the send: a lot filled later than `y` after the arrival is gone
    pub y: Option<i64>,
    /// a lot filled earlier than this after the arrival is gone (a slower line)
    pub floor: i64,
    /// rule Z (`z.rs`): (border, life) - a bounce later than the border and the order lives `life` ms after the send
    pub z: Option<(i64, i64)>,
    pub size: bool,
    pub take: bool,
}

impl Pick {
    pub const LIVE: Pick = Pick {
        x: None,
        y: None,
        floor: 0,
        z: None,
        size: false,
        take: false,
    };

    pub fn keeps(&self, m: &Meta) -> bool {
        self.x.is_none_or(|x| m.delay <= x)
            && self.y.is_none_or(|y| m.wait <= y)
            && m.wait >= self.floor
            && self
                .z
                .is_none_or(|(border, life)| m.delay <= border || m.wait <= life)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Set {
    Fine,
    Every,
}

pub const SETS: [(Set, &str); 2] = [(Set::Fine, "fine"), (Set::Every, "every")];

/// A lot of the set, the broken one out.
pub fn in_set(c: &Cases, i: usize, set: Set) -> bool {
    let broken = c.meta.get(i).is_none_or(|m| m.broken);
    !broken && (set == Set::Every || c.lots.get(i).is_some_and(|l| l.fine))
}

/// The deposit dealt over the lots `keep` names.
pub fn deal<'a>(c: &'a Cases, pick: &Pick, keep: impl Iterator<Item = usize>) -> Vec<Trade<'a>> {
    granted(
        keep.filter_map(|i| c.lots.get(i))
            .filter_map(|l| trade(l, pick.size, pick.take, 0))
            .collect(),
    )
}

pub fn book<'a>(c: &'a Cases, pick: &Pick, set: Set) -> Vec<Trade<'a>> {
    let keep = (0..c.lots.len())
        .filter(|&i| in_set(c, i, set) && c.meta.get(i).is_some_and(|m| pick.keeps(m)));
    deal(c, pick, keep)
}

pub fn count(x: usize) -> f64 {
    f64::from(u32::try_from(x).unwrap_or(u32::MAX))
}

/// A column of a text file that holds a whole number.
pub fn whole(x: f64) -> u32 {
    format!("{x:.0}").parse().unwrap_or(0)
}

#[derive(Default)]
pub struct Stats {
    pub usd: f64,
    pub fall: f64,
    /// the sum of the minuses, $
    pub minus: f64,
    pub plus: f64,
    pub trades: f64,
    pub won: f64,
    pub worst: f64,
    pub months: BTreeMap<u32, f64>,
}

impl Stats {
    pub fn r(&self) -> f64 {
        self.usd / self.trades / R_USD
    }
    pub fn plus_over_minus(&self) -> f64 {
        self.plus / -self.minus
    }
}

pub fn month(t: i64) -> u32 {
    chrono::DateTime::from_timestamp_millis(t + GMT4).map_or(0, |d| {
        u32::try_from(d.year()).unwrap_or(0) * 100 + d.month()
    })
}

/// The last ms of the range by the months' clock: the evening after 20:00 UTC of its last day goes to the last month.
pub fn end(c: &Cases) -> i64 {
    (c.first + i64::try_from(c.days).unwrap_or(0)) * DAY_MS - GMT4 - 1
}

/// The numbers of a book: a grid is one deposit, a $ sum is of the four grids / 4, the fall the mean of the grids'.
pub fn stats(c: &Cases, v: &[Trade<'_>]) -> Stats {
    let mut s = Stats::default();
    let end = end(c);
    for grid in GRIDS {
        let mut exits: Vec<(i64, f64)> = v
            .iter()
            .filter(|t| t.l.grid == grid)
            .flat_map(|t| t.pieces.iter().map(|p| (p.t, p.pnl)))
            .collect();
        for &(t, pnl) in &exits {
            *s.months.entry(month(t.min(end))).or_default() += pnl / 4.0;
        }
        s.fall += drawdown_of(&mut exits).0 / 4.0;
    }
    let mut won = 0;
    for t in v {
        s.usd += t.pnl / 4.0;
        s.worst = s.worst.min(t.pnl);
        if t.pnl > 0.0 {
            won += 1;
            s.plus += t.pnl / 4.0;
        } else {
            s.minus += t.pnl / 4.0;
        }
    }
    s.trades = count(v.len()) / 4.0;
    s.won = 100.0 * count(won) / count(v.len().max(1));
    s
}

pub fn span(c: &Cases) -> Span {
    Span {
        first: c.first,
        days: c.days,
    }
}

const HEAD: &str = "set\tside\trow\tusd\tpct\tfall\tminus\tpm\ttrades\twon\tr\tworst\tdiff\tdiff5\tdiff50\tdiff95\tlive_at_fall\tlive_minus_at_fall\tlive_at_minus\tmonths\n";

/// The rows against the live rule of the same set and side; `sides` adds long and short (dealt with the whole book, then split).
pub fn table(c: &Cases, rows: &[(String, Pick)], sides: bool) -> String {
    let mut out = String::from(HEAD);
    let span = span(c);
    for (set, set_name) in SETS {
        let live = book(c, &Pick::LIVE, set);
        for (name, pick) in rows {
            let v = book(c, pick, set);
            for (sd, side) in [(0i8, "all"), (1, "long"), (-1, "short")] {
                if sd != 0 && !sides {
                    continue;
                }
                let of = |all: &[Trade<'_>]| -> Vec<usize> {
                    (0..all.len())
                        .filter(|&i| all.get(i).is_some_and(|t| sd == 0 || t.l.sd == sd))
                        .collect()
                };
                let mine: Vec<Trade<'_>> =
                    of(&v).iter().filter_map(|&i| v.get(i).cloned()).collect();
                let base: Vec<Trade<'_>> = of(&live)
                    .iter()
                    .filter_map(|&i| live.get(i).cloned())
                    .collect();
                let (s, l) = (stats(c, &mine), stats(c, &base));
                let row: Vec<&Trade<'_>> = mine.iter().collect();
                let was: Vec<&Trade<'_>> = base.iter().collect();
                let [p5, p50, p95] = band(&span, &row, &was);
                let _ = write!(out, "{set_name}\t{side}\t{name}");
                for x in [
                    s.usd,
                    100.0 * s.usd / DEPOSIT,
                    s.fall,
                    s.minus,
                    s.plus_over_minus(),
                    s.trades,
                    s.won,
                    s.r(),
                    s.worst,
                    s.usd - l.usd,
                    p5,
                    p50,
                    p95,
                    l.usd * s.fall / l.fall,
                    l.minus * s.fall / l.fall,
                    l.usd * s.minus / l.minus,
                ] {
                    let _ = write!(out, "\t{x:.3}");
                }
                let months: Vec<String> = s
                    .months
                    .iter()
                    .map(|(m, v)| format!("{}-{:02}:{v:.1}", m / 100, m % 100))
                    .collect();
                let _ = writeln!(out, "\t{}", months.join(","));
            }
        }
    }
    out
}
