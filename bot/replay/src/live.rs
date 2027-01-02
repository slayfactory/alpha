//! Step (a) of the ladder (`launch.md` section 5): the dry run's record (`bot/live`) beside a backtest of the same day. A send is coin,
//! side, the blow's extreme and the exchange's stamp of the bounce print. **The record's word never explains by itself**: a difference
//! is named only by a reason this reader finds outside the record (our replay, the store's prints, the archive's ids); all else is
//! unexplained. The list of every word that takes a send out of the count, and its proof, is `kb/task/TK-1129/replay.md`. [`made`]
//! writes a record from a table of rows, to try the reader on.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use alpha_bot::coin::{listed, toward_extreme};
use alpha_bot::types::{left_out, Side, E8};
use anyhow::{Context, Result};

use crate::grid::Grid;
use crate::rows::{self, coins_of, held_usd, usd, word, Row, RowKind, Tape, ROOM};

/// The bars a coin needs after a start of the program, lost prints or a silence.
const WARM_MS: i64 = 1_040_000;
/// The 240 minutes of a still coin, and the running one.
const STILL_MS: i64 = 241 * MINUTE_MS;
/// The live log has a line a minute; a longer quiet is a program that does nothing.
const QUIET_MS: i64 = 180_000;
/// A lot of the step's size is closed well within this.
const LOT_MS: i64 = 3_600_000;
/// A hole is written 2 s after it is found; the lost prints are older.
const BEFORE_HOLE_MS: i64 = 10_000;
/// A send's stamp stands this near the time it was written.
const STRAY_MS: i64 = 60_000;
const MINUTE_MS: i64 = 60_000;
const NOT_HEARD: &str = "a coin left out of the live pool";
const DAY_MS: i64 = 86_400_000;
/// The most the bot holds with the flat order: `max_out_usd` of the settings of the ladder's step (b).
const FLAT_MAX_OUT: i64 = 420 * E8;
const NOT_THE_ACCOUNTS: &str = "the account refuses the coin: margin or leverage (Mode)";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    pub coin: String,
    pub side: Side,
    pub ms: i64,
    /// The blow's extreme: not the order's price, which stands 0.05 % short of it.
    pub extreme: i64,
    pub order: u32,
    /// The order's $ at the size of 8.1, what was sent, and what was sent where a book cut it: from the core's `Sized` line.
    pub full: Option<i64>,
    pub sent: Option<i64>,
    pub cut_to: Option<i64>,
    /// «would have been late by N ms».
    pub late: i64,
}

/// A blow the live core saw and did not send. The log names no coin here: side, stamp and price name it.
#[derive(Clone, Debug)]
pub struct Kept {
    pub side: Side,
    pub ms: i64,
    pub extreme: i64,
    pub why: String,
}

/// The size is judged too: `order_usd` = every order is this flat one, else the size of 8.1.
#[derive(Clone, Copy, Debug)]
pub struct Money {
    pub order_usd: Option<i64>,
}

/// The blind time of a closed hole as the program writes it: the last print heard before it and the first after, and the ids lost.
#[derive(Clone, Debug)]
struct Gap {
    coin: String,
    /// (trade id, its ms, its price)
    from: (i64, i64, i64),
    to: (i64, i64, i64),
    lost: i64,
}

/// A line of the archive: the trade ids it holds, its ms and price, and how much later a print of it may be stamped.
#[derive(Clone, Copy, Debug)]
struct Filed {
    first: i64,
    last: i64,
    ms: i64,
    px: i64,
    later: i64,
}

#[derive(Debug, Default)]
pub struct Record {
    pub sends: Vec<Sent>,
    pub kept: Vec<Kept>,
    /// The rows of the dry run's own lots (`rows-DATE.tsv`), where it writes them.
    pub rows: Vec<Row>,
    /// The times the program ran, ms.
    up: Vec<(i64, i64)>,
    /// (when, the build)
    starts: Vec<(i64, String)>,
    /// (coin) -> the exchange's public `tickSize` of the day, as the dry run saved it.
    ticks: BTreeMap<String, i64>,
    /// (coin, when it was written)
    holes: Vec<(String, i64)>,
    gaps: Vec<Gap>,
    /// (coin, the blow's ms) of the sends the program held back as blind: the `Bounce` note names no coin.
    blind: Vec<(String, i64)>,
    /// Between two counts of which the second holds more silences.
    silences: Vec<(i64, i64)>,
    /// (coin) -> (the order whose window it was, trade id, its ms): the bot's own prints.
    prints: BTreeMap<String, Vec<(u32, i64, i64)>>,
    /// (coin) -> the archive's trades, by id, where the caller gives them.
    archive: BTreeMap<String, Vec<Filed>>,
    /// Counts with coins held by the 240 minutes: (when).
    still: Vec<i64>,
    /// (when, the names of the living list in force from then): empty after each start, until a list is said (В-409).
    lists: Vec<(i64, BTreeSet<String>)>,
    /// (when, the coin's index) of each `Mode` alarm: the first coin of the pool whose margin or leverage is not as assumed.
    modes: Vec<(i64, usize)>,
    /// The coins by their index: the day's tick file is written in that order.
    names: Vec<String>,
    /// (the blow's ms, side long) of the notes `sent: Ok` with no `send` row, where the rows are the sends (the real account).
    orphans: Vec<(i64, bool)>,
    /// (coin, side long, send ms) of the blows with more than one `send` row.
    twice: Vec<(String, bool, i64)>,
    /// Lines of the sends and the events the reader was given, and those it could not use.
    pub read: usize,
    pub unused: Vec<String>,
}

fn side_of(word: &str) -> Result<Side> {
    match word {
        "Long" => Ok(Side::Long),
        "Short" => Ok(Side::Short),
        other => anyhow::bail!("side {other}"),
    }
}

/// The value after `name` in a `Note` or a column, up to the next comma, space or brace.
pub(crate) fn after<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let rest = line.split_once(name)?.1;
    rest.split([',', ' ', '}', ')', '\t']).next()
}

/// A price as a number of 1e-8, or written with a point.
pub(crate) fn price(text: &str) -> Result<i64> {
    let Some((whole, part)) = text.split_once('.') else {
        return text.parse().with_context(|| format!("not a price: {text}"));
    };
    let rest = part.get(8..).unwrap_or_default();
    anyhow::ensure!(rest.bytes().all(|b| b == b'0'), "not a price: {text}");
    let part = format!("{:0<8}", part.get(..8).unwrap_or(part));
    Ok(whole.parse::<i64>()? * E8 + part.parse::<i64>()?)
}

/// `<COIN> from=.. from_ms=.. from_px=.. to=.. to_ms=.. to_px=.. lost=..`
fn gap(coin: &str, fields: &str) -> Result<Gap> {
    let of = |name: &str| {
        fields
            .split_whitespace()
            .find_map(|w| w.strip_prefix(name)?.strip_prefix('='))
            .with_context(|| format!("no {name} in the hole of {coin}: {fields}"))
    };
    let int = |name: &str| -> Result<i64> { of(name)?.parse().with_context(|| fields.to_string()) };
    Ok(Gap {
        coin: coin.to_string(),
        from: (int("from")?, int("from_ms")?, price(of("from_px")?)?),
        to: (int("to")?, int("to_ms")?, price(of("to_px")?)?),
        lost: int("lost")?,
    })
}

pub(crate) fn number(line: &str, name: &str) -> Result<i64> {
    after(line, name)
        .with_context(|| format!("no {name}in: {line}"))?
        .parse()
        .with_context(|| line.to_string())
}

impl Record {
    /// `sends` = the texts of `sends-DATE.tsv`; `events` = those of `events-*.log`, the day before's too where there is one; `rows`
    /// = those of `rows-DATE.tsv`.
    pub fn read(sends: &[String], events: &[String], rows: &[String]) -> Result<Record> {
        let mut r = Record::default();
        for text in rows {
            r.rows.extend(rows::read(text)?);
        }
        let mut lines = Vec::new();
        for line in events.iter().flat_map(|t| t.lines()) {
            r.read += 1;
            let Some((ns, rest)) = line.split_once('\t') else {
                r.unused.push(line.to_string());
                continue;
            };
            let ns: i64 = ns.parse().with_context(|| line.to_string())?;
            lines.push((ns / 1_000_000, rest));
        }
        lines.sort_by_key(|l| l.0);
        // order id -> (ms, full, sent, cut): the ids start again with each start, so they are read in the order of time.
        let mut sizes: BTreeMap<u32, Vec<(i64, i64, i64, bool)>> = BTreeMap::new();
        let mut run: Option<(i64, i64)> = None;
        // (side long, the blow's ms) -> (extreme, order) of the blows a send was made on.
        let mut bounced: BTreeMap<(bool, i64), (i64, u32)> = BTreeMap::new();
        // (when, silences) of the count before, within one run.
        let mut counted: Option<(i64, i64)> = None;
        for (ms, rest) in lines {
            let mut words = rest.split('\t');
            let kind = words.next().unwrap_or_default();
            if run.is_some_and(|(_, last)| kind == "start" || ms - last > QUIET_MS) {
                r.up.extend(run.take());
                counted = None;
            }
            if kind == "unit stopped" {
                r.up.extend(run.take().map(|(from, _)| (from, ms)));
                counted = None;
                continue;
            }
            run = Some((run.map_or(ms, |x| x.0), ms));
            match kind {
                "start" => {
                    let build = after(rest, "commit ").unwrap_or("unknown");
                    r.starts.push((ms, build.to_string()));
                    r.lists.push((ms, BTreeSet::new()));
                }
                // `day=.. <TAB> names=A,B <TAB> ..`
                "left out" => {
                    let names = words
                        .find_map(|w| w.strip_prefix("names="))
                        .with_context(|| format!("a list with no names: {rest}"))?;
                    let names = names.split(',').filter(|n| !n.is_empty());
                    r.lists.push((ms, names.map(str::to_string).collect()));
                }
                // `<COIN> <TAB> why`: the coin is in the pool again
                "wake" => {
                    let coin = words.next().context("a wake with no coin")?;
                    let mut names = r.lists.last().map(|l| l.1.clone()).unwrap_or_default();
                    names.remove(coin);
                    r.lists.push((ms, names));
                }
                "hole" => {
                    let word = words.next().context("a hole with no coin")?;
                    match word.split_once(' ') {
                        Some((coin, fields)) if fields.starts_with("from=") => {
                            r.gaps.push(gap(coin, fields)?);
                        }
                        _ => r.holes.push((word.to_string(), ms)),
                    }
                }
                "blind" => {
                    let coin = words.next().unwrap_or_default();
                    if let Some(Ok(sig)) = words
                        .next()
                        .and_then(|w| w.strip_prefix("sig_ms "))
                        .map(str::parse)
                    {
                        r.blind.push((coin.to_string(), sig));
                    }
                }
                "coins" => r.census(ms, rest, &mut counted),
                "alarm" => {
                    if let Some(coin) = after(rest, "Mode(Coin(") {
                        r.modes.push((ms, coin.parse().context("a Mode alarm")?));
                    }
                }
                "note" if rest.contains("Sized {") => {
                    let id = u32::try_from(number(rest, "OrderId(")?)?;
                    let cut = after(rest, "beside_book: ").is_some_and(|b| b != "None");
                    let size = (ms, number(rest, "full: ")?, number(rest, "sent: ")?, cut);
                    sizes.entry(id).or_default().push(size);
                }
                "note" if rest.contains("Bounce {") => {
                    let Some(why) = after(rest, "sent: Err(") else {
                        if after(rest, "sent: Ok(").is_some() {
                            let long = side_of(after(rest, "side: ").unwrap_or_default())?;
                            let blow = (long == Side::Long, number(rest, "sig_ms: ")?);
                            let order = u32::try_from(number(rest, "OrderId(")?)?;
                            bounced.insert(blow, (number(rest, "extreme: ")?, order));
                        }
                        continue;
                    };
                    r.kept.push(Kept {
                        side: side_of(after(rest, "side: ").unwrap_or_default())?,
                        ms: number(rest, "sig_ms: ")?,
                        extreme: number(rest, "extreme: ")?,
                        why: why.to_string(),
                    });
                }
                _ => {}
            }
        }
        // The last run goes on for one more line's time.
        r.up.extend(run.map(|(from, last)| (from, last + MINUTE_MS)));
        for line in sends.iter().flat_map(|t| t.lines()) {
            let c: Vec<&str> = line.split('\t').collect();
            if c.first() == Some(&"kind") {
                continue;
            }
            r.read += 1;
            if let ["p", order, coin, ms, _, _, _, _, id, _] = c[..] {
                let print = (order.parse()?, id.parse()?, ms.parse()?);
                r.prints.entry(coin.to_string()).or_default().push(print);
                continue;
            }
            let ["send", order, coin, ms, at_ns, side, _, extreme, _, ..] = c[..] else {
                r.unused.push(line.to_string());
                continue;
            };
            let order = order.parse()?;
            let at = at_ns.parse::<i64>()? / 1_000_000;
            // A send is written as it goes out: a stamp far from that is not the send's.
            if (at - ms.parse::<i64>()?).abs() > STRAY_MS {
                r.unused.push(line.to_string());
                continue;
            }
            let size = sizes
                .get(&order)
                .and_then(|s| s.iter().min_by_key(|x| (x.0 - at).abs()));
            r.sends.push(Sent {
                coin: coin.to_string(),
                side: side_of(side)?,
                ms: ms.parse()?,
                extreme: number(extreme, "extreme ")?,
                order,
                full: size.map(|x| x.1),
                sent: size.map(|x| x.2),
                cut_to: size.filter(|x| x.3).map(|x| x.2),
                late: c
                    .iter()
                    .skip(8)
                    .find_map(|w| number(w, "late by ").ok())
                    .unwrap_or(0),
            });
        }
        if sends.is_empty() {
            r.sends_of_rows(&bounced, &sizes);
            let of_blow = |x: &Row, long: bool, ms: i64| {
                matches!(x.kind, RowKind::Send | RowKind::Held)
                    && (x.side == Side::Long) == long
                    && x.send_ms == ms
            };
            r.orphans = bounced
                .keys()
                .filter(|&&(long, ms)| !r.rows.iter().any(|x| of_blow(x, long, ms)))
                .map(|&(long, ms)| (ms, long))
                .collect();
        }
        let mut seen = BTreeSet::new();
        for x in r.rows.iter().filter(|x| x.kind == RowKind::Send) {
            let key = (x.coin.clone(), x.side == Side::Long, x.send_ms);
            if !seen.insert(key.clone()) && !r.twice.contains(&key) {
                r.twice.push(key);
            }
        }
        Ok(r)
    }

    /// For the real account's record, which has no `sends-` file: a send is the lot's own `send` row, its extreme and order number the
    /// blow's note.
    fn sends_of_rows(
        &mut self,
        bounced: &BTreeMap<(bool, i64), (i64, u32)>,
        sizes: &BTreeMap<u32, Vec<(i64, i64, i64, bool)>>,
    ) {
        for row in self.rows.iter().filter(|x| x.kind == RowKind::Send) {
            let had = self
                .sends
                .iter()
                .any(|s| s.coin == row.coin && s.side == row.side && s.ms == row.send_ms);
            if had {
                continue;
            }
            let Some(&(extreme, order)) = bounced.get(&(row.side == Side::Long, row.send_ms))
            else {
                let line = show(&row.coin, row.side, row.send_ms, row.price);
                self.unused
                    .push(format!("a send row with no note of its blow: {line}"));
                continue;
            };
            let size = sizes
                .get(&order)
                .and_then(|s| s.iter().min_by_key(|x| (x.0 - row.send_ms).abs()));
            self.sends.push(Sent {
                coin: row.coin.clone(),
                side: row.side,
                ms: row.send_ms,
                extreme,
                order,
                full: size.map(|x| x.1),
                sent: size.map(|x| x.2),
                cut_to: size.filter(|x| x.3).map(|x| x.2),
                late: 0,
            });
        }
    }

    /// Whether the run of the program that stood at `ms` named the coin in a `Mode` alarm: it takes no entry in it. The alarm
    /// names one coin, the first; a second such coin is not seen here.
    pub fn refused_by_account(&self, coin: &str, ms: i64) -> bool {
        let from = self.starts.iter().rev().find(|s| s.0 <= ms);
        let from = from.map_or(i64::MIN, |s| s.0);
        let to = self.starts.iter().find(|s| s.0 > ms);
        let to = to.map_or(i64::MAX, |s| s.0);
        self.modes.iter().any(|&(at, n)| {
            (from..to).contains(&at) && self.names.get(n).is_some_and(|c| c == coin)
        })
    }

    /// `SYMBOL` tab `tickSize` in 1e-8, a line a coin: the dry run's `ticks-DATE.tsv`.
    pub fn ticks(&mut self, text: &str) -> Result<()> {
        self.names.clear();
        for line in text.lines() {
            let (coin, tick) = line.split_once('\t').with_context(|| line.to_string())?;
            self.ticks.insert(coin.to_string(), tick.parse()?);
            self.names.push(coin.to_string());
        }
        Ok(())
    }

    /// The sends the program held back on `day`, each with why: they are in no count, so they are all printed.
    pub fn held_text(&self, day: i64) -> String {
        let today = day * DAY_MS..(day + 1) * DAY_MS;
        let held: Vec<&Row> = self
            .rows
            .iter()
            .filter(|r| r.kind == RowKind::Held && today.contains(&r.ms))
            .collect();
        let mut s = format!("held by the program: {}\n", held.len());
        for r in held {
            let shown = show(&r.coin, r.side, r.ms, r.price);
            let _ = writeln!(s, "  {shown}: {}", r.flags);
        }
        s
    }

    fn census(&mut self, ms: i64, line: &str, before: &mut Option<(i64, i64)>) {
        let get = |name: &str| number(line, name).ok();
        if let Some(silences) = get("silences: ") {
            let from = before.map(|b| b.0);
            if silences > before.map_or(0, |b| b.1) {
                self.silences.push((from.unwrap_or(ms - MINUTE_MS), ms));
            }
            *before = Some((ms, silences));
        }
        if get("minutes: ").is_some_and(|m| m > 0) {
            self.still.push(ms);
        }
    }

    /// The archive's `trades` or `aggTrades` of a coin and a day, as the exchange gives them (with a header line or none).
    pub fn archive(&mut self, coin: &str, text: &str) -> Result<()> {
        let list = self.archive.entry(coin.to_string()).or_default();
        for line in text.lines() {
            if !line.starts_with(|c: char| c.is_ascii_digit()) {
                continue;
            }
            let c: Vec<&str> = line.split(',').collect();
            // An aggregated trade holds the fills of 100 ms after its stamp.
            let (first, last, ms, px, later) = match c[..] {
                [id, px, _, _, ms, _] => (id, id, ms, px, 0),
                [_, px, _, first, last, ms, _] => (first, last, ms, px, 100),
                _ => anyhow::bail!("not a trades or aggTrades line: {line}"),
            };
            list.push(Filed {
                first: first.parse()?,
                last: last.parse()?,
                ms: ms.parse()?,
                px: price(px)?,
                later,
            });
        }
        list.sort_unstable_by_key(|f| f.first);
        Ok(())
    }

    /// The archive proves the hole: both its ends stand there with the same id, ms and price, there are ids strictly between, the
    /// count of them is the line's, and the bot's own prints hold none of them.
    fn proven_gap(&self, g: &Gap) -> bool {
        let Some(list) = self.archive.get(&g.coin) else {
            return false;
        };
        let holding = |id: i64| {
            let n = list.partition_point(|f| f.first <= id);
            list.get(n.checked_sub(1)?).filter(|f| id <= f.last)
        };
        let stands = |(id, ms, px): (i64, i64, i64)| {
            holding(id).is_some_and(|f| f.px == px && (f.ms..=f.ms + f.later).contains(&ms))
        };
        let (a, b) = (g.from.0, g.to.0);
        let next = list.partition_point(|f| f.last <= a);
        let between = list.get(next).is_some_and(|f| f.first.max(a + 1) < b);
        let mut heard = self.prints.get(&g.coin).into_iter().flatten();
        stands(g.from)
            && stands(g.to)
            && g.from.1 <= g.to.1
            && g.lost == b - a - 1
            && between
            && !heard.any(|p| a < p.1 && p.1 < b)
    }

    /// Whether the archive holds trades that fall between two of the bot's own prints of one window, around the hole written at `t`.
    fn lost(&self, coin: &str, t: i64) -> bool {
        let (Some(prints), Some(archive)) = (self.prints.get(coin), self.archive.get(coin)) else {
            return false;
        };
        let mut prints = prints.clone();
        prints.sort_unstable();
        prints.windows(2).any(|w| {
            let [(window, a, from), (same, b, to)] = w else {
                return false;
            };
            window == same
                && *b > a + 1
                && *to >= t - BEFORE_HOLE_MS
                && *from <= t
                && archive.iter().any(|f| f.first < *b && f.last > *a)
        })
    }

    /// Keeps the sends of the day. One of neither neighbour day is a line nothing can be said of: the day before's last minute
    /// and the day after are their own days' sends.
    pub fn of_day(&mut self, day: i64) {
        let midnight = day * DAY_MS;
        for s in &self.sends {
            if !(midnight - STRAY_MS..midnight + 2 * DAY_MS).contains(&s.ms) {
                let line = format!("send of {} ms {}", s.coin, s.ms);
                self.unused.push(line);
            }
        }
        self.sends.retain(|s| s.ms.div_euclid(DAY_MS) == day);
    }

    /// Was the coin left out of the pool at `ms`? With no list said by then the whole pool was in, the program's own names aside.
    pub fn left_out(&self, coin: &str, ms: i64) -> bool {
        let said = self.lists.iter().take_while(|l| l.0 <= ms).last();
        left_out(coin) || said.is_some_and(|l| l.1.contains(coin))
    }

    /// When the coin last came back into the pool, by `ms`.
    fn back_at(&self, coin: &str, ms: i64) -> Option<i64> {
        let lists = self.lists.iter().take_while(|l| l.0 <= ms);
        let mut was = false;
        let mut back = None;
        for (at, names) in lists {
            let is = names.contains(coin);
            // a start says nothing: the start's own warm-up holds there
            if was && !is && !self.starts.iter().any(|s| s.0 == *at) {
                back = Some(*at);
            }
            was = is;
        }
        back
    }

    /// The coins left out the whole of `day`: the program did not hear them, so its silences are judged without them.
    pub fn out_all_day(&self, day: i64) -> BTreeSet<String> {
        let (from, to) = (day * DAY_MS, (day + 1) * DAY_MS);
        let before = self.lists.iter().take_while(|l| l.0 <= from).last();
        let during = self.lists.iter().filter(|l| l.0 > from && l.0 < to);
        let mut said = before.into_iter().chain(during).map(|l| &l.1);
        let first = said.next().cloned().unwrap_or_default();
        said.fold(first, |all, l| all.intersection(l).cloned().collect())
    }

    /// The largest «would have been late by» of the day's sends.
    pub fn latest(&self, day: i64) -> i64 {
        let of_day = self.sends.iter().filter(|s| s.ms.div_euclid(DAY_MS) == day);
        of_day.map(|s| s.late).max().unwrap_or(0)
    }

    /// The build that ran at `ms`: of the last start before it, else of the first.
    pub fn build(&self, ms: i64) -> &str {
        self.starts
            .iter()
            .rev()
            .find(|s| s.0 <= ms)
            .or_else(|| self.starts.first())
            .map_or("unknown", |s| s.1.as_str())
    }

    /// Why the program could not have heard the blow by its own clocks. `true` = a send made then is an error of the record.
    fn deaf(&self, coin: &str, ms: i64, tape: &mut dyn Tape) -> Option<(&'static str, bool)> {
        if !self.up.iter().any(|&(a, b)| (a..=b).contains(&ms)) {
            return Some(("down", true));
        }
        let start = self.starts.iter().rev().find(|s| s.0 <= ms).map(|s| s.0);
        if let Some(start) = start {
            // A coin's bars begin with its first print.
            let first = tape.first_from(coin, start).unwrap_or(start);
            if ms < first + WARM_MS {
                return Some(("warm-up after a start", true));
            }
        }
        // A coin that came back warms up as a new listing does.
        if self
            .back_at(coin, ms)
            .is_some_and(|back| ms < back + WARM_MS)
        {
            return Some(("warm-up after a return to the pool", false));
        }
        // A closed hole: from its last print heard to the core's blind time after the first one heard again.
        let mut gaps = self.gaps.iter().filter(|g| g.coin == coin);
        if let Some(g) =
            gaps.find(|g| (g.from.1..g.to.1 + WARM_MS).contains(&ms) && self.proven_gap(g))
        {
            return Some(("hole proven", ms > g.from.1));
        }
        // Lost prints only where the archive holds what the bot's own prints lack.
        let mut holes = self.holes.iter().filter(|h| h.0 == coin);
        if let Some(&(_, t)) = holes
            .find(|h| (h.1 - BEFORE_HOLE_MS..h.1 + WARM_MS).contains(&ms) && self.lost(coin, h.1))
        {
            return Some(("lost prints of the coin (archive)", ms >= t));
        }
        // A silence only where the store holds one.
        self.silences
            .iter()
            .any(|&(a, b)| (a..b + WARM_MS).contains(&ms) && tape.silent(a, b) == Some(true))
            .then_some(("silence (store)", false))
    }

    /// A long on a coin off the list within 241 minutes of a start, at a time the record says coins are held by that clock.
    fn still_held(&self, r: &Row) -> bool {
        let start = self.starts.iter().rev().find(|s| s.0 <= r.ms).map(|s| s.0);
        let since = start.max(self.back_at(&r.coin, r.ms));
        r.side == Side::Long
            && !listed(r.step, r.price)
            && since.is_some_and(|s| r.ms < s + STILL_MS)
            && self
                .still
                .iter()
                .any(|&t| (t - MINUTE_MS..t + 2 * MINUTE_MS).contains(&r.ms))
    }

    /// (minutes the program ran within the day, starts within it)
    pub fn ran(&self, day: i64) -> (i64, usize) {
        let day = day * DAY_MS..(day + 1) * DAY_MS;
        let ms: i64 = self
            .up
            .iter()
            .map(|&(a, b)| (b.min(day.end) - a.max(day.start)).max(0))
            .sum();
        let starts = self.starts.iter().filter(|s| day.contains(&s.0)).count();
        (ms / MINUTE_MS, starts)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Equal,
    Named(String),
    /// The program was not listening.
    Deaf(String),
    Unexplained(String),
}

#[derive(Clone, Debug)]
pub struct Item {
    pub ms: i64,
    pub line: String,
    pub verdict: Verdict,
    /// The live send of the item, by its place in the record.
    pub live: Option<usize>,
    /// A send of the backtest stands behind it.
    pub backtest: bool,
}

/// The live record beside one backtest.
#[derive(Debug, Default)]
pub struct Outcome {
    pub items: Vec<Item>,
    /// Blows both refused for the same reason: not sends, not in the counts.
    pub refused_alike: usize,
    /// Beside our replay alone: how often the 500 $ had no room for the blow, and the sends made over it all the same.
    pub room: Option<(usize, usize)>,
    /// Beside our replay alone: (coins of the saved tick file of the day, of them held to the store's prints).
    pub ticks: Option<(usize, usize)>,
    /// What is said of the saved ticks and stops nothing.
    pub remarks: Vec<String>,
}

impl Outcome {
    fn add(
        &mut self,
        ms: i64,
        line: String,
        verdict: Verdict,
        live: Option<usize>,
        backtest: bool,
    ) {
        self.items.push(Item {
            ms,
            line,
            verdict,
            live,
            backtest,
        });
    }

    pub fn count(&self, what: impl Fn(&Verdict) -> bool) -> usize {
        self.items.iter().filter(|i| what(&i.verdict)).count()
    }

    pub fn unexplained(&self) -> usize {
        self.count(|v| matches!(v, Verdict::Unexplained(_)))
    }

    pub fn text(&self, against: &str) -> String {
        let backtest = self.items.iter().filter(|i| i.backtest).count();
        let live = self.items.iter().filter(|i| i.live.is_some()).count();
        let mut s = format!(
            "== live vs {against}\nbacktest sends {backtest}, live sends {live}, equal {}, refused alike {}\n",
            self.count(|v| *v == Verdict::Equal),
            self.refused_alike
        );
        if let Some((tried, over)) = self.room {
            let _ = writeln!(s, "room tried {tried} times: {over} sent over it");
        }
        match self.ticks {
            Some((0, _)) => {
                s.push_str(
                    "the exchange's tick of that day: NOT SAVED, a price off ours is held to the prints' grid\n",
                )
            }
            Some((saved, held)) => {
                let _ = writeln!(
                    s,
                    "the exchange's tick of that day: {saved} coins saved, {held} held to the store's prints"
                );
            }
            None => {}
        }
        for remark in &self.remarks {
            let _ = writeln!(s, "  remark: {remark}");
        }
        for (head, pick) in [("named", 0), ("not listening", 1), ("unexplained", 2)] {
            let mut by: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
            for i in &self.items {
                let why = match (&i.verdict, pick) {
                    (Verdict::Named(w), 0)
                    | (Verdict::Deaf(w), 1)
                    | (Verdict::Unexplained(w), 2) => w,
                    _ => continue,
                };
                by.entry(why).or_default().push(&i.line);
            }
            let _ = writeln!(s, "{head}: {}", by.values().map(Vec::len).sum::<usize>());
            for (why, lines) in by {
                let _ = writeln!(s, "  {why}: {}", lines.len());
                for l in lines {
                    let _ = writeln!(s, "    {l}");
                }
            }
        }
        s
    }
}

fn show(coin: &str, side: Side, ms: i64, price: i64) -> String {
    let side = if side == Side::Long { "long" } else { "short" };
    format!("{coin} {side} ms {ms} price {}", rows::fixed(price))
}

/// The reason of a `nosend` row of the replay, as the live log writes it.
fn why_of(r: &Row) -> &str {
    if r.has("noroom") {
        "NoRoom"
    } else {
        &r.flags
    }
}

fn near(r: &Row) -> i64 {
    (r.step / 2).max(1)
}

/// The blow of the row, from our replay's send of it.
fn blow_of(ours: &[Row], r: &Row) -> Option<i64> {
    let send = |o: &&Row| {
        o.kind == RowKind::Send && o.coin == r.coin && o.side == r.side && o.send_ms == r.send_ms
    };
    let found = ours.iter().find(send).or(Some(r));
    found.and_then(|o| word(o, "ext:"))
}

/// Whether the record's blow is another than the row's: extreme with extreme; where the row has none (an engine send our replay
/// lacks), the order's price made from the record's extreme at the row's step.
fn other_blow(ours: &[Row], r: &Row, s: &Sent) -> bool {
    match blow_of(ours, r) {
        Some(extreme) => (s.extreme - extreme).abs() >= near(r),
        None => (toward_extreme(r.side, s.extreme, r.step) - r.price).abs() >= near(r),
    }
}

/// The size of 8.1 in coins, both sides: the live order's `full` $ at the backtest's price and lot.
fn size_differs(r: &Row, s: &Sent, against: i64) -> bool {
    let Some(full) = s.full else {
        return false;
    };
    let lot = r.lot.max(1);
    let coins = i128::from(full) * i128::from(E8) / i128::from(r.price.max(1));
    let coins = i64::try_from(coins / i128::from(lot) * i128::from(lot)).unwrap_or(0);
    let cut = s
        .cut_to
        .is_some_and(|sent| (usd(r.price, r.coins) - sent).abs() > usd(r.price, lot) + E8 / 100);
    against > 0 && (coins - against).abs() > lot || cut
}

/// Two rows of one send.
fn same_blow(a: &Row, b: &Row) -> bool {
    a.coin == b.coin && a.side == b.side && a.send_ms == b.send_ms
}

/// Is `s` a live send of the row's blow.
fn same(r: &Row, s: &Sent) -> bool {
    r.coin == s.coin && r.side == s.side && r.ms == s.ms
}

struct Reader<'a> {
    record: &'a Record,
    ours: &'a [Row],
    tape: &'a mut dyn Tape,
    taken: Vec<bool>,
    said: Vec<bool>,
    money: Option<Money>,
    tried: usize,
    /// coin -> its grid of the day, read once.
    grids: BTreeMap<String, Option<Grid>>,
}

impl<'a> Reader<'a> {
    fn new(record: &'a Record, ours: &'a [Row], tape: &'a mut dyn Tape) -> Self {
        Reader {
            record,
            ours,
            tape,
            taken: vec![false; record.sends.len()],
            said: vec![false; record.kept.len()],
            money: None,
            tried: 0,
            grids: BTreeMap::new(),
        }
    }

    /// The order's price where the record's rows hold it: the live program rounds by today's tick, the replay by the 80 % step.
    fn order_price(&mut self, r: &Row, s: &Sent) -> Option<Verdict> {
        let record = self.record;
        let row = record.rows.iter().find(|x| {
            x.kind == RowKind::Send && x.coin == r.coin && x.side == r.side && x.ms == r.ms
        });
        let Some(theirs) = row else {
            let why = "no row of the send in the record's rows".to_string();
            return Some(Verdict::Unexplained(why));
        };
        let off = (theirs.price - r.price).abs();
        // With the exchange's tick of the day saved the price has one right value (16A.2), however near ours another is. With
        // no file the day's grid of the prints stands for it, and is asked only where the price is not ours.
        let saved = self.record.ticks.get(&r.coin).copied();
        if saved.is_none() && off < near(r) {
            return None;
        }
        // A file finer than the day's grid is not believed: the price is held to the grid. `held` says whose tick it is.
        let (tick, held) = match self.grid_of(&r.coin, r.ms) {
            Some(g) if saved.is_some() && g.changed().is_none() && g.day > g.tick => {
                (Some(g.day), "the day's grid, coarser than the saved tick,")
            }
            Some(g) => {
                let held = match g.at(r.ms) {
                    t if saved == Some(t) => "the saved tick",
                    _ if saved.is_some() => "the tick in force by the prints",
                    _ => "the day's grid",
                };
                (Some(g.at(r.ms)), held)
            }
            None => (saved, "the saved tick"),
        };
        let by_it = tick.filter(|&t| theirs.price == toward_extreme(r.side, s.extreme, t));
        match by_it {
            Some(_) if off < near(r) => None,
            Some(tick) if off <= r.step.max(tick) => {
                let why = if saved.is_some() {
                    "the order's price: today's tick, one step"
                } else {
                    "the order's price: the grid of the day's prints, one step, no tick file"
                };
                Some(Verdict::Named(why.to_string()))
            }
            _ => {
                let why = match tick.filter(|_| by_it.is_none()) {
                    Some(t) => format!(
                        "the order's price differs: by {held} {} it is {}; look up the coin's tick of that day",
                        rows::fixed(t),
                        rows::fixed(toward_extreme(r.side, s.extreme, t))
                    ),
                    None => "the order's price differs".to_string(),
                };
                Some(Verdict::Unexplained(why))
            }
        }
    }

    fn grid_of(&mut self, coin: &str, ms: i64) -> Option<Grid> {
        if let Some(grid) = self.grids.get(coin) {
            return *grid;
        }
        let grid = self
            .tape
            .grid(coin, ms, self.record.ticks.get(coin).copied());
        self.grids.insert(coin.to_string(), grid);
        grid
    }

    /// The saved tick of each coin beside the store's prints of the day, another reading of the exchange than the one that wrote
    /// the file. A share of strays off it is a remark, a tick the exchange changed within the day is named, and a tick the
    /// prints do not stand on is unexplained. A finer tick than the exchange's is only remarked: a still coin looks so too.
    fn ticks_off(&mut self, day: i64, out: &mut Outcome) {
        let mut held = 0;
        // the day's last ms: inside every count that has the day
        let end = (day + 1) * DAY_MS - 1;
        let record = self.record;
        for (coin, &tick) in &record.ticks {
            let Some(grid) = self.grid_of(coin, day * DAY_MS) else {
                continue;
            };
            held += 1;
            let saved = format!("{coin} saved tick {}", rows::fixed(tick));
            // the share in hundredths of a per cent, rounded to the nearest
            let n = grid.prints.max(1);
            let share = (grid.off * 10_000 + n / 2) / n;
            let off = format!(
                "{} of {} prints ({}.{:02} %) off it",
                grid.off,
                grid.prints,
                share / 100,
                share % 100
            );
            if let Some(c) = grid.changed() {
                let minute = c.at.rem_euclid(DAY_MS) / MINUTE_MS;
                let line = format!(
                    "{saved}: changed by the exchange at {:02}:{:02}, {} to {}",
                    minute / 60,
                    minute % 60,
                    rows::fixed(c.before),
                    rows::fixed(c.after)
                );
                let why =
                    "a tick the exchange changed within the day, sends after it held to the new";
                out.add(end, line, Verdict::Named(why.to_string()), None, false);
            } else if !grid.holds() {
                let line = format!("{saved}: {off}, the day's grid {}", rows::fixed(grid.day));
                let why = "the saved tick of the day is not the grid of the exchange's prints";
                let verdict = Verdict::Unexplained(why.to_string());
                out.add(end, line, verdict, None, false);
            } else if grid.off > 0 {
                out.remarks.push(format!("{saved}: {off}"));
            } else if grid.day > tick {
                let coarser = rows::fixed(grid.day);
                out.remarks
                    .push(format!("{saved}: finer than the day's grid {coarser}"));
            }
        }
        out.ticks = Some((self.record.ticks.len(), held));
    }

    /// The sent $ where money is asked: of the size of 8.1 or of the flat order, a book's cut apart (`size_differs` holds that).
    fn money_differs(&self, r: &Row, s: &Sent) -> Option<&'static str> {
        let money = self.money?;
        let (Some(full), Some(sent)) = (s.full, s.sent) else {
            return Some("no size in the record");
        };
        let expected = money.order_usd.map_or(full, |n| n.min(full));
        let slack = usd(r.price, r.lot.max(1)) + E8 / 100;
        (s.cut_to.is_none() && (sent - expected).abs() > slack).then_some("sent size differs")
    }

    fn send_of(&mut self, r: &Row) -> Option<(usize, &'a Sent)> {
        let found = self
            .record
            .sends
            .iter()
            .enumerate()
            .find(|(n, s)| !self.taken.get(*n).copied().unwrap_or(true) && same(r, s))?;
        if let Some(t) = self.taken.get_mut(found.0) {
            *t = true;
        }
        Some(found)
    }

    /// The live core's own refusal of the row's blow. `price` = the blow's extreme.
    fn word_of(&mut self, r: &Row) -> Option<&'a Kept> {
        let found = self.record.kept.iter().enumerate().find(|(n, k)| {
            !self.said.get(*n).copied().unwrap_or(true)
                && k.side == r.side
                && k.ms == r.ms
                && (k.extreme - blow_of(self.ours, r).unwrap_or(r.price)).abs() < near(r)
        })?;
        if let Some(t) = self.said.get_mut(found.0) {
            *t = true;
        }
        Some(found.1)
    }

    /// The lots that took room in the live program: our replay's, of the sends it made. Never its own rows.
    fn held_live(&self, at: i64) -> i64 {
        let made: BTreeSet<(&str, bool, i64)> = self
            .record
            .sends
            .iter()
            .map(|s| (s.coin.as_str(), s.side == Side::Long, s.ms))
            .collect();
        held_usd(self.ours, at, |r| {
            made.contains(&(r.coin.as_str(), r.side == Side::Long, r.send_ms))
        })
    }

    /// The flat order's $, where every order is one.
    fn flat(&self) -> Option<i64> {
        self.money.and_then(|m| m.order_usd)
    }

    /// Whether the room the program had at the row's ms held no more of the row's order: the size of 8.1 in the 500 $, or
    /// the flat order, one a lot the replay holds, in [`FLAT_MAX_OUT`].
    fn full_at(&self, r: &Row) -> bool {
        let Some(order) = self.flat() else {
            let asked = usd(r.price, coins_of(r));
            return self.held_live(r.ms).saturating_add(asked) > ROOM;
        };
        let held = |s: &&Sent| {
            held_usd(self.ours, r.ms, |x| {
                x.coin == s.coin && x.side == s.side && x.send_ms == s.ms
            }) > 0
        };
        let lots = self.record.sends.iter().filter(held).count();
        let lots = i64::try_from(lots).unwrap_or(i64::MAX);
        lots.saturating_add(1).saturating_mul(order) > FLAT_MAX_OUT
    }

    /// Whether the lots the program held left no room for the row's order; each such time is counted.
    fn no_room(&mut self, r: &Row) -> bool {
        let over = self.full_at(r);
        self.tried += usize::from(over);
        over
    }

    /// The reason of the live core's word, found in the rows or the store; `r` = the backtest's send it kept back.
    fn proven(&mut self, why: &str, r: &Row) -> Option<&'static str> {
        match why {
            "NoRoom" => self.full_at(r).then_some("no room (counted)"),
            "NotTraded" => (self.tape.whole_before(&r.coin, r.ms) == Some(false))
                .then_some("no whole day before (store)"),
            "Busy" => {
                let open = held_usd(self.ours, r.ms, |x| x.coin == r.coin && x.side == r.side);
                let alike = self.ours.iter().any(|x| {
                    x.kind == RowKind::NoSend
                        && x.coin == r.coin
                        && x.side == r.side
                        && x.ms == r.ms
                        && x.has("Busy")
                });
                (alike && open > 0).then_some("busy: the lot is open in our replay too")
            }
            _ => None,
        }
    }

    /// A send of the backtest beside the record.
    fn one_send(&mut self, r: &Row, out: &mut Outcome, engine: bool) {
        let line = show(&r.coin, r.side, r.ms, r.price);
        if let Some((n, s)) = self.send_of(r) {
            let deaf = self.record.deaf(&r.coin, r.ms, self.tape);
            let against = if engine { r.coins } else { coins_of(r) };
            let over = !engine && self.no_room(r);
            let verdict = if self.record.left_out(&r.coin, r.ms) {
                Verdict::Unexplained("sent on a coin left out of the pool".to_string())
            } else if over {
                Verdict::Unexplained("sent with no room for it (16A.5)".to_string())
            } else if other_blow(self.ours, r, s) {
                Verdict::Unexplained("the blow's price differs".to_string())
            } else if let Some((why, true)) = deaf {
                Verdict::Unexplained(format!("sent while the record says: {why}"))
            } else if let Some(why) = self.money_differs(r, s) {
                Verdict::Unexplained(why.to_string())
            } else if self.flat().is_none() && size_differs(r, s, against) {
                let other = word(r, "exact:").filter(|_| engine);
                if engine && self.border(r) {
                    Verdict::Named("engine: exactly 2 % or 5 % (7)".to_string())
                } else if other.is_some_and(|x| !size_differs(r, s, x)) {
                    Verdict::Named("engine: its size from a rounded blow (13)".to_string())
                } else {
                    Verdict::Unexplained("size differs".to_string())
                }
            } else {
                // The order's price is asked of our replay's send; the engine's is the replay's business (`rows.rs`).
                let price = (!engine).then(|| self.order_price(r, s)).flatten();
                price.unwrap_or(Verdict::Equal)
            };
            out.add(r.ms, line, verdict, Some(n), true);
            return;
        }
        if self.record.left_out(&r.coin, r.ms) {
            // A record of a day when the coin was still heard has the live core's word for the blow.
            self.word_of(r);
            out.add(
                r.ms,
                line,
                Verdict::Named(NOT_HEARD.to_string()),
                None,
                true,
            );
            return;
        }
        if !engine {
            self.no_room(r);
        }
        let deaf = self.record.deaf(&r.coin, r.ms, self.tape);
        let kept = self.word_of(r);
        if let Some((why, _)) = deaf {
            out.add(r.ms, line, Verdict::Deaf(why.to_string()), None, true);
            return;
        }
        if self.record.refused_by_account(&r.coin, r.ms) {
            let why = Verdict::Named(NOT_THE_ACCOUNTS.to_string());
            out.add(r.ms, line, why, None, true);
            return;
        }
        let proven = kept.and_then(|k| self.proven(&k.why, r));
        let verdict = if let Some(why) = proven {
            Verdict::Named(why.to_string())
        } else if let Some(why) = engine.then(|| self.engine_alone(r)).flatten() {
            Verdict::Named(why.to_string())
        } else if kept.is_some_and(|k| k.why.starts_with("Blind")) && self.record.still_held(r) {
            // the core notes every blow: the 240 minutes are its own `Blind`, never a guess over another word or none
            Verdict::Deaf("240 minutes".to_string())
        } else if let Some(k) = kept {
            Verdict::Unexplained(format!("the live core refused it: {}", k.why))
        } else {
            Verdict::Unexplained("only the backtest".to_string())
        };
        out.add(r.ms, line, verdict, None, true);
    }

    /// Our replay marks the row's blow as standing on an exact 2 % or 5 %, where the engine takes another print.
    fn border(&self, r: &Row) -> bool {
        self.ours
            .iter()
            .any(|o| o.kind == RowKind::Send && same_blow(o, r) && (o.has("on2") || o.has("on5")))
    }

    /// What the engine alone does, found in our replay and the store (names 3, 5, 6 and 10 of `rows.rs`).
    fn engine_alone(&mut self, r: &Row) -> Option<&'static str> {
        if r.coin == "LYNUSDT" || r.coin == "BABYUSDT" {
            return Some("engine: LYN / BABY (6)");
        }
        if r.attempt > 1 {
            return Some("engine: a second send (10)");
        }
        let replay_said = |word: &str| {
            self.ours.iter().any(|o| {
                o.kind == RowKind::NoSend
                    && o.coin == r.coin
                    && o.side == r.side
                    && o.send_ms == r.send_ms
                    && o.has(word)
            })
        };
        // Our replay is a bot a coin: its room is the coin's own.
        let held = held_usd(self.ours, r.ms, |x| x.coin == r.coin);
        if replay_said("noroom") && held.saturating_add(usd(r.price, r.coins)) > ROOM {
            return Some("engine: no room at the send (3)");
        }
        (replay_said("NotTraded") && self.tape.whole_before(&r.coin, r.ms) == Some(false))
            .then_some("engine: no whole day before (5)")
    }

    /// A blow our replay refused, beside the record.
    fn one_refusal(&mut self, r: &Row, out: &mut Outcome) {
        let why = why_of(r);
        let line = format!(
            "{} (our replay refused: {why})",
            show(&r.coin, r.side, r.ms, r.price)
        );
        if let Some((n, _)) = self.send_of(r) {
            let verdict = Verdict::Unexplained(format!("sent what our replay refused: {why}"));
            out.add(r.ms, line, verdict, Some(n), false);
            return;
        }
        if self.record.left_out(&r.coin, r.ms) {
            // A record of a day when the coin was still heard has the live core's word for the blow.
            self.word_of(r);
            out.add(
                r.ms,
                line,
                Verdict::Named(NOT_HEARD.to_string()),
                None,
                false,
            );
            return;
        }
        let kept = self.word_of(r);
        if kept.is_some_and(|k| k.why == why) {
            out.refused_alike += 1;
            return;
        }
        if let Some((deaf, _)) = self.record.deaf(&r.coin, r.ms, self.tape) {
            out.add(r.ms, line, Verdict::Deaf(deaf.to_string()), None, false);
            return;
        }
        let verdict = match kept {
            Some(k) => Verdict::Unexplained(format!("refusals differ: {} and {why}", k.why)),
            None => Verdict::Unexplained("a blow the live core did not see".to_string()),
        };
        out.add(r.ms, line, verdict, None, false);
    }

    /// The live sends no backtest row took.
    fn only_live(&mut self, out: &mut Outcome, engine: bool) {
        for (n, s) in self.record.sends.iter().enumerate() {
            if self.taken.get(n).copied().unwrap_or(true) {
                continue;
            }
            let why = match self.record.deaf(&s.coin, s.ms, self.tape) {
                Some((why, true)) => format!("only live, while the record says: {why}"),
                _ => "only live".to_string(),
            };
            let line = show(&s.coin, s.side, s.ms, s.extreme);
            // The engine's sieve leaves out LYNUSDT (6); our replay has to hold the send.
            let sieved = engine
                && s.coin == "LYNUSDT"
                && self
                    .ours
                    .iter()
                    .any(|o| o.kind == RowKind::Send && same(o, s));
            let verdict = if sieved {
                Verdict::Named("engine: LYN / BABY (6)".to_string())
            } else {
                Verdict::Unexplained(why)
            };
            out.add(s.ms, line, verdict, Some(n), false);
        }
    }
}

fn blows(table: &[Row]) -> impl Iterator<Item = &Row> {
    table.iter().filter(|r| {
        r.kind == RowKind::Send || (r.kind == RowKind::NoSend && !r.flags.starts_with("alarm:"))
    })
}

/// Live beside our replay of the same day: every send and every refusal, both ways.
pub fn compare_replay(
    ours: &[Row],
    record: &Record,
    day: i64,
    tape: &mut dyn Tape,
    money: Option<Money>,
) -> Outcome {
    let mut reader = Reader::new(record, ours, tape);
    reader.money = money;
    let mut out = Outcome::default();
    for r in blows(ours) {
        if r.kind == RowKind::Send {
            reader.one_send(r, &mut out, false);
        } else {
            reader.one_refusal(r, &mut out);
        }
    }
    reader.only_live(&mut out, false);
    reader.ticks_off(day, &mut out);
    let today = day * DAY_MS..(day + 1) * DAY_MS;
    for (n, k) in record.kept.iter().enumerate() {
        if reader.said.get(n).copied().unwrap_or(true) || !today.contains(&k.ms) {
            continue;
        }
        let line = format!(
            "{} (the live core's: {})",
            show("?", k.side, k.ms, k.extreme),
            k.why
        );
        let coin = record
            .blind
            .iter()
            .filter(|b| b.1 == k.ms && k.why.starts_with("Blind"))
            .map(|b| b.0.as_str())
            .find(|c| record.deaf(c, k.ms, reader.tape).is_some())
            .unwrap_or_default();
        let verdict = match record.deaf(coin, k.ms, reader.tape) {
            Some((why, _)) => Verdict::Deaf(why.to_string()),
            None => Verdict::Unexplained("a blow our replay did not see".to_string()),
        };
        out.add(k.ms, line, verdict, None, false);
    }
    open_lots(ours, record, &mut out);
    for &(ms, long) in record.orphans.iter().filter(|o| today.contains(&o.0)) {
        let side = if long { "long" } else { "short" };
        let line = format!("? {side} ms {ms}");
        let why = "the bot's note says sent, no send row of it";
        out.add(ms, line, Verdict::Unexplained(why.to_string()), None, false);
    }
    for (coin, long, ms) in record.twice.iter().filter(|t| today.contains(&t.2)) {
        let side = if *long { "long" } else { "short" };
        let line = format!("{coin} {side} ms {ms}");
        let why = "sent twice: two send rows of one blow";
        out.add(
            *ms,
            line,
            Verdict::Unexplained(why.to_string()),
            None,
            false,
        );
    }
    let over =
        out.count(|v| matches!(v, Verdict::Unexplained(w) if w.starts_with("sent with no room")));
    out.room = Some((reader.tried, over));
    for line in &record.unused {
        let why = "a line of the record the reader cannot use".to_string();
        let end = today.end - 1;
        out.add(end, line.clone(), Verdict::Unexplained(why), None, false);
    }
    out
}

/// A lot of the bot that does not close is a line of its own: where our replay sold that send's lot, or the record ran on an hour.
fn open_lots(ours: &[Row], record: &Record, out: &mut Outcome) {
    let last = record.up.iter().map(|u| u.1).max().unwrap_or(0);
    let same_lot =
        |a: &Row, b: &Row| a.coin == b.coin && a.side == b.side && a.send_ms == b.send_ms;
    let mut seen = BTreeSet::new();
    for f in record.rows.iter().filter(|r| r.kind == RowKind::Fill) {
        if !seen.insert((f.coin.as_str(), f.side == Side::Long, f.send_ms)) {
            continue;
        }
        let coins = |kind: RowKind| -> i64 {
            let of = record
                .rows
                .iter()
                .filter(|r| r.kind == kind && same_lot(r, f));
            of.map(|r| r.coins).sum()
        };
        let left = coins(RowKind::Fill) - coins(RowKind::Exit);
        let ours_sold = ours
            .iter()
            .any(|o| o.kind == RowKind::Exit && same_lot(o, f));
        if left < f.lot.max(1) || !(ours_sold || last >= f.ms + LOT_MS) {
            continue;
        }
        let live = record
            .sends
            .iter()
            .position(|s| s.coin == f.coin && s.side == f.side && s.ms == f.send_ms);
        let why = Verdict::Unexplained("the bot's lot did not close".to_string());
        out.add(f.ms, show(&f.coin, f.side, f.ms, f.price), why, live, false);
    }
}

/// Live beside the engine's sends. `ours` = our replay of the same day: it says what the engine alone does.
pub fn compare_engine(
    engine: &[Row],
    ours: &[Row],
    record: &Record,
    tape: &mut dyn Tape,
    money: Option<Money>,
) -> Outcome {
    let mut reader = Reader::new(record, ours, tape);
    reader.money = money;
    let mut out = Outcome::default();
    for r in engine.iter().filter(|r| r.kind == RowKind::Send) {
        // The bot sends an exact 2 % that the engine's `f64` takes a print later (7).
        let ms = ours.iter().find_map(|o| {
            let border = o.kind == RowKind::Send
                && o.coin == r.coin
                && o.side == r.side
                && o.has("on2")
                && (1..=5).contains(&(r.ms - o.ms));
            border.then_some(o.ms)
        });
        let border = ms.and_then(|ms| reader.send_of(&Row { ms, ..r.clone() }));
        match border {
            Some((n, _)) => {
                let line = show(&r.coin, r.side, r.ms, r.price);
                let why = Verdict::Named("engine: exactly 2 % (7)".to_string());
                out.add(r.ms, line, why, Some(n), true);
            }
            None => reader.one_send(r, &mut out, true),
        }
    }
    reader.only_live(&mut out, true);
    out
}

/// Stands beside a day's named reasons in the count where the day had no tick file.
const NO_TICKS: &str = "no tick file of the day";

pub const COUNT_HEAD: &str = "date\tfrom\tbuild\tbacktest_sends\tlive_sends\tequal\tnamed\tnot_listening\tunexplained_engine\tunexplained_replay\tcounted\tnamed_by_reason\tnot_listening_by_reason";

/// The sends step (a) asks for.
pub const WANTED: usize = 100;
/// A day with more of its backtest sends not listened to than this share, in %, does not count.
const DEAF_SHARE: usize = 10;

/// What the running total counts from: the last `start` line of the file, (ms, build, why).
pub fn since(text: &str) -> Option<(i64, &str, &str)> {
    text.lines().rev().find_map(|l| {
        let mut c = l.strip_prefix("start\t")?.splitn(3, '\t');
        Some((c.next()?.parse().ok()?, c.next()?, c.next()?))
    })
}

/// The file with a new start of the count: the old lines stay, this line's reason closes their count.
pub fn with_start(old: &str, ms: i64, build: &str, why: &str) -> Result<String> {
    anyhow::ensure!(!why.trim().is_empty(), "a start needs its reason");
    anyhow::ensure!(
        since(old).is_none_or(|s| ms > s.0),
        "a new start must come after the last one"
    );
    let head = if old.is_empty() {
        format!("{COUNT_HEAD}\n")
    } else {
        old.to_string()
    };
    anyhow::ensure!(head.starts_with(COUNT_HEAD), "not a running total");
    Ok(format!("{head}start\t{ms}\t{build}\t{why}\n"))
}

fn reasons<'a>(items: impl Iterator<Item = &'a String>) -> String {
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for why in items {
        *by.entry(why).or_default() += 1;
    }
    let each: Vec<String> = by.iter().map(|(k, v)| format!("{k}={v}")).collect();
    if each.is_empty() {
        "-".to_string()
    } else {
        each.join("; ")
    }
}

/// The lines of one day, one a build, of what came at `from` or later. A live send counts toward the 100 with a pair or a name
/// beside the engine and nothing unexplained beside our replay.
pub fn count_lines(
    date: &str,
    from: i64,
    record: &Record,
    engine: &Outcome,
    replay: &Outcome,
) -> Vec<String> {
    fn after(o: &Outcome, from: i64) -> Vec<&Item> {
        o.items.iter().filter(|i| i.ms >= from).collect()
    }
    let (engine, replay) = (after(engine, from), after(replay, from));
    let mut builds: BTreeSet<&str> = engine
        .iter()
        .chain(&replay)
        .map(|i| record.build(i.ms))
        .collect();
    // A day compared leaves its line even with nothing in it.
    if builds.is_empty() {
        builds.insert(record.build(from));
    }
    let bad: BTreeSet<usize> = replay
        .iter()
        .filter(|i| matches!(i.verdict, Verdict::Unexplained(_)))
        .filter_map(|i| i.live)
        .collect();
    builds
        .iter()
        .map(|&build| {
            let mine: Vec<&&Item> = engine
                .iter()
                .filter(|i| record.build(i.ms) == build)
                .collect();
            let sends = mine.iter().filter(|i| i.backtest).count();
            let live = mine.iter().filter(|i| i.live.is_some()).count();
            let equal = mine.iter().filter(|i| i.verdict == Verdict::Equal).count();
            let named = mine.iter().filter_map(|i| match &i.verdict {
                Verdict::Named(w) => Some(w),
                _ => None,
            });
            let deaf = mine
                .iter()
                .filter(|i| i.backtest)
                .filter_map(|i| match &i.verdict {
                    Verdict::Deaf(w) => Some(w),
                    _ => None,
                });
            let unexplained = |o: &[&Item]| {
                o.iter()
                    .filter(|i| record.build(i.ms) == build)
                    .filter(|i| matches!(i.verdict, Verdict::Unexplained(_)))
                    .count()
            };
            let counted = mine
                .iter()
                .filter(|i| matches!(i.verdict, Verdict::Equal | Verdict::Named(_)))
                .filter(|i| i.live.is_some_and(|n| !bad.contains(&n)))
                .count();
            let mut names = reasons(named.clone());
            if record.ticks.is_empty() {
                names = format!("{names}; {NO_TICKS}");
            }
            format!(
                "{date}\t{from}\t{build}\t{sends}\t{live}\t{equal}\t{}\t{}\t{}\t{}\t{counted}\t{}\t{}",
                named.clone().count(),
                deaf.clone().count(),
                unexplained(&engine),
                unexplained(&replay),
                names,
                reasons(deaf)
            )
        })
        .collect()
}

/// The running total with the lines of `date` and `from` put in the place of their old ones; every other line stays.
pub fn with_day(old: &str, date: &str, from: i64, lines: Vec<String>) -> String {
    let from = from.to_string();
    let mut kept: Vec<String> = old
        .lines()
        .skip(1)
        .filter(|l| {
            let mut c = l.split('\t');
            !(c.next() == Some(date) && c.next() == Some(from.as_str()))
        })
        .map(str::to_string)
        .collect();
    kept.extend(lines);
    format!("{COUNT_HEAD}\n{}\n", kept.join("\n"))
}

/// The builds whose trade code is one: `build<TAB>why` lines.
pub fn named_builds(text: &str) -> BTreeSet<String> {
    let lines = text.lines().filter(|l| !l.starts_with('#'));
    lines
        .filter_map(|l| Some(l.split_once('\t')?.0.to_string()))
        .collect()
}

/// What the total must not lose with a new start: the unexplained of the counts before it, and the days with no line.
fn history(text: &str, from: &str, out: &mut String) -> Result<()> {
    let date = |ms: &str| -> Result<chrono::NaiveDate> {
        let days = ms.parse::<i64>()?.div_euclid(DAY_MS);
        chrono::NaiveDate::default()
            .checked_add_signed(chrono::TimeDelta::days(days))
            .with_context(|| format!("no date: {ms}"))
    };
    let mut closed: BTreeMap<&str, usize> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut first = None;
    for line in text.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        match c[..] {
            ["start", ms, ..] => {
                let day = date(ms)?;
                first = first.or(Some(day));
            }
            [day, of, _, _, _, _, _, _, engine, replay, ..] => {
                seen.insert(day.parse::<chrono::NaiveDate>()?);
                if of != from {
                    *closed.entry(of).or_default() +=
                        engine.parse::<usize>()? + replay.parse::<usize>()?;
                }
            }
            _ => {}
        }
    }
    for (of, n) in closed.into_iter().filter(|c| c.1 > 0) {
        let _ = writeln!(
            out,
            "a count was closed with {n} unexplained (the one started at {of})"
        );
    }
    // Every day from the first start to the last line, and to the day before the start in force.
    let before = date(from)?.pred_opt();
    let last = seen.iter().next_back().copied().max(before);
    let mut day = first;
    while let (Some(d), Some(end)) = (day, last) {
        if d > end {
            break;
        }
        if !seen.contains(&d) {
            let _ = writeln!(out, "day {d} left out");
        }
        day = d.succ_opt();
    }
    Ok(())
}

/// What the running total says since its last start, of the named builds: the sends not listened to, the sends that count toward
/// [`WANTED`], what is left, and whether anything is unexplained.
pub fn total(text: &str, builds: &BTreeSet<String>) -> Result<String> {
    anyhow::ensure!(
        text.lines().next() == Some(COUNT_HEAD),
        "not a running total"
    );
    let (from, build, why) = since(text).context("no start of the count")?;
    let from = from.to_string();
    // date -> (backtest sends, not listened, counted)
    let mut days: BTreeMap<&str, [usize; 3]> = BTreeMap::new();
    let mut unticked = BTreeSet::new();
    let mut live_sends = 0;
    let mut unexplained = [0usize; 2];
    let mut others: BTreeMap<&str, [usize; 2]> = BTreeMap::new();
    for line in text.lines().skip(1) {
        if line.is_empty() || line.starts_with("start\t") {
            continue;
        }
        let c: Vec<&str> = line.split('\t').collect();
        let [date, of, commit, sends, live, _, _, deaf, engine, replay, counted, names, _] = c[..]
        else {
            anyhow::bail!("bad line of the total: {line}");
        };
        if of != from {
            continue;
        }
        let bad = [engine.parse::<usize>()?, replay.parse::<usize>()?];
        if !builds.contains(commit) {
            let other = others.entry(commit).or_default();
            other[0] += live.parse::<usize>()?;
            other[1] += bad.iter().sum::<usize>();
            continue;
        }
        let day = days.entry(date).or_default();
        for (s, v) in day.iter_mut().zip([sends, deaf, counted]) {
            *s += v.parse::<usize>()?;
        }
        live_sends += live.parse::<usize>()?;
        if names.contains(NO_TICKS) {
            unticked.insert(date);
        }
        unexplained.iter_mut().zip(bad).for_each(|(a, v)| *a += v);
    }
    let mut s = format!("count from {from} (build {build}): {why}\n");
    let (mut counted, mut sends, mut deaf) = (0, 0, 0);
    for (date, [of, not, good]) in &days {
        sends += of;
        deaf += not;
        let share = (not * 100).checked_div(*of).unwrap_or(0);
        let kept = if not * 100 > of * DEAF_SHARE {
            "not counted".to_string()
        } else {
            counted += good;
            format!("{good} counted")
        };
        let _ = writeln!(
            s,
            "{date}: {kept}, {not} of {of} sends not listened to ({share} %){}",
            if unticked.contains(date) {
                ", NO TICK FILE: a price off ours is held to the prints' grid"
            } else {
                ""
            }
        );
    }
    for (commit, [live, bad]) in others {
        let _ = writeln!(
            s,
            "STEP (a) STOPS: build {commit} is not named: {live} live sends not counted, {bad} unexplained"
        );
    }
    history(text, &from, &mut s)?;
    let share = (deaf * 100).checked_div(sends).unwrap_or(0);
    let _ = writeln!(
        s,
        "not listened to: {deaf} of {sends} sends ({share} %)\nlive sends {live_sends}; count toward {WANTED}: {counted}; left: {}",
        WANTED.saturating_sub(counted)
    );
    if !unticked.is_empty() {
        let _ = writeln!(s, "days with no tick file: {}", unticked.len());
    }
    let [engine, replay] = unexplained;
    if engine + replay > 0 {
        let _ = writeln!(
            s,
            "STEP (a) STOPS: unexplained {engine} beside the engine, {replay} beside our replay"
        );
    }
    Ok(s)
}

/// What is wrong with a made record: the n-th send left out, the n-th price moved, the program down for an hour of the day.
#[derive(Clone, Copy, Debug)]
pub struct Harm {
    pub drop: usize,
    pub spoil: usize,
    pub hour: i64,
}

/// The sends a program that keeps the 500 $ refuses, taken in the order of time: one refused takes no room from the next.
fn no_room_for(table: &[Row], gone: impl Fn(i64) -> bool) -> BTreeSet<(&str, bool, i64)> {
    let mut sends: Vec<&Row> = table.iter().filter(|r| r.kind == RowKind::Send).collect();
    sends.sort_by_key(|r| r.ms);
    let (mut sent, mut refused) = (BTreeSet::new(), BTreeSet::new());
    for r in sends.into_iter().filter(|r| !gone(r.ms)) {
        let held = held_usd(table, r.ms, |x| {
            sent.contains(&(x.coin.as_str(), x.side == Side::Long, x.send_ms))
        });
        let blow = (r.coin.as_str(), r.side == Side::Long, r.ms);
        if held.saturating_add(usd(r.price, coins_of(r))) > ROOM {
            refused.insert(blow);
        } else {
            sent.insert((r.coin.as_str(), r.side == Side::Long, r.send_ms));
        }
    }
    refused
}

/// `(sends-DATE.tsv, events-DATE.log)` of a record that heard our replay's day whole, but for the harm: its sends with their
/// sizes and its refusals, none within the hour down or the warm-up after it.
pub fn made(table: &[Row], day: i64, harm: Harm) -> (String, String, String) {
    made_by(table, day, harm, true)
}

/// [`made`] of a program that keeps the 500 $, or of one that sends all the same. The third text = `rows-DATE.tsv`, the sends.
pub fn made_by(table: &[Row], day: i64, harm: Harm, keeps_room: bool) -> (String, String, String) {
    let midnight = day * DAY_MS;
    let down = midnight + harm.hour * 3_600_000..midnight + (harm.hour + 1) * 3_600_000;
    let gone = down.start..down.end + WARM_MS;
    let mut sends =
        "kind\torder\tcoin\tt_ms\theard_ns\tconn\tpx_e8\tqty_e8\ttrade_id\ttaker_buy\n".to_string();
    // The warm-up of the program's own start is over at midnight.
    let start = midnight - 261 * MINUTE_MS;
    let mut lines = vec![(start, "start\tpid 1 commit made".to_string())];
    let mut ms = start + MINUTE_MS;
    while ms < midnight + DAY_MS {
        if !down.contains(&ms) {
            lines.push((ms, "coins\tCensus {}".to_string()));
        }
        ms += MINUTE_MS;
    }
    lines.push((down.start, "unit stopped\tsignal, killed TERM".to_string()));
    lines.push((down.end, "start\tpid 2 commit made".to_string()));
    let mut n = 0;
    let refused = if keeps_room {
        no_room_for(table, |ms| gone.contains(&ms))
    } else {
        BTreeSet::new()
    };
    let mut rows = Vec::new();
    for r in blows(table) {
        if r.kind == RowKind::NoSend {
            if !gone.contains(&r.ms) {
                let note = format!(
                    "note\tBounce {{ coin: Coin(0), side: {:?}, sig_ms: {}, reference: {p}, extreme: {p}, sent: Err({}) }}",
                    r.side,
                    r.ms,
                    why_of(r),
                    p = r.price
                );
                lines.push((r.ms, note));
            }
            continue;
        }
        if refused.contains(&(r.coin.as_str(), r.side == Side::Long, r.ms)) {
            if !gone.contains(&r.ms) {
                let note = format!(
                    "note\tBounce {{ coin: Coin(0), side: {:?}, sig_ms: {}, reference: {p}, extreme: {p}, sent: Err(NoRoom) }}",
                    r.side,
                    r.ms,
                    p = word(r, "ext:").unwrap_or(r.price)
                );
                lines.push((r.ms, note));
            }
            continue;
        }
        let order = n;
        n += 1;
        if order == harm.drop || gone.contains(&r.ms) {
            continue;
        }
        rows.push(r.clone());
        let blow = word(r, "ext:").unwrap_or(r.price);
        let extreme = if order == harm.spoil {
            blow + r.step.max(1)
        } else {
            blow
        };
        let reference = word(r, "ref:").unwrap_or(blow);
        // Writing into a `String` cannot fail.
        let _ = writeln!(
            sends,
            "send\t{order}\t{}\t{}\t{}000000\t{:?}\treference {reference}\textreme {extreme}\twould have been late by 0 ms",
            r.coin, r.ms, r.ms, r.side
        );
        // The least $ that gives the row's coins at its price.
        let full =
            (i128::from(coins_of(r)) * i128::from(r.price) + i128::from(E8) - 1) / i128::from(E8);
        let note = format!(
            "note\tSized {{ id: OrderId({order}), full: {full}, sent: {full}, beside_book: None, brake: Full }}"
        );
        lines.push((r.ms, note));
    }
    lines.sort_by_key(|l| l.0);
    let mut events = String::new();
    for (ms, rest) in lines {
        let _ = writeln!(events, "{ms}000000\t{rest}");
    }
    (sends, events, rows::write(&rows))
}

#[cfg(test)]
mod tests;
