//! `bx=4` (TK-1125 H-621): the sends the exchange's post-only rule refuses, those whose price the other side's best quote crosses or
//! equals at the arrival. The engine reads no book, so they are judged outside (`alpha-look bounce-grid --stage crossed`) and handed to
//! the run as a list `coin  arrive_ms  sd  price` under header lines `#  from  to  flight_ms`, one a flight the list was judged at. A run
//! with a `bx=4` cell and no list, or a list of another range or flight, or one none of whose sends the run makes, is an error: it
//! would refuse nothing and say nothing. A first pass, which has no list of its own yet, says so (`--crossed-first-pass`).

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use anyhow::{bail, ensure, Context, Result};

use crate::wickwalk::month::epoch_day;

/// One refused send of a coin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Send {
    pub arrive: i64,
    pub sell: bool,
    pub price: f64,
}

/// The refused sends by coin, each coin's sorted by arrival.
pub type List = HashMap<String, Arc<[Send]>>;

/// What a list was judged over: the days (`lo` .. `hi`, the second outside, as a run's blocks) and the flights, ms.
#[derive(Clone, Debug, PartialEq)]
pub struct Head {
    pub lo: i64,
    pub hi: i64,
    pub flights: BTreeSet<i64>,
}

static LIST: OnceLock<(List, Head)> = OnceLock::new();
/// The sends of the run found in the list.
static HITS: AtomicUsize = AtomicUsize::new(0);

fn head_line(line: &str, head: &mut Option<Head>) -> Result<()> {
    let mut w = line.split('\t').skip(1);
    let (Some(from), Some(to), Some(flight), None) = (w.next(), w.next(), w.next(), w.next())
    else {
        bail!("crossed list: a header is `#<tab>from<tab>to<tab>flight_ms`, got {line:?}");
    };
    // a range of the study is months long: not a `Month`, which refuses more than a month
    let (lo, hi) = (epoch_day(from)?, epoch_day(to)? + 1);
    let flight: i64 = flight.parse().with_context(|| line.to_owned())?;
    let h = head.get_or_insert(Head {
        lo,
        hi,
        flights: BTreeSet::new(),
    });
    ensure!(
        (h.lo, h.hi) == (lo, hi),
        "crossed list: headers of two ranges, the second {line:?}"
    );
    h.flights.insert(flight);
    Ok(())
}

fn parse(text: &str) -> Result<(List, Head)> {
    let mut by: HashMap<String, Vec<Send>> = HashMap::new();
    let mut head = None;
    for line in text.lines().filter(|l| !l.is_empty()) {
        if line.starts_with('#') {
            head_line(line, &mut head)?;
            continue;
        }
        let mut w = line.split('\t');
        let (Some(coin), Some(t), Some(sd), Some(price)) = (w.next(), w.next(), w.next(), w.next())
        else {
            anyhow::bail!("crossed list: four tab fields, got {line:?}");
        };
        by.entry(coin.to_owned()).or_default().push(Send {
            arrive: t.parse().with_context(|| line.to_owned())?,
            sell: sd.parse::<f64>().with_context(|| line.to_owned())? < 0.0,
            price: price.parse().with_context(|| line.to_owned())?,
        });
    }
    let head = head.context("crossed list: no header line with its range and flight")?;
    let list = by
        .into_iter()
        .map(|(coin, mut v)| {
            v.sort_by_key(|s| s.arrive);
            (coin, v.into())
        })
        .collect();
    Ok((list, head))
}

/// Before a run: what a run of `bx=4` cells at `flights` over the days `run` = `(lo, hi)` needs of the list it was handed.
///
/// # Errors
/// No list and not a first pass; a list of other days; a flight the list was not judged at, unless a first pass.
pub fn check(
    flights: &[i64],
    head: Option<&Head>,
    run: (i64, i64),
    first_pass: bool,
) -> Result<()> {
    if flights.is_empty() {
        return Ok(());
    }
    let Some(head) = head else {
        ensure!(
            first_pass,
            "a cell has bx=4: --crossed-file <list> is required (--crossed-first-pass for a pass that has no list yet)"
        );
        return Ok(());
    };
    ensure!(
        (head.lo, head.hi) == run,
        "the crossed list is of the days {} .. {}, the run of {} .. {} (days since 1970, the end outside)",
        head.lo,
        head.hi,
        run.0,
        run.1
    );
    if let Some(f) = flights.iter().find(|f| !head.flights.contains(f)) {
        ensure!(
            first_pass,
            "the crossed list was judged at {:?} ms, a cell of the run flies {f} ms",
            head.flights
        );
    }
    Ok(())
}

/// After a run: a list none of whose sends the run made refused nothing.
///
/// # Errors
/// `hits` = 0 on a run of `bx=4` cells that is not a first pass.
pub fn check_hits(flights: &[i64], hits: usize, first_pass: bool) -> Result<()> {
    ensure!(
        first_pass || flights.is_empty() || hits > 0,
        "the crossed list has 0 sends in common with the run: a list of another range, delay or cells"
    );
    Ok(())
}

/// Is a send of side `sd` at `price` arriving at `arrive` in a coin's `list` (sorted by arrival).
#[must_use]
pub fn has(list: &[Send], arrive: i64, sd: f64, price: f64) -> bool {
    let from = list.partition_point(|s| s.arrive < arrive);
    let found = list
        .iter()
        .skip(from)
        .take_while(|s| s.arrive == arrive)
        .any(|s| s.sell == (sd < 0.0) && (s.price - price).abs() <= price.abs() * 1e-9);
    if found {
        HITS.fetch_add(1, Ordering::Relaxed);
    }
    found
}

/// The process's list, once; returns the number of sends.
///
/// # Errors
/// The file cannot be read or parsed, or a list is already loaded.
pub fn load(path: &Path) -> Result<usize> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let (list, head) = parse(&text)?;
    let n = list.values().map(|v| v.len()).sum();
    LIST.set((list, head))
        .map_err(|_| anyhow::anyhow!("a crossed list is already loaded"))?;
    Ok(n)
}

/// The loaded list's sends of one coin.
#[must_use]
pub fn of(coin: &str) -> Option<Arc<[Send]>> {
    LIST.get().and_then(|(l, _)| l.get(coin)).map(Arc::clone)
}

/// The loaded list's header.
#[must_use]
pub fn head() -> Option<&'static Head> {
    LIST.get().map(|(_, h)| h)
}

/// The sends of the run found in the list so far.
#[must_use]
pub fn hits() -> usize {
    HITS.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests;
