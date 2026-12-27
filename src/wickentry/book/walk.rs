//! `book walk`: the exit price of every lot through the real depth (the arithmetic of `bookpx.py`, the frozen-book filter of `react10_real.py`).
//!
//! All lots of one position that leave at the same moment are one order: they walk the book together and share its mean price. The walked price
//! replaces the engine's `p_out` (which holds its own 2 ticks of slippage), so those ticks leave the number with it. A maker exit (`how` 0 the
//! resting centre, 21 netted by an opposite fill, 34 the resting target of the exits tied to the risk) is not walked. A lot with an unknown book
//! has no real price.
//!
//! The risk forms (`how` 34 .. 39): 34 target = resting (maker); 35 target already through, 36 MACD in minus, 37 MACD after the touch, 38 weak
//! bars, 39 moved stop, and 4 stop, 30 break in plus, 3 end of tape = taker. A half or a capped target leaves in parts, and the engine writes the
//! lot as ONE blended row: the parts are taken from `fills-parts.tsv` beside `fills.tsv`; without it such a lot (seen by its fee, between two
//! resting ends and a resting + a taker one) is `mixed` and has no real price.

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use super::store::LevelAsk;
use super::taker::{self, Entry};
use super::{entry, pipeline, stopat, tsv, Book, BANDS_PCT, HOUR_MS};
use crate::breakout::xgrid::xcols::date_of_day;
use crate::wickentry::tape::{CoinTape, DAY_MS};
use crate::wickwalk::num::f64_from_i64;

mod quotes;

pub const MAX_AGE_MS: i64 = 2000;
pub const MAKER_BPS: f64 = 1.4;
pub const TAKER_BPS: f64 = 3.5;
/// `how` of the resting target (`riskexit::HOW_RR_TGT`).
pub const HOW_TARGET: u8 = 34;
/// The codes only the exits tied to the risk write: a cell with one of them is a risk cell.
const RISK_HOWS: std::ops::RangeInclusive<u8> = HOW_TARGET..=39;
/// The rows of the parts of the lots that left in more than one, beside `fills.tsv`: its columns and `size_usd`.
pub const PARTS_FILE: &str = "fills-parts.tsv";
/// The order's money beyond the 10 % band is priced this far from the best, a fraction.
const BEYOND: f64 = 0.12;
/// The notional of a lot whose net is 0 (no way to read its size from the file), $.
const LOT_USD: f64 = 500.0;

pub struct Args {
    pub fills: Vec<PathBuf>,
    pub books: Vec<PathBuf>,
    /// answers the moments the files lack
    pub store: Option<pipeline::Opts>,
    pub out: PathBuf,
    pub cells: Vec<u32>,
    pub exit_add_ms: i64,
    pub max_age_ms: i64,
    pub entry: Entry,
    /// $ a lot risks, with the stop that sets its size: one for all cells, or a table of them
    pub risk: Option<f64>,
    pub stop_pct: Option<f64>,
    pub stops: Option<PathBuf>,
    /// the row whose exit stands this many $ deeper in the book
    pub exit_deeper: Option<f64>,
    /// the tape whose last print caps a taking exit (`--cap-tape`); `None` = the walk without it
    pub cap_tape: Option<PathBuf>,
    /// the headline cap is the second row's: our own side's print (`--cap-own`), for the readers that take one price
    pub cap_own: bool,
    /// `--beyond-after`: an exit priced by `BEYOND` takes the first book after the moment (needs `cap_tape` and `store`)
    pub beyond_after: bool,
    /// the file of `quotes`: for every exit and later sale, the book and the caps its price is made of
    pub quotes: Option<PathBuf>,
    /// the column `spread_bps`
    pub spread: bool,
    /// stop exits priced again, sold later
    pub later: Option<stopat::Req>,
    /// the column pair of the entry (`entry_rest_usd`, `near_usd`)
    pub entry_cols: bool,
    /// every stopped lot again through the book this many ms after its exit
    pub later_ms: Option<i64>,
    /// only the lots that left this way
    pub only_how: Option<u8>,
    /// count the coin-hours the store lacks and stop: nothing is fetched, walked or written
    pub count_only: bool,
}

/// 25 Dec 2026, the last day whose tape may be opened (19 - 25.12 open by В-380)
pub(super) const LAST_TAPE_DAY: i64 = 20_812;
/// how far back the last print is looked for, ms, and the reaches after a moment for the first book after it
const PRINT_BACK_MS: [i64; 2] = [60_000, 3_600_000];
const AFTER_MS: [i64; 3] = [50, 250, 1000];

/// A lot of `fills.tsv`.
#[derive(Clone, Debug)]
pub struct Lot {
    /// which of the given files
    pub file: usize,
    pub cell: u32,
    pub phase: String,
    pub job: String,
    pub coin: String,
    pub pos: String,
    pub lot: String,
    pub sd: i8,
    pub rung: String,
    pub t_in: i64,
    pub p_in: f64,
    pub t_out: i64,
    pub p_out: f64,
    pub how: u8,
    pub net_bps: f64,
    pub net_usd: f64,
    /// the lot's МПП / МПУ, bps (NaN when the file has no such columns)
    pub mfe_bps: f64,
    pub mae_bps: f64,
    /// the lot's size from the file (`SIZE_COLUMNS`), when it has one
    pub size_usd: Option<f64>,
    /// with taker entries: a lot closed by an opposite fill (`how` 21) left at market
    pub taker_netted: bool,
    /// $ this lot was planned to lose at its stop (the size from the risk)
    pub planned: Option<f64>,
}

impl Lot {
    pub fn maker_exit(&self) -> bool {
        self.how == 0 || self.how == HOW_TARGET || (self.how == 21 && !self.taker_netted)
    }

    /// with taker entries: filled and gone at one moment, by the netting itself
    pub fn zero_leg(&self) -> bool {
        self.taker_netted && self.t_in == self.t_out
    }

    /// $ of the lot: the file's size column; without one, read back from `net_usd = net_bps × notional` (500 $ but for the part lots of a
    /// fill cap).
    pub fn notional(&self) -> f64 {
        if let Some(usd) = self.size_usd {
            usd
        } else if self.net_bps.abs() > 1e-6 {
            self.net_usd / self.net_bps * 1e4
        } else {
            LOT_USD
        }
    }
}

/// The share of unknown exits above which a cell has no real-book result, % (the risk protocol, (e)).
const UNKNOWN_LIMIT_PCT: f64 = 5.0;
/// A price this far beyond or short of a target (bps) is the target's own: the rest is the float's.
const AT_LEVEL_BPS: f64 = 1e-6;
/// The names a size column of `fills.tsv` may have.
const SIZE_COLUMNS: [&str; 3] = ["size_usd", "lot_usd", "notional_usd"];

/// The lots of the files, of the given cells (all when none).
pub fn read_fills(paths: &[PathBuf], cells: &[u32]) -> Result<Vec<Lot>> {
    let mut lots = Vec::new();
    for (file, path) in paths.iter().enumerate() {
        let whole = read_file(file, path, cells)?;
        let parts = path.with_file_name(PARTS_FILE);
        if parts.exists() {
            let (head, _) = tsv::open(&parts)?;
            anyhow::ensure!(
                head.iter().any(|h| h == SIZE_COLUMNS[0]),
                "{}: no column {}: the size of a part is never derived",
                parts.display(),
                SIZE_COLUMNS[0]
            );
            let parts = read_file(file, &parts, cells)?;
            lots.extend(in_parts(whole, parts).with_context(|| format!("{}", path.display()))?);
        } else {
            lots.extend(whole);
        }
    }
    Ok(lots)
}

/// Every lot that has parts is replaced by them: each an exit of its own (time, price, code, size, net), the key `(cell, phase, job, coin, pos,
/// lot)` stays. The parts of a lot make up its size, its $ and its blended price `p_out`.
pub fn in_parts(whole: Vec<Lot>, parts: Vec<Lot>) -> Result<Vec<Lot>> {
    let key = |l: &Lot| {
        (
            l.cell,
            l.phase.clone(),
            l.job.clone(),
            l.coin.clone(),
            l.pos.clone(),
            l.lot.clone(),
        )
    };
    let mut by: HashMap<_, Vec<Lot>> = HashMap::new();
    for p in parts {
        by.entry(key(&p)).or_default().push(p);
    }
    let mut out = Vec::with_capacity(whole.len());
    for l in whole {
        match by.remove(&key(&l)) {
            Some(own) => {
                let size: f64 = own.iter().map(Lot::notional).sum();
                let usd: f64 = own.iter().map(|p| p.net_usd).sum();
                anyhow::ensure!(
                    (size - l.notional()).abs() < 0.01 && (usd - l.net_usd).abs() < 0.01,
                    "the parts of cell {} {} pos {} lot {} make {size} $ and {usd} $, the lot {} $ and {} $",
                    l.cell,
                    l.coin,
                    l.pos,
                    l.lot,
                    l.notional(),
                    l.net_usd
                );
                let blend = own.iter().map(|p| p.notional() * p.p_out).sum::<f64>() / size;
                anyhow::ensure!(
                    (blend / l.p_out - 1.0).abs() <= 1e-9,
                    "the parts of cell {} {} pos {} lot {} blend to the price {blend}, the lot left at {}",
                    l.cell,
                    l.coin,
                    l.pos,
                    l.lot,
                    l.p_out
                );
                out.extend(own);
            }
            None => out.push(l),
        }
    }
    anyhow::ensure!(
        by.is_empty(),
        "{} lots of the parts are in no row of the fills",
        by.len()
    );
    Ok(out)
}

fn read_file(file: usize, path: &Path, cells: &[u32]) -> Result<Vec<Lot>> {
    let mut lots = Vec::new();
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell", "phase", "job", "coin", "pos", "lot", "sd", "rung", "t_in_ms", "p_in",
            "t_out_ms", "p_out", "how", "net_bps", "net_usd",
        ],
    )?;
    let extra = ["mfe_bps", "mae_bps"].map(|n| head.iter().position(|h| h == n));
    let size = head.iter().position(|h| SIZE_COLUMNS.contains(&h.as_str()));
    for line in lines {
        let line = line?;
        let size_usd = size
            .and_then(|i| line.split('\t').nth(i))
            .map(tsv::parse)
            .transpose()?;
        let [mfe_bps, mae_bps] = extra.map(|i| {
            i.and_then(|i| line.split('\t').nth(i))
                .and_then(|v| v.parse().ok())
                .unwrap_or(f64::NAN)
        });
        let [cell, phase, job, coin, pos, lot, sd, rung, t_in, p_in, t_out, p_out, how, net_bps, net_usd] =
            tsv::fields(&line, &at)?;
        let cell: u32 = tsv::parse(cell)?;
        if !cells.is_empty() && !cells.contains(&cell) {
            continue;
        }
        lots.push(Lot {
            file,
            cell,
            phase: phase.into(),
            job: job.into(),
            coin: coin.into(),
            pos: pos.into(),
            lot: lot.into(),
            sd: tsv::parse(sd)?,
            rung: rung.into(),
            t_in: tsv::parse(t_in)?,
            p_in: tsv::parse(p_in)?,
            t_out: tsv::parse(t_out)?,
            p_out: tsv::parse(p_out)?,
            how: tsv::parse(how)?,
            net_bps: tsv::parse(net_bps)?,
            net_usd: tsv::parse(net_usd)?,
            mfe_bps,
            mae_bps,
            size_usd,
            taker_netted: false,
            planned: None,
        });
    }
    Ok(lots)
}

/// (coin, moment) -> the answer (`None` = unknown book); the first file that holds a pair wins.
pub type Books = HashMap<String, HashMap<i64, Option<Book>>>;

pub fn read_books(paths: &[PathBuf]) -> Result<Books> {
    let mut books = Books::new();
    for path in paths {
        read_book_file(path, &mut books)?;
    }
    Ok(books)
}

fn read_book_file(path: &Path, books: &mut Books) -> Result<()> {
    let (head, lines) = tsv::open(path)?;
    let [t, bid, ask, age, sgap, coin] =
        tsv::places(&head, ["T", "bid", "ask", "age", "sgap", "coin"])?;
    let names: Vec<String> = ["b", "a"]
        .iter()
        .flat_map(|s| BANDS_PCT.iter().map(move |x| format!("{s}{x}")))
        .collect();
    let depth: Vec<usize> = names
        .iter()
        .map(|n| {
            head.iter()
                .position(|h| h == n)
                .with_context(|| format!("no column {n}"))
        })
        .collect::<Result<_>>()?;
    for line in lines {
        let line = line?;
        let all: Vec<&str> = line.split('\t').collect();
        let get = |i: usize| {
            all.get(i)
                .copied()
                .with_context(|| format!("short line: {line}"))
        };
        let top: f64 = tsv::parse(get(bid)?)?;
        let book = if top.is_finite() {
            let mut vals = depth.iter().map(|&i| get(i).and_then(tsv::parse::<f64>));
            let mut k = Book {
                bid: top,
                ask: tsv::parse(get(ask)?)?,
                age: whole(get(age)?)?,
                sgap: whole(get(sgap)?)?,
                b: [0.0; 14],
                a: [0.0; 14],
            };
            for slot in k.b.iter_mut().chain(k.a.iter_mut()) {
                *slot = vals.next().context("short line")??;
            }
            Some(k)
        } else {
            None
        };
        books
            .entry(get(coin)?.to_string())
            .or_default()
            .entry(tsv::parse(get(t)?)?)
            .or_insert(book);
    }
    Ok(())
}

/// A whole number that another writer may have printed as `12.0`.
fn whole(s: &str) -> Result<i64> {
    tsv::parse(s.strip_suffix(".0").unwrap_or(s))
}

/// The mean price of an order of `coins` coins: a long (`sd` 1) sells into the bids, a short buys from the asks. The money standing between two
/// bands is taken as spread evenly over them.
pub fn price(book: &Book, sd: i8, coins: f64) -> f64 {
    price_behind(book, sd, coins, 0.0)
}

/// The same for an order that stands behind `ahead` $ of the side: somebody took that much first.
pub fn price_behind(book: &Book, sd: i8, coins: f64, ahead: f64) -> f64 {
    let (top, depth, s) = if sd > 0 {
        (book.bid, &book.b, 1.0)
    } else {
        (book.ask, &book.a, -1.0)
    };
    let usd = coins * top;
    let before = if ahead > 0.0 { cost(depth, ahead) } else { 0.0 };
    top * (1.0 - s * (cost(depth, ahead + usd) - before) / usd.max(1e-9))
}

/// The $ of one side standing within the fraction `d` of its best price (the inverse of the walk's own spread of a band's $).
fn within_dist(depth: &[f64; 14], d: f64) -> f64 {
    let (mut below, mut near) = (0.0, 0.0);
    for (&usd, pct) in depth.iter().zip(BANDS_PCT) {
        let far = pct / 100.0;
        if d <= far {
            return below + (usd - below) * (d - near).max(0.0) / (far - near);
        }
        below = usd;
        near = far;
    }
    below
}

/// `price_behind` of a book whose levels better than the tape's last print `tape` are gone (bids above it for a sale, asks below it for a
/// buy): a stale book cannot pay what the tape no longer does. Never better than `tape`; without a print the book as it is.
pub fn through_tape(book: &Book, sd: i8, coins: f64, tape: Option<f64>, behind: f64) -> f64 {
    let Some(tape) = tape else {
        return price_behind(book, sd, coins, behind);
    };
    let (top, depth, s) = if sd > 0 {
        (book.bid, &book.b, 1.0)
    } else {
        (book.ask, &book.a, -1.0)
    };
    let d = s * (top - tape) / top;
    let gone = if d > 0.0 { within_dist(depth, d) } else { 0.0 };
    let px = price_behind(book, sd, coins, gone + behind);
    if sd > 0 {
        px.min(tape)
    } else {
        px.max(tape)
    }
}

/// Is the price `through_tape` gives this order made of `BEYOND`: some of its $ lie past the last band and the tape's print did not
/// take the place of the book's price.
pub fn priced_beyond(book: &Book, sd: i8, coins: f64, tape: Option<f64>) -> bool {
    let (top, depth, s) = if sd > 0 {
        (book.bid, &book.b, 1.0)
    } else {
        (book.ask, &book.a, -1.0)
    };
    let d = tape.map_or(0.0, |t| s * (top - t) / top);
    let gone = if d > 0.0 { within_dist(depth, d) } else { 0.0 };
    let last = depth.last().copied().unwrap_or(0.0);
    gone + coins * top > last
        && tape.is_none_or(|t| s * (price_behind(book, sd, coins, gone) - t) < 0.0)
}

/// `--beyond-after`: an exit priced by `BEYOND` (`caps`: the cap `walked` was priced with) takes the price of the first book after the
/// moment (`after`) for its order, never better than our own side's print (`own`); without such a book it keeps its price. Returns, per
/// lot, whether the order's price was replaced.
pub fn beyond_after(
    lots: &[Lot],
    books: &Books,
    walked: &mut [Walked],
    caps: &[Option<f64>],
    own: &[Option<f64>],
    after: &HashMap<(String, i64), (i64, Book)>,
    exit_add_ms: i64,
) -> Vec<bool> {
    let size = order_coins(lots, &risk_cells(lots));
    let mut marks = vec![false; lots.len()];
    for (((i, l), w), mark) in lots.iter().enumerate().zip(walked).zip(&mut marks) {
        if w.status != Status::Walked {
            continue;
        }
        let moment = l.t_out + exit_add_ms;
        let (Some(book), Some((_, next))) = (
            books
                .get(&l.coin)
                .and_then(|m| m.get(&moment))
                .and_then(Option::as_ref),
            after.get(&(l.coin.clone(), moment)),
        ) else {
            continue;
        };
        let cap = caps.get(i).copied().flatten();
        let limit = own.get(i).copied().flatten();
        let later = |coins: f64| {
            let px = price(next, l.sd, coins);
            limit.map_or(px, |t| if l.sd > 0 { px.min(t) } else { px.max(t) })
        };
        let net = |px: f64| f64::from(l.sd) * (px - l.p_in) / l.p_in * 1e4 - MAKER_BPS - TAKER_BPS;
        let coins = size.get(&order_of(l)).copied().unwrap_or(0.0);
        if priced_beyond(book, l.sd, coins, cap) {
            let px = later(coins);
            w.real = Some((px, net(px), l.notional() * net(px) * 1e-4));
            *mark = true;
        }
        let alone = l.notional() / l.p_in;
        if priced_beyond(book, l.sd, alone, cap) {
            w.solo_usd = Some(l.notional() * net(later(alone)) * 1e-4);
        }
    }
    marks
}

/// $ lost against the best price by the first `usd` $ of one side.
fn cost(depth: &[f64; 14], usd: f64) -> f64 {
    let (mut below, mut near, mut cost) = (0.0, 0.0, 0.0);
    for (&d, pct) in depth.iter().zip(BANDS_PCT) {
        let far = pct / 100.0;
        let w = d - below;
        let g = (usd - below).max(0.0).min(w);
        let part = if w > 0.0 { g / w.max(1e-9) } else { 0.0 };
        cost += g * (near + (far - near) * part / 2.0);
        below = d;
        near = far;
    }
    cost + (usd - below).max(0.0) * BEYOND
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Walked,
    /// a maker exit: the model price is the price
    Maker,
    /// with taker entries: the lot that only closed the opposite one; 0 $, no order of its own
    ZeroLeg,
    /// the moment is in none of the answer files (not asked, or the vendor lacks the hour)
    NoAnswer,
    /// asked, the hour gave no book at the moment
    NoBook,
    /// the last message is older than the limit
    Frozen,
    /// left in parts with different ends and no parts row: no real price
    Mixed,
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Status::Walked => "walked",
            Status::Maker => "maker",
            Status::ZeroLeg => "zero_leg",
            Status::NoAnswer => "no_answer",
            Status::NoBook => "no_book",
            Status::Frozen => "frozen",
            Status::Mixed => "mixed",
        }
    }
}

/// One lot's result.
#[derive(Clone, Copy, Debug)]
pub struct Walked {
    pub status: Status,
    pub age: Option<i64>,
    /// (price, net bps, net $) through the book
    pub real: Option<(f64, f64, f64)>,
    /// net $ of this lot walking the book ALONE (the one-order reading takes a position's first lot only)
    pub solo_usd: Option<f64>,
}

/// The cells `(file, cell)` of the exits tied to the risk.
fn risk_cells(lots: &[Lot]) -> HashSet<(usize, u32)> {
    lots.iter()
        .filter(|l| RISK_HOWS.contains(&l.how))
        .map(|l| (l.file, l.cell))
        .collect()
}

/// The resting share of a lot of a risk cell whose one row blends a resting end with a taker one; `None` for a whole exit. The fees of
/// `p_out` and `net_bps` tell: 2 x maker = all resting, maker + taker = all taker.
fn resting_share(l: &Lot, risk: &HashSet<(usize, u32)>) -> Option<f64> {
    if !risk.contains(&(l.file, l.cell)) {
        return None;
    }
    let fee = f64::from(l.sd) * (l.p_out - l.p_in) / l.p_in * 1e4 - l.net_bps;
    let (rest, taken) = (2.0 * MAKER_BPS, MAKER_BPS + TAKER_BPS);
    (fee > rest + 1e-3 && fee < taken - 1e-3).then(|| (taken - fee) / (taken - rest))
}

/// The coins every order (the lots of a position that leave together) takes from the book; a blended lot adds its taker share.
type Order = (usize, u32, String, String, String, String, i8, i64);

fn order_of(l: &Lot) -> Order {
    (
        l.file,
        l.cell,
        l.phase.clone(),
        l.job.clone(),
        l.coin.clone(),
        l.pos.clone(),
        l.sd,
        l.t_out,
    )
}

fn order_coins(lots: &[Lot], risk: &HashSet<(usize, u32)>) -> BTreeMap<Order, f64> {
    let mut size = BTreeMap::new();
    for l in lots.iter().filter(|l| !l.zero_leg()) {
        let taken = match resting_share(l, risk) {
            Some(w) => 1.0 - w,
            None if l.maker_exit() => continue,
            None => 1.0,
        };
        *size.entry(order_of(l)).or_insert(0.0) += taken * l.notional() / l.p_in;
    }
    size
}

/// One result a lot, in the order of `lots`.
pub fn walk(lots: &[Lot], books: &Books, exit_add_ms: i64, max_age_ms: i64) -> Vec<Walked> {
    walk_capped(lots, books, exit_add_ms, max_age_ms, &[])
}

/// `walk` with the tape's last print at each lot's exit moment (`caps`, aligned with `lots`; empty = none).
pub fn walk_capped(
    lots: &[Lot],
    books: &Books,
    exit_add_ms: i64,
    max_age_ms: i64,
    caps: &[Option<f64>],
) -> Vec<Walked> {
    let risk = risk_cells(lots);
    let size = order_coins(lots, &risk);
    lots.iter()
        .enumerate()
        .map(|(i, l)| {
            let cap = caps.get(i).copied().flatten();
            let unknown = |status, age| Walked {
                status,
                age,
                real: None,
                solo_usd: None,
            };
            if l.zero_leg() {
                return Walked {
                    status: Status::ZeroLeg,
                    age: None,
                    real: Some((l.p_out, 0.0, 0.0)),
                    solo_usd: Some(0.0),
                };
            }
            if resting_share(l, &risk).is_some() {
                return unknown(Status::Mixed, None);
            }
            if l.maker_exit() {
                return unknown(Status::Maker, None);
            }
            let found = books
                .get(&l.coin)
                .and_then(|m| m.get(&(l.t_out + exit_add_ms)));
            let book = match found {
                None => return unknown(Status::NoAnswer, None),
                Some(None) => return unknown(Status::NoBook, None),
                Some(Some(b)) => b,
            };
            if book.age > max_age_ms {
                return unknown(Status::Frozen, Some(book.age));
            }
            let coins = size.get(&order_of(l)).copied().unwrap_or(0.0);
            let net =
                |px: f64| f64::from(l.sd) * (px - l.p_in) / l.p_in * 1e4 - MAKER_BPS - TAKER_BPS;
            let px = through_tape(book, l.sd, coins, cap, 0.0);
            let bps = net(px);
            let alone = net(through_tape(book, l.sd, l.notional() / l.p_in, cap, 0.0));
            Walked {
                status: Status::Walked,
                age: Some(book.age),
                real: Some((px, bps, l.notional() * bps * 1e-4)),
                solo_usd: Some(l.notional() * alone * 1e-4),
            }
        })
        .collect()
}

/// The exit of a lot that stands `ahead` $ deeper in the book than the normal one: (price, net bps, net $, net $ of the lot alone).
pub type Deep = Option<(f64, f64, f64, f64)>;

/// The row «the exit walks deeper», beside the walk: the same entry and fees, only the exit price is behind `ahead` $. A lot with no real
/// price has none; a maker exit and a zero leg are what they are.
pub fn deeper(
    lots: &[Lot],
    books: &Books,
    walked: &[Walked],
    ahead: f64,
    exit_add_ms: i64,
    caps: &[Option<f64>],
) -> Vec<Deep> {
    let size = order_coins(lots, &risk_cells(lots));
    lots.iter()
        .zip(walked)
        .enumerate()
        .map(|(i, (l, w))| {
            let cap = caps.get(i).copied().flatten();
            let (px, bps, usd) = w.real?;
            let alone_usd = w.solo_usd?;
            if l.maker_exit() || l.zero_leg() {
                return Some((px, bps, usd, alone_usd));
            }
            let book = books
                .get(&l.coin)?
                .get(&(l.t_out + exit_add_ms))?
                .as_ref()?;
            // bps and $ the deeper price takes off
            let lost = |coins: f64| {
                let near = through_tape(book, l.sd, coins, cap, 0.0);
                let far = through_tape(book, l.sd, coins, cap, ahead);
                (far, f64::from(l.sd) * (near - far) / l.p_in * 1e4)
            };
            let (far, together) = lost(size.get(&order_of(l)).copied().unwrap_or(0.0));
            let (_, alone) = lost(l.notional() / l.p_in);
            Some((
                far,
                bps - together,
                usd - l.notional() * together * 1e-4,
                alone_usd - l.notional() * alone * 1e-4,
            ))
        })
        .collect()
}

/// A resting target against the book at its fill moment, bps beyond the target's price (negative = short of it): the best price of the side the
/// order rests on (the ask for a long) and of the side that takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    pub rest_bps: f64,
    pub take_bps: f64,
}

/// One entry a lot: `Some` for a `how` 34 exit whose book is known. It changes no result.
pub fn targets(lots: &[Lot], books: &Books, max_age_ms: i64) -> Vec<Option<Target>> {
    lots.iter()
        .map(|l| {
            if l.how != HOW_TARGET {
                return None;
            }
            let b = books.get(&l.coin)?.get(&l.t_out)?.as_ref()?;
            if b.age > max_age_ms {
                return None;
            }
            let (rest, take) = if l.sd > 0 {
                (b.ask, b.bid)
            } else {
                (b.bid, b.ask)
            };
            let beyond = |px: f64| f64::from(l.sd) * (px - l.p_out) / l.p_out * 1e4;
            Some(Target {
                rest_bps: beyond(rest),
                take_bps: beyond(take),
            })
        })
        .collect()
}

/// The moment a lot needs from the book, if any.
pub fn exit_moment(l: &Lot, exit_add_ms: i64) -> Option<i64> {
    if l.zero_leg() {
        None
    } else if !l.maker_exit() {
        Some(l.t_out + exit_add_ms)
    } else {
        (l.how == HOW_TARGET).then_some(l.t_out)
    }
}

/// Lots priced by a book that stood after a chain break of its hour.
pub fn after_breaks(
    lots: &[Lot],
    books: &Books,
    walked: &[Walked],
    exit_add_ms: i64,
    entry: Entry,
) -> usize {
    let broken = |coin: &str, t: i64| {
        let book = books.get(coin).and_then(|m| m.get(&t));
        book.and_then(Option::as_ref).is_some_and(|b| b.sgap >= 0)
    };
    lots.iter()
        .zip(walked)
        .filter(|(l, w)| {
            w.status == Status::Walked
                && ((!l.maker_exit() && broken(&l.coin, l.t_out + exit_add_ms))
                    || (entry == Entry::Taker && broken(&l.coin, l.t_in)))
        })
        .count()
}

/// The stop of every cell from a table with the columns `cell` and `stop_pct` (`-` = no stop).
fn read_stops(path: &Path) -> Result<HashMap<u32, f64>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["cell", "stop_pct"])?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [cell, stop] = tsv::fields(&line, &at)?;
        if stop != "-" {
            out.insert(tsv::parse(cell)?, tsv::parse(stop)?);
        }
    }
    Ok(out)
}

/// The counts and sums of one cell: walked lots in both prices, everything else apart in the model price.
#[derive(Default, Debug, PartialEq)]
pub struct Sum {
    pub lots: u32,
    pub walked: u32,
    pub walked_model: f64,
    pub walked_real: f64,
    pub maker: u32,
    pub maker_model: f64,
    pub no_answer: u32,
    pub no_book: u32,
    pub frozen: u32,
    pub mixed: u32,
    pub unknown_model: f64,
}

pub fn sums(lots: &[Lot], walked: &[Walked]) -> BTreeMap<u32, Sum> {
    let mut by: BTreeMap<u32, Sum> = BTreeMap::new();
    for (l, w) in lots.iter().zip(walked) {
        let s = by.entry(l.cell).or_default();
        s.lots += 1;
        match w.status {
            Status::Walked => {
                s.walked += 1;
                s.walked_model += l.net_usd;
                s.walked_real += w.real.map_or(0.0, |r| r.2);
            }
            Status::Maker => {
                s.maker += 1;
                s.maker_model += l.net_usd;
            }
            Status::ZeroLeg => {}
            Status::NoAnswer => s.no_answer += 1,
            Status::NoBook => s.no_book += 1,
            Status::Frozen => s.frozen += 1,
            Status::Mixed => s.mixed += 1,
        }
        if matches!(
            w.status,
            Status::NoAnswer | Status::NoBook | Status::Frozen | Status::Mixed
        ) {
            s.unknown_model += l.net_usd;
        }
    }
    by
}

fn pct(a: u32, of: u32) -> f64 {
    100.0 * f64::from(a) / f64::from(of.max(1))
}

/// The line of a cell with lots left in parts and no parts row: they are unknown lots, and the cell has no result only above the limit.
pub fn mixed_line(cell: u32, s: &Sum) -> String {
    let out = s.no_answer + s.no_book + s.frozen + s.mixed;
    let share = pct(out, s.walked + out);
    let verdict = if share > UNKNOWN_LIMIT_PCT {
        ": NO real-book result for this cell"
    } else {
        ""
    };
    format!(
        "cell {cell}: {} lots left in parts and have no {PARTS_FILE} row; unknown exits {out} of {} ({share:.2} %){verdict}",
        s.mixed,
        s.walked + out
    )
}

/// Per risk cell: the resting targets, how many the book at the fill moment does not reach, and the share of exits with no known book.
fn target_summary(lots: &[Lot], walked: &[Walked], targets: &[Option<Target>]) -> String {
    let risk = risk_cells(lots);
    // targets, known book, rest side short, take side short; taker exits, of them with no known book; lots left in parts with no row
    let mut by: BTreeMap<(usize, u32), [u32; 7]> = BTreeMap::new();
    for ((l, w), t) in lots.iter().zip(walked).zip(targets) {
        if !risk.contains(&(l.file, l.cell)) {
            continue;
        }
        let [n, known, rest, take, taken, unknown, mixed] = by.entry((l.file, l.cell)).or_default();
        if l.how == HOW_TARGET && w.status == Status::Maker {
            *n += 1;
            if let Some(t) = t {
                *known += 1;
                *rest += u32::from(t.rest_bps < -AT_LEVEL_BPS);
                *take += u32::from(t.take_bps < 0.0);
            }
        }
        match w.status {
            Status::Walked => *taken += 1,
            Status::NoAnswer | Status::NoBook | Status::Frozen => {
                *taken += 1;
                *unknown += 1;
            }
            Status::Mixed => *mixed += 1,
            _ => {}
        }
    }
    by.iter()
        .map(|((_, cell), [n, known, rest, take, taken, unknown, mixed])| {
            let (all, out) = (taken + mixed, unknown + mixed);
            format!(
                "cell {cell}: resting targets {n} (book known {known}): the book at the fill does not reach the price {rest}, the taking side short of it {take} | exits through the book {all}, no known book {out} ({:.2} %): {unknown} no book, {mixed} left in parts\n",
                pct(out, all)
            )
        })
        .collect()
}

/// The stopped lots sold later: the moved lots of every moment and, once priced, their walk.
struct Later {
    at: Vec<i64>,
    ml: i64,
    stopped: Vec<stopat::Stopped>,
    /// a list of moved lots a moment, in the order of `stopped`
    moved: Vec<Vec<Lot>>,
    walked: Vec<Vec<Walked>>,
    check: stopat::Check,
    /// lot -> its place in `stopped`
    place: HashMap<usize, usize>,
}

impl Later {
    fn new(lots: &[Lot], fills: &[PathBuf], req: &stopat::Req) -> Result<Later> {
        let (stopped, check) = stopat::plan(lots, fills, req)?;
        let moved = (0..req.at.len())
            .map(|k| {
                stopped
                    .iter()
                    .map(|s| {
                        let l = lots.get(s.lot).context("no lot")?;
                        Ok(stopat::moved(l, s.at.get(k).context("no moment")?))
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()?;
        let place = stopped
            .iter()
            .enumerate()
            .map(|(n, s)| (s.lot, n))
            .collect();
        Ok(Later {
            at: req.at.clone(),
            ml: req.signal.lat_ms,
            stopped,
            moved,
            walked: Vec::new(),
            check,
            place,
        })
    }

    fn priced(mut self, books: &Books, args: &Args) -> Result<Later> {
        self.walked = self
            .moved
            .iter()
            .map(|lots| {
                Ok(walk_capped(
                    lots,
                    books,
                    args.exit_add_ms,
                    args.max_age_ms,
                    &headline_caps(lots, books, args)?,
                ))
            })
            .collect::<Result<_>>()?;
        Ok(self)
    }

    fn head(&self) -> String {
        let mut out = String::from("\ttouch_ms");
        for n in &self.at {
            out.push_str(&format!(
                "\ts{n}_t_ms\ts{n}_status\ts{n}_model_bps\ts{n}_real_bps\ts{n}_signal"
            ));
        }
        out
    }

    /// The columns of lot `i`: empty when it did not leave by a stop.
    fn cells(&self, i: usize) -> String {
        let Some(&n) = self.place.get(&i) else {
            return "\t".repeat(1 + 5 * self.at.len());
        };
        let mut out = format!("\t{}", self.stopped.get(n).map_or(0, |s| s.touch_ms));
        for k in 0..self.at.len() {
            let lot = self.moved.get(k).and_then(|v| v.get(n));
            let w = self.walked.get(k).and_then(|v| v.get(n));
            let signal = self
                .stopped
                .get(n)
                .and_then(|s| s.at.get(k))
                .is_some_and(|m| m.signal_first);
            if let (Some(l), Some(w)) = (lot, w) {
                let real = w.real.map(|r| r.1.to_string()).unwrap_or_default();
                out.push_str(&format!(
                    "\t{}\t{}\t{}\t{real}\t{}",
                    l.t_out,
                    w.status.name(),
                    l.net_bps,
                    u8::from(signal)
                ));
            }
        }
        out
    }

    /// The check against the stored run; at the run's own delay the moved row must be the walk's row.
    fn summary(&self, walked: &[Walked]) -> String {
        let c = self.check;
        let mut out = format!(
            "stop-at: stop lots {}, fill at {} ms not the stored one {}, rebuilt signal before the stored stop {}; signal exits {}, rebuilt at the stored print {}\n",
            c.stops, self.ml, c.off, c.early_signal, c.signals, c.signals_same
        );
        for (k, &n) in self.at.iter().enumerate() {
            let (mut real, mut same, mut signal) = (0, 0, 0);
            for (j, s) in self.stopped.iter().enumerate() {
                let (Some(w), Some(base)) =
                    (self.walked.get(k).and_then(|v| v.get(j)), walked.get(s.lot))
                else {
                    continue;
                };
                real += usize::from(w.real.is_some());
                signal += usize::from(s.at.get(k).is_some_and(|m| m.signal_first));
                same += usize::from(
                    w.status == base.status
                        && match (w.real, base.real) {
                            (Some(a), Some(b)) => (a.1 - b.1).abs() < 1e-6,
                            (a, b) => a.is_none() && b.is_none(),
                        },
                );
            }
            out.push_str(&format!(
                "stop-at {n} ms: walked {real}, signal first {signal}"
            ));
            if n == self.ml {
                out.push_str(&format!(
                    ", rows equal to the walk's {same} of {}",
                    self.stopped.len()
                ));
            }
            out.push('\n');
        }
        out
    }
}

/// (ask - bid) over the mid of the book at a moment, bps.
pub fn spread_bps(books: &Books, coin: &str, t: i64) -> Option<f64> {
    let book = books.get(coin)?.get(&t)?.as_ref()?;
    Some((book.ask - book.bid) / (book.ask + book.bid) * 2e4)
}

/// The moments that no answer file holds (exits; fills too for taker entries), answered through the store in one pass over the hours.
fn answer_from_store(
    lots: &[Lot],
    also: impl Iterator<Item = (String, i64)>,
    levels: &[(String, LevelAsk)],
    at_prices: &mut entry::Levels,
    exit_add_ms: i64,
    entry: Entry,
    opts: &pipeline::Opts,
    count_only: bool,
    books: &mut Books,
) -> Result<()> {
    let exits = lots
        .iter()
        .filter_map(|l| exit_moment(l, exit_add_ms).map(|t| (l.coin.clone(), t)));
    let fills = lots
        .iter()
        .filter(|l| entry == Entry::Taker && !l.zero_leg())
        .map(|l| (l.coin.clone(), l.t_in));
    let moments = exits
        .chain(fills)
        .chain(also)
        .filter(|(c, t)| !books.get(c).is_some_and(|m| m.contains_key(t)))
        .chain(levels.iter().map(|(c, a)| (c.clone(), a.t)));
    let mut jobs = pipeline::jobs(moments.map(|(c, t)| (c, t.div_euclid(HOUR_MS), t)));
    let mut by_hour: HashMap<(&str, i64), Vec<LevelAsk>> = HashMap::new();
    for (c, a) in levels {
        let key = (c.as_str(), a.t.div_euclid(HOUR_MS));
        by_hour.entry(key).or_default().push(*a);
    }
    for job in &mut jobs {
        if let Some(mut asks) = by_hour.remove(&(job.coin.as_str(), job.hour)) {
            asks.sort_by_key(|a| a.t);
            job.levels = asks;
        }
    }
    if count_only {
        let missing = pipeline::missing(&jobs, opts)?;
        println!(
            "book walk: {} coin-hours asked, {missing} not in the store",
            jobs.len()
        );
        return Ok(());
    }
    let done = pipeline::pass(&jobs, opts)?;
    println!(
        "book walk: {} coin-hours asked, {} without a file at the vendor",
        jobs.len(),
        done.hours.iter().filter(|h| h.status == "missing").count()
    );
    for (job, d) in jobs.iter().zip(&done.hours) {
        let m = books.entry(job.coin.clone()).or_default();
        for a in &d.answers {
            m.insert(a.t, a.book);
        }
        for (a, usd) in &d.levels {
            if let Some(usd) = *usd {
                at_prices.insert((job.coin.clone(), a.t, a.price.to_bits(), a.bid), usd);
            }
        }
    }
    done.check()
}

/// The tape at a lot's exit moment: the last print at or before it, and the last one of our own side (a sale: a sell-aggressor print, a
/// buy: a buy-aggressor one) within the first reach, with its time.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Printed {
    last: Option<f64>,
    own: Option<(i64, f64)>,
}

/// The prints at each lot's exit moment (taker exits only), a coin's days read once. An exit on a day the tape may not be opened,
/// or without the day's tape file, stops the walk: a lot without its print would be sold from a book nothing holds to the tape.
pub(super) fn tape_at(lots: &[Lot], exit_add_ms: i64, root: &Path) -> Result<Vec<Printed>> {
    let mut by: BTreeMap<&str, Vec<(i64, usize)>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        if !l.maker_exit() && !l.zero_leg() {
            by.entry(&l.coin)
                .or_default()
                .push((l.t_out + exit_add_ms, i));
        }
    }
    let mut out = vec![Printed::default(); lots.len()];
    let price = |p: i64| f64_from_i64(p) / 1e8;
    for (coin, mut at) in by {
        at.sort_unstable();
        let mut tape = CoinTape::with_last_day(root, coin, LAST_TAPE_DAY);
        for (t, i) in at {
            let sale = lots.get(i).is_some_and(|l| l.sd > 0);
            let [near, far] = PRINT_BACK_MS;
            let day = t.div_euclid(DAY_MS);
            ensure!(
                day <= LAST_TAPE_DAY,
                "{coin}: an exit on {}, after {}, the last day whose tape may be opened",
                date_of_day(day),
                date_of_day(LAST_TAPE_DAY)
            );
            let (slice, _, maker) = tape.slice_usd_bm(t - near, t + 1, t);
            ensure!(
                slice.ok,
                "{coin}: no tape of {} for an exit, in {}",
                date_of_day(day),
                root.display()
            );
            let own = slice
                .t
                .iter()
                .zip(&slice.pe8)
                .zip(&maker)
                .rev()
                .find(|(_, &m)| m == sale)
                .map(|((&at, &p), _)| (at, price(p)));
            let last = slice
                .pe8
                .last()
                .copied()
                .or_else(|| tape.slice(t - far, t + 1, t).pe8.last().copied())
                .map(price);
            if let Some(o) = out.get_mut(i) {
                *o = Printed { last, own };
            }
        }
    }
    Ok(out)
}

/// The headline caps of lots from their prints: the last print, with `--cap-own` the second row's; empty without `--cap-tape`.
fn pick_caps(lots: &[Lot], books: &Books, args: &Args, printed: &[Printed]) -> Vec<Option<f64>> {
    if args.cap_own {
        own_caps(lots, books, args.exit_add_ms, printed)
    } else {
        printed.iter().map(|p| p.last).collect()
    }
}

/// `pick_caps` of lots whose prints are not read yet.
fn headline_caps(lots: &[Lot], books: &Books, args: &Args) -> Result<Vec<Option<f64>>> {
    let Some(root) = args.cap_tape.as_deref() else {
        return Ok(Vec::new());
    };
    let printed = tape_at(lots, args.exit_add_ms, root)?;
    Ok(pick_caps(lots, books, args, &printed))
}

/// The caps of the second row: the last print of our own side newer than the lot's book, without one the headline cap.
fn own_caps(
    lots: &[Lot],
    books: &Books,
    exit_add_ms: i64,
    printed: &[Printed],
) -> Vec<Option<f64>> {
    lots.iter()
        .zip(printed)
        .map(|(l, p)| {
            let moment = l.t_out + exit_add_ms;
            let book = books.get(&l.coin).and_then(|m| m.get(&moment)?.as_ref());
            match (p.own, book) {
                (Some((at, px)), Some(b)) if at > moment - b.age => Some(px),
                _ => p.last,
            }
        })
        .collect()
}

/// The first stored book stamped strictly after each exit moment: (ms after the moment, book). Stored books only, within the last reach.
fn books_after(
    lots: &[Lot],
    exit_add_ms: i64,
    opts: &pipeline::Opts,
) -> Result<HashMap<(String, i64), (i64, Book)>> {
    let opts = pipeline::Opts {
        stored_only: true,
        ..opts.clone()
    };
    let mut pending: Vec<(String, i64)> = lots
        .iter()
        .filter(|l| !l.maker_exit() && !l.zero_leg())
        .map(|l| (l.coin.clone(), l.t_out + exit_add_ms))
        .collect();
    pending.sort();
    pending.dedup();
    let mut found = HashMap::new();
    for reach in AFTER_MS {
        // (moment, the query): a book stamped after the moment is kept and the one before it asked
        let mut ask: Vec<((String, i64), i64)> = pending
            .iter()
            .filter(|m| !found.contains_key(*m))
            .map(|m| (m.clone(), m.1 + reach))
            .collect();
        while !ask.is_empty() {
            let jobs = pipeline::jobs(
                ask.iter()
                    .map(|(m, q)| (m.0.clone(), q.div_euclid(HOUR_MS), *q)),
            );
            let done = pipeline::pass(&jobs, &opts)?;
            done.check()?;
            let mut got: HashMap<(&str, i64), Book> = HashMap::new();
            for (job, h) in jobs.iter().zip(&done.hours) {
                for a in &h.answers {
                    if let Some(b) = a.book {
                        got.insert((job.coin.as_str(), a.t), b);
                    }
                }
            }
            let mut next = Vec::new();
            for (m, q) in ask {
                let Some(book) = got.get(&(m.0.as_str(), q)) else {
                    continue;
                };
                let stamp = q - book.age;
                if stamp > m.1 {
                    found.insert(m.clone(), (stamp - m.1, *book));
                    if stamp > m.1 + 1 {
                        next.push((m, stamp - 1));
                    }
                }
            }
            ask = next;
        }
    }
    Ok(found)
}

pub fn run(args: &Args) -> Result<()> {
    if args.risk.is_some() && args.stop_pct.is_some() == args.stops.is_some() {
        anyhow::bail!("--risk takes one of --stop-pct and --stops");
    }
    let mut lots = read_fills(&args.fills, &args.cells)?;
    if args.entry == Entry::Taker {
        taker::mark_netted(&mut lots);
    }
    if let Some(how) = args.only_how {
        lots.retain(|l| l.how == how);
    }
    if let Some(risk) = args.risk {
        let stops = args.stops.as_deref().map(read_stops).transpose()?;
        let stop_of = |cell: u32| match &stops {
            Some(by) => by.get(&cell).copied(),
            None => args.stop_pct,
        };
        taker::size_from_risk(&mut lots, risk, stop_of, args.entry)?;
    }
    let mut books = read_books(&args.books)?;
    if args.books.is_empty() && args.store.is_none() {
        anyhow::bail!("give --books or --store");
    }
    let later = args
        .later
        .as_ref()
        .map(|r| Later::new(&lots, &args.fills, r))
        .transpose()?;
    let orders = if args.entry_cols {
        entry::orders(&lots, &args.fills)?
    } else {
        Vec::new()
    };
    // the stopped lots, leaving `later_ms` after their exit
    let after: Vec<(usize, Lot)> = args.later_ms.map_or_else(Vec::new, |ms| {
        lots.iter()
            .enumerate()
            .filter(|(_, l)| l.how == stopat::HOW_STOP)
            .map(|(i, l)| {
                let mut x = l.clone();
                x.t_out += ms;
                (i, x)
            })
            .collect()
    });
    let mut at_prices = entry::Levels::new();
    if let Some(opts) = &args.store {
        // one pass answers every moment of an hour
        let mut all = lots.clone();
        if let Some(l) = &later {
            all.extend(l.moved.iter().flatten().cloned());
        }
        all.extend(after.iter().map(|a| a.1.clone()));
        let stand = lots
            .iter()
            .zip(&orders)
            .filter_map(|(l, o)| o.map(|o| (l.coin.clone(), o.t_order)));
        let levels: Vec<(String, LevelAsk)> = lots
            .iter()
            .zip(&orders)
            .filter_map(|(l, o)| o.map(|o| (l.coin.clone(), entry::level(l, o))))
            .collect();
        answer_from_store(
            &all,
            stand,
            &levels,
            &mut at_prices,
            args.exit_add_ms,
            args.entry,
            opts,
            args.count_only,
            &mut books,
        )?;
        if args.count_only {
            return Ok(());
        }
    }
    let printed = match args.cap_tape.as_deref() {
        Some(root) => tape_at(&lots, args.exit_add_ms, root)?,
        None => Vec::new(),
    };
    let caps = pick_caps(&lots, &books, args, &printed);
    let mut walked = walk_capped(&lots, &books, args.exit_add_ms, args.max_age_ms, &caps);
    // beside the capped walk: the walk as it was, the cap at our own side's print, the first book after the moment
    let mut beside = match (&args.cap_tape, &args.store) {
        (Some(_), Some(opts)) => Some((
            walk(&lots, &books, args.exit_add_ms, args.max_age_ms),
            walk_capped(
                &lots,
                &books,
                args.exit_add_ms,
                args.max_age_ms,
                &own_caps(&lots, &books, args.exit_add_ms, &printed),
            ),
            books_after(&lots, args.exit_add_ms, opts)?,
        )),
        _ => None,
    };
    // the price of an exit past the last band: the first book after the moment, for the headline price and for `own_px`
    let marks = if args.beyond_after {
        let Some((_, own, after)) = &mut beside else {
            anyhow::bail!("--beyond-after needs the tape's cap and --store");
        };
        let limits = own_caps(&lots, &books, args.exit_add_ms, &printed);
        beyond_after(
            &lots,
            &books,
            &mut walked,
            &caps,
            &limits,
            after,
            args.exit_add_ms,
        );
        Some(beyond_after(
            &lots,
            &books,
            own,
            &limits,
            &limits,
            after,
            args.exit_add_ms,
        ))
    } else {
        None
    };
    let coins = order_coins(&lots, &risk_cells(&lots));
    let ends = (args.entry == Entry::Taker).then(|| {
        taker::walk_entries(
            &lots,
            &books,
            &mut walked,
            args.exit_add_ms,
            args.max_age_ms,
        )
    });
    let f = std::fs::File::create(&args.out)
        .with_context(|| format!("create {}", args.out.display()))?;
    let mut o = BufWriter::new(f);
    let mut head = String::from("file\tcell\tphase\tjob\tcoin\tpos\tlot\tsd\trung\tt_in_ms\tp_in\tt_out_ms\tp_out\thow\tnotional_usd\tstatus\tage\treal_px\treal_net_bps\treal_net_usd\tnet_bps\tnet_usd\tsolo_real_usd\tmfe_bps\tmae_bps");
    if ends.is_some() {
        head.push_str("\tentry_status\tentry_age\treal_in_px\tentry_cost_usd\texit_cost_usd");
    }
    if args.risk.is_some() {
        head.push_str("\tr");
    }
    let deep = args
        .exit_deeper
        .map(|ahead| deeper(&lots, &books, &walked, ahead, args.exit_add_ms, &caps));
    if deep.is_some() {
        head.push_str("\tdeep_px\tdeep_net_bps\tdeep_net_usd\tdeep_solo_usd");
    }
    if args.spread {
        head.push_str("\tspread_bps");
    }
    let risk = risk_cells(&lots);
    let targets = (!risk.is_empty()).then(|| targets(&lots, &books, args.max_age_ms));
    if targets.is_some() {
        head.push_str("\ttgt_rest_bps\ttgt_take_bps");
    }
    let later = later.map(|l| l.priced(&books, args)).transpose()?;
    if let Some(path) = &args.quotes {
        let Some((_, _, after)) = &beside else {
            anyhow::bail!("--quotes needs the tape's cap and --store");
        };
        let own = own_caps(&lots, &books, args.exit_add_ms, &printed);
        let mut q = quotes::head();
        quotes::write(
            &mut q,
            "exit",
            &lots,
            &books,
            &caps,
            &own,
            Some(after),
            args,
        )?;
        if let Some(l) = &later {
            for (at, moved) in l.at.iter().zip(&l.moved) {
                let last = headline_caps(moved, &books, args)?;
                let kind = format!("s{at}");
                quotes::write(&mut q, &kind, moved, &books, &last, &[], None, args)?;
            }
        }
        std::fs::write(path, q).with_context(|| format!("write {}", path.display()))?;
    }
    if let Some(l) = &later {
        head.push_str(&l.head());
    }
    if args.entry_cols {
        head.push_str("\tentry_rest_usd\tnear_usd\tentry_at_usd\tdeep_short");
    }
    let only: Vec<Lot> = after.iter().map(|a| a.1.clone()).collect();
    let after_by: HashMap<usize, Walked> = after
        .iter()
        .map(|a| a.0)
        .zip(walk_capped(
            &only,
            &books,
            args.exit_add_ms,
            args.max_age_ms,
            &headline_caps(&only, &books, args)?,
        ))
        .collect();
    if args.later_ms.is_some() {
        head.push_str("\tlater_status\tlater_real_bps\tlater_age");
    }
    if beside.is_some() {
        head.push_str("\ttape_px\told_px\town_px\tafter_px\tafter_age");
    }
    if marks.is_some() {
        head.push_str("\tbeyond_after");
    }
    writeln!(o, "{head}")?;
    let empty = |v: Option<String>| v.unwrap_or_default();
    for (i, (l, w)) in lots.iter().zip(&walked).enumerate() {
        write!(
            o,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            l.file,
            l.cell,
            l.phase,
            l.job,
            l.coin,
            l.pos,
            l.lot,
            l.sd,
            l.rung,
            l.t_in,
            l.p_in,
            l.t_out,
            l.p_out,
            l.how,
            l.notional(),
            w.status.name(),
            empty(w.age.map(|a| a.to_string())),
            empty(w.real.map(|r| r.0.to_string())),
            empty(w.real.map(|r| r.1.to_string())),
            empty(w.real.map(|r| r.2.to_string())),
            l.net_bps,
            l.net_usd,
            empty(w.solo_usd.map(|v| v.to_string())),
            l.mfe_bps,
            l.mae_bps
        )?;
        if let Some(e) = ends.as_ref().and_then(|e| e.get(i)) {
            write!(
                o,
                "\t{}\t{}\t{}\t{}\t{}",
                e.status.name(),
                empty(e.age.map(|a| a.to_string())),
                empty(e.px.map(|v| v.to_string())),
                empty(e.cost_in.map(|v| v.to_string())),
                empty(e.cost_out.map(|v| v.to_string())),
            )?;
        }
        if args.risk.is_some() {
            let r = w.real.zip(l.planned).map(|(real, p)| real.2 / p);
            write!(o, "\t{}", empty(r.map(|v| v.to_string())))?;
        }
        if let Some(d) = deep.as_ref().and_then(|d| d.get(i)) {
            match d {
                Some((px, bps, usd, alone)) => write!(o, "\t{px}\t{bps}\t{usd}\t{alone}")?,
                None => write!(o, "\t\t\t\t")?,
            }
        }
        if let Some(t) = targets.as_ref().and_then(|t| t.get(i)) {
            match t {
                Some(t) => write!(o, "\t{}\t{}", t.rest_bps, t.take_bps)?,
                None => write!(o, "\t\t")?,
            }
        }
        if args.spread {
            let spread = w
                .real
                .and_then(|_| spread_bps(&books, &l.coin, l.t_out + args.exit_add_ms));
            write!(o, "\t{}", empty(spread.map(|v| v.to_string())))?;
        }
        if let Some(x) = &later {
            write!(o, "{}", x.cells(i))?;
        }
        if args.entry_cols {
            let order = orders.get(i).copied().flatten();
            let exit = exit_moment(l, args.exit_add_ms);
            let (rest, near) = entry::columns(&books, l, order, exit, args.max_age_ms);
            write!(o, "\t{rest}\t{near}")?;
            let (at, deep) =
                entry::level_columns(&at_prices, &books, l, order, exit, args.max_age_ms);
            write!(o, "\t{at}\t{deep}")?;
        }
        if args.later_ms.is_some() {
            match after_by.get(&i) {
                Some(w) => write!(
                    o,
                    "\t{}\t{}\t{}",
                    w.status.name(),
                    empty(w.real.map(|r| r.1.to_string())),
                    empty(w.age.map(|a| a.to_string())),
                )?,
                None => write!(o, "\t\t\t")?,
            }
        }
        if let Some((old, own, after)) = &beside {
            let [old, own] =
                [old, own].map(|w| w.get(i).and_then(|w| w.real).map(|r| r.0.to_string()));
            let after = after.get(&(l.coin.clone(), l.t_out + args.exit_add_ms));
            let px = after.map(|(_, b)| {
                price(b, l.sd, coins.get(&order_of(l)).copied().unwrap_or(0.0)).to_string()
            });
            write!(
                o,
                "\t{}\t{}\t{}\t{}\t{}",
                empty(caps.get(i).copied().flatten().map(|p| p.to_string())),
                empty(old),
                empty(own),
                empty(px),
                empty(after.map(|a| a.0.to_string()))
            )?;
        }
        if let Some(marks) = &marks {
            let mark = marks.get(i).copied().unwrap_or(false);
            write!(o, "\t{}", u8::from(mark))?;
        }
        writeln!(o)?;
    }
    o.flush()?;
    if let Some(l) = &later {
        print!("{}", l.summary(&walked));
    }
    let distinct: HashSet<(&str, i64)> = lots
        .iter()
        .filter(|l| !l.maker_exit() && !l.zero_leg())
        .map(|l| (l.coin.as_str(), l.t_out + args.exit_add_ms))
        .collect();
    println!(
        "book walk: {} lots, {} exit moments",
        lots.len(),
        distinct.len()
    );
    for (cell, s) in sums(&lots, &walked) {
        println!(
            "cell {cell}: lots {} | walked {}: model {:.2} $, real {:.2} $ | unknown {} (no answer {}, no book {}, frozen {}): model {:.2} $, not in the real sum | maker {}: model {:.2} $",
            s.lots,
            s.walked,
            s.walked_model,
            s.walked_real,
            s.no_answer + s.no_book + s.frozen,
            s.no_answer,
            s.no_book,
            s.frozen,
            s.unknown_model,
            s.maker,
            s.maker_model
        );
        if s.mixed > 0 {
            println!("{}", mixed_line(cell, &s));
        }
    }
    if let Some(t) = &targets {
        print!("{}", target_summary(&lots, &walked, t));
    }
    if let Some(e) = &ends {
        let sum = |f: &dyn Fn(&taker::Ends) -> Option<f64>| e.iter().filter_map(f).sum::<f64>();
        println!(
            "taker entries: $ lost to the book at the entry {:.2}, at the exit {:.2}; lots with an unknown book at the entry {}",
            sum(&|e| e.cost_in),
            sum(&|e| e.cost_out),
            e.iter()
                .filter(|e| e.px.is_none() && e.status != Status::ZeroLeg)
                .count()
        );
    }
    let broken = after_breaks(&lots, &books, &walked, args.exit_add_ms, args.entry);
    println!("walked lots priced by a book after a chain break of its hour: {broken}");
    if args.risk.is_some() {
        print!("{}", taker::risk_summary(&lots, &walked));
    }
    Ok(())
}
