//! Step (a) of the ladder (`launch.md` section 5): the dry run's record (`bot/live`) beside a backtest of the same day. A send is coin,
//! side, price (the blow's extreme, the order's price) and the exchange's stamp of the bounce print. **The record's word never explains
//! by itself**: a difference is named only by a reason this reader finds in the rows or the store; all else is unexplained. [`made`]
//! writes a record from a table of rows, to try the reader on.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use alpha_bot::coin::listed;
use alpha_bot::types::{Side, E8};
use anyhow::{Context, Result};

use crate::rows::{self, coins_of, held_usd, usd, word, Row, RowKind, Tape, ROOM};

/// The bars a coin needs after a start of the program, lost prints or a silence.
const WARM_MS: i64 = 1_040_000;
/// The 240 minutes of a still coin, and the running one.
const STILL_MS: i64 = 241 * MINUTE_MS;
/// The live log has a line a minute; a longer quiet is a program that does nothing.
const QUIET_MS: i64 = 180_000;
/// A hole is written 2 s after it is found; the lost prints are older.
const BEFORE_HOLE_MS: i64 = 10_000;
const MINUTE_MS: i64 = 60_000;
const DAY_MS: i64 = 86_400_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    pub coin: String,
    pub side: Side,
    pub ms: i64,
    pub price: i64,
    pub order: u32,
    /// The order's $ at the size of 8.1, and what was sent where a book cut it: from the core's `Sized` line.
    pub full: Option<i64>,
    pub cut_to: Option<i64>,
}

/// A blow the live core saw and did not send. The log names no coin here: side, stamp and price name it.
#[derive(Clone, Debug)]
pub struct Kept {
    pub side: Side,
    pub ms: i64,
    pub price: i64,
    pub why: String,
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
    /// (coin, when it was written)
    holes: Vec<(String, i64)>,
    /// Between two counts of which the second holds more silences.
    silences: Vec<(i64, i64)>,
    /// Counts with no coin open and none held by the 240 minutes: (when).
    shut: Vec<i64>,
    /// Counts with coins held by the 240 minutes: (when).
    still: Vec<i64>,
}

fn side_of(word: &str) -> Result<Side> {
    match word {
        "Long" => Ok(Side::Long),
        "Short" => Ok(Side::Short),
        other => anyhow::bail!("side {other}"),
    }
}

/// The value after `name` in a `Note` or a column, up to the next comma, space or brace.
fn after<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let rest = line.split_once(name)?.1;
    rest.split([',', ' ', '}', ')', '\t']).next()
}

fn number(line: &str, name: &str) -> Result<i64> {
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
            let Some((ns, rest)) = line.split_once('\t') else {
                continue;
            };
            let ns: i64 = ns.parse().with_context(|| line.to_string())?;
            lines.push((ns / 1_000_000, rest));
        }
        lines.sort_by_key(|l| l.0);
        // order id -> (full, sent where cut): the ids start again with each start, so they are read in the order of time.
        let mut sizes: BTreeMap<u32, Vec<(i64, i64, Option<i64>)>> = BTreeMap::new();
        let mut run: Option<(i64, i64)> = None;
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
                }
                "hole" => {
                    let coin = words.next().context("a hole with no coin")?;
                    r.holes.push((coin.to_string(), ms));
                }
                "coins" => r.census(ms, rest, &mut counted),
                "note" if rest.contains("Sized {") => {
                    let id = u32::try_from(number(rest, "OrderId(")?)?;
                    let cut = after(rest, "beside_book: ").is_some_and(|b| b != "None");
                    let sent = cut.then(|| number(rest, "sent: ")).transpose()?;
                    sizes
                        .entry(id)
                        .or_default()
                        .push((ms, number(rest, "full: ")?, sent));
                }
                "note" if rest.contains("Bounce {") => {
                    let Some(why) = after(rest, "sent: Err(") else {
                        continue;
                    };
                    r.kept.push(Kept {
                        side: side_of(after(rest, "side: ").unwrap_or_default())?,
                        ms: number(rest, "sig_ms: ")?,
                        price: number(rest, "extreme: ")?,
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
            let ["send", order, coin, ms, at_ns, side, _, extreme, ..] = c[..] else {
                continue;
            };
            let order = order.parse()?;
            let at = at_ns.parse::<i64>()? / 1_000_000;
            let size = sizes
                .get(&order)
                .and_then(|s| s.iter().min_by_key(|x| (x.0 - at).abs()));
            r.sends.push(Sent {
                coin: coin.to_string(),
                side: side_of(side)?,
                ms: ms.parse()?,
                price: number(extreme, "extreme ")?,
                order,
                full: size.map(|x| x.1),
                cut_to: size.and_then(|x| x.2),
            });
        }
        Ok(r)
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
        let minutes = get("minutes: ").unwrap_or(0);
        if minutes > 0 {
            self.still.push(ms);
        }
        if get("coins: ").is_some_and(|c| c > 0) && get("open: ") == Some(0) && minutes == 0 {
            self.shut.push(ms);
        }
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
        let mut holes = self.holes.iter().filter(|h| h.0 == coin);
        if let Some(&(_, t)) = holes.find(|h| (h.1 - BEFORE_HOLE_MS..h.1 + WARM_MS).contains(&ms)) {
            return Some(("lost prints of the coin", ms >= t));
        }
        if self
            .silences
            .iter()
            .any(|&(a, b)| (a..b + WARM_MS).contains(&ms))
        {
            return Some(("silence", false));
        }
        self.shut
            .iter()
            .any(|&t| (t - MINUTE_MS..=t).contains(&ms))
            .then_some(("no coin open", false))
    }

    /// A long on a coin off the list within 241 minutes of a start, at a time the record says coins are held by that clock.
    fn still_held(&self, r: &Row) -> bool {
        r.side == Side::Long
            && !listed(r.step, r.price)
            && self
                .starts
                .iter()
                .rev()
                .find(|s| s.0 <= r.ms)
                .is_some_and(|s| r.ms < s.0 + STILL_MS)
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
}

impl<'a> Reader<'a> {
    fn new(record: &'a Record, ours: &'a [Row], tape: &'a mut dyn Tape) -> Self {
        Reader {
            record,
            ours,
            tape,
            taken: vec![false; record.sends.len()],
            said: vec![false; record.kept.len()],
        }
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
                && (k.price - r.price).abs() < near(r)
        })?;
        if let Some(t) = self.said.get_mut(found.0) {
            *t = true;
        }
        Some(found.1)
    }

    /// The lots that took room in the live program: its own rows where it writes them, else our replay's of the sends it made.
    fn held_live(&self, at: i64) -> i64 {
        if !self.record.rows.is_empty() {
            return held_usd(&self.record.rows, at, |_| true);
        }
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

    /// The reason of the live core's word, found in the rows or the store; `r` = the backtest's send it kept back.
    fn proven(&mut self, why: &str, r: &Row) -> Option<&'static str> {
        match why {
            "NoRoom" => {
                let asked = usd(r.price, coins_of(r));
                (self.held_live(r.ms).saturating_add(asked) > ROOM).then_some("no room (counted)")
            }
            // The live core never trades it (В-175), the replay's core does.
            "NotCrypto" => (r.coin == "LYNUSDT").then_some("live never trades LYNUSDT"),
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
            let verdict = if (s.price - r.price).abs() >= near(r) {
                Verdict::Unexplained("price differs".to_string())
            } else if let Some((why, true)) = deaf {
                Verdict::Unexplained(format!("sent while the record says: {why}"))
            } else if size_differs(r, s, against) {
                let other = word(r, "exact:").filter(|_| engine);
                if engine && self.border(r) {
                    Verdict::Named("engine: exactly 2 % or 5 % (7)".to_string())
                } else if other.is_some_and(|x| !size_differs(r, s, x)) {
                    Verdict::Named("engine: its size from a rounded blow (13)".to_string())
                } else {
                    Verdict::Unexplained("size differs".to_string())
                }
            } else {
                Verdict::Equal
            };
            out.add(r.ms, line, verdict, Some(n), true);
            return;
        }
        let deaf = self.record.deaf(&r.coin, r.ms, self.tape);
        let kept = self.word_of(r);
        if let Some((why, _)) = deaf {
            out.add(r.ms, line, Verdict::Deaf(why.to_string()), None, true);
            return;
        }
        let proven = kept.and_then(|k| self.proven(&k.why, r));
        let verdict = if let Some(why) = proven {
            Verdict::Named(why.to_string())
        } else if let Some(why) = engine.then(|| self.engine_alone(r)).flatten() {
            Verdict::Named(why.to_string())
        } else if self.record.still_held(r) {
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
            None if self.record.still_held(r) => Verdict::Deaf("240 minutes".to_string()),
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
            let line = show(&s.coin, s.side, s.ms, s.price);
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
pub fn compare_replay(ours: &[Row], record: &Record, day: i64, tape: &mut dyn Tape) -> Outcome {
    let mut reader = Reader::new(record, ours, tape);
    let mut out = Outcome::default();
    for r in blows(ours) {
        if r.kind == RowKind::Send {
            reader.one_send(r, &mut out, false);
        } else {
            reader.one_refusal(r, &mut out);
        }
    }
    reader.only_live(&mut out, false);
    let today = day * DAY_MS..(day + 1) * DAY_MS;
    for (n, k) in record.kept.iter().enumerate() {
        if reader.said.get(n).copied().unwrap_or(true) || !today.contains(&k.ms) {
            continue;
        }
        let line = format!(
            "{} (the live core's: {})",
            show("?", k.side, k.ms, k.price),
            k.why
        );
        let verdict = match record.deaf("", k.ms, reader.tape) {
            Some((why, _)) => Verdict::Deaf(why.to_string()),
            None => Verdict::Unexplained("a blow our replay did not see".to_string()),
        };
        out.add(k.ms, line, verdict, None, false);
    }
    out
}

/// Live beside the engine's sends. `ours` = our replay of the same day: it says what the engine alone does.
pub fn compare_engine(
    engine: &[Row],
    ours: &[Row],
    record: &Record,
    tape: &mut dyn Tape,
) -> Outcome {
    let mut reader = Reader::new(record, ours, tape);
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

pub const COUNT_HEAD: &str = "date\tbuild\tbacktest_sends\tlive_sends\tequal\tnamed\tnot_listening\tunexplained_engine\tunexplained_replay\tcounted\tnamed_by_reason\tnot_listening_by_reason";

/// The sends step (a) asks for.
pub const WANTED: usize = 100;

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

/// The lines of one day, one a build. A live send counts toward the 100 with a pair or a name beside the engine and nothing
/// unexplained beside our replay.
pub fn count_lines(date: &str, record: &Record, engine: &Outcome, replay: &Outcome) -> Vec<String> {
    let builds: BTreeSet<&str> = engine
        .items
        .iter()
        .chain(&replay.items)
        .map(|i| record.build(i.ms))
        .chain(record.starts.iter().map(|s| s.1.as_str()))
        .collect();
    let bad: BTreeSet<usize> = replay
        .items
        .iter()
        .filter(|i| matches!(i.verdict, Verdict::Unexplained(_)))
        .filter_map(|i| i.live)
        .collect();
    builds
        .iter()
        .map(|&build| {
            let mine: Vec<&Item> = engine
                .items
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
            let deaf = mine.iter().filter_map(|i| match &i.verdict {
                Verdict::Deaf(w) => Some(w),
                _ => None,
            });
            let unexplained = |o: &Outcome| {
                o.items
                    .iter()
                    .filter(|i| record.build(i.ms) == build)
                    .filter(|i| matches!(i.verdict, Verdict::Unexplained(_)))
                    .count()
            };
            let counted = mine
                .iter()
                .filter(|i| matches!(i.verdict, Verdict::Equal | Verdict::Named(_)))
                .filter(|i| i.live.is_some_and(|n| !bad.contains(&n)))
                .count();
            format!(
                "{date}\t{build}\t{sends}\t{live}\t{equal}\t{}\t{}\t{}\t{}\t{counted}\t{}\t{}",
                named.clone().count(),
                deaf.clone().count(),
                unexplained(engine),
                unexplained(replay),
                reasons(named),
                reasons(deaf)
            )
        })
        .collect()
}

/// The running total with the lines of `date` put in the place of its old ones.
pub fn with_day(old: &str, date: &str, lines: Vec<String>) -> String {
    let mut kept: Vec<String> = old
        .lines()
        .skip(1)
        .filter(|l| l.split('\t').next() != Some(date))
        .map(str::to_string)
        .collect();
    kept.extend(lines);
    kept.sort();
    format!("{COUNT_HEAD}\n{}\n", kept.join("\n"))
}

/// What the running total says: the sends that count toward [`WANTED`], what is left, and whether anything is unexplained.
pub fn total(text: &str) -> Result<String> {
    let mut lines = text.lines();
    anyhow::ensure!(lines.next() == Some(COUNT_HEAD), "not a running total");
    let mut builds: BTreeMap<&str, [usize; 4]> = BTreeMap::new();
    for line in lines.filter(|l| !l.is_empty()) {
        let c: Vec<&str> = line.split('\t').collect();
        let [_, build, _, live, _, _, _, engine, replay, counted, _, _] = c[..] else {
            anyhow::bail!("bad line of the total: {line}");
        };
        let sum = builds.entry(build).or_default();
        for (s, v) in sum.iter_mut().zip([live, counted, engine, replay]) {
            *s += v.parse::<usize>()?;
        }
    }
    let mut s =
        String::from("build\tlive_sends\tcounted\tunexplained_engine\tunexplained_replay\n");
    let mut all = [0usize; 4];
    for (build, sum) in &builds {
        let [live, counted, engine, replay] = sum;
        let _ = writeln!(s, "{build}\t{live}\t{counted}\t{engine}\t{replay}");
        all.iter_mut().zip(sum).for_each(|(a, v)| *a += v);
    }
    let [live, counted, engine, replay] = all;
    let _ = writeln!(
        s,
        "live sends {live}; count toward {WANTED}: {counted}; left: {}",
        WANTED.saturating_sub(counted)
    );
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

/// `(sends-DATE.tsv, events-DATE.log)` of a record that heard our replay's day whole, but for the harm: its sends with their
/// sizes and its refusals, none within the hour down or the warm-up after it.
pub fn made(table: &[Row], day: i64, harm: Harm) -> (String, String) {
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
        let order = n;
        n += 1;
        if order == harm.drop || gone.contains(&r.ms) {
            continue;
        }
        let price = if order == harm.spoil {
            r.price + r.step.max(1)
        } else {
            r.price
        };
        // Writing into a `String` cannot fail.
        let _ = writeln!(
            sends,
            "send\t{order}\t{}\t{}\t{}000000\t{:?}\treference {price}\textreme {price}\twould have been late by 0 ms",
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
    (sends, events)
}

#[cfg(test)]
mod tests;
