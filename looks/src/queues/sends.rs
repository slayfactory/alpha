//! The vendor's days with arrival stamps (a recorder in Tokyo, not our machine) at live's sends: was the send's news late,
//! were other coins of the same ms late too, and did the exchange make the event late or did it leave late. The vendor's
//! connections are not known, so a later trade of another coin heard first says only that the recorder took others in.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::Path;

use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{Context, Result};
use flate2::read::MultiGzDecoder;

use super::{pct, quantile, sorted};

pub const DAY_MS: i64 = 86_400_000;
/// The prints kept about a moment, ms before and after it.
const BEFORE: i64 = 40;
const AFTER: i64 = 400;

/// A coin's day: (trade ms, arrival µs) in the file's order.
pub type Tape = Vec<(i64, i64)>;

/// The coin of `trades-COIN-DAY.csv.gz`, and its day.
pub fn named(name: &str) -> Option<(String, i64)> {
    let (coin, day) = name
        .strip_prefix("trades-")?
        .strip_suffix(".csv.gz")?
        .rsplit_once('-')?;
    Some((coin.to_owned(), day.parse().ok()?))
}

/// `exchange,symbol,timestamp µs,local µs,...`.
pub fn row(line: &str) -> Option<(i64, i64)> {
    let mut f = line.split(',').skip(2);
    let t: i64 = f.next()?.parse().ok()?;
    Some((t.div_euclid(1_000), f.next()?.parse().ok()?))
}

/// Whether `t` lies about one of the sorted `moments`.
pub fn near(moments: &[i64], t: i64) -> bool {
    let at = moments.partition_point(|&m| m < t - AFTER);
    moments.get(at).is_some_and(|&m| m <= t + BEFORE)
}

/// Every coin's prints of the days asked, kept about the moments of that day.
pub fn days(
    dir: &Path,
    moments: &BTreeMap<i64, Vec<i64>>,
) -> Result<BTreeMap<i64, HashMap<String, Tape>>> {
    let mut out: BTreeMap<i64, HashMap<String, Tape>> = BTreeMap::new();
    for entry in std::fs::read_dir(dir).with_context(|| dir.display().to_string())? {
        let entry = entry?;
        let Some((coin, day)) = named(&entry.file_name().to_string_lossy()) else {
            continue;
        };
        let Some(at) = moments.get(&day) else {
            continue;
        };
        let path = entry.path();
        let file = std::fs::File::open(&path).with_context(|| path.display().to_string())?;
        let mut tape = Vec::new();
        for line in BufReader::new(MultiGzDecoder::new(file)).lines() {
            let line = line.with_context(|| path.display().to_string())?;
            if let Some((t, a)) = row(&line) {
                if near(at, t) {
                    tape.push((t, a));
                }
            }
        }
        out.entry(day).or_default().insert(coin, tape);
    }
    Ok(out)
}

/// The last print of `(send - 24, send]` in the file's order: its trade ms and arrival.
pub fn news(tape: &Tape, send: i64) -> Option<(i64, i64)> {
    tape.iter()
        .rfind(|p| p.0 <= send && p.0 > send - 24)
        .copied()
}

pub fn late_ms(p: (i64, i64)) -> f64 {
    f64_from_i64(p.1 - p.0 * 1_000) / 1_000.0
}

/// What the other coins of the day did while the print was late.
#[derive(Debug, Default, PartialEq)]
pub struct Others {
    /// lateness of their prints of trade ms `t - 1 ..= t + 1`, a coin's last of a ms
    pub same_ms: Vec<f64>,
    /// of those that traded at `t + 3` or later and before the late print came: how many came before it, how many after
    pub before: usize,
    pub behind: usize,
}

pub fn others(day: &HashMap<String, Tape>, coin: &str, own: (i64, i64)) -> Others {
    let (t, a) = own;
    let mut out = Others::default();
    for (_, tape) in day.iter().filter(|x| x.0 != coin) {
        let mut same: BTreeMap<i64, i64> = BTreeMap::new();
        for &(u, b) in tape {
            if (t - 1..=t + 1).contains(&u) {
                let x = same.entry(u).or_insert(b);
                *x = (*x).max(b);
            }
            if u >= t + 3 && u <= a.div_euclid(1_000) - 2 {
                if b < a {
                    out.before += 1;
                } else {
                    out.behind += 1;
                }
            }
        }
        out.same_ms.extend(same.into_iter().map(late_ms));
    }
    out.same_ms.sort_by(f64::total_cmp);
    out
}

struct Send {
    coin: String,
    t: i64,
    day: i64,
}

/// Live's sends, each coin and send ms once.
fn sends(path: &Path) -> Result<Vec<Send>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("no head")?.split('\t').collect();
    let place = |name: &str| {
        head.iter()
            .position(|x| *x == name)
            .with_context(|| format!("no column {name}"))
    };
    let (coin, t, day) = (place("coin")?, place("t_send")?, place("day")?);
    let mut seen = BTreeSet::new();
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        let cell = |i: usize| f.get(i).copied().context("a short row");
        seen.insert((
            cell(day)?.parse::<i64>()?,
            cell(coin)?.to_owned(),
            cell(t)?.parse::<i64>()?,
        ));
    }
    Ok(seen
        .into_iter()
        .map(|(day, coin, t)| Send { coin, t, day })
        .collect())
}

/// The event time of the trade of ms `t` in a raw minute: `2026-..Z {"stream":"x@trade","data":{"E":..,"T":..}}`.
pub fn event_of(text: &str, t: i64) -> Option<(i64, usize)> {
    text.lines()
        .filter(|l| l.contains("@trade\""))
        .filter_map(|l| {
            let json = l.split_once(' ')?.1;
            let v: serde_json::Value = serde_json::from_str(json).ok()?;
            let d = v.get("data")?;
            (d.get("T")?.as_i64()? == t).then(|| Some((d.get("E")?.as_i64()?, json.len())))?
        })
        .max_by_key(|x| x.0)
}

fn raw_event(dir: &Path, coin: &str, t: i64) -> Option<(i64, usize)> {
    let path = dir.join(format!("{coin}-{}.gz", t.div_euclid(60_000)));
    let file = std::fs::File::open(path).ok()?;
    let mut text = String::new();
    std::io::Read::read_to_string(&mut MultiGzDecoder::new(file), &mut text).ok()?;
    event_of(&text, t)
}

#[derive(Default)]
struct Row {
    n: usize,
    /// other coins of the same ms: sends with any, with their middle one late by the row's line, their lateness
    with: usize,
    too: usize,
    same: Vec<f64>,
    /// sends with others after: nothing of theirs came before the late print, and something did
    stood: usize,
    overtaken: usize,
    before_e: Vec<f64>,
    after_e: Vec<f64>,
}

impl Row {
    fn take(&mut self, o: &Others, thr: f64, split: Option<(f64, f64)>) {
        self.n += 1;
        if !o.same_ms.is_empty() {
            self.with += 1;
            self.too += usize::from(quantile(&o.same_ms, 0.5) >= thr);
            self.same.extend_from_slice(&o.same_ms);
        }
        if o.before > 0 {
            self.overtaken += 1;
        } else if o.behind > 0 {
            self.stood += 1;
        }
        if let Some((b, a)) = split {
            self.before_e.push(b);
            self.after_e.push(a);
        }
    }

    fn print(self, name: &str) {
        let q = |v: Vec<f64>, p| quantile(&sorted(v), p);
        println!(
            "{name}\tn {}\twith other coins in the ms {}\ttheir middle late too {}\ttheir lateness half {:.2} 90% {:.2}\t\
others heard first {:.0}%\tonly behind {:.0}%\tneither {:.0}%\traw minute {}: before E half {:.2} 90% {:.2}, after E half {:.2} 90% {:.2}",
            self.n,
            self.with,
            self.too,
            q(self.same.clone(), 0.5),
            q(self.same.clone(), 0.9),
            pct(self.overtaken, self.n),
            pct(self.stood, self.n),
            pct(self.n - self.overtaken - self.stood, self.n),
            self.before_e.len(),
            q(self.before_e.clone(), 0.5),
            q(self.before_e.clone(), 0.9),
            q(self.after_e.clone(), 0.5),
            q(self.after_e.clone(), 0.9),
        );
    }
}

/// `(lowest lateness, name)`.
const ROWS: [(f64, &str); 4] = [
    (0.0, "all sends"),
    (5.0, "5 ms and later"),
    (8.0, "8 ms and later"),
    (16.0, "16 ms and later"),
];

pub fn run(sends_tsv: &Path, dir: &Path, raw: Option<&Path>, out: &Path) -> Result<()> {
    let sends = sends(sends_tsv)?;
    let mut moments: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    for s in &sends {
        moments.entry(s.day).or_default().push(s.t);
    }
    for v in moments.values_mut() {
        v.sort_unstable();
    }
    let tapes = days(dir, &moments)?;
    let mut rows: Vec<Row> = ROWS.iter().map(|_| Row::default()).collect();
    let mut table = String::from(
        "coin\tsend\tlate_ms\tothers_ms\tothers_half\tothers_before\tothers_behind\tE_minus_T\n",
    );
    let (mut no_print, mut bytes) = (0_usize, Vec::new());
    for s in &sends {
        let Some(day) = tapes.get(&s.day) else {
            no_print += 1;
            continue;
        };
        let Some(own) = day.get(&s.coin).and_then(|t| news(t, s.t)) else {
            no_print += 1;
            continue;
        };
        let late = late_ms(own);
        let o = others(day, &s.coin, own);
        let event = raw.and_then(|d| raw_event(d, &s.coin, own.0));
        bytes.extend(event.map(|x| f64_from_usize(x.1)));
        let split = event.map(|(e, _)| (f64_from_i64(e - own.0), late - f64_from_i64(e - own.0)));
        for (row, (thr, _)) in rows.iter_mut().zip(ROWS) {
            if late >= thr {
                row.take(&o, thr.max(5.0), split);
            }
        }
        let _ = writeln!(
            table,
            "{}\t{}\t{late:.3}\t{}\t{:.3}\t{}\t{}\t{}",
            s.coin,
            s.t,
            o.same_ms.len(),
            quantile(&o.same_ms, 0.5),
            o.before,
            o.behind,
            split.map_or_else(|| "-".to_owned(), |x| format!("{:.0}", x.0)),
        );
    }
    std::fs::write(out, table)?;
    println!(
        "live's sends {}\tdays with arrival stamps {}\tcoin-days read {}\tsends with no print in them {no_print}",
        sends.len(),
        tapes.len(),
        tapes.values().map(HashMap::len).sum::<usize>(),
    );
    println!(
        "a raw trade message, bytes, half {:.0}",
        quantile(&sorted(bytes), 0.5)
    );
    for (row, (_, name)) in rows.into_iter().zip(ROWS) {
        row.print(name);
    }
    Ok(())
}
