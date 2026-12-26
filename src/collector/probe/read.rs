//! TK-1125, В-378: the tables of the probe - the way of a request, the lateness of trades and quotes (the rows of `feed-lateness.md`), the clock, and
//! the reading rule fixed before the run (`kb/task/TK-1125/tokyo-probe.md`). Prints come from the probe's stamp files (raw trades), quotes from the
//! recorder's files, of which only the stamps are read: no price is looked at.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use clap::Args;

use super::super::codec::{Decoded, Decoder};

/// The flights of `life-flight.md` and what the deposit made at each, %.
const FLIGHTS: [(f64, u32); 4] = [(4.0, 191), (5.0, 163), (6.0, 130), (8.0, 105)];
const EVERY: u64 = 20;
/// Fewer moments than this name no row.
const MIN_MOMENTS: usize = 30;
const HOUR_NS: i64 = 3_600_000_000_000;
/// The window of the moment, ms (as `feed-lateness.md`).
const WINDOW_MS: i64 = 24;

#[derive(Debug, Args)]
pub struct ReadArgs {
    /// The probe's directory (`probe.tsv`, `prints-*.tsv.zst`).
    #[arg(long)]
    pub probe: PathBuf,
    /// The recorder's root (`<day>/*.tsv.zst`).
    #[arg(long)]
    pub rec: PathBuf,
    /// The clock log: `epoch,<chronyc -c tracking>` a line.
    #[arg(long)]
    pub clock: Option<PathBuf>,
}

/// A difference of stamps in ms; `None` beyond ±35 minutes (a broken stamp).
fn ms(delta_ns: i64) -> Option<f64> {
    i32::try_from(delta_ns / 1_000)
        .ok()
        .map(|us| f64::from(us) / 1_000.0)
}

/// `n | 5 % | 25 % | half | 75 % | 90 % | 99 %`, the index of `late.rs`: `(n - 1) * p` cut down.
pub(super) fn quantiles(v: &mut [f64]) -> String {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let mut out = format!("| {n} |");
    for pct in [5usize, 25, 50, 75, 90, 99] {
        match v.get(n.saturating_sub(1) * pct / 100) {
            Some(x) => {
                let _ = write!(out, " {x:.2} |");
            }
            None => out.push_str(" - |"),
        }
    }
    out
}

fn table(title: &str, rows: &mut [(String, Vec<f64>)]) {
    println!("\n## {title}\n\n| what | n | 5 % | 25 % | half | 75 % | 90 % | 99 % |\n|---|---|---|---|---|---|---|---|");
    for (name, v) in rows {
        println!("| {name} {}", quantiles(v));
    }
}

/// What the probe's rows hold.
#[derive(Default)]
pub(super) struct Way {
    /// `(line, burst)` → (there and back) / 2, ms.
    pub half: BTreeMap<(String, bool), Vec<f64>>,
    /// `(line, burst)` → `serverTime` less the send stamp, ms.
    pub gate: BTreeMap<(String, bool), Vec<f64>>,
    /// `(line, coin, moment)` → the burst's requests.
    pub bursts: BTreeMap<(String, String, i64), Burst>,
    /// Hour → the tightest bounds of the exchange's clock less ours, ms: `(at least, at most)`.
    pub clock: BTreeMap<i64, (f64, f64)>,
    pub bad: u64,
}

#[derive(Default)]
pub(super) struct Burst {
    /// `serverTime` less the send stamp, ms.
    pub gate: Vec<f64>,
    /// (there and back) / 2, ms.
    pub half: Vec<f64>,
}

impl Way {
    pub fn row(&mut self, line: &str) {
        let f: Vec<&str> = line.split('\t').collect();
        let [name, kind, _, coin, moment, send, recv, server, status, _, _] = f.as_slice() else {
            self.bad += 1;
            return;
        };
        let (Ok(send), Ok(recv)) = (send.parse::<i64>(), recv.parse::<i64>()) else {
            return;
        };
        if *status != "200" || recv < send {
            self.bad += 1;
            return;
        }
        let burst = *kind == "burst";
        let key = ((*name).to_string(), burst);
        let server_ns = server.parse::<i64>().ok().map(|s| s * 1_000_000);
        let half = ms((recv - send) / 2);
        let gate = server_ns.and_then(|s| ms(s - send));
        if let Some(x) = half {
            self.half.entry(key.clone()).or_default().push(x);
        }
        if let Some(x) = gate {
            self.gate.entry(key).or_default().push(x);
        }
        if let (true, Ok(t)) = (burst, moment.parse::<i64>()) {
            let b = self
                .bursts
                .entry(((*name).to_string(), (*coin).to_string(), t))
                .or_default();
            b.half.extend(half);
            b.gate.extend(gate);
        }
        // `serverTime` is cut to a whole ms and taken between send and receive: the exchange's clock less ours lies in
        // [serverTime - receive, serverTime + 1 ms - send).
        if let Some(s) = server_ns {
            if let (Some(lo), Some(hi)) = (ms(s - recv), ms(s + 1_000_000 - send)) {
                let e = self.clock.entry(send / HOUR_NS).or_insert((lo, hi));
                *e = (e.0.max(lo), e.1.min(hi));
            }
        }
    }
}

/// The prints and quotes of one moment.
#[derive(Default, Clone)]
pub(super) struct Moment {
    /// Lateness of the first print of the moment's own ms.
    pub first: Option<f64>,
    /// Lateness of the last print of the 24 ms to the moment (of its own ms when it has one).
    pub last: Option<f64>,
    /// The latest of those prints.
    pub worst: Option<f64>,
    /// Lateness of the last quote of the moment's own ms.
    pub quote: Option<f64>,
}

#[derive(Default)]
pub(super) struct Late {
    pub moments: HashMap<String, BTreeMap<i64, Moment>>,
    pub day_trades: Vec<f64>,
    pub day_quotes: Vec<f64>,
    trades: u64,
    quotes: u64,
}

impl Late {
    /// One raw print, from the probe's stamps.
    pub fn print(&mut self, sym: &str, t: i64, rx_ns: i64) {
        let Some(late) = ms(rx_ns - t * 1_000_000) else {
            return;
        };
        self.trades += 1;
        if self.trades.is_multiple_of(EVERY) {
            self.day_trades.push(late);
        }
        if let Some(of) = self.moments.get_mut(sym) {
            for (&at, m) in of.range_mut(t..t + WINDOW_MS) {
                m.last = Some(late);
                m.worst = Some(m.worst.map_or(late, |w| w.max(late)));
                if at == t && m.first.is_none() {
                    m.first = Some(late);
                }
            }
        }
    }

    /// One line of a stamp file: `coin  T  E  receive_ns`.
    pub fn stamp_line(&mut self, line: &str) {
        let mut f = line.split('\t');
        let (Some(sym), Some(t), Some(_), Some(rx)) = (f.next(), f.next(), f.next(), f.next())
        else {
            return;
        };
        if let (Ok(t), Ok(rx)) = (t.parse(), rx.parse()) {
            self.print(sym, t, rx);
        }
    }

    /// A record of the recorder's file: its best quotes (its trades are the exchange's batched aggregates, not used here).
    pub fn record(&mut self, d: Decoded) {
        let Decoded::Book { rx_ns, t, sym, .. } = d else {
            return;
        };
        let Some(late) = ms(rx_ns - t * 1_000_000) else {
            return;
        };
        self.quotes += 1;
        if self.quotes.is_multiple_of(EVERY) {
            self.day_quotes.push(late);
        }
        if let Some(m) = self.moments.get_mut(&sym).and_then(|of| of.get_mut(&t)) {
            m.quote = Some(late);
        }
    }
}

/// The data files under `root`, in name order (shard, then run).
fn data_files(root: &Path, out: &mut BTreeSet<PathBuf>) -> std::io::Result<()> {
    for e in std::fs::read_dir(root)? {
        let p = e?.path();
        if p.is_dir() {
            data_files(&p, out)?;
        } else if p.to_string_lossy().ends_with(".tsv.zst") {
            out.insert(p);
        }
    }
    Ok(())
}

/// One stamp file; `false` = it ends in the middle of a frame.
fn read_stamps(path: &Path, late: &mut Late) -> std::io::Result<bool> {
    for line in BufReader::new(zstd::Decoder::new(std::fs::File::open(path)?)?).lines() {
        let Ok(line) = line else {
            return Ok(false);
        };
        late.stamp_line(&line);
    }
    Ok(true)
}

/// One file; a file still being written ends in the middle of a frame - what was read stands, the file is counted.
fn read_file(path: &Path, late: &mut Late) -> std::io::Result<bool> {
    let lines = BufReader::new(zstd::Decoder::new(std::fs::File::open(path)?)?).lines();
    let mut dec = Decoder::new();
    for line in lines {
        let Ok(line) = line else {
            return Ok(false);
        };
        let Ok(d) = dec.line(&line) else {
            return Ok(false);
        };
        late.record(d);
    }
    Ok(true)
}

fn middle(v: &[f64]) -> Option<f64> {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    v.get(v.len().saturating_sub(1) / 2).copied()
}

/// S of each moment of `line`: the news (the last print of the ms, our clock less the exchange's) + the burst's middle `serverTime - send` (the
/// exchange's clock less ours): our clock's error leaves the sum. A burst without `serverTime` takes half of there and back; the second number counts
/// those. `half_only` = half of there and back for every burst, beside.
pub(super) fn sums(way: &Way, late: &Late, line: &str, half_only: bool) -> (Vec<f64>, usize) {
    let mut s = Vec::new();
    let mut by_half = 0;
    for ((l, coin, t), b) in &way.bursts {
        if l != line {
            continue;
        }
        let Some(news) = late
            .moments
            .get(coin)
            .and_then(|m| m.get(t))
            .and_then(|m| m.last)
        else {
            continue;
        };
        let gate = middle(&b.gate).filter(|_| !half_only);
        if let Some(w) = gate.or_else(|| middle(&b.half)) {
            by_half += usize::from(gate.is_none());
            s.push(news + w);
        }
    }
    (s, by_half)
}

/// Shares of `s` inside each flight of `life-flight.md` (a flight of `d` ms covers an arrival before `d + 1`), and the row of the half.
pub(super) fn reading(line: &str, s: &mut [f64]) -> String {
    s.sort_by(f64::total_cmp);
    let n = s.len();
    let Some(&half) = s.get(n.saturating_sub(1) / 2) else {
        return format!("{line}: no moment with both the news and a way");
    };
    let mut shares = String::new();
    for (d, pct) in FLIGHTS {
        let inside = s.iter().filter(|x| **x < d + 1.0).count();
        let _ = write!(
            shares,
            " {d:.0} ms ({pct} %): {} of 100;",
            (inside * 100 + n / 2) / n
        );
    }
    let row = if n < MIN_MOMENTS {
        format!("fewer than {MIN_MOMENTS} moments: no row is named")
    } else {
        FLIGHTS.iter().find(|(d, _)| half < d + 1.0).map_or_else(
            || "later than 8 ms: below 105 %, no row".to_string(),
            |(d, pct)| format!("at most the row of {d:.0} ms = {pct} % of the deposit"),
        )
    };
    format!("{line}: {n} moments, half {half:.2} ms, {row}; inside{shares}")
}

/// Requests that left no row and other troubles, counted by event and line.
pub(super) fn troubles(lines: impl Iterator<Item = String>) -> BTreeMap<(String, String), u64> {
    let mut n = BTreeMap::new();
    for line in lines {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        let text = |k: &str| v.get(k).and_then(serde_json::Value::as_str).unwrap_or("");
        let event = text("event");
        if matches!(
            event,
            "request_failed"
                | "connect_failed"
                | "feed_lost"
                | "weight_backoff"
                | "rate_guard"
                | "ws_time_refused"
                | "refused"
                | "prints_write_failed"
        ) {
            *n.entry((event.to_string(), text("line").to_string()))
                .or_default() += 1;
        }
    }
    n
}

fn print_troubles(dir: &Path) -> std::io::Result<()> {
    let file = std::fs::File::open(dir.join("probe-events.jsonl"))?;
    let lines: Vec<String> = BufReader::new(file).lines().collect::<Result<_, _>>()?;
    let n = troubles(lines.into_iter());
    println!(
        "\nrequests and lines that failed (event, line: count): {}",
        if n.is_empty() { "none" } else { "" }
    );
    for ((event, line), c) in n {
        println!("- {event} {line}: {c}");
    }
    Ok(())
}

fn print_clock(way: &Way) {
    let hours = way.clock.len();
    let lo = way
        .clock
        .values()
        .map(|b| b.0)
        .fold(f64::INFINITY, f64::min);
    let hi = way
        .clock
        .values()
        .map(|b| b.1)
        .fold(f64::NEG_INFINITY, f64::max);
    let crossed = way.clock.values().filter(|b| b.0 > b.1).count();
    let width: Vec<f64> = way.clock.values().map(|b| b.1 - b.0).collect();
    if let Some(w) = middle(&width) {
        println!("\nThe exchange's clock less ours, the tightest bound of each hour ({hours} hours): from {lo:.2} to {hi:.2} ms; the middle hour is {w:.2} ms wide; hours where the bounds cross: {crossed}");
    }
}

/// The clock log: `|offset|` of each line, ms (column 5 of `chronyc -c tracking` = the offset in seconds, after our epoch column).
pub(super) fn clock_ms(line: &str) -> Option<f64> {
    line.split(',')
        .nth(5)?
        .parse::<f64>()
        .ok()
        .map(|s| s.abs() * 1_000.0)
}

pub fn read(args: &ReadArgs) -> anyhow::Result<()> {
    let mut way = Way::default();
    let probe = std::fs::File::open(args.probe.join("probe.tsv"))?;
    for line in BufReader::new(probe).lines().skip(1) {
        way.row(&line?);
    }
    let kind = |b: bool| if b { "rush" } else { "steady" };
    let mut rows: Vec<(String, Vec<f64>)> = way
        .half
        .iter()
        .map(|((l, b), v)| (format!("{l}, {}: there and back / 2", kind(*b)), v.clone()))
        .collect();
    rows.extend(
        way.gate
            .iter()
            .map(|((l, b), v)| (format!("{l}, {}: serverTime - send", kind(*b)), v.clone())),
    );
    table("The way of a request, ms", &mut rows);
    println!("\nrows without a 200 and two stamps: {}", way.bad);
    print_troubles(&args.probe)?;
    print_clock(&way);

    let mut late = Late::default();
    for (_, coin, t) in way.bursts.keys() {
        late.moments
            .entry(coin.clone())
            .or_default()
            .entry(*t)
            .or_default();
    }
    let mut cut = 0u64;
    let mut stamps = BTreeSet::new();
    data_files(&args.probe, &mut stamps)?;
    for f in &stamps {
        if !read_stamps(f, &mut late)? {
            cut += 1;
        }
    }
    let mut files = BTreeSet::new();
    data_files(&args.rec, &mut files)?;
    for f in &files {
        if !read_file(f, &mut late)? {
            cut += 1;
        }
    }
    let all: Vec<Moment> = late
        .moments
        .values()
        .flat_map(|m| m.values().cloned())
        .collect();
    let of = |f: fn(&Moment) -> Option<f64>| all.iter().filter_map(f).collect::<Vec<f64>>();
    table(
        "Lateness, ms (arrival less the trade time): raw prints by the probe, best quotes by the recorder",
        &mut [
            (
                "the whole run, every 20th print".into(),
                std::mem::take(&mut late.day_trades),
            ),
            ("last print of the moment's ms".into(), of(|m| m.last)),
            ("first print of the moment's ms".into(), of(|m| m.first)),
            (
                "the latest print of the 24 ms to the moment".into(),
                of(|m| m.worst),
            ),
            (
                "the whole run, every 20th quote".into(),
                std::mem::take(&mut late.day_quotes),
            ),
            ("last quote of the moment's ms".into(), of(|m| m.quote)),
        ],
    );
    println!(
        "\nfiles {} + {}, cut short (still open) {cut}; prints {}, quotes {}; moments {}",
        stamps.len(),
        files.len(),
        late.trades,
        late.quotes,
        all.len()
    );

    println!("\n## The reading rule: news (last print of the ms) + serverTime - send (the burst's middle)\n");
    let lines: BTreeSet<&String> = way.bursts.keys().map(|(l, _, _)| l).collect();
    for line in &lines {
        let (mut s, by_half) = sums(&way, &late, line, false);
        println!(
            "- {} [{by_half} of them by half of there and back: no serverTime]",
            reading(line, &mut s)
        );
    }
    println!(
        "\nBeside it, not the rule (it keeps our clock's error): news + half of there and back\n"
    );
    for line in &lines {
        let (mut s, _) = sums(&way, &late, line, true);
        println!("- {}", reading(line, &mut s));
    }

    if let Some(p) = &args.clock {
        let mut off = Vec::new();
        for line in BufReader::new(std::fs::File::open(p)?).lines() {
            off.extend(clock_ms(&line?));
        }
        table(
            "The clock's offset from Google's time server, ms (absolute)",
            &mut [("once a minute".into(), off)],
        );
    }
    Ok(())
}
