//! Step (a) of the ladder (`launch.md` section 5): the dry run's record (`bot/live`) beside a backtest's sends of the same day. A send is
//! coin, side, price (the blow's extreme, the order's price) and the exchange's stamp of the bounce print. [`made`] writes a record from a
//! table of rows, to try the reader on.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use alpha_bot::types::Side;
use anyhow::{Context, Result};

use crate::rows::{fixed, Row, RowKind};

/// The bars a coin needs after a start of the program or lost prints.
const WARM_MS: i64 = 1_040_000;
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
}

/// A blow the live core saw and did not send. The log names no coin here: side, stamp and price name it.
#[derive(Debug)]
struct Kept {
    side: Side,
    ms: i64,
    price: i64,
    why: String,
}

#[derive(Debug, Default)]
pub struct Record {
    pub sends: Vec<Sent>,
    kept: Vec<Kept>,
    /// The times the program ran, ms.
    up: Vec<(i64, i64)>,
    starts: Vec<i64>,
    /// (coin, when it was written)
    holes: Vec<(String, i64)>,
    /// What held a blind coin, by (coin, stamp of the blow).
    blind: HashMap<(String, i64), String>,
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
    rest.split([',', ' ', '}', '\t']).next()
}

fn number(line: &str, name: &str) -> Result<i64> {
    after(line, name)
        .with_context(|| format!("no {name}in: {line}"))?
        .parse()
        .with_context(|| line.to_string())
}

impl Record {
    /// `sends` = the texts of `sends-DATE.tsv`; `events` = those of `events-*.log`, the day before's too where there is one.
    pub fn read(sends: &[String], events: &[String]) -> Result<Record> {
        let mut r = Record::default();
        for line in sends.iter().flat_map(|t| t.lines()) {
            let c: Vec<&str> = line.split('\t').collect();
            let ["send", _, coin, ms, _, side, _, extreme, ..] = c[..] else {
                continue;
            };
            r.sends.push(Sent {
                coin: coin.to_string(),
                side: side_of(side)?,
                ms: ms.parse()?,
                price: number(extreme, "extreme ")?,
            });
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
        let mut run: Option<(i64, i64)> = None;
        for (ms, rest) in lines {
            let mut words = rest.split('\t');
            let kind = words.next().unwrap_or_default();
            if run.is_some_and(|(_, last)| kind == "start" || ms - last > QUIET_MS) {
                r.up.extend(run.take());
            }
            if kind == "unit stopped" {
                r.up.extend(run.take().map(|(from, _)| (from, ms)));
                continue;
            }
            run = Some((run.map_or(ms, |x| x.0), ms));
            match kind {
                "start" => r.starts.push(ms),
                "hole" => {
                    let coin = words.next().context("a hole with no coin")?;
                    r.holes.push((coin.to_string(), ms));
                }
                "blind" => {
                    let coin = words.next().context("blind with no coin")?;
                    let at = number(words.next().unwrap_or_default(), "sig_ms ")?;
                    let why = words.next().unwrap_or_default().to_string();
                    r.blind.insert((coin.to_string(), at), why);
                }
                "note" if rest.contains("Bounce {") => {
                    let Some(why) = after(rest, "sent: Err(") else {
                        continue;
                    };
                    r.kept.push(Kept {
                        side: side_of(after(rest, "side: ").unwrap_or_default())?,
                        ms: number(rest, "sig_ms: ")?,
                        price: number(rest, "extreme: ")?,
                        why: why.trim_end_matches(')').to_string(),
                    });
                }
                _ => {}
            }
        }
        // The last run goes on for one more line's time.
        r.up.extend(run.map(|(from, last)| (from, last + MINUTE_MS)));
        Ok(r)
    }

    /// Why the program could not have sent `s`: its own refusal, or it was not listening. `(true, _)` = not listening.
    fn why(&self, s: &Sent, near: i64) -> Option<(bool, String)> {
        let kept = self
            .kept
            .iter()
            .find(|k| k.side == s.side && k.ms == s.ms && (k.price - s.price).abs() < near);
        if let Some(k) = kept {
            return Some(if k.why == "Blind" {
                let held = self.blind.get(&(s.coin.clone(), s.ms));
                (true, format!("blind {}", held.map_or("?", String::as_str)))
            } else {
                (false, format!("the live core refused: {}", k.why))
            });
        }
        if !self.up.iter().any(|&(a, b)| (a..=b).contains(&s.ms)) {
            return Some((true, "down".to_string()));
        }
        if self
            .starts
            .iter()
            .any(|&t| (t..t + WARM_MS).contains(&s.ms))
        {
            return Some((true, "warm-up after a start".to_string()));
        }
        let holed = self
            .holes
            .iter()
            .any(|(coin, t)| *coin == s.coin && (t - BEFORE_HOLE_MS..t + WARM_MS).contains(&s.ms));
        holed.then(|| (true, "lost prints of the coin".to_string()))
    }

    /// (minutes the program ran within the day, starts within it)
    pub fn ran(&self, day: i64) -> (i64, usize) {
        let day = day * DAY_MS..(day + 1) * DAY_MS;
        let ms: i64 = self
            .up
            .iter()
            .map(|&(a, b)| (b.min(day.end) - a.max(day.start)).max(0))
            .sum();
        let starts = self.starts.iter().filter(|t| day.contains(t)).count();
        (ms / MINUTE_MS, starts)
    }
}

/// The live sends beside one backtest's.
#[derive(Debug, Default)]
pub struct Outcome {
    pub backtest: usize,
    pub live: usize,
    pub equal: usize,
    /// reason -> lines
    pub named: BTreeMap<String, Vec<String>>,
    pub deaf: BTreeMap<String, Vec<String>>,
    pub unexplained: Vec<String>,
}

fn total(by: &BTreeMap<String, Vec<String>>) -> usize {
    by.values().map(Vec::len).sum()
}

fn reasons(by: &BTreeMap<String, Vec<String>>) -> String {
    let each: Vec<String> = by.iter().map(|(k, v)| format!("{k}={}", v.len())).collect();
    if each.is_empty() {
        "-".to_string()
    } else {
        each.join("; ")
    }
}

fn show(coin: &str, side: Side, ms: i64, price: i64) -> String {
    let side = if side == Side::Long { "long" } else { "short" };
    format!("{coin} {side} ms {ms} price {}", fixed(price))
}

pub const COUNT_HEAD: &str =
    "date\tagainst\tbacktest_sends\tlive_sends\tequal\tnamed\tnamed_by_reason\tunexplained\tnot_listening\tnot_listening_by_reason";

impl Outcome {
    pub fn text(&self, against: &str) -> String {
        let mut s = format!(
            "== live vs {against}\nbacktest sends {}, live sends {}, equal {}\n",
            self.backtest, self.live, self.equal
        );
        for (head, by) in [("named", &self.named), ("not listening", &self.deaf)] {
            let _ = writeln!(s, "{head}: {}", total(by));
            for (why, lines) in by {
                let _ = writeln!(s, "  {why}: {}", lines.len());
                for l in lines {
                    let _ = writeln!(s, "    {l}");
                }
            }
        }
        let _ = writeln!(s, "unexplained: {}", self.unexplained.len());
        for l in &self.unexplained {
            let _ = writeln!(s, "  {l}");
        }
        s
    }

    pub fn count(&self, date: &str, against: &str) -> String {
        format!(
            "{date}\t{against}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.backtest,
            self.live,
            self.equal,
            total(&self.named),
            reasons(&self.named),
            self.unexplained.len(),
            total(&self.deaf),
            reasons(&self.deaf)
        )
    }
}

/// The sends of `table` (the engine's or our replay's) beside the record's. `ours` = our replay of the same day where `table` is the
/// engine's: it says what the engine alone does (names 3, 5, 6, 7 and 10 of `rows.rs`).
pub fn compare(table: &[Row], ours: Option<&[Row]>, record: &Record) -> Outcome {
    let mut left: Vec<Option<&Sent>> = record.sends.iter().map(Some).collect();
    let sends: Vec<&Row> = table.iter().filter(|r| r.kind == RowKind::Send).collect();
    let mut out = Outcome {
        backtest: sends.len(),
        live: record.sends.len(),
        ..Outcome::default()
    };
    let near = |r: &Row| (r.step / 2).max(1);
    let same = |r: &Row, s: &Sent| r.coin == s.coin && r.side == s.side;
    let mut alone = Vec::new();
    for r in sends {
        let found = left
            .iter_mut()
            .find(|s| s.is_some_and(|s| same(r, s) && s.ms == r.ms));
        let Some(s) = found.and_then(Option::take) else {
            alone.push(r);
            continue;
        };
        if (s.price - r.price).abs() < near(r) {
            out.equal += 1;
        } else {
            out.unexplained.push(format!(
                "price: backtest {} | live price {}",
                show(&r.coin, r.side, r.ms, r.price),
                fixed(s.price)
            ));
        }
    }
    let engine_name = |r: &Row| {
        if r.coin == "LYNUSDT" || r.coin == "BABYUSDT" {
            return Some("engine: LYN / BABY (6)");
        }
        if r.attempt > 1 {
            return Some("engine: a second send (10)");
        }
        ours?
            .iter()
            .filter(|o| o.kind == RowKind::NoSend && o.coin == r.coin && o.side == r.side)
            .filter(|o| o.send_ms == r.send_ms)
            .find_map(|o| {
                if o.has("noroom") {
                    Some("engine: no room at the send (3)")
                } else {
                    o.has("NotTraded")
                        .then_some("engine: no whole day before (5)")
                }
            })
    };
    for r in alone {
        // The bot sends an exact 2 % that the engine's `f64` takes a print later (7).
        let border = ours.and_then(|ours| {
            let ms = ours
                .iter()
                .find(|o| {
                    o.kind == RowKind::Send
                        && o.coin == r.coin
                        && o.side == r.side
                        && o.has("on2")
                        && (0..=5).contains(&(r.ms - o.ms))
                })?
                .ms;
            left.iter_mut()
                .find(|s| s.is_some_and(|s| same(r, s) && s.ms == ms))
                .and_then(Option::take)
        });
        let line = show(&r.coin, r.side, r.ms, r.price);
        if border.is_some() {
            let by = out.named.entry("engine: exactly 2 % (7)".to_string());
            by.or_default().push(line);
            continue;
        }
        let sent = Sent {
            coin: r.coin.clone(),
            side: r.side,
            ms: r.ms,
            price: r.price,
        };
        let why = record
            .why(&sent, near(r))
            .or_else(|| engine_name(r).map(|n| (false, n.to_string())));
        match why {
            Some((true, why)) => out.deaf.entry(why).or_default().push(line),
            Some((false, why)) => out.named.entry(why).or_default().push(line),
            None => out.unexplained.push(format!("only the backtest: {line}")),
        }
    }
    for s in left.into_iter().flatten() {
        let line = show(&s.coin, s.side, s.ms, s.price);
        // The backtest's own reason for not sending, to read the line by.
        let said = table
            .iter()
            .find(|r| {
                r.kind == RowKind::NoSend && r.coin == s.coin && r.side == s.side && r.ms == s.ms
            })
            .map_or_else(String::new, |r| {
                format!(" (backtest did not send: {})", r.flags)
            });
        out.unexplained.push(format!("only live: {line}{said}"));
    }
    out
}

/// What is wrong with a made record: the n-th send left out, the n-th price moved, the program down for an hour of the day.
#[derive(Clone, Copy, Debug)]
pub struct Harm {
    pub drop: usize,
    pub spoil: usize,
    pub hour: i64,
}

/// `(sends-DATE.tsv, events-DATE.log)` of a record that heard the table's day whole, but for the harm.
pub fn made(table: &[Row], day: i64, harm: Harm) -> (String, String) {
    let midnight = day * DAY_MS;
    let down = midnight + harm.hour * 3_600_000..midnight + (harm.hour + 1) * 3_600_000;
    let mut sends =
        "kind\torder\tcoin\tt_ms\theard_ns\tconn\tpx_e8\tqty_e8\ttrade_id\ttaker_buy\n".to_string();
    let rows = table.iter().filter(|r| r.kind == RowKind::Send);
    for (n, r) in rows.enumerate() {
        if n == harm.drop || down.contains(&r.ms) {
            continue;
        }
        let price = if n == harm.spoil {
            r.price + r.step.max(1)
        } else {
            r.price
        };
        // Writing into a `String` cannot fail.
        let _ = writeln!(
            sends,
            "send\t{n}\t{}\t{}\t{}000000\t{:?}\treference {price}\textreme {price}\twould have been late by 0 ms",
            r.coin, r.ms, r.ms, r.side
        );
    }
    let start = midnight - 2_000_000;
    let mut lines = vec![(start, "start\tpid 1")];
    let mut ms = start + MINUTE_MS;
    while ms < midnight + DAY_MS {
        if !down.contains(&ms) {
            lines.push((ms, "coins\tCensus {}"));
        }
        ms += MINUTE_MS;
    }
    lines.push((down.start, "unit stopped\tsignal, killed TERM"));
    lines.push((down.end, "start\tpid 2"));
    lines.sort_by_key(|l| l.0);
    let mut events = String::new();
    for (ms, rest) in lines {
        let _ = writeln!(events, "{ms}000000\t{rest}");
    }
    (sends, events)
}

#[cfg(test)]
mod tests;
