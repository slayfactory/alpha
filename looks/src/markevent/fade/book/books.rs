//! The books of the lots' moments: the stored files read in place, the drawn hours fetched and answered from memory (`discard`).

use super::{Args, Lot, Seen, Source, AT_LATE, AT_OUT};
use alpha::wickentry::book::pipeline::{jobs, pass, Opts, Pass};
use alpha::wickentry::book::store::{self, Stored};
use anyhow::{ensure, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::PathBuf;

const STREAMS: usize = 8;

/// The moments of these places of these lots, by coin-hour of the moment.
fn moments<'a>(
    lots: impl Iterator<Item = &'a Lot>,
    places: std::ops::RangeInclusive<usize>,
) -> BTreeMap<(String, i64), BTreeSet<i64>> {
    let mut out: BTreeMap<(String, i64), BTreeSet<i64>> = BTreeMap::new();
    for l in lots {
        for at in places.clone() {
            if let Some(t) = l.moment(at) {
                out.entry((l.coin.clone(), l.hour(t)))
                    .or_default()
                    .insert(t);
            }
        }
    }
    out
}

fn give(
    lots: &mut [Lot],
    places: std::ops::RangeInclusive<usize>,
    found: &HashMap<(String, i64), Seen>,
) {
    for l in lots {
        for at in places.clone() {
            let Some(t) = l.moment(at) else { continue };
            let got = found.get(&(l.coin.clone(), t)).copied();
            if let Some(slot) = l.got.get_mut(at) {
                if got.is_some() {
                    *slot = got;
                }
            }
        }
    }
}

/// The answers of the stored files; a moment outside their windows stays without one. `late` = the late way in of the stored lots, else
/// the ways in and out of all lots, which also says whose lot is `Stored`.
pub fn stored(a: &Args, lots: &mut [Lot], late: bool) -> Result<()> {
    let places = if late { AT_LATE..=AT_LATE } else { 0..=AT_OUT };
    let want = moments(
        lots.iter().filter(|l| !late || l.src == Source::Stored),
        places.clone(),
    );
    let mut found = HashMap::new();
    for ((coin, hour), times) in &want {
        let path: PathBuf = store::path(&a.store, coin, *hour)?;
        if !path.is_file() {
            continue;
        }
        let file = Stored::open(&path)?;
        let asked: Vec<i64> = times
            .iter()
            .copied()
            .filter(|&t| store::covered(&file.cover, t))
            .collect();
        for x in file.answer(&asked)? {
            found.insert((coin.clone(), x.t), Seen { book: x.book });
        }
    }
    give(lots, places, &found);
    if !late {
        for l in lots {
            if (0..=AT_OUT).all(|at| l.got.get(at).is_some_and(Option::is_some)) {
                l.src = Source::Stored;
            } else {
                l.got = [None; 7];
            }
        }
    }
    Ok(())
}

fn fetch(
    a: &Args,
    want: BTreeMap<(String, i64), BTreeSet<i64>>,
) -> Result<(Vec<(String, i64)>, Pass)> {
    ensure!(
        !a.scratch.exists() || std::fs::read_dir(&a.scratch)?.next().is_none(),
        "{}: the scratch store is not empty",
        a.scratch.display()
    );
    let list =
        jobs(want.iter().flat_map(|((coin, hour), times)| {
            times.iter().map(move |&t| (coin.clone(), *hour, t))
        }));
    let mut opts = Opts::new(a.scratch.clone(), a.fade.threads, STREAMS, 0);
    opts.discard = true;
    let got = pass(&list, &opts)?;
    got.check()?;
    Ok((list.into_iter().map(|j| (j.coin, j.hour)).collect(), got))
}

fn statuses(p: &Pass) -> (String, u64) {
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for h in &p.hours {
        *by.entry(h.status.as_str()).or_default() += 1;
    }
    let text = by
        .iter()
        .map(|(k, n)| format!("{k} {n}"))
        .collect::<Vec<_>>()
        .join(", ");
    (text, p.hours.iter().map(|h| h.bytes).sum())
}

/// The drawn lots' books, from memory; returns how many of the drawn coin-hours the vendor held.
pub fn drawn(a: &Args, lots: &mut [Lot], notes: &mut String) -> Result<usize> {
    let want = moments(lots.iter().filter(|l| l.src == Source::Drawn), 0..=AT_LATE);
    let (names, got) = fetch(a, want)?;
    let mut found = HashMap::new();
    for ((coin, _), hour) in names.iter().zip(&got.hours) {
        for x in &hour.answers {
            found.insert((coin.clone(), x.t), Seen { book: x.book });
        }
    }
    give(lots, 0..=AT_LATE, &found);
    // a lot's way out may fall in the next hour: the drawn coin-hour is the one of its row
    let ok: BTreeSet<(&str, i64)> = names
        .iter()
        .zip(&got.hours)
        .filter(|x| x.1.status == "ok")
        .map(|x| (x.0 .0.as_str(), x.0 .1))
        .collect();
    let held: BTreeSet<(&str, i64)> = lots
        .iter()
        .filter(|l| l.src == Source::Drawn)
        .map(|l| (l.coin.as_str(), l.hour(l.s)))
        .filter(|x| ok.contains(x))
        .collect();
    let held = held.len();
    let (text, bytes) = statuses(&got);
    let _ = writeln!(
        notes,
        "drawn hours fetched: {text}; of the drawn coin-hours the vendor held {held}; vendor bytes {} MB; {:.0} s; 429 answers {}",
        bytes / 1_000_000,
        got.seconds,
        got.throttled
    );
    Ok(held)
}

/// What the draw weighs and takes: the stored files' own vendor bytes, and 10 of the drawn hours fetched and dropped.
pub fn weigh(a: &Args, lots: &[Lot], drawn: &[(String, i64)], notes: &mut String) -> Result<()> {
    let (mut n, mut bytes) = (0u64, 0u64);
    for (coin, hour) in moments(lots.iter().filter(|l| l.src == Source::Stored), 0..=AT_OUT).keys()
    {
        let path = store::path(&a.store, coin, *hour)?;
        n += 1;
        bytes += Stored::open(&path)?.vendor_bytes;
    }
    let _ = writeln!(
        notes,
        "stored hours of the lots {n}: vendor file mean {} MB",
        bytes / n.max(1) / 1_000_000
    );
    let ten: BTreeSet<(String, i64)> = drawn.iter().take(10).cloned().collect();
    let want = moments(
        lots.iter()
            .filter(|l| l.src != Source::Stored && ten.contains(&(l.coin.clone(), l.hour(l.s)))),
        0..=AT_OUT,
    );
    let (_, got) = fetch(a, want)?;
    let (text, bytes) = statuses(&got);
    let _ = writeln!(
        notes,
        "10 drawn hours: {text}; vendor bytes {} MB; {:.0} s",
        bytes / 1_000_000,
        got.seconds
    );
    Ok(())
}
