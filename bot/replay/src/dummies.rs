//! The exchange's wait between receipt and match, by the day's dummies and beside them its real orders (TK-1129,
//! `kb/task/TK-1129/dummies.md`).
//!
//! In: `dummies-DATE.tsv`, `dummy-prints-DATE.tsv` and `sends-DATE.tsv` of the live folder, and the real orders as
//! `GET /fapi/v1/allOrders` gives them ([`crate::road`]). A dummy's wait = the exchange's stamp - (our send on the exchange's
//! scale + half the calm round trip). A real order's = match - receipt: to the match of one that crossed or was refused,
//! to the last print through its price of one that rested (a lower bound).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use anyhow::{Context, Result};

use crate::road::{of_dummy, order, record, Order, Prints};

pub const HEAD: &str = "kind\tprints_10ms\tn\twait_p50_ms\twait_p90_ms\twait_max_ms";

/// The prints of the coin in this long after the send tell how busy it was.
const AFTER_MS: i64 = 10;
const BUCKETS: [(usize, &str); 5] = [
    (10, "0-10"),
    (50, "10-50"),
    (200, "50-200"),
    (500, "200-500"),
    (usize::MAX, ">500"),
];
/// A crowd dummy's band is not the prints after its send but the record's own last column, `aggs_10ms`: the prints before it in
/// the door's unit, by the bot's two levels (`bot/hands/src/crowd.rs`).
const CROWD_HIGH: usize = 661;
const CROWD_BANDS: [&str; 2] = ["aggs 295-660", "aggs 661+"];
const KINDS: [&str; 5] = ["stick", "bounce", "real entry", "real exit", "crowd"];

struct Dummy {
    coin: String,
    kind: usize,
    /// `aggs_10ms` of a crowd one.
    aggs: Option<usize>,
    /// On the exchange's scale, µs; all times below are µs too.
    send_us: i64,
    stamp_ms: i64,
    round_us: Option<i64>,
}

/// The sent dummies that have a stamp, and how many of the other lines there are of each word.
fn dummies(text: &str) -> Result<(Vec<Dummy>, BTreeMap<String, usize>)> {
    let (mut sent, mut other) = (Vec::new(), BTreeMap::new());
    for line in text.lines().filter(|l| !l.starts_with("coin\t")) {
        let c: Vec<&str> = line.split('\t').collect();
        // `aggs_10ms` is a column more with `crowd_dummies`
        let [coin, _, moment, why, _, sent_ns, offset_ns, ack_ms, stream_ms, answer_ns, _, status, _, ..] =
            c[..]
        else {
            continue;
        };
        let number = |v: &str| v.parse::<i64>().with_context(|| line.to_string());
        let (ack, stream) = (number(ack_ms)?, number(stream_ms)?);
        let stamp_ms = if stream > 0 { stream } else { ack };
        // an unanswered one may have the stamp of its `NEW` only: that is no end
        if why != "-" || stamp_ms == 0 || status == "unanswered" {
            let word = if why == "-" { status } else { why };
            *other.entry(word.to_string()).or_insert(0) += 1;
            continue;
        }
        let (at, answer) = (number(sent_ns)?, number(answer_ns)?);
        let aggs = match (moment, c.last()) {
            ("crowd", Some(n)) => Some(usize::try_from(number(n)?)?),
            _ => None,
        };
        sent.push(Dummy {
            aggs,
            coin: coin.to_string(),
            kind: match moment {
                "bounce" => 1,
                "crowd" => 4,
                _ => 0,
            },
            send_us: (at + number(offset_ns)?) / 1_000,
            stamp_ms,
            round_us: (answer > 0).then(|| (answer - at) / 1_000),
        });
    }
    Ok((sent, other))
}

/// The value under which `q` per cent of the sorted list lie.
fn at(v: &[i64], q: usize) -> i64 {
    let i = (v.len().saturating_sub(1) * q + 50) / 100;
    v.get(i).copied().unwrap_or(0)
}

/// µs as ms to two places.
fn ms(us: i64) -> String {
    let d = (us + 5).div_euclid(10);
    let sign = if d < 0 { "-" } else { "" };
    format!(
        "{sign}{}.{:02}",
        d.unsigned_abs() / 100,
        d.unsigned_abs() % 100
    )
}

/// The coin's prints stamped in the [`AFTER_MS`] from `from_ms`.
fn busy(prints: &Prints, coin: &str, from_ms: i64) -> usize {
    prints
        .range((coin.to_string(), 0)..=(coin.to_string(), u64::MAX))
        .filter(|(_, p)| (from_ms..from_ms + AFTER_MS).contains(&p.t_ms))
        .count()
}

/// How long the exchange had the order before it was done with it.
fn held(prints: &Prints, o: &Order) -> i64 {
    let filled = o.executed > 0;
    let crossed = filled && !o.post_only && (o.px == 0 || o.avg != o.px);
    if crossed || o.post_only && o.status == "EXPIRED" && !filled {
        return o.updated - o.received;
    }
    prints
        .range((o.coin.clone(), 0)..=(o.coin.clone(), u64::MAX))
        .map(|(_, p)| p)
        .filter(|p| {
            o.px > 0
                && p.taker_buy != o.buy
                && if o.buy { p.px < o.px } else { p.px > o.px }
                && p.t_ms >= o.received
                && p.t_ms < o.updated
        })
        .map(|p| p.t_ms - o.received)
        .max()
        .unwrap_or(0)
}

/// The calm round trip, µs: `given`, or the middle one of the dummies whose coin printed 10 times at most.
fn calm(sent: &[Dummy], prints: &Prints, given: Option<i64>) -> i64 {
    let mut rounds: Vec<i64> = sent
        .iter()
        .filter(|d| busy(prints, &d.coin, d.send_us.div_euclid(1_000)) <= 10)
        .filter_map(|d| d.round_us)
        .collect();
    if rounds.is_empty() {
        rounds = sent.iter().filter_map(|d| d.round_us).collect();
    }
    rounds.sort_unstable();
    given.unwrap_or_else(|| at(&rounds, 50))
}

/// `rtt_us` = the calm round trip; without it the middle one of the dummies whose coin printed 10 times at most.
pub fn table(text: &str, prints: &str, orders: &str, rtt_us: Option<i64>) -> Result<String> {
    let (sent, other) = dummies(text)?;
    let (_, prints) = record(prints)?;
    let from = |d: &Dummy| d.send_us.div_euclid(1_000);
    let rtt = calm(&sent, &prints, rtt_us);

    let mut waits: BTreeMap<(usize, usize), Vec<i64>> = BTreeMap::new();
    let mut add = |kind: usize, n: usize, aggs: Option<usize>, wait: i64| {
        // the crowd's two bands stand after the buckets of prints
        let bucket = match aggs {
            Some(a) => BUCKETS.len() + usize::from(a >= CROWD_HIGH),
            None => BUCKETS.iter().position(|b| n <= b.0).unwrap_or(0),
        };
        waits.entry((kind, bucket)).or_default().push(wait);
    };
    for d in &sent {
        let n = busy(&prints, &d.coin, from(d));
        let wait = d.stamp_ms * 1_000 - (d.send_us + rtt / 2);
        add(d.kind, n, d.aggs, wait);
    }
    let real = |l: &&str| !l.trim().is_empty() && !of_dummy(l);
    for line in orders.lines().filter(real) {
        let o = order(line)?;
        let sent_ms = (o.received * 1_000 - rtt / 2).div_euclid(1_000);
        let n = busy(&prints, &o.coin, sent_ms);
        add(2 + usize::from(o.exit), n, None, held(&prints, &o) * 1_000);
    }

    let mut out = format!("calm round trip {} ms\n{HEAD}\n", ms(rtt));
    for ((kind, bucket), mut v) in waits {
        v.sort_unstable();
        let kind = KINDS.get(kind).copied().unwrap_or("?");
        let band = bucket.checked_sub(BUCKETS.len());
        let prints = match band {
            Some(b) => CROWD_BANDS.get(b).copied().unwrap_or("?"),
            None => BUCKETS.get(bucket).map_or("?", |b| b.1),
        };
        writeln!(
            out,
            "{kind}\t{prints}\t{}\t{}\t{}\t{}",
            v.len(),
            ms(at(&v, 50)),
            ms(at(&v, 90)),
            ms(at(&v, 100))
        )?;
    }
    for (word, n) in other {
        writeln!(out, "not in the table: {word} {n}")?;
    }
    Ok(out)
}

pub const TRIGGER_HEAD: &str = "reading\tn\tnew_p50_ms\tnew_p90_ms\tnew_max_ms\ttriggered_n\tengine_p50_ms\tengine_p90_ms\tengine_max_ms";
const READINGS: [&str; 5] = ["calm", "quiet", "middle", "crowd", "-"];
/// A dummy sent this long after a trigger of its coin is the other half of its pair.
const PAIR_US: i64 = 12_000_000;

/// The waits of one reading of the crowd.
#[derive(Default)]
struct Crowd {
    new: Vec<i64>,
    engine: Vec<i64>,
}

/// p50, p90 and max of a list, as columns.
fn three(v: &mut [i64]) -> String {
    v.sort_unstable();
    if v.is_empty() {
        return "-\t-\t-".into();
    }
    format!("{}\t{}\t{}", ms(at(v, 50)), ms(at(v, 90)), ms(at(v, 100)))
}

/// The trigger dummies of the day (`trigger-dummies-DATE.tsv`): the door's wait of the stop (send to `NEW`) and the wait from
/// the touching print to the order's stamp in the matching engine, by how busy the coin was before the touch; then the
/// pairs with an ordinary dummy of the same bounce. `shots` = the day's `dummies-DATE.tsv`, may be empty.
pub fn triggers(text: &str, shots: &str, prints: &str, rtt_us: Option<i64>) -> Result<String> {
    let (ordinary, _) = dummies(shots)?;
    let (_, prints) = record(prints)?;
    let rtt = calm(&ordinary, &prints, rtt_us);
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    let mut by: Vec<Crowd> = READINGS.iter().map(|_| Crowd::default()).collect();
    let mut other: BTreeMap<String, usize> = BTreeMap::new();
    let mut pairs: Vec<(i64, i64)> = Vec::new();
    for line in lines.filter(|l| !l.starts_with("coin\t")) {
        let c: Vec<&str> = line.split('\t').collect();
        let word = |name: &str| {
            head.iter()
                .position(|h| *h == name)
                .and_then(|i| c.get(i).copied())
                .with_context(|| format!("no {name} in: {line}"))
        };
        let number =
            |name: &str| -> Result<i64> { word(name)?.parse().with_context(|| line.to_string()) };
        let (why, status) = (word("why")?, word("status")?);
        if why != "-" {
            *other.entry(why.to_string()).or_insert(0) += 1;
            continue;
        }
        let triggered = number("triggered_ms")? > 0 || number("order_ms")? > 0;
        let label = match status {
            "refused" => format!("refused {}", word("code")?),
            "canceled" if !triggered => "never triggered".to_string(),
            s => s.to_string(),
        };
        *other.entry(label).or_insert(0) += 1;
        let reading = word("reading")?;
        let at_reading = READINGS.iter().position(|r| *r == reading).unwrap_or(4);
        let send_us = (number("sent_ns")? + number("offset_ns")?) / 1_000;
        let Some(row) = by.get_mut(at_reading) else {
            continue;
        };
        let new = number("new_ms")?;
        if new > 0 {
            row.new.push(new * 1_000 - (send_us + rtt / 2));
        }
        let (touch, order) = (number("touch_ms")?, number("order_ms")?);
        if touch > 0 && order > 0 {
            let engine = (order - touch) * 1_000;
            row.engine.push(engine);
            let coin = word("coin")?;
            let pair = ordinary
                .iter()
                .filter(|d| d.kind < 2)
                .find(|d| d.coin == coin && (send_us..send_us + PAIR_US).contains(&d.send_us));
            if let Some(d) = pair {
                pairs.push((d.stamp_ms * 1_000 - (d.send_us + rtt / 2), engine));
            }
        }
    }
    let mut out = format!(
        "trigger dummies (calm round trip {} ms)\n{TRIGGER_HEAD}\n",
        ms(rtt)
    );
    for (mut row, reading) in by.into_iter().zip(READINGS) {
        if row.new.is_empty() && row.engine.is_empty() {
            continue;
        }
        let (new_n, engine_n) = (row.new.len(), row.engine.len());
        writeln!(
            out,
            "{reading}\t{new_n}\t{}\t{engine_n}\t{}",
            three(&mut row.new),
            three(&mut row.engine)
        )?;
    }
    let (mut door, mut engine): (Vec<i64>, Vec<i64>) = pairs.iter().copied().unzip();
    writeln!(
        out,
        "pairs of one bounce: {}\ta new order's door wait p50 p90 max {}\tafter a trigger {}",
        pairs.len(),
        three(&mut door),
        three(&mut engine)
    )?;
    for (word, n) in other {
        writeln!(out, "sent and not: {word} {n}")?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
