//! What is printed before any money (the page's «Before any money»): the gate, the counts, the $ on the tape, the spread of the zero and
//! three rows by hand. No move of the price of any group of a test.

use super::record::{col, Day, EMPTY, FLIGHT_MS, FORETOLD, KNOWN_MS, ZERO};
use super::rows;
use super::stats::{self, Way, GROUPS};
use super::{date, Args, Gated, Row, DAY_MS, LAST_DAY};
use alpha::wickentry::tape::CoinTape;
use anyhow::Result;
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;

fn size_class(x: f64) -> &'static str {
    match x.abs() {
        v if v < 1.0 => "0.3 - 1",
        v if v < 2.9 => "1 - 2.9",
        _ => "3",
    }
}

pub fn gate(rows: &[(u16, Gated)], lost_far: usize) -> String {
    #[derive(Default)]
    struct A {
        rows: usize,
        first: usize,
        right: usize,
        coins: HashSet<u16>,
        days: HashSet<i64>,
        coin_days: HashSet<(u16, i64)>,
    }
    let mut by: BTreeMap<&str, A> = BTreeMap::new();
    for &(coin, g) in rows {
        for key in [
            size_class(g.foretold),
            "all",
            if g.on { "all, on" } else { "all, back" },
        ] {
            let a = by.entry(key).or_default();
            a.rows += 1;
            a.first += usize::from(g.first);
            a.right += usize::from(g.moved * g.foretold > 0.0);
            a.coins.insert(coin);
            a.days.insert(g.day);
            a.coin_days.insert((coin, g.day));
        }
    }
    let mut s = String::from("## gate: the critic's table (every day of the mark store, no cut but LYNUSDT)\nforetold % | rows | first of a run | the row went that way | coins | days | coin-days\n");
    for (k, a) in by {
        let _ = writeln!(
            s,
            "{k} | {} | {} | {:.3} | {} | {} | {}",
            a.rows,
            a.first,
            super::n(a.right) / super::n(a.rows),
            a.coins.len(),
            a.days.len(),
            a.coin_days.len()
        );
    }
    let _ = writeln!(s, "rows that the 15 % rule took out though foretold 0.3 % and more (the rule reads the row itself): {lost_far}");
    s
}

pub fn cuts(coins: &[String], gone: &[(u16, i64)], closing: usize) -> String {
    let mut s = format!("\n## cuts\nrows of 0.3 % and more (printed or foretold) in the last half hour before a delisting: {closing}\ncontracts whose tape ends at 09:00 UTC: ");
    for &(c, t) in gone {
        let _ = write!(
            s,
            "{} {}, ",
            coins.get(usize::from(c)).map_or("?", String::as_str),
            date(t.div_euclid(DAY_MS))
        );
    }
    s.push('\n');
    s
}

fn count_line<'a>(s: &mut String, test: &str, group: &str, rows: impl Iterator<Item = &'a Row>) {
    let (mut n, mut coins, mut days, mut cd) =
        (0usize, HashSet::new(), HashSet::new(), HashSet::new());
    for r in rows {
        n += 1;
        coins.insert(r.coin);
        days.insert(r.day());
        cd.insert((r.coin, r.day()));
    }
    let _ = writeln!(
        s,
        "{test} | {group} | {n} | {} | {} | {}",
        coins.len(),
        days.len(),
        cd.len()
    );
}

/// The zero's rows with the third of the price's move in the last second, and the edges of the thirds (from the events).
pub fn zero<'a>(
    names: &[String],
    rows: &'a [Row],
    events: &[(&Row, f64)],
) -> (Vec<(&'a Row, f64, usize)>, [f64; 2]) {
    let one = col(names, "move1s_sent");
    let mut seen: Vec<f64> = events
        .iter()
        .map(|&(r, s)| r.get(one) * s)
        .filter(|x| x.is_finite())
        .collect();
    seen.sort_by(f64::total_cmp);
    let edge = |k: usize| seen.get(seen.len() * k / 3).copied().unwrap_or(f64::NAN);
    let edges = [edge(1), edge(2)];
    let dir = col(names, "dir");
    let out = rows
        .iter()
        .filter(|r| r.flags & ZERO != 0)
        .map(|r| {
            let side = r.get(dir);
            (r, side, third(edges, r.get(one) * side))
        })
        .collect();
    (out, edges)
}

pub fn third(edges: [f64; 2], x: f64) -> usize {
    usize::from(x >= edges[0]) + usize::from(x >= edges[1])
}

pub fn counts(names: &[String], rows: &[Row]) -> String {
    let at = |n: &str| col(names, n);
    let mut s = String::from(
        "\n## counts after the cuts\ntest | group | rows | coins | days | coin-days\n",
    );
    let every = stats::test1(rows, false);
    let events = stats::test1(rows, true);
    count_line(
        &mut s,
        "1",
        "foretold rows, before one lot a coin and side",
        every.iter().map(|x| x.0),
    );
    count_line(
        &mut s,
        "1",
        "events (one lot a coin and side)",
        events.iter().map(|x| x.0),
    );
    let pick = |name: &str, keep: &dyn Fn(&Row, f64) -> bool, s: &mut String| {
        count_line(
            s,
            "1",
            name,
            events.iter().filter(|x| keep(x.0, x.1)).map(|x| x.0),
        );
    };
    for class in ["0.3 - 1", "1 - 2.9", "3"] {
        pick(
            &format!("foretold {class}"),
            &|r, _| size_class(r.get(at("foretold"))) == class,
            &mut s,
        );
    }
    pick("rises (buy)", &|_, side| side > 0.0, &mut s);
    pick("falls (sell)", &|_, side| side < 0.0, &mut s);
    pick("first of a run", &|r, _| r.get(at("run")) < 1.5, &mut s);
    pick("later of a run", &|r, _| r.get(at("run")) > 1.5, &mut s);
    pick(
        "inside a blow's minute (has a zero)",
        &|r, _| r.get(at("in_minute")) > 0.0,
        &mut s,
    );
    pick(
        "outside any blow's minute",
        &|r, _| r.get(at("in_minute")) == 0.0,
        &mut s,
    );
    let way = Way::new(names, "a4", "at250");
    pick(
        "with both prints (way in and way out)",
        &|r, side| way.gross(r, side).is_finite(),
        &mut s,
    );
    let (zero, edges) = zero(names, rows, &events);
    let one = at("move1s_sent");
    for t in 0..3 {
        pick(
            &format!("third {} of the last second's move", t + 1),
            &|r, side| r.get(one).is_finite() && third(edges, r.get(one) * side) == t,
            &mut s,
        );
        count_line(
            &mut s,
            "1 zero",
            &format!("third {}", t + 1),
            zero.iter().filter(|x| x.2 == t).map(|x| x.0),
        );
    }
    let _ = writeln!(
        s,
        "thirds of the last second's move toward the send, edges %: {:.3}, {:.3}",
        edges[0], edges[1]
    );
    for one_lot in [false, true] {
        let list = stats::test2(names, rows, 0, one_lot);
        let label = if one_lot { "events" } else { "before one lot" };
        count_line(
            &mut s,
            "2",
            &format!("all, {label}"),
            list.iter().map(|x| x.0),
        );
        for (g, name) in GROUPS.iter().enumerate() {
            count_line(
                &mut s,
                "2",
                &format!("{name}, {label}"),
                list.iter().filter(|x| x.2 == g).map(|x| x.0),
            );
        }
    }
    let empty = stats::test2(names, rows, EMPTY, true);
    count_line(
        &mut s,
        "2",
        "the empty clock (+500 ms), events",
        empty.iter().map(|x| x.0),
    );
    s
}

fn percentiles(s: &mut String, what: &str, mut v: Vec<f64>, all: usize) {
    v.retain(|x| x.is_finite());
    let zero = v.iter().filter(|&&x| x == 0.0).count();
    let _ = writeln!(
        s,
        "{what} | {all} | {} | {zero} | {:.0} | {:.0} | {:.0}",
        v.len(),
        stats::quantile(&mut v, 1),
        stats::quantile(&mut v, 5),
        stats::quantile(&mut v, 9)
    );
}

pub fn usd(names: &[String], rows: &[Row]) -> String {
    let at = |n: &str| col(names, n);
    let mut s = String::from(
        "\n## $ on the tape and in the books\nwhat | rows | known | of them 0 | p10 | p50 | p90\n",
    );
    let events = stats::test1(rows, true);
    for flight in ["a4", "a20"] {
        let cols = [
            at(&format!("{flight}_buy50")),
            at(&format!("{flight}_sell50")),
        ];
        let v: Vec<f64> = events
            .iter()
            .map(|&(r, side)| r.get(cols[usize::from(side < 0.0)]))
            .collect();
        percentiles(
            &mut s,
            &format!(
                "test 1, our side's prints, 50 ms after arrival (flight {})",
                &flight[1..]
            ),
            v,
            events.len(),
        );
    }
    for (name, best) in [
        ("test 1, the best level we take", ["ask_usd", "bid_usd"]),
        ("test 1, within 0.05 % of it", ["ask005_usd", "bid005_usd"]),
    ] {
        let cols = [at(best[0]), at(best[1])];
        let v: Vec<f64> = events
            .iter()
            .map(|&(r, side)| r.get(cols[usize::from(side < 0.0)]))
            .collect();
        percentiles(&mut s, name, v, events.len());
    }
    let list = stats::test2(names, rows, 0, true);
    let bin = [at("bin250_300_buy_usd"), at("bin250_300_sell_usd")];
    let v: Vec<f64> = list
        .iter()
        .map(|&(r, side, _)| r.get(bin[usize::from(side < 0.0)]))
        .collect();
    percentiles(
        &mut s,
        "test 2, our side's prints, stamp + 250 .. 300 ms",
        v,
        list.len(),
    );
    for (name, best) in [
        (
            "test 2, the best level we take",
            ["after_ask_usd", "after_bid_usd"],
        ),
        (
            "test 2, within 0.05 % of it",
            ["after_ask005_usd", "after_bid005_usd"],
        ),
    ] {
        let cols = [at(best[0]), at(best[1])];
        let v: Vec<f64> = list
            .iter()
            .map(|&(r, side, _)| r.get(cols[usize::from(side < 0.0)]))
            .collect();
        percentiles(&mut s, name, v, list.len());
    }
    s
}

/// The spread of the zero and what each test can see in 80 of 100 (two sided 5 %: 2.8 standard errors).
pub fn spread(names: &[String], rows: &[Row]) -> String {
    let mut s = String::from(
        "\n## spread and what can be seen (80 of 100, two sided 5 %; no mean is printed)\n",
    );
    let events = stats::test1(rows, true);
    let way = Way::new(names, "a4", "at250");
    let (zero, _) = zero(names, rows, &events);
    let events: Vec<&Row> = events
        .iter()
        .filter(|&&(r, side)| way.gross(r, side).is_finite())
        .map(|x| x.0)
        .collect();
    let zero: Vec<(&Row, f64)> = zero
        .iter()
        .map(|&(r, side, _)| (r, way.gross(r, side)))
        .filter(|x| x.1.is_finite())
        .collect();
    let mut mde = [(0.0f64, 0.0f64); 2];
    for (k, block) in [false, true].into_iter().enumerate() {
        let values: Vec<((u16, i64), f64)> = zero
            .iter()
            .map(|&(r, x)| (stats::cluster(r, block), x))
            .collect();
        let (sd, rho) = stats::spread(&values);
        let ce: Vec<_> = events.iter().map(|r| stats::cluster(r, block)).collect();
        let cz: Vec<_> = values.iter().map(|x| x.0).collect();
        let (se_e, se_z) = (stats::se(&ce, sd, rho), stats::se(&cz, sd, rho));
        mde[k] = (2.8 * se_e, 2.8 * se_e.hypot(se_z));
        let _ = writeln!(
            s,
            "test 1 zero, clusters by {}: {} zero rows, SD of the move {sd:.3} %, correlation inside {rho:.3}; {} events: smallest mean against 0 {:.3} %, against the zero {:.3} %",
            if block { "3-day blocks" } else { "coin-days" },
            values.len(),
            ce.len(),
            mde[k].0,
            mde[k].1
        );
    }
    let _ = writeln!(
        s,
        "test 1, the wider of the two: {:.3} % against 0, {:.3} % against the zero (the page's line 0.15 %)",
        mde[0].0.max(mde[1].0),
        mde[0].1.max(mde[1].1)
    );
    let ten = Way::new(names, "at250", "at10250");
    let empty = stats::test2(names, rows, EMPTY, true);
    let real = stats::test2(names, rows, 0, true);
    let mut wide = [(0.0f64, 0.0f64); 2];
    for (k, block) in [false, true].into_iter().enumerate() {
        let values: Vec<((u16, i64), f64)> = empty
            .iter()
            .map(|&(r, side, _)| (stats::cluster(r, block), ten.gross(r, side)))
            .filter(|x| x.1.is_finite())
            .collect();
        let (sd, rho) = stats::spread(&values);
        let of = |g: usize| {
            let c: Vec<_> = real
                .iter()
                .filter(|&&(r, side, group)| group == g && ten.gross(r, side).is_finite())
                .map(|x| stats::cluster(x.0, block))
                .collect();
            (stats::se(&c, sd, rho), c.len())
        };
        let (quiet, more) = (of(0), of(1));
        wide[k] = (2.8 * quiet.0.hypot(more.0), 2.8 * quiet.0);
        let _ = writeln!(
            s,
            "test 2 empty clock, clusters by {}: {} rows, SD of the 10 s move {sd:.3} %, correlation inside {rho:.3}; quiet {} and more {}: smallest difference {:.3} %, the quiet group's own mean {:.3} %",
            if block { "3-day blocks" } else { "coin-days" },
            values.len(),
            quiet.1,
            more.1,
            wide[k].0,
            wide[k].1
        );
    }
    let _ = writeln!(
        s,
        "test 2, the wider of the two: difference {:.3} %, the quiet group alone {:.3} %",
        wide[0].0.max(wide[1].0),
        wide[0].1.max(wide[1].1)
    );
    s
}

fn clock(t: i64) -> String {
    chrono::DateTime::from_timestamp_millis(t)
        .map_or_else(String::new, |x| x.format("%d.%m %H:%M:%S%.3f").to_string())
}

/// Three foretold rows on raw prints and raw mark rows: the middle one (by time) of the first rows of a run of each size.
pub fn hand(names: &[String], coins: &[String], rows: &[Row], a: &Args) -> Result<String> {
    let at = |n: &str| col(names, n);
    let events = stats::test1(rows, true);
    let mut s = String::from("\n## three rows by hand (UTC; raw mark rows and raw prints)\n");
    for class in ["0.3 - 1", "1 - 2.9", "3"] {
        let list: Vec<&(&Row, f64)> = events
            .iter()
            .filter(|x| size_class(x.0.get(at("foretold"))) == class && x.0.get(at("run")) < 1.5)
            .collect();
        let Some(&&(r, side)) = list.get(list.len() / 2) else {
            continue;
        };
        let coin = coins.get(usize::from(r.coin)).map_or("?", String::as_str);
        let v = rows::load(&a.marks, coin)?;
        let told = rows::told(&v);
        let j = v.partition_point(|m| m.t < r.s);
        let _ = writeln!(
            s,
            "\n{coin}, foretold {class}, we {}: row S = {} ({})",
            if side > 0.0 { "buy" } else { "sell" },
            r.s,
            clock(r.s)
        );
        for k in j.saturating_sub(3)..(j + 2).min(v.len()) {
            let (Some(m), Some(t)) = (v.get(k), told.get(k)) else {
                continue;
            };
            let _ = writeln!(
                s,
                "  mark row {} mark {:.8} index {:.8} printed {:+.3} % foretold {:+.3} %",
                clock(m.t),
                m.mark / 1e8,
                m.index / 1e8,
                t.moved,
                t.foretold
            );
        }
        let send = r.pt + KNOWN_MS;
        let mut tape = CoinTape::with_last_day(&a.tape, coin, LAST_DAY);
        let Some(day) = Day::load(&mut tape, r.day(), LAST_DAY) else {
            continue;
        };
        let _ = writeln!(
            s,
            "  our send {} (row before + {KNOWN_MS} ms), arrival {}",
            clock(send),
            clock(send + FLIGHT_MS)
        );
        let (sl, usd, bm) = tape.slice_usd_bm(send, r.s + 600, send);
        let raw = |s: &mut String, from: i64, what: &str| {
            let start = sl.t.partition_point(|&t| t < from);
            for i in start..(start + 4).min(sl.t.len()) {
                let (Some(&t), Some(&p), Some(&u), Some(&m)) =
                    (sl.t.get(i), sl.pe8.get(i), usd.get(i), bm.get(i))
                else {
                    continue;
                };
                let _ = writeln!(
                    s,
                    "    {what}: {} {} {:.8} {u:.0} $",
                    clock(t),
                    if m { "sell" } else { "buy " },
                    super::f(p) / 1e8
                );
            }
        };
        raw(&mut s, send + FLIGHT_MS, "prints from the arrival");
        let entry = day.first(send + FLIGHT_MS, side > 0.0);
        let exit = day.first(r.s + 250 + FLIGHT_MS, side < 0.0);
        if let Some(e) = entry {
            let _ = writeln!(
                s,
                "  first print of our side after arrival: {} {:.8}",
                clock(e.0),
                e.1
            );
        }
        raw(&mut s, r.s + 250 + FLIGHT_MS, "prints from S + 254");
        if let Some(e) = exit {
            let _ = writeln!(s, "  way out (sent S + 250): {} {:.8}", clock(e.0), e.1);
        }
        let cols = if side > 0.0 {
            ["a4_buy_ms", "a4_buy_px", "at250_fill_sell_px"]
        } else {
            ["a4_sell_ms", "a4_sell_px", "at250_fill_buy_px"]
        };
        let _ = writeln!(
            s,
            "  the table holds: way in S{:+.0} ms at {}, way out at {}; flags {}, FORETOLD = {}",
            r.get(at(cols[0])),
            r.get(at(cols[1])),
            r.get(at(cols[2])),
            r.flags,
            r.flags & FORETOLD != 0
        );
    }
    Ok(s)
}
