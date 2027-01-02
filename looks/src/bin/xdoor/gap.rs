//! TK-1129 `kb/task/TK-1129/exit-gap.md`: why the engine sells a lot worse than this reader. The same send's lot side by side -
//! the engine's stored one and this reader's sale of the same entry at a flat 4 ms - and the difference in $ split into parts that
//! add up to it exactly. Owner: «нужна максимальная правдоподобность движка».
//!
//! `xdoor gap OUT FIRST LAST THREADS SYMBOLS ROOTS STOPS WALKS E4...` - one piece of days; WALKS = the engine's `walk.tsv` files,
//! comma separated (how a lot left, whether its book was walked). OUT/gap-<piece>.tsv, a line a lot.
//! `xdoor gap-sum gap-*.tsv` - the sums by set, span, exit kind and part, and the 50 lots that differ most.

use std::collections::{BTreeMap, HashMap};

use alpha_rows::table::{Lot, Stream};
use anyhow::{bail, ensure, Context, Result};

use super::late::{Cure, Late, Plan};
use super::maker::spread;
use super::maker::{self, Maker};
use super::xtape::Tape;
use super::{Entry, Sale, Stick, MAKER, OURS, TAKER};

#[cfg(test)]
#[path = "gap_tests.rs"]
mod tests;

/// The engine's cells: version 4 and the sticks at the 4 ms road.
const CELL_V4: u32 = 8504;
const CELL_STICK: u32 = 8704;
/// The engine's `how` of a stop.
const HOW_STOP: u8 = 4;

/// A price's parts, then the parts of a whole lot; all in $ (engine less reader).
pub const PARTS: [&str; 10] = [
    "take",
    "stop's limit, 9A against 9A",
    "stop on the exchange",
    "other exit kind",
    "other ms",
    "other print, same ms",
    "book walk",
    "no book: charge",
    "reader's walk over prints",
    "no engine row",
];

/// (cell, grid, coin, side, fill ms)
pub type WalkKey = (u32, u32, String, i8, i64);

/// How the engine's lot left and whether its sale walked a book.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Walked {
    pub how: u8,
    pub booked: bool,
}

pub type Walks = HashMap<WalkKey, Walked>;

/// Rows of the two cells of the engine's `walk.tsv` files.
pub fn walks(files: &str) -> Result<Walks> {
    let mut out = Walks::new();
    for path in files.split(',') {
        let text = std::fs::read_to_string(path).with_context(|| path.to_owned())?;
        let mut lines = text.lines();
        let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
        let at = |name: &str| {
            head.iter()
                .position(|h| *h == name)
                .with_context(|| format!("{path}: no column {name}"))
        };
        let cols = [
            at("cell")?,
            at("phase")?,
            at("coin")?,
            at("sd")?,
            at("t_in_ms")?,
            at("how")?,
            at("status")?,
        ];
        for line in lines {
            let f: Vec<&str> = line.split('\t').collect();
            let [cell, grid, coin, sd, fill, how, status] =
                cols.map(|i| f.get(i).copied().unwrap_or_default());
            let cell: u32 = cell.parse()?;
            if cell != CELL_V4 && cell != CELL_STICK {
                continue;
            }
            let sd: i8 = sd.parse()?;
            let key = (
                cell,
                grid.parse()?,
                coin.to_owned(),
                sd.signum(),
                fill.parse()?,
            );
            let walked = Walked {
                how: how.parse()?,
                booked: status == "walked",
            };
            out.insert(key, walked);
        }
    }
    ensure!(!out.is_empty(), "no row of cells {CELL_V4} / {CELL_STICK}");
    Ok(out)
}

/// The price a market exit's net share came from: `net = sd (p - in) / in - maker - taker p / in`.
fn price_of(net: f64, p_in: f64, sd: f64) -> f64 {
    p_in * (net + sd + MAKER) / (sd - TAKER)
}

/// A lot's $ of the take, and of the rest that leaves by the exit: (take $, rest's $ of the order).
fn take_and_rest(l: &Lot, size: f64) -> (f64, f64) {
    let pieces = l.pieces(size, false);
    let rest = pieces.last().map_or(0.0, |p| p.freed);
    let take = pieces
        .iter()
        .take(pieces.len().saturating_sub(1))
        .map(|p| p.pnl)
        .sum();
    (take, rest)
}

/// The first print of the exit's side at or after `t`, and the last of that ms.
fn side_prints(tape: &Tape, sold: bool, t: i64) -> Option<(f64, f64)> {
    let first = (tape.at(t)..tape.t.len()).find(|&i| tape.maker(i) == sold)?;
    let ms = tape.ms(first);
    let last = (first..tape.t.len())
        .take_while(|&i| tape.ms(i) == ms)
        .filter(|&i| tape.maker(i) == sold)
        .last()?;
    Some((tape.px(first) / super::E8, tape.px(last) / super::E8))
}

/// The engine's lot and this reader's two of the same entry.
pub struct Pair<'a> {
    pub engine: &'a Lot,
    /// our own sale by 9A at a touch (no stop on the exchange), and the stop on the exchange
    pub own: &'a Lot,
    pub lim: &'a Lot,
    /// this reader saw the stop touched
    pub touched: bool,
    /// our own sale met the market at once (the price was two steps over the level)
    pub own_at_once: bool,
    pub walked: Option<Walked>,
}

/// What a pair's difference is made of.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Split {
    /// $ of the engine's lot and of the reader's `lim` lot
    pub engine: f64,
    pub reader: f64,
    pub parts: [f64; PARTS.len()],
    /// $ of the order that left by the exit, the engine's
    pub rest: f64,
}

/// The parts of one pair. `prints` = (first print of the exit's side, last of its ms) at a sale's ms.
pub fn split(x: &Pair, size: f64, prints: impl Fn(i64) -> Option<(f64, f64)>) -> Split {
    let (e, lim, own) = (x.engine, x.lim, x.own);
    let sd = f64::from(e.sd);
    let (take_e, rest_e) = take_and_rest(e, size);
    let (take_r, rest_r) = take_and_rest(lim, size);
    let mut out = Split {
        engine: take_e + rest_e * e.limit.net,
        reader: take_r + rest_r * lim.limit.net,
        rest: rest_e,
        ..Split::default()
    };
    let [take, rule, exchange, kind, ms, print, walk, charge, rwalk, missing] = &mut out.parts;
    *take = take_e - take_r + (rest_e - rest_r) * lim.limit.net;
    let exit = rest_e * (e.limit.net - lim.limit.net);
    let Some(w) = x.walked else {
        *missing = exit;
        return out;
    };
    if (w.how == HOW_STOP) != x.touched {
        *kind = exit;
        return out;
    }
    // what the stop on the exchange changes is the reader's alone; the rest is one rule against itself
    *exchange = rest_e * (own.limit.net - lim.limit.net);
    let market = rest_e * (e.limit.net - own.limit.net);
    let stopped = w.how == HOW_STOP;
    if stopped && !((e.limit.net - e.market.net).abs() < 1e-12 && x.own_at_once) {
        *rule = market;
        return out;
    }
    let sides = prints(e.market.t).zip(prints(own.limit.t));
    let Some(((first_e, last_e), (first_r, _))) = sides else {
        *missing = market;
        return out;
    };
    let (p_e, p_r) = (
        price_of(e.market.net, e.p_in, sd),
        price_of(own.limit.net, own.p_in, sd),
    );
    // $ of a price difference on the engine's rest
    let usd = rest_e * (sd - TAKER) / e.p_in;
    *ms = usd * (first_e - first_r);
    *print = usd * (last_e - first_e);
    let beyond = usd * (p_e - last_e);
    if w.booked {
        *walk = beyond;
    } else {
        *charge = beyond;
    }
    *rwalk = usd * (first_r - p_r);
    out
}

/// One stored 4 ms lot against this reader's sales of its entry: a line of the piece's table.
pub(super) fn record(
    plan: &Plan,
    st: &Stick,
    l: &Lot,
    e: &Entry,
    decide: i64,
    walks: &Walks,
) -> String {
    let sale = Sale {
        tape: st.tape,
        e,
        step: alpha::wickwalk::num::f64_from_i64(st.step),
        decide,
        fees: OURS,
    };
    let arm = |name: &str, exchange: bool| Late {
        name: name.to_owned(),
        exchange,
        ms: 0,
        busy_only: false,
        cure: Cure::Nothing,
        venue: false,
    };
    let (own, _) = plan.lot(&arm("own", false), &sale, st.coin, l.grid);
    let (lim, _) = plan.lot(&arm("lim", true), &sale, st.coin, l.grid);
    let cell = if l.stream == Stream::V4 {
        CELL_V4
    } else {
        CELL_STICK
    };
    let key = (cell, l.grid, l.coin.clone(), l.sd.signum(), l.fill);
    let pair = Pair {
        engine: l,
        own: &own,
        lim: &lim,
        touched: sale.touch(e.from, sale.level(), decide).is_some(),
        own_at_once: own.limit.net
            >= sale.net(sale.level() + f64::from(e.sd) * 2.0 * sale.step, TAKER) - 1e-12,
        walked: walks.get(&key).copied(),
    };
    let cap = if l.stream == Stream::V4 { 500.0 } else { 300.0 };
    let size = l.size.min(cap);
    let sold = l.sd > 0;
    let got = split(&pair, size, |t| side_prints(st.tape, sold, t));
    let how = pair.walked.map_or("?", |w| {
        if w.how != HOW_STOP {
            "colour"
        } else if (l.limit.net - l.market.net).abs() < 1e-12 && l.limit.t == l.market.t {
            "stop: market at once"
        } else {
            "stop: limit"
        }
    });
    let how = if pair.walked.is_some() && (how != "colour") != pair.touched {
        "the two kinds differ"
    } else {
        how
    };
    let spread = spread(&sale).map_or(-1.0, |s| s * 1e4);
    let stream = if l.stream == Stream::V4 {
        "v4"
    } else {
        "stick"
    };
    let mut line = format!(
        "{stream}\t{}\t{}\t{}\t{}\t{how}\t{size:.4}\t{spread:.3}\t{:.6}\t{:.6}\t{:.6}\t{}\t{}\t{}",
        l.grid,
        l.coin,
        l.sd,
        l.fill,
        got.rest,
        got.engine,
        got.reader,
        l.market.t,
        own.limit.t,
        decide,
    );
    for p in got.parts {
        line.push_str(&format!("\t{p:.6}"));
    }
    // the engine's own walk of the exit's book by size (version 4): what ours adds to a 25 $ order's
    let ours = l
        .walk
        .as_ref()
        .map_or(0.0, |w| got.rest * (w.per_usd(size) - w.per_usd(SMALL)));
    line.push_str(&format!("\t{ours:.6}"));
    // what the colour sale's walk would keep with the book full again at each of two and three parts: a bound
    for n in [2.0, 3.0] {
        let kept = l
            .walk
            .as_ref()
            .filter(|_| how == "colour")
            .map_or(0.0, |w| got.rest * (w.per_usd(size / n) - w.per_usd(size)));
        line.push_str(&format!("\t{kept:.6}"));
    }
    // H-661's main cell: what the share its maker's price fills does not pay - the walk, and the whole sale's difference
    let from = e.fill + 2 * plan.door.wait(st.tape, e.fill);
    let filled = if how == "colour" {
        maker::exit(plan, &sale, MAIN, from).1.filled
    } else {
        0.0
    };
    let [_, _, _, _, _, print, walk, charge, _, _] = got.parts;
    for kept in [walk, print + walk + charge] {
        line.push_str(&format!("\t{:.6}", -filled * kept));
    }
    line
}

/// H-661's main cell.
const MAIN: Maker = Maker {
    ms: 100,
    nearer: 0,
    at_price: false,
};
/// The order that walks nothing of the book beside ours, $.
const SMALL: f64 = 25.0;
const HEAD: usize = 14;

/// A lot's line, read back.
struct Row {
    stream: String,
    coin: String,
    grid: String,
    fill: i64,
    how: String,
    size: f64,
    spread: f64,
    rest: f64,
    engine: f64,
    reader: f64,
    parts: [f64; PARTS.len()],
    ours: f64,
    halves: f64,
    thirds: f64,
    kept_walk: f64,
    kept_all: f64,
    text: String,
}

fn row(line: &str) -> Result<Row> {
    let f: Vec<&str> = line.split('\t').collect();
    ensure!(
        f.len() == HEAD + PARTS.len() + 5,
        "not a lot's line: {line}"
    );
    let [stream, grid, coin, _, fill, how, size, spread, rest, engine, reader, _, _, _, parts @ ..] =
        f.as_slice()
    else {
        bail!("a short line: {line}");
    };
    let mut got = [0.0; PARTS.len()];
    for (a, b) in got.iter_mut().zip(parts) {
        *a = b.parse()?;
    }
    Ok(Row {
        stream: (*stream).to_owned(),
        coin: (*coin).to_owned(),
        grid: (*grid).to_owned(),
        fill: fill.parse()?,
        how: (*how).to_owned(),
        size: size.parse()?,
        spread: spread.parse()?,
        rest: rest.parse()?,
        engine: engine.parse()?,
        reader: reader.parse()?,
        parts: got,
        ours: f.get(HEAD + PARTS.len()).context("short")?.parse()?,
        halves: f.get(HEAD + PARTS.len() + 1).context("short")?.parse()?,
        thirds: f.get(HEAD + PARTS.len() + 2).context("short")?.parse()?,
        kept_walk: f.get(HEAD + PARTS.len() + 3).context("short")?.parse()?,
        kept_all: f.get(HEAD + PARTS.len() + 4).context("short")?.parse()?,
        text: line.to_owned(),
    })
}

/// Sums of a group of lots.
#[derive(Clone, Copy, Default)]
struct Sum {
    lots: f64,
    order: f64,
    rest: f64,
    engine: f64,
    reader: f64,
    ours: f64,
    halves: f64,
    thirds: f64,
    kept_walk: f64,
    kept_all: f64,
    parts: [f64; PARTS.len()],
}

impl Sum {
    fn add(&mut self, r: &Row) {
        self.lots += 1.0;
        self.order += r.size;
        self.rest += r.rest;
        self.engine += r.engine;
        self.reader += r.reader;
        self.ours += r.ours;
        self.halves += r.halves;
        self.thirds += r.thirds;
        self.kept_walk += r.kept_walk;
        self.kept_all += r.kept_all;
        for (a, b) in self.parts.iter_mut().zip(r.parts) {
            *a += b;
        }
    }
}

fn size_of(usd: f64) -> &'static str {
    if usd < 100.0 {
        "size under 100 $"
    } else if usd < 300.0 {
        "size 100 - 300 $"
    } else {
        "size 300 $ and more"
    }
}

fn spread_of(bps: f64) -> &'static str {
    if bps < 0.0 {
        "spread unknown"
    } else if bps < 10.0 {
        "spread under 10 bps"
    } else if bps < 30.0 {
        "spread 10 - 30 bps"
    } else {
        "spread 30 bps and more"
    }
}

fn span_of(fill: i64) -> &'static str {
    let day = alpha::breakout::xgrid::xcols::date_of_day(
        (fill + 4 * 3_600_000).div_euclid(super::DAY_MS),
    );
    super::span(&day)
}

/// `set span group lots order$ engine$ reader$ gap$ gap_bps parts... `: a quarter of the four grids' lots and $.
pub fn sum(files: &[String]) -> Result<()> {
    let mut rows = Vec::new();
    for path in files {
        for line in std::fs::read_to_string(path)
            .with_context(|| path.clone())?
            .lines()
        {
            rows.push(row(line)?);
        }
    }
    let mut by: BTreeMap<(&str, &str, String), Sum> = BTreeMap::new();
    for r in &rows {
        let sets: &[&str] = if r.stream == "v4" {
            &["v4", "c"]
        } else {
            &["c"]
        };
        for set in sets {
            for span in ["year", span_of(r.fill)] {
                for group in [
                    "all".to_owned(),
                    format!("kind: {}", r.how),
                    size_of(r.size).to_owned(),
                    spread_of(r.spread).to_owned(),
                ] {
                    by.entry((set, span, group)).or_default().add(r);
                }
            }
        }
    }
    println!(
        "set\tspan\tgroup\tlots\torder_usd\tengine_usd\treader_usd\tgap_usd\tgap_bps\t{}\tour_size_usd\thalves_usd\tthirds_usd\tmaker_kept_walk_usd\tmaker_kept_sale_usd",
        PARTS.join("\t")
    );
    for ((set, span, group), s) in by {
        let gap = s.engine - s.reader;
        let bps = if s.rest > 0.0 {
            gap / s.rest * 1e4
        } else {
            0.0
        };
        let mut text = format!(
            "{set}\t{span}\t{group}\t{:.1}\t{:.0}\t{:.1}\t{:.1}\t{:.1}\t{bps:.2}",
            s.lots / 4.0,
            s.order / 4.0,
            s.engine / 4.0,
            s.reader / 4.0,
            gap / 4.0
        );
        for p in s.parts {
            text.push_str(&format!("\t{:.1}", p / 4.0));
        }
        println!(
            "{text}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}",
            s.ours / 4.0,
            s.halves / 4.0,
            s.thirds / 4.0,
            s.kept_walk / 4.0,
            s.kept_all / 4.0
        );
    }
    rows.sort_by(|a, b| {
        (b.engine - b.reader)
            .abs()
            .total_cmp(&(a.engine - a.reader).abs())
            .then_with(|| (&a.coin, a.fill, &a.grid).cmp(&(&b.coin, b.fill, &b.grid)))
    });
    for r in rows.iter().take(50) {
        println!("top\t{}", r.text);
    }
    Ok(())
}
