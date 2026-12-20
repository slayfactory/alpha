//! The watchlist rank table over a chosen last day: `alpha-wickfit watch` is tied to the stored window (`wickfit::NH` = 337 days, the 13.11.2026 bound), month C needs the hours to 13.12.2026. The same code as
//! `wickfit::watch::series_of` (`levers.stage_watch`: `levers.coin_series` of every coin of the tick store that has minute bars) with the window as a parameter; the rank rule is `wickfit::watch::rank_table`
//! (`levers.rank_table`, the number of hours follows from the series). Written as `rank.i16` (`hours x coins`, little endian `i16`) + `rank-syms.txt`, the layout `io::read_rank` reads.

use crate::wickfit::bars::{hour_series_span, read_minutes_into_span, Minutes};
use crate::wickfit::watch::{rank_table, HourSeries};
use crate::wickfit::{DAY0, DM, LOOK};
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Hours of the run `DAY0 ..= day1` (`levers.NH`).
pub fn hours(day1: i64) -> usize {
    usize::try_from((day1 - DAY0 + 1) * 24).unwrap_or(0)
}

/// The coins of the tick store (its directories, sorted), the list `levers.stage_watch` walks; `only` keeps a few of them (a short check).
pub fn store_coins(root: &Path, only: &[String]) -> Result<Vec<String>> {
    let mut syms: Vec<String> = fs::read_dir(root)
        .with_context(|| format!("read {}", root.display()))?
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    syms.sort();
    if !only.is_empty() {
        syms.retain(|s| only.contains(s));
    }
    Ok(syms)
}

/// `wickfit::watch::series_of` for the window `[DAY0 - 1, day1]`: the hour series of every coin that has minute bars in it (a coin without them is dropped), in the order of `syms`.
pub fn series_span(
    m42: &Path,
    syms: &[String],
    threads: usize,
    day1: i64,
) -> Result<Vec<HourSeries>> {
    let nh = hours(day1);
    let npos = (nh / 24 + 1) * DM;
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<Option<HourSeries>>> = Mutex::new((0..syms.len()).map(|_| None).collect());
    let err: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| {
                let mut m = Minutes::with_len(npos);
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(sym) = syms.get(i) else {
                        break;
                    };
                    match read_minutes_into_span(&m42.join(format!("{sym}.m42")), &mut m, day1) {
                        Ok(true) => {
                            let (natr, q24) = hour_series_span(&m, LOOK, nh);
                            if let Ok(mut g) = out.lock() {
                                if let Some(slot) = g.get_mut(i) {
                                    *slot = Some(HourSeries {
                                        sym: sym.clone(),
                                        natr,
                                        q24,
                                    });
                                }
                            }
                        }
                        Ok(false) => {}
                        Err(e) => {
                            if let Ok(mut g) = err.lock() {
                                g.get_or_insert(e);
                            }
                            break;
                        }
                    }
                }
            });
        }
    });
    if let Ok(mut g) = err.lock() {
        if let Some(e) = g.take() {
            return Err(e);
        }
    }
    let v = out.into_inner().unwrap_or_default();
    Ok(v.into_iter().flatten().collect())
}

/// The rank table of the series and its files `rank.i16` + `rank-syms.txt` in `out`; returns (coins, hours).
pub fn write_rank(out: &Path, series: &[HourSeries]) -> Result<(usize, usize)> {
    let rank = rank_table(series);
    fs::create_dir_all(out).with_context(|| format!("create {}", out.display()))?;
    let names: Vec<&str> = series.iter().map(|s| s.sym.as_str()).collect();
    fs::write(out.join("rank-syms.txt"), names.join("\n") + "\n").context("write rank-syms.txt")?;
    let bytes: Vec<u8> = rank.iter().flat_map(|x| x.to_le_bytes()).collect();
    fs::write(out.join("rank.i16"), bytes).context("write rank.i16")?;
    let nh = series.first().map_or(0, |s| s.natr.len());
    Ok((series.len(), nh))
}
