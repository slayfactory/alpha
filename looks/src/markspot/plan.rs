//! Which coin-hours and which trade files: the hours of the blows of 5 % and more (`marks25.tsv`, status ok) of coins with two and more sources on tape
//! or half of today's weight on tape. `work/symbols/<exchange>.json` are the vendor's symbol lists.

use super::{Args, FUT, GATE, HOUR_MS, KUCOIN, VENDOR};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write;

/// Past this many (coin, hour) the blows are drawn by a fixed seed.
const CAP_HOURS: usize = 20_000;
const BLOW_PCT: f64 = 5.0;
const TICKS: &str = alpha::wickentry::tape::ROOT;

fn vendor_of(name: &str) -> &'static str {
    match name {
        "binance" | "binance_cross" | "binance_cross2" | "binance_cross3" => "binance_spot",
        "okex" => "okx_spot",
        "bybit" => "bybit_spot",
        "bitget" => "bitget_spot",
        "kraken" => "kraken_spot",
        "gateio" => GATE,
        "kucoin" => KUCOIN,
        "binance_future" => FUT,
        _ => "-",
    }
}

/// `X*1000` = a multiple, `A*B` = a product of two pairs, `A/B` = a quotient (Binance's cross sources only).
fn expression(name: &str, sym: &str) -> (String, f64, Option<(char, String)>) {
    if let Some((a, b)) = sym.split_once('*') {
        return match b.parse::<f64>() {
            Ok(m) => (a.into(), m, None),
            Err(_) => (a.into(), 1.0, Some(('*', b.into()))),
        };
    }
    if let Some((a, b)) = sym.split_once('/') {
        return if name.starts_with("binance_cross") {
            (a.into(), 1.0, Some(('/', b.into())))
        } else {
            (format!("{a}_{b}"), 1.0, None)
        };
    }
    (sym.into(), 1.0, None)
}

fn listed(a: &Args) -> Result<HashMap<&'static str, HashSet<String>>> {
    let mut out = HashMap::new();
    for v in VENDOR {
        let path = a.work.join("symbols").join(format!("{v}.json"));
        let j: serde_json::Value = serde_json::from_slice(
            &std::fs::read(&path).with_context(|| path.display().to_string())?,
        )?;
        let set: HashSet<String> = j["symbols"]
            .as_array()
            .context("no symbols")?
            .iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect();
        out.insert(v, set);
    }
    Ok(out)
}

pub fn run(a: &Args) -> Result<()> {
    let listed = listed(a)?;
    let text = std::fs::read_to_string(&a.blows)?;
    let head: Vec<&str> = text.lines().next().context("empty")?.split('\t').collect();
    let col = |n: &str| head.iter().position(|x| *x == n).context(n.to_string());
    let (cs, ct, cr, ce, cst) = (
        col("coin")?,
        col("t0")?,
        col("ref")?,
        col("ext")?,
        col("status")?,
    );
    let mut blows: BTreeMap<String, Vec<i64>> = Default::default();
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[cst] != "ok" || f[cs] == "LYNUSDT" {
            continue;
        }
        let (r, e): (f64, f64) = (f[cr].parse()?, f[ce].parse()?);
        if (e / r - 1.0).abs() * 100.0 >= BLOW_PCT {
            blows.entry(f[cs].into()).or_default().push(f[ct].parse()?);
        }
    }
    let all_blows: usize = blows.values().map(Vec::len).sum();
    let mut src = String::from("coin\tvenue\tname\tvsym\tweight\tmult\tleg_op\tleg\n");
    let mut hrs = String::from("coin\thour\tblows\n");
    let (mut coins, mut used_blows, mut n_hours) = (0usize, 0usize, 0usize);
    let (mut no_rows, mut no_const, mut thin) = (Vec::new(), Vec::new(), Vec::new());
    let mut names: BTreeSet<String> = BTreeSet::new();
    let (mut sh_sum, mut sh_spot_sum) = (0.0, 0.0);
    let mut unknown: BTreeMap<String, usize> = Default::default();
    let mut arch: BTreeSet<(&str, String, String)> = BTreeSet::new();
    let mut klines: BTreeSet<(String, String)> = BTreeSet::new();
    for (coin, t0s) in &blows {
        let path = a.constituents.join(format!("{coin}.json"));
        let parsed: Option<serde_json::Value> = std::fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok());
        let Some(list) = parsed.as_ref().and_then(|j| j["constituents"].as_array()) else {
            no_const.push(coin.clone());
            continue;
        };
        let mut sources = Vec::new();
        for c in list {
            let name = c["exchange"].as_str().context("exchange")?;
            let sym = c["symbol"].as_str().context("symbol")?;
            let weight: f64 = c["weight"].as_str().context("weight")?.parse()?;
            names.insert(name.to_string());
            let (vsym, mult, leg) = expression(name, sym);
            let mut venue = vendor_of(name);
            let have = match venue {
                "-" => false,
                FUT => std::path::Path::new(TICKS).join(&vsym).is_dir(),
                GATE | KUCOIN => true,
                v => {
                    let l = &listed[v];
                    l.contains(&vsym) && leg.as_ref().is_none_or(|(_, b)| l.contains(b))
                }
            };
            if !have {
                if venue != "-" {
                    *unknown.entry(format!("{venue} {vsym}")).or_default() += 1;
                }
                venue = "-";
            }
            sources.push((venue, name.to_string(), vsym, weight, mult, leg));
        }
        let total: f64 = sources.iter().map(|s| s.3).sum();
        let on: Vec<_> = sources.iter().filter(|s| s.0 != "-").collect();
        let share = on.iter().map(|s| s.3).sum::<f64>() / total;
        if !(on.len() >= 2 || share >= 0.5) {
            thin.push(coin.clone());
            continue;
        }
        let rows = super::mark_rows(a, coin);
        let mut per: BTreeMap<i64, usize> = Default::default();
        for &t in t0s {
            let h = t.div_euclid(HOUR_MS);
            let at = rows.partition_point(|x| x.0 < h * HOUR_MS);
            if rows.get(at).is_some_and(|x| x.0 < (h + 1) * HOUR_MS) {
                *per.entry(h).or_default() += 1;
            }
        }
        if per.is_empty() {
            no_rows.push(coin.clone());
            continue;
        }
        coins += 1;
        n_hours += per.len();
        for (h, n) in &per {
            used_blows += n;
            writeln!(hrs, "{coin}\t{h}\t{n}")?;
            let spot = on.iter().filter(|s| s.0 != FUT).map(|s| s.3).sum::<f64>() / total;
            sh_sum += share;
            sh_spot_sum += spot;
            let day = chrono::DateTime::from_timestamp_millis(h * HOUR_MS).context("hour")?;
            for s in &on {
                match s.0 {
                    GATE => {
                        arch.insert((GATE, s.2.clone(), day.format("%Y%m").to_string()));
                    }
                    KUCOIN => {
                        arch.insert((KUCOIN, s.2.clone(), day.format("%Y-%m-%d").to_string()));
                    }
                    _ => {}
                }
            }
        }
        for s in &sources {
            let (op, leg) = s.5.clone().map_or(('-', "-".into()), |x| x);
            writeln!(
                src,
                "{coin}\t{}\t{}\t{}\t{:.8}\t{}\t{op}\t{leg}",
                s.0,
                s.1,
                s.2,
                s.3 / total,
                s.4
            )?;
            if s.0 != "-" && s.0 != FUT {
                klines.insert((s.0.to_string(), s.2.clone()));
            }
        }
    }
    anyhow::ensure!(
        n_hours <= CAP_HOURS,
        "{n_hours} coin-hours: draw by seed first"
    );
    let mut list = String::new();
    for (v, s, d) in &arch {
        writeln!(list, "{v}\t{s}\t{d}")?;
    }
    let mut kl = String::new();
    for (v, s) in &klines {
        writeln!(kl, "{v}\t{s}")?;
    }
    std::fs::write(a.work.join("sources.tsv"), src)?;
    std::fs::write(a.work.join("hours.tsv"), hrs)?;
    std::fs::write(a.work.join("arch.tsv"), list)?;
    std::fs::write(a.work.join("klines.tsv"), kl)?;
    let summary = format!(
        "blows of 5 % and more (LYNUSDT out): {all_blows}, coins {}\nchosen: coins {coins}, coin-hours {n_hours}, blows {used_blows}\nmean share of today's weight on tape per coin-hour (listed, not yet fetched): {:.3} with our futures, {:.3} spot only\nno constituents: {no_const:?}\nunder two sources and half the weight: {thin:?}\nno mark rows: {no_rows:?}\nexchanges named: {names:?}\nsources named but not listed at the vendor / no tick store: {unknown:?}\n",
        blows.len(),
        sh_sum / n_hours as f64,
        sh_spot_sum / n_hours as f64,
    );
    std::fs::write(a.work.join("plan.txt"), &summary)?;
    print!("{summary}");
    Ok(())
}
