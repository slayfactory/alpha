//! The windows of one coin: port of `levers.build_windows` (the armed stretches cut into decision windows) and of `levers.coin_job` as far as the stand-aside decision reads it:
//! the fit-history windows `H` (one per burst) and the armed windows `T`, each with its status (-1 no ladder, -2 no selector armed, 1 tape missing, 2 tape short, 0 run), the money of the BASE lever on the history windows
//! (four variants), and which `T` windows the main selector arms. Row order, statuses and the order of the sums are the Python's, so the rows of the stored shards come back one for one.
//!
//! The day range is a parameter (`Span`): the stored A / B run is `DAY0 .. 2026-11-13`, month C extends the last day; the hour count of the rank rows, the first instant and the last instant a window may end follow from it
//! (`levers.NH`, `levers.T0_MS`, `levers.T_END`).

use super::io::CoinEv;
use super::kernel::{machines_base, Prints, Row, Seconds, CAP};
use super::tape::{WinTape, DAY_MS};
use crate::wickfit::levers::{
    known_mask, ladder_of, predict_class, px, return_flags, second_arrays, Extra, Selector,
    MAIN_SEL, SELECTORS,
};
use crate::wickfit::{DAY0, DAY1, MINKNOWN, TIMEOUT, WARM};
use crate::wickwalk::kernel::grid_filter;
use crate::wickwalk::num::{f64_from_i64, i64_from_f64, usize_from_f64};
use crate::wickwalk::tape::tick_of;
use std::path::Path;

/// `coin_fit.STEP`.
const STEP: i64 = 1000;
/// `coin_fit.PRE` / `coin_fit.POST`: the window of a burst starts 60 min before its first event and ends 10 min after its last.
const PRE: f64 = 3_600_000.0;
const POST: f64 = 600_000.0;
/// `levers.MAXSPAN` / `levers.GAP_MERGE`.
const MAXSPAN: i64 = 7_200_000;
const GAP_MERGE: i64 = 600_000;
const H24: i64 = 24 * 60;
const H72: i64 = 72 * 60;
/// `coin_fit.POS`: dollars a position.
const POS: f64 = 500.0;

/// The seen days of a run: `DAY0 ..= day1` (epoch days), and how many bursts an armed window needs known at its start.
#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub day0: i64,
    pub day1: i64,
    /// Bursts known at `D` an armed window needs (`levers.build_windows` `nk < MINKNOWN`: 5, the stored A / B run). The coin list of `levers.stage_run` keeps a coin with `MINKNOWN + 1` bursts over the WHOLE run, so a
    /// window with exactly `MINKNOWN` known at `D` exists only because a later burst made the coin count (a look-ahead, TK-1125 verifier): the strict value is `MINKNOWN + 1`.
    pub min_known: usize,
    /// Record, for every armed window (also one without a ladder), which of the 10 selectors arm at least one second (`WinRow::selmask`); the rows and statuses do not change (TK-1125, the open variant).
    pub record_sel: bool,
}

impl Span {
    /// The run `DAY0 ..= day1`; the stored A / B run (`day1` up to 13.11.2026) keeps the Python rule (5 known), a run past 13.11 is strict (6 known at `D`).
    pub fn new(day1: i64) -> Span {
        Span::new_with(day1, day1 > DAY1)
    }
    /// `strict` = an armed window needs `MINKNOWN + 1` bursts known at `D` (the verified rule of month C), otherwise `MINKNOWN` (the stored rule).
    pub fn new_with(day1: i64, strict: bool) -> Span {
        Span {
            day0: DAY0,
            day1,
            min_known: if strict { MINKNOWN + 1 } else { MINKNOWN },
            record_sel: false,
        }
    }
    /// D4 off or moved (TK-1125 open variant): an armed window needs `n` bursts known at `D`; `0` keeps every armed window (no ladder under 2 known: status -1, a row).
    pub fn with_min_known(self, n: usize) -> Span {
        Span {
            min_known: n,
            ..self
        }
    }
    /// Write the selector mask of every armed window (`WinRow::selmask`).
    pub fn with_record_sel(self, on: bool) -> Span {
        Span {
            record_sel: on,
            ..self
        }
    }
    /// `levers.NH`.
    pub fn nh(&self) -> usize {
        usize::try_from((self.day1 - self.day0 + 1) * 24).unwrap_or(0)
    }
    /// `levers.T0_MS`.
    pub fn t0(&self) -> i64 {
        self.day0 * DAY_MS
    }
    /// `levers.T_END`: the last instant a window may end (the exits need the tape after it).
    pub fn t_end(&self) -> i64 {
        (self.day1 + 1) * DAY_MS - 700_000
    }
}

/// One burst table of a coin (the rows of `attrs` with this coin id, in file order).
#[derive(Clone, Default)]
pub struct Bursts {
    pub t_first: Vec<f64>,
    pub t_last: Vec<f64>,
    pub depth: Vec<f64>,
    pub cls: Vec<f64>,
}

/// One row of the window table `W` (`levers.WCOLS`, the columns the decision and the checks read).
#[derive(Clone, Debug)]
pub struct WinRow {
    pub coin: usize,
    /// 0 = history window of a burst, 1 = armed window
    pub fam: u8,
    pub id: usize,
    pub d: f64,
    pub wend: f64,
    pub status: i32,
    pub nk: usize,
    pub t_first: f64,
    pub t_last: f64,
    /// base money of the four variants ($, `np.add.at` order): history windows that ran
    pub money: [f64; 4],
    /// the main selector arms at least one second of the window
    pub armed_main: bool,
    /// bit `i` = `SELECTORS[i]` arms at least one second of the window (armed windows; set only when `Span::record_sel`, or when the window has a ladder and reached the selector test), 0 otherwise
    pub selmask: u16,
    /// catalogue wicks strictly before `D` (`tk < D`: the wick that opens the window is not history), the count behind «known wicks» (a burst is known 20 min after its last wick, a wick when its candle closed)
    pub nw: usize,
    /// the base fills of the four variants (armed windows of the main selector only, when asked for)
    pub fills: Vec<Row>,
}

fn clip_idx(x: i64, nmin: usize) -> usize {
    let hi = i64::try_from(nmin).unwrap_or(i64::MAX);
    usize::try_from(x.clamp(0, hi)).unwrap_or(0)
}

fn bump(a: &mut [i64], i: usize, v: i64) {
    if let Some(x) = a.get_mut(i) {
        *x += v;
    }
}

/// `levers.build_windows`: the armed stretches of one coin as decision windows `[(D, E)]` (ms): the union of the 24-h arms of every wick and of the 72-h arms inside the hours of the top-20 list, merged when closer than
/// `GAP_MERGE`, cut into pieces of at most `MAXSPAN`, ends clamped to `t_end`.
pub fn build_windows(tk: &[i64], rank_c: &[i16], span: Span) -> Vec<(i64, i64)> {
    let nmin = span.nh() * 60 + 1;
    let t0 = span.t0();
    let mut d = vec![0i64; nmin + 2];
    let mut d72 = vec![0i64; nmin + 2];
    for &k in tk {
        let m0 = clip_idx((k - t0).div_euclid(60_000), nmin);
        bump(&mut d, m0, 1);
        bump(&mut d72, m0, 1);
        bump(
            &mut d,
            clip_idx((k + H24 * 60_000 - t0).div_euclid(60_000) + 1, nmin),
            -1,
        );
        bump(
            &mut d72,
            clip_idx((k + H72 * 60_000 - t0).div_euclid(60_000) + 1, nmin),
            -1,
        );
    }
    let mut cov = vec![false; nmin];
    let (mut a24, mut a72) = (0i64, 0i64);
    for (m, c) in cov.iter_mut().enumerate() {
        a24 += d.get(m).copied().unwrap_or(0);
        a72 += d72.get(m).copied().unwrap_or(0);
        let on = rank_c.get(m / 60).is_some_and(|&r| (1..=20).contains(&r));
        *c = a24 > 0 || (a72 > 0 && on);
    }
    // the runs of `cov`: [start, end)
    let mut segs: Vec<[usize; 2]> = Vec::new();
    let mut m = 0;
    while m < nmin {
        if cov.get(m).copied().unwrap_or(false) {
            let a = m;
            while cov.get(m).copied().unwrap_or(false) {
                m += 1;
            }
            let gap = GAP_MERGE / 60_000;
            match segs.last_mut() {
                Some(last)
                    if i64::try_from(a).unwrap_or(0) - i64::try_from(last[1]).unwrap_or(0)
                        < gap =>
                {
                    last[1] = m
                }
                _ => segs.push([a, m]),
            }
        } else {
            m += 1;
        }
    }
    let t_end = span.t_end();
    let mut out = Vec::new();
    for [a, b] in segs {
        let mut d0 = t0 + i64::try_from(a).unwrap_or(0) * 60_000;
        let e = (t0 + i64::try_from(b).unwrap_or(0) * 60_000).min(t_end);
        while d0 < e {
            let e1 = (d0 + MAXSPAN).min(e);
            if e1 - d0 >= 60_000 {
                out.push((d0, e1));
            }
            d0 = e1;
        }
    }
    out
}

/// `levers.gate_masks`: the `int8` mask over the second grid `us` (ms) for one selector of one coin; the rank row has `NH` hours of the run (`rank_c.len()`).
pub fn gate_masks_nh(
    us: &[i64],
    tk: &[i64],
    retk: &[f64],
    retflag: &[bool],
    rank_c: &[i16],
    sel: &Selector,
    pred_a: bool,
    t0: i64,
) -> Vec<i8> {
    let w = sel.w * 60_000;
    let upper = |v: i64| tk.partition_point(|&e| e <= v);
    us.iter()
        .map(|&u| {
            let cnt =
                i64::try_from(upper(u)).unwrap_or(0) - i64::try_from(upper(u - w)).unwrap_or(0);
            let mut ok = cnt >= sel.k;
            if sel.n != 0 {
                let h = (u - t0).div_euclid(3_600_000);
                let rk = usize::try_from(h)
                    .ok()
                    .and_then(|hu| rank_c.get(hu))
                    .map_or(0, |&r| i64::from(r));
                ok &= rk >= 1 && rk <= sel.n;
            }
            match sel.extra {
                Extra::A => ok &= pred_a,
                Extra::R => {
                    let fl = upper(u).checked_sub(1).is_some_and(|ix| {
                        retflag.get(ix).copied().unwrap_or(false)
                            && retk.get(ix).is_some_and(|&r| f64_from_i64(u) >= r)
                    });
                    ok &= fl;
                }
                Extra::None => {}
            }
            i8::from(ok)
        })
        .collect()
}

struct Item {
    d: f64,
    wend: f64,
    fam: u8,
    id: usize,
    ef: f64,
}

fn row(coin: usize, fam: u8, id: usize, d: f64, wend: f64, status: i32, nk: usize) -> WinRow {
    WinRow {
        coin,
        fam,
        id,
        d,
        wend,
        status,
        nk,
        t_first: f64::NAN,
        t_last: f64::NAN,
        money: [0.0; 4],
        armed_main: false,
        selmask: 0,
        nw: 0,
        fills: Vec::new(),
    }
}

/// What one coin job needs.
pub struct Job<'a> {
    pub coin: usize,
    pub sym: &'a str,
    pub bursts: &'a Bursts,
    pub ev: &'a CoinEv,
    pub rank_c: &'a [i16],
}

/// `levers.coin_job` for the base lever: the rows of `W` of one coin in the Python's row order. `want_fills`: keep the base fills of the armed windows of the main selector (the check of `frozen.npz`'s `Bf`).
pub fn coin_job(job: &Job, span: Span, root: &Path, want_fills: bool) -> Vec<WinRow> {
    let b = job.bursts;
    let n = b.t_first.len();
    let tk = &job.ev.tk;
    let tk_f: Vec<f64> = tk.iter().map(|&x| f64_from_i64(x)).collect();
    let tx_f: Vec<f64> = job.ev.tx.iter().map(|&x| f64_from_i64(x)).collect();
    let (retk, retflag) = return_flags(&tk_f, &tx_f, &job.ev.half);
    let mut items: Vec<Item> = Vec::new();
    let mut prev_end = -1e30_f64;
    for k in 0..n {
        let d = b.t_first.get(k).copied().unwrap_or(f64::NAN) - PRE;
        let wend = b.t_last.get(k).copied().unwrap_or(f64::NAN) + POST;
        items.push(Item {
            d,
            wend,
            fam: 0,
            id: k,
            ef: prev_end,
        });
        if known_mask(&b.t_last, d).iter().filter(|&&x| x).count() >= 2 {
            prev_end = prev_end.max(wend);
        }
    }
    for (q, (d0, e)) in build_windows(tk, job.rank_c, span).into_iter().enumerate() {
        items.push(Item {
            d: f64_from_i64(d0),
            wend: f64_from_i64(e),
            fam: 1,
            id: q,
            ef: f64_from_i64(d0),
        });
    }
    items.sort_by(|x, y| {
        x.d.partial_cmp(&y.d)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(x.fam.cmp(&y.fam))
    });
    let mut tape = WinTape::new(root, job.sym, span.day0, span.day1);
    let mut out: Vec<WinRow> = Vec::with_capacity(items.len());
    for it in &items {
        let (d, wend) = (it.d, it.wend);
        let kn = known_mask(&b.t_last, d);
        let nk = kn.iter().filter(|&&x| x).count();
        let depth_kn: Vec<f64> = b
            .depth
            .iter()
            .zip(&kn)
            .filter(|(_, &k)| k)
            .map(|(&x, _)| x)
            .collect();
        let ladder = if nk >= 2 { ladder_of(&depth_kn) } else { None };
        if it.fam == 1 && nk < span.min_known {
            continue;
        }
        let w0 = i64_from_f64(d - f64_from_i64(WARM)).div_euclid(STEP) * STEP;
        let ns = usize::try_from((i64_from_f64(wend) - w0).div_euclid(STEP) + 1).unwrap_or(0);
        // the second grid and the selector masks: for every window with a ladder (the stored rule), and with `record_sel` for an armed window without one too (the open variant counts them)
        let mut main_mask: Option<Vec<i8>> = None;
        let mut selmask: u16 = 0;
        let us: Vec<i64> = if it.fam == 1 && (ladder.is_some() || span.record_sel) {
            (0..=ns)
                .map(|k| w0 + i64::try_from(k).unwrap_or(0) * STEP)
                .collect()
        } else {
            Vec::new()
        };
        if it.fam == 1 && !us.is_empty() {
            let lo = us.partition_point(|&u| f64_from_i64(u) < d);
            let hi = us.partition_point(|&u| f64_from_i64(u) <= wend);
            let pred_a = predict_class(&b.cls, &b.t_last, d).0 == 0.0;
            for (si, sel) in SELECTORS.iter().enumerate() {
                let g = gate_masks_nh(
                    us.get(lo..hi).unwrap_or(&[]),
                    tk,
                    &retk,
                    &retflag,
                    job.rank_c,
                    sel,
                    pred_a,
                    span.t0(),
                );
                if g.iter().any(|&x| x != 0) {
                    selmask |= 1 << si;
                    if si == MAIN_SEL {
                        let mut m = vec![0i8; ns + 1];
                        if let Some(dst) = m.get_mut(lo..hi) {
                            dst.copy_from_slice(&g);
                        }
                        main_mask = Some(m);
                    }
                }
            }
        }
        let nw = tk.partition_point(|&x| f64_from_i64(x) < d);
        let mk = |status: i32| {
            let mut r = row(job.coin, it.fam, it.id, d, wend, status, nk);
            r.selmask = selmask;
            r.nw = nw;
            r
        };
        let Some(ladder) = ladder else {
            out.push(mk(-1));
            continue;
        };
        if it.fam == 1 && selmask == 0 {
            out.push(mk(-2));
            continue;
        }
        let a = i64_from_f64(d - f64_from_i64(WARM));
        let bb = i64_from_f64(wend + f64_from_i64(TIMEOUT) + 60_000.0);
        if it.fam == 0 && it.ef >= wend {
            let mut r = mk(0);
            r.armed_main = false;
            out.push(r);
            continue;
        }
        let sl = tape.slice(a, bb, i64_from_f64(d));
        if !sl.ok || sl.t.len() < 1000 {
            out.push(mk(if sl.ok { 2 } else { 1 }));
            continue;
        }
        let mut r = mk(0);
        r.armed_main = main_mask.is_some();
        let need_run = it.fam == 0 || (want_fills && main_mask.is_some());
        if it.fam == 0 {
            r.t_first = b.t_first.get(it.id).copied().unwrap_or(f64::NAN);
            r.t_last = b.t_last.get(it.id).copied().unwrap_or(f64::NAN);
        } else {
            // `tk[i_]` / `tk[j_ - 1]`: the first and the last wick known inside the window (NaN when none)
            let i_ = tk.partition_point(|&x| f64_from_i64(x) < d);
            let j_ = tk.partition_point(|&x| f64_from_i64(x) <= wend);
            if j_ > i_ {
                r.t_first = tk.get(i_).map_or(f64::NAN, |&x| f64_from_i64(x));
                r.t_last = tk.get(j_ - 1).map_or(f64::NAN, |&x| f64_from_i64(x));
            }
        }
        if need_run {
            let p: Vec<f64> = sl.pe8.iter().map(|&x| px(x)).collect();
            let i_d = sl.t.partition_point(|&v| f64_from_i64(v) < d);
            let tick = tick_of(sl.pe8.get(i_d..).unwrap_or(&[]));
            let (y, c, sg) = grid_filter(&sl.t, &p, w0, ns);
            let ef = if it.fam == 0 { it.ef } else { d };
            let start = if d > ef { d } else { ef };
            let i0 = sl.t.partition_point(|&v| f64_from_i64(v) < start);
            let i1 = sl.t.partition_point(|&v| f64_from_i64(v) <= wend);
            let (send, smin, smax) = second_arrays(&sl.t, &sl.pe8, w0, 4, ns + 1);
            let smin_f: Vec<f64> = smin.iter().map(|&x| px(x)).collect();
            let smax_f: Vec<f64> = smax.iter().map(|&x| px(x)).collect();
            let ones;
            let act: &[i8] = match &main_mask {
                Some(m) if it.fam == 1 => m,
                _ => {
                    ones = vec![1i8; ns + 1];
                    &ones
                }
            };
            let pr = Prints { t: &sl.t, p: &p };
            let sec = Seconds {
                gy: &y,
                gc: &c,
                gs: &sg,
                act,
                send: &send,
                smin: &smin_f,
                smax: &smax_f,
            };
            let mut rows: Vec<Row> = Vec::new();
            let mut nout = 0usize;
            for v in 0..4 {
                nout += machines_base(&pr, &sec, (i0, i1), w0, &ladder, tick, v, &mut rows);
            }
            if nout > CAP {
                r.status = 3;
            } else if it.fam == 0 {
                for x in &rows {
                    let vid = usize_from_f64(x.first().copied().unwrap_or(0.0));
                    if let Some(m) = r.money.get_mut(vid) {
                        *m += x.get(8).copied().unwrap_or(0.0) * POS / 1e4;
                    }
                }
            } else {
                r.fills = rows;
            }
        }
        out.push(r);
    }
    out
}
