//! Part B of H-586: Tardis raw minutes (`<COIN>-<unix minute>.gz`, lines `<arrival in Tokyo> <Binance message>`) into the store of the
//! first-of-month days: `.q` (best quotes), `.tr` (prints), and `.dp` (the times of the whole-book changes).

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;

use anyhow::{Context, Result};
use flate2::read::MultiGzDecoder;

use super::data::{self, Quote, Stick};

/// What is kept of a stick: the gate takes 5 s each side of `t0`, the marks a second before it and the sends of the minute after.
const BEFORE: i64 = 10_000;
const AFTER: i64 = 61_000;

/// The first 80 bytes name the stream.
pub fn stream(json: &str) -> Option<&str> {
    let head = json.strip_prefix("{\"stream\":\"")?;
    head.split_once('"')?.0.split_once('@').map(|x| x.1)
}

/// The number after `key` (`"T":`).
pub fn number(json: &str, key: &str) -> Option<i64> {
    let at = json.find(key)? + key.len();
    let rest = json.get(at..)?;
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest.get(..end)?.parse().ok()
}

/// The string after `key` (`"b":"`).
pub fn text<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let at = json.find(key)? + key.len();
    json.get(at..)?.split_once('"').map(|x| x.0)
}

pub fn quote(json: &str, loc: i64) -> Option<Quote> {
    Some(Quote {
        t: number(json, "\"T\":")? * 1_000,
        loc,
        bid: data::e8(text(json, "\"b\":\"")?)?,
        ask: data::e8(text(json, "\"a\":\"")?)?,
        bsz: text(json, "\"B\":\"")?.parse().ok()?,
        asz: text(json, "\"A\":\"")?.parse().ok()?,
    })
}

#[derive(Default)]
struct Counts {
    files: u64,
    empty: u64,
    missing: u64,
    bad: u64,
}

fn coin_day(
    coin: &str,
    day: i64,
    sticks: &[Stick],
    dir: &Path,
    out: &Path,
    counts: &mut Counts,
) -> Result<()> {
    let mut spans: Vec<(i64, i64)> = sticks
        .iter()
        .map(|s| (s.t0 - BEFORE, s.t0 + AFTER))
        .collect();
    spans.sort_unstable();
    let mut windows: Vec<(i64, i64)> = Vec::new();
    for (a, b) in spans {
        match windows.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => windows.push((a, b)),
        }
    }
    let minutes: BTreeSet<i64> = windows
        .iter()
        .flat_map(|w| w.0 / 60_000..=w.1 / 60_000)
        .collect();
    let date = data::date_of(day)?;
    let mut quotes = Vec::new();
    let mut prints = BufWriter::new(File::create(out.join(format!("{coin}-{date}.tr")))?);
    writeln!(prints, "t_ms\tloc_us\tprice_e8\tsell")?;
    let mut depth = BufWriter::new(File::create(out.join(format!("{coin}-{date}.dp")))?);
    let mut line = String::new();
    for minute in minutes {
        let path = dir.join(format!("{coin}-{minute}.gz"));
        if !path.exists() {
            counts.missing += 1;
            continue;
        }
        counts.files += 1;
        let mut r = BufReader::with_capacity(1 << 20, MultiGzDecoder::new(File::open(&path)?));
        let mut lines = 0_u64;
        loop {
            line.clear();
            if r.read_line(&mut line)
                .with_context(|| path.display().to_string())?
                == 0
            {
                break;
            }
            let Some((arrival, json)) = line.trim_end().split_once(' ') else {
                continue;
            };
            lines += 1;
            let kind = stream(json);
            if !matches!(kind, Some("bookTicker" | "trade" | "depth@0ms")) {
                continue;
            }
            let loc = chrono::DateTime::parse_from_rfc3339(arrival)
                .with_context(|| format!("arrival {arrival}"))?
                .timestamp_micros();
            let Some(t) = number(json, "\"T\":") else {
                counts.bad += 1;
                continue;
            };
            if !data::inside(&windows, t) {
                continue;
            }
            match kind {
                Some("bookTicker") => match quote(json, loc) {
                    Some(q) => quotes.push(q),
                    None => counts.bad += 1,
                },
                Some("trade") => match text(json, "\"p\":\"").and_then(data::e8) {
                    Some(p) => writeln!(
                        prints,
                        "{t}\t{loc}\t{p}\t{}",
                        u8::from(json.contains("\"m\":true"))
                    )?,
                    None => counts.bad += 1,
                },
                _ => writeln!(depth, "{t}\t{loc}")?,
            }
        }
        if lines == 0 {
            counts.empty += 1;
        }
    }
    quotes.sort_by_key(|q: &Quote| q.t);
    data::write_quotes(&out.join(format!("{coin}-{date}.q")), &quotes)?;
    Ok(())
}

pub fn run(sticks: &[Stick], dir: &Path, out: &Path, threads: usize) -> Result<()> {
    let jobs: Vec<((i64, String), Vec<Stick>)> = data::by_coin_day(sticks).into_iter().collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new((Counts::default(), Vec::new()));
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(((day, coin), s)) = jobs.get(i) else {
                    break;
                };
                let mut c = Counts::default();
                let r = coin_day(coin, *day, s, dir, out, &mut c);
                if let Ok(mut done) = done.lock() {
                    done.0.files += c.files;
                    done.0.empty += c.empty;
                    done.0.missing += c.missing;
                    done.0.bad += c.bad;
                    if let Err(e) = r {
                        done.1.push(e);
                    }
                }
            });
        }
    });
    let (c, errors) = done.into_inner().ok().context("a thread died")?;
    if let Some(e) = errors.into_iter().next() {
        return Err(e);
    }
    let report = format!(
        "coin-days\tminute files read\tempty (quiet) files\tmissing files\tunreadable lines\n{}\t{}\t{}\t{}\t{}\n",
        jobs.len(),
        c.files,
        c.empty,
        c.missing,
        c.bad
    );
    std::fs::write(out.join("raw.tsv"), &report)?;
    print!("{report}");
    Ok(())
}
