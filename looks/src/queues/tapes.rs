//! Our tapes: several connections of one machine, each with every coin. One TCP stream keeps the order of the writes, so a
//! late print that another coin's later trade overtook was still unsent when that trade went out: that coin's own queue at
//! the sender. A late print nothing overtook, with later trades of others waiting behind it: the whole stream stood.

use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{ensure, Context, Result};

use super::{pct, quantile, sorted};

/// Bytes a print takes on the wire: a combined-stream `trade` message is about 190, WebSocket and TLS framing about 26.
pub const BYTES: usize = 216;
/// A later trade of another coin by this many ms that arrived first has overtaken.
const AHEAD_MS: i64 = 3;
/// The other line's print is on time at this lateness or less.
const ON_TIME_MS: f64 = 3.0;
/// The first seconds of a recording are left out.
const SKIP_US: i64 = 3_000_000;

#[derive(Clone, Copy, Debug)]
pub struct Print {
    pub coin: u32,
    /// the trade's ms, the exchange's event ms, the arrival in µs
    pub t: i64,
    pub e: i64,
    pub a: i64,
}

/// A coin's trades of one ms on one line.
#[derive(Clone, Copy, Debug)]
pub struct Ms {
    /// places in the line's order of the first and the last print
    pub first: usize,
    pub a: i64,
    pub e: i64,
    pub n: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// other coins' later trades came first: by this many ms of trade time at most
    Overtaken(i64),
    /// nothing overtook, and later trades of other coins came behind it
    Stood,
    /// no other coin traded while it was out
    Alone,
}

pub struct Line {
    pub ms: BTreeMap<(u32, i64), Ms>,
    coin_ts: HashMap<u32, Vec<i64>>,
    /// (trade ms, coin, place) by trade ms
    by_t: Vec<(i64, u32, usize)>,
    /// before each place: the latest trade ms, its coin, and the latest of another coin
    ahead: Vec<(i64, u32, i64)>,
    pub arrivals: Vec<i64>,
    /// arrivals of the prints that were on time
    on_time: Vec<i64>,
}

pub fn late_ms(a: i64, t: i64) -> f64 {
    f64_from_i64(a - t * 1_000) / 1_000.0
}

impl Line {
    pub fn new(prints: &[Print]) -> Self {
        let mut ms: BTreeMap<(u32, i64), Ms> = BTreeMap::new();
        let mut coin_ts: HashMap<u32, Vec<i64>> = HashMap::new();
        let mut by_t = Vec::with_capacity(prints.len());
        let mut ahead = Vec::with_capacity(prints.len());
        let mut best = (i64::MIN, u32::MAX, i64::MIN);
        let mut arrivals = Vec::with_capacity(prints.len());
        let mut on_time = Vec::new();
        for (place, p) in prints.iter().enumerate() {
            ahead.push(best);
            if p.coin == best.1 {
                best.0 = best.0.max(p.t);
            } else if p.t > best.0 {
                best = (p.t, p.coin, best.0);
            } else {
                best.2 = best.2.max(p.t);
            }
            let m = ms.entry((p.coin, p.t)).or_insert(Ms {
                first: place,
                a: p.a,
                e: p.e,
                n: 0,
            });
            m.a = m.a.max(p.a);
            m.e = m.e.max(p.e);
            m.n += 1;
            coin_ts.entry(p.coin).or_default().push(p.t);
            by_t.push((p.t, p.coin, place));
            arrivals.push(p.a);
            if late_ms(p.a, p.t) <= ON_TIME_MS {
                on_time.push(p.a);
            }
        }
        for v in coin_ts.values_mut() {
            v.sort_unstable();
        }
        by_t.sort_unstable();
        arrivals.sort_unstable();
        on_time.sort_unstable();
        Self {
            ms,
            coin_ts,
            by_t,
            ahead,
            arrivals,
            on_time,
        }
    }

    /// The coin's prints stamped in the 24 ms to `t`.
    pub fn crowd(&self, coin: u32, t: i64) -> usize {
        self.coin_ts.get(&coin).map_or(0, |v| {
            v.partition_point(|&x| x <= t) - v.partition_point(|&x| x < t - 23)
        })
    }

    fn range(&self, from: i64, to: i64) -> &[(i64, u32, usize)] {
        let lo = self.by_t.partition_point(|x| x.0 < from);
        let hi = self.by_t.partition_point(|x| x.0 <= to);
        self.by_t.get(lo..hi).unwrap_or(&[])
    }

    pub fn kind(&self, coin: u32, t: i64, m: &Ms) -> Kind {
        let over = self.ahead.get(m.first).map_or(
            i64::MIN,
            |&(best, c, other)| {
                if c == coin {
                    other
                } else {
                    best
                }
            },
        );
        if over >= t + AHEAD_MS {
            return Kind::Overtaken(over - t);
        }
        let until = m.a.div_euclid(1_000) - 2;
        let behind = self
            .range(t + AHEAD_MS, until)
            .iter()
            .any(|&(_, c, place)| c != coin && place > m.first);
        if behind {
            Kind::Stood
        } else {
            Kind::Alone
        }
    }

    /// Other coins' ms of trade time `t - 1 ..= t + 1`: how many, and how many of them `thr` ms late too.
    fn beside(&self, coin: u32, t: i64, thr: f64) -> (usize, usize) {
        let mut seen: Vec<(u32, i64)> = self
            .range(t - 1, t + 1)
            .iter()
            .filter(|x| x.1 != coin)
            .map(|x| (x.1, x.0))
            .collect();
        seen.sort_unstable();
        seen.dedup();
        let late = seen
            .iter()
            .filter(|k| self.ms.get(k).is_some_and(|m| late_ms(m.a, k.1) >= thr))
            .count();
        (seen.len(), late)
    }

    /// Prints this line delivered a ms between `from` and `to`, µs.
    fn rate(&self, from: i64, to: i64) -> Option<f64> {
        (to - from >= 2_000).then(|| {
            let n = self.arrivals.partition_point(|&x| x < to)
                - self.arrivals.partition_point(|&x| x < from);
            f64_from_usize(n) / (f64_from_i64(to - from) / 1_000.0)
        })
    }

    /// The longest stretch of `from ..= to`, µs, in which the line delivered nothing, as a share of it.
    pub fn silence(&self, from: i64, to: i64) -> Option<f64> {
        (to - from >= 2_000).then(|| {
            let lo = self.arrivals.partition_point(|&x| x < from);
            let hi = self.arrivals.partition_point(|&x| x < to);
            let (mut last, mut most) = (from, 0);
            for &a in self.arrivals.get(lo..hi).unwrap_or(&[]) {
                most = most.max(a - last);
                last = a;
            }
            f64_from_i64(most.max(to - last)) / f64_from_i64(to - from)
        })
    }

    fn heard_on_time(&self, from: i64, to: i64) -> bool {
        let at = self.on_time.partition_point(|&x| x < from);
        self.on_time.get(at).is_some_and(|&x| x <= to)
    }
}

/// Reads one connection's files in their order; a recording cut off at its end is read to there.
fn load(dir: &Path, coins: &mut HashMap<String, u32>) -> Result<Vec<Print>> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| dir.display().to_string())?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<_>>()?;
    files.retain(|p| {
        p.file_name().is_some_and(|n| {
            let n = n.to_string_lossy();
            n.starts_with("prints-") && n.ends_with(".tsv.zst")
        })
    });
    files.sort();
    ensure!(!files.is_empty(), "{}: no prints-*.tsv.zst", dir.display());
    let mut out = Vec::new();
    let mut start = None;
    for file in files {
        let mut child = Command::new("zstd")
            .arg("-dcq")
            .arg(&file)
            .stdout(Stdio::piped())
            .spawn()
            .context("zstd")?;
        let text = BufReader::new(child.stdout.take().context("zstd: no pipe")?);
        for row in text.split(b'\n') {
            let row = row?;
            let Some(p) = parse(&String::from_utf8_lossy(&row), coins) else {
                continue;
            };
            let from = *start.get_or_insert(p.a);
            if p.a > from + SKIP_US {
                out.push(p);
            }
        }
        if !child.wait()?.success() {
            println!("cut off at the end, read to there\t{}", file.display());
        }
    }
    Ok(out)
}

/// `coin, trade ms, event ms, arrival ns`.
fn parse(row: &str, coins: &mut HashMap<String, u32>) -> Option<Print> {
    let mut f = row.split('\t');
    let (coin, t, e, ns) = (f.next()?, f.next()?, f.next()?, f.next()?);
    if f.next().is_some() {
        return None;
    }
    let next = u32::try_from(coins.len()).ok()?;
    let coin = match coins.get(coin) {
        Some(&c) => c,
        None => *coins.entry(coin.to_owned()).or_insert(next),
    };
    Some(Print {
        coin,
        t: t.parse().ok()?,
        e: e.parse().ok()?,
        a: ns.parse::<i64>().ok()?.div_euclid(1_000),
    })
}

/// The late coin-ms of one class, gathered over the lines.
#[derive(Default)]
struct Class {
    overtaken: Vec<f64>,
    stood: usize,
    alone: usize,
    /// of those that stood or stood alone: another line heard a print on time meanwhile, over those long enough to ask
    elsewhere: (usize, usize),
    before_e: Vec<f64>,
    after_e: Vec<f64>,
    /// prints delivered a ms while it was out, by kind: stood, overtaken
    rate: [Vec<f64>; 2],
    /// of those that stood: the share of the time out in which the line was silent in one piece
    silence: Vec<f64>,
    /// other coins of the same ms, and those of them late too
    beside: (usize, usize),
}

impl Class {
    fn n(&self) -> usize {
        self.overtaken.len() + self.stood + self.alone
    }

    fn row(self, name: &str) {
        let n = self.n();
        let q = |v: Vec<f64>, p| quantile(&sorted(v), p);
        let [stood_rate, over_rate] = self.rate;
        println!(
            "{name}\tn {n}\tovertaken {:.0}%\tstood {:.0}%\talone {:.0}%\tovertaken by ms half {:.0}\tsame ms others {} late too {:.0}%\t\
before E half {:.2} 90% {:.2}\tafter E half {:.2} 90% {:.2}\tanother line on time meanwhile {:.0}% of {}\t\
prints a ms while out, half: stood {:.1} overtaken {:.1}\t\
stood: longest silence over the time out, half {:.2}, over half of it in {:.0}% of {}",
            pct(self.overtaken.len(), n),
            pct(self.stood, n),
            pct(self.alone, n),
            q(self.overtaken.clone(), 0.5),
            self.beside.0,
            pct(self.beside.1, self.beside.0),
            q(self.before_e.clone(), 0.5),
            q(self.before_e.clone(), 0.9),
            q(self.after_e.clone(), 0.5),
            q(self.after_e.clone(), 0.9),
            pct(self.elsewhere.0, self.elsewhere.1),
            self.elsewhere.1,
            q(stood_rate, 0.5),
            q(over_rate, 0.5),
            q(self.silence.clone(), 0.5),
            pct(
                self.silence.iter().filter(|&&x| x > 0.5).count(),
                self.silence.len()
            ),
            self.silence.len(),
        );
    }
}

/// `(lowest lateness, fewest prints of the coin in 24 ms)`.
const CLASSES: [(f64, usize); 6] = [
    (8.0, 0),
    (8.0, 300),
    (16.0, 0),
    (16.0, 300),
    (50.0, 0),
    (5.0, 0),
];

fn class_of(lines: &[Line], at: usize, thr: f64, crowd: usize, out: &mut Class) {
    let Some(line) = lines.get(at) else { return };
    for (&(coin, t), m) in &line.ms {
        let late = late_ms(m.a, t);
        if late < thr || (crowd > 0 && line.crowd(coin, t) < crowd) {
            continue;
        }
        let kind = line.kind(coin, t, m);
        let (others, too) = line.beside(coin, t, thr);
        out.beside = (out.beside.0 + others, out.beside.1 + too);
        out.before_e.push(f64_from_i64(m.e - t));
        out.after_e.push(late_ms(m.a, m.e));
        let (from, to) = ((t + AHEAD_MS) * 1_000, m.a - 300);
        match kind {
            Kind::Overtaken(by) => {
                out.overtaken.push(f64_from_i64(by));
                out.rate[1].extend(line.rate(from, to));
            }
            Kind::Stood => {
                out.stood += 1;
                out.rate[0].extend(line.rate(from, to));
                out.silence.extend(line.silence(from, m.a - 300));
            }
            Kind::Alone => out.alone += 1,
        }
        if !matches!(kind, Kind::Overtaken(_)) && m.a - (t + 5) * 1_000 >= 1_000 {
            let heard = lines
                .iter()
                .enumerate()
                .any(|(i, l)| i != at && l.heard_on_time((t + 5) * 1_000, m.a - 500));
            out.elsewhere = (out.elsewhere.0 + usize::from(heard), out.elsewhere.1 + 1);
        }
    }
}

/// The coin-ms every line heard with the same prints: how many lines were late, and of those late on all how they waited.
fn across(lines: &[Line], thr: f64, crowd: usize) {
    let Some(first) = lines.first() else { return };
    let mut late_on = vec![0_usize; lines.len() + 1];
    let (mut over, mut stood, mut mixed) = (0_usize, 0_usize, 0_usize);
    for (&(coin, t), m) in &first.ms {
        let all: Vec<(&Line, Ms)> = lines
            .iter()
            .filter_map(|l| l.ms.get(&(coin, t)).map(|x| (l, *x)))
            .filter(|x| x.1.n == m.n)
            .collect();
        if all.len() != lines.len() || (crowd > 0 && first.crowd(coin, t) < crowd) {
            continue;
        }
        let late: Vec<&(&Line, Ms)> = all.iter().filter(|x| late_ms(x.1.a, t) >= thr).collect();
        if let Some(x) = late_on.get_mut(late.len()) {
            *x += 1;
        }
        if late.len() == lines.len() {
            let kinds: Vec<Kind> = late.iter().map(|(l, m)| l.kind(coin, t, m)).collect();
            let n = kinds
                .iter()
                .filter(|k| matches!(k, Kind::Overtaken(_)))
                .count();
            if n == kinds.len() {
                over += 1;
            } else if n == 0 {
                stood += 1;
            } else {
                mixed += 1;
            }
        }
    }
    let heard: usize = late_on.iter().sum();
    let any = heard - late_on.first().copied().unwrap_or(0);
    let by: Vec<String> = late_on
        .iter()
        .enumerate()
        .skip(1)
        .map(|(k, n)| format!("{k} lines {n}"))
        .collect();
    println!(
        "across\tover {thr} ms, {crowd}+ prints\tcoin-ms late on some line {any}\t{}\tlate on all: overtaken on all {over}, on none {stood}, on some {mixed}",
        by.join("\t")
    );
}

/// Each minute's lateness of the copy that came first, by prints: the quantiles of the whole tape and of the worst minutes.
fn minutes(lines: &[Line]) {
    let Some(first) = lines.first() else { return };
    let mut by: BTreeMap<i64, Vec<(f64, usize)>> = BTreeMap::new();
    for (&(coin, t), m) in &first.ms {
        let late = lines
            .iter()
            .filter_map(|l| l.ms.get(&(coin, t)))
            .map(|x| late_ms(x.a, t))
            .fold(f64::INFINITY, f64::min);
        by.entry(t.div_euclid(60_000))
            .or_default()
            .push((late, m.n));
    }
    let weighted = |v: &[(f64, usize)]| {
        sorted(
            v.iter()
                .flat_map(|&(l, n)| std::iter::repeat_n(l, n))
                .collect(),
        )
    };
    let mut rows: Vec<(f64, i64, String)> = by
        .iter()
        .map(|(&minute, v)| {
            let w = weighted(v);
            let text = format!(
                "prints {}\thalf {:.2}\t90% {:.2}\t99% {:.2}",
                w.len(),
                quantile(&w, 0.5),
                quantile(&w, 0.9),
                quantile(&w, 0.99)
            );
            (quantile(&w, 0.99), minute, text)
        })
        .collect();
    let p99 = sorted(rows.iter().map(|x| x.0).collect());
    println!(
        "minutes\t{}\t99% of a minute: half {:.2}, 9 in 10 under {:.2}, worst {:.2}",
        rows.len(),
        quantile(&p99, 0.5),
        quantile(&p99, 0.9),
        quantile(&p99, 1.0)
    );
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, minute, text) in rows.iter().take(5) {
        let m = minute.rem_euclid(1_440);
        println!(
            "worst minute\t{:02}:{:02}\t{text}",
            m.div_euclid(60),
            m.rem_euclid(60)
        );
    }
}

/// What the machine took in: prints, bytes and kernel stamps in bins of all lines together, and the late share by the load.
fn load_of_machine(lines: &[Line]) {
    let mut all: Vec<i64> = lines
        .iter()
        .flat_map(|l| l.arrivals.iter().copied())
        .collect();
    all.sort_unstable();
    let bins = |width: i64| {
        let mut by: BTreeMap<i64, (usize, usize, i64)> = BTreeMap::new();
        for &a in &all {
            let b = by.entry(a.div_euclid(width)).or_insert((0, 0, i64::MIN));
            b.0 += 1;
            if a != b.2 {
                b.1 += 1;
                b.2 = a;
            }
        }
        by
    };
    let seconds = match (all.first(), all.last()) {
        (Some(a), Some(b)) => f64_from_i64(b - a) / 1e6,
        _ => 0.0,
    };
    println!(
        "machine\t{} prints on all lines in {seconds:.0} s, {:.2} Mbit/s at {BYTES} B a print",
        all.len(),
        f64_from_usize(all.len() * BYTES) * 8.0 / seconds / 1e6
    );
    for (name, width) in [("10 ms", 10_000), ("100 ms", 100_000), ("1 s", 1_000_000)] {
        let by = bins(width);
        let n = sorted(by.values().map(|x| f64_from_usize(x.0)).collect());
        let stamps = sorted(by.values().map(|x| f64_from_usize(x.1)).collect());
        let kb = |prints: f64| prints * f64_from_usize(BYTES) / 1_000.0;
        println!(
            "bin {name}\tprints half {:.0}, 99.9% {:.0}, most {:.0}\tkB half {:.1}, 99.9% {:.0}, most {:.0}\tkernel stamps 99.9% {:.0}, most {:.0}",
            quantile(&n, 0.5),
            quantile(&n, 0.999),
            quantile(&n, 1.0),
            kb(quantile(&n, 0.5)),
            kb(quantile(&n, 0.999)),
            kb(quantile(&n, 1.0)),
            quantile(&stamps, 0.999),
            quantile(&stamps, 1.0),
        );
    }
    let by = bins(10_000);
    let load = sorted(by.values().map(|x| f64_from_usize(x.0)).collect());
    let cuts = [
        0.0,
        quantile(&load, 0.5),
        quantile(&load, 0.9),
        quantile(&load, 0.99),
        quantile(&load, 0.999),
        f64::INFINITY,
    ];
    let mut share = [(0_usize, 0_usize); 5];
    let Some(first) = lines.first() else { return };
    for (&(_, t), m) in &first.ms {
        // the load of the 10 ms the print set out in
        let here = by.get(&(t * 1_000).div_euclid(10_000)).map_or(0, |x| x.0);
        let here = f64_from_usize(here);
        let class = cuts
            .windows(2)
            .position(|w| matches!(w, [a, b] if here >= *a && here < *b));
        if let Some(s) = class.and_then(|i| share.get_mut(i)) {
            s.0 += 1;
            s.1 += usize::from(late_ms(m.a, t) >= 8.0);
        }
    }
    for (w, (n, late)) in cuts.windows(2).zip(share) {
        if let [a, b] = w {
            println!(
                "load of the 10 ms of the trade, {a:.0} - {b:.0} prints on all lines\tcoin-ms of the first line {n}\t8 ms late {:.1}%",
                pct(late, n)
            );
        }
    }
}

pub fn run(dirs: &[PathBuf]) -> Result<()> {
    let mut coins = HashMap::new();
    let mut tapes = Vec::new();
    for dir in dirs {
        tapes.push(load(dir, &mut coins)?);
    }
    // the span every line holds
    let lo = tapes
        .iter()
        .filter_map(|v| v.iter().map(|p| p.t).min())
        .max()
        .context("no prints")?
        + 1_000;
    let hi = tapes
        .iter()
        .filter_map(|v| v.iter().map(|p| p.t).max())
        .min()
        .context("no prints")?
        - 1_000;
    for tape in &mut tapes {
        tape.retain(|p| p.t > lo && p.t < hi);
    }
    let lines: Vec<Line> = tapes.iter().map(|v| Line::new(v)).collect();
    println!(
        "lines {}\tcoins {}\thours {:.2}\tprints {}",
        lines.len(),
        coins.len(),
        f64_from_i64(hi - lo) / 3.6e6,
        tapes
            .iter()
            .map(|v| v.len().to_string())
            .collect::<Vec<_>>()
            .join(" / ")
    );
    let every: Vec<f64> = sorted(
        lines
            .iter()
            .flat_map(|l| l.ms.iter().map(|(&(_, t), m)| f64_from_i64(m.e - t)))
            .collect(),
    );
    println!(
        "E - T, every coin-ms\thalf {:.2}\t90% {:.2}\t99% {:.2}",
        quantile(&every, 0.5),
        quantile(&every, 0.9),
        quantile(&every, 0.99)
    );
    for (thr, crowd) in CLASSES {
        let mut pooled = Class::default();
        for at in 0..lines.len() {
            class_of(&lines, at, thr, crowd, &mut pooled);
        }
        pooled.row(&format!("late {thr} ms, {crowd}+ prints, all lines"));
    }
    for at in 0..lines.len() {
        let mut one = Class::default();
        class_of(&lines, at, 8.0, 0, &mut one);
        one.row(&format!("late 8 ms, line {}", at + 1));
    }
    for (thr, crowd) in [(8.0, 0), (8.0, 300), (16.0, 0), (50.0, 0)] {
        across(&lines, thr, crowd);
    }
    minutes(&lines);
    load_of_machine(&lines);
    Ok(())
}
