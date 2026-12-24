//! Tests 1 and 2 of the page, behind `--results`: not run before the registered page is sent.

use super::blind::{third, zero};
use super::record::col;
use super::stats::{self, Agg, Way, FEES, GROUPS};
use super::Row;
use std::collections::BTreeMap;
use std::fmt::Write as _;

const BUY_USD: f64 = 500.0;

type Items = Vec<((u16, i64), usize, f64)>;

/// The wider of the bands by 3-day blocks and by coin-days.
fn wider(rows: &[(&Row, usize, f64)], stat: &dyn Fn(&Agg) -> f64) -> (f64, f64, f64) {
    let [a, b] = [false, true].map(|block| {
        let items: Items = rows
            .iter()
            .map(|&(r, g, x)| (stats::cluster(r, block), g, x))
            .collect();
        stats::band(&stats::gather(&items), stat)
    });
    if a.2 - a.1 >= b.2 - b.1 {
        a
    } else {
        b
    }
}

fn mean(g: usize) -> impl Fn(&Agg) -> f64 {
    move |a| a.get(g).map_or(f64::NAN, |x| x.0 / x.1)
}

/// The coin or day that brought the most of the sum of the rows of group 0.
fn largest(rows: &[(&Row, usize, f64)], key: impl Fn(&Row) -> i64) -> i64 {
    let mut by: BTreeMap<i64, f64> = BTreeMap::new();
    for &(r, g, x) in rows {
        if g == 0 {
            *by.entry(key(r)).or_default() += x;
        }
    }
    by.into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(i64::MIN, |x| x.0)
}

fn line(s: &mut String, name: &str, rows: &[(&Row, usize, f64)], stat: &dyn Fn(&Agg) -> f64) {
    let coin = largest(rows, |r| i64::from(r.coin));
    let day = largest(rows, Row::day);
    let all = wider(rows, stat);
    let without = |keep: &dyn Fn(&Row) -> bool| {
        let left: Vec<(&Row, usize, f64)> = rows.iter().copied().filter(|x| keep(x.0)).collect();
        wider(&left, stat)
    };
    let nc = without(&|r| i64::from(r.coin) != coin);
    let nd = without(&|r| r.day() != day);
    let sum: f64 = rows.iter().filter(|x| x.1 == 0).map(|x| x.2).sum();
    let count = rows.iter().filter(|x| x.1 == 0).count();
    let _ = writeln!(
        s,
        "{name} | {count} | {:+.4} [{:+.4}; {:+.4}] | without the largest coin [{:+.4}; {:+.4}] | without the largest day [{:+.4}; {:+.4}] | {:.0} $",
        all.0, all.1, all.2, nc.1, nc.2, nd.1, nd.2,
        sum / 100.0 * BUY_USD
    );
}

fn test1(names: &[String], rows: &[Row], s: &mut String) {
    let at = |n: &str| col(names, n);
    let events = stats::test1(rows, true);
    let (zeros, edges) = zero(names, rows, &events);
    let one = at("move1s_sent");
    s.push_str("## test 1\nrow | events | mean net %\n");
    for (name, from, to, fees) in [
        ("THE TEST: out at stamp + 250 ms", "a4", "at250", FEES),
        ("before fees", "a4", "at250", 0.0),
        ("flight 20 ms", "a20", "at250", FEES),
        ("out + 1 s", "a4", "at1000", FEES),
        ("out + 5 s", "a4", "at5000", FEES),
        ("out + 10 s", "a4", "at10000", FEES),
    ] {
        let way = Way::new(names, from, to);
        let ev: Vec<(&Row, f64, f64)> = events
            .iter()
            .map(|&(r, side)| (r, side, way.gross(r, side) - fees))
            .filter(|x| x.2.is_finite())
            .collect();
        let plain: Vec<(&Row, usize, f64)> = ev.iter().map(|&(r, _, x)| (r, 0, x)).collect();
        line(s, name, &plain, &mean(0));
        // the zero, weighted to the events' thirds of the last second's move
        let mut weight = [0.0f64; 3];
        for &(r, side, _) in &ev {
            weight[third(edges, r.get(one) * side)] += 1.0 / super::n(ev.len());
        }
        let mut with = plain.clone();
        with.extend(
            zeros
                .iter()
                .map(|&(r, side, t)| (r, t + 1, way.gross(r, side) - fees))
                .filter(|x| x.2.is_finite()),
        );
        let diff = move |a: &Agg| {
            let z: f64 = (0..3).map(|t| weight[t] * a[t + 1].0 / a[t + 1].1).sum();
            a[0].0 / a[0].1 - z
        };
        line(s, &format!("{name}, above the zero"), &with, &diff);
        if name.starts_with("THE TEST") {
            type Cut<'a> = (&'a str, Box<dyn Fn(&Row, f64) -> bool>);
            let (fore, run) = (at("foretold"), at("run"));
            let cuts: Vec<Cut<'_>> = vec![
                ("rises", Box::new(|_, side| side > 0.0)),
                ("falls", Box::new(|_, side| side < 0.0)),
                (
                    "foretold 0.3 - 1",
                    Box::new(move |r, _| r.get(fore).abs() < 1.0),
                ),
                (
                    "foretold 1 - 2.9",
                    Box::new(move |r, _| (1.0..2.9).contains(&r.get(fore).abs())),
                ),
                ("foretold 3", Box::new(move |r, _| r.get(fore).abs() >= 2.9)),
                ("first of a run", Box::new(move |r, _| r.get(run) < 1.5)),
                ("later of a run", Box::new(move |r, _| r.get(run) > 1.5)),
            ];
            for (cut, keep) in cuts {
                let part: Vec<(&Row, usize, f64)> = ev
                    .iter()
                    .filter(|x| keep(x.0, x.1))
                    .map(|&(r, _, x)| (r, 0, x))
                    .collect();
                line(s, cut, &part, &mean(0));
            }
        }
    }
}

fn test2(names: &[String], rows: &[Row], s: &mut String) {
    let list = stats::test2(names, rows, 0, true);
    s.push_str("\n## test 2: mean move our way, % (quiet group = group 0, more to come = 1)\nrow | quiet rows | value\n");
    for (name, from, to, fees) in [
        (
            "THE TEST: quiet minus more to come, 10 s",
            "at250",
            "at10250",
            None,
        ),
        ("1 s", "at250", "at1250", None),
        ("3 s", "at250", "at3250", None),
        ("60 s", "at250", "at60250", None),
        ("entry at the stamp + 0 ms, 10 s", "at0", "at10000", None),
        (
            "entry at the stamp + 500 ms, 10 s",
            "at500",
            "at10500",
            None,
        ),
        (
            "quiet, net after fees, 10 s",
            "at250",
            "at10250",
            Some(FEES),
        ),
    ] {
        let way = Way::new(names, from, to);
        let items: Vec<(&Row, usize, f64)> = list
            .iter()
            .filter(|x| x.2 < 2)
            .map(|&(r, side, g)| (r, g, way.gross(r, side) - fees.unwrap_or(0.0)))
            .filter(|x| x.2.is_finite())
            .collect();
        if fees.is_some() {
            line(s, name, &items, &mean(0));
        } else {
            line(s, name, &items, &|a| a[0].0 / a[0].1 - a[1].0 / a[1].1);
        }
    }
    s.push_str("\ngroup | rows | mean move 10 s | against us in 1 s | in 10 s | our way in 1 s | in 10 s (means, %)\n");
    let way = Way::new(names, "at250", "at10250");
    let cols = ["min1s_px", "max1s_px", "min10s_px", "max10s_px"].map(|c| col(names, c));
    let entry = ["at250_fill_buy_px", "at250_fill_sell_px"].map(|c| col(names, c));
    for (g, name) in GROUPS.iter().enumerate() {
        let part: Vec<(&Row, f64)> = list
            .iter()
            .filter(|x| x.2 == g && way.gross(x.0, x.1).is_finite())
            .map(|x| (x.0, x.1))
            .collect();
        let count = super::n(part.len());
        let avg = |f: &dyn Fn(&Row, f64) -> f64| {
            part.iter().map(|&(r, side)| f(r, side)).sum::<f64>() / count
        };
        // against: the far end below our buy or above our sell
        let far = |r: &Row, side: f64, window: usize, against: bool| {
            let price = r.get(entry[usize::from(side < 0.0)]);
            let low = (side > 0.0) == against;
            let x = r.get(cols[window * 2 + usize::from(!low)]);
            ((x / price - 1.0) * 100.0 * side * if against { -1.0 } else { 1.0 }).max(0.0)
        };
        let _ = writeln!(
            s,
            "{name} | {} | {:+.4} | {:.4} | {:.4} | {:.4} | {:.4}",
            part.len(),
            avg(&|r, side| way.gross(r, side)),
            avg(&|r, side| far(r, side, 0, true)),
            avg(&|r, side| far(r, side, 1, true)),
            avg(&|r, side| far(r, side, 0, false)),
            avg(&|r, side| far(r, side, 1, false))
        );
    }
}

pub fn tables(names: &[String], _coins: &[String], rows: &[Row]) -> String {
    let mut s = String::new();
    test1(names, rows, &mut s);
    test2(names, rows, &mut s);
    s
}
