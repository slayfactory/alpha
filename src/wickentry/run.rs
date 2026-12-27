//! The driver of the entry engines: for every coin, every window of the coin in time order, the tape slice of the window is decoded ONCE (the Python re-decoded it for every base and every phase: one pass per run) and
//! every (base, phase) configuration runs on it, each with its own one-price ledger carried across the coin's windows. A coin is the unit of parallel work.
//!
//! Per window and phase (`wick_p5.coin_job`, ENGINE r2 / r3): the grid origin `w0 = ((D - WARM) // STEP) * STEP + phase`, the 1-s filter (`y`, centre `c`, sigma `sg`), the selector (top 20, armed 24 h), the arming mask
//! (selector AND 1-s range >= 1.5 sigma), the second arrays at latency 4 ms and at 0, the burst features of the windows the base needs, the rung arrays of family V, then the engine. Status codes of a window (`W[:, 4]` of the
//! Python run): 0 ran, 1 tape missing, 2 tape short (< 1000 prints), 4 no ladder / fewer than MINKNOWN earlier wicks (`dfl = nan` in the context), 5 no armed second (R2: after the share gate).

use super::blow::{BlowCfg, With};
use super::cell::{cell_name, floor_name, parse_cell, Cell, Floor, Gate};
use super::engine::{gen, gen_traced, net_one_position, Fill, Ledger, Params, RangeMm, Rej, Seg};
use super::filter::{centre_tau, filter_from_y_fp, grid_filter_fp, FilterParams, SMIN, STEP};
use super::grid::{
    burst_base, burst_features_at, gate_mask, grid_left, grid_right, move_r1, second_arrays,
    sel_mask, Burst, BurstBase, SecArrays, Selector, TapeIndex, MAIN_SELECTOR,
};
use super::io::{
    read_ctx, write_cross, write_fills, write_wins, CoinCtx, FillRow, Meta, Win, WinRow,
};
use super::keep::Keep;
use super::macd::{
    ExitKind, MacdCfg, MacdMode, SecondSet, BAR_MS_ALLOWED, BUCKET_MS, RULE_G, RULE_P, RULE_R,
    RULE_T,
};
use super::markgate::Gate as MarkGate;
use super::msgs::{merge_events, window_msgs, MsgEv, TraceStats};
use super::riskexit::RrForm;
use super::scan::{next_armed, Scan};
use super::tape::{tick_of, CoinTape, DAY0, DAY_MS};
use super::walk::{StopCfg, StopRef};
use crate::breakout::xgrid::xcols::date_of_day;
pub use crate::wickwalk::month::Month;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, i64_from_f64};
use anyhow::{anyhow, bail, ensure, Result};
use std::cell::OnceCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

pub const WARM: i64 = 7_200_000;
pub const TIMEOUT: i64 = 600_000;
/// The tape kept after a window's end (ms): `TIMEOUT` unless a run sets it (`retune run --timeout-s`, a measurement of the lots the end of the tape closes); a lot still open there is closed by the end of the tape (`how` 3).
static TIMEOUT_MS: AtomicI64 = AtomicI64::new(TIMEOUT);

#[must_use]
pub fn timeout_ms() -> i64 {
    TIMEOUT_MS.load(Ordering::Relaxed)
}

pub fn set_timeout_ms(ms: i64) {
    TIMEOUT_MS.store(ms, Ordering::Relaxed);
}
pub const LAT: i64 = 4;
/// The default month of the passes (`--month`): `[MS0, MS1)`; the month of a run is `Month` (`wickwalk::month`).
pub const MS0: i64 = Month::DEFAULT.ms0;
pub const MS1: i64 = Month::DEFAULT.ms1;
pub const OFF: i64 = 172_800;
pub const T0_MS: i64 = DAY0 * DAY_MS;
/// The burst window of the ladder of both bases (`wick_h6.S13`: family V, W = 10 s) and the multiples of the unit.
pub const RUNG_W: usize = 10;
pub const LAD: [f64; 10] = [0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0];
/// The multiples the retune picks its ladder from (`Extras::ladder`): `LAD` and two outer rungs.
pub const LAD_WIDE: [f64; 12] = [
    0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0,
];
/// The most rungs of a geometric ladder (`lr` > 0; the stored list keeps `lk + ln <= LAD_WIDE.len()`): TK-1125 run M.
pub const LN_MAX_GEO: usize = 16;
/// The approach-share windows (short, long) in s, `wick_r2.SHP`; R0's gate is the pair 1 (10 / 60 s).
pub use super::cell::SHP;
const GATE_SIGMA: f64 = 1.5;

/// The arming window of the selector: (minutes, known wicks); the main selector is 24 h / 1 wick (`wick_p7.ARM0`). The hour rank (top 20) is the main case's in every arm.
pub type Arm = (i64, i64);
pub const ARM0: Arm = (1440, 1);

/// One base cell of the engines.
#[derive(Clone, Debug, PartialEq)]
pub enum Base {
    /// `r3:share:cap:mode:re[:armmin:armk]` (`wick_r3.py`, `wick_p7.py`): the gate refuses at the fill; R0's gate cell is `r3:0.33:0:1:0`
    R3 {
        share_min: f64,
        cap_n: i64,
        cap_mode: i64,
        reentry: bool,
        arm: Arm,
    },
    /// `r2:W:<p15|pct>:a<th>@<q>[:cap:mode:re[:armmin:armk]]` (`wick_r2.py`, grid clock): the gate is a mask on the armed seconds; W10s10 is `r2:10:p15:a0.33@1`, the R2 base of record `r2:60:2:a0.33@0`.
    /// The cap / re-entry tail is the R3 engine's state on the R2 rungs (TK-1125 gap 8: R3's cap on R2 and W120): the same `engine::gen`, `share_min` 0.
    R2 {
        w: usize,
        q: usize,
        th: f64,
        floor: Floor,
        cap_n: i64,
        cap_mode: i64,
        reentry: bool,
        arm: Arm,
    },
    /// `g2:W:floor:gate` (`wick_r2.py` cell, grid clock): W, the floor (p15 / none / % of the price) and ONE gate (none / depth `d<v>` / share `a<th>@<q>`), the gate inside the engine; the R2 grid of TK-1125 gap 7
    G2(Cell),
    /// `<base>;key=value;...`: one of the bases above with the retune axes (`Extras`) that the stored bases hold as constants; a tail equal to the stored values parses to the plain base
    Ex(Box<ExBase>),
}

/// A base with its retune axes.
#[derive(Clone, Debug, PartialEq)]
pub struct ExBase {
    pub inner: Base,
    pub ex: Extras,
}

/// The axes of the retune (TK-1125) that the stored engines hold as constants: the 1-s filter (`fp`: gain `kg`, clip `cl`, sigma window `nw`, sigma floor `sf`), the exit-centre memory `taux` in seconds (K2; 0 = the live centre of the filter), the top-N coins of the hour rank (`topn`), the range gate in sigma (`rg`, 0 = off), the depth gate of the R2 / R3 bases (`dmax` units, 0 = off: the share gate AND depth), the ladder (`LAD_WIDE` from rung `lk`, `ln` rungs, every multiple times `ls`).
/// `Extras::LIVE` is the stored engine: with it every number is the one the constants gave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extras {
    pub fp: FilterParams,
    /// TK-1125 the entry on a blow (keys `be` ...; `blow.rs`); `BlowCfg::OFF` = the ladder alone. Read by `retune run` only
    pub blow: BlowCfg,
    /// TK-1125 the ladder's limit keeps its distance (keys `kd`, percent, and `kw`, ms; `keep.rs`); `Keep::OFF` = the limit always rests
    pub keep: Keep,
    pub taux: f64,
    pub topn: i64,
    pub rg: f64,
    pub dmax: f64,
    pub ls: f64,
    pub lk: usize,
    pub ln: usize,
    /// `np=1`: the one-position accounting of the `onepos` walker applied to the fills of a window (`engine::net_one_position`): an opposite-side fill reduces the position by its oldest lot at its own price (`how` 21). Off: every fill keeps its own exit (the stored engines).
    pub np: bool,
    /// TK-1125 volatility cut-off study (the owner's «какой натр лучше работает»): a second is armed only if the coin's NATR at that second (% of the price, `natr` over `nsrc` hours of one-minute candles) is above `nlo` and below `nhi`; 0 = no bound
    pub nlo: f64,
    pub nhi: f64,
    /// the NATR series the bounds read: 3 = the stored 180 candles (`natr/`), 24 = 1 440 candles (`natr24/`)
    pub nsrc: u8,
    /// TK-1125 run K, the spacing of the rung multiples: 0 = the stored list `LAD_WIDE`; a ratio `lr > 1` = geometric, the first multiple `LAD_WIDE[lk]`, every next one `lr` times the one before (`ln` rungs, every one times `ls`)
    pub lr: f64,
    /// TK-1125 run K, the impulse-extreme stop in % of the price: a position is closed (taker, at the print) when the price trades `ihs` % beyond the extreme its rung was measured from (the running low of a buy ladder, the running high of a sell ladder, `lbase` at
    /// the decision second of the fill); a rung at or beyond its own stop is not placed. 0 = off (the stored engines)
    pub ihs: f64,
    /// TK-1125 combos, the reference the stop distance `ihs` is measured from: `w` the extreme the rung was measured from (run K; the default), `f` the lot's fill price, `d` the deepest open fill of the side at the fill (the lot included)
    pub sr: StopRef,
    /// TK-1125 combos, the grace window in seconds: the stop is disarmed for this long after the lot's fill (0 = armed from the arrival of the exit order, run K's)
    pub sg: f64,
    /// TK-1125 combos, who owns the window: true (the default) = the position (the open lots of one side of the coin): every later fill of the side disarms the stop of the lots still open for `sg` from that fill; false (`sp=0`) = the lot's own window only
    pub sp: bool,
    /// TK-1125 MACD exit (`wickentry::macd`; owner «давай внедрять выход по макди с периодом макди 0.25»): `mx` 0 off / 1 MACD only / 2 MACD or take, `mr` rule R / G / RG, `mf` `ms` `mg` the periods (default 2 / 39 / 15), `mb` bars skipped after the entry bar. Off = the stored exits.
    pub macd: MacdCfg,
    /// TK-1125 liquidity ban (В-352, `wickentry::coinban`): 0 = off (the stored engines); k = the k-th rule of the ban table (`retune run --coin-ban-file`; 1 P, 2 S1, 3 S2 of the critic): a second of a coin in a banned block (hour or UTC day) is not armed
    pub cb: u8,
    /// TK-1125 fill cap (`wickentry::fillcap`, the turbo-critic's design of the liquidity bar): 0 = off (the stored fills); n = a resting fill (an entry, a maker exit) is capped at n % of the $ that traded against it in its second (100 = P, 25 = S1);
    /// it also switches on the side rules of `fs`
    pub fc: u16,
    /// the side rules alone (no cap): a resting order is filled only when its own millisecond holds a print of the aggressor that can trade against it, a taker exit fills at the first print of its own side (the critic's F1 / F2)
    pub fs: bool,
}

impl Extras {
    pub const LIVE: Extras = Extras {
        blow: BlowCfg::OFF,
        keep: Keep::OFF,
        fp: FilterParams::LIVE,
        taux: 0.0,
        topn: MAIN_SELECTOR.n,
        rg: GATE_SIGMA,
        dmax: 0.0,
        ls: 1.0,
        lk: 0,
        ln: LAD.len(),
        np: false,
        nlo: 0.0,
        nhi: 0.0,
        nsrc: 3,
        lr: 0.0,
        ihs: 0.0,
        sr: StopRef::Wick,
        sg: 0.0,
        sp: true,
        macd: MacdCfg::OFF,
        cb: 0,
        fc: 0,
        fs: false,
    };

    /// Whether the cell cuts seconds by the coin's NATR.
    pub fn natr_cut(&self) -> bool {
        self.nlo > 0.0 || self.nhi > 0.0
    }

    /// The ladder multiples of the burst unit.
    pub fn ladder(&self) -> Vec<f64> {
        if self.lr > 0.0 {
            // geometric: the first multiple is the stored one at `lk`, each next is `lr` times the one before (repeated products, no `powi`: the same bits on every machine)
            let mut m = LAD_WIDE.get(self.lk).copied().unwrap_or(f64::NAN);
            let mut out = Vec::with_capacity(self.ln);
            for _ in 0..self.ln {
                out.push(m * self.ls);
                m *= self.lr;
            }
            return out;
        }
        LAD_WIDE
            .iter()
            .skip(self.lk)
            .take(self.ln)
            .map(|m| m * self.ls)
            .collect()
    }

    /// The impulse-extreme stop as a fraction of the price (0 = off).
    /// Run K's own stop (the extreme the rung was measured from, no grace window): this is what the rung gate and the base walk read (`Scan::ihs`). Any other stop is `stop_cfg`.
    pub fn stop_frac(&self) -> f64 {
        if self.sr == StopRef::Wick && self.sg == 0.0 {
            self.ihs / 100.0
        } else {
            0.0
        }
    }

    /// The stop with another reference or a grace window (no rung gate: a rung beyond the stop is placed, the stop is not armed yet): `StopCfg::OFF` when `ihs` is 0 or the stop is run K's own.
    pub fn stop_cfg(&self) -> StopCfg {
        if self.ihs > 0.0 && (self.sr != StopRef::Wick || self.sg > 0.0) {
            StopCfg {
                x: self.ihs / 100.0,
                refr: self.sr,
                grace_ms: i64_from_f64((self.sg * 1000.0).round()),
                restart: self.sp,
            }
        } else {
            StopCfg::OFF
        }
    }

    /// What the arrays of a window and phase depend on beyond the arm: the filter, the top-N and the range gate. Configurations that agree on it share one filter run.
    fn shared_key(&self) -> (FilterParams, i64, u64) {
        (self.fp, self.topn, self.rg.to_bits())
    }
}

impl Base {
    /// The base without its extras tail.
    pub fn core(&self) -> &Base {
        match self {
            Base::Ex(e) => &e.inner,
            b => b,
        }
    }

    /// The retune axes of the base (`Extras::LIVE` for a plain one).
    pub fn extras(&self) -> Extras {
        match self {
            Base::Ex(e) => e.ex,
            _ => Extras::LIVE,
        }
    }
}

fn pos_f(k: &str, v: f64) -> Result<f64> {
    if v.is_nan() || v <= 0.0 {
        bail!("extras {k}: must be positive");
    }
    Ok(v)
}

/// `bo`: a percent of the price beyond the extreme, under zero short of it (PS-1515).
fn offset(k: &str, v: f64) -> Result<f64> {
    if !v.is_finite() || v <= -100.0 || v >= 100.0 {
        bail!("extras {k}: % of the price, in (-100, 100); 0 = at the extreme");
    }
    Ok(v / 100.0)
}

/// A percent of the price (`be`, `b2`, `bb`) as a fraction.
fn pct(k: &str, v: f64) -> Result<f64> {
    if !v.is_finite() || !(0.0..100.0).contains(&v) {
        bail!("extras {k}: % of the price, in [0, 100); 0 = off");
    }
    Ok(v / 100.0)
}

/// A time in ms of the blow keys, at least `min`.
fn ms(k: &str, v: i64, min: i64) -> Result<i64> {
    if v < min {
        bail!("extras {k}: ms, at least {min}");
    }
    Ok(v)
}

pub(crate) fn parse_extras(s: &str) -> Result<Extras> {
    let mut ex = Extras::LIVE;
    let mut life_wave = false;
    let (mut with_move, mut form) = (false, None);
    for kv in s.split(';').filter(|x| !x.is_empty()) {
        let (k, v) = kv
            .split_once('=')
            .ok_or_else(|| anyhow!("extras {kv:?}: `key=value`"))?;
        match k {
            "kg" => ex.fp.kg = pos_f(k, v.parse()?)?,
            "cl" => ex.fp.cl = pos_f(k, v.parse()?)?,
            "nw" => ex.fp.nw = v.parse()?,
            "sf" => ex.fp.sfloor = pos_f(k, v.parse()?)?,
            "taux" => {
                ex.taux = v.parse()?;
                if ex.taux.is_nan() || ex.taux < 0.0 {
                    bail!("extras taux: seconds, 0 = off");
                }
            }
            "topn" => ex.topn = v.parse()?,
            "rg" => {
                ex.rg = v.parse()?;
                if ex.rg.is_nan() || ex.rg < 0.0 {
                    bail!("extras rg: sigma units, 0 = the gate is off (every armed second with a known sigma)");
                }
            }
            "dmax" => {
                ex.dmax = v.parse()?;
                if ex.dmax.is_nan() || ex.dmax < 0.0 {
                    bail!("extras dmax: units, 0 = off");
                }
            }
            "ls" => ex.ls = pos_f(k, v.parse()?)?,
            "lk" => ex.lk = v.parse()?,
            "ln" => ex.ln = v.parse()?,
            "np" => {
                ex.np = match v {
                    "0" => false,
                    "1" => true,
                    _ => bail!("extras np: 0 or 1"),
                }
            }
            "nlo" | "nhi" => {
                let x: f64 = v.parse()?;
                if !x.is_finite() || x < 0.0 {
                    bail!("extras {k}: the NATR bound in % of the price, 0 = no bound");
                }
                if k == "nlo" {
                    ex.nlo = x;
                } else {
                    ex.nhi = x;
                }
            }
            "nsrc" => {
                ex.nsrc = match v {
                    "3" => 3,
                    "24" => 24,
                    _ => bail!("extras nsrc: 3 (180 candles) or 24 (1 440 candles)"),
                }
            }
            "lr" => {
                ex.lr = v.parse()?;
                if !ex.lr.is_finite() || (ex.lr != 0.0 && ex.lr <= 1.0) {
                    bail!("extras lr: the ratio of consecutive rung multiples, above 1; 0 = the stored list");
                }
            }
            "ihs" => {
                ex.ihs = v.parse()?;
                if !ex.ihs.is_finite() || ex.ihs < 0.0 || ex.ihs >= 100.0 {
                    bail!("extras ihs: % of the price beyond the impulse extreme, in [0, 100); 0 = off");
                }
            }
            "sr" => {
                ex.sr = match v {
                    "w" => StopRef::Wick,
                    "f" => StopRef::Fill,
                    "d" => StopRef::Deep,
                    "a" => StopRef::Average,
                    _ => bail!("extras sr: the stop reference, w (the rung's extreme, run K), f (the fill price), d (the deepest open fill) or a (the average entry of the open lots)"),
                }
            }
            "sg" => {
                ex.sg = v.parse()?;
                if !ex.sg.is_finite() || ex.sg < 0.0 || ex.sg > 3600.0 {
                    bail!("extras sg: the grace window in seconds after the fill, in [0, 3600]; 0 = none");
                }
            }
            "sp" => {
                ex.sp = match v {
                    "1" => true,
                    "0" => false,
                    _ => bail!("extras sp: 1 the grace window restarts at every fill of the side (the position's), 0 the lot's own window only"),
                }
            }
            "mx" => {
                ex.macd.mode = match v {
                    "0" => MacdMode::Off,
                    "1" => MacdMode::Only,
                    "2" => MacdMode::OrTake,
                    _ => bail!("extras mx: 0 off, 1 the MACD exit replaces the take, 2 the MACD exit or the take"),
                }
            }
            "mr" => {
                let mut rule = 0u8;
                for ch in v.chars() {
                    rule |= match ch {
                        'R' => RULE_R,
                        'G' => RULE_G,
                        'T' => RULE_T,
                        'P' => RULE_P,
                        _ => bail!("extras mr: letters R, G, T, P (a union: RG, RT, GT, RGT, GP ...); P = the peak armed by the zero cross (В-354)"),
                    };
                }
                if rule == 0 {
                    bail!("extras mr: R, G, T, P or a union");
                }
                ex.macd.rule = rule;
            }
            "mk" => {
                ex.macd.kind = match v {
                    "m" => ExitKind::Macd,
                    "t" => ExitKind::Timer,
                    "d" => ExitKind::Low,
                    "p" => ExitKind::Target,
                    _ => bail!("extras mk: m MACD, t timer, d first lower close, p fixed target"),
                }
            }
            "mo" => ex.macd.off_ms = v.parse()?,
            "mw" => ex.macd.bar_ms = v.parse()?,
            "mn" => ex.macd.timer_k = v.parse()?,
            "mp" => ex.macd.tgt_pct = v.parse()?,
            "ml" => ex.macd.lat_ms = v.parse()?,
            "md" => ex.macd.sig_delay_ms = v.parse()?,
            "mt" => ex.macd.slip = v.parse()?,
            "sl" => ex.macd.stop_lat_ms = v.parse()?,
            "sb" => {
                ex.macd.stop_standing = match v {
                    "0" => false,
                    "1" => true,
                    _ => bail!("extras sb: 0 the stop fires on a print, 1 at once when the price already stands beyond it"),
                }
            }
            "mi" => {
                ex.macd.intrabar = match v {
                    "0" => false,
                    "1" => true,
                    _ => bail!("extras mi: 0 on the closed bars, 1 on every print (the forming bar's provisional close)"),
                }
            }
            "mf" => ex.macd.fast = v.parse()?,
            "ms" => ex.macd.slow = v.parse()?,
            "mg" => ex.macd.sig = v.parse()?,
            "mb" => ex.macd.skip = v.parse()?,
            "zf" | "zs" | "zg" | "zx" => {
                let z = ex.macd.second.get_or_insert(SecondSet {
                    fast: 0,
                    slow: 0,
                    sig: 0,
                    zero: false,
                });
                match k {
                    "zf" => z.fast = v.parse()?,
                    "zs" => z.slow = v.parse()?,
                    "zg" => z.sig = v.parse()?,
                    _ => {
                        z.zero = match v {
                            "0" => false,
                            "1" => true,
                            _ => bail!("extras zx: 0 the first lower bar of the second set, 1 the second set back at zero"),
                        }
                    }
                }
            }
            "hs" => {
                ex.macd.handover = match v {
                    "0" => false,
                    "1" => true,
                    _ => bail!("extras hs: 1 a position in plus at the first set's break is handed over to the second exit, 0 rule P as is"),
                }
            }
            "hx" | "hl" => {
                let on = match v {
                    "0" => false,
                    "1" => true,
                    _ => bail!("extras hx / hl: 1 or 0 (hx: a handed position leaves at the first bar close in minus; hl: the state is each lot's own)"),
                };
                if k == "hx" {
                    ex.macd.strict = on;
                } else {
                    ex.macd.own_state = on;
                }
            }
            "pn" => ex.macd.count = v.parse()?,
            "zn" => ex.macd.count2 = v.parse()?,
            "hh" => ex.macd.hold_ms = v.parse()?,
            "mq" | "zq" => {
                let flow = match v {
                    "p" => false,
                    "f" => true,
                    _ => bail!("extras mq / zq: the series the MACD reads, p the price, f the flow (cumulative signed taker $)"),
                };
                if k == "mq" {
                    ex.macd.flow = flow;
                } else {
                    ex.macd.flow2 = flow;
                }
            }
            "pa" => {
                ex.macd.armed_at_entry = match v {
                    "0" => false,
                    "1" => true,
                    _ => bail!("extras pa: 1 a lot that enters in its favourable colour is armed at once, 0 it waits for the cross"),
                }
            }
            "rn" => {
                ex.macd.renew = match v {
                    "0" => false,
                    "1" => true,
                    _ => bail!("extras rn: 1 a rung is re-armed only after a print at or through the live centre, 0 at the print after the exit"),
                }
            }
            "fc" => {
                ex.fc = v.parse::<u16>().ok().filter(|&x| x <= 1000).ok_or_else(|| {
                    anyhow!("extras fc: the fill cap in % of the matching $ of the order's second, 0 off, 100 = P, 25 = S1 (at most 1000)")
                })?
            }
            "fs" => {
                ex.fs = match v {
                    "0" => false,
                    "1" => true,
                    _ => bail!("extras fs: the side rules of the fill (no cap), 0 off, 1 on"),
                }
            }
            "cb" => {
                ex.cb = v.parse::<u8>().ok().filter(|&x| usize::from(x) <= crate::wickentry::coinban::MAX_RULES).ok_or_else(|| {
                    anyhow!("extras cb: the liquidity ban, 0 off, 1 .. 32 = the place of the rule in the ban table (1 P, 2 S1, 3 S2 of the critic's design)")
                })?
            }
            "kd" => ex.keep.dist = pct(k, v.parse()?)?,
            "kw" => {
                ex.keep.edge = v == "e";
                if !ex.keep.edge {
                    ex.keep.late_ms = ms(k, v.parse()?, 1)?;
                }
            }
            "kl" => {
                ex.keep.level_late = match v {
                    "0" => false,
                    "1" => true,
                    _ => bail!("extras kl: 0 or 1 (the new level of a second stands only `kw` ms after the edge)"),
                }
            }
            "be" => ex.blow.x = pct(k, v.parse()?)?,
            "bo" => ex.blow.off = offset(k, v.parse()?)?,
            "b2" => ex.blow.second = pct(k, v.parse()?)?,
            "bb" => ex.blow.bounce = pct(k, v.parse()?)?,
            "bw" => ex.blow.win_ms = ms(k, v.parse()?, 1)?,
            "bd" => ex.blow.delay_ms = ms(k, v.parse()?, 0)?,
            "bl" => {
                life_wave = v == "w";
                if life_wave {
                    ex.blow.wave.get_or_insert(BlowCfg::WAVE);
                } else {
                    ex.blow.life_ms = ms(k, v.parse()?, 1)?;
                }
            }
            "wf" => ex.blow.wave.get_or_insert(BlowCfg::WAVE).0 = v.parse()?,
            "ws" => ex.blow.wave.get_or_insert(BlowCfg::WAVE).1 = v.parse()?,
            "wg" => ex.blow.wave.get_or_insert(BlowCfg::WAVE).2 = v.parse()?,
            "wo" => ex.blow.wave_off = Some(v.parse()?),
            "bf" => ex.blow.flight_ms = ms(k, v.parse()?, 0)?,
            "bt" => ex.blow.take_ms = ms(k, v.parse()?, 1)?,
            "bk" => ex.blow.break_ms = ms(k, v.parse()?, 0)?,
            "bx" => ex.blow.bx = v.parse()?,
            "br" => {
                ensure!(v == "w", "extras br: w, the whole ms of the bounce is read");
                ex.blow.whole = true;
            }
            "bn" => ex.blow.wait_ms = ms(k, v.parse()?, 0)?,
            "hd" => ex.blow.hold_ms = ms(k, v.parse()?, 0)?,
            "bm" => {
                ex.blow.mark = v.parse()?;
                ensure!(
                    ex.blow.mark > 0.0 && ex.blow.mark <= 10.0,
                    "extras bm: the border of the mark, in (0, 10]"
                );
            }
            "nr" => ex.blow.news_ms = Some(ms(k, v.parse()?, 0)?),
            "ma" => {
                ex.blow.gate = match v {
                    "a" => MarkGate::Skip,
                    "b" => MarkGate::Wait,
                    "c" => MarkGate::Tape,
                    _ => bail!("extras ma: a no order after a big mark row, b the order waits for a calm row, c as a on the futures' own rows"),
                }
            }
            "wx" => {
                ex.blow.wx = match v {
                    "1" => 1,
                    "2" => 2,
                    "12" => 12,
                    _ => bail!("extras wx: 1 the first extreme, 2 the next one, 12 both in turn"),
                }
            }
            "bi" => {
                ensure!(v == "1", "extras bi: 1, the arrival stands before the prints of its ms");
                ex.blow.arrival_first = true;
            }
            "bs" => {
                with_move = match v {
                    "a" => false,
                    "f" => true,
                    _ => bail!("extras bs: a against the blow, f with it (give bg)"),
                }
            }
            "bg" => {
                form = Some(match v {
                    "x" => With::Break,
                    "n" => With::Now,
                    _ => bail!("extras bg: x at the break of the extreme after a bounce, n at once"),
                })
            }
            "bq" => ex.blow.quiet_ms = ms(k, v.parse()?, 0)?,
            "bh" => {
                (ex.blow.state, ex.blow.turn) = match v {
                    "0" => (false, false),
                    "1" => (true, false),
                    "2" => (true, true),
                    _ => bail!("extras bh: 1 our own order or lot keeps the side from the next blow (no `bq`), 2 and after a stop until the exit MACD turns, 0 the quiet time"),
                }
            }
            "ba" => {
                ex.blow.alone = match v {
                    "0" => false,
                    "1" => true,
                    _ => bail!("extras ba: 1 the blow entry alone, 0 beside the ladder"),
                }
            }
            _ if ex.macd.rr.set(k, v)? => {}
            _ if ex.macd.ev.set(k, v)? => {}
            _ => bail!(
                "extras {k:?}: kd, kw, kl, rt, rx, rs, rsl, rsh, rq, rd, rw, rn3, rp, be, bw, bd, bl, bo, b2, bq, bh, bb, ba, bf, bx, br, bn, hd, bm, nr, ma, bi, bs, bg, bt, bk, pa, wf, ws, wg, kg, cl, nw, sf, taux, topn, rg, dmax, ls, lk, ln, np, nlo, nhi, nsrc, lr, ihs, sr, sg, sp, mx, mk, mr, mf, ms, mg, mb, mo, mw, mn, mp, ml, md, mt, mi, zf, zs, zg, zx, zn, zq, mq, pn, hs, hh, hx, hl, rn, cb, fc, fs"
            ),
        }
    }
    let b = &ex.blow;
    ensure!(
        b.hold_ms == 0 || (b.bx > 0 && b.bounce > 0.0 && b.wait_ms == 0),
        "extras hd: the hold of the order of `bx` on a bounce, without `bn`"
    );
    ensure!(
        b.gate == MarkGate::Off || (b.bx > 0 && b.bounce > 0.0 && b.wait_ms == 0 && b.hold_ms == 0),
        "extras ma: the order of `bx` on a bounce, without `bn` and `hd`"
    );
    ensure!(
        b.mark <= 0.0
            || (b.bx == 2 && b.whole && b.hold_ms == 0 && b.gate == MarkGate::Off && b.wx == 1),
        "extras bm: the order of bx=2;br=w, without hd, ma and wx"
    );
    ensure!(
        b.news_ms.is_none() || b.bx >= 2,
        "extras nr: the news of a refused send, `bx` 2 or 3"
    );
    if b.state && (b.second > 0.0 || b.wx != 1 || b.follows()) {
        bail!("extras bh: one order of a side at a time: no b2, wx=1, not bs=f");
    }
    if ex.keep.level_late && (!ex.keep.on() || ex.keep.edge) {
        bail!("extras kl: it needs kd > 0 and a delay kw in ms");
    }
    if ex.fp.kg > 1.0 {
        bail!("extras kg: a gain in (0, 1]");
    }
    if ex.fp.nw <= SMIN || ex.fp.nw > 7200 {
        bail!("extras nw: more than the warm-up {SMIN} s, at most 7200 s");
    }
    if ex.topn < 0 {
        bail!("extras topn: the top coins of the hour rank, 0 = the rank is not read");
    }
    if ex.nlo > 0.0 && ex.nhi > 0.0 && ex.nlo >= ex.nhi {
        bail!("extras nlo / nhi: the lower bound must be below the upper");
    }
    // the stop beside the MACD exit (TK-1125 combos): `Only` races the signal against the stop, `OrTake` the signal against the take and the stop. Run K's rung gate (`Wick`, no window) stays tied to the engine's entries and is refused with the signal exit: the
    // gate changes which rungs exist, the combos compare exits on the same entries
    if ex.ihs > 0.0 && ex.macd.mode != MacdMode::Off && ex.stop_cfg() == StopCfg::OFF {
        bail!("extras ihs / mx: run K's stop (sr=w, sg=0) cannot be combined with the MACD exit (it gates the rungs); use sr=f|d or sg > 0");
    }
    if ex.ihs == 0.0 && (ex.sr != StopRef::Wick || ex.sg > 0.0 || !ex.sp) {
        bail!("extras sr / sg / sp: they need the stop distance ihs > 0");
    }
    ex.macd.stop = ex.stop_cfg();
    // the exits tied to the risk (`riskexit`): the target alone when `rt` comes without a form
    let rr = &mut ex.macd.rr;
    if !rr.on() && rr.k > 0.0 {
        rr.form = RrForm::Target;
    }
    rr.check(ex.ihs, ex.sr == StopRef::Average, ex.sg)?;
    let m = &ex.macd;
    if !(0..=10_000).contains(&m.stop_lat_ms) {
        bail!("extras sl: the extra delay of the stop's order, 0 .. 10000 ms");
    }
    if m.stop_lat_ms > 0 && ex.ihs == 0.0 && !m.rr.on() {
        bail!("extras sl: it delays the stop's order, there is no stop (ihs, or rx)");
    }
    if m.stop_standing && ex.ihs == 0.0 {
        bail!("extras sb: it fires the stop sooner, there is no stop (ihs)");
    }
    if m.stop_standing && m.rr.on() {
        bail!("extras sb: the risk exits (rx) walk their own stop, it is not built there");
    }
    // the other forms rest a target or move the stop, which the delayed order is not raced against
    if m.stop_lat_ms > 0 && m.rr.on() && m.rr.form != RrForm::Base {
        bail!("extras sl: of the risk exits it is built for rx=b alone");
    }
    if m.rr.on() {
        // the breaks are read from the closed bars of one set; `rx=t` reads none
        let plain = m.kind == ExitKind::Macd
            && !m.intrabar
            && m.second.is_none()
            && !m.handover
            && m.count == 1
            && m.count2 == 1
            && !m.flow
            && !m.flow2
            && m.hold_ms == -1;
        if !plain || (m.rr.form != RrForm::Target && m.mode != MacdMode::Only) {
            bail!("extras rx: m, r, h and s need mx=1; no mk / mi / zf / hs / pn / zn / mq / zq / hh with any form");
        }
    }
    if ex.sr == StopRef::Average && ex.macd.own_state {
        bail!("extras sr=a: the average of the position's lots, hl=1 holds each lot on its own");
    }
    match (with_move, form) {
        (true, Some(w)) => ex.blow.with = w,
        (false, None) => {}
        _ => bail!("extras bs / bg: bs=f takes a form bg=x or bg=n, and bg needs bs=f"),
    }
    let b = ex.blow;
    if b.follows() {
        // the risk exits charge a maker entry where they read a lot's result, and netting (which holds the taker fee) is off under them
        if ex.macd.rr.on() {
            bail!("extras bs=f: without the risk exits (rt ...)");
        }
        if b.second > 0.0
            || (b.off > 0.0 && b.with != With::Break)
            || b.off < 0.0
            || b.delay_ms != BlowCfg::OFF.delay_ms
        {
            bail!("extras bs=f / b2 / bo / bd: a taker order with the move has no second order or delay, and bo only with bg=x");
        }
        if (b.with == With::Break) != (b.bounce > 0.0) || (b.with == With::Now && b.wave.is_some())
        {
            bail!("extras bg: x needs a bounce bb > 0, n takes neither bb nor bl=w");
        }
        if ex.macd.mode != MacdMode::Only || ex.macd.handover {
            bail!(
                "extras bs=f: the exit is the MACD's own (mx=1), without the state handover (hs)"
            );
        }
        if ex.ihs > 0.0 && ex.sr != StopRef::Average {
            bail!("extras bs=f / ihs: the % stop of an entry with the move is from the average entry (sr=a)");
        }
    }
    if b.bx > 3
        || (b.bx > 0 && (b.follows() || b.bounce <= 0.0 || b.second > 0.0 || b.flight_ms <= 0))
    {
        bail!("extras bx: 1, 2 or 3, the order in flight of the bounce entry (bb, bf above 0, against the move, no second order)");
    }
    if b.whole && b.bx == 0 {
        bail!("extras br: the reading of the robot of bx");
    }
    if b.wait_ms > 0 && (b.bx != 2 || (b.whole && b.mark <= 0.0)) {
        bail!("extras bn: the wait of the post-only robot (bx=2), with br=w only beside bm");
    }
    if b.arrival_first && b.bx == 0 {
        bail!("extras bi: the arrival of an order of bx");
    }
    if b.wx != 1 && (b.bx != 2 || b.follows() || b.second > 0.0) {
        bail!("extras wx: the order of the next extreme is the post-only one (bx=2), no second order, against the move");
    }
    if b.with != With::Break && b.break_ms != 0 {
        bail!("extras bk: the least time from the extreme to its break, bg=x");
    }
    if !b.follows() && b.take_ms != BlowCfg::OFF.take_ms {
        bail!("extras bt: the life of the taker order of bs=f");
    }
    if !b.on() && b != BlowCfg::OFF {
        bail!("extras bw / bd / bl / bo / b2 / bq / bb / ba / bf / wf / ws / wg / wo: they need the blow entry, be > 0");
    }
    if let Some((fast, slow, sig)) = b.wave {
        if !life_wave {
            bail!("extras wf / ws / wg: the wave of bl=w, give it");
        }
        if fast < 1 || fast >= slow || sig < 1 || slow > 2000 || sig > 2000 {
            bail!("extras wf / ws / wg: 1 <= fast < slow <= 2000, 1 <= signal <= 2000");
        }
    }
    if b.wave_off
        .is_some_and(|o| b.wave.is_none() || !(0..BUCKET_MS).contains(&o))
    {
        bail!("extras wo: the offset of the 250-ms bars of the wave, 0 <= wo < 250, with bl=w");
    }
    if b.second > 0.0 && ex.np {
        // the netting of np=1 runs after the whole pass: a second order outlives a first lot netted by an opposite blow, stands as a naked position and its stop counts the closed lot (verifier, TK-1125)
        bail!("extras b2 / np=1: the second order is not taken back when an opposite blow nets its first lot; b2 is not available with netting");
    }
    if b.bounce > 0.0 && b.delay_ms != BlowCfg::OFF.delay_ms {
        bail!("extras bb / bd: the bounce form replaces the delay, give only one");
    }
    if b.on() && (ex.cb != 0 || ex.nlo > 0.0 || ex.nhi > 0.0) {
        bail!("extras be / cb / nlo / nhi: the blow entry reads the selector alone, the ban and the volatility bounds are not built for it");
    }
    ex.macd.check_events()?;
    let m = &ex.macd;
    if m.fast < 1 || m.fast >= m.slow || m.sig < 1 || m.slow > 2000 || m.sig > 2000 || m.skip > 1000
    {
        bail!(
            "extras mf / ms / mg / mb: 1 <= fast < slow <= 2000, 1 <= signal <= 2000, skip <= 1000"
        );
    }
    if let Some(z) = m.second {
        if m.mode == MacdMode::Off
            || m.kind != ExitKind::Macd
            || m.rule != RULE_P
            || m.intrabar
            || z.fast < 1
            || z.fast >= z.slow
            || z.sig < 1
            || z.slow > 2000
            || z.sig > 2000
        {
            bail!("extras zf / zs / zg / zx: the second set needs mx=1|2, mr=P on closed bars and all three periods, 1 <= zf < zs <= 2000, 1 <= zg <= 2000");
        }
    }
    if (m.handover || m.count != 1 || m.flow || m.count2 != 1 || m.flow2 || m.hold_ms != -1)
        && (m.mode == MacdMode::Off || m.kind != ExitKind::Macd || m.rule != RULE_P || m.intrabar)
    {
        bail!("extras hs / pn / zn / mq / zq / hh: they need mx=1|2 and mr=P on closed bars");
    }
    if m.armed_at_entry
        && (m.mode == MacdMode::Off
            || m.kind != ExitKind::Macd
            || m.rule != RULE_P
            || m.handover
            || m.second.is_some()
            || m.rr.on())
    {
        bail!("extras pa: it needs mx=1|2 and mr=P, without hs, a second set or the risk exits");
    }
    if !(1..=1000).contains(&m.count) || !(1..=1000).contains(&m.count2) {
        bail!("extras pn / zn: 1 .. 1000 weaker bars in a row");
    }
    if !(-1..=600_000).contains(&m.hold_ms) {
        bail!("extras hh: the extra hold in ms, 0 .. 600000; -1 = none");
    }
    if m.handover {
        // one second exit: the second set or the fixed hold. The fill cap sizes the entries (the weights of the average); its split of a maker exit is not the handover's, so the cap goes with `mx=1` only (no maker exit there)
        if m.second.is_some() == (m.hold_ms >= 0)
            || ex.fs
            || (ex.fc != 0 && m.mode != MacdMode::Only)
        {
            bail!(
                "extras hs: exactly one second exit, zf / zs / zg or hh; fc only with mx=1; no fs"
            );
        }
    } else if m.strict
        || m.own_state
        || m.count2 != 1
        || m.flow2
        || m.hold_ms != -1
        || (m.second.is_some() && m.keyed())
    {
        bail!("extras hx / hl / zn / zq / hh, and a second set beside pn / mq: they need hs=1");
    }
    if m.flow2 && m.second.is_none() {
        bail!("extras zq: it needs the second set zf / zs / zg");
    }
    if m.intrabar && m.kind != ExitKind::Macd {
        bail!("extras mi: the intrabar evaluation is the MACD's (mk=m)");
    }
    if !BAR_MS_ALLOWED.contains(&m.bar_ms) {
        bail!("extras mw: the MACD bar is 100, 125, 250 or 500 ms");
    }
    if !(0..m.bar_ms).contains(&m.off_ms)
        || m.timer_k > 100_000
        || !m.tgt_pct.is_finite()
        || m.tgt_pct <= 0.0
        || !(-1..=10_000).contains(&m.lat_ms)
        || !(0..=10_000).contains(&m.sig_delay_ms)
        || m.slip > 100
    {
        bail!("extras mo / mn / mp / ml / md / mt: 0 <= offset < the bar (mw) ms, timer <= 100000 bars, target > 0 %, delay -1 (the engine's) .. 10000 ms, signal delay 0 .. 10000 ms, slippage <= 100 ticks");
    }
    if ex.lr > 0.0 {
        // a geometric ladder reads one stored multiple (`LAD_WIDE[lk]`) and then multiplies: its rung count is not bounded by the stored list (TK-1125 run M)
        if ex.ln < 1 || ex.ln > LN_MAX_GEO || ex.lk >= LAD_WIDE.len() {
            bail!(
                "extras lk / ln with lr: lk < {}, 1 <= ln <= {LN_MAX_GEO}",
                LAD_WIDE.len()
            );
        }
    } else if ex.ln < 1 || ex.lk + ex.ln > LAD_WIDE.len() {
        bail!(
            "extras lk / ln: at least one rung, lk + ln <= {}",
            LAD_WIDE.len()
        );
    }
    Ok(ex)
}

/// The extras of a base as the `;key=value` tail of its name: only the axes off the stored value.
fn extras_suffix(e: &Extras) -> String {
    let l = Extras::LIVE;
    let mut s = String::new();
    if e.fp.kg.to_bits() != l.fp.kg.to_bits() {
        s.push_str(&format!(";kg={}", e.fp.kg));
    }
    if e.fp.cl.to_bits() != l.fp.cl.to_bits() {
        s.push_str(&format!(";cl={}", e.fp.cl));
    }
    if e.fp.nw != l.fp.nw {
        s.push_str(&format!(";nw={}", e.fp.nw));
    }
    if e.fp.sfloor.to_bits() != l.fp.sfloor.to_bits() {
        s.push_str(&format!(";sf={}", e.fp.sfloor));
    }
    if e.taux.to_bits() != l.taux.to_bits() {
        s.push_str(&format!(";taux={}", e.taux));
    }
    if e.topn != l.topn {
        s.push_str(&format!(";topn={}", e.topn));
    }
    if e.rg.to_bits() != l.rg.to_bits() {
        s.push_str(&format!(";rg={}", e.rg));
    }
    if e.dmax.to_bits() != l.dmax.to_bits() {
        s.push_str(&format!(";dmax={}", e.dmax));
    }
    if e.ls.to_bits() != l.ls.to_bits() {
        s.push_str(&format!(";ls={}", e.ls));
    }
    if e.lk != l.lk {
        s.push_str(&format!(";lk={}", e.lk));
    }
    if e.ln != l.ln {
        s.push_str(&format!(";ln={}", e.ln));
    }
    if e.np != l.np {
        s.push_str(&format!(";np={}", u8::from(e.np)));
    }
    if e.nlo.to_bits() != l.nlo.to_bits() {
        s.push_str(&format!(";nlo={}", e.nlo));
    }
    if e.nhi.to_bits() != l.nhi.to_bits() {
        s.push_str(&format!(";nhi={}", e.nhi));
    }
    if e.nsrc != l.nsrc {
        s.push_str(&format!(";nsrc={}", e.nsrc));
    }
    if e.lr.to_bits() != l.lr.to_bits() {
        s.push_str(&format!(";lr={}", e.lr));
    }
    if e.ihs.to_bits() != l.ihs.to_bits() {
        s.push_str(&format!(";ihs={}", e.ihs));
    }
    if e.sr != l.sr {
        s.push_str(match e.sr {
            StopRef::Fill => ";sr=f",
            StopRef::Average => ";sr=a",
            StopRef::Deep => ";sr=d",
            StopRef::Wick => ";sr=w",
        });
    }
    if e.sg.to_bits() != l.sg.to_bits() {
        s.push_str(&format!(";sg={}", e.sg));
    }
    if e.sp != l.sp {
        s.push_str(&format!(";sp={}", u8::from(e.sp)));
    }
    if e.blow.on() {
        let (b, d) = (&e.blow, &BlowCfg::OFF);
        s.push_str(&format!(";be={}", b.x * 100.0));
        for (k, v, dv) in [
            ("bw", b.win_ms, d.win_ms),
            ("bd", b.delay_ms, d.delay_ms),
            ("bl", b.life_ms, d.life_ms),
            ("bq", b.quiet_ms, d.quiet_ms),
            ("bf", b.flight_ms, d.flight_ms),
            ("hd", b.hold_ms, d.hold_ms),
            ("bt", b.take_ms, d.take_ms),
            ("bk", b.break_ms, d.break_ms),
        ] {
            if v != dv {
                s.push_str(&format!(";{k}={v}"));
            }
        }
        if let Some(v) = b.news_ms.filter(|&v| v != b.flight_ms) {
            s.push_str(&format!(";nr={v}"));
        }
        for (k, v) in [("bo", b.off), ("b2", b.second), ("bb", b.bounce)] {
            if v != 0.0 {
                s.push_str(&format!(";{k}={}", v * 100.0));
            }
        }
        if let Some((fast, slow, sig)) = b.wave {
            s.push_str(";bl=w");
            if (fast, slow, sig) != BlowCfg::WAVE {
                s.push_str(&format!(";wf={fast};ws={slow};wg={sig}"));
            }
        }
        if let Some(off) = b.wave_off {
            s.push_str(&format!(";wo={off}"));
        }
        match b.with {
            With::Against => {}
            With::Break => s.push_str(";bs=f;bg=x"),
            With::Now => s.push_str(";bs=f;bg=n"),
        }
        if b.bx > 0 {
            s.push_str(&format!(";bx={}", b.bx));
        }
        if b.whole {
            s.push_str(";br=w");
        }
        if b.wait_ms > 0 {
            s.push_str(&format!(";bn={}", b.wait_ms));
        }
        if b.mark > 0.0 {
            s.push_str(&format!(";bm={}", b.mark));
        }
        if b.wx != 1 {
            s.push_str(&format!(";wx={}", b.wx));
        }
        if b.arrival_first {
            s.push_str(";bi=1");
        }
        if b.state {
            s.push_str(if b.turn { ";bh=2" } else { ";bh=1" });
        }
        if b.alone {
            s.push_str(";ba=1");
        }
    }
    let (m, lm) = (&e.macd, &l.macd);
    if m.mode != lm.mode {
        let v = match m.mode {
            MacdMode::Off => 0,
            MacdMode::Only => 1,
            MacdMode::OrTake => 2,
        };
        s.push_str(&format!(";mx={v}"));
    }
    if m.rule != lm.rule {
        s.push_str(&format!(";mr={}", m.rule_name()));
    }
    if m.fast != lm.fast {
        s.push_str(&format!(";mf={}", m.fast));
    }
    if m.slow != lm.slow {
        s.push_str(&format!(";ms={}", m.slow));
    }
    if m.sig != lm.sig {
        s.push_str(&format!(";mg={}", m.sig));
    }
    if m.skip != lm.skip {
        s.push_str(&format!(";mb={}", m.skip));
    }
    if m.kind != lm.kind {
        let v = match m.kind {
            ExitKind::Macd => "m",
            ExitKind::Timer => "t",
            ExitKind::Low => "d",
            ExitKind::Target => "p",
        };
        s.push_str(&format!(";mk={v}"));
    }
    if m.off_ms != lm.off_ms {
        s.push_str(&format!(";mo={}", m.off_ms));
    }
    if m.bar_ms != lm.bar_ms {
        s.push_str(&format!(";mw={}", m.bar_ms));
    }
    if m.ev.on() {
        s.push_str(&m.ev.keys());
    }
    if m.timer_k != lm.timer_k {
        s.push_str(&format!(";mn={}", m.timer_k));
    }
    if m.tgt_pct.to_bits() != lm.tgt_pct.to_bits() {
        s.push_str(&format!(";mp={}", m.tgt_pct));
    }
    if m.lat_ms != lm.lat_ms {
        s.push_str(&format!(";ml={}", m.lat_ms));
    }
    if m.sig_delay_ms != lm.sig_delay_ms {
        s.push_str(&format!(";md={}", m.sig_delay_ms));
    }
    if m.slip != lm.slip {
        s.push_str(&format!(";mt={}", m.slip));
    }
    if m.stop_lat_ms != lm.stop_lat_ms {
        s.push_str(&format!(";sl={}", m.stop_lat_ms));
    }
    if m.stop_standing != lm.stop_standing {
        s.push_str(&format!(";sb={}", u8::from(m.stop_standing)));
    }
    if m.intrabar != lm.intrabar {
        s.push_str(&format!(";mi={}", u8::from(m.intrabar)));
    }
    if let Some(z) = m.second {
        s.push_str(&format!(";zf={};zs={};zg={}", z.fast, z.slow, z.sig));
        if z.zero {
            s.push_str(";zx=1");
        }
    }
    if m.handover {
        s.push_str(";hs=1");
    }
    if m.count != lm.count {
        s.push_str(&format!(";pn={}", m.count));
    }
    if m.count2 != lm.count2 {
        s.push_str(&format!(";zn={}", m.count2));
    }
    if m.flow {
        s.push_str(";mq=f");
    }
    if m.flow2 {
        s.push_str(";zq=f");
    }
    if m.hold_ms != lm.hold_ms {
        s.push_str(&format!(";hh={}", m.hold_ms));
    }
    if m.strict {
        s.push_str(";hx=1");
    }
    if m.own_state {
        s.push_str(";hl=1");
    }
    if m.armed_at_entry != lm.armed_at_entry {
        s.push_str(&format!(";pa={}", u8::from(m.armed_at_entry)));
    }
    if m.renew != lm.renew {
        s.push_str(&format!(";rn={}", u8::from(m.renew)));
    }
    if e.cb != l.cb {
        s.push_str(&format!(";cb={}", e.cb));
    }
    if e.fc != l.fc {
        s.push_str(&format!(";fc={}", e.fc));
    }
    if e.fs != l.fs {
        s.push_str(&format!(";fs={}", u8::from(e.fs)));
    }
    m.rr.suffix(&mut s);
    s
}

fn parse_arm(f: &[&str]) -> Result<Arm> {
    match f {
        [] => Ok(ARM0),
        [m, k] => {
            let (m, k): (i64, i64) = (m.parse()?, k.parse()?);
            // k = 0 (TK-1125 run F): no known wick is needed, a second is armed by the hour rank alone (`sel_mask`: `count >= 0` always holds)
            if m <= 0 || k < 0 {
                bail!("arm {m}:{k}: minutes must be positive and the wick count not negative");
            }
            Ok((m, k))
        }
        _ => bail!("arm: `armmin:armk` or nothing"),
    }
}

/// A base cell with an optional `;key=value` tail of retune axes (`Extras`): `r2:10:p15:a0.33@1;kg=0.025;taux=40;ls=2`.
pub fn parse_base(s: &str) -> Result<Base> {
    let Some((head, tail)) = s.split_once(';') else {
        return parse_core(s);
    };
    let inner = parse_core(head)?;
    let ex = parse_extras(tail)?;
    if ex == Extras::LIVE {
        Ok(inner)
    } else {
        Ok(Base::Ex(Box::new(ExBase { inner, ex })))
    }
}

/// [`parse_base`] for the engines that do not read the NATR cut (the plain `run`, the traced run): a base with `nlo`, `nhi` or `nsrc` is refused there, so a cut is never silently ignored.
pub fn parse_plain_base(s: &str) -> Result<Base> {
    let b = parse_base(s)?;
    let e = b.extras();
    if e.natr_cut() || e.nsrc != Extras::LIVE.nsrc {
        bail!("base {s:?}: the NATR cut (nlo / nhi / nsrc) is read by `retune run` only");
    }
    if e.macd != Extras::LIVE.macd {
        bail!("base {s:?}: the MACD exit (mx / mk / mr / mf / ms / mg / mb / mo / mw / mn / mp / ml / md / mt / mi) is read by `retune run` only");
    }
    Ok(b)
}

/// TK-1125: the seconds `lo..hi` of the grid that starts at `w0` whose coin NATR (the minute series `natr`, a fraction of the price) lies strictly above `nlo` and strictly below `nhi` percent (0 = no bound); false elsewhere and wherever the NATR is unknown (NaN: no cut-off can say it is inside).
pub fn natr_band_mask(
    natr: &[f32],
    w0: i64,
    lo: usize,
    hi: usize,
    ns1: usize,
    nlo: f64,
    nhi: f64,
) -> Vec<bool> {
    let mut m = vec![false; ns1];
    for (s, slot) in m.iter_mut().enumerate().take(hi.min(ns1)).skip(lo) {
        let v = natr_at(natr, w0, i64::try_from(s).unwrap_or(0)) * 100.0;
        *slot = v.is_finite() && (nlo <= 0.0 || v > nlo) && (nhi <= 0.0 || v < nhi);
    }
    m
}

fn parse_core(s: &str) -> Result<Base> {
    let f: Vec<&str> = s.split(':').collect();
    match f.as_slice() {
        ["r3", share, cap, mode, re, arm @ ..] => Ok(Base::R3 {
            share_min: share.parse()?,
            cap_n: cap.parse()?,
            cap_mode: mode.parse()?,
            reentry: re.parse::<i64>()? != 0,
            arm: parse_arm(arm)?,
        }),
        ["r2", w, floor, gate, rest @ ..] => {
            let floor = if *floor == "p15" {
                Floor::P15
            } else if *floor == "none" {
                Floor::None
            } else {
                let x: f64 = floor.parse().map_err(|_| {
                    anyhow!("r2 floor {floor:?}: `p15` or a floor in percent of the price")
                })?;
                if x.is_nan() || x <= 0.0 {
                    bail!("r2 floor {floor:?}: percent must be positive");
                }
                Floor::Pct(x)
            };
            let g = gate
                .strip_prefix('a')
                .ok_or_else(|| anyhow!("r2 gate {gate:?}: only the approach share `a<th>@<q>` is ported"))?;
            let (th, q) = g
                .split_once('@')
                .ok_or_else(|| anyhow!("r2 gate {gate:?}: no @q"))?;
            let q: usize = q.parse()?;
            if q >= SHP.len() {
                bail!("r2 gate {gate:?}: q must be 0, 1 or 2");
            }
            let (cap_n, cap_mode, reentry, arm) = match rest {
                [] => (0, 1, false, ARM0),
                [cap, mode, re, arm @ ..] => (
                    cap.parse()?,
                    mode.parse()?,
                    re.parse::<i64>()? != 0,
                    parse_arm(arm)?,
                ),
                _ => bail!("base {s:?}: after the gate `cap:mode:re[:armmin:armk]`"),
            };
            Ok(Base::R2 {
                w: w.parse()?,
                q,
                th: th.parse()?,
                floor,
                cap_n,
                cap_mode,
                reentry,
                arm,
            })
        }
        ["g2", w, fl, g] => Ok(Base::G2(parse_cell(&format!("{w}:{fl}:{g}"))?)),
        _ => bail!("base {s:?}: ported cells are `r3:share:cap:mode:re[:armmin:armk]`, `r2:W:<p15|pct>:a<th>@<q>[:cap:mode:re[:armmin:armk]]` (share gate) and `g2:W:floor:gate` (floor p15 | none | %, gate none | d<v> | a<th>@<q>)"),
    }
}

fn cap_suffix(cap_n: i64, cap_mode: i64, reentry: bool) -> String {
    let mut s = String::from("-");
    if cap_n <= 0 {
        s.push_str("capnone");
    } else {
        s.push_str(&format!("cap{cap_n}"));
    }
    s.push_str(if reentry { "-reon" } else { "-reoff" });
    if cap_n > 0 && cap_mode == 0 {
        s.push_str("-capdrop");
    }
    s
}

fn arm_suffix(arm: Arm) -> String {
    if arm == ARM0 {
        String::new()
    } else {
        format!("-arm{}m{}k", arm.0, arm.1)
    }
}

/// The base name as the Python run files carry it (`base` of the npz): `r3:gate0.33-capnone-reoff`, `r2:W10-p15-a0.33@10/60`, `r2:W60-f2-a0.33@5/30` (the P7 cell names add `-arm720m1k`).
pub fn base_name(b: &Base) -> String {
    match b {
        Base::R3 {
            share_min,
            cap_n,
            cap_mode,
            reentry,
            arm,
        } => {
            let mut s = String::from("r3:");
            if *share_min <= 0.0 {
                s.push_str("nogate");
            } else {
                s.push_str(&format!("gate{share_min}"));
            }
            s.push_str(&cap_suffix(*cap_n, *cap_mode, *reentry));
            s.push_str(&arm_suffix(*arm));
            s
        }
        Base::R2 {
            w,
            q,
            th,
            floor,
            cap_n,
            cap_mode,
            reentry,
            arm,
        } => {
            let fl = floor_name(*floor);
            let (sa, sb) = SHP.get(*q).copied().unwrap_or((0, 0));
            let mut s = format!("r2:W{w}-{fl}-a{th}@{sa}/{sb}");
            if *cap_n > 0 || *reentry {
                s.push_str(&cap_suffix(*cap_n, *cap_mode, *reentry));
            }
            s.push_str(&arm_suffix(*arm));
            s
        }
        Base::G2(c) => format!("r2:{}", cell_name(c)),
        Base::Ex(e) => format!("{}{}", base_name(&e.inner), extras_suffix(&e.ex)),
    }
}

pub(crate) fn arm_of(b: &Base) -> Arm {
    match b {
        Base::R3 { arm, .. } | Base::R2 { arm, .. } => *arm,
        Base::G2(_) => ARM0,
        Base::Ex(e) => arm_of(&e.inner),
    }
}

/// The file tag of a base: `r2` / `r3`.
pub fn base_tag(b: &Base) -> &'static str {
    match b {
        Base::R3 { .. } => "r3",
        Base::R2 { .. } | Base::G2(_) => "r2",
        Base::Ex(e) => base_tag(&e.inner),
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub base: Base,
    pub phase: i64,
    /// the order delay of this configuration, ms (`LAT` = the stored 4)
    pub lat: i64,
}

/// The decoded tape of one window.
pub struct TapeWin {
    pub t: Vec<i64>,
    pub p: Vec<f64>,
    pub i0: usize,
    pub i1: usize,
    pub tick: f64,
    /// the range table of the window's prints (`engine::RangeMm`), built by the first long lot the netting reads an excursion for and shared by every cell of the window
    pub mm: OnceCell<RangeMm>,
    /// TK-1125 fill cap: the notional and the aggressor of every print of `t`, loaded only when a cell of the pass has `fc` / `fs`
    pub fill: Option<super::fillcap::FillTape>,
}

pub struct WinOut {
    pub status: u8,
    pub n_act: usize,
    pub n_cand: usize,
    pub rej: Rej,
    pub fills: Vec<Fill>,
    /// the order messages of the window by second (`wickentry::msgs`); empty unless the run is traced
    pub msgs: Vec<MsgEv>,
    pub trace: TraceStats,
}

/// Thread-seconds of the stages of a run (summed over windows, phases and coins): where the time goes.
#[derive(Default, Clone, Copy, Debug)]
pub struct Prof {
    /// the tape decode of a day file and the slice of a window
    pub decode: f64,
    /// `grid_filter` (y, centre, sigma) per window and phase, shared by every configuration of the phase
    pub filter: f64,
    /// the selector, second arrays, burst base, arming mask: per window and phase, shared
    pub arrays: f64,
    /// per configuration: the burst features, the armed-seconds mask of the base
    pub feat: f64,
    /// per configuration: the entry scan, the ledger and the base exit walks (`engine::gen`)
    pub gen: f64,
}

impl Prof {
    fn add(&mut self, o: &Prof) {
        self.decode += o.decode;
        self.filter += o.filter;
        self.arrays += o.arrays;
        self.feat += o.feat;
        self.gen += o.gen;
    }
}

pub(crate) fn blank(status: u8) -> WinOut {
    WinOut {
        status,
        n_act: 0,
        n_cand: 0,
        rej: Rej::default(),
        fills: Vec::new(),
        msgs: Vec::new(),
        trace: TraceStats::default(),
    }
}

/// The features of the windows asked, computed once per (window, phase).
pub(crate) struct FeatCache<'a> {
    pub(crate) bb: &'a super::grid::BurstBase,
    pub(crate) y: &'a [f64],
    /// the arming mask: the features are computed at its seconds only
    pub(crate) act: &'a [bool],
    pub(crate) got: Vec<(usize, Burst)>,
}

impl FeatCache<'_> {
    pub(crate) fn ensure(&mut self, w: usize) {
        if !self.got.iter().any(|(k, _)| *k == w) {
            self.got
                .push((w, burst_features_at(self.bb, self.y, w, self.act)));
        }
    }
    pub(crate) fn get(&self, w: usize) -> Option<&Burst> {
        self.got.iter().find(|(k, _)| *k == w).map(|(_, b)| b)
    }
}

/// The arrays of one (window, phase) that every configuration of the phase shares: the 1-s filter (`y`, centre `c`, sigma `sg`), one arming mask per arm asked (`acts[i]` of `arms[i]`), the second arrays at latency 4 ms, the burst base.
pub struct PhaseArrays {
    pub w0: i64,
    pub y: Vec<f64>,
    pub c: Vec<f64>,
    pub sg: Vec<f64>,
    /// the arming mask of each arm asked, in the order of the arms
    pub acts: Vec<Vec<bool>>,
    pub n_acts: Vec<usize>,
    /// the union of the masks when more than one arm was asked (the burst features are read at its seconds)
    act_union: Option<Vec<bool>>,
    pub s4: SecArrays,
    pub bb: BurstBase,
}

impl PhaseArrays {
    /// The seconds at which any asked arm is armed: the one mask of a single arm, else the union.
    pub fn act_u(&self) -> &[bool] {
        match (&self.act_union, self.acts.first()) {
            (Some(u), _) => u,
            (None, Some(a)) => a,
            (None, None) => &[],
        }
    }
}

/// The distinct arms of the configurations `idx`, in the order of first use.
pub fn arms_of(cfgs: &[Config], idx: &[usize]) -> Vec<Arm> {
    let mut arms: Vec<Arm> = Vec::new();
    for &ci in idx {
        let Some(cfg) = cfgs.get(ci) else {
            continue;
        };
        let a = arm_of(&cfg.base);
        if !arms.contains(&a) {
            arms.push(a);
        }
    }
    arms
}

/// The shared arrays of a window at a phase (`wick_p5.coin_job`'s steps up to the arming mask); one mask per arm of `arms` (the main selector with the window and the wick count of the arm, `wick_p7.py`).
#[allow(clippy::too_many_arguments)]
pub fn phase_arrays(
    tw: &TapeWin,
    d: i64,
    wend: i64,
    tk: &[i64],
    rank: &[i16],
    phase: i64,
    lat: i64,
    arms: &[Arm],
    prof: &mut Prof,
) -> PhaseArrays {
    phase_arrays_with(tw, d, wend, tk, rank, phase, lat, arms, prof, None)
}

/// `phase_arrays` with the shared tape index of the window (`grid::TapeIndex`): the last-print array of the filter and the second arrays at latency 0 and `LAT` are read from the bins instead of scanned from the prints, the same values bit for bit. Without an index, or with one of another grid origin / a phase off the 250 ms grid, the plain scans run.
#[allow(clippy::too_many_arguments)]
pub fn phase_arrays_with(
    tw: &TapeWin,
    d: i64,
    wend: i64,
    tk: &[i64],
    rank: &[i16],
    phase: i64,
    lat: i64,
    arms: &[Arm],
    prof: &mut Prof,
    idx: Option<&TapeIndex>,
) -> PhaseArrays {
    phase_arrays_ex(
        tw,
        d,
        wend,
        tk,
        rank,
        phase,
        lat,
        arms,
        prof,
        idx,
        &Extras::LIVE,
    )
}

/// `phase_arrays_with` with the retune axes that change the arrays of the window (`Extras`: the filter, the top-N, the range gate); `Extras::LIVE` is `phase_arrays_with`.
#[allow(clippy::too_many_arguments)]
pub fn phase_arrays_ex(
    tw: &TapeWin,
    d: i64,
    wend: i64,
    tk: &[i64],
    rank: &[i16],
    phase: i64,
    lat: i64,
    arms: &[Arm],
    prof: &mut Prof,
    idx: Option<&TapeIndex>,
    ex: &Extras,
) -> PhaseArrays {
    let t = tw.t.as_slice();
    let p = tw.p.as_slice();
    let base = (d - WARM).div_euclid(STEP) * STEP;
    let w0 = base + phase;
    let t_last = *t.last().unwrap_or(&w0);
    let ns = usize::try_from(((t_last - w0).div_euclid(STEP) + 1).max(0)).unwrap_or(0);
    let shared = idx
        .filter(|x| x.base == base && !p.is_empty())
        .and_then(|x| {
            TapeIndex::qoff(phase)
                .filter(|&q| x.covers(q, ns + 1))
                .map(|q| (x, q))
        });
    let t_a = Instant::now();
    let (y, c, sg) = match (shared, p.first()) {
        (Some((x, q)), Some(&first)) => {
            filter_from_y_fp(x.last_prints(p, q, ns + 1), first, &ex.fp)
        }
        _ => grid_filter_fp(t, p, w0, ns, &ex.fp),
    };
    prof.filter += t_a.elapsed().as_secs_f64();
    let t_a = Instant::now();
    let ns1 = c.len();
    let lo = grid_left(w0, d, ns1);
    let hi = grid_right(w0, wend, ns1);
    let s0 = match shared {
        Some((x, q)) => x.seconds0(q, ns1),
        None => second_arrays(t, p, w0, 0, ns1),
    };
    let r1 = move_r1(&s0, ns1);
    let bb = burst_base(&s0, ns1);
    let acts: Vec<Vec<bool>> = arms
        .iter()
        .map(|&(am, ak)| {
            let sl = Selector {
                n: ex.topn,
                k: ak,
                w_ms: am * 60_000,
            };
            let sel = sel_mask(&sl, w0, lo, hi, ns1, tk, rank, T0_MS);
            gate_mask(&sel, &r1, &sg, ex.rg)
        })
        .collect();
    let n_acts: Vec<usize> = acts
        .iter()
        .map(|a| a.iter().filter(|x| **x).count())
        .collect();
    // the burst features are read at the seconds of the UNION of the masks
    let act_union = if acts.len() == 1 {
        None
    } else {
        Some(
            (0..ns1)
                .map(|s| acts.iter().any(|a| a.get(s).copied().unwrap_or(false)))
                .collect(),
        )
    };
    // the shared index holds the second arrays of the stored delay `LAT` only
    let s4 = match shared {
        Some((x, q)) if lat == LAT => x.seconds_lat(q, ns1),
        _ => second_arrays(t, p, w0, lat, ns1),
    };
    prof.arrays += t_a.elapsed().as_secs_f64();
    PhaseArrays {
        w0,
        y,
        c,
        sg,
        acts,
        n_acts,
        act_union,
        s4,
        bb,
    }
}

/// `wick_r2.grid_job`: the share of every second, `R_short / R_long` of the windows `SHP[q]` (NaN where the long range is 0).
pub fn share_of(ra: &[f64], rb: &[f64]) -> Vec<f64> {
    ra.iter().zip(rb).map(|(&a, &b)| share_at(a, b)).collect()
}

/// One second of `share_of`: `a / b`, NaN where the long range `b` is 0.
#[inline]
pub fn share_at(a: f64, b: f64) -> f64 {
    if b > 0.0 {
        a / b
    } else {
        f64::NAN
    }
}

/// All the configurations of one phase over one window (`idx` = their indices in `cfgs` / `leds`). The window is not skipped by tape or ladder here (the caller did that).
#[allow(clippy::too_many_arguments)]
pub fn run_phase(
    tw: &TapeWin,
    d: i64,
    wend: i64,
    dfl: f64,
    tk: &[i64],
    rank: &[i16],
    phase: i64,
    cfgs: &[Config],
    idx: &[usize],
    leds: &mut [Ledger],
    prof: &mut Prof,
) -> Vec<(usize, WinOut)> {
    run_phase_ext(
        tw, d, wend, dfl, tk, rank, phase, cfgs, idx, leds, prof, false,
    )
}

/// `run_phase`; with `trace` it also records the order messages of every configuration (`WinOut::msgs`): the fills are the same bit for bit.
#[allow(clippy::too_many_arguments)]
pub fn run_phase_ext(
    tw: &TapeWin,
    d: i64,
    wend: i64,
    dfl: f64,
    tk: &[i64],
    rank: &[i16],
    phase: i64,
    cfgs: &[Config],
    idx: &[usize],
    leds: &mut [Ledger],
    prof: &mut Prof,
    trace: bool,
) -> Vec<(usize, WinOut)> {
    let t = tw.t.as_slice();
    let p = tw.p.as_slice();
    let arms = arms_of(cfgs, idx);
    // one latency per call: the caller groups the configurations by (phase, lat)
    let lat = idx
        .first()
        .and_then(|&ci| cfgs.get(ci))
        .map_or(LAT, |c| c.lat);
    // the axes that shape the arrays of the window (filter, top-N, range gate) are one set per call: the caller groups the configurations by `Extras::shared_key`; the axes of ONE configuration (exit memory, depth gate, ladder) are read per configuration below
    let ex = idx
        .first()
        .and_then(|&ci| cfgs.get(ci))
        .map_or(Extras::LIVE, |c| c.base.extras());
    let pa = phase_arrays_ex(tw, d, wend, tk, rank, phase, lat, &arms, prof, None, &ex);
    let (w0, y, c, sg, s4, bb) = (pa.w0, &pa.y, &pa.c, &pa.sg, &pa.s4, &pa.bb);
    // the exit centres of K2's own memories asked in this group (same y and sigma), keyed by the bits of `taux`
    let mut k2: Vec<(u64, Vec<f64>)> = Vec::new();
    let mut fc = FeatCache {
        bb,
        y,
        act: pa.act_u(),
        got: Vec::new(),
    };
    let mut res = Vec::with_capacity(idx.len());
    for &ci in idx {
        let t_c = Instant::now();
        let (Some(cfg), Some(led)) = (cfgs.get(ci), leds.get_mut(ci)) else {
            res.push((ci, blank(6)));
            continue;
        };
        let base = cfg.base.core();
        let cex = cfg.base.extras();
        if cex.blow.on() || cex.macd.rr.on() || cex.macd.ev.on() {
            res.push((ci, blank(6))); // the blow entry, the exits tied to the risk and event bars are built in `retune run` only
            continue;
        }
        let lad_v = cex.ladder();
        let kb = cex.taux.to_bits();
        if cex.taux > 0.0 && !k2.iter().any(|(k, _)| *k == kb) {
            k2.push((kb, centre_tau(y, sg, 1.0 / cex.taux)));
        }
        // the exit centre: the filter's own centre, or K2's own memory on the same y and sigma
        let gx: &[f64] = if cex.taux > 0.0 {
            k2.iter()
                .find(|(k, _)| *k == kb)
                .map_or(c.as_slice(), |(_, v)| v.as_slice())
        } else {
            c
        };
        let Some(ai) = arms.iter().position(|a| *a == arm_of(base)) else {
            res.push((ci, blank(6)));
            continue;
        };
        let (Some(act), Some(&n_act)) = (pa.acts.get(ai), pa.n_acts.get(ai)) else {
            res.push((ci, blank(6)));
            continue;
        };
        if n_act == 0 {
            let mut o = blank(5);
            o.n_act = 0;
            res.push((ci, o));
            continue;
        }
        let (act_c, rw, share_w): (Vec<bool>, usize, (usize, usize)) = match base {
            Base::Ex(_) => {
                res.push((ci, blank(6)));
                continue;
            }
            Base::R3 { .. } => (act.clone(), RUNG_W, SHP[1]),
            Base::R2 { w, q, th, .. } => {
                let Some(&(a_, b_)) = SHP.get(*q) else {
                    res.push((ci, blank(6)));
                    continue;
                };
                fc.ensure(a_);
                fc.ensure(b_);
                let (Some(fa), Some(fb)) = (fc.get(a_), fc.get(b_)) else {
                    res.push((ci, blank(6)));
                    continue;
                };
                let ac: Vec<bool> =
                    fa.r.iter()
                        .zip(&fb.r)
                        .zip(act.iter())
                        .map(|((&ra, &rb), &on)| {
                            let share = if rb > 0.0 { ra / rb } else { f64::NAN };
                            on && share >= *th
                        })
                        .collect();
                (ac, *w, (a_, b_))
            }
            Base::G2(cell) => {
                let ac: Vec<bool> = match cell.gate {
                    Gate::Share { th, q } => {
                        let Some(&(a_, b_)) = SHP.get(q) else {
                            res.push((ci, blank(6)));
                            continue;
                        };
                        fc.ensure(a_);
                        fc.ensure(b_);
                        let (Some(fa), Some(fb)) = (fc.get(a_), fc.get(b_)) else {
                            res.push((ci, blank(6)));
                            continue;
                        };
                        let sh = share_of(&fa.r, &fb.r);
                        act.iter().zip(&sh).map(|(&on, &x)| on && x >= th).collect()
                    }
                    _ => act.clone(),
                };
                (ac, cell.w, SHP[1])
            }
        };
        if !act_c.iter().any(|x| *x) {
            let mut o = blank(5);
            o.n_act = n_act;
            res.push((ci, o));
            continue;
        }
        fc.ensure(rw);
        fc.ensure(share_w.0);
        fc.ensure(share_w.1);
        let nact = next_armed(&act_c);
        let (Some(rb), Some(f10), Some(f60)) = (fc.get(rw), fc.get(share_w.0), fc.get(share_w.1))
        else {
            res.push((ci, blank(6)));
            continue;
        };
        let (r10, r60) = (&f10.r, &f60.r);
        // the floor and the depth gate of the cell: p15 = the coin's own floor in sigma, a floor in % of the price = `pct / 100 x centre` as the sigma array with the factor 1 (`wick_r2.grid_job`, `wick_r2.py`)
        let (floor, dmaxv) = match base {
            Base::G2(cell) => (
                cell.floor,
                if let Gate::Depth(v) = cell.gate {
                    v
                } else {
                    0.0
                },
            ),
            Base::R2 { floor, .. } => (*floor, cex.dmax),
            Base::R3 { .. } => (Floor::P15, cex.dmax),
            Base::Ex(_) => (Floor::P15, 0.0),
        };
        let gs_pct: Vec<f64>;
        let (dfloor, gs_s): (f64, &[f64]) = match floor {
            Floor::P15 => (dfl, sg.as_slice()),
            Floor::None => (0.0, sg.as_slice()),
            Floor::Pct(f) => {
                gs_pct = c.iter().map(|x| f / 100.0 * x).collect();
                (1.0, gs_pct.as_slice())
            }
        };
        let sc = Scan {
            t,
            p,
            w0,
            lat,
            tick: tw.tick,
            gy: y,
            gc: c,
            gx,
            gs: gs_s,
            lbase: [&rb.low, &rb.high],
            lunit: [&rb.v, &rb.v],
            dfloor,
            dmaxv,
            ihs: cex.stop_frac(),
            act: &act_c,
            nact: &nact,
            send: &s4.send,
            smin: &s4.smin,
            smax: &s4.smax,
            cands: None,
            fill: None,
            flow: None,
        };
        let prm = match base {
            Base::R3 {
                share_min,
                cap_n,
                cap_mode,
                reentry,
                ..
            } => Params {
                share_min: *share_min,
                r10,
                r60,
                cap_n: *cap_n,
                cap_mode: *cap_mode,
                reentry: *reentry,
                lad: &lad_v,
                macd: MacdCfg::OFF,
            },
            Base::R2 {
                cap_n,
                cap_mode,
                reentry,
                ..
            } => Params {
                share_min: 0.0,
                r10,
                r60,
                cap_n: *cap_n,
                cap_mode: *cap_mode,
                reentry: *reentry,
                lad: &lad_v,
                macd: MacdCfg::OFF,
            },
            Base::G2(_) | Base::Ex(_) => Params {
                share_min: 0.0,
                r10,
                r60,
                cap_n: 0,
                cap_mode: 1,
                reentry: false,
                lad: &lad_v,
                macd: MacdCfg::OFF,
            },
        };
        if !sc.lens_match() {
            res.push((ci, blank(6))); // the per-second arrays disagree: the scan would read past one of them
            continue;
        }
        let mut fills = Vec::new();
        let t_g = Instant::now();
        prof.feat += (t_g - t_c).as_secs_f64();
        let mut segs: Vec<Seg> = Vec::new();
        led.keep = cex.keep;
        let rej = if trace {
            gen_traced(&sc, tw.i0, tw.i1, &prm, led, &mut fills, &mut segs)
        } else {
            gen(&sc, tw.i0, tw.i1, &prm, led, &mut fills)
        };
        prof.gen += t_g.elapsed().as_secs_f64();
        fills.sort_by_key(|f| f.ie); // stable, as the Python's `argsort(kind="stable")`
        let mut msgs = Vec::new();
        let mut tstats = TraceStats::default();
        if trace {
            tstats = window_msgs(&sc, prm.lad, &segs, &fills, tw.i1, &mut msgs);
        }
        if cex.np {
            net_one_position(sc.t, sc.p, sc.lat, &mut fills);
        }
        res.push((
            ci,
            WinOut {
                status: 0,
                n_act,
                n_cand: fills.len(),
                rej,
                fills,
                msgs,
                trace: tstats,
            },
        ));
    }
    res
}

/// `wick_p5.natr_at`: the NATR at the decision second of a fill (a fraction of the price), NaN outside the stored minutes.
pub fn natr_at(natr: &[f32], w0: i64, sec: i64) -> f64 {
    let usd = w0 + sec * STEP;
    let mi = (usd - T0_MS).div_euclid(60_000);
    usize::try_from(mi)
        .ok()
        .and_then(|i| natr.get(i))
        .map_or(f64::NAN, |&v| f64::from(v))
}

pub struct CoinOut {
    pub fills: Vec<Vec<FillRow>>,
    pub wins: Vec<Vec<WinRow>>,
    pub prof: Prof,
    /// per configuration: the order messages of the coin by second, all windows (`wickentry::msgs`); empty unless traced
    pub msgs: Vec<Vec<MsgEv>>,
    pub trace: Vec<TraceStats>,
}

pub fn run_coin(ctx: &CoinCtx, root: &Path, cfgs: &[Config], phases: &[i64], cap: f64) -> CoinOut {
    run_coin_ext(ctx, root, cfgs, phases, cap, false)
}

/// `run_coin`; with `trace` the order messages of every configuration are kept (`CoinOut::msgs`).
pub fn run_coin_ext(
    ctx: &CoinCtx,
    root: &Path,
    cfgs: &[Config],
    phases: &[i64],
    cap: f64,
    trace: bool,
) -> CoinOut {
    let mut tape = CoinTape::new(root, &ctx.sym);
    let mut leds: Vec<Ledger> = (0..cfgs.len()).map(|_| Ledger::new()).collect();
    let mut out = CoinOut {
        fills: (0..cfgs.len()).map(|_| Vec::new()).collect(),
        wins: (0..cfgs.len()).map(|_| Vec::new()).collect(),
        prof: Prof::default(),
        msgs: (0..cfgs.len()).map(|_| Vec::new()).collect(),
        trace: vec![TraceStats::default(); cfgs.len()],
    };
    // the configurations of one phase and one latency share the arrays of the window
    let mut by_phase: Vec<(i64, Vec<usize>)> = Vec::new();
    for &ph in phases {
        // one group per (latency, shared axes): they share the filter run and the arming masks of the window
        let mut keys: Vec<(i64, (FilterParams, i64, u64))> = Vec::new();
        for c in cfgs.iter().filter(|c| c.phase == ph) {
            let k = (c.lat, c.base.extras().shared_key());
            if !keys.contains(&k) {
                keys.push(k);
            }
        }
        for key in keys {
            by_phase.push((
                ph,
                cfgs.iter()
                    .enumerate()
                    .filter(|(_, c)| c.phase == ph && (c.lat, c.base.extras().shared_key()) == key)
                    .map(|(i, _)| i)
                    .collect(),
            ));
        }
    }
    let push_win = |out: &mut CoinOut, ci: usize, w: &Win, o: &WinOut| {
        if let Some(v) = out.wins.get_mut(ci) {
            v.push(WinRow {
                coin: ctx.coin,
                sym: ctx.sym.clone(),
                d: w.d,
                wend: w.wend,
                src: w.src,
                status: o.status,
                n_act: o.n_act,
                n_cand: o.n_cand,
                rej: o.rej,
            });
        }
    };
    for w in &ctx.wins {
        if w.dfl.is_nan() {
            for ci in 0..cfgs.len() {
                push_win(&mut out, ci, w, &blank(4));
            }
            continue;
        }
        let t0 = Instant::now();
        let sl = tape.slice(w.d - WARM, w.wend + TIMEOUT + 60_000, w.d);
        out.prof.decode += t0.elapsed().as_secs_f64();
        if !sl.ok || sl.t.len() < 1000 {
            let st = if sl.ok { 2 } else { 1 };
            for ci in 0..cfgs.len() {
                push_win(&mut out, ci, w, &blank(st));
            }
            continue;
        }
        let p: Vec<f64> = sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
        let i0 = sl.t.partition_point(|&x| x < w.d);
        let i1 = sl.t.partition_point(|&x| x <= w.wend);
        let tick = tick_of(sl.pe8.get(i0..).unwrap_or(&[]));
        let tw = TapeWin {
            t: sl.t,
            p,
            i0,
            i1,
            tick,
            mm: Default::default(),
            fill: None,
        };
        for (ph, idx) in &by_phase {
            let res = run_phase_ext(
                &tw,
                w.d,
                w.wend,
                w.dfl,
                &ctx.tk,
                &ctx.rank,
                *ph,
                cfgs,
                idx,
                &mut leds,
                &mut out.prof,
                trace,
            );
            let w0 = (w.d - WARM).div_euclid(STEP) * STEP + ph;
            for (ci, o) in res {
                push_win(&mut out, ci, w, &o);
                if trace {
                    if let Some(v) = out.msgs.get_mut(ci) {
                        v.extend_from_slice(&o.msgs);
                    }
                    if let Some(tr) = out.trace.get_mut(ci) {
                        tr.add(&o.trace);
                    }
                }
                let lat = cfgs.get(ci).map_or(LAT, |c| c.lat);
                for f in &o.fills {
                    // CROSSING: the last print before the order arrives (the first print of the second at `s + lat`, minus one) is already through the level
                    let arrive = tw.t.partition_point(|&x| x < w0 + f.sec * STEP + lat);
                    let cross = arrive
                        .checked_sub(1)
                        .and_then(|k| tw.p.get(k))
                        .is_some_and(|&pk| f.sd * (f.level - pk) > 0.5 * tw.tick);
                    if let Some(v) = out.fills.get_mut(ci) {
                        v.push(FillRow {
                            coin: ctx.coin,
                            sym: ctx.sym.clone(),
                            d: w.d,
                            wend: w.wend,
                            src: w.src,
                            f: *f,
                            natf: natr_at(&ctx.natr, w0, f.sec),
                            cap,
                            cross,
                        });
                    }
                }
            }
        }
    }
    if trace {
        for v in &mut out.msgs {
            *v = merge_events(std::mem::take(v));
        }
    }
    out
}

/// The work of a coin, in bytes of tick files: every distinct day file decoded once, plus a sixth of the file of the window's day for each window (a window is 4 h of the day).
pub(crate) fn coin_weight(root: &Path, c: &CoinCtx) -> u64 {
    let mut days: Vec<(i64, u64)> = Vec::new();
    let mut sum = 0u64;
    for w in &c.wins {
        let d = w.d.div_euclid(DAY_MS);
        let sz = match days.iter().find(|(x, _)| *x == d) {
            Some((_, z)) => *z,
            None => {
                let path = root
                    .join(&c.sym)
                    .join(format!("{}-{}.tk", c.sym, date_of_day(d)));
                let z = std::fs::metadata(path).map_or(0, |m| m.len());
                days.push((d, z));
                sum += z;
                z
            }
        };
        sum += sz / 6;
    }
    sum
}

pub fn default_root() -> PathBuf {
    PathBuf::from(super::tape::ROOT)
}

/// The order messages of one configuration (a base at a phase): the coins' series, by second (`wickentry::msgs`).
pub struct CfgMsgs {
    /// the file tag of the part, `r3-ph0`
    pub tag: String,
    pub base: String,
    pub phase: i64,
    pub coins: Vec<(String, Vec<MsgEv>)>,
    pub trace: TraceStats,
}

/// Run the configurations over the context and write `fills-<engine>-ph<P>.tsv` and `windows-<engine>-ph<P>.tsv` into `out_dir`.
#[allow(clippy::too_many_arguments)]
pub fn run(
    ctx_dir: &Path,
    out_dir: &Path,
    root: &Path,
    bases: &[Base],
    phases: &[i64],
    threads: usize,
    only: &[String],
    caps_csv: Option<&Path>,
    month: Month,
    cut_end: bool,
) -> Result<()> {
    run_inner(
        ctx_dir,
        out_dir,
        root,
        bases,
        phases,
        &[LAT],
        threads,
        only,
        caps_csv,
        month,
        cut_end,
        false,
    )
    .map(|_| ())
}

/// `run` over a list of order delays (ms) in one pass: the tape of a window is decoded once for every (base, phase, lat). The files of the stored delay (`LAT`) keep their names (`fills-r3-ph0.tsv`), the others carry
/// the delay (`fills-r3-L3-ph0.tsv`, `#meta ... lat=3`); `cross-<tag>.tsv` lists the CROSSING fills of every part.
#[allow(clippy::too_many_arguments)]
pub fn run_lats(
    ctx_dir: &Path,
    out_dir: &Path,
    root: &Path,
    bases: &[Base],
    phases: &[i64],
    lats: &[i64],
    threads: usize,
    only: &[String],
    caps_csv: Option<&Path>,
    month: Month,
    cut_end: bool,
) -> Result<()> {
    run_inner(
        ctx_dir, out_dir, root, bases, phases, lats, threads, only, caps_csv, month, cut_end, false,
    )
    .map(|_| ())
}

/// `run` that also returns the order messages of every configuration, in the order of the configurations (phase-major, as the fills files are written); the files are those of `run`.
#[allow(clippy::too_many_arguments)]
pub fn run_traced(
    ctx_dir: &Path,
    out_dir: &Path,
    root: &Path,
    bases: &[Base],
    phases: &[i64],
    threads: usize,
    only: &[String],
    caps_csv: Option<&Path>,
    month: Month,
    cut_end: bool,
) -> Result<Vec<CfgMsgs>> {
    run_inner(
        ctx_dir,
        out_dir,
        root,
        bases,
        phases,
        &[LAT],
        threads,
        only,
        caps_csv,
        month,
        cut_end,
        true,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_inner(
    ctx_dir: &Path,
    out_dir: &Path,
    root: &Path,
    bases: &[Base],
    phases: &[i64],
    lats: &[i64],
    threads: usize,
    only: &[String],
    caps_csv: Option<&Path>,
    month: Month,
    cut_end: bool,
    trace: bool,
) -> Result<Vec<CfgMsgs>> {
    let t0 = Instant::now();
    super::tape::extend_last_day_to_month(month.ms1);
    if let Some(b) = bases.iter().find(|b| b.extras().cb != 0) {
        bail!(
            "base {}: the coin-day ban `cb` is read by `retune run` only (this engine would ignore it)",
            base_name(b)
        );
    }
    if let Some(b) = bases.iter().find(|b| b.extras().fc != 0 || b.extras().fs) {
        bail!(
            "base {}: the fill rules `fc` / `fs` are read by `retune run` only (this engine would ignore them)",
            base_name(b)
        );
    }
    let coins = read_ctx(ctx_dir, only)?;
    let caps: HashMap<String, f64> = match caps_csv {
        Some(p) => super::io::read_caps(p)?,
        None => HashMap::new(),
    };
    let mut cfgs = Vec::new();
    for &lat in lats {
        for &ph in phases {
            for b in bases {
                cfgs.push(Config {
                    base: b.clone(),
                    phase: ph,
                    lat,
                });
            }
        }
    }
    let read_s = t0.elapsed().as_secs_f64();
    std::fs::create_dir_all(out_dir)?;
    let mut order: Vec<usize> = (0..coins.len()).collect();
    // heaviest coin first (the longest job must not start last): the weight is the bytes the coin's windows read, not the number of windows
    let weights: Vec<u64> = coins.iter().map(|c| coin_weight(root, c)).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(weights.get(i).copied().unwrap_or(0)));
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, CoinOut)>> = Mutex::new(Vec::new());
    let nw: usize = coins.iter().map(|c| c.wins.len()).sum();
    eprintln!(
        "wickentry: {} coins, {} windows, {} configs ({} bases x {} phases), {} threads",
        coins.len(),
        nw,
        cfgs.len(),
        bases.len(),
        phases.len(),
        threads
    );
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::SeqCst);
                let Some(&i) = order.get(k) else {
                    break;
                };
                let Some(c) = coins.get(i) else {
                    break;
                };
                let o = run_coin_ext(
                    c,
                    root,
                    &cfgs,
                    phases,
                    caps.get(&c.sym).copied().unwrap_or(0.0),
                    trace,
                );
                if let Ok(mut g) = done.lock() {
                    g.push((i, o));
                    eprintln!(
                        "{} / {} {}: windows {}, {:.0} s",
                        g.len(),
                        order.len(),
                        c.sym,
                        c.wins.len(),
                        t0.elapsed().as_secs_f64()
                    );
                }
            });
        }
    });
    let mut done = done
        .into_inner()
        .map_err(|_| anyhow!("a worker thread panicked"))?;
    done.sort_by_key(|(i, _)| coins.get(*i).map_or(0, |c| c.coin));
    let compute_s = t0.elapsed().as_secs_f64();
    let mut prof = Prof::default();
    for (_, o) in &done {
        prof.add(&o.prof);
    }
    // file tags: the first base of an engine is `r2` / `r3` (the walker's names), the later ones of the same engine `r3b1`, `r3b2`, ... (`bases.tsv` lists them)
    let tags: Vec<String> = bases
        .iter()
        .enumerate()
        .map(|(j, b)| {
            let k = bases
                .iter()
                .take(j)
                .filter(|o| base_tag(o) == base_tag(b))
                .count();
            if k == 0 {
                base_tag(b).to_string()
            } else {
                format!("{}b{k}", base_tag(b))
            }
        })
        .collect();
    let mut index = String::from("tag\tbase\n");
    for (b, tg) in bases.iter().zip(&tags) {
        index.push_str(&format!("{tg}\t{}\n", base_name(b)));
    }
    std::fs::write(out_dir.join("bases.tsv"), index)?;
    let mut n_rows = 0usize;
    let (mut cut, mut before_month) = (0usize, 0usize);
    let mut traced: Vec<CfgMsgs> = Vec::new();
    for (ci, cfg) in cfgs.iter().enumerate() {
        let mut fr = Vec::new();
        let mut wr = Vec::new();
        if trace {
            let mut cm = CfgMsgs {
                tag: String::new(),
                base: base_name(&cfg.base),
                phase: cfg.phase,
                coins: Vec::new(),
                trace: TraceStats::default(),
            };
            for (i, o) in done.iter_mut() {
                if let (Some(c), Some(v)) = (coins.get(*i), o.msgs.get_mut(ci)) {
                    let mut ev = std::mem::take(v);
                    if cut_end {
                        // the messages follow the fills' month rule: nothing at or after the end of the month (R7)
                        ev.retain(|e| e.ms < month.ms1);
                    }
                    cm.coins.push((c.sym.clone(), ev));
                }
                if let Some(tr) = o.trace.get(ci) {
                    cm.trace.add(tr);
                }
            }
            traced.push(cm);
        }
        for (_, o) in done.iter_mut() {
            if let Some(v) = o.fills.get_mut(ci) {
                fr.append(v);
            }
            if let Some(v) = o.wins.get_mut(ci) {
                wr.append(v);
            }
        }
        if cut_end {
            // R7 (prereg § 7): an entry at or after the end of the month belongs to the next month's pass
            let n0 = fr.len();
            fr.retain(|f| f.f.t_in < month.ms1);
            cut += n0 - fr.len();
        }
        before_month += fr.iter().filter(|f| f.f.t_in < month.ms0).count();
        let name = base_name(&cfg.base);
        // the stored delay keeps the old file names; another delay is named in the tag (`r3-L3-ph0`)
        let ltag = if cfg.lat == LAT {
            String::new()
        } else {
            format!("-L{}", cfg.lat)
        };
        let tag = format!(
            "{}{ltag}-ph{}",
            tags.get(ci % bases.len().max(1)).map_or("", String::as_str),
            cfg.phase
        );
        if let Some(cm) = traced.get_mut(ci).filter(|_| trace) {
            cm.tag.clone_from(&tag);
        }
        let lad_cfg = cfg.base.extras().ladder();
        write_fills(
            &out_dir.join(format!("fills-{tag}.tsv")),
            &Meta {
                phase: cfg.phase,
                ms0: month.ms0,
                ms1: month.ms1,
                off: OFF,
                lad: &lad_cfg,
                base: &name,
                lat: cfg.lat,
            },
            &fr,
        )?;
        write_cross(&out_dir.join(format!("cross-{tag}.tsv")), &fr)?;
        write_wins(&out_dir.join(format!("windows-{tag}.tsv")), &wr)?;
        n_rows += fr.len();
    }
    let wall = t0.elapsed().as_secs_f64();
    println!(
        "{{\"stage\":\"month\",\"cut_end\":{cut_end},\"fills_cut_at_or_after_ms1\":{cut},\"fills_before_ms0_kept\":{before_month}}}"
    );
    println!(
        "{{\"stage\":\"entries\",\"coins\":{},\"windows\":{},\"variants\":{},\"fill_rows\":{},\"threads\":{},\"read_s\":{:.2},\"compute_s\":{:.1},\"wall_s\":{:.1},\"rate_vps\":{:.3},\"thread_s\":{{\"decode\":{:.1},\"filter\":{:.1},\"arrays\":{:.1},\"feat\":{:.1},\"gen\":{:.1}}}}}",
        coins.len(),
        nw,
        cfgs.len(),
        n_rows,
        threads,
        read_s,
        compute_s,
        wall,
        f64_from_usize(cfgs.len()) / wall,
        prof.decode,
        prof.filter,
        prof.arrays,
        prof.feat,
        prof.gen
    );
    Ok(traced)
}
