//! Hourly bars → pivots → levels (П-42 §5.1). Only closed bars of the past, no look-ahead.
//!
//! We work in the «long frame»: for a short the prices are taken with the opposite sign (`s = -1`), so the cap and the floor are
//! one code. A maximum pivot of width `k`: the maximum of bar `h` is strictly greater than the maxima of `k` bars to the left and to the right;
//! it is known only after the close of bar `h + k`. Depth `d`: after the pivot some closed bar moved away from it
//! by ≥ `d` % before the close of a bar ended up beyond the pivot (otherwise the pivot is discarded). A bounce is «scored» at
//! the close of bar `max(h + k, бар глубины)`.
//!
//! Level: ≥ `N` scored pivots of one type in a window of `L` days, all within `τ` % of their own average;
//! the level price is the average. A group is built from the new pivot: those nearest in price are added while the `τ` condition holds.
//! A new pivot joins a live level if the condition holds with it; members older than `L` drop out, at
//! `< N` members the level ends. A level is alive while no closed bar (after the first pivot) has closed beyond
//! it; such a bar is a true breakout, the level is used up.

use super::data::{Bars, Sym, N_MIN, SCALE};
use super::funnel::{self, FunLocal};
use super::params::LevelCfg;
use super::Side;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

/// Counters of the option `pk` (§13.11, diagnostics; counted only in the ordinary level build, not in the member log): groups
/// not born because of a pierce/close beyond the price since the first pivot, and levels killed by the re-check on a price-version change.
pub static PK_BIRTH_BLOCKED: AtomicU64 = AtomicU64::new(0);
pub static PK_RETRO_KILLED: AtomicU64 = AtomicU64::new(0);
/// TK-747 (`lz`): how many pairs were cancelled by zakol (a stab through the level); diagnostics, like `PK_*`.
pub static LZ_CANCELLED: AtomicU64 = AtomicU64::new(0);
/// TK-774 (`kd`): how many groups were cancelled by the dead zone — a broken pivot entered the group (diagnostics, like `PK_*`).
pub static KD_CANCELLED: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct Level {
    /// The first minute at which the level is known (after the close of the bar that gave the N-th bounce).
    pub born: u32,
    /// The first minute at which the level no longer exists (`u32::MAX` — until the end of the data).
    pub end: u32,
    /// Price versions: (from which minute, the price of the level); the price changes when a pivot joins or a member drops out.
    pub segs: Vec<(u32, i64)>,
    pub first_bar: u32,
    /// Only with `build_levels_tracked(.., true)`: for each price version — the members of the level (bar, price ×1e8); otherwise empty.
    pub mem: Vec<Vec<(u32, i64)>>,
    /// The source of the level (TK-668): 0 — pivots; otherwise the value of `LevelCfg::lx` (1 `D`, 2 `W`, 3 `P`). A source level is «fresh» by construction: `fresh_ok` lets it pass.
    pub src: u8,
    /// TK-743: how the pivot level ended (`end`): 0 — did not end, or a source / a line; 1 — the members became fewer than `n` (older than `l` days); 2 — pierce `pk`; 3 — the close of a bar beyond the level.
    pub why: u8,
    /// TK-747 (`fw`): for each price version (parallel to `segs`) — the setting minute of the level: the confirmation of the last joined pivot of the version (a new pivot that «noticed» the old levels).
    /// Empty for source levels and lines — undefined for them.
    pub fresh: Vec<u32>,
    /// TK-787 (`fw`, `fx`): for each price version (parallel to `fresh`) — the extremum minute of the last joined pivot (the same one that gives `fresh`); the «from the pivot» window is counted from it, not from the confirmation.
    /// Empty for source levels and lines — undefined for them.
    pub ext: Vec<u32>,
}

#[derive(Clone, Copy)]
struct Pv {
    bar: u32,
    /// The value in the long frame (a short — with the opposite sign).
    p: i64,
    active: u32,
}

struct Frame<'a> {
    b: &'a Bars,
    s: i64,
}

impl Frame<'_> {
    fn hi(&self, i: usize) -> i64 {
        if self.s > 0 {
            self.b.h[i]
        } else {
            -self.b.l[i]
        }
    }
    fn lo(&self, i: usize) -> i64 {
        if self.s > 0 {
            self.b.l[i]
        } else {
            -self.b.h[i]
        }
    }
    fn cl(&self, i: usize) -> i64 {
        self.s * self.b.c[i]
    }
}

/// (all members within τ of the level price, the level price in the long frame). `lm = 0` — the level price is the average of the members, τ from the average; TK-747 `lm = 1` (В-197) — there is no average:
/// the level price is the pivot of the setup NEAREST to the price (the frame: the smallest value — for a short the highest of the minima, for a long the lowest of the maxima), τ from its price (the other members are farther than it along the breakout).
fn group_ok(ps: &[i64], tau_pm: i64, lm: u8) -> (bool, i64) {
    let px = if lm == 0 {
        let n = ps.len() as i128;
        let sum: i128 = ps.iter().map(|&x| i128::from(x)).sum();
        (sum / n) as i64
    } else {
        ps.iter().copied().min().unwrap_or(0)
    };
    let ok = ps.iter().all(|&x| {
        i128::from((x - px).abs()) * 100_000 <= i128::from(tau_pm) * i128::from(px.abs())
    });
    (ok, px)
}

/// `pk` (§13.11): among the closed bars `from..=to` there is a bar with a high beyond the price `mean` (the long frame) by more than τ or —
/// after bar `from` — with a close beyond the price `mean`. The hourly high is the maximum of the minute ones, so it equals the minute-by-minute check.
fn pk_violated(f: &Frame, bars: &Bars, from: usize, to: usize, mean: i64, tau_pm: i64) -> bool {
    let lim = mean + (i128::from(mean.abs()) * i128::from(tau_pm) / 100_000) as i64;
    (from..=to).any(|bb| bars.ok[bb] && (f.hi(bb) > lim || (bb > from && f.cl(bb) > mean)))
}

fn find_pivots(f: &Frame, cfg: &LevelCfg) -> Vec<Pv> {
    let nb = f.b.ok.len();
    let k = cfg.k;
    let mut out = Vec::new();
    if nb < 2 * k + 1 {
        return out;
    }
    'outer: for h in k..nb - k {
        for j in h - k..=h + k {
            if !f.b.ok[j] {
                continue 'outer;
            }
        }
        let ph = f.hi(h);
        for j in 1..=k {
            if f.hi(h - j) >= ph || f.hi(h + j) >= ph {
                continue 'outer;
            }
        }
        let thr = ph - (i128::from(ph.abs()) * i128::from(cfg.d_pm) / 100_000) as i64;
        let mut j = h + 1;
        while j < nb {
            if f.b.ok[j] {
                if f.cl(j) > ph {
                    break;
                }
                if f.lo(j) <= thr {
                    out.push(Pv {
                        bar: h as u32,
                        p: ph,
                        active: j.max(h + k) as u32,
                    });
                    break;
                }
            }
            j += 1;
        }
    }
    out.sort_by_key(|p| (p.active, p.bar));
    out
}

struct Live {
    id: usize,
    members: Vec<Pv>,
    /// The price of the main level of the version in the long frame (`lm ≠ 0`): the nearest unpierced pivot; with `lm = 0` — the average of the group.
    main: i64,
}

/// TK-747 (`lm`, В-197): the statuses of a pivot — (the minute of the first pierce, the minute of the exit from the cascade). Pierce: a minute after the confirmation of the pivot (the close of bar `active`) with the frame maximum beyond
/// the pivot price + tolerance (`pierce_tol`: 1 price tick ≤ 0.05 %, otherwise 0). Exit: the close of an hourly bar after the confirmation beyond the pivot price (+ tolerance with `pp`) — the close minute of that bar.
/// `u32::MAX` — has not occurred. The bars of the pivots themselves (before the confirmation) do not count — the members of a cascade do not kill each other by «pierces».
struct Pstat<'a> {
    f: &'a Frame<'a>,
    sym: &'a Sym,
    bars: &'a Bars,
    tfm: usize,
    tick: i64,
    /// TK-751 (`bt`): the price tick — the exchange tick (Binance USD-M) at the minute (`Sym::tick_at`), not `tick` (the GCD of the minute-bar prices).
    bt: bool,
    pp: bool,
    memo: HashMap<(u32, i64), (u32, u32)>,
}

impl Pstat<'_> {
    fn minute_hi(&self, m: usize) -> i64 {
        if self.f.s > 0 {
            self.sym.h[m]
        } else {
            -self.sym.l[m]
        }
    }

    fn get(&mut self, p: &Pv) -> (u32, u32) {
        if let Some(&v) = self.memo.get(&(p.bar, p.p)) {
            return v;
        }
        // `bt`: the pierce tolerance — by the exchange tick at the minute itself; a bar is checked by the smallest tick of the bar (not below the real threshold), a minute — exactly
        let bt = self.bt;
        let tol0 = pierce_tol(self.tick, p.p);
        let tol_at = |m: usize| {
            if bt {
                pierce_tol(self.sym.tick_at(m, true), p.p)
            } else {
                tol0
            }
        };
        let (mut pierce, mut left) = (u32::MAX, u32::MAX);
        for bb in p.active as usize + 1..self.bars.ok.len() {
            if !self.bars.ok[bb] {
                continue;
            }
            let from = bb * self.tfm;
            if pierce == u32::MAX {
                let bar_tol = if bt {
                    pierce_tol(self.sym.tick_min(from, from + self.tfm, true), p.p)
                } else {
                    tol0
                };
                if self.f.hi(bb) > p.p + bar_tol {
                    let found = (from..from + self.tfm)
                        .find(|&m| self.sym.o[m] != 0 && self.minute_hi(m) > p.p + tol_at(m));
                    match found {
                        Some(m) => pierce = m as u32,
                        // the exchange tick changes inside the bar: the bar is high enough only by the smaller tick — there is no pierce
                        None if bt => {}
                        None => pierce = from as u32,
                    }
                }
            }
            let cl_tol = if self.pp {
                tol_at(from + self.tfm - 1)
            } else {
                0
            };
            if left == u32::MAX && self.f.cl(bb) > p.p + cl_tol {
                left = ((bb + 1) * self.tfm) as u32;
            }
            if pierce != u32::MAX && left != u32::MAX {
                break;
            }
        }
        self.memo.insert((p.bar, p.p), (pierce, left));
        (pierce, left)
    }

    /// (all members within τ of the price of the main level, the price of the main level in the frame): the main one is the nearest (the smallest value of the frame) member unpierced by minute `now`; all pierced — no group.
    fn grp(&mut self, tau_pm: i64, ms: &[Pv], now: u32) -> (bool, i64) {
        let mut px: Option<i64> = None;
        for p in ms {
            if self.get(p).0 >= now {
                px = Some(px.map_or(p.p, |x| x.min(p.p)));
            }
        }
        let Some(px) = px else {
            return (false, 0);
        };
        let ok = ms.iter().all(|x| {
            i128::from((x.p - px).abs()) * 100_000 <= i128::from(tau_pm) * i128::from(px.abs())
        });
        (ok, px)
    }
}

fn prices(m: &[Pv]) -> Vec<i64> {
    m.iter().map(|p| p.p).collect()
}

/// TK-774 (`kd`): the minute at which the price broke through the pivot — the earlier of the first pierce (beyond the tolerance) and the exit by an hourly close beyond the pivot price (`Pstat::get`); `u32::MAX` — not broken.
fn brk(st: &mut Pstat, p: &Pv) -> u32 {
    let (pierce, left) = st.get(p);
    pierce.min(left)
}

/// TK-747 (`lz`, zakol, В-194, В-196, В-197): a setup of exactly two pivots where the second is the admitting (new) pivot `pv`, later than the first by bar and farther than it along the breakout by more than the pierce tolerance
/// (`pierce_tol(tick, ..)`: 1 price tick ≤ 0.05 %, otherwise 0) — «второй перебивает первый», the level is not born. A cascade (≥ 3 pivots) is not cancelled — overshoots inside it are normal.
fn is_zakol(grp: &[Pv], pv: Pv, tick: i64) -> bool {
    let [a, b] = grp else {
        return false;
    };
    let first = if a.bar == pv.bar && a.p == pv.p { b } else { a };
    first.bar < pv.bar && pv.p > first.p + pierce_tol(tick, first.p)
}

/// TK-747 (`fw`): the setting minute of a price version with the composition `m` and a bar of `tfm` minutes — the confirmation of the pivot with the greatest `active` (the last joined one).
fn fresh_of(m: &[Pv], tfm: i64) -> u32 {
    m.iter()
        .max_by_key(|p| (p.active, p.bar))
        .map_or(0, |last| ((i64::from(last.active) + 1) * tfm) as u32)
}

/// The extremum minute of the pivot `pv` inside its bar (the first minute with data where the high (long) / −low (short) equals the pivot price; none — the start of the bar).
fn ext_minute(sym: &Sym, s: i64, tfm: usize, pv: &Pv) -> u32 {
    let from = pv.bar as usize * tfm;
    (from..from + tfm)
        .find(|&m| sym.o[m] != 0 && (if s > 0 { sym.h[m] } else { -sym.l[m] }) == pv.p)
        .unwrap_or(from) as u32
}

/// TK-787: the extremum minute of the last joined pivot (the same pivot as in `fresh_of`).
fn ext_of(sym: &Sym, s: i64, tfm: usize, m: &[Pv]) -> u32 {
    m.iter()
        .max_by_key(|p| (p.active, p.bar))
        .map_or(0, |last| ext_minute(sym, s, tfm, last))
}

/// TK-747 (`kill_from`, В-197): the bar from which the level killers «close beyond the price» / the re-check act: with `lm = 0` — the first pivot of the group; with `lm = 1` — the pivot that gave the level price
/// (the nearest; at equal prices — the earlier one): before it this price did not yet exist, the closes of earlier bars do not kill it.
fn kill_from(m: &[Pv], lm: u8) -> usize {
    if lm == 0 {
        return m.iter().map(|p| p.bar as usize).min().unwrap_or(0);
    }
    m.iter()
        .min_by_key(|p| (p.p, p.bar))
        .map_or(0, |p| p.bar as usize)
}

/// TK-747 (`pp`, В-197): the pierce tolerance — 1 price tick if it is not more than 0.05 % of the price `px` (in thousandths of a percent — `PP_TOL_MAX_PM`), otherwise 0. `tick` — the price tick of the coin ×1e8 (`Sym::tick`).
pub fn pierce_tol(tick: i64, px: i64) -> i64 {
    if tick > 0 && i128::from(tick) * 100_000 <= i128::from(PP_TOL_MAX_PM) * i128::from(px.abs()) {
        tick
    } else {
        0
    }
}

/// The pierce tolerance `pp`: 0.05 % of the price in thousandths of a percent.
pub const PP_TOL_MAX_PM: i64 = 50;

/// (bar, price ×1e8) → (the extremum minute, the confirmation minute).
pub type PivotMinutes = HashMap<(u32, i64), (u32, u32)>;

/// TK-747 (review, `setup.csv`): the time of each pivot of the coin — (bar, the real price ×1e8) → (the extremum minute inside the bar, the confirmation minute = the close of bar `active`).
/// The pivots are the same as in `build_levels` (`find_pivots`); the source levels `lx ≠ 0` have no pivots.
pub fn pivot_minutes(sym: &Sym, cfg: &LevelCfg, side: Side) -> PivotMinutes {
    let Some(bars) = (cfg.lx == 0).then(|| sym.bars_for(cfg.tf_min)).flatten() else {
        return HashMap::new();
    };
    let f = Frame {
        b: bars,
        s: side.s(),
    };
    let tfm = cfg.tf_min;
    find_pivots(&f, cfg)
        .iter()
        .map(|pv| {
            (
                (pv.bar, pv.p.abs()),
                (
                    ext_minute(sym, f.s, tfm, pv),
                    ((pv.active as usize + 1) * tfm) as u32,
                ),
            )
        })
        .collect()
}

pub fn build_levels(sym: &Sym, cfg: &LevelCfg, side: Side) -> Vec<Level> {
    build_levels_tracked(sym, cfg, side, false)
}

/// Like `build_levels`, but with the member log (`Level::mem`) and with the `pk` counters (§13.19: the far edge of the zone `P_far` for the stop from the level).
pub fn build_levels_far(sym: &Sym, cfg: &LevelCfg, side: Side) -> Vec<Level> {
    let mut fl = funnel::local();
    let v = build_levels_impl(sym, cfg, side, true, true, fl.as_mut());
    if let Some(l) = &fl {
        funnel::flush(l);
    }
    v
}

/// TK-749: `build_levels_far` with the funnel counters in `fun` (level formation) — for a check without shared counters.
pub fn build_levels_funnel(
    sym: &Sym,
    cfg: &LevelCfg,
    side: Side,
    fun: &mut FunLocal,
) -> Vec<Level> {
    build_levels_impl(sym, cfg, side, true, true, Some(fun))
}

impl Level {
    /// The level is known and alive at minute `t`: `born ≤ t < end` (like the loop `tick::candidates_group`).
    pub fn alive_at(&self, t: usize) -> bool {
        self.born as usize <= t && t < self.end as usize
    }

    /// The price of the version at minute `t` (the real one, not the frame): the last version with the start ≤ `t`, before the first — the first (like the version switch in `tick::candidates_group`).
    pub fn price_at(&self, t: usize) -> i64 {
        let k = self.segs.partition_point(|&(from, _)| from as usize <= t);
        self.segs[k.saturating_sub(1)].1
    }

    /// TK-747 (`fw`): the setting minute of the level of the price version `seg`; for source levels and lines — the birth minute.
    pub fn fresh_at(&self, seg: usize) -> usize {
        self.fresh
            .get(seg)
            .map_or(self.born as usize, |&s| s as usize)
    }

    /// TK-787 (`fw`, `fx`): the extremum minute of the last joined pivot of the price version `seg` — the «from the pivot» window is counted from it; for source levels and lines — the birth minute.
    pub fn ext_at(&self, seg: usize) -> usize {
        self.ext
            .get(seg)
            .map_or(self.born as usize, |&e| e as usize)
    }

    /// TK-936 (`lq`): the deepest pivot of the price version of minute `t` in the long frame — the maximum of the member prices (short — minus the lowest low), the pivot
    /// farthest along the breakout. Without a member log — `None`.
    pub fn deep_at(&self, t: usize, s: i64) -> Option<i64> {
        let k = self.segs.partition_point(|&(from, _)| from as usize <= t);
        let m = self.mem.get(k.saturating_sub(1))?;
        m.iter().map(|x| s * x.1).max()
    }

    /// The far edge of the zone of the price version `seg` in the long frame: the minimum of the pivot prices (long — the lowest, short — minus the highest).
    /// Without a member log — `None`.
    pub fn far_edge(&self, seg: usize, s: i64) -> Option<i64> {
        let m = self.mem.get(seg)?;
        if s > 0 {
            m.iter().map(|x| x.1).min()
        } else {
            m.iter().map(|x| -x.1).min()
        }
    }
}

/// TK-697 (`tn`): the price of the nearest level of the set `levels` strictly beyond the price `lp` (the long frame, `s` — the side) along the trade at minute `t`; 0 — there is no such level.
/// Only the levels known and alive at minute `t` are taken (`born ≤ t < end`), the price is the version of minute `t`.
pub fn next_px(levels: &[Level], s: i64, lp: i64, t: usize) -> i64 {
    levels
        .iter()
        .filter(|lv| lv.alive_at(t))
        .map(|lv| s * lv.price_at(t))
        .filter(|&p| p > lp)
        .min()
        .unwrap_or(0)
}

fn members(m: &[Pv]) -> Vec<(u32, i64)> {
    m.iter().map(|p| (p.bar, p.p.abs())).collect()
}

/// `track` — keep the member log of the level (`Level::mem`); the prices, birth and end of the levels do not depend on it.
pub fn build_levels_tracked(sym: &Sym, cfg: &LevelCfg, side: Side, track: bool) -> Vec<Level> {
    build_levels_impl(sym, cfg, side, track, !track, None)
}

/// `count` — count the `pk` counters (diagnostics): an ordinary build — yes, the log for charts — no (we do not double).
fn build_levels_impl(
    sym: &Sym,
    cfg: &LevelCfg,
    side: Side,
    track: bool,
    count: bool,
    mut fun: Option<&mut FunLocal>,
) -> Vec<Level> {
    if cfg.lx == 4 {
        return build_line_levels(sym, cfg, side);
    }
    if cfg.lx != 0 {
        return build_source_levels(sym, cfg, side);
    }
    let Some(bars) = sym.bars_for(cfg.tf_min) else {
        return Vec::new();
    };
    let f = Frame {
        b: bars,
        s: side.s(),
    };
    let pivs = find_pivots(&f, cfg);
    // TK-747 (`lm`, В-197): the model «main / inner levels of a cascade» — the statuses of pivots (pierce, exit by an hourly close) by the price and minutes of the coin
    let owner = cfg.lm != 0;
    // TK-774 (`kd`): the dead zone of a broken pivot — only in the model `lm = 1` (the pivot statuses `Pstat`)
    let kd = owner && cfg.kd == 1;
    // TK-787 (В-237, formerly TK-783 `kd = 2`): the base — a broken pivot (the `brk` feature) is always only thrown out of the free ones and out of the members of live levels; does not cancel groups; `kd = 1` — its own path (above)
    let kx = owner && cfg.kd == 0;
    let tick = if cfg.pp || cfg.lz || owner {
        sym.tick()
    } else {
        0
    };
    // TK-747 (`pp`): a bar close beyond the level price kills it if it went farther than the tolerance (1 price tick ≤ 0.05 %); without `pp` — any close beyond the price
    // `bt`: the tolerance — the exchange tick at the last minute of bar `bb`, whose close is being checked
    let tfm_u = cfg.tf_min;
    let kill_px = |px: i64, bb: usize| {
        if cfg.pp {
            let t = if cfg.bt {
                sym.tick_at(((bb + 1) * tfm_u).saturating_sub(1), true)
            } else {
                tick
            };
            px + pierce_tol(t, px)
        } else {
            px
        }
    };
    let nb = bars.ok.len();
    let tfm = cfg.tf_min as i64;
    let lwin = cfg.l_days as i64 * 1440;
    let mut st = Pstat {
        f: &f,
        sym,
        bars,
        tfm: cfg.tf_min,
        tick,
        bt: cfg.bt,
        pp: cfg.pp,
        memo: HashMap::new(),
    };
    let mut levels: Vec<Level> = Vec::new();
    let mut live: Vec<Live> = Vec::new();
    let mut free: Vec<Pv> = Vec::new();
    let mut pi = 0;
    for b in 0..nb {
        let now = (b as i64 + 1) * tfm;
        let now_u = now as u32;
        // `li`: free pivots age from the confirmation (7 days to the latest member of the group); without `li` — from the extremum bar, as before
        // TK-774 (`kd`): a broken pivot stays among the free ones (the dead-zone marker) until «breakout minute + `l` days», even if by age it has already gone
        let young = |p: &Pv| {
            if cfg.li {
                (i64::from(p.active) + 1) * tfm >= now - lwin
            } else {
                i64::from(p.bar) * tfm >= now - lwin
            }
        };
        if kd {
            free.retain(|p| {
                young(p) || {
                    let t = brk(&mut st, p);
                    t < now_u && i64::from(t) + lwin >= now
                }
            });
        } else if kx {
            free.retain(|p| young(p) && brk(&mut st, p) >= now_u);
        } else {
            free.retain(|p| young(p));
        }
        let mut li = 0;
        while li < live.len() {
            let id = live[li].id;
            if owner {
                // TK-747 (`lm`, В-197): main / inner levels of a cascade. `li` (setup integrity): pivots do not age by the week from the oldest — the setup is cancelled at the minute
                // «confirmation of the last joined pivot + `l` days» (further only the joining of a pivot extends the term); without `li` — the previous aging of each member by `l` days from its bar
                let set = i64::from(levels[id].fresh.last().copied().unwrap_or(0));
                if cfg.li && now >= set + lwin {
                    levels[id].end = (set + lwin) as u32;
                    levels[id].why = 1;
                    live.remove(li);
                    continue;
                }
                let main = live[li].main;
                let (mut pierced, mut left) = (true, true);
                for p in live[li].members.iter().filter(|p| p.p == main) {
                    let (pm, lm_) = st.get(p);
                    pierced &= pm < now_u;
                    left &= lm_ < now_u;
                }
                let why = if pierced {
                    2
                } else if left {
                    3
                } else {
                    0
                };
                if why != 0 {
                    levels[id].end = now_u;
                    levels[id].why = why;
                    // TK-747 (`lr`): a pierce of the main cancels the scenario from this main; the unpierced members and those not out by an hourly close return to the free pivots
                    if cfg.lr && why == 2 {
                        for p in live[li].members.clone() {
                            let (pm, lm_) = st.get(&p);
                            if pm >= now_u && lm_ >= now_u {
                                free.push(p);
                            }
                        }
                    }
                    // TK-774 (`kd`): a level that ended with a pierce / a close of the main leaves the broken members as dead-zone markers (the unbroken — per `lr`, as before)
                    if kd && (why == 2 || why == 3) {
                        for p in live[li].members.clone() {
                            if brk(&mut st, &p) < now_u {
                                free.push(p);
                            }
                        }
                    }
                    live.remove(li);
                    continue;
                }
                let before = live[li].members.len();
                if !cfg.li {
                    live[li]
                        .members
                        .retain(|p| i64::from(p.bar) * tfm >= now - lwin);
                    if live[li].members.len() < cfg.n {
                        levels[id].end = now_u;
                        levels[id].why = 1;
                        live.remove(li);
                        continue;
                    }
                }
                if kd {
                    // TK-774 (`kd`): a member that left by a close — a broken pivot, the dead-zone marker
                    for p in live[li].members.clone() {
                        if st.get(&p).1 < now_u {
                            free.push(p);
                        }
                    }
                }
                // base (`kd = 0`): a broken member (a pierce or a close) is thrown out; `kd = 1` or without `lm` — only the one that left by a close
                if kx {
                    live[li].members.retain(|p| brk(&mut st, p) >= now_u);
                } else {
                    live[li].members.retain(|p| st.get(p).1 >= now_u);
                }
                if live[li].members.len() != before {
                    if live[li].members.len() < cfg.n {
                        levels[id].end = now_u;
                        levels[id].why = 4;
                        live.remove(li);
                        continue;
                    }
                    let (ok, mean) = st.grp(cfg.tau_pm, &live[li].members, now_u);
                    if !ok {
                        levels[id].end = now_u;
                        levels[id].why = 4;
                        live.remove(li);
                        continue;
                    }
                    live[li].main = mean;
                    levels[id].segs.push((now_u, mean.abs()));
                    let prev = levels[id].fresh.last().copied().unwrap_or(0);
                    levels[id].fresh.push(prev);
                    let prev_ext = levels[id].ext.last().copied().unwrap_or(0);
                    levels[id].ext.push(prev_ext);
                    if track {
                        levels[id].mem.push(members(&live[li].members));
                    }
                }
                li += 1;
                continue;
            }
            let before = live[li].members.len();
            live[li]
                .members
                .retain(|p| i64::from(p.bar) * tfm >= now - lwin);
            if live[li].members.len() < cfg.n {
                levels[id].end = now as u32;
                levels[id].why = 1;
                live.remove(li);
                continue;
            }
            let (_, mean) = group_ok(&prices(&live[li].members), cfg.tau_pm, cfg.lm);
            if live[li].members.len() != before {
                levels[id].segs.push((now as u32, mean.abs()));
                let prev = levels[id].fresh.last().copied().unwrap_or(0);
                levels[id].fresh.push(prev);
                let prev_ext = levels[id].ext.last().copied().unwrap_or(0);
                levels[id].ext.push(prev_ext);
                if track {
                    levels[id].mem.push(members(&live[li].members));
                }
                if cfg.pk {
                    let from = kill_from(&live[li].members, cfg.lm);
                    if pk_violated(&f, bars, from, b, mean, cfg.tau_pm) {
                        if count {
                            PK_RETRO_KILLED.fetch_add(1, Ordering::Relaxed);
                        }
                        levels[id].end = now as u32;
                        levels[id].why = 2;
                        live.remove(li);
                        continue;
                    }
                }
            }
            if bars.ok[b] && f.cl(b) > kill_px(mean, b) {
                levels[id].end = now as u32;
                levels[id].why = 3;
                live.remove(li);
                continue;
            }
            li += 1;
        }
        while pi < pivs.len() && pivs[pi].active as usize == b {
            let pv = pivs[pi];
            pi += 1;
            funnel::bump(&mut fun, now_u as usize, funnel::PIV);
            let mut joined = false;
            for li in 0..live.len() {
                let (ok, mean) = if owner {
                    let mut cand = live[li].members.clone();
                    cand.push(pv);
                    st.grp(cfg.tau_pm, &cand, now_u)
                } else {
                    let mut cand = prices(&live[li].members);
                    cand.push(pv.p);
                    group_ok(&cand, cfg.tau_pm, cfg.lm)
                };
                if ok {
                    let id = live[li].id;
                    live[li].members.push(pv);
                    live[li].main = mean;
                    levels[id].segs.push((now as u32, mean.abs()));
                    levels[id].fresh.push(fresh_of(&live[li].members, tfm));
                    levels[id]
                        .ext
                        .push(ext_of(sym, f.s, cfg.tf_min, &live[li].members));
                    if track {
                        levels[id].mem.push(members(&live[li].members));
                    }
                    joined = true;
                    if cfg.pk {
                        let from = kill_from(&live[li].members, cfg.lm);
                        if pk_violated(&f, bars, from, b, mean, cfg.tau_pm) {
                            if count {
                                PK_RETRO_KILLED.fetch_add(1, Ordering::Relaxed);
                            }
                            levels[id].end = now as u32;
                            levels[id].why = 2;
                            live.remove(li);
                        }
                    }
                    break;
                }
            }
            if joined {
                funnel::bump(&mut fun, now_u as usize, funnel::JOIN);
                continue;
            }
            funnel::bump(&mut fun, now_u as usize, funnel::TRY);
            free.push(pv);
            let mut order: Vec<Pv> = free
                .iter()
                .copied()
                .filter(|q| !(q.bar == pv.bar && q.p == pv.p))
                .collect();
            // `kd`: the pivots that left by a close stay in the order — a broken pivot in a group cancels it (below)
            if owner && !kd {
                order.retain(|q| st.get(q).1 >= now_u);
            }
            order.sort_by_key(|q| ((q.p - pv.p).abs(), std::cmp::Reverse(q.bar)));
            let mut grp = vec![pv];
            for q in order {
                let okq = if owner {
                    let mut cand = grp.clone();
                    cand.push(q);
                    st.grp(cfg.tau_pm, &cand, now_u).0
                } else {
                    let mut cand = prices(&grp);
                    cand.push(q.p);
                    group_ok(&cand, cfg.tau_pm, cfg.lm).0
                };
                if okq {
                    grp.push(q);
                } else {
                    break;
                }
            }
            if grp.len() < cfg.n {
                funnel::bump(&mut fun, now_u as usize, funnel::SMALL);
                continue;
            }
            // TK-774 (`kd`): a broken pivot in the group (the price went through it) — a dead zone, there is no level; the pivots stay free, the zone is dead while the broken pivot is among the free ones (`l` days from the breakout)
            if kd && grp.iter().any(|p| brk(&mut st, p) < now_u) {
                if count {
                    KD_CANCELLED.fetch_add(1, Ordering::Relaxed);
                }
                continue;
            }
            // TK-747 (`lz`): zakol — a pair where the admitting (new) pivot overshot the earlier one by more than the tolerance, the level is not born; the pivots stay free (with a third they will give a cascade)
            // `bt`: the exchange tick at the confirmation minute of the new pivot (the last minute of bar `b`)
            let tick_z = if cfg.bt {
                sym.tick_at((now_u as usize).saturating_sub(1), true)
            } else {
                tick
            };
            if cfg.lz && is_zakol(&grp, pv, tick_z) {
                if count {
                    LZ_CANCELLED.fetch_add(1, Ordering::Relaxed);
                }
                funnel::bump(&mut fun, now_u as usize, funnel::ZAKOL);
                continue;
            }
            let mean = if owner {
                st.grp(cfg.tau_pm, &grp, now_u).1
            } else {
                group_ok(&prices(&grp), cfg.tau_pm, cfg.lm).1
            };
            let first_bar = grp.iter().map(|p| p.bar).min().unwrap_or(pv.bar);
            let from_bar = kill_from(&grp, cfg.lm);
            free.retain(|p| !grp.iter().any(|q| q.bar == p.bar && q.p == p.p));
            let dead = if owner {
                false
            } else if cfg.pk {
                let d = pk_violated(&f, bars, from_bar, b, mean, cfg.tau_pm);
                if d && count && !(from_bar + 1..=b).any(|bb| bars.ok[bb] && f.cl(bb) > mean) {
                    PK_BIRTH_BLOCKED.fetch_add(1, Ordering::Relaxed);
                }
                d
            } else {
                (from_bar + 1..=b).any(|bb| bars.ok[bb] && f.cl(bb) > kill_px(mean, bb))
            };
            if !dead {
                funnel::bump(&mut fun, now_u as usize, funnel::BORN);
                levels.push(Level {
                    born: now as u32,
                    end: u32::MAX,
                    segs: vec![(now as u32, mean.abs())],
                    first_bar,
                    mem: if track {
                        vec![members(&grp)]
                    } else {
                        Vec::new()
                    },
                    src: 0,
                    why: 0,
                    fresh: vec![fresh_of(&grp, tfm)],
                    ext: vec![ext_of(sym, f.s, cfg.tf_min, &grp)],
                });
                live.push(Live {
                    id: levels.len() - 1,
                    members: grp,
                    main: mean,
                });
            }
        }
    }
    levels
}

// ───────────── TK-668 (`lx`): levels from a source instead of pivots ─────────────

/// The source `lx` reads only closed hourly bars (`bars_for(60)`); minute bars — only the profile `lx = 3`.
const SRC_TF_MIN: usize = 60;
const DAY_BARS: usize = 24;
const WEEK_BARS: usize = 168;
/// `lx = 3`: the minimum minutes of a day with data, with fewer there is no profile.
const PROFILE_MIN_MINUTES: usize = 1200;
/// `lx = 3`: the bin width — `средняя tp суток / PROFILE_BIN_DIV` (0.10 %).
const PROFILE_BIN_DIV: i64 = 1000;

/// The level source `lx ≠ 0` (§13.68): periods in a row — days (`lx = 1, 3`) or UTC calendar weeks (`lx = 2`, the first Monday — `lw` days
/// from the grid start). The level of a period is born ready at the first minute of the next period and lives one period, but not longer than the close of the first
/// closed hourly bar beyond the price (in the frame of the side, as for pivot levels: `end` — the end of that bar). A period without data (a bar `ok = false`; for
/// the profile — fewer than `PROFILE_MIN_MINUTES` minutes with data) gives no level. There is no member log (`mem` is empty): the far edge of the zone — `None`.
fn build_source_levels(sym: &Sym, cfg: &LevelCfg, side: Side) -> Vec<Level> {
    let Some(bars) = sym.bars_for(SRC_TF_MIN) else {
        return Vec::new();
    };
    let f = Frame {
        b: bars,
        s: side.s(),
    };
    let nb = bars.ok.len();
    let (step, first) = if cfg.lx == 2 {
        (WEEK_BARS, cfg.lw * DAY_BARS)
    } else {
        (DAY_BARS, 0)
    };
    let mut out = Vec::new();
    let mut a = first;
    while a + step < nb {
        let born_bar = a + step;
        let found = if cfg.lx == 3 {
            profile_poc(sym, &f, a, born_bar)
        } else {
            range_extreme(&f, a, born_bar)
        };
        if let Some((price, first_bar)) = found {
            let life_end = (born_bar + step).min(nb);
            let end_bar = (born_bar..life_end).find(|&b| bars.ok[b] && f.cl(b) > price);
            let born = (born_bar * SRC_TF_MIN) as u32;
            out.push(Level {
                born,
                end: end_bar.map_or(((born_bar + step) * SRC_TF_MIN) as u32, |b| {
                    ((b + 1) * SRC_TF_MIN) as u32
                }),
                segs: vec![(born, price.abs())],
                first_bar: first_bar as u32,
                mem: Vec::new(),
                src: cfg.lx,
                why: 0,
                fresh: Vec::new(),
                ext: Vec::new(),
            });
        }
        a += step;
    }
    out
}

/// `lx = 1, 2`: the price of the level of the period — the maximum `h` (long) / the minimum `l` (short) of bars `a..z` (in the frame of the side — the maximum `hi`) and the first bar with it;
/// any bar of the period without data — `None`.
fn range_extreme(f: &Frame, a: usize, z: usize) -> Option<(i64, usize)> {
    if !(a..z).all(|i| f.b.ok[i]) {
        return None;
    }
    let price = (a..z).map(|i| f.hi(i)).max()?;
    let first = (a..z).find(|&i| f.hi(i) == price)?;
    Some((price, first))
}

/// `lx = 3`: the volume profile of the minute bars of bars `a..z` (one day): `tp = (h + l + c) / 3`, bins of width 0.10 % of the average `tp` of the day (the bin grid from zero
/// of the price: the bin is `tp / ширина`, integer), the weight — the turnover `qv`. The price — the centre of the bin with the greatest turnover (a tie — the lower one), in the frame of the side;
/// the bar — the hour of the minute with the greatest turnover in the bin (a tie — the earlier minute). Fewer than `PROFILE_MIN_MINUTES` minutes with data or zero turnover — `None`.
#[allow(clippy::needless_range_loop)] // m indexes several rows of the coin at once
fn profile_poc(sym: &Sym, f: &Frame, a: usize, z: usize) -> Option<(i64, usize)> {
    let (m0, m1) = (a * SRC_TF_MIN, z * SRC_TF_MIN);
    let mut mins: Vec<(i64, i64, usize)> = Vec::with_capacity(m1 - m0);
    let mut sum_tp: i128 = 0;
    for m in m0..m1 {
        if sym.o[m] == 0 {
            continue;
        }
        let tp = (sym.h[m] + sym.l[m] + sym.c[m]) / 3;
        sum_tp += i128::from(tp);
        mins.push((tp, sym.qv[m], m));
    }
    if mins.len() < PROFILE_MIN_MINUTES {
        return None;
    }
    let mean = (sum_tp / mins.len() as i128) as i64;
    let w = (mean / PROFILE_BIN_DIV).max(1);
    let mut cells: Vec<(i64, i64, usize)> = mins
        .iter()
        .map(|&(tp, qv, m)| (tp.div_euclid(w), qv, m))
        .collect();
    cells.sort_unstable_by_key(|&(bin, _, m)| (bin, m));
    let mut best: Option<(i128, i64, usize)> = None;
    for grp in cells.chunk_by(|x, y| x.0 == y.0) {
        let total: i128 = grp.iter().map(|x| i128::from(x.1)).sum();
        if best.is_none_or(|(t, _, _)| total > t) {
            let mut peak = grp[0];
            for &x in grp {
                if x.1 > peak.1 {
                    peak = x;
                }
            }
            best = Some((total, grp[0].0, peak.2));
        }
    }
    let (total, bin, peak_min) = best?;
    if total <= 0 {
        return None;
    }
    let poc = bin * w + w / 2;
    Some((f.s * poc, peak_min / SRC_TF_MIN))
}

// ───────────── TK-697 D № 1 (`lx = 4`): a sloped line over the latest reversals ─────────────

/// The NATR period for the slope limit `lsl` (distances in NATR60 — the verdict of the TK-697 critic).
const LINE_NATR_P: usize = 60;

/// A least-squares line over points `(x, y)`, `x` — grid minutes (strictly increasing), `y` — price ×1e8 in the frame of the side. Integer arithmetic (`i128`), the coefficients
/// are rational: there is no float in the computation. `x`, `y` are taken from the first point (`x0`, `y0`); the slope = `nn / d` of price per minute.
struct Line {
    x0: i64,
    y0: i64,
    n: i128,
    /// `n·Σxy − Σx·Σy`: the slope `nn / d` (strictly falling points give `nn < 0`).
    nn: i128,
    /// `n·Σx² − (Σx)²` > 0.
    d: i128,
    /// `Σy·d − nn·Σx`: the numerator of the intercept over `n·d`.
    c0: i128,
}

impl Line {
    /// `None` — no points.
    fn fit(pts: &[(i64, i64)]) -> Option<Line> {
        let &(x0, y0) = pts.first()?;
        let n = pts.len() as i128;
        let (mut sx, mut sy, mut sxx, mut sxy) = (0i128, 0i128, 0i128, 0i128);
        for &(x, y) in pts {
            let (dx, dy) = (i128::from(x - x0), i128::from(y - y0));
            sx += dx;
            sy += dy;
            sxx += dx * dx;
            sxy += dx * dy;
        }
        let d = n * sxx - sx * sx;
        let nn = n * sxy - sx * sy;
        Some(Line {
            x0,
            y0,
            n,
            nn,
            d,
            c0: sy * d - nn * sx,
        })
    }

    /// The value of the line in the frame of the side in the middle of minute `m` (`m·60 с + 30 с`): `y0 + (c0 + n·nn·(x − x0)) / (n·d)` at `x = m + ½`; rounding
    /// to the nearest integer of 1e-8, a half — up.
    fn at_mid(&self, m: usize) -> i64 {
        let rel2 = 2 * (m as i128 - i128::from(self.x0)) + 1;
        let num = 2 * self.c0 + self.n * self.nn * rel2;
        let q = 2 * self.n * self.d;
        let off = (2 * num + q).div_euclid(2 * q);
        self.y0
            .saturating_add(i64::try_from(off).unwrap_or(i64::MAX))
    }
}

/// `lx = 4` (TK-697 D № 1): a sloped line through the `lk` latest confirmed reversals of the side (the same `find_pivots`, candles `tf`, keys `k` / `d`).
/// A line is born at every pivot confirmation of the side (the close of bar `active`; pivots of one bar — one line), if
/// - `lk` points were gathered (the latest by bar number among the confirmed ones) and their prices in the frame of the side strictly fall (long — falling maxima, short — rising
///   minima: the slope against the breakout);
/// - the age of the oldest point at the birth minute (from the start of its bar) ≤ `ld` days;
/// - with `lsl > 0`: |slope| ≤ `lsl`·NATR60[birth − 1]·the line price per hour (measured once, at the birth; no NATR value — no line);
/// - the line price at the moment of birth is positive, and no closed bar `tf` after the oldest point closed above the line (a close against the version of
///   the last minute of the bar; the frame of the side).
///
/// The end — the first of: the next pivot confirmation of the same side (the set of the «latest `lk`» changed: the old line ended, the new one is another `Level`),
/// the age of the oldest point > `ld` days at the close of bar `tf` (like the window `l_days` of pivot levels), the close of a bar above the line, price ≤ 0. The price version — for every minute
/// of life: the value of the line in the middle of the minute (`Line::at_mid`); within a minute the level is motionless, like any level of the engine. There is no member log (`mem` is empty),
/// `first_bar` — the bar of the oldest point in bars `tf`, `src = 4`.
fn build_line_levels(sym: &Sym, cfg: &LevelCfg, side: Side) -> Vec<Level> {
    let Some(bars) = sym.bars_for(cfg.tf_min) else {
        return Vec::new();
    };
    let f = Frame {
        b: bars,
        s: side.s(),
    };
    let pivs = find_pivots(&f, cfg);
    // TK-776 V3 (`ulsl`): the unit of the slope limit — the source of the slot `slope` or NATR60 (as before)
    let natr = if cfg.lsl_m > 0 {
        match cfg.ulsl {
            Some(u) => sym.col(u),
            None => sym.natr_for(LINE_NATR_P),
        }
    } else {
        None
    };
    let tfm = cfg.tf_min;
    let mut out = Vec::new();
    // the latest `lk` confirmed pivots in ascending bar order: a late-confirmed pivot with an earlier bar takes its own place
    let mut last: Vec<Pv> = Vec::with_capacity(cfg.lk + 1);
    // pivots of one confirmation bar — one group (`pivs` is sorted by `active`)
    let groups: Vec<&[Pv]> = pivs.chunk_by(|a, b| a.active == b.active).collect();
    for (gi, grp) in groups.iter().enumerate() {
        let Some(first) = grp.first() else {
            continue;
        };
        for &pv in *grp {
            let at = last.partition_point(|q| q.bar < pv.bar);
            last.insert(at, pv);
            if last.len() > cfg.lk {
                last.remove(0);
            }
        }
        if last.len() < cfg.lk {
            continue;
        }
        // the next pivot confirmation of the side — the end of this line (even if there will be no new line)
        let next = groups
            .get(gi + 1)
            .and_then(|g| g.first())
            .map_or(usize::MAX, |p| (p.active as usize + 1) * tfm);
        if let Some(lv) = line_level(&f, cfg, natr, &last, first.active as usize, next) {
            out.push(lv);
        }
    }
    out
}

/// The line over the points `pts` (in ascending bar order) confirmed by the close of bar `b`; `next` — the minute of the next pivot confirmation of the side. `None` — no line.
fn line_level(
    f: &Frame,
    cfg: &LevelCfg,
    natr: Option<&[i32]>,
    pts: &[Pv],
    b: usize,
    next: usize,
) -> Option<Level> {
    let tfm = cfg.tf_min;
    let now = (b + 1) * tfm;
    if !pts.windows(2).all(|w| matches!(w, [p, q] if q.p < p.p)) {
        return None;
    }
    let first_bar = pts.first()?.bar;
    let oldest = first_bar as usize;
    let lwin = cfg.ld * 1440;
    if now - oldest * tfm > lwin {
        return None;
    }
    let xy: Vec<(i64, i64)> = pts
        .iter()
        .map(|p| ((p.bar as usize * tfm + tfm / 2) as i64, p.p))
        .collect();
    let line = Line::fit(&xy)?;
    if line.nn >= 0 {
        return None;
    }
    let v_born = line.at_mid(now);
    if f.s * v_born <= 0 {
        return None;
    }
    if cfg.lsl_m > 0 {
        // |slope|·60 / price ≤ lsl·NATR60 (shares ×SCALE): nn·60·1000·SCALE ≤ d·lsl_m·natr·price
        let nv = i64::from(*natr?.get(now - 1)?);
        if nv < 0 {
            return None;
        }
        let lhs = line.nn.abs().saturating_mul(60_000 * i128::from(SCALE));
        let rhs = line
            .d
            .saturating_mul(i128::from(cfg.lsl_m))
            .saturating_mul(i128::from(nv))
            .saturating_mul(i128::from(v_born.abs()));
        if lhs > rhs {
            return None;
        }
    }
    // the end of the age limit: the close of the first bar at which the age of the oldest point is greater than `ld` days
    let cutoff = next.min((oldest + lwin / tfm + 1) * tfm);
    // the close of a bar above the line (in the frame of the side): before the birth — no line, after — its end; the bar is compared with the version of its last minute
    let mut kill = cutoff;
    for (bb, &ok) in f.b.ok.iter().enumerate().skip(oldest + 1) {
        if (bb + 1) * tfm > cutoff {
            break;
        }
        if ok && f.cl(bb) > line.at_mid((bb + 1) * tfm - 1) {
            if bb <= b {
                return None;
            }
            kill = (bb + 1) * tfm;
            break;
        }
    }
    let mut end = kill;
    let mut segs = Vec::with_capacity(kill.min(N_MIN).saturating_sub(now));
    for m in now..kill.min(N_MIN) {
        let v = line.at_mid(m);
        if f.s * v <= 0 {
            end = m;
            break;
        }
        segs.push((u32::try_from(m).ok()?, v.abs()));
    }
    if segs.is_empty() {
        return None;
    }
    Some(Level {
        born: u32::try_from(now).ok()?,
        end: u32::try_from(end).unwrap_or(u32::MAX),
        segs,
        first_bar,
        mem: Vec::new(),
        src: 4,
        why: 0,
        fresh: Vec::new(),
        ext: Vec::new(),
    })
}
