//! H-643 (`kb/task/TK-1125/stick-wait.md`): D4 (version 4 + list sticks + still longs off the list, 1 000 $ room, no coin
//! brake) with a shorter wait of the limit at the stop on the 3 - 5 % sticks alone; version 4's lots keep 100 ms.
//! Owner: «ну давай ещзе поищешь взлом для сокращения риска».

use std::collections::BTreeMap;
use std::fmt::Write as _;

use anyhow::{Context, Result};

use super::{
    book, crowded, gate, grounds, life, measure, n_of, put, real, stressed, trade_of, Book, Ground,
    Line, Pair, Prep, Spec, Trade, HEAD, LIFE_DRAWS, V4, WAYS, WIDE,
};
use crate::assembly::read::Cell;
use crate::assembly::Args;
use crate::riskset::lots::HOUR_MS;

/// The page's wait, ms.
const PAGE: i64 = 100;
/// A loss over this, $: 5 % of the deposit.
const HEAVY: f64 = 25.0;
/// Fills this far apart are one stick.
const STICK_MS: i64 = 60_000;
/// The moments the count reads the limit's fill by, ms from its arrival.
const BY: [i64; 6] = [0, 5, 10, 20, 50, 100];

fn d4() -> Spec {
    Spec {
        name: "D4",
        s: true,
        c: true,
        brake: false,
        cap: WIDE,
        big: None,
        stick_cap: f64::INFINITY,
    }
}

fn stopped(cell: &Cell, p: &Prep) -> bool {
    cell.study.cases.meta.get(p.at).is_some_and(|m| m.how == 4)
}

fn when(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms + 4 * HOUR_MS)
        .map_or_else(String::new, |t| t.format("%m-%d %H:%M:%S").to_string())
}

/// A stick's lot under the wait at place `k` of the list: a stopped lot's exit is the stored one, or the limit's.
fn swapped(cell: &Cell, p: &Prep, k: usize, wait: i64) -> Prep {
    let mut out = p.clone();
    let Some(own) = cell.study.cases.lots.get(p.at) else {
        return out;
    };
    if !stopped(cell, p) {
        return out;
    }
    out.lot.t_out = own.t_out;
    out.lot.net = own.net;
    let got = cell.reads.get(p.at).and_then(|r| r.wait.as_ref());
    if let Some((t, net)) = got
        .filter(|_| wait > 0)
        .and_then(|w| w.exits.get(k).copied().flatten())
    {
        out.lot.t_out = t;
        out.lot.net = net;
    }
    out
}

/// The grounds with every stick's lot under the wait at place `k`.
fn under<'a>(pairs: &[Pair<'a>], k: usize, wait: i64) -> Result<Vec<Ground<'a>>> {
    let mut out = grounds(pairs)?;
    for g in &mut out {
        for f in &mut g.flights {
            let cell = pairs
                .iter()
                .find(|p| p.range == g.name && p.flight == f.flight)
                .with_context(|| format!("{}: no pair at {} ms", g.name, f.flight))?
                .s;
            for p in f.s.iter_mut().chain(f.c.iter_mut()) {
                *p = swapped(cell, p, k, wait);
            }
        }
    }
    Ok(out)
}

/// Item 2, no $: the stopped sticks' lots a grid by the ms by which their limit filled, list and still apart; the lots with
/// no sale of the walk by name; how many of the page's exits the wait of 100 ms does not give back.
fn counted(
    out: &mut String,
    missing: &mut String,
    pairs: &[Pair<'_>],
    base: &Ground<'_>,
    waits: &[i64],
) -> Result<()> {
    for f in &base.flights {
        let cell = pairs
            .iter()
            .find(|p| p.range == base.name && p.flight == f.flight)
            .context("a pair")?
            .s;
        for (class, lots) in [("list", &f.s), ("still", &f.c)] {
            let mut by: BTreeMap<String, usize> = BTreeMap::new();
            let mut differ = 0_usize;
            for p in lots {
                *by.entry("all lots".to_owned()).or_default() += 1;
                if !stopped(cell, p) {
                    continue;
                }
                *by.entry("stopped".to_owned()).or_default() += 1;
                let Some(w) = cell.reads.get(p.at).and_then(|r| r.wait.as_ref()) else {
                    *by.entry("no crossing or no walk".to_owned()).or_default() += 1;
                    let l = &p.lot;
                    let _ = writeln!(
                        missing,
                        "{}\t{} ms\t{class}\t{}\t{}\t{}\tno crossing or no walk",
                        base.name,
                        f.flight,
                        l.coin,
                        l.sd,
                        when(l.t_in)
                    );
                    continue;
                };
                if w.unwalked {
                    *by.entry("a later sale not walked".to_owned()).or_default() += 1;
                    let l = &p.lot;
                    let _ = writeln!(
                        missing,
                        "{}\t{} ms\t{class}\t{}\t{}\t{}\ta later sale not walked",
                        base.name,
                        f.flight,
                        l.coin,
                        l.sd,
                        when(l.t_in)
                    );
                }
                let name = if w.at_once {
                    "took at arrival".to_owned()
                } else {
                    w.filled_ms
                        .and_then(|ms| BY.iter().find(|&&x| ms <= x))
                        .map_or_else(
                            || "not within 100 ms".to_owned(),
                            |x| format!("filled by {x:03} ms"),
                        )
                };
                *by.entry(name).or_default() += 1;
                if let Some(k) = waits.iter().position(|&x| x == PAGE) {
                    let q = swapped(cell, p, k, PAGE);
                    differ += usize::from(
                        q.lot.t_out != p.lot.t_out || q.lot.net.to_bits() != p.lot.net.to_bits(),
                    );
                }
            }
            by.insert("100 ms differs from the page's exit".to_owned(), differ);
            for (name, n) in by {
                let _ = writeln!(
                    out,
                    "{}\t{} ms\t{class}\t{name}\t{:.2}",
                    base.name,
                    f.flight,
                    n_of(n) / 4.0
                );
            }
        }
    }
    Ok(())
}

/// The lots the deposit took on the grid: ($, order, the lot).
fn taken<'p>(b: &Book<'p>, grid: usize, took: &[(usize, usize)]) -> Vec<(Trade<'p>, &'p Prep)> {
    let Some(g) = b.grids.get(grid) else {
        return Vec::new();
    };
    took.iter()
        .filter_map(|&(i, size)| {
            let p = g.at.get(i).and_then(|&j| b.prep.get(j).copied())?;
            trade_of(b, g, i, size).map(|t| (t, p))
        })
        .collect()
}

/// The five worst lots of the row's real path (a lot once over the four grids) and the lots a grid losing over 25 $, on a
/// road of one or more books (as in life: the draws; the worst lots are the first draw's).
fn worst(
    out: &mut String,
    heavy: &mut String,
    g: &Ground<'_>,
    road: &str,
    row: &str,
    books: &[Book<'_>],
) {
    let spec = d4();
    let (mut sticks, mut own, mut lost) = (0.0, 0.0, 0.0);
    let n = n_of(books.len().max(1)) * 4.0;
    for (draw, b) in books.iter().enumerate() {
        let mut lots = Vec::new();
        for (grid, d) in real(b, spec.room()).iter().enumerate() {
            for (t, p) in taken(b, grid, &d.took) {
                if t.pnl < -HEAVY {
                    if p.stick {
                        sticks += 1.0 / n;
                    } else {
                        own += 1.0 / n;
                    }
                    lost += t.pnl / n;
                }
                lots.push((t.pnl, t.size, p));
            }
        }
        if draw > 0 {
            continue;
        }
        lots.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut seen: Vec<(&str, i8, i64)> = Vec::new();
        for (pnl, size, p) in lots {
            let l = &p.lot;
            if seen
                .iter()
                .any(|x| x.0 == l.coin && x.1 == l.sd && (x.2 - l.t_in).abs() <= STICK_MS)
            {
                continue;
            }
            seen.push((&l.coin, l.sd, l.t_in));
            let class = match (p.stick, p.line) {
                (false, false) => "version 4",
                (false, true) => "version 4 still",
                (true, false) => "list stick",
                (true, true) => "still stick",
            };
            let _ = writeln!(
                out,
                "{}\t{road}\t{row}\t{}\t{class}\t{}\t{}\t{}\t{size:.0}\t{:.3}\t{pnl:.1}",
                g.name,
                seen.len(),
                l.coin,
                l.sd,
                when(l.t_in),
                100.0 * l.stop_share(),
            );
            if seen.len() == 5 {
                break;
            }
        }
    }
    let _ = writeln!(
        heavy,
        "{}\t{road}\t{row}\t{sticks:.2}\t{own:.2}\t{lost:.1}",
        g.name
    );
}

struct Texts {
    rows: String,
    worst: String,
    heavy: String,
}

fn said(
    t: &mut Texts,
    g: &Ground<'_>,
    road: &str,
    row: &str,
    books: &[Book<'_>],
    threads: usize,
) -> Result<()> {
    let m = measure(g, books, d4().room(), threads)?;
    put(
        &mut t.rows,
        &Line {
            range: &g.name,
            road,
            row,
            k: 1.0,
            paired: None,
        },
        &m,
    );
    worst(&mut t.worst, &mut t.heavy, g, road, row, books);
    Ok(())
}

/// Every road of one row on one ground: 4 ms, 3 ms, as in life; the two stresses at 4 ms.
fn roads(
    t: &mut Texts,
    stress: &mut String,
    g: &Ground<'_>,
    row: &str,
    spec: Spec,
    threads: usize,
) -> Result<()> {
    for flight in [4, 3] {
        let b = vec![book(g, g.at(flight)?.of(spec), 1.0, None)];
        said(t, g, &format!("{flight} ms"), row, &b, threads)?;
    }
    let crowd = crowded(g)?;
    for (road, way_ms) in WAYS {
        let books = (0..LIFE_DRAWS)
            .map(|d| Ok(book(g, life(g, spec, d, way_ms, &crowd)?, 1.0, None)))
            .collect::<Result<Vec<_>>>()?;
        said(t, g, road, row, &books, threads)?;
    }
    stressed(
        stress,
        g,
        &[Spec {
            name: if row == "version 4" {
                "version 4"
            } else {
                "D4"
            },
            ..spec
        }],
        None,
        threads,
    )
}

pub(in crate::assembly::rows::sticks) fn run(
    pairs: &[Pair<'_>],
    a: &Args,
) -> Result<Vec<(&'static str, String)>> {
    let threads = a.threads;
    let waits = &a.stick_waits;
    let base = grounds(pairs)?;
    let mut counts = String::from("range\tflight\tclass\tmoment\tlots_a_grid\n");
    let mut missing = String::from("range\tflight\tclass\tcoin\tside\tfilled\twhy\n");
    for g in &base {
        gate(g, threads)?;
        counted(&mut counts, &mut missing, pairs, g, waits)?;
    }
    let save = |name: &str, text: &str| {
        std::fs::write(a.out.join(name), text).with_context(|| name.to_owned())
    };
    save("wait-count.tsv", &counts)?;
    save("wait-missing.tsv", &missing)?;
    print!("== wait-count.tsv\n{counts}");
    let mut t = Texts {
        rows: HEAD.to_owned(),
        worst: String::from(
            "range\troad\trow\tplace\tclass\tcoin\tside\tfilled\torder_usd\tstop_pct\tusd\n",
        ),
        heavy: String::from("range\troad\trow\tsticks_over25_a_grid\tothers\tlost_usd\n"),
    };
    let mut stress = HEAD.to_owned();
    for g in &base {
        roads(&mut t, &mut stress, g, "version 4", V4, threads)?;
        println!("done\t{}\tversion 4", g.name);
    }
    for (k, &wait) in waits.iter().enumerate() {
        let row = format!("D4, sticks wait {wait} ms");
        for g in &under(pairs, k, wait)? {
            roads(&mut t, &mut stress, g, &row, d4(), threads)?;
            // the stress rows are named by their row's spec: put the wait in
            stress = stress.replace("\tD4\t", &format!("\t{row}\t"));
            println!("done\t{}\t{row}", g.name);
            save("wait-rows.tsv", &t.rows)?;
            save("wait-worst.tsv", &t.worst)?;
            save("wait-heavy.tsv", &t.heavy)?;
            save("wait-stress.tsv", &stress)?;
        }
    }
    Ok(vec![
        ("wait-rows.tsv", t.rows),
        ("wait-stress.tsv", stress),
        ("wait-worst.tsv", t.worst),
        ("wait-heavy.tsv", t.heavy),
        ("wait-count.tsv", counts),
        ("wait-missing.tsv", missing),
    ])
}
