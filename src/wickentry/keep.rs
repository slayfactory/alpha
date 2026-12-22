//! TK-1125 keys `kd` / `kw`: a ladder limit keeps its distance (owner: «нет тут надо конкретно разобраться как убрать лавины»).
//!
//! A rung at price `L` is in the book at time `t` iff the last print at or before `t - kw` was at least `kd` % away from `L` on the market's side (buy: `price >= L * (1 + kd / 100)`; sell mirrored). Pulling and putting back both follow from this one
//! condition, both `kw` ms late: no state machine, no wall clock. A print through `L` that finds the rung out of the book does not fill it; the rung stays armed and the scan goes on. One thing the condition alone does not give: the
//! order is post-only, so it cannot be put back into a market already through its price. A run of prints through `L` (inside one second, where `L` does not change) is therefore judged by the print that crossed first too: out of
//! the book at the crossing = out until a print comes back to the right side. The backward search for the print of `t - kw` gallops from the current print, so nothing is allocated per event.

use super::filter::STEP;
use super::msgs::wanted;
use super::scan::{sec_of, Entry, Scan};
use crate::wickwalk::calmonth::civil_from_days;
use std::fmt::Write as _;

/// The key's setting and what it did, carried by the ledger of one (cell, phase). `dist == 0` = off, the default: nothing is read.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Keep {
    /// `kd / 100`: the distance as a fraction of the limit's price
    pub dist: f64,
    /// `kw`, ms: how late the pull and the put-back arrive
    pub late_ms: i64,
    /// rung-seconds in which a print through the level found the rung out of the book (a fill refused by the key)
    pub refused: u64,
    /// order messages of the key: a resting limit taken back, and put back (`messages`)
    pub pulls: u64,
    pub puts: u64,
}

/// The number of prints at or before `lim`, searching back from `i` (`t` ascending, `t[i] > lim`): the print of `lim` is the one before it.
fn upto(t: &[i64], i: usize, lim: i64) -> usize {
    let (mut hi, mut step) = (i, 1usize);
    loop {
        let lo = hi.saturating_sub(step);
        if t.get(lo).is_some_and(|&x| x <= lim) {
            return lo
                + t.get(lo..hi)
                    .map_or(0, |s| s.partition_point(|&x| x <= lim));
        }
        if lo == 0 {
            return 0;
        }
        (hi, step) = (lo, step * 2);
    }
}

impl Keep {
    /// The default: the key is off (`kd` = 0), `kw` = 200 ms.
    pub const OFF: Keep = Keep {
        dist: 0.0,
        late_ms: 200,
        refused: 0,
        pulls: 0,
        puts: 0,
    };

    pub fn on(&self) -> bool {
        self.dist > 0.0
    }

    /// Whether a print at `px` leaves the limit at `l` far enough (`sd` = +1 buy, -1 sell).
    fn far(&self, sd: f64, l: f64, px: f64) -> bool {
        sd * (px - l) >= self.dist * l
    }

    /// The condition at the time of print `i`: the last print at or before `t[i] - late_ms` was far. No print that old = not in the book.
    fn held(&self, sc: &Scan, sd: f64, l: f64, i: usize) -> bool {
        let Some(&ti) = sc.t.get(i) else {
            return false;
        };
        let n = upto(sc.t, i, ti - self.late_ms);
        n.checked_sub(1)
            .and_then(|j| sc.p.get(j))
            .is_some_and(|&q| self.far(sd, l, q))
    }

    /// Whether print `i`, through the level `l` of its second, finds the limit in the book: the condition at `i`, and at the print that crossed the level first in the unbroken run of prints through it that ends at `i`.
    pub fn in_book(&self, sc: &Scan, sd: f64, l: f64, i: usize) -> bool {
        if !self.held(sc, sd, l, i) {
            return false;
        }
        let half = 0.5 * sc.tick;
        let s = sc.t.get(i).map(|&x| sec_of(x, sc.lat, sc.w0));
        let mut first = i;
        while let Some(k) = first.checked_sub(1) {
            let same = sc.t.get(k).map(|&x| sec_of(x, sc.lat, sc.w0)) == s;
            if !same || !sc.p.get(k).is_some_and(|&px| sd * (l - px) > half) {
                break;
            }
            first = k;
        }
        first == i || self.held(sc, sd, l, first)
    }

    /// Where the scan goes on after a refused print `i`: the first later print of its second that is not through `l`, or the first print of the next second.
    pub fn past_run(sc: &Scan, sd: f64, e: &Entry, to: usize) -> usize {
        let half = 0.5 * sc.tick;
        let s = sc.t.get(e.i).map(|&x| sec_of(x, sc.lat, sc.w0));
        let mut j = e.i + 1;
        while j < to
            && sc.t.get(j).map(|&x| sec_of(x, sc.lat, sc.w0)) == s
            && sc.p.get(j).is_some_and(|&px| sd * (e.price - px) > half)
        {
            j += 1;
        }
        j
    }

    /// The order messages the key costs one rung over the prints `from..to` of a scan (`engine::Seg`): how often the limit was pulled and how often it was put back, while the strategy wanted an order (`msgs::wanted`). The condition
    /// changes only `late_ms` after a print, and the level once a second. A first placement is not counted (the order without the key is placed too).
    #[allow(clippy::too_many_arguments)]
    pub fn messages(
        &self,
        sc: &Scan,
        sdi: usize,
        sd: f64,
        d: f64,
        from: usize,
        to: usize,
        i1: usize,
    ) -> (u64, u64) {
        let (mut pulls, mut puts) = (0u64, 0u64);
        let Some(&t0) = sc.t.get(from) else {
            return (0, 0);
        };
        // the scan ends at its entry print, or with the window
        let (end_i, open) = if to < i1 {
            (to, false)
        } else {
            (i1.saturating_sub(1), true)
        };
        let Some(&t1) = sc.t.get(end_i) else {
            return (0, 0);
        };
        let n_s = i64::try_from(sc.gc.len()).unwrap_or(i64::MAX);
        let s0 = sec_of(t0, sc.lat, sc.w0).max(0);
        let s1 = sec_of(t1, sc.lat, sc.w0).min(n_s - 1);
        // the number of prints at or before the time being read, minus the key's delay; only moves forward
        let mut n =
            sc.t.partition_point(|&x| x <= sc.w0 + s0 * STEP + sc.lat - self.late_ms);
        // the state of the order: `None` = not wanted, else (in the book, pulled earlier)
        let mut st: Option<(bool, bool)> = None;
        for s in s0..=s1 {
            let Some(l) = usize::try_from(s)
                .ok()
                .and_then(|su| wanted(sc, sdi, sd, d, su))
            else {
                st = None;
                continue;
            };
            let a = sc.w0 + s * STEP + sc.lat;
            let mut b = a + STEP;
            if s == s1 && !open {
                b = b.min(t1);
            }
            let mut read = |t: i64, n: &mut usize, st: &mut Option<(bool, bool)>| {
                while sc.t.get(*n).is_some_and(|&x| x <= t - self.late_ms) {
                    *n += 1;
                }
                let now = n
                    .checked_sub(1)
                    .and_then(|j| sc.p.get(j))
                    .is_some_and(|&q| self.far(sd, l, q));
                *st = Some(match *st {
                    None => (now, false),
                    Some((true, _)) if !now => {
                        pulls += 1;
                        (false, true)
                    }
                    Some((false, was)) if now => {
                        if was {
                            puts += 1;
                        }
                        (true, was)
                    }
                    Some((_, was)) => (now, was),
                });
            };
            read(a, &mut n, &mut st);
            while let Some(&x) = sc.t.get(n) {
                let t = x + self.late_ms;
                if t >= b {
                    break;
                }
                read(t, &mut n, &mut st);
            }
        }
        (pulls, puts)
    }
}

const DAY_MS: i64 = 86_400_000;

/// The head of `keep.tsv`.
pub const HEAD: &str = "cell\tphase\tday\tcoin\trefused\tpulls\tputs\n";

/// What the key did on one coin and one day of one (cell, phase). The day is the UTC day of the start of the window the counts came from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeepRow {
    pub coin: u16,
    pub day: i64,
    pub refused: u64,
    pub pulls: u64,
    pub puts: u64,
}

impl KeepRow {
    /// Take the counters of one window out of `k` into the rows (nothing to add = no row).
    pub fn take(rows: &mut Vec<KeepRow>, coin: u16, win_ms: i64, k: &mut Keep) {
        let (refused, pulls, puts) = (
            std::mem::take(&mut k.refused),
            std::mem::take(&mut k.pulls),
            std::mem::take(&mut k.puts),
        );
        if refused + pulls + puts == 0 {
            return;
        }
        rows.push(KeepRow {
            coin,
            day: win_ms.div_euclid(DAY_MS),
            refused,
            pulls,
            puts,
        });
    }

    /// The `keep.tsv` lines of one (cell, phase): the rows summed by (day, coin), in that order.
    pub fn write(out: &mut String, id: u32, phase: i64, rows: &mut [KeepRow], syms: &[String]) {
        rows.sort_unstable_by_key(|r| (r.day, r.coin));
        let mut it = rows.iter().peekable();
        while let Some(&first) = it.next() {
            let mut sum = first;
            while let Some(r) = it.next_if(|r| (r.day, r.coin) == (first.day, first.coin)) {
                sum.refused += r.refused;
                sum.pulls += r.pulls;
                sum.puts += r.puts;
            }
            let (y, m, d) = civil_from_days(sum.day);
            let sym = syms.get(usize::from(sum.coin)).map_or("?", String::as_str);
            let _ = writeln!(
                out,
                "{id}\t{phase}\t{y:04}-{m:02}-{d:02}\t{sym}\t{}\t{}\t{}",
                sum.refused, sum.pulls, sum.puts
            );
        }
    }
}
