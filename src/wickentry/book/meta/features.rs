//! The features of PS-1498 / PS-1499 of one signal, from prints no later than the send. Prices are the store's integers (1e-8), $ are the store's `f64`.
//! `b` is the direction of the blow (+1 up, -1 down) = minus the side of our order.

use crate::wickwalk::num::{f64_from_i64, f64_from_usize};

pub const DAY_MS: i64 = 86_400_000;
/// The window of the blow, ms (`blow of 4 % in 1 s`).
pub const WIN_MS: i64 = 1_000;
/// The bounce of the engine's cell, a fraction.
pub const BOUNCE: f64 = 0.02;

/// Prints of one coin, ascending in time: `t` ms, `p` price in 1e-8, `v` $, `maker` = the buyer was the maker (a taker sell).
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub t: &'a [i64],
    pub p: &'a [i64],
    pub v: &'a [f64],
    pub maker: &'a [bool],
}

/// What the order row says: our side, the blow print, the send and the extreme.
#[derive(Clone, Copy)]
pub struct Signal {
    pub sd: i8,
    pub t_blow: i64,
    pub t_send: i64,
    pub ext: i64,
}

/// The prints that carry the features: the reference, the blow, the extreme and the send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Marks {
    pub jr: usize,
    pub ib: usize,
    pub ke: usize,
    pub ks: usize,
    /// the send is not at a bounce print
    pub no_bounce: bool,
}

pub(super) fn price(p: &[i64], k: usize) -> f64 {
    p.get(k).map_or(f64::NAN, |&x| f64_from_i64(x))
}

/// The last print at or before `at`.
pub(super) fn last_at(t: &[i64], at: i64) -> Option<usize> {
    t.partition_point(|&x| x <= at).checked_sub(1)
}

#[must_use]
pub fn marks(w: View, s: Signal) -> Option<Marks> {
    let sd = f64::from(s.sd);
    let jr = last_at(w.t, s.t_blow - WIN_MS)?;
    let from = w.t.partition_point(|&x| x < s.t_blow);
    let pj = price(w.p, jr);
    let at_blow = (from..w.t.len()).take_while(|&k| w.t.get(k) == Some(&s.t_blow));
    let ib = at_blow
        .clone()
        .find(|&k| sd * (price(w.p, k) / pj - 1.0) <= -0.04 + 1e-9)
        .or_else(|| at_blow.clone().next())?;
    let ke = (jr + 1..w.p.len()).find(|&k| w.p.get(k) == Some(&s.ext))?;
    let ext = f64_from_i64(s.ext);
    // the engine sends only at a print after the blow print, which may stand later in the same millisecond
    let bounce = (ke.max(ib) + 1..w.t.len())
        .skip_while(|&k| w.t.get(k).is_some_and(|&t| t < s.t_send))
        .take_while(|&k| w.t.get(k) == Some(&s.t_send))
        .find(|&k| sd * (price(w.p, k) / ext - 1.0) >= BOUNCE);
    // an order sent again after a rejection may leave at no bounce print: then the features end strictly before the millisecond of the send (PS-1501)
    let ks = bounce.or_else(|| last_at(w.t, s.t_send - 1))?;
    // the extreme may be printed before the blow print: the engine follows it from the reference on
    Some(Marks {
        jr,
        ib,
        ke,
        ks,
        no_bounce: bounce.is_none(),
    })
}

/// $ of the prints `range`, filtered by `keep`.
fn usd(w: View, range: std::ops::Range<usize>, keep: impl Fn(usize) -> bool) -> f64 {
    range.filter(|&k| keep(k)).filter_map(|k| w.v.get(k)).sum()
}

/// Whether print `k` was taken in the direction of the blow (`up` = the blow goes up).
fn with_blow(w: View, k: usize, up: bool) -> bool {
    w.maker.get(k).is_some_and(|&m| m != up)
}

/// Feature 1: the largest move with the blow within 1 s at any print from the reference to the send, % (the engine's `max1s_pct`).
fn size_1s(w: View, m: Marks, b: f64) -> f64 {
    let mut top = 0.0f64;
    for k in m.jr..=m.ks {
        let Some(&tk) = w.t.get(k) else { break };
        if let Some(q) = last_at(w.t, tk - WIN_MS) {
            top = top.max(b * (price(w.p, k) / price(w.p, q) - 1.0));
        }
    }
    top * 100.0
}

/// Feature 2: the densest 50 ms of the blow second (prints after the reference up to the blow print), as a share of its $.
fn densest_50(w: View, m: Marks) -> Option<f64> {
    let all = usd(w, m.jr + 1..m.ib + 1, |_| true);
    let (mut best, mut sum, mut lo) = (0.0f64, 0.0f64, m.jr + 1);
    for hi in m.jr + 1..=m.ib {
        sum += w.v.get(hi)?;
        while w.t.get(hi)? - w.t.get(lo)? >= 50 {
            sum -= w.v.get(lo)?;
            lo += 1;
        }
        best = best.max(sum);
    }
    (all > 0.0).then(|| (best / all).min(1.0))
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Feature 4: the price step of the prints of the 24 h up to the reference, over the reference price, %.
fn step_over_price(w: View, m: Marks) -> Option<f64> {
    let tr = *w.t.get(m.jr)?;
    let from = w.t.partition_point(|&x| x <= tr - DAY_MS);
    let first = *w.p.get(from)?;
    let mut g = 0i64;
    for &x in w.p.get(from..=m.jr)? {
        g = gcd(g, x - first);
        if g == 1 {
            break;
        }
    }
    (g > 0).then(|| f64_from_i64(g) / price(w.p, m.jr) * 100.0)
}

/// Feature 6: the range of the 10 minutes up to the reference, %.
pub(super) fn range_10m(t: &[i64], p: &[i64], jr: usize) -> Option<f64> {
    let tr = *t.get(jr)?;
    last_at(t, tr - 600_000)?;
    let from = t.partition_point(|&x| x <= tr - 600_000);
    let s = p.get(from..=jr)?;
    let (lo, hi) = (s.iter().min()?, s.iter().max()?);
    Some((f64_from_i64(*hi) / f64_from_i64(*lo) - 1.0) * 100.0)
}

/// Feature 7: the move of the hour up to the reference, with the blow, %.
fn move_1h(w: View, m: Marks, b: f64) -> Option<f64> {
    let tr = *w.t.get(m.jr)?;
    let q = last_at(w.t, tr - 3_600_000)?;
    Some(b * (price(w.p, m.jr) / price(w.p, q) - 1.0) * 100.0)
}

/// Feature 9: the sum of squared 1-s log returns of the 60 s up to the reference over the mean such sum of the ten minutes before.
fn grown_within(w: View, m: Marks) -> Option<f64> {
    let tr = *w.t.get(m.jr)?;
    let mut later = price(w.p, m.jr);
    let (mut a, mut b) = (0.0f64, 0.0f64);
    for k in 0..660i64 {
        let earlier = price(w.p, last_at(w.t, tr - (k + 1) * 1_000)?);
        let r = (later / earlier).ln();
        if k < 60 {
            a += r * r;
        } else {
            b += r * r;
        }
        later = earlier;
    }
    (b > 0.0).then(|| a / (b / 10.0))
}

/// Feature 11: prints of the blow's side a ms from the extreme to the send over the same from the reference to the extreme.
fn dies_out(w: View, m: Marks, t_send: i64, up: bool) -> Option<f64> {
    let count =
        |r: std::ops::Range<usize>| f64_from_usize(r.filter(|&k| with_blow(w, k, up)).count());
    let (tr, te) = (*w.t.get(m.jr)?, *w.t.get(m.ke)?);
    let before = count(m.jr + 1..m.ke + 1);
    let after = count(m.ke + 1..m.ks + 1);
    (before > 0.0).then(|| {
        (after / f64_from_i64((t_send - te).max(1))) / (before / f64_from_i64((te - tr).max(1)))
    })
}

/// Features 1-7, 9 and 11 by their number - 1 (8 and 10 stay `None`). `day_before` = the store has the day of `ref` - 24 h.
#[must_use]
pub fn own(w: View, s: Signal, m: Marks, day_before: bool) -> [Option<f64>; 11] {
    let up = s.sd < 0;
    let b = -f64::from(s.sd);
    let mut f = [None; 11];
    let second = usd(w, m.jr + 1..m.ib + 1, |_| true);
    f[0] = Some(size_1s(w, m, b));
    f[1] = densest_50(w, m);
    f[2] = w.t.get(m.jr).filter(|_| day_before).and_then(|&tr| {
        let from = w.t.partition_point(|&x| x <= tr - DAY_MS);
        let day = usd(w, from..m.jr + 1, |_| true);
        (day > 0.0).then(|| second / (day / 1440.0))
    });
    f[3] = step_over_price(w, m);
    f[4] = (second > 0.0).then(|| usd(w, m.ke + 1..m.ks + 1, |k| !with_blow(w, k, up)) / second);
    f[5] = range_10m(w.t, w.p, m.jr);
    f[6] = move_1h(w, m, b);
    f[8] = grown_within(w, m);
    f[10] = dies_out(w, m, s.t_send, up);
    f
}

/// Feature 8: the move of BTC over the 10 s before the send (prints strictly before it), with the blow, %.
#[must_use]
pub fn btc_10s(t: &[i64], p: &[i64], sd: i8, t_send: i64) -> Option<f64> {
    let now = last_at(t, t_send - 1)?;
    let then = last_at(t, t_send - 10_000)?;
    Some(-f64::from(sd) * (price(p, now) / price(p, then) - 1.0) * 100.0)
}

/// A stored blow of any coin: its time, the side of our order and the coin.
#[derive(Clone, Debug)]
pub struct Stored {
    pub t: i64,
    pub sd: i8,
    pub coin: String,
}

/// Feature 10: other coins with a blow of the same side whose print lies in the 10 s before the send. `all` ascends in time.
#[must_use]
pub fn company(all: &[Stored], coin: &str, sd: i8, t_send: i64) -> f64 {
    let from = all.partition_point(|x| x.t <= t_send - 10_000);
    let mut seen: Vec<&str> = Vec::new();
    for x in all.iter().skip(from).take_while(|x| x.t < t_send) {
        if x.sd == sd && x.coin != coin && !seen.contains(&x.coin.as_str()) {
            seen.push(&x.coin);
        }
    }
    f64_from_usize(seen.len())
}
