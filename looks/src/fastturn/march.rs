//! Item 7: the minuses of March beside the other months, on the live book of the fine step after the deposit.
//!
//! Owner: «надо изучить природы минусов в марте и сделать выводы».
//!
//! The kind of a minus, the first that holds (written before the lots were read):
//! `book_made_it` - the exit at the tape's price is no minus and the book's price is;
//! `came_back` - the price had stood 2 % and more our way;
//! `went_on` - the stop (the stick went on past it);
//! `colour` - the colour's exit (MACD);
//! `other`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::load::{Cases, Meta};
use super::money::{self, count, in_set, month, Pick, Set, R_USD};
use crate::riskset::money::{Trade, GRIDS};

const KINDS: [&str; 5] = ["book_made_it", "came_back", "went_on", "colour", "other"];
/// Came back: the best price our way, % of the entry.
const CAME: f64 = 2.0;
/// Filled later than this after the arrival: the late fill.
const LATE_MS: i64 = 10;
/// The two coins of March.
const COINS: [&str; 2] = ["SIRENUSDT", "QUSDT"];
/// The thin exit book: its price worse than the tape's by this share of the entry, bps.
const THIN_BPS: f64 = 50.0;
const TRAITS: [&str; 4] = ["late_fill", "slow_turn", "two_coins", "thin_exit"];
const MARCH: u32 = 202_603;

/// The kind of a minus; `tape` and `book` are its $ at the two prices, `best` its best price our way, %.
pub fn kind(tape: f64, book: f64, best: f64, how: u8) -> usize {
    if tape >= 0.0 && book < 0.0 {
        0
    } else if best >= CAME {
        1
    } else if how == 4 {
        2
    } else if how == 30 {
        3
    } else {
        4
    }
}

fn traits(m: &Meta, coin: &str, size: f64, book: f64) -> [bool; 4] {
    [
        m.wait > LATE_MS,
        m.delay > super::CUT,
        COINS.contains(&coin),
        (m.tape - book) / size * 1e4 >= THIN_BPS,
    ]
}

fn month_of(c: &Cases, t: &Trade<'_>) -> u32 {
    month(t.l.t_out.min(money::end(c)))
}

fn meta<'a>(c: &'a Cases, t: &Trade<'_>) -> Option<&'a Meta> {
    c.of(t.l).and_then(|i| c.meta.get(i))
}

/// The kinds by month, lots a grid and $.
pub fn kinds(c: &Cases) -> String {
    let live = money::book(c, &Pick::LIVE, Set::Fine);
    // month -> (lots, $ at the book, $ at the tape, stood 2 %, stood 3 %)
    let mut by: BTreeMap<(String, usize), [f64; 5]> = BTreeMap::new();
    for t in live.iter().filter(|t| t.pnl <= 0.0) {
        let Some(m) = meta(c, t) else { continue };
        let k = kind(m.tape, t.pnl, m.mfe, m.how);
        let in_march = month_of(c, t) == MARCH;
        for name in [
            month_of(c, t).to_string(),
            if in_march { "march" } else { "not_march" }.to_string(),
        ] {
            for slot in [k, KINDS.len()] {
                let [n, book, tape, two, three] = by.entry((name.clone(), slot)).or_default();
                *n += 0.25;
                *book += t.pnl / 4.0;
                *tape += m.tape / 4.0;
                *two += f64::from(u8::from(m.mfe >= 2.0)) / 4.0;
                *three += f64::from(u8::from(m.mfe >= 3.0)) / 4.0;
            }
        }
    }
    let mut out = String::from("month\tkind\tlots\tusd_book\tusd_tape\tstood_2pct\tstood_3pct\n");
    for ((name, k), [n, book, tape, two, three]) in by {
        let kind = KINDS.get(k).copied().unwrap_or("all");
        let _ = writeln!(
            out,
            "{name}\t{kind}\t{n:.2}\t{book:.1}\t{tape:.1}\t{two:.2}\t{three:.2}"
        );
    }
    out
}

/// Each trait by month: the lots of the live book that have it and those that do not.
pub fn month_traits(c: &Cases) -> String {
    let live = money::book(c, &Pick::LIVE, Set::Fine);
    // (month, trait) -> [lots, $, $ taken off the tape] with it, then without
    let mut by: BTreeMap<(u32, usize), [f64; 6]> = BTreeMap::new();
    let mut lots: BTreeMap<u32, [f64; 3]> = BTreeMap::new();
    for t in &live {
        let Some(m) = meta(c, t) else { continue };
        let month = month_of(c, t);
        let all = lots.entry(month).or_default();
        all[0] += 0.25;
        all[1] += t.pnl / 4.0;
        all[2] += (m.tape - t.pnl) / 4.0;
        for (k, has) in traits(m, &t.l.coin, t.size, t.pnl).into_iter().enumerate() {
            let cell = by.entry((month, k)).or_default();
            let (with, without) = cell.split_at_mut(3);
            let side = if has { with } else { without };
            for (slot, x) in side.iter_mut().zip([1.0, t.pnl, m.tape - t.pnl]) {
                *slot += x / 4.0;
            }
        }
    }
    let mut out = String::from(
        "month\ttrait\tlots_with\tusd_with\tr_with\tbook_takes_with\tlots_without\tusd_without\tr_without\tbook_takes_without\n",
    );
    for (month, [n, usd, takes]) in &lots {
        let _ = writeln!(
            out,
            "{month}\tall\t{n:.2}\t{usd:.1}\t{:.3}\t{takes:.1}",
            usd / n / R_USD
        );
    }
    for ((month, k), [n, usd, takes, n0, usd0, takes0]) in by {
        let name = TRAITS.get(k).copied().unwrap_or("");
        let _ = writeln!(
            out,
            "{month}\t{name}\t{n:.2}\t{usd:.1}\t{:.3}\t{takes:.1}\t{n0:.2}\t{usd0:.1}\t{:.3}\t{takes0:.1}",
            usd / n / R_USD,
            usd0 / n0 / R_USD
        );
    }
    out
}

/// $ of each month with the traits' lots taken out, alone and together, the deposit dealt again.
pub fn overlap(c: &Cases) -> String {
    let mut out = String::from("taken_out\tmonth\tlots\tusd\tlots_that_had_it\n");
    let marks: Vec<[bool; 4]> = (0..c.lots.len())
        .map(|i| {
            let (Some(l), Some(m)) = (c.lots.get(i), c.meta.get(i)) else {
                return [false; 4];
            };
            traits(m, &l.coin, l.size, l.size * l.net)
        })
        .collect();
    for mask in 0..16u32 {
        let out_of = |i: usize| {
            marks.get(i).is_some_and(|t| {
                t.iter()
                    .enumerate()
                    .any(|(k, &has)| has && mask >> k & 1 == 1)
            })
        };
        let names: Vec<&str> = TRAITS
            .iter()
            .enumerate()
            .filter(|(k, _)| mask >> k & 1 == 1)
            .map(|(_, &n)| n)
            .collect();
        let name = if names.is_empty() {
            "nothing".to_string()
        } else {
            names.join("+")
        };
        let keep = (0..c.lots.len()).filter(|&i| in_set(c, i, Set::Fine) && !out_of(i));
        let book = money::deal(c, &Pick::LIVE, keep);
        let had: BTreeSet<usize> = money::book(c, &Pick::LIVE, Set::Fine)
            .iter()
            .filter_map(|t| c.of(t.l))
            .filter(|&i| out_of(i))
            .collect();
        let mut had_by: BTreeMap<u32, usize> = BTreeMap::new();
        for &i in &had {
            if let Some(l) = c.lots.get(i) {
                *had_by.entry(month(l.t_out.min(money::end(c)))).or_default() += 1;
            }
        }
        let mut by: BTreeMap<u32, (usize, f64)> = BTreeMap::new();
        for t in &book {
            let cell = by.entry(month_of(c, t)).or_default();
            cell.0 += 1;
            cell.1 += t.pnl / 4.0;
        }
        for (month, (n, usd)) in by {
            let _ = writeln!(
                out,
                "{name}\t{month}\t{:.2}\t{usd:.1}\t{:.2}",
                count(n) / 4.0,
                count(had_by.get(&month).copied().unwrap_or(0)) / 4.0,
            );
        }
    }
    out
}

/// Item 7a: every minus of March on the first grid.
pub fn march_lots(c: &Cases) -> String {
    let live = money::book(c, &Pick::LIVE, Set::Fine);
    let mut v: Vec<&Trade<'_>> = live
        .iter()
        .filter(|t| t.l.grid == GRIDS[0] && t.pnl <= 0.0 && month_of(c, t) == MARCH)
        .collect();
    v.sort_by_key(|t| t.l.t_in);
    let mut out = String::from(
        "coin\tside\ttime_gmt4\tblow_pct\tturn_ms\tfill_ms\theld_s\tbest_pct\tusd_tape\tusd_book\tkind\n",
    );
    for t in v {
        let Some(m) = meta(c, t) else { continue };
        let time = chrono::DateTime::from_timestamp_millis(t.l.t_in + money::GMT4)
            .map_or_else(String::new, |d| d.format("%d.%m %H:%M:%S").to_string());
        let _ = writeln!(
            out,
            "{}\t{}\t{time}\t{:.1}\t{}\t{}\t{:.3}\t{:.2}\t{:.2}\t{:.2}\t{}",
            t.l.coin,
            if t.l.sd > 0 { "long" } else { "short" },
            m.blow_pct,
            m.delay,
            m.wait,
            f64::from(u32::try_from(t.l.t_out - t.l.t_in).unwrap_or(u32::MAX)) / 1000.0,
            m.mfe,
            m.tape,
            t.pnl,
            KINDS
                .get(kind(m.tape, t.pnl, m.mfe, m.how))
                .copied()
                .unwrap_or("other"),
        );
    }
    out
}
