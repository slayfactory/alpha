//! One coin-day: are the two tapes on one clock. (1) The USDT day of the tick store against the public `aggTrades` of the same day, row by row: the store carries `transact_time`.
//! (2) The USDC prints against the USDT price `lag` ms away: the distance of the two, less the day's median ratio, is smallest where the clocks agree.

use super::engine::{f, median, Print};
use super::feed::{deep_path, price, thin_day, thin_path, Deep};
use alpha::breakout::xgrid::xcols::Day;
use anyhow::{bail, Result};
use std::fmt::Write as _;
use std::path::Path;

const LAGS: [i64; 13] = [-1000, -100, -20, -8, -4, -1, 0, 1, 4, 8, 20, 100, 1000];

pub fn run(
    tape: &Path,
    store: &Path,
    coin: (&str, &str),
    day: i64,
    usdt_zip: &Path,
) -> Result<String> {
    let (usdc, usdt) = coin;
    let mut deep = Deep::default();
    if !deep.read(&deep_path(store, usdt, day), day) {
        bail!("no USDT day in the store");
    }
    let public = thin_day(usdt_zip)?;
    let thin = thin_day(&thin_path(tape, usdc, day))?;
    let d = &deep.day;
    let same = public
        .iter()
        .zip(d.t.iter().zip(&d.p))
        .filter(|(a, (&t, &p))| a.t == t && (a.p - price(p)).abs() < 1e-9)
        .count();
    let mut s = String::new();
    let _ = writeln!(s, "## The two clocks ({usdc} / {usdt}, one day)\n\n{usdt}: public aggTrades rows {}, tick store rows {}, rows with the same transaction ms and price in the same place {same}.\n", public.len(), d.t.len());
    let _ = writeln!(
        s,
        "| lag of the USDT price, ms | median of the distance of {usdc} from it, bps |\n|---|---|"
    );
    let at = |x: i64| {
        let i = d.t.partition_point(|&t| t <= x);
        i.checked_sub(1).and_then(|i| d.p.get(i)).map(|&p| price(p))
    };
    let ratios = |lag: i64| -> Vec<f64> {
        let r = |x: &Print| Some(x.p / at(x.t + lag)?);
        thin.iter().filter_map(r).collect()
    };
    let mid = median(&mut ratios(0)).unwrap_or(1.0);
    for lag in LAGS {
        let mut v: Vec<f64> = ratios(lag)
            .iter()
            .map(|r| (r / mid - 1.0).abs() * 1e4)
            .collect();
        let n = v.len().max(1);
        let mean = v.iter().sum::<f64>() / f(i64::try_from(n).unwrap_or(1));
        let _ = writeln!(
            s,
            "| {lag:+} | {:.4} (mean {mean:.4}) |",
            median(&mut v).unwrap_or(f64::NAN)
        );
    }
    jumps(&mut s, d, &thin, usdc);
    Ok(s)
}

/// Where the USDC prints stand around the moment the USDT price jumps: a clock that ran ahead would put the answer before the jump.
fn jumps(s: &mut String, d: &Day, thin: &[Print], usdc: &str) {
    let mut starts: Vec<(i64, f64)> = Vec::new();
    let mut old = 0usize;
    for (&t, &p) in d.t.iter().zip(&d.p) {
        while d.t.get(old + 1).is_some_and(|&x| x <= t - 10) {
            old += 1;
        }
        let Some(&from) = d.p.get(old) else { continue };
        let way = price(p) / price(from) - 1.0;
        if way.abs() >= 3e-4 && starts.last().is_none_or(|&(l, _)| t - l >= 100) {
            starts.push((t, way.signum()));
        }
    }
    let bins: [(i64, i64); 8] = [
        (-50, -11),
        (-10, -1),
        (0, 0),
        (1, 4),
        (5, 10),
        (11, 20),
        (21, 50),
        (51, 200),
    ];
    let mut hit = [0usize; 8];
    for &(t, way) in &starts {
        let first = thin.partition_point(|x| x.t < t - 50);
        let mut last = first.checked_sub(1).and_then(|i| thin.get(i)).map(|x| x.p);
        for x in thin.iter().skip(first).take_while(|x| x.t <= t + 200) {
            // a print that moved the thin price the jump's way
            if last.is_some_and(|l| (x.p - l) * way > 0.0) {
                for (n, &(a, b)) in hit.iter_mut().zip(&bins) {
                    if (a..=b).contains(&(x.t - t)) {
                        *n += 1;
                    }
                }
            }
            last = Some(x.p);
        }
    }
    let _ = writeln!(s, "\nUSDT jumps of 3 bps and more inside 10 ms: {}. {usdc} prints that moved its price the same way, by their time from the jump:\n\n| ms from the jump | prints | prints per ms |\n|---|---|---|", starts.len());
    for (n, (a, b)) in hit.iter().zip(bins) {
        let k = f(i64::try_from(*n).unwrap_or(0));
        let _ = writeln!(s, "| {a} … {b} | {n} | {:.2} |", k / f(b - a + 1));
    }
}
