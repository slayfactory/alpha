//! TK-1125 keys `kd` / `kw` / `kl`: a ladder limit keeps its distance (owner: «нет тут надо конкретно разобраться как убрать лавины»).
//!
//! `kd=X`, `kw=W` (ms): a rung at price `L` is in the book at time `t` iff the last print at or before `t - W` was at least X % away from `L` on the market's side (buy: `price >= L * (1 + X / 100)`; sell mirrored). Pulling and putting back both follow from
//! this one condition, both W ms late: no state machine, no wall clock. A print through `L` that finds the rung out of the book does not fill it; the rung stays armed and the scan goes on. One thing the condition alone does not give: the order is
//! post-only, so it cannot be put back into a market already through its price. A run of prints through `L` (inside one second, where `L` does not change) is therefore judged by the print that crossed first too: out of the book at the crossing =
//! out until a print comes back to the right side.
//!
//! `kw=e`: the distance is read once, at the second's edge when the rung is priced (the last print before the edge against the level of that second), and holds for the whole second.
//! `kl=1`: the new level of a second stands only W ms after the edge; until then the level of the second before. It is the same scan on a per-second grid shifted by W (`late_arrays`, `late_scan`).
//!
//! The backward search for the print of `t - W` gallops from the current print, so nothing is allocated per event.

use super::engine::{Fill, Seg};
use super::filter::STEP;
use super::grid::{second_arrays, SecArrays};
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
    /// `kw=e`: the distance is read once, at the second's edge
    pub edge: bool,
    /// `kl=1`: a new level stands only `late_ms` after the edge
    pub level_late: bool,
    /// rung-seconds in which a print through the level found the rung out of the book (a fill refused by the key)
    pub refused: u64,
    /// order messages of the key: a resting limit taken back, and put back (`window_messages`)
    pub pulls: u64,
    pub puts: u64,
}

/// The order messages of one second of the account: the whole ladder (one order a rung), and one limit a coin and side (the shallowest rung in the book).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SecMsgs {
    pub sec: i64,
    pub ladder: u32,
    pub one: u32,
}

/// What the message replay of one window leaves for the driver (the ledger carries it out of the cell).
#[derive(Debug, Default)]
pub struct KeepBuf {
    pub msgs: Vec<SecMsgs>,
    /// the seconds (absolute, ms / 1000) in which a limit of the coin rested
    pub rest: Vec<i64>,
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

/// The second of the grid a print belongs to, when it is one.
fn sec_at(sc: &Scan, i: usize) -> Option<usize> {
    sc.t.get(i)
        .and_then(|&x| usize::try_from(sec_of(x, sc.lat, sc.w0)).ok())
}

/// The order of one rung as the message replay sees it: none wanted, wanted but kept out of the book (`true` = it was pulled from it), or resting at a level.
#[derive(Clone, Copy, Debug)]
enum Order {
    Absent,
    Out(bool),
    In(f64),
}

/// One rung of one side in the message replay.
struct Rung {
    d: f64,
    /// the stretches of time in which the rung's scan runs, ascending and disjoint
    live: Vec<(i64, i64)>,
    cur: usize,
    level: Option<f64>,
    st: Order,
}

/// The stretches of time in which the scans `segs` of one rung run (`engine::Seg`: the prints `from..to`, open = to the end of the window).
fn stretches(sc: &Scan, segs: &[Seg], sdi: usize, rung: usize, i1: usize) -> Vec<(i64, i64)> {
    let mut v: Vec<(i64, i64)> = segs
        .iter()
        .filter(|g| g.sdi == sdi && g.rung == rung)
        .filter_map(|g| {
            let t0 = *sc.t.get(g.from)?;
            let end = if g.to < i1 {
                *sc.t.get(g.to)?
            } else {
                *sc.t.get(i1.checked_sub(1)?)? + 1
            };
            let start = sc.w0 + sec_of(t0, sc.lat, sc.w0).max(0) * STEP + sc.lat;
            (end > start).then_some((start, end))
        })
        .collect();
    v.sort_unstable();
    v.dedup_by(|b, a| {
        let joined = b.0 <= a.1;
        if joined {
            a.1 = a.1.max(b.1);
        }
        joined
    });
    v
}

impl Keep {
    /// The default: the key is off (`kd` = 0), `kw` = 200 ms.
    pub const OFF: Keep = Keep {
        dist: 0.0,
        late_ms: 200,
        edge: false,
        level_late: false,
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

    /// The condition at the time of print `i`: the last print at or before `t[i] - late_ms` (with `kw=e`: before the edge of its second) was far. No print that old = not in the book.
    fn held(&self, sc: &Scan, sd: f64, l: f64, i: usize) -> bool {
        if self.edge {
            return sec_at(sc, i)
                .and_then(|s| sc.gy.get(s))
                .is_some_and(|&q| self.far(sd, l, q));
        }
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
        if self.edge {
            return true;
        }
        let half = 0.5 * sc.tick;
        let s = sec_at(sc, i);
        let mut first = i;
        while let Some(k) = first.checked_sub(1) {
            if sec_at(sc, k) != s || !sc.p.get(k).is_some_and(|&px| sd * (l - px) > half) {
                break;
            }
            first = k;
        }
        first == i || self.held(sc, sd, l, first)
    }

    /// Where the scan goes on after a refused print: the first later print of its second that is not through the level, or the first print of the next second (with `kw=e` always the latter).
    pub fn past_run(&self, sc: &Scan, sd: f64, e: &Entry, to: usize) -> usize {
        let s = sec_at(sc, e.i);
        if self.edge {
            return s
                .and_then(|s| sc.send.get(s))
                .map_or(to, |&n| n.max(e.i + 1));
        }
        let half = 0.5 * sc.tick;
        let mut j = e.i + 1;
        while j < to
            && sec_at(sc, j) == s
            && sc.p.get(j).is_some_and(|&px| sd * (e.price - px) > half)
        {
            j += 1;
        }
        j
    }

    /// `kl=1`: the per-second arrays of the grid shifted by the delay (`None` = the key does not ask for them).
    pub fn late_arrays(&self, sc: &Scan) -> Option<SecArrays> {
        self.level_late
            .then(|| second_arrays(sc.t, sc.p, sc.w0, self.late_ms.max(sc.lat), sc.gc.len()))
    }

    /// The scan on the shifted grid: a print before `edge + late_ms` reads the level of the second before.
    pub fn late_scan<'a>(&self, sc: &Scan<'a>, a: &'a SecArrays) -> Scan<'a> {
        Scan {
            lat: self.late_ms.max(sc.lat),
            send: &a.send,
            smin: &a.smin,
            smax: &a.smax,
            ..*sc
        }
    }

    /// The order messages of one window: the scans `segs` of the ladder replayed in time, while the strategy wants an order (`msgs::wanted`). Counted: a placement, a move of the level, a pull by the key and the put-back (the strategy's own cancels
    /// are not: they do not count against the order limits). The condition changes only `late_ms` after a print (`kw=e`: never inside a second), the level once a second.
    pub fn window_messages(
        &mut self,
        sc: &Scan,
        lad: &[f64],
        segs: &[Seg],
        i1: usize,
        buf: &mut KeepBuf,
    ) {
        for (sdi, sd) in [(0usize, 1.0f64), (1, -1.0)] {
            let mut rungs: Vec<Rung> = lad
                .iter()
                .enumerate()
                .map(|(k, &d)| Rung {
                    d,
                    live: stretches(sc, segs, sdi, k, i1),
                    cur: 0,
                    level: None,
                    st: Order::Absent,
                })
                .collect();
            self.side_messages(sc, sdi, sd, &mut rungs, buf);
        }
    }

    /// The seconds of one side: which rungs are wanted, and at which instants inside the second something can change.
    fn side_messages(
        &mut self,
        sc: &Scan,
        sdi: usize,
        sd: f64,
        rungs: &mut [Rung],
        buf: &mut KeepBuf,
    ) {
        let first = rungs
            .iter()
            .filter_map(|r| r.live.first())
            .map(|x| x.0)
            .min();
        let last = rungs
            .iter()
            .filter_map(|r| r.live.last())
            .map(|x| x.1)
            .max();
        let (Some(first), Some(last)) = (first, last) else {
            return;
        };
        let n_s = i64::try_from(sc.gc.len()).unwrap_or(i64::MAX);
        let s0 = sec_of(first, sc.lat, sc.w0).max(0);
        let s1 = sec_of(last - 1, sc.lat, sc.w0).min(n_s - 1);
        let timed = self.on() && !self.edge;
        // the number of prints at or before the time being read, minus the key's delay; only moves forward
        let mut n =
            sc.t.partition_point(|&x| x <= sc.w0 + s0 * STEP + sc.lat - self.late_ms);
        let mut one: Option<f64> = None;
        let mut pts: Vec<i64> = Vec::new();
        for s in s0..=s1 {
            let Ok(su) = usize::try_from(s) else {
                continue;
            };
            let a = sc.w0 + s * STEP + sc.lat;
            let b = a + STEP;
            pts.clear();
            pts.push(a);
            let mut any = false;
            for r in rungs.iter_mut() {
                while r.live.get(r.cur).is_some_and(|x| x.1 <= a) {
                    r.cur += 1;
                }
                let inside = r.live.get(r.cur..).unwrap_or(&[]);
                let mut here = false;
                for &(from, to) in inside.iter().take_while(|x| x.0 < b) {
                    here = true;
                    pts.extend([from, to].into_iter().filter(|&x| x > a && x < b));
                }
                r.level = if here {
                    wanted(sc, sdi, sd, r.d, su)
                } else {
                    None
                };
                if r.level.is_some() {
                    any = true;
                } else {
                    r.st = Order::Absent;
                }
            }
            if !any {
                one = None;
                continue;
            }
            if timed {
                while sc.t.get(n).is_some_and(|&x| x + self.late_ms <= a) {
                    n += 1;
                }
                pts.extend(
                    sc.t.get(n..)
                        .unwrap_or(&[])
                        .iter()
                        .map(|&x| x + self.late_ms)
                        .take_while(|&x| x < b),
                );
            }
            pts.sort_unstable();
            pts.dedup();
            for &tau in &pts {
                let q = if self.edge {
                    sc.gy.get(su).copied()
                } else {
                    while sc.t.get(n).is_some_and(|&x| x <= tau - self.late_ms) {
                        n += 1;
                    }
                    n.checked_sub(1).and_then(|j| sc.p.get(j)).copied()
                };
                self.step(sd, tau, q, rungs, &mut one, buf);
            }
        }
    }

    /// The states of the rungs of a side at `tau`, the price the key reads being `q`, and the messages that lead to them.
    fn step(
        &mut self,
        sd: f64,
        tau: i64,
        q: Option<f64>,
        rungs: &mut [Rung],
        one: &mut Option<f64>,
        buf: &mut KeepBuf,
    ) {
        let (mut ladder, mut ones) = (0u32, 0u32);
        let (mut best, mut pulled) = (None, false);
        for r in rungs.iter_mut() {
            let live = r
                .live
                .get(r.cur..)
                .unwrap_or(&[])
                .iter()
                .take_while(|x| x.0 <= tau)
                .any(|x| tau < x.1);
            let next = match r.level.filter(|_| live) {
                None => Order::Absent,
                Some(l) if !self.on() || q.is_some_and(|q| self.far(sd, l, q)) => Order::In(l),
                Some(_) => Order::Out(matches!(r.st, Order::In(_) | Order::Out(true))),
            };
            match (r.st, next) {
                (Order::Absent, Order::In(_)) => ladder += 1,
                (Order::Out(was), Order::In(_)) => {
                    ladder += 1;
                    self.puts += u64::from(was);
                }
                (Order::In(a), Order::In(b)) if a.to_bits() != b.to_bits() => ladder += 1,
                (Order::In(_), Order::Out(_)) => {
                    ladder += 1;
                    self.pulls += 1;
                }
                _ => {}
            }
            r.st = next;
            match next {
                Order::In(l) => best = best.or(Some(l)),
                Order::Out(true) => pulled = true,
                _ => {}
            }
        }
        match (*one, best) {
            (None, Some(_)) => ones += 1,
            (Some(a), Some(b)) if a.to_bits() != b.to_bits() => ones += 1,
            (Some(_), None) if pulled => ones += 1,
            _ => {}
        }
        *one = best;
        let sec = tau.div_euclid(1000);
        if ladder + ones > 0 {
            match buf.msgs.last_mut() {
                Some(m) if m.sec == sec => {
                    m.ladder += ladder;
                    m.one += ones;
                }
                _ => buf.msgs.push(SecMsgs {
                    sec,
                    ladder,
                    one: ones,
                }),
            }
        }
        if best.is_some() && buf.rest.last() != Some(&sec) {
            buf.rest.push(sec);
        }
    }
}

const DAY_MS: i64 = 86_400_000;

/// The head of `keep.tsv`.
pub const HEAD: &str = "cell\tphase\tday\tcoin\trefused\tpulls\tputs\n";
/// The head of `msg-peaks.tsv`: the account's most messages in any 10 s and 60 s (whole seconds), all coins and both sides; the venue's limits are 300 / 10 s and 1 200 / minute.
pub const PEAKS_HEAD: &str = "cell\tphase\tmodel\tpeak_10s\tend_s_10\tpeak_60s\tend_s_60\ttotal\n";
/// The head of `first-lots.tsv`: beside each fill of a position's first lot, the number of OTHER coins that had no position and a limit resting in that second.
pub const FIRST_HEAD: &str = "cell\tphase\tcoin\tt_in_ms\trung\tothers\n";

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

/// What one coin accumulates for one (cell, phase) of a run that holds a key cell.
#[derive(Debug, Default)]
pub struct KeepCoin {
    pub rows: Vec<KeepRow>,
    pub msgs: Vec<SecMsgs>,
    pub rest: Vec<i64>,
    /// (entry time, exit time, rung) of every lot
    pub lots: Vec<(i64, i64, usize)>,
}

impl KeepCoin {
    /// Take one window: its counters, its replay and its lots.
    pub fn window(
        &mut self,
        coin: u16,
        win_ms: i64,
        fills: &[Fill],
        k: &mut Keep,
        buf: &mut KeepBuf,
    ) {
        KeepRow::take(&mut self.rows, coin, win_ms, k);
        self.msgs.append(&mut buf.msgs);
        self.rest.append(&mut buf.rest);
        self.lots
            .extend(fills.iter().map(|f| (f.t_in, f.t_out, f.rung)));
    }
}

/// A fill of a position's first lot: the coin had no open lot at it. `own` = the coin itself is among the resting ones of that second.
#[derive(Clone, Copy, Debug)]
pub struct FirstLot {
    pub coin: u16,
    pub t_in: i64,
    pub rung: usize,
    pub own: bool,
}

/// All coins of one (cell, phase).
#[derive(Debug, Default)]
pub struct KeepTotal {
    pub rows: Vec<KeepRow>,
    pub msgs: Vec<SecMsgs>,
    /// one entry per coin and second in which the coin was flat and had a limit resting
    pub rest: Vec<i64>,
    pub first: Vec<FirstLot>,
}

/// The most messages in any `w` consecutive seconds of the ascending `(second, count)` with unique seconds, and the last second of that stretch.
fn peak(v: &[(i64, u64)], w: i64) -> (u64, i64) {
    let (mut lo, mut sum, mut best) = (0usize, 0u64, (0u64, 0i64));
    for &(s, c) in v {
        sum += c;
        while let Some(&(_, gone)) = v.get(lo).filter(|x| x.0 <= s - w) {
            sum -= gone;
            lo += 1;
        }
        if sum > best.0 {
            best = (sum, s);
        }
    }
    best
}

impl KeepTotal {
    /// Add one coin: its resting seconds cut to those in which it was flat, the first lots of its positions.
    pub fn merge(&mut self, coin: u16, mut c: KeepCoin) {
        self.rows.append(&mut c.rows);
        self.msgs.append(&mut c.msgs);
        c.rest.sort_unstable();
        c.rest.dedup();
        c.lots.sort_unstable();
        // the stretches with an open lot, and the fills that open one
        let mut held: Vec<(i64, i64)> = Vec::new();
        let mut firsts: Vec<(i64, usize)> = Vec::new();
        for &(t_in, t_out, rung) in &c.lots {
            match held.last_mut() {
                Some(h) if t_in < h.1 => h.1 = h.1.max(t_out),
                _ => {
                    firsts.push((t_in, rung));
                    held.push((t_in, t_out));
                }
            }
        }
        let mut j = 0;
        c.rest.retain(|&s| {
            let ms = s * 1000;
            while held.get(j).is_some_and(|h| h.1 <= ms) {
                j += 1;
            }
            !held.get(j).is_some_and(|h| h.0 < ms)
        });
        let rest = &c.rest;
        self.first
            .extend(firsts.into_iter().map(|(t_in, rung)| FirstLot {
                coin,
                t_in,
                rung,
                own: rest.binary_search(&t_in.div_euclid(1000)).is_ok(),
            }));
        self.rest.append(&mut c.rest);
    }

    /// The lines of the three files for one (cell, phase).
    pub fn write(
        &mut self,
        id: u32,
        phase: i64,
        syms: &[String],
        keep: &mut String,
        peaks: &mut String,
        first: &mut String,
    ) {
        KeepRow::write(keep, id, phase, &mut self.rows, syms);
        self.msgs.sort_unstable_by_key(|m| m.sec);
        for model in ["ladder", "one"] {
            let mut v: Vec<(i64, u64)> = Vec::new();
            for m in &self.msgs {
                let c = u64::from(if model == "one" { m.one } else { m.ladder });
                match v.last_mut() {
                    Some(x) if x.0 == m.sec => x.1 += c,
                    _ => v.push((m.sec, c)),
                }
            }
            let (p10, s10) = peak(&v, 10);
            let (p60, s60) = peak(&v, 60);
            let total: u64 = v.iter().map(|x| x.1).sum();
            let _ = writeln!(
                peaks,
                "{id}\t{phase}\t{model}\t{p10}\t{s10}\t{p60}\t{s60}\t{total}"
            );
        }
        self.rest.sort_unstable();
        self.first.sort_unstable_by_key(|f| (f.t_in, f.coin));
        for f in &self.first {
            let s = f.t_in.div_euclid(1000);
            let at = self.rest.partition_point(|&x| x < s);
            let n = self
                .rest
                .get(at..)
                .map_or(0, |v| v.partition_point(|&x| x <= s));
            let sym = syms.get(usize::from(f.coin)).map_or("?", String::as_str);
            let _ = writeln!(
                first,
                "{id}\t{phase}\t{sym}\t{}\t{}\t{}",
                f.t_in,
                f.rung,
                n.saturating_sub(usize::from(f.own))
            );
        }
    }
}
