//! H-642 (`double-set.md`, items 11 and 12): every 3 - 5 % stick's order lives 40 ms in D4 and in f, on every road and under
//! three stresses; beside them 30 and 60 ms (labels), the rows at 20 ms for what was not read of them, the joined rows with a
//! ceiling, every row also without the two bad sticks, and the lots filled at 21 - 40 ms.

use std::fmt::Write as _;

use anyhow::{Context, Result};

use super::super::{Pair, FEES};
use super::item6::{taken, when, worst};
use super::{
    book_under, books_of, crowded, fixed, gate, grounds_of, items_of, joined, life, lived, measure,
    put, real, stressed, Big, Ground, Items, Line, Spec, HEAD, LIFE_DRAWS, NO_CAPS, V4,
};
use crate::assembly::{Args, Span};

const LONG: i64 = 40;
const WAYS: [(&str, f64); 3] = [
    ("as in life, way 0.6", 0.6),
    ("as in life, way 1.5", 1.5),
    ("as in life, news + 3 ms", 3.0),
];
/// The two sticks that make February - July's falls: (coin, side, the start of the fill's time, GMT+4).
const BAD: [(&str, i8, &str); 2] = [
    ("TACUSDT", 1, "07-11 02:2"),
    ("PIEVERSEUSDT", -1, "04-20 09:0"),
];

struct Rows {
    /// on every road
    main: Vec<Spec>,
    /// at 4 ms alone
    labels: Vec<Spec>,
    /// item 12: at 4 and 3 ms
    ceiled: Vec<Spec>,
}

fn rows() -> Result<Rows> {
    let of = |start: &str| -> Result<Spec> {
        joined()
            .into_iter()
            .find(|x| x.name.starts_with(start))
            .with_context(|| format!("no row {start}"))
    };
    let d4 = Spec {
        name: "D4",
        twins: false,
        ..of("d c no coin brake")?
    };
    let f = Spec {
        name: "f",
        twins: false,
        ..of("f d c no coin brake")?
    };
    let d4_long = Spec {
        name: "D4, life 40 ms",
        life: LONG,
        twins: true,
        ..d4
    };
    let f_long = Spec {
        name: "f, life 40 ms",
        life: LONG,
        twins: true,
        ..f
    };
    let still = Spec {
        name: "f, still sticks at most 250 $",
        caps: (NO_CAPS.0, 250.0),
        twins: true,
        ..f
    };
    let label = |name, of: Spec, life| Spec {
        name,
        life,
        twins: false,
        ..of
    };
    Ok(Rows {
        main: vec![V4, d4, f, still, d4_long, f_long],
        labels: vec![
            label("D4, life 30 ms", d4, 30),
            label("D4, life 60 ms", d4, 60),
            label("f, life 30 ms", f, 30),
            label("f, life 60 ms", f, 60),
        ],
        ceiled: vec![
            Spec {
                name: "D4, life 40 ms, still sticks at most 250 $",
                caps: (NO_CAPS.0, 250.0),
                ..d4_long
            },
            Spec {
                name: "D4, life 40 ms, sticks at most 300 $",
                caps: (300.0, 300.0),
                ..d4_long
            },
        ],
    })
}

fn bad_stick(p: &super::Prep) -> bool {
    p.stick
        && BAD
            .iter()
            .any(|x| x.0 == p.lot.coin && x.1 == p.lot.sd && when(p.lot.t_in).starts_with(x.2))
}

/// Each row at a road's lots without the two bad sticks, a label: its fall and $.
fn without_two(
    out: &mut String,
    g: &Ground<'_>,
    road: &str,
    spec: Spec,
    sets: Vec<Vec<&super::Prep>>,
    items: &Items<'_>,
    threads: usize,
) -> Result<()> {
    let big = spec.big.map(|(k, cap)| Big { items, k, cap });
    let books: Vec<super::Book<'_>> = sets
        .into_iter()
        .map(|mut p| {
            p.retain(|x| !bad_stick(x));
            book_under(g, p, 1.0, big, spec.caps)
        })
        .collect();
    let m = measure(g, &books, spec.room(), threads)?;
    let road = format!("{road}, without the two bad sticks");
    put(
        out,
        &Line {
            range: &g.name,
            road: &road,
            row: spec.name,
            k: spec.big.map_or(1.0, |x| x.0),
            paired: None,
        },
        &m,
    );
    Ok(())
}

/// The lots filled after 20 ms and within 40 ms on each road, a grid: all of them, and what D4's deposit took; their mean R.
fn counts(out: &mut String, g: &Ground<'_>, spec: Spec) -> Result<()> {
    let crowd = crowded(g)?;
    let late = |p: &super::Prep| -> bool {
        p.stick
            && g.at(p.lot.flight)
                .ok()
                .and_then(|f| f.waits.get(&p.at))
                .is_some_and(|&w| w > 20 && w <= LONG)
    };
    let r = |p: &super::Prep| p.lot.net / (p.lot.stop_share() + FEES);
    let mut roads: Vec<(&str, Vec<Vec<&super::Prep>>)> = vec![
        ("3 ms", vec![g.at(3)?.of(spec)]),
        ("4 ms", vec![g.at(4)?.of(spec)]),
    ];
    for (road, way_ms) in WAYS {
        let sets = (0..LIFE_DRAWS)
            .map(|d| life(g, spec, d, way_ms, &crowd))
            .collect::<Result<Vec<_>>>()?;
        roads.push((road, sets));
    }
    for (road, sets) in roads {
        // (lots a grid, their R summed, taken a grid, taken R summed, taken $ a grid), S then c
        let mut got = [[0.0_f64; 5]; 2];
        let n = super::n_of(sets.len().max(1)) * 4.0;
        for set in sets {
            for p in set.iter().filter(|p| late(p)) {
                if let Some(x) = got.get_mut(usize::from(p.line)) {
                    x[0] += 1.0 / n;
                    x[1] += r(p) / n;
                }
            }
            let b = book_under(g, set, 1.0, None, spec.caps);
            for (grid, d) in real(&b, spec.room()).iter().enumerate() {
                for (p, t) in taken(&b, grid, d) {
                    if !late(p) {
                        continue;
                    }
                    if let Some(x) = got.get_mut(usize::from(p.line)) {
                        x[2] += 1.0 / n;
                        x[3] += r(p) / n;
                        x[4] += t.pnl / n;
                    }
                }
            }
        }
        for (name, x) in ["S", "still"].iter().zip(got) {
            let _ = writeln!(
                out,
                "{}\t{road}\t{}\t{name}\t{:.1}\t{:.2}\t{:.1}\t{:.2}\t{:.0}",
                g.name,
                spec.name,
                x[0],
                x[1] / x[0].max(1e-9),
                x[2],
                x[3] / x[2].max(1e-9),
                x[4],
            );
        }
    }
    Ok(())
}

pub(in crate::assembly::rows::sticks) fn long_life(
    pairs: &[Pair<'_>],
    a: &Args,
    spans: &[Span],
    ranges: &[String],
) -> Result<Vec<(&'static str, String)>> {
    let threads = a.threads;
    let grounds = grounds_of(pairs, true)?;
    // every stopped lot sold at the market at once: no limit at the stop
    let markets = grounds_of(pairs, false)?;
    let set = rows()?;
    for g in &grounds {
        gate(g, threads)?;
    }
    let mut at4 = HEAD.to_owned();
    let mut stress = HEAD.to_owned();
    let mut roads = HEAD.to_owned();
    let mut late = String::from(
        "range\troad\trow\tstream\tlots_a_grid\tmean_r\ttaken_a_grid\ttaken_r\ttaken_usd\n",
    );
    let mut five = String::from("range\troad\trow\tplace\tfields\n");
    for (g, market) in grounds.iter().zip(&markets) {
        let at = ranges
            .iter()
            .position(|r| *r == g.name)
            .with_context(|| format!("{}: no range", g.name))?;
        let span = spans.get(at).context("a span")?;
        let quotes = a.quotes.get(at).context("--quotes: one to each --range")?;
        let books = books_of(g, a, span, quotes)?;
        let items = items_of(g, &books)?;
        let at_market = items_of(market, &books)?;
        let save = |name: &str, text: &str| {
            std::fs::write(a.out.join(name), text).with_context(|| name.to_owned())
        };
        let d4_long = set
            .main
            .iter()
            .find(|x| x.name == "D4, life 40 ms")
            .copied()
            .context("D4 at 40 ms")?;
        counts(&mut late, g, d4_long)?;
        save("h642-late.tsv", &late)?;
        let shown: Vec<Spec> = set
            .main
            .iter()
            .skip(1)
            .chain(&set.ceiled)
            .copied()
            .collect();
        worst(&mut five, g, &shown, &items)?;
        save("h642-worst.tsv", &five)?;

        let first: Vec<Spec> = set
            .main
            .iter()
            .chain(&set.labels)
            .chain(&set.ceiled)
            .copied()
            .collect();
        let second: Vec<Spec> = set.main.iter().chain(&set.ceiled).copied().collect();
        fixed(&mut at4, g, 4, &first, Some(&items), threads)?;
        save("h642-rows.tsv", &at4)?;
        for &spec in &second {
            without_two(
                &mut at4,
                g,
                "4 ms",
                spec,
                vec![g.at(4)?.of(spec)],
                &items,
                threads,
            )?;
        }
        save("h642-rows.tsv", &at4)?;
        stressed(&mut stress, g, &second, Some(&items), threads)?;
        save("h642-stress.tsv", &stress)?;
        for &spec in &second {
            let big = spec.big.map(|(k, cap)| Big {
                items: &at_market,
                k,
                cap,
            });
            let lots = market.at(4)?.of(spec);
            let books = vec![book_under(market, lots, 1.0, big, spec.caps)];
            let m = measure(market, &books, spec.room(), threads)?;
            put(
                &mut stress,
                &Line {
                    range: &g.name,
                    road: "4 ms, every stop at the market at once",
                    row: spec.name,
                    k: spec.big.map_or(1.0, |x| x.0),
                    paired: None,
                },
                &m,
            );
        }
        save("h642-stress.tsv", &stress)?;

        fixed(&mut roads, g, 3, &second, Some(&items), threads)?;
        save("h642-roads.tsv", &roads)?;
        for &spec in &second {
            without_two(
                &mut roads,
                g,
                "3 ms",
                spec,
                vec![g.at(3)?.of(spec)],
                &items,
                threads,
            )?;
        }
        save("h642-roads.tsv", &roads)?;
        let crowd = crowded(g)?;
        for way in WAYS {
            lived(&mut roads, g, &set.main, Some(&items), &[way], threads)?;
            save("h642-roads.tsv", &roads)?;
            for &spec in &set.main {
                let sets = (0..LIFE_DRAWS)
                    .map(|d| life(g, spec, d, way.1, &crowd))
                    .collect::<Result<Vec<_>>>()?;
                without_two(&mut roads, g, way.0, spec, sets, &items, threads)?;
            }
            save("h642-roads.tsv", &roads)?;
        }
    }
    Ok(vec![
        ("h642-rows.tsv", at4),
        ("h642-stress.tsv", stress),
        ("h642-roads.tsv", roads),
        ("h642-late.tsv", late),
        ("h642-worst.tsv", five),
    ])
}
