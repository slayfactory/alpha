//! The sweep: every NATR window of a list, for every coin, over the whole seen window, in ONE pass over resident data (В-324: the metric is variants a second, with variants, wall and cores beside it).
//!
//! The Python (`wick_r6.rank_table_for`) sets `setups.LOOK` and decodes every coin's minute store again for each window it wants (`pool.map(levers.coin_series)`); here a coin is decoded ONCE per thread into reused buffers
//! (`bars::Minutes`, TR, the prefix sums of TR, the count of non-finite TRs, the prefix sums of the quote volume: allocated once per thread, never per minute), and a window is then `NH` subtractions from the same sums
//! (`bars::natr_one`) — the mean of the `look` TRs before an hour boundary is `(cs[i] - cs[i - look]) / look`. Threads share the coins (an atomic counter), never a buffer.
//! The rank table of every window (`rank_tables`) is a sort of the eligible coins of an hour, threads over blocks of hours; `top = Some(n)` keeps the exact ranks 1 ..= n and leaves the rest 0 (the gates read ranks up to 40 only,
//! `levers.SELECTORS`; a table cut this way is NOT equal to the Python's table beyond n, and is labelled so wherever it is reported).
//! A window's NATR is bit for bit `bars::hour_series_look`, which is the Python's `coin_series` with `setups.LOOK = look` (tests, and the stored runs on srv).

use super::bars::{bad_into, natr_one, prefix_into, read_minutes_into, true_range_into, Minutes};
use super::{NH, VOL_MIN};
use crate::wickwalk::num::f32_from_f64;
use anyhow::Result;
use std::cmp::Ordering as Ord_;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// The hour series of the kept coins for every window: `natr[v][k * NH + h]` (f32, coin-major), `q24[k * NH + h]` (f64, the same for every window).
pub struct Sweep {
    pub syms: Vec<String>,
    pub looks: Vec<usize>,
    pub natr: Vec<Vec<f32>>,
    pub q24: Vec<f64>,
}

/// The buffers one thread reuses for coin after coin.
struct Work {
    m: Minutes,
    tr: Vec<f64>,
    cs: Vec<f64>,
    bad: Vec<u32>,
    qcs: Vec<f64>,
}

impl Work {
    fn new() -> Work {
        Work {
            m: Minutes::new(),
            tr: Vec::new(),
            cs: Vec::new(),
            bad: Vec::new(),
            qcs: Vec::new(),
        }
    }
}

struct CoinOut {
    natr: Vec<Vec<f32>>,
    q24: Vec<f64>,
}

fn one_coin(path: &Path, looks: &[usize], w: &mut Work) -> Result<Option<CoinOut>> {
    if !read_minutes_into(path, &mut w.m)? {
        return Ok(None);
    }
    true_range_into(&w.m.h, &w.m.l, &w.m.c, &mut w.tr);
    prefix_into(&w.tr, &mut w.cs);
    bad_into(&w.tr, &mut w.bad);
    prefix_into(&w.m.q, &mut w.qcs);
    let natr = looks
        .iter()
        .map(|&look| {
            (0..NH)
                .map(|k| f32_from_f64(natr_one(&w.cs, &w.bad, look, super::DM + k * 60)))
                .collect()
        })
        .collect();
    let q24 = (0..NH)
        .map(|k| {
            let hi = super::DM + k * 60;
            match (w.qcs.get(hi), w.qcs.get(hi - super::DM)) {
                (Some(a), Some(b)) => a - b,
                _ => f64::NAN,
            }
        })
        .collect();
    Ok(Some(CoinOut { natr, q24 }))
}

/// Every window of `looks` for every coin of `syms` that has minute data (a coin without is dropped, as `stage_watch` does), `threads` workers over the coins.
pub fn sweep(m42: &Path, syms: &[String], looks: &[usize], threads: usize) -> Result<Sweep> {
    let next = AtomicUsize::new(0);
    let slots: Mutex<Vec<Option<CoinOut>>> = Mutex::new((0..syms.len()).map(|_| None).collect());
    let err: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| {
                let mut w = Work::new();
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(sym) = syms.get(i) else {
                        break;
                    };
                    match one_coin(&m42.join(format!("{sym}.m42")), looks, &mut w) {
                        Ok(Some(o)) => {
                            if let Ok(mut g) = slots.lock() {
                                if let Some(slot) = g.get_mut(i) {
                                    *slot = Some(o);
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
                }
            });
        }
    });
    if let Ok(mut g) = err.lock() {
        if let Some(e) = g.take() {
            return Err(e);
        }
    }
    let slots = slots.into_inner().unwrap_or_default();
    let kept: Vec<(usize, CoinOut)> = slots
        .into_iter()
        .enumerate()
        .filter_map(|(i, o)| o.map(|o| (i, o)))
        .collect();
    let mut natr: Vec<Vec<f32>> = looks
        .iter()
        .map(|_| Vec::with_capacity(kept.len() * NH))
        .collect();
    let mut q24 = Vec::with_capacity(kept.len() * NH);
    let mut names = Vec::with_capacity(kept.len());
    for (i, o) in &kept {
        names.push(syms.get(*i).cloned().unwrap_or_default());
        for (nv, ov) in natr.iter_mut().zip(&o.natr) {
            nv.extend_from_slice(ov);
        }
        q24.extend_from_slice(&o.q24);
    }
    Ok(Sweep {
        syms: names,
        looks: looks.to_vec(),
        natr,
        q24,
    })
}

/// Descending NATR, ties by the coin index: the order of numpy's stable `argsort(-key)`.
fn better(a: &(f32, u32), b: &(f32, u32)) -> Ord_ {
    b.0.partial_cmp(&a.0)
        .unwrap_or(Ord_::Equal)
        .then(a.1.cmp(&b.1))
}

/// The ranks of one hour from its eligible coins `(NATR, coin)`: 1 = the highest; `top = Some(n)` keeps ranks 1 ..= n only.
fn rank_row(elig: &mut [(f32, u32)], top: Option<usize>, row: &mut [i16]) {
    let cnt = match top {
        Some(n) if n < elig.len() => {
            if n > 0 {
                elig.select_nth_unstable_by(n - 1, better);
            }
            n
        }
        _ => elig.len(),
    };
    let Some(kept) = elig.get_mut(..cnt) else {
        return;
    };
    kept.sort_unstable_by(better);
    for (pos, e) in kept.iter().enumerate() {
        if let Some(slot) = row.get_mut(e.1 as usize) {
            *slot = i16::try_from(pos + 1).unwrap_or(i16::MAX);
        }
    }
}

/// Hours of a block a thread takes at a time.
const HB: usize = 32;

/// The rank table (`levers.rank_table`, `(NH, ncoin)` row-major `i16`) of every window of the sweep; threads over blocks of hours, one scratch list per thread.
pub fn rank_tables(sw: &Sweep, top: Option<usize>, threads: usize) -> Vec<Vec<i16>> {
    let nc = sw.syms.len();
    let mut out = Vec::with_capacity(sw.looks.len());
    for nat in &sw.natr {
        let mut rank = vec![0i16; NH * nc];
        if nc > 0 {
            let blocks = Mutex::new(rank.chunks_mut(HB * nc).enumerate());
            std::thread::scope(|s| {
                for _ in 0..threads.max(1) {
                    s.spawn(|| {
                        let mut elig: Vec<(f32, u32)> = Vec::with_capacity(nc);
                        loop {
                            let item = blocks.lock().ok().and_then(|mut g| g.next());
                            let Some((bi, block)) = item else { break };
                            for (r, row) in block.chunks_mut(nc).enumerate() {
                                let h = bi * HB + r;
                                elig.clear();
                                for (k, (nrow, qrow)) in
                                    (0u32..).zip(nat.chunks_exact(NH).zip(sw.q24.chunks_exact(NH)))
                                {
                                    if let (Some(&x), Some(&q)) = (nrow.get(h), qrow.get(h)) {
                                        if x.is_finite() && q >= VOL_MIN {
                                            elig.push((x, k));
                                        }
                                    }
                                }
                                rank_row(&mut elig, top, row);
                            }
                        }
                    });
                }
            });
        }
        out.push(rank);
    }
    out
}
