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
const KINDS: [&str; 4] = ["stick", "bounce", "real entry", "real exit"];

struct Dummy {
    coin: String,
    kind: usize,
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
        let [coin, _, moment, why, _, sent_ns, offset_ns, ack_ms, stream_ms, answer_ns, _, status, _] =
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
        sent.push(Dummy {
            coin: coin.to_string(),
            kind: usize::from(moment == "bounce"),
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

/// `rtt_us` = the calm round trip; without it the middle one of the dummies whose coin printed 10 times at most.
pub fn table(text: &str, prints: &str, orders: &str, rtt_us: Option<i64>) -> Result<String> {
    let (sent, other) = dummies(text)?;
    let (_, prints) = record(prints)?;
    let from = |d: &Dummy| d.send_us.div_euclid(1_000);
    let mut rounds: Vec<i64> = sent
        .iter()
        .filter(|d| busy(&prints, &d.coin, from(d)) <= 10)
        .filter_map(|d| d.round_us)
        .collect();
    if rounds.is_empty() {
        rounds = sent.iter().filter_map(|d| d.round_us).collect();
    }
    rounds.sort_unstable();
    let rtt = rtt_us.unwrap_or_else(|| at(&rounds, 50));

    let mut waits: BTreeMap<(usize, usize), Vec<i64>> = BTreeMap::new();
    let mut add = |kind: usize, n: usize, wait: i64| {
        let bucket = BUCKETS.iter().position(|b| n <= b.0).unwrap_or(0);
        waits.entry((kind, bucket)).or_default().push(wait);
    };
    for d in &sent {
        let n = busy(&prints, &d.coin, from(d));
        add(d.kind, n, d.stamp_ms * 1_000 - (d.send_us + rtt / 2));
    }
    let real = |l: &&str| !l.trim().is_empty() && !of_dummy(l);
    for line in orders.lines().filter(real) {
        let o = order(line)?;
        let sent_ms = (o.received * 1_000 - rtt / 2).div_euclid(1_000);
        let n = busy(&prints, &o.coin, sent_ms);
        add(2 + usize::from(o.exit), n, held(&prints, &o) * 1_000);
    }

    let mut out = format!("calm round trip {} ms\n{HEAD}\n", ms(rtt));
    for ((kind, bucket), mut v) in waits {
        v.sort_unstable();
        let kind = KINDS.get(kind).copied().unwrap_or("?");
        let prints = BUCKETS.get(bucket).map_or("?", |b| b.1);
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

#[cfg(test)]
mod tests;
