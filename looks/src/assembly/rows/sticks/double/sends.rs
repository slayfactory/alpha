//! `--sends`: every order the two cells sent, filled or not, put into the streams by the reader's own rules (the list's tick rule,
//! the still line, the sticks' blow) and written as `sends-<range>-<flight>ms.tsv.zst` for `alpha-rows`' `resting=on`
//! (`kb/task/TK-1125/robot-room.md`). No rule of membership is written here: the orders go through `study` and `prepare` as lots.

use std::collections::HashMap;

use alpha::wickentry::book::tsv;
use alpha_rows::table::{Sends, Sent, Stream};
use anyhow::{Context, Result};
use sitecount::{MAKER, TAKER};

use super::super::super::super::read::{Cell, Read};
use super::super::super::super::{Args, Span};
use super::super::super::versions::third;
use super::super::super::{prepare, Row};
use super::super::{Clock, UNDER};
use crate::fastturn::load::{day_of, ticks, Cases, Meta, FINE};
use crate::fastturn::money::R_USD;
use crate::longline::{self, still};
use crate::riskset::lots::{Lot, DAY_MS, DROPPED};
use crate::riskset::money::GRIDS;

/// The order of the engine's list, beside the lot the reader takes it for.
struct Order {
    send: i64,
    arrive: i64,
    gone: i64,
    filled: bool,
}

/// The orders of one cell that were sent, on the range's days, as lots: the fill = where the engine took the order away.
fn orders(cell: u32, flight: i64, s: &Span) -> Result<(Cases, Vec<Order>)> {
    let (first, last) = (day_of(s.from), day_of(s.to));
    let steps = ticks(&s.dir)?;
    let (mut lots, mut meta, mut orders) = (Vec::new(), Vec::new(), Vec::new());
    for grid in GRIDS {
        let (head, lines) = tsv::open(&s.work.join(format!("sn/p{grid}/blow-orders.tsv")))?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "phase",
                "coin",
                "sd",
                "t_blow_ms",
                "t_bounce_ms",
                "t_order_ms",
                "t_gone_ms",
                "gone",
                "price",
                "blow_pct",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [c, phase, coin, sd, t_blow, t_bounce, t_order, t_gone, gone, price, blow] =
                tsv::fields(&line, &at)?;
            if gone == "not sent" || tsv::parse::<u32>(c)? != cell || coin == DROPPED {
                continue;
            }
            let arrive: i64 = tsv::parse(t_order)?;
            let day = arrive.div_euclid(DAY_MS);
            if day < first || day > last {
                continue;
            }
            let t_blow: i64 = tsv::parse(t_blow)?;
            let t_bounce: i64 = tsv::parse(t_bounce)?;
            let t_gone: i64 = tsv::parse(t_gone)?;
            let sd = tsv::parse::<i8>(sd)?.signum();
            let p_in: f64 = tsv::parse(price)?;
            let blow_pct: f64 = tsv::parse(blow)?;
            // as the reader's loader: the list's fine step is the blow's own day of the tick file, none = not fine
            let fine = steps
                .get(&(coin.to_string(), t_blow.div_euclid(DAY_MS)))
                .is_some_and(|x| x / p_in < FINE);
            lots.push(Lot {
                grid: tsv::parse(phase)?,
                coin: coin.to_string(),
                sd,
                t_in: t_gone,
                t_out: t_gone,
                t_arrive: arrive,
                flight,
                p_in,
                p_out: f64::NAN,
                how: String::new(),
                stop_px: f64::NAN,
                // the engine's order: 5 $ of risk over its stop, a quarter of the blow, and both fees
                size: R_USD / (blow_pct / 400.0 + MAKER + TAKER),
                net: 0.0,
                extreme: f64::NAN,
                step: p_in * 1e-6,
                fine,
                behind: None,
                book: false,
                quals: Vec::new(),
                lim: f64::NAN,
                path: Vec::new(),
                mfe_r: 0.0,
                mae_r: 0.0,
            });
            meta.push(Meta {
                delay: t_bounce - t_blow,
                wait: t_gone - arrive,
                t_blow,
                blow_pct,
                vol: None,
                how: 0,
                mfe: 0.0,
                mae: 0.0,
                tape: 0.0,
                worst: 0.0,
                pre: 0,
                repeated: false,
                past1: false,
                past10: false,
                broken: false,
                stick: 0,
            });
            orders.push(Order {
                send: arrive - flight,
                arrive,
                gone: t_gone,
                filled: gone == "filled",
            });
        }
    }
    let cases = Cases {
        lots,
        meta,
        place: HashMap::new(),
        first,
        days: usize::try_from(last - first + 1).context("days")?,
        said: String::new(),
    };
    Ok((cases, orders))
}

/// A cell whose lots are the orders: what `prepare` reads of it.
fn cell(a: &Args, s: &Span, id: u32, flight: i64) -> Result<(Cell, Vec<Order>)> {
    let (cases, orders) = orders(id, flight, s).with_context(|| format!("cell {id}"))?;
    let (first, last) = (day_of(s.from), day_of(s.to));
    let reads = cases.lots.iter().map(|_| Read::default()).collect();
    let study = longline::study(
        cases,
        &longline::Ctx {
            dir: &s.dir,
            bars: &a.bars,
            tape: &a.tape,
            carry: None,
            from: s.from,
            threads: a.threads,
        },
        ((first - 1).max(still::floor()), last),
    )?;
    let cell = Cell {
        id,
        flight,
        near: false,
        touch: false,
        study,
        reads,
        extras: Vec::new(),
        refused: (0.0, 0.0),
    };
    Ok((cell, orders))
}

/// The orders `row` takes of a cell, as one stream's; `keep` = the stream's own sieve (line, side, blow).
fn stream(
    out: &mut Vec<Sent>,
    (cell, orders): &(Cell, Vec<Order>),
    row: &Row,
    stream: Stream,
    keep: impl Fn(bool, i8, f64) -> bool,
) -> Result<()> {
    for p in prepare(cell, row, false) {
        let m = cell.study.cases.meta.get(p.at).context("meta")?;
        if !keep(p.line, p.lot.sd, m.blow_pct) {
            continue;
        }
        let o = orders.get(p.at).context("an order")?;
        out.push(Sent {
            stream,
            grid: p.lot.grid,
            coin: p.lot.coin,
            sd: p.lot.sd,
            send: o.send,
            arrive: o.arrive,
            gone: o.gone,
            filled: o.filled,
            line: p.line,
            size: p.size,
        });
    }
    Ok(())
}

/// The table of the range's sent orders at one flight.
pub(in crate::assembly::rows::sticks) fn write(a: &Args, s: &Span, c: &Clock) -> Result<()> {
    let own = third();
    let list = Row {
        still: false,
        ..own
    };
    let mut out = Vec::new();
    let v4 = cell(a, s, c.v4, c.flight)?;
    stream(&mut out, &v4, &own, Stream::V4, |_, _, _| true)?;
    drop(v4);
    let sticks = cell(a, s, c.s, c.flight)?;
    stream(&mut out, &sticks, &list, Stream::S, |_, _, blow| {
        blow < UNDER
    })?;
    stream(&mut out, &sticks, &own, Stream::C, |line, sd, blow| {
        line && sd > 0 && blow < UNDER
    })?;
    let table = Sends {
        ground: format!("{}_{}", s.from, s.to),
        flight: c.flight,
        orders: out,
    };
    let path = a.out.join(table.file_name());
    let packed = zstd::encode_all(table.text().as_bytes(), 3)?;
    std::fs::write(&path, packed).with_context(|| path.display().to_string())?;
    println!(
        "sends\t{}\t{} orders\t{}",
        table.ground,
        table.orders.len(),
        table.file_name()
    );
    Ok(())
}
