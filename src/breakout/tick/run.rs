//! Phase 2, portfolio: `run_tick` (`RunOpts`) — coin occupancy, places, entry orders and the ladder, the result `TickResult`.

use super::entry::{
    e1_decision, ek_decision, entry_at, entry_decision, first_take, lot2_decision, lot2_dist,
    lot2x_decision, old_entry, with_slip, xb_decision, zone_top, EntryDec, EntryRej, Lot2Dec,
    LotFill,
};
use super::maker::{lot2_decision_mk, mk_decision};
use super::plan::{exit_units, level_ctx, LevelCtx, TickOut};
use super::retest::{rre_find, RreFind};
use super::settle::{settle_tick, TickTrade};
use super::sigs::TSig;
use super::sim::{entry_stop_px, sim_fill_mem, simulate_tick, Cursor};
use super::src::TradeSrc;
use super::stuck::{self, SkCtx, SRE_WINDOW_MIN};
use super::ticksize::{tick_at, PxGcd};
use super::DAY_MS;
use crate::breakout::data::{ColSpec, Sym, COUNT_DAYS, MIN_MS};
use crate::breakout::orders::{
    OrdEv, EV_CANCEL, EV_FILL, EV_PLACE, OID_E1, OID_E2, OID_EL, OID_G, TY_COND, TY_LIMIT,
    TY_MARKET,
};
use crate::breakout::params::{ExitCfg, Params, PortCfg, U_XB};
use crate::breakout::trade::{frac, ExitKind, NOTIONAL_U};
use crate::breakout::{funnel, volstop, Side};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

/// TK-808 (`gk`): step `j` (2…K) of the first lot's ladder — limit (frame), size (micro-USD), stop (frame, = the stop of step 1), order outcome and lot.
/// TK-852 (`e1b`, `e1c`): the same container holds part `j` (2, 3) of the first lot split into parts — `taker`: a conditional market entry at the tape (like lot 2), `limit` — the
/// entry price (frame) of the part, or the condition price when it did not fill, `stop` — `None`: the stop from the part's own entry (as lot 2 with `s2` off).
#[derive(Debug, Clone)]
pub struct LadStep {
    pub j: u8,
    pub limit: i64,
    pub u: i64,
    pub stop: Option<i64>,
    pub taker: bool,
    pub end: crate::breakout::flot::StepEnd,
    pub out: Option<TickOut>,
}

/// TK-808 (`gk`): order log of the steps `g2…gK` — placement in `live` (entry + `lat`), fill or cancellation with a cause, then the step lot's orders
/// (the lot number in the log — `j + 1`: 0 — e1, 1 — e2).
fn ladder_orders(v: &mut Vec<OrdEv>, side: Side, live: i64, lad: &[LadStep]) {
    let s = side.s();
    for g in lad {
        let oid = OID_G + g.j;
        let lot = g.j + 1;
        let ty = if g.taker { TY_MARKET } else { TY_LIMIT };
        let mut p = OrdEv::new(
            live,
            EV_PLACE,
            oid,
            ty,
            s * g.limit,
            g.u,
            if g.taker {
                "first-lot part"
            } else {
                "ladder step"
            },
        );
        p.lot = lot;
        v.push(p);
        let mut e = match &g.out {
            Some(o) => OrdEv::new(o.entry_ms, EV_FILL, oid, ty, o.entry_px, g.u, g.end.why),
            None => OrdEv::new(g.end.ms, EV_CANCEL, oid, ty, s * g.limit, g.u, g.end.why),
        };
        e.lot = lot;
        v.push(e);
        if let Some(o) = &g.out {
            v.extend(o.ord.iter().map(|e| OrdEv { lot, ..*e }));
        }
    }
}

#[derive(Debug, Clone)]
pub struct TickResult {
    pub trades: Vec<TickTrade>,
    /// §13.16: signals rejected by the entry (coin, level, `sig_ms`, cause).
    pub entry_rej: Vec<(u16, u32, i64, EntryRej)>,
    pub daily: [f64; COUNT_DAYS],
    pub coinday: BTreeMap<(u16, usize), f64>,
    /// Rejections: level spent, coin busy, coin pause, common pause, cap P, no outcome.
    pub rej: [u64; 6],
    /// §13.19 (`e2`): lot 2 — entered at once (the price of lot 1 is already within d), entered later, cancelled (lot 1 closed / the price crossed the level), rejected (beyond the level / no tape).
    pub lot2: [u64; 4],
    /// §13.28 (`mk > 0`): orders of lot 1 — filled, not filled, cancelled by the level (the number of `notick` rejections is in `entry_rej`).
    pub mk: [u64; 3],
    /// TK-660 (`ek > 0`): E(k) orders — filled, cancelled after 60 min, cancelled by the level, entry rejected after the trigger (`stale` / `beyond`),
    /// not placed (threshold beyond the level, `noroom`).
    pub ek: [u64; 5],
    /// TK-669 (`xb > 0`): breakout orders — filled, cancelled after 60 min, entry rejected after the trigger (no tape of the side).
    pub xb: [u64; 3],
    /// TK-681 (`sm`): trades (by lot 1) — the stop from the level or `nx` was shifted by the lower clamp; the earlier clamp `вход − 1e-8` would have triggered.
    pub floor: [u64; 2],
    /// TK-679 (`pr`, `pw`): collection windows; windows with two or more candidates; windows where the first by `pr` turned out not to be the first in the earlier order;
    /// entries after the window; entry rejections after the window (level reached / no tape / beyond the level); signals reordered by `pr` within one ms.
    pub prio: [u64; 6],
    /// TK-749 (`P42_FUNNEL`): portfolio rejections by signal — (coin, level number, signal minute, cause 0…4 as in `rej`); empty without the funnel.
    pub rej_log: Vec<(u16, u32, u32, u8)>,
    /// TK-832 (`sw`): the fate of the signals of the re-breakout's born levels — portfolio rejections 0…4 as in `rej`, 5 — no outcome (entry rejected), 6 — trade.
    pub sw_rej: [u64; 7],
    /// TK-870 (`fu`): dropped candidates (by the feature filter) that passed the portfolio checks — the level used up (they would have been traded), the level left alive (no outcome: no entry).
    pub fu: [u64; 2],
    /// TK-870 (`rm`): lots whose maker return order was filled / given up (market exit) / replaced by another exit while it stood / still standing at the end of data / marketable on arrival (market exit).
    pub rtm: [u64; 5],
    /// TK-936 (`lq`): signals whose ladder filled no part (the orders held the slot until cancelled, no trade).
    pub lq_none: u64,
    /// TK-936 (`lq`): ladder setups planned without the deepest pivot (`TSig::deep` = 0: external entries, a sweep case) — the stop-entry falls back to the level; `lq_deep_unknown` in meta.json.
    pub lq_deep0: u64,
    /// TK-951 (`xe`): signals that passed the portfolio — no row of the cell / the order would arrive before the base entry / at or after the anchor's exit / no print to fill / entered.
    pub xe: [u64; 5],
    /// TK-951 (`xx`): traded setups with / without a row of the exit cell.
    pub xx: [u64; 2],
    /// TK-954 (`xk`): signals skipped by a row / traded without a row.
    pub xk: [u64; 2],
    /// TK-954 (`x2c`): lot-2 orders cancelled by a row / a row too late (lot 2 filled first, or no lot 2) / no row.
    pub x2c: [u64; 3],
    /// TK-968 (`xbe`): lots whose row was armed / lots whose first print after the arrival was at or beyond the entry price (dropped under `xbm = 1`) / traded setups without a row.
    pub xbe: [u64; 3],
    /// TK-953 (`x2`): lot-2 decisions of traded setups — no row / the order would arrive before lot 1's entry / at or after lot 1's exit / no print / the external fill was taken /
    /// a line signal (no add-on lot).
    pub x2: [u64; 6],
    /// TK-999 (`sre`, `srm = 0`): re-entry signals at the entry line — made / no fresh approach within 60 min (level reached, or no zone signal to copy) / rejected by the portfolio / no outcome (entry rejected) / entered.
    pub sre: [u64; 5],
    /// TK-1038 (`rre`): retest re-sell fills found (queued) / base setups with no break or no fill (or no tick) / fill found while the base position was still open / rejected by the portfolio at the fill /
    /// no outcome (units, entry) / entered.
    pub rre: [u64; 6],
}

impl TickResult {
    /// Empty result (mode `P42_SIGSX_ONLY`, §13.18: only signals and dumps, no portfolio and no trades).
    pub fn empty() -> TickResult {
        TickResult {
            trades: Vec::new(),
            entry_rej: Vec::new(),
            daily: [0.0; COUNT_DAYS],
            coinday: BTreeMap::new(),
            rej: [0; 6],
            lot2: [0; 4],
            mk: [0; 3],
            ek: [0; 5],
            xb: [0; 3],
            floor: [0; 2],
            prio: [0; 6],
            rej_log: Vec::new(),
            sw_rej: [0; 7],
            fu: [0; 2],
            rtm: [0; 5],
            lq_none: 0,
            lq_deep0: 0,
            xe: [0; 5],
            xx: [0; 2],
            xk: [0; 2],
            x2c: [0; 3],
            xbe: [0; 3],
            x2: [0; 6],
            sre: [0; 5],
            rre: [0; 6],
        }
    }
}

/// TK-679 (`pr`): the candidate's priority value by the closed minutes before signal minute `t` (larger — earlier): 1 — NATR(30) of minute `t−1`,
/// 2 — turnover over 15 minutes `t−15 … t−1`, 3 — over 60; 0 — no priority (the earlier order).
pub fn prio_val(sym: &Sym, t: usize, pr: u8) -> i64 {
    prio_val_u(sym, t, pr, None)
}

/// `prio_val` with the priority source `pr = 1` (TK-776 V3 `upr`; `None` — NATR30).
pub fn prio_val_u(sym: &Sym, t: usize, pr: u8, upr: Option<ColSpec>) -> i64 {
    match pr {
        1 => sym
            .col(upr.unwrap_or(ColSpec::Natr(30)))
            .map_or(-1, |v| i64::from(v[t - 1])),
        2 => sym.pq[t] - sym.pq[t - 15],
        3 => sym.pq[t] - sym.pq[t - 60],
        _ => 0,
    }
}

/// TK-679 (`pw`): entry of a candidate after the collection window — the decision at `t_dec` (the end of the window). A trade in `(сигнал, t_dec]` at the level or beyond it — the candidate is removed
/// (`Touched`); otherwise entry by the tape at `t_dec + lat` with the earlier checks (`stale`, `beyond`).
pub fn late_entry(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
    t_dec: i64,
) -> EntryDec {
    let mut cur = Cursor::new(src, &sym.name, usize::from(sig.day), sig.idx as usize + 1);
    while let Some((ms, px, _)) = cur.next_tick() {
        if ms > t_dec {
            break;
        }
        if side.s() * px >= sig.lp {
            return EntryDec::Reject(EntryRej::Touched);
        }
    }
    let t = t_dec + ex.lat_ms;
    zone_top(
        src,
        sym,
        side,
        sig,
        ex,
        t,
        entry_at(src, sym, side, (t / DAY_MS) as usize, t, sig.lp, ex),
    )
}

/// TK-773b: the decision of a conditional entry for the order log — (condition price, verdict, event moment, cause).
type L2Ord = (i64, Lot2Dec, i64, &'static str);

/// TK-743: orders of a trade — lot entries and lot exits from `TickOut::ord`. The entry of lot 1 is a market order (limit for the maker), placed at the signal moment, filled at the entry moment;
/// the second entry (`e2`) — a conditional order at the price `уровень − d`, placed at the entry moment of lot 1, filled / cancelled by the decision `lot2_decision`.
#[allow(clippy::too_many_arguments)]
fn entry_orders(
    sg: &TSig,
    ex: &ExitCfg,
    side: Side,
    tr: &TickOut,
    tr2: Option<&TickOut>,
    lots: (i64, i64),
    plan: (bool, i64),
    l2: Option<(i64, Lot2Dec, i64, &'static str)>,
    e1c: Option<(Option<&TickOut>, i64, L2Ord)>,
) -> Vec<OrdEv> {
    let s = side.s();
    let (maker, plan_px) = plan;
    let typ = if maker { TY_LIMIT } else { TY_MARKET };
    let note = if maker {
        "maker entry"
    } else if ex.tape_entry() {
        "ew proxy price"
    } else {
        "next side trade"
    };
    let mut v = Vec::with_capacity(tr.ord.len() + tr2.map_or(0, |t| t.ord.len()) + 8);
    let px0 = if plan_px != 0 { plan_px } else { tr.entry_px };
    // TK-773b: on a line signal lot 1 is the line lot (`el`)
    let (oid1, note) = if sg.lx != 0 && ex.pl == 0 {
        (OID_EL, "line lot: first trade past the line")
    } else if sg.lx != 0 {
        // TK-808 (`pl`): the first lot — the first trade beyond the place threshold
        (OID_E1, "first lot: first trade past the pl threshold")
    } else {
        (OID_E1, note)
    };
    v.push(OrdEv::new(sg.ms, EV_PLACE, oid1, typ, px0, lots.0, note));
    v.push(OrdEv::new(
        tr.entry_ms,
        EV_FILL,
        oid1,
        typ,
        tr.entry_px,
        lots.0,
        "",
    ));
    if let Some((trig, dec, ms, why)) = l2 {
        let mut p = OrdEv::new(
            tr.entry_ms,
            EV_PLACE,
            OID_E2,
            TY_COND,
            s * trig,
            lots.1,
            if ex.e2x_bp > 0 {
                "e2x stop beyond level + X"
            } else {
                "e2 at level - d"
            },
        );
        p.lot = 1;
        v.push(p);
        let mut e = match (dec, tr2) {
            (Lot2Dec::Fill { .. }, Some(t2)) => {
                let mut f = OrdEv::new(
                    t2.entry_ms,
                    EV_FILL,
                    OID_E2,
                    TY_COND,
                    t2.entry_px,
                    lots.1,
                    why,
                );
                f.aux = ms;
                f
            }
            _ => OrdEv::new(ms, EV_CANCEL, OID_E2, TY_COND, s * trig, lots.1, why),
        };
        e.lot = 1;
        v.push(e);
    }
    if let Some((t1, u3, (trig, dec, ms, why))) = e1c {
        // TK-773b: e1 — a conditional order at the edge of the entry zone, lot 2 of a line trade
        let mut p = OrdEv::new(
            tr.entry_ms,
            EV_PLACE,
            OID_E1,
            TY_COND,
            s * trig,
            u3,
            "e1 at zone top",
        );
        p.lot = 2;
        v.push(p);
        let mut e = match (dec, t1) {
            (Lot2Dec::Fill { .. }, Some(t1)) => {
                let mut f = OrdEv::new(t1.entry_ms, EV_FILL, OID_E1, TY_COND, t1.entry_px, u3, why);
                f.aux = ms;
                f
            }
            _ => OrdEv::new(ms, EV_CANCEL, OID_E1, TY_COND, s * trig, u3, why),
        };
        e.lot = 2;
        v.push(e);
    }
    v.extend(tr.ord.iter().copied());
    if let Some(t2) = tr2 {
        v.extend(t2.ord.iter().map(|e| OrdEv { lot: 1, ..*e }));
    }
    if let Some((Some(t1), _, _)) = e1c {
        v.extend(t1.ord.iter().map(|e| OrdEv { lot: 2, ..*e }));
    }
    v
}

struct Open {
    exit_ms: i64,
    sym: usize,
    key: u64,
    kind: ExitKind,
    /// TK-660 (`ek`): not a position but a live E(k) order cancelled without entry: it holds the coin and the place until `exit_ms`, does not affect pauses and stop series.
    hold: bool,
}

/// Entry path of a variant (TK-806, audit TK-762 D2): keys `mk` (§13.28, entry by a limit order: 1 — mk1, 2 — mk2), `ek` (TK-660, entry on E(k) confirmation, bp),
/// `xb` (TK-669, entry beyond the level, thousandths of NATR); all require `ew > 0` and are mutually incompatible. `RunOpts::default()` — the taker path at the signal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunOpts {
    pub mk: u8,
    pub ek: i64,
    pub xb: i64,
}

impl RunOpts {
    /// Entry path from the variant's keys.
    pub fn of(p: &Params) -> RunOpts {
        RunOpts {
            mk: p.mk,
            ek: p.ek,
            xb: p.xb,
        }
    }
}

/// Portfolio state of `run_tick` (TK-809, audit D11): busy coins, pauses, stop series, consumed levels, attempts, open positions.
struct Book {
    busy: Vec<bool>,
    cool_until: Vec<i64>,
    cpause_until: Vec<i64>,
    streak: Vec<usize>,
    gstops: VecDeque<i64>,
    gpause_until: i64,
    consumed: HashSet<u64>,
    /// TK-773 (`zn`), TK-999 (`sre`): attempts per level (key sym|level)
    attempts: HashMap<u64, u8>,
    /// TK-999 (`sre`): a level released after a stuck-position exit stays alive until this moment (ms); a later signal of it is rejected as «level consumed».
    sre_until: HashMap<u64, i64>,
    open: Vec<Open>,
}

fn min_ms(m: usize) -> i64 {
    m as i64 * MIN_MS
}

impl Book {
    fn new(ns: usize) -> Self {
        Book {
            busy: vec![false; ns],
            cool_until: vec![0i64; ns],
            cpause_until: vec![0i64; ns],
            streak: vec![0usize; ns],
            gstops: VecDeque::new(),
            gpause_until: 0i64,
            consumed: HashSet::new(),
            attempts: HashMap::new(),
            sre_until: HashMap::new(),
            open: Vec::new(),
        }
    }

    /// Positions with an exit no later than `t` are closed: the coin is free, cooldown, coin and common stop series (pauses `mm`, `ww`), level consumption.
    fn close_due(&mut self, t: i64, pc: &PortCfg) {
        while !self.open.is_empty() && self.open[0].exit_ms <= t {
            let o = self.open.remove(0);
            self.busy[o.sym] = false;
            if o.hold {
                continue;
            }
            self.cool_until[o.sym] = o.exit_ms + min_ms(pc.cool_min);
            // TK-999 (`sre`, `srm = 1`): the first attempt of a level left by the stuck-position rule releases the level for the engine's own later signals — ONE re-entry (within `SRE_WINDOW_MIN` of the
            // exit; the cooldown `c` after the exit stays, so the re-entry comes no earlier than `c` min later). With `srm = 0` the level stays spent: the re-entry is the signal at the entry line
            // (`stuck::reentry_sig`). Not a hard stop: the stop series and pauses are untouched.
            if o.kind == ExitKind::StuckBusy
                && pc.sre > 0
                && pc.srm == 1
                && self.attempts.get(&o.key) == Some(&1)
            {
                self.consumed.remove(&o.key);
                self.sre_until
                    .insert(o.key, o.exit_ms + min_ms(SRE_WINDOW_MIN));
            }
            if o.kind == ExitKind::HardStop {
                if pc.reentry == 1 {
                    self.consumed.insert(o.key);
                }
                // TK-773 (`zn`): a hard stop leaves the level alive while attempts ≤ zn
                if pc.zn > 0 && self.attempts.get(&o.key).is_some_and(|&a| a <= pc.zn) {
                    self.consumed.remove(&o.key);
                }
                self.streak[o.sym] += 1;
                if self.streak[o.sym] >= pc.m_stops {
                    self.cpause_until[o.sym] = o.exit_ms + min_ms(pc.mm_min);
                    self.streak[o.sym] = 0;
                }
                self.gstops.push_back(o.exit_ms);
                while let Some(&f) = self.gstops.front() {
                    if o.exit_ms >= f + min_ms(pc.w_min) {
                        self.gstops.pop_front();
                    } else {
                        break;
                    }
                }
                if self.gstops.len() >= pc.s_glob {
                    if pc.ww_min > 0 {
                        self.gpause_until = o.exit_ms + min_ms(pc.ww_min);
                    }
                    self.gstops.clear();
                }
            } else {
                self.streak[o.sym] = 0;
            }
        }
    }

    /// Portfolio rejection of a signal (number of the counter `TickResult::rej`): 0 — level consumed, 1 — coin busy (`busy`), 2 — cooldown / coin pause,
    /// 3 — common pause, 4 — no places.
    fn reject(&self, si: usize, key: u64, t: i64, pc: &PortCfg) -> Option<usize> {
        if self.consumed.contains(&key) {
            return Some(0);
        }
        // TK-999 (`sre`): the released level lives `SRE_WINDOW_MIN` after the exit
        if self.sre_until.get(&key).is_some_and(|&d| t > d) {
            return Some(0);
        }
        self.reject_coin(si, t, pc, true)
    }

    /// TK-999 (`sre`, `srm = 0`): the portfolio checks of a re-entry signal at the entry line — the level is its own (no «level spent»), the cooldown `c` after the stuck exit does not apply
    /// (the coin pause of a stop series, the common pause and the places do).
    fn reject_re(&self, si: usize, t: i64, pc: &PortCfg) -> Option<usize> {
        self.reject_coin(si, t, pc, false)
    }

    fn reject_coin(&self, si: usize, t: i64, pc: &PortCfg, cool: bool) -> Option<usize> {
        // §13.21 (`busy = 0`): a coin with an open position accepts signals of other levels
        if pc.busy && self.busy[si] {
            return Some(1);
        }
        if (cool && t < self.cool_until[si]) || t < self.cpause_until[si] {
            return Some(2);
        }
        if t < self.gpause_until {
            return Some(3);
        }
        if self.open.len() >= pc.p {
            return Some(4);
        }
        None
    }
}

/// Portfolio of a side by signal-trades (as `portfolio::run`; pauses — in ms); the entry path — `o`.
pub fn run_tick(
    syms: &[Sym],
    sigs: &[TSig],
    side: Side,
    ex: &ExitCfg,
    pc: &PortCfg,
    src: &dyn TradeSrc,
    o: RunOpts,
) -> TickResult {
    run_tick_skip(syms, sigs, side, (ex, pc), src, (o, None))
}

/// TK-870 (`fu`): `run_tick` with a set of dropped candidates `(sym, sig_ms)` that stay in the stream: a dropped candidate neither takes a place nor enters nor starts a pause, but one that passes the
/// portfolio checks and would have had an entry (the same checks as the trade: the units and the tape entry) uses up its level exactly as a traded one (`consumed`); the later candidates of that level are
/// rejected «level spent». `skip = None` — `run_tick`.
pub fn run_tick_skip(
    syms: &[Sym],
    sigs: &[TSig],
    side: Side,
    (ex, pc): (&ExitCfg, &PortCfg),
    src: &dyn TradeSrc,
    (o, skip): (RunOpts, Option<&HashSet<(u16, i64)>>),
) -> TickResult {
    let RunOpts { mk, ek, xb } = o;
    let ns = syms.len();
    let mut res = TickResult {
        trades: Vec::new(),
        entry_rej: Vec::new(),
        daily: [0.0; COUNT_DAYS],
        coinday: BTreeMap::new(),
        rej: [0; 6],
        lot2: [0; 4],
        mk: [0; 3],
        ek: [0; 5],
        xb: [0; 3],
        floor: [0; 2],
        prio: [0; 6],
        rej_log: Vec::new(),
        sw_rej: [0; 7],
        fu: [0; 2],
        rtm: [0; 5],
        lq_none: 0,
        lq_deep0: 0,
        xe: [0; 5],
        xx: [0; 2],
        xk: [0; 2],
        x2c: [0; 3],
        xbe: [0; 3],
        x2: [0; 6],
        sre: [0; 5],
        rre: [0; 6],
    };
    // TK-688 (`e1t`): entry with a single limit order — maker (fee, slippage 0, order counters), as with `mk`
    let maker = mk > 0 || ex.e1t != 0;
    let entry_slip = if maker { 0 } else { ex.slip_bps };
    let mut tick_cache: HashMap<(u16, usize), PxGcd> = HashMap::new();
    let mut book = Book::new(ns);
    // TK-679 (`pr`): signals with the same time — by priority, then the earlier order
    let by_prio;
    let sigs: &[TSig] = if pc.pr > 0 {
        let mut v = sigs.to_vec();
        v.sort_unstable_by_key(|s| {
            let pv = prio_val_u(&syms[s.sym as usize], s.t as usize, pc.pr, pc.upr);
            (s.ms, std::cmp::Reverse(pv), s.dist, s.sym, s.level)
        });
        res.prio[5] = v
            .iter()
            .zip(sigs)
            .filter(|(a, b)| (a.sym, a.level) != (b.sym, b.level))
            .count() as u64;
        by_prio = v;
        &by_prio
    } else {
        sigs
    };
    // TK-999 (`sre = 1`): the second attempt of a level runs without the stuck-position rule — the config prepared once
    let ex_nosk = (pc.sre == 1).then(|| ExitCfg {
        sk: 0,
        ..ex.clone()
    });
    // TK-679 (`pw`): collection window — signal numbers, the end of the open window, the decision moment of the window being processed
    let mut batch: Vec<u32> = Vec::new();
    let mut batch_end: Option<i64> = None;
    let mut flush: Option<i64> = None;
    let (mut next, mut bi) = (0usize, 0usize);
    // TK-999 (`sre`, `srm = 0`): the re-entry signals at the entry line, made when a stuck-position exit is booked (by time; a handful per run), and the one being processed
    // TK-1038 (`rre`): the same queue carries the retest re-sell signals (the second field — the fill price, frame; `i64::MIN` — a `sre` signal); the config of the retest lot is prepared once
    let mut pend: Vec<(TSig, i64)> = Vec::new();
    let mut re_sig: Option<TSig> = None;
    let rre_mode = ex.rre;
    let ex_rre = (rre_mode > 0).then(|| ex.rre_lot());
    loop {
        let mut is_re = false;
        let mut rre_px: Option<i64> = None;
        let (sg, t, late) = if let Some(tf) = flush {
            if bi == batch.len() {
                flush = None;
                batch.clear();
                continue;
            }
            bi += 1;
            (&sigs[batch[bi - 1] as usize], tf, true)
        } else if let Some(e) = batch_end.filter(|&e| next == sigs.len() || sigs[next].ms > e) {
            let old = |k: &u32| {
                let s = &sigs[*k as usize];
                (s.dist, s.sym, s.level)
            };
            let first_old = batch.iter().min_by_key(|&k| old(k)).copied();
            batch.sort_unstable_by_key(|k| {
                let s = &sigs[*k as usize];
                let pv = prio_val_u(&syms[s.sym as usize], s.t as usize, pc.pr, pc.upr);
                (std::cmp::Reverse(pv), old(k))
            });
            res.prio[1] += u64::from(batch.len() > 1);
            res.prio[2] += u64::from(first_old != batch.first().copied());
            batch_end = None;
            flush = Some(e);
            bi = 0;
            continue;
        } else if pend
            .first()
            .is_some_and(|p| next == sigs.len() || p.0.ms < sigs[next].ms)
        {
            is_re = true;
            let (r0, px) = pend.remove(0);
            rre_px = (px != i64::MIN).then_some(px);
            let r: &TSig = re_sig.insert(r0);
            (r, r.ms, false)
        } else if next < sigs.len() {
            next += 1;
            (&sigs[next - 1], sigs[next - 1].ms, false)
        } else {
            break;
        };
        book.close_due(t, pc);
        let si = sg.sym as usize;
        // TK-832 (`swc`, PS-1135): a born level has its own trade-count key (the top bit of the level number), a trade on the level that took the zakol (a stab through the level) does not occupy it
        let key =
            (u64::from(sg.sym) << 32) | u64::from(sg.level) | if sg.sw.own { 1 << 31 } else { 0 };
        // TK-999 (`sre = 1`): a level that already had an attempt (the released one) runs without the rule; `sre = 2` — with it once more
        let ex: &ExitCfg = match (&ex_rre, rre_px) {
            (Some(x), Some(_)) => x,
            _ => match &ex_nosk {
                Some(x) if book.attempts.contains_key(&key) => x,
                _ => ex,
            },
        };
        let is_rre = rre_px.is_some();
        let dropped = !is_re && skip.is_some_and(|s| s.contains(&(sg.sym, sg.ms)));
        let rejected = if is_re {
            book.reject_re(si, t, pc)
        } else {
            book.reject(si, key, t, pc)
        };
        if let Some(k) = rejected {
            if dropped {
                continue;
            }
            res.sre[2] += u64::from(is_re && !is_rre);
            res.rre[3] += u64::from(is_rre);
            res.rej[k] += 1;
            if sg.sw.case != 0 {
                res.sw_rej[k] += 1;
            }
            if funnel::on() {
                res.rej_log.push((sg.sym, sg.level, sg.t, k as u8));
            }
            continue;
        }
        if dropped {
            // TK-870 (`fu`): the dropped candidate would have been traded (units, entry) — its level is used up as by a trade; nothing else of the trade (place, coin, pauses, money)
            let sym = &syms[si];
            let would = exit_units(sym, ex, sg.t as usize).ok(ex, false)
                && !matches!(entry_decision(src, sym, side, sg, ex), EntryDec::Reject(_));
            if would {
                book.consumed.insert(key);
            }
            res.fu[usize::from(!would)] += 1;
            continue;
        }
        if pc.pw_ms > 0 && !late {
            // a window is running — the candidate goes into it; the last free place — the candidate opens the window
            if batch_end.is_some() {
                batch.push((next - 1) as u32);
                continue;
            }
            if book.open.len() + 1 >= pc.p {
                batch_end = Some(t + pc.pw_ms);
                batch.push((next - 1) as u32);
                res.prio[0] += 1;
                continue;
            }
        }
        let sym = &syms[si];
        // TK-776 V3: units of the exit mechanics (`u*`); `natr` — the exit unit (the `natr_e8` column of the trade)
        let units = exit_units(sym, ex, sg.t as usize);
        let natr = units.base;
        let mut dec = EntryDec::Next;
        let mut tr2: Option<TickOut> = None;
        let lc = level_ctx(sym, side, sg, ex);
        // TK-870 (`rm`): the distance «through the price» of the maker return exit — `rm` ticks of the coin (the tick of the trades before the signal); no tick — the market exit
        let lc = if ex.rm > 0 {
            LevelCtx {
                rm_tk: tick_at(src, &sym.name, sg.sym, sg.ms, &mut tick_cache)
                    .map_or(0, |tk| tk * i64::from(ex.rm)),
                ..lc
            }
        } else {
            lc
        };
        // TK-951 (`xx`): the external exit moment of the setup — for every lot of the position
        let lc = if ex.xx > 0 {
            LevelCtx {
                xd_ms: super::xe::at(ex.xx, &sym.name, sg.ms),
                ..lc
            }
        } else {
            lc
        };
        // TK-968 (`xbe`): the arrival moment of the row (`t_ms + lat`) — from it the stop of every lot open at that moment is no looser than its own entry price
        let lc = if ex.xbe > 0 {
            LevelCtx {
                xbe_ms: super::xe::at(ex.xbe, &sym.name, sg.ms).map(|t| t + ex.lat_ms),
                ..lc
            }
        } else {
            lc
        };
        // TK-832 (`swb`, PS-1136): the stop price of the born level (frame) — `swb = 1`: `min(H, N) − шаг` (phase 1, `SwTag::stop`), `swb = 2`: the R2 stop `s` from `E`; for all lots of the position
        let sw_stop = match sg.sw.brk {
            1 => Some(sg.sw.stop),
            2 => Some(sg.sw.e - frac(sg.sw.e.abs(), ex.s_pm, 100_000)),
            _ => None,
        };
        // TK-985 (`s1`): lot 1 stands at `s1` while lot 2 is pending — until the lot-2 fill (set at the fill), the whole life if lot 2 never fills
        let lc = if ex.s1_pm > 0 {
            LevelCtx {
                s1_end: Some(i64::MAX),
                ..lc
            }
        } else {
            lc
        };
        // TK-813 (`ps`): stop on idea cancellation — only for the first lot; lots 2, 3 and the ladder steps — the earlier stop
        let lc2 = LevelCtx {
            ps: 0,
            s1_end: None,
            ..lc
        };
        let split = ex.split();
        // TK-773b (`jw`): a line signal — three lots: the line `jw` %, the remainder — e1 and e2 by `w2`; a zone signal — the earlier two lots
        let line = sg.lx != 0 && ex.pl == 0;
        let (lot_n, lot2_n, lot3_n) = if line {
            let l = NOTIONAL_U * ex.jw_pct / 100;
            let b = (NOTIONAL_U - l) * ex.w2_pct / 100;
            (l, b, NOTIONAL_U - l - b)
        } else {
            // TK-813 (`jq`): for a line signal of the first lot (`pl = 1`) the second lot is `jq` % instead of `w2`
            let (a, b) = ex.lots_sig(NOTIONAL_U, sg.lx != 0);
            (a, b, 0)
        };
        // TK-808 (`gk`): the first lot's ladder — step 1 enters with the share `w₁/Σw` of the first lot's money, steps 2…K — by limit orders (`flot`)
        let g_sizes = if ex.gk > 0 {
            crate::breakout::flot::sizes(lot_n, ex.gk, ex.gp)
        } else if ex.e1b_pm > 0 {
            // TK-852 (`e1b`, `e1c`): the first lot in 2 or 3 equal parts (the remainder to the last part)
            crate::breakout::flot::sizes(lot_n, if ex.e1c_pm > 0 { 3 } else { 2 }, 1)
        } else {
            Vec::new()
        };
        let lot_n = g_sizes.first().copied().unwrap_or(lot_n);
        // TK-953 (`x2m = 3`): the add-on lot at the external time — `x2f` % of lot 1 (the slot of lot 3; a line signal keeps its e1 lot and gets no add-on)
        let addon = ex.x2 > 0 && ex.x2m == 3;
        let lot3_n = if addon && !line {
            lot_n * ex.x2f / 100
        } else {
            lot3_n
        };
        let mut lad: Vec<LadStep> = Vec::new();
        let mut tr3: Option<TickOut> = None;
        let mut l3_ord: Option<(i64, Lot2Dec, i64, &'static str)> = None;
        let mut ek_end: Option<i64> = None;
        let mut xb_end: Option<i64> = None;
        // TK-743: the decision on the second entry for the order log — (condition price, verdict, event moment, cause)
        let mut l2_ord: Option<(i64, Lot2Dec, i64, &'static str)> = None;
        let mut plan_px = 0i64;
        // TK-936 (`lq`): the ladder parts, the size of the first filled part (lot 1 of the trade) and the moment the last unfilled order released the slot
        let mut lq_rows: Vec<super::ladder::LqRow> = Vec::new();
        let mut lq_lot: Option<i64> = None;
        let mut lq_hold = 0i64;
        let tr = if units.ok(ex, xb > 0) {
            dec = if let Some(px) = rre_px {
                // TK-1038 (`rre`): the retest fill is known (maker limit or taker band entry), found when the base trade was booked
                EntryDec::Fill { ms: sg.ms, p0: px }
            } else if ex.e1t != 0 {
                let mut tick_of = |t: i64| tick_at(src, &sym.name, sg.sym, t, &mut tick_cache);
                e1_decision(src, sym, side, sg, ex, ex.e1t, &mut tick_of)
            } else if maker {
                let mut tick_of = |t: i64| tick_at(src, &sym.name, sg.sym, t, &mut tick_cache);
                mk_decision(src, sym, side, sg, ex, mk, &mut tick_of)
            } else if ek > 0 {
                let (d, end) = ek_decision(src, sym, side, sg, ex, ek);
                ek_end = end;
                d
            } else if xb > 0 {
                let (d, end) = xb_decision(src, sym, side, sg, ex, units.v[U_XB], xb);
                xb_end = end;
                d
            } else if late {
                let d = late_entry(src, sym, side, sg, ex, t);
                res.prio[if matches!(d, EntryDec::Fill { .. }) {
                    3
                } else {
                    4
                }] += 1;
                d
            } else {
                entry_decision(src, sym, side, sg, ex)
            };
            match dec {
                EntryDec::Next => simulate_tick(src, sym, side, sg, units, ex),
                // TK-1038 (`rre`): the retest lot — the whole stake, one lot with its own exits from its own fill; the maker line has no slippage
                EntryDec::Fill { ms, p0 } if is_rre => {
                    plan_px = side.s() * p0;
                    lq_lot = Some(NOTIONAL_U);
                    let slip = if rre_mode == 1 { 0 } else { ex.slip_bps };
                    Some(sim_fill_mem(
                        src, &sym.name, ms, p0, side, units, ex, lc, NOTIONAL_U, slip, sw_stop,
                    ))
                }
                // TK-954 (`xk`): a row of the skip cell — the bot does not trade the setup (no order, no slot)
                EntryDec::Fill { .. }
                    if ex.xk > 0 && super::xe::at(ex.xk, &sym.name, sg.ms).is_some() =>
                {
                    res.xk[0] += 1;
                    None
                }
                EntryDec::Fill { ms, p0 } if ex.xe > 0 => {
                    // TK-951 (`xe`): the external entry time — the base first lot at the signal is only the anchor (the setup lives until its exit); the whole stake enters
                    // at market at the row's moment + `lat` with its own exits from its own fill. No row — no trade (the bot watched, no order, no slot).
                    plan_px = side.s() * p0;
                    match super::xe::at(ex.xe, &sym.name, sg.ms) {
                        None => {
                            res.xe[0] += 1;
                            None
                        }
                        Some(t) => {
                            let t2 = t + ex.lat_ms;
                            // TK-1044 (`xea`): no anchor — the order is not gated by the base trade's exit and fills by the first print after the arrival (`xe::fill_next`)
                            let gated = ex.xea == 0
                                && t2
                                    >= sim_fill_mem(
                                        src, &sym.name, ms, p0, side, units, ex, lc, lot_n,
                                        entry_slip, sw_stop,
                                    )
                                    .exit_ms;
                            if t2 < ms {
                                res.xe[1] += 1;
                                None
                            } else if gated {
                                res.xe[2] += 1;
                                None
                            } else if let Some(q) =
                                super::xe::fill_by(src, &sym.name, side, t2, ex.xea > 0)
                            {
                                res.xe[4] += 1;
                                lq_lot = Some(NOTIONAL_U);
                                Some(sim_fill_mem(
                                    src, &sym.name, t2, q, side, units, ex, lc, NOTIONAL_U,
                                    entry_slip, sw_stop,
                                ))
                            } else {
                                res.xe[3] += 1;
                                None
                            }
                        }
                    }
                }
                EntryDec::Fill { ms, p0 } if ex.lq > 0 => {
                    // TK-936 (`lq`): the entry ladder — the base first lot at the signal is only the anchor (its exit cancels the orders); the parts enter by their own rules
                    plan_px = side.s() * p0;
                    let anchor = sim_fill_mem(
                        src, &sym.name, ms, p0, side, units, ex, lc, lot_n, entry_slip, sw_stop,
                    );
                    let (parts, np) = super::ladder::plan(sg, ex, NOTIONAL_U);
                    if sg.deep == 0 {
                        res.lq_deep0 += 1;
                    }
                    let decs = super::ladder::decide(
                        src,
                        sym,
                        side,
                        sg,
                        ex,
                        (ms, p0),
                        anchor.exit_ms,
                        &parts[..np],
                    );
                    let mut first: Option<(usize, TickOut)> = None;
                    for (k, (pt, d)) in parts[..np].iter().zip(decs).enumerate() {
                        let Some(d) = d else {
                            continue;
                        };
                        let out = match d {
                            super::ladder::PartDec::Fill { ms: m, p0: q, .. } => {
                                Some(sim_fill_mem(
                                    src, &sym.name, m, q, side, units, ex, lc2, pt.u, entry_slip,
                                    sw_stop,
                                ))
                            }
                            _ => {
                                lq_hold = lq_hold.max(d.end_ms());
                                None
                            }
                        };
                        let net = out.as_ref().map_or(0.0, |o| {
                            let st = settle_tick(sym, side, o, pt.u, !maker);
                            st.gross - st.fees + st.funding
                        });
                        lq_rows.push(super::ladder::LqRow {
                            part: *pt,
                            dec: d,
                            entry_ms: out.as_ref().map_or(0, |o| o.entry_ms),
                            entry_px: out.as_ref().map_or(0, |o| o.entry_px),
                            exit_ms: out.as_ref().map_or(0, |o| o.exit_ms),
                            exit: out.as_ref().map(|o| o.kind),
                            takes: out.as_ref().map_or(0, |o| o.takes),
                            net,
                        });
                        let Some(o) = out else {
                            continue;
                        };
                        let earlier = !matches!(&first, Some((_, f)) if o.entry_ms >= f.entry_ms);
                        let (k2, o2) = if earlier {
                            match first.replace((k, o)) {
                                Some(x) => x,
                                None => continue,
                            }
                        } else {
                            (k, o)
                        };
                        let p2 = parts[k2];
                        lad.push(LadStep {
                            j: p2.j,
                            limit: o2.entry_px,
                            u: p2.u,
                            stop: sw_stop,
                            taker: true,
                            end: crate::breakout::flot::StepEnd {
                                ms: o2.entry_ms,
                                filled: true,
                                why: "TK-936 ladder part",
                            },
                            out: Some(o2),
                        });
                    }
                    lad.sort_by_key(|g| g.j);
                    match first {
                        Some((k, o)) => {
                            lq_lot = Some(parts[k].u);
                            Some(o)
                        }
                        None => {
                            // no part filled: the orders held the coin and the slot until cancelled; the level is used up as by the base entry
                            if pc.reentry == 0 {
                                book.consumed.insert(key);
                            }
                            book.busy[si] = true;
                            book.open.push(Open {
                                exit_ms: lq_hold.max(anchor.exit_ms),
                                sym: si,
                                key,
                                kind: ExitKind::Forced,
                                hold: true,
                            });
                            book.open.sort_by_key(|o| o.exit_ms);
                            res.lq_none += 1;
                            None
                        }
                    }
                }
                EntryDec::Fill { ms, p0 } => {
                    plan_px = side.s() * p0;
                    // TK-999 (`sk`): the lots that follow lot 1 (lot 2, lot 3, steps) decide with lot 1's fill second and entry price
                    let lc2 = if ex.sk > 0 {
                        LevelCtx {
                            sk: SkCtx {
                                follow: Some((ms, p0 + frac(p0.abs(), entry_slip, 10_000))),
                                ..lc2.sk
                            },
                            ..lc2
                        }
                    } else {
                        lc2
                    };
                    if ex.xk > 0 {
                        res.xk[1] += 1;
                    }
                    let mut t1 = sim_fill_mem(
                        src, &sym.name, ms, p0, side, units, ex, lc, lot_n, entry_slip, sw_stop,
                    );
                    if maker {
                        res.mk[0] += 1;
                    }
                    if ek_end.is_some() {
                        res.ek[0] += 1;
                    }
                    if xb_end.is_some() {
                        res.xb[0] += 1;
                    }
                    if split {
                        // TK-677 (`e2t`): the distance of the second entry — N ticks; the tick — by the trades strictly before the entry of lot 1 (no tick — lot 2 rejected)
                        let d2 = if ex.e2t > 0 {
                            tick_at(src, &sym.name, sg.sym, ms, &mut tick_cache)
                                .map(|tk| ex.e2t * tk)
                        } else {
                            Some(lot2_dist(sg.lp, ex.e2_pm))
                        };
                        let l2 = match d2 {
                            None => Lot2Dec::Reject,
                            Some(d2) if maker => {
                                let mut tick_of =
                                    |t: i64| tick_at(src, &sym.name, sg.sym, t, &mut tick_cache);
                                lot2_decision_mk(
                                    src,
                                    sym,
                                    side,
                                    sg,
                                    ex,
                                    (ms, p0),
                                    t1.exit_ms,
                                    mk,
                                    &mut tick_of,
                                    d2,
                                )
                            }
                            Some(_) if ex.e2x_bp > 0 => {
                                // TK-815 (`e2x`): the second lot — a stop order at `L + X` beyond the level (X — bps of the level price; 1 bp = 10 thousandths of a percent)
                                let dx = lot2_dist(sg.lp, ex.e2x_bp * 10);
                                let (l, m, why) = lot2x_decision(
                                    src,
                                    sym,
                                    side,
                                    sg,
                                    ex,
                                    (ms, p0),
                                    t1.exit_ms,
                                    dx,
                                );
                                l2_ord = Some((sg.lp + dx, l, m, why));
                                l
                            }
                            Some(d2) => {
                                let (l, m, why) =
                                    lot2_decision(src, sym, side, sg, ex, (ms, p0), t1.exit_ms, d2);
                                l2_ord = Some((sg.lp - d2, l, m, why));
                                l
                            }
                        };
                        // TK-954 (`x2c`): a row cancels the lot-2 order when the cancel arrives not later than the fill
                        let l2 = if ex.x2c > 0 {
                            match (l2, super::xe::at(ex.x2c, &sym.name, sg.ms)) {
                                (Lot2Dec::Fill { ms: m2, .. }, Some(t)) if t + ex.lat_ms <= m2 => {
                                    res.x2c[0] += 1;
                                    Lot2Dec::Cancel
                                }
                                (l, Some(_)) => {
                                    res.x2c[1] += 1;
                                    l
                                }
                                (l, None) => {
                                    res.x2c[2] += 1;
                                    l
                                }
                            }
                        } else {
                            l2
                        };
                        // TK-953 (`x2`): the external moment of lot 2 / the add-on lot — the order arrives at the row's `t + lat` while lot 1 is open, its fill by `x2q`
                        let mut x_add: Option<(i64, i64)> = None;
                        let l2 = if ex.x2 > 0 {
                            let row = super::xe::at(ex.x2, &sym.name, sg.ms);
                            let xf = match row.map(|t| t + ex.lat_ms) {
                                None => {
                                    res.x2[0] += 1;
                                    None
                                }
                                Some(t2) if t2 < ms => {
                                    res.x2[1] += 1;
                                    None
                                }
                                Some(t2) if t2 >= t1.exit_ms => {
                                    res.x2[2] += 1;
                                    None
                                }
                                Some(t2) => {
                                    let q = if ex.x2q == 0 {
                                        super::xe::fill_next(src, &sym.name, side, t2)
                                    } else {
                                        super::xe::fill(src, &sym.name, side, t2)
                                    };
                                    if q.is_none() {
                                        res.x2[3] += 1;
                                    }
                                    q.map(|q| (t2, q))
                                }
                            };
                            let ext = |(m, q): (i64, i64)| Lot2Dec::Fill {
                                ms: m,
                                p0: q,
                                immediate: false,
                            };
                            let l2x = match ex.x2m {
                                // only at the row: no row / no fill — no lot 2 (the e2 limit is not placed)
                                0 => xf.map_or(Lot2Dec::Cancel, ext),
                                // the row replaces the limit; no row — the limit as before (look-ahead: «no row» is known later)
                                1 if row.is_some() => xf.map_or(Lot2Dec::Cancel, ext),
                                1 => l2,
                                // the first of the limit and the row
                                2 => match (l2, xf) {
                                    (Lot2Dec::Fill { ms: m2, .. }, Some((m, _))) if m2 <= m => l2,
                                    (_, Some(f)) => ext(f),
                                    (l, None) => l,
                                },
                                // add-on: lots 1, 2 as before, the extra lot at the row
                                _ => {
                                    x_add = xf;
                                    l2
                                }
                            };
                            if l2x != l2 {
                                l2_ord = None;
                            }
                            if (matches!(l2x, Lot2Dec::Fill { .. }) && l2x != l2) || x_add.is_some()
                            {
                                res.x2[4] += 1;
                            }
                            l2x
                        } else {
                            l2
                        };
                        // TK-677 (`s2`): the common stop of the position — lot 2 inherits the hard-stop price of lot 1
                        let stop2 = sw_stop.or_else(|| {
                            ex.s2
                                .then(|| entry_stop_px(p0, side, units, ex, Some(lc), entry_slip))
                        });
                        // TK-800 (`rd`, D1): lot fills (entry, price, size, stop) — for recomputation with the take of another lot
                        let mut fills: [Option<LotFill>; 3] =
                            [Some((ms, p0, lot_n, sw_stop)), None, None];
                        // TK-893 (`l2s`): the moment lot 2 filled — from it both lots stand at the tighter stop
                        let mut l2s_m: Option<i64> = None;
                        match l2 {
                            Lot2Dec::Fill {
                                ms: m2,
                                p0: q0,
                                immediate,
                            } => {
                                res.lot2[usize::from(!immediate)] += 1;
                                fills[1] = Some((m2, q0, lot2_n, stop2));
                                if ex.s1_pm > 0 {
                                    // TK-985 (`s1`): lot 1 again with `s1` only until `m2` (it was open at `m2` under `s1`, so its moves before `m2` and the lot-2 decision are unchanged)
                                    t1 = sim_fill_mem(
                                        src,
                                        &sym.name,
                                        ms,
                                        p0,
                                        side,
                                        units,
                                        ex,
                                        LevelCtx {
                                            s1_end: Some(m2),
                                            ..lc
                                        },
                                        lot_n,
                                        entry_slip,
                                        sw_stop,
                                    );
                                }
                                if ex.l2s_pm > 0 {
                                    // lot 1 is simulated again with the stop from `m2` (its moves before `m2` and the decision on lot 2 are unchanged)
                                    l2s_m = Some(m2);
                                    t1 = sim_fill_mem(
                                        src,
                                        &sym.name,
                                        ms,
                                        p0,
                                        side,
                                        units,
                                        ex,
                                        LevelCtx {
                                            l2s_ms: l2s_m,
                                            ..lc
                                        },
                                        lot_n,
                                        entry_slip,
                                        sw_stop,
                                    );
                                }
                                tr2 = Some(sim_fill_mem(
                                    src,
                                    &sym.name,
                                    m2,
                                    q0,
                                    side,
                                    units,
                                    ex,
                                    LevelCtx {
                                        l2s_ms: l2s_m,
                                        lot2: true,
                                        ..lc2
                                    },
                                    lot2_n,
                                    entry_slip,
                                    stop2,
                                ));
                            }
                            Lot2Dec::Cancel => res.lot2[2] += 1,
                            Lot2Dec::Reject => res.lot2[3] += 1,
                        }
                        // TK-953 (`x2m = 3`): the add-on lot — its own exits from its own fill (the stop as lot 2), the money of lot 3
                        if let Some((m3, q3)) = x_add {
                            if line {
                                res.x2[5] += 1;
                            } else {
                                fills[2] = Some((m3, q3, lot3_n, stop2));
                                tr3 = Some(sim_fill_mem(
                                    src, &sym.name, m3, q3, side, units, ex, lc2, lot3_n,
                                    entry_slip, stop2,
                                ));
                            }
                        }
                        if line {
                            // TK-773b: e1 — a conditional entry at the zone edge (`e` of the signal), cancelled like e2
                            let d1 = lot2_dist(sg.lp, ex.je_pm);
                            let (l3, m3, why3) =
                                lot2_decision(src, sym, side, sg, ex, (ms, p0), t1.exit_ms, d1);
                            l3_ord = Some((sg.lp - d1, l3, m3, why3));
                            if let Lot2Dec::Fill { ms: m3, p0: q3, .. } = l3 {
                                fills[2] = Some((m3, q3, lot3_n, stop2));
                                tr3 = Some(sim_fill_mem(
                                    src, &sym.name, m3, q3, side, units, ex, lc2, lot3_n,
                                    entry_slip, stop2,
                                ));
                            }
                        }
                        if ex.gk > 0 {
                            // TK-808 (`gk`): steps 2…K — limit orders with `вход + lat`, the stop — the price of the stop of step 1
                            let stop1 = entry_stop_px(p0, side, units, ex, Some(lc), entry_slip);
                            let tick = tick_at(src, &sym.name, sg.sym, ms, &mut tick_cache);
                            let lims = crate::breakout::flot::limits(p0, ex, tick);
                            let mut until = (t1.exit_ms, "step 1 closed");
                            for ft in [first_take(Some(&t1)), first_take(tr2.as_ref())]
                                .into_iter()
                                .flatten()
                            {
                                if ft < until.0 {
                                    until = (ft, "first take of the position");
                                }
                            }
                            let day = (ms.max(0) / DAY_MS) as usize;
                            let base = day as i64 * DAY_MS;
                            let idx = src.day(&sym.name, day).map_or(0, |v| {
                                v.partition_point(|x| base + i64::from(x.off()) <= ms)
                            });
                            let mut cur = Cursor::new(src, &sym.name, day, idx);
                            let mut outs: Vec<Option<TickOut>> = vec![None; lims.len()];
                            let ends = crate::breakout::flot::scan(
                                &mut || cur.next_tick(),
                                side.s(),
                                sg.lp,
                                ms + ex.lat_ms,
                                &lims,
                                until,
                                &mut |k, fm| {
                                    let o = sim_fill_mem(
                                        src,
                                        &sym.name,
                                        fm,
                                        lims[k],
                                        side,
                                        units,
                                        ex,
                                        lc2,
                                        g_sizes[k + 1],
                                        0,
                                        Some(stop1),
                                    );
                                    let ft = first_take(Some(&o));
                                    outs[k] = Some(o);
                                    ft
                                },
                            );
                            for (k, (end, out)) in ends.into_iter().zip(outs).enumerate() {
                                lad.push(LadStep {
                                    j: (k + 2) as u8,
                                    limit: lims[k],
                                    u: g_sizes[k + 1],
                                    stop: Some(stop1),
                                    taker: false,
                                    end,
                                    out,
                                });
                            }
                        }
                        // TK-852 (`e1b`, `e1c`): parts 2, 3 of the first lot — conditional market entries at the distances `e1b`, `e1c` from the level (the rule of lot 2: `lot2_decision`,
                        // cancelled when part 1 closed first or the price reached the level before the distance), the stop — as lot 2 (`stop2`)
                        if ex.e1b_pm > 0 {
                            for (k, d_pm) in [ex.e1b_pm, ex.e1c_pm]
                                .into_iter()
                                .filter(|&d| d > 0)
                                .enumerate()
                            {
                                let dist = lot2_dist(sg.lp, d_pm);
                                let (l, m, why) = lot2_decision(
                                    src,
                                    sym,
                                    side,
                                    sg,
                                    ex,
                                    (ms, p0),
                                    t1.exit_ms,
                                    dist,
                                );
                                let u = g_sizes[k + 1];
                                let (limit, out) = match l {
                                    Lot2Dec::Fill { ms: m3, p0: q3, .. } => (
                                        q3,
                                        Some(sim_fill_mem(
                                            src, &sym.name, m3, q3, side, units, ex, lc2, u,
                                            entry_slip, stop2,
                                        )),
                                    ),
                                    _ => (sg.lp - dist, None),
                                };
                                lad.push(LadStep {
                                    j: (k + 2) as u8,
                                    limit,
                                    u,
                                    stop: stop2,
                                    taker: true,
                                    end: crate::breakout::flot::StepEnd {
                                        ms: m,
                                        filled: out.is_some(),
                                        why,
                                    },
                                    out,
                                });
                            }
                        }
                        // TK-800 (`rd`, D1): return to the level after the take of any lot of the position — the lot is recomputed with the time of the first take of the other lots, until
                        // the times stop changing. The decisions on lots 2, 3 (by the exit of lot 1) are not recomputed: the lot's move changes only after the take of another
                        // lot, and that one is filled after its own fill.
                        if ex.rt_d1 && ex.rt_k {
                            // TK-808: ladder steps 2…K — lots 3… (maker, no entry slippage)
                            let nl = 3 + lad.len();
                            let mut ext: Vec<Option<i64>> = vec![None; nl];
                            for _ in 0..4 {
                                let mut ft = vec![
                                    first_take(Some(&t1)),
                                    first_take(tr2.as_ref()),
                                    first_take(tr3.as_ref()),
                                ];
                                ft.extend(lad.iter().map(|g| first_take(g.out.as_ref())));
                                let mut changed = false;
                                for i in 0..nl {
                                    let (fl, slip) = match i {
                                        0..=2 => (fills[i], entry_slip),
                                        _ => {
                                            let g = &lad[i - 3];
                                            let f = g
                                                .out
                                                .as_ref()
                                                .map(|o| (o.entry_ms, g.limit, g.u, g.stop));
                                            (f, if g.taker { entry_slip } else { 0 })
                                        }
                                    };
                                    let Some((m, q, n, sp)) = fl else {
                                        continue;
                                    };
                                    let x = (0..nl).filter(|&j| j != i).filter_map(|j| ft[j]).min();
                                    if x == ext[i] {
                                        continue;
                                    }
                                    ext[i] = x;
                                    changed = true;
                                    // TK-985: s1 is forbidden with rd (validation); if that is ever lifted, lot 1 here needs s1_end = m2.
                                    let lci = LevelCtx {
                                        tk_ext: x,
                                        l2s_ms: l2s_m,
                                        lot2: i == 1,
                                        ..if i == 0 { lc } else { lc2 }
                                    };
                                    let o = sim_fill_mem(
                                        src, &sym.name, m, q, side, units, ex, lci, n, slip, sp,
                                    );
                                    match i {
                                        0 => t1 = o,
                                        1 => tr2 = Some(o),
                                        2 => tr3 = Some(o),
                                        _ => lad[i - 3].out = Some(o),
                                    }
                                }
                                if !changed {
                                    break;
                                }
                            }
                        }
                        if maker && ex.keep_orders {
                            // maker orders (`mk`, `e1t`) in the log — without details: the condition and the cause are not reconstructed
                            l2_ord = Some((
                                sg.lp - d2.unwrap_or(0),
                                l2,
                                t1.exit_ms,
                                "maker lot 2: untraced",
                            ));
                        }
                    }
                    Some(t1)
                }
                EntryDec::Reject(why) => {
                    if maker {
                        match why {
                            EntryRej::Unfilled => res.mk[1] += 1,
                            EntryRej::Touched => res.mk[2] += 1,
                            _ => {}
                        }
                    }
                    if why == EntryRej::NoRoom {
                        res.ek[4] += 1;
                    }
                    if xb_end.is_some() {
                        res.xb[usize::from(why != EntryRej::Unfilled) + 1] += 1;
                    }
                    if let Some(end) = ek_end.or(xb_end) {
                        // TK-660 / TK-669: a live E(k) / breakout order held the coin and the place in the portfolio until cancelled
                        if ek_end.is_some() {
                            res.ek[match why {
                                EntryRej::Unfilled => 1,
                                EntryRej::Touched => 2,
                                _ => 3,
                            }] += 1;
                        }
                        book.busy[si] = true;
                        book.open.push(Open {
                            exit_ms: end,
                            sym: si,
                            key,
                            kind: ExitKind::Forced,
                            hold: true,
                        });
                        book.open.sort_by_key(|o| o.exit_ms);
                    }
                    res.entry_rej.push((sg.sym, sg.level, sg.ms, why));
                    None
                }
            }
        } else {
            None
        };
        let Some(tr) = tr else {
            res.sre[3] += u64::from(is_re && !is_rre);
            res.rre[4] += u64::from(is_rre);
            res.rej[5] += 1;
            if sg.sw.case != 0 {
                res.sw_rej[5] += 1;
            }
            continue;
        };
        // TK-1038 (`rre`): the maker line — a limit fill (maker fee at entry); the taker line pays the taker fee whatever the base entry is
        let maker = if is_rre { rre_mode == 1 } else { maker };
        res.rre[5] += u64::from(is_rre);
        if ex.xx > 0 {
            res.xx[usize::from(lc.xd_ms.is_none())] += 1;
        }
        if ex.xbe > 0 && lc.xbe_ms.is_none() {
            res.xbe[2] += 1;
        }
        res.floor[0] += u64::from(tr.floor[0]);
        res.floor[1] += u64::from(tr.floor[1]);
        if pc.reentry == 0 {
            book.consumed.insert(key);
        }
        let att = if is_rre {
            2
        } else if pc.zn > 0 || pc.sre > 0 {
            let a = book.attempts.entry(key).or_insert(0);
            *a += 1;
            *a
        } else {
            1
        };
        book.busy[si] = true;
        // §13.19: a two-lot position — the exit of the last lot; «stop» if at least one lot was closed by a stop
        let (exit_all, kind_all) = match &tr2 {
            Some(t2) => (
                tr.exit_ms.max(t2.exit_ms),
                if tr.kind == ExitKind::HardStop || t2.kind == ExitKind::HardStop {
                    ExitKind::HardStop
                } else if t2.exit_ms > tr.exit_ms {
                    t2.kind
                } else {
                    tr.kind
                },
            ),
            None => (tr.exit_ms, tr.kind),
        };
        // TK-773b: the third lot (e1 of a line trade) — the same rule
        let (exit_all, kind_all) = match &tr3 {
            Some(t3) => (
                exit_all.max(t3.exit_ms),
                if kind_all == ExitKind::HardStop || t3.kind == ExitKind::HardStop {
                    ExitKind::HardStop
                } else if t3.exit_ms > exit_all {
                    t3.kind
                } else {
                    kind_all
                },
            ),
            None => (exit_all, kind_all),
        };
        // TK-808 (`gk`): filled ladder steps — the same rule
        let (exit_all, kind_all) =
            lad.iter()
                .filter_map(|g| g.out.as_ref())
                .fold((exit_all, kind_all), |(e, k), t| {
                    (
                        e.max(t.exit_ms),
                        if k == ExitKind::HardStop || t.kind == ExitKind::HardStop {
                            ExitKind::HardStop
                        } else if t.exit_ms > e {
                            t.kind
                        } else {
                            k
                        },
                    )
                });
        book.open.push(Open {
            exit_ms: exit_all.max(lq_hold),
            sym: si,
            key,
            kind: kind_all,
            hold: false,
        });
        book.open.sort_by_key(|o| o.exit_ms);
        // TK-999 (`sre`, `srm = 0`): a first attempt left by the stuck-position rule — the re-entry signal at the entry line (the tape after the exit is immutable, so it is made now)
        res.sre[4] += u64::from(is_re && !is_rre);
        if pc.sre > 0 && pc.srm == 0 && att == 1 && kind_all == ExitKind::StuckBusy {
            match stuck::reentry_sig(src, sym, side, sg, exit_all) {
                Some(r) => {
                    res.sre[0] += 1;
                    pend.push((r, i64::MIN));
                    pend.sort_by_key(|p| p.0.ms);
                }
                None => res.sre[1] += 1,
            }
        }
        // TK-1038 (`rre`): the retest of the broken level after the base lot's fill — the re-sell is queued at its fill moment, only if the base position is closed by then
        if ex.rre > 0 && !is_re {
            let mut tick_of = |t: i64| tick_at(src, &sym.name, sg.sym, t, &mut tick_cache);
            match rre_find(src, sym, side, sg, tr.entry_ms, ex, &mut tick_of) {
                RreFind::Fill(r, px) if r.ms >= exit_all => {
                    res.rre[0] += 1;
                    pend.push((r, px));
                    pend.sort_by_key(|p| p.0.ms);
                }
                RreFind::Fill(..) => res.rre[2] += 1,
                RreFind::None | RreFind::NoTick => res.rre[1] += 1,
            }
        }
        let lot_n = lq_lot.unwrap_or(lot_n);
        let mut st = settle_tick(sym, side, &tr, lot_n, !maker);
        // TK-808 (`gk`): ladder steps — the money of the first lot (maker at entry)
        for g in &lad {
            if let Some(o) = &g.out {
                let sg2 = settle_tick(sym, side, o, g.u, g.taker);
                st.gross += sg2.gross;
                st.fees += sg2.fees;
                st.funding += sg2.funding;
                st.daily.extend(sg2.daily);
            }
        }
        let net1 = split.then_some(st.gross - st.fees + st.funding);
        // TK-953 (`x2`): the money of lot 2 and of lot 3 (the add-on) separately
        let mut x2net = (ex.x2 > 0).then_some([0.0f64; 2]);
        if let Some(t2) = &tr2 {
            let s2 = settle_tick(sym, side, t2, lot2_n, !maker);
            if let Some(v) = x2net.as_mut() {
                v[0] = s2.gross - s2.fees + s2.funding;
            }
            st.gross += s2.gross;
            st.fees += s2.fees;
            st.funding += s2.funding;
            st.daily.extend(s2.daily);
        }
        if let Some(t3) = &tr3 {
            let s3 = settle_tick(sym, side, t3, lot3_n, !maker);
            if let Some(v) = x2net.as_mut() {
                v[1] = s3.gross - s3.fees + s3.funding;
            }
            st.gross += s3.gross;
            st.fees += s3.fees;
            st.funding += s3.funding;
            st.daily.extend(s3.daily);
        }
        for (d, v) in &st.daily {
            res.daily[*d] += v;
            *res.coinday.entry((sg.sym, *d)).or_insert(0.0) += v;
        }
        let ord = if ex.keep_orders {
            let mut o = entry_orders(
                sg,
                ex,
                side,
                &tr,
                tr2.as_ref(),
                (lot_n, lot2_n),
                (maker, plan_px),
                l2_ord,
                l3_ord.map(|o| (tr3.as_ref(), lot3_n, o)),
            );
            ladder_orders(&mut o, side, tr.entry_ms + ex.lat_ms, &lad);
            o
        } else {
            Vec::new()
        };
        if sg.sw.case != 0 {
            res.sw_rej[6] += 1;
        }
        let lots = std::iter::once(&tr)
            .chain(tr2.iter())
            .chain(tr3.iter())
            .chain(lad.iter().filter_map(|g| g.out.as_ref()));
        for o in lots.filter(|o| o.rtm > 0) {
            res.rtm[usize::from(o.rtm) - 1] += 1;
        }
        // TK-968 (`xbe`): the fate of the row per lot (lot 1, lot 2, the add-on lot)
        let xbe_st = (ex.xbe > 0).then(|| {
            [
                tr.xbe,
                tr2.as_ref().map_or(0, |t| t.xbe),
                tr3.as_ref().map_or(0, |t| t.xbe),
            ]
        });
        for &s in xbe_st.iter().flatten() {
            match s {
                1 => res.xbe[0] += 1,
                2 => res.xbe[1] += 1,
                _ => {}
            }
        }
        res.trades.push(TickTrade {
            sym: sg.sym,
            level: sg.level,
            sig_ms: sg.ms,
            sig_min: sg.t,
            entry_ms: tr.entry_ms,
            exit_ms: exit_all,
            entry_px: tr.entry_px,
            kind: kind_all,
            takes: tr.takes
                + tr2.as_ref().map_or(0, |t| t.takes)
                + tr3.as_ref().map_or(0, |t| t.takes)
                + lad
                    .iter()
                    .filter_map(|g| g.out.as_ref())
                    .map(|t| t.takes)
                    .sum::<u32>(),
            gross: st.gross,
            fees: st.fees,
            funding: st.funding,
            net: st.gross - st.fees + st.funding,
            legs: tr.legs.clone(),
            natr_e8: natr,
            dist: sg.dist,
            ws: sg.ws,
            old_entry: if matches!(dec, EntryDec::Fill { .. }) {
                old_entry(src, sym, side, sg, ex)
                    .map(|(ms, px)| (ms, with_slip(side, px, ex.slip_bps)))
            } else {
                None
            },
            kind1: tr.kind,
            tl: tr.tl,
            lot2: tr2,
            vd_pm: volstop::stop_pm(ex, lc.vol, lc.volz).unwrap_or(-1),
            net1,
            ord,
            line_px: side.s() * sg.lx,
            lot3: tr3,
            att,
            lad,
            lq: lq_rows,
            x2net,
            xbe: xbe_st,
        });
    }
    res
}

#[cfg(test)]
#[path = "run_sre_tests.rs"]
mod sre_tests;
