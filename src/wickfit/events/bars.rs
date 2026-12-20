//! Stage bars: port of `setups.py` `coin_bars` / `bar_events` / `stage_bars`. For every coin of the tick store with a minute file: the candles of the window (one more day in front for the NATR look-back), the
//! candidates of the LOOSEST cell (depth >= 1 %, z >= 3, share >= 0.6, wick >= 2 x body), then the cross-section rank of every candidate (the share of the coins whose NATR at that minute is below this coin's, the
//! float32 NATR matrix as the Python keeps it). The window bounds are parameters (the Python asserts the last day is 13.11.2026; this port has no such bound).

use super::np::{at, np_min};
use super::{Cand, Window, DM};
use crate::breakout::bars42::{decode_day, MAGIC_STORE};
use crate::breakout::par_map;
use crate::wickfit::bars::{natr_full, np_max, prefix_sums, Minutes};
use crate::wickwalk::num::{f32_from_f64, f64_from_i64, f64_from_usize};
use anyhow::{bail, Context, Result};
use std::fs;
use std::path::Path;

/// The loosest cell of the grid (`setups.DEPTHS[0]`, `ZS[0]`, `SHARE`, `WB`).
const DEPTH0: f64 = 0.01;
const Z0: f64 = 3.0;
const SHARE: f64 = 0.6;
const WB: f64 = 2.0;
/// The candidates of one coin and the NATR of its window minutes as float32 (`setups.coin_bars`).
pub struct CoinBars {
    pub natr: Vec<f32>,
    pub cands: Vec<Cand>,
}

fn u32_at(b: &[u8], p: usize) -> Result<u32> {
    let s: [u8; 4] = b
        .get(p..p + 4)
        .and_then(|x| x.try_into().ok())
        .context("m42 truncated")?;
    Ok(u32::from_le_bytes(s))
}

/// `setups.coin_bars` up to the candle arrays: the days `[day0 - 1, day1]` of the store, a day the store does not hold stays NaN; `None` when the coin has no file or no day of the window.
pub fn read_window_minutes(path: &Path, w: &Window) -> Result<Option<Minutes>> {
    if !path.exists() {
        return Ok(None);
    }
    let b = fs::read(path).with_context(|| path.display().to_string())?;
    if b.get(..4) != Some(&MAGIC_STORE[..]) {
        bail!("{}: not an .m42", path.display());
    }
    let npos = w.npos();
    let mut m = Minutes {
        o: vec![f64::NAN; npos],
        h: vec![f64::NAN; npos],
        l: vec![f64::NAN; npos],
        c: vec![f64::NAN; npos],
        q: vec![f64::NAN; npos],
    };
    let nd = u32_at(&b, 4)? as usize;
    let mut got = false;
    let mut day = [0i64; 5 * DM];
    for k in 0..nd {
        let e = 12 + k * 12;
        let d = i64::from(u32_at(&b, e)? as i32);
        let (off, len) = (u32_at(&b, e + 4)? as usize, u32_at(&b, e + 8)? as usize);
        if !(w.day0 - 1..=w.day1).contains(&d) {
            continue;
        }
        let z = b.get(off..off + len).context("m42 chunk out of file")?;
        decode_day(z, &mut day).with_context(|| format!("{} day {d}", path.display()))?;
        let Ok(day_ix) = usize::try_from(d - w.day0 + 1) else {
            continue;
        };
        let p0 = day_ix * DM;
        let cols: [(f64, &mut Vec<f64>); 5] = [
            (1e8, &mut m.o),
            (1e8, &mut m.h),
            (1e8, &mut m.l),
            (1e8, &mut m.c),
            (1e5, &mut m.q),
        ];
        for (chunk, (div, dst)) in day.chunks_exact(DM).zip(cols) {
            if let Some(out) = dst.get_mut(p0..p0 + DM) {
                for (o, &v) in out.iter_mut().zip(chunk) {
                    *o = f64_from_i64(v) / div;
                }
            }
        }
        got = true;
    }
    Ok(got.then_some(m))
}

/// The candidate of one side at array minute `mi`, if the loosest cell holds it (`setups.bar_events`).
pub fn candidate(
    m: &Minutes,
    natr: &[f64],
    qcs: &[f64],
    mi: usize,
    side: i8,
    base: i64,
) -> Option<Cand> {
    let (o, h, l, c, q) = (
        at(&m.o, mi),
        at(&m.h, mi),
        at(&m.l, mi),
        at(&m.c, mi),
        at(&m.q, mi),
    );
    let pc = at(&m.c, mi.checked_sub(1)?);
    let nat = at(natr, mi);
    if !nat.is_finite() {
        return None;
    }
    let (top, bot) = (np_max(o, c), np_min(o, c));
    let body = (c - o).abs();
    let rng = h - l;
    let (wick, reference) = if side == 1 {
        (bot - l, bot)
    } else {
        (h - top, top)
    };
    let depth = wick / reference;
    let z = wick / (nat * pc);
    let share = wick / rng;
    if !(depth >= DEPTH0 && z >= Z0 && share >= SHARE && wick >= WB * body) {
        return None;
    }
    let wb = if body > 0.0 {
        wick / np_max(body, 1e-30)
    } else {
        f64::INFINITY
    };
    let q60 = if mi >= 60 {
        at(qcs, mi) - at(qcs, mi - 60)
    } else {
        f64::NAN
    };
    Some(Cand {
        coin: 0,
        side,
        i: base + i64::try_from(mi).unwrap_or(i64::MAX),
        depth,
        z,
        share,
        wb,
        natr: nat,
        q,
        q60,
        ret: c / o - 1.0,
        pc,
        px: c,
        lo: l,
        hi: h,
        op: o,
        rank: f64::NAN,
    })
}

/// `setups.coin_bars`: `None` for a coin without minute data in the window.
pub fn coin_bars(path: &Path, w: &Window) -> Result<Option<CoinBars>> {
    let Some(m) = read_window_minutes(path, w)? else {
        return Ok(None);
    };
    let n = m.o.len();
    let natr = natr_full(&m.h, &m.l, &m.c);
    let qcs = prefix_sums(&m.q);
    let base = (w.day0 - 1) * i64::try_from(DM).unwrap_or(1440);
    let mut cands = Vec::new();
    for side in [1i8, -1i8] {
        for mi in DM..n {
            if let Some(c) = candidate(&m, &natr, &qcs, mi, side, base) {
                cands.push(c);
            }
        }
    }
    let natr32 = natr
        .get(DM..)
        .unwrap_or(&[])
        .iter()
        .map(|&x| f32_from_f64(x))
        .collect();
    Ok(Some(CoinBars {
        natr: natr32,
        cands,
    }))
}

/// The output of the stage.
pub struct BarsOut {
    /// The coins with minute data in the window, in the order of the tick store (sorted).
    pub syms: Vec<String>,
    /// The candidates, coin by coin (side +1 then -1 within a coin, ascending minute), with their rank.
    pub cands: Vec<Cand>,
    /// Coins of the tick store.
    pub in_store: usize,
    /// Coin-minutes with a finite NATR (the denominator of the Python's print).
    pub nat_valid: usize,
}

/// The coin directories of the tick store, sorted (`sorted(os.listdir(ROOT))` over the directories).
pub fn store_coins(root: &Path) -> Result<Vec<String>> {
    let mut v = Vec::new();
    for e in fs::read_dir(root).with_context(|| root.display().to_string())? {
        let e = e?;
        if e.file_type()?.is_dir() {
            if let Some(n) = e.file_name().to_str() {
                v.push(n.to_string());
            }
        }
    }
    v.sort();
    Ok(v)
}

/// `rank[k]` of the candidates `a..b`: the share of the coins with a NATR below this coin's at the candle.
pub fn ranks_of(cands: &[Cand], nat: &[Vec<f32>], day0: i64, a: usize, b: usize) -> Vec<f64> {
    let dm = i64::try_from(DM).unwrap_or(1440);
    cands
        .get(a..b)
        .unwrap_or(&[])
        .iter()
        .map(|c| {
            let mi = usize::try_from(c.i - day0 * dm).unwrap_or(usize::MAX);
            let mine = nat
                .get(c.coin)
                .and_then(|v| v.get(mi))
                .copied()
                .unwrap_or(f32::NAN);
            let (mut valid, mut less) = (0usize, 0usize);
            for col in nat {
                let v = col.get(mi).copied().unwrap_or(f32::NAN);
                if v.is_finite() {
                    valid += 1;
                }
                if v < mine {
                    less += 1;
                }
            }
            f64_from_usize(less) / f64_from_usize(valid.max(1))
        })
        .collect()
}

/// `setups.stage_bars` without the grid table: the candidates of every coin and their cross-section rank.
pub fn run_bars(m42: &Path, root: &Path, w: &Window, threads: usize) -> Result<BarsOut> {
    let coins = store_coins(root)?;
    let res = par_map(&coins, threads, |s| {
        coin_bars(&m42.join(format!("{s}.m42")), w)
    });
    let mut syms = Vec::new();
    let mut nat: Vec<Vec<f32>> = Vec::new();
    let mut cands: Vec<Cand> = Vec::new();
    for (s, r) in coins.iter().zip(res) {
        if let Some(cb) = r? {
            let k = syms.len();
            syms.push(s.clone());
            cands.extend(cb.cands.into_iter().map(|mut c| {
                c.coin = k;
                c
            }));
            nat.push(cb.natr);
        }
    }
    let chunks: Vec<(usize, usize)> = (0..cands.len())
        .step_by(20_000)
        .map(|a| (a, (a + 20_000).min(cands.len())))
        .collect();
    let ranks = par_map(&chunks, threads, |&(a, b)| {
        ranks_of(&cands, &nat, w.day0, a, b)
    });
    for (c, r) in cands.iter_mut().zip(ranks.into_iter().flatten()) {
        c.rank = r;
    }
    let nat_valid = nat
        .iter()
        .map(|v| v.iter().filter(|x| x.is_finite()).count())
        .sum();
    Ok(BarsOut {
        syms,
        cands,
        in_store: coins.len(),
        nat_valid,
    })
}
