//! TK-1125 gap row 14 (prereg `kb/task/TK-1125/latency-msgs-prereg.md` § 6, H2): the ORDER MESSAGES of the entry engine's ladder and of the base exit, per second.
//! Owner: «лимиток сколько угодно много» (the limit orders: as many as we like) against the exchange's limit; «всё в раст» (В-339).
//!
//! The entry engine does not run a clock per rung: it jumps from fill to fill (`scan::next_entry`). The trace reads its own decisions (`engine::gen_traced` records one `Seg` per scan of a rung: from where the scan started to the
//! entry print, and how it ended) and replays the SECONDS of each scan with the same per-second conditions `next_entry` tests: a rung has a wanted order at second `s` when the second is armed, the unit, the base and the sigma are
//! finite and the unit positive, the rung is not shallower than the coin's floor from the live centre, the depth gate (off for the two bases) and the last print before the second is not through the level. The conditions that only say
//! whether a print of the second can fill (`smin` / `smax`) are NOT part of «wanted»: an order rests whether or not the price reaches it.
//!
//! Messages (A9 definitions, so the numbers compare with its 1 373): `E-place` = a wanted order where there was none (or a new scan after a refused fill), `E-amend` = wanted at s − 1 and s at another tick-rounded level (one
//! Modify Order), `E-cancel` = live at s − 1, not wanted (or not the holder of its price) at s, not consumed by a fill; a rung that fills sends nothing more. One order per price per coin and side (В-335): of several rungs at the
//! same level in one second only the lowest rung index holds the order, the others send nothing. A fill refused by the target guard or the one-price rule is read as a cancel at the next second followed by a new scan (a place); a fill
//! dropped by R0's gate or the cap is a cancel at the next second (the order is withdrawn where the strategy refuses the fill). The exit: `X-place` at the fill's decision second, `X-amend` at every later second at which the
//! tick-rounded centre target changes (the walker's own formula), none at the exit (it fills: `X-fill`); a taker exit (`how` 1) is an `X-cancel` + an `X-place` at its second; `how` 3 (end of the tape) sends nothing.
//! `E-fill` / `X-fill` count the filled orders (for the order-count and unfilled-ratio columns). Messages are booked to the decision second `w0 + s * 1000` (absolute ms).

use super::engine::{Fill, Seg, SegEnd};
use super::filter::{ceil_f, floor_f, tick_round, STEP};
use super::scan::{sec_of, Scan};
use super::walk::HOW_STOP;
use std::collections::HashMap;

pub const E_PLACE: usize = 0;
pub const E_AMEND: usize = 1;
pub const E_CANCEL: usize = 2;
pub const X_PLACE: usize = 3;
pub const X_AMEND: usize = 4;
pub const X_CANCEL: usize = 5;
pub const E_FILL: usize = 6;
pub const X_FILL: usize = 7;
/// the classes of one second's messages
pub const NC: usize = 8;
pub type Counts = [u32; NC];

/// The messages of one decision second, absolute ms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MsgEv {
    pub ms: i64,
    pub c: Counts,
}

/// What the replay saw besides the messages (printed: a mismatch is a model fault, not a result).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceStats {
    pub segs: u64,
    /// the scans that end in an entry print whose second this replay does NOT call wanted (must be 0)
    pub entry_second_unwanted: u64,
    /// rung-seconds that sent nothing because a lower rung held the same price
    pub same_price_merged: u64,
    pub fills: u64,
    pub exits_maker: u64,
    pub exits_taker: u64,
    pub exits_end_of_tape: u64,
}

impl TraceStats {
    pub fn add(&mut self, o: &TraceStats) {
        self.segs += o.segs;
        self.entry_second_unwanted += o.entry_second_unwanted;
        self.same_price_merged += o.same_price_merged;
        self.fills += o.fills;
        self.exits_maker += o.exits_maker;
        self.exits_taker += o.exits_taker;
        self.exits_end_of_tape += o.exits_end_of_tape;
    }
}

/// The order of the rung `d` (side `sdi`, `sd` = +1 buy / −1 sell) wanted at second `s`: its level, or `None` (`scan::next_entry`'s tests but the reach of the second's prints).
pub(crate) fn wanted(sc: &Scan, sdi: usize, sd: f64, d: f64, s: usize) -> Option<f64> {
    if !*sc.act.get(s)? {
        return None;
    }
    let un = *sc.lunit.get(sdi)?.get(s)?;
    let bs = *sc.lbase.get(sdi)?.get(s)?;
    let ss = *sc.gs.get(s)?;
    if un.is_nan() || bs.is_nan() || ss.is_nan() || un <= 0.0 {
        return None;
    }
    let cc = *sc.gc.get(s)?;
    let tick = sc.tick;
    let half = 0.5 * tick;
    let raw = bs - sd * d * un;
    let l = if sd > 0.0 {
        floor_f(raw / tick + 1e-9) * tick
    } else {
        ceil_f(raw / tick - 1e-9) * tick
    };
    if sc.dfloor > 0.0 && sd * (cc - l) < sc.dfloor * ss {
        return None;
    }
    if sc.dmaxv > 0.0 && sd * (cc - l) > sc.dmaxv * un {
        return None;
    }
    if sc.ihs > 0.0 && sd * (bs - l) >= sc.ihs * bs {
        return None;
    }
    if sd * (*sc.gy.get(s)? - l) <= half {
        return None;
    }
    Some(l)
}

/// One rung's state in one second: the scan it belongs to (0 = no order) and the level.
type RungSec = (u32, f64);

fn add_at(cnt: &mut [Counts], off: usize, class: usize) {
    if let Some(c) = cnt.get_mut(off).and_then(|c| c.get_mut(class)) {
        *c = c.saturating_add(1);
    }
}

/// The order messages of one window and configuration: the scans `segs` of `engine::gen_traced` and the accepted `fills`, appended to `ev` by second (ascending). `lad` = the multiples of the ladder, `i1` the end of the window's prints.
pub fn window_msgs(
    sc: &Scan,
    lad: &[f64],
    segs: &[Seg],
    fills: &[Fill],
    i1: usize,
    ev: &mut Vec<MsgEv>,
) -> TraceStats {
    let mut st = TraceStats::default();
    let ns = sc.gc.len();
    let Some(ns_last) = ns.checked_sub(1) else {
        return st;
    };
    let nr = lad.len();
    // the second range of every scan: [s0, s1], inclusive
    struct Span {
        seg: Seg,
        id: u32,
        s0: usize,
        s1: usize,
    }
    let sec = |i: usize| -> Option<usize> {
        let t = *sc.t.get(i)?;
        Some(
            usize::try_from(sec_of(t, sc.lat, sc.w0).max(0))
                .ok()?
                .min(ns_last),
        )
    };
    let mut spans: Vec<Span> = Vec::with_capacity(segs.len());
    for (k, sg) in segs.iter().enumerate() {
        let to = sg.to.min(i1);
        let (Some(s0), Some(s1)) = (
            sec(sg.from),
            if sg.end == SegEnd::Open {
                to.checked_sub(1).and_then(sec)
            } else {
                sec(sg.to)
            },
        ) else {
            continue;
        };
        if s1 < s0 || sg.rung >= nr || sg.sdi > 1 {
            continue;
        }
        let Ok(id) = u32::try_from(k + 1) else {
            continue;
        };
        spans.push(Span {
            seg: *sg,
            id,
            s0,
            s1,
        });
    }
    st.segs = u64::try_from(spans.len()).unwrap_or(u64::MAX);
    // the exits: the second of the fill and of the exit
    let exit_secs: Vec<(usize, usize)> = fills
        .iter()
        .map(|f| {
            let sf = usize::try_from(f.sec.max(0)).unwrap_or(0).min(ns_last);
            let so = usize::try_from(sec_of(f.t_out, sc.lat, sc.w0).max(0))
                .unwrap_or(0)
                .clamp(sf, ns_last);
            (sf, so)
        })
        .collect();
    let mut lo = usize::MAX;
    let mut hi = 0usize;
    for sp in &spans {
        lo = lo.min(sp.s0);
        hi = hi.max(sp.s1 + 1);
    }
    for &(sf, so) in &exit_secs {
        lo = lo.min(sf);
        hi = hi.max(so);
    }
    if lo == usize::MAX {
        return st;
    }
    let width = hi - lo + 2;
    // the ladder's state per (side, rung, second)
    let mut lv: Vec<Vec<RungSec>> = (0..2 * nr).map(|_| vec![(0u32, f64::NAN); width]).collect();
    let mut consumed: Vec<Vec<usize>> = (0..2 * nr).map(|_| Vec::new()).collect();
    for sp in &spans {
        let sdi = sp.seg.sdi;
        let sd = if sdi == 0 { 1.0 } else { -1.0 };
        let d = lad.get(sp.seg.rung).copied().unwrap_or(f64::NAN);
        let slot = sdi * nr + sp.seg.rung;
        for s in sp.s0..=sp.s1 {
            let w = wanted(sc, sdi, sd, d, s);
            if s == sp.s1 && sp.seg.end != SegEnd::Open && w.is_none() {
                st.entry_second_unwanted += 1;
            }
            if let (Some(l), Some(cell)) = (w, lv.get_mut(slot).and_then(|v| v.get_mut(s - lo))) {
                *cell = (sp.id, l);
            }
        }
        if matches!(sp.seg.end, SegEnd::Fill | SegEnd::NoExit) {
            if let Some(v) = consumed.get_mut(slot) {
                v.push(sp.s1 + 1 - lo);
            }
        }
    }
    // one order per price: of the rungs of a side at the same level in one second the lowest holds it
    let half = 0.5 * sc.tick;
    for sdi in 0..2usize {
        for off in 0..width {
            let mut held: Vec<f64> = Vec::new();
            for r in 0..nr {
                let Some(cell) = lv.get_mut(sdi * nr + r).and_then(|v| v.get_mut(off)) else {
                    continue;
                };
                if cell.0 == 0 {
                    continue;
                }
                if held.iter().any(|&l| (l - cell.1).abs() < half) {
                    *cell = (0, f64::NAN);
                    st.same_price_merged += 1;
                } else {
                    held.push(cell.1);
                }
            }
        }
    }
    let mut cnt: Vec<Counts> = vec![[0u32; NC]; width];
    for slot in 0..2 * nr {
        let Some(v) = lv.get(slot) else {
            continue;
        };
        let cons = consumed.get(slot);
        let mut prev: RungSec = (0, f64::NAN);
        for off in 0..width {
            let cur = v.get(off).copied().unwrap_or((0, f64::NAN));
            let live_p = prev.0 != 0;
            let live_c = cur.0 != 0;
            if live_p && (!live_c || cur.0 != prev.0) {
                let eaten = cons.is_some_and(|c| c.contains(&off));
                if !eaten {
                    add_at(&mut cnt, off, E_CANCEL);
                }
            }
            if live_c && (!live_p || cur.0 != prev.0) {
                add_at(&mut cnt, off, E_PLACE);
            } else if live_c && live_p && (cur.1 - prev.1).abs() > 0.0 {
                add_at(&mut cnt, off, E_AMEND);
            }
            prev = cur;
        }
    }
    // the exits
    for (f, &(sf, so)) in fills.iter().zip(&exit_secs) {
        st.fills += 1;
        add_at(&mut cnt, sf - lo, E_FILL);
        add_at(&mut cnt, sf - lo, X_PLACE);
        let mut px = f.target;
        for s in sf + 1..=so {
            let Some(&gk) = sc.gc.get(s) else {
                break;
            };
            let tg = tick_round(f.level + 1.0 * (gk - f.level), f.sd, sc.tick);
            if tg.to_bits() != px.to_bits() {
                add_at(&mut cnt, s - lo, X_AMEND);
                px = tg;
            }
        }
        match f.how {
            0 => {
                add_at(&mut cnt, so - lo, X_FILL);
                st.exits_maker += 1;
            }
            1 | HOW_STOP => {
                add_at(&mut cnt, so - lo, X_CANCEL);
                add_at(&mut cnt, so - lo, X_PLACE);
                st.exits_taker += 1;
            }
            _ => st.exits_end_of_tape += 1,
        }
    }
    for (off, c) in cnt.iter().enumerate() {
        if c.iter().any(|&x| x != 0) {
            let Ok(s) = i64::try_from(lo + off) else {
                continue;
            };
            ev.push(MsgEv {
                ms: sc.w0 + s * STEP,
                c: *c,
            });
        }
    }
    st
}

/// Sort by time and add the events of one second (two windows of one coin can book the same second).
pub fn merge_events(mut v: Vec<MsgEv>) -> Vec<MsgEv> {
    v.sort_by_key(|e| e.ms);
    let mut out: Vec<MsgEv> = Vec::with_capacity(v.len());
    for e in v {
        match out.last_mut() {
            Some(l) if l.ms == e.ms => {
                for (a, b) in l.c.iter_mut().zip(e.c.iter()) {
                    *a = a.saturating_add(*b);
                }
            }
            _ => out.push(e),
        }
    }
    out
}

// ---------------------------------------------------------------- the account level

#[cfg(test)]
#[allow(clippy::indexing_slicing, clippy::float_cmp)]
mod tests {
    use super::*;

    #[test]
    fn two_windows_of_one_coin_in_one_second_are_added() {
        let a = MsgEv {
            ms: 1000,
            c: [1, 0, 0, 0, 0, 0, 0, 0],
        };
        let b = MsgEv {
            ms: 1000,
            c: [2, 1, 0, 0, 0, 0, 0, 0],
        };
        let c = MsgEv {
            ms: 0,
            c: [0, 0, 1, 0, 0, 0, 0, 0],
        };
        let m = merge_events(vec![a, b, c]);
        assert_eq!(m.len(), 2);
        assert_eq!((m[0].ms, m[1].ms), (0, 1000));
        assert_eq!(m[1].c, [3, 1, 0, 0, 0, 0, 0, 0]);
    }

    /// A hand-built window: 8 seconds, one print a second at `s * 1000 + 10` ms, `lat` 4, a buy ladder of one rung (multiple 0.5, unit 2: the level is `bs - 1`), tick 1.
    struct Fx {
        t: Vec<i64>,
        p: Vec<f64>,
        gy: Vec<f64>,
        gc: Vec<f64>,
        gs: Vec<f64>,
        low: Vec<f64>,
        v: Vec<f64>,
        act: Vec<bool>,
        nact: Vec<u32>,
        send: Vec<usize>,
        smin: Vec<f64>,
        smax: Vec<f64>,
    }

    fn fx(bs: &[f64], act: &[bool]) -> Fx {
        let n = bs.len();
        Fx {
            t: (0..n)
                .map(|s| i64::try_from(s).unwrap() * 1000 + 10)
                .collect(),
            p: vec![105.0; n],
            gy: vec![105.0; n],
            gc: vec![101.0, 101.0, 101.0, 101.0, 101.0, 102.0, 102.0, 102.0][..n].to_vec(),
            gs: vec![1.0; n],
            low: bs.to_vec(),
            v: vec![2.0; n],
            act: act.to_vec(),
            nact: vec![0; n],
            send: (1..=n).collect(),
            smin: vec![0.0; n],
            smax: vec![0.0; n],
        }
    }

    fn scan(x: &Fx) -> Scan<'_> {
        Scan {
            t: &x.t,
            p: &x.p,
            w0: 0,
            lat: 4,
            tick: 1.0,
            gy: &x.gy,
            gc: &x.gc,
            gx: &x.gc,
            gs: &x.gs,
            lbase: [&x.low, &x.low],
            lunit: [&x.v, &x.v],
            dfloor: 0.0,
            dmaxv: 0.0,
            ihs: 0.0,
            act: &x.act,
            nact: &x.nact,
            send: &x.send,
            smin: &x.smin,
            smax: &x.smax,
            cands: None,
            fill: None,
            flow: None,
        }
    }

    fn fill(sec: i64, t_out: i64, how: u8) -> Fill {
        Fill {
            rung: 0,
            sd: 1.0,
            ie: 3,
            t_in: 3010,
            p_in: 99.0,
            level: 99.0,
            centre: 101.0,
            sigma: 1.0,
            unit: 2.0,
            target: 101.0,
            sec,
            kx: 6,
            t_out,
            p_out: 102.0,
            how,
            net: 0.0,
            mfe: 0.0,
            mae: 0.0,
            nth: 0,
            share: f64::NAN,
            nsame: 0,
            shape: crate::wickentry::macd::Shape::NONE,
            w: 1.0,
            m_in: f64::NAN,
            parts: 0,
            r: 0.0,
        }
    }

    fn at(ev: &[MsgEv], s: i64) -> Counts {
        ev.iter()
            .find(|e| e.ms == s * 1000)
            .map_or([0; NC], |e| e.c)
    }

    #[test]
    fn a_rung_that_fills_places_once_amends_with_the_level_and_sends_no_cancel() {
        // the level is 99 at seconds 0, 1, 3 and 98 at second 2; the scan ends in a fill at second 3; the exit (target 101) is re-pegged to 102 at second 5 and fills at second 6
        let x = fx(
            &[100.0, 100.0, 99.0, 100.0, 100.0, 100.0, 100.0, 100.0],
            &[true; 8],
        );
        let sc = scan(&x);
        let segs = [Seg {
            sdi: 0,
            rung: 0,
            from: 0,
            to: 3,
            end: SegEnd::Fill,
        }];
        let mut ev = Vec::new();
        let st = window_msgs(&sc, &[0.5], &segs, &[fill(3, 6010, 0)], 8, &mut ev);
        assert_eq!(st.entry_second_unwanted, 0);
        assert_eq!(at(&ev, 0), [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 1), [0; NC]);
        assert_eq!(at(&ev, 2), [0, 1, 0, 0, 0, 0, 0, 0]);
        // second 3: back to 99 (an amend), the fill, the exit order placed
        assert_eq!(at(&ev, 3), [0, 1, 0, 1, 0, 0, 1, 0]);
        // no cancel after the fill; the exit target moves 101 -> 102 at second 5; the fill of the exit at 6
        assert_eq!(at(&ev, 4), [0; NC]);
        assert_eq!(at(&ev, 5), [0, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(at(&ev, 6), [0, 0, 0, 0, 0, 0, 0, 1]);
        assert_eq!((st.fills, st.exits_maker), (1, 1));
    }

    #[test]
    fn a_refused_fill_cancels_at_the_next_second_and_the_rescan_places_again() {
        // a scan refused at second 1 (target guard), the rung re-armed from the print of second 2 and open to the end of the window (second 4): cancel + place at second 2, a cancel at the window's end (second 5)
        let x = fx(&[100.0; 5], &[true; 5]);
        let sc = scan(&x);
        let segs = [
            Seg {
                sdi: 0,
                rung: 0,
                from: 0,
                to: 1,
                end: SegEnd::Refused,
            },
            Seg {
                sdi: 0,
                rung: 0,
                from: 2,
                to: 5,
                end: SegEnd::Open,
            },
        ];
        let mut ev = Vec::new();
        window_msgs(&sc, &[0.5], &segs, &[], 5, &mut ev);
        assert_eq!(at(&ev, 0), [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 1), [0; NC]);
        assert_eq!(at(&ev, 2), [1, 0, 1, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 5), [0, 0, 1, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn an_unarmed_second_withdraws_the_order_and_the_next_armed_second_places_it_again() {
        let x = fx(&[100.0; 5], &[true, true, false, true, true]);
        let sc = scan(&x);
        let segs = [Seg {
            sdi: 0,
            rung: 0,
            from: 0,
            to: 5,
            end: SegEnd::Open,
        }];
        let mut ev = Vec::new();
        window_msgs(&sc, &[0.5], &segs, &[], 5, &mut ev);
        assert_eq!(at(&ev, 0), [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 2), [0, 0, 1, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 3), [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 5), [0, 0, 1, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn rungs_at_one_price_send_one_order() {
        // two rungs of the same multiple resting at the same level: only the lowest rung index sends; the other one is merged
        let x = fx(&[100.0; 4], &[true; 4]);
        let sc = scan(&x);
        let segs = [
            Seg {
                sdi: 0,
                rung: 0,
                from: 0,
                to: 4,
                end: SegEnd::Open,
            },
            Seg {
                sdi: 0,
                rung: 1,
                from: 0,
                to: 4,
                end: SegEnd::Open,
            },
        ];
        let mut ev = Vec::new();
        let st = window_msgs(&sc, &[0.5, 0.5], &segs, &[], 4, &mut ev);
        assert_eq!(at(&ev, 0), [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 4), [0, 0, 1, 0, 0, 0, 0, 0]);
        assert_eq!(st.same_price_merged, 4);
    }
}
