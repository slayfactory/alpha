//! The vendor's forced liquidations: one parquet file an hour (`<dir>/<YYYY-MM-DD_HH>.parquet`). An hour without a file is "not covered", never zero.

use crate::breakout::xgrid::xcols::date_of_day;
use anyhow::{Context, Result};
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::record::RowAccessor;
use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::path::Path;

/// One liquidation order. `sell`: a long is closed by force.
#[derive(Clone, Copy, Debug)]
pub struct Liq {
    pub sell: bool,
    pub trade: i64,
    /// the time of receipt: what a robot knows it by
    pub recv: i64,
    pub usd: f64,
}

#[derive(Default)]
pub struct Liqs {
    /// by symbol, sorted by trade time
    pub by_sym: HashMap<String, Vec<Liq>>,
    /// the hours (ms / 3 600 000) with a file
    pub hours: BTreeSet<i64>,
}

const HOUR_MS: i64 = 3_600_000;

fn read_file(path: &Path, out: &mut HashMap<String, Vec<Liq>>) -> Result<()> {
    let file = File::open(path).with_context(|| format!("read {}", path.display()))?;
    let reader = SerializedFileReader::new(file)?;
    let schema = reader.metadata().file_metadata().schema_descr();
    let col = |name: &str| {
        schema
            .columns()
            .iter()
            .position(|c| c.name() == name)
            .with_context(|| format!("{}: no column {name}", path.display()))
    };
    let [sym, side, trade, recv, usd] = [
        col("sym")?,
        col("side")?,
        col("trade_time")?,
        col("recv_ms")?,
        col("notional")?,
    ];
    for row in reader.get_row_iter(None)? {
        let row = row?;
        out.entry(row.get_string(sym)?.clone())
            .or_default()
            .push(Liq {
                sell: row.get_string(side)? == "SELL",
                trade: row.get_long(trade)?,
                recv: row.get_long(recv)?,
                usd: row.get_double(usd)?,
            });
    }
    Ok(())
}

/// The files of the days `lo ..= hi` (epoch days).
pub fn load(dir: &Path, lo: i64, hi: i64) -> Result<Liqs> {
    let mut l = Liqs::default();
    for day in lo..=hi {
        let date = date_of_day(day);
        for h in 0..24 {
            let path = dir.join(format!("{date}_{h:02}.parquet"));
            if !path.exists() {
                continue;
            }
            read_file(&path, &mut l.by_sym)?;
            l.hours.insert(day * 24 + h);
        }
    }
    for v in l.by_sym.values_mut() {
        v.sort_by_key(|x| x.trade);
    }
    Ok(l)
}

/// The files of the listed hours, read by `threads` at once; a listed hour must have its file.
pub fn load_hours(dir: &Path, hours: &[i64], threads: usize) -> Result<Liqs> {
    let n = threads.max(1);
    let parts = std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..n)
            .map(|w| {
                scope.spawn(move || -> Result<HashMap<String, Vec<Liq>>> {
                    let mut got = HashMap::new();
                    for &h in hours.iter().skip(w).step_by(n) {
                        let date = date_of_day(h.div_euclid(24));
                        let name = format!("{date}_{:02}.parquet", h.rem_euclid(24));
                        read_file(&dir.join(name), &mut got)?;
                    }
                    Ok(got)
                })
            })
            .collect();
        jobs.into_iter()
            .map(|j| {
                j.join()
                    .map_err(|_| anyhow::anyhow!("a liquidation reader failed"))?
            })
            .collect::<Result<Vec<_>>>()
    })?;
    let mut l = Liqs {
        hours: hours.iter().copied().collect(),
        ..Liqs::default()
    };
    for part in parts {
        for (sym, v) in part {
            l.by_sym.entry(sym).or_default().extend(v);
        }
    }
    for v in l.by_sym.values_mut() {
        v.sort_by_key(|x| (x.trade, x.recv));
    }
    Ok(l)
}

/// The liquidations of one blow's side around it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Around {
    /// $ received in the minute before the causal end (one second before the first moving print)
    pub usd_1m: f64,
    /// count and $ with the trade time inside the blow `[end, t_ext]`
    pub n_in: u32,
    pub usd_in: f64,
    /// the count in the same stretch ten minutes earlier
    pub n_placebo: u32,
}

const PLACEBO_MS: i64 = 600_000;

impl Liqs {
    /// `None` when an hour of `[end - 11 min, t_ext]` has no file.
    pub fn around(&self, sym: &str, up: bool, end: i64, t_ext: i64) -> Option<Around> {
        let first = (end - PLACEBO_MS - 60_000).div_euclid(HOUR_MS);
        if !(first..=t_ext.div_euclid(HOUR_MS)).all(|h| self.hours.contains(&h)) {
            return None;
        }
        let mut a = Around::default();
        let rows = self.by_sym.get(sym).map_or(&[][..], Vec::as_slice);
        let from = rows.partition_point(|x| x.trade < end - PLACEBO_MS - 60_000);
        // a blow up closes shorts by force: a BUY
        for x in rows
            .iter()
            .skip(from)
            .take_while(|x| x.trade <= t_ext)
            .filter(|x| x.sell != up)
        {
            if x.recv >= end - 60_000 && x.recv < end {
                a.usd_1m += x.usd;
            }
            if x.trade >= end {
                a.n_in += 1;
                a.usd_in += x.usd;
            }
            if x.trade >= end - PLACEBO_MS && x.trade <= t_ext - PLACEBO_MS {
                a.n_placebo += 1;
            }
        }
        Some(a)
    }
}
