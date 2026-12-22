//! The first fill of one rung of the ladder (`wick_h9_kernel.next_entry_b` in mode 0, the resting maker at the level; `wick_r2_kernel.next_entry_r2` is the same function with the depth gate `dmaxv`, 0 = off, which the two live bases do not use; the R2 grid does).
//!
//! The rung of second `s` sits `d` units beyond the running extreme (`lbase`, `lunit` of family V): `L = floor(raw / tick + 1e-9) tick` for a buy (ceil for a sell). A second is skipped whole when it is not armed, when the rung is
//! shallower than the coin's floor from the live centre, when the last print before the second is already through the level, or when no print of the second reaches it. The first print `i` at or beyond the level (through it by
//! more than half a tick) is the fill. The order is live `lat` ms after the decision second.

use super::drops::Drops;
use super::filter::{ceil_f, floor_f, tick_round, STEP};

/// Where a rung scan puts the seconds it refuses (`drops.rs`): `()` counts nothing and costs nothing (the scan is compiled without the adds), `Drops` counts them.
pub trait RungCnt {
    fn unit(&mut self);
    fn floor(&mut self);
    fn depth(&mut self);
    fn thru(&mut self);
    fn touch(&mut self);
    fn far(&mut self);
    fn none(&mut self);
}

impl RungCnt for () {
    #[inline]
    fn unit(&mut self) {}
    #[inline]
    fn floor(&mut self) {}
    #[inline]
    fn depth(&mut self) {}
    #[inline]
    fn thru(&mut self) {}
    #[inline]
    fn touch(&mut self) {}
    #[inline]
    fn far(&mut self) {}
    #[inline]
    fn none(&mut self) {}
}

impl RungCnt for Drops {
    #[inline]
    fn unit(&mut self) {
        self.rs_unit += 1;
    }
    #[inline]
    fn floor(&mut self) {
        self.rs_floor += 1;
    }
    #[inline]
    fn depth(&mut self) {
        self.rs_depth += 1;
    }
    #[inline]
    fn thru(&mut self) {
        self.rs_thru += 1;
    }
    #[inline]
    fn touch(&mut self) {
        self.rs_touch += 1;
    }
    #[inline]
    fn far(&mut self) {
        self.rs_far += 1;
    }
    #[inline]
    fn none(&mut self) {
        self.rs_none += 1;
    }
}

/// The refusals of one rung scan as numbers (`RungCnt` that keeps them instead of adding them to a `Drops`): a scan served from a memo adds them back, so the counters are those of the scan walked (TK-1125 engine speed-up, `engine::EntryMemo`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RungDelta {
    pub unit: u64,
    pub floor: u64,
    pub depth: u64,
    pub thru: u64,
    pub touch: u64,
    pub far: u64,
    pub none: u64,
}

impl RungCnt for RungDelta {
    #[inline]
    fn unit(&mut self) {
        self.unit += 1;
    }
    #[inline]
    fn floor(&mut self) {
        self.floor += 1;
    }
    #[inline]
    fn depth(&mut self) {
        self.depth += 1;
    }
    #[inline]
    fn thru(&mut self) {
        self.thru += 1;
    }
    #[inline]
    fn touch(&mut self) {
        self.touch += 1;
    }
    #[inline]
    fn far(&mut self) {
        self.far += 1;
    }
    #[inline]
    fn none(&mut self) {
        self.none += 1;
    }
}

impl Drops {
    /// Add the refusals of one rung scan (`RungDelta`): the same adds `RungCnt for Drops` makes one at a time.
    #[inline]
    pub fn add_rung(&mut self, d: &RungDelta) {
        self.rs_unit += d.unit;
        self.rs_floor += d.floor;
        self.rs_depth += d.depth;
        self.rs_thru += d.thru;
        self.rs_touch += d.touch;
        self.rs_far += d.far;
        self.rs_none += d.none;
    }
}

/// The per-window arrays and numbers the scan reads.
pub struct Scan<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
    pub w0: i64,
    pub lat: i64,
    pub tick: f64,
    /// `y`: the last print before each second; `c`: the live centre; `sg`: the live sigma
    pub gy: &'a [f64],
    pub gc: &'a [f64],
    /// the centre the EXIT order is re-pegged to (`walk_centre`): the live centre `gc` unless the retune's K2 gives the exit its own gain (`filter::centre_tau`)
    pub gx: &'a [f64],
    pub gs: &'a [f64],
    /// per side (0 buy, 1 sell): the base and the unit of the rung
    pub lbase: [&'a [f64]; 2],
    pub lunit: [&'a [f64]; 2],
    /// the coin's own floor in sigma (0 = none); with a floor in % of the price the caller passes `gs` = `pct / 100 * centre` and `dfloor` = 1
    pub dfloor: f64,
    /// the depth gate of R2: a rung farther than `dmaxv` units from the live centre is not placed (0 = off)
    pub dmaxv: f64,
    /// TK-1125 run K, the impulse-extreme stop `ihs`: the distance of the stop from the extreme the rung is measured from (`lbase`), as a fraction of that extreme's price (0 = off). A rung whose level lies at or beyond its own stop is not placed
    /// (the plain scan skips the second and counts it in `rs_depth`); the candidate-list scan does not know the gate, so with `ihs > 0` `next_entry_cands` is `next_entry`.
    pub ihs: f64,
    pub act: &'a [bool],
    /// `nact[s]` = the first armed second `>= s` (`act.len()` when none): an unarmed run of seconds is crossed in one step (`next_armed`)
    pub nact: &'a [u32],
    pub send: &'a [usize],
    pub smin: &'a [f64],
    pub smax: &'a [f64],
    /// the candidate seconds of the rungs (`build_cands`), shared by the passes of one W and floor; `None` = every scan walks the seconds itself (`next_entry`)
    pub cands: Option<&'a Cands>,
    /// TK-1125 fill cap (`fillcap`): the window's prints with their $ and aggressor side, and the cap; `None` = the stored fills (a print of either side fills a resting order or a taker exit, every fill is a whole lot)
    pub fill: Option<super::fillcap::FillView<'a>>,
    /// TK-1125 state exit keys (`mq` / `zq`): the $ and the buyer-was-maker flag of every print of `t`; read by the signal exit only, `None` otherwise (`fill` stays what turns the fill rules on)
    pub flow: Option<(&'a [f64], &'a [bool])>,
}

/// `res` of the Python: the entry print, the level (= the entry price of a resting maker), the centre and the sigma of the decision second, the target and the unit; `base` = the extreme the level was measured from (`lbase` of the
/// decision second: the running low of a buy, the running high of a sell), which the impulse-extreme stop reads.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub i: usize,
    pub price: f64,
    pub centre: f64,
    pub target: f64,
    pub sigma: f64,
    pub unit: f64,
    pub base: f64,
}

/// One second of one rung where a fill is possible whatever the arming mask and the depth gate of the pass: the rung is placed (the unit and the base are numbers, the coin's floor is met), the last print before the second is
/// beyond the level and a print of the second reaches it. `i` = the first print of the second through the level by more than half a tick (the fill), `l` = the level, `dep` = `sd * (centre - l)` (the depth gate reads it), `un` = the unit.
#[derive(Clone, Copy, Debug)]
pub struct Cand {
    pub s: usize,
    pub i: usize,
    pub l: f64,
    pub dep: f64,
    pub un: f64,
}

/// The candidate seconds of every rung of both sides, for the scans over the prints `lo..hi` (`build_cands`); `lists[sdi][rung]` is in the order of the second.
pub struct Cands {
    lo: usize,
    hi: usize,
    /// the first print of the grid (`t >= w0 + lat`): the start of second 0
    first: usize,
    lists: [Vec<Vec<Cand>>; 2],
}

/// `nact` of the scan: for every second the index of the first armed second at or after it, `act.len()` when there is none.
pub fn next_armed(act: &[bool]) -> Vec<u32> {
    let n = u32::try_from(act.len()).unwrap_or(u32::MAX);
    let mut out = vec![n; act.len()];
    let mut cur = n;
    let mut idx = n;
    for (&armed, o) in act.iter().zip(out.iter_mut()).rev() {
        idx = idx.saturating_sub(1);
        if armed {
            cur = idx;
        }
        *o = cur;
    }
    out
}

/// The second of the grid a print belongs to for the decision: `(t - lat - w0) // STEP` (floor; negative = before the grid).
#[inline]
pub fn sec_of(t: i64, lat: i64, w0: i64) -> i64 {
    (t - lat - w0).div_euclid(STEP)
}

impl Scan<'_> {
    /// True when every per-second array has one value per second of the grid (`gc.len()`): the scan reads them at the same index, and a window that fails this is refused where the scan is built.
    pub fn lens_match(&self) -> bool {
        let n = self.gc.len();
        [
            self.gx.len(),
            self.gy.len(),
            self.gs.len(),
            self.act.len(),
            self.nact.len(),
            self.send.len(),
            self.smin.len(),
            self.smax.len(),
            self.lbase[0].len(),
            self.lbase[1].len(),
            self.lunit[0].len(),
            self.lunit[1].len(),
        ]
        .iter()
        .all(|&l| l == n)
    }

    /// The first fill of the rung (side `sdi` / `sd`, multiple `d`) scanning the prints from `i` to `i1` (exclusive); `None` when there is none (and, for a scan whose arrays do not match, `lens_match`, nothing is found).
    pub fn next_entry(&self, i: usize, i1: usize, sdi: usize, sd: f64, d: f64) -> Option<Entry> {
        self.next_entry_cnt(i, i1, sdi, sd, d, &mut ())
    }

    /// `next_entry` that counts the rung-seconds it refuses in `c` (`rs_unit`, `rs_floor`, `rs_depth`, `rs_thru`, `rs_touch`, `rs_far`) and the visits that pass every gate and find no print through the level (`rs_none`; `drops.rs`): one integer add on each branch that already skips the second, the
    /// decisions are those of `next_entry` and nothing else is read. A second is counted once per scan (the print loop re-reads a second only after it passed every gate, where nothing is counted).
    pub fn next_entry_cnt<C: RungCnt>(
        &self,
        mut i: usize,
        i1: usize,
        sdi: usize,
        sd: f64,
        d: f64,
        c: &mut C,
    ) -> Option<Entry> {
        let n_s = i64::try_from(self.gc.len()).unwrap_or(i64::MAX);
        let half = 0.5 * self.tick;
        let tick = self.tick;
        let lunit = *self.lunit.get(sdi)?;
        let lbase = *self.lbase.get(sdi)?;
        // the second that passed every gate and whose prints are being read (`usize::MAX`: none); it is closed, and counted as a visit without an entry, when the scan moves to another second or ends
        let mut open = usize::MAX;
        while i < i1 {
            let s = sec_of(*self.t.get(i)?, self.lat, self.w0);
            if s < 0 || s >= n_s {
                i += 1;
                continue;
            }
            let s = usize::try_from(s).ok()?;
            if open != usize::MAX && open != s {
                c.none();
                open = usize::MAX;
            }
            let nxt = *self.send.get(s)?;
            if !*self.act.get(s)? {
                // the prints of the unarmed seconds up to the next armed second are skipped by the Python print by print, second by second: the first print of that second is the same one
                let s2 = *self.nact.get(s)? as usize;
                if s2 >= self.act.len() {
                    return None;
                }
                i = *self.send.get(s2.checked_sub(1)?)?;
                continue;
            }
            let cc = *self.gc.get(s)?;
            let un = *lunit.get(s)?;
            let bs = *lbase.get(s)?;
            let ss = *self.gs.get(s)?;
            if un.is_nan() || bs.is_nan() || ss.is_nan() || un <= 0.0 {
                c.unit();
                i = nxt;
                continue;
            }
            let raw = bs - sd * d * un;
            let l = if sd > 0.0 {
                floor_f(raw / tick + 1e-9) * tick
            } else {
                ceil_f(raw / tick - 1e-9) * tick
            };
            if self.dfloor > 0.0 && sd * (cc - l) < self.dfloor * ss {
                c.floor();
                i = nxt;
                continue;
            }
            if self.dmaxv > 0.0 && sd * (cc - l) > self.dmaxv * un {
                c.depth();
                i = nxt;
                continue;
            }
            // the impulse-extreme stop (run K): the rung sits as far from the extreme as its own stop or farther, so a fill would be stopped out at once; the rung is not placed this second (counted with the depth refusals)
            if self.ihs > 0.0 && sd * (bs - l) >= self.ihs * bs {
                c.depth();
                i = nxt;
                continue;
            }
            if sd * (*self.gy.get(s)? - l) <= half {
                c.thru();
                i = nxt;
                continue;
            }
            // no print of the second is through the level by more than half a tick: a touch (the extreme print within half a tick of the level) or a second that does not reach it
            if sd > 0.0 {
                let lo = *self.smin.get(s)?;
                if lo >= l - half {
                    if lo <= l + half {
                        c.touch();
                    } else {
                        c.far();
                    }
                    i = nxt;
                    continue;
                }
            } else {
                let hi = *self.smax.get(s)?;
                if hi <= l + half {
                    if hi >= l - half {
                        c.touch();
                    } else {
                        c.far();
                    }
                    i = nxt;
                    continue;
                }
            }
            open = s;
            let diff = sd * (l - *self.p.get(i)?);
            if diff > half {
                let tgt = tick_round(l + 1.0 * (cc - l), sd, tick);
                return Some(Entry {
                    i,
                    price: l,
                    centre: cc,
                    target: tgt,
                    sigma: ss,
                    unit: un,
                    base: bs,
                });
            }
            i += 1;
        }
        if open != usize::MAX {
            c.none();
        }
        None
    }

    /// The first fills of SEVERAL rungs of one side (multiples `ds`) scanning from the same print `i` to `i1`: one pass over the seconds in which every live rung is tested by the expressions of `next_entry_cnt`, so the loads of a second
    /// (the print, the arming, the centre, the unit, the base, the sigma, the last print, the extremes) and the jumps over the unarmed seconds are paid once for all the rungs (TK-1125 engine speed-up 3: 98 % of the loop
    /// iterations of a retune pass are first scans of the rungs). `out[k]` is what `next_entry_cnt(i, i1, sdi, sd, ds[k], &mut RungDelta)` returns and the counters it leaves, bit for bit. The visited seconds are those of the
    /// single-rung scan (the seconds that hold a print, from print `i`); a second a rung passes is walked print by print for the first print through its level, and a second without a fill is counted (`none`) at once, where the
    /// single-rung scan counts it when it moves on, which is the same count. `false` (and `out` to be ignored) when the arrays do not match, or `i1` is beyond the tape: the caller scans rung by rung.
    #[allow(clippy::too_many_arguments)]
    pub fn first_entries(
        &self,
        mut i: usize,
        i1: usize,
        sdi: usize,
        sd: f64,
        ds: &[f64],
        out: &mut Vec<(Option<Entry>, RungDelta)>,
        live: &mut Vec<usize>,
    ) -> bool {
        out.clear();
        out.resize(ds.len(), (None, RungDelta::default()));
        if !self.lens_match() || i1 > self.t.len() || i1 > self.p.len() {
            return false;
        }
        let (Some(&lunit), Some(&lbase)) = (self.lunit.get(sdi), self.lbase.get(sdi)) else {
            return false;
        };
        let n_s = i64::try_from(self.gc.len()).unwrap_or(i64::MAX);
        let half = 0.5 * self.tick;
        let tick = self.tick;
        live.clear();
        live.extend(0..ds.len());
        while i < i1 && !live.is_empty() {
            let Some(&ti) = self.t.get(i) else {
                return false;
            };
            let s = sec_of(ti, self.lat, self.w0);
            if s < 0 || s >= n_s {
                i += 1;
                continue;
            }
            let Ok(s) = usize::try_from(s) else {
                return false;
            };
            let (Some(&nxt), Some(&armed)) = (self.send.get(s), self.act.get(s)) else {
                return false;
            };
            if !armed {
                let Some(&s2) = self.nact.get(s) else {
                    return false;
                };
                let s2 = s2 as usize;
                if s2 >= self.act.len() {
                    break;
                }
                let Some(&to) = s2.checked_sub(1).and_then(|k| self.send.get(k)) else {
                    return false;
                };
                i = to;
                continue;
            }
            let (Some(&cc), Some(&un), Some(&bs), Some(&ss)) =
                (self.gc.get(s), lunit.get(s), lbase.get(s), self.gs.get(s))
            else {
                return false;
            };
            if un.is_nan() || bs.is_nan() || ss.is_nan() || un <= 0.0 {
                for &j in live.iter() {
                    if let Some(o) = out.get_mut(j) {
                        o.1.unit += 1;
                    }
                }
                i = nxt;
                continue;
            }
            let (Some(&gy), Some(&lo), Some(&hi)) =
                (self.gy.get(s), self.smin.get(s), self.smax.get(s))
            else {
                return false;
            };
            let end = nxt.min(i1);
            let mut k = 0;
            while k < live.len() {
                let Some(&j) = live.get(k) else {
                    return false;
                };
                let (Some(&d), Some(o)) = (ds.get(j), out.get_mut(j)) else {
                    return false;
                };
                let raw = bs - sd * d * un;
                let l = if sd > 0.0 {
                    floor_f(raw / tick + 1e-9) * tick
                } else {
                    ceil_f(raw / tick - 1e-9) * tick
                };
                let dl = &mut o.1;
                if self.dfloor > 0.0 && sd * (cc - l) < self.dfloor * ss {
                    dl.floor += 1;
                    k += 1;
                    continue;
                }
                if self.dmaxv > 0.0 && sd * (cc - l) > self.dmaxv * un {
                    dl.depth += 1;
                    k += 1;
                    continue;
                }
                if self.ihs > 0.0 && sd * (bs - l) >= self.ihs * bs {
                    dl.depth += 1;
                    k += 1;
                    continue;
                }
                if sd * (gy - l) <= half {
                    dl.thru += 1;
                    k += 1;
                    continue;
                }
                if sd > 0.0 {
                    if lo >= l - half {
                        if lo <= l + half {
                            dl.touch += 1;
                        } else {
                            dl.far += 1;
                        }
                        k += 1;
                        continue;
                    }
                } else if hi <= l + half {
                    if hi >= l - half {
                        dl.touch += 1;
                    } else {
                        dl.far += 1;
                    }
                    k += 1;
                    continue;
                }
                // the rung is placed this second: the first print from `i` to the end of the second through the level by more than half a tick is the fill
                let mut fill = None;
                for x in i..end {
                    let Some(&px) = self.p.get(x) else {
                        return false;
                    };
                    if sd * (l - px) > half {
                        fill = Some(x);
                        break;
                    }
                }
                match fill {
                    Some(x) => {
                        o.0 = Some(Entry {
                            i: x,
                            price: l,
                            centre: cc,
                            target: tick_round(l + 1.0 * (cc - l), sd, tick),
                            sigma: ss,
                            unit: un,
                            base: bs,
                        });
                        live.swap_remove(k);
                    }
                    None => {
                        dl.none += 1;
                        k += 1;
                    }
                }
            }
            i = nxt;
        }
        true
    }

    /// The index of the first print of second `s` (`second_arrays`: the prints before the grid, `t < w0 + lat`, belong to no second).
    fn sec_start(&self, s: usize, first_in_grid: usize) -> Option<usize> {
        match s.checked_sub(1) {
            Some(prev) => self.send.get(prev).copied(),
            None => Some(first_in_grid),
        }
    }

    /// The candidate seconds of the rungs `lad` of both sides over the prints `i0..i1`, among the seconds `armed` (ascending: the arming mask of the phase, which holds the mask of every pass of the phase). Per second the tests are those of `next_entry` except
    /// the arming mask of the pass and the depth gate (`dmaxv`), which the scan of a pass applies at the candidate; `act`, `nact` and `dmaxv` of `self` are not read.
    pub fn build_cands(&self, armed: &[usize], i0: usize, i1: usize, lad: &[f64]) -> Cands {
        let mut lists: [Vec<Vec<Cand>>; 2] = [
            lad.iter().map(|_| Vec::new()).collect(),
            lad.iter().map(|_| Vec::new()).collect(),
        ];
        let n_s = self.gc.len();
        let half = 0.5 * self.tick;
        let tick = self.tick;
        let first_in_grid = self.t.partition_point(|&x| x < self.w0 + self.lat);
        let asc = lad.iter().zip(lad.iter().skip(1)).all(|(a, b)| a <= b);
        let s_lo = match self.t.get(i0) {
            Some(&t0) => usize::try_from(sec_of(t0, self.lat, self.w0)).unwrap_or(0),
            None => {
                return Cands {
                    lo: i0,
                    hi: i1,
                    first: first_in_grid,
                    lists,
                }
            }
        };
        let from = armed.partition_point(|&s| s < s_lo);
        for &s in armed.get(from..).unwrap_or(&[]) {
            let (Some(start), Some(&end)) = (self.sec_start(s, first_in_grid), self.send.get(s))
            else {
                continue;
            };
            if start >= i1 || s >= n_s {
                break;
            }
            if start >= end {
                continue;
            }
            let (Some(&cc), Some(&ss), Some(&gy), Some(&smin), Some(&smax)) = (
                self.gc.get(s),
                self.gs.get(s),
                self.gy.get(s),
                self.smin.get(s),
                self.smax.get(s),
            ) else {
                continue;
            };
            for (sdi, side) in lists.iter_mut().enumerate() {
                let sd = if sdi == 0 { 1.0 } else { -1.0 };
                let (Some(&un), Some(&bs)) = (
                    self.lunit.get(sdi).and_then(|a| a.get(s)),
                    self.lbase.get(sdi).and_then(|a| a.get(s)),
                ) else {
                    continue;
                };
                if un.is_nan() || bs.is_nan() || ss.is_nan() || un <= 0.0 {
                    continue;
                }
                // the levels move one way with the multiple, so a rung the second does not reach stops the deeper ones too (not with a NaN or an infinite number in the way)
                let mono = asc
                    && un.is_finite()
                    && bs.is_finite()
                    && self.tick.is_finite()
                    && self.tick > 0.0;
                for (&d, list) in lad.iter().zip(side.iter_mut()) {
                    let raw = bs - sd * d * un;
                    let l = if sd > 0.0 {
                        floor_f(raw / tick + 1e-9) * tick
                    } else {
                        ceil_f(raw / tick - 1e-9) * tick
                    };
                    let unreached = if sd > 0.0 {
                        smin >= l - half
                    } else {
                        smax <= l + half
                    };
                    if unreached {
                        if mono {
                            break;
                        }
                        continue;
                    }
                    let dep = sd * (cc - l);
                    if self.dfloor > 0.0 && dep < self.dfloor * ss {
                        continue;
                    }
                    if sd * (gy - l) <= half {
                        continue;
                    }
                    let Some(hit) = (start..end)
                        .find(|&j| self.p.get(j).is_some_and(|&pj| sd * (l - pj) > half))
                    else {
                        continue;
                    };
                    list.push(Cand {
                        s,
                        i: hit,
                        l,
                        dep,
                        un,
                    });
                }
            }
        }
        Cands {
            lo: i0,
            hi: i1,
            first: first_in_grid,
            lists,
        }
    }

    /// `next_entry` with the candidate seconds of the rung `rung` (`build_cands` over the same `i1` and a start `i0 <= i`): the same fill, found without walking the armed seconds that cannot fill. The second `i` lies in (when `i` is not its first print)
    /// is scanned by `next_entry` itself, the rest by the candidates of the seconds after it, which the arming mask and the depth gate of this scan filter. A scan the candidates do not cover is `next_entry`.
    pub fn next_entry_cands(
        &self,
        cd: &Cands,
        i: usize,
        i1: usize,
        sdi: usize,
        rung: usize,
        sd: f64,
        d: f64,
    ) -> Option<Entry> {
        let Some(list) = cd.lists.get(sdi).and_then(|l| l.get(rung)) else {
            return self.next_entry(i, i1, sdi, sd, d);
        };
        if self.ihs > 0.0 {
            return self.next_entry(i, i1, sdi, sd, d);
        }
        if i < cd.lo || i1 != cd.hi {
            return self.next_entry(i, i1, sdi, sd, d);
        }
        let n_s = i64::try_from(self.gc.len()).unwrap_or(i64::MAX);
        let mut i = i;
        // the prints before the grid belong to no second
        while i < i1 && sec_of(*self.t.get(i)?, self.lat, self.w0) < 0 {
            i += 1;
        }
        if i >= i1 {
            return None;
        }
        let s = sec_of(*self.t.get(i)?, self.lat, self.w0);
        if s >= n_s {
            return None;
        }
        let s = usize::try_from(s).ok()?;
        let mut s_next = s;
        if i > self.sec_start(s, cd.first)? {
            // the rest of a second entered after its first print: the scan of the second alone
            let end = *self.send.get(s)?;
            if let Some(e) = self.next_entry(i, end.min(i1), sdi, sd, d) {
                return Some(e);
            }
            s_next = s + 1;
        }
        for c in list.get(list.partition_point(|c| c.s < s_next)..)? {
            if !*self.act.get(c.s)? {
                continue;
            }
            if self.dmaxv > 0.0 && c.dep > self.dmaxv * c.un {
                continue;
            }
            if c.i >= i1 {
                return None;
            }
            let cc = *self.gc.get(c.s)?;
            return Some(Entry {
                i: c.i,
                price: c.l,
                centre: cc,
                target: tick_round(c.l + 1.0 * (cc - c.l), sd, self.tick),
                sigma: *self.gs.get(c.s)?,
                unit: c.un,
                base: *self.lbase.get(sdi)?.get(c.s)?,
            });
        }
        None
    }

    /// The scan of a pass: the candidates when the scan carries them, else `next_entry`.
    pub fn entry(
        &self,
        i: usize,
        i1: usize,
        sdi: usize,
        rung: usize,
        sd: f64,
        d: f64,
    ) -> Option<Entry> {
        self.entry_cnt(i, i1, sdi, rung, sd, d, &mut ())
    }

    /// `entry` that counts the refused rung-seconds of the plain scan in `c` (the candidate-list scan counts nothing).
    pub fn entry_cnt<C: RungCnt>(
        &self,
        i: usize,
        i1: usize,
        sdi: usize,
        rung: usize,
        sd: f64,
        d: f64,
        c: &mut C,
    ) -> Option<Entry> {
        match self.cands {
            Some(cd) => self.next_entry_cands(cd, i, i1, sdi, rung, sd, d),
            None => self.next_entry_cnt(i, i1, sdi, sd, d, c),
        }
    }
}
