//! The tape of one coin's loaded days and the causal features before a blow. Prices are integers (x1e8); "beyond" is `d * price` growing, `d` = the blow's direction (+1 up, -1 down).

use crate::wickwalk::num::f64_from_i64;

/// New extremes that come after the order's life are counted up to this long after the bounce, ms.
pub const WAIT_MS: i64 = 120_000;
pub const MIN_MS: i64 = 60_000;
pub const HOUR_MS: i64 = 3_600_000;
pub const DAY_MS: i64 = 86_400_000;

/// The prints of the loaded days of one coin, aligned.
#[derive(Default)]
pub struct Tape {
    pub t: Vec<i64>,
    pub p: Vec<i64>,
    /// the price as `p / 1e8`: the form the engine's order rules read
    pub pf: Vec<f64>,
    pub v: Vec<f64>,
    pub bm: Vec<bool>,
}

impl Tape {
    pub fn len(&self) -> usize {
        self.t.len().min(self.p.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The first index at or after `ms`.
    pub fn at_or_after(&self, ms: i64) -> usize {
        self.t.partition_point(|&x| x < ms)
    }

    /// The price of the last print at or before `ms`.
    pub fn price_at(&self, ms: i64) -> Option<i64> {
        self.t
            .partition_point(|&x| x <= ms)
            .checked_sub(1)
            .and_then(|k| self.p.get(k).copied())
    }

    pub fn time(&self, k: usize) -> i64 {
        self.t.get(k).copied().unwrap_or(0)
    }

    pub fn price(&self, k: usize) -> i64 {
        self.p.get(k).copied().unwrap_or(0)
    }
}

/// The lowest and highest price of every minute of a tape, for the extremes of the last hours.
pub struct Minutes {
    first: i64,
    lo: Vec<i64>,
    hi: Vec<i64>,
}

impl Minutes {
    pub fn build(tape: &Tape) -> Minutes {
        let first = tape.t.first().map_or(0, |&t| t.div_euclid(MIN_MS));
        let n = tape
            .t
            .last()
            .map_or(0, |&t| t.div_euclid(MIN_MS) - first + 1);
        let n = usize::try_from(n).unwrap_or(0);
        let (mut lo, mut hi) = (vec![i64::MAX; n], vec![i64::MIN; n]);
        for (&t, &p) in tape.t.iter().zip(&tape.p) {
            let k = usize::try_from(t.div_euclid(MIN_MS) - first).unwrap_or(0);
            if let (Some(l), Some(h)) = (lo.get_mut(k), hi.get_mut(k)) {
                *l = (*l).min(p);
                *h = (*h).max(p);
            }
        }
        Minutes { first, lo, hi }
    }

    /// `(low, high)` of the prints with `a <= t` up to the index `end` (exclusive), `None` without one.
    pub fn range(&self, tape: &Tape, a: i64, end: usize) -> Option<(i64, i64)> {
        let start = tape.at_or_after(a);
        if start >= end {
            return None;
        }
        let (mut lo, mut hi) = (i64::MAX, i64::MIN);
        let mut fold = |from: usize, to: usize| {
            for &p in tape.p.get(from..to).unwrap_or(&[]) {
                lo = lo.min(p);
                hi = hi.max(p);
            }
        };
        // the whole minutes strictly between the minute of the first print and of the last one
        let m0 = tape.time(start).div_euclid(MIN_MS) + 1;
        let m1 = tape.time(end - 1).div_euclid(MIN_MS);
        if m0 < m1 {
            let head = tape.at_or_after(m0 * MIN_MS);
            let tail = tape.at_or_after(m1 * MIN_MS);
            fold(start, head);
            fold(tail, end);
            let k0 = usize::try_from(m0 - self.first).unwrap_or(0);
            let k1 = usize::try_from(m1 - self.first).unwrap_or(0);
            for (&l, &h) in self
                .lo
                .get(k0..k1)
                .unwrap_or(&[])
                .iter()
                .zip(self.hi.get(k0..k1).unwrap_or(&[]))
            {
                lo = lo.min(l);
                hi = hi.max(h);
            }
        } else {
            fold(start, end);
        }
        (lo <= hi).then_some((lo, hi))
    }
}

/// The causal features: from the prints up to the reference print `jr` only (the price the blow is measured from, one second before its first moving print; `end` is that moment). `None` = the tape does not reach that far back.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Before {
    /// moves over 1 min / 1 h / 4 h / 24 h, %, signed the blow's way
    pub moves: [Option<f64>; 4],
    /// the earlier extreme of the blow's side over 1 h / 4 h / 24 h
    pub earlier: [Option<i64>; 3],
    /// the opposite extreme of the last hour
    pub far_1h: Option<i64>,
    pub p1s: Option<i64>,
    pub p60s: Option<i64>,
    pub p24h: Option<i64>,
    pub day_open: Option<i64>,
    /// standard deviation of one-second returns over the hour, %
    pub noise: Option<f64>,
    /// the median second's traded $ over the hour
    pub med_sec_usd: f64,
}

pub fn before(tape: &Tape, minutes: &Minutes, jr: usize, end: i64, d: i64) -> Before {
    let ref_p = tape.price(jr);
    // the first moving print: the distances of the extreme are from the prices 1 s, 60 s and 24 h before it
    let t_blow = end + 1_000;
    let mut b = Before {
        p1s: Some(ref_p),
        p60s: tape.price_at(t_blow - MIN_MS),
        p24h: tape.price_at(t_blow - DAY_MS),
        ..Before::default()
    };
    for (slot, h) in b
        .moves
        .iter_mut()
        .zip([MIN_MS, HOUR_MS, 4 * HOUR_MS, DAY_MS])
    {
        *slot = tape
            .price_at(end - h)
            .map(|q| f64_from_i64(d * (ref_p - q)) / f64_from_i64(q) * 100.0);
    }
    let side = |(lo, hi): (i64, i64)| if d > 0 { (hi, lo) } else { (lo, hi) };
    for (k, h) in [HOUR_MS, 4 * HOUR_MS, DAY_MS].into_iter().enumerate() {
        if let Some((near, far)) = minutes.range(tape, end - h, jr + 1).map(side) {
            if let Some(slot) = b.earlier.get_mut(k) {
                *slot = Some(near);
            }
            if k == 0 {
                b.far_1h = Some(far);
            }
        }
    }
    let midnight = end.div_euclid(DAY_MS) * DAY_MS;
    let open = tape.at_or_after(midnight);
    b.day_open = (open <= jr).then(|| tape.price(open));
    hour_seconds(tape, jr, end, &mut b);
    b
}

/// The one-second returns and volumes of the hour before `end`.
fn hour_seconds(tape: &Tape, jr: usize, end: i64, b: &mut Before) {
    let from = end - HOUR_MS;
    let mut k = tape.at_or_after(from);
    let mut last = tape.price_at(from - 1);
    let mut usd = Vec::with_capacity(3_600);
    let (mut n, mut sum, mut sq) = (0u32, 0.0f64, 0.0f64);
    for s in 0..3_600i64 {
        let till = from + (s + 1) * 1_000;
        let mut v = 0.0;
        let mut close = last;
        while k <= jr && tape.time(k) < till {
            v += tape.v.get(k).copied().unwrap_or(0.0);
            close = Some(tape.price(k));
            k += 1;
        }
        usd.push(v);
        if let (Some(a), Some(c)) = (last, close) {
            let r = f64_from_i64(c - a) / f64_from_i64(a) * 100.0;
            n += 1;
            sum += r;
            sq += r * r;
        }
        last = close;
    }
    if n > 1 {
        let n = f64::from(n);
        b.noise = Some(((sq - sum * sum / n) / (n - 1.0)).max(0.0).sqrt());
    }
    usd.sort_by(f64::total_cmp);
    b.med_sec_usd = f64::midpoint(
        usd.get(1_799).copied().unwrap_or(0.0),
        usd.get(1_800).copied().unwrap_or(0.0),
    );
}

/// The distance of `e` to the nearest price of two significant digits or fewer, in shares of that spacing, and the spacing.
pub fn round_dist(e: i64) -> (f64, i64) {
    let mut spacing = 1i64;
    let mut top = e.abs();
    while top >= 100 {
        top /= 10;
        spacing *= 10;
    }
    let r = e.rem_euclid(spacing);
    (
        f64_from_i64(r.min(spacing - r)) / f64_from_i64(spacing),
        spacing,
    )
}
