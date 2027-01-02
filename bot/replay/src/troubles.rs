//! The coins that misbehaved in a record of the bot (TK-1129, `first-day.md`): coin, what, how often, what repairs it. It reads
//! `events-`, `rows-`, `dummies-`, `trigger-dummies-` and `own-stops-` files and, for the names the requests cannot carry, the
//! program's own output. A coin given by its index is named by the day's `ticks-` file, which is written in that order.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use anyhow::{Context, Result};

use crate::rows::{self, RowKind};

/// A file of the record: its name without the folder, its text.
pub type File = (String, String);

/// (coin, what) -> (how often, what repairs it)
type Found = BTreeMap<(String, String), (usize, &'static str)>;

const LOOK: &str = "not known yet: read the lines of the record about it";

/// An alarm's kind (`Mode`, `Unguarded`, ..) -> (what happened, what repairs it)
fn alarm(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "Mode" => (
            "refused for its margin or leverage: no entry",
            "set it 10x cross (`alpha-bot-live prepare`, bot stopped); a coin whose maximum is under 10x stays untraded",
        ),
        "Unguarded" => (
            "the exchange would not take its resting stop",
            "read the code beside it; until then the lot has the bot's own exits only",
        ),
        "Uncounted" => (
            "the exchange would not take the countdown of its resting entry",
            "leave the coin out until the exchange takes it",
        ),
        "Leftover" => (
            "held at a start and not the bot's to keep",
            "the start sells it; look at the account",
        ),
        "Foreign" => ("an order or fill the bot did not make", "look at the account"),
        "DummyFilled" | "DummiesOff" | "DummyStuck" => {
            ("a dummy went wrong", "dummies stay off until a person starts the program")
        }
        _ => ("alarm", LOOK),
    }
}

fn add(found: &mut Found, coin: &str, what: String, repair: &'static str) {
    let e = found.entry((coin.to_string(), what)).or_insert((0, repair));
    e.0 += 1;
}

/// `..-2027-01-01.tsv` -> `2027-01-01`.
fn date(name: &str) -> &str {
    let stem = name.rsplit_once('.').map_or(name, |s| s.0);
    stem.get(stem.len().saturating_sub(10)..)
        .unwrap_or_default()
}

fn events(found: &mut Found, text: &str, names: &[&str]) {
    for line in text.lines() {
        let mut words = line.split('\t').skip(1);
        let kind = words.next().unwrap_or_default();
        let rest = words.next().unwrap_or_default();
        match kind {
            "alarm" => {
                let Some((_, n)) = rest.split_once("Coin(") else {
                    continue;
                };
                let n: Option<usize> = n.split(')').next().and_then(|n| n.parse().ok());
                let Some(n) = n else { continue };
                let coin = names
                    .get(n)
                    .map_or_else(|| format!("coin #{n}"), |c| (*c).to_string());
                let (what, repair) = alarm(rest.split('(').next().unwrap_or_default());
                add(found, &coin, what.to_string(), repair);
            }
            "hole" => {
                let coin = rest.split(' ').next().unwrap_or_default();
                add(
                    found,
                    coin,
                    "prints lost: blind on it for the warm-up".to_string(),
                    "two connections are run already; more of them or a nearer address",
                );
            }
            "blind" => add(
                found,
                rest,
                "a blow not sent: blind on the coin".to_string(),
                "the same as the lost prints",
            ),
            _ => {}
        }
    }
}

fn lot_rows(found: &mut Found, text: &str) -> Result<()> {
    for r in rows::read(text)? {
        let (what, repair) = match r.kind {
            RowKind::Refused => (
                format!("the exchange refused an order, code {}", r.flags),
                "the code's line of `wire.md`; a code of the coin alone leaves the coin out",
            ),
            RowKind::Held => (
                format!("an order held back by the program: {}", r.flags),
                LOOK,
            ),
            _ => continue,
        };
        add(found, &r.coin, what, repair);
    }
    Ok(())
}

/// A table with a head line: the columns named, of each line.
fn columns<'a, const N: usize>(text: &'a str, names: [&str; N]) -> Result<Vec<[&'a str; N]>> {
    let mut lines = text.lines();
    let Some(head) = lines.next() else {
        return Ok(Vec::new());
    };
    let head: Vec<&str> = head.split('\t').collect();
    let mut at = [0; N];
    for (slot, name) in at.iter_mut().zip(names) {
        *slot = head
            .iter()
            .position(|h| *h == name)
            .with_context(|| format!("no column {name}"))?;
    }
    Ok(lines
        .map(|l| {
            let cells: Vec<&str> = l.split('\t').collect();
            at.map(|k| cells.get(k).copied().unwrap_or_default())
        })
        .collect())
}

/// A dummy order the exchange did not answer, or refused for anything but «would trigger at once».
fn dummies(found: &mut Found, text: &str) -> Result<()> {
    for [coin, status, code] in columns(text, ["coin", "status", "code"])? {
        if status == "unanswered" || (status == "refused" && code != "-2021") {
            add(
                found,
                coin,
                format!("a dummy order {status}, code {code}"),
                "nothing for money; a code of the coin alone leaves it out of the dummies",
            );
        }
    }
    Ok(())
}

fn own_stops(found: &mut Found, text: &str) -> Result<()> {
    for [coin, status, code] in columns(text, ["coin", "status", "code"])? {
        if !matches!(code, "" | "0") {
            add(
                found,
                coin,
                format!("its own stop not taken: {status}, code {code}"),
                "the bot's own exits hold the lot; a code of the coin alone turns the own stop off for it",
            );
        }
    }
    Ok(())
}

/// The names `wire:` says the requests cannot carry.
fn unnamed(found: &mut Found, log: &str) {
    for line in log.lines().filter(|l| l.starts_with("wire: NOT TRADED")) {
        let names = line.rsplit_once(": ").map_or("", |s| s.1);
        for coin in names.split_whitespace() {
            found.insert(
                (
                    coin.to_string(),
                    "not traded: the requests cannot carry its name".to_string(),
                ),
                (
                    1,
                    "a change of code: the name percent-encoded in the requests",
                ),
            );
        }
    }
}

/// The table of the record's files; `log` = the program's output, where it is kept.
pub fn table(files: &[File], log: &str) -> Result<String> {
    let mut ticks: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (name, text) in files.iter().filter(|f| f.0.starts_with("ticks-")) {
        let coins = text.lines().filter_map(|l| l.split('\t').next());
        ticks.insert(date(name), coins.collect());
    }
    let mut found = Found::new();
    for (name, text) in files {
        if name.starts_with("events-") {
            // a day with no tick file of its own is named by the one before it
            let names = ticks.range(..=date(name)).next_back();
            events(&mut found, text, names.map_or(&[][..], |n| n.1.as_slice()));
        } else if name.starts_with("rows-") {
            lot_rows(&mut found, text).with_context(|| name.clone())?;
        } else if name.starts_with("dummies-") || name.starts_with("trigger-dummies-") {
            dummies(&mut found, text).with_context(|| name.clone())?;
        } else if name.starts_with("own-stops-") {
            own_stops(&mut found, text).with_context(|| name.clone())?;
        }
    }
    unnamed(&mut found, log);
    let mut out = String::from("coin\twhat\thow_often\twhat_repairs_it\n");
    for ((coin, what), (n, repair)) in found {
        let _ = writeln!(out, "{coin}\t{what}\t{n}\t{repair}");
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
