#![allow(clippy::needless_range_loop)]
//! Template outcomes from decision points (TK-965, PS-1251 §3–§5). This is the fill engine: the only code that reads market
//! data after the decision time (F1). Every query time q it uses is ≥ the decision time, and the outcome becomes usable for
//! learning only after its last fill (`last_ns`), which the training side asserts.

use super::pass::{Market, NS_MIN, NS_S};

pub const UNIT_USD: f64 = 1500.0;
/// Taker fee per side (п. 12: 3.5 bps − 10 %); market entries, stops, timeouts, death closes.
pub const FEE: f64 = 3.15e-4;
/// Maker fee (1.4 bps − 10 %): resting limits — take, partial take, split-entry pullback legs (amendment 5).
pub const FEE_MAKER: f64 = 1.26e-4;
/// Order arrival latency: decision (or trigger print) + 4 ms (amendment 5, owner 08.12; the P-42 engine's latency).
pub const LAT_NS: i64 = 4_000_000;
pub const LIQ_ADVERSE: f64 = 0.32;
pub const MARGIN_USD: f64 = 500.0;
pub const R_FLOOR: f64 = 0.002;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    Full,
    Split2,
    Split3,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Exit {
    Bracket(f64),
    Trail,
    Partial,
    Timeout,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Template {
    pub entry: Entry,
    pub exit: Exit,
    pub k_sl: f64,
    pub h_min: i64,
}

/// The 90 templates in a fixed order: entry × exit × k_sl × H.
pub fn templates() -> Vec<Template> {
    let mut v = Vec::new();
    for entry in [Entry::Full, Entry::Split2, Entry::Split3] {
        for exit in [
            Exit::Bracket(1.5),
            Exit::Bracket(3.0),
            Exit::Trail,
            Exit::Partial,
            Exit::Timeout,
        ] {
            for k_sl in [1.0, 2.0] {
                for h_min in [5, 15, 60] {
                    v.push(Template {
                        entry,
                        exit,
                        k_sl,
                        h_min,
                    });
                }
            }
        }
    }
    v
}

pub const KIND_TAKE: u8 = 1;
pub const KIND_STOP: u8 = 2;
pub const KIND_TRAIL: u8 = 3;
pub const KIND_TIMEOUT: u8 = 4;
pub const KIND_LIQ: u8 = 5;

/// Outcome of one unit of a template (notional `unit_usd` when fully filled), with the path needed to mark it to market
/// or force-close it at an earlier time (death): entry legs (time, price, fraction, entry fee) and the partial take.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Outcome {
    pub net_usd: f32,
    pub r_usd: f32,
    pub unit_usd: f32,
    pub first_ns: i64,
    pub last_ns: i64,
    pub kind: u8,
    /// Notional-weighted exposure in unit-hours.
    pub expo_h: f32,
    pub n_legs: u8,
    /// Fill time of each leg, i64::MAX = never filled.
    pub leg_t: [i64; 3],
    pub leg_px: [f32; 3],
    pub leg_frac: [f32; 3],
    pub leg_fee: [f32; 3],
    /// Partial take (½ of the legs filled by then, maker limit) time, 0 = none, and its price.
    pub part_t: i64,
    pub part_px: f32,
}

impl Outcome {
    fn halved(&self, k: usize, t: i64) -> bool {
        self.part_t > 0 && self.part_t <= t && self.leg_t[k] <= self.part_t
    }

    /// Value ($) of the unit at time t (first_ns ≤ t < last_ns) marked at price `px` (e8): realised partial, open legs,
    /// entry fees of filled legs, the maker fee of the partial and a taker exit fee on the open part; funding ignored.
    pub fn mark(&self, s: i64, t: i64, px: f64) -> f64 {
        let (sf, u) = (s as f64, self.unit_usd as f64);
        let mut v = 0.0;
        for k in 0..self.n_legs as usize {
            if self.leg_t[k] > t {
                continue;
            }
            let (f, lp) = (self.leg_frac[k] as f64, self.leg_px[k] as f64);
            v -= u * f * self.leg_fee[k] as f64;
            let open = if self.halved(k, t) {
                v += u * f * 0.5 * (sf * (self.part_px as f64 / lp - 1.0) - FEE_MAKER);
                0.5 * f
            } else {
                f
            };
            v += u * open * (sf * (px / lp - 1.0) - FEE);
        }
        v
    }

    /// Open notional fraction at time t.
    fn open_frac(&self, t: i64) -> f64 {
        (0..self.n_legs as usize)
            .filter(|&k| self.leg_t[k] <= t)
            .map(|k| self.leg_frac[k] as f64 * if self.halved(k, t) { 0.5 } else { 1.0 })
            .sum()
    }

    /// Force-close the unit with a market order arriving at q (death / W end): legs filled by q, the partial if by q,
    /// the open rest by the book walk. Returns (net $, close time). Precondition: q < last_ns.
    pub fn force_close(&self, m: &Market, s: i64, q: i64) -> (f64, i64) {
        let sf = s as f64;
        let fr = self.open_frac(q);
        if fr <= 0.0 {
            return (0.0, q);
        }
        let u = self.unit_usd as f64;
        let (tx, px) = m
            .fill(q, s < 0, u * fr)
            .unwrap_or((q, m.px_before(q) as f64));
        let mut v = self.mark(s, q, px);
        for &(ft, rate) in &m.funding {
            for k in 0..self.n_legs as usize {
                if self.leg_t[k] <= q && ft > self.leg_t[k] && ft <= tx {
                    v -= sf * rate * u * self.leg_frac[k] as f64;
                }
            }
        }
        (v, tx)
    }
}

struct Leg {
    frac: f64,
    trig: f64,
    filled: bool,
    px: f64,
    t: i64,
    closed: bool,
    fee: f64,
}

/// Simulate one unit (`unit_usd` notional) of `tp` from decision time `t` (exchange clock), side `s` (+1 long, −1 short),
/// σ5 `sigma5`. Amendment 5: the first leg is a market order arriving at t + 4 ms (book walk, taker); pullback legs, the
/// take and the partial take are resting maker limits filled at their price when a trade prints strictly through; stops
/// are stop-market (touch → market at + 4 ms, taker); isolated liquidation on the MARK price. Reads only data ≥ t + 4 ms;
/// whole seconds with no possible trigger are skipped through the first-touch indexes.
pub fn simulate(
    m: &Market,
    t: i64,
    s: i64,
    sigma5: f64,
    tp: &Template,
    unit_usd: f64,
) -> Option<Outcome> {
    let sf = s as f64;
    let r = (tp.k_sl * sigma5).max(R_FLOOR);
    if !r.is_finite() {
        return None;
    }
    let fracs: &[f64] = match tp.entry {
        Entry::Full => &[1.0],
        Entry::Split2 => &[0.5, 0.5],
        Entry::Split3 => &[1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0],
    };
    // pullback offsets in R (split-3 at 0.33 / 0.66 R: a leg at 1 R would coincide with the stop — amendment 4)
    let offs: &[f64] = match tp.entry {
        Entry::Full => &[0.0],
        Entry::Split2 => &[0.0, 0.5],
        Entry::Split3 => &[0.0, 1.0 / 3.0, 2.0 / 3.0],
    };
    let q0 = t + LAT_NS;
    let buy = s > 0;
    let (t0, p0) = m.fill(q0, buy, unit_usd * fracs[0])?;
    let mut legs: Vec<Leg> = fracs
        .iter()
        .zip(offs)
        .map(|(&fr, &o)| Leg {
            frac: fr,
            trig: p0 * (1.0 - sf * o * r),
            filled: false,
            px: 0.0,
            t: 0,
            closed: false,
            fee: FEE_MAKER,
        })
        .collect();
    legs[0].filled = true;
    legs[0].px = p0;
    legs[0].t = t0;
    legs[0].fee = FEE;
    let mut out = Outcome {
        n_legs: legs.len() as u8,
        unit_usd: unit_usd as f32,
        ..Default::default()
    };
    out.leg_t = [i64::MAX; 3];
    for (k, l) in legs.iter().enumerate() {
        out.leg_frac[k] = l.frac as f32;
        out.leg_fee[k] = l.fee as f32;
    }
    out.leg_t[0] = t0;
    out.leg_px[0] = p0 as f32;
    let t_end = q0 + tp.h_min * NS_MIN;
    let cancel_t = q0 + 10 * NS_MIN;
    let mut stop = p0 * (1.0 - sf * r);
    let take = match tp.exit {
        Exit::Bracket(k) => p0 * (1.0 + sf * k * r),
        _ => f64::NAN,
    };
    let take1 = if tp.exit == Exit::Partial {
        p0 * (1.0 + sf * r)
    } else {
        f64::NAN
    };
    let trailing = matches!(tp.exit, Exit::Trail | Exit::Partial);
    let mut best = p0;
    let mut partial_done = false;
    let mut pnl = 0.0f64;
    let mut expo = 0.0f64;
    let mut last = t0;
    let mut kind = KIND_TIMEOUT;
    let mut moved = false;

    // close `part` of every open leg at (tx, px) with exit fee `fee_out`
    let settle = |legs: &mut Vec<Leg>,
                  part: f64,
                  tx: i64,
                  px: f64,
                  fee_out: f64,
                  pnl: &mut f64,
                  expo: &mut f64,
                  last: &mut i64| {
        for l in legs.iter_mut().filter(|l| l.filled && !l.closed) {
            let notional = unit_usd * l.frac * part;
            *pnl += notional * (sf * (px / l.px - 1.0) - l.fee - fee_out);
            for &(ft, rate) in &m.funding {
                if ft > l.t && ft <= tx {
                    *pnl -= sf * rate * notional;
                }
            }
            *expo += l.frac * part * (tx - l.t) as f64 / 3600e9 * unit_usd / UNIT_USD;
            if part >= 1.0 {
                l.closed = true;
            } else {
                l.frac *= 1.0 - part;
            }
        }
        *last = (*last).max(tx);
    };
    // market close of `part` of the open legs arriving at q
    let close_mkt = |legs: &mut Vec<Leg>,
                     part: f64,
                     q: i64,
                     pnl: &mut f64,
                     expo: &mut f64,
                     last: &mut i64|
     -> Option<()> {
        let fr: f64 = legs
            .iter()
            .filter(|l| l.filled && !l.closed)
            .map(|l| l.frac * part)
            .sum();
        if fr <= 0.0 {
            return Some(());
        }
        let (tx, px) = m.fill(q, !buy, unit_usd * fr)?;
        settle(legs, part, tx, px, FEE, pnl, expo, last);
        Some(())
    };

    let mut i = m.tr_from(t0 + 1);
    let mut jm = m.mk_ts.partition_point(|&x| x <= t0);
    let n = m.tr_ts.len();
    let mut done = false;
    let mut last_jump_sec = usize::MAX;
    while i < n && !done {
        let ts = m.tr_ts[i];
        if ts > t_end {
            break;
        }
        // whole-second skip through the first-touch indexes: the next second in which any level can trigger
        let sec = ((ts - m.sec0) / NS_S) as usize;
        if sec != last_jump_sec && sec + 1 < m.sec_first.len() && m.sec_first[sec] as usize == i {
            last_jump_sec = sec;
            let pending = legs.iter().any(|l| !l.filled && !l.closed);
            let bound_t = if pending { cancel_t.min(t_end) } else { t_end };
            let b = m.sec_of(bound_t); // the second containing the bound is processed tick by tick
            if sec < b {
                let mut adv = sf * stop;
                let mut liq = f64::NEG_INFINITY;
                for l in legs.iter() {
                    if !l.filled && !l.closed {
                        adv = adv.max(sf * l.trig);
                    } else if l.filled && !l.closed {
                        liq = liq.max(sf * l.px * (1.0 - sf * LIQ_ADVERSE));
                    }
                }
                let mut fav = f64::INFINITY;
                if take.is_finite() {
                    fav = fav.min(sf * take);
                }
                if take1.is_finite() && !partial_done {
                    fav = fav.min(sf * take1);
                }
                if trailing {
                    fav = fav.min(sf * best);
                }
                // in price space: long → up = fav, dn = adv; short → up = −adv, dn = −fav
                let (up, dn) = if s > 0 { (fav, adv) } else { (-adv, -fav) };
                let (mup, mdn) = if s > 0 {
                    (f64::INFINITY, liq)
                } else {
                    (-liq, f64::NEG_INFINITY)
                };
                let s2 = m
                    .first_touch(sec, b, up, dn)
                    .min(m.first_touch_mark(sec, b, mup, mdn));
                if s2 > sec {
                    i = m.sec_first[s2] as usize;
                    last_jump_sec = s2;
                    jm = m.mk_ts.partition_point(|&x| x < m.sec0 + s2 as i64 * NS_S);
                    continue;
                }
            }
        }
        // liquidation on the mark price (isolated, 32 % adverse), marks up to this trade
        while jm < m.mk_ts.len() && m.mk_ts[jm] <= ts && !done {
            let mp = m.mk_px[jm] as f64;
            let tm = m.mk_ts[jm];
            jm += 1;
            if tm < t0 {
                continue;
            }
            let mut hit = false;
            for l in legs.iter_mut().filter(|l| l.filled && !l.closed) {
                if sf * (mp / l.px - 1.0) <= -LIQ_ADVERSE {
                    pnl -= unit_usd / 3.0 * l.frac + unit_usd * l.frac * l.fee;
                    expo += l.frac * (tm - l.t) as f64 / 3600e9 * unit_usd / UNIT_USD;
                    l.closed = true;
                    hit = true;
                }
            }
            if hit {
                last = last.max(tm);
                kind = KIND_LIQ;
                if legs.iter().all(|l| l.closed || !l.filled) {
                    done = true;
                }
            }
        }
        if done {
            break;
        }
        let p = m.tr_px[i] as f64;
        // pending legs: maker limit at the pullback level, filled when a trade prints strictly through; cancel after 10 min
        for k in 1..legs.len() {
            if !legs[k].filled && !legs[k].closed {
                if ts >= cancel_t {
                    legs[k].closed = true;
                } else if sf * (p - legs[k].trig) < 0.0 {
                    legs[k].filled = true;
                    legs[k].px = legs[k].trig;
                    legs[k].t = ts;
                    out.leg_t[k] = ts;
                    out.leg_px[k] = legs[k].trig as f32;
                }
            }
        }
        if sf * (p - stop) <= 0.0 {
            close_mkt(&mut legs, 1.0, ts + LAT_NS, &mut pnl, &mut expo, &mut last)?;
            kind = if moved { KIND_TRAIL } else { KIND_STOP };
            done = true;
        } else if take.is_finite() && sf * (p - take) > 0.0 {
            settle(
                &mut legs, 1.0, ts, take, FEE_MAKER, &mut pnl, &mut expo, &mut last,
            );
            kind = KIND_TAKE;
            done = true;
        } else {
            if take1.is_finite() && !partial_done && sf * (p - take1) > 0.0 {
                settle(
                    &mut legs, 0.5, ts, take1, FEE_MAKER, &mut pnl, &mut expo, &mut last,
                );
                partial_done = true;
                out.part_t = ts;
                out.part_px = take1 as f32;
            }
            if sf * (p - best) > 0.0 {
                best = p;
                if trailing {
                    let ns = best * (1.0 - sf * r);
                    if sf * (ns - stop) > 0.0 {
                        stop = ns;
                        moved = true;
                    }
                }
            }
        }
        i += 1;
    }
    for l in legs.iter_mut().filter(|l| !l.filled) {
        l.closed = true;
    }
    if !done {
        close_mkt(
            &mut legs,
            1.0,
            t_end + LAT_NS,
            &mut pnl,
            &mut expo,
            &mut last,
        )?;
        kind = KIND_TIMEOUT;
    }
    out.net_usd = pnl as f32;
    out.r_usd = (unit_usd * r) as f32;
    out.first_ns = t0;
    out.last_ns = last;
    out.kind = kind;
    out.expo_h = expo as f32;
    Some(out)
}
