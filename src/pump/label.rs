//! Template outcomes from decision points (TK-965, PS-1251 §3–§5). This is the fill engine: the only code that reads market
//! data after the decision time (F1). Every query time q it uses is ≥ the decision time, and the outcome becomes usable for
//! learning only after its last fill (`last_ns`), which the training side asserts.

use super::pass::{Market, NS_MIN, NS_S, WALK_USD};

pub const UNIT_USD: f64 = 1500.0;
pub const FEE: f64 = 3.15e-4;
pub const SLIP: f64 = 1e-4;
pub const LAT_NS: i64 = 200_000_000;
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
        for exit in [Exit::Bracket(1.5), Exit::Bracket(3.0), Exit::Trail, Exit::Partial, Exit::Timeout] {
            for k_sl in [1.0, 2.0] {
                for h_min in [5, 15, 60] {
                    v.push(Template { entry, exit, k_sl, h_min });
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

/// Outcome of one unit ($1,500 notional when fully filled) of a template.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Outcome {
    pub net_usd: f32,
    pub r_usd: f32,
    pub first_ns: i64,
    pub last_ns: i64,
    pub kind: u8,
    /// Notional-weighted exposure in unit-hours.
    pub expo_h: f32,
}

struct Leg {
    frac: f64,
    trig: f64,
    filled: bool,
    px: f64,
    t: i64,
    closed: bool,
}

fn walk_k(frac: f64) -> usize {
    if frac < 0.4 {
        0
    } else if frac < 0.75 {
        1
    } else {
        2
    }
}

/// Simulate one unit of `tp` from decision time `t`, side `s` (+1 long, −1 short), σ5 `sigma5`.
pub fn simulate(m: &Market, t: i64, s: i64, sigma5: f64, tp: &Template) -> Option<Outcome> {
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
    let (t0, p0raw) = m.fill(q0, buy, walk_k(fracs[0]))?;
    let p0 = p0raw * (1.0 + sf * SLIP);
    let mut legs: Vec<Leg> = fracs
        .iter()
        .zip(offs)
        .map(|(&fr, &o)| Leg { frac: fr, trig: p0 * (1.0 - sf * o * r), filled: false, px: 0.0, t: 0, closed: false })
        .collect();
    legs[0].filled = true;
    legs[0].px = p0;
    legs[0].t = t0;
    let t_end = q0 + tp.h_min * NS_MIN;
    let cancel_t = q0 + 10 * NS_MIN;
    let mut stop = p0 * (1.0 - sf * r);
    let take = match tp.exit {
        Exit::Bracket(k) => p0 * (1.0 + sf * k * r),
        _ => f64::NAN,
    };
    let take1 = if tp.exit == Exit::Partial { p0 * (1.0 + sf * r) } else { f64::NAN };
    let trailing = matches!(tp.exit, Exit::Trail | Exit::Partial);
    let mut best = p0;
    let mut partial_done = false;
    let mut pnl = 0.0f64;
    let mut expo = 0.0f64;
    let mut last = t0;
    let mut kind = KIND_TIMEOUT;
    let mut moved = false;

    // close a set of filled legs (fraction of each) at a market order arriving at q
    let close = |legs: &mut Vec<Leg>, part: f64, q: i64, pnl: &mut f64, expo: &mut f64, last: &mut i64| -> Option<()> {
        let fr: f64 = legs.iter().filter(|l| l.filled && !l.closed).map(|l| l.frac * part).sum();
        if fr <= 0.0 {
            return Some(());
        }
        let (tx, pxr) = m.fill(q, !buy, walk_k(fr))?;
        let px = pxr * (1.0 - sf * SLIP);
        for l in legs.iter_mut().filter(|l| l.filled && !l.closed) {
            let notional = UNIT_USD * l.frac * part;
            *pnl += notional * sf * (px / l.px - 1.0) - notional * 2.0 * FEE;
            for &(ft, rate) in &m.funding {
                if ft > l.t && ft <= tx {
                    *pnl -= sf * rate * notional;
                }
            }
            *expo += l.frac * part * (tx - l.t) as f64 / 3600e9;
            if part >= 1.0 {
                l.closed = true;
            } else {
                l.frac *= 1.0 - part;
            }
        }
        *last = (*last).max(tx);
        Some(())
    };

    let mut i = m.tr_from(t0 + 1);
    let n = m.tr_ts.len();
    let mut done = false;
    while i < n && !done {
        let ts = m.tr_ts[i];
        if ts > t_end {
            break;
        }
        // second-level skip: nothing can trigger inside a whole second
        let sec = ((ts - m.sec0) / NS_S) as usize;
        if sec + 1 < m.sec_first.len() && m.sec_first[sec] as usize == i && m.sec0 + (sec as i64 + 1) * NS_S - 1 <= t_end {
            let (hi, lo) = (m.sec_hi[sec] as f64, m.sec_lo[sec] as f64);
            let (fav, adv) = if s > 0 { (hi, lo) } else { (-lo, -hi) };
            let mut adv_lvl = sf * stop;
            for l in legs.iter().filter(|l| !l.filled) {
                if ts < cancel_t {
                    adv_lvl = adv_lvl.max(sf * l.trig);
                }
            }
            let mut fav_lvl = f64::INFINITY;
            if take.is_finite() {
                fav_lvl = fav_lvl.min(sf * take);
            }
            if take1.is_finite() && !partial_done {
                fav_lvl = fav_lvl.min(sf * take1);
            }
            if trailing {
                fav_lvl = fav_lvl.min(sf * best);
            }
            let any_pending_cancel = legs.iter().any(|l| !l.filled && !l.closed) && m.sec0 + (sec as i64 + 1) * NS_S > cancel_t;
            if fav < fav_lvl && adv > adv_lvl && !any_pending_cancel {
                i = m.sec_first[sec + 1] as usize;
                continue;
            }
        }
        let p = m.tr_px[i] as f64;
        // pending legs: fill on the pullback, cancel after 10 min
        for k in 1..legs.len() {
            if !legs[k].filled && !legs[k].closed {
                if ts >= cancel_t {
                    legs[k].closed = true;
                } else if sf * (p - legs[k].trig) <= 0.0 {
                    let (tf, pf) = m.fill(ts + LAT_NS, buy, walk_k(legs[k].frac))?;
                    legs[k].filled = true;
                    legs[k].px = pf * (1.0 + sf * SLIP);
                    legs[k].t = tf;
                }
            }
        }
        // liquidation of any leg (isolated, 32 % adverse)
        if legs.iter().any(|l| l.filled && !l.closed && sf * (p / l.px - 1.0) <= -LIQ_ADVERSE) {
            for l in legs.iter_mut().filter(|l| l.filled && !l.closed) {
                if sf * (p / l.px - 1.0) <= -LIQ_ADVERSE {
                    pnl -= MARGIN_USD * l.frac + UNIT_USD * l.frac * FEE;
                    expo += l.frac * (ts - l.t) as f64 / 3600e9;
                    l.closed = true;
                }
            }
            last = last.max(ts);
            kind = KIND_LIQ;
            if legs.iter().all(|l| l.closed || !l.filled) {
                done = true;
            }
        }
        if !done && sf * (p - stop) <= 0.0 {
            close(&mut legs, 1.0, ts + LAT_NS, &mut pnl, &mut expo, &mut last)?;
            kind = if moved { KIND_TRAIL } else { KIND_STOP };
            done = true;
        } else if !done && take.is_finite() && sf * (p - take) >= 0.0 {
            close(&mut legs, 1.0, ts + LAT_NS, &mut pnl, &mut expo, &mut last)?;
            kind = KIND_TAKE;
            done = true;
        } else if !done {
            if take1.is_finite() && !partial_done && sf * (p - take1) >= 0.0 {
                close(&mut legs, 0.5, ts + LAT_NS, &mut pnl, &mut expo, &mut last)?;
                partial_done = true;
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
    if !done {
        for l in legs.iter_mut().filter(|l| !l.filled) {
            l.closed = true;
        }
        close(&mut legs, 1.0, t_end + LAT_NS, &mut pnl, &mut expo, &mut last)?;
        kind = KIND_TIMEOUT;
    }
    if done {
        for l in legs.iter_mut().filter(|l| !l.filled) {
            l.closed = true;
        }
    }
    let _ = WALK_USD;
    Some(Outcome {
        net_usd: pnl as f32,
        r_usd: (UNIT_USD * r) as f32,
        first_ns: t0,
        last_ns: last,
        kind,
        expo_h: expo as f32,
    })
}
