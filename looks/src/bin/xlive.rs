//! TK-1129 `kb/task/TK-1129/live-door.md`: the exchange's door as the bot's live records show it. Owner: «над посмотреть сколько
//! реально очередь задержки и все прочее и вытащить попробовать максимальный профил» · «на основе одной сделки можно
//! анализировать rtt и поведение кода» · «Больше всего беспокоит очередь на вход и выход конечно».
//!
//! `xlive need RUN` - the signals (coin, stamp) whose aggregate prints are to be asked of the exchange.
//! `xlive read RUN OUT` - one row an order (`OUT/orders.tsv`), the door by the coin's crowd and the market's second
//! (`OUT/door.tsv`) and the join of raw prints (`OUT/units.txt`). RUN = the folder that holds `live/`, the drills and the probe;
//! `OUT/agg/COIN-STAMP.json` = the answers to `need` (`tools/p42/tk1129/live-door.sh`).
//! `xlive year OUT THREADS SYMBOLS ROOTS SENDS...` - every version 4 send of the tables: the coin's prints in (t - 10, t] and all
//! coins' prints in the signal's second, by the tick store (`OUT/moments.tsv`).
//! `xlive shares MOMENTS K` - how often the year stands in each group; K = the store's prints per raw print of the full line.
//!
//! `xlive cut MOMENTS K IN OUT ARM...` - the lot tables `IN/p*/ARM` without the signals of one market group
//! (`OUT/<group>/p*/ARM`; `none` = all lots), for `alpha-rows` to deal.
//!
//! E = the exchange's stamp of our order - the stamp of the print that made us send: news, our inside, the road and the queue,
//! the same span as the engine's entry delay. Both stamps are whole ms.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use alpha::breakout::xgrid::xcols::{date_of_day, read_day_file};
use alpha::wickwalk::num::f64_from_i64;
use alpha_rows::table::{Lot, Sends, Stream, Table};
use anyhow::{bail, ensure, Context, Result};

#[cfg(test)]
#[path = "xlive/tests.rs"]
mod tests;

const DAY_MS: i64 = 86_400_000;
/// Upper bounds of the coin's groups, aggregate prints in (t - 10, t] (`exchange-queue.md`).
const COIN: [(u64, &str); 4] = [
    (10, "0-10"),
    (83, "11-83"),
    (294, "84-294"),
    (u64::MAX, ">294"),
];
/// Upper bounds of the market's groups, raw prints of the full line in the signal's second.
const MARKET: [(u64, &str); 3] = [(9_999, "<10k"), (29_999, "10k-30k"), (u64::MAX, ">=30k")];

/// A tab separated file with a header.
struct Tsv {
    head: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Tsv {
    fn of(text: &str) -> Tsv {
        let mut lines = text.lines();
        let head: Vec<String> = lines
            .next()
            .unwrap_or_default()
            .split('\t')
            .map(str::to_owned)
            .collect();
        let rows = lines
            // a file of several days has its header again
            .filter(|l| !l.is_empty() && l.split('\t').next() != head.first().map(String::as_str))
            .map(|l| l.split('\t').map(str::to_owned).collect())
            .collect();
        Tsv { head, rows }
    }

    fn word<'a>(&self, row: &'a [String], name: &str) -> &'a str {
        self.head
            .iter()
            .position(|h| h == name)
            .and_then(|i| row.get(i))
            .map_or("", String::as_str)
    }

    fn number(&self, row: &[String], name: &str) -> i64 {
        self.word(row, name).parse().unwrap_or(0)
    }
}

/// The files `PREFIX-DATE.tsv` of a folder, by date.
fn daily(dir: &Path, prefix: &str) -> Result<Vec<(String, Tsv)>> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).with_context(|| dir.display().to_string())? {
        let path = e?.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let Some(date) = name
            .strip_prefix(prefix)
            .and_then(|r| r.strip_suffix(".tsv"))
            .filter(|d| d.starts_with("-20"))
        else {
            continue;
        };
        let text = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
        out.push((date.trim_start_matches('-').to_owned(), Tsv::of(&text)));
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

/// One order of the live records; times are ms on the exchange's scale.
#[derive(Clone, Default)]
struct Order {
    date: String,
    kind: &'static str,
    coin: String,
    side: String,
    status: String,
    /// the print that made us send (an exit: the touching print)
    signal: Option<i64>,
    /// when that print was heard
    heard: Option<f64>,
    sent: Option<f64>,
    /// our clock's ns of the send and the offset it carried
    clock: Option<(i64, i64)>,
    /// the exchange's stamp of the order
    stamp: Option<i64>,
    /// the coin's raw prints as the feed recorded them, in 10 ms and 1 ms up to the signal
    raw: Option<(u64, u64)>,
    /// aggregate prints by the exchange's own answer, the same two windows
    agg: Option<(u64, u64)>,
    /// the full line's prints in the signal's second
    market: Option<u64>,
    note: String,
}

impl Order {
    /// E, ms.
    fn door(&self) -> Option<i64> {
        Some(self.stamp? - self.signal?)
    }
}

/// A print of the feed, the first copy heard.
#[derive(Clone, Copy)]
struct Print {
    t: i64,
    heard_ns: i64,
}

/// The records' prints by coin and trade id, and the spans of each coin they cover.
#[derive(Default)]
struct Tape {
    prints: BTreeMap<String, BTreeMap<i64, Print>>,
    spans: BTreeMap<String, Vec<(i64, i64)>>,
}

impl Tape {
    /// A record of one order's prints: from 0.1 s before `at` to 1 s after it.
    fn span(&mut self, coin: &str, at: i64) {
        self.spans
            .entry(coin.to_owned())
            .or_default()
            .push((at - 100, at + 1_000));
    }

    fn print(&mut self, coin: &str, id: i64, p: Print) {
        let of = self.prints.entry(coin.to_owned()).or_default();
        let held = of.entry(id).or_insert(p);
        if p.heard_ns < held.heard_ns {
            *held = p;
        }
    }

    /// The prints stamped in (t - w, t]; `None` = no record covers the span.
    fn count(&self, coin: &str, t: i64, w: i64) -> Option<u64> {
        let covered = self
            .spans
            .get(coin)?
            .iter()
            .any(|&(a, b)| a <= t - w + 1 && t <= b);
        covered.then(|| {
            let n = self.prints.get(coin).map_or(0, |of| {
                of.values().filter(|p| p.t > t - w && p.t <= t).count()
            });
            u64::try_from(n).unwrap_or(0)
        })
    }

    /// When the print of stamp `t` that came before our send was heard.
    fn heard(&self, coin: &str, t: i64, before_ns: i64) -> Option<i64> {
        self.prints
            .get(coin)?
            .values()
            .filter(|p| p.t == t && p.heard_ns <= before_ns)
            .map(|p| p.heard_ns)
            .max()
    }
}

/// ns of our clock as ms of the exchange's.
fn ms_of(ns: i64, offset_ns: i64) -> f64 {
    f64_from_i64((ns + offset_ns) / 1_000) / 1_000.0
}

fn some(v: i64) -> Option<i64> {
    (v > 0).then_some(v)
}

fn after(v: i64, from: i64) -> String {
    if v > 0 && from > 0 {
        format!("+{}", v - from)
    } else {
        "-".to_owned()
    }
}

fn tape_of(live: &Path) -> Result<Tape> {
    let mut tape = Tape::default();
    for prefix in ["dummy-prints", "trigger-prints"] {
        for (_, f) in daily(live, prefix)? {
            for r in &f.rows {
                tape.print(
                    f.word(r, "coin"),
                    f.number(r, "trade_id"),
                    Print {
                        t: f.number(r, "t_ms"),
                        heard_ns: f.number(r, "heard_ns"),
                    },
                );
            }
        }
    }
    Ok(tape)
}

/// The dummies that left: a plain order by WebSocket at a signal, as an entry is.
fn dummy_orders(live: &Path, tape: &mut Tape, out: &mut Vec<Order>) -> Result<()> {
    for (date, f) in daily(live, "dummies")? {
        for r in &f.rows {
            if f.word(r, "why") != "-" {
                continue;
            }
            let (sent, offset) = (f.number(r, "sent_ns"), f.number(r, "offset_ns"));
            let coin = f.word(r, "coin");
            tape.span(coin, (sent + offset) / 1_000_000);
            let stream = f.number(r, "stream_ms");
            out.push(Order {
                date: date.clone(),
                kind: match f.word(r, "moment") {
                    "bounce" => "dummy-bounce",
                    "crowd" => "dummy-crowd",
                    _ => "dummy-stick",
                },
                coin: coin.to_owned(),
                side: f.word(r, "side").to_owned(),
                status: f.word(r, "status").to_owned(),
                signal: some(f.number(r, "sig_ms")),
                sent: Some(ms_of(sent, offset)),
                clock: Some((sent, offset)),
                stamp: some(if stream > 0 {
                    stream
                } else {
                    f.number(r, "ack_ms")
                }),
                ..Order::default()
            });
        }
    }
    Ok(())
}

/// The conditional dummies: the placing (a REST road) and, where the level was touched, the firing.
fn trigger_orders(live: &Path, tape: &mut Tape, out: &mut Vec<Order>) -> Result<()> {
    for (date, f) in daily(live, "trigger-dummies")? {
        for r in &f.rows {
            if f.word(r, "why") != "-" {
                continue;
            }
            let (sent, offset) = (f.number(r, "sent_ns"), f.number(r, "offset_ns"));
            let (coin, touch) = (f.word(r, "coin"), f.number(r, "touch_ms"));
            tape.span(
                coin,
                if touch > 0 {
                    touch
                } else {
                    (sent + offset) / 1_000_000
                },
            );
            let place = Order {
                date: date.clone(),
                kind: "trigger-place",
                coin: coin.to_owned(),
                side: f.word(r, "side").to_owned(),
                status: f.word(r, "status").to_owned(),
                signal: some(f.number(r, "sig_ms")),
                sent: Some(ms_of(sent, offset)),
                clock: Some((sent, offset)),
                stamp: some(f.number(r, "new_ms")),
                ..Order::default()
            };
            out.push(place.clone());
            let fired = f.number(r, "triggered_ms");
            if fired == 0 && touch == 0 {
                continue;
            }
            let heard = f.number(r, "touch_heard_ns");
            let told = f.number(r, "triggered_ns");
            let told = if told > 0 && fired > 0 {
                format!("{:.1}", ms_of(told, offset) - f64_from_i64(fired))
            } else {
                "-".to_owned()
            };
            out.push(Order {
                kind: "trigger-fire",
                signal: some(touch),
                heard: (heard > 0).then(|| ms_of(heard, offset)),
                sent: None,
                clock: None,
                stamp: some(f.number(r, "order_ms")),
                note: format!(
                    "triggered {}, expired {}, trigger heard {told} ms after its stamp",
                    after(fired, touch),
                    after(f.number(r, "expired_ms"), touch),
                ),
                ..place
            });
        }
    }
    Ok(())
}

fn own_stop_orders(live: &Path, out: &mut Vec<Order>) -> Result<()> {
    for (date, f) in daily(live, "own-stops")? {
        for r in &f.rows {
            let (sent, offset) = (f.number(r, "sent_ns"), f.number(r, "offset_ns"));
            let place = Order {
                date: date.clone(),
                kind: "own-stop-place",
                coin: f.word(r, "coin").to_owned(),
                side: f.word(r, "side").to_owned(),
                status: f.word(r, "status").to_owned(),
                signal: some(f.number(r, "sig_ms")),
                sent: Some(ms_of(sent, offset)),
                clock: Some((sent, offset)),
                stamp: some(f.number(r, "new_ms")),
                ..Order::default()
            };
            out.push(place.clone());
            let touch = f.number(r, "touch_ms");
            if touch == 0 && f.number(r, "triggered_ms") == 0 {
                continue;
            }
            let heard = f.number(r, "touch_heard_ns");
            out.push(Order {
                kind: "own-stop-fire",
                signal: some(touch),
                heard: (heard > 0).then(|| ms_of(heard, offset)),
                sent: None,
                clock: None,
                stamp: some(f.number(r, "match_ms")),
                note: format!("triggered {}", after(f.number(r, "triggered_ms"), touch)),
                ..place
            });
        }
    }
    Ok(())
}

/// The bot's own entries and exits. Their files hold the signal and the trades' stamps, not the order's: no E.
fn real_orders(live: &Path, out: &mut Vec<Order>) -> Result<()> {
    for (date, f) in daily(live, "rows")? {
        let mut seen = BTreeSet::new();
        for r in &f.rows {
            let (signal, what) = (f.number(r, "send_ms"), f.word(r, "kind"));
            let coin = f.word(r, "coin");
            if !matches!(what, "fill" | "unfilled" | "exit") || f.word(r, "flags") == "own stop" {
                continue;
            }
            if !seen.insert((coin.to_owned(), signal, what == "exit")) {
                continue;
            }
            let ms = f.number(r, "ms");
            out.push(Order {
                date: date.clone(),
                kind: if what == "exit" {
                    "real-exit"
                } else {
                    "real-entry"
                },
                coin: coin.to_owned(),
                side: if f.word(r, "side") == "1" {
                    "LONG"
                } else {
                    "SHORT"
                }
                .to_owned(),
                status: what.to_owned(),
                signal: (what != "exit").then_some(signal),
                note: format!(
                    "{what} {} ms after the entry's signal; the order's stamp is not in the files",
                    after(ms, signal)
                ),
                ..Order::default()
            });
        }
    }
    Ok(())
}

/// The number that follows `key` in `text`.
fn field(text: &str, key: &str) -> Option<i64> {
    let rest = text.get(text.find(key)? + key.len()..)?;
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest.get(..end)?.parse().ok()
}

/// A JSON word after `"key":"`.
fn quoted<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let head = format!("\"{key}\":\"");
    let rest = text.get(text.find(&head)? + head.len()..)?;
    rest.get(..rest.find('"')?)
}

/// The drills' and the probe's `order.place` by WebSocket: no signal, send -> stamp only, both ends whole ms of our clock.
fn hand_orders(log: &str, kind: &'static str, date: &str, out: &mut Vec<Order>) {
    let mut waiting: BTreeMap<&str, (i64, &str, &str)> = BTreeMap::new();
    for line in log.lines() {
        let mut f = line.splitn(3, '\t');
        let (Some(at), Some(way), Some(body)) = (f.next(), f.next(), f.next()) else {
            continue;
        };
        let Some(id) = quoted(body, "id") else {
            continue;
        };
        if way == "sent" && quoted(body, "method") == Some("order.place") {
            if let Ok(at) = at.parse() {
                let (coin, typ) = (quoted(body, "symbol"), quoted(body, "type"));
                waiting.insert(id, (at, coin.unwrap_or("-"), typ.unwrap_or("-")));
            }
        } else if way == "reply" {
            let Some((at, coin, typ)) = waiting.remove(id) else {
                continue;
            };
            let Some(stamp) = field(body, "\"updateTime\":") else {
                continue;
            };
            out.push(Order {
                date: date.to_owned(),
                kind,
                coin: coin.to_owned(),
                side: "-".to_owned(),
                status: quoted(body, "status").unwrap_or("-").to_owned(),
                sent: Some(f64_from_i64(at)),
                stamp: Some(stamp),
                note: typ.to_owned(),
                ..Order::default()
            });
        }
    }
}

fn hand_logs(run: &Path, out: &mut Vec<Order>) -> Result<()> {
    for e in std::fs::read_dir(run)? {
        let dir = e?.path();
        let name = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        let kind = if name.starts_with("own-") {
            "drill"
        } else if name == "probe" {
            "probe"
        } else {
            continue;
        };
        if !dir.is_dir() {
            continue;
        }
        for f in std::fs::read_dir(&dir)? {
            let path = f?.path();
            if path.extension().and_then(|x| x.to_str()) == Some("log") {
                let text = std::fs::read(&path)?;
                hand_orders(&String::from_utf8_lossy(&text), kind, &name, out);
            }
        }
    }
    Ok(())
}

/// The full line's prints by second of the day, and the first and the last second written.
fn full_lines(live: &Path) -> Result<BTreeMap<String, BTreeMap<i64, u64>>> {
    let mut out: BTreeMap<String, BTreeMap<i64, u64>> = BTreeMap::new();
    for (date, f) in daily(live, "lines")? {
        let of = out.entry(date).or_default();
        for r in &f.rows {
            if f.word(r, "listen") != "full" {
                continue;
            }
            let mut sec = 0;
            for part in f.word(r, "time_utc").split(':') {
                sec = sec * 60 + part.parse::<i64>().unwrap_or(0);
            }
            *of.entry(sec).or_default() += u64::try_from(f.number(r, "prints")).unwrap_or(0);
        }
    }
    Ok(out)
}

/// The aggregate prints of the exchange's answer (`GET /fapi/v1/aggTrades` of (t - 10, t]) in (t - 10, t] and (t - 1, t].
fn answered(text: &str, t: i64) -> Option<(u64, u64)> {
    let text = text.trim();
    if !text.starts_with('[') {
        return None;
    }
    let stamps = text
        .split('{')
        .skip(1)
        .filter_map(|one| field(one, "\"T\":"));
    Some(stamps.fold((0, 0), |(ten, one), s| {
        (
            ten + u64::from(s > t - 10 && s <= t),
            one + u64::from(s == t),
        )
    }))
}

fn orders(run: &Path) -> Result<(Vec<Order>, Tape)> {
    let live = run.join("live");
    let mut tape = tape_of(&live)?;
    let mut out = Vec::new();
    dummy_orders(&live, &mut tape, &mut out)?;
    trigger_orders(&live, &mut tape, &mut out)?;
    own_stop_orders(&live, &mut out)?;
    real_orders(&live, &mut out)?;
    hand_logs(run, &mut out)?;
    Ok((out, tape))
}

fn group_of(bounds: &[(u64, &'static str)], n: Option<u64>) -> &'static str {
    n.and_then(|n| bounds.iter().find(|b| n <= b.0))
        .map_or("unknown", |b| b.1)
}

/// The value under which `q` per cent of the sorted list lie.
fn at(v: &[i64], q: usize) -> i64 {
    let i = (v.len().saturating_sub(1) * q + 50) / 100;
    v.get(i).copied().unwrap_or(0)
}

/// n, middle, 90 of 100, worst, and the hard case: the middle of the worst third.
fn spread(mut v: Vec<i64>) -> String {
    if v.is_empty() {
        return "0\t-\t-\t-\t-".to_owned();
    }
    v.sort_unstable();
    let third = v.split_off(v.len() - v.len().div_ceil(3));
    let hard = at(&third, 50);
    v.extend(third);
    format!(
        "{}\t{}\t{}\t{}\t{hard}",
        v.len(),
        at(&v, 50),
        at(&v, 90),
        at(&v, 100)
    )
}

const DOOR_HEAD: &str =
    "orders\tcoin_prints_10ms\tmarket_prints_s\tn\tmiddle_ms\tp90_ms\tworst_ms\thard_ms";

/// E of the dummies (an entry's own road) by group; exits: touch -> the order's stamp.
fn door(orders: &[Order]) -> String {
    let mut out = format!("{DOOR_HEAD}\n");
    let coins: Vec<&str> = std::iter::once("all")
        .chain(["0-294"])
        .chain(COIN.iter().map(|c| c.1))
        .chain(["unknown"])
        .collect();
    let markets: Vec<&str> = std::iter::once("all")
        .chain(["<30k"])
        .chain(MARKET.iter().map(|m| m.1))
        .chain(["unknown"])
        .collect();
    for (what, kinds) in [
        ("entry", &["dummy-stick", "dummy-bounce", "dummy-crowd"][..]),
        ("exit", &["trigger-fire", "own-stop-fire"][..]),
    ] {
        for &c in &coins {
            for &m in &markets {
                let v = orders
                    .iter()
                    .filter(|o| kinds.contains(&o.kind))
                    .filter(|o| {
                        let coin = group_of(&COIN, o.agg.map(|a| a.0));
                        c == "all"
                            || coin == c
                            || (c == "0-294" && coin != ">294" && coin != "unknown")
                    })
                    .filter(|o| {
                        let market = group_of(&MARKET, o.market);
                        // the usual seconds: every one known under the storm's bound
                        m == "all"
                            || market == m
                            || (m == "<30k" && market != ">=30k" && market != "unknown")
                    })
                    .filter_map(Order::door)
                    .collect();
                let _ = writeln!(out, "{what}\t{c}\t{m}\t{}", spread(v));
            }
        }
    }
    out
}

fn word<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map_or_else(|| "-".to_owned(), |v| v.to_string())
}

fn tenth(v: Option<f64>) -> String {
    v.map_or_else(|| "-".to_owned(), |v| format!("{v:.1}"))
}

const ORDERS_HEAD: &str = "date\tkind\tcoin\tside\tsignal_ms\tstamp_ms\tE_ms\tnews_ms\tinside_ms\tsend_to_stamp_ms\tcoin10_raw\tcoin1_raw\tcoin10\tcoin1\tmarket_s_raw\tstatus\tnote";

fn row(o: &Order) -> String {
    let news = o.heard.zip(o.signal).map(|(h, s)| h - f64_from_i64(s));
    let inside = o.heard.zip(o.sent).map(|(h, s)| s - h);
    let road = o.stamp.zip(o.sent).map(|(s, at)| f64_from_i64(s) - at);
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        o.date,
        o.kind,
        o.coin,
        o.side,
        word(o.signal),
        word(o.stamp),
        word(o.door()),
        tenth(news),
        tenth(inside),
        tenth(road),
        word(o.raw.map(|r| r.0)),
        word(o.raw.map(|r| r.1)),
        word(o.agg.map(|a| a.0)),
        word(o.agg.map(|a| a.1)),
        word(o.market),
        o.status,
        if o.note.is_empty() { "-" } else { &o.note },
    )
}

fn read(run: &Path, out: &Path) -> Result<()> {
    let (mut all, tape) = orders(run)?;
    let lines = full_lines(&run.join("live"))?;
    // raw and aggregate prints of the same windows: the units of the live file against the tick store's
    let (mut raw, mut agg, mut each) = (0_u64, 0_u64, Vec::new());
    let mut counted = BTreeSet::new();
    for o in &mut all {
        let Some(t) = o.signal else { continue };
        o.raw = tape.count(&o.coin, t, 10).zip(tape.count(&o.coin, t, 1));
        let path = out.join("agg").join(format!("{}-{t}.json", o.coin));
        o.agg = std::fs::read_to_string(path)
            .ok()
            .and_then(|x| answered(&x, t));
        if let Some((sent_ns, offset)) = o.clock {
            o.heard = tape.heard(&o.coin, t, sent_ns).map(|h| ms_of(h, offset));
        }
        o.market = lines.get(&o.date).and_then(|of| {
            let sec = t.rem_euclid(DAY_MS) / 1_000;
            let (first, last) = (of.keys().next()?, of.keys().next_back()?);
            (*first <= sec && sec <= *last).then(|| of.get(&sec).copied().unwrap_or(0))
        });
        if let (Some((r, _)), Some((a, _))) = (o.raw, o.agg) {
            if r > 0 && counted.insert((o.coin.clone(), t)) {
                raw += r;
                agg += a;
                each.push(i64::try_from(a * 1_000 / r).unwrap_or(0));
            }
        }
    }
    std::fs::create_dir_all(out)?;
    let mut text = format!("{ORDERS_HEAD}\n");
    for o in &all {
        let _ = writeln!(text, "{}", row(o));
    }
    std::fs::write(out.join("orders.tsv"), text)?;
    std::fs::write(out.join("door.tsv"), door(&all))?;
    each.sort_unstable();
    let share = |v: i64| format!("{:.3}", f64_from_i64(v) / 1_000.0);
    let pooled = i64::try_from(agg * 1_000 / raw.max(1)).unwrap_or(0);
    std::fs::write(
        out.join("units.txt"),
        format!(
            "windows {} raw {raw} aggregate {agg} aggregate/raw pooled {} middle {} p10 {} p90 {}\n",
            each.len(),
            share(pooled),
            share(at(&each, 50)),
            share(at(&each, 10)),
            share(at(&each, 90)),
        ),
    )?;
    Ok(())
}

fn need(run: &Path) -> Result<()> {
    let (all, _) = orders(run)?;
    let set: BTreeSet<(String, i64)> = all
        .into_iter()
        .filter_map(|o| Some((o.coin, o.signal?)))
        .collect();
    for (coin, t) in set {
        println!("{coin}\t{t}");
    }
    Ok(())
}

/// What the tick store says of a signal.
#[derive(Clone, Copy, Default)]
struct Seen {
    coin: u64,
    market: u64,
    read: bool,
}

/// The prints of a day's stamps in (t - 10, t] and in the second of t.
fn counted(stamps: &[i64], t: i64) -> (u64, u64) {
    let below = |ms: i64| stamps.partition_point(|&x| x < ms);
    let n = |a: usize, b: usize| u64::try_from(b.saturating_sub(a)).unwrap_or(0);
    let second = t.div_euclid(1_000) * 1_000;
    (
        n(below(t - 9), below(t + 1)),
        n(below(second), below(second + 1_000)),
    )
}

fn year(a: &[String]) -> Result<()> {
    let [out, threads, symbols, roots, files @ ..] = a else {
        bail!("usage: xlive year OUT THREADS SYMBOLS ROOTS SENDS...");
    };
    let mut set = BTreeSet::new();
    for path in files {
        let name = Path::new(path).file_name().and_then(|n| n.to_str());
        if name.unwrap_or_default().starts_with("lots-") {
            for l in Table::read(Path::new(path))?.lots {
                let t = signal_of(&l);
                set.insert((l.coin, t));
            }
            continue;
        }
        for o in Sends::read(Path::new(path))?.orders {
            if o.stream == Stream::V4 {
                set.insert((o.coin, o.send));
            }
        }
    }
    let list: Vec<(String, i64)> = set.into_iter().collect();
    let symbols = std::fs::read_to_string(symbols).context("symbols")?;
    let mut coins: BTreeSet<&str> = symbols
        .split([',', '\n', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "LYNUSDT")
        .collect();
    coins.extend(list.iter().map(|m| m.0.as_str()));
    let coins: Vec<&str> = coins.into_iter().collect();
    let mut by_day: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (i, m) in list.iter().enumerate() {
        by_day.entry(m.1.div_euclid(DAY_MS)).or_default().push(i);
    }
    let roots: Vec<PathBuf> = roots.split(',').map(PathBuf::from).collect();
    let (next, sum) = (
        AtomicUsize::new(0),
        Mutex::new(vec![Seen::default(); list.len()]),
    );
    std::thread::scope(|scope| {
        for _ in 0..threads.parse().unwrap_or(1_usize).max(1) {
            scope.spawn(|| loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                let Some(&coin) = coins.get(n) else { break };
                let mut mine: Vec<(usize, Seen)> = Vec::new();
                for (&day, signals) in &by_day {
                    let name = format!("{coin}-{}.tk", date_of_day(day));
                    let Some(d) = roots
                        .iter()
                        .find_map(|r| read_day_file(&r.join(coin).join(&name), day))
                    else {
                        continue;
                    };
                    for &i in signals {
                        let Some((who, t)) = list.get(i) else {
                            continue;
                        };
                        let (ten, second) = counted(&d.t, *t);
                        let own = who == coin;
                        let s = Seen {
                            coin: if own { ten } else { 0 },
                            market: second,
                            read: own,
                        };
                        if own || second > 0 {
                            mine.push((i, s));
                        }
                    }
                }
                if let Ok(mut sum) = sum.lock() {
                    for (i, s) in mine {
                        if let Some(x) = sum.get_mut(i) {
                            x.coin += s.coin;
                            x.market += s.market;
                            x.read |= s.read;
                        }
                    }
                }
            });
        }
    });
    let sum = sum
        .into_inner()
        .map_err(|_| anyhow::anyhow!("a thread died"))?;
    let mut text = String::from("coin\tt\tread\tcoin10\tmarket_s\n");
    for ((coin, t), s) in list.iter().zip(&sum) {
        let _ = writeln!(
            text,
            "{coin}\t{t}\t{}\t{}\t{}",
            u8::from(s.read),
            s.coin,
            s.market
        );
    }
    std::fs::write(out, text)?;
    Ok(())
}

/// The market's bounds of the live file in the store's units: `k` thousandths of a store print a raw print.
fn scaled(k: u64) -> Vec<(u64, &'static str)> {
    MARKET
        .iter()
        .map(|&(n, name)| {
            let n = if n == u64::MAX {
                n
            } else {
                (n + 1) * k / 1_000 - 1
            };
            (n, name)
        })
        .collect()
}

/// A lot's signal: the exact 11 ms pass stamps its send 3 ms after it (its table's flight is 8).
fn signal_of(l: &Lot) -> i64 {
    if l.arrive - l.send == 8 {
        l.send - 3
    } else {
        l.send
    }
}

/// The market's group of every signal of the moments file.
fn markets(text: &str, k: u64) -> BTreeMap<(String, i64), &'static str> {
    let f = Tsv::of(text);
    let market = scaled(k);
    f.rows
        .iter()
        .filter(|r| f.number(r, "read") != 0)
        .map(|r| {
            let n = u64::try_from(f.number(r, "market_s")).ok();
            let key = (f.word(r, "coin").to_owned(), f.number(r, "t"));
            (key, group_of(&market, n))
        })
        .collect()
}

/// `none` and one set without each market group.
const CUTS: [(&str, &str); 4] = [
    ("none", ""),
    ("no-usual", "<10k"),
    ("no-busy", "10k-30k"),
    ("no-storm", ">=30k"),
];

fn cut(moments: &str, k: u64, src: &Path, out: &Path, arms: &[String]) -> Result<()> {
    let of = markets(&std::fs::read_to_string(moments)?, k);
    let mut pieces: Vec<PathBuf> = std::fs::read_dir(src)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    pieces.sort();
    println!("arm\tgroup\tlots\tunmatched");
    for arm in arms {
        let mut counts: BTreeMap<&str, u64> = BTreeMap::new();
        let mut unmatched = 0_u64;
        for p in &pieces {
            let Ok(files) = std::fs::read_dir(p.join(arm)) else {
                continue;
            };
            let piece = p.file_name().context("a piece's name")?;
            for f in files {
                let mut table = Table::read(&f?.path())?;
                let all = std::mem::take(&mut table.lots);
                for l in &all {
                    match of.get(&(l.coin.clone(), signal_of(l))) {
                        Some(group) => *counts.entry(group).or_default() += 1,
                        None => unmatched += 1,
                    }
                }
                for (name, without) in CUTS {
                    table.lots = all
                        .iter()
                        .filter(|l| of.get(&(l.coin.clone(), signal_of(l))) != Some(&without))
                        .cloned()
                        .collect();
                    let dir = out.join(name).join(piece).join(arm);
                    std::fs::create_dir_all(&dir)?;
                    let bytes = zstd::encode_all(table.text().as_bytes(), 3)?;
                    std::fs::write(dir.join(table.file_name()), bytes)?;
                }
            }
        }
        for (group, n) in counts {
            println!("{arm}\t{group}\t{n}\t{unmatched}");
        }
    }
    Ok(())
}

/// `coin_group market_group count share` of the year's signals, and the count of those no day file held.
fn shares(text: &str, k: u64) -> String {
    let f = Tsv::of(text);
    let market = scaled(k);
    let mut of: BTreeMap<(&str, &str), u64> = BTreeMap::new();
    let (mut n, mut unread) = (0_u64, 0_u64);
    for r in &f.rows {
        if f.number(r, "read") == 0 {
            unread += 1;
            continue;
        }
        n += 1;
        let count = |name: &str| u64::try_from(f.number(r, name)).ok();
        let c = group_of(&COIN, count("coin10"));
        let m = group_of(&market, count("market_s"));
        for key in [(c, m), (c, "all"), ("all", m)] {
            *of.entry(key).or_default() += 1;
        }
    }
    let mut out =
        format!("signals {n}, not read {unread}, k {k}/1000\ncoin\tmarket\tn\tper_cent\n");
    for ((c, m), x) in of {
        let per = f64_from_i64(i64::try_from(x * 1_000 / n.max(1)).unwrap_or(0)) / 10.0;
        let _ = writeln!(out, "{c}\t{m}\t{x}\t{per:.1}");
    }
    out
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let Some((what, rest)) = a.split_first() else {
        bail!("usage: xlive need|read|year|shares|cut");
    };
    match (what.as_str(), rest) {
        ("need", [run]) => need(Path::new(run)),
        ("read", [run, out]) => read(Path::new(run), Path::new(out)),
        ("year", _) => year(rest),
        ("shares", [moments, k]) => {
            let k: u64 = k.parse().context("K in thousandths")?;
            ensure!(k > 0, "K is nothing");
            print!("{}", shares(&std::fs::read_to_string(moments)?, k));
            Ok(())
        }
        ("cut", [moments, k, src, out, arms @ ..]) => {
            let k: u64 = k.parse().context("K in thousandths")?;
            ensure!(k > 0, "K is nothing");
            cut(moments, k, Path::new(src), Path::new(out), arms)
        }
        _ => bail!("usage: xlive need RUN | read RUN OUT | year OUT THREADS SYMBOLS ROOTS SENDS... | shares MOMENTS K | cut MOMENTS K IN OUT ARM..."),
    }
}
