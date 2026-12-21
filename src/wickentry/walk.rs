//! The base exit of one position: the resting maker limit at the LIVE centre, re-pegged every grid second, no stop, no take, no time-out (`wick_e1_kernel.walk_rule` with every parameter 0, which is the only rule the entry
//! engines call). The exits with a stop / take / trailing / breakeven / cut belong to the stack walker (`wickwalk`), not here.
//!
//! The ledger of the one-price rule needs the exit time of every accepted fill, so the base exit is part of the entry engine. Fees: maker 1.4 bps, taker 3.5 bps (`coin_fit.MK` / `TK`).

use super::filter::tick_round;
use super::scan::sec_of;

pub const MK: f64 = 1.4;
pub const TK: f64 = 3.5;
/// `how` of a position closed by the impulse-extreme stop (`ihs`): at the print that trades through the stop level, taker.
pub const HOW_STOP: u8 = 4;

/// The price a stop's distance is measured from (TK-1125 stop with a grace window; owner «после каждой лимитки перехай или перелой в минус и нужен короткий промежуток, очень короткий, без стопа, чтобы дышал импульс»).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopRef {
    /// the extreme the rung was measured from (run K `ihs`); with a grace window: the extreme of the tape up to the end of the window
    Wick,
    /// the lot's own fill price
    Fill,
    /// the deepest fill price among the open lots of the same side (the lot itself included) at the time of the fill
    Deep,
}

/// The stop of a lot with a grace window: `x` is the distance as a fraction of the reference price (0 = none; run K's own stop, `Wick` without a window, stays on `Scan::ihs`), `refr` the reference, `grace_ms` the time after the
/// fill during which the stop is disarmed (0 = armed from the arrival of the exit order, as run K's). `restart`: the window belongs to the position (the open lots of one side of the coin), not to the lot: every later fill of the side
/// disarms the stop of the lots still open for `grace_ms` from that fill (the owner: «после каждой лимитки … короткий промежуток без стопа»); false = the window is the lot's own, from its own fill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StopCfg {
    pub x: f64,
    pub refr: StopRef,
    pub grace_ms: i64,
    pub restart: bool,
}

impl StopCfg {
    pub const OFF: StopCfg = StopCfg {
        x: 0.0,
        refr: StopRef::Wick,
        grace_ms: 0,
        restart: false,
    };

    #[must_use]
    pub fn on(&self) -> bool {
        self.x > 0.0
    }
}

/// `how`: 0 the live centre (maker), 1 the target was already through at the arrival of the order (taker), 3 the end of the tape (taker), 4 the impulse-extreme stop (taker; run K, `HOW_STOP`).
#[derive(Clone, Copy, Debug)]
pub struct Exit {
    pub kx: usize,
    pub xp: f64,
    pub how: u8,
    pub net: f64,
    pub mfe: f64,
    pub mae: f64,
}

/// One position entered at print `ie` (maker at `entry_p`, side `sd`), under the zero rule. `lref` = the level, `tgt` = the target of the decision second, `gc` = the live centre per second.
/// `None` when the position cannot be walked: the entry print is outside the tape, the tape or the centre grid is empty.
#[allow(clippy::too_many_arguments)]
pub fn walk_centre(
    t: &[i64],
    p: &[f64],
    ie: usize,
    entry_p: f64,
    sd: f64,
    tick: f64,
    lat: i64,
    gc: &[f64],
    w0: i64,
    lref: f64,
    tgt: f64,
) -> Option<Exit> {
    walk_centre_stop(t, p, ie, entry_p, sd, tick, lat, gc, w0, lref, tgt, 0.0)
}

/// `walk_centre` with the impulse-extreme stop of run K: `stop` is a price (0 = no stop). From the arrival of the exit order, the first print at or through the stop (a buy: `p <= stop`, a sell: `p >= stop`) closes the position at that
/// print's price as a taker (`how` 4, fee `TK`); at one print the stop is read before the centre. With `stop` 0 every number is `walk_centre`'s, bit for bit.
#[allow(clippy::too_many_arguments)]
pub fn walk_centre_stop(
    t: &[i64],
    p: &[f64],
    ie: usize,
    entry_p: f64,
    sd: f64,
    tick: f64,
    lat: i64,
    gc: &[f64],
    w0: i64,
    lref: f64,
    tgt: f64,
    stop: f64,
) -> Option<Exit> {
    walk_core(
        t,
        p,
        ie,
        entry_p,
        sd,
        tick,
        lat,
        gc,
        w0,
        lref,
        tgt,
        stop,
        i64::MIN,
        None,
    )
}

/// `walk_centre_stop` whose stop is disarmed before `arm_t` (ms of the tape clock): a print earlier than `arm_t` is never a stop print (the grace window after the fill). `arm_t = i64::MIN` is `walk_centre_stop`.
#[allow(clippy::too_many_arguments)]
pub fn walk_centre_stop_at(
    t: &[i64],
    p: &[f64],
    ie: usize,
    entry_p: f64,
    sd: f64,
    tick: f64,
    lat: i64,
    gc: &[f64],
    w0: i64,
    lref: f64,
    tgt: f64,
    stop: f64,
    arm_t: i64,
) -> Option<Exit> {
    walk_core(
        t, p, ie, entry_p, sd, tick, lat, gc, w0, lref, tgt, stop, arm_t, None,
    )
}

/// The per-second index of the tape that the scan holds (`grid::second_arrays` with the latency `lat`): `send[s]` = the number of prints consumed by the end of decision second `s` (the first print of second `s + 1`), `smin[s]` /
/// `smax[s]` = the lowest / highest print price of second `s` (`+inf` / `-inf` when it holds none). A second of the walk is the same second: `sec_of(t, lat, w0)`.
#[derive(Clone, Copy)]
pub struct SecIdx<'a> {
    pub send: &'a [usize],
    pub smin: &'a [f64],
    pub smax: &'a [f64],
}

/// `walk_centre_stop` that crosses a whole second at once when no print of it can end the walk (TK-1125 engine speed-up): a second ends the walk when some print is at or through the stop or through the target of the second, and
/// both tests are monotone in the price, so they hold for some print of the second exactly when they hold for its highest (sell: lowest) or lowest (buy: ...) print, which `sec` holds. A second that cannot end the walk adds its
/// extremes to the excursion (`e = sd (p - entry)` is monotone in `p`, so the extremes of `e` over the second are the `e` of its extremes), and the walk moves to its end; a second that can is walked print by print, as is the
/// second the walk starts in and any print outside the grid. Every number is that of `walk_centre_stop` bit for bit.
#[allow(clippy::too_many_arguments)]
pub fn walk_centre_stop_secs(
    t: &[i64],
    p: &[f64],
    ie: usize,
    entry_p: f64,
    sd: f64,
    tick: f64,
    lat: i64,
    gc: &[f64],
    w0: i64,
    lref: f64,
    tgt: f64,
    stop: f64,
    sec: SecIdx,
) -> Option<Exit> {
    walk_centre_stop_secs_at(
        t,
        p,
        ie,
        entry_p,
        sd,
        tick,
        lat,
        gc,
        w0,
        lref,
        tgt,
        stop,
        i64::MIN,
        sec,
    )
}

/// `walk_centre_stop_secs` with the stop disarmed before `arm_t` (see `walk_centre_stop_at`); a second the stop could end is still walked print by print, so the skip stays exact.
#[allow(clippy::too_many_arguments)]
pub fn walk_centre_stop_secs_at(
    t: &[i64],
    p: &[f64],
    ie: usize,
    entry_p: f64,
    sd: f64,
    tick: f64,
    lat: i64,
    gc: &[f64],
    w0: i64,
    lref: f64,
    tgt: f64,
    stop: f64,
    arm_t: i64,
    sec: SecIdx,
) -> Option<Exit> {
    walk_core(
        t,
        p,
        ie,
        entry_p,
        sd,
        tick,
        lat,
        gc,
        w0,
        lref,
        tgt,
        stop,
        arm_t,
        Some(sec),
    )
}

#[allow(clippy::too_many_arguments)]
fn walk_core(
    t: &[i64],
    p: &[f64],
    ie: usize,
    entry_p: f64,
    sd: f64,
    tick: f64,
    lat: i64,
    gc: &[f64],
    w0: i64,
    lref: f64,
    tgt: f64,
    stop: f64,
    arm_t: i64,
    sec: Option<SecIdx>,
) -> Option<Exit> {
    let n = t.len();
    let half = 0.5 * tick;
    let ta = *t.get(ie)? + lat;
    let ns = i64::try_from(gc.len()).unwrap_or(i64::MAX);
    let j = ie + t.get(ie..)?.iter().take_while(|&&v| v < ta).count();
    let last = n.checked_sub(1)?;
    let p_last = *p.get(last)?;
    let mut mfe = 0.0f64;
    let mut mae = 0.0f64;
    let kx;
    let xp;
    let how;
    let fee;
    if j >= n {
        kx = last;
        xp = p_last;
        how = 3;
        fee = TK;
    } else if sd * (*p.get(j.checked_sub(1)?)? - tgt) > half {
        let pj = *p.get(j)?;
        kx = j;
        xp = pj;
        how = 1;
        fee = TK;
        let r = sd * (pj - entry_p) / entry_p * 1e4;
        if r > mfe {
            mfe = r;
        }
        if r < mae {
            mae = r;
        }
    } else {
        let mut found: Option<(usize, f64)> = None;
        let mut stopped = false;
        // the target of a second is the same for every print of it: computed when the second changes, not per print
        let (mut cur_s, mut tg) = (i64::MIN, f64::NAN);
        // mfe / mae: `r = e / entry_p * 1e4` is monotone in `e` (every step is a correctly rounded operation), so the extremes of `r` are the `r` of the extremes of `e`: two divisions at the end, none per print
        let (mut e_hi, mut e_lo) = (f64::NEG_INFINITY, f64::INFINITY);
        let (tt, pp) = (t.get(j..)?, p.get(j..)?);
        let mut q = 0usize;
        while q < tt.len() {
            let (tk, pk) = (*tt.get(q)?, *pp.get(q)?);
            let k = j + q;
            let mut s = sec_of(tk, lat, w0);
            if s < 0 {
                s = 0;
            }
            if s >= ns {
                s = ns - 1;
            }
            if s != cur_s {
                let gk = *gc.get(usize::try_from(s).ok()?)?;
                tg = tick_round(lref + 1.0 * (gk - lref), sd, tick);
                cur_s = s;
            }
            // a whole second (the walk is at its first print, the print is in the grid) that cannot end the walk is crossed at once
            if let Some(si) = sec {
                let su = usize::try_from(s).ok()?;
                let raw_in_grid = sec_of(tk, lat, w0) == s;
                if raw_in_grid && su >= 1 && si.send.get(su - 1).copied() == Some(k) {
                    let (lo, hi, end) = (*si.smin.get(su)?, *si.smax.get(su)?, *si.send.get(su)?);
                    let (x_tg, x_st) = if sd > 0.0 { (hi, lo) } else { (lo, hi) };
                    let ends = end > k
                        && ((stop > 0.0 && sd * (stop - x_st) >= 0.0) || sd * (x_tg - tg) > half);
                    if end > k && !ends {
                        for x in [lo, hi] {
                            let e = sd * (x - entry_p);
                            if e > e_hi {
                                e_hi = e;
                            }
                            if e < e_lo {
                                e_lo = e;
                            }
                        }
                        q = end - j;
                        continue;
                    }
                }
            }
            let e = sd * (pk - entry_p);
            if e > e_hi {
                e_hi = e;
            }
            if e < e_lo {
                e_lo = e;
            }
            if stop > 0.0 && tk >= arm_t && sd * (stop - pk) >= 0.0 {
                found = Some((k, pk));
                stopped = true;
                break;
            }
            if sd * (pk - tg) > half {
                found = Some((k, tg));
                break;
            }
            q += 1;
        }
        for e in [e_hi, e_lo] {
            if e.is_finite() {
                let r = e / entry_p * 1e4;
                if r > mfe {
                    mfe = r;
                }
                if r < mae {
                    mae = r;
                }
            }
        }
        match found {
            Some((k, eff)) if stopped => {
                kx = k;
                xp = eff;
                how = HOW_STOP;
                fee = TK;
            }
            Some((k, eff)) => {
                kx = k;
                xp = eff;
                how = 0;
                fee = MK;
            }
            None => {
                kx = last;
                xp = p_last;
                how = 3;
                fee = TK;
            }
        }
    }
    let net = sd * (xp - entry_p) / entry_p * 1e4 - MK - fee;
    Some(Exit {
        kx,
        xp,
        how,
        net,
        mfe,
        mae,
    })
}
