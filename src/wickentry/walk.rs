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
    /// `sr=a`: the size-weighted average entry of the open lots of the coin and side, read again at every fill of the side; all of them leave at one level
    Average,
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

/// What a taker exit that is an ORDER costs (TK-1125 sabotage audit F9 / F10 / F13): the exit order of a stop and of a target already through at the arrival is sent at its trigger and fills at the first print at or after the trigger plus
/// `delay_ms`, `slip` worse than that print against the position (the signal exits of `macd_exit` pay the same `ml` / `mt`). `TakerFill::NONE` (delay 0, slip 0) is the stored walk: the trigger print itself fills, at its price, bit for bit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TakerFill {
    /// ms from the trigger to the order's fill window; 0 = the trigger print itself
    pub delay_ms: i64,
    /// price units against the position (`mt` ticks); 0 = none
    pub slip: f64,
    /// `sb=1`: a stop armed with the price already standing at or through it fires at once (`standing_stop`), not at the next print
    pub standing: bool,
}

impl TakerFill {
    pub const NONE: TakerFill = TakerFill {
        delay_ms: 0,
        slip: 0.0,
        standing: false,
    };

    /// From the extras: `ml` (-1 = the stored zero delay of a stop, the engine's `lat` stays the signal exits' default) and `mt` ticks.
    #[must_use]
    pub fn new(lat_ms: i64, slip_ticks: u32, tick: f64) -> TakerFill {
        TakerFill {
            delay_ms: lat_ms.max(0),
            slip: f64::from(slip_ticks) * tick,
            standing: false,
        }
    }

    /// `self` with the stop's `sb` switched as given.
    #[inline]
    #[must_use]
    pub fn standing(self, standing: bool) -> TakerFill {
        TakerFill { standing, ..self }
    }

    /// The stop's order: `ms` more on the wait (`sl`); 0 = `self`.
    #[inline]
    #[must_use]
    pub fn delayed(self, ms: i64) -> TakerFill {
        TakerFill {
            delay_ms: self.delay_ms + ms,
            ..self
        }
    }

    /// The price an order of side `sd` fills at on print price `px`: `slip` against the position.
    #[inline]
    #[must_use]
    pub fn price(&self, px: f64, sd: f64) -> f64 {
        if self.slip > 0.0 {
            px - sd * self.slip
        } else {
            px
        }
    }
}

/// The fill of an exit order triggered at print `k`: the first print at or after `t[k] + delay_ms` (the print `k` itself when the delay is 0), at its price `slip` worse against the position (`sd` = the position's side); `None` when the tape ends first.
#[must_use]
pub fn taker_fill_at(
    t: &[i64],
    p: &[f64],
    k: usize,
    sd: f64,
    tf: &TakerFill,
) -> Option<(usize, f64)> {
    let tk = *t.get(k)?;
    let m = if tf.delay_ms > 0 {
        k + t
            .get(k..)?
            .partition_point(|&v| v < tk.saturating_add(tf.delay_ms))
    } else {
        k
    };
    Some((m, tf.price(*p.get(m)?, sd)))
}

/// Whether print `k` has the aggressor a taker exit of a position of side `sd` needs (TK-1125 fill cap, the critic's F1): a long exits by selling into the bid (a seller's print, `bm` true: the buyer was the maker), a short by buying from the ask
/// (`bm` false). `bm` `None` = the stored rule, a print of either side fills (always true).
#[inline]
#[must_use]
pub fn exit_side_ok(bm: Option<&[bool]>, k: usize, sd: f64) -> bool {
    bm.is_none_or(|b| b.get(k).copied().unwrap_or(false) == (sd > 0.0))
}

/// `taker_fill_at` that fills at the first print from the trigger's fill time whose aggressor is the exit's own side (`exit_side_ok`); with `bm` `None` it is `taker_fill_at`. `None` when no such print is left.
#[must_use]
pub fn taker_fill_at_bm(
    t: &[i64],
    p: &[f64],
    k: usize,
    sd: f64,
    tf: &TakerFill,
    bm: Option<&[bool]>,
) -> Option<(usize, f64)> {
    let (m, _) = taker_fill_at(t, p, k, sd, tf)?;
    let m = (m..t.len()).find(|&q| exit_side_ok(bm, q, sd))?;
    Some((m, tf.price(*p.get(m)?, sd)))
}

/// A stop level is a product (`0.06 x 0.99` = 0.059399999999999994), so a print exactly on it misses a bare comparison by the last bit. The tolerance is this fraction of the level: far below one tick of any coin.
const STOP_TOL: f64 = 1e-12;

/// The highest `sd x price` that is at the stop `stop` of a position of side `sd`: the one trigger of every stop of the wick engine.
#[inline]
#[must_use]
pub fn stop_edge(sd: f64, stop: f64) -> f64 {
    sd * stop + stop.abs() * STOP_TOL
}

/// Whether print `px` is at or through the stop (`stop_edge`).
#[inline]
#[must_use]
pub fn stop_hit(sd: f64, stop: f64, px: f64) -> bool {
    sd * px <= stop_edge(sd, stop)
}

/// `sb=1` (TK-1125, `kb/task/TK-1125/stood-stop.md`): the stop is armed at `arm_at` and the last print at or before it stands at or through the stop: the order is sent then, arrives `delay_ms` later and takes what stands - the price of the last print of its
/// own side (`bm`) at or before the arrival and not before the entry print `ie`; with none, it fills at the first later one, at that print's time. `kx` is the last print at or before the sale, so that what looks past it looks past the arrival. `None` with the key
/// off.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn standing_stop(
    t: &[i64],
    p: &[f64],
    ie: usize,
    sd: f64,
    stop: f64,
    arm_at: i64,
    tf: &TakerFill,
    bm: Option<&[bool]>,
) -> Option<StandingFill> {
    if !tf.standing || stop <= 0.0 {
        return None;
    }
    let s = t.partition_point(|&v| v <= arm_at).checked_sub(1)?;
    if s < ie || !stop_hit(sd, stop, *p.get(s)?) {
        return None;
    }
    let arrives = arm_at.saturating_add(tf.delay_ms);
    let n = t.partition_point(|&v| v <= arrives);
    let (kx, m, arrives) = match (ie..n).rev().find(|&k| exit_side_ok(bm, k, sd)) {
        Some(m) => (n.checked_sub(1)?, m, arrives),
        None => {
            let m = (n..t.len()).find(|&k| exit_side_ok(bm, k, sd))?;
            (m, m, *t.get(m)?)
        }
    };
    Some(StandingFill {
        kt: s,
        kx,
        px: tf.price(*p.get(m)?, sd),
        at: Standing {
            sent: arm_at,
            arrives,
        },
    })
}

/// `how`: 0 the live centre (maker), 1 the target was already through at the arrival of the order (taker), 3 the end of the tape (taker), 4 the impulse-extreme stop (taker; run K, `HOW_STOP`).
#[derive(Clone, Copy, Debug)]
pub struct Exit {
    pub kx: usize,
    /// the print that triggered the exit order: `kx` for every exit but a stop with a delay (`TakerFill::delay_ms` > 0), whose order is sent at this print and fills at `kx`
    pub kt: usize,
    pub xp: f64,
    pub how: u8,
    pub net: f64,
    pub mfe: f64,
    pub mae: f64,
    /// `sb=1` alone: the stop sent with the price already beyond it is gone when its order arrives, not at a print's time
    pub standing: Option<Standing>,
}

/// The order of a stop fired at its arming (`standing_stop`): when it was sent and when it arrives, ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    pub sent: i64,
    pub arrives: i64,
}

impl Exit {
    /// When the lot is gone: the arrival of a standing stop's order, else the time of the print `kx`.
    #[inline]
    #[must_use]
    pub fn when(&self, t: &[i64]) -> Option<i64> {
        self.standing
            .map(|s| s.arrives)
            .or_else(|| t.get(self.kx).copied())
    }

    /// When the exit order was sent: a standing stop's arming, else the time of the print `kt`.
    #[inline]
    #[must_use]
    pub fn sent(&self, t: &[i64]) -> Option<i64> {
        self.standing
            .map(|s| s.sent)
            .or_else(|| t.get(self.kt).copied())
    }
}

/// What `standing_stop` sends: the print that showed the price beyond, the last print before the sale (the next order looks after it), the price, the two times.
#[derive(Clone, Copy, Debug)]
pub struct StandingFill {
    pub kt: usize,
    pub kx: usize,
    pub px: f64,
    pub at: Standing,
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
        TakerFill::NONE,
        None,
        None,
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
    walk_centre_stop_fill(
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
        TakerFill::NONE,
    )
}

/// `walk_centre_stop_at` whose taker exit orders (the stop, a target already through at the arrival) fill as `tf` says: with `TakerFill::NONE` every number is `walk_centre_stop_at`'s, bit for bit. A stop that triggers at print `k` sends its order
/// there: the order fills at the first print at or after `t[k] + delay_ms`, `slip` worse; until then the target can still end the walk (a maker fill first wins), and a tape that ends first ends the walk at its last print (`how` 3).
#[allow(clippy::too_many_arguments)]
pub fn walk_centre_stop_fill(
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
    tf: TakerFill,
) -> Option<Exit> {
    walk_core(
        t, p, ie, entry_p, sd, tick, lat, gc, w0, lref, tgt, stop, arm_t, tf, None, None, None,
    )
}

/// `walk_centre_stop_fill` with the side-aware taker exits of the fill cap (`bm`: the buyer-was-maker flag of every print of `t`, see `exit_side_ok`) and, when `start` is given, the walk of a position that is already open: it starts at print
/// `start` (the first print of the second after a part-filled maker exit) instead of the first print after the entry's arrival, with the target of that print's second. `bm` and `start` `None` = `walk_centre_stop_fill`.
#[allow(clippy::too_many_arguments)]
pub fn walk_centre_stop_fill_bm(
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
    tf: TakerFill,
    bm: Option<&[bool]>,
    start: Option<usize>,
) -> Option<Exit> {
    walk_core(
        t, p, ie, entry_p, sd, tick, lat, gc, w0, lref, tgt, stop, arm_t, tf, None, bm, start,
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
    walk_centre_stop_secs_fill(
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
        TakerFill::NONE,
        sec,
    )
}

/// `walk_centre_stop_secs_at` with the taker exit orders filled as `tf` (see `walk_centre_stop_fill`); a second is crossed at once only while no stop order is in flight.
#[allow(clippy::too_many_arguments)]
pub fn walk_centre_stop_secs_fill(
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
    tf: TakerFill,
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
        tf,
        Some(sec),
        None,
        None,
    )
}

/// `walk_centre_stop_secs_fill` with the side-aware taker exits and the restart of `walk_centre_stop_fill_bm`.
#[allow(clippy::too_many_arguments)]
pub fn walk_centre_stop_secs_fill_bm(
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
    tf: TakerFill,
    sec: SecIdx,
    bm: Option<&[bool]>,
    start: Option<usize>,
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
        tf,
        Some(sec),
        bm,
        start,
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
    tf: TakerFill,
    sec: Option<SecIdx>,
    bm: Option<&[bool]>,
    start: Option<usize>,
) -> Option<Exit> {
    let n = t.len();
    let half = 0.5 * tick;
    let ta = *t.get(ie)? + lat;
    let ns = i64::try_from(gc.len()).unwrap_or(i64::MAX);
    // the walk of a position already open (a part-filled maker exit): from print `start`, with the target of that print's second (the order is re-pegged there; a print before it that is already through that target is the arrival rule)
    let (j, tgt) = match start {
        Some(js) => {
            let tg = match t.get(js) {
                Some(&tj) => {
                    let s = sec_of(tj, lat, w0).clamp(0, (ns - 1).max(0));
                    let gk = *gc.get(usize::try_from(s).ok()?)?;
                    tick_round(lref + 1.0 * (gk - lref), sd, tick)
                }
                None => tgt,
            };
            (js, tg)
        }
        None => (
            ie + t.get(ie..)?.iter().take_while(|&&v| v < ta).count(),
            tgt,
        ),
    };
    // a taker exit fills at a print of its own aggressor side (`bm`); without the flags every print is one
    let side_ok = |k: usize| exit_side_ok(bm, k, sd);
    let last = n.checked_sub(1)?;
    let p_last = *p.get(last)?;
    let mut mfe = 0.0f64;
    let mut mae = 0.0f64;
    let kx;
    let xp;
    let how;
    let fee;
    // the print a stop order was sent at (the print itself fills it unless `tf.delay_ms` > 0)
    let mut kt_stop = 0usize;
    // `sb=1`: an exit order that arrives (and arms its stop) with the price already beyond it; the rest of a part-filled exit has had its stop armed all along
    let standing = start
        .is_none()
        .then(|| standing_stop(t, p, ie, sd, stop, ta.max(arm_t), &tf, bm))
        .flatten();
    if let Some(s) = standing {
        (kx, xp, how, fee, kt_stop) = (s.kx, s.px, HOW_STOP, TK, s.kt);
        let r = sd * (s.px - entry_p) / entry_p * 1e4;
        mfe = mfe.max(r);
        mae = mae.min(r);
    } else if j >= n {
        kx = last;
        xp = p_last;
        how = 3;
        fee = TK;
    } else if sd * (*p.get(j.checked_sub(1)?)? - tgt) > half {
        if let Some(k) = (j..n).find(|&q| side_ok(q)) {
            let pj = *p.get(k)?;
            kx = k;
            xp = tf.price(pj, sd);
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
            kx = last;
            xp = p_last;
            how = 3;
            fee = TK;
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
        // the time from which a triggered stop order fills (`tf.delay_ms` > 0); no second is crossed at once while it is in flight
        let mut pending: Option<i64> = None;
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
            if let (Some(si), None) = (sec, pending) {
                let su = usize::try_from(s).ok()?;
                let raw_in_grid = sec_of(tk, lat, w0) == s;
                if raw_in_grid && su >= 1 && si.send.get(su - 1).copied() == Some(k) {
                    let (lo, hi, end) = (*si.smin.get(su)?, *si.smax.get(su)?, *si.send.get(su)?);
                    let (x_tg, x_st) = if sd > 0.0 { (hi, lo) } else { (lo, hi) };
                    let ends = end > k
                        && ((stop > 0.0 && stop_hit(sd, stop, x_st)) || sd * (x_tg - tg) > half);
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
            if stop > 0.0 {
                if let Some(dl) = pending {
                    if tk >= dl && side_ok(k) {
                        found = Some((k, tf.price(pk, sd)));
                        stopped = true;
                        break;
                    }
                } else if tk >= arm_t && stop_hit(sd, stop, pk) {
                    kt_stop = k;
                    if tf.delay_ms > 0 || bm.is_some() {
                        pending = Some(tk.saturating_add(tf.delay_ms));
                        // the order fills at the first print of its own side from the trigger (the trigger print itself when it is one and there is no delay)
                        if tf.delay_ms == 0 && side_ok(k) {
                            found = Some((k, tf.price(pk, sd)));
                            stopped = true;
                            break;
                        }
                    } else {
                        found = Some((k, tf.price(pk, sd)));
                        stopped = true;
                        break;
                    }
                }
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
        kt: if how == HOW_STOP { kt_stop } else { kx },
        xp,
        how,
        net,
        mfe,
        mae,
        standing: standing.map(|s| s.at),
    })
}
