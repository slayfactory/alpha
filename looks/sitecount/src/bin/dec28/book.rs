//! One book's periods: every grid dealt once over all its lots from 1 October (the fill cap's ledger, the held deposit and the
//! brake's sum are carried), then the lots of a period read out of that one deal by their GMT+4 day of entry.

use std::collections::HashMap;
use std::fmt::Write as _;

use sitecount::brake::{Replay, LAUNCH};
use sitecount::count::{
    count, deal_ruled, falls, reward, Body, Counting, How, Money, Piece, Rule, Taken,
};
use sitecount::feed::{self, Feed};

use crate::{label, read, write, New, DAY_MS, DEC1, DEC19, FEB1, GMT4, JAN1, NOV1, OCT1};

#[cfg(test)]
mod tests;

const GRIDS: [u32; 4] = [0, 250, 500, 750];
/// The deposit, fixed.
const START: f64 = 500.0;

/// The periods, `[from, to)` in GMT+4 days: the new days, and 19.12, 1.12 and 1.10 to the last of them, with no upper bound (a
/// UTC day ends at 04:00 of the next one by this clock); the same from 19.12 and 1.12 to the day before the new ones.
fn spans(new: New) -> Vec<(String, i64, i64)> {
    let New { first, last } = new;
    let to_last = |from| (label(from, last), from, i64::MAX);
    let mut out = vec![to_last(first), to_last(DEC19), to_last(DEC1)];
    out.push((format!("1.10-{}", label(last, last)), OCT1, i64::MAX));
    for from in [DEC19, DEC1] {
        if from < first {
            out.push((label(from, first - 1), from, first));
        }
    }
    out.push(("1.10-18.12".to_string(), OCT1, DEC19));
    out
}
const SIDES: [(&str, i8); 3] = [("all", 0), ("long", 1), ("short", -1)];

/// The page's order as it is, or cut by the launch brake; the pieces of every taken lot are kept.
struct Run {
    brake: Option<Replay>,
    /// the side table's word on every lot
    sides: Vec<Side>,
    cut: f64,
    pieces: HashMap<usize, Vec<Piece>>,
    cuts: HashMap<usize, f64>,
}

impl Rule for Run {
    fn order(&mut self, at: usize, t_in: i64, want: f64) -> f64 {
        let send = t_in - self.sides.get(at).map_or(0, |s| s.ahead);
        self.cut = self.brake.as_mut().map_or(1.0, |b| b.size(send));
        want * self.cut
    }

    /// Version 4's thin-book cut (spec-v9 section 8.3): the size feed leaves it out, the side table holds it.
    fn size(&mut self, at: usize, b: &Body, got: f64) -> f64 {
        got * b.scale * self.sides.get(at).map_or(1.0, |s| s.scale)
    }

    fn others(&mut self, _at: usize, b: &Body) -> f64 {
        b.others * self.cut
    }

    fn took(&mut self, at: usize, _worst: f64, mine: &[Piece]) {
        if let Some(b) = &mut self.brake {
            for p in mine {
                b.piece(p.0, p.2, START);
            }
        }
        self.pieces.insert(at, mine.to_vec());
        self.cuts.insert(at, self.cut);
    }
}

struct Grid {
    book: Feed,
    /// without the brake, with it
    deals: [(Counting, Run); 2],
}

/// What the reader's side table says of one lot.
#[derive(Clone, Copy)]
struct Side {
    /// the fill after the send, ms
    ahead: i64,
    /// the part of the order the size rule keeps
    scale: f64,
}

/// The send and the size factor of every lot of a grid from the reader's side table `text` (of `path`), line for line with the feed.
fn sides(path: &str, text: &str, book: &Feed) -> Result<Vec<Side>, String> {
    let mut out = Vec::with_capacity(book.lots.len());
    for (line, l) in text.lines().skip(1).zip(&book.lots) {
        let f: Vec<&str> = line.split('\t').collect();
        let [coin, t_in, t_send, _, scale, ..] = f.as_slice() else {
            return Err(format!("{path}: a line of {} words", f.len()));
        };
        let ms = |s: &str| s.parse::<i64>().map_err(|_| format!("not a time: {s}"));
        let name = usize::try_from(l.coin).ok().and_then(|i| book.coins.get(i));
        if name.map(String::as_str) != Some(*coin) || ms(t_in)? != l.t_in {
            return Err(format!("{path}: {coin} {t_in} is not the feed's lot"));
        }
        out.push(Side {
            ahead: l.t_in - ms(t_send)?,
            scale: scale
                .parse::<f64>()
                .map_err(|_| format!("not a factor: {scale}"))?,
        });
    }
    if out.len() != book.lots.len() {
        return Err(format!(
            "{path}: {} lines, {} lots",
            out.len(),
            book.lots.len()
        ));
    }
    Ok(out)
}

fn grid(dir: &str, g: u32, half: f64, since: i64) -> Result<Grid, String> {
    let book = feed::read(&read(&format!("{dir}/feed-{g}.tsv"))?)?;
    let path = format!("{dir}/stick-{g}.tsv");
    let sides = sides(&path, &read(&path)?, &book)?;
    let deals = [
        deal_since(&book, &sides, g, half, false, since),
        deal_since(&book, &sides, g, half, true, since),
    ];
    Ok(Grid { book, deals })
}

/// One grid's lots from 1 October dealt on one deposit, without the brake or with it.
#[cfg(test)]
fn deal(book: &Feed, sides: &[Side], g: u32, half: f64, brake: bool) -> (Counting, Run) {
    deal_since(book, sides, g, half, brake, OCT1)
}

/// One grid's lots from the day `since` dealt on one deposit, without the brake or with it.
fn deal_since(
    book: &Feed,
    sides: &[Side],
    g: u32,
    half: f64,
    brake: bool,
    since: i64,
) -> (Counting, Run) {
    let how = How {
        period: 0,
        lev: 1.0,
        money: Money::Fixed,
        start: START,
        half,
        market: None,
    };
    let mut run = Run {
        brake: brake.then(|| Replay::new(LAUNCH)),
        sides: sides.to_vec(),
        cut: 1.0,
        pieces: HashMap::new(),
        cuts: HashMap::new(),
    };
    let order = book
        .lots
        .iter()
        .enumerate()
        .filter(|(_, l)| l.grid == g && (l.t_in + GMT4).div_euclid(DAY_MS) >= since)
        .map(|(at, _)| (at, 0));
    let c = deal_ruled(&book.lots, order, &how, &mut run);
    (c, run)
}

/// The figures of one period of one deal: $, largest fall $ and %, risk / reward, trades, won %, worst trade $.
fn figures(g: &Grid, brake: usize, from: i64, to: i64, side: i8) -> [f64; 7] {
    let mut out = [0.0; 7];
    let Some((c, run)) = g.deals.get(brake) else {
        return out;
    };
    let taken: Vec<Taken> = c
        .taken
        .iter()
        .filter(|t| {
            g.book.lots.get(t.at).is_some_and(|l| {
                let day = (l.t_in + GMT4).div_euclid(DAY_MS);
                day >= from && day < to && (side == 0 || l.sd == side)
            })
        })
        .copied()
        .collect();
    let pieces: Vec<Piece> = taken
        .iter()
        .flat_map(|t| run.pieces.get(&t.at).cloned().unwrap_or_default())
        .collect();
    let usd: f64 = taken.iter().map(|t| t.pnl).sum();
    let (fall, share) = falls(&pieces, START, false);
    let wins = taken.iter().filter(|t| t.pnl > 0.0).count();
    let worst = taken.iter().map(|t| t.pnl).fold(0.0, f64::min);
    let n = taken.len();
    let one = Counting {
        taken,
        pieces: Vec::new(),
        dead: None,
    };
    out = [
        usd,
        fall,
        share,
        reward(&one),
        count(n),
        100.0 * count(wins) / count(n.max(1)),
        worst,
    ];
    out
}

fn periods(spans: &[(String, i64, i64)], name: &str, grids: &[Grid]) -> String {
    let mut out = String::from(
        "book\tperiod\tbrake\tside\tgrid\tusd\tfall_usd\tfall_pct\trisk_reward\ttrades\twon_pct\tworst_usd\n",
    );
    let line = |out: &mut String, head: &str, v: [f64; 7]| {
        let [usd, fall, share, rr, n, won, worst] = v;
        let _ = writeln!(
            out,
            "{head}\t{usd:.1}\t{fall:.1}\t{share:.2}\t{rr:.2}\t{n:.2}\t{won:.1}\t{worst:.2}"
        );
    };
    for (period, from, to) in spans {
        for (brake, with) in ["no", "brake"].iter().enumerate() {
            for (side, sd) in SIDES {
                let each: Vec<[f64; 7]> = grids
                    .iter()
                    .map(|g| figures(g, brake, *from, *to, sd))
                    .collect();
                let mut mean = [0.0; 7];
                for v in &each {
                    for (m, x) in mean.iter_mut().zip(v) {
                        *m += x / count(each.len());
                    }
                }
                let head = format!("{name}\t{period}\t{with}\t{side}");
                if let Some(first) = each.first() {
                    line(&mut out, &format!("{head}\t0"), *first);
                }
                line(&mut out, &format!("{head}\t4g"), mean);
            }
        }
    }
    out
}

/// The GMT+4 day each month from February 2026 starts at, to June 2027.
const MONTHS: [i64; 17] = [
    FEB1, 20_513, 20_544, 20_574, 20_605, 20_635, 20_666, 20_697, OCT1, NOV1, DEC1, JAN1, 20_850,
    20_878, 20_909, 20_939, 20_970,
];

/// The year from 1 February to the last new day on one deal of each grid: the whole of it, December to that day, the day alone,
/// and every month.
fn year(last: i64) -> Vec<(String, i64, i64)> {
    let day = label(last, last);
    let mut out = vec![
        (format!("1.02-{day}"), FEB1, i64::MAX),
        (format!("1.12-{day}"), DEC1, i64::MAX),
        (day, last, i64::MAX),
    ];
    let months = MONTHS.partition_point(|&m| m <= last.max(DEC1));
    for (i, &from) in MONTHS.iter().take(months).enumerate() {
        let to = MONTHS.get(i + 1).filter(|_| i + 1 < months).copied();
        let to = to.unwrap_or(i64::MAX);
        out.push((format!("month-{:02}", i + 2), from, to));
    }
    out
}

/// `<name>-year.tsv`: the periods of [`year`], off size files that begin in February.
pub fn months(new: New, name: &str, dir: &str, half: f64, to: &str) -> Result<(), String> {
    let grids = GRIDS
        .iter()
        .map(|&g| grid(dir, g, half, FEB1))
        .collect::<Result<Vec<_>, _>>()?;
    write(
        &format!("{to}/{name}-year.tsv"),
        &periods(&year(new.last), name, &grids),
    )
}

/// `coin|t_in` -> how the engine left the lot, the rows of one cell.
fn hows(spec: &str) -> Result<HashMap<(String, i64), String>, String> {
    let mut out = HashMap::new();
    if spec == "-" {
        return Ok(out);
    }
    let (path, cell) = spec
        .rsplit_once(':')
        .ok_or_else(|| format!("fills as path:cell, not {spec}"))?;
    let text = read(path)?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let at = |n: &str| {
        head.iter()
            .position(|&h| h == n)
            .ok_or_else(|| format!("{path}: no column {n}"))
    };
    let (c, coin, t, how) = (at("cell")?, at("coin")?, at("t_in_ms")?, at("how")?);
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let word = |i: usize| f.get(i).copied().unwrap_or_default();
        if word(c) == cell {
            let t_in = word(t).parse::<i64>().map_err(|_| "t_in_ms".to_string())?;
            out.insert((word(coin).to_string(), t_in), word(how).to_string());
        }
    }
    Ok(out)
}

/// `dd.mm hh:mm:ss` GMT+4 of a ms of December 2026 or January 2027.
fn clock(t: i64) -> String {
    let at = t + GMT4;
    let day = at.div_euclid(DAY_MS) - DEC1 + 1;
    let s = at.rem_euclid(DAY_MS) / 1000;
    // January's days follow December's 31
    let (day, month) = if day > 31 { (day - 31, 1) } else { (day, 12) };
    format!(
        "{day:02}.{month:02} {:02}:{:02}:{:02}",
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

/// The trades of grid 0 from 19 December: with and without the brake's size, and why each left. A trade only the braked deposit
/// had room for has no $ without the brake.
fn trades(new: New, g: &Grid, how: &HashMap<(String, i64), String>) -> Result<String, String> {
    let mut out = String::from(
        "time_gmt4\tcoin\tside\tsize_usd\tusd\tbrake_share\tusd_brake\ttake\texit\tengine_how\n",
    );
    let [(plain, _), (braked, run)] = &g.deals;
    let with: HashMap<usize, &Taken> = braked.taken.iter().map(|t| (t.at, t)).collect();
    let without: HashMap<usize, &Taken> = plain.taken.iter().map(|t| (t.at, t)).collect();
    let mut all: Vec<(i64, usize)> = without
        .keys()
        .chain(with.keys())
        .filter_map(|&at| g.book.lots.get(at).map(|l| (l.t_in, at)))
        .collect();
    all.sort_unstable();
    all.dedup();
    for (_, at) in all {
        let (Some(l), Some(t)) = (
            g.book.lots.get(at),
            without.get(&at).or_else(|| with.get(&at)),
        ) else {
            continue;
        };
        let day = (l.t_in + GMT4).div_euclid(DAY_MS);
        if !(DEC19..=new.last + 1).contains(&day) {
            continue;
        }
        let coin = usize::try_from(l.coin)
            .ok()
            .and_then(|i| g.book.coins.get(i))
            .ok_or_else(|| "a lot without its coin".to_string())?;
        let exit = match t.why {
            1 => "stop, limit filled",
            2 => "stop, limit in part, rest at market",
            3 => "stop, limit not filled, market",
            4 => "stop at market",
            _ => "engine exit",
        };
        let take = if t.take.is_some() { "yes" } else { "no" };
        let engine = how.get(&(coin.clone(), l.t_in)).map_or("-", String::as_str);
        let side = if l.sd > 0 { "long" } else { "short" };
        let (share, usd) = with.get(&at).map_or((0.0, 0.0), |b| {
            (run.cuts.get(&at).copied().unwrap_or(1.0), b.pnl)
        });
        let plain_usd = without
            .get(&at)
            .map_or_else(|| "-".to_string(), |t| format!("{:.2}", t.pnl));
        let _ = writeln!(
            out,
            "{}\t{coin}\t{side}\t{:.0}\t{plain_usd}\t{share}\t{usd:.2}\t{take}\t{exit}\t{engine}",
            clock(l.t_in),
            t.size
        );
    }
    Ok(out)
}

pub fn run(
    new: New,
    name: &str,
    dir: &str,
    half: f64,
    fills: &str,
    to: &str,
) -> Result<(), String> {
    let grids = GRIDS
        .iter()
        .map(|&g| grid(dir, g, half, OCT1))
        .collect::<Result<Vec<_>, _>>()?;
    write(
        &format!("{to}/{name}-periods.tsv"),
        &periods(&spans(new), name, &grids),
    )?;
    let first = grids.first().ok_or_else(|| "no grid".to_string())?;
    write(
        &format!("{to}/{name}-trades.tsv"),
        &trades(new, first, &hows(fills)?)?,
    )
}
