//! TK-743: order log of a breakout-engine trade (`breakout tick --keep-orders`) and the trade's setup levels — data for the :8090 charts.
//!
//! The log is kept by the engine itself from the state of the orders (`Pos`, `sim_tail`, `run_tick`), not recomputed from parameters: an event is written where the
//! engine places an order, moves its price, fills or cancels it. The key is off — the event vector is empty (allocates no memory), the computation and `trades.csv`
//! are the same byte for byte. On — an event is appended to the trade's vector (one per lot), the file is written when the run is closed.
//!
//! File `<side>-orders.csv`: one row — one order event; an order = `(sym, level, sig_ms, lot, oid)`.

use super::data::{Sym, MIN_MS, SCALE};
use super::levels::{build_levels_tracked, pierce_tol, pivot_minutes, Level, PivotMinutes};
use super::params::{Params, SigCfg};
use super::tick::{candidates_group, mul_div, zone_at, CandOpts, FunSink, TSig, TickTrade};
use super::trade::NOTIONAL_U;
use super::Side;
use std::collections::HashMap;
use std::fmt::Write as _;

/// Order event: placed / moved (new price) / filled (fully) / cancelled.
pub const EV_PLACE: u8 = 0;
pub const EV_REPRICE: u8 = 1;
pub const EV_FILL: u8 = 2;
pub const EV_CANCEL: u8 = 3;

/// Order kind: limit; market; stop (market on the price trigger); conditional exit by a rule (market on a condition).
pub const TY_LIMIT: u8 = 0;
pub const TY_MARKET: u8 = 1;
pub const TY_STOP: u8 = 2;
pub const TY_COND: u8 = 3;

/// Order numbers within a lot: the ladder's takes — 0…n−1; the others — below.
pub const OID_STOP: u8 = 100;
pub const OID_NX: u8 = 101;
pub const OID_TU: u8 = 102;
pub const OID_RT: u8 = 103;
pub const OID_TX: u8 = 104;
pub const OID_TRL: u8 = 105;
/// TK-789: protections from the stop — time at a loss before the touch (`lt`), speed of the move against (`av`), situational stop (`sx`).
pub const OID_LT: u8 = 106;
pub const OID_AV: u8 = 107;
pub const OID_SX: u8 = 108;
pub const OID_AX: u8 = 109;
pub const OID_EXIT: u8 = 110;
/// TK-999 (`sk`): the stuck-position exit on a busy coin.
pub const OID_SB: u8 = 111;
pub const OID_E1: u8 = 120;
pub const OID_E2: u8 = 121;
/// TK-773b (`jw`): the line's lot (the first lot of a line signal).
pub const OID_EL: u8 = 122;
/// TK-808 (`gk`): limit order of ladder step `j` of the first lot — `OID_G + j` (`g2…g8`).
pub const OID_G: u8 = 130;

/// One order event; `px` — the real price ×1e8 (0 — no price), `u` — size, micro-USD, `aux` — the second time, ms (deadline / trigger; 0 — none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrdEv {
    pub ms: i64,
    pub px: i64,
    pub u: i64,
    pub aux: i64,
    pub oid: u8,
    pub ev: u8,
    pub typ: u8,
    pub lot: u8,
    pub note: &'static str,
}

impl OrdEv {
    pub fn new(ms: i64, ev: u8, oid: u8, typ: u8, px: i64, u: i64, note: &'static str) -> OrdEv {
        OrdEv {
            ms,
            px,
            u,
            aux: 0,
            oid,
            ev,
            typ,
            lot: 0,
            note,
        }
    }
}

/// An event is overwritten if the previous event of the same order of the same kind happened in the same ms (the trail moves on every trade — the log gets the last value for the ms).
pub fn push_reprice(v: &mut Vec<OrdEv>, e: OrdEv) {
    if let Some(l) = v.last_mut() {
        if l.oid == e.oid && l.ev == EV_REPRICE && l.ms == e.ms {
            *l = e;
            return;
        }
    }
    v.push(e);
}

/// Cancels all orders still standing at the end of the list (the last event is a placement or a move), at the moment `ms`.
pub fn cancel_open(v: &mut Vec<OrdEv>, ms: i64, note: &'static str) {
    let mut last: [Option<OrdEv>; 256] = [None; 256];
    for e in v.iter() {
        last[usize::from(e.oid)] = Some(*e);
    }
    for e in last.into_iter().flatten() {
        if e.ev == EV_PLACE || e.ev == EV_REPRICE {
            v.push(OrdEv {
                ms,
                ev: EV_CANCEL,
                note,
                aux: 0,
                ..e
            });
        }
    }
}

fn role_name(oid: u8) -> String {
    match oid {
        OID_STOP => "stop".into(),
        OID_NX => "nx".into(),
        OID_TU => "tu".into(),
        OID_RT => "rt".into(),
        OID_TX => "tx".into(),
        OID_TRL => "trail_limit".into(),
        OID_LT => "lt".into(),
        OID_AV => "av".into(),
        OID_SX => "sx".into(),
        OID_SB => "sb".into(),
        OID_AX => "ax".into(),
        OID_EXIT => "exit".into(),
        OID_E1 => "e1".into(),
        OID_E2 => "e2".into(),
        OID_EL => "el".into(),
        x if (OID_G + 2..=OID_G + 8).contains(&x) => format!("g{}", x - OID_G),
        i => format!("take{}", u32::from(i) + 1),
    }
}

fn type_name(t: u8) -> &'static str {
    match t {
        TY_LIMIT => "limit",
        TY_MARKET => "market",
        TY_STOP => "stop",
        _ => "cond",
    }
}

fn ev_name(e: u8) -> &'static str {
    match e {
        EV_PLACE => "place",
        EV_REPRICE => "reprice",
        EV_FILL => "fill",
        _ => "cancel",
    }
}

pub const ORDERS_HEADER: &str =
    "sym,level,sig_ms,lot,oid,role,type,event,ms,px_e8,size_u,share_pm,aux_ms,note\n";

/// Rows of the order log of trade `x` (events are sorted by time; on a tie — as recorded).
pub fn write_orders_rows(out: &mut String, syms: &[Sym], x: &TickTrade) {
    let mut ev = x.ord.clone();
    ev.sort_by_key(|e| e.ms);
    for e in &ev {
        let _ = writeln!(
            out,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            syms[x.sym as usize].name,
            x.level,
            x.sig_ms,
            e.lot,
            e.oid,
            role_name(e.oid),
            type_name(e.typ),
            ev_name(e.ev),
            e.ms,
            e.px,
            e.u,
            e.u * 1000 / NOTIONAL_U,
            e.aux,
            e.note
        );
    }
}

// ───────────────────────────── trade setup levels ─────────────────────────────

pub const SETUP_HEADER: &str = "sym,level,sig_ms,role,px_e8,from_ms,to_ms,reason\n";

/// Minute → ms from 01.09 00:00 UTC; `u32::MAX` — «until the end of the data» (an empty cell).
fn min_ms(m: u32) -> String {
    if m == u32::MAX {
        String::new()
    } else {
        (i64::from(m) * MIN_MS).to_string()
    }
}

/// TK-747 (`lr`, critic of the Д3 cycle): the minute of the first pierce of the main level `lv` with `why = 2` — after the confirmation of the main high pivot of the frame strictly above «version price + pierce tolerance» (as `Pstat::get`); empty — not `why = 2` or no minute.
fn pierce_note(sym: &Sym, lv: &Level, s: i64, pt: Option<&PivotMinutes>, bt: bool) -> String {
    if lv.why != 2 || lv.end == u32::MAX {
        return String::new();
    }
    let (Some(pt), Some(&(_, main)), Some(mem)) = (pt, lv.segs.last(), lv.mem.last()) else {
        return String::new();
    };
    let conf = mem
        .iter()
        .filter(|e| e.1 == main)
        .filter_map(|e| pt.get(e).map(|v| v.1 as usize))
        .min()
        .unwrap_or(lv.born as usize);
    let frame = s * main;
    // `bt` (TK-751): the tolerance — the exchange step at the check minute
    (conf..(lv.end as usize).min(sym.o.len()))
        .find(|&m| {
            sym.o[m] != 0
                && (if s > 0 { sym.h[m] } else { -sym.l[m] })
                    > frame + pierce_tol(sym.tick_at(m, bt), frame)
        })
        .map_or(String::new(), |m| {
            format!(";pierce_ms={}", min_ms(m as u32))
        })
}

fn why_name(w: u8) -> &'static str {
    match w {
        1 => "aged",
        2 => "pk",
        3 => "close_above",
        4 => "inner_left",
        _ => "alive",
    }
}

/// TK-747 (В-197): pierces of price `px` (long frame, `s` — side) by minutes `from..to`: (the number of minutes with the frame's maximum strictly beyond `px`, the largest penetration ×1e8). Minutes without data are skipped.
fn wicks(sym: &Sym, s: i64, px: i64, from: usize, to: usize) -> (usize, i64) {
    let mut n = 0usize;
    let mut wick = 0i64;
    for m in from..to.min(sym.o.len()) {
        if sym.o[m] == 0 {
            continue;
        }
        let hi = if s > 0 { sym.h[m] } else { -sym.l[m] };
        if hi > px {
            n += 1;
            wick = wick.max(hi - px);
        }
    }
    (n, wick)
}

/// Setup levels of trade `x`: the traded level with price versions, the zone (near edge — the version price, lower edge of the entry zone, far edge `P_far`),
/// version members (touch pivots) and dropped members, the next level (`tn`), the coin's other live levels at the signal minute with their state
/// (live / killed `pk`, `pb`, `ban` with the minute / already traded). Data — from the engine's `Level` (member log, price versions, end reason) and from the pass over
/// level states `candidates_group`; prices — real ×1e8.
pub struct SetupCtx<'a> {
    syms: &'a [Sym],
    side: Side,
    p: &'a Params,
    levels: HashMap<u16, Vec<Level>>,
    kills: HashMap<u16, Vec<(u32, u32, &'static str)>>,
    /// TK-747 (`lm`): the extremum and confirmation minutes of the coin's pivots (`levels::pivot_minutes`).
    piv: HashMap<u16, PivotMinutes>,
    sigs: HashMap<(u16, u32, i64), &'a TSig>,
}

impl<'a> SetupCtx<'a> {
    pub fn new(syms: &'a [Sym], side: Side, p: &'a Params, sigs: &'a [TSig]) -> SetupCtx<'a> {
        SetupCtx {
            syms,
            side,
            p,
            levels: HashMap::new(),
            kills: HashMap::new(),
            piv: HashMap::new(),
            sigs: sigs.iter().map(|s| ((s.sym, s.level, s.ms), s)).collect(),
        }
    }

    /// Level rows of trade `i` from `trades` (in processing order; earlier trades of the same coin — «already traded»).
    pub fn rows(&mut self, out: &mut String, trades: &[TickTrade], i: usize) {
        let x = &trades[i];
        let Some(&sg) = self.sigs.get(&(x.sym, x.level, x.sig_ms)) else {
            return;
        };
        let sym = &self.syms[x.sym as usize];
        let (side, p) = (self.side, self.p);
        let s = side.s();
        let levels = self
            .levels
            .entry(x.sym)
            .or_insert_with(|| build_levels_tracked(sym, &p.sig.lv, side, true));
        let kills = self.kills.entry(x.sym).or_insert_with(|| {
            let mut tr = Vec::new();
            let cfg: &SigCfg = &p.sig;
            let mut outs = [Vec::new()];
            candidates_group(
                sym,
                levels,
                &[cfg],
                side,
                &mut outs,
                &mut [[0; 4]],
                CandOpts {
                    trace: Some(&mut tr),
                    fun: FunSink::Process,
                    diag: None,
                    watch: None,
                },
            );
            tr
        });
        let key = |r: &str, px: i64, from: String, to: String, why: String| {
            format!(
                "{},{},{},{r},{px},{from},{to},{why}\n",
                sym.name, x.level, x.sig_ms
            )
        };
        let lv = &levels[x.level as usize];
        let t = sg.t as usize;
        let si = lv.segs.iter().rposition(|(m, _)| *m <= sg.t).unwrap_or(0);
        let ver_to = |k: usize| -> u32 { lv.segs.get(k + 1).map_or(lv.end, |v| v.0) };
        // TK-747 (`lm`): the extremum and confirmation minutes of each pivot (only when `lm ≠ 0` — the file of the old key does not change)
        let pt = if p.sig.lv.lm != 0 {
            Some(
                &*self
                    .piv
                    .entry(x.sym)
                    .or_insert_with(|| pivot_minutes(sym, &p.sig.lv, side)),
            )
        } else {
            None
        };
        // the traded level and the price versions
        let _ = out.write_str(&key(
            "level",
            lv.segs[si].1,
            min_ms(lv.born),
            min_ms(lv.end),
            format!(
                "traded;first_bar={};end={}{}",
                lv.first_bar,
                if lv.end == u32::MAX {
                    "alive"
                } else {
                    why_name(lv.why)
                },
                pierce_note(sym, lv, s, pt, p.sig.lv.bt)
            ),
        ));
        // TK-832 (`sw`): re-breakout after a zakol (a stab through the level) — the zakol extreme `E`, the case, the depth in thousandths of NATR, minutes spent in the setup (from the pierce to the return)
        if sg.sw.case != 0 {
            let case = match sg.sw.case {
                1 => "b",
                2 => "v",
                _ => "a",
            };
            let _ = out.write_str(&key(
                "sweep",
                sg.sw.e.abs(),
                min_ms(sg.sw.tp),
                min_ms(sg.sw.tr),
                format!(
                    "case={case};depth_milli_natr={};back_min={};swt={}",
                    sg.sw.depth_m,
                    sg.sw.tr - sg.sw.tp,
                    p.sig.swt
                ),
            ));
        }
        for (k, (m, px)) in lv.segs.iter().enumerate() {
            let _ = out.write_str(&key(
                "ver",
                *px,
                min_ms(*m),
                min_ms(ver_to(k)),
                format!("v{}{}", k + 1, if k == si { ";active" } else { "" }),
            ));
        }
        // zone: near edge — the version price, lower edge of the entry zone, far edge P_far
        let (v_from, v_to) = (min_ms(lv.segs[si].0), min_ms(ver_to(si)));
        let _ = out.write_str(&key(
            "zone_near",
            s * sg.lp,
            v_from.clone(),
            v_to.clone(),
            "level price of the active version".into(),
        ));
        if let Some(dmax) = zone_at(sym, &p.sig, t) {
            let edge = sg.lp - mul_div(sg.lp.abs(), dmax, SCALE) as i64;
            let _ = out.write_str(&key(
                "zone_entry",
                s * edge,
                v_from.clone(),
                v_to.clone(),
                format!(
                    "entry zone lower edge; dmax_e8={dmax}; signal dist_e8={}",
                    sg.dist
                ),
            ));
        }
        let _ = out.write_str(&key(
            "zone_far",
            s * sg.far,
            v_from,
            v_to,
            "P_far: far edge of the zone (min of member prices)".into(),
        ));
        // members of the active version — the touches that produced the level; dropped members of earlier versions
        let tf_ms = p.sig.lv.tf_min as i64 * MIN_MS;
        let cur: &[(u32, i64)] = lv.mem.get(si).map_or(&[], Vec::as_slice);
        for (bar, px) in cur {
            let a = i64::from(*bar) * tf_ms;
            let times = pt
                .and_then(|m| m.get(&(*bar, *px)))
                .map_or(String::new(), |(ext, conf)| {
                    format!(";extremum_ms={};confirm_ms={}", min_ms(*ext), min_ms(*conf))
                });
            let _ = out.write_str(&key(
                "touch",
                *px,
                a.to_string(),
                (a + tf_ms).to_string(),
                format!(
                    "pivot bar {bar} of tf {}m; member of the active version{times}",
                    p.sig.lv.tf_min
                ),
            ));
        }
        // TK-747 (`lm`, `pp`, В-197): the main level — any pierce kills it (here — penetrations within the tolerance from the price version to the signal); the cascade's inner levels (other members of the version, farther than the main one
        // in the breakout direction) may be pierced — the number of minutes with a penetration and the largest penetration from the end of the pivot's bar to the signal; an inner level leaves the cascade only by an hourly bar closing beyond it (`close_above`)
        if p.sig.lv.pp {
            let (n, wick) = wicks(sym, s, s * lv.segs[si].1, lv.segs[si].0 as usize, t);
            let _ = out.write_str(&key(
                "main_pierce",
                lv.segs[si].1,
                min_ms(lv.segs[si].0),
                min_ms(sg.t),
                format!("pierce_minutes={n};max_wick_e8={wick}"),
            ));
        }
        if p.sig.lv.lm != 0 {
            for (bar, px) in cur.iter().filter(|(_, px)| *px != lv.segs[si].1) {
                let end_min = (*bar as usize + 1) * p.sig.lv.tf_min;
                let (n, wick) = wicks(sym, s, s * px, end_min, t);
                let a = i64::from(*bar) * tf_ms;
                let _ = out.write_str(&key(
                    "inner",
                    *px,
                    a.to_string(),
                    (a + tf_ms).to_string(),
                    format!("inner level of the cascade; pierce_minutes={n};max_wick_e8={wick}"),
                ));
            }
            // setup age, cascade width, the gap between neighboring pivots; tick and tolerance; touch and consolidation (critic 4, 7, 8, 11–13, 18)
            let px_real = lv.segs[si].1;
            let set = lv.fresh_at(si);
            // `bt` (TK-751): the step at the signal minute
            let tick = sym.tick_at(t, p.sig.lv.bt);
            let tol = pierce_tol(tick, sg.lp);
            let pct = |d: i64| format!("{:.5}", d as f64 * 100.0 / sg.lp.abs().max(1) as f64);
            let tm: Vec<(u32, u32)> = cur
                .iter()
                .filter_map(|e| pt.and_then(|m| m.get(e)).copied())
                .collect();
            let first_conf = tm.iter().map(|v| v.1).min().unwrap_or(0) as usize;
            let oldest_ext = tm.iter().map(|v| v.0).min().unwrap_or(0) as usize;
            let mut confs: Vec<u32> = tm.iter().map(|v| v.1).collect();
            confs.sort_unstable();
            let max_gap = confs.windows(2).map(|w| w[1] - w[0]).max().unwrap_or(0);
            let (lo_px, hi_px) = (
                cur.iter().map(|e| e.1).min().unwrap_or(0),
                cur.iter().map(|e| e.1).max().unwrap_or(0),
            );
            let _ = out.write_str(&key(
                "age",
                px_real,
                min_ms(set as u32),
                min_ms(sg.t),
                format!(
                    "min_from_set={};min_from_pivot={};first_confirm_ms={};setup_age_min={};oldest_extremum_ms={};oldest_age_min={};max_gap_min={max_gap};members={};cascade_width_pct={}",
                    t.saturating_sub(set),
                    t.saturating_sub(lv.ext_at(si)),
                    min_ms(first_conf as u32),
                    t.saturating_sub(first_conf),
                    min_ms(oldest_ext as u32),
                    t.saturating_sub(oldest_ext),
                    cur.len(),
                    pct(hi_px - lo_px),
                ),
            ));
            let _ = out.write_str(&key(
                "tick",
                px_real,
                String::new(),
                String::new(),
                format!(
                    "tick_e8={tick};tol_e8={tol};tick_pct={};tol_pct={}",
                    pct(tick),
                    pct(tol)
                ),
            ));
            if p.sig.fw_min > 0 {
                let hi_of = |m: usize| if s > 0 { sym.h[m] } else { -sym.l[m] };
                let band = sg.lp - tol;
                let touched = |m: &usize| sym.o[*m] != 0 && hi_of(*m) >= band;
                let first = (set..t).find(touched);
                let last = (set..t).rev().find(touched);
                let n_touch = (set..t).filter(touched).count();
                let reason = match (first, last) {
                    (Some(a), Some(b)) => format!(
                        "first_ms={};first_dist_e8={};first_dist_ticks={};first_dist_pct={};last_ms={};last_age_min={};touch_minutes={n_touch}",
                        min_ms(a as u32),
                        sg.lp - hi_of(a),
                        if tick > 0 { (sg.lp - hi_of(a)) / tick } else { 0 },
                        pct(sg.lp - hi_of(a)),
                        min_ms(b as u32),
                        t - b
                    ),
                    _ => "none".into(),
                };
                let _ = out.write_str(&key(
                    "first_touch",
                    px_real,
                    first.map_or(String::new(), |a| min_ms(a as u32)),
                    min_ms(sg.t),
                    reason,
                ));
                // consolidation in the window `[t − fk, t)`: the share of closes in the band `fb` under the level (of the minutes with data) and the closest close to the level
                let lim = mul_div(sg.lp.abs(), p.sig.fr_b_pm, 100_000) as i64;
                let (mut n_data, mut n_in) = (0usize, 0usize);
                let mut near: Option<(i64, usize)> = None;
                for m in t.saturating_sub(p.sig.fr_k)..t {
                    if sym.o[m] == 0 {
                        continue;
                    }
                    n_data += 1;
                    let gap = sg.lp - s * sym.c[m];
                    if gap > 0 && gap <= lim {
                        n_in += 1;
                    }
                    if near.is_none_or(|(g, _)| gap < g) {
                        near = Some((gap, m));
                    }
                }
                let (gap, gm) = near.unwrap_or((0, 0));
                let _ = out.write_str(&key(
                    "consol",
                    px_real,
                    min_ms(t.saturating_sub(p.sig.fr_k) as u32),
                    min_ms(sg.t),
                    format!(
                        "window_min={};data_min={n_data};in_band={n_in};share_pct={:.1};band_pm={};nearest_close_gap_e8={gap};nearest_close_gap_pct={};nearest_close_ms={}",
                        p.sig.fr_k,
                        if n_data > 0 { n_in as f64 * 100.0 / n_data as f64 } else { 0.0 },
                        p.sig.fr_b_pm,
                        pct(gap),
                        min_ms(gm as u32)
                    ),
                ));
            }
        }
        // TK-761: approach to the level (`ra`) over 15, 60 and `raw` minutes and the consolidation chain (`fq`) at the signal minute — only when `fq > 0` or `raw > 0`
        if p.sig.fq_min > 0 || p.sig.ra_w > 0 {
            let ap = |w: usize| {
                super::tick::approach_pm(sym, s, t, w).map_or("na".to_string(), |v| v.to_string())
            };
            let run = if p.sig.fq_min > 0 {
                let lim = mul_div(sg.lp.abs(), p.sig.fq_b_pm, 100_000) as i64;
                super::tick::fq_run_back(sym, s, sg.lp, lim, lv.fresh_at(si), t, usize::MAX)
                    .to_string()
            } else {
                "na".into()
            };
            let _ = out.write_str(&key(
                "approach",
                lv.segs[si].1,
                min_ms(t.saturating_sub(60) as u32),
                min_ms(sg.t),
                format!(
                    "a15_pm={};a60_pm={};raw={};araw_pm={};fq_run_min={run}",
                    ap(15),
                    ap(60),
                    p.sig.ra_w,
                    ap(p.sig.ra_w)
                ),
            ));
        }
        // TK-811: weak-breakout features at the signal minute (`kv` — mask: 1 cascade zakol, 2 no volume leg; `k` — steps with a zakol; `v` — leg volume ×1000, −1 no base) — only when `kc > 0` or `ov > 0`
        if p.sig.kc > 0 || p.sig.ov_m > 0 {
            let (kv, n, v) =
                crate::breakout::weak::weak_at(sym, &p.sig, s, (sg.lp, lv.fresh_at(si)), t);
            let _ = out.write_str(&key(
                "weak",
                lv.segs[si].1,
                min_ms(t.saturating_sub(p.sig.kw_min.max(p.sig.ob_min + p.sig.ow_min)) as u32),
                min_ms(sg.t),
                format!("kv={kv};k={n};v={v};wm={}", p.sig.wm),
            ));
        }
        let mut gone: Vec<(u32, i64, usize)> = Vec::new();
        for (k, m) in lv.mem.iter().enumerate().take(si + 1) {
            for e in m {
                if !cur.contains(e) {
                    if let Some(g) = gone.iter_mut().find(|g| (g.0, g.1) == *e) {
                        g.2 = k;
                    } else {
                        gone.push((e.0, e.1, k));
                    }
                }
            }
        }
        for (bar, px, last) in gone {
            let a = i64::from(bar) * tf_ms;
            let _ = out.write_str(&key(
                "touch_gone",
                px,
                a.to_string(),
                min_ms(ver_to(last)),
                format!("pivot bar {bar}; dropped from the level (older than l days)"),
            ));
        }
        if sg.nxt != 0 {
            let _ = out.write_str(&key(
                "next",
                s * sg.nxt,
                x.sig_ms.to_string(),
                String::new(),
                "next level beyond (tn take target)".into(),
            ));
        }
        // the coin's other live levels at the signal minute
        let traded: HashMap<u32, i64> = trades[..i]
            .iter()
            .filter(|y| y.sym == x.sym)
            .map(|y| (y.level, y.entry_ms))
            .collect();
        for (j, o) in levels.iter().enumerate() {
            if j == x.level as usize || !o.alive_at(t) {
                continue;
            }
            let state = if let Some(ms) = traded.get(&(j as u32)) {
                format!("consumed@{ms}")
            } else if let Some((_, m, why)) = kills
                .iter()
                .find(|(l, m, _)| *l == j as u32 && (*m as usize) < t)
            {
                format!("{why}@{}", i64::from(*m) * MIN_MS)
            } else {
                "live".into()
            };
            let _ = out.write_str(&key(
                "other",
                o.price_at(t),
                min_ms(o.born),
                min_ms(o.end),
                format!(
                    "{state};level={j};end={}{}",
                    if o.end == u32::MAX {
                        "alive"
                    } else {
                        why_name(o.why)
                    },
                    pierce_note(sym, o, s, pt, p.sig.lv.bt)
                ),
            ));
        }
    }
}
