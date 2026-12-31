//! The table both sides are written in, and the differences between them (contract row 8; `launch.md` section 5 «named allowed differences»).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use alpha_bot::types::{Side, E8};
use anyhow::{bail, ensure, Context, Result};

pub const HEAD: &str =
    "grid\tcoin\tside\tkind\tms\tprice\tcoins\tattempt\tsend_ms\tstep\tlot\tusd\tflags";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RowKind {
    Send,
    Refused,
    Fill,
    Exit,
    /// A bounce the bot did not send: not compared, read to name a difference.
    NoSend,
}

impl RowKind {
    const NAMES: [(RowKind, &'static str); 5] = [
        (RowKind::Send, "send"),
        (RowKind::Refused, "refused"),
        (RowKind::Fill, "fill"),
        (RowKind::Exit, "exit"),
        (RowKind::NoSend, "nosend"),
    ];

    fn name(self) -> &'static str {
        Self::NAMES
            .iter()
            .find(|(k, _)| *k == self)
            .map_or("?", |(_, n)| n)
    }
}

/// Price, coins, the price step and the lot step are integers of 1e-8; 0 coins = not known on this side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub grid: u32,
    pub coin: String,
    pub side: Side,
    pub kind: RowKind,
    pub ms: i64,
    pub price: i64,
    pub coins: i64,
    pub attempt: u32,
    /// The send this row belongs to.
    pub send_ms: i64,
    pub step: i64,
    pub lot: i64,
    /// The lot's closed result, fees in, on its first fill row; 1e-8 $.
    pub usd: i64,
    /// Words, space apart: `still`, `cut` (engine: the print cap), `blend` (engine: a stop's exit), `stoodin` (bot: no book), `noroom`.
    pub flags: String,
}

impl Row {
    pub fn has(&self, flag: &str) -> bool {
        self.flags.split(' ').any(|f| f == flag)
    }
}

pub fn fixed(v: i64) -> String {
    let sign = if v < 0 { "-" } else { "" };
    let (v, e8) = (v.unsigned_abs(), E8.unsigned_abs());
    format!("{sign}{}.{:08}", v / e8, v % e8)
}

fn unfixed(s: &str) -> Result<i64> {
    let (sign, s) = s.strip_prefix('-').map_or((1, s), |r| (-1, r));
    let (whole, part) = s
        .split_once('.')
        .with_context(|| format!("not fixed: {s}"))?;
    ensure!(part.len() == 8, "not fixed: {s}");
    Ok(sign * (whole.parse::<i64>()? * E8 + part.parse::<i64>()?))
}

pub fn write(rows: &[Row]) -> String {
    let mut s = format!("{HEAD}\n");
    for r in rows {
        let side = if r.side == Side::Long { 1 } else { -1 };
        // Writing into a `String` cannot fail.
        let _ = writeln!(
            s,
            "{}\t{}\t{side}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.grid,
            r.coin,
            r.kind.name(),
            r.ms,
            fixed(r.price),
            fixed(r.coins),
            r.attempt,
            r.send_ms,
            fixed(r.step),
            fixed(r.lot),
            fixed(r.usd),
            r.flags
        );
    }
    s
}

pub fn read(text: &str) -> Result<Vec<Row>> {
    let mut lines = text.lines();
    ensure!(lines.next() == Some(HEAD), "not a table of rows");
    lines
        .map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            let [grid, coin, side, kind, ms, price, coins, attempt, send_ms, step, lot, usd, flags] =
                c[..]
            else {
                bail!("bad row: {line}");
            };
            Ok(Row {
                grid: grid.parse()?,
                coin: coin.to_string(),
                side: if side == "1" { Side::Long } else { Side::Short },
                kind: RowKind::NAMES
                    .iter()
                    .find(|(_, n)| *n == kind)
                    .with_context(|| format!("kind {kind}"))?
                    .0,
                ms: ms.parse()?,
                price: unfixed(price)?,
                coins: unfixed(coins)?,
                attempt: attempt.parse()?,
                send_ms: send_ms.parse()?,
                step: unfixed(step)?,
                lot: unfixed(lot)?,
                usd: unfixed(usd)?,
                flags: flags.to_string(),
            })
        })
        .collect()
}

/// The named allowed differences.
/// The named allowed differences (`launch.md` section 5, `spec.md` 16A); 12 is the form the engine stores a stop's sale in.
pub const NAMES: [(u8, &str); 11] = [
    (1, "the engine's print cap cut the lot"),
    (2, "filled over 1 s after arrival: the engine drops the list lot"),
    (3, "no room at the send; the engine deals the 500 $ at the fill"),
    (5, "no whole day before: the engine takes the day's own step"),
    (6, "LYNUSDT / the hand-removed BABYUSDT fill"),
    (8, "exit priced without a book: ms and coins compared, not price"),
    (9, "the stop armed by our print: the sale before the news of the fill"),
    (10, "no second send"),
    (11, "1 s of life on a still coin"),
    (12, "a stop's sale: the engine's one blended row beside the bot's limit and market pieces (16A.12)"),
    (13, "the engine's stored send size is from the blow's per cent rounded to 3 decimals; the bot's from the prices"),
];

const BABY_MS: i64 = 1_780_651_800_842;

/// Of one kind of row.
#[derive(Clone, Copy, Debug, Default)]
pub struct Count {
    pub engine: usize,
    pub bot: usize,
    pub equal: usize,
    pub named: usize,
    pub other: usize,
}

#[derive(Debug, Default)]
pub struct Report {
    /// Send, refused, fill, exit.
    pub counts: [Count; 4],
    /// Lots filled on both sides: their number, the engine's $, the bot's $ (1e-8).
    pub lots: (usize, i64, i64),
    pub equal: usize,
    /// (number, line)
    pub named: Vec<(u8, String)>,
    pub other: Vec<String>,
}

impl Report {
    pub fn text(&self) -> String {
        let mut s = format!("rows equal: {}\n", self.equal);
        s += "kind\tengine\tbot\tequal\tnamed\tunexplained\n";
        for (name, c) in ["send", "refused", "fill", "exit"].iter().zip(self.counts) {
            let _ = writeln!(
                s,
                "{name}\t{}\t{}\t{}\t{}\t{}",
                c.engine, c.bot, c.equal, c.named, c.other
            );
        }
        let (n, e, b) = self.lots;
        let _ = writeln!(
            s,
            "lots on both sides: {n}, $ engine {}, bot {}",
            fixed(e),
            fixed(b)
        );
        for (n, name) in NAMES {
            let lines: Vec<&String> = self
                .named
                .iter()
                .filter(|x| x.0 == n)
                .map(|x| &x.1)
                .collect();
            if !lines.is_empty() {
                let _ = writeln!(s, "allowed ({n}) {name}: {}", lines.len());
                for l in lines {
                    let _ = writeln!(s, "  {l}");
                }
            }
        }
        let _ = writeln!(s, "differences: {}", self.other.len());
        for l in &self.other {
            let _ = writeln!(s, "  {l}");
        }
        s
    }
}

type Key<'a> = (u32, &'a str, bool, RowKind);

fn key(r: &Row) -> Key<'_> {
    (r.grid, &r.coin, r.side == Side::Short, r.kind)
}

fn show(r: &Row) -> String {
    format!(
        "{} {} {} {} ms {} price {} coins {}{}{}",
        r.grid,
        r.coin,
        if r.side == Side::Long {
            "long"
        } else {
            "short"
        },
        r.kind.name(),
        r.ms,
        fixed(r.price),
        fixed(r.coins),
        if r.flags.is_empty() { "" } else { " " },
        r.flags
    )
}

/// The same price to the step and coins to the lot (0 coins = unknown on that side).
fn price_equal(e: &Row, b: &Row) -> bool {
    (e.price - b.price).abs() < (e.step / 2).max(1)
}

/// A quantity written among a row's words.
fn word(r: &Row, name: &str) -> Option<i64> {
    r.flags
        .split(' ')
        .find_map(|f| f.strip_prefix(name))
        .and_then(|f| unfixed(f).ok())
}

/// A send's stored coins are of the size of 8.1, before the book's factor: the bot's `full:` beside it.
fn coins_of(b: &Row) -> i64 {
    let full = word(b, "full:").filter(|_| b.kind == RowKind::Send);
    full.unwrap_or(b.coins)
}

fn coins_equal(e: &Row, b: &Row) -> bool {
    let coins = coins_of(b);
    e.coins == 0 || coins == 0 || (e.coins - coins).abs() < e.lot.max(1)
}

struct Sides<'a> {
    engine: &'a [Row],
    bot: &'a [Row],
}

impl Sides<'_> {
    fn of_send<'a>(rows: &'a [Row], r: &'a Row) -> impl Iterator<Item = &'a Row> {
        rows.iter().filter(move |x| {
            x.grid == r.grid && x.coin == r.coin && x.side == r.side && x.send_ms == r.send_ms
        })
    }

    /// Why a row may differ, or be on one side only: `e` the engine's, `b` the bot's.
    fn name(&self, e: Option<&Row>, b: Option<&Row>) -> Option<u8> {
        let r = e.or(b)?;
        if r.coin == "LYNUSDT" || (r.coin == "BABYUSDT" && (r.ms - BABY_MS).abs() <= 1_500) {
            return Some(6);
        }
        if Self::of_send(self.engine, r).any(|x| x.attempt > 1) {
            return Some(10);
        }
        let lot_row = matches!(r.kind, RowKind::Fill | RowKind::Exit);
        match (e, b) {
            (Some(e), Some(b)) => {
                let cut = Self::of_send(self.engine, e).any(|x| x.has("cut"));
                if e.ms == b.ms && lot_row && cut && e.coins < b.coins && price_equal(e, b) {
                    return Some(1);
                }
                let fill = Self::of_send(self.engine, e).find(|x| x.kind == RowKind::Fill);
                // The engine sends nothing before the news of the fill, 4 ms, and its sale lands 4 ms later.
                if e.kind == RowKind::Exit
                    && fill.is_some_and(|f| b.ms < f.ms + 8 && e.ms >= f.ms + 8)
                {
                    return Some(9);
                }
                let exact = word(e, "exact:").filter(|_| e.kind == RowKind::Send);
                if e.ms == b.ms && price_equal(e, b) && exact.is_some_and(|x| x == coins_of(b)) {
                    return Some(13);
                }
                let no_book = b.kind == RowKind::Exit && b.has("stoodin");
                (no_book && e.ms == b.ms && coins_equal(e, b)).then_some(8)
            }
            (Some(e), None) => {
                if Self::of_send(self.bot, e).any(|x| x.has("noroom")) {
                    return Some(3);
                }
                if Self::of_send(self.bot, e).any(|x| x.has("NotTraded")) {
                    return Some(5);
                }
                self.late_still(e)
            }
            (None, Some(b)) => {
                // The fill the engine's sieve dropped, and what came of it.
                let fill = Self::of_send(self.bot, b)
                    .find(|x| x.kind == RowKind::Fill)
                    .filter(|_| lot_row)?;
                let arrive = fill.send_ms + 4;
                let none = Self::of_send(self.engine, b).all(|x| x.kind != RowKind::Fill);
                (none && fill.ms - arrive > 1_000).then_some(2)
            }
            (None, None) => None,
        }
    }

    /// The bot's own reason for not sending what the engine sent.
    fn why_not(&self, e: &Row) -> String {
        Self::of_send(self.bot, e)
            .find(|x| x.kind == RowKind::NoSend)
            .map_or_else(String::new, |x| format!(" (bot did not send: {})", x.flags))
    }

    /// A still lot the engine filled later than the bot's order lived.
    fn late_still(&self, e: &Row) -> Option<u8> {
        let fill = Self::of_send(self.engine, e).find(|x| x.kind == RowKind::Fill)?;
        let late = fill.ms - (fill.send_ms + 4) > 1_000;
        (late && fill.has("still") && matches!(e.kind, RowKind::Fill | RowKind::Exit)).then_some(11)
    }
}

/// Lots with a fill on both sides, and the $ of each side on them.
fn money(engine: &[Row], bot: &[Row]) -> (usize, i64, i64) {
    let lots = |rows: &[Row]| {
        let mut out: BTreeMap<(u32, String, bool, i64), i64> = BTreeMap::new();
        for r in rows.iter().filter(|r| r.kind == RowKind::Fill) {
            let key = (r.grid, r.coin.clone(), r.side == Side::Short, r.send_ms);
            *out.entry(key).or_default() += r.usd;
        }
        out
    };
    let (e, b) = (lots(engine), lots(bot));
    e.iter()
        .filter_map(|(k, &usd)| b.get(k).map(|&other| (usd, other)))
        .fold((0, 0, 0), |sum, (x, y)| (sum.0 + 1, sum.1 + x, sum.2 + y))
}

/// A stop's blended sale and the bot's pieces of it, taken out of both sides: the same coins in all, and a piece at the engine's ms.
fn blends(engine: &[Row], bot: &[Row], report: &mut Report) -> (Vec<Row>, Vec<Row>) {
    let (mut engine, mut bot) = (engine.to_vec(), bot.to_vec());
    let same = |a: &Row, b: &Row| {
        a.grid == b.grid && a.coin == b.coin && a.side == b.side && a.send_ms == b.send_ms
    };
    let mut i = 0;
    while let Some(e) = engine.get(i).cloned() {
        let pieces: Vec<Row> = bot
            .iter()
            .filter(|b| b.kind == RowKind::Exit && same(b, &e) && !b.has("take"))
            .cloned()
            .collect();
        let coins: i64 = pieces.iter().map(|p| p.coins).sum();
        let whole = e.has("blend")
            && (coins - e.coins).abs() < e.lot.max(1)
            && pieces.iter().any(|p| p.ms == e.ms);
        if !whole {
            i += 1;
            continue;
        }
        engine.remove(i);
        bot.retain(|b| !(b.kind == RowKind::Exit && same(b, &e) && !b.has("take")));
        let list: Vec<String> = pieces
            .iter()
            .map(|p| format!("{} at {} x {}", p.ms, fixed(p.price), fixed(p.coins)))
            .collect();
        report.named.push((
            12,
            format!("engine: {} | bot: {}", show(&e), list.join(", ")),
        ));
        if let Some(c) = report.counts.get_mut(3) {
            c.engine += 1;
            c.bot += pieces.len();
            c.named += 1;
        }
    }
    (engine, bot)
}

/// Rows pair by grid, coin, side, kind and ms; what is left pairs by the send it belongs to, so that another ms is one difference.
pub fn diff(engine: &[Row], bot: &[Row]) -> Result<Report> {
    let mut report = Report {
        lots: money(engine, bot),
        ..Report::default()
    };
    let (engine, bot) = &blends(engine, bot, &mut report);
    let sides = Sides { engine, bot };
    let mut groups: BTreeMap<Key<'_>, (Vec<&Row>, Vec<&Row>)> = BTreeMap::new();
    for r in engine.iter().filter(|r| r.kind != RowKind::NoSend) {
        groups.entry(key(r)).or_default().0.push(r);
    }
    for r in bot.iter().filter(|r| r.kind != RowKind::NoSend) {
        groups.entry(key(r)).or_default().1.push(r);
    }
    let mut compared = 0usize;
    for ((_, _, _, kind), (mut es, mut bs)) in groups {
        let at = match kind {
            RowKind::Send => 0,
            RowKind::Refused => 1,
            RowKind::Fill => 2,
            _ => 3,
        };
        let mut count = report.counts.get(at).copied().unwrap_or_default();
        count.engine += es.len();
        count.bot += bs.len();
        es.sort_by_key(|r| (r.ms, r.price, r.coins));
        bs.sort_by_key(|r| (r.ms, r.price, r.coins));
        let mut pairs: Vec<(Option<&Row>, Option<&Row>)> = Vec::new();
        for same in [
            |e: &Row, b: &Row| e.ms == b.ms,
            |e: &Row, b: &Row| e.send_ms == b.send_ms,
        ] {
            es.retain(|&e| {
                let Some(i) = bs.iter().position(|b| same(e, b)) else {
                    return true;
                };
                pairs.push((Some(e), Some(bs.remove(i))));
                false
            });
        }
        compared += pairs.len();
        pairs.extend(es.into_iter().map(|e| (Some(e), None)));
        pairs.extend(bs.into_iter().map(|b| (None, Some(b))));
        for (e, b) in pairs {
            if let (Some(e), Some(b)) = (e, b) {
                if e.ms == b.ms && price_equal(e, b) && coins_equal(e, b) {
                    report.equal += 1;
                    count.equal += 1;
                    continue;
                }
            }
            let line = match (e, b) {
                (Some(e), Some(b)) => format!("engine: {} | bot: {}", show(e), show(b)),
                (Some(e), None) => format!("engine only: {}{}", show(e), sides.why_not(e)),
                (None, Some(b)) => format!("bot only: {}", show(b)),
                (None, None) => continue,
            };
            match sides.name(e, b) {
                Some(n) => {
                    count.named += 1;
                    report.named.push((n, line));
                }
                None => {
                    count.other += 1;
                    report.other.push(line);
                }
            }
        }
        if let Some(c) = report.counts.get_mut(at) {
            *c = count;
        }
    }
    ensure!(
        compared > 0,
        "zero rows compared (engine {}, bot {})",
        engine.len(),
        bot.len()
    );
    Ok(report)
}

#[cfg(test)]
mod tests;
