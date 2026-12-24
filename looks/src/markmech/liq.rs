//! M4: the ms of the forced liquidations after the whole second (trade time), by month, hour, the coin's turnover and by how many coins have one in the same second.

use super::data::{symbols, FIRST_DAY};
use super::m1::month;
use super::stats::quantile;
use super::Args;
use alpha::wickwalk::num::f64_from_usize;
use alpha::wickwalk::tape::{CoinTape, DAY_MS};
use anyhow::{Context, Result};
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::record::RowAccessor;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;

/// The mean traded $ a day of a coin on every fourth day of the window (a label for the turnover).
fn turnover(a: &Args, syms: &[String]) -> HashMap<String, f64> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let got = std::sync::Mutex::new(HashMap::new());
    std::thread::scope(|s| {
        for _ in 0..a.threads {
            s.spawn(|| loop {
                let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(sym) = syms.get(n) else { break };
                let mut tape = CoinTape::with_last_day(&a.tape, sym, super::data::LAST_DAY);
                let (mut usd, mut days) = (0.0, 0.0);
                for d in (FIRST_DAY..=super::data::LAST_DAY).step_by(4) {
                    let (v, ok) = tape.usd(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS);
                    if ok {
                        usd += v;
                        days += 1.0;
                    }
                }
                if days > 0.0 {
                    if let Ok(mut g) = got.lock() {
                        g.insert(sym.clone(), usd / days);
                    }
                }
            });
        }
    });
    got.into_inner().unwrap_or_default()
}

pub fn run(a: &Args) -> Result<()> {
    let mut files: Vec<_> = fs::read_dir(&a.liq)
        .context("liquidations dir")?
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| ("2026-10-01".."2026-12-19").contains(&n))
        })
        .collect();
    files.sort();
    let mut all: Vec<(i64, String, bool)> = Vec::new();
    for path in &files {
        let r = SerializedFileReader::new(fs::File::open(path)?)
            .with_context(|| path.display().to_string())?;
        let schema = r.metadata().file_metadata().schema_descr();
        let col = |n: &str| {
            schema
                .columns()
                .iter()
                .position(|c| c.name() == n)
                .context("column")
        };
        let (s, side, t) = (col("sym")?, col("side")?, col("trade_time")?);
        for row in r.get_row_iter(None)? {
            let row = row?;
            let sym = row.get_string(s)?;
            if sym != "LYNUSDT" {
                all.push((
                    row.get_long(t)?,
                    sym.clone(),
                    row.get_string(side)? == "SELL",
                ));
            }
        }
    }
    all.sort();
    all.dedup();
    let syms = symbols(&a.symbols)?;
    let usd = turnover(a, &syms);
    let mut sorted: Vec<f64> = usd.values().copied().collect();
    let (t1, t2) = (
        quantile(&mut sorted, 1.0 / 3.0),
        quantile(&mut sorted, 2.0 / 3.0),
    );
    let mut coins: HashMap<i64, HashSet<&str>> = HashMap::new();
    for (t, s, _) in &all {
        coins.entry(t.div_euclid(1000)).or_default().insert(s);
    }
    // (cut, group, "every" | "first of the coin in the second") -> ms
    let mut got: BTreeMap<(&str, String, &str), Vec<f64>> = BTreeMap::new();
    let mut seen: HashSet<(i64, &str)> = HashSet::new();
    for (t, s, _) in &all {
        let sec = t.div_euclid(1000);
        let ms = f64_from_usize(usize::try_from(t.rem_euclid(1000))?);
        let first = seen.insert((sec, s));
        let n = coins.get(&sec).map_or(0, HashSet::len);
        let busy = match n {
            0 | 1 => "a 1 coin",
            2..=5 => "b 2 - 5 coins",
            6..=20 => "c 6 - 20 coins",
            21..=50 => "d 21 - 50 coins",
            _ => "e over 50 coins",
        };
        let hour = format!("{:02}", t.rem_euclid(DAY_MS) / 3_600_000);
        let turn = match usd.get(s) {
            None => "d no turnover",
            Some(&v) if v < t1 => "a low third",
            Some(&v) if v < t2 => "b middle third",
            Some(_) => "c high third",
        };
        for (cut, group) in [
            ("all", "all".to_string()),
            ("month", month(*t).to_string()),
            ("utc hour", hour),
            ("turnover", turn.to_string()),
            ("coins in the second", busy.to_string()),
        ] {
            got.entry((cut, group.clone(), "every"))
                .or_default()
                .push(ms);
            if first {
                got.entry((cut, group, "first of the coin in the second"))
                    .or_default()
                    .push(ms);
            }
        }
    }
    let mut out = String::from("cut\tgroup\trows\tn\tp05\tp10\tp25\tp50\tp75\tp90\tshare_0_50\tshare_50_250\tshare_250_500\tshare_500_1000\n");
    for ((cut, group, rows), v) in &mut got {
        let n = v.len();
        let share = |lo: f64, hi: f64| {
            f64_from_usize(v.iter().filter(|x| **x >= lo && **x < hi).count()) / f64_from_usize(n)
        };
        let shares = [
            share(0.0, 50.0),
            share(50.0, 250.0),
            share(250.0, 500.0),
            share(500.0, 1000.0),
        ];
        let _ = write!(out, "{cut}\t{group}\t{rows}\t{n}");
        for p in [0.05, 0.1, 0.25, 0.5, 0.75, 0.9] {
            let _ = write!(out, "\t{}", quantile(v, p));
        }
        for s in shares {
            let _ = write!(out, "\t{s:.3}");
        }
        out.push('\n');
    }
    let _ = writeln!(
        out,
        "# files {} liquidation rows {} seconds {} turnover thirds $ a day {t1:.0} {t2:.0}",
        files.len(),
        all.len(),
        coins.len()
    );
    fs::write(a.out.join("m4-ms.tsv"), out)?;
    Ok(())
}
