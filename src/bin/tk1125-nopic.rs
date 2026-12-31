//! TK-1125, the sends without a picture of the book (`double-2025/srv.sh`, health): every send of the crossed stage's list that
//! our store answers with no book, one line a send, and whether it is the vendor's gap (amendment T1 of PS-1575 / PS-1576): it
//! comes before the vendor's first message of its coin, the vendor has no file of the hour before, and it is on the coin's first
//! day in the tick store. No $ is read.
//!
//! `tk1125-nopic <moments.tsv> <books> <counts-month.tsv> <tick store> <out.tsv>`: the three crossed-stage files of one pass.
//! The counts are checked against `counts-month.tsv` to the send: a difference stops the program.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;

use alpha::wickentry::book::fetch::{Client, Fetched};
use alpha::wickentry::book::hour::{self, Table};
use alpha::wickentry::book::store;
use anyhow::{bail, ensure, Context, Result};

const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 86_400_000;
/// The first day of 2025's tick store: a coin whose first file is of it has no age.
const STORE_BEGINS: &str = "2025-06-28";
const HEAD: &str =
    "month\tcell\tcoin\tsend_ms\tvendor_first_ms\thour_before_file\tcoin_first_day\tcause\tvendor_gap\n";

/// A send of a cell: the coin and the arrival.
type Send = (u32, String, i64);

/// A judged moment: its coin and time, and what is said of it.
type Judged<'a> = ((&'a str, i64), Why);

/// What is said of a moment with no picture.
#[derive(Clone)]
struct Why {
    first_ms: i64,
    before: bool,
    first_day: bool,
    cause: &'static str,
    gap: bool,
}

/// The month of the health counts (GMT+4).
fn month(t: i64) -> String {
    chrono::DateTime::from_timestamp(t.div_euclid(1000) + 14_400, 0)
        .map_or_else(String::new, |d| d.format("%Y%m").to_string())
}

fn day(t: i64) -> String {
    chrono::DateTime::from_timestamp_millis(t)
        .map_or_else(String::new, |d| d.format("%Y-%m-%d").to_string())
}

/// (month, cell) -> sends and those with a picture.
type Counts = BTreeMap<(String, u32), (u64, u64)>;

/// The sends of every cell in the list, and the counts they must give: (month, cell) -> sends and those with a picture.
/// The list holds the cells one after another in their ascending order, two lines a send (the arrival first).
fn sends(list: &Path, counts: &Path) -> Result<(Vec<Send>, Counts)> {
    let mut want = BTreeMap::new();
    let mut of_cell: BTreeMap<u32, u64> = BTreeMap::new();
    let text = std::fs::read_to_string(counts).with_context(|| counts.display().to_string())?;
    for line in text.lines().skip(1) {
        let mut f = line.split('\t');
        let mut next = || f.next().context("a short line of counts");
        let m = next()?.to_owned();
        let cell: u32 = next()?.parse()?;
        let n: u64 = next()?.parse()?;
        let with: u64 = next()?.parse()?;
        want.insert((m, cell), (n, with));
        *of_cell.entry(cell).or_insert(0) += n;
    }
    let text = std::fs::read_to_string(list).with_context(|| list.display().to_string())?;
    let mut arrivals = text.lines().skip(1).step_by(2);
    let mut out = Vec::new();
    for (cell, n) in of_cell {
        for _ in 0..n {
            let line = arrivals
                .next()
                .context("the list is shorter than the counts")?;
            let (coin, ms) = line.split_once('\t').context("a line without a tab")?;
            out.push((cell, coin.to_owned(), ms.trim().parse().context("ms")?));
        }
    }
    ensure!(
        arrivals.next().is_none(),
        "the list is longer than the counts"
    );
    Ok((out, want))
}

/// The moments of one coin's hour the store has no book at, with the store's reason.
fn without(books: &Path, coin: &str, hour: i64, asked: &[i64]) -> Result<Vec<(i64, &'static str)>> {
    let path = store::path(books, coin, hour)?;
    if !path.exists() {
        let why = if store::missing_path(&path).exists() {
            "vendor_has_no_file"
        } else {
            "not_in_the_store"
        };
        return Ok(asked.iter().map(|&t| (t, why)).collect());
    }
    let file = store::Stored::open(&path)?;
    let (inside, outside): (Vec<i64>, Vec<i64>) =
        asked.iter().partition(|&&t| store::covered(&file.cover, t));
    let mut out: Vec<(i64, &'static str)> = outside.iter().map(|&t| (t, "not_covered")).collect();
    for (&t, x) in inside.iter().zip(file.answer(&inside)?) {
        if x.book.is_none() {
            out.push((t, "no_book"));
        }
    }
    Ok(out)
}

/// The raw hour, `None` = the vendor has no file.
fn raw(client: &Client, coin: &str, hour: i64) -> Result<Option<Table>> {
    let mut last = None;
    for k in 0..6u32 {
        std::thread::sleep(Duration::from_secs(u64::from(k) * 2));
        match client.hour(coin, hour).and_then(|got| match got {
            Fetched::Missing => Ok(None),
            Fetched::File(bytes) => Ok(Some(hour::rows(&bytes)?)),
        }) {
            Ok(got) => return Ok(got),
            Err(e) => last = Some(e),
        }
    }
    match last {
        Some(e) => Err(e.context(format!("{coin} hour {hour}"))),
        None => bail!("{coin} hour {hour}: not tried"),
    }
}

/// The day of the coin's first file in the tick store.
fn first_file(ticks: &Path, coin: &str) -> Result<String> {
    let dir = ticks.join(coin);
    let mut first: Option<String> = None;
    for entry in std::fs::read_dir(&dir).with_context(|| dir.display().to_string())? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        let Some(d) = name
            .strip_prefix(coin)
            .and_then(|x| x.strip_prefix('-'))
            .and_then(|x| x.strip_suffix(".tk"))
        else {
            continue;
        };
        if first.as_deref().is_none_or(|f| d < f) {
            first = Some(d.to_owned());
        }
    }
    first.with_context(|| format!("no tick file of {coin}"))
}

/// The moments with no picture in one coin's hour, each with what T1 asks of it.
fn judge(
    client: &Client,
    ticks: &Path,
    coin: &str,
    hour: i64,
    misses: &[(i64, &'static str)],
) -> Result<Vec<(i64, Why)>> {
    let held = misses.iter().any(|m| m.1 != "vendor_has_no_file");
    let (cur, before) = if held {
        (
            raw(client, coin, hour)?,
            raw(client, coin, hour - 1)?.is_some(),
        )
    } else {
        (None, false)
    };
    let first_ms = cur
        .as_ref()
        .and_then(|t| t.messages.iter().map(|m| m.tx).min())
        .unwrap_or(-1);
    let age = first_file(ticks, coin)?;
    let day_first_hour = (hour * HOUR_MS).div_euclid(DAY_MS) * (DAY_MS / HOUR_MS);
    // no file of the coin in an earlier hour of that day (asked only where the other conditions hold)
    let mut earlier: Option<bool> = None;
    let mut out = Vec::with_capacity(misses.len());
    for &(t, reason) in misses {
        let first_day = age != STORE_BEGINS && age == day(t);
        let ahead = first_ms >= 0 && t < first_ms;
        let cause = if reason == "no_book" && ahead {
            "before_vendor_first_message"
        } else {
            reason
        };
        let mut gap = reason != "vendor_has_no_file" && ahead && !before && first_day;
        if gap {
            if earlier.is_none() {
                let mut any = false;
                for h in day_first_hour..hour - 1 {
                    if raw(client, coin, h)?.is_some() {
                        any = true;
                        break;
                    }
                }
                earlier = Some(any);
            }
            gap = earlier == Some(false);
        }
        out.push((
            t,
            Why {
                first_ms,
                before,
                first_day,
                cause,
                gap,
            },
        ));
    }
    Ok(out)
}

fn main() -> Result<()> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let [list, books, counts, ticks, out] = argv.as_slice() else {
        bail!("tk1125-nopic <moments.tsv> <books> <counts-month.tsv> <tick store> <out.tsv>");
    };
    let (books, ticks) = (Path::new(books), Path::new(ticks));
    let (all, want) = sends(Path::new(list), Path::new(counts))?;
    let mut by_hour: BTreeMap<(&str, i64), Vec<i64>> = BTreeMap::new();
    for (_, coin, t) in &all {
        by_hour
            .entry((coin.as_str(), t.div_euclid(HOUR_MS)))
            .or_default()
            .push(*t);
    }
    let mut jobs = Vec::new();
    for ((coin, hour), mut asked) in by_hour {
        asked.sort_unstable();
        asked.dedup();
        let misses = without(books, coin, hour, &asked)?;
        if !misses.is_empty() {
            jobs.push((coin, hour, misses));
        }
    }
    eprintln!(
        "{} sends, {} coin-hours without a picture",
        all.len(),
        jobs.len()
    );
    let client = Client::from_env()?;
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut why: HashMap<(&str, i64), Why> = HashMap::new();
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| -> Result<Vec<Judged<'_>>> {
                    let mut done = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some((coin, hour, misses)) = jobs.get(i) else {
                            return Ok(done);
                        };
                        for (t, w) in judge(&client, ticks, coin, *hour, misses)? {
                            done.push(((*coin, t), w));
                        }
                    }
                })
            })
            .collect();
        for w in workers {
            match w.join() {
                Ok(r) => why.extend(r?),
                Err(_) => bail!("a worker panicked"),
            }
        }
        Ok(())
    })?;
    let mut got = Counts::new();
    let mut text = String::from(HEAD);
    for (cell, coin, t) in &all {
        let count = got.entry((month(*t), *cell)).or_insert((0, 0));
        count.0 += 1;
        let Some(w) = why.get(&(coin.as_str(), *t)) else {
            count.1 += 1;
            continue;
        };
        let _ = writeln!(
            text,
            "{}\t{cell}\t{coin}\t{t}\t{}\t{}\t{}\t{}\t{}",
            month(*t),
            w.first_ms,
            u8::from(w.before),
            u8::from(w.first_day),
            w.cause,
            u8::from(w.gap),
        );
    }
    ensure!(
        got == want,
        "the pictures counted here are not those of counts-month.tsv: {got:?} against {want:?}"
    );
    std::fs::write(out, text).with_context(|| out.clone())?;
    Ok(())
}
