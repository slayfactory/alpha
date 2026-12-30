//! `--sticks double-dump`: every lot's outcome written once into the table `alpha-rows` replays (`looks/lots`,
//! `kb/task/TK-1125/fast-rows.md`): version 4's and the sticks' of each flight, with both readings of the stop and, for version 4,
//! what a larger order meets. A range a run, a file a flight. Owner: «можно ли то что делается ускорить кратно?».

use alpha_rows::table::{multiple, Exit, Lot, Stream, Table, Walk, QUALS_USD};
use anyhow::{ensure, Context, Result};

use super::super::Pair;
use super::{books_of, gate, grounds_of, items_of, Items, Prep, Streams};
use crate::assembly::read::Read;
use crate::assembly::{Args, Span};

/// The sizes the walk of the book is kept at, $: every 25 up to 1 000, then every 250 up to the largest order asked.
fn sizes(base: f64) -> Vec<f64> {
    let mut out: Vec<f64> = (1..=40_u32).map(|i| 25.0 * f64::from(i)).collect();
    out.extend((5..=8_u32).map(|i| 250.0 * f64::from(i)));
    // version 4's own size and the doubled ones exactly, so that the rows of the run are not interpolated
    out.extend([100, 150, 200].map(|n| multiple(n) * base));
    out
}

fn walk(items: &Items<'_>, p: &Prep) -> Option<Walk> {
    let item = items.get(&(p.lot.flight, p.at))?;
    let (cap, knots) = item.walk(&sizes(p.size.min(super::CAP)))?;
    Some(Walk { cap, knots })
}

/// The lot's net under PS-1575's rules (`clean-2025.md`) and whether its whole size is lost, where they change it: a lot with no
/// exit at its contract's last print; a sale into an empty book at the lot's whole size when the book is against us and `worst`,
/// else at the exit's print. `limit` = the reading with the limit at the stop (its rest may be the later market sale).
fn charged(r: &Read, limit: bool, worst: bool) -> Option<(f64, bool)> {
    if let Some(net) = r.open {
        return Some((net, false));
    }
    let empty = match r.stop.filter(|_| limit) {
        None => r.empty_stored,
        Some(_) if r.filled => None,
        Some(_) => r.empty_rest,
    };
    empty.map(|e| {
        if worst && e.against {
            (-1.0, true)
        } else {
            (e.at_print, false)
        }
    })
}

/// One lot of a stream; `now` = the same lot with every stopped one sold at the market at once.
fn lot(
    stream: Stream,
    p: &Prep,
    now: &Prep,
    walk: Option<Walk>,
    read: &Read,
    worst: bool,
) -> Result<Lot> {
    let l = &p.lot;
    let (limit, market) = (charged(read, true, worst), charged(read, false, worst));
    // a lot whose whole size is lost has no early take and no larger order's walk
    let whole = limit.is_some_and(|x| x.1) || market.is_some_and(|x| x.1);
    ensure!(
        (p.at, l.t_in, l.grid) == (now.at, now.lot.t_in, now.lot.grid),
        "{}: the two readings of the stop are not lot by lot",
        l.coin
    );
    let take = p.take.as_ref().filter(|_| !whole);
    let (price, share) = take.map_or((l.p_in, 0.0), |t| (t.0, t.1));
    let mut quals = Vec::new();
    let mut left = QUALS_USD * share / l.p_in;
    for &(t, coins) in take.iter().flat_map(|t| &t.2) {
        if left <= 0.0 {
            break;
        }
        left -= coins.min(left);
        quals.push((t, coins));
    }
    Ok(Lot {
        stream,
        grid: l.grid,
        coin: l.coin.clone(),
        sd: l.sd,
        send: l.send(),
        arrive: l.t_arrive,
        fill: l.t_in,
        line: p.line,
        size: p.size,
        p_in: l.p_in,
        price,
        share,
        limit: Exit {
            t: l.t_out,
            net: limit.map_or(l.net, |x| x.0),
        },
        market: Exit {
            t: now.lot.t_out,
            net: market.map_or(now.lot.net, |x| x.0),
        },
        quals,
        walk: walk.filter(|_| !whole),
        book: l.book,
    })
}

/// The lots of a flight; `worst` = an empty book against us costs the whole size. With them, a line for each lot the rules changed.
fn lots(
    f: &Streams<'_>,
    now: &Streams<'_>,
    items: &Items<'_>,
    worst: bool,
) -> Result<(Vec<Lot>, Vec<Fault>)> {
    let mut faults = Vec::new();
    let mut out = Vec::new();
    // S and the still sticks: those of 20 ms first, then the longer ones, the order of the candidates
    for (stream, mine, theirs) in [
        (Stream::V4, &f.v4, &now.v4),
        (Stream::S, &f.s, &now.s),
        (Stream::S, &f.s_long, &now.s_long),
        (Stream::C, &f.c, &now.c),
        (Stream::C, &f.c_long, &now.c_long),
    ] {
        ensure!(
            mine.len() == theirs.len(),
            "the two readings of the stop differ in lots"
        );
        for (p, q) in mine.iter().zip(theirs) {
            let walked = (stream == Stream::V4).then(|| walk(items, p)).flatten();
            let cell = if stream == Stream::V4 {
                f.cell
            } else {
                f.sticks
            };
            let read = cell.reads.get(p.at).context("a lot without its read")?;
            let empty = read.empty_stored.is_some() || read.empty_rest.is_some();
            if read.open.is_some() || empty {
                faults.push(Fault {
                    empty,
                    line: format!(
                        "{}\t{}\t{}\t{}\t{}\tnet {:.4} -> {:.4}",
                        if empty { "empty-book" } else { "open" },
                        p.lot.coin,
                        p.lot.grid,
                        p.lot.sd,
                        p.lot.t_in,
                        p.lot.net,
                        charged(read, true, worst).map_or(p.lot.net, |x| x.0),
                    ),
                });
            }
            out.push(lot(stream, p, q, walked, read, worst)?);
        }
    }
    Ok((out, faults))
}

/// The still sticks a row of 40 ms may order whose coin was judged on under 235 of the still line's 240 minute closes: coin,
/// fill (ms), closes.
fn still_short(f: &Streams<'_>) -> Vec<String> {
    let quick = f.c.iter();
    let slow = f
        .c_long
        .iter()
        .filter(|p| f.waits.get(&p.at).is_some_and(|&w| w <= 40));
    quick
        .chain(slow)
        .filter_map(|p| {
            let minutes = f.sticks.study.info.get(p.at)?.minutes;
            (minutes < 235).then(|| format!("{}\t{}\t{minutes}", p.lot.coin, p.lot.t_in))
        })
        .collect()
}

/// A lot the rules of `charged` changed.
struct Fault {
    empty: bool,
    line: String,
}

fn save(table: &Table, dir: &std::path::Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(table.file_name());
    let packed = zstd::encode_all(table.text().as_bytes(), 3)?;
    std::fs::write(&path, packed).with_context(|| path.display().to_string())
}

pub(in crate::assembly::rows::sticks) fn write(
    pairs: &[Pair<'_>],
    a: &Args,
    spans: &[Span],
    ranges: &[String],
) -> Result<()> {
    let grounds = grounds_of(pairs, true)?;
    let market = grounds_of(pairs, false)?;
    for (g, now) in grounds.iter().zip(&market) {
        if g.at(4).is_ok() {
            gate(g, a.threads)?;
        }
        let at = ranges
            .iter()
            .position(|r| *r == g.name)
            .with_context(|| format!("{}: no range", g.name))?;
        let span = spans.get(at).context("a span")?;
        let quotes = a.quotes.get(at).context("--quotes: one to each --range")?;
        let books = books_of(g, a, span, quotes)?;
        let items = items_of(g, &books)?;
        for f in &g.flights {
            let now = now.at(f.flight)?;
            let (lots_worst, faults) = lots(f, now, &items, true)?;
            let mut table = Table {
                ground: g.name.clone(),
                first: g.first,
                days: g.days,
                flight: f.flight,
                lots: lots_worst,
                books: true,
            };
            save(&table, &a.out)?;
            println!(
                "dump\t{}\t{} lots\t{}",
                g.name,
                table.lots.len(),
                table.file_name()
            );
            for x in &faults {
                println!("fault\t{}\t{}\t{}", g.name, f.flight, x.line);
            }
            println!(
                "faults\t{}\t{}\tempty book {}\topen {}",
                g.name,
                f.flight,
                faults.iter().filter(|x| x.empty).count(),
                faults.iter().filter(|x| !x.empty).count()
            );
            for x in still_short(f) {
                println!("still-c\t{}\t{}\t{x}", g.name, f.flight);
            }
            // the second reading of the marks: the empty-book lots at their exit's print
            table.lots = lots(f, now, &items, false)?.0;
            save(&table, &a.out.join("print"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
