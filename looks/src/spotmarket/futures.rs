//! The same detector on the contract of every coin that had a spot blow: the tick store's days of 1 October - 18 December (`fut.tsv`, `fut_days.tsv`), the contract's price beside the spot's reference at
//! each spot blow (`fut_at.tsv`: the same ticker can be another coin), and `fut.list`: the archive files of the spot-blow days the store lacks (a second run reads them from `<work>/fut`).

use super::{parallel, read, Args, DAY_MS, FIRST_DAY, LAST_DAY, WIN_1S, X_LIVE, X_LOW};
use alpha::wickentry::blowlist::Detector;
use alpha::wickentry::tape::CoinTape;
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// The contracts a spot coin can have: (symbol, how many spot units one contract unit is).
pub fn contracts(coin: &str) -> Vec<(String, f64)> {
    let mut names = vec![coin];
    if coin == "LUNA" {
        names.push("LUNA2");
    }
    let mut out = Vec::new();
    for name in names {
        for (pre, mult) in [("", 1.0), ("1000", 1e3), ("1000000", 1e6), ("1M", 1e6)] {
            for q in ["USDT", "USDC"] {
                out.push((format!("{pre}{name}{q}"), mult));
            }
        }
    }
    out
}

struct Job {
    sym: String,
    coin: String,
    mult: f64,
    /// the spot blows of the coin: (spot symbol, time, reference price)
    spot: Vec<(String, i64, f64)>,
}

#[derive(Default)]
struct Out {
    blows: String,
    days: String,
    at: String,
    want: Vec<String>,
}

/// (ms, price) of one day: from the store, else from a downloaded archive file.
fn day_prints(
    a: &Args,
    tape: &mut CoinTape,
    sym: &str,
    d: i64,
) -> Result<Option<(Vec<i64>, Vec<f64>)>> {
    let s = tape.slice(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS);
    if s.ok && !s.t.is_empty() {
        #[allow(clippy::cast_precision_loss)]
        let p = s.pe8.iter().map(|&x| x as f64 / 1e8).collect();
        return Ok(Some((s.t, p)));
    }
    let path = a
        .work
        .join("fut")
        .join(format!("{sym}-aggTrades-{}.zip", read::date(d)));
    if !path.exists() {
        return Ok(None);
    }
    let x = read::Prints::load(&path, d)?;
    Ok(Some((x.t, x.p)))
}

fn one(a: &Args, job: &Job) -> Result<Out> {
    let mut out = Out::default();
    let mut tape = CoinTape::with_last_day(&a.root, &job.sym, LAST_DAY);
    let mut det = [
        (5, Detector::new(X_LIVE, &WIN_1S)),
        (3, Detector::new(X_LOW, &WIN_1S)),
    ];
    let spot_days: BTreeSet<i64> = job.spot.iter().map(|s| s.1.div_euclid(DAY_MS)).collect();
    for d in FIRST_DAY..=LAST_DAY {
        let Some((t, p)) = day_prints(a, &mut tape, &job.sym, d)? else {
            det.iter_mut().for_each(|x| x.1.gap());
            if spot_days.contains(&d) {
                out.want
                    .push(format!("{}-aggTrades-{}.zip", job.sym, read::date(d)));
            }
            continue;
        };
        writeln!(out.days, "{}\t{}\t{d}", job.sym, job.coin)?;
        for (level, det) in &mut det {
            let (mut rows, mut moved) = (Vec::new(), Vec::new());
            det.day(&t, &p, (d + 1) * DAY_MS, d * DAY_MS, &mut rows, &mut moved);
            for r in rows {
                writeln!(
                    out.blows,
                    "{level}\t{}\t{}\t{}\t{}",
                    job.sym, job.coin, r.sd, r.t
                )?;
            }
        }
        for (spot, at, ref_p) in job.spot.iter().filter(|s| s.1.div_euclid(DAY_MS) == d) {
            let k = t.partition_point(|&x| x <= at - 1000);
            if let Some(&price) = k.checked_sub(1).and_then(|k| p.get(k)) {
                writeln!(
                    out.at,
                    "{spot}\t{at}\t{}\t{}\t{:.4}",
                    job.sym,
                    job.coin,
                    price / (ref_p * job.mult)
                )?;
            }
        }
    }
    Ok(out)
}

pub fn run(a: &Args) -> Result<()> {
    let coin_of: BTreeMap<String, String> = read::tsv(&a.out.join("pairs.tsv"))?
        .into_iter()
        .map(|r| {
            Ok((
                read::cell(&r, 0)?.to_string(),
                read::cell(&r, 1)?.to_string(),
            ))
        })
        .collect::<Result<_>>()?;
    let mut spot: BTreeMap<String, Vec<(String, i64, f64)>> = BTreeMap::new();
    for r in read::tsv(&a.out.join("blows.tsv"))? {
        let sym = read::cell(&r, 1)?.to_string();
        let coin = coin_of.get(&sym).cloned().unwrap_or_default();
        spot.entry(coin)
            .or_default()
            .push((sym, read::num(&r, 4)?, read::num(&r, 7)?));
    }
    let listed: BTreeSet<String> = std::fs::read_to_string(a.work.join("futures.txt"))?
        .lines()
        .map(str::to_string)
        .collect();
    let mut jobs = Vec::new();
    let mut map = String::from("coin\tcontract\tin_store\n");
    for (coin, blows) in &spot {
        for (sym, mult) in contracts(coin) {
            let in_store = a.root.join(&sym).is_dir();
            if !in_store && !listed.contains(&sym) {
                continue;
            }
            writeln!(map, "{coin}\t{sym}\t{}", u8::from(in_store))?;
            jobs.push(Job {
                sym,
                coin: coin.clone(),
                mult,
                spot: blows.clone(),
            });
        }
    }
    let out = parallel(a.threads, &jobs, |j| one(a, j))?;
    let mut blows = String::from("level\tsymbol\tcoin\tsd\tt\n");
    let mut days = String::from("symbol\tcoin\tday\n");
    let mut at = String::from("spot\tt\tsymbol\tcoin\tratio\n");
    let mut want = String::new();
    for o in out {
        blows.push_str(&o.blows);
        days.push_str(&o.days);
        at.push_str(&o.at);
        for name in o.want {
            let sym = name.split('-').next().unwrap_or("");
            writeln!(
                want,
                "https://data.binance.vision/data/futures/um/daily/aggTrades/{sym}/{name}\t{name}"
            )?;
        }
    }
    println!(
        "coins with spot blows {}, contracts read {}, contract blow rows {}, spot-blow days the store lacks {}",
        spot.len(),
        jobs.len(),
        blows.lines().count() - 1,
        want.lines().count()
    );
    std::fs::write(a.out.join("fut.tsv"), blows)?;
    std::fs::write(a.out.join("fut_days.tsv"), days)?;
    std::fs::write(a.out.join("fut_at.tsv"), at)?;
    std::fs::write(a.out.join("fut_map.tsv"), map)?;
    std::fs::write(a.work.join("fut.list"), want)?;
    Ok(())
}
