//! Tests of the portfolio marked series (`marks::{Extremes, MarkRun, PortSeries, drawdown_of}`, TK-1125 run I): one coin through the portfolio series gives the coin series' numbers bit for bit, the worst print of a second,
//! the sum over coins, a span restarts the equity at 0, the time under water, the deposit that survives.

use super::marks::{
    drawdown_of, Breaches, Closes, EquityLow, Extremes, MarkFill, MarkRun, PortOut, PortSeries,
    SeriesAcc, SpanOut,
};
use crate::wickwalk::kernel::POS;

fn tape(ms0: i64, from: i64, to: i64, seed: u64) -> (Vec<i64>, Vec<f64>) {
    let mut s = seed;
    let (mut t, mut p) = (Vec::new(), Vec::new());
    let (mut tt, mut pp) = (ms0 + from, 100_000i64);
    while tt < ms0 + to {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        tt += 20 + i64::try_from((s >> 33) % 400).unwrap_or(0);
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        pp += i64::try_from((s >> 33) % 9).unwrap_or(0) - 4;
        t.push(tt);
        p.push(f64::from(i32::try_from(pp).unwrap_or(0)) / 1000.0);
    }
    (t, p)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// One coin's fills through `SeriesAcc` and through `PortSeries`: the largest falls (marked, realised), the lowest float and the number of marks are the same bit for bit; the worst-print marks are never above the close marks.
#[test]
fn the_portfolio_series_of_one_coin_equals_the_coin_series() {
    let ms0 = 1_000_000i64;
    let (t, p) = tape(ms0, 1_000, 400_000, 7);
    let cl = Closes::of(&t, &p, ms0);
    let ex = Extremes::of(&t, &p, ms0, &cl);
    let mut s = 12345u64;
    let mut rnd = |m: u64| -> i64 {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        i64::try_from((s >> 33) % m).unwrap_or(0)
    };
    let mut fills: Vec<MarkFill> = Vec::new();
    for _ in 0..40 {
        let s_in = 2 + rnd(300);
        let s_out = s_in + 1 + rnd(90);
        let k = usize::try_from(rnd(u64::try_from(t.len()).unwrap_or(1))).unwrap_or(0);
        let pin = p.get(k).copied().unwrap_or(100.0);
        fills.push(MarkFill {
            s_in,
            s_out,
            sd: if rnd(2) == 0 { 1.0 } else { -1.0 },
            pin,
            net_bps: f64::from(i32::try_from(rnd(80)).unwrap_or(0)) - 30.0,
            w: 1.0,
        });
    }
    fills.sort_by_key(|f| f.s_in);
    let mut acc = SeriesAcc::new();
    let mut port = PortSeries::new(500);
    for f in &fills {
        acc.add(&cl, 0, f);
        port.add(&MarkRun::of(&cl, &ex, 3, f));
    }
    let a = acc.finish();
    let b = port.span(0, 500, 10_000.0);
    assert!(a.dd_mtm > 0.0 && a.float_min < 0.0);
    assert_eq!(a.dd_mtm.to_bits(), b.close.dd_mtm.to_bits());
    assert_eq!(a.dd_real.to_bits(), b.close.dd_real.to_bits());
    assert_eq!(a.float_min.to_bits(), b.close.float_min.to_bits());
    assert_eq!(a.n_marks, b.n_marks);
    let net: f64 = fills.iter().map(|f| f.net_bps * 1e-4 * 500.0).sum();
    assert!(
        (b.close.final_real - net).abs() < 1e-9,
        "{} {}",
        b.close.final_real,
        net
    );
    // the worst print of a second is never better than its close
    assert!(b.worst.float_min <= b.close.float_min);
    assert_eq!(b.worst.dd_real.to_bits(), b.close.dd_real.to_bits());
}

/// The lowest and the highest print of a second; a second with no print carries the last close.
#[test]
fn the_worst_print_of_a_second_and_the_marks_at_it() {
    // prints: second 1: 10, 9, 11; second 2: 10.5; second 3: none; second 4: 12
    let t = [1_100i64, 1_500, 1_900, 2_300, 4_100];
    let p = [10.0f64, 9.0, 11.0, 10.5, 12.0];
    let cl = Closes::of(&t, &p, 0);
    assert_eq!((cl.sa, cl.cl.clone()), (1, vec![11.0, 10.5, 10.5, 12.0]));
    let ex = Extremes::of(&t, &p, 0, &cl);
    assert_eq!(ex.lo, vec![9.0, 10.5, 10.5, 12.0]);
    assert_eq!(ex.hi, vec![11.0, 10.5, 10.5, 12.0]);
    let fee = 1.4e-4 * 500.0;
    let long = MarkRun::of(
        &cl,
        &ex,
        1,
        &MarkFill {
            s_in: 1,
            s_out: 3,
            sd: 1.0,
            pin: 10.0,
            net_bps: 0.0,
            w: 1.0,
        },
    );
    assert!(near(long.u[0], 50.0 - fee) && near(long.u[1], 25.0 - fee));
    assert!(near(long.w[0], -50.0 - fee) && near(long.w[1], 25.0 - fee));
    let short = MarkRun::of(
        &cl,
        &ex,
        1,
        &MarkFill {
            s_in: 1,
            s_out: 3,
            sd: -1.0,
            pin: 10.0,
            net_bps: 0.0,
            w: 1.0,
        },
    );
    assert!(near(short.u[0], -50.0 - fee) && near(short.u[1], -25.0 - fee));
    assert!(near(short.w[0], -50.0 - fee) && near(short.w[1], -25.0 - fee));
}

/// Two coins' lots added to the same seconds: the marks and the realised nets sum; a span restarts the equity at 0; the series end clips a lot still open there; D3, D5, D7 of the worst instant.
#[test]
fn two_coins_add_into_one_series_and_a_span_restarts_at_zero() {
    let a = MarkRun {
        coin: 1,
        pos: 0,
        blk: 0,
        sd: 1.0,
        s_in: 0,
        s_out: 3,
        u: vec![-10.0, -20.0, -30.0],
        w: vec![-12.0, -25.0, -40.0],
        net_usd: -5.0,
    };
    let b = MarkRun {
        coin: 2,
        pos: 0,
        blk: 0,
        sd: 1.0,
        s_in: 1,
        s_out: 3,
        u: vec![-5.0, -5.0],
        w: vec![-6.0, -8.0],
        net_usd: 20.0,
    };
    let mut ps = PortSeries::new(6);
    ps.add(&a);
    ps.add(&b);
    // u = -10, -25, -35, 0, 0, 0; w = -12, -31, -48, 0, 0, 0; lots = 1, 2, 2, 0, 0, 0; s = 0, 0, 0, +15, 0, 0
    let o = ps.span(0, 6, 1_000.0);
    assert_eq!(o.n_marks, 5);
    assert!(near(o.close.dd_mtm, 35.0) && near(o.worst.dd_mtm, 48.0));
    assert!(near(o.close.float_min, -35.0) && near(o.worst.float_min, -48.0));
    assert!(near(o.close.final_real, 15.0));
    assert_eq!(o.close.dd_real, 0.0);
    // under water from second 0 (equity below its peak 0) until second 3
    assert_eq!(o.close.uw_mtm_s, 3);
    assert!(!o.close.uw_mtm_open_end);
    assert_eq!(o.close.uw_real_s, 0);
    // D3: the lowest open mark at the worst print is second 2, two lots open, 1 000 $ open
    assert_eq!((o.t_umin, o.lots_umin), (2, 2));
    assert!(near(o.notional_umin, 1_000.0) && near(o.peak_notional, 1_000.0));
    // D7 with D0 = 1 000 $: 1 % = 10 $, 5 % = 50 $; 3 seconds in the market
    assert_eq!(o.in_market_s, 3);
    assert_eq!(
        (o.u1_worst, o.u5_worst, o.u1_close, o.u5_close),
        (3, 0, 2, 0)
    );
    // D5: max over t of (-w + mmr x notional): second 2: 48 + 0.01 x 1 000 = 58 and 48 + 0.025 x 1 000 = 73
    assert!(near(o.d_min[0], 58.0) && near(o.d_min[1], 73.0));
    // a span restarts the equity at 0: the first 3 seconds fall 35 and end at 0 realised, the last 3 hold only the +15
    let first = ps.span(0, 3, 1_000.0);
    let second = ps.span(3, 6, 1_000.0);
    assert!(near(first.close.dd_mtm, 35.0) && near(first.close.final_real, 0.0));
    assert!(near(second.close.final_real, 15.0));
    assert_eq!(second.close.dd_mtm, 0.0);
    assert_eq!(second.in_market_s, 0);
    // a lot still open at the end of a 2-second series: marked for the 2 seconds, never realised
    let mut short = PortSeries::new(2);
    short.add(&a);
    let o = short.span(0, 2, 1_000.0);
    assert_eq!(o.n_marks, 2);
    assert!(near(o.close.dd_mtm, 20.0));
    assert_eq!(o.close.final_real, 0.0);
    assert!(o.close.uw_mtm_open_end);
    assert_eq!(o.close.uw_mtm_s, 2);
}

/// The time under water: a stretch strictly below the running peak, from its first second to the second the equity is back at the peak or above; the end of the series ends an open stretch.
#[test]
fn the_time_under_water_is_the_longest_stretch_below_the_peak() {
    // realised: +10, then -30 (under water from second 2), flat, flat, +25 (back above the old peak 10 only at second 6), then -5 until the end
    let s = [0.0, 10.0, -30.0, 0.0, 0.0, 0.0, 25.0, -5.0, 0.0];
    let u = [0.0; 9];
    let o = drawdown_of(&u, &s);
    assert!((o.dd_real - 30.0).abs() < 1e-12);
    assert!((o.dd_mtm - 30.0).abs() < 1e-12);
    // equity: 0, 10, -20, -20, -20, -20, 5, 0, 0 against the peak 10: under from second 2 to the end (the equity never regains 10)
    assert_eq!(o.uw_real_s, 7);
    assert!(o.uw_real_open_end);
    // a recovery: ... + 30 at second 6
    let s2 = [0.0, 10.0, -30.0, 0.0, 0.0, 0.0, 30.0, -5.0, 0.0];
    let o2 = drawdown_of(&u, &s2);
    assert_eq!(o2.uw_real_s, 4);
    assert!(
        o2.uw_real_open_end,
        "the last 2 seconds are under the new peak 10"
    );
    // a flat stretch AT the peak is not under water
    let flat = drawdown_of(&[0.0; 5], &[0.0, 5.0, 0.0, 0.0, 0.0]);
    assert_eq!(flat.uw_real_s, 0);
    assert!(!flat.uw_real_open_end);
    // a mark under the realised sum: equity = cs + u
    let m = drawdown_of(&[0.0, -4.0, -4.0, 0.0], &[0.0, 0.0, 0.0, 0.0]);
    assert!((m.dd_mtm - 4.0).abs() < 1e-12);
    assert_eq!(m.uw_mtm_s, 2);
    assert_eq!(m.dd_real, 0.0);
    assert_eq!(m.uw_real_s, 0);
}

// The reference of the sparse series: the dense `PortSeries` of the commit before it, unchanged (one slot per second of every array).

pub(super) struct DensePort {
    u: Vec<f64>,
    w: Vec<f64>,
    s: Vec<f64>,
    lots: Vec<u32>,
}

impl DensePort {
    pub(super) fn new(n: usize) -> DensePort {
        DensePort {
            u: vec![0.0; n],
            w: vec![0.0; n],
            s: vec![0.0; n],
            lots: vec![0; n],
        }
    }

    /// Add one fill. Marks past the end of the series (and an exit past it) are dropped: the series ends at the end of the last block, a position still open there stays marked and is not realised.
    pub(super) fn add(&mut self, r: &MarkRun) {
        let n = i64::try_from(self.u.len()).unwrap_or(i64::MAX);
        let len = i64::try_from(r.u.len()).unwrap_or(i64::MAX);
        let lo = r.s_in.max(0);
        let hi = r.s_in.saturating_add(len).min(n);
        if hi > lo {
            let skip = usize::try_from(lo - r.s_in).unwrap_or(0);
            let (a, b) = (
                usize::try_from(lo).unwrap_or(0),
                usize::try_from(hi).unwrap_or(0),
            );
            if let (Some(us), Some(ms)) = (self.u.get_mut(a..b), r.u.get(skip..)) {
                for (x, m) in us.iter_mut().zip(ms) {
                    *x += m;
                }
            }
            if let (Some(ws), Some(ms)) = (self.w.get_mut(a..b), r.w.get(skip..)) {
                for (x, m) in ws.iter_mut().zip(ms) {
                    *x += m;
                }
            }
            if let Some(ls) = self.lots.get_mut(a..b) {
                for x in ls {
                    *x += 1;
                }
            }
        }
        if r.s_out >= 0 && r.s_out < n {
            if let Some(x) = usize::try_from(r.s_out)
                .ok()
                .and_then(|i| self.s.get_mut(i))
            {
                *x += r.net_usd;
            }
        }
    }

    /// The span `[a, b)` of the series with the equity restarted at 0 at `a`; `d0` in $ for the -1 % / -5 % lines.
    pub(super) fn span(&self, a: usize, b: usize, d0: f64) -> SpanOut {
        let b = b.min(self.u.len());
        let a = a.min(b);
        let (u, w, s, lots) = (
            self.u.get(a..b).unwrap_or_default(),
            self.w.get(a..b).unwrap_or_default(),
            self.s.get(a..b).unwrap_or_default(),
            self.lots.get(a..b).unwrap_or_default(),
        );
        let mut o = SpanOut {
            close: drawdown_of_dense(u, s),
            worst: drawdown_of_dense(w, s),
            seconds: b - a,
            ..SpanOut::default()
        };
        let mut u_min = 0.0f64;
        for (k, ((&uc, &uw), &l)) in u.iter().zip(w).zip(lots).enumerate() {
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
                o.t_umin = a + k;
                o.lots_umin = l;
                o.notional_umin = notional;
            }
            for (d, mmr) in o.d_min.iter_mut().zip([0.01, 0.025]) {
                *d = d.max(-uw + mmr * notional);
            }
        }
        o.n_marks = lots.iter().map(|&l| u64::from(l)).sum();
        o
    }
}

impl DensePort {
    /// The series as the arrays `(u, w, s)`: the open marks at the 1-s close, at the worst print, and the realised nets booked per second (the risk metrics of `retune::risk` read them).
    pub(super) fn arrays(&self) -> (&[f64], &[f64], &[f64]) {
        (&self.u, &self.w, &self.s)
    }

    /// The number of seconds of the series.
    pub(super) fn len(&self) -> usize {
        self.u.len()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.u.is_empty()
    }

    /// The span `[a, b)` with the account at `d0` and the realised sum at 0 at `a` (a calendar block restarts, like `span`): the breaches of each maintenance margin in `mmrs` and the lowest equity / ratio.
    /// Equity `E(k) = d0 + the realised nets booked up to second k + w[k]` (the open marks at the worst print), notional `N(k) = lots[k] x POS`; a breach is `N(k) > 0 and E(k) < mmr x N(k)`.
    pub(super) fn breaches<const M: usize>(
        &self,
        a: usize,
        b: usize,
        d0: f64,
        mmrs: [f64; M],
    ) -> ([Breaches; M], EquityLow) {
        let b = b.min(self.u.len());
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
        for k in a..b {
            cs += self.s.get(k).copied().unwrap_or(0.0);
            let e = d0 + cs + self.w.get(k).copied().unwrap_or(0.0);
            if e < low.eq_min {
                low.eq_min = e;
                low.eq_min_s = k;
            }
            let lots = self.lots.get(k).copied().unwrap_or(0);
            if lots == 0 {
                continue;
            }
            let n = f64::from(lots) * POS;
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
        }
        (out, low)
    }
}

fn drawdown_of_dense(u: &[f64], s: &[f64]) -> PortOut {
    let (mut cs, mut peak_m, mut peak_r) = (0.0f64, 0.0f64, 0.0f64);
    let (mut best_m, mut best_r, mut minu, mut min_v) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let (mut st_m, mut st_r): (Option<usize>, Option<usize>) = (None, None);
    let (mut uw_m, mut uw_r) = (0usize, 0usize);
    let mut n = 0usize;
    for (t, (&si, &ui)) in s.iter().zip(u).enumerate() {
        n = t + 1;
        cs += si;
        let v = cs + ui;
        peak_m = peak_m.max(v);
        best_m = best_m.max(peak_m - v);
        if v < peak_m {
            st_m.get_or_insert(t);
        } else if let Some(a) = st_m.take() {
            uw_m = uw_m.max(t - a);
        }
        peak_r = peak_r.max(cs);
        best_r = best_r.max(peak_r - cs);
        if cs < peak_r {
            st_r.get_or_insert(t);
        } else if let Some(a) = st_r.take() {
            uw_r = uw_r.max(t - a);
        }
        minu = minu.min(ui);
        min_v = min_v.min(v);
    }
    if let Some(a) = st_m {
        uw_m = uw_m.max(n - a);
    }
    if let Some(a) = st_r {
        uw_r = uw_r.max(n - a);
    }
    PortOut {
        dd_mtm: best_m,
        dd_real: best_r,
        float_min: minu,
        final_real: cs,
        lowest_equity: min_v,
        uw_mtm_s: i64::try_from(uw_m).unwrap_or(i64::MAX),
        uw_mtm_open_end: st_m.is_some(),
        uw_real_s: i64::try_from(uw_r).unwrap_or(i64::MAX),
        uw_real_open_end: st_r.is_some(),
        n_marks: 0,
    }
}

/// A linear congruential generator: a draw in `0 .. m`.
pub(super) struct Draw(pub(super) u64);

impl Draw {
    pub(super) fn below(&mut self, m: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        i64::try_from((self.0 >> 33) % u64::try_from(m.max(1)).unwrap_or(1)).unwrap_or(0)
    }

    /// A $ value with many mantissa bits, so a changed order of a sum shows.
    fn usd(&mut self) -> f64 {
        f64::from(i32::try_from(self.below(2_000_001) - 1_000_000).unwrap_or(0)) / 7_000.0
    }
}

/// Random lots over a series of `n` seconds: single ones far apart, clusters that overlap and touch, some entering before the origin, ending at or past the series end, or of no length.
pub(super) fn random_lots(d: &mut Draw, n: usize, count: usize) -> Vec<MarkRun> {
    let n_i = i64::try_from(n).unwrap();
    let mut mk: Vec<MarkRun> = Vec::new();
    for _ in 0..count {
        let len = match d.below(10) {
            0 => 0,
            1 => 1 + d.below(n_i / 3 + 1),
            _ => 1 + d.below(90),
        };
        let s_in = match (d.below(8), mk.last()) {
            (0, _) => d.below(40) - 20,
            (1, _) => n_i - d.below(60),
            (2, Some(l)) => l.s_out,
            (3, Some(l)) => l.s_in + d.below(50),
            _ => d.below(n_i.max(1)),
        };
        let u: Vec<f64> = (0..len).map(|_| d.usd()).collect();
        let w: Vec<f64> = u.iter().map(|x| x - d.usd().abs()).collect();
        mk.push(MarkRun {
            coin: u16::try_from(d.below(12)).unwrap(),
            pos: 1,
            blk: 0,
            sd: 1.0,
            s_in,
            s_out: s_in + len,
            u,
            w,
            net_usd: d.usd(),
        });
    }
    mk
}

/// `(sparse, dense)` of the same lots added in the same order.
pub(super) fn both(n: usize, mk: &[MarkRun]) -> (PortSeries, DensePort) {
    let (mut ps, mut ds) = (PortSeries::new(n), DensePort::new(n));
    for r in mk {
        ps.add(r);
        ds.add(r);
    }
    (ps, ds)
}

/// The sparse series against the dense one, every output by bits (`{:?}` of an f64 is its shortest round trip, the sign of zero included): each second, the spans and the breaches, on random lots, sorted as `marks_of` adds them and unsorted.
#[test]
fn the_sparse_series_equals_the_dense_one_bit_for_bit() {
    for seed in 0..60u64 {
        let mut d = Draw(seed);
        let n = [0, 1, 500, 5_000, 200_000][usize::try_from(d.below(5)).unwrap()];
        let count = usize::try_from(d.below(60)).unwrap();
        let mut mk = random_lots(&mut d, n, count);
        if seed % 2 == 0 {
            mk.sort_by_key(|r| (r.s_in, r.s_out, r.coin));
        }
        let (ps, ds) = both(n, &mk);
        assert_eq!((ps.len(), ps.is_empty()), (ds.len(), ds.is_empty()));
        let (u, w, s) = ds.arrays();
        for k in 0..n {
            let c = ps.at(k);
            assert_eq!(
                (c.u.to_bits(), c.w.to_bits(), c.s.to_bits()),
                (u[k].to_bits(), w[k].to_bits(), s[k].to_bits()),
                "seed {seed}, second {k}"
            );
        }
        let n_i = i64::try_from(n).unwrap();
        let mut cuts = vec![(0, n), (0, n + 5), (n, n)];
        for _ in 0..12 {
            let a = usize::try_from(d.below(n_i + 1)).unwrap();
            let b = a + usize::try_from(d.below(n_i - i64::try_from(a).unwrap() + 2)).unwrap();
            cuts.push((a, b));
        }
        // cuts at the edges of the lots
        for r in mk.iter().take(8) {
            let at = |k: i64| usize::try_from(k.clamp(0, n_i)).unwrap();
            cuts.push((at(r.s_in), at(r.s_out)));
            cuts.push((at(r.s_out), n));
            cuts.push((0, at(r.s_out + 1)));
        }
        for &(a, b) in &cuts {
            let d0 = 50.0 + 10.0 * f64::from(u8::try_from(seed % 7).unwrap());
            assert_eq!(
                format!("{:?}", ps.span(a, b, d0)),
                format!("{:?}", ds.span(a, b, d0)),
                "seed {seed}, span {a}..{b}"
            );
            assert_eq!(
                format!("{:?}", ps.breaches(a, b, d0, [0.01, 0.025])),
                format!("{:?}", ds.breaches(a, b, d0, [0.01, 0.025])),
                "seed {seed}, breaches {a}..{b}"
            );
        }
    }
}
