//! Stage tape: port of `setups.py` `event_rows` / `stage_tape`. For every PRIMARY event (depth >= 2 %, z >= 5, rank >= 0.90 of the candidates) the tape of its coin-day is decoded once and the row of 53 columns
//! is read from it: the extreme print of the minute, the centre (the causal EMA, half-life 30 s, of the last price on a 100-ms grid, frozen 0.2 s before the extreme), the return to the half / to the centre by first
//! passage in 600 s, the tape columns at fixed instants after the extreme. Sums are numpy's pairwise sums, the EMA is pandas' (`np`), the order of the rows is the order of the coin-days (the Python's pool returns them in
//! the order of completion, so the comparison with a stored file sorts both).

use super::np::{arg_first, at, ati, ewm_mean, np_median, np_nanmedian, np_sum, sl};
use super::{Cand, Window, DAY_MS};
use crate::breakout::par_map;
use crate::breakout::xgrid::xcols::{date_of_day, read_day_file, Day};
use crate::wickfit::bars::np_max;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{bail, Result};
use std::path::Path;

const BIN: i64 = 100;
const MADW: usize = 3000;
const PRE_MS: i64 = 600_000;
const POST_MS: i64 = 600_000;
/// The primary cell (`setups.PRIMARY`): depth, z, rank.
pub const PRIMARY: (f64, f64, f64) = (0.02, 5.0, 0.90);

macro_rules! row_def {
    ($($f:ident => $name:literal),* $(,)?) => {
        /// One event row: every column NaN until the tape fills it.
        #[derive(Clone, Debug)]
        pub struct Row { $(pub $f: f64),* }
        impl Row {
            pub fn nan() -> Row { Row { $($f: f64::NAN),* } }
            pub fn cells(&self) -> Vec<f64> { vec![$(self.$f),*] }
        }
        /// The columns of `events.tsv`, the order of `setups.COLS`.
        pub const COLS: &[&str] = &[$($name),*];
    };
}

row_def! {
    coin => "coin", side => "side", minute => "minute", tx_ms => "tx_ms", px => "px", centre => "centre", dev => "dev",
    depth_bar => "depth_bar", depth_c => "depth_c", kdev => "kdev", z => "z", rank => "rank", natr => "natr", q => "q", q60 => "q60",
    ret_candle => "ret_candle", close_frac => "close_frac", recon => "recon", early => "early", trunc => "trunc",
    half_s => "half_s", cen_s => "cen_s", settle10 => "settle10", settle60 => "settle60", fall_s => "fall_s", width_s => "width_s",
    big_n_wick => "N_wick", n_wick => "n_wick", maxfrac => "maxfrac", deeper => "deeper", n_m1 => "n_m1",
    big_n_m05 => "N_m05", big_n_m1 => "N_m1", big_n_p05 => "N_p05", big_n_p1 => "N_p1", big_n_p2 => "N_p2", big_n_p5 => "N_p5",
    n_p1 => "n_p1", n_p3 => "n_p3", with_p1 => "with_p1", against_m1 => "against_m1", repeat => "repeat", decay => "decay", peak_off => "peak_off",
    h_n1 => "h_n1", h_big_n1 => "h_N1", h_with => "h_with", h_vs_peak => "h_vs_peak",
    c_n1 => "c_n1", c_big_n1 => "c_N1", c_with => "c_with", c_vs_peak => "c_vs_peak", n_min_prints => "n_min_prints",
}

/// One decoded coin-day of the tape: ms, price (as `pe8 / 1e8`), notional, taker-buy flag (`bm == 0`).
pub struct Tape {
    pub t: Vec<i64>,
    pub p: Vec<f64>,
    pub nv: Vec<f64>,
    pub tb: Vec<bool>,
}

impl Tape {
    pub fn from_day(d: Day) -> Tape {
        Tape {
            p: d.p.iter().map(|&x| f64_from_i64(x) / 1e8).collect(),
            tb: d.bm.iter().map(|&b| !b).collect(),
            t: d.t,
            nv: d.v,
        }
    }

    /// `np.searchsorted(t, x, side="left")`.
    pub fn left(&self, x: i64) -> usize {
        self.t.partition_point(|&v| v < x)
    }

    /// `np.searchsorted(t, x, side="right")`.
    pub fn right(&self, x: i64) -> usize {
        self.t.partition_point(|&v| v <= x)
    }

    /// `nv[x0:x1][tb[x0:x1] == want].sum()`.
    fn masked_sum(&self, x0: usize, x1: usize, want: bool) -> f64 {
        let v: Vec<f64> = sl(&self.nv, x0, x1)
            .iter()
            .zip(sl(&self.tb, x0, x1))
            .filter(|&(_, &b)| b == want)
            .map(|(&n, _)| n)
            .collect();
        np_sum(&v)
    }
}

fn flag(b: bool) -> f64 {
    if b {
        1.0
    } else {
        0.0
    }
}

/// The context of one event while its row is read.
struct Ctx {
    sf: f64,
    ix: usize,
    px: f64,
    tx: i64,
    a: usize,
}

fn recovery_notional(
    row: &mut Row,
    tp: &Tape,
    cx: &Ctx,
    hi0: Option<usize>,
    ci0: Option<usize>,
    tt: &[i64],
) {
    let want_buy = cx.sf > 0.0;
    let win = |lo: i64, hi: i64| (tp.right(cx.tx + lo), tp.right(cx.tx + hi));
    let stats = |lo: i64, hi: i64| {
        let (x0, x1) = win(lo, hi);
        (x1 - x0, np_sum(sl(&tp.nv, x0, x1)), x0, x1)
    };
    let (n_m1, n_m1_not, y0, y1) = stats(-1000, 0);
    let n_m05 = stats(-500, 0).1;
    let n_p05 = stats(0, 500).1;
    let n_p1_not = stats(500, 1000).1;
    let n_p2 = stats(1000, 2000).1;
    let n_p5 = stats(2000, 5000).1;
    let (n_p1, _, x0, x1) = stats(0, 1000);
    let tot1 = np_sum(sl(&tp.nv, x0, x1));
    let with_p1 = if tot1 > 0.0 {
        tp.masked_sum(x0, x1, want_buy) / tot1
    } else {
        f64::NAN
    };
    let n_p3 = stats(1000, 3000).0;
    let tot_m = np_sum(sl(&tp.nv, y0, y1));
    let ag = if tot_m > 0.0 {
        tp.masked_sum(y0, y1, !want_buy) / tot_m
    } else {
        f64::NAN
    };
    // the 500-ms bucket of the largest notional in [-2 s, +2 s] around the extreme
    let (z0, z1) = win(-2000, 2000);
    let mut bk = [0.0f64; 8];
    for j in z0..z1 {
        let b =
            usize::try_from(((ati(&tp.t, j) - (cx.tx - 2000)).div_euclid(500)).min(7)).unwrap_or(7);
        if let Some(s) = bk.get_mut(b) {
            *s += at(&tp.nv, j);
        }
    }
    let peak = bk.iter().copied().fold(f64::NEG_INFINITY, np_max);
    row.n_m1 = f64_from_usize(n_m1);
    row.big_n_m05 = n_m05;
    row.big_n_m1 = n_m1_not;
    row.big_n_p05 = n_p05;
    row.big_n_p1 = n_p1_not;
    row.big_n_p2 = n_p2;
    row.big_n_p5 = n_p5;
    row.n_p1 = f64_from_usize(n_p1);
    row.n_p3 = f64_from_usize(n_p3) / 2.0;
    row.with_p1 = with_p1;
    row.against_m1 = ag;
    row.repeat = if n_m05 > 0.0 { n_p05 / n_m05 } else { f64::NAN };
    row.decay = if peak > 0.0 {
        (n_p2 / 2.0) / peak
    } else {
        f64::NAN
    };
    row.peak_off = if peak > 0.0 {
        (f64_from_usize(arg_first(&bk, false) * 500) - 2000.0) / 1000.0
    } else {
        f64::NAN
    };
    for (idx, is_half) in [(hi0, true), (ci0, false)] {
        let Some(j) = idx else { continue };
        let tr = ati(tt, j);
        let (r0, r1) = (tp.right(tr - 1000), tp.right(tr));
        let nr = np_sum(sl(&tp.nv, r0, r1));
        let with = if nr > 0.0 {
            tp.masked_sum(r0, r1, want_buy) / nr
        } else {
            f64::NAN
        };
        let vs = if peak > 0.0 {
            nr / (peak * 2.0)
        } else {
            f64::NAN
        };
        let n1 = f64_from_usize(r1 - r0);
        if is_half {
            (row.h_n1, row.h_big_n1, row.h_with, row.h_vs_peak) = (n1, nr, with, vs);
        } else {
            (row.c_n1, row.c_big_n1, row.c_with, row.c_vs_peak) = (n1, nr, with, vs);
        }
    }
}

/// The part of the row that needs the centre to lie beyond the extreme (`side * (C - px) > 0`).
fn recovery(row: &mut Row, ev: &Cand, tp: &Tape, cx: &Ctx, d: f64) {
    let (sf, px, tx) = (cx.sf, cx.px, cx.tx);
    row.close_frac = sf * (ev.px - px) / d;
    let je = tp.right(tx + POST_MS);
    let post = sl(&tp.p, cx.ix + 1, je);
    let tt = sl(&tp.t, cx.ix + 1, je);
    let rec: Vec<f64> = post.iter().map(|&x| sf * (x - px) / d).collect();
    let (mut hi0, mut ci0) = (None, None);
    if !post.is_empty() {
        row.maxfrac = rec.iter().copied().fold(f64::NEG_INFINITY, np_max);
        for (which, (lo_ms, hi_ms)) in [(0, (5000, 10_000)), (1, (30_000, 60_000))] {
            let (x0, x1) = (tp.right(tx + lo_ms), tp.right(tx + hi_ms));
            if x1 > x0 {
                let v = sf * (np_median(sl(&tp.p, x0, x1)) - px) / d;
                if which == 0 {
                    row.settle10 = v;
                } else {
                    row.settle60 = v;
                }
            }
        }
        hi0 = rec.iter().position(|&r| r >= 0.5);
        ci0 = rec.iter().position(|&r| r >= 1.0);
        if let Some(h) = hi0 {
            let th = ati(tt, h);
            row.half_s = f64_from_i64(th - tx) / 1000.0;
            let pre = sl(&tp.p, cx.a, cx.ix);
            if let Some(jl) = pre.iter().rposition(|&x| sf * (x - px) / d >= 0.5) {
                let ton = ati(&tp.t, cx.a + jl);
                row.fall_s = f64_from_i64(tx - ton) / 1000.0;
                row.width_s = f64_from_i64(th - ton) / 1000.0;
                let (lo, hi) = (cx.a + jl + 1, cx.ix + 2 + h);
                row.big_n_wick = np_sum(sl(&tp.nv, lo, hi));
                row.n_wick = f64_from_usize(hi.saturating_sub(lo));
            }
        }
        if let Some(c0) = ci0 {
            row.cen_s = f64_from_i64(ati(tt, c0) - tx) / 1000.0;
        }
        let mx = post
            .iter()
            .map(|&x| sf * (px - x))
            .fold(f64::NEG_INFINITY, np_max);
        row.deeper = (if mx > 0.0 { mx } else { 0.0 }) / d;
    }
    recovery_notional(row, tp, cx, hi0, ci0, tt);
}

/// The last print of every 100-ms bin from `s0` to the extreme (`last` of `event_rows`): the price known at the segment start fills the bins before the first print.
fn last_by_bin(tp: &Tape, s0: i64, a: usize, b: usize, nb: i64) -> Vec<f64> {
    let before = if a > 0 { at(&tp.p, a - 1) } else { f64::NAN };
    let mut k = a;
    let mut out = Vec::with_capacity(usize::try_from(nb).unwrap_or(0));
    for j in 0..nb {
        while k < b && (ati(&tp.t, k) - s0).div_euclid(BIN) <= j {
            k += 1;
        }
        out.push(if k > a { at(&tp.p, k - 1) } else { before });
    }
    out
}

/// One event row from the tape of its coin-day (`t0` = the start of the day, ms).
pub fn event_row(ev: &Cand, tp: &Tape, t0: i64) -> Row {
    let mut row = Row::nan();
    let side = i64::from(ev.side);
    let sf = f64::from(ev.side);
    let tm = ev.i * 60_000;
    let (i0, i1) = (tp.left(tm), tp.left(tm + 60_000));
    row.coin = f64_from_usize(ev.coin);
    row.side = sf;
    row.minute = f64_from_i64(ev.i);
    row.z = ev.z;
    row.rank = ev.rank;
    row.natr = ev.natr;
    row.q = ev.q;
    row.q60 = ev.q60;
    row.depth_bar = ev.depth;
    row.ret_candle = ev.ret;
    row.n_min_prints = f64_from_usize(i1.saturating_sub(i0));
    if i1 <= i0 {
        return row;
    }
    let ix = i0 + arg_first(sl(&tp.p, i0, i1), side == 1);
    let px = at(&tp.p, ix);
    let tx = ati(&tp.t, ix);
    row.tx_ms = f64_from_i64(tx);
    row.px = px;
    let bar_ext = if side == 1 { ev.lo } else { ev.hi };
    row.recon = flag((px - bar_ext).abs() <= 1e-7 * bar_ext);
    row.early = flag(tx - t0 < PRE_MS);
    row.trunc = flag(tx + POST_MS > t0 + DAY_MS);
    let s0 = t0.max(tm - PRE_MS);
    let nb = (tx - s0).div_euclid(BIN) + 1;
    let a = tp.left(s0);
    let last = last_by_bin(tp, s0, a, ix + 1, nb);
    if last.len() < 3 {
        return row;
    }
    let cen = ewm_mean(&last);
    let bx = last.len() - 1;
    let c = at(&cen, bx - 2);
    let lo = (bx + 1).saturating_sub(2 + MADW);
    let mut dev = f64::NAN;
    if bx - 1 - lo >= MADW {
        let diffs: Vec<f64> = (lo..bx - 1)
            .map(|j| (at(&last, j) - at(&cen, j)).abs())
            .collect();
        dev = np_nanmedian(&diffs) * 1.4826;
    }
    dev = if dev.is_finite() {
        let floor = 2e-4 * at(&last, bx - 2);
        if floor > dev {
            floor
        } else {
            dev
        }
    } else {
        f64::NAN
    };
    row.centre = c;
    row.dev = dev;
    let d = sf * (c - px);
    row.depth_c = d / c;
    row.kdev = if dev > 0.0 { d / dev } else { f64::NAN };
    if d > 0.0 {
        recovery(&mut row, ev, tp, &Ctx { sf, ix, px, tx, a }, d);
    }
    row
}

/// One coin-day of primary events.
pub struct Job {
    pub sym: String,
    pub day: i64,
    pub events: Vec<Cand>,
}

/// The output of the stage.
pub struct TapeOut {
    pub primary: usize,
    pub coin_days: usize,
    pub rows: Vec<Row>,
    pub unreadable: usize,
}

/// The jobs of the primary events, ordered by coin then day (the stable order of `stage_tape`), events inside a job in the order of the candidates.
pub fn jobs_of(cands: &[Cand], syms: &[String], w: &Window) -> Result<Vec<Job>> {
    let dm = super::DM_I64;
    let mut prim: Vec<&Cand> = cands
        .iter()
        .filter(|c| c.depth >= PRIMARY.0 && c.z >= PRIMARY.1 && c.rank >= PRIMARY.2)
        .collect();
    if let Some(c) = prim
        .iter()
        .find(|c| !(w.day0..=w.day1).contains(&c.i.div_euclid(dm)))
    {
        bail!("a primary event outside the window: minute {}", c.i);
    }
    prim.sort_by_key(|c| (c.coin, c.i.div_euclid(dm)));
    let mut jobs: Vec<Job> = Vec::new();
    let mut key: Option<(usize, i64)> = None;
    for c in prim {
        let day = c.i.div_euclid(dm);
        if key != Some((c.coin, day)) {
            let Some(sym) = syms.get(c.coin) else {
                bail!("candidate coin {} is not in syms", c.coin);
            };
            key = Some((c.coin, day));
            jobs.push(Job {
                sym: sym.clone(),
                day,
                events: Vec::new(),
            });
        }
        if let Some(j) = jobs.last_mut() {
            j.events.push(c.clone());
        }
    }
    Ok(jobs)
}

/// `setups.stage_tape`: the rows of the coin-days whose file reads, in job order; an unreadable or missing day drops its events and counts once.
pub fn run_tape(
    cands: &[Cand],
    syms: &[String],
    root: &Path,
    w: &Window,
    threads: usize,
) -> Result<TapeOut> {
    let jobs = jobs_of(cands, syms, w)?;
    let primary = jobs.iter().map(|j| j.events.len()).sum();
    let res = par_map(&jobs, threads, |j| {
        let date = date_of_day(j.day);
        let path = root.join(&j.sym).join(format!("{}-{date}.tk", j.sym));
        let day = read_day_file(&path, j.day)?;
        let tp = Tape::from_day(day);
        let t0 = j.day * DAY_MS;
        Some(
            j.events
                .iter()
                .map(|e| event_row(e, &tp, t0))
                .collect::<Vec<_>>(),
        )
    });
    let mut rows = Vec::new();
    let mut unreadable = 0;
    for r in res {
        match r {
            Some(v) => rows.extend(v),
            None => unreadable += 1,
        }
    }
    Ok(TapeOut {
        primary,
        coin_days: jobs.len(),
        rows,
        unreadable,
    })
}
