//! H-614, H-615 (`kb/task/TK-1125/long-line.md`): the line of coins that stood still before the stick, and the size of the list's lots by
//! the same range. A lot's $ is a quarter of its grid's, so a sum is one 500 $ deposit's.
//! Owner: «просто поищи как бороться с такими пидорасами как сирен».

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::tape::{CoinTape, DAY_MS};
use anyhow::{ensure, Context, Result};

use super::deal::{Extra, Memory, Rule};
use super::tables::months;
use super::{Args, Info, Study};
use crate::fastturn::load::{self, Cases, Meta, Source};
use crate::fastturn::money::{count, stats, Stats, GMT4, R_USD};
use crate::riskset::lots::{self, Lot};
use crate::riskset::money::{granted_capped, trade, Trade, GRIDS};
use crate::riskset::walk;
use crate::stepchange::bars;
use crate::stepchange::stats::of_sum;

/// The windows before the stick's minute, minutes; `FOUR` = the line's.
pub const WINDOWS: [i64; 5] = [60, 120, 240, 480, 1440];
pub const FOUR: usize = 2;
const BORDERS: [f64; 4] = [0.05, 0.10, 0.15, 0.20];
/// The line's border.
pub const LINE: f64 = 0.10;
const MINUTE: i64 = 60_000;
const DAY_MIN: i64 = 1_440;
const NAMED: [&str; 4] = ["SIRENUSDT", "RAVEUSDT", "POWERUSDT", "IRYSUSDT"];
/// The cells of the charge of an exit without a walk, of the 1 s life and of live at 8 ms.
const CHARGE_CELL: u32 = 1504;
const LIFE_CELL: u32 = 3405;
const EIGHT_CELL: u32 = 3408;
const BROKEN: (&str, i64) = ("BABYUSDT", 1_780_651_800_842);

/// 1 February 2026, days since 1970: nothing before it is read. Where the owner's word opened the days before 12.12.2025, the
/// first of them: the closes start there and its own lots are out, as 1 February's.
pub fn floor() -> i64 {
    floor_from(alpha::wickentry::tape::first_readable_day())
}

/// [`floor`] under a first readable day.
pub(crate) fn floor_from(first: i64) -> i64 {
    if first < alpha::wickentry::tape::DAY0 {
        first
    } else {
        20_485
    }
}

/// A lot's ranges by `WINDOWS`, whether the tick store gave them, the minutes with a close in the line's window.
pub type Seen = ([Option<f64>; 5], bool, u32);

/// The closes' range (highest over lowest, less 1) of each window of completed minutes before each lot's stick. A coin without a
/// minute bar in the longest window, or without the bars of a day the line's window touches, is read from the tick store (the last
/// print of each minute); a day of a listed coin that neither holds is an error.
pub fn windows(
    lots: &[Lot],
    blows: &[i64],
    bars_root: &std::path::Path,
    tape_root: &std::path::Path,
    floor: i64,
) -> Result<Vec<Seen>> {
    let mut of: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (k, l) in lots.iter().enumerate() {
        of.entry(l.coin.as_str()).or_default().push(k);
    }
    let longest = WINDOWS.iter().copied().max().unwrap_or(DAY_MIN);
    let mut out = vec![([None; 5], false, 0); lots.len()];
    let mut from_ticks = 0_usize;
    for (coin, at) in of {
        let minutes: Vec<i64> = at
            .iter()
            .filter_map(|&k| blows.get(k))
            .map(|t| t.div_euclid(MINUTE))
            .collect();
        let (lo, hi) = (
            minutes.iter().copied().min().unwrap_or(0),
            minutes.iter().copied().max().unwrap_or(0),
        );
        let days = bars::closes(
            bars_root,
            coin,
            (lo - longest).div_euclid(DAY_MIN).max(floor),
            hi.div_euclid(DAY_MIN),
        )?;
        let bar = |m: i64| {
            let (d, i) = (m.div_euclid(DAY_MIN), m.rem_euclid(DAY_MIN));
            let i = usize::try_from(i).ok()?;
            days.get(&d)?.get(i).copied().filter(|&c| c > 0)
        };
        let mut tape = CoinTape::with_last_day(tape_root, coin, hi.div_euclid(DAY_MIN) + 1);
        for (&k, &m) in at.iter().zip(&minutes) {
            let start = (m - longest).max(floor * DAY_MIN);
            let mut closes: Vec<(i64, i64)> = (start..m)
                .filter_map(|x| bar(x).map(|c| (m - x, c)))
                .collect();
            let four = WINDOWS.get(FOUR).copied().unwrap_or(0);
            let line_start = (m - four).max(floor * DAY_MIN);
            let hole = (line_start.div_euclid(DAY_MIN)..=(m - 1).div_euclid(DAY_MIN))
                .find(|d| !days.contains_key(d));
            let barless = closes.is_empty() || hole.is_some();
            if let Some(d) = hole.filter(|&d| days.keys().any(|&x| x < d)) {
                let (a, b) = (d * DAY_MIN * MINUTE, (d + 1) * DAY_MIN * MINUTE);
                ensure!(
                    !tape.slice(a, b, a).t.is_empty(),
                    "{coin}: no minute bars and no tape of day {d} (days since 1970) before the stick at minute {m}"
                );
            }
            if barless {
                let slice = tape.slice(start * MINUTE, m * MINUTE, start * MINUTE);
                let mut last: BTreeMap<i64, i64> = BTreeMap::new();
                for (&t, &p) in slice.t.iter().zip(&slice.pe8) {
                    last.insert(t.div_euclid(MINUTE), p);
                }
                closes = last.into_iter().map(|(x, c)| (m - x, c)).collect();
                from_ticks += usize::from(!closes.is_empty());
            }
            let Some(o) = out.get_mut(k) else {
                continue;
            };
            o.1 = barless;
            o.2 = u32::try_from(closes.iter().filter(|c| c.0 <= four).count())?;
            for (w, x) in WINDOWS.iter().zip(o.0.iter_mut()) {
                let inside = closes.iter().filter(|c| c.0 <= *w).map(|c| c.1);
                *x = inside
                    .clone()
                    .max()
                    .zip(inside.min())
                    .filter(|&(_, low)| low > 0)
                    .map(|(high, low)| {
                        alpha::wickwalk::num::f64_from_i64(high - low)
                            / alpha::wickwalk::num::f64_from_i64(low)
                    });
            }
        }
    }
    println!("windows from the tick store: {from_ticks} lots");
    Ok(out)
}

/// One set of lots under one rule; `ruled` = the size by the book.
struct Part<'a> {
    s: &'a Study,
    lots: &'a [Lot],
    rule: Rule,
    ruled: bool,
}

fn part(s: &Study, rule: Rule) -> Part<'_> {
    Part {
        s,
        lots: &s.cases.lots,
        rule,
        ruled: false,
    }
}

struct Row<'a> {
    trades: Vec<Trade<'a>>,
    /// outside the list
    extra: Vec<bool>,
}

impl<'a> Row<'a> {
    /// The parts' lots in one deposit a grid.
    fn of(parts: &[Part<'a>]) -> Row<'a> {
        let mut all = Vec::new();
        let mut outside = HashSet::new();
        for p in parts {
            for (lot, (own, info)) in p.lots.iter().zip(p.s.cases.lots.iter().zip(&p.s.info)) {
                let Some(extra) = p.rule.class(own, info) else {
                    continue;
                };
                let take = p.rule.take && !(p.rule.half_list && extra);
                let Some(t) = trade(lot, p.ruled, take, 0) else {
                    continue;
                };
                if extra {
                    outside.insert(std::ptr::from_ref(lot));
                }
                all.push(t);
            }
        }
        let trades = granted_capped(all, &|_| false, usize::MAX);
        let extra = trades
            .iter()
            .map(|t| outside.contains(&std::ptr::from_ref(t.l)))
            .collect();
        Row { trades, extra }
    }

    fn some(&self, keep: impl Fn(&Trade, bool) -> bool) -> Vec<Trade<'a>> {
        self.trades
            .iter()
            .zip(&self.extra)
            .filter(|(t, &x)| keep(t, x))
            .map(|(t, _)| t.clone())
            .collect()
    }

    /// $ of the line's lots by coin.
    fn coins(&self) -> BTreeMap<&str, (f64, usize)> {
        let mut out: BTreeMap<&str, (f64, usize)> = BTreeMap::new();
        for (t, _) in self.trades.iter().zip(&self.extra).filter(|(_, &x)| x) {
            let c = out.entry(t.l.coin.as_str()).or_default();
            c.0 += t.pnl / 4.0;
            c.1 += 1;
        }
        out
    }

    /// Row less `base` by 3-day blocks and by coins: the 95 % bands.
    fn bands(&self, base: &Row, c: &Cases) -> [f64; 4] {
        let days = i64::try_from(c.days).unwrap_or(0);
        let mut blocks: BTreeMap<i64, f64> = (0..(days + 2) / 3).map(|b| (b, 0.0)).collect();
        let mut coins: BTreeMap<&str, f64> = BTreeMap::new();
        for (sign, r) in [(1.0, self), (-1.0, base)] {
            for t in &r.trades {
                let block = ((t.l.t_in + GMT4).div_euclid(DAY_MS) - c.first) / 3;
                *blocks.entry(block).or_default() += sign * t.pnl / 4.0;
                *coins.entry(t.l.coin.as_str()).or_default() += sign * t.pnl / 4.0;
            }
        }
        let (a, b) = of_sum(&blocks);
        let (x, y) = of_sum(&coins);
        [a, b, x, y]
    }
}

fn at_fall(x: &Stats, live: &Stats) -> f64 {
    x.usd * live.fall / x.fall
}

const HEAD: &str = "row\tside\tusd\tfall\tat_live_fall\tpays\ttrades\tless_live\tblocks_lo\tblocks_hi\tcoins_lo\tcoins_hi\tline_usd\tline_lots\tline_r\tline_worst\tcoins_up\tcoins_down\tline_less10\tworst\tmonths\n";

/// The rows of one table: every row against the live of the same clock.
fn line(out: &mut String, name: &str, row: &Row, base: &Row, c: &Cases, sides: bool) {
    let live = stats(c, &base.trades);
    for (sd, side) in [(0, "all"), (1, "long"), (-1, "short")] {
        if sd != 0 && !sides {
            continue;
        }
        let trades = row.some(|t, _| sd == 0 || t.l.sd.signum() == sd);
        let x = stats(c, &trades);
        let _ = write!(
            out,
            "{name}\t{side}\t{:.2}\t{:.2}\t{:.1}\t{}\t{:.2}",
            x.usd,
            x.fall,
            at_fall(&x, &live),
            u8::from(sd == 0 && at_fall(&x, &live) > live.usd + 1e-6),
            x.trades,
        );
        if sd == 0 {
            let [a, b, p, q] = row.bands(base, c);
            let _ = write!(
                out,
                "\t{:.1}\t{a:.0}\t{b:.0}\t{p:.0}\t{q:.0}",
                x.usd - live.usd
            );
            let v = row.some(|_, extra| extra);
            let coins = row.coins();
            let mut each: Vec<f64> = coins.values().map(|c| c.0).collect();
            each.sort_by(|a, b| b.total_cmp(a));
            let usd: f64 = each.iter().sum();
            let lots = count(v.len()) / 4.0;
            let worst = v.iter().map(|t| t.pnl).fold(0.0, f64::min);
            let _ = write!(
                out,
                "\t{usd:.1}\t{lots:.2}\t{:.3}\t{worst:.1}\t{}\t{}\t{:.1}",
                usd / lots / R_USD,
                each.iter().filter(|&&x| x > 0.0).count(),
                each.iter().filter(|&&x| x < 0.0).count(),
                each.iter().skip(10).sum::<f64>(),
            );
        } else {
            out.push_str("\t\t\t\t\t\t\t\t\t\t\t\t");
        }
        let _ = writeln!(out, "\t{:.1}\t{}", x.worst, months(&x));
    }
}

/// Live with the lots of 1 February left out: a window before them reaches January.
fn base() -> Rule {
    let day = floor() * DAY_MS;
    Rule {
        out: vec![(day, day + DAY_MS)],
        ..Rule::LIVE
    }
}

fn still(window: usize, border: f64) -> Rule {
    Rule {
        extra: Extra::Still(window, border),
        ..base()
    }
}

/// The line's lots alone.
fn alone(rule: Rule) -> Rule {
    Rule {
        alone: true,
        short: false,
        ..rule
    }
}

fn halved(rule: Rule) -> Rule {
    Rule {
        take: true,
        half_list: true,
        ..rule
    }
}

fn grid_table(live: &Study) -> String {
    let mut out = String::from(HEAD);
    let b = Row::of(&[part(live, base())]);
    line(&mut out, "live", &b, &b, &live.cases, false);
    for (w, minutes) in WINDOWS.iter().enumerate() {
        for border in BORDERS {
            let row = Row::of(&[part(live, still(w, border))]);
            let name = format!(
                "live + still {} h under {:.0} %",
                minutes / 60,
                border * 100.0
            );
            line(&mut out, &name, &row, &b, &live.cases, false);
        }
    }
    out
}

struct Sets {
    live: Study,
    life: Option<Study>,
    eight: Option<Study>,
}

fn rows_table(sets: &Sets) -> String {
    let live = &sets.live;
    let c = &live.cases;
    let mut out = String::from(HEAD);
    let b = Row::of(&[part(live, base())]);
    let quiet = Rule {
        extra: Extra::Range(super::deal::QUIET),
        ..base()
    };
    let main = still(FOUR, LINE);
    let twice = Rule {
        twice: true,
        ..main.clone()
    };
    let copy = twice.lots(live);
    let rows: Vec<(&str, Row, bool)> = vec![
        ("live", Row::of(&[part(live, base())]), true),
        (
            "live + still (H-614)",
            Row::of(&[part(live, main.clone())]),
            true,
        ),
        (
            "live + still, coins with minute bars alone",
            Row::of(&[part(
                live,
                Rule {
                    bars_only: true,
                    ..main.clone()
                },
            )]),
            false,
        ),
        (
            "still line alone",
            Row::of(&[part(live, alone(main.clone()))]),
            false,
        ),
        (
            "live + quiet the day before",
            Row::of(&[part(live, quiet)]),
            false,
        ),
        (
            "live + still, the line's exit cost twice",
            Row::of(&[Part {
                s: live,
                lots: copy.as_deref().unwrap_or(&c.lots),
                rule: twice,
                ruled: false,
            }]),
            false,
        ),
        (
            "live, half on the list",
            Row::of(&[part(live, halved(base()))]),
            false,
        ),
        (
            "live + still, half on the list",
            Row::of(&[part(live, halved(main.clone()))]),
            true,
        ),
    ];
    for (name, row, sides) in &rows {
        line(&mut out, name, row, &b, c, *sides);
    }
    if let Some(eight) = &sets.eight {
        let slow = Row::of(&[part(eight, base())]);
        line(&mut out, "live at 8 ms", &slow, &slow, c, false);
        let row = Row::of(&[part(eight, main.clone())]);
        line(&mut out, "live + still at 8 ms", &row, &slow, c, false);
    }
    if let Some(life) = &sets.life {
        let list = |ruled: bool, take: bool| Part {
            s: life,
            lots: &life.cases.lots,
            rule: Rule { take, ..base() },
            ruled,
        };
        let rows: Vec<(&str, Row, bool)> = vec![
            ("live, life 1 s", Row::of(&[part(life, base())]), false),
            (
                "live + still, life 1 s",
                Row::of(&[part(life, main.clone())]),
                true,
            ),
            (
                "live, life 1 s + half on the list",
                Row::of(&[part(life, halved(base()))]),
                false,
            ),
            (
                "live + still, life 1 s + half on the list",
                Row::of(&[part(life, halved(main.clone()))]),
                true,
            ),
            ("risk L on the list", Row::of(&[list(false, false)]), false),
            ("risk LS on the list", Row::of(&[list(true, false)]), false),
            ("risk LST on the list", Row::of(&[list(true, true)]), false),
            (
                "risk L on the list + still",
                Row::of(&[list(false, false), part(live, alone(main.clone()))]),
                false,
            ),
            (
                "risk LS on the list + still",
                Row::of(&[list(true, false), part(live, alone(main.clone()))]),
                false,
            ),
            (
                "risk LST on the list + still",
                Row::of(&[list(true, true), part(live, alone(main.clone()))]),
                true,
            ),
        ];
        for (name, row, sides) in &rows {
            line(&mut out, name, row, &b, c, *sides);
        }
    }
    out
}

/// The stored books as they are, 1 February in: what the readers before this one had.
fn gate_table(sets: &Sets) -> String {
    let mut out = String::from("book\tusd\ttrades\tfall\n");
    let mut put = |name: &str, s: &Study, ruled: bool, take: bool| {
        let row = Row::of(&[Part {
            s,
            lots: &s.cases.lots,
            rule: Rule { take, ..Rule::LIVE },
            ruled,
        }]);
        let x = stats(&sets.live.cases, &row.trades);
        let _ = writeln!(out, "{name}\t{:.2}\t{:.2}\t{:.2}", x.usd, x.trades, x.fall);
    };
    put("live", &sets.live, false, false);
    if let Some(life) = &sets.life {
        put("L", life, false, false);
        put("LS", life, true, false);
        put("LST", life, true, true);
    }
    if let Some(eight) = &sets.eight {
        put("live at 8 ms", eight, false, false);
    }
    out
}

fn class(range: Option<f64>) -> (usize, &'static str) {
    match range {
        None => (5, "no window"),
        Some(r) if r < 0.05 => (0, "0 - 5 %"),
        Some(r) if r < 0.10 => (1, "5 - 10 %"),
        Some(r) if r < 0.20 => (2, "10 - 20 %"),
        Some(r) if r < 0.40 => (3, "20 - 40 %"),
        Some(_) => (4, "over 40 %"),
    }
}

/// The list's lots, each at its own result, with its info.
fn listed(s: &Study) -> Vec<(&Lot, &Info, f64)> {
    let rule = base();
    s.cases
        .lots
        .iter()
        .zip(&s.info)
        .filter(|(l, i)| rule.class(l, i) == Some(false))
        .filter_map(|(l, i)| trade(l, false, false, 0).map(|t| (l, i, t.pnl)))
        .collect()
}

fn inside_table(live: &Study) -> String {
    let mut sums: BTreeMap<(i8, usize, &str), [f64; 5]> = BTreeMap::new();
    for (l, i, pnl) in listed(live) {
        let (k, name) = class(i.still.get(FOUR).copied().flatten());
        let x = sums.entry((-l.sd.signum(), k, name)).or_default();
        x[0] += 1.0;
        x[1] += pnl;
        x[2] += pnl.min(0.0);
        if pnl < -R_USD {
            x[3] += -pnl - R_USD;
            x[4] += 1.0;
        }
    }
    let mut out =
        String::from("side\trange_4h\tlots\tr\tusd\tminus\tover_plan_usd\tover_plan_lots\n");
    for ((sd, _, name), [n, usd, minus, over, past]) in sums {
        let _ = writeln!(
            out,
            "{}\t{name}\t{:.2}\t{:.3}\t{:.1}\t{:.1}\t{:.1}\t{:.2}",
            if sd < 0 { "long" } else { "short" },
            n / 4.0,
            usd / n / R_USD,
            usd / 4.0,
            minus / 4.0,
            over / 4.0,
            past / 4.0
        );
    }
    out
}

fn named_table(live: &Study) -> String {
    let mut out = String::from("coin\tutc\tgrid\tside\trange_4h_pct\tsize\tpnl\n");
    let mut lots = listed(live);
    lots.retain(|(l, _, _)| NAMED.contains(&l.coin.as_str()));
    lots.sort_by_key(|(l, _, _)| (l.coin.clone(), l.t_in, l.grid));
    let mut minus: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
    for (l, i, pnl) in lots {
        let range = i.still.get(FOUR).copied().flatten();
        let m = minus.entry(l.coin.as_str()).or_default();
        m.0 += pnl.min(0.0);
        if range.is_some_and(|r| r >= 0.40) {
            m.1 += pnl.min(0.0);
        }
        let at = chrono::DateTime::from_timestamp_millis(l.t_in)
            .map(|t| t.format("%m-%d %H:%M:%S").to_string())
            .unwrap_or_default();
        let _ = writeln!(
            out,
            "{}\t{at}\t{}\t{}\t{}\t{:.0}\t{pnl:.2}",
            l.coin,
            l.grid,
            l.sd,
            range.map_or_else(String::new, |r| format!("{:.1}", r * 100.0)),
            l.size,
        );
    }
    for (coin, (all, over)) in minus {
        let _ = writeln!(
            out,
            "{coin}\tminuses\t{:.1}\tover 40 %\t{:.1}\tshare\t{:.2}",
            all / 4.0,
            over / 4.0,
            over / all
        );
    }
    out
}

/// The list's lots sized by their 4-hour range.
fn size_table(live: &Study) -> String {
    let mut out = String::from(
        "row\tusd\tfall\tat_live_fall\tpays\tsiren_usd\tsiren_fall\tsiren_at_live_fall\tmonths\n",
    );
    let b = Row::of(&[part(live, base())]);
    let l = stats(&live.cases, &b.trades);
    let mut rules = vec![("live".to_string(), base())];
    for border in [0.20, 0.10, 0.40] {
        for long_only in [false, true] {
            let side = if long_only { ", long alone" } else { "" };
            rules.push((
                format!("size x min(1, {:.0} % / range){side}", border * 100.0),
                Rule {
                    shrink: Some(border),
                    long_only,
                    ..base()
                },
            ));
        }
    }
    for (name, rule) in rules {
        let copy = rule.lots(live);
        let row = Row::of(&[Part {
            s: live,
            lots: copy.as_deref().unwrap_or(&live.cases.lots),
            rule,
            ruled: false,
        }]);
        let x = stats(&live.cases, &row.trades);
        let siren = stats(
            &live.cases,
            &row.some(|t, _| t.l.coin == NAMED.first().copied().unwrap_or("")),
        );
        let _ = writeln!(
            out,
            "{name}\t{:.2}\t{:.2}\t{:.1}\t{}\t{:.1}\t{:.1}\t{:.1}\t{}",
            x.usd,
            x.fall,
            at_fall(&x, &l),
            u8::from(at_fall(&x, &l) > l.usd + 1e-6),
            siren.usd,
            siren.fall,
            siren.usd * l.fall / x.fall,
            months(&x)
        );
    }
    out
}

fn assembly_table(live: &Study) -> String {
    let mut out =
        String::from("size\tline\tke\tz\tusd\tfall\tat_live_fall\tpays\tline_usd\tmonths\n");
    let l = stats(&live.cases, &Row::of(&[part(live, base())]).trades);
    for bits in 0..8_u8 {
        let [with_line, ke, z] = [1, 2, 4].map(|b| bits & b != 0);
        for shrink in [None, Some(0.10), Some(0.20), Some(0.40)] {
            let rule = Rule {
                extra: if with_line {
                    Extra::Still(FOUR, LINE)
                } else {
                    Extra::None
                },
                kept: ke.then_some(Memory::Evening),
                z,
                shrink,
                ..base()
            };
            let copy = rule.lots(live);
            let row = Row::of(&[Part {
                s: live,
                lots: copy.as_deref().unwrap_or(&live.cases.lots),
                rule,
                ruled: false,
            }]);
            let x = stats(&live.cases, &row.trades);
            let usd: f64 = row.coins().values().map(|c| c.0).sum();
            let _ = writeln!(
                out,
                "{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{:.1}\t{}\t{usd:.1}\t{}",
                shrink.map_or_else(|| "-".into(), |b| format!("{:.0} %", b * 100.0)),
                u8::from(with_line),
                u8::from(ke),
                u8::from(z),
                x.usd,
                x.fall,
                at_fall(&x, &l),
                u8::from(at_fall(&x, &l) > l.usd + 1e-6),
                months(&x)
            );
        }
    }
    out
}

fn coins_table(live: &Study) -> String {
    let row = Row::of(&[part(live, still(FOUR, LINE))]);
    let mut coins: Vec<(&str, (f64, usize))> = row.coins().into_iter().collect();
    coins.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0));
    let mut out = String::from("coin\tlots\tusd\n");
    for (coin, (usd, n)) in coins {
        let _ = writeln!(out, "{coin}\t{:.2}\t{usd:.1}", count(n) / 4.0);
    }
    out
}

fn counts_table(s: &Study) -> String {
    let rule = base();
    let mut outside = [0_usize; 3];
    let coins: BTreeSet<&str> = s.cases.lots.iter().map(|l| l.coin.as_str()).collect();
    for (l, i) in s.cases.lots.iter().zip(&s.info) {
        if rule.class(l, i).is_none() && l.sd > 0 && !l.fine && !i.broken {
            outside[0] += 1;
            outside[1] += usize::from(i.still.get(FOUR).copied().flatten().is_none());
            outside[2] += usize::from(i.range.is_none());
        }
    }
    format!(
        "what\tn\nlots read (4 grids)\t{}\ncoins\t{}\nlongs outside the list\t{}\nof them without a 4-hour window\t{}\nof them without a day before\t{}\n",
        s.cases.lots.len(),
        coins.len(),
        outside[0],
        outside[1],
        outside[2]
    )
}

/// A study of lots read straight from a book: the windows alone, no day bars, no marks of the tape.
fn plain(mut lots: Vec<Lot>, dir: &Path, a: &Args, first: i64, last: i64) -> Result<Study> {
    let orders = lots::orders(dir)?;
    walk::prints(&mut lots, &a.tape, last + 1, a.threads)?;
    let mut meta = Vec::with_capacity(lots.len());
    let mut blows = Vec::with_capacity(lots.len());
    for l in &lots {
        let t_blow = orders
            .get(&(l.grid, l.coin.clone(), l.sd, l.t_arrive))
            .with_context(|| format!("{} {}: a lot without its order", l.coin, l.t_in))?
            .0;
        blows.push(t_blow);
        meta.push(Meta {
            delay: 0,
            wait: 0,
            t_blow,
            blow_pct: 0.0,
            vol: None,
            how: 0,
            mfe: 0.0,
            mae: 0.0,
            tape: l.size * l.net,
            worst: l.net,
            pre: 0,
            repeated: false,
            past1: false,
            past10: false,
            broken: l.coin == BROKEN.0 && l.sd < 0 && (l.t_in - BROKEN.1).abs() < 1_500,
            stick: 0,
        });
    }
    let info = windows(&lots, &blows, &a.bars, &a.tape, floor().max(first - 1))?
        .into_iter()
        .zip(&meta)
        .map(|((still, ticked, minutes), m)| Info {
            k: [false; 4],
            broken: m.broken,
            range: None,
            vol: None,
            delay: 0,
            wait: 0,
            blow_pct: 0.0,
            mfe: 0.0,
            mae: 0.0,
            model: m.worst,
            btc: None,
            still,
            ticked,
            minutes,
        })
        .collect();
    let days = usize::try_from(last - first + 1)?;
    Ok(Study {
        cases: Cases {
            lots,
            meta,
            place: HashMap::new(),
            first,
            days,
            said: String::new(),
        },
        info,
    })
}

/// A study of another run of the same range: the lots' windows and step, what the rules of this file ask of them.
fn other(cases: Cases, a: &Args, floor: i64) -> Result<Study> {
    let blows: Vec<i64> = cases.meta.iter().map(|m| m.t_blow).collect();
    let info = windows(&cases.lots, &blows, &a.bars, &a.tape, floor)?
        .into_iter()
        .zip(&cases.meta)
        .map(|((still, ticked, minutes), m)| Info {
            k: [false; 4],
            broken: m.broken,
            range: None,
            vol: m.vol,
            delay: m.delay,
            wait: m.wait,
            blow_pct: m.blow_pct,
            mfe: m.mfe,
            mae: m.mae,
            model: 0.0,
            btc: None,
            still,
            ticked,
            minutes,
        })
        .collect();
    Ok(Study { cases, info })
}

fn put(a: &Args, name: &str, text: &str) -> Result<usize> {
    let path = a.out.join(format!("{name}.tsv"));
    std::fs::write(&path, text).with_context(|| format!("write {}", path.display()))?;
    Ok(text.lines().count().saturating_sub(1))
}

pub fn run(study: &Study, a: &Args, floor: i64) -> Result<()> {
    let [usd, lots_want, fall] = a.gate[..] else {
        anyhow::bail!("the gate is `usd lots fall`");
    };
    let (first, last) = (load::day_of(a.from), load::day_of(a.to));
    let copy = |c: &Cases| Cases {
        lots: c.lots.clone(),
        meta: c.meta.clone(),
        place: HashMap::new(),
        first: c.first,
        days: c.days,
        said: c.said.clone(),
    };
    let live = Study {
        cases: copy(&study.cases),
        info: study.info.clone(),
    };
    let row = Row::of(&[part(&live, Rule::LIVE)]);
    let x = stats(&live.cases, &row.trades);
    ensure!(
        (x.usd - usd).abs() < 0.06
            && (x.trades - lots_want).abs() < 0.001
            && (x.fall - fall).abs() < 0.06,
        "live is {:.3} $ / {:.2} lots / fall {:.3}, the gate asks {usd} / {lots_want} / {fall}",
        x.usd,
        x.trades,
        x.fall
    );
    ensure!(GRIDS.len() == 4, "a row is a quarter of four grids");

    let life = match (&a.life, &a.life_store) {
        (Some(dir), Some(store)) => {
            let mut loader = super::loader(a);
            loader.charge_run = load::runs_of(&a.dir);
            loader.charge_walk = Some(a.dir.join("walk-news.tsv"));
            loader.charge_cell = Some(CHARGE_CELL);
            let cases = load::read(
                &loader,
                &Source {
                    runs: GRIDS.iter().map(|g| dir.join(format!("x/p{g}"))).collect(),
                    walk: dir.join("walk-life.tsv"),
                    cell: LIFE_CELL,
                    flight: 4,
                    books: Some(store),
                },
            )?;
            Some(other(cases, a, floor)?)
        }
        _ => None,
    };
    let eight = if let Some(dir) = &a.eight_run {
        let mut cases = load::read(
            &super::loader(a),
            &Source {
                runs: load::runs_of(dir),
                walk: dir.join("walk.tsv"),
                cell: EIGHT_CELL,
                flight: 8,
                books: None,
            },
        )?;
        walk::prints(&mut cases.lots, &a.tape, last + 1, a.threads)?;
        Some(other(cases, a, floor)?)
    } else if let Some(dir) = &a.eight_lots {
        let steps = lots::steps(&a.eight_ticks)?;
        let v = lots::read(dir, &steps, first, last, 8)?;
        Some(plain(v, dir, a, first, last)?)
    } else {
        None
    };
    let sets = Sets { live, life, eight };

    std::fs::create_dir_all(&a.out)?;
    let mut rows = 0;
    rows += put(a, "still_gate", &gate_table(&sets))?;
    rows += put(a, "still_counts", &counts_table(&sets.live))?;
    rows += put(a, "still_grid", &grid_table(&sets.live))?;
    rows += put(a, "still_rows", &rows_table(&sets))?;
    rows += put(a, "still_coins", &coins_table(&sets.live))?;
    rows += put(a, "inside", &inside_table(&sets.live))?;
    rows += put(a, "named", &named_table(&sets.live))?;
    rows += put(a, "size_range", &size_table(&sets.live))?;
    rows += put(a, "assembly_still", &assembly_table(&sets.live))?;
    if let Some(dir) = &a.week {
        let day = |d: u32| {
            chrono::NaiveDate::from_ymd_opt(2026, 12, d)
                .map(load::day_of)
                .context("no such day")
        };
        let (from, to) = (day(19)?, day(25)?);
        let steps = lots::steps(&a.week_ticks)?;
        let week = plain(lots::read(dir, &steps, from, to, 4)?, dir, a, from, to)?;
        let mut out = String::from(HEAD);
        let b = Row::of(&[part(&week, base())]);
        for (name, rule) in [
            ("live", base()),
            ("live + still", still(FOUR, LINE)),
            ("still line alone", alone(still(FOUR, LINE))),
        ] {
            line(
                &mut out,
                name,
                &Row::of(&[part(&week, rule)]),
                &b,
                &week.cases,
                true,
            );
        }
        rows += put(a, "still_week", &out)?;
    }
    println!(
        "live {:.2} $ / fall {:.2}; {rows} rows written to {}",
        x.usd,
        x.fall,
        a.out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests;
