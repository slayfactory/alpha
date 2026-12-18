//! The watchlist table: port of `levers.rank_table` / `levers.stage_watch`.
//! `rank[h, coin]` = 1 .. (1 = the highest 3-h NATR of the hour among the coins with a finite NATR and a trailing 24-h quote volume >= `VOL_MIN`), 0 = not eligible.
//! The order is numpy's stable `argsort(-key)` on the f32 NATR: equal NATRs keep the coin order (the sorted symbol list of the tick store).

use super::bars::{hour_series, read_minutes};
use super::VOL_MIN;
use anyhow::Result;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// One coin's hour series: NATR (f32) and the trailing 24-h quote volume at the `NH` hour boundaries.
pub struct HourSeries {
    pub sym: String,
    pub natr: Vec<f32>,
    pub q24: Vec<f64>,
}

/// `levers.coin_series` of the coins `syms` (a coin without minute data is dropped, as `stage_watch` does), in the order of `syms`; `threads` workers.
pub fn series_of(m42: &Path, syms: &[String], threads: usize) -> Result<Vec<HourSeries>> {
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<Option<HourSeries>>> = Mutex::new((0..syms.len()).map(|_| None).collect());
    let err: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(sym) = syms.get(i) else {
                    break;
                };
                match read_minutes(&m42.join(format!("{sym}.m42"))) {
                    Ok(Some(m)) => {
                        let (natr, q24) = hour_series(&m);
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
                    Ok(None) => {}
                    Err(e) => {
                        if let Ok(mut g) = err.lock() {
                            g.get_or_insert(e);
                        }
                        break;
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

/// `levers.rank_table`: the `(hours, ncoin)` row-major table of `i16` (hours = `NH` for the stored series; any length for a test).
pub fn rank_table(series: &[HourSeries]) -> Vec<i16> {
    let nc = series.len();
    let nh = series.first().map_or(0, |s| s.natr.len());
    let mut rank = vec![0i16; nh * nc];
    let mut elig: Vec<(f32, usize)> = Vec::with_capacity(nc);
    for h in 0..nh {
        elig.clear();
        for (k, s) in series.iter().enumerate() {
            if let (Some(&x), Some(&q)) = (s.natr.get(h), s.q24.get(h)) {
                if x.is_finite() && q >= VOL_MIN {
                    elig.push((x, k));
                }
            }
        }
        // stable: descending NATR, ties by the coin index (`argsort(-key, kind="stable")`)
        elig.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (pos, &(_, k)) in elig.iter().enumerate() {
            if let Some(slot) = rank.get_mut(h * nc + k) {
                *slot = i16::try_from(pos + 1).unwrap_or(i16::MAX);
            }
        }
    }
    rank
}
