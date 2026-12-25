//! When the news of a lot is in, by the recorder's own stamps: the mark's row, the futures prints up to + 200 ms, and the recorder's own
//! distance (the lag of the prints in the quiet seconds of the same coin-hour). The vendor's files are decoded and dropped.

use super::{draw, hours, Arrival, Lot};
use crate::markevent::HOUR_MS;
use alpha::wickentry::book::hour::{marks, MarkRow};
use alpha::wickentry::lagtake::data::{self, prints, Vendor, BINANCE};
use alpha::wickentry::lagtake::sim::Prints;
use alpha::wickentry::newhighs::wall_stream;
use anyhow::{anyhow, Context, Result};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::sync::atomic::Ordering;

const CHUNK: usize = 24;
/// A mark row that moved less than this from the row before ends a quiet second.
const QUIET: f64 = 0.0005;

fn urls(list: &[(String, i64)]) -> Result<Vec<String>> {
    let mut out = Vec::with_capacity(list.len() * 2);
    for (coin, hour) in list {
        out.push(data::url(BINANCE, coin, *hour)?);
        out.push(wall_stream::url(coin, *hour)?);
    }
    Ok(out)
}

struct HourFiles {
    prints: Prints,
    rows: Vec<MarkRow>,
    /// the recorder's distance
    dist: f64,
    /// no quiet print in the hour: the distance is of all its prints
    all_prints: bool,
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    super::stats::quantile(&v, 0.5)
}

fn decode(trades: Option<Vec<u8>>, mark: Option<Vec<u8>>) -> Result<HourFiles> {
    let prints = prints(&[trades]).context("trades")?;
    let mut rows = match mark {
        Some(raw) => marks(&raw).context("marks")?,
        None => Vec::new(),
    };
    rows.sort_by_key(|r| r.t);
    let mut quiet = Vec::new();
    for w in rows.windows(2) {
        let [p, x] = [w[0], w[1]];
        if p.mark > 0
            && (crate::markevent::f(x.mark) / crate::markevent::f(p.mark) - 1.0).abs() < QUIET
            && x.t - p.t <= 1_500
        {
            let from = prints.t.partition_point(|&t| t <= x.t - 1_000);
            let to = prints.t.partition_point(|&t| t <= x.t);
            quiet.extend_from_slice(prints.lag.get(from..to).unwrap_or(&[]));
        }
    }
    let all_prints = quiet.is_empty();
    let dist = median(if all_prints {
        prints.lag.clone()
    } else {
        quiet
    });
    Ok(HourFiles {
        prints,
        rows,
        dist,
        all_prints,
    })
}

fn of_lot(f: &HourFiles, s: i64) -> Arrival {
    let row = f
        .rows
        .iter()
        .find(|r| r.t == s && r.received_ns > 0)
        .map_or(f64::NAN, |r| {
            crate::markevent::f(r.received_ns / 1_000 - s * 1_000) / 1_000.0
        });
    let from = f.prints.t.partition_point(|&t| t < s);
    let to = f.prints.t.partition_point(|&t| t <= s + 200);
    let print = (from..to)
        .filter_map(|i| {
            let (t, lag) = f.prints.t.get(i).zip(f.prints.lag.get(i))?;
            Some(crate::markevent::f(t - s) + lag)
        })
        .fold(f64::NAN, f64::max);
    Arrival {
        row,
        print,
        dist: f.dist,
    }
}

/// The arrivals of every lot.
pub fn arrivals(lots: &mut [Lot], threads: usize, notes: &mut String) -> Result<()> {
    let keys: Vec<(String, i64)> = lots.iter().map(|l| (l.coin.clone(), l.s)).collect();
    for (l, x) in lots.iter_mut().zip(of_keys(&keys, threads, notes)?) {
        l.arr = x;
    }
    Ok(())
}

/// The arrivals of the rows `(coin, stamp)`, in their order.
pub fn of_keys(keys: &[(String, i64)], threads: usize, notes: &mut String) -> Result<Vec<Arrival>> {
    let started = std::time::Instant::now();
    let mut out = vec![
        Arrival {
            row: f64::NAN,
            print: f64::NAN,
            dist: f64::NAN,
        };
        keys.len()
    ];
    let want: Vec<(String, i64)> = keys
        .iter()
        .map(|(c, s)| (c.clone(), s.div_euclid(HOUR_MS)))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let vendor = Vendor::from_env()?;
    let (mut no_trades, mut no_marks, mut no_quiet) = (0usize, 0usize, 0usize);
    for chunk in want.chunks(CHUNK) {
        let mut files = vendor.get(BINANCE, urls(chunk)?)?.into_iter();
        let mut raw = Vec::with_capacity(chunk.len());
        for key in chunk {
            let trades = files.next().context("a file short")?;
            let mark = files.next().context("a file short")?;
            no_trades += usize::from(trades.is_none());
            no_marks += usize::from(mark.is_none());
            raw.push((key, trades, mark));
        }
        let mut done = Vec::new();
        while !raw.is_empty() {
            let take = raw.len().min(threads.max(1));
            let part: Vec<_> = raw.drain(..take).collect();
            let got: Result<Vec<_>> = std::thread::scope(|scope| {
                let handles: Vec<_> = part
                    .into_iter()
                    .map(|(key, t, m)| scope.spawn(move || decode(t, m).map(|f| (key, f))))
                    .collect();
                handles
                    .into_iter()
                    .map(|h| h.join().map_err(|_| anyhow!("a decode fell"))?)
                    .collect()
            });
            done.extend(got?);
        }
        for (key, f) in &done {
            no_quiet += usize::from(f.all_prints);
            for (x, (_, s)) in out
                .iter_mut()
                .zip(keys)
                .filter(|(_, (c, s))| *c == key.0 && s.div_euclid(HOUR_MS) == key.1)
            {
                *x = of_lot(f, *s);
            }
        }
    }
    let _ = writeln!(
        notes,
        "arrival files: coin-hours {}; without trades {no_trades}, without marks {no_marks}, without a quiet print {no_quiet}; {} MB; {} s",
        want.len(),
        vendor.binance.bytes.load(Ordering::Relaxed) / 1_000_000,
        started.elapsed().as_secs()
    );
    Ok(out)
}

/// What the arrival files weigh and take, by 10 coin-hours.
pub fn weigh(lots: &[Lot], notes: &mut String) -> Result<()> {
    let started = std::time::Instant::now();
    let all: BTreeSet<(String, i64)> = hours(lots.iter());
    let ten = draw(&all, 10);
    let vendor = Vendor::from_env()?;
    let got = vendor.get(BINANCE, urls(&ten)?)?;
    let _ = writeln!(
        notes,
        "arrival files: coin-hours {}; 10 of them: {} files, {} missing, {} MB, {:.1} s",
        all.len(),
        got.len(),
        got.iter().filter(|x| x.is_none()).count(),
        vendor.binance.bytes.load(Ordering::Relaxed) / 1_000_000,
        started.elapsed().as_secs_f64()
    );
    Ok(())
}
