//! `--sends`: every order the two cells sent, filled or not, put into the streams by the reader's own rules (the list's tick rule,
//! the still line, the sticks' blow) and written as `sends-<range>-<flight>ms.tsv.zst` for `alpha-rows`' `resting=on`
//! (`kb/task/TK-1125/robot-room.md`). No rule of membership is written here: the orders go through `study` and `prepare` as lots.
//! Every sent order of the engine's list is then in the table or left out for a named reason (`count.rs`); a remainder stops
//! the write.

use std::collections::{BTreeMap, HashMap};

use alpha::wickentry::book::tsv;
use alpha_rows::table::{Sends, Sent, Stream};
use anyhow::{Context, Result};
use sitecount::{MAKER, TAKER};

use super::super::super::super::read::{Cell, Read};
use super::super::super::super::{Args, Span};
use super::super::super::versions::third;
use super::super::super::{prepare, rules, Row};
use super::super::{Clock, UNDER};
use crate::fastturn::load::{day_of, ticks, Cases, Meta, FINE};
use crate::fastturn::money::R_USD;
use crate::longline::{self, still};
use crate::riskset::lots::{Lot, DAY_MS, DROPPED};
use crate::riskset::money::GRIDS;

mod count;
#[cfg(test)]
mod tests;

use count::{Coins, Count};

/// The order of the engine's list, beside the lot the reader takes it for.
struct Order {
    send: i64,
    arrive: i64,
    gone: i64,
    filled: bool,
}

/// A sent line of the engine's list.
struct Line<'a> {
    grid: u32,
    coin: &'a str,
    sd: i8,
    t_blow: i64,
    t_bounce: i64,
    arrive: i64,
    gone: i64,
    price: f64,
    blow_pct: f64,
}

/// The lot and its facts the reader's rules are asked of; `fine` = the list's tick rule.
fn case(o: &Line<'_>, fine: bool, flight: i64) -> (Lot, Meta) {
    let lot = Lot {
        grid: o.grid,
        coin: o.coin.to_string(),
        sd: o.sd,
        t_in: o.gone,
        t_out: o.gone,
        t_arrive: o.arrive,
        flight,
        p_in: o.price,
        p_out: f64::NAN,
        how: String::new(),
        stop_px: f64::NAN,
        // the engine's order: 5 $ of risk over its stop, a quarter of the blow, and both fees
        size: R_USD / (o.blow_pct / 400.0 + MAKER + TAKER),
        net: 0.0,
        extreme: f64::NAN,
        step: o.price * 1e-6,
        fine,
        behind: None,
        book: false,
        quals: Vec::new(),
        lim: f64::NAN,
        path: Vec::new(),
        mfe_r: 0.0,
        mae_r: 0.0,
    };
    let meta = Meta {
        delay: o.t_bounce - o.t_blow,
        // an order is not a fill: the lots' 1 s life judges none here, each order's own end is `alpha-rows`' (`measure`)
        wait: 0,
        t_blow: o.t_blow,
        blow_pct: o.blow_pct,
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
    };
    (lot, meta)
}

/// The orders of one cell that were sent, as lots: the fill = where the engine took the order away. `count` takes every sent
/// line, and the ones left out before any rule is asked.
fn orders(cell: u32, flight: i64, s: &Span, count: &mut Count) -> Result<(Cases, Vec<Order>)> {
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
            if gone == "not sent" || tsv::parse::<u32>(c)? != cell {
                continue;
            }
            count.sent += 1;
            if coin == DROPPED {
                count.before("the dropped coin");
                continue;
            }
            let arrive: i64 = tsv::parse(t_order)?;
            let day = arrive.div_euclid(DAY_MS);
            if day < first || day > last {
                count.before("outside the range's days");
                continue;
            }
            let o = Line {
                grid: tsv::parse(phase)?,
                coin,
                sd: tsv::parse::<i8>(sd)?.signum(),
                t_blow: tsv::parse(t_blow)?,
                t_bounce: tsv::parse(t_bounce)?,
                arrive,
                gone: tsv::parse(t_gone)?,
                price: tsv::parse(price)?,
                blow_pct: tsv::parse(blow)?,
            };
            // as the reader's loader: the list's fine step is the blow's own day of the tick file, none = not fine
            let fine = steps
                .get(&(coin.to_string(), o.t_blow.div_euclid(DAY_MS)))
                .is_some_and(|x| x / o.price < FINE);
            let (lot, facts) = case(&o, fine, flight);
            lots.push(lot);
            meta.push(facts);
            orders.push(Order {
                send: arrive - flight,
                arrive,
                gone: o.gone,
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

/// Every order of a cell counted by the page's words, not by `prepare`: list / still, its stream, and why it is out.
fn classify(
    (cell, _): &(Cell, Vec<Order>),
    own: &Row,
    sticks: bool,
    count: &mut Count,
) -> Result<()> {
    let (rule, list) = rules(own);
    let c = &cell.study.cases;
    for ((l, m), i) in c.lots.iter().zip(&c.meta).zip(&cell.study.info) {
        let coins = if list.class(l, i).is_some() {
            Coins::List
        } else if rule.class(l, i).is_some() {
            Coins::Still
        } else {
            Coins::Neither
        };
        let stream = match (sticks, coins) {
            (_, Coins::Neither) => None,
            (false, _) => Some(Stream::V4),
            (true, Coins::List) => Some(Stream::S),
            (true, Coins::Still) => Some(Stream::C),
        };
        let why = if l.t_in.div_euclid(DAY_MS) <= still::floor() {
            Some("1 February")
        } else if coins == Coins::Neither {
            Some("neither a list coin nor a still one")
        } else if sticks && m.blow_pct >= UNDER {
            Some("a blow of 5 % and over")
        } else if sticks && coins == Coins::Still && l.sd < 0 {
            Some("short on a still coin")
        } else {
            None
        };
        count.order(stream, coins, why);
    }
    Ok(())
}

/// A cell whose lots are the orders: what `prepare` reads of it.
fn cell(a: &Args, s: &Span, id: u32, flight: i64, count: &mut Count) -> Result<(Cell, Vec<Order>)> {
    let (cases, orders) = orders(id, flight, s, count).with_context(|| format!("cell {id}"))?;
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
    let mut counts = BTreeMap::new();
    let mut counted = Count::default();
    let v4 = cell(a, s, c.v4, c.flight, &mut counted)?;
    classify(&v4, &own, false, &mut counted)?;
    stream(&mut out, &v4, &own, Stream::V4, |_, _, _| true)?;
    drop(v4);
    counts.insert(c.v4, counted);
    let mut counted = Count::default();
    let sticks = cell(a, s, c.s, c.flight, &mut counted)?;
    classify(&sticks, &own, true, &mut counted)?;
    stream(&mut out, &sticks, &list, Stream::S, |_, _, blow| {
        blow < UNDER
    })?;
    stream(&mut out, &sticks, &own, Stream::C, |line, sd, blow| {
        line && sd > 0 && blow < UNDER
    })?;
    counts.insert(c.s, counted);
    let ground = format!("{}_{}", s.from, s.to);
    for (id, counted) in &counts {
        // version 4's orders are its cell's, both sticks' streams the other's
        let in_table = out
            .iter()
            .filter(|x| (*id == c.v4) == (x.stream == Stream::V4))
            .map(|x| (x.stream, x.line));
        print!("{}", counted.check(&ground, *id, in_table)?);
    }
    let table = Sends {
        ground,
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
