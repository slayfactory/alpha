//! TK-999 (`sk`, `skf`, `sre`): the stuck-position exit on a busy coin.
//!
//! The rule is a decision of the POSITION, clocked by the first lot's fill: `ke` = the UTC second of the fill (engine ms are counted from 01.09 00:00 UTC, so `ke = ms / 1000`),
//! `N = sk` seconds, the decision moment `tau = (ke + N + 1)·1000` ms (the end of the 1-s bar `ke + N`). At the FIRST trade with `ms >= tau` (event time only) a lot that is still open exits at market
//! (`ExitKind::StuckBusy`, generic exit path) iff all hold:
//!  1. the level was never touched;
//!  2. STUCK: no 1-s close of the bars `ke + 1 … ke + N` is `STUCK_FAV_BPS` or more in our favour (seconds without trades carry the previous close forward; bar `ke`'s close — the last trade of the fill
//!     second — is the carry of a first empty second), and the close of bar `ke + N` is not under the entry price (real close ≥ entry);
//!  3. BUSY (`skf = 1`): `X ≥ median(R)` and `X > 0`, with `X` = the taker-flow notional (aggressor on the trade's side: sellers for a short, buyers for a long) of the bars `ke + 1 … ke + N`, and `R` = all
//!     rolling `N`-s sums of the same flow over the bins `a0 … ke − 1`, `a0 = max(0, ke − 1800)` (the fill second excluded); fewer than one window — not busy. `skf = 0` — the state alone (the twin).
//!
//! Frame: the long frame (a short has negated prices); in our favour = the frame price rising; `p <= e` — at or under the entry (frame).
//!
//! Layout: the BUSY flag is a pure function of `(coin, ke, N, side, the tape)`; the state machine `SkCtx` (a few `i64`) is armed once per lot in `arm` (before the lot's move is computed, inside the
//! memoised computation: the tape is immutable, so the move stays a pure function of its memo key) from the tape up to the lot's own fill, then fed online by `Guard::on_trade` — no allocation, no
//! search per event. Lots 2, 3 and the far parts follow lot 1: they carry `SkCtx::follow = (fill ms, entry price)` of lot 1 and decide at the same `tau`; a lot filled at or after `tau` never evaluates.
//! Trades that the position loop does not hand to `Guard::on_trade` (an exit already in flight: latency window, standing limit order of the trail / return) are not seen by the machine.

use super::plan::LevelCtx;
use super::sigs::TSig;
use super::sim::Cursor;
use super::src::TradeSrc;
use super::DAY_MS;
use crate::breakout::data::{Sym, MIN_MS, SCALE};
use crate::breakout::params::ExitCfg;
use crate::breakout::trade::frac;
use crate::breakout::Side;
use std::sync::atomic::{AtomicBool, Ordering};

/// A 1-s close this far (bps of the entry price) in our favour breaks the «stuck» state (owner 11.12: 10 bps).
pub(super) const STUCK_FAV_BPS: i64 = 10;
/// The history of the BUSY flag: the 30 minutes before the fill second, seconds.
pub(super) const BUSY_HIST_S: i64 = 1800;
/// `sre`: the level stays alive for the re-entry this long after the exit, minutes.
pub(super) const SRE_WINDOW_MIN: usize = 60;
/// One bin (a second of flow) is capped here: sums of at most a few thousand bins stay far from the `i128` end (a real bin: price e8 ≤ 1e15 × quantity ≤ 1e19 ≈ 1e34 at the very most).
const BIN_CAP: i128 = i128::MAX / 8192;

/// The rule's state of one lot (`LevelCtx::sk`; `Guard::sk`). `tau = 0` — the rule is not armed (key off, quiet coin, no quantity, the lot filled at or after `tau`, or already decided).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SkCtx {
    /// Input (set by `run_tick` for lots 2, 3): the reference entry of the position — (fill ms, entry price in the frame) of lot 1; `None` — the lot's own entry.
    pub follow: Option<(i64, i64)>,
    /// Decision moment, engine ms; 0 — not armed.
    pub tau: i64,
    /// The reference entry price (frame, entry slippage included).
    pub e: i64,
    /// The current 1-s bar (`ms / 1000` of the last trade seen) and its close so far (frame).
    pub sec: i64,
    pub px: i64,
    /// The first and the last bar whose close is tested: `ke + 1`, `ke + N`.
    pub first_bar: i64,
    /// «Stuck» is broken: a tested close was `STUCK_FAV_BPS` in our favour, or the level was touched before the lot's fill.
    pub dead: bool,
}

impl SkCtx {
    /// «Stuck» at a bar close: the frame price is not `STUCK_FAV_BPS` or more above the entry (`close < e + |e|·10/10000`, integer).
    #[inline]
    fn stuck_close(&self, close: i64) -> bool {
        let d = (i128::from(self.e.abs()) * i128::from(STUCK_FAV_BPS) / 10_000) as i64;
        close < self.e.saturating_add(d)
    }

    /// A trade `p` (frame) at `ms`. The state is advanced; `true` — the decision trade (`ms >= tau`) and the position exits. The caller has checked that the level is untouched; `tau` is cleared
    /// on the decision (and by the caller once the level is touched), after which the machine costs one comparison per trade.
    #[inline]
    pub(super) fn step(&mut self, ms: i64, p: i64) -> bool {
        let sec = ms.div_euclid(1000);
        if sec > self.sec {
            // the bars `self.sec … sec − 1` are closed, all at `self.px` (an empty second carries the previous close)
            let last_bar = self.tau / 1000 - 1;
            let (a, b) = (self.sec.max(self.first_bar), (sec - 1).min(last_bar));
            if a <= b && !self.stuck_close(self.px) {
                self.dead = true;
            }
            if ms >= self.tau {
                // the first trade at or after `tau`: bar `ke + N` is closed at `self.px`
                let fire = !self.dead && self.px <= self.e;
                self.tau = 0;
                return fire;
            }
            self.sec = sec;
        }
        self.px = p;
        false
    }
}

/// Pure core of the BUSY flag. `bins[0..hist]` — the flow of the seconds `a0 … ke − 1`, `bins[hist]` — the fill second (excluded), `bins[hist + 1 ..= hist + n]` — the seconds `ke + 1 … ke + n`.
/// Busy iff there is at least one rolling window (`hist ≥ n`), `X = Σ bins[hist + 1 ..= hist + n] > 0` and `X ≥ median` of the `hist − n + 1` rolling `n`-sums of the history
/// (an even count — the mean of the two middle ones: `2X ≥ m1 + m2`).
pub(super) fn busy_core(bins: &[i128], hist: usize, n: usize) -> bool {
    if n == 0 || hist < n || bins.len() < hist + 1 + n {
        return false;
    }
    let x: i128 = bins[hist + 1..hist + 1 + n].iter().sum();
    if x <= 0 {
        return false;
    }
    let mut roll: Vec<i128> = Vec::with_capacity(hist - n + 1);
    let mut w: i128 = bins[..n].iter().sum();
    roll.push(w);
    for (add, drop) in bins[n..hist].iter().zip(&bins[..hist - n]) {
        w += add - drop;
        roll.push(w);
    }
    roll.sort_unstable();
    let c = roll.len();
    let (m1, m2) = if c % 2 == 1 {
        (roll[c / 2], roll[c / 2])
    } else {
        (roll[c / 2 - 1], roll[c / 2])
    };
    2 * x >= m1 + m2
}

fn pow10(k: u8) -> i128 {
    10i128.pow(u32::from(k))
}

static QTY_WARNED: AtomicBool = AtomicBool::new(false);

/// The flow of every second `a0 … last` (bin `i` = second `a0 + i`): `Σ price × quantity` of the trades whose `bm == flow_bm` (the aggressor on the position's side: `bm = true` — a seller aggressor —
/// for a short), as an integer in units of `1e-8 · 10^-qty_dec(max over the days)` of the quote currency. `None` — a day has trades but no quantities (the flag is unknown).
fn flow_bins(
    src: &dyn TradeSrc,
    coin: &str,
    flow_bm: bool,
    a0: i64,
    last: i64,
) -> Option<Vec<i128>> {
    let mut bins = vec![0i128; (last - a0 + 1).max(0) as usize];
    let (lo_ms, hi_ms) = (a0 * 1000, (last + 1) * 1000);
    let (d0, d1) = ((lo_ms / DAY_MS) as usize, ((hi_ms - 1) / DAY_MS) as usize);
    let mut days = Vec::with_capacity(3);
    for d in d0..=d1 {
        match src.qty_day(coin, d) {
            Some(x) if x.qty.len() == x.ticks.len() => days.push((d, x)),
            Some(_) => return None,
            None => {
                if src.day(coin, d).is_some_and(|v| !v.is_empty()) {
                    if !QTY_WARNED.swap(true, Ordering::Relaxed) {
                        eprintln!("sk: no quantity block for {coin} day {d}: the rule is off for the entries that need it");
                    }
                    return None;
                }
            }
        }
    }
    let dec_max = days.iter().map(|(_, x)| x.qty_dec).max().unwrap_or(0);
    for (d, x) in &days {
        let base = *d as i64 * DAY_MS;
        let scale = pow10(dec_max - x.qty_dec);
        let from = x
            .ticks
            .partition_point(|t| base + i64::from(t.off()) < lo_ms);
        for (t, &q) in x.ticks[from..].iter().zip(&x.qty[from..]) {
            let ms = base + i64::from(t.off());
            if ms >= hi_ms {
                break;
            }
            if t.bm() != flow_bm {
                continue;
            }
            // price e8 × quantity × scale; saturating, then capped per bin (see `BIN_CAP`)
            let v = i128::from(t.px)
                .saturating_mul(i128::from(q))
                .saturating_mul(scale)
                .min(BIN_CAP);
            let b = &mut bins[(ms / 1000 - a0) as usize];
            *b = (*b + v).min(BIN_CAP);
        }
    }
    Some(bins)
}

/// The BUSY flag of the fill second `ke` for window `n`: 1 busy, 2 quiet (including a history shorter than `n`), 0 unknown (no quantity).
pub(super) fn busy_flag(src: &dyn TradeSrc, coin: &str, flow_bm: bool, ke: i64, n: i64) -> u8 {
    let a0 = (ke - BUSY_HIST_S).max(0);
    let hist = (ke - a0) as usize;
    if n <= 0 || hist < n as usize {
        return 2;
    }
    match flow_bins(src, coin, flow_bm, a0, ke + n) {
        None => 0,
        Some(b) => {
            if busy_core(&b, hist, n as usize) {
                1
            } else {
                2
            }
        }
    }
}

/// Arms the rule for a lot filled at `entry_ms` at the frame price `p0` (entry slippage `entry_slip_bps`): returns the level context with `sk` filled (default — the rule is off for this lot).
/// Called inside the memoised computation of the lot's move (`sim_fill_mem1`) or by `simulate_tick`; reads the tape (the BUSY flag — cached per run by `MoveMemo::busy`).
pub(super) fn arm(
    src: &dyn TradeSrc,
    coin: &str,
    side: Side,
    ex: &ExitCfg,
    lc: LevelCtx,
    (entry_ms, p0, entry_slip_bps): (i64, i64, i64),
) -> LevelCtx {
    if ex.sk <= 0 {
        return lc;
    }
    let s = side.s();
    let own_e = p0 + frac(p0.abs(), entry_slip_bps, 10_000);
    let (ref_ms, ref_e) = lc.sk.follow.unwrap_or((entry_ms, own_e));
    let ke = ref_ms.div_euclid(1000);
    let tau = (ke + ex.sk + 1) * 1000;
    // a lot filled at or after the decision moment never evaluates the rule
    if ref_ms < 0 || entry_ms < 0 || entry_ms >= tau {
        return lc;
    }
    let flow_bm = side == Side::Short;
    if ex.skf == 1 {
        let key = (coin.into(), ke, ex.sk, flow_bm);
        let busy = match src.move_memo() {
            Some(m) => m.busy(key, &mut || busy_flag(src, coin, flow_bm, ke, ex.sk)),
            None => busy_flag(src, coin, flow_bm, ke, ex.sk),
        };
        if busy != 1 {
            return lc;
        }
    }
    // the tape from the start of the fill second up to this lot's own fill: the carry close of bar `ke`, and — for a lot 2 that fills later — the closes of the first bars and a touch of the level
    let lo = ke * 1000;
    let day = (lo / DAY_MS) as usize;
    let base = day as i64 * DAY_MS;
    let idx = src
        .day(coin, day)
        .map_or(0, |v| v.partition_point(|x| base + i64::from(x.off()) < lo));
    let mut sk = SkCtx {
        follow: lc.sk.follow,
        tau,
        e: ref_e,
        sec: ke,
        px: s * p0,
        first_bar: ke + 1,
        dead: false,
    };
    let mut cur = Cursor::new(src, coin, day, idx);
    while let Some((ms, px, _)) = cur.next_tick() {
        if ms > entry_ms {
            break;
        }
        let p = s * px;
        // a touch strictly after the reference fill (the reference lot reads the tape from its fill on)
        if ms > ref_ms && p >= lc.lp {
            sk.dead = true;
        }
        let _ = sk.step(ms, p);
    }
    LevelCtx { sk, ..lc }
}

/// `sre` with `srm = 0`: the re-entry signal AT THE ENTRY LINE after a stuck-position exit at `exit_ms` (the position's last exit) of the signal `sg` (a zone signal: `lx = 0`, `zone > 0`, an ordinary level).
/// The zone line `E` (frame) = `lp − zone·|lp|` (the same width the signal was taken with: the entry zone is `[E, lp)`). Walking the trades after the exit (event time only, no later than `SRE_WINDOW_MIN`
/// minutes): `outside` = the last trade at or before the exit is beyond `E` (frame price `< E`); a trade at or beyond the level (`p ≥ lp`) before the trigger — the level is reached, no re-entry; a trade
/// beyond `E` sets `outside`; the first trade at or inside `E` (and short of the level) with `outside` is the trigger (a fresh approach: price that stays inside the zone from the exit on has not approached
/// anything). The signal is a copy of `sg` at that trade (`ms`, `day`, `idx`, `t`, `dist`; `ws` = came from outside), entered by the normal path (`entry_decision`).
pub(in crate::breakout) fn reentry_sig(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sg: &TSig,
    exit_ms: i64,
) -> Option<TSig> {
    if sg.lx != 0 || sg.zone <= 0 || sg.sw.case != 0 || sg.lp == 0 {
        return None;
    }
    let s = side.s();
    let e_line = sg.lp - crate::breakout::tick::mul_div(sg.lp.abs(), sg.zone, SCALE) as i64;
    let end_ms = exit_ms + SRE_WINDOW_MIN as i64 * MIN_MS;
    let mut outside = false;
    let d0 = (exit_ms.max(0) / DAY_MS) as usize;
    let d1 = (end_ms / DAY_MS) as usize;
    for d in d0..=d1.min(crate::breakout::data::DAYS_TOTAL - 1) {
        let Some(v) = src.day(&sym.name, d) else {
            continue;
        };
        let base = d as i64 * DAY_MS;
        // the first trade strictly after the exit; the last one at or before it gives the start state
        let from = v.partition_point(|x| base + i64::from(x.off()) <= exit_ms);
        if d == d0 && from > 0 {
            outside = s * v[from - 1].px < e_line;
        }
        for (i, tk) in v.iter().enumerate().skip(from) {
            let ms = base + i64::from(tk.off());
            if ms > end_ms {
                return None;
            }
            let p = s * tk.px;
            if p >= sg.lp {
                return None;
            }
            if p < e_line {
                outside = true;
            } else if outside {
                let dist = crate::breakout::tick::mul_div(sg.lp - p, SCALE, sg.lp.abs()) as u32;
                return Some(TSig {
                    ms,
                    day: d as u16,
                    idx: i as u32,
                    t: (ms / MIN_MS) as u32,
                    dist,
                    ws: true,
                    ..*sg
                });
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "stuck_tests.rs"]
mod tests;
