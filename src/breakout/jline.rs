//! TK-773b (`jw`, В-235 «попытка найти наклонную линию и в нее пихнуть треть»): a sloped line on minute bars, causal.
//!
//! Everything is in the side's frame (`s·цена`, level `lp`, the price approaches from below): for a short this is rising support (minima, low), for a long — falling resistance.
//! The pivot of minute `h` — a strict maximum `hi` of the frame in `[h − k, h + k]` (empty minutes are not compared), confirmed by the close of `h + k`, visible from minute `h + k + 1`.
//! A pivot is valid for the level if `h ≥` the placement of the price version and `hi ≤ lp` (not beyond the level). At every new pivot `P2` the candidate is the straight line `P1 → P2`
//! with the smallest slope in the frame among valid `P1` (`P2 − P1 ≥ jg`, `t − P1 ≤ ja`; all other pivots under it), the slope strictly < 0 (the frame decreases).
//! A candidate is accepted if: |slope| ≤ `jx` %/h of the line's price; no minute `(P1, t)` other than `P2` goes beyond the line farther than the tolerance; at minute `t`
//! the line is farther than the edge of the entry zone and closer than `jd` % to the level. An accepted candidate replaces the active line; a rejected one does not touch it.
//! The active line dies at the first minute where `hi ≥ линия + допуск` (the trigger minute is a signal if the caller accepts it),
//! where `P1` is older than `ja` or the line left the band. Prices — i64 ×1e8, line values — i128, no f64.
//!
//! TK-813 (`jt = n > 1`): pivots — on `n`-minute bars (grid `[b·n, b·n + n)` from the start of the data): bar `b` is a pivot if its maximum is strictly greater than the
//! maxima of bars `[b − k, b + k]`, confirmed by the close of bar `b + k` (visible from minute `(b + k + 1)·n`); the point — the bar's extremum minute (the first of the equal ones);
//! a bar is valid if it starts no earlier than the placement of the price version. «Nobody beyond the line» — the extrema of bars between the points (without bars `P1`, `P2`).
//! `jg`, `ja`, slope, band, trigger — as on minute bars (in minutes). `n = 1` — the earlier path unchanged.

/// A straight line through two minutes (`x1 < x2`) and the frame values at them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ln {
    pub x1: usize,
    pub v1: i64,
    pub x2: usize,
    pub v2: i64,
}

impl Ln {
    /// Line value at minute `m` (frame ×1e8, truncation toward zero).
    pub fn at(&self, m: usize) -> i64 {
        let dx = (self.x2 - self.x1) as i128;
        let dm = m as i128 - self.x1 as i128;
        self.v1 + (i128::from(self.v2 - self.v1) * dm / dx) as i64
    }
}

/// Thresholds of a job's line; `zone_lo` — the edge of the entry zone in the frame (the line must be strictly below), `far` — `lp − jd %` (strictly above), `tol` — the breakout tolerance.
#[derive(Debug, Clone, Copy)]
pub struct JPar {
    pub k: usize,
    pub g: usize,
    pub a: usize,
    pub x_pm: i64,
    pub tol: i64,
    /// TK-813 (`jt`): minutes in the pivot bar (1 — minute bars).
    pub n: usize,
}

/// Extremum of bar `b` (`n` minutes): (minute, value); `None` — no data in the bar.
fn bar_hi(hi: &dyn Fn(usize) -> Option<i64>, n: usize, b: usize) -> Option<(usize, i64)> {
    let mut best: Option<(usize, i64)> = None;
    for m in b * n..(b + 1) * n {
        if let Some(v) = hi(m) {
            if best.is_none_or(|(_, w)| v > w) {
                best = Some((m, v));
            }
        }
    }
    best
}

/// State of one level's line of one job.
#[derive(Debug, Default, Clone)]
pub struct JLine {
    piv: Vec<(usize, i64)>,
    pub act: Option<Ln>,
    /// TK-813 (extract `P42_PDIAG_J`): the farthest stage the candidate reached: 1 — a valid pivot, 2 — the pair `P1`, `P2` (`jg`, `ja`),
    /// 3 — the minima rise (the frame decreases), 4 — slope ≤ `jx`, 5 — nobody beyond the line between the points, 6 — the line is in the band (accepted). Does not change decisions.
    pub why: u8,
    /// TK-813 (extract): the cause of death of the last accepted line: 1 — `P1` older than `ja`, 2 — the line left the band, 3 — a minute broke the line.
    pub died: u8,
    /// TK-814 (`jn`): the line of the last trigger (set by `step` together with the threshold; the line's age at the breakout — `t − x1`).
    pub hit: Option<Ln>,
}

impl JLine {
    /// Step of minute `t`: confirmation of pivot `t − k − 1`, a possible line change, the trigger check. `hi(m)` — the frame's maximum of the minute (`None` — no data),
    /// `band = (zone_lo, far)`, `set` — the placement of the price version. Returns the trigger threshold (`линия(t) + tol`) if minute `t` broke the active line (the line died).
    pub fn step(
        &mut self,
        hi: &dyn Fn(usize) -> Option<i64>,
        p: &JPar,
        (lp, set, t): (i64, usize, usize),
        band: (i64, i64),
    ) -> Option<i64> {
        let in_band = |v: i64| v < band.0 && v > band.1;
        if p.n > 1 {
            self.bar_pivot(hi, p, (lp, set, t), &in_band);
        } else if t > 2 * p.k {
            let h = t - p.k - 1;
            if let Some(v) = hi(h) {
                let strict = (h - p.k..=h + p.k)
                    .filter(|&m| m != h)
                    .all(|m| hi(m).is_none_or(|w| v > w));
                if strict && h >= set && v <= lp {
                    self.piv.retain(|&(b, _)| t - b <= p.a);
                    self.try_line(hi, p, (h, v), (lp, set, t), &in_band);
                    self.piv.push((h, v));
                }
            }
        }
        let ln = self.act?;
        let lt = ln.at(t);
        if t - ln.x1 > p.a || !in_band(lt) {
            self.act = None;
            self.died = if t - ln.x1 > p.a { 1 } else { 2 };
            return None;
        }
        if hi(t).is_some_and(|v| v >= lt + p.tol) {
            self.act = None;
            self.died = 3;
            self.hit = Some(ln);
            return Some(lt + p.tol);
        }
        None
    }

    /// TK-813 (`jt > 1`): the bar pivot at the bar boundary `t = bt·n` (bars `< bt` are closed).
    fn bar_pivot(
        &mut self,
        hi: &dyn Fn(usize) -> Option<i64>,
        p: &JPar,
        (lp, set, t): (i64, usize, usize),
        in_band: &dyn Fn(i64) -> bool,
    ) {
        let n = p.n;
        if t % n != 0 || t / n <= 2 * p.k {
            return;
        }
        let hb = t / n - p.k - 1;
        let Some((h, v)) = bar_hi(hi, n, hb) else {
            return;
        };
        let strict = (hb - p.k..=hb + p.k)
            .filter(|&b| b != hb)
            .all(|b| bar_hi(hi, n, b).is_none_or(|(_, w)| v > w));
        if strict && hb * n >= set && v <= lp {
            self.piv.retain(|&(b, _)| t - b <= p.a);
            self.try_line(hi, p, (h, v), (lp, set, t), in_band);
            self.piv.push((h, v));
        }
    }

    fn try_line(
        &mut self,
        hi: &dyn Fn(usize) -> Option<i64>,
        p: &JPar,
        (h, v2): (usize, i64),
        (_lp, set, t): (i64, usize, usize),
        in_band: &dyn Fn(i64) -> bool,
    ) {
        self.why = self.why.max(1);
        // the smallest slope (v2 − vq) / (h − qb): fractions are compared by cross-multiplication
        let mut best: Option<(usize, i64)> = None;
        for &(qb, vq) in &self.piv {
            if qb < set || h - qb < p.g || t - qb > p.a {
                continue;
            }
            let better = best.is_none_or(|(bb, bv)| {
                i128::from(v2 - vq) * ((h - bb) as i128) < i128::from(v2 - bv) * ((h - qb) as i128)
            });
            if better {
                best = Some((qb, vq));
            }
        }
        let Some((qb, vq)) = best else {
            return;
        };
        self.why = self.why.max(2);
        if v2 >= vq {
            return;
        }
        self.why = self.why.max(3);
        let ln = Ln {
            x1: qb,
            v1: vq,
            x2: h,
            v2,
        };
        let lt = ln.at(t);
        // |slope| per hour ≤ jx % of the line's price: |Δv|·60·1e5 ≤ |lt|·jx·Δx
        if p.x_pm > 0
            && i128::from(vq - v2) * 60 * 100_000
                > i128::from(lt.abs()) * i128::from(p.x_pm) * (h - qb) as i128
        {
            return;
        }
        self.why = self.why.max(4);
        let beyond = if p.n > 1 {
            // TK-813: extrema of the bars between bar `P1` and the current one, except bar `P2`
            let (b1, b2) = (qb / p.n, h / p.n);
            ((b1 + 1)..t / p.n)
                .filter(|&b| b != b2)
                .any(|b| bar_hi(hi, p.n, b).is_some_and(|(m, w)| w > ln.at(m) + p.tol))
        } else {
            ((qb + 1)..t)
                .filter(|&m| m != h)
                .any(|m| hi(m).is_some_and(|w| w > ln.at(m) + p.tol))
        };
        if beyond {
            return;
        }
        self.why = self.why.max(5);
        if in_band(lt) {
            self.why = 6;
            self.act = Some(ln);
        }
    }
}
