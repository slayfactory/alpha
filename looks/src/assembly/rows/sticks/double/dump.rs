//! `--sticks double-dump`: every lot's outcome written once into the table `alpha-rows` replays (`looks/lots`,
//! `kb/task/TK-1125/fast-rows.md`): version 4's and the sticks' of each flight, with both readings of the stop and, for version 4,
//! what a larger order meets. A range a run, a file a flight. Owner: «можно ли то что делается ускорить кратно?».

use std::path::Path;

use alpha_rows::table::{multiple, Exit, Lot, Stream, Table, Walk, QUALS_USD};
use anyhow::{ensure, Context, Result};

use super::super::Pair;
use super::{books_of, gate, grounds_of, items_of, wait, Ground, Items, Prep, Streams};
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

/// One lot of a stream; `now` = the same lot with every stopped one sold at the market at once.
fn lot(stream: Stream, p: &Prep, now: &Prep, walk: Option<Walk>) -> Result<Lot> {
    let l = &p.lot;
    ensure!(
        (p.at, l.t_in, l.grid) == (now.at, now.lot.t_in, now.lot.grid),
        "{}: the two readings of the stop are not lot by lot",
        l.coin
    );
    let (price, share) = p.take.as_ref().map_or((l.p_in, 0.0), |t| (t.0, t.1));
    let mut quals = Vec::new();
    let mut left = QUALS_USD * share / l.p_in;
    for &(t, coins) in p.take.iter().flat_map(|t| &t.2) {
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
            net: l.net,
        },
        market: Exit {
            t: now.lot.t_out,
            net: now.lot.net,
        },
        quals,
        walk,
    })
}

fn lots(f: &Streams<'_>, now: &Streams<'_>, items: &Items<'_>) -> Result<Vec<Lot>> {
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
            out.push(lot(stream, p, q, walked)?);
        }
    }
    Ok(out)
}

/// The tables of a range, a file a flight.
fn save(g: &Ground<'_>, now: &Ground<'_>, items: &Items<'_>, out: &Path) -> Result<()> {
    for f in &g.flights {
        let table = Table {
            ground: g.name.clone(),
            first: g.first,
            days: g.days,
            flight: f.flight,
            lots: lots(f, now.at(f.flight)?, items)?,
        };
        let path = out.join(table.file_name());
        let packed = zstd::encode_all(table.text().as_bytes(), 3)?;
        std::fs::write(&path, packed).with_context(|| path.display().to_string())?;
        println!(
            "dump\t{}\t{} lots\t{}",
            g.name,
            table.lots.len(),
            path.display()
        );
    }
    Ok(())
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
        save(g, now, &items, &a.out)?;
        if a.stick_waits.is_empty() {
            continue;
        }
        // H-643: the same tables with the sticks' exits under each wait, a directory a wait
        wait::count(pairs, g)?;
        for (k, &ms) in a.stick_waits.iter().enumerate() {
            let under = wait::under(pairs, k, ms)?;
            let under = under
                .iter()
                .find(|x| x.name == g.name)
                .with_context(|| format!("{}: no range", g.name))?;
            let out = a.out.join(format!("wait-{ms}"));
            std::fs::create_dir_all(&out)?;
            save(under, now, &items, &out)?;
        }
    }
    Ok(())
}
