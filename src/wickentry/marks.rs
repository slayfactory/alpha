//! The per-coin series of one cell: the realised money and the 1-s marks of its fills, and the drawdowns of both (the P3 kernel's `mtm_add` / `drawdown` and the walker's per-coin loop in `wickwalk::run::walk_coin`),
//! computed WHILE the windows of the coin are walked (the tape of a window is in memory once, the marks of every cell of the grid read its 1-s closes) instead of by a second pass of the walker over a cache of every cell.
//!
//! The series of a coin lives in seconds from the start of the month (`s + OFF`). A window's fills only touch seconds at or after the window's start `D`, so every second before the next window's start is final:
//! `finalise_before` runs the running state (the realised sum, the peaks, the largest falls) over the seconds that can no longer change and drops them, and only the tail that later windows may still touch is kept.
//! The additions into a second keep the walker's order (the windows in time order, the fills of a window by entry print), so every sum is the walker's bit for bit; the seconds that no fill touches hold zero and
//! change neither peak nor fall, so skipping them is the same result as walking them.
//! Realised drawdown of the stored tables (`wick_e1_metrics.coin_metrics`): the fills in the order of exit (stable), the running sum of `POS x net / 1e4` from 0, the largest fall from the running peak (the peak starts at 0).

use crate::wickwalk::kernel::POS;
use crate::wickwalk::mtm::{window_closes, MK_BPS};
use crate::wickwalk::num::f64_from_i64;

/// The 1-s closes of a window's tape slice (`wickwalk::mtm::window_closes`): `sa` = the absolute second of the first print, `cl[k]` = the close of second `sa + k`.
pub struct Closes {
    pub sa: i64,
    pub cl: Vec<f64>,
}

impl Closes {
    pub fn of(t: &[i64], p: &[f64], ms0: i64) -> Closes {
        let (sa, cl) = window_closes(t, p, f64_from_i64(ms0));
        Closes { sa, cl }
    }
}

/// One fill as the series reads it: the seconds of the entry and of the exit (from `ms0`), the side, the entry price, the net in bps.
#[derive(Clone, Copy, Debug)]
pub struct MarkFill {
    pub s_in: i64,
    pub s_out: i64,
    pub sd: f64,
    pub pin: f64,
    pub net_bps: f64,
    /// TK-1125 fill cap: the share of the lot's $ that was filled (1 = a whole lot); every mark and the net are scaled by it
    pub w: f64,
}

/// The state of one (cell, coin): the tail of the two series not yet final and the running state over the final part.
#[derive(Default)]
pub struct SeriesAcc {
    base: i64,
    u: Vec<f64>,
    s: Vec<f64>,
    cs: f64,
    peak_m: f64,
    best_m: f64,
    peak_r: f64,
    best_r: f64,
    minu: f64,
    /// the last second walked had no open mark (`u == 0`): its step already took `v = cs` into every peak and fall, so a following second with nothing in it changes none of them
    zero_tail: bool,
    pub n_marks: u64,
}

/// The result of a coin's series: the largest fall of the marked equity and of the realised sum (both $, positive), the lowest float (the sum of the open marks, $, <= 0), the number of marks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SeriesOut {
    pub dd_mtm: f64,
    pub dd_real: f64,
    pub float_min: f64,
    pub n_marks: u64,
}

/// The marks of one open fill, second by second: `us[k] += side x (close[k] - entry) / entry x POS - the entry's maker fee`. The one place of this arithmetic: `SeriesAcc::add` (a coin's series) and `MarkRun::of`
/// (the portfolio series of `PortSeries`) both call it, so the two read the same number for the same second.
pub fn add_marks(us: &mut [f64], closes: &[f64], sd: f64, pin: f64, w: f64) {
    let fee = MK_BPS * 1e-4 * POS;
    for (u, &c) in us.iter_mut().zip(closes) {
        let r = sd * (c - pin) / pin;
        *u += (r * POS - fee) * w;
    }
}

impl SeriesAcc {
    pub fn new() -> SeriesAcc {
        SeriesAcc::default()
    }

    /// `mtm_add` for ONE fill: `u[s]` += the mark of the open fill at the close of every second `s_in <= s < s_out`, `s[s_out]` += the realised net in $ (series indices are `s + off`).
    pub fn add(&mut self, cl: &Closes, off: i64, f: &MarkFill) {
        let i_in = f.s_in + off;
        let i_out = f.s_out + off;
        if self.u.is_empty() {
            self.base = i_in;
        }
        assert!(
            i_in >= self.base,
            "a fill enters before the final part of its series"
        );
        let need = usize::try_from(i_out - self.base + 1).unwrap_or(0);
        if self.u.len() < need {
            self.u.resize(need, 0.0);
            self.s.resize(need, 0.0);
        }
        // the marks of the open seconds: the closes `cl[s_in - sa ..]` into the series `u[i_in - base ..]`, the same additions in the same order as one index per second
        let n = usize::try_from(f.s_out - f.s_in).unwrap_or(0);
        if n > 0 {
            let k0 = usize::try_from(f.s_in - cl.sa).unwrap_or(usize::MAX);
            let u0 = usize::try_from(i_in - self.base).unwrap_or(usize::MAX);
            let (k1, u1) = (k0.saturating_add(n), u0.saturating_add(n));
            assert!(
                k1 <= cl.cl.len() && u1 <= self.u.len(),
                "the marks of a fill lie outside the closes or the series"
            );
            let closes = cl.cl.get(k0..k1).unwrap_or_default();
            let us = self.u.get_mut(u0..u1).unwrap_or_default();
            add_marks(us, closes, f.sd, f.pin, f.w);
            self.n_marks += u64::try_from(n).unwrap_or(u64::MAX);
        }
        let i_s = usize::try_from(i_out - self.base).unwrap_or(usize::MAX);
        assert!(
            i_s < self.s.len(),
            "the exit second lies outside the series"
        );
        if let Some(x) = self.s.get_mut(i_s) {
            *x += f.net_bps * 1e-4 * POS * f.w;
        }
    }

    fn step(&mut self, s: f64, u: f64) {
        self.cs += s;
        let v = self.cs + u;
        if v > self.peak_m {
            self.peak_m = v;
        }
        if self.peak_m - v > self.best_m {
            self.best_m = self.peak_m - v;
        }
        if self.cs > self.peak_r {
            self.peak_r = self.cs;
        }
        if self.peak_r - self.cs > self.best_r {
            self.best_r = self.peak_r - self.cs;
        }
        if u < self.minu {
            self.minu = u;
        }
    }

    /// The first `k` seconds of the tail through `step`, in order (the two vectors are taken out for the loop: `step` borrows the state).
    fn run_steps(&mut self, k: usize) {
        let (sv, uv) = (std::mem::take(&mut self.s), std::mem::take(&mut self.u));
        for (&s, &u) in sv.iter().zip(&uv).take(k) {
            // a second with nothing in it (`s` and `u` zero) right after a second with no open mark repeats that step exactly: `cs` and `v` are the same, so no peak, fall or lowest float moves
            if self.zero_tail && s == 0.0 && u == 0.0 {
                continue;
            }
            self.step(s, u);
            self.zero_tail = u == 0.0;
        }
        self.s = sv;
        self.u = uv;
    }

    /// Run the state over the tail seconds with series index `< lim` (they can no longer change) and drop them.
    pub fn finalise_before(&mut self, lim: i64) {
        let k = usize::try_from((lim - self.base).max(0))
            .unwrap_or(0)
            .min(self.u.len());
        self.run_steps(k);
        self.u.drain(..k);
        self.s.drain(..k);
        self.base += i64::try_from(k).unwrap_or(i64::MAX);
    }

    /// Close the series: the rest of the tail and the one more step the walker takes after the last touched second.
    pub fn finish(&mut self) -> SeriesOut {
        self.run_steps(self.u.len());
        self.step(0.0, 0.0); // a no-op on an empty series; after the last touched second v = cs, which the loop has seen
        self.u.clear();
        self.s.clear();
        SeriesOut {
            dd_mtm: self.best_m,
            dd_real: self.best_r,
            float_min: self.minu,
            n_marks: self.n_marks,
        }
    }
}

/// The realised metrics of one cell and coin from its fills `(t_in, t_out, net_bps)` in the order the run wrote them (`wick_e1_metrics.coin_metrics`): the number of fills, the money in $, the realised drawdown in $ (the
/// fills in the order of exit, stable), the most positions open at one instant (an exit at the instant of an entry is closed first); the capital of the coin on its own is that number x 500 $.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Realised {
    pub trades: u32,
    pub net_usd: f64,
    pub dd_real_usd: f64,
    pub max_open: u32,
}

pub fn realised(fills: &[(i64, i64, f64)]) -> Realised {
    if fills.is_empty() {
        return Realised::default();
    }
    let usd: Vec<f64> = fills.iter().map(|f| POS * f.2 / 1e4).collect();
    let mut o: Vec<(i64, f64)> = fills.iter().zip(&usd).map(|(f, &u)| (f.1, u)).collect();
    o.sort_by_key(|x| x.0); // stable
    let (mut cum, mut peak, mut dd) = (0.0f64, 0.0f64, 0.0f64);
    for &(_, u) in &o {
        cum += u;
        if cum > peak {
            peak = cum;
        }
        if peak - cum > dd {
            dd = peak - cum;
        }
    }
    let mut ev: Vec<(i64, i32)> = Vec::with_capacity(2 * fills.len());
    for f in fills {
        ev.push((f.0, 1));
        ev.push((f.1, -1));
    }
    ev.sort();
    let (mut cur, mut mo) = (0i32, 0i32);
    for (_, d) in ev {
        cur += d;
        mo = mo.max(cur);
    }
    Realised {
        trades: u32::try_from(fills.len()).unwrap_or(u32::MAX),
        net_usd: usd.iter().sum(),
        dd_real_usd: dd,
        max_open: u32::try_from(mo).unwrap_or(0),
    }
}

/// The lowest and the highest print of every second of a window's tape slice, the same seconds as `Closes` (a second with no print carries the last close): the worst print of a second for a long / a short lot,
/// the price a margin call would see inside the second (`Closes` is the close only).
pub struct Extremes {
    pub lo: Vec<f64>,
    pub hi: Vec<f64>,
}

impl Extremes {
    pub fn of(t: &[i64], p: &[f64], ms0: i64, cl: &Closes) -> Extremes {
        // the close of a second that holds a print IS a print of that second, so starting from the closes and folding in every print gives the exact lowest / highest
        let (mut lo, mut hi) = (cl.cl.clone(), cl.cl.clone());
        for (&ti, &pi) in t.iter().zip(p) {
            let k = usize::try_from((ti - ms0).div_euclid(1000) - cl.sa).ok();
            if let Some((l, h)) = k.and_then(|k| lo.get_mut(k).zip(hi.get_mut(k))) {
                *l = l.min(pi);
                *h = h.max(pi);
            }
        }
        Extremes { lo, hi }
    }
}

/// One fill's marks for the PORTFOLIO series (TK-1125 run I, the owner's question on the drawdown): the seconds `s_in ..< s_out` from the series origin, the mark of the open fill at the 1-s close of each (`u`, `add_marks`)
/// and at the worst print of each second (`w`: the lowest print for a long, the highest for a short), the exit second and the realised net in $ (booked at the close of the exit second, as `SeriesAcc::add` books it).
/// Kept sparse until the end of the run: the marks of the open seconds only.
#[derive(Clone, Debug)]
pub struct MarkRun {
    pub coin: u16,
    /// the position of the coin this lot belongs to (the engine's `account`: the lots of one coin and one side from the first entry until all are closed), numbered from 1 per coin; 0 = not set
    pub pos: u32,
    /// the calendar block (index into the run's blocks) of the coin job that entered the lot: `pos` restarts at 1 in every job, so a position is `(coin, blk, pos)`, never `(coin, pos)` (TK-1125 F1); 0 = not set
    pub blk: usize,
    /// the side, +1 long / -1 short
    pub sd: f64,
    pub s_in: i64,
    pub s_out: i64,
    pub u: Vec<f64>,
    pub w: Vec<f64>,
    pub net_usd: f64,
}

impl MarkRun {
    /// The fill's marks from the closes / extremes of its window's tape slice (`Closes::of(.., origin_ms)`); `f.s_in` / `f.s_out` count seconds from the same origin.
    pub fn of(cl: &Closes, ex: &Extremes, coin: u16, f: &MarkFill) -> MarkRun {
        let n = usize::try_from(f.s_out - f.s_in).unwrap_or(0);
        let (mut u, mut w) = (vec![0.0; n], vec![0.0; n]);
        if n > 0 {
            let k0 = usize::try_from(f.s_in - cl.sa).unwrap_or(usize::MAX);
            let k1 = k0.saturating_add(n);
            assert!(
                k1 <= cl.cl.len() && k1 <= ex.lo.len() && k1 <= ex.hi.len(),
                "the marks of a fill lie outside the closes"
            );
            add_marks(
                &mut u,
                cl.cl.get(k0..k1).unwrap_or_default(),
                f.sd,
                f.pin,
                f.w,
            );
            let worst = if f.sd > 0.0 { &ex.lo } else { &ex.hi };
            add_marks(
                &mut w,
                worst.get(k0..k1).unwrap_or_default(),
                f.sd,
                f.pin,
                f.w,
            );
        }
        MarkRun {
            coin,
            pos: 0,
            blk: 0,
            sd: f.sd,
            s_in: f.s_in,
            s_out: f.s_out,
            u,
            w,
            net_usd: f.net_bps * 1e-4 * POS * f.w,
        }
    }
}

/// What the drawdown of one (u, s) series pair gives (all $ unless said; the equity starts at 0 and so does its peak, as in `SeriesAcc`): the largest fall of the marked equity (the realised sum plus the open marks) from its
/// running peak, the same for the realised sum alone, the lowest float (the open marks, <= 0), the final realised sum, the lowest equity, and the longest stretch in seconds strictly below the running peak (the end of the
/// series ends a stretch: `*_open_end` says the series was still under its peak there).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PortOut {
    pub dd_mtm: f64,
    pub dd_real: f64,
    pub float_min: f64,
    pub final_real: f64,
    pub lowest_equity: f64,
    pub uw_mtm_s: i64,
    pub uw_mtm_open_end: bool,
    pub uw_real_s: i64,
    pub uw_real_open_end: bool,
    pub n_marks: u64,
}

/// One span of the series (a calendar month: the equity and its peak restart at 0 at the span's first second): the drawdowns at the 1-s closes and at the worst print of the second, the worst instant of the open marks
/// (D3), the time in the market with the open marks below -1 % / -5 % of D0 (D7), and the smallest deposit that survives the span at a maintenance margin of 1 % / 2.5 % of the open notional (D5).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpanOut {
    pub close: PortOut,
    pub worst: PortOut,
    /// the second (from the series origin) of the lowest open mark at the worst print, the lots open then, and the open notional in $
    pub t_umin: usize,
    pub lots_umin: u32,
    pub notional_umin: f64,
    pub seconds: usize,
    pub in_market_s: usize,
    /// seconds in the market with the open marks (worst print / 1-s close) below -1 % and -5 % of D0
    pub u1_worst: usize,
    pub u5_worst: usize,
    pub u1_close: usize,
    pub u5_close: usize,
    pub peak_notional: f64,
    /// D5: [maintenance margin 1 %, 2.5 %]: the smallest deposit `max_t (-U(t) + mmr x N(t))`, profits not counted as a cushion
    pub d_min: [f64; 2],
    pub n_marks: u64,
}

/// One second of the portfolio series: the sums of the marks of the open fills at the close (`u`) and at the worst print (`w`), the realised nets booked in it (`s`), the fills open at its close. The default is a flat second.
#[derive(Clone, Copy, Debug, Default)]
pub struct SeriesSec {
    pub u: f64,
    pub w: f64,
    pub s: f64,
    pub lots: u32,
}

/// An active stretch `[start, end)` of the series; its seconds are `secs[off .. off + (end - start)]`.
#[derive(Clone, Copy)]
struct Stretch {
    start: usize,
    end: usize,
    off: usize,
}

/// The portfolio's series over `n` seconds from the origin, stored sparsely: only the active stretches (a fill open or a net booked) are kept, every other second is flat (all zero). A walk over it (`visit`) takes the
/// active seconds, the first second of each flat gap and the edges the caller names: in the further flat seconds the equity repeats, so no maximum, minimum, drawdown or stretch under water can change.
pub struct PortSeries {
    n: usize,
    /// ascending, disjoint, not touching
    runs: Vec<Stretch>,
    /// the seconds of the stretches, one after another
    secs: Vec<SeriesSec>,
}

impl PortSeries {
    pub fn new(n: usize) -> PortSeries {
        PortSeries {
            n,
            runs: Vec::new(),
            secs: Vec::new(),
        }
    }

    /// Make the seconds `[lo, hi)` active (`lo < hi <= n`) and return the stretch that holds them. The lots of `marks_of` come sorted by entry, so the last stretch is extended or a new one appended; any other order works too.
    fn cover(&mut self, lo: usize, hi: usize) -> Stretch {
        // the stretches `i .. j` overlap or touch `[lo, hi)`
        let i = self.runs.partition_point(|r| r.end < lo);
        let j = i + self
            .runs
            .get(i..)
            .map_or(0, |t| t.partition_point(|r| r.start <= hi));
        let hit = self.runs.get(i..j).unwrap_or_default();
        let off = self.runs.get(i).map_or(self.secs.len(), |r| r.off);
        let merged = Stretch {
            start: hit.first().map_or(lo, |r| r.start.min(lo)),
            end: hit.last().map_or(hi, |r| r.end.max(hi)),
            off,
        };
        // the one stretch that already starts where the merged one does, if it is the only one
        let same_start = match hit {
            [r] if r.start == merged.start => Some(*r),
            _ => None,
        };
        if same_start.is_some_and(|r| r.end == merged.end) {
            return merged;
        }
        let len = merged.end - merged.start;
        let old_end = hit.last().map_or(off, |r| r.off + (r.end - r.start));
        if old_end == self.secs.len() && (hit.is_empty() || same_start.is_some()) {
            // at the tail: nothing to move
            self.secs.resize(off + len, SeriesSec::default());
        } else {
            let mut new = vec![SeriesSec::default(); len];
            for r in hit {
                let (at, k) = (r.start - merged.start, r.end - r.start);
                if let (Some(d), Some(s)) =
                    (new.get_mut(at..at + k), self.secs.get(r.off..r.off + k))
                {
                    d.copy_from_slice(s);
                }
            }
            self.secs.splice(off..old_end, new);
        }
        self.runs.splice(i..j, [merged]);
        let mut next = off + len;
        for r in self.runs.iter_mut().skip(i + 1) {
            r.off = next;
            next += r.end - r.start;
        }
        merged
    }

    /// The stored seconds `[lo, hi)` of the stretch `r` that holds them.
    fn part(&mut self, r: Stretch, lo: usize, hi: usize) -> &mut [SeriesSec] {
        self.secs
            .get_mut(r.off + (lo - r.start)..r.off + (hi - r.start))
            .unwrap_or_default()
    }

    /// Add one fill. Marks past the end of the series (and an exit past it) are dropped: the series ends at the end of the last block, a position still open there stays marked and is not realised.
    pub fn add(&mut self, r: &MarkRun) {
        let n = i64::try_from(self.n).unwrap_or(i64::MAX);
        let len = i64::try_from(r.u.len()).unwrap_or(i64::MAX);
        let lo = r.s_in.max(0);
        let hi = r.s_in.saturating_add(len).min(n);
        let exit = usize::try_from(r.s_out).ok().filter(|&k| k < self.n);
        if hi > lo {
            let skip = usize::try_from(lo - r.s_in).unwrap_or(0);
            let (a, b) = (
                usize::try_from(lo).unwrap_or(0),
                usize::try_from(hi).unwrap_or(0),
            );
            // the exit second follows the last mark: taken in the same step
            let run = self.cover(a, if exit == Some(b) { b + 1 } else { b });
            let secs = self.part(run, a, b);
            if let Some(ms) = r.u.get(skip..) {
                for (x, m) in secs.iter_mut().zip(ms) {
                    x.u += m;
                }
            }
            if let Some(ms) = r.w.get(skip..) {
                for (x, m) in secs.iter_mut().zip(ms) {
                    x.w += m;
                }
            }
            for x in secs {
                x.lots += 1;
            }
        }
        if let Some(k) = exit {
            let run = self.cover(k, k + 1);
            if let Some(x) = self.part(run, k, k + 1).first_mut() {
                x.s += r.net_usd;
            }
        }
    }

    /// Walk the seconds `[a, b)` in order: every active one, the first second of every flat gap, and inside a gap the seconds `k` with `k % step == phase` of `edge = (phase, step)`.
    pub fn visit(
        &self,
        a: usize,
        b: usize,
        edge: Option<(usize, usize)>,
        mut f: impl FnMut(usize, SeriesSec),
    ) {
        let b = b.min(self.n);
        let mut k = a.min(b);
        let mut i = self.runs.partition_point(|r| r.end <= k);
        while k < b {
            let run = self.runs.get(i).copied();
            let next = run.map_or(b, |r| r.start.min(b));
            if k < next {
                f(k, SeriesSec::default());
                if let Some((phase, step)) = edge.filter(|e| e.1 > 0) {
                    let mut e = k + 1 + (phase % step + step - (k + 1) % step) % step;
                    while e < next {
                        f(e, SeriesSec::default());
                        e += step;
                    }
                }
                k = next;
            } else if let Some(r) = run {
                let end = r.end.min(b);
                let secs = self
                    .secs
                    .get(r.off + (k - r.start)..r.off + (end - r.start))
                    .unwrap_or_default();
                for (t, &c) in (k..end).zip(secs) {
                    f(t, c);
                }
                k = end;
                i += 1;
            }
        }
    }

    /// The second `k` of the series (flat if nothing is stored there).
    pub fn at(&self, k: usize) -> SeriesSec {
        let i = self.runs.partition_point(|r| r.end <= k);
        self.runs
            .get(i)
            .filter(|r| r.start <= k)
            .and_then(|r| self.secs.get(r.off + (k - r.start)))
            .copied()
            .unwrap_or_default()
    }

    /// The realised nets booked before second `a`, summed in the order of the seconds.
    pub fn booked_before(&self, a: usize) -> f64 {
        let mut sum = 0.0f64;
        for r in self.runs.iter().take_while(|r| r.start < a) {
            let k = r.end.min(a) - r.start;
            for c in self.secs.get(r.off..r.off + k).unwrap_or_default() {
                sum += c.s;
            }
        }
        sum
    }

    /// The span `[a, b)` of the series with the equity restarted at 0 at `a`; `d0` in $ for the -1 % / -5 % lines.
    pub fn span(&self, a: usize, b: usize, d0: f64) -> SpanOut {
        let b = b.min(self.n);
        let a = a.min(b);
        let mut o = SpanOut {
            seconds: b - a,
            ..SpanOut::default()
        };
        let (mut close, mut worst) = (Fall::default(), Fall::default());
        let mut u_min = 0.0f64;
        let mut n_marks = 0u64;
        self.visit(a, b, None, |k, c| {
            let (uc, uw, l) = (c.u, c.w, c.lots);
            close.step(k - a, c.s, uc);
            worst.step(k - a, c.s, uw);
            n_marks += u64::from(l);
            let notional = f64::from(l) * POS;
            o.peak_notional = o.peak_notional.max(notional);
            if l > 0 {
                o.in_market_s += 1;
                o.u1_worst += usize::from(uw < -0.01 * d0);
                o.u5_worst += usize::from(uw < -0.05 * d0);
                o.u1_close += usize::from(uc < -0.01 * d0);
                o.u5_close += usize::from(uc < -0.05 * d0);
            }
            if uw < u_min {
                u_min = uw;
                o.t_umin = k;
                o.lots_umin = l;
                o.notional_umin = notional;
            }
            for (d, mmr) in o.d_min.iter_mut().zip([0.01, 0.025]) {
                *d = d.max(-uw + mmr * notional);
            }
        });
        o.close = close.out(b - a);
        o.worst = worst.out(b - a);
        o.n_marks = n_marks;
        o
    }
}

/// One maintenance-margin line over a span of the portfolio series (the margin label, `retune::margin`): the seconds at which the account's equity `D0 + realised + the open marks at the worst print` is below `mmr x the open
/// notional`, and the deepest of them (the lowest equity minus the margin).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Breaches {
    /// the series seconds (from the series origin), ascending
    pub seconds: Vec<usize>,
    /// the deepest breach second (the lowest `equity - mmr x notional`) and the equity there; `None` = no breach
    pub worst: Option<(usize, f64)>,
}

/// The lowest equity of a span and the lowest equity-to-notional ratio (seconds with an open lot only), whether or not a margin line is crossed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EquityLow {
    pub eq_min: f64,
    pub eq_min_s: usize,
    /// `f64::INFINITY` when no lot is ever open in the span
    pub ratio_min: f64,
    pub ratio_min_s: usize,
}

impl PortSeries {
    /// The number of seconds of the series.
    pub fn len(&self) -> usize {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// The span `[a, b)` with the account at `d0` and the realised sum at 0 at `a` (a calendar block restarts, like `span`): the breaches of each maintenance margin in `mmrs` and the lowest equity / ratio.
    /// Equity `E(k) = d0 + the realised nets booked up to second k + w[k]` (the open marks at the worst print), notional `N(k) = lots[k] x POS`; a breach is `N(k) > 0 and E(k) < mmr x N(k)`.
    pub fn breaches<const M: usize>(
        &self,
        a: usize,
        b: usize,
        d0: f64,
        mmrs: [f64; M],
    ) -> ([Breaches; M], EquityLow) {
        let b = b.min(self.n);
        let a = a.min(b);
        let mut out: [Breaches; M] = std::array::from_fn(|_| Breaches::default());
        let mut low = EquityLow {
            eq_min: f64::INFINITY,
            eq_min_s: a,
            ratio_min: f64::INFINITY,
            ratio_min_s: a,
        };
        let mut deepest = [f64::INFINITY; M];
        let mut cs = 0.0f64;
        self.visit(a, b, None, |k, c| {
            cs += c.s;
            let e = d0 + cs + c.w;
            if e < low.eq_min {
                low.eq_min = e;
                low.eq_min_s = k;
            }
            if c.lots == 0 {
                return;
            }
            let n = f64::from(c.lots) * POS;
            if e / n < low.ratio_min {
                low.ratio_min = e / n;
                low.ratio_min_s = k;
            }
            for ((o, d), mmr) in out.iter_mut().zip(deepest.iter_mut()).zip(mmrs) {
                let gap = e - mmr * n;
                if gap < 0.0 {
                    o.seconds.push(k);
                    if gap < *d {
                        *d = gap;
                        o.worst = Some((k, e));
                    }
                }
            }
        });
        (out, low)
    }
}

/// The running state of the drawdown of one (u, s) series pair: the step of `SeriesAcc` (`cs += s; v = cs + u`, the peaks start at 0) plus the time under water = a stretch of consecutive seconds with the equity STRICTLY
/// below its running peak, from the first such second to the second it is back at the peak or above (a flat stretch AT the peak is not under water). A second equal to the one before it changes nothing.
#[derive(Default)]
struct Fall {
    cs: f64,
    peak_m: f64,
    peak_r: f64,
    best_m: f64,
    best_r: f64,
    minu: f64,
    min_v: f64,
    st_m: Option<usize>,
    st_r: Option<usize>,
    uw_m: usize,
    uw_r: usize,
}

impl Fall {
    /// Second `t` from the start of the series.
    fn step(&mut self, t: usize, si: f64, ui: f64) {
        self.cs += si;
        let v = self.cs + ui;
        self.peak_m = self.peak_m.max(v);
        self.best_m = self.best_m.max(self.peak_m - v);
        if v < self.peak_m {
            self.st_m.get_or_insert(t);
        } else if let Some(a) = self.st_m.take() {
            self.uw_m = self.uw_m.max(t - a);
        }
        self.peak_r = self.peak_r.max(self.cs);
        self.best_r = self.best_r.max(self.peak_r - self.cs);
        if self.cs < self.peak_r {
            self.st_r.get_or_insert(t);
        } else if let Some(a) = self.st_r.take() {
            self.uw_r = self.uw_r.max(t - a);
        }
        self.minu = self.minu.min(ui);
        self.min_v = self.min_v.min(v);
    }

    /// The result of a series of `n` seconds (its end ends an open stretch).
    fn out(&self, n: usize) -> PortOut {
        let uw_m = self.st_m.map_or(self.uw_m, |a| self.uw_m.max(n - a));
        let uw_r = self.st_r.map_or(self.uw_r, |a| self.uw_r.max(n - a));
        PortOut {
            dd_mtm: self.best_m,
            dd_real: self.best_r,
            float_min: self.minu,
            final_real: self.cs,
            lowest_equity: self.min_v,
            uw_mtm_s: i64::try_from(uw_m).unwrap_or(i64::MAX),
            uw_mtm_open_end: self.st_m.is_some(),
            uw_real_s: i64::try_from(uw_r).unwrap_or(i64::MAX),
            uw_real_open_end: self.st_r.is_some(),
            n_marks: 0,
        }
    }
}

/// The drawdown of one (u, s) series pair given second by second (`Fall`).
pub fn drawdown_of(u: &[f64], s: &[f64]) -> PortOut {
    let mut f = Fall::default();
    for (t, (&si, &ui)) in s.iter().zip(u).enumerate() {
        f.step(t, si, ui);
    }
    f.out(s.len().min(u.len()))
}
