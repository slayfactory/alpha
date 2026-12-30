//! TK-1125, print by print (`kb/task/TK-1125/print-by-print.md`): what the tape holds around the send of a bounce entry. No money
//! is computed here.
//! Input: a TSV of lines `coin  send_ms  side(1|-1)  extreme  [arrive_ms  fill_ms  out_ms]`.
//! `gaps` counts, over the lines, how long after the send's ms the coin's next print comes, and whether a print of the send's own
//! ms stands beyond the order's extreme; `show` prints each line's tape: the send's ms, the prints to the arrival, the fill's and
//! the exit's ms. `fills` takes the order's price in place of the extreme and writes for each line whether the fill's ms is that of
//! the first print after the arrival strictly beyond the price, and whether the last print at or before the arrival already stood
//! beyond it (a post-only order judged by prints would be refused): `coin  send_ms  side  first_is_fill  crosses`.

// prices in e8 and counts of lines are far under 2^52
#![allow(clippy::cast_precision_loss)]

use alpha::breakout::xgrid::xcols::{read_day_file, Day};
use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const DAY_MS: i64 = 86_400_000;
/// the store's price unit
const E8: f64 = 1e8;
/// prints of the way to the arrival that `show` writes at most
const SHOWN: usize = 12;

struct Line {
    coin: String,
    send: i64,
    side: i64,
    extreme: f64,
    more: Vec<i64>,
}

fn parse(text: &str) -> Result<Line> {
    let mut f = text.split('\t');
    let mut next = || f.next().with_context(|| format!("short line: {text}"));
    let coin = next()?.to_owned();
    let send = next()?.parse()?;
    let side = next()?.parse()?;
    let extreme = next()?.parse()?;
    let more = f.map(str::parse).collect::<Result<Vec<i64>, _>>()?;
    Ok(Line {
        coin,
        send,
        side,
        extreme,
        more,
    })
}

fn load(store: &Path, coin: &str, day: i64) -> Option<Day> {
    let date = chrono::DateTime::from_timestamp_millis(day.saturating_mul(DAY_MS))?.date_naive();
    read_day_file(&store.join(coin).join(format!("{coin}-{date}.tk")), day)
}

/// The prints `(ms, price)` of a day from `from` on.
fn from(d: &Day, from: i64) -> impl Iterator<Item = (i64, f64)> + '_ {
    let k = d.t.partition_point(|&t| t < from);
    d.t.iter()
        .zip(&d.p)
        .skip(k)
        .map(|(&t, &p)| (t, p as f64 / E8))
}

/// Strictly further than the extreme: below it for a buy, above it for a sell.
fn beyond(side: i64, extreme: f64, price: f64) -> bool {
    let slack = extreme.abs() * 1e-9;
    if side > 0 {
        price < extreme - slack
    } else {
        price > extreme + slack
    }
}

/// `fills`: the two marks of a line.
fn fills(out: &mut impl Write, d: &Day, l: &Line) -> Result<()> {
    let (Some(&arrive), Some(&fill)) = (l.more.first(), l.more.get(1)) else {
        bail!(
            "{} {}: fills needs the arrival and the fill",
            l.coin,
            l.send
        );
    };
    let first = from(d, arrive.saturating_add(1)).find(|x| beyond(l.side, l.extreme, x.1));
    let last = from(d, l.send).take_while(|x| x.0 <= arrive).last();
    writeln!(
        out,
        "{}\t{}\t{}\t{}\t{}",
        l.coin,
        l.send,
        l.side,
        u8::from(first.is_some_and(|x| x.0 == fill)),
        u8::from(last.is_some_and(|x| beyond(l.side, l.extreme, x.1)))
    )?;
    Ok(())
}

#[derive(Default)]
struct Gaps {
    lines: usize,
    no_tape: usize,
    /// ms from the send's ms to the next later print; `i64::MAX` when the day holds none
    gap: Vec<i64>,
    /// lines whose send ms holds a print beyond the extreme
    ran_on: usize,
}

impl Gaps {
    fn add(&mut self, d: &Day, l: &Line) {
        let ran = from(d, l.send)
            .take_while(|x| x.0 == l.send)
            .any(|x| beyond(l.side, l.extreme, x.1));
        if ran {
            self.ran_on = self.ran_on.saturating_add(1);
        }
        let next = from(d, l.send.saturating_add(1)).next();
        self.gap
            .push(next.map_or(i64::MAX, |x| x.0.saturating_sub(l.send)));
    }

    fn write(&self, out: &mut impl Write) -> Result<()> {
        let n = self.gap.len();
        let share = |k: usize| 100.0 * k as f64 / n.max(1) as f64;
        writeln!(
            out,
            "lines {} read {n} no_tape {} ran_on {} ({:.1} %)",
            self.lines,
            self.no_tape,
            self.ran_on,
            share(self.ran_on)
        )?;
        for ms in [1i64, 2, 5, 10, 100] {
            let k = self.gap.iter().filter(|&&g| g <= ms).count();
            writeln!(out, "next print within {ms} ms: {k} ({:.1} %)", share(k))?;
        }
        Ok(())
    }
}

fn show(out: &mut impl Write, d: &Day, l: &Line) -> Result<()> {
    writeln!(
        out,
        "== {} send {} side {} extreme {}",
        l.coin, l.send, l.side, l.extreme
    )?;
    let mark = |p: f64| {
        if beyond(l.side, l.extreme, p) {
            " beyond"
        } else {
            ""
        }
    };
    for (t, p) in from(d, l.send.saturating_sub(1)).take_while(|x| x.0 <= l.send) {
        writeln!(out, "send {:+} {p}{}", t.saturating_sub(l.send), mark(p))?;
    }
    let arrive = l.more.first().copied().unwrap_or(l.send);
    let way = from(d, l.send.saturating_add(1)).take_while(|x| x.0 <= arrive);
    for (t, p) in way.take(SHOWN) {
        writeln!(out, "way {:+} {p}{}", t.saturating_sub(l.send), mark(p))?;
    }
    for (name, at) in ["fill", "out"].iter().zip(l.more.iter().skip(1)) {
        for (t, p) in from(d, *at).take_while(|x| x.0 == *at).take(SHOWN) {
            writeln!(out, "{name} {:+} {p}{}", t.saturating_sub(l.send), mark(p))?;
        }
    }
    Ok(())
}

fn run() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let (Some(mode), Some(store)) = (args.next(), args.next().map(PathBuf::from)) else {
        bail!("usage: tk1125-next-print gaps|show|fills <tick store> < lines.tsv");
    };
    if !["gaps", "show", "fills"].contains(&mode.as_str()) {
        bail!("mode gaps|show|fills, not {mode}");
    }
    // by coin and day, so that a day is read once
    let mut by_day: BTreeMap<(String, i64), Vec<Line>> = BTreeMap::new();
    for text in std::io::stdin().lock().lines() {
        let l = parse(&text?)?;
        by_day
            .entry((l.coin.clone(), l.send.div_euclid(DAY_MS)))
            .or_default()
            .push(l);
    }
    let mut out = std::io::stdout().lock();
    let mut gaps = Gaps::default();
    for ((coin, day), lines) in &by_day {
        gaps.lines = gaps.lines.saturating_add(lines.len());
        let Some(d) = load(&store, coin, *day) else {
            gaps.no_tape = gaps.no_tape.saturating_add(lines.len());
            continue;
        };
        for l in lines {
            match mode.as_str() {
                "show" => show(&mut out, &d, l)?,
                "fills" => fills(&mut out, &d, l)?,
                _ => gaps.add(&d, l),
            }
        }
    }
    if mode == "gaps" {
        gaps.write(&mut out)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e:#}");
            ExitCode::FAILURE
        }
    }
}
