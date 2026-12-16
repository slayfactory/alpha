//! Phase 1, by trades: candidate → signal (`TSig`, `signals_for_coin`, `first_signal`).

use super::cands::{candidates_group, level_state_key, Cand, CandOpts};
use super::ctr::{Diag, TickCtr};
use super::entry::lot2_dist;
use super::fresh::half_of_day;
use super::src::{Tick, TradeSrc};
use super::sweep::SwTag;
use super::{mul_div, AP_LOOKBACK_DAYS, DAY_MS};
use crate::breakout::data::{Sym, MIN_MS, SCALE};
use crate::breakout::levels::{build_levels_far, pierce_tol, Level};
use crate::breakout::params::{LevelCfg, SigCfg};
use crate::breakout::store::DayTrades;
use crate::breakout::{place, Side};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// Signal per trade: `ms` — trade time from 01.09 00:00 UTC, `day`/`idx` — its place in the day file.
#[derive(Debug, Clone, Copy)]
pub struct TSig {
    pub ms: i64,
    pub sym: u16,
    pub level: u32,
    pub dist: u32,
    pub t: u32,
    pub day: u16,
    pub idx: u32,
    /// §13.16: price of the level version at the signal minute, long frame (`s·цена`, ×1e8).
    pub lp: i64,
    /// §13.19: far edge of the level version zone (minimum of the pivot prices in the long frame), for a stop from the level (`ls`, `bm = 3`).
    pub far: i64,
    /// §13.13 (`ap = 2`): the price came into the zone from above (the signal is marked, not rejected).
    pub ws: bool,
    /// TK-697 (`tn`): price of the next level beyond the one being broken (long frame) — the nearest by price level of the same set strictly beyond `lp` in the trade direction, known and alive
    /// at the signal minute `t` (`levels::next_px`); 0 — no such level. Always computed (phase 1 does not know the exit keys, the signal cache stores the field).
    pub nxt: i64,
    /// TK-773b (`jw`): line signal — trigger threshold in the frame (`линия + допуск`, the first trade no closer to the level than it); 0 — zone signal. Not written to the signal cache.
    pub lx: i64,
    /// TK-800 (`ez`): width of the signal zone (share of the level price ×1e8, `zone_at` of minute `t`) — the upper edge of the zone for checking the entry price; 0 — none (line signal).
    /// Not written to the signal cache: after reading the cache `breakout tick` fills it from `zone_at`.
    pub zone: i64,
    /// TK-813 (`ps`): stop anchor of the first lot of the place (frame, `Cand::pa`) — only for a signal with a threshold (`lx ≠ 0`); 0 — none. Not written to the signal cache.
    pub pa: i64,
    /// TK-827 (`lvs`): levels of the set beyond the signal level in the trade direction (long frame, ascending — the one nearest to `lp` first), known and alive at the signal minute; up to 8, `lv_n` — how many.
    /// The first is `nxt`. Always computed (phase 1 does not know the exit keys). Not written to the signal cache: from the cache and for external entries (`ext_sig`) `lv_n = 0` — `lvs` has no effect there.
    pub lv: [i64; 8],
    pub lv_n: u8,
    /// TK-832 (`sw`): re-breakout tag after a zakol (a stab through the level) (`Cand::sw`); `case = 0` — an ordinary level. Not written to the signal cache (`sw ≠ 0` — the job is not cached).
    pub sw: SwTag,
    /// TK-936 (`lq`): the deepest pivot of the level version at the signal minute (long frame, `Level::deep_at`, not nearer than `lp`); 0 — unknown (signal cache, external entries,
    /// source levels and lines) — the ladder takes `lp`. Not written to the signal cache.
    pub deep: i64,
}

/// TK-825 (`--ext-entries`): an external entry (a file row) → a signal instead of phase 1. `sig_ms` — ms from the start of the grid (clock of `TSig::ms`), `lp_e8` — level price ×1e8 (the real one),
/// `ticks` — trades of the day `sig_ms / DAY_MS`. Place in the tape (`idx`) — the first trade with time `sig_ms`, and if there are no trades in this ms — the last one before it; the entry is searched strictly after
/// it. Not «the last ≤ `sig_ms`» (as ordered by TK-822): with several trades in one ms that one skips the trades that R2 already saw after the signal (measurement TK-825: 16 of 688 R2 trades
/// differ in `exit_ms`, 4 windows of 10 below 99 %); no trade before `sig_ms` in the day — `None`. Computes no candidates, sensors or zones: `far = lp`, `nxt = 0`, `lx = 0`; `zone` is filled by the caller (`zone_at` of minute `t`).
/// `dist` — distance of trade `idx` to the level (as in `first_signal`, not less than 0), not part of the entry order (the caller sorts the rows by `(sig_ms, id)`).
pub fn ext_sig(
    sym: u16,
    id: u32,
    (sig_ms, lp_e8): (i64, i64),
    side: Side,
    ticks: &[Tick],
) -> Option<TSig> {
    if sig_ms < 0 {
        return None;
    }
    let day = sig_ms / DAY_MS;
    let base = day * DAY_MS;
    // the first trade with time `sig_ms` (the R2 signal is the first trade of its ms that fits the zone; those following it in the same ms come after the signal); no trade at `sig_ms` — the last one before it
    let m = ticks.partition_point(|x| base + i64::from(x.off()) < sig_ms);
    let first_at = ticks
        .get(m)
        .is_some_and(|x| base + i64::from(x.off()) == sig_ms);
    let idx = if first_at { m } else { m.checked_sub(1)? };
    let s = side.s();
    let lp = s * lp_e8;
    let p = s * ticks[idx].px;
    let dist = mul_div(lp - p, SCALE, lp.abs().max(1)).clamp(0, i128::from(u32::MAX)) as u32;
    Some(ext_tsig(sym, id, (sig_ms, lp), (idx as u32, dist)))
}

/// TK-1115 part LS: the signal of an external entry from what the day of ticks gave (`idx` of the trade, `dist`) — one place for the fields, so a record of the row cache builds the same `TSig`.
/// `lp` is the level price in the long frame (`s · lp_e8`).
pub fn ext_tsig(sym: u16, id: u32, (sig_ms, lp): (i64, i64), (idx, dist): (u32, u32)) -> TSig {
    TSig {
        ms: sig_ms,
        sym,
        level: id,
        dist,
        t: (sig_ms / MIN_MS) as u32,
        day: (sig_ms / DAY_MS) as u16,
        idx,
        lp,
        far: lp,
        ws: false,
        nxt: 0,
        lx: 0,
        zone: 0,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw: Default::default(),
        deep: 0,
    }
}

/// The first trade among `ticks[from..to]` (trades of one minute) that gives a signal: no trade of the minute up to it
/// inclusive has reached the level (long frame: price < `lp`), distance `(lp − цена)/lp ≤ dmax`, color (if
/// enabled) — the price is above the price of the first trade of the minute. Returns (index in `ticks`, distance ×1e8).
pub fn first_signal(
    ticks: &[Tick],
    from: usize,
    to: usize,
    s: i64,
    lp: i64,
    dmax: i64,
    color: bool,
) -> Option<(usize, u32)> {
    let mut hi = i64::MIN;
    let mut op = 0i64;
    for (k, tk) in ticks.iter().enumerate().take(to).skip(from) {
        let p = s * tk.px;
        if k == from {
            op = p;
        }
        hi = hi.max(p);
        if hi >= lp {
            return None;
        }
        let dist = mul_div(lp - p, SCALE, lp.abs()) as i64;
        if dist > dmax || (color && p <= op) {
            continue;
        }
        return Some((k, dist as u32));
    }
    None
}

/// TK-773b (`jw`): the first trade of the minute `ticks[from..to]` beyond the line (frame: `p ≥ thr`); a trade already at the level or beyond it (`p ≥ lp`) — no signal.
/// Returns (index in `ticks`, distance to the level ×1e8).
pub fn first_line_signal(
    ticks: &[Tick],
    from: usize,
    to: usize,
    s: i64,
    lp: i64,
    thr: i64,
) -> Option<(usize, u32)> {
    for (k, tk) in ticks.iter().enumerate().take(to).skip(from) {
        let p = s * tk.px;
        if p >= lp {
            return None;
        }
        if p >= thr {
            return Some((k, mul_div(lp - p, SCALE, lp.abs()) as u32));
        }
    }
    None
}

/// TK-832 (`swb`, PS-1136): the first trade among `ticks[from..to]` (trades of one minute) not short of `thr` along the breakout move (frame: `s·цена ≥ thr`, `thr = E + допуск прокола`) — the trigger of the entry on breakout `E`.
/// Trades before it — approach and the price below the threshold; the trade itself is the trigger (`H` reads no trades later than it).
pub fn first_break(ticks: &[Tick], from: usize, to: usize, s: i64, thr: i64) -> Option<usize> {
    (from..to.min(ticks.len())).find(|&k| s * ticks[k].px >= thr)
}

/// TK-832 (`swb = 1`): stop price in the frame for the breakout signal `E` at trade `k` of minute `t` (`ticks[from..]` — trades of the minute): `min(H, N) − шаг цены`, where `H` — the extreme price against the trade from the return minute
/// `tr` (inclusive) to the trigger trade (minute bars `tr..t − 1` and trades of minute `t` up to `k` inclusive; for a short `H` is the highest price), `N` — the zakol member of the setup
/// nearest to `E` (`SwTag::n`). The price tick is the same as the pierce tolerance of the candidate. Only trades no later than the trigger.
pub fn swb_stop(
    sym: &Sym,
    ticks: &[Tick],
    (from, k, t): (usize, usize, usize),
    s: i64,
    tag: &SwTag,
    tk: i64,
) -> i64 {
    let mut h = i64::MAX;
    for m in (tag.tr as usize)..t {
        if sym.o[m] != 0 {
            h = h.min(if s > 0 { sym.l[m] } else { -sym.h[m] });
        }
    }
    for tick in &ticks[from..=k] {
        h = h.min(s * tick.px);
    }
    h.min(tag.n) - tk
}

/// Bounds of the trades of minute `t` in the `ticks` of the day (by time).
pub fn minute_range(ticks: &[Tick], t: usize) -> (usize, usize) {
    let start = ((t % 1440) as i64 * MIN_MS) as u32;
    let end = start + MIN_MS as u32;
    (
        ticks.partition_point(|x| x.off() < start),
        ticks.partition_point(|x| x.off() < end),
    )
}

/// TK-847 (`nc24`): aggTrades of the coin in the 1 440 closed minutes before the candidate minute `t` — `[(t − 1 440)·60 000, t·60 000)` ms of the grid, the same window as `t24` (`pq[t] − pq[t − 1440]`).
/// `cur` — trades of the day of `t`, `prev` — of the previous day (`None` — no file: only the current day is counted, the flag is `true`). Trades are sorted by time within a day.
pub fn nc24_count(prev: Option<&[Tick]>, cur: &[Tick], t: usize) -> (u64, bool) {
    let cut = ((t % 1440) as i64 * MIN_MS) as u32;
    let n_cur = cur.partition_point(|x| x.off() < cut);
    match prev {
        Some(p) => (
            (p.len() - p.partition_point(|x| x.off() < cut) + n_cur) as u64,
            false,
        ),
        None => (n_cur as u64, true),
    }
}

/// TK-681: entry zone (share of price ×1e8) of the candidate of minute `t` — `SigCfg::zone_e8` from the closed minute bar `t−1`.
pub fn zone_at(sym: &Sym, cfg: &SigCfg, t: usize) -> Option<i64> {
    let v = if cfg.ev == 0 || t == 0 {
        -1
    } else {
        sym.vol_src(cfg.ev, cfg.evc)
            .map_or(-1, |v| i64::from(v[t - 1]))
    };
    cfg.zone_e8(v)
}

/// Signals of one coin for all jobs `(SigCfg, сторона)`: the trades of each day are read once.
pub fn signals_for_coin(
    sym: &Sym,
    si: u16,
    jobs: &[(SigCfg, Side)],
    src: &dyn TradeSrc,
    outs: &mut [Vec<TSig>],
    ctrs: &mut [TickCtr],
) {
    let mut lev: HashMap<(LevelCfg, Side), Vec<Level>> = HashMap::new();
    let mut by_day: BTreeMap<usize, Vec<(usize, Cand)>> = BTreeMap::new();
    // TK-683: jobs with one level state (`level_state_key`, side) go through the minutes in one pass
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut group_of: HashMap<(SigCfg, Side), usize> = HashMap::new();
    for (j, (cfg, side)) in jobs.iter().enumerate() {
        let g = *group_of
            .entry((level_state_key(cfg), *side))
            .or_insert_with(|| {
                groups.push(Vec::new());
                groups.len() - 1
            });
        groups[g].push(j);
    }
    let mut cands: Vec<Vec<Cand>> = jobs.iter().map(|_| Vec::new()).collect();
    for g in &groups {
        let (cfg, side) = &jobs[g[0]];
        let levels = lev
            .entry((cfg.lv.clone(), *side))
            .or_insert_with(|| build_levels_far(sym, &cfg.lv, *side));
        let cfgs: Vec<&SigCfg> = g.iter().map(|&j| &jobs[j].0).collect();
        let mut outs_g: Vec<Vec<Cand>> = g.iter().map(|_| Vec::new()).collect();
        let mut fg = vec![[0u64; 4]; g.len()];
        let mut diag = Diag::default();
        let mut watch: Option<Vec<super::cands::Watch>> = ctrs[g[0]].watch.is_some().then(Vec::new);
        candidates_group(
            sym,
            levels,
            &cfgs,
            *side,
            &mut outs_g,
            &mut fg,
            CandOpts {
                diag: Some(&mut diag),
                watch: watch.as_mut(),
                ..CandOpts::default()
            },
        );
        ctrs[g[0]].diag.add(&diag);
        // TK-855 (`P42_WATCH`): alive levels — a property of the group (the level state is shared), each watching job of the group gets them
        if let Some(w) = watch {
            for &j in g {
                if let Some(v) = ctrs[j].watch.as_mut() {
                    v.extend(w.iter().map(|x| (si, *x)));
                }
            }
        }
        // TK-832: zakol counters — a property of the group (the level state is shared), each job of the group gets its own copy (without signals, which the job keeps itself)
        if cfgs[0].sw != 0 {
            for &j in &g[1..] {
                ctrs[j].diag.sw[..10].copy_from_slice(&diag.sw[..10]);
            }
        }
        for ((&j, cs), f) in g.iter().zip(outs_g).zip(fg) {
            cands[j] = cs;
            for (a, b) in ctrs[j].fg.iter_mut().zip(f) {
                *a += b;
            }
        }
    }
    // the order of the day's candidates — by job number, as in separate passes
    for (j, cs) in cands.into_iter().enumerate() {
        ctrs[j].cands += cs.len() as u64;
        for c in cs {
            by_day.entry(c.t as usize / 1440).or_default().push((j, c));
        }
    }
    // TK-808 (`pl = 3`): volume profiles of the chains (job, level, chain start, level price) and days with quantities — per coin
    let mut profs: HashMap<(usize, u32, u32, i64), place::Prof> = HashMap::new();
    let mut qdays: HashMap<usize, Option<Arc<DayTrades>>> = HashMap::new();
    for (day, list) in by_day {
        let Some(ticks) = src.day(&sym.name, day) else {
            for (j, _) in &list {
                ctrs[*j].missing_days += 1;
            }
            continue;
        };
        // TK-847 (`nc24`): the previous day's trades, read only when a job of the coin has the filter on (once per day)
        let mut prev: Option<Option<Arc<Vec<Tick>>>> = None;
        for (j, c) in list {
            let (cfg, side) = &jobs[j];
            // TK-847 (`nc24`, PS-1145): the coin's activity in the 24 h before the candidate minute — a candidate below the threshold gives no signal (level state does not depend on it, as with `t24`)
            if cfg.nc24 > 0 {
                let p = prev
                    .get_or_insert_with(|| day.checked_sub(1).and_then(|d| src.day(&sym.name, d)));
                let pv = p.as_ref().map(|a| a.as_slice());
                if nc24_count(pv, &ticks, c.t as usize).0 < cfg.nc24 {
                    continue;
                }
            }
            let (from, to) = minute_range(&ticks, c.t as usize);
            // TK-681 (`ev`): the zone — the same one that gave the candidate (volatility of the closed minute bar `t−1`)
            let dmax = zone_at(sym, cfg, c.t as usize).unwrap_or(0);
            // TK-808 (`pl = 3`): threshold of the first lot — POC of the chain by trades `[начало, t)`; unfit — zone `e` (`pz = 1`) or nothing
            let lx = if c.pc != 0 {
                let start = c.pc as usize - 1;
                let w = place::bin_w(c.lp, cfg.pv_pm, sym.tick());
                let p = profs
                    .entry((j, c.level, c.pc, c.lp))
                    .or_insert_with(|| place::Prof::new(w, start));
                if p.upto > c.t as usize {
                    *p = place::Prof::new(w, start);
                }
                for d in p.upto / 1440..=(c.t as usize).saturating_sub(1) / 1440 {
                    let qd = qdays.entry(d).or_insert_with(|| src.qty_day(&sym.name, d));
                    p.add_day(qd.as_deref(), d, side.s(), c.lp, c.t as usize);
                }
                p.upto = p.upto.max(c.t as usize);
                match p.thr(c.lp, lot2_dist(c.lp, cfg.pe2_pm)) {
                    Some(th) => th,
                    None if cfg.pz == 1 => 0,
                    None => continue,
                }
            } else {
                c.lx
            };
            // TK-832 (`swb`, PS-1136): signal of the born level — the first trade of the breakout minute not short of `E + допуск`; no zone and no distance
            let mut swt = c.sw;
            let hit = if c.sw.brk != 0 {
                let tk = if cfg.lv.bt {
                    sym.tick_at(c.t as usize, true)
                } else {
                    sym.tick()
                };
                let thr = c.lp + pierce_tol(tk, c.lp);
                first_break(&ticks, from, to, side.s(), thr).map(|k| {
                    if c.sw.brk == 1 {
                        swt.stop =
                            swb_stop(sym, &ticks, (from, k, c.t as usize), side.s(), &c.sw, tk);
                    }
                    (k, 0)
                })
            } else if lx != 0 {
                first_line_signal(&ticks, from, to, side.s(), c.lp, lx)
            } else {
                first_signal(&ticks, from, to, side.s(), c.lp, dmax, cfg.color)
            };
            if let Some((k, dist)) = hit {
                let mut ws = false;
                if lx == 0
                    && c.sw.brk == 0
                    && cfg.ap != 0
                    && came_from_above(src, &sym.name, day, &ticks, k, side.s(), (c.lp, dmax))
                {
                    ctrs[j].ap_wrong += 1;
                    if cfg.ap == 1 {
                        continue;
                    }
                    ws = true;
                }
                let lev_j = &lev[&(cfg.lv.clone(), *side)];
                let (lv, lv_n) = beyond_levels(lev_j, side.s(), c.lp, c.t as usize);
                outs[j].push(TSig {
                    ms: day as i64 * DAY_MS + i64::from(ticks[k].off()),
                    sym: si,
                    level: c.level,
                    dist,
                    t: c.t,
                    day: day as u16,
                    idx: k as u32,
                    lp: c.lp,
                    far: c.far,
                    ws,
                    nxt: crate::breakout::levels::next_px(lev_j, side.s(), c.lp, c.t as usize),
                    lx,
                    zone: if lx == 0 && c.sw.brk == 0 { dmax } else { 0 },
                    pa: if lx != 0 { c.pa } else { 0 },
                    lv,
                    lv_n,
                    sw: swt,
                    deep: if c.sw.case == 0 {
                        lev_j
                            .get(c.level as usize)
                            .and_then(|l| l.deep_at(c.t as usize, side.s()))
                            .map_or(0, |d| d.max(c.lp))
                    } else {
                        0
                    },
                });
                ctrs[j].signals[half_of_day(day)] += 1;
                if c.sw.case != 0 {
                    ctrs[j].diag.sw[10] += 1;
                }
            }
        }
    }
}

/// TK-827 (`lvs`): levels of the set `levels` strictly beyond the price `lp` (long frame, `s` — side) in the trade direction, known and alive at minute `t` (like `levels::next_px`, but all of them): up to 8 nearest to `lp`,
/// in ascending price in the frame, the rest — zeros; the second value — how many are filled. Phase 1, not the hot path: a fixed-length array, no `Vec`.
pub fn beyond_levels(levels: &[Level], s: i64, lp: i64, t: usize) -> ([i64; 8], u8) {
    let mut a = [0i64; 8];
    let mut n = 0usize;
    for p in levels
        .iter()
        .filter(|l| l.alive_at(t))
        .map(|l| s * l.price_at(t))
        .filter(|&p| p > lp)
    {
        if n < 8 {
            a[n] = p;
            n += 1;
            a[..n].sort_unstable();
        } else if p < a[7] {
            a[7] = p;
            a.sort_unstable();
        }
    }
    (a, n as u8)
}

/// §13.13 (`ap`): did the signal at trade `k` of day `day` come into the zone from above? Backwards over the coin's trades (no further than
/// `AP_LOOKBACK_DAYS` days): decided by the first trade that reached the level (`p ≥ lp` — the price came from above → `true`)
/// or stands below the zone (`dist > dmax` — approach from below → `false`); trades inside the zone do not decide; no deciding one → `false`.
/// `zone` = (level price in the long frame, `dmax` ×1e8).
pub fn came_from_above(
    src: &dyn TradeSrc,
    name: &str,
    day: usize,
    ticks: &[Tick],
    k: usize,
    s: i64,
    zone: (i64, i64),
) -> bool {
    let (lp, dmax) = zone;
    let decide = |tk: &Tick| -> Option<bool> {
        let p = s * tk.px;
        if p >= lp {
            return Some(true);
        }
        let dist = mul_div(lp - p, SCALE, lp.abs()) as i64;
        (dist > dmax).then_some(false)
    };
    if let Some(r) = ticks[..k].iter().rev().find_map(decide) {
        return r;
    }
    for back in 1..=AP_LOOKBACK_DAYS {
        let Some(d) = day.checked_sub(back) else {
            break;
        };
        if let Some(v) = src.day(name, d) {
            if let Some(r) = v.iter().rev().find_map(decide) {
                return r;
            }
        }
    }
    false
}

/// Processing order (§13.2): trade time, distance to the level, coin alphabetically, level.
pub fn sort_tsigs(v: &mut [TSig]) {
    // TK-773b: at equal time a line signal goes before a zone signal (without a line the order is as before)
    v.sort_unstable_by_key(|s| (s.ms, s.lx == 0, s.dist, s.sym, s.level));
}
