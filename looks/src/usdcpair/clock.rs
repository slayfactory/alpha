//! One coin-day: are the two tapes on one clock. (1) The USDT day of the tick store against the public `aggTrades` of the same day, row by row: the store carries `transact_time`.
//! (2) The USDC prints against the USDT price `lag` ms away: the distance of the two, less the day's median ratio, is smallest where the clocks agree.

use super::engine::{f, median, Print};
use super::feed::{deep_path, price, thin_day, thin_path, Deep};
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
    Ok(s)
}
