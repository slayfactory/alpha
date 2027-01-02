//! Every live order of the day beside what the backtest did at the same moment: the fill and each exit, and the differences
//! counted by name (TK-1129). A comparison only: nothing is chosen by it.
//!
//! In: the bot's own lot rows (`rows-DATE.tsv`), the backtest's rows (`engine.tsv`) and the replay of the bot's core over the same
//! day (`bot.tsv`), which says how the backtest's last part was sold where the stored rows do not.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use alpha_bot::types::Side;

use crate::live::{Outcome, Verdict};
use crate::rows::{fixed, Row, RowKind};

/// Fills and exits nearer than this are at the same time: the model's flight is 4 ms, a live fill was measured at +13 ms.
pub const TIME_MS: i64 = 20;
/// Prices nearer than this, in bps of the backtest's, are the same price.
pub const PRICE_BPS: f64 = 1.0;
/// A side whose filled share of its own order is this far from the other's filled a part of it, not what the other did.
const SHARE_APART: f64 = 0.05;
/// An engine send of an exact 2 % stands up to this long after the bot's (name 7).
const NEAR_MS: i64 = 5;

/// (send ms, coin, long)
type Key = (i64, String, bool);

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub ms: i64,
    /// The mean price of the pieces, 1e-8.
    pub px: f64,
    pub coins: i64,
    /// The names of how it was sold, each once.
    pub how: BTreeSet<&'static str>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Order {
    pub sent: bool,
    /// The order's $, price by coins as the send's row has them.
    pub asked: f64,
    pub fill: Option<Part>,
    /// The take's third.
    pub third: Option<Part>,
    /// Everything else: the stop, the MACD, what a restart or the guard sold.
    pub rest: Option<Part>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    SentHereNotThere,
    ThereNotHere,
    HereNotThere,
    Part,
    Price,
    Time,
    Exit,
    OwnStop,
}

impl Kind {
    pub const ALL: [Kind; 8] = [
        Kind::SentHereNotThere,
        Kind::ThereNotHere,
        Kind::HereNotThere,
        Kind::Part,
        Kind::Price,
        Kind::Time,
        Kind::Exit,
        Kind::OwnStop,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::SentHereNotThere => "sent here, not there",
            Kind::Part => "filled in another part",
            Kind::ThereNotHere => "filled there, not here",
            Kind::HereNotThere => "filled here, not there",
            Kind::Price => "price",
            Kind::Time => "time",
            Kind::Exit => "exit kind",
            Kind::OwnStop => "own stop on the exchange for the backtest's exit",
        }
    }
}

/// The exit's name by a row's flag; `None` = the row does not say.
fn how(flags: &str) -> Option<&'static str> {
    Some(match flags.trim_end_matches(" stoodin") {
        "take" => "third",
        "limit" | "market stop" | "blend" => "stop",
        "stop" => "the resting stop",
        "own stop" | "own" => "own stop",
        "market colour" => "MACD",
        "market silence" => "silence",
        "market restart" => "restart",
        "guard" => "guard",
        _ => return None,
    })
}

fn add(part: &mut Option<Part>, r: &Row, how: &'static str) {
    let p = part.get_or_insert(Part {
        ms: r.ms,
        px: 0.0,
        coins: 0,
        how: BTreeSet::new(),
    });
    let coins = p.coins.saturating_add(r.coins);
    if coins > 0 {
        p.px += (float(r.price) - p.px) * float(r.coins) / float(coins);
    }
    p.coins = coins;
    p.ms = p.ms.min(r.ms);
    if !how.is_empty() {
        p.how.insert(how);
    }
}

#[allow(clippy::cast_precision_loss, reason = "a mean price shown to a man")]
fn float(v: i64) -> f64 {
    v as f64
}

/// The lots of the day's sends in `rows`. `said` = how the last part of a lot was sold, where its own row does not say.
fn orders(
    rows: &[Row],
    day: &std::ops::Range<i64>,
    said: &BTreeMap<Key, &'static str>,
) -> BTreeMap<Key, Order> {
    let mut lots: BTreeMap<Key, Vec<&Row>> = BTreeMap::new();
    for r in rows.iter().filter(|r| day.contains(&r.send_ms)) {
        let key = (r.send_ms, r.coin.clone(), r.side == Side::Long);
        lots.entry(key).or_default().push(r);
    }
    lots.into_iter()
        .filter(|(_, rows)| rows.iter().any(|r| r.kind == RowKind::Send))
        .map(|(key, mut rows)| {
            rows.sort_by_key(|r| r.ms);
            let last = rows.iter().rposition(|r| r.kind == RowKind::Exit);
            let mut o = Order {
                sent: true,
                ..Order::default()
            };
            for (n, r) in rows.iter().enumerate() {
                match r.kind {
                    RowKind::Send => o.asked = float(r.price) * float(r.coins),
                    RowKind::Fill => add(&mut o.fill, r, ""),
                    RowKind::Exit => {
                        let how = how(&r.flags).unwrap_or_else(|| {
                            // the engine's rows: the take's prints, then the last part
                            if Some(n) == last {
                                said.get(&key).copied().unwrap_or("stop or MACD")
                            } else {
                                "third"
                            }
                        });
                        let part = if how == "third" {
                            &mut o.third
                        } else {
                            &mut o.rest
                        };
                        add(part, r, how);
                    }
                    _ => {}
                }
            }
            (key, o)
        })
        .collect()
}

/// How the replay sold the last part of each lot.
fn last_parts(replay: &[Row]) -> BTreeMap<Key, &'static str> {
    let mut out = BTreeMap::new();
    let mut at = BTreeMap::new();
    for r in replay.iter().filter(|r| r.kind == RowKind::Exit) {
        let key = (r.send_ms, r.coin.clone(), r.side == Side::Long);
        let Some(how) = how(&r.flags).filter(|h| *h != "third") else {
            continue;
        };
        if at.get(&key).is_none_or(|&ms| r.ms >= ms) {
            at.insert(key.clone(), r.ms);
            out.insert(key, how);
        }
    }
    out
}

/// `here − there`: ms, and bps of there.
fn apart(here: &Part, there: &Part) -> (i64, f64) {
    let bps = if there.px > 0.0 {
        (here.px / there.px - 1.0) * 10_000.0
    } else {
        0.0
    };
    (here.ms - there.ms, bps)
}

/// The differences of one order, each name once.
pub fn differences(here: &Order, there: &Order) -> BTreeSet<Kind> {
    let mut out = BTreeSet::new();
    // asked before the fills: an order the backtest did not send is not «equal» for filling nowhere
    if here.sent && !there.sent && here.fill.is_none() {
        out.insert(Kind::SentHereNotThere);
        return out;
    }
    match (&here.fill, &there.fill) {
        (None, None) => return out,
        (None, Some(_)) => {
            out.insert(Kind::ThereNotHere);
            return out;
        }
        (Some(_), None) => {
            out.insert(Kind::HereNotThere);
            return out;
        }
        (Some(h), Some(t)) => {
            near(&mut out, h, t);
            let share = |p: &Part, asked: f64| (asked > 0.0).then(|| p.px * float(p.coins) / asked);
            let shares = share(h, here.asked).zip(share(t, there.asked));
            if shares.is_some_and(|(a, b)| (a - b).abs() > SHARE_APART) {
                out.insert(Kind::Part);
            }
        }
    }
    for (h, t) in [(&here.third, &there.third), (&here.rest, &there.rest)] {
        match (h, t) {
            (None, None) => {}
            (Some(h), Some(t)) => {
                near(&mut out, h, t);
                if h.how.contains("own stop") && !t.how.contains("own stop") {
                    out.insert(Kind::OwnStop);
                } else if h.how != t.how && !unnamed_fits(h, t) {
                    out.insert(Kind::Exit);
                }
            }
            (Some(h), None) if h.how.contains("own stop") => {
                out.insert(Kind::OwnStop);
            }
            _ => {
                out.insert(Kind::Exit);
            }
        }
    }
    out
}

/// The backtest's exit has no name where neither its row nor our replay says it: then it was a stop or the MACD, and only
/// those two are not told apart from it.
fn unnamed_fits(here: &Part, there: &Part) -> bool {
    there.how.contains("stop or MACD") && here.how.iter().all(|w| matches!(*w, "stop" | "MACD"))
}

fn near(out: &mut BTreeSet<Kind>, here: &Part, there: &Part) {
    let (ms, bps) = apart(here, there);
    if ms.abs() > TIME_MS {
        out.insert(Kind::Time);
    }
    if bps.abs() > PRICE_BPS {
        out.insert(Kind::Price);
    }
}

fn shown(p: Option<&Part>) -> String {
    let Some(p) = p else {
        return "-".to_string();
    };
    let how: Vec<&str> = p.how.iter().copied().collect();
    #[allow(clippy::cast_possible_truncation, reason = "a mean price of 1e-8")]
    let px = fixed(p.px.round() as i64);
    let mut s = format!("ms {} at {px}", p.ms);
    if !how.is_empty() {
        let _ = write!(s, " ({})", how.join(" + "));
    }
    s
}

/// `COIN side ms N` of a backtest order the bot did not send -> (the comparison's reason, the bot was not listening).
pub type Reasons = BTreeMap<String, (String, bool)>;

/// The reasons of the comparison beside the engine.
pub fn reasons(outcome: &Outcome) -> Reasons {
    outcome
        .items
        .iter()
        .filter(|i| i.backtest && i.live.is_none())
        .filter_map(|i| {
            let key: Vec<&str> = i.line.split(' ').take(4).collect();
            let (word, deaf) = match &i.verdict {
                Verdict::Equal => return None,
                Verdict::Deaf(w) => (w, true),
                Verdict::Named(w) | Verdict::Unexplained(w) => (w, false),
            };
            Some((key.join(" "), (word.clone(), deaf)))
        })
        .collect()
}

/// The day's live orders and the backtest's, pair by pair.
pub fn pairs(
    live: &[Row],
    engine: &[Row],
    replay: &[Row],
    day: std::ops::Range<i64>,
) -> Vec<(Key, Order, Order)> {
    let here = orders(live, &day, &BTreeMap::new());
    let mut there = orders(engine, &day, &last_parts(replay));
    let mut out = Vec::new();
    let mut alone = Vec::new();
    for (key, o) in here {
        match there.remove(&key) {
            Some(t) => out.push((key, o, t)),
            None => alone.push((key, o)),
        }
    }
    for (key, o) in alone {
        let near = there
            .keys()
            .find(|k| k.1 == key.1 && k.2 == key.2 && (k.0 - key.0).abs() <= NEAR_MS)
            .cloned();
        let t = near.and_then(|k| there.remove(&k)).unwrap_or_default();
        out.push((key, o, t));
    }
    out.extend(there.into_iter().map(|(key, t)| (key, Order::default(), t)));
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// The section of `live.txt`.
/// Every order the bot sent, and every order the backtest filled that the bot did not send.
pub fn text(
    live: &[Row],
    engine: &[Row],
    replay: &[Row],
    day: std::ops::Range<i64>,
    why: &Reasons,
) -> String {
    let mut all = pairs(live, engine, replay, day);
    all.retain(|(_, here, there)| here.sent || there.fill.is_some());
    let mut s = String::from("== live orders beside the backtest\n");
    let _ = writeln!(
        s,
        "same time = within {TIME_MS} ms, same price = within {PRICE_BPS} bps; apart = here minus the backtest"
    );
    let mut count: BTreeMap<Kind, usize> = BTreeMap::new();
    let (mut equal, mut deaf) = (0, 0);
    for (key, here, there) in &all {
        let kinds = differences(here, there);
        equal += usize::from(kinds.is_empty());
        let names: Vec<&str> = kinds.iter().map(|k| k.name()).collect();
        let side = if key.2 { "long" } else { "short" };
        let reason = (!here.sent)
            .then(|| why.get(&format!("{} {side} ms {}", key.1, key.0)))
            .flatten();
        deaf += usize::from(reason.is_some_and(|r| r.1));
        let _ = writeln!(
            s,
            "  {} {side} send ms {}: sent here {}{}, there {}; {}",
            key.1,
            key.0,
            if here.sent { "yes" } else { "no" },
            reason.map_or_else(String::new, |r| format!(" ({})", r.0)),
            if there.sent { "yes" } else { "no" },
            if names.is_empty() {
                "equal".to_string()
            } else {
                names.join(", ")
            }
        );
        for (name, h, t) in [
            ("fill", &here.fill, &there.fill),
            ("third", &here.third, &there.third),
            ("rest", &here.rest, &there.rest),
        ] {
            if h.is_none() && t.is_none() {
                continue;
            }
            let _ = write!(
                s,
                "    {name}: here {} | backtest {}",
                shown(h.as_ref()),
                shown(t.as_ref())
            );
            if let Some((h, t)) = h.as_ref().zip(t.as_ref()) {
                let (ms, bps) = apart(h, t);
                let _ = write!(s, " | apart {ms:+} ms, {bps:+.1} bps");
            }
            s.push('\n');
        }
        for k in kinds {
            *count.entry(k).or_default() += 1;
        }
    }
    let _ = write!(s, "orders {}, equal {equal}", all.len());
    for k in Kind::ALL {
        let _ = write!(s, "; {}: {}", k.name(), count.get(&k).copied().unwrap_or(0));
    }
    let _ = writeln!(
        s,
        " (orders with the difference; one may have several); not sent while the bot was not listening: {deaf}"
    );
    s
}

#[cfg(test)]
mod tests;
