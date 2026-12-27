//! TK-1125, decision card В-351: the signal exits of a position that race or replace the take: the MACD exit and the baselines it must beat (owner: «давай внедрять выход по макди с периодом макди 0.25» · «с дефолтной настройкой 2 39 15» · «выход по первому грасному на гистаграме, либо при смене тренда на зеленых»;
//! the baselines and the bar timing: the turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-21-macd-exit.md` §§ 3, 8.2 - 8.4).
//!
//! The series: the prints of the coin's tape are cut into bars of `w` ms (`(t - off) div w`, `w` = the bar length `mw`, 250 by default (the stored books) or 100 (owner: «Может попробуем макди 0.1с сделать?»); `off` = the bucket offset `mo`,
//! 0 on the epoch grid, `0 <= off < w`); the close of a bar is its LAST print; a bar without a print repeats the previous close (forward fill, a "silent" bar).
//! MACD(fast, slow, signal) is the textbook one on those closes: `macd = EMA_fast - EMA_slow`, `signal = EMA_signal(macd)`, `hist = macd - signal`, every EMA `e += 2 / (n + 1) (x - e)` from the first close (`adjust = False`).
//! A bar is RED when `hist < 0`, GREEN when `hist > 0` (exactly 0 is neither).
//!
//! The rules, for a SHORT (`sd < 0`; a LONG is the mirror image: red <-> green, `<` <-> `>`):
//! * R: the first red bar after the entry;
//! * G: the first green bar lower than the previous green bar (the trend of the greens turns; the previous bar may be the one before the entry);
//! * T, the MACD as a trail (owner: «а можно использовать макди как трейл! ... тянем до нуля макди условно. Но если идёт дальше в другую сторону то тянем!!»): wait until the histogram turns red (in the position's favour), hold while it stays red, exit at the first bar whose
//!   histogram is back at >= 0 (a long: wait for green, hold while green, exit at <= 0);
//! * P, the peak of the trend in the position's favour (decision В-354, owner: «выход должжен был быть как только тренд зеленых прервется» · «да идея пика была такаова, что сначала из зоны выходим в ноль, потом в
//!   противоположной идет тренд, и когда в противоположной тренд нарушается - то выход»): ARMED when the histogram crosses zero into the position's favour (a bar at or after the fill's bar in the favourable colour,
//!   a long's green, while the bar before it is not; an entry already in the favourable colour waits for a new cross), then the first bar lower than the bar before it fires (a long: the first green bar lower than the previous green bar;
//!   a bar that falls from a rising green straight to <= 0 is lower too and fires). The stored G fires on the colour AGAINST the position weakening, before any cross: P is not G.
//!   Labels of a P exit (closed bars only, `Shape::brk`): the breaks of the trend from the exit's own one to the end of the favourable run (each a P trigger), whether the exit's break was a one-bar dip
//!   (the next bar back above the bar before it) and whether the trend made a new high before the run ended (the owner: «но еще неясно как это будет работать с 0.1 тк там тренд будет менее устойчивым»).
//!
//! * Z, two settings (H-465, owner: «до середины макди - одни настройки а после середины, именно на трейле другие настройки, чуть пошире» · «середина это 0 да. смена цвета»): rule P with a second set (`zf` / `zs` / `zg`).
//!   The first set F (`mf` / `ms` / `mg`) finds the middle, P's arming cross; from the next bar on only the second set S is read, whatever its colour: the first bar of S lower than the bar before it fires (`zx=1`: S must turn
//!   to the position's favour and fires when it is back at zero, rule T read from the middle). With S = F and `zx=0` it is rule P bit for bit. The labels of the run after the exit are S's.
//!
//! State exit keys (TK-1125, owner «таймер мне совсем не нравится. лучше макди покрути или еще какие такие идеи индикаторные, или какую нибудь синтетику сам умную придумай …», В-363 «запрещено пользоваться пересидкой как взломом системы»; all off by default, rule `mr=P` on closed bars):
//! * `pn=N`: rule P fires on the N-th weaker bar in a row (the first is P's own break, from a bar in the position's favour; each next one is lower than the one before; any other bar resets). `pn=1` is rule P.
//! * `mq=f`: the first set reads the flow MACD: the same histogram over the cumulative signed taker $ (buy +, sell -) instead of the price (periods `mf` / `ms` / `mg`, owner's test 16 / 64 / 32); `zq=f`: the second set reads it.
//! * `hs=1`, state handover. The state is the POSITION's: every lot of the side filled before the end of the break bar and not yet left, the mean of their results if all left at that close, each weighted by the dollars really filled
//!   (the share `fc` granted; a lot with nothing filled is not a lot), which is the result against the size-weighted average entry; maker fee in, taker fee and `HS_TICKS` ticks out. It is read at the break of a lot's first set (the `pn`-th weaker bar); the lots armed by the same cross break on the same bar and read the same
//!   average. At or below zero: leave, exactly as rule P. Above zero: hand over to the second exit, one of: the second set (`zf` / `zs` / `zg`: the first bar, from the break bar on, where it has `zn` weaker bars in a row, counted
//!   from the entry on, `zn=1` = lower than the bar before, any colour; or with `zx=1` is back at zero after the position's favour), or `hh=<ms>`, a fixed extra hold (`hh=0` = leave at once, rule P lot for lot). The stop and the end
//!   of the tape stay. A lot not yet armed when a sibling breaks keeps its own rule P and reads the state at its own break (as rule P holds it today).
//!   Counting: `zn` counts from the lot's own entry, so the break bar can be the first of the three; `hh` counts from the break (for a joined lot: from its join bar).
//! * A lot filled after the handover joins the handed position: at the close of its fill bar the state is read again on the new average, at or below zero ALL leave; above zero it leaves with the second exit (`hs.joined`).
//! * `hx=1` strict: a handed position leaves at the first bar close at which it is at or below zero.
//! * `hl=1`: the state is each lot's own (no average, no joining): the reading for one order at a time.
//!   A fill that arrives before an open lot's decision changes what it reads, so the engine walks that lot again (`engine.rs`): a decision uses the lots filled before its bar's end and nothing later.
//!
//! "After the entry": the bars that START after the fill's print (the fill's own bar is never a signal bar; `mb` skips that many more). A bar is read when it ENDS: the decision is made at the END of the bar, `E = (b + 1) w + off`, the order reaches the book `lat` ms later
//! and fills as a taker at the first print at or after `E + lat` (the print's price, the taker fee). Nothing at or after `E` goes into the bar: the bar is built from the prints before `E`; the first print of a later bar proves it over, and the fill is never earlier than that print.
//! The tape of the window holds no aggressor side, so a print of either side fills the exit (the record asks for the order's side: not modelled).
//!
//! The baselines (`mk`): `t` the timer T_k, a market exit at the end of the bar `k` bars after the fill's bar (`mn` = k; k = 0 is the end of the fill's own bar); `d` the first bar close below (short) / above (long) the close of the fill's bar;
//! `p` a maker limit at `mp` percent from the entry price in the position's favour (rounded to the tick, the walk's rule) - filled by a print through it by more than half a tick, taker at the print when it was already through at the arrival.
//! Costs: `ml` the exit order's delay in ms (default: the engine's), `mt` ticks of slippage against the position on a taker exit.
//!
//! The EMAs warm up from the tape before the entry: from `WARM_MULT x max(slow, signal)` buckets before the fill's bar (or the tape's first print if it starts later). A seed counts `(1 - 2 / (n + 1))^(40 n) < e^-80` in the series at the entry:
//! the same numbers as a warm-up from the window's first print (test `warm_start_equals_the_full_tape`), a few hundred prints per position instead of a window's worth. The state is never reset at the fill.
//!
//! Modes (`mx`): `Only` replaces the take (the resting limit at the live centre) by the exit (no signal: the end of the tape, `how` 3); `OrTake` runs both and the earlier print wins (a tie is the take's: it rests in the book before the signal).
//!
//! Shape of the series (`Shape`, one per lot; labels only, the turbo-critic's M1 - M4 and the first measures; the owner chooses a setting by the look of the histogram as well as by the money). The hook for more: a field of `Shape`, its column in `Shape::COLS` / `Shape::tsv`, one line in `shape_of`.

use std::collections::HashMap;
use std::hash::BuildHasherDefault;

use super::engine::FxHasher;
use super::filter::tick_round;
use super::macd_events::{EvCfg, EvState, EventMemo};
use super::riskexit::{RrCfg, RrForm, HOW_RR_TGT, HOW_RR_WEAK, TOUCHES};
use super::walk::{
    exit_side_ok, standing_stop, stop_hit, taker_fill_at_bm, Exit, StopCfg, TakerFill, HOW_STOP,
    MK, TK,
};
use crate::wickwalk::num::f64_from_i64;

/// The bar of the series by default, ms (`mw`; every stored book).
pub const BUCKET_MS: i64 = 250;
/// The bar lengths `mw` may take, ms (125 and 500: TK-1125, the time-bar controls of the event bars).
pub const BAR_MS_ALLOWED: [i64; 4] = [100, 125, BUCKET_MS, 500];
/// `how` of a lot closed by a signal exit: 30 MACD, 31 timer, 32 first lower close, 33 fixed target (the other codes: 0 live centre, 1 target through at arrival, 3 end of tape, 21 netted by an opposite fill).
pub const HOW_MACD: u8 = 30;
pub const HOW_TIMER: u8 = 31;
pub const HOW_LOW: u8 = 32;
pub const HOW_TGT: u8 = 33;
/// The ticks of slippage the state at the break is charged (`hs`).
const HS_TICKS: f64 = 2.0;
const HOW_END: u8 = 3;
/// A strategy exit of the signal family (it re-arms the rung like a take does).
#[must_use]
pub fn is_signal_how(h: u8) -> bool {
    (HOW_MACD..=HOW_TGT).contains(&h) || (HOW_RR_TGT..=HOW_RR_WEAK).contains(&h)
}
/// Rule bits: R (the first bar of the colour in the position's favour), G (the bar of the colour against it for the second time, lower than the one before).
pub const RULE_R: u8 = 1;
pub const RULE_G: u8 = 2;
/// Rule bit T: the MACD trail.
pub const RULE_T: u8 = 4;
/// Rule bit P: the peak, armed by the zero cross into the position's favour (В-354); also its `Shape::kind`.
pub const RULE_P: u8 = 8;
/// The warm-up in bars is this times the longer of the slow and the signal period.
pub const WARM_MULT: i64 = 40;
/// The same for event bars, times the slow period (protocol § 2: 1 040 bars at 12 / 104 / 42; what is left of the seed there is e^-20): the coin's quiet hours give few of them.
pub const EVENT_WARM_MULT: i64 = 10;
/// `Shape::kind`: 0 none (the take or the end of the tape), 1 R, 2 G, 3 timer, 4 first lower close, 5 target, 6 T, 8 P, 255 not computed.
pub const KIND_TIMER: u8 = 3;
pub const KIND_LOW: u8 = 4;
pub const KIND_TGT: u8 = 5;
pub const KIND_T: u8 = 6;
/// `Shape::kind` of an exit by the second rule after the state handover (`hs`); an exit at the break itself stays `RULE_P`.
pub const KIND_HAND: u8 = 9;
/// `Shape::kind` of a lot on event bars without the history of the warm-up: its stop only.
pub const KIND_COLD: u8 = 10;
/// The first pullback of the capture measure lasts at most this long after the fill, ms.
const PULLBACK_MS: i64 = 60_000;

/// The second set of a two-setting exit (`zf` / `zs` / `zg`): the periods read after the middle, and what ends the trail (`zx`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecondSet {
    pub fast: u32,
    pub slow: u32,
    pub sig: u32,
    /// false = the first lower bar; true = back at zero after the favourable colour
    pub zero: bool,
}

/// What the signal does to the exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MacdMode {
    /// no signal exit: the stored exits (the default, every stored book)
    Off,
    /// the signal exit replaces the take
    Only,
    /// the signal exit or the take, whichever comes first
    OrTake,
}

/// Which signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitKind {
    /// the MACD histogram on bars of `mw` ms (`mr` rule, `mf` / `ms` / `mg` periods)
    Macd,
    /// the timer T_k (`mn`)
    Timer,
    /// the first bar close below (short) / above (long) the close of the fill's bar
    Low,
    /// a maker limit `mp` percent from the entry price in the position's favour
    Target,
}

/// The signal exit's settings (Extras keys): `mx` mode, `mk` kind, `mr` rule, `mf` / `ms` / `mg` periods, `mb` bars skipped, `mo` bucket offset ms, `mw` bar length ms, `mn` timer bars, `mp` target percent, `ml` exit delay ms, `mt` slippage ticks, `mi` intrabar, `sl` the stop's own extra delay ms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MacdCfg {
    pub mode: MacdMode,
    pub kind: ExitKind,
    pub rule: u8,
    pub fast: u32,
    pub slow: u32,
    pub sig: u32,
    pub skip: u32,
    pub off_ms: i64,
    /// `mw`: the bar of the series, ms (`BUCKET_MS` = 250 for every stored book, or 100)
    pub bar_ms: i64,
    pub timer_k: u32,
    pub tgt_pct: f64,
    /// the exit order's delay, ms; -1 = the engine's `lat`
    pub lat_ms: i64,
    /// `md`: the signal's order is sent this many ms after the decision, on top of `lat_ms`; the stop's order keeps `lat_ms` (H-465: «the same break, held longer»); 0 = every stored book
    pub sig_delay_ms: i64,
    /// `sl`: the stop's order waits this many ms on top of `lat_ms` (0 with `ml` -1); the trigger does not move, and a signal that fills first still wins; 0 = every stored book
    pub stop_lat_ms: i64,
    /// `sb`: the stop armed with the price already beyond it fires at once (`walk::standing_stop`); false = at the next print beyond it (every stored book)
    pub stop_standing: bool,
    pub slip: u32,
    /// `pa`: a lot that enters when the last closed bar is already in its favourable colour is armed at once (rule P then fires on the first later bar lower than the bar before it, instead of waiting for the next cross)
    pub armed_at_entry: bool,
    /// `mi`: evaluate the MACD rules on every print with the forming bar's provisional close instead of on the closed bars (owner «портит наверно если по закрытым свечам, верно?»)
    pub intrabar: bool,
    /// the second set of the two-setting exit (rule P only, closed bars); `None` = one set, every stored book
    pub second: Option<SecondSet>,
    /// `rn`: a rung is re-armed only on a new impulse, i.e. after a print at or through the live centre that follows the exit (В-361; the definition is ours); false = at the print after the exit (the stored engines)
    pub renew: bool,
    /// `hs`: the state handover at the first set's break
    pub handover: bool,
    /// `pn` / `zn`: the weaker bars in a row the first / the second set's rule needs (1 = rule P)
    pub count: u32,
    pub count2: u32,
    /// `mq` / `zq`: the first / the second set reads the flow (cumulative signed taker $) instead of the price
    pub flow: bool,
    pub flow2: bool,
    /// `hh`: the fixed extra hold after the break of a position in plus, ms (-1 = none; control only)
    pub hold_ms: i64,
    /// `hx`: a handed position leaves at the first bar close in minus
    pub strict: bool,
    /// `hl`: the state is each lot's own
    pub own_state: bool,
    /// the stop with a grace window (TK-1125 combos): derived from the Extras keys `ihs` / `sr` / `sg` (never printed from here); `StopCfg::OFF` = run K's own stop or none
    pub stop: StopCfg,
    /// the exits tied to the risk (`rt` / `rx`, `riskexit.rs`); `RrCfg::OFF` = none
    pub rr: RrCfg,
    /// `ck` / `cs`: the bars close by the market's events (`macd_events.rs`); `EvCfg::OFF` = time bars
    pub ev: EvCfg,
}

impl MacdCfg {
    /// The stored engines: no signal exit; the periods are the owner's default 2 / 39 / 15 so that `mx=1` alone means that setting.
    pub const OFF: MacdCfg = MacdCfg {
        mode: MacdMode::Off,
        kind: ExitKind::Macd,
        rule: RULE_R,
        fast: 2,
        slow: 39,
        sig: 15,
        skip: 0,
        off_ms: 0,
        bar_ms: BUCKET_MS,
        timer_k: 0,
        tgt_pct: 1.0,
        lat_ms: -1,
        sig_delay_ms: 0,
        stop_lat_ms: 0,
        stop_standing: false,
        slip: 0,
        intrabar: false,
        second: None,
        renew: false,
        handover: false,
        count: 1,
        count2: 1,
        armed_at_entry: false,
        flow: false,
        flow2: false,
        hold_ms: -1,
        strict: false,
        own_state: false,
        stop: StopCfg::OFF,
        rr: RrCfg::OFF,
        ev: EvCfg::OFF,
    };

    #[must_use]
    pub fn on(&self) -> bool {
        self.mode != MacdMode::Off
    }

    /// `ck` / `cs` go with the forms built for them alone: the signal replaces the take, rule P with one set on closed price bars, no risk form but `rx=b`.
    pub fn check_events(&self) -> anyhow::Result<()> {
        self.ev.check()?;
        let plain = self.mode == MacdMode::Only
            && self.kind == ExitKind::Macd
            && self.rule == RULE_P
            && !self.intrabar
            && self.off_ms == 0
            && self.bar_ms == BUCKET_MS
            && self.second.is_none()
            && !self.handover
            && self.count == 1
            && self.count2 == 1
            && !self.flow
            && !self.flow2
            && self.hold_ms == -1
            && !self.strict
            && !self.own_state
            && !self.armed_at_entry
            && matches!(self.rr.form, RrForm::Off | RrForm::Base);
        if self.ev.on() && !plain {
            anyhow::bail!("extras ck / cs: event bars are built for mx=1, mr=P on closed bars, one price set, rx=b or no risk exit; no mo, mw, mi, mk, zf, hs, pn, zn, mq, zq, hh, hx, hl, pa");
        }
        Ok(())
    }

    /// The exit is one of the state exit keys (`hs`, `pn`, `mq`): the scan of `keyed` instead of the stored rules.
    #[must_use]
    pub fn keyed(&self) -> bool {
        self.handover || self.count > 1 || self.flow
    }

    /// The cell reads the prints' $ and aggressor side.
    #[must_use]
    pub fn needs_flow(&self) -> bool {
        self.flow || self.flow2
    }

    /// The warm-up, bars (only the MACD reads the tape before the fill's bar).
    #[must_use]
    pub fn warm_buckets(&self) -> i64 {
        if self.kind == ExitKind::Macd {
            let z = self.second.map_or(0, |z| z.slow.max(z.sig));
            WARM_MULT * i64::from(self.slow.max(self.sig).max(z))
        } else {
            0
        }
    }

    /// The rule as letters: `R`, `G`, `T`, `P` or a union of them in this order.
    #[must_use]
    pub fn rule_name(&self) -> &'static str {
        match self.rule & 15 {
            1 => "R",
            2 => "G",
            3 => "RG",
            4 => "T",
            5 => "RT",
            6 => "GT",
            7 => "RGT",
            8 => "P",
            9 => "RP",
            10 => "GP",
            11 => "RGP",
            12 => "TP",
            13 => "RTP",
            14 => "GTP",
            _ => "RGTP",
        }
    }
}

/// The three EMAs of the MACD, one bar at a time.
#[derive(Clone, Copy, Debug)]
pub struct MacdState {
    af: f64,
    asl: f64,
    ag: f64,
    ef: f64,
    es: f64,
    eg: f64,
    init: bool,
}

fn alpha(n: u32) -> f64 {
    2.0 / (f64::from(n) + 1.0)
}

impl MacdState {
    #[must_use]
    pub fn new(fast: u32, slow: u32, sig: u32) -> MacdState {
        MacdState {
            af: alpha(fast),
            asl: alpha(slow),
            ag: alpha(sig),
            ef: 0.0,
            es: 0.0,
            eg: 0.0,
            init: false,
        }
    }

    /// The histogram the next bar would have if its close were `x`, the state untouched (the forming bar's provisional value).
    #[must_use]
    pub fn peek(&self, x: f64) -> f64 {
        let mut c = *self;
        c.push(x)
    }

    /// One bar's close in; the histogram out. The first bar seeds the EMAs with its close (macd 0, signal 0, hist 0).
    pub fn push(&mut self, x: f64) -> f64 {
        self.push_full(x).2
    }

    /// The same step with the three numbers of the bar: `(macd, signal, hist)` (the page of the trades draws the series; `push` is its histogram).
    pub fn push_full(&mut self, x: f64) -> (f64, f64, f64) {
        if !self.init {
            self.init = true;
            self.ef = x;
            self.es = x;
            self.eg = 0.0;
            return (0.0, 0.0, 0.0);
        }
        self.ef += self.af * (x - self.ef);
        self.es += self.asl * (x - self.es);
        let m = self.ef - self.es;
        self.eg += self.ag * (m - self.eg);
        (m, self.eg, m - self.eg)
    }
}

/// The bar of time `t` on the grid of `w`-ms bars shifted by `off`.
#[inline]
#[must_use]
pub fn bar_of(t: i64, off: i64, w: i64) -> i64 {
    (t - off).div_euclid(w)
}

/// The end of bar `b` of the grid of `w`-ms bars shifted by `off`, ms.
#[inline]
#[must_use]
pub fn bar_end(b: i64, off: i64, w: i64) -> i64 {
    (b + 1) * w + off
}

/// The completed bars of the tape from print `k0` on: for every bar that a later print proves over, `f(bar, close, k, silent)` with `k` the print that completed it (the first print of a later bar) and `silent` true for a bar without a print of its own
/// (it repeats the close). The bar of the last print read never completes. `f` returns true to stop. Prints `k0 ..= k_end` are read; the bars are `w` ms long, shifted by `off`.
pub fn each_bar(
    t: &[i64],
    p: &[f64],
    off: i64,
    w: i64,
    k0: usize,
    k_end: usize,
    mut f: impl FnMut(i64, f64, usize, bool) -> bool,
) {
    let (Some(&t0), Some(&p0)) = (t.get(k0), p.get(k0)) else {
        return;
    };
    let mut cur = bar_of(t0, off, w);
    let mut close = p0;
    // the first time past the current bar: one compare per print, a division only for the print that passes it
    let mut end = bar_end(cur, off, w);
    let hi = k_end.saturating_add(1).min(t.len());
    for k in k0 + 1..hi {
        let (Some(&tk), Some(&pk)) = (t.get(k), p.get(k)) else {
            return;
        };
        if tk >= end {
            let b = bar_of(tk, off, w);
            for gb in cur..b {
                if f(gb, close, k, gb > cur) {
                    return;
                }
            }
            cur = b;
            end = bar_end(cur, off, w);
        }
        close = pk;
    }
}

/// The end of bar `gb`, the time its decision is taken: the grid's (`bar_end`), or on event bars the time of the print that closed it (the one before `kc`).
#[inline]
fn end_of(cfg: &MacdCfg, t: &[i64], gb: i64, kc: usize) -> i64 {
    if cfg.ev.on() {
        t.get(kc.wrapping_sub(1)).copied().unwrap_or(i64::MAX)
    } else {
        bar_end(gb, cfg.off_ms, cfg.bar_ms)
    }
}

/// The first print of the warm-up: `warm_buckets` bars before the fill's bar `b0`.
#[must_use]
pub fn warm_start(t: &[i64], b0: i64, cfg: &MacdCfg) -> usize {
    let ws = (b0 - cfg.warm_buckets()) * cfg.bar_ms + cfg.off_ms;
    t.partition_point(|&v| v < ws)
}

/// The histogram of one set of periods over the bars of a window's tape from one first print on: what every lot with that warm-up reads (the rule, the side, the stop and the mode of a cell never enter the EMAs).
/// Extended only as far as a lot asks; the bars are those of `each_bar` from that print, the pushes those of `MacdState`, so every number has the same bits.
struct Series {
    st: MacdState,
    /// the bar being built, its last print's price and the next print to read
    cur: i64,
    close: f64,
    next: usize,
    /// bars before `from` only warm the EMAs and are not kept; `first` = the bar of `h[0]`
    from: i64,
    first: i64,
    h: Vec<f64>,
    /// the print that completed each kept bar
    kc: Vec<u32>,
}

impl Series {
    fn new(t: &[i64], p: &[f64], key: &SeriesKey, from: i64) -> Option<Series> {
        let (k0, fast, slow, sig, w, off, _) = *key;
        let cur = bar_of(*t.get(k0)?, off, w);
        Some(Series {
            st: MacdState::new(fast, slow, sig),
            cur,
            close: *p.get(k0)?,
            next: k0 + 1,
            from,
            first: cur.max(from),
            h: Vec::new(),
            kc: Vec::new(),
        })
    }

    /// The series over event bars already built: `closes` = their closing prints in the history `p`, whose print `off` is the window's first. A kept bar's completing print is the one after its closing print
    /// (in the window's tape), so its close and the first print an order may fill read as on time bars. Never read on (`next`).
    fn events(p: &[f64], off: usize, closes: &[u32], cfg: &MacdCfg, from: i64) -> Series {
        let mut st = MacdState::new(cfg.fast, cfg.slow, cfg.sig);
        let (mut h, mut kc) = (Vec::new(), Vec::new());
        let mut close = 0.0;
        for (&j, i) in closes.iter().zip(0i64..) {
            let Some((&x, j)) = usize::try_from(j)
                .ok()
                .and_then(|j| p.get(j).map(|x| (x, j)))
            else {
                break;
            };
            close = x;
            let v = st.push(x);
            if i >= from {
                h.push(v);
                kc.push(u32::try_from((j + 1).saturating_sub(off)).unwrap_or(u32::MAX));
            }
        }
        Series {
            st,
            cur: 0,
            close,
            next: usize::MAX,
            from,
            first: from,
            h,
            kc,
        }
    }

    /// Reads on to the next print that passes the current bar and takes the bars it completes; false when the tape ends first.
    fn advance(&mut self, t: &[i64], p: &[f64], off: i64, w: i64) -> bool {
        let end = bar_end(self.cur, off, w);
        let mut k = self.next;
        let n = t.len().min(p.len());
        let Some(rest) = t.get(k..n) else {
            return false;
        };
        let ahead = rest.iter().position(|&v| v >= end);
        let skip = ahead.unwrap_or(rest.len());
        if skip > 0 {
            if let Some(&c) = p.get(k + skip - 1) {
                self.close = c;
            }
        }
        k += skip;
        self.next = k;
        let (Some(_), Some(&tk), Some(&pk), Ok(kc)) = (ahead, t.get(k), p.get(k), u32::try_from(k))
        else {
            return false;
        };
        let b = bar_of(tk, off, w);
        for gb in self.cur..b {
            let h = self.st.push(self.close);
            if gb >= self.from {
                self.h.push(h);
                self.kc.push(kc);
            }
        }
        self.cur = b;
        self.close = pk;
        self.next = k + 1;
        true
    }

    /// Bar `gb` as `each_bar` over the prints up to `k_end` gives it: `(histogram, the print that completed it, a bar without a print)`; `None` when no print up to `k_end` completes it or it is not kept.
    fn bar(
        &mut self,
        t: &[i64],
        p: &[f64],
        (off, w): (i64, i64),
        gb: i64,
        k_end: usize,
    ) -> Option<(f64, usize, bool)> {
        let i = usize::try_from(gb.checked_sub(self.first)?).ok()?;
        while self.h.len() <= i {
            if self.next > k_end || !self.advance(t, p, off, w) {
                return None;
            }
        }
        let kc = *self.kc.get(i)?;
        let silent = i > 0 && self.kc.get(i - 1) == Some(&kc);
        let k = usize::try_from(kc).ok()?;
        (k <= k_end).then_some((*self.h.get(i)?, k, silent))
    }
}

/// `(first warm-up print, fast, slow, signal, bar ms, offset ms, the series is the flow's)`.
type SeriesKey = (usize, u32, u32, u32, i64, i64, bool);

/// The series of one window's tape, shared by every lot and cell walked over it (`engine::WalkMemo` holds it).
#[derive(Default)]
pub struct MacdMemo {
    /// the tape the series were read from
    id: Option<(usize, usize, usize, usize)>,
    map: HashMap<SeriesKey, Series, BuildHasherDefault<FxHasher>>,
    /// the cumulative signed taker $ over the tape (the close of the flow series), and the $ array it was summed from
    cum: Vec<f64>,
    cum_id: Option<(usize, usize, usize)>,
    /// the event bars of this window (`ck` cells); `None` = the pass reads time bars alone
    events: Option<EventMemo>,
}

impl MacdMemo {
    /// The event bars of the window the next walks read.
    pub fn set_events(&mut self, events: EventMemo) {
        self.events = Some(events);
    }

    /// The anchor of the lot filled at print `ie` (the end of its calibration hour is a minute before it).
    pub fn set_anchor(&mut self, ie: usize, anchor: i64) {
        if let Some(e) = self.events.as_mut() {
            e.set_anchor(ie, anchor);
        }
    }

    /// What the event bars of the last lot asked were.
    pub(crate) fn event_state(&self) -> EvState {
        self.events.as_ref().map_or(EvState::default(), |e| e.last)
    }

    /// The fill's bar and the series of the lot's event bars; `None` = no warm history.
    fn event_series(&mut self, t: &[i64], ie: usize, cfg: &MacdCfg) -> Option<(i64, Series)> {
        let e = self.events.as_mut()?;
        let need = EVENT_WARM_MULT * i64::from(cfg.slow);
        let (b0, closes) = e.lot(t, ie, cfg.ev, need)?;
        Some((b0, Series::events(&e.hist.p, e.off, &closes, cfg, b0 - 2)))
    }

    /// The series of `key` out of the memo, keeping its bars from `from` on (read anew when it kept fewer); `put` gives it back.
    fn take(&mut self, t: &[i64], p: &[f64], key: SeriesKey, from: i64) -> Option<Series> {
        self.take_of(t, p, p, key, from)
    }

    /// `take` of a series over `x` (the price or the flow) on the tape `(t, p)`, which names the memo's content.
    fn take_of(
        &mut self,
        t: &[i64],
        p: &[f64],
        x: &[f64],
        key: SeriesKey,
        from: i64,
    ) -> Option<Series> {
        let id = (t.as_ptr().addr(), t.len(), p.as_ptr().addr(), p.len());
        if self.id != Some(id) {
            self.map.clear();
            self.id = Some(id);
        }
        match self.map.remove(&key) {
            Some(s) if s.from <= from => Some(s),
            _ => Series::new(t, x, &key, from),
        }
    }

    fn put(&mut self, key: SeriesKey, s: Series) {
        self.map.insert(key, s);
    }

    /// The cumulative signed taker $ after every print (a buyer's print +, a seller's print -), out of the memo; `cum` gets it back. The MACD of it does not depend on where the sum starts.
    fn take_cum(&mut self, v: &[f64], bm: &[bool]) -> Vec<f64> {
        let id = (v.as_ptr().addr(), v.len(), bm.as_ptr().addr());
        let mut cum = std::mem::take(&mut self.cum);
        if self.cum_id != Some(id) || cum.len() != v.len() {
            self.cum_id = Some(id);
            // the flow series of the previous tape are gone with it
            self.map.retain(|k, _| !k.6);
            cum.clear();
            let mut sum = 0.0;
            cum.extend(v.iter().zip(bm).map(|(&usd, &sell)| {
                sum += if sell { -usd } else { usd };
                sum
            }));
        }
        cum
    }
}

/// The bars of one position: the series, the signal and the counters of the shape.
struct Scanner {
    st: MacdState,
    /// the second set's EMAs, its histogram on the last bar and on the one before; whether it has been in the position's favour since the middle
    st2: Option<MacdState>,
    h2: (f64, f64),
    z_fav: bool,
    sd: f64,
    cfg: MacdCfg,
    /// the fill's bar: bars before it only feed the EMAs
    b0: i64,
    /// the first bar a signal may fire on
    first: i64,
    prev_h: f64,
    prev_s: i8,
    /// rule T: the histogram has been in the position's favour since the entry
    t_fav: bool,
    /// rule P: armed (the histogram crossed zero into the position's favour at or after the fill's bar); at its signal, the histogram of the bar before the break and of the break bar
    p_arm: bool,
    brk: (f64, f64),
    /// rule P's readings of ours (per lot): the bar the arming cross closed on, the bars of the favourable run before the break (the arming bar to the bar before the break; 1 = a one-bar «trend»),
    /// the histogram of the last bar closed before the fill's bar in the position's favour (1 / 0; NaN unknown or no rule P), whether the break bar had no print of its own
    arm_gb: i64,
    nrun: f64,
    entry_fav: f64,
    brk_silent: bool,
    /// the bar being decided had no print (a silent bar: the close is carried); the forming bar of the intrabar reading always has one
    bar_silent: bool,
    /// the close of the fill's bar (the first-lower-close baseline)
    c0: f64,
    /// the close of the bar that gave the signal
    sig_close: f64,
    bars: u32,
    flips: u32,
    silent: u32,
    runs: u32,
    runs1: u32,
    cur_run: u32,
}

impl Scanner {
    fn new(cfg: &MacdCfg, sd: f64, b0: i64) -> Scanner {
        Scanner {
            st: MacdState::new(cfg.fast, cfg.slow, cfg.sig),
            st2: cfg.second.map(|z| MacdState::new(z.fast, z.slow, z.sig)),
            h2: (f64::NAN, f64::NAN),
            z_fav: false,
            sd,
            cfg: *cfg,
            b0,
            first: b0 + 1 + i64::from(cfg.skip),
            prev_h: f64::NAN,
            prev_s: 0,
            t_fav: false,
            p_arm: false,
            brk: (f64::NAN, f64::NAN),
            arm_gb: i64::MIN,
            nrun: f64::NAN,
            entry_fav: f64::NAN,
            brk_silent: false,
            bar_silent: false,
            c0: f64::NAN,
            sig_close: f64::NAN,
            bars: 0,
            flips: 0,
            silent: 0,
            runs: 0,
            runs1: 0,
            cur_run: 0,
        }
    }

    /// `pa=1`: `h` = the histogram of the last bar closed before the fill's bar. In the position's favour, the lot is armed from that bar; no rule reads the fill's own bar (`first`).
    fn arm_at_entry(&mut self, h: f64) {
        if self.cfg.armed_at_entry && self.sd * h > 0.0 {
            self.p_arm = true;
            self.arm_gb = self.b0 - 1;
        }
    }

    /// The sign run that ends here (a flip or the exit).
    fn close_run(&mut self) {
        if self.cur_run > 0 {
            self.runs += 1;
            if self.cur_run == 1 {
                self.runs1 += 1;
            }
            self.cur_run = 0;
        }
    }

    /// One completed bar in: the EMAs and the counters of the shape take it (the MACD kind only). Returns the bar's histogram and the one before.
    fn commit(&mut self, gb: i64, close: f64, silent: bool) -> (f64, f64) {
        let h = self.st.push(close);
        let h2 = self.st2.as_mut().map(|s| s.push(close));
        self.take(gb, h, h2, silent)
    }

    /// `commit` with the histograms of the bar already known (`h2`: the second set's).
    fn take(&mut self, gb: i64, h: f64, h2: Option<f64>, silent: bool) -> (f64, f64) {
        let prev = self.prev_h;
        self.prev_h = h;
        if let Some(h2) = h2 {
            self.h2 = (h2, self.h2.0);
        }
        if gb < self.b0 {
            // the last bar closed before the fill's bar: the colour the lot is entered in (rule P waits for a NEW cross when it is the favourable one)
            if gb + 1 == self.b0 && self.cfg.rule & RULE_P != 0 && h.is_finite() {
                self.entry_fav = f64::from(u8::from(self.sd * h > 0.0));
            }
            if gb + 1 == self.b0 {
                self.arm_at_entry(h);
            }
            return (h, prev);
        }
        // P: the cross into the position's favour (a closed bar only: the forming bar never arms)
        if self.cfg.rule & RULE_P != 0 && !self.p_arm && self.sd * h > 0.0 && self.sd * prev <= 0.0
        {
            self.p_arm = true;
            self.arm_gb = gb;
            // the second set's colour at the middle, read here because no rule runs on the fill's own bar
            self.z_fav = self.sd * self.h2.0 > 0.0;
        }
        self.bars += 1;
        let s: i8 = if h > 0.0 {
            1
        } else if h < 0.0 {
            -1
        } else {
            0
        };
        if s != 0 {
            if self.prev_s != 0 && s != self.prev_s {
                self.flips += 1;
                if silent {
                    self.silent += 1;
                }
                self.close_run();
            }
            self.cur_run += 1;
            self.prev_s = s;
        }
        (h, prev)
    }

    /// One completed bar in; the signal that fires on it, if one does (a `KIND_` code, or `RULE_R` / `RULE_G`).
    fn bar(&mut self, gb: i64, close: f64, silent: bool) -> Option<u8> {
        if self.cfg.kind != ExitKind::Macd {
            if gb == self.b0 {
                self.c0 = close;
            }
            let hit = match self.cfg.kind {
                ExitKind::Timer => gb >= self.b0 + i64::from(self.cfg.timer_k),
                ExitKind::Low => gb > self.b0 && self.sd * (close - self.c0) > 0.0,
                _ => false,
            };
            if hit {
                self.sig_close = close;
                return Some(if self.cfg.kind == ExitKind::Timer {
                    KIND_TIMER
                } else {
                    KIND_LOW
                });
            }
            return None;
        }
        let (h, prev) = self.commit(gb, close, silent);
        if gb < self.b0 {
            return None;
        }
        self.bar_silent = silent;
        self.macd_rules(gb, h, prev, close)
    }

    /// The forming bar `gb` with the print `price` as its provisional close: the rules on the histogram that bar would have (the committed EMAs, the state untouched).
    fn provisional(&mut self, gb: i64, price: f64) -> Option<u8> {
        if gb < self.first {
            return None;
        }
        let h = self.st.peek(price);
        self.bar_silent = false;
        self.macd_rules(gb, h, self.prev_h, price)
    }

    /// The rules R, G, T on a histogram value `h` (a closed bar's, or the forming bar's provisional one) with the closed bar before it, `prev`; `price` is the close that made it.
    fn macd_rules(&mut self, gb: i64, h: f64, prev: f64, price: f64) -> Option<u8> {
        if gb < self.first {
            return None;
        }
        let short = self.sd < 0.0;
        // T: wait for the colour in the position's favour, hold while it stays, fire when the histogram is back at the zero line (>= 0 for a short, <= 0 for a long)
        let mut t_fire = false;
        if self.cfg.rule & RULE_T != 0 {
            let fav = if short { h < 0.0 } else { h > 0.0 };
            let back = if short { h >= 0.0 } else { h <= 0.0 };
            if self.t_fav {
                t_fire = back;
            } else if fav {
                self.t_fav = true;
            }
        }
        // R: the colour of the move in the position's favour has started (short: red, long: green)
        let r = if short { h < 0.0 } else { h > 0.0 };
        if self.cfg.rule & RULE_R != 0 && r {
            self.sig_close = price;
            return Some(RULE_R);
        }
        // G: the opposite colour (the one that hurts the position) for a second bar in a row, and weaker than the bar before
        let g = prev.is_finite()
            && if short {
                h > 0.0 && prev > 0.0 && h < prev
            } else {
                h < 0.0 && prev < 0.0 && h > prev
            };
        if self.cfg.rule & RULE_G != 0 && g {
            self.sig_close = price;
            return Some(RULE_G);
        }
        // Z: after the middle bar only the second set is read
        if let Some(z) = self.cfg.second {
            let (u, up) = (self.sd * self.h2.0, self.sd * self.h2.1);
            if !self.p_arm {
                return None;
            }
            if gb <= self.arm_gb {
                return None;
            }
            let fire = if z.zero {
                let back = self.z_fav && u <= 0.0;
                self.z_fav |= u > 0.0;
                back
            } else {
                u < up
            };
            if !fire {
                return None;
            }
            self.sig_close = price;
            self.brk = (self.h2.1, self.h2.0);
            self.brk_silent = self.bar_silent;
            self.nrun = f64_from_i64(gb - self.arm_gb);
            return Some(if z.zero { KIND_T } else { RULE_P });
        }
        // P: armed, the bar before in the position's favour and this one lower (a long: a green bar, then a lower bar)
        if self.cfg.rule & RULE_P != 0
            && self.p_arm
            && self.sd * prev > 0.0
            && self.sd * h < self.sd * prev
        {
            self.sig_close = price;
            self.brk = (prev, h);
            self.brk_silent = self.bar_silent;
            self.nrun = f64_from_i64(gb - self.arm_gb);
            return Some(RULE_P);
        }
        if t_fire {
            self.sig_close = price;
            return Some(KIND_T);
        }
        None
    }
}

/// The shape of the histogram over one lot's life and where its exit stands against the price path (`kind` 255 = not computed). Labels only (the turbo-critic's § 6: M1 flips and silent flips, M2 runs, M3 capture, M4 lag).
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    /// 0 no signal (the take, or the end of the tape, ended the lot), `RULE_R`, `RULE_G`, `KIND_T`, `KIND_TIMER`, `KIND_LOW`, `KIND_TGT`, `RULE_P`
    pub kind: u8,
    /// bars from the fill's bar to the last bar read; sign flips among them (M1) and the flips that fell in a bar without a print; same-sign runs (M2) and the runs of one bar
    pub bars: u32,
    pub flips: u32,
    pub silent: u32,
    pub runs: u32,
    pub runs1: u32,
    /// flips per minute of the lot's life (the fill print to the exit decision, or to the exit print when no signal fired)
    pub flips_pm: f64,
    /// the end of the bar that gave the signal, ms (0 = none), and that bar's close
    pub t_sig: i64,
    pub sig_close: f64,
    /// seconds from the fill print to the exit print
    pub hold_s: f64,
    /// M3: the best price of the first pullback (the first print in the position's favour until the first print back through the fill price, at most 60 s after the fill) and the capture `(exit - fill) / (best - fill)`, in the position's favour; M4: seconds from that best print to the exit decision, signed
    pub best_pb: f64,
    pub capture: f64,
    pub lag_pb_s: f64,
    /// seconds from the best / the worst price of the lot (first print at that price, from the arrival of the exit order to the exit print) to the exit decision; negative = the extreme came after the decision
    pub lag_fav_s: f64,
    pub lag_adv_s: f64,
    /// bps of the entry price the exit price is below the best one (>= 0): what the exit gave back
    pub giveback_bps: f64,
    /// ms from the print that sent the stop order to the print that filled it (`Exit::kt` to `Exit::kx`; 0 with the stored zero delay); NaN when the exit is not a stop (set by the engine)
    pub stop_gap_ms: f64,
    /// rule P's exit only (closed bars; NaN otherwise): `brk` the breaks of the favourable run from the exit's own break to the run's end (a bar lower than the bar before it, the drop to <= 0 included:
    /// each one a trigger of P), `brk_x1` 1 / 0 the bar after the exit's break is back above the bar before the break (a one-bar dip), `brk_new` 1 / 0 the histogram rose above the bar before the exit's
    /// break before the run ended (the trend went on: the break was early); NaN: the tape ended first
    pub brk: f64,
    pub brk_x1: f64,
    pub brk_new: f64,
    /// the same favourable run in bars (the exit's break bar to the run's last bar read, both included: `brk` / `brk_bars` is the share of its bars that were breaks, bar-free) and in seconds (`brk_s`), the
    /// breaks of `brk` that fell on a bar without a print (`brk_silent`, the exit's own included) and 1 / 0 the exit's break bar itself had no print (`brk_x_silent`); P exits only, NaN otherwise
    pub brk_bars: f64,
    pub brk_s: f64,
    pub brk_silent: f64,
    pub brk_x_silent: f64,
    /// our two readings of the owner's words, per lot of a rule-P cell: `p_entry_fav` 1 / 0 the lot was filled in the favourable colour (the last bar closed before the fill's bar, in the position's favour; P then
    /// waits for a NEW cross), NaN when unknown; `p_nrun` (P exits only) the bars of the favourable run before the break, the arming bar included (1 = P fired on the 2nd bar: a one-bar «trend»)
    pub p_entry_fav: f64,
    pub p_nrun: f64,
    /// `hs`: what the state handover did; its columns `COLS_STATE` are printed only in a pass with an `hs` cell
    pub hs: HsState,
    /// the exits tied to the risk (`riskexit`): the first touch of each level of `TOUCH_R` before the exit, ms (0 = never, and always 0 without `rx`); read by `rr-positions.tsv` only
    pub touch: [i64; TOUCHES],
    /// the two parts of an exit that left in two (`riskexit`), read by `fills-parts.tsv` only
    pub halves: Option<super::riskexit::Halves>,
    /// `ck`: the lot's event bars; its columns `COLS_EVENT` are printed only in a pass with such a cell
    pub ev: EvState,
    /// `sl` alone: the time the stop's order was sent when a signal decided later took the lot (0 = no such order); read by the engine's «is the order sent», never printed
    pub stop_sent: i64,
    /// a pass with a `ck` cell: the time from the fill to the exit during which the last print stood against the lot, ms (-1 = not measured)
    pub loss_ms: i64,
}

impl Shape {
    pub const NONE: Shape = Shape {
        kind: 255,
        bars: 0,
        flips: 0,
        silent: 0,
        runs: 0,
        runs1: 0,
        flips_pm: f64::NAN,
        t_sig: 0,
        sig_close: f64::NAN,
        hold_s: f64::NAN,
        best_pb: f64::NAN,
        capture: f64::NAN,
        lag_pb_s: f64::NAN,
        lag_fav_s: f64::NAN,
        lag_adv_s: f64::NAN,
        giveback_bps: f64::NAN,
        stop_gap_ms: f64::NAN,
        brk: f64::NAN,
        brk_x1: f64::NAN,
        brk_new: f64::NAN,
        brk_bars: f64::NAN,
        brk_s: f64::NAN,
        brk_silent: f64::NAN,
        brk_x_silent: f64::NAN,
        p_entry_fav: f64::NAN,
        p_nrun: f64::NAN,
        hs: HsState::NONE,
        touch: [0; TOUCHES],
        halves: None,
        ev: EvState {
            set: false,
            warm: 0,
            bars5: 0,
            calm: 0,
        },
        stop_sent: 0,
        loss_ms: -1,
    };

    /// The shape of a lot the netting took out: the exit is the opposite fill's, so only what does not depend on the exit is kept (the event bars at the fill, a lot without a warm series).
    #[must_use]
    pub fn netted(&self) -> Shape {
        let cold = self.kind == KIND_COLD;
        Shape {
            ev: self.ev,
            kind: if cold { KIND_COLD } else { Shape::NONE.kind },
            ..Shape::NONE
        }
    }

    /// The columns of `macd-shape.tsv` after the lot's key, in the order of `tsv`.
    pub const COLS: &'static str = "mx_kind\tmx_bars\tmx_flips\tmx_silent\tmx_runs\tmx_runs1\tmx_flips_pm\tmx_t_sig_ms\tmx_sig_close\tmx_hold_s\tmx_best_pb\tmx_capture\tmx_lag_pb_s\tmx_lag_fav_s\tmx_lag_adv_s\tmx_giveback_bps\tmx_stop_gap_ms\tmx_brk\tmx_brk_x1\tmx_brk_new\tmx_brk_bars\tmx_brk_s\tmx_brk_silent\tmx_brk_x_silent\tmx_p_entry_fav\tmx_p_nrun";

    /// The columns after `COLS` in a pass with an `hs` cell, in the order of `tsv_state`.
    pub const COLS_STATE: &'static str =
        "mx_hs_t_ms\tmx_hs_net_bps\tmx_hs_hand_ms\tmx_hs_minus_s\tmx_hs_new_low\tmx_hs_joined";

    /// The last columns in a pass with a `ck` cell, in the order of `tsv_event`.
    pub const COLS_EVENT: &'static str = "mx_ev_warm\tmx_ev_bars5\tmx_ev_calm\tmx_ev_loss_s";

    /// The event bars as three more tab-separated fields (empty for a lot of time bars) and the seconds the lot stood in a loss (every lot of the pass); the first one's tab included.
    pub fn tsv_event(&self, out: &mut String) {
        use std::fmt::Write as _;
        let e = &self.ev;
        if e.set {
            let _ = write!(out, "\t{}\t{}\t{}", e.warm, e.bars5, e.calm);
        } else {
            out.push_str("\t\t\t");
        }
        match self.loss_ms {
            0.. => {
                let _ = write!(out, "\t{}", f64_from_i64(self.loss_ms) / 1000.0);
            }
            _ => out.push('\t'),
        }
    }

    /// The state handover as six more tab-separated fields (the first one's tab included); empty for a lot that read no state, and the fields of a handover empty for a lot that left at the read.
    pub fn tsv_state(&self, out: &mut String) {
        use std::fmt::Write as _;
        let h = &self.hs;
        if h.t == 0 {
            out.push_str("\t\t\t\t\t\t");
            return;
        }
        let _ = write!(out, "\t{}\t{}", h.t, h.net);
        if h.hand == 0 {
            out.push_str("\t\t\t");
        } else {
            let _ = write!(out, "\t{}\t{}\t{}", h.hand, h.minus_s, h.new_low);
        }
        let _ = write!(out, "\t{}", u8::from(h.joined));
    }

    /// The shape as tab-separated fields (an unknown number is an empty field).
    pub fn tsv(&self, out: &mut String) {
        use std::fmt::Write as _;
        let num = |v: f64| {
            if v.is_finite() {
                v.to_string()
            } else {
                String::new()
            }
        };
        let _ = write!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.kind,
            self.bars,
            self.flips,
            self.silent,
            self.runs,
            self.runs1,
            num(self.flips_pm),
            self.t_sig,
            num(self.sig_close),
            num(self.hold_s),
            num(self.best_pb),
            num(self.capture),
            num(self.lag_pb_s),
            num(self.lag_fav_s),
            num(self.lag_adv_s),
            num(self.giveback_bps),
            num(self.stop_gap_ms),
            num(self.brk),
            num(self.brk_x1),
            num(self.brk_new),
            num(self.brk_bars),
            num(self.brk_s),
            num(self.brk_silent),
            num(self.brk_x_silent),
            num(self.p_entry_fav),
            num(self.p_nrun),
        );
    }
}

/// mfe / mae (bps, running extremes from 0, as the base walk reports them) and the first prints of the best and of the worst price, over the prints `j0 ..= kx`.
fn excursion_ix(
    p: &[f64],
    sd: f64,
    entry_p: f64,
    j0: usize,
    kx: usize,
) -> (f64, f64, Option<usize>, Option<usize>) {
    let (mut e_hi, mut e_lo) = (f64::NEG_INFINITY, f64::INFINITY);
    let (mut k_hi, mut k_lo): (Option<usize>, Option<usize>) = (None, None);
    for (q, &pk) in p.get(j0..=kx).unwrap_or(&[]).iter().enumerate() {
        let e = sd * (pk - entry_p);
        if e > e_hi {
            e_hi = e;
            k_hi = Some(j0 + q);
        }
        if e < e_lo {
            e_lo = e;
            k_lo = Some(j0 + q);
        }
    }
    let (mut mfe, mut mae) = (0.0f64, 0.0f64);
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
    (mfe, mae, k_hi, k_lo)
}

/// M3 / M4 source: the best print (index) of the first pullback after the fill: from the print after the fill, the first print in the position's favour starts it, the first print back through the fill price (against the position) ends it, at most 60 s after the fill.
fn first_pullback(t: &[i64], p: &[f64], ie: usize, sd: f64, entry_p: f64) -> Option<usize> {
    let te = *t.get(ie)?;
    let (mut started, mut best_e, mut best_k) = (false, 0.0f64, None);
    for k in ie + 1..t.len() {
        if t.get(k).is_none_or(|&tk| tk - te > PULLBACK_MS) {
            break;
        }
        let e = sd * (p.get(k).copied().unwrap_or(entry_p) - entry_p);
        if e > 0.0 {
            started = true;
            if e > best_e {
                best_e = e;
                best_k = Some(k);
            }
        } else if e < 0.0 && started {
            break;
        }
    }
    best_k
}

/// One position as the exit sees it: the window's tape (the prints before the fill included: the warm-up), the fill print, price and side, the engine's order delay and tick.
#[derive(Clone, Copy)]
pub struct PosIn<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
    pub ie: usize,
    pub entry_p: f64,
    pub sd: f64,
    pub lat: i64,
    pub tick: f64,
    /// the stop price of the lot (0 = none) and the time before which it is disarmed (`i64::MIN` = armed): in `Only` mode the stop races the signal (the first print at or through it, taker, `how` 4); in `OrTake` mode it is inside `walked`
    pub stop: f64,
    pub arm_t: i64,
    /// TK-1125 fill cap, the side-aware taker exits: the buyer-was-maker flag of every print of `t`; a signal exit (and the stop's order) fills at the first print from its fill time whose aggressor is the exit's own side (`exit_side_ok`); `None` = a print of either side
    pub bm: Option<&'a [bool]>,
}

/// A maker limit at `tgt`: the first print `k >= j0` through it by more than half a tick fills it at `tgt`; a print before the arrival already through makes it a taker at the first print `j0`. Prints up to `k_end`. `(print, price, maker)`.
fn target_hit(
    t: &[i64],
    p: &[f64],
    j0: usize,
    sd: f64,
    tgt: f64,
    half: f64,
    k_end: usize,
) -> Option<(usize, f64, bool)> {
    let _ = t;
    if j0 > k_end {
        return None;
    }
    if let Some(&pj1) = j0.checked_sub(1).and_then(|k| p.get(k)) {
        if sd * (pj1 - tgt) > half {
            return Some((j0, *p.get(j0)?, false));
        }
    }
    for k in j0..=k_end {
        if sd * (*p.get(k)? - tgt) > half {
            return Some((k, tgt, true));
        }
    }
    None
}

/// The exit of one position under the signal rules. `walked` is the base exit (the take) of the same position: `None` when the position cannot be walked (it stays unwalked, as without the signal); in `OrTake` it is the take to beat.
/// Returns the exit and the shape; `None` only when `walked` is `None` or the fill print is outside the tape.
#[must_use]
pub fn macd_exit(pos: &PosIn, cfg: &MacdCfg, walked: Option<Exit>) -> Option<(Exit, Shape)> {
    macd_exit_memo(pos, cfg, walked, None)
}

/// The OTHER lots of the position at a time, those filled before it and still open after it: the sum of `share / entry price` and of the shares of a lot filled (the weights of the average), the first and the last fill time among them (`i64::MAX` / `i64::MIN` when none).
#[derive(Clone, Copy, Debug)]
pub struct BookAt {
    pub sum_inv: f64,
    pub weight: f64,
    pub first: i64,
    pub newest: i64,
}

impl BookAt {
    pub const EMPTY: BookAt = BookAt {
        sum_inv: 0.0,
        weight: 0.0,
        first: i64::MAX,
        newest: i64::MIN,
    };
}

/// What the state handover did to one lot (`hs`); `NONE` (`t` 0) for a lot that never read a state. Printed as `Shape::COLS_STATE`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HsState {
    /// the end of the bar the state was first read at (the break, or the fill bar of a lot that joined a handed position), ms, and the position's result there, bps
    pub t: i64,
    pub net: f64,
    /// that bar end again when the lot was handed over (0 = it left there), and the time of the handed exit's decision (0 = none: the stop or the end of the tape)
    pub hand: i64,
    pub dec: i64,
    /// seconds of bar closes at or below zero after the handover, and 1 / 0 the price went beyond the position's worst (from its first fill to the handover) after it; NaN when not handed over
    pub minus_s: f64,
    pub new_low: f64,
    /// filled into a position already handed over
    pub joined: bool,
}

impl HsState {
    pub const NONE: HsState = HsState {
        t: 0,
        net: f64::NAN,
        hand: 0,
        dec: 0,
        minus_s: f64::NAN,
        new_low: f64::NAN,
        joined: false,
    };
}

/// What the state exit keys read beside the position: the prints' $ and aggressor (`mq` / `zq`) and the other open lots of the position (`hs`).
#[derive(Clone, Copy, Default)]
pub struct ExitCtx<'a> {
    pub flow: Option<(&'a [f64], &'a [bool])>,
    /// the other lots of the position at a time (`None`: the lot is alone)
    pub book: Option<&'a dyn Fn(i64) -> BookAt>,
    /// the lot fills a position already handed over: the end of its fill bar, ms (0 = no)
    pub join: i64,
    /// the share of a lot the entry was filled with, its weight in the average (0 = not said: a whole lot)
    pub own: f64,
}

/// `macd_exit` with the histograms of the closed-bar MACD read from the window's shared series (`MacdMemo`): the same exit and shape bit for bit. The forming-bar reading (`mi`) and the baselines read the tape as before.
#[must_use]
pub fn macd_exit_memo(
    pos: &PosIn,
    cfg: &MacdCfg,
    walked: Option<Exit>,
    memo: Option<&mut MacdMemo>,
) -> Option<(Exit, Shape)> {
    macd_exit_ctx(pos, cfg, walked, memo, &ExitCtx::default())
}

/// The bars of the state exit keys for one lot, on the shared series: the first set (price or flow) finds the break, the state is read there, the second exit is taken from the break bar on. Returns the state, the print that
/// completed the handover bar and the position's first fill there. `None`: a flow key without the flow arrays. `act(print, decision time, kind)` sends the exit order.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn keyed(
    sc: &mut Scanner,
    pos: &PosIn,
    cfg: &MacdCfg,
    ctx: &ExitCtx,
    memo: &mut MacdMemo,
    k0: usize,
    k_end: usize,
    act: &mut impl FnMut(usize, i64, u8),
) -> Option<(HsState, usize, i64)> {
    let &PosIn {
        t,
        p,
        ie,
        entry_p,
        sd,
        tick,
        ..
    } = pos;
    let te = *t.get(ie)?;
    let cum = if cfg.needs_flow() {
        let (v, bm) = ctx.flow?;
        memo.take_cum(v, bm)
    } else {
        Vec::new()
    };
    let x1: &[f64] = if cfg.flow { &cum } else { p };
    let x2: &[f64] = if cfg.flow2 { &cum } else { p };
    let grid = (cfg.off_ms, cfg.bar_ms);
    let b0 = sc.b0;
    // the two bars before the fill's bar are the oldest a rule reads
    let from = b0 - 2;
    let key = |f: u32, s: u32, g: u32, flow: bool| -> SeriesKey {
        (k0, f, s, g, cfg.bar_ms, cfg.off_ms, flow)
    };
    let key1 = key(cfg.fast, cfg.slow, cfg.sig, cfg.flow);
    let key2 = cfg.second.map(|z| key(z.fast, z.slow, z.sig, cfg.flow2));
    let mut f = memo.take_of(t, p, x1, key1, from)?;
    let mut s = key2.and_then(|k| memo.take_of(t, p, x2, k, from));
    let first = bar_of(*t.get(k0)?, cfg.off_ms, cfg.bar_ms);
    if first < b0 {
        if let Some((h, _, _)) = f.bar(t, x1, grid, b0 - 1, k_end) {
            sc.prev_h = h;
            sc.entry_fav = f64::from(u8::from(sd * h > 0.0));
            sc.arm_at_entry(h);
        }
        if let Some(s) = s.as_mut() {
            if let Some((h, _, _)) = s.bar(t, x2, grid, b0 - 1, k_end) {
                let before = s.bar(t, x2, grid, b0 - 2, k_end).map_or(f64::NAN, |x| x.0);
                sc.h2 = (h, before);
            }
        }
    }
    // the position's result if every lot of it left at `close`, the book as of the bar end `e`
    let read = |close: f64, e: i64| -> (f64, BookAt) {
        let b = ctx.book.map_or(BookAt::EMPTY, |b| b(e));
        let out = close - sd * HS_TICKS * tick;
        let own = if ctx.own > 0.0 { ctx.own } else { 1.0 };
        let mean_inv = (b.sum_inv + own / entry_p) / (b.weight + own);
        (sd * (out * mean_inv - 1.0) * 1e4 - MK - TK, b)
    };
    let mut state = HsState::NONE;
    // the weaker bars in a row of the first and of the second set; the handover's bar end (0 = not handed), its print and the position's first fill there
    let (mut run1, mut run2) = (0u32, 0u32);
    let (mut hand, mut hand_kc, mut pos_first) = (0i64, 0usize, te);
    let mut minus_bars = 0u32;
    let mut gb = b0;
    while let Some((h, kc, silent)) = f.bar(t, x1, grid, gb, k_end) {
        let h2 = s
            .as_mut()
            .and_then(|s| s.bar(t, x2, grid, gb, k_end))
            .map(|x| x.0);
        let (h, prev) = sc.take(gb, h, h2, silent);
        sc.bar_silent = silent;
        // the price close of the bar (the print before the one that completed it), whatever series the rule reads
        let close = p.get(kc.wrapping_sub(1)).copied().unwrap_or(f64::NAN);
        let e = bar_end(gb, cfg.off_ms, cfg.bar_ms);
        // the second exit's condition on this bar, kept from the entry on
        let second = cfg.second.is_some_and(|z| {
            let (u, up) = (sd * sc.h2.0, sd * sc.h2.1);
            run2 = if u < up { run2 + 1 } else { 0 };
            if !z.zero {
                return run2 >= cfg.count2;
            }
            if !sc.p_arm || gb <= sc.arm_gb {
                return false;
            }
            let back = sc.z_fav && u <= 0.0;
            sc.z_fav |= u > 0.0;
            back
        });
        // whether this bar is the handover's own, and the state read on it
        let mut at_hand = false;
        if hand == 0 && ctx.join > 0 && gb == b0 {
            let (net, b) = read(close, e);
            (state.t, state.net, state.joined) = (e, net, true);
            sc.sig_close = close;
            if net.is_nan() || net <= 0.0 {
                act(kc, e, RULE_P);
                break;
            }
            (hand, hand_kc, pos_first, at_hand) = (e, kc, b.first.min(te), true);
        } else if hand == 0 && gb >= sc.first {
            let (u, up) = (sd * h, sd * prev);
            run1 = if u < up && (run1 > 0 || (sc.p_arm && up > 0.0)) {
                run1 + 1
            } else {
                0
            };
            if run1 >= cfg.count {
                sc.sig_close = close;
                sc.nrun = f64_from_i64(gb - sc.arm_gb);
                if !cfg.handover {
                    act(kc, e, RULE_P);
                    break;
                }
                let (net, b) = read(close, e);
                (state.t, state.net) = (e, net);
                if net.is_nan() || net <= 0.0 {
                    act(kc, e, RULE_P);
                    break;
                }
                (hand, hand_kc, pos_first, at_hand) = (e, kc, b.first.min(te), true);
            }
        }
        if hand != 0 {
            if !at_hand {
                let (net, b) = read(close, e);
                let minus = net.is_nan() || net <= 0.0;
                minus_bars += u32::from(minus);
                // a lot filled on this bar is a new fact: the state is read again; strict reads it on every bar
                let refilled = b.newest >= e - cfg.bar_ms;
                if minus && (cfg.strict || refilled) {
                    state.dec = e;
                    act(kc, e, KIND_HAND);
                    break;
                }
            }
            if cfg.hold_ms >= 0 {
                if e >= hand + cfg.hold_ms {
                    break;
                }
            } else if second {
                state.dec = e;
                act(kc, e, KIND_HAND);
                break;
            }
        }
        gb += 1;
    }
    // the fixed hold: the order goes at its own time unless a re-read sent one earlier
    if hand != 0 && cfg.hold_ms >= 0 && state.dec == 0 {
        state.dec = hand + cfg.hold_ms;
        act(hand_kc, state.dec, KIND_HAND);
    }
    if hand != 0 {
        state.hand = hand;
        state.minus_s = f64::from(minus_bars) * f64_from_i64(cfg.bar_ms) / 1000.0;
    }
    memo.put(key1, f);
    if let (Some(k), Some(s)) = (key2, s) {
        memo.put(k, s);
    }
    if cfg.needs_flow() {
        memo.cum = cum;
    }
    Some((state, hand_kc, pos_first))
}

/// One closed bar as the exits of `riskexit` read it: its end (the decision's time), the print that completed it, whether the cell's rule fired on it and the weaker bars in a row against the position (counted from the fill's bar).
#[derive(Clone, Copy)]
pub(crate) struct BarSignal {
    pub t: i64,
    pub kc: usize,
    pub broke: bool,
    pub weak: u32,
}

/// The closed bars of one lot from its fill's bar on, one at a time, with the rule read on every one of them (a rule may fire again: `macd_exit` stops at the first).
pub(crate) struct BarSignals {
    f: Series,
    sc: Scanner,
    key: SeriesKey,
    gb: i64,
    k_end: usize,
    grid: (i64, i64),
    weak: u32,
}

impl BarSignals {
    pub(crate) fn new(
        t: &[i64],
        p: &[f64],
        ie: usize,
        sd: f64,
        cfg: &MacdCfg,
        memo: &mut MacdMemo,
    ) -> Option<BarSignals> {
        let te = *t.get(ie)?;
        let k_end = t.len().checked_sub(1)?;
        let ev = cfg.ev.on();
        let lot = if ev {
            Some(memo.event_series(t, ie, cfg)?)
        } else {
            None
        };
        let b0 = lot
            .as_ref()
            .map_or_else(|| bar_of(te, cfg.off_ms, cfg.bar_ms), |x| x.0);
        let mut sc = Scanner::new(cfg, sd, b0);
        let k0 = warm_start(t, b0, cfg).min(ie);
        let key: SeriesKey = (
            k0, cfg.fast, cfg.slow, cfg.sig, cfg.bar_ms, cfg.off_ms, false,
        );
        let mut f = match lot {
            Some((_, f)) => f,
            None => memo.take(t, p, key, b0 - 2)?,
        };
        let grid = (cfg.off_ms, cfg.bar_ms);
        if ev || bar_of(*t.get(k0)?, cfg.off_ms, cfg.bar_ms) < b0 {
            if let Some((h, _, _)) = f.bar(t, p, grid, b0 - 1, k_end) {
                sc.prev_h = h;
                if cfg.rule & RULE_P != 0 && h.is_finite() {
                    sc.entry_fav = f64::from(u8::from(sd * h > 0.0));
                }
            }
        }
        Some(BarSignals {
            f,
            sc,
            key,
            gb: b0,
            k_end,
            grid,
            weak: 0,
        })
    }

    pub(crate) fn next(&mut self, t: &[i64], p: &[f64]) -> Option<BarSignal> {
        let gb = self.gb;
        let (h, kc, silent) = self.f.bar(t, p, self.grid, gb, self.k_end)?;
        let (h, prev) = self.sc.take(gb, h, None, silent);
        self.sc.bar_silent = silent;
        let close = p.get(kc.wrapping_sub(1)).copied().unwrap_or(f64::NAN);
        let broke = self.sc.macd_rules(gb, h, prev, close).is_some();
        self.weak = if self.sc.sd * h < self.sc.sd * prev {
            self.weak + 1
        } else {
            0
        };
        self.gb = gb + 1;
        Some(BarSignal {
            t: end_of(&self.sc.cfg, t, gb, kc),
            kc,
            broke,
            weak: self.weak,
        })
    }

    /// The histogram series goes back to the memo.
    pub(crate) fn finish(self, memo: &mut MacdMemo) {
        if !self.sc.cfg.ev.on() {
            memo.put(self.key, self.f);
        }
    }
}

/// `macd_exit_memo` with what the state exit keys read (`ExitCtx`).
#[must_use]
pub fn macd_exit_ctx(
    pos: &PosIn,
    cfg: &MacdCfg,
    walked: Option<Exit>,
    memo: Option<&mut MacdMemo>,
    ctx: &ExitCtx,
) -> Option<(Exit, Shape)> {
    macd_exit_from(pos, cfg, walked, memo, ctx, None)
}

/// `macd_exit_ctx` whose stop was already triggered at print `early`, before the exit order's arrival (`sr=a`): its order is on the way and the signal races its fill.
#[must_use]
pub fn macd_exit_from(
    pos: &PosIn,
    cfg: &MacdCfg,
    walked: Option<Exit>,
    memo: Option<&mut MacdMemo>,
    ctx: &ExitCtx,
    early: Option<usize>,
) -> Option<(Exit, Shape)> {
    let PosIn {
        t,
        p,
        ie,
        entry_p,
        sd,
        lat,
        tick,
        stop,
        arm_t,
        bm,
    } = *pos;
    let x0 = walked?;
    let last = t.len().checked_sub(1)?;
    let te = *t.get(ie)?;
    let lat_x = if cfg.lat_ms >= 0 { cfg.lat_ms } else { lat } + cfg.sig_delay_ms;
    let j0 = ie + t.get(ie..)?.partition_point(|&v| v < te + lat);
    // the walk's own exit as the signal's rival: the print of it, or the first print after a standing stop's order arrived
    let take = (cfg.mode == MacdMode::OrTake).then(|| {
        x0.standing
            .map_or(x0.kx, |s| t.partition_point(|&v| v < s.arrives))
    });
    // `Only`: the stop is the one rival of the signal (the take is replaced); the first print at or through it from the arrival of the exit order, once armed, sends the stop order; it fills at the first print `ml` after that print, `mt` ticks
    // worse (`TakerFill`, the same two costs the signal exits pay; `ml` -1 = no delay for the stop, the stored outputs); a signal exit that fills before the stop's fill print wins. `OrTake`: the base walk already holds the stop inside `x0`
    // the stop's order: `sl` ms later than `ml` alone
    let tf = TakerFill::new(cfg.lat_ms, cfg.slip, tick)
        .delayed(cfg.stop_lat_ms)
        .standing(cfg.stop_standing);
    // (the trigger print, the fill print, the fill price); a trigger whose order finds no print before the tape's end is no stop (the end of the tape closes the lot)
    // a stop standing beyond at its arming (`sb`): the signal races the arrival of its order, not a print
    let standing = if early.is_none() && take.is_none() {
        standing_stop(t, p, ie, sd, stop, (te + lat).max(arm_t), &tf, bm)
    } else {
        None
    };
    let stop_k: Option<(usize, usize, f64)> = if let Some(s) = standing {
        Some((s.kt, t.partition_point(|&v| v < s.at.arrives), s.px))
    } else if take.is_none() && stop > 0.0 {
        early
            .or_else(|| {
                (j0..=last).find(|&k| {
                    matches!((t.get(k), p.get(k)), (Some(&tk), Some(&pk)) if tk >= arm_t && stop_hit(sd, stop, pk))
                })
            })
            .and_then(|k| taker_fill_at_bm(t, p, k, sd, &tf, bm).map(|(m, px)| (k, m, px)))
    } else {
        None
    };
    let cap = take.or(stop_k.map(|s| s.1));
    let k_end = cap.unwrap_or(last).min(last);
    let mut memo = memo.filter(|_| cfg.kind == ExitKind::Macd && !cfg.intrabar);
    // event bars: the lot's own series and fill bar; `None` under them = no warm history, the lot keeps its stop only
    let ev = cfg.ev.on();
    let lot = match memo.as_deref_mut() {
        Some(m) if ev => m.event_series(t, ie, cfg),
        _ => None,
    };
    let cold = ev && lot.is_none();
    let b0 = lot
        .as_ref()
        .map_or_else(|| bar_of(te, cfg.off_ms, cfg.bar_ms), |x| x.0);
    let mut sc = Scanner::new(cfg, sd, b0);
    // (the exit print, its price, the maker flag, the time of the decision or of the exit print, the signal, the `how`)
    let mut hit: Option<(usize, f64, bool, i64, u8, u8)> = None;
    // the closed bar that gave the signal and the print that completed it (rule P's labels read the bars after it)
    let mut fired: Option<(i64, usize)> = None;
    // the shared series of this lot (the first set's and the second's), given back to the memo at the end
    let mut shared: Option<(Series, Option<Series>)> = None;
    // the state handover of this lot (`hs`), the handover bar's print and the position's first fill
    let mut state = (HsState::NONE, 0usize, te);
    let k0 = warm_start(t, b0, cfg).min(ie);
    let key =
        |f: u32, s: u32, g: u32| -> SeriesKey { (k0, f, s, g, cfg.bar_ms, cfg.off_ms, false) };
    let key1 = key(cfg.fast, cfg.slow, cfg.sig);
    let key2 = cfg.second.map(|z| key(z.fast, z.slow, z.sig));
    if cfg.kind == ExitKind::Target {
        let tgt = tick_round(entry_p * (1.0 + sd * cfg.tgt_pct / 100.0), sd, tick);
        if let Some((k, xp, maker)) = target_hit(t, p, j0, sd, tgt, 0.5 * tick, k_end) {
            let beats = stop_k.is_none_or(|s| k < s.1)
                && take.is_none_or(|tk| k < tk || (k == tk && x0.how == 0 && sd * xp < sd * x0.xp));
            if beats {
                hit = Some((k, xp, maker, *t.get(k)?, KIND_TGT, HOW_TGT));
            }
        }
    } else {
        let how = match cfg.kind {
            ExitKind::Timer => HOW_TIMER,
            ExitKind::Low => HOW_LOW,
            _ => HOW_MACD,
        };
        let slip = sd * f64::from(cfg.slip) * tick;
        // the exit print of a decision at time `e`, no earlier than print `from`: the first print at or after `e + lat_x`; the signal exit wins unless the tape ends first or the take comes first (or on the same print)
        let mut act = |from: usize, e: i64, kind: u8| {
            let mut m = from;
            while t.get(m).is_some_and(|&v| v < e + lat_x) {
                m += 1;
            }
            // the signal's market order fills at a print of its own aggressor side (the stored rule: any print)
            while m <= last && !exit_side_ok(bm, m, sd) {
                m += 1;
            }
            if m <= last && cap.is_none_or(|c| m < c) {
                let px = p.get(m).copied().unwrap_or(f64::NAN) - slip;
                hit = Some((m, px, false, e, kind, how));
            }
        };
        if cfg.keyed() && cfg.kind == ExitKind::Macd {
            let mut own = MacdMemo::default();
            let m = memo.as_deref_mut().unwrap_or(&mut own);
            state = keyed(&mut sc, pos, cfg, ctx, m, k0, k_end, &mut act)?;
        } else if cold {
            // no bars, no signal
        } else if let Some(m) = memo.as_deref_mut() {
            // the two bars before the fill's bar are the oldest a rule reads
            let from = b0 - 2;
            let mut f = match lot {
                Some((_, f)) => f,
                None => m.take(t, p, key1, from)?,
            };
            let mut s = key2.and_then(|k| m.take(t, p, k, from));
            let grid = (cfg.off_ms, cfg.bar_ms);
            let first = if ev {
                i64::MIN
            } else {
                bar_of(*t.get(k0)?, cfg.off_ms, cfg.bar_ms)
            };
            // what the warm-up leaves behind: the histogram of the bar before the fill's bar (and the second set's two)
            if first < b0 {
                if let Some((h, _, _)) = f.bar(t, p, grid, b0 - 1, k_end) {
                    sc.prev_h = h;
                    if cfg.rule & RULE_P != 0 && h.is_finite() {
                        sc.entry_fav = f64::from(u8::from(sd * h > 0.0));
                    }
                    sc.arm_at_entry(h);
                }
                if let Some(s) = s.as_mut() {
                    if let Some((h, _, _)) = s.bar(t, p, grid, b0 - 1, k_end) {
                        let before = s.bar(t, p, grid, b0 - 2, k_end).map_or(f64::NAN, |x| x.0);
                        sc.h2 = (h, before);
                    }
                }
            }
            let mut gb = b0;
            while let Some((h, kc, silent)) = f.bar(t, p, grid, gb, k_end) {
                // the second set has the same bars as the first
                let h2 = s
                    .as_mut()
                    .and_then(|s| s.bar(t, p, grid, gb, k_end))
                    .map(|x| x.0);
                let (h, prev) = sc.take(gb, h, h2, silent);
                sc.bar_silent = silent;
                // the close of the bar (the print before the one that completed it)
                let close = p.get(kc.wrapping_sub(1)).copied().unwrap_or(f64::NAN);
                if let Some(kind) = sc.macd_rules(gb, h, prev, close) {
                    act(kc, end_of(cfg, t, gb, kc), kind);
                    fired = Some((gb, kc));
                    break;
                }
                gb += 1;
            }
            shared = Some((f, s));
        } else if cfg.intrabar && cfg.kind == ExitKind::Macd {
            // every print: the histogram of the forming bar with this print as its close; the decision is the print's time
            let (Some(&t0), Some(&p0)) = (t.get(k0), p.get(k0)) else {
                return None;
            };
            let mut cur = bar_of(t0, cfg.off_ms, cfg.bar_ms);
            let mut close = p0;
            for k in k0..=k_end {
                let (Some(&tk), Some(&pk)) = (t.get(k), p.get(k)) else {
                    break;
                };
                let b = bar_of(tk, cfg.off_ms, cfg.bar_ms);
                if b > cur {
                    for gb in cur..b {
                        sc.commit(gb, close, gb > cur);
                    }
                    cur = b;
                }
                close = pk;
                if let Some(kind) = sc.provisional(b, pk) {
                    act(k, tk, kind);
                    break;
                }
            }
        } else {
            each_bar(
                t,
                p,
                cfg.off_ms,
                cfg.bar_ms,
                k0,
                k_end,
                |gb, close, kc, silent| {
                    let Some(kind) = sc.bar(gb, close, silent) else {
                        return false;
                    };
                    act(kc, bar_end(gb, cfg.off_ms, cfg.bar_ms), kind);
                    fired = Some((gb, kc));
                    true
                },
            );
        }
    }
    let (kx, xp, how, fee, kind, t_ref) = match hit {
        Some((m, px, maker, tr, kind, how)) => (m, px, how, if maker { MK } else { TK }, kind, tr),
        None if take.is_some() => (x0.kx, x0.xp, x0.how, 0.0, 0, x0.when(t)?),
        None if stop_k.is_some() => {
            let (_, k, px) = stop_k.unwrap_or((last, last, f64::NAN));
            match standing {
                Some(s) => (s.kx, px, HOW_STOP, TK, 0, s.at.arrives),
                None => (k, px, HOW_STOP, TK, 0, *t.get(k)?),
            }
        }
        None => (last, *p.get(last)?, HOW_END, TK, 0, *t.get(last)?),
    };
    let (mut mfe, mut mae, k_fav, k_adv) = excursion_ix(p, sd, entry_p, j0, kx);
    // the price a standing stop sells at may be a print of before the order's own window
    let stood = standing.filter(|_| hit.is_none());
    if let Some(s) = stood {
        let r = sd * (s.px - entry_p) / entry_p * 1e4;
        (mfe, mae) = (mfe.max(r), mae.min(r));
    }
    let exit = if hit.is_some() || take.is_none() {
        Exit {
            kx,
            kt: match stop_k {
                Some((kt, _, _)) if hit.is_none() => kt,
                _ => kx,
            },
            xp,
            how,
            net: sd * (xp - entry_p) / entry_p * 1e4 - MK - fee,
            mfe,
            mae,
            standing: stood.map(|s| s.at),
        }
    } else {
        x0
    };
    sc.close_run();
    let k_pb = first_pullback(t, p, ie, sd, entry_p);
    let at = At {
        te,
        t_exit: exit.when(t)?,
        t_ref,
        k_fav,
        k_adv,
        k_pb,
    };
    let mut shape = shape_of(t, p, &sc, (sd, entry_p, exit.xp, kind), &at);
    let (mut hs, hand_kc, pos_first) = state;
    if hs.hand != 0 {
        // the worst price of the position before the handover, and whether the price went beyond it before the lot left
        let worst = |a: usize, b: usize| {
            p.get(a..b)
                .unwrap_or(&[])
                .iter()
                .fold(f64::INFINITY, |w, &x| w.min(sd * x))
        };
        let i0 = t.partition_point(|&v| v < pos_first);
        hs.new_low = f64::from(u8::from(worst(hand_kc, kx + 1) < worst(i0, hand_kc)));
    }
    shape.hs = hs;
    // a signal that beats a delayed stop's fill after the stop's order left: that order was sent first
    if let (Some((kt, _, _)), true) = (stop_k, hit.is_some()) {
        shape.stop_sent = standing
            .map(|s| s.at.sent)
            .or_else(|| t.get(kt).copied())
            .filter(|&v| v < t_ref)
            .unwrap_or(0);
    }
    if ev {
        shape.ev = memo
            .as_deref()
            .map_or(EvState::default(), MacdMemo::event_state);
        if cold {
            shape.kind = KIND_COLD;
        }
    }
    if kind == RULE_P && fired.is_some() {
        shape.brk_x_silent = f64::from(u8::from(sc.brk_silent));
        shape.p_nrun = sc.nrun;
    }
    // a second set that was not in the position's favour before its break has no favourable run to read: its run labels stay NaN (rule P's bar before the break always is)
    if let (RULE_P, Some((gs, kc)), true) = (kind, fired, sd * sc.brk.0 > 0.0) {
        // the favourable run after the break, on the same bars (the bars up to the break bar are in the state already; the bars between it and print `kc` repeat the close of print `kc - 1`)
        let mut st = sc.st2.unwrap_or(sc.st);
        let mut lb = Brk::new(sd * sc.brk.0, sd * sc.brk.1, sc.brk_silent);
        if let Some((f, s)) = shared.as_mut() {
            let s = s.as_mut().unwrap_or(f);
            let mut gb = gs + 1;
            while !lb.done {
                let Some((h, _, silent)) = s.bar(t, p, (cfg.off_ms, cfg.bar_ms), gb, last) else {
                    break;
                };
                let _ = lb.feed(sd * h, silent);
                gb += 1;
            }
        } else if let (false, Some(k0)) = (lb.done, kc.checked_sub(1)) {
            each_bar(
                t,
                p,
                cfg.off_ms,
                cfg.bar_ms,
                k0,
                last,
                |gb, close, _, silent| gb > gs && lb.feed(sd * st.push(close), silent),
            );
        }
        shape.brk = f64::from(lb.n);
        shape.brk_x1 = lb.x1;
        shape.brk_new = lb.newh;
        shape.brk_bars = f64::from(lb.bars);
        shape.brk_s = if ev {
            f64::NAN
        } else {
            f64::from(lb.bars) * f64_from_i64(cfg.bar_ms) / 1000.0
        };
        shape.brk_silent = f64::from(lb.n_sil);
    }
    if let (Some(m), Some((f, s))) = (memo, shared.filter(|_| !ev)) {
        m.put(key1, f);
        if let (Some(k), Some(s)) = (key2, s) {
            m.put(k, s);
        }
    }
    Some((exit, shape))
}

/// Times and prints a shape is measured against.
struct At {
    te: i64,
    t_exit: i64,
    t_ref: i64,
    k_fav: Option<usize>,
    k_adv: Option<usize>,
    k_pb: Option<usize>,
}

/// The shape of one lot. `pos` = (side, fill price, exit price, the signal that fired or 0).
fn shape_of(t: &[i64], p: &[f64], sc: &Scanner, pos: (f64, f64, f64, u8), at: &At) -> Shape {
    let (sd, entry_p, xp, kind) = pos;
    let dur_min = f64_from_i64(at.t_ref - at.te) / 60_000.0;
    let lag = |k: Option<usize>| match k.and_then(|k| t.get(k)) {
        Some(&tk) => f64_from_i64(at.t_ref - tk) / 1000.0,
        None => f64::NAN,
    };
    let price = |k: Option<usize>| k.and_then(|k| p.get(k)).copied();
    let giveback = price(at.k_fav).map_or(f64::NAN, |pf| sd * (pf - xp) / entry_p * 1e4);
    let (best_pb, capture) = match price(at.k_pb) {
        Some(pb) if sd * (pb - entry_p) > 0.0 => (pb, sd * (xp - entry_p) / (sd * (pb - entry_p))),
        _ => (f64::NAN, f64::NAN),
    };
    Shape {
        kind,
        bars: sc.bars,
        flips: sc.flips,
        silent: sc.silent,
        runs: sc.runs,
        runs1: sc.runs1,
        flips_pm: if dur_min > 0.0 && sc.cfg.kind == ExitKind::Macd {
            f64::from(sc.flips) / dur_min
        } else {
            f64::NAN
        },
        t_sig: if kind == 0 || kind == KIND_TGT {
            0
        } else {
            at.t_ref
        },
        sig_close: sc.sig_close,
        hold_s: f64_from_i64(at.t_exit - at.te) / 1000.0,
        best_pb,
        capture,
        lag_pb_s: lag(at.k_pb),
        lag_fav_s: lag(at.k_fav),
        lag_adv_s: lag(at.k_adv),
        giveback_bps: giveback,
        stop_gap_ms: f64::NAN,
        brk: f64::NAN,
        brk_x1: f64::NAN,
        brk_new: f64::NAN,
        brk_bars: f64::NAN,
        brk_s: f64::NAN,
        brk_silent: f64::NAN,
        brk_x_silent: f64::NAN,
        p_entry_fav: sc.entry_fav,
        p_nrun: f64::NAN,
        hs: HsState::NONE,
        touch: [0; TOUCHES],
        halves: None,
        ev: EvState::default(),
        stop_sent: 0,
        loss_ms: -1,
    }
}

/// Rule P's labels over the favourable run after its exit: fed the histogram of each bar after the break bar, in the position's favour (`sd x h`).
struct Brk {
    prev: f64,
    /// the bar before the exit's break
    hi: f64,
    n: u32,
    /// the bars of the run so far (the exit's break bar included) and the breaks among them that fell on a bar without a print
    bars: u32,
    n_sil: u32,
    x1: f64,
    newh: f64,
    done: bool,
}

impl Brk {
    /// `a` the bar before the exit's break, `b` the break bar (`b < a`, `a > 0`), `silent` the break bar had no print.
    fn new(a: f64, b: f64, silent: bool) -> Brk {
        let done = b <= 0.0;
        let v = if done { 0.0 } else { f64::NAN };
        Brk {
            prev: b,
            hi: a,
            n: 1,
            bars: 1,
            n_sil: u32::from(silent),
            x1: v,
            newh: v,
            done,
        }
    }

    /// One more bar (`silent`: it had no print); true when the run is over (the histogram at <= 0).
    fn feed(&mut self, u: f64, silent: bool) -> bool {
        self.bars += 1;
        if self.x1.is_nan() {
            self.x1 = if u > self.hi { 1.0 } else { 0.0 };
        }
        if u > self.hi {
            self.newh = 1.0;
        }
        if u <= 0.0 {
            self.n += 1;
            self.n_sil += u32::from(silent);
            self.done = true;
            if self.newh.is_nan() {
                self.newh = 0.0;
            }
            return true;
        }
        if u < self.prev {
            self.n += 1;
            self.n_sil += u32::from(silent);
        }
        self.prev = u;
        false
    }
}
