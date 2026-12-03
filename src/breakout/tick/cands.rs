//! Phase 1, by minute bars: level → candidates (level, minute); rejection steps and funnel (`candidates_group`, `cands_pass`).

use super::ctr::Diag;
use super::entry::lot2_dist;
use super::fresh::{
    approach_pm, fq_drift_back, fq_in_band, fq_run_back, fresh_ok, fw_parts, fw_reject,
};
use super::mul_div;
use super::plan::gate_unit;
use super::sweep::{sweep_scan, SwOut, SwTag, SW_A};
use crate::breakout::data::{Sym, N_MIN, SCALE, START_MIN};
use crate::breakout::funnel::FunLocal;
use crate::breakout::jline::{JLine, JPar};
use crate::breakout::levels::{pierce_tol, Level};
use crate::breakout::params::SigCfg;
use crate::breakout::place::PChain;
use crate::breakout::weak::{vol_leg, CPar, Casc};
use crate::breakout::{funnel, place, Side};

/// Candidate: level `level` is alive at minute `t`, level price `lp` in the long frame, the minute bar by its range can give a signal.
#[derive(Debug, Clone, Copy)]
pub struct Cand {
    pub t: u32,
    pub level: u32,
    pub lp: i64,
    /// §13.19: far edge of the zone of the price version (long frame); without the member log — equal to `lp`.
    pub far: i64,
    /// TK-773b (`jw`): line candidate — trigger threshold in the frame (`линия + допуск`); 0 — zone candidate.
    /// TK-808 (`pl` 1, 2): threshold of the first lot (frame, `lp − d1`).
    pub lx: i64,
    /// TK-808 (`pl = 3`): start of the consolidation chain + 1 (POC is computed by phase 2 over the trades `[начало, t)`); 0 — none.
    pub pc: u32,
    /// TK-813 (`ps`): stop anchor of the first lot (frame) — the line at the trigger minute (`pl = 1`, line signal), the top of the consolidation chain (`pl = 2, 3`); 0 — none.
    pub pa: i64,
    /// TK-832 (`sw`): re-breakout tag after a zakol (a stab through the level) — a candidate of the born level (price `lp` — the zakol extremum `E` or the nearest level); `case = 0` — an ordinary level.
    pub sw: SwTag,
}

/// Candidates (§13.2 п. 1): level state (ban, false breakout) — by the closes of minutes ≤ `t−1`; the pool — by
/// closed minutes ≤ `t−1`; the minute bar by its range can give a trade in the entry zone under the level. Then the state
/// is updated by minute `t` (as in `signals::scan`).
pub fn candidates(sym: &Sym, levels: &[Level], cfg: &SigCfg, side: Side, out: &mut Vec<Cand>) {
    let mut outs = [std::mem::take(out)];
    candidates_group(
        sym,
        levels,
        &[cfg],
        side,
        &mut outs,
        &mut [[0; 4]],
        CandOpts::default(),
    );
    let [o] = outs;
    *out = o;
}

/// TK-683: level state key in `candidates_group` — `SigCfg` without the fields on which only the emission of a candidate depends
/// (liveness, turnover, entry zone, «fresh level», color, `ap`). Jobs with an equal key and side share one pass over the minutes.
pub fn level_state_key(cfg: &SigCfg) -> SigCfg {
    SigCfg {
        natr_min_pm: 0,
        t1h_u: 0,
        t24_u: 0,
        nc24: 0,
        track_pm: 0,
        e_pm: 0,
        color: false,
        ap: 0,
        fr_h_min: 0,
        fr_k: 0,
        fr_share: 0,
        fr_b_pm: 0,
        fw_min: 0,
        fc: 0,
        fx_min: 0,
        nf: 0,
        ev: 0,
        ea_m: 0,
        el_pm: 0,
        eh_pm: 0,
        vx_pm: 0,
        hr_min: 0,
        hw_min: 0,
        nq: 0,
        nr_m: 0,
        nb: 1440,
        // TK-761: `ra`/`raw` — condition of emitting for the job; `fq`/`fqb` — the consolidation chain is maintained in the pass (they stay in the key)
        ra_pm: 0,
        ra_w: 0,
        // TK-814: line breakout form — condition of emitting for the job (the line is maintained per job)
        jv_pct: 0,
        jn_min: 0,
        // TK-811: weak breakout — condition of emitting for the job (the cascade is maintained per job)
        kc: 0,
        kl_pm: 0,
        kh_pm: 0,
        kk: 0,
        kt_pm: 0,
        kw_min: 0,
        ov_m: 0,
        ow_min: 0,
        ob_min: 0,
        om_pm: 0,
        wm: 0,
        evc: None,
        uvx: None,
        ..cfg.clone()
    }
}

/// TK-814 (owner 01.12 «отрабатывать ее там где она есть в хорошем виде»): line breakout form at minute `t`, only minutes `< t`.
/// `jv`: 15-min turnover `[t − 15, t)` ≥ `jv` % of the per-minute average over 1 425 min `[t − 1440, t − 15)` × 15 (empty minutes — in the average);
/// `jn`: line age `t − P1` ≥ `jn` min. 0 — off.
pub fn line_form_ok(
    sym: &Sym,
    cfg: &SigCfg,
    ln: Option<crate::breakout::jline::Ln>,
    t: usize,
) -> bool {
    if cfg.jn_min > 0 && ln.is_none_or(|l| t < l.x1 + cfg.jn_min) {
        return false;
    }
    if cfg.jv_pct > 0 {
        if t < 1440 {
            return false;
        }
        let v15 = i128::from(sym.pq[t] - sym.pq[t - 15]);
        let base = i128::from(sym.pq[t - 15] - sym.pq[t - 1440]);
        if v15 * 1425 * 100 < i128::from(cfg.jv_pct) * 15 * base {
            return false;
        }
    }
    true
}

/// Condition of emitting a candidate for one job of the group (`candidates_group`).
struct Emit<'a> {
    cfg: &'a SigCfg,
    /// Job number in the group.
    k: usize,
    /// TK-681 (`nf`): liveness filter series — NATR `natr_p` or the volatility source.
    live: &'a [i32],
    /// TK-681 (`ev`): entry zone series.
    evol: Option<&'a [i32]>,
    natr_min: i64,
    /// TK-738 (`vx`): RV60 series (`vol_for(8)`) and the cap ×1e8; `None` — no cap.
    vx: Option<(&'a [i32], i64)>,
    /// TK-738 (`hr`, `hw`): start and width of the UTC hour window, minutes of the day; `None` — no window (`hw = 0` or the whole day).
    hour: Option<(usize, usize)>,
    /// Entry zone ×1e8: constant, with `ev ≠ 0` — its upper bound (clamp `eh`, `track`); `None` — no bound.
    dmax0: Option<i64>,
    /// Lower bound of the entry zone with `dmax0` for the current price version of the level.
    zone_lo0: i64,
}

/// TK-756 (`nq`, `nb`): NATR squeeze `r ×1000` of the signal minute `t` (−1 — no value): `nq = 1` — a base of `nb` minutes ending 30 minutes before `t`; `nq = 2` — ATR30 at the setting `t_set` of the price version
/// (`Level::fresh_at`: confirmation of the last joined pivot, not the extremum minute); the windows do not overlap (`t − t_set ≥ 30`). The value depends only on minutes `< t`.
pub fn squeeze_of(sym: &Sym, nq: u8, nb: usize, t_set: usize, t: usize) -> i64 {
    match nq {
        1 => sym.squeeze(t, t.wrapping_sub(30), nb),
        2 => sym.squeeze(t, t_set, 30),
        _ => -1,
    }
}

impl Emit<'_> {
    /// The «coin» rule: `NATR ≥ natr_min` (as before) and, with `nq > 0`, the squeeze `0 ≤ r ≤ nr`; without a value `r` the rule is not passed.
    #[inline]
    fn coin_ok(&self, sym: &Sym, nv: i64, (lv, seg): (&Level, usize), t: usize) -> bool {
        nv >= 0
            && nv >= self.natr_min
            && (self.cfg.nq == 0 || {
                let r = squeeze_of(sym, self.cfg.nq, self.cfg.nb, lv.fresh_at(seg), t);
                r >= 0 && r <= self.cfg.nr_m
            })
    }
}

/// TK-811 (`wm = 1`): candidate minute `t` is not a weak breakout — fewer than `kc` cascade steps stabbed by a zakol (`casc` — the job state at minute `t`) and there is a leg with volume (`ov`);
/// otherwise rejection into `Diag::weak_reject`. With `wm = 2` and the keys off — `true` (the mark `wm = 2` — at the exit, `weak::weak_at`).
fn weak_ok(
    sym: &Sym,
    e: &Emit,
    casc: Option<&Casc>,
    (s, lp, t): (i64, i64, usize),
    diag: &mut Diag,
) -> bool {
    if e.cfg.wm != 1 {
        return true;
    }
    if let Some(c) = casc.filter(|_| e.cfg.kc > 0) {
        if c.count(e.cfg, lp, t) >= u32::from(e.cfg.kc) {
            diag.weak_reject[0] += 1;
            return false;
        }
    }
    if e.cfg.ov_m > 0 && vol_leg(sym, e.cfg, s, t).0 {
        diag.weak_reject[1] += 1;
        return false;
    }
    true
}

/// TK-749: stage of the candidate minute and an independent mask of the failed rules — `(этап, маска)`; `(сторона, минута, цена уровня в раме, значение фильтра живости NATR)`, `touched` — there was a touch.
/// Stages (`funnel::STAGE_*`): 1 zone, 2 coin filter (NATR), 3 volatility cap and hour window, 4 hourly turnover, 5 daily turnover, 6 waiting after setting, 7 touch, 8 consolidation = candidate.
/// Mask bits (`funnel::G_*`): coin, cap/hour, hourly turnover, daily turnover, waiting, touch, consolidation share, close at the level. Mask 0 — the minute gives a candidate. The freshness rule without `fw` — the share bit.
fn gate_stage(
    sym: &Sym,
    e: &Emit,
    lv: &Level,
    seg: usize,
    (s, t, lp, nv): (i64, usize, i64, i64),
    touched: bool,
) -> (u8, u8) {
    let mut mk = 0u8;
    if !e.coin_ok(sym, nv, (lv, seg), t) {
        mk |= 1 << funnel::G_NATR;
    }
    let vx_ok = e.vx.is_none_or(|(v, cap)| {
        let x = i64::from(v[t - 1]);
        x >= 0 && x <= cap
    });
    let hr_ok = e
        .hour
        .is_none_or(|(hr, hw)| (t % 1440 + 1440 - hr) % 1440 < hw);
    if !(vx_ok && hr_ok) {
        mk |= 1 << funnel::G_VXHR;
    }
    if sym.pq[t] - sym.pq[t - 60] < e.cfg.t1h_u {
        mk |= 1 << funnel::G_T1H;
    }
    if !(e.cfg.t24_u == 0 || sym.pq[t] - sym.pq[t - 1440] >= e.cfg.t24_u) {
        mk |= 1 << funnel::G_T24;
    }
    if lv.src == 0 {
        if e.cfg.fw_min > 0 {
            let p = fw_parts(
                sym,
                e.cfg,
                (lv.fresh_at(seg), lv.ext_at(seg)),
                s,
                lp,
                touched,
                t,
            );
            for (k, g) in [
                funnel::G_WAIT,
                funnel::G_TOUCH,
                funnel::G_SHARE,
                funnel::G_CLOSE,
            ]
            .into_iter()
            .enumerate()
            {
                if !p[k] {
                    mk |= 1 << g;
                }
            }
        } else if !fresh_ok(sym, e.cfg, lv, s, lp, t) {
            mk |= 1 << funnel::G_SHARE;
        }
    }
    // stage — the number of consecutively passed rules in the engine's checking order
    let mut st = funnel::STAGE_ZONE;
    for g in [
        funnel::G_NATR,
        funnel::G_VXHR,
        funnel::G_T1H,
        funnel::G_T24,
        funnel::G_WAIT,
        funnel::G_TOUCH,
    ] {
        if mk >> g & 1 == 1 {
            return (st, mk);
        }
        st += 1;
    }
    if mk >> funnel::G_SHARE & 1 == 1 || mk >> funnel::G_CLOSE & 1 == 1 {
        return (st, mk);
    }
    (funnel::STAGE_CAND, mk)
}

/// TK-749: was there a touch by the rule `ft` (0 — no touch required, 2 — any after setting, otherwise — in the last `fk` minutes); the same conditions as in the `fresh_fw_ok` call.
fn touched_at(cfg: &SigCfg, last_touch: Option<usize>, t: usize) -> bool {
    match cfg.ft {
        0 => true,
        2 => last_touch.is_some(),
        _ => last_touch.is_some_and(|m| m + cfg.fr_k >= t),
    }
}

/// TK-749: rule values at the slice minute (the first minute of the period in the entry zone) — `ключ:значение;…`, integers: `natr` ×1e8, `t1h` / `t24` ×1e5 $, `set` — minutes since setting, `tch` — minutes since the last touch (−1 none),
/// `in` / `nd` / `by` — minutes of the consolidation window at the level / with data / closes at the level or beyond it, `zlo` — lower bound of the entry zone in the real price ×1e8 (0 — no bound).
fn zone_vals(
    sym: &Sym,
    e: &Emit,
    (lv, seg): (&Level, usize),
    (s, t, lp, nv): (i64, usize, i64, i64),
    (last_touch, zone_lo): (Option<usize>, i64),
) -> String {
    let lim = mul_div(lp.abs(), e.cfg.fr_b_pm, 100_000) as i64;
    let (mut n_in, mut n_data, mut beyond) = (0u32, 0u32, 0u32);
    for m in t.saturating_sub(e.cfg.fr_k)..t {
        if sym.o[m] == 0 {
            continue;
        }
        n_data += 1;
        let c = s * sym.c[m];
        if c >= lp {
            beyond += 1;
        } else if lp - c <= lim {
            n_in += 1;
        }
    }
    let zlo = if zone_lo == i64::MIN { 0 } else { s * zone_lo };
    // TK-756: NATR squeeze values ×1000 (−1 — none) — always printed, regardless of `nq`: `r24`, `r72` (base of 1 / 3 days), `rl` (`rlife`)
    let set = lv.fresh_at(seg);
    format!(
        "natr:{nv};t1h:{};t24:{};set:{};pv:{};tch:{};in:{n_in};nd:{n_data};by:{beyond};zlo:{zlo};r24:{};r72:{};rl:{}",
        sym.pq[t] - sym.pq[t - 60],
        sym.pq[t] - sym.pq[t - 1440],
        t as i64 - set as i64,
        t as i64 - lv.ext_at(seg) as i64,
        last_touch.map_or(-1, |m| t as i64 - m as i64),
        squeeze_of(sym, 1, 1440, set, t),
        squeeze_of(sym, 1, 4320, set, t),
        squeeze_of(sym, 2, 1440, set, t),
    )
}

/// Sink of the funnel of candidate levels (TK-749, TK-754).
#[derive(Default)]
pub enum FunSink<'a> {
    /// Process funnel: `P42_UNIVERSE` (`universe::on`) — candidate-minute records; `P42_FUNNEL` (`funnel::on`) with one job in the group — counters;
    /// with the ban log (`trace`) — none.
    #[default]
    Process,
    /// No funnel.
    Off,
    /// Own counters (test TK-749).
    Own(&'a mut FunLocal),
}

/// Outputs of the candidate pass (TK-806, audit TK-762 D2): the level ban log `trace` (TK-743) — `(номер уровня, минута, причина)`, the first reason
/// of the ban (`ban`, `pk`, `pb`) of each transition of the level to «banned»; the funnel sink `fun`. They do not affect the candidates and counters. `CandOpts::default()` — no
/// log, process funnel.
#[derive(Default)]
pub struct CandOpts<'a> {
    pub trace: Option<&'a mut Vec<(u32, u32, &'static str)>>,
    pub fun: FunSink<'a>,
    /// Pass diagnostics (TK-809, audit E1: the former global counters) — added here; `None` — not needed.
    pub diag: Option<&'a mut Diag>,
    /// TK-855 (`P42_WATCH`): levels still alive at the coin's last data minute — added here; `None` — not needed.
    pub watch: Option<&'a mut Vec<Watch>>,
}

/// TK-855 (`P42_WATCH`, paper bot «Под наблюдением»): an original level (not a re-breakout one) alive at the coin's last minute with data `last`:
/// `born ≤ last < end`, not banned, not pierced, not drifted, not suspended. Prices — real ×1e8 (not the side frame); `zone_e8` — the far edge of the
/// first job's entry zone of the last price version (`None` — the zone has no price bound, `ev`); `close_e8` — the close of minute `last`. It does not
/// affect the candidates and counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Watch {
    /// Level number — the same numbering as `setup.csv` (`build_levels_far`).
    pub level: u32,
    /// Setting minute of the last price version (`Level::fresh_at`).
    pub set: u32,
    pub px_e8: i64,
    pub zone_e8: Option<i64>,
    pub close_e8: i64,
    pub last: u32,
}

/// Candidates for the group of jobs `cfgs` with one level state (`level_state_key` and side are equal): the state (ban, false breakout,
/// suspension) is maintained once, candidates are emitted to each job by its condition — into `outs[k]`, the `fg` counters — into `fgc[k]`.
/// The result of each job is the same as of a separate pass; the `pk` / `pb` counters (`Diag`) grow by the number of jobs in the group.
/// The `fg` counters (TK-669): `fgc[k]` = `[приостановок от pk, от pb, от ban, снятых]`; with `fg = 0` they do not change.
///
/// `fg > 0` («we forgive the zakol after a pullback of X NATR»): the level killers `ban`, `pk`, `pb` suspend the level (minute `ts`, in effect from the next one),
/// rather than kill it. The suspension is lifted at the first minute `t > ts` whose low (in the side's frame) ≤ `lp − lp·NATR[t−1]·X` (no NATR — not lifted):
/// from the next minute the level gives candidates again, the touch memory (`pend`) and the `pk` mark are reset. The minute that lifted the suspension is itself checked
/// by the killers anew (a wide minute with a pullback and a new pierce — a new suspension). A repeated firing of a killer on a suspended level
/// changes neither the suspension time nor the counter.
pub fn candidates_group(
    sym: &Sym,
    levels: &[Level],
    cfgs: &[&SigCfg],
    side: Side,
    outs: &mut [Vec<Cand>],
    fgc: &mut [[u64; 4]],
    o: CandOpts<'_>,
) {
    let CandOpts {
        trace,
        fun,
        diag,
        watch,
    } = o;
    let mut own = Diag::default();
    let diag = diag.unwrap_or(&mut own);
    match fun {
        FunSink::Off => cands_pass(sym, levels, cfgs, side, outs, fgc, trace, None, diag, watch),
        FunSink::Own(f) => cands_pass(
            sym,
            levels,
            cfgs,
            side,
            outs,
            fgc,
            trace,
            Some(f),
            diag,
            watch,
        ),
        FunSink::Process => {
            // TK-749: level funnel — only with `P42_FUNNEL` and one job in the group; the coin counters are added to the shared ones in one contribution
            let mut fl = if crate::breakout::universe::on() && trace.is_none() {
                // TK-754 (`P42_UNIVERSE`): candidate-minute records of the universe, jobs of the groups — zone steps
                Some(crate::breakout::universe::local())
            } else if cfgs.len() == 1 && trace.is_none() {
                funnel::local()
            } else {
                None
            };
            cands_pass(
                sym,
                levels,
                cfgs,
                side,
                outs,
                fgc,
                trace,
                fl.as_mut(),
                diag,
                watch,
            );
            if let Some(l) = &fl {
                if l.uni.is_some() {
                    crate::breakout::universe::flush(&sym.name, l);
                } else {
                    funnel::flush(l);
                }
            }
        }
    }
}

/// Jobs of the pass (TK-809, audit D11): liveness series (`nf`), zone source (`ev`), RV60 cap (`vx`), hour window (`hw`) and zone cap;
/// a job without a source series (`nf`, `ev`, `vx`) drops out. `natr` — the liveness unit of the group.
fn emits<'a>(sym: &'a Sym, cfgs: &[&'a SigCfg], natr: &'a [i32]) -> Vec<Emit<'a>> {
    cfgs.iter()
        .enumerate()
        .filter_map(|(k, &c)| {
            let live = if c.nf == 0 { natr } else { sym.vol_for(c.nf)? };
            let track = c.track_pm * 1000;
            let (evol, dmax0) = if c.ev == 0 {
                (None, Some((c.e_pm * 1000).min(track)))
            } else {
                let ub = (c.eh_pm >= 0 && track >= 0).then(|| (c.eh_pm * 1000).min(track));
                (Some(sym.vol_src(c.ev, c.evc)?), ub)
            };
            // TK-738: RV60 cap — a series of source 8 (TK-776 V3: or `uvx`), no series — no job (as for `nf`, `ev`)
            let vx = if c.vx_pm != 0 {
                Some((sym.vol_src(8, c.uvx)?, c.vx_pm * 1000))
            } else {
                None
            };
            let hour =
                (c.hw_min > 0 && c.hw_min < 1440).then_some((c.hr_min as usize, c.hw_min as usize));
            Some(Emit {
                cfg: c,
                k,
                live,
                evol,
                natr_min: c.natr_min_pm * 1000,
                vx,
                hour,
                dmax0,
                zone_lo0: i64::MIN,
            })
        })
        .collect()
}

/// Pass of `candidates_group` over the coin's minutes with the funnel sink `fun`: candidates, bans and counters are the same for any `fun`.
#[allow(clippy::needless_range_loop)] // t indexes several series of the coin at once
#[allow(clippy::too_many_arguments)]
fn cands_pass(
    sym: &Sym,
    levels: &[Level],
    cfgs: &[&SigCfg],
    side: Side,
    outs: &mut [Vec<Cand>],
    fgc: &mut [[u64; 4]],
    mut trace: Option<&mut Vec<(u32, u32, &'static str)>>,
    mut fun: Option<&mut FunLocal>,
    diag: &mut Diag,
    mut watch: Option<&mut Vec<Watch>>,
) {
    let s = side.s();
    // TK-855 (`P42_WATCH`): the coin's last minute with data
    let last_t = if watch.is_some() {
        sym.o.iter().rposition(|&v| v != 0)
    } else {
        None
    };
    let Some(&cfg) = cfgs.first() else {
        return;
    };
    // TK-776 V1 (`ug`): liveness unit of the group — the jobs of the group have one (`ug`, `natr_p` are part of `level_state_key`)
    let Some(natr) = gate_unit(sym, cfg) else {
        return;
    };
    // a job without a source series (`nf`, `ev`) gives no candidates or counters
    let mut em = emits(sym, cfgs, natr);
    if em.is_empty() {
        return;
    }
    let n_jobs = em.len() as u64;
    if fun.is_some() {
        let e0 = &em[0];
        funnel::set_thr([
            e0.natr_min,
            e0.cfg.t1h_u,
            e0.cfg.t24_u,
            e0.cfg.fw_min as i64,
            e0.cfg.fr_k as i64,
            e0.cfg.fr_share as i64,
            e0.cfg.fr_b_pm,
        ]);
    }
    let mut fg = [0u64; 4];
    let sw = crate::breakout::switches::on();
    let mut swl: Vec<crate::breakout::switches::SwRec> = Vec::new();
    // TK-832 (`sw`): re-breakout after a zakol — born levels are traversed by the same pass after the original ones; the coin's pivots are needed only in case (а)
    let swm = cfg.sw;
    let sw_piv = (swm & SW_A != 0 && cfg.lv.lx == 0)
        .then(|| crate::breakout::levels::pivot_minutes(sym, &cfg.lv, side));
    let mut spawned: Vec<(usize, Level, SwTag)> = Vec::new();
    let mut swc = [0u64; 10];
    let zone_lo_of = |lp: i64, dmax: i64| lp - mul_div(lp.abs(), dmax + 1, SCALE) as i64 - 1;
    // TK-773b (`jw`): a line in at least one job; the tolerance of the line breakout — 1 price tick ≤ 0.05 %
    let j_on = em.iter().any(|e| e.cfg.jw_pct > 0 || e.cfg.pl == 1);
    // TK-808 (`pl`): place of the first lot in at least one job; `pskip` — at the minute the job has a valid threshold (zone `e` does not work)
    let p_on = em.iter().any(|e| e.cfg.pl > 0);
    let mut pskip = vec![false; if p_on { em.len() } else { 0 }];
    // TK-811 (`kc`, `wm = 1`): a cascade in at least one job — state per job, reused across levels (rebuilt at birth and at a version change)
    let wk_on = em.iter().any(|e| e.cfg.kc > 0 && e.cfg.wm == 1);
    let mut casc: Vec<Casc> = if wk_on {
        vec![Casc::default(); em.len()]
    } else {
        Vec::new()
    };
    let wtick = if wk_on { sym.tick() } else { 0 };
    let jtick = if j_on { sym.tick() } else { 0 };
    let jtol = |lp: i64| pierce_tol(jtick, lp);
    // TK-747 (`pp`): price tick of the coin for the pierce tolerance (1 price tick ≤ 0.05 % of the price)
    let tick = if cfg.lv.pp { sym.tick() } else { 0 };
    // `bt` (TK-751): exchange price tick at the minute; the pierce threshold is recomputed every minute (the price tick changes rarely), without `bt` — the version threshold from `marks`
    let bt = cfg.lv.bt;
    // thresholds that depend only on the price of the level version are computed at a version change, not at every minute:
    // lower bounds of the entry zones of the jobs (the smallest is returned), return threshold `ban`, pierce threshold `pk`
    let marks = |lp: i64, em: &mut [Emit]| {
        let mut zone_min = i64::MAX;
        for e in em.iter_mut() {
            e.zone_lo0 = e.dmax0.map_or(i64::MIN, |d| zone_lo_of(lp, d));
            zone_min = zone_min.min(e.zone_lo0);
        }
        (
            zone_min,
            lp - mul_div(lp.abs(), cfg.f_pm, 100_000) as i64,
            lp + if cfg.lv.pp {
                pierce_tol(tick, lp)
            } else {
                mul_div(lp.abs(), cfg.lv.tau_pm, 100_000) as i64
            },
        )
    };
    let n0 = levels.len();
    let mut qi = 0usize;
    while qi < n0 + spawned.len() {
        let lv_own: Level;
        let (li, lv, tag): (usize, &Level, SwTag) = if qi < n0 {
            (qi, &levels[qi], SwTag::default())
        } else {
            let (a, b, c) = &spawned[qi - n0];
            lv_own = b.clone();
            (*a, &lv_own, *c)
        };
        qi += 1;
        // TK-832 (`swf`, PS-1135): a born level does not wait for freshness — the `fw` rule as a whole (waiting, window `fx`, touch, close), like a level with source `lx`
        let fw_free = lv.src != 0 || (cfg.swf != 0 && tag.case != 0);
        let mut sw_pierce: Option<(usize, usize)> = None;
        // TK-832 (`swb`, PS-1136): born level — the breakout `E` is an entry, not a death; no entry on the approach; `swb_done` — the breakout already happened (one candidate per level)
        let swb_lv = cfg.swb != 0 && tag.case != 0;
        let mut swb_done = false;
        let end = (lv.end as usize).min(N_MIN);
        let mut seg = 0;
        let mut price = lv.segs[0].1;
        let mut far = lv.far_edge(0, s);
        let (mut zone_min, mut back, mut pk_thr) = marks(s * price, &mut em);
        let mut pend: Option<usize> = None;
        let mut forbidden = false;
        let mut pk_dead = false;
        // TK-747 (`fw`): after the setting of the price version there was a minute with high not below `lp − τ` (over minutes < t); at a version change it is recomputed over the window `[постановка, t)`
        let fw_on = em.iter().any(|e| e.cfg.fw_min > 0);
        // TK-747 (В-197, critic б): a touch is an approach to the very price of the level: high not below `lp − pierce tolerance` (1 price tick, if it is ≤ 0.05 % of the price; otherwise high ≥ lp is needed)
        let ftick = if fw_on { sym.tick() } else { 0 };
        // `ft` (shared by the pass: part of the level state key): 1 — the «price tick» band, a touch in `[max(set, t − fk), t)`; 2 — the `τ` band, a touch in any minute `[set, t)`; 0 — no touch (it is the joining of the pivot, already in `set`)
        let ftk = cfg.ft;
        // `bt`: touch band of minute `m` — by the exchange price tick at that minute
        let touch_band = |lp: i64, m: usize| {
            if ftk == 2 {
                lp - mul_div(lp.abs(), cfg.lv.tau_pm, 100_000) as i64
            } else if bt {
                lp - pierce_tol(sym.tick_at(m, true), lp)
            } else {
                lp - pierce_tol(ftick, lp)
            }
        };
        let touch_hi = |m: usize| {
            if s > 0 {
                sym.h[m]
            } else {
                -sym.l[m]
            }
        };
        // TK-747 (`fw`): minute of the last touch (over minutes < t); the tolerance requires a touch in the last `fk` minutes
        let fk_max = em.iter().map(|e| e.cfg.fr_k).max().unwrap_or(0);
        // a touch is an approach to the level AFTER the setting of the price version (`set`): the extremum of the newest pivot (before its confirmation) does not count as a touch, window — `[max(set, t − fk), t)`
        let last_before = |t: usize, lp: i64, set: usize| -> Option<usize> {
            (if ftk == 2 {
                set
            } else {
                t.saturating_sub(fk_max).max(set)
            }..t)
                .rev()
                .find(|&m| sym.o[m] != 0 && touch_hi(m) >= touch_band(lp, m))
        };
        let mut last_touch: Option<usize> = None;
        if fw_on {
            last_touch = last_before(lv.born as usize, s * price, lv.fresh_at(0));
        }
        // TK-761 (`fq`, shared by the pass: part of the level state key): length of the consolidation chain ending at minute `t − 1` (not more than `fq`); at a version change — anew over `[постановка, t)`
        // TK-775 (`P42_SW`): the chain and the drift are always maintained (regime band, limit `FQ_CAP`), but do not reject — the values are written on the candidate
        let fq_on = (cfg.fq_min > 0 || sw) && lv.src == 0;
        let fq_cap = if sw {
            crate::breakout::switches::FQ_CAP
        } else {
            cfg.fq_min
        };
        let fq_b = if sw {
            crate::breakout::switches::fqb_pm()
        } else {
            cfg.fq_b_pm
        };
        let fq_lim = |lp: i64| mul_div(lp.abs(), fq_b, 100_000) as i64;
        // drift (a close farther than `fqb` from the level after setting) kills the level forever (`fq_dead`; separately from `forbidden`: lifting the `fg` suspension does not bring it back)
        let (mut fq_run, mut fq_dead) = if fq_on {
            let (lp0, set0, b0) = (s * price, lv.fresh_at(0), lv.born as usize);
            (
                fq_run_back(sym, s, lp0, fq_lim(lp0), set0, b0, fq_cap),
                fq_drift_back(sym, s, lp0, fq_lim(lp0), set0, b0),
            )
        } else {
            (0, false)
        };
        // TK-761: outcome of the level for `Diag::fq_diag` — alive in the period, gave a candidate, a chain ≥ `fq` was present (before death), `fq` rejection on the approach, killed first by drift
        let (mut q_alive, mut q_cand, mut q_cons, mut q_rej) = (false, false, false, false);
        let mut q_drift_first = false;
        // TK-669 (`fg`): minute of the level suspension
        let mut susp: Option<usize> = None;
        // TK-749 (funnel): best stage of the level in the period, whether there was an alive minute, whether killed by a minute pierce inside the period
        let (mut f_best, mut f_alive, mut f_pp, mut f_first) = (0u8, false, None::<usize>, 0usize);
        let (mut f_seen, mut f_sh_seen, mut f_sh_best) = ([0u64; 4], [0u64; 4], 0u8);
        // first minute of the period in the entry zone (alive level) and the mask of failed rules at it
        let mut f_zone: Option<(usize, u8)> = None;
        let mut f_zv = String::new();
        // TK-773b (`jw`): sloped line on minute bars — state per job
        let mut jl: Vec<JLine> = if j_on {
            vec![JLine::default(); em.len()]
        } else {
            Vec::new()
        };
        // TK-808 (`pl` 2, 3): consolidation chain per job; at a version change — anew over `[постановка, t)`
        let pch_back = |e: &Emit, lp: i64, set: usize, t: usize| {
            if e.cfg.pl >= 2 {
                PChain::back(sym, s, (lp, place::band_lim(lp, e.cfg.ph_pm), set), t)
            } else {
                PChain::default()
            }
        };
        let mut pch: Vec<PChain> = if p_on {
            em.iter()
                .map(|e| pch_back(e, s * price, lv.fresh_at(0), lv.born as usize))
                .collect()
        } else {
            Vec::new()
        };
        // TK-855 (`P42_WATCH`): the level state after the last data minute — `(версия, убит / приостановлен)`, taken before the first minute after it
        let mut watch_at: Option<(usize, bool)> = None;
        for t in lv.born as usize..end {
            if watch_at.is_none() && last_t.is_some_and(|lt| t > lt) {
                watch_at = Some((
                    seg,
                    forbidden || pk_dead || fq_dead || susp.is_some() || swb_done,
                ));
            }
            let seg0 = seg;
            while seg + 1 < lv.segs.len() && lv.segs[seg + 1].0 as usize <= t {
                seg += 1;
                price = lv.segs[seg].1;
                far = lv.far_edge(seg, s);
                (zone_min, back, pk_thr) = marks(s * price, &mut em);
            }
            if fw_on && seg != seg0 {
                last_touch = last_before(t, s * price, lv.fresh_at(seg));
            }
            // TK-811: cascade to minute `t` — the step of minute `t − 1`; at birth and at a price version change — anew
            if wk_on {
                let (lp1, set1) = (s * price, lv.fresh_at(seg));
                for (ei, e) in em.iter().enumerate() {
                    if e.cfg.kc == 0 || e.cfg.wm != 1 {
                        continue;
                    }
                    let cp = CPar::of(e.cfg, lp1, set1, wtick);
                    if t == lv.born as usize || seg != seg0 {
                        casc[ei].rebuild(sym, s, &cp, t);
                    } else {
                        casc[ei].push(sym, s, &cp, t - 1);
                    }
                }
            }
            if fq_on && seg != seg0 {
                let (lp1, set1) = (s * price, lv.fresh_at(seg));
                fq_run = fq_run_back(sym, s, lp1, fq_lim(lp1), set1, t, fq_cap);
                if !fq_dead && fq_drift_back(sym, s, lp1, fq_lim(lp1), set1, t) {
                    fq_dead = true;
                    q_drift_first = !forbidden;
                }
            }
            if p_on && seg != seg0 {
                let (lp1, set1) = (s * price, lv.fresh_at(seg));
                for (ei, e) in em.iter().enumerate() {
                    pch[ei] = pch_back(e, lp1, set1, t);
                }
            }
            if j_on && !swb_lv {
                let lp = s * price;
                let set = lv.fresh_at(seg);
                let hi_of = |m: usize| (sym.o[m] != 0).then(|| touch_hi(m));
                for (ei, e) in em.iter().enumerate() {
                    if e.cfg.jw_pct == 0 && e.cfg.pl != 1 {
                        continue;
                    }
                    let jp = JPar {
                        k: e.cfg.jk,
                        g: e.cfg.jg_min,
                        a: e.cfg.ja_min,
                        x_pm: e.cfg.jx_pm,
                        tol: jtol(lp),
                        n: e.cfg.jt,
                    };
                    // TK-808 (`pl = 1`): line of the first lot — between the edge `e2` and `jd`
                    let band = (
                        if e.cfg.pl == 1 {
                            zone_lo_of(lp, e.cfg.pe2_pm * 1000)
                        } else {
                            e.zone_lo0
                        },
                        lp - mul_div(lp.abs(), e.cfg.jd_pm, 100_000) as i64,
                    );
                    let fire = jl[ei].step(&hi_of, &jp, (lp, set, t), band);
                    // TK-814 (`jv`, `jn`): the breakout is not «in good shape» — no line signal, the line died; `pskip` by the result of the check — zone `e` works at the minute (the level as R2)
                    let fire = fire.filter(|_| line_form_ok(sym, e.cfg, jl[ei].hit, t));
                    if e.cfg.pl == 1 {
                        pskip[ei] = fire.is_some() || jl[ei].act.is_some();
                    }
                    if forbidden || fq_dead || t < START_MIN {
                        jl[ei].act = None;
                        continue;
                    }
                    let Some(thr) = fire else {
                        continue;
                    };
                    // stages 2–8 are the same as for a zone candidate (without the zone and without rejection counters)
                    let nv = i64::from(e.live[t - 1]);
                    let ok = e.coin_ok(sym, nv, (lv, seg), t)
                        && e.vx.is_none_or(|(v, cap)| {
                            let x = i64::from(v[t - 1]);
                            x >= 0 && x <= cap
                        })
                        && e.hour
                            .is_none_or(|(hr, hw)| (t % 1440 + 1440 - hr) % 1440 < hw)
                        && sym.pq[t] - sym.pq[t - 60] >= e.cfg.t1h_u
                        && (e.cfg.t24_u == 0 || sym.pq[t] - sym.pq[t - 1440] >= e.cfg.t24_u)
                        && (if e.cfg.fw_min > 0 {
                            fw_free
                                || diag.fw(fw_reject(
                                    sym,
                                    e.cfg,
                                    (set, lv.ext_at(seg)),
                                    s,
                                    lp,
                                    touched_at(e.cfg, last_touch, t),
                                    t,
                                ))
                        } else {
                            fresh_ok(sym, e.cfg, lv, s, lp, t)
                        })
                        && (!fq_on || fq_run >= cfg.fq_min)
                        && (e.cfg.ra_pm == 0
                            || lv.src != 0
                            || approach_pm(sym, s, t, e.cfg.ra_w).is_none_or(|a| a < e.cfg.ra_pm))
                        && weak_ok(sym, e, casc.get(ei), (s, lp, t), diag);
                    if ok {
                        outs[e.k].push(Cand {
                            t: t as u32,
                            level: li as u32,
                            lp,
                            far: far.unwrap_or(lp),
                            lx: thr,
                            pc: 0,
                            pa: thr - jtol(lp),
                            sw: tag,
                        });
                    }
                }
            }
            if sym.o[t] == 0 {
                continue;
            }
            let lp = s * price;
            let (hi, lo) = if s > 0 {
                (sym.h[t], sym.l[t])
            } else {
                (-sym.l[t], -sym.h[t])
            };
            if t >= START_MIN && !forbidden && fun.as_deref().is_some_and(|f| f.inside(t)) {
                if !f_alive {
                    f_first = t;
                }
                f_alive = true;
            }
            // TK-832 (`swb`, PS-1136): the first minute of the life of the born level with frame high not below `E + pierce tolerance` — the minute of the breakout of `E`; one candidate, the trigger — the first trade
            // of the minute not short of the tolerance from `E` (phase 1 by trades); the rules of coin, turnover, hour and approach — as for a zone candidate, the freshness `fw` (the approach rule) is not read
            if swb_lv && !swb_done && t >= START_MIN && !forbidden {
                let thr = if bt {
                    lp + pierce_tol(sym.tick_at(t, true), lp)
                } else {
                    pk_thr
                };
                if hi >= thr {
                    swb_done = true;
                    for (ei, e) in em.iter().enumerate() {
                        let nv = i64::from(e.live[t - 1]);
                        if e.coin_ok(sym, nv, (lv, seg), t)
                            && e.vx.is_none_or(|(v, cap)| {
                                let x = i64::from(v[t - 1]);
                                x >= 0 && x <= cap
                            })
                            && e.hour
                                .is_none_or(|(hr, hw)| (t % 1440 + 1440 - hr) % 1440 < hw)
                            && sym.pq[t] - sym.pq[t - 60] >= e.cfg.t1h_u
                            && (e.cfg.t24_u == 0 || sym.pq[t] - sym.pq[t - 1440] >= e.cfg.t24_u)
                            && (!fq_on || fq_run >= cfg.fq_min)
                            && (e.cfg.ra_pm == 0
                                || approach_pm(sym, s, t, e.cfg.ra_w)
                                    .is_none_or(|a| a < e.cfg.ra_pm))
                            && weak_ok(sym, e, casc.get(ei), (s, lp, t), diag)
                        {
                            outs[e.k].push(Cand {
                                t: t as u32,
                                level: li as u32,
                                lp,
                                far: far.unwrap_or(lp),
                                lx: 0,
                                pc: 0,
                                pa: 0,
                                sw: tag,
                            });
                        }
                    }
                }
            }
            // TK-808 (`pl` 2, 3): threshold of the first lot by the consolidation chain (minutes < t); a valid threshold switches off the zone `e` of the job at the minute
            if p_on && !swb_lv {
                for (ei, e) in em.iter().enumerate() {
                    if e.cfg.pl < 2 {
                        continue;
                    }
                    let ch = pch[ei];
                    let (ok, thr) = if e.cfg.pl == 2 {
                        let e2d = lot2_dist(lp, e.cfg.pe2_pm);
                        let th = place::share_thr(&ch, lp, e.cfg.pf_pct, e.cfg.pn_min, e2d);
                        (th.is_some(), th.unwrap_or(i64::MAX))
                    } else {
                        // `pl = 3`: the threshold (POC) — in phase 2; the candidate — a minute that reached the top of the chain or zone `e` (fallback when POC is unfit)
                        (ch.ok(e.cfg.pn_min), ch.top.min(e.zone_lo0))
                    };
                    pskip[ei] = ok;
                    if !ok || t < START_MIN || forbidden || fq_dead || lo >= lp || hi < thr {
                        continue;
                    }
                    let touched = touched_at(e.cfg, last_touch, t);
                    let fq_ok = !fq_on || fq_run >= cfg.fq_min;
                    if pl_stages(sym, e, (lv, seg), (s, lp, t), touched, diag)
                        && fq_ok
                        && weak_ok(sym, e, casc.get(ei), (s, lp, t), diag)
                    {
                        outs[e.k].push(Cand {
                            t: t as u32,
                            level: li as u32,
                            lp,
                            far: far.unwrap_or(lp),
                            lx: if e.cfg.pl == 2 { thr } else { 0 },
                            pc: if e.cfg.pl == 3 {
                                ch.start as u32 + 1
                            } else {
                                0
                            },
                            pa: ch.top,
                            sw: tag,
                        });
                    }
                }
            }
            // a minute below the widest zone of the group gives a candidate to no job
            if !swb_lv
                && t >= START_MIN
                && !forbidden
                && (sw || !fq_dead)
                && lo < lp
                && hi >= zone_min
            {
                for (ei, e) in em.iter().enumerate() {
                    // TK-808 (`pl`): the job has a valid first-lot threshold (or `pz = 0`) — zone `e` does not work at the minute
                    if p_on && e.cfg.pl > 0 && (e.cfg.pz == 0 || pskip[ei]) {
                        continue;
                    }
                    // entry zone of the minute: constant or from the volatility of the closed minute bar `t−1` (`ev`); no value — no candidate
                    let zone_lo = match e.evol {
                        None => e.zone_lo0,
                        Some(v) => match e.cfg.zone_e8(i64::from(v[t - 1])) {
                            Some(dmax) => zone_lo_of(lp, dmax),
                            None => continue,
                        },
                    };
                    let nv = i64::from(e.live[t - 1]);
                    if hi >= zone_lo {
                        if let Some(f) = fun.as_deref_mut().filter(|f| f.inside(t)) {
                            // TK-749: stage of the minute and mask of failed rules (the same conditions as in the check below; without counters)
                            let touched = touched_at(e.cfg, last_touch, t);
                            let (st, mk) = gate_stage(sym, e, lv, seg, (s, t, lp, nv), touched);
                            f_best = f_best.max(st);
                            f.seen_mask(&mut f_seen, mk);
                            if f_zone.is_none() {
                                f_zone = Some((t, mk));
                                f_zv = zone_vals(
                                    sym,
                                    e,
                                    (lv, seg),
                                    (s, t, lp, nv),
                                    (last_touch, zone_lo),
                                );
                            }
                        }
                    }
                    if hi >= zone_lo
                        && e.coin_ok(sym, nv, (lv, seg), t)
                        && e.vx.is_none_or(|(v, cap)| {
                            let x = i64::from(v[t - 1]);
                            x >= 0 && x <= cap
                        })
                        && e.hour
                            .is_none_or(|(hr, hw)| (t % 1440 + 1440 - hr) % 1440 < hw)
                        && sym.pq[t] - sym.pq[t - 60] >= e.cfg.t1h_u
                        && (e.cfg.t24_u == 0 || sym.pq[t] - sym.pq[t - 1440] >= e.cfg.t24_u)
                    {
                        let fresh = if e.cfg.fw_min > 0 {
                            fw_free
                                || diag.fw(fw_reject(
                                    sym,
                                    e.cfg,
                                    (lv.fresh_at(seg), lv.ext_at(seg)),
                                    s,
                                    lp,
                                    match e.cfg.ft {
                                        0 => true,
                                        2 => last_touch.is_some(),
                                        _ => last_touch.is_some_and(|m| m + e.cfg.fr_k >= t),
                                    },
                                    t,
                                ))
                        } else {
                            fresh_ok(sym, e.cfg, lv, s, lp, t)
                        };
                        // TK-761: consolidation at the level (`fq`) and sharp approach (`ra`) — after the other rules
                        let fresh = fresh
                            && {
                                let fq_ok = !fq_on || sw || fq_run >= cfg.fq_min;
                                if !fq_ok {
                                    diag.fq_reject[0] += 1;
                                    q_rej = true;
                                }
                                fq_ok
                            }
                            && (e.cfg.ra_pm == 0 || lv.src != 0 || {
                                let ok = approach_pm(sym, s, t, e.cfg.ra_w)
                                    .is_none_or(|a| a < e.cfg.ra_pm);
                                if !ok {
                                    diag.fq_reject[1] += 1;
                                }
                                ok
                            })
                            && weak_ok(sym, e, casc.get(ei), (s, lp, t), diag);
                        if fresh {
                            q_cand = true;
                            outs[e.k].push(Cand {
                                t: t as u32,
                                level: li as u32,
                                lp,
                                far: far.unwrap_or(lp),
                                lx: 0,
                                pc: 0,
                                pa: 0,
                                sw: tag,
                            });
                            // TK-775 (`P42_SW`): switch values at the candidate minute
                            if sw {
                                swl.push(crate::breakout::switches::SwRec {
                                    level: li as u32,
                                    t: t as u32,
                                    wait: if lv.src != 0 {
                                        crate::breakout::switches::WAIT_SRC
                                    } else {
                                        t as i64 - lv.ext_at(seg) as i64
                                    },
                                    ra: crate::breakout::switches::ra_all(sym, s, t),
                                    fq: if lv.src != 0 { u16::MAX } else { fq_run as u16 },
                                    fq_dead,
                                });
                            }
                            // TK-754 (`P42_UNIVERSE`): record of a candidate minute with the quantized rule vector
                            if let Some(f) = fun.as_deref_mut().filter(|f| f.uni_in(t)) {
                                crate::breakout::universe::note(
                                    f,
                                    li as u32,
                                    t as u32,
                                    e.k,
                                    || {
                                        crate::breakout::universe::quant(
                                            crate::breakout::universe::grids(),
                                            sym,
                                            e.cfg,
                                            (lv, seg),
                                            (s, t, lp, nv),
                                            last_touch,
                                        )
                                    },
                                );
                            }
                        } else {
                            diag.fr_rejected += 1;
                        }
                    }
                }
            }
            // TK-749: «shadow» — the minutes of a killed (`forbidden`) level that would have passed the rules had there been no killer: the setup is killed by the only killer if the shadow would have given a candidate
            if t >= START_MIN
                && forbidden
                && lo < lp
                && hi >= zone_min
                && fun.as_deref().is_some_and(|f| f.inside(t))
            {
                for e in &em {
                    let zone_lo = match e.evol {
                        None => e.zone_lo0,
                        Some(v) => match e.cfg.zone_e8(i64::from(v[t - 1])) {
                            Some(dmax) => zone_lo_of(lp, dmax),
                            None => continue,
                        },
                    };
                    if hi >= zone_lo {
                        let touched = touched_at(e.cfg, last_touch, t);
                        let nv = i64::from(e.live[t - 1]);
                        let (st, mk) = gate_stage(sym, e, lv, seg, (s, t, lp, nv), touched);
                        f_sh_best = f_sh_best.max(st);
                        if let Some(f) = fun.as_deref() {
                            f.seen_mask(&mut f_sh_seen, mk);
                        }
                    }
                }
            }
            if fw_on && hi >= touch_band(lp, t) {
                last_touch = Some(t);
            }
            if p_on {
                let set = lv.fresh_at(seg);
                for (ei, e) in em.iter().enumerate() {
                    if e.cfg.pl >= 2 {
                        let lim = place::band_lim(lp, e.cfg.ph_pm);
                        pch[ei].push(sym, s, (lp, lim, set), t);
                    }
                }
            }
            if fq_on {
                if t >= START_MIN && !forbidden && !fq_dead {
                    q_alive = true;
                }
                let (lim, after_set) = (fq_lim(lp), t >= lv.fresh_at(seg));
                fq_run = if after_set && fq_in_band(sym, s, lp, lim, t) {
                    (fq_run + 1).min(fq_cap)
                } else {
                    0
                };
                if fq_run >= cfg.fq_min && !forbidden && !fq_dead {
                    q_cons = true;
                }
                if after_set && !fq_dead && lp - s * sym.c[t] > lim {
                    fq_dead = true;
                    q_drift_first = !forbidden;
                }
            }
            // TK-669 (`fg`): pullback by X NATR beyond the level at the minute after the suspension — the level returns to the signals from the next minute
            if let Some(ts) = susp {
                let nv = i64::from(natr[t - 1]);
                if t > ts
                    && nv >= 0
                    && lo <= lp - mul_div(lp.abs(), nv * cfg.fg_m, SCALE * 1000) as i64
                {
                    susp = None;
                    forbidden = false;
                    pk_dead = false;
                    pend = None;
                    fg[3] += 1;
                }
            }
            if let Some(tc) = pend {
                if t - tc > cfg.r_min {
                    pend = None;
                }
            }
            if hi > lp && pend.is_none() {
                pend = Some(t);
            }
            if cfg.ban && !swb_lv && pend.is_some() && s * sym.c[t] < back {
                if cfg.fg_m > 0 && susp.is_none() {
                    susp = Some(t);
                    fg[2] += 1;
                }
                if !forbidden {
                    if let Some(tr) = trace.as_mut().filter(|_| tag.case == 0) {
                        tr.push((li as u32, t as u32, "ban"));
                    }
                }
                forbidden = true;
            }
            // §13.11 (`pk`): a pierce of the version price by more than τ kills the level forever, from the next minute
            // TK-747 (`pp`, В-197): any minute pierce beyond the tolerance (1 price tick ≤ 0.05 %) — the same kill, threshold `lp + tolerance`
            let pk_cut = if bt && cfg.lv.pp {
                lp + pierce_tol(sym.tick_at(t, true), lp)
            } else {
                pk_thr
            };
            if (cfg.lv.pk || cfg.lv.pp) && !pk_dead && hi > pk_cut {
                pk_dead = true;
                if !forbidden {
                    if f_pp.is_none() && fun.as_deref().is_some_and(|f| f.inside(t)) {
                        f_pp = Some(t);
                    }
                    diag.pk_minute_killed += n_jobs;
                    // TK-832 (`sw`): the first killer of the level is a minute pierce; the return window is resolved after the pass of the level
                    if swm != 0 && tag.case == 0 && lv.src == 0 {
                        sw_pierce = Some((t, seg));
                    }
                    if let Some(tr) = trace.as_mut().filter(|_| tag.case == 0) {
                        tr.push((li as u32, t as u32, if cfg.lv.pp { "pp" } else { "pk" }));
                    }
                }
                if cfg.fg_m > 0 && susp.is_none() {
                    susp = Some(t);
                    fg[0] += 1;
                }
                forbidden = true;
            }
            // §13.13 (`pb`): a trade of the minute at the level or beyond it (high ≥ the version price) kills the level from the next minute
            if cfg.pb && !swb_lv && hi >= lp {
                if !forbidden {
                    diag.pb_killed += n_jobs;
                    if let Some(tr) = trace.as_mut().filter(|_| tag.case == 0) {
                        tr.push((li as u32, t as u32, "pb"));
                    }
                }
                if cfg.fg_m > 0 && susp.is_none() {
                    susp = Some(t);
                    fg[1] += 1;
                }
                forbidden = true;
            }
        }
        // TK-855 (`P42_WATCH`): the level is alive after the last data minute — the price version in effect then (a version set by an unfinished bar
        // of the level timeframe becomes fresh only after the data ends — not yet set), its zone edge and the close of that minute
        if let (Some(w), Some(lt)) = (watch.as_deref_mut(), last_t) {
            let (sv, dead) = watch_at.unwrap_or((
                seg,
                forbidden || pk_dead || fq_dead || susp.is_some() || swb_done,
            ));
            if tag.case == 0 && lv.born as usize <= lt && lt < end && lv.fresh_at(sv) <= lt && !dead
            {
                let pv = lv.segs[sv].1;
                w.push(Watch {
                    level: li as u32,
                    set: lv.fresh_at(sv) as u32,
                    px_e8: pv,
                    zone_e8: em[0].dmax0.map(|d| s * zone_lo_of(s * pv, d)),
                    close_e8: sym.c[lt],
                    last: lt as u32,
                });
            }
        }
        // TK-832 (`sw`): zakol — return within `swr` minutes, case (б) / (в) / (а), depth; the born level is traversed after the original ones
        if let Some((tp, sp)) = sw_pierce {
            swc[0] += 1;
            match sweep_scan(sym, lv, (sp, s, tp), cfg, natr, sw_piv.as_ref()) {
                SwOut::NoReturn => swc[1] += 1,
                SwOut::Mask => {
                    swc[2] += 1;
                    swc[6] += 1;
                }
                SwOut::Deep => {
                    swc[2] += 1;
                    swc[7] += 1;
                }
                SwOut::Late => {
                    swc[2] += 1;
                    swc[8] += 1;
                }
                SwOut::Spawn(b) => {
                    let (nl, tg) = *b;
                    swc[2] += 1;
                    swc[match tg.case {
                        1 => 3,
                        2 => 4,
                        _ => 5,
                    }] += 1;
                    spawned.push((li, nl, tg));
                }
            }
        }
        if fq_on && q_alive {
            let pierced = pk_dead || (lv.end != u32::MAX && matches!(lv.why, 2 | 3));
            let k = if q_cand {
                0
            } else if q_drift_first {
                3 + usize::from(!q_cons)
            } else if pierced {
                1 + usize::from(!q_cons)
            } else if q_rej {
                5
            } else {
                6
            };
            diag.fq_diag[k] += 1;
        }
        if let Some(f) = fun.as_deref_mut().filter(|_| f_alive) {
            let why = if lv.end != u32::MAX && f.inside(lv.end as usize) {
                lv.why
            } else {
                0
            };
            f.level_done(f_best, f_pp.is_some(), why);
            let ctx = (sym.name.as_str(), li, f_first, f_pp);
            f.rows.push(funnel::row(
                ctx,
                lv,
                (f_best, f_sh_best),
                (f_seen, f_sh_seen),
                f_zone.map(|z| (z.0, z.1, f_zv.as_str())),
            ));
        }
    }
    for e in &em {
        for (a, b) in fgc[e.k].iter_mut().zip(fg) {
            *a += b;
        }
    }
    if swm != 0 {
        // candidate minutes of the born levels — by the first job of the group (the level state is the same for the jobs of the group)
        swc[9] = outs[em[0].k].iter().filter(|c| c.sw.case != 0).count() as u64;
        for (a, b) in diag.sw.iter_mut().zip(swc) {
            *a += b;
        }
    }
    crate::breakout::switches::flush(&sym.name, swl);
}

/// TK-808 (`pl` 2, 3): stages 2–8 of the first-lot candidate — the same as for the line candidate `jw` (liveness, squeeze, cap, hour, turnover, freshness, approach);
/// `touched` — the touch for `fw`. The consolidation `fq` — with the caller.
fn pl_stages(
    sym: &Sym,
    e: &Emit,
    (lv, seg): (&Level, usize),
    (s, lp, t): (i64, i64, usize),
    touched: bool,
    diag: &mut Diag,
) -> bool {
    let nv = i64::from(e.live[t - 1]);
    e.coin_ok(sym, nv, (lv, seg), t)
        && e.vx.is_none_or(|(v, cap)| {
            let x = i64::from(v[t - 1]);
            x >= 0 && x <= cap
        })
        && e.hour
            .is_none_or(|(hr, hw)| (t % 1440 + 1440 - hr) % 1440 < hw)
        && sym.pq[t] - sym.pq[t - 60] >= e.cfg.t1h_u
        && (e.cfg.t24_u == 0 || sym.pq[t] - sym.pq[t - 1440] >= e.cfg.t24_u)
        && (if e.cfg.fw_min > 0 {
            lv.src != 0
                || diag.fw(fw_reject(
                    sym,
                    e.cfg,
                    (lv.fresh_at(seg), lv.ext_at(seg)),
                    s,
                    lp,
                    touched,
                    t,
                ))
        } else {
            fresh_ok(sym, e.cfg, lv, s, lp, t)
        })
        && (e.cfg.ra_pm == 0
            || lv.src != 0
            || approach_pm(sym, s, t, e.cfg.ra_w).is_none_or(|a| a < e.cfg.ra_pm))
}
