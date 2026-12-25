//! The rows read: every row of the mark of 1 % and more of the open half, each with what the prints say of it. A stored row of rule 1
//! that is not held is flagged. No row of a closed day is read, and no print of one.

use super::super::super::merged;
use super::super::super::rec::{self, way};
use super::super::tape::{load, open_run};
use super::inputs::{open_stamp, Inputs, Stored, Venue};
use super::measure::{self, After, BACK, KNOWN, LAGS};
use super::Args;
use crate::markevent::{rows, DAY_MS, DROPPED, HOUR_MS, LAST_DAY};
use alpha::wickentry::blowlist::grid_step;
use alpha::wickentry::tape::CoinTape;
use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// A step under this share of the price is fine.
const FINE: f64 = 0.0001;
const STEP_MS: i64 = 1_000;
const TAPE_STALE_MS: i64 = 60_000;

/// One row and what the prints say of it.
#[derive(Clone, Debug)]
pub struct Obs {
    pub coin: String,
    pub s: i64,
    /// the run's way: the sign of the mark's step
    pub w: f64,
    pub held: bool,
    /// a row of rule 1, not held: the word's object
    pub stored: bool,
    /// the price step is under 0.01 %
    pub fine: bool,
    /// S at 750, 1 250 and 1 750 ms
    pub lags: [Option<f64>; 3],
    /// from the known furthest print back to the price at + 200 ms, %
    pub gap: f64,
    /// the futures' way over 60 s by + 200 ms along the run, %
    pub f60: f64,
    /// seconds since the run began
    pub age: f64,
    pub after: After,
    /// seconds of the window without a print
    pub empty: u32,
    /// the window reaches into a closed day and is cut there
    pub cut: bool,
    /// S of the spot's own tapes, the venues weighted
    pub spot: Option<f64>,
}

/// One venue's spot prints of one coin, and the hours it has.
struct Spot {
    weight: f64,
    hours: BTreeSet<i64>,
    prints: Vec<(i64, f64)>,
}

impl Spot {
    fn last(&self, x: i64) -> f64 {
        let i = self.prints.partition_point(|r| r.0 <= x);
        match i.checked_sub(1).map(|i| self.prints[i]) {
            Some((t, p)) if x - t <= TAPE_STALE_MS => p,
            _ => f64::NAN,
        }
    }

    fn load(dir: &Path, v: &Venue) -> Option<Spot> {
        let path = dir.join(&v.venue).join(&v.symbol);
        let hours = std::fs::read_to_string(path.with_extension("hours")).ok()?;
        let bytes = std::fs::read(path.with_extension("bin")).ok()?;
        let mut prints: Vec<(i64, f64)> = bytes
            .chunks_exact(16)
            .filter_map(|r| {
                let (t, p) = r.split_at(8);
                Some((
                    i64::from_le_bytes(t.try_into().ok()?),
                    f64::from_le_bytes(p.try_into().ok()?),
                ))
            })
            .collect();
        prints.sort_by_key(|x| x.0);
        Some(Spot {
            weight: v.weight,
            hours: hours
                .split_whitespace()
                .filter_map(|x| x.parse().ok())
                .collect(),
            prints,
        })
    }
}

/// The spot's way over `(s - 1 250, s + 200]`, along the run, %, by the venues that have both hours.
fn spot_s(tapes: &[Spot], s: i64, w: f64) -> Option<f64> {
    let (mut sum, mut weight) = (0.0, 0.0);
    for x in tapes {
        let has = |t: i64| x.hours.contains(&t.div_euclid(HOUR_MS));
        if !has(s) || !has(s - TAPE_STALE_MS - 2_000) {
            continue;
        }
        let r = w * (x.last(s + KNOWN) / x.last(s - LAGS[1]) - 1.0) * 100.0;
        if r.is_finite() {
            sum += r * x.weight;
            weight += x.weight;
        }
    }
    (weight > 0.0).then(|| sum / weight)
}

/// A mark row to read: its stamp, step, and what the store says.
#[derive(Clone, Copy)]
struct Want {
    s: i64,
    moved: f64,
    stored: bool,
}

/// The coin's rows of 1 % and more of the open half, with the stored rows marked.
fn wanted(marks: &[rows::Mark], stored: &[&Stored]) -> Result<Vec<Want>> {
    let held: HashMap<i64, bool> = stored.iter().map(|r| (r.s, r.held)).collect();
    let mut out: Vec<Want> = marks
        .iter()
        .zip(rec::steps(marks))
        .filter(|(m, a)| !a.reset && a.moved.abs() >= 1.0 && open_stamp(m.t))
        .map(|(m, a)| Want {
            s: m.t,
            moved: a.moved,
            stored: held.get(&m.t) == Some(&false),
        })
        .collect();
    let have: BTreeSet<i64> = out.iter().map(|x| x.s).collect();
    if let Some(r) = stored.iter().find(|r| !have.contains(&r.s)) {
        return Err(anyhow!(
            "a stored row is no row of the mark: {} {}",
            r.coin,
            r.s
        ));
    }
    out.sort_by_key(|x| x.s);
    Ok(out)
}

/// The price step of the day before, as the live rule takes it; of the day itself where the day before is closed or empty.
fn price_step(tape: &mut CoinTape, d: i64) -> f64 {
    let mut of = |d: i64| grid_step(&tape.slice(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS).pe8);
    let before = if open_stamp((d - 1) * DAY_MS) {
        of(d - 1)
    } else {
        0
    };
    let step = if before == 0 { of(d) } else { before };
    crate::markevent::f(step) / 1e8
}

/// One row read on the prints; `None` without a print known by + 200 ms.
fn one(tape: &mut CoinTape, coin: &str, x: Want, step: f64, spot: &[Spot]) -> Result<Option<Obs>> {
    let d = x.s.div_euclid(DAY_MS);
    let (first, last) = open_run(d);
    let from = (x.s - BACK - STEP_MS).max(first * DAY_MS);
    let to = (x.s + BACK + 1).min((last + 1) * DAY_MS);
    let day = load(tape, from, to)?;
    let w = way(x.moved);
    let s = x.s;
    let Some((far, age)) = measure::known(&day, s, w) else {
        return Ok(None);
    };
    let send = day.last(s + KNOWN);
    Ok(Some(Obs {
        coin: coin.to_string(),
        s,
        w,
        held: super::super::held::is_held(x.moved),
        stored: x.stored,
        fine: step > 0.0 && step / send < FINE,
        lags: LAGS.map(|lag| measure::way_s(&day, s, w, lag)),
        gap: w * (far - send) / send * 100.0,
        f60: w * (send / day.last(s - BACK) - 1.0) * 100.0,
        age,
        after: measure::after(&day, s, w, far, measure::push_of(&day, s, w)),
        empty: measure::empty_seconds(&day, s),
        cut: from > x.s - BACK - STEP_MS || to < x.s + BACK + 1,
        spot: spot_s(spot, s, w),
    }))
}

/// One coin's rows.
fn of_coin(a: &Args, inputs: &Inputs, coin: &str, stored: &[&Stored]) -> Result<Vec<Obs>> {
    let marks = merged(
        rows::load(&a.marks, coin).unwrap_or_default(),
        rows::load(&a.more, coin).unwrap_or_default(),
    );
    let want = wanted(&marks, stored)?;
    if want.is_empty() {
        return Ok(Vec::new());
    }
    let spot: Vec<Spot> = inputs.venues.get(coin).map_or_else(Vec::new, |v| {
        v.iter().filter_map(|v| Spot::load(&a.spot, v)).collect()
    });
    let mut tape = CoinTape::with_last_day(&a.tape, coin, LAST_DAY);
    let mut steps: BTreeMap<i64, f64> = BTreeMap::new();
    let mut out = Vec::with_capacity(want.len());
    for x in want {
        let d = x.s.div_euclid(DAY_MS);
        let step = *steps.entry(d).or_insert_with(|| price_step(&mut tape, d));
        out.extend(one(&mut tape, coin, x, step, &spot)?);
    }
    Ok(out)
}

/// The coins of the two mark stores, the dropped one out.
fn coins(dirs: [&Path; 2]) -> Result<Vec<String>> {
    let mut out = BTreeSet::new();
    for dir in dirs {
        for e in std::fs::read_dir(dir).with_context(|| dir.display().to_string())? {
            let name = e?.file_name().to_string_lossy().into_owned();
            if let Some(coin) = name.strip_suffix(".mk") {
                if coin != DROPPED {
                    out.insert(coin.to_string());
                }
            }
        }
    }
    Ok(out.into_iter().collect())
}

/// Every row, coin by coin on `a.threads` threads, in the order of coin and stamp.
pub fn observe(a: &Args, inputs: &Inputs) -> Result<Vec<Obs>> {
    let coins = coins([&a.marks, &a.more])?;
    let mut stored: BTreeMap<&str, Vec<&Stored>> = BTreeMap::new();
    for r in &inputs.stored {
        stored.entry(r.coin.as_str()).or_default().push(r);
    }
    if let Some(c) = stored.keys().find(|c| !coins.iter().any(|x| x == *c)) {
        return Err(anyhow!("a stored coin has no mark: {c}"));
    }
    let next = AtomicUsize::new(0);
    let done: Mutex<BTreeMap<usize, Vec<Obs>>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| -> Result<()> {
        let hands: Vec<_> = (0..a.threads.max(1))
            .map(|_| {
                scope.spawn(|| -> Result<()> {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(coin) = coins.get(i) else {
                            return Ok(());
                        };
                        let mine = stored.get(coin.as_str()).map_or(&[][..], Vec::as_slice);
                        let out = of_coin(a, inputs, coin, mine)?;
                        done.lock()
                            .map_err(|_| anyhow!("a poisoned lock"))?
                            .insert(i, out);
                    }
                })
            })
            .collect();
        for h in hands {
            h.join().map_err(|_| anyhow!("a thread died"))??;
        }
        Ok(())
    })?;
    let done = done.into_inner().map_err(|_| anyhow!("a poisoned lock"))?;
    Ok(done.into_values().flatten().collect())
}
