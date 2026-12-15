//! TK-1108 rung 8: the exit configs of a block as groups, the searches once per group and lot.
//!
//! Rung 7 derives for every (exit config, lot) pair the keys of the four independent triggers, looks each search up in a hash memo and the result in a hash cache: ~1.3 thousand instructions
//! and ~16 L1 misses a pair, almost all of it key derivation and lookups (profile in `kb/task/TK-1108.md`, ladder row 8). Here the block of exit configs is split into groups once, when the block
//! starts: the stop level (`s_pm`), the trail (`a_m`, `r_m`), the return distance (`rt_f_pm`), the take ladder (the multiples) and the result class (`fp`: ladder, lot sizes, slippage, side). Per lot
//! each group's search is run once into a small table indexed by the group number (`stop_t`, `trl_t`, `ret_t`, `lad_t`, stamped by the lot's pass), and a config is a handful of array reads, the
//! minimum of its four triggers and one lookup of the lot's result by (class, trigger tick, kind). The searches, the combination and the result are the decomposed kernel's own (`kernel::search`,
//! `quick_search`, `try_fast`), so the outcome is equal to rung 7 bit for bit: a config outside the quick class (a rule column, a first tick that is not calm, a degenerate trail, a non-exact group)
//! takes rung 7's own path for that lot.
//!
//! Rung 10 adds the rule exits (`xr`) to the block: a config with a rule column is served by the same group tables, and its lot meets the rule in one of three ways (`RxE`): the rule does not
//! fire inside the lot's tape (the config's own exit, the plain path), the rule's moment is at or before the lot's first trade or a stored tick carries the moment's own ms (rung 7's whole-lot
//! path with the rule), or the rule fires after the first trade between stored ticks. In the last case the own exit is the unruled trigger of the group tables when it lies before the moment
//! (the plain result), else the exit is the rule's: the lot's result is then a function of the config's class (ladder, lot sizes, slippage, side) and the rule column only (the class's ladder
//! against the lot's R heads before the rule's fill; `rule_lot` on a miss), kept in the block's result cache like any other.

use super::gt::{Gt, GtView, ResTab};
use super::index::{LotIdx, NO_ORD};
use super::kernel::{
    combine, first_after, lot_out, mdiv, nat, out_of, replay_fast, rule_lot, sig_out, trail_after,
    try_fast_x, ExitC, Kernel, LotIn, LotOut, Memo, Memo2, Rule, RuleTab, SigOut, MAXTP, NONE,
};
use super::table::{
    Fnd, Lot, Sig, Table, XTick, K_R, X_BE, X_RETURN, X_RULE, X_STOP, X_TAKES, X_TRAIL,
};
use super::walk::Wo;
use std::sync::Arc;

const NOBE: u8 = u8::MAX;
const NOJ: u8 = u8::MAX;
/// «No such group» in the lean tables' keys.
const NO16: u16 = u16::MAX;
/// Slots of the per-lot result cache of a block (two ways per set).
const RBITS: u32 = 10;
const RN: usize = 1 << RBITS;
/// Block configs a group number fits (`u16`); configs beyond take rung 7's path.
const MAXCFG: usize = 60_000;

#[derive(Clone, Copy, Default)]
struct Cfg {
    /// Not a config of the block (an invalid variant): nothing is computed.
    none: bool,
    /// The block path serves the config (exact groups; no rule column, or at rung 10 a rule column too).
    ok: bool,
    tr: bool,
    rt: bool,
    rk: bool,
    split: bool,
    be_k: u8,
    n: u8,
    sid: u16,
    tid: u16,
    fid: u16,
    lid: u16,
    pid: u16,
    /// The rule column of the config as a group number + 1 (`rl_key`), 0 — no rule (rung 10; at rungs 8 and 9 a ruled config is not `ok`).
    rid: u16,
    /// Rung 11: no breakeven stop, so the lean tables serve the config (`Blk::trig_lean`), and its keys in them: the stop and trail pair, the take key, the return key.
    simple: bool,
    pair: u16,
    kid: u16,
    rq: u16,
    /// The side sign and the latency of the config (the hot loops do not touch the 640-byte `ExitC`).
    s: i64,
    lat: i64,
}

#[derive(Clone, Copy, Default)]
pub(super) struct StopE {
    st: u32,
    sb: i64,
    s1: i64,
    s1g: usize,
}

#[derive(Clone, Copy)]
struct LadE {
    st: u32,
    lvl: [i64; MAXTP],
    ord: [i32; MAXTP],
}

impl Default for LadE {
    fn default() -> LadE {
        LadE {
            st: 0,
            lvl: [0; MAXTP],
            ord: [-1; MAXTP],
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct TrE {
    st: u32,
    ok: bool,
    armed: bool,
    /// The ordinal of the head the trail arms at (`-1`: never).
    arm_ord: i64,
    r_dist: i64,
    trail: i64,
    trail_seg: usize,
}

#[derive(Clone, Copy, Default)]
pub(super) struct RetE {
    st: u32,
    /// The first-tick state already returns (`quick_search` leaves such a lot to the full walk).
    early: bool,
    /// The head ordinal of the touch (`-1`: none, or the return distance is 0).
    touch: i64,
    l1: i64,
    ret: i64,
}

/// Rung 11, per lot: the earlier of a stop group and a trail group (the first tick and its kind), and whether the first tick is calm for them (`Blk::quick`'s stop and trail conditions).
#[derive(Clone, Copy, Default)]
struct PairE {
    st: u32,
    it: usize,
    kind: u8,
    bad: bool,
}

/// Rung 11, per lot: the tick of the take that completes the position under a ladder and lot class, and whether the first tick is calm for the ladder.
#[derive(Clone, Copy, Default)]
struct KtE {
    st: u32,
    it: usize,
    bad: bool,
}

/// Rung 11, per lot: the return tick of a return group (with the ladder's first take when the distance drops to 0 after a take), and whether the first tick is calm for it.
#[derive(Clone, Copy, Default)]
struct RqE {
    st: u32,
    it: usize,
    bad: bool,
}

/// The trigger groups of the lean path (rung 11) in one table. A group is a list of keys found in the block (`*_key`, one entry per distinct key) and a per-lot entry for each key, filled on
/// first use and stamped by the lot's pass. A trigger is the earliest of its groups' ticks (`Blk::trig_lean`): the stop and trail pair, the take that completes the position, the return.
/// A new exit mechanic adds its group here — its key list, its entry type and entry function — and one term to the minimum in `trig_lean`.
#[derive(Default)]
struct TrigTab {
    /// (stop group, trail group or `NO16`) -> the earlier of the two.
    pair_key: Vec<(u16, u16)>,
    pair: Vec<PairE>,
    /// (ladder group, the take that completes each lot's position) -> the tick of that take.
    take_key: Vec<(u16, [u8; 2])>,
    take: Vec<KtE>,
    /// (return group or `NO16`, the return distance drops to 0 after a take, ladder group when it does) -> the return tick.
    ret_key: Vec<(u16, bool, u16)>,
    ret: Vec<RqE>,
}

impl TrigTab {
    /// A new block: no keys, no entries.
    fn clear(&mut self) {
        self.pair_key.clear();
        self.take_key.clear();
        self.ret_key.clear();
    }

    /// The keys are all in: one void entry for each.
    fn size(&mut self) {
        self.pair.clear();
        self.pair.resize(self.pair_key.len(), PairE::default());
        self.take.clear();
        self.take.resize(self.take_key.len(), KtE::default());
        self.ret.clear();
        self.ret.resize(self.ret_key.len(), RqE::default());
    }

    /// The pass counter wrapped: every entry is void.
    fn void(&mut self) {
        self.pair.iter_mut().for_each(|e| e.st = 0);
        self.take.iter_mut().for_each(|e| e.st = 0);
        self.ret.iter_mut().for_each(|e| e.st = 0);
    }
}

/// How a lot meets one rule column (per lot and block, stamped like the group tables).
#[derive(Clone, Copy, Default)]
pub(super) struct RxE {
    st: u32,
    mode: u8,
    rule: Rule,
    /// The stored ticks before the rule's moment (`RX_CUT` only).
    kcut: usize,
}

/// The rule does not fire inside the lot's tape: the config's own exit.
const RX_PLAIN: u8 = 0;
/// The rule's moment is at or before the lot's first trade, or a stored tick carries the moment's own ms: rung 7's whole-lot path with the rule.
const RX_OLD: u8 = 1;
/// The rule fires after the first trade, between stored ticks.
const RX_CUT: u8 = 2;

#[derive(Clone, Copy, Default)]
struct RTag {
    key: u64,
    st: u32,
}

/// One lot as the tables see it.
pub(super) struct Cx<'a> {
    lot: &'a Lot,
    tk: &'a [XTick],
    ix: &'a LotIdx,
    funds: &'a [Fnd],
    lp: i64,
    unit_tp: i64,
    unit_tr: i64,
    e: i64,
    ea: i64,
    /// The price of the first head.
    p: i64,
    memo: &'a Memo,
    lotno: usize,
    /// Rung 11: the group tables of the run for this lot's window (`gt.rs`) and the lot's row in them.
    gv: Option<&'a GtView>,
    lot_ix: usize,
}

/// The state of one block of exit configs on one thread (reused from block to block).
#[derive(Default)]
pub struct Blk {
    cfg: Vec<Cfg>,
    stop_key: Vec<i64>,
    trl_key: Vec<(i64, i64)>,
    ret_key: Vec<i64>,
    lad_key: Vec<(usize, [i64; MAXTP], u64)>,
    /// The distinct take multiples of the block's ladders, ascending, and per ladder the index of each of its multiples: a lot's levels and head ordinals are found once per multiple, in one pass
    /// along the lot's R heads (`fill_mults`), not once per level of every ladder.
    mult: Vec<i64>,
    lad_mi: Vec<[u16; MAXTP]>,
    mlvl: Vec<i64>,
    mord: Vec<i32>,
    m_st: u32,
    pid_rep: Vec<u16>,
    /// The rule-exit group (`xr` axis) of rungs 8 and 9: configs of the block that carry a rule column. Their own group of the layout: the block tables above never see them, and `ruled_group`
    /// runs them whole-signal. At rung 10 (`rule_in_block`) the rule exits are served by the tables (`lot_r`) and only a config beyond `MAXCFG` or a ladder past `NOJ` lands here.
    xr: Vec<u32>,
    /// Rung 10: the rule exits are served by the block's tables (`Cfg::rid`), `xr` stays empty.
    rule_in_block: bool,
    /// The distinct rule columns of the block and how the current lot meets each.
    rl_key: Vec<usize>,
    rx_t: Vec<RxE>,
    /// Rung 11: the index of each group of the block in the run's group tables (`gt.rs`), by the group's number in the block; `g_ok` — every group was found there.
    stop_g: Vec<u32>,
    trl_g: Vec<u32>,
    ret_g: Vec<u32>,
    mult_g: Vec<u32>,
    rx_g: Vec<u32>,
    g_ok: bool,
    /// Rung 12: the run's result table, and for each class of the block (`pid`) its number in the run; `verify_res` recomputes every outcome the table gives and counts the ones that differ.
    res: Option<Arc<ResTab>>,
    pid_gid: Vec<u32>,
    lad_canon: Vec<u16>,
    /// Rung 12: for each return key of the lean tables, its row in the run's `Gt::rk_pairs` (`u32::MAX`: not in it, the block searches itself).
    rq_g: Vec<u32>,
    /// Rung 12: the configs of the block that run a second lot for the signal at hand.
    pend: Vec<u32>,
    verify_res: bool,
    /// Rung 12: the return key of a config with `rk` names the first ladder of the block with the same first take multiple (the return tick reads only that multiple's head ordinal), so ladders that differ
    /// elsewhere share one search; a config with no second lot to run is settled by its first lot at once.
    r12: bool,
    /// Outcomes read from the run's table, kept in it, and (with `verify_res`) found different on recomputation, since the block's thread began.
    sh: [u64; 3],
    /// Rung 11: configs without a breakeven stop take their trigger from the lean tables below, filled once per lot and key and read by the config as three lookups and a minimum.
    lean: bool,
    trig: TrigTab,
    /// Lots by how they met a rule: the own exit before the moment (or no rule inside the tape), the rule's exit from the tables, rung 7's path.
    n_rown: u64,
    n_rwin: u64,
    n_rold: u64,
    /// With `keep_full` the whole signal outcomes (`SigOut`) of the last signal are kept in `full` (the trace of the parity).
    pub keep_full: bool,
    pub full: Vec<SigOut>,
    /// The other configs the block tables do not serve (a degenerate trail, a ladder past `NOJ`, beyond `MAXCFG`): the same whole-signal path.
    rest: Vec<u32>,
    jstar: [Vec<u8>; 2],
    stop_t: Vec<StopE>,
    lad_t: Vec<LadE>,
    trl_t: Vec<TrE>,
    ret_t: Vec<RetE>,
    cur: u32,
    rtag: Vec<RTag>,
    rval: Vec<LotOut>,
    flip: bool,
    n_tab: u64,
    n_old: u64,
    r1: Vec<LotOut>,
    /// The outcomes of the signal last run, by config of the block.
    pub tmp: Vec<Wo>,
}

fn find<T>(v: &mut Vec<T>, same: impl Fn(&T) -> bool, new: T) -> u16 {
    if let Some(i) = v.iter().position(same) {
        return i as u16;
    }
    v.push(new);
    (v.len() - 1) as u16
}

impl Blk {
    /// `rule_in_block`: rung 10 — the configs with a rule column are served by the block's tables too.
    pub fn new(rule_in_block: bool) -> Blk {
        Blk {
            rule_in_block,
            ..Blk::default()
        }
    }

    /// Rung 11: the lean trigger tables and the outcome built without the whole-signal record.
    pub fn lean(mut self, on: bool) -> Blk {
        self.lean = on;
        self
    }

    /// Rung 12: the block's own paths (shared return search, one pass for the configs without a second lot).
    pub fn rung12(mut self, on: bool) -> Blk {
        self.r12 = on;
        self
    }

    /// Rung 12 test mode: every outcome the run's result table gives is computed again and compared bit for bit (`shared_counts().2` counts the differences).
    pub fn verify_res(mut self, on: bool) -> Blk {
        self.verify_res = on;
        self
    }

    /// (outcomes read from the run's result table, outcomes written to it, outcomes that differed on the recomputation of `verify_res`).
    pub fn shared_counts(&self) -> (u64, u64, u64) {
        (self.sh[0], self.sh[1], self.sh[2])
    }

    /// A new block: its configs (`None` — an invalid variant) split into groups.
    pub fn begin(&mut self, cs: &[Option<ExitC>]) {
        self.begin_g(cs, None);
    }

    /// A new block with the run's group tables (rung 11): the groups of the block are looked up in them by key, once, here.
    pub fn begin_g(&mut self, cs: &[Option<ExitC>], gt: Option<&Gt>) {
        self.cfg.clear();
        self.rl_key.clear();
        self.stop_key.clear();
        self.trl_key.clear();
        self.ret_key.clear();
        self.lad_key.clear();
        self.pid_rep.clear();
        self.xr.clear();
        self.rest.clear();
        let mut reps: Vec<&ExitC> = Vec::new();
        for (k, c) in cs.iter().enumerate() {
            let Some(c) = c else {
                self.cfg.push(Cfg {
                    none: true,
                    ..Cfg::default()
                });
                continue;
            };
            let mut cf = Cfg {
                ok: (c.rule.is_none() || self.rule_in_block)
                    && k < MAXCFG
                    && c.n_tp < usize::from(NOJ),
                tr: c.tr,
                rt: c.rt_f_pm > 0,
                rk: c.rt_k,
                split: c.split,
                be_k: match (c.be, c.be_mode) {
                    (true, 0) => 0,
                    (true, 2) => 1,
                    _ => NOBE,
                },
                n: c.n_tp as u8,
                s: c.s,
                lat: c.lat_ms,
                ..Cfg::default()
            };
            if cf.ok {
                if let Some(col) = c.rule {
                    cf.rid = find(&mut self.rl_key, |&r| r == col, col) + 1;
                }
                cf.sid = find(&mut self.stop_key, |&s| s == c.s_pm, c.s_pm);
                if c.tr {
                    cf.tid = find(
                        &mut self.trl_key,
                        |&(a, r)| a == c.a_m && r == c.r_m,
                        (c.a_m, c.r_m),
                    );
                }
                if c.rt_f_pm > 0 {
                    cf.fid = find(&mut self.ret_key, |&f| f == c.rt_f_pm, c.rt_f_pm);
                }
                // equal ladders: the fingerprint and the multiples themselves (a collision makes two groups, never a wrong share)
                let lk = (c.n_tp, c.mults, c.lfp);
                cf.lid = find(
                    &mut self.lad_key,
                    |x| x.2 == c.lfp && x.0 == c.n_tp && x.1[..c.n_tp] == c.mults[..c.n_tp],
                    lk,
                );
                let at = self.pid_rep.iter().position(|&r| {
                    let o = reps[usize::from(r)];
                    o.fp == c.fp && o.same_inputs(c)
                });
                cf.pid = match at {
                    Some(i) => i as u16,
                    None => {
                        self.pid_rep.push(reps.len() as u16);
                        (self.pid_rep.len() - 1) as u16
                    }
                };
            } else if c.rule.is_some() {
                self.xr.push(k as u32);
            } else {
                self.rest.push(k as u32);
            }
            reps.push(c);
            self.cfg.push(cf);
        }
        // `pid_rep` holds positions in `reps`, which skips the invalid configs: translate to the take index of lot 1 / lot 2
        for js in &mut self.jstar {
            js.clear();
        }
        for &r in &self.pid_rep {
            let c = reps[usize::from(r)];
            for (ln, (lots, notional)) in
                [(&c.lots1, c.n1), (&c.lots2, c.n2)].into_iter().enumerate()
            {
                let mut rem = notional;
                let mut j = NOJ;
                for (i, l) in lots.iter().take(c.n_tp).enumerate() {
                    rem -= l;
                    if rem <= 0 {
                        j = i as u8;
                        break;
                    }
                }
                self.jstar[ln].push(j);
            }
        }
        // rung 12: the classes of the block in the run's list, so a result can be kept under the run's class number
        self.res = None;
        if let Some(g) = gt.filter(|g| g.res.is_some()) {
            self.pid_gid.clear();
            for &r in &self.pid_rep {
                match g.class_of(reps[usize::from(r)]) {
                    Some(i) => self.pid_gid.push(i),
                    None => break,
                }
            }
            if self.pid_gid.len() == self.pid_rep.len() {
                self.res = g.res.clone();
            }
        }
        self.stop_t.clear();
        self.stop_t.resize(self.stop_key.len(), StopE::default());
        self.trl_t.clear();
        self.trl_t.resize(self.trl_key.len(), TrE::default());
        self.ret_t.clear();
        self.ret_t.resize(self.ret_key.len(), RetE::default());
        self.lad_t.clear();
        self.lad_t.resize(self.lad_key.len(), LadE::default());
        self.rx_t.clear();
        self.rx_t.resize(self.rl_key.len(), RxE::default());
        self.mult.clear();
        for (n, m, _) in &self.lad_key {
            self.mult.extend_from_slice(&m[..*n]);
        }
        self.mult.sort_unstable();
        self.mult.dedup();
        self.lad_mi.clear();
        for (n, m, _) in &self.lad_key {
            let mut mi = [0u16; MAXTP];
            for (d, v) in mi.iter_mut().zip(&m[..*n]) {
                *d = self.mult.partition_point(|x| x < v) as u16;
            }
            self.lad_mi.push(mi);
        }
        self.mlvl.clear();
        self.mlvl.resize(self.mult.len(), 0);
        self.mord.clear();
        self.mord.resize(self.mult.len(), -1);
        self.m_st = 0;
        self.cur = 0;
        (self.n_tab, self.n_old) = (0, 0);
        (self.n_rown, self.n_rwin, self.n_rold) = (0, 0, 0);
        if self.rtag.len() != RN {
            self.rtag = vec![RTag::default(); RN];
            self.rval = vec![LotOut::default(); RN];
        } else {
            self.rtag.iter_mut().for_each(|t| t.st = 0);
        }
        self.r1.clear();
        self.r1.resize(cs.len(), LotOut::default());
        self.tmp.clear();
        self.tmp.resize(cs.len(), Wo::default());
        if self.keep_full {
            self.full.clear();
            self.full.resize(cs.len(), SigOut::default());
        }
        self.g_ok = gt.is_some_and(|g| self.index_groups(g));
        if self.lean {
            self.lean_keys();
        }
        self.rq_g.clear();
        if let Some(g) = gt.filter(|g| self.g_ok && self.lean && self.r12 && !g.rk_pairs.is_empty())
        {
            self.index_rk(g);
        }
    }

    /// The keys of the lean tables: per config the stop and trail pair, the take key (ladder and the take that completes each lot's position) and the return key, each found once in the block.
    fn lean_keys(&mut self) {
        self.trig.clear();
        // the first ladder of the block with the same first take multiple, for each ladder (rung 12)
        self.lad_canon.clear();
        for (i, (_, m, _)) in self.lad_key.iter().enumerate() {
            let at = if self.r12 {
                self.lad_key
                    .iter()
                    .position(|(_, o, _)| o[0] == m[0])
                    .unwrap_or(i)
            } else {
                i
            };
            self.lad_canon.push(at as u16);
        }
        for cf in &mut self.cfg {
            cf.simple = !cf.none && cf.ok && cf.be_k == NOBE;
            if !cf.simple {
                continue;
            }
            let pair = (cf.sid, if cf.tr { cf.tid } else { NO16 });
            cf.pair = find(&mut self.trig.pair_key, |&p| p == pair, pair);
            let pid = usize::from(cf.pid);
            let kq = (cf.lid, [self.jstar[0][pid], self.jstar[1][pid]]);
            cf.kid = find(&mut self.trig.take_key, |&q| q == kq, kq);
            let rq = match (cf.rt, cf.rk) {
                (false, _) => (NO16, false, NO16),
                (true, false) => (cf.fid, false, NO16),
                (true, true) => (cf.fid, true, self.lad_canon[usize::from(cf.lid)]),
            };
            cf.rq = find(&mut self.trig.ret_key, |&q| q == rq, rq);
        }
        self.trig.size();
    }

    /// Return keys of the lean tables that read the run's return table (tests).
    #[cfg(test)]
    pub(super) fn rk_rows(&self) -> usize {
        self.rq_g.iter().filter(|&&r| r != u32::MAX).count()
    }

    /// Rung 12: the row in the run's table of every return key of the lean tables that restarts after a take (the return group and the first take multiple of its ladder).
    fn index_rk(&mut self, g: &Gt) {
        for &(fid, rk, lid) in &self.trig.ret_key {
            let mut at = u32::MAX;
            if fid != NO16 && rk && self.lad_key[usize::from(lid)].0 >= 1 {
                let m0 = usize::from(self.lad_mi[usize::from(lid)][0]);
                let key = (self.ret_g[usize::from(fid)], self.mult_g[m0]);
                if let Ok(i) = g.rk_pairs.binary_search(&key) {
                    at = i as u32;
                }
            }
            self.rq_g.push(at);
        }
    }

    /// The position of every group of the block in the run's tables (keys sorted there); false when one is missing (the block then derives its tables itself).
    fn index_groups(&mut self, g: &Gt) -> bool {
        fn look<K: Ord>(keys: &[K], tab: &[K], out: &mut Vec<u32>) -> bool {
            out.clear();
            for k in keys {
                match tab.binary_search(k) {
                    Ok(i) => out.push(i as u32),
                    Err(_) => return false,
                }
            }
            true
        }
        look(&self.stop_key, &g.stop_keys, &mut self.stop_g)
            && look(&self.trl_key, &g.trl_keys, &mut self.trl_g)
            && look(&self.ret_key, &g.ret_keys, &mut self.ret_g)
            && look(&self.mult, &g.mults, &mut self.mult_g)
            && look(&self.rl_key, &g.rl_keys, &mut self.rx_g)
    }

    /// (lots whose own exit came first or whose rule does not fire in the tape, lots whose exit is the rule's from the tables, lots handed to rung 7's path because of the rule) since the block began.
    pub fn rule_counts(&self) -> (u64, u64, u64) {
        (self.n_rown, self.n_rwin, self.n_rold)
    }

    /// Rung 11: the block found every one of its groups in the run's tables and reads them from there.
    pub fn from_tables(&self) -> bool {
        self.g_ok
    }

    /// (lots served by the group tables, lots handed to rung 7's path) since the block began.
    pub fn served(&self) -> (u64, u64) {
        (self.n_tab, self.n_old)
    }

    /// Config `k` is an invalid variant (`tmp[k]` is not written).
    #[inline]
    pub fn is_none(&self, k: usize) -> bool {
        self.cfg[k].none
    }

    /// A new lot: the tables of the groups are void.
    fn pass_begin(&mut self) {
        self.cur = self.cur.wrapping_add(1);
        if self.cur == 0 {
            self.stop_t.iter_mut().for_each(|e| e.st = 0);
            self.lad_t.iter_mut().for_each(|e| e.st = 0);
            self.trl_t.iter_mut().for_each(|e| e.st = 0);
            self.ret_t.iter_mut().for_each(|e| e.st = 0);
            self.rx_t.iter_mut().for_each(|e| e.st = 0);
            self.trig.void();
            self.rtag.iter_mut().for_each(|t| t.st = 0);
            self.cur = 1;
        }
    }

    /// The outcomes of signal `i` (row `sg` of `tb`) for every config of the block, in `tmp`.
    pub fn signal(
        &mut self,
        cs: &[Option<ExitC>],
        (tb, sg, i): (&Table, &Sig, usize),
        rules: &RuleTab,
        memo: &Memo2,
    ) {
        self.signal_v(cs, (tb, sg, i), rules, memo, None);
    }

    /// `signal` with the group tables of the signal's window (rung 11), when the block found its groups in them.
    pub fn signal_v(
        &mut self,
        cs: &[Option<ExitC>],
        (tb, sg, i): (&Table, &Sig, usize),
        rules: &RuleTab,
        memo: &Memo2,
        gv: Option<&GtView>,
    ) {
        let gv = gv.filter(|_| self.g_ok);
        let lo = sg.lot_lo as usize;
        let l1 = &tb.lots[lo];
        let (h1, h2) = tb.idx_of(lo);
        let cx1 = cx_of(tb, sg, (l1, h1), (&memo.m[0], 0), (gv, lo));
        memo.m[0].bind(l1);
        self.pass_begin();
        let l2 = tb.lots.get(lo + 1);
        // rung 12: with the lean outcome the first lot alone settles a config that has no second lot to run (the outcome is written at once), and the second pass visits only the others
        let fused = self.lean && !self.keep_full && self.r12;
        self.pend.clear();
        for k in 0..self.cfg.len() {
            let cf = self.cfg[k];
            if cf.none {
                continue;
            }
            if cf.ok {
                let r = if cf.rid == 0 {
                    self.lot_b(k, cs, &cx1)
                } else {
                    self.lot_r(k, cs, &cx1, (rules, i))
                };
                if !fused {
                    self.r1[k] = r;
                } else if l2.is_some_and(|l2| {
                    cf.split && l2.present != 0 && (l2.imm != 0 || l2.trig_ms + cf.lat < r.exit_ms)
                }) {
                    self.r1[k] = r;
                    self.pend.push(k as u32);
                } else {
                    self.tmp[k] = combine_wo(&r, None);
                }
            }
        }
        // the second lots (only of the configs that have one and whose trigger lies after the first lot's exit)
        let mut began = false;
        if fused {
            for pi in 0..self.pend.len() {
                let (k, Some(l2)) = (self.pend[pi] as usize, l2) else {
                    continue;
                };
                let (cf, r1) = (self.cfg[k], self.r1[k]);
                let cx2 = cx_of(tb, sg, (l2, h2), (&memo.m[1], 1), (gv, lo + 1));
                if !began {
                    memo.m[1].bind(l2);
                    self.pass_begin();
                    began = true;
                }
                let r2 = if cf.rid == 0 {
                    self.lot_b(k, cs, &cx2)
                } else {
                    self.lot_r(k, cs, &cx2, (rules, i))
                };
                self.tmp[k] = combine_wo(&r1, Some(&r2));
            }
        } else {
            for k in 0..self.cfg.len() {
                let cf = self.cfg[k];
                if cf.none || !cf.ok {
                    continue;
                }
                let r1 = self.r1[k];
                let mut r2 = None;
                if let Some(l2) = l2.filter(|_| cf.split) {
                    if l2.present != 0 && (l2.imm != 0 || l2.trig_ms + cf.lat < r1.exit_ms) {
                        let cx2 = cx_of(tb, sg, (l2, h2), (&memo.m[1], 1), (gv, lo + 1));
                        if !began {
                            memo.m[1].bind(l2);
                            self.pass_begin();
                            began = true;
                        }
                        r2 = Some(if cf.rid == 0 {
                            self.lot_b(k, cs, &cx2)
                        } else {
                            self.lot_r(k, cs, &cx2, (rules, i))
                        });
                    }
                }
                if self.lean && !self.keep_full {
                    self.tmp[k] = combine_wo(&r1, r2.as_ref());
                    continue;
                }
                let so = combine(cf.s * l1.e, &r1, r2.as_ref());
                self.tmp[k] = Wo::of(&so);
                if self.keep_full {
                    self.full[k] = so;
                }
            }
        }
        self.ruled_group(cs, (tb, sg, i), rules, memo);
    }

    /// The rule-exit group and the configs the tables do not serve: rung 7's whole-signal outcome, config by config (the rule column's fire times are read per signal).
    /// The one place the plugin engine replaces when rule exits move into the fast kernel.
    fn ruled_group(
        &mut self,
        cs: &[Option<ExitC>],
        (tb, sg, i): (&Table, &Sig, usize),
        rules: &RuleTab,
        memo: &Memo2,
    ) {
        for &k in self.xr.iter().chain(&self.rest) {
            let k = k as usize;
            if let Some(c) = cs[k].as_ref() {
                self.tmp[k] = Wo::of(&sig_out(c, tb, sg, Kernel::Fast, rules.at(c.rule, i), memo));
            }
        }
    }

    fn ensure_stop(&mut self, sid: u16, cx: &Cx) {
        let i = usize::from(sid);
        if self.stop_t[i].st != self.cur {
            let mut e = match cx.gv {
                Some(g) => g.stop[self.stop_g[i] as usize * g.nl + cx.lot_ix],
                None => stop_entry(cx, self.stop_key[i]),
            };
            e.st = self.cur;
            self.stop_t[i] = e;
        }
    }

    /// The levels and head ordinals of every multiple of the block for this lot, in one pass along the lot's R heads (`rp` rises strictly, the multiples ascend, so the levels do too:
    /// each search resumes by galloping from the one before; a level that falls below its predecessor — not expected — is searched from the start).
    fn fill_mults(&mut self, cx: &Cx) {
        if let Some(g) = cx.gv {
            for (j, &mg) in self.mult_g.iter().enumerate() {
                let at = mg as usize * g.nl + cx.lot_ix;
                self.mlvl[j] = g.mlvl[at];
                self.mord[j] = g.mord[at];
            }
        } else {
            mults_fill(cx, &self.mult, &mut self.mlvl, &mut self.mord);
        }
        self.m_st = self.cur;
    }

    fn ensure_lad(&mut self, lid: u16, cx: &Cx) {
        if self.lad_t[usize::from(lid)].st != self.cur {
            if self.m_st != self.cur {
                self.fill_mults(cx);
            }
            let e = &mut self.lad_t[usize::from(lid)];
            let (n, _, _) = &self.lad_key[usize::from(lid)];
            for (j, &mi) in self.lad_mi[usize::from(lid)][..*n].iter().enumerate() {
                e.lvl[j] = self.mlvl[usize::from(mi)];
                e.ord[j] = self.mord[usize::from(mi)];
            }
            e.st = self.cur;
        }
    }

    fn ensure_trl(&mut self, tid: u16, cx: &Cx) {
        let i = usize::from(tid);
        if self.trl_t[i].st != self.cur {
            let mut e = match cx.gv {
                Some(g) => g.trl[self.trl_g[i] as usize * g.nl + cx.lot_ix],
                None => trl_entry(cx, self.trl_key[i]),
            };
            e.st = self.cur;
            self.trl_t[i] = e;
        }
    }

    fn ensure_ret(&mut self, fid: u16, cx: &Cx) {
        let i = usize::from(fid);
        if self.ret_t[i].st != self.cur {
            let mut e = match cx.gv {
                Some(g) => g.ret[self.ret_g[i] as usize * g.nl + cx.lot_ix],
                None => ret_entry(cx, self.ret_key[i]),
            };
            e.st = self.cur;
            self.ret_t[i] = e;
        }
    }

    /// The lot of config `k` under the block's tables.
    fn lot_b(&mut self, k: usize, cs: &[Option<ExitC>], cx: &Cx) -> LotOut {
        let cf = self.cfg[k];
        self.lot_c(&cf, (k, cs), cx)
    }

    /// `lot_b` for the config's own copy of its record.
    #[inline]
    fn lot_c(&mut self, cf: &Cfg, (k, cs): (usize, &[Option<ExitC>]), cx: &Cx) -> LotOut {
        let Some((it, kind)) = self.trig(cf, cx) else {
            return self.old(k, cs, cx, None);
        };
        self.n_tab += 1;
        self.result(cf, (k, cs), cx, it, kind)
    }

    /// The earliest trigger and its kind when the lot is in the quick class for the config (`None`: it is not, rung 7's path serves it).
    #[inline]
    fn trig(&mut self, cf: &Cfg, cx: &Cx) -> Option<(usize, u8)> {
        if self.lean && cf.simple && !cx.ix.hd.is_empty() {
            return self.trig_lean(cf, cx);
        }
        if !self.quick(cf, cx) {
            return None;
        }
        Some(self.trigger(cf, cx))
    }

    /// `quick` and `trigger` for a config without a breakeven stop (rung 11): the stop-and-trail pair, the take key and the return key each hold what the lot gives the group once (the same
    /// searches `trigger` reads, with its calm-first-tick conditions), and the config takes their minimum, ties going as in `trigger`: stop or trail, then takes, then return.
    #[inline]
    fn trig_lean(&mut self, cf: &Cfg, cx: &Cx) -> Option<(usize, u8)> {
        let pe = self.pair_e(cf.pair, cx);
        let ke = self.kt_e(cf.kid, cx);
        let re = self.rq_e(cf.rq, cx);
        if pe.bad || ke.bad || re.bad {
            return None;
        }
        let (sg, kt, rt) = (pe.it, ke.it, re.it);
        let (it, grp) = if sg <= kt && sg <= rt {
            (sg, 0u8)
        } else if kt <= rt {
            (kt, 1)
        } else {
            (rt, 2)
        };
        if it == NONE {
            return Some((NONE, 0));
        }
        Some((
            it,
            match grp {
                1 => X_TAKES,
                2 => X_RETURN,
                _ => pe.kind,
            },
        ))
    }

    fn pair_e(&mut self, p: u16, cx: &Cx) -> PairE {
        let i = usize::from(p);
        if self.trig.pair[i].st == self.cur {
            return self.trig.pair[i];
        }
        let (sid, tid) = self.trig.pair_key[i];
        self.ensure_stop(sid, cx);
        let se = self.stop_t[usize::from(sid)];
        let mut out = PairE {
            st: self.cur,
            it: NONE,
            kind: 0,
            bad: cx.p <= se.sb,
        };
        let (mut trail, mut trail_seg) = (-1i64, 0usize);
        let (mut armed, mut arm_ord, mut r_dist) = (false, -1i64, 0i64);
        if tid != NO16 {
            self.ensure_trl(tid, cx);
            let te = self.trl_t[usize::from(tid)];
            out.bad |= !te.ok;
            (armed, arm_ord, r_dist) = (te.armed, te.arm_ord, te.r_dist);
            (trail, trail_seg) = (te.trail, te.trail_seg);
        }
        if !out.bad {
            let at = |v: i64| if v < 0 { NONE } else { v as usize };
            let (sg, k) = if at(se.s1) <= at(trail) {
                (at(se.s1), se.s1g)
            } else {
                (at(trail), trail_seg)
            };
            out.it = sg;
            if sg != NONE {
                let (ix, tk) = (cx.ix, cx.tk);
                let is_head = ix.hd[k] as usize == sg;
                let mx = if is_head && tk[sg].kind & K_R != 0 {
                    if k == 0 {
                        cx.lot.p0
                    } else {
                        ix.rb[k - 1]
                    }
                } else {
                    ix.rb[k]
                };
                let armed_at = armed || (arm_ord >= 0 && sg > ix.hd[arm_ord as usize] as usize);
                let trail_lvl = if armed_at { mx - r_dist } else { i64::MIN };
                out.kind = if trail_lvl > se.sb { X_TRAIL } else { X_STOP };
            }
        }
        self.trig.pair[i] = out;
        out
    }

    fn kt_e(&mut self, q: u16, cx: &Cx) -> KtE {
        let i = usize::from(q);
        if self.trig.take[i].st == self.cur {
            return self.trig.take[i];
        }
        let (lid, js) = self.trig.take_key[i];
        let js = usize::from(js[cx.lotno]);
        self.ensure_lad(lid, cx);
        let le = &self.lad_t[usize::from(lid)];
        let out = KtE {
            st: self.cur,
            it: if js != usize::from(NOJ) && le.ord[js] >= 0 {
                cx.ix.hd[le.ord[js] as usize] as usize
            } else {
                NONE
            },
            bad: cx.p > le.lvl[0],
        };
        self.trig.take[i] = out;
        out
    }

    fn rq_e(&mut self, q: u16, cx: &Cx) -> RqE {
        let i = usize::from(q);
        if self.trig.ret[i].st == self.cur {
            return self.trig.ret[i];
        }
        let (fid, rk, lid) = self.trig.ret_key[i];
        let mut out = RqE {
            st: self.cur,
            it: NONE,
            bad: false,
        };
        if fid != NO16 {
            self.ensure_ret(fid, cx);
            let re = self.ret_t[usize::from(fid)];
            out.bad = re.early;
            if !re.early && re.touch >= 0 {
                let row = self.rq_g.get(i).copied().filter(|&r| r != u32::MAX);
                let ret = if let (true, Some(r), Some(g)) = (rk, row, cx.gv) {
                    // rung 12: found once in the run (`rk_entry` at the lot, the same call)
                    let v = g.rk[r as usize * g.nl + cx.lot_ix];
                    if self.verify_res {
                        self.ensure_lad(lid, cx);
                        let w = ret_rk(
                            cx,
                            self.lad_t[usize::from(lid)].ord[0],
                            re.touch as usize,
                            re.l1,
                        );
                        self.sh[2] += u64::from(w != v);
                    }
                    v
                } else if rk {
                    self.ensure_lad(lid, cx);
                    ret_rk(
                        cx,
                        self.lad_t[usize::from(lid)].ord[0],
                        re.touch as usize,
                        re.l1,
                    )
                } else {
                    re.ret
                };
                if ret >= 0 {
                    out.it = ret as usize;
                }
            }
        }
        self.trig.ret[i] = out;
        out
    }

    /// The first tick of the lot is calm for the config (no stop, take, return or degenerate trail on it): the tables serve it. The group tables the config needs are filled on the way.
    #[inline]
    fn quick(&mut self, cf: &Cfg, cx: &Cx) -> bool {
        if cx.ix.hd.is_empty() {
            return false;
        }
        self.ensure_stop(cf.sid, cx);
        if cx.p <= self.stop_t[usize::from(cf.sid)].sb {
            return false;
        }
        self.ensure_lad(cf.lid, cx);
        if cx.p > self.lad_t[usize::from(cf.lid)].lvl[0] {
            return false;
        }
        if cf.tr {
            self.ensure_trl(cf.tid, cx);
            if !self.trl_t[usize::from(cf.tid)].ok {
                return false;
            }
        }
        if cf.rt {
            self.ensure_ret(cf.fid, cx);
            if self.ret_t[usize::from(cf.fid)].early {
                return false;
            }
        }
        true
    }

    /// How the lot meets the rule column `rid` (1-based): the stored ticks before the rule's moment, the heads among them and before the rule's fill. Found once per lot.
    fn ensure_rx(&mut self, rid: u16, cx: &Cx, (rules, i): (&RuleTab, usize)) {
        let ri = usize::from(rid) - 1;
        if self.rx_t[ri].st == self.cur {
            return;
        }
        let mut t = match cx.gv {
            Some(g) => g.rx[self.rx_g[ri] as usize * g.nl + cx.lot_ix],
            None => rx_entry(cx, rules.at(Some(self.rl_key[ri]), i)),
        };
        t.st = self.cur;
        self.rx_t[ri] = t;
    }

    /// The lot of config `k`, which has a rule column (rung 10).
    fn lot_r(
        &mut self,
        k: usize,
        cs: &[Option<ExitC>],
        cx: &Cx,
        (rules, i): (&RuleTab, usize),
    ) -> LotOut {
        let cf = self.cfg[k];
        self.ensure_rx(cf.rid, cx, (rules, i));
        let ri = usize::from(cf.rid) - 1;
        let mode = self.rx_t[ri].mode;
        if mode == RX_PLAIN {
            self.n_rown += 1;
            return self.lot_c(&cf, (k, cs), cx);
        }
        let rx = self.rx_t[ri];
        match mode {
            RX_CUT => {
                let Some((it, kind)) = self.trig(&cf, cx) else {
                    self.n_rold += 1;
                    return self.old(k, cs, cx, Some(rx.rule));
                };
                self.n_tab += 1;
                if it < rx.kcut {
                    // the own exit comes before the rule's moment: the config's plain result
                    self.n_rown += 1;
                    return self.result(&cf, (k, cs), cx, it, kind);
                }
                self.n_rwin += 1;
                self.result_rule(&cf, (k, cs), cx, &rx)
            }
            _ => {
                self.n_rold += 1;
                self.old(k, cs, cx, Some(rx.rule))
            }
        }
    }

    /// The lot whose exit is the rule's: no own trigger lies before the moment, so the result is a function of the lot, the config's class (`pid`: ladder, lot sizes, slippage, side) and the rule
    /// column only — the takes filled are the class's ladder against the lot's R heads before the rule's fill. From the block's result cache, else `rule_lot`.
    #[inline]
    fn result_rule(
        &mut self,
        cf: &Cfg,
        (k, cs): (usize, &[Option<ExitC>]),
        cx: &Cx,
        rx: &RxE,
    ) -> LotOut {
        let n = usize::from(cf.n);
        let col = self.rl_key[usize::from(cf.rid) - 1];
        let key = (col as u64) | (u64::from(cf.pid) << 32) | (u64::from(X_RULE) << 48);
        let h = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - RBITS)) as usize;
        for w in [h, h ^ 1] {
            let t = self.rtag[w];
            if t.st == self.cur && t.key == key {
                cx.memo.rhit.set(cx.memo.rhit.get() + 1);
                cx.memo.fast.set(cx.memo.fast.get() + 1);
                return self.rval[w];
            }
        }
        let Some(c) = cs[k].as_ref() else {
            return LotOut::default();
        };
        let mut li = li_of(c, cx);
        li.rule = Some(rx.rule);
        let le = &self.lad_t[usize::from(cf.lid)];
        let Ok(r) = rule_lot(c, &li, (&le.lvl[..n], &le.ord[..n]), rx.kcut, self.lean) else {
            self.n_rold += 1;
            return self.old(k, cs, cx, Some(rx.rule));
        };
        cx.memo.fast.set(cx.memo.fast.get() + 1);
        let o = out_of(c, &li, &r, cx.funds);
        let w = if self.rtag[h].st != self.cur {
            h
        } else if self.rtag[h ^ 1].st != self.cur {
            h ^ 1
        } else {
            self.flip = !self.flip;
            h ^ usize::from(self.flip)
        };
        self.rtag[w] = RTag { key, st: self.cur };
        self.rval[w] = o;
        o
    }

    fn old(&mut self, k: usize, cs: &[Option<ExitC>], cx: &Cx, rule: Option<Rule>) -> LotOut {
        self.n_old += 1;
        cs[k]
            .as_ref()
            .map_or_else(LotOut::default, |c| old_lot(c, cx, rule))
    }

    /// The earliest trigger and its kind: `kernel::search` on the state a calm first tick leaves, with the group tables in place of the derivations and the memo lookups.
    #[inline]
    fn trigger(&self, cf: &Cfg, cx: &Cx) -> (usize, u8) {
        let (ix, tk) = (cx.ix, cx.tk);
        let hd = &ix.hd;
        let se = &self.stop_t[usize::from(cf.sid)];
        let le = &self.lad_t[usize::from(cf.lid)];
        let n = usize::from(cf.n);
        // the tick of the take that completes the position
        let js = self.jstar[cx.lotno][usize::from(cf.pid)];
        let kt = if js != NOJ && le.ord[usize::from(js)] >= 0 {
            hd[le.ord[usize::from(js)] as usize] as usize
        } else {
            NONE
        };
        // the head of the take that moves the stop to the entry
        let be_ord = if cf.be_k == NOBE {
            None
        } else {
            let bk = usize::from(cf.be_k);
            (bk < n && le.ord[bk] >= 0).then(|| le.ord[bk] as usize)
        };
        let sb = se.sb;
        let (stop, stop_seg) = match be_ord {
            Some(bo) if !(se.s1 >= 0 && se.s1 as usize <= hd[bo] as usize) => {
                first_after(tk, ix, cx.memo, bo, sb.max(cx.e))
            }
            _ => (se.s1, se.s1g),
        };
        let (mut trail, mut trail_seg) = (-1, 0);
        let (mut armed, mut arm_ord, mut r_dist) = (false, -1i64, 0i64);
        if cf.tr {
            let te = &self.trl_t[usize::from(cf.tid)];
            (armed, arm_ord, r_dist) = (te.armed, te.arm_ord, te.r_dist);
            (trail, trail_seg) = (te.trail, te.trail_seg);
        }
        let mut ret = -1;
        if cf.rt {
            let re = &self.ret_t[usize::from(cf.fid)];
            if re.touch >= 0 {
                ret = if cf.rk {
                    ret_rk(cx, le.ord[0], re.touch as usize, re.l1)
                } else {
                    re.ret
                };
            }
        }
        let at = |v: i64| if v < 0 { NONE } else { v as usize };
        let (sg, sg_seg) = if at(stop) <= at(trail) {
            (at(stop), stop_seg)
        } else {
            (at(trail), trail_seg)
        };
        let rt = at(ret);
        let (it, grp) = if sg <= kt && sg <= rt {
            (sg, 0u8)
        } else if kt <= rt {
            (kt, 1)
        } else {
            (rt, 2)
        };
        if it == NONE {
            return (NONE, 0);
        }
        let kind = match grp {
            1 => X_TAKES,
            2 => X_RETURN,
            _ => {
                let k = sg_seg;
                let is_head = hd[k] as usize == it;
                let mx = if is_head && tk[it].kind & K_R != 0 {
                    if k == 0 {
                        cx.lot.p0
                    } else {
                        ix.rb[k - 1]
                    }
                } else {
                    ix.rb[k]
                };
                let armed_at = armed || (arm_ord >= 0 && it > hd[arm_ord as usize] as usize);
                let trail_lvl = if armed_at { mx - r_dist } else { i64::MIN };
                let (sb_at, be_at) = match be_ord {
                    Some(bo) if it > hd[bo] as usize => (sb.max(cx.e), true),
                    _ => (sb, false),
                };
                if trail_lvl > sb_at {
                    X_TRAIL
                } else if be_at {
                    X_BE
                } else {
                    X_STOP
                }
            }
        };
        (it, kind)
    }

    /// The lot's outcome for the trigger: from the block's result cache (class, tick, kind), else (rung 12) from the run's result table, else by the walk of rung 7 and kept in both.
    #[inline]
    fn result(
        &mut self,
        cf: &Cfg,
        (k, cs): (usize, &[Option<ExitC>]),
        cx: &Cx,
        it: usize,
        kind: u8,
    ) -> LotOut {
        let key = u64::from(it as u32) | (u64::from(cf.pid) << 32) | (u64::from(kind) << 48);
        let h = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - RBITS)) as usize;
        for w in [h, h ^ 1] {
            let t = self.rtag[w];
            if t.st == self.cur && t.key == key {
                cx.memo.rhit.set(cx.memo.rhit.get() + 1);
                cx.memo.fast.set(cx.memo.fast.get() + 1);
                return self.rval[w];
            }
        }
        let Some(c) = cs[k].as_ref() else {
            return LotOut::default();
        };
        // rung 12: the lot's number in the run and the trigger, the class's number in the run and the kind
        let shared = match (self.res.as_deref(), cx.gv) {
            (Some(t), Some(g)) if it == NONE || it < u32::MAX as usize => Some((
                t,
                (u64::from(g.lot_base + cx.lot_ix as u32) << 32) | u64::from(it as u32),
                (u64::from(self.pid_gid[usize::from(cf.pid)]) << 8) | u64::from(kind),
            )),
            _ => None,
        };
        let mut from_run = None;
        if let Some((t, k1, k2)) = shared {
            if let Some(o) = t.get(k1, k2) {
                self.sh[0] += 1;
                cx.memo.rhit.set(cx.memo.rhit.get() + 1);
                cx.memo.fast.set(cx.memo.fast.get() + 1);
                if !self.verify_res {
                    local_put(
                        (&mut self.rtag, &mut self.rval, &mut self.flip),
                        (h, key, self.cur),
                        &o,
                    );
                    return o;
                }
                from_run = Some(o);
            }
        }
        let (o, keep) = self.compute(cf, c, cx, (it, kind));
        if let Some(r) = from_run {
            if !same_bits(&r, &o) {
                self.sh[2] += 1;
            }
        }
        if !keep {
            return o;
        }
        local_put(
            (&mut self.rtag, &mut self.rval, &mut self.flip),
            (h, key, self.cur),
            &o,
        );
        if let (Some((t, k1, k2)), None) = (shared, from_run) {
            if t.put(k1, k2, &o) {
                self.sh[1] += 1;
            }
        }
        o
    }

    /// The miss path of `result`: rung 7's `try_fast`, given the lot's ladder this group already has. The flag: the outcome is kept (a lot the fast kernel does not take is replayed and not kept).
    #[inline]
    fn compute(&self, cf: &Cfg, c: &ExitC, cx: &Cx, (it, kind): (usize, u8)) -> (LotOut, bool) {
        let li = li_of(c, cx);
        let le = &self.lad_t[usize::from(cf.lid)];
        let n = usize::from(cf.n);
        let ext = Some((&le.lvl[..n], &le.ord[..n]));
        let Ok(r) = try_fast_x(c, &li, Some((it, kind)), ext, self.lean) else {
            let r = replay_fast(c, &li);
            return (out_of(c, &li, &r, cx.funds), false);
        };
        cx.memo.fast.set(cx.memo.fast.get() + 1);
        (out_of(c, &li, &r, cx.funds), true)
    }
}

/// Keeps `o` in the block's result cache under `key` (the set `h`, two ways): an empty way of this lot's pass first, else the way the last eviction did not take.
#[inline]
fn local_put(
    (rtag, rval, flip): (&mut [RTag], &mut [LotOut], &mut bool),
    (h, key, cur): (usize, u64, u32),
    o: &LotOut,
) {
    let w = if rtag[h].st != cur {
        h
    } else if rtag[h ^ 1].st != cur {
        h ^ 1
    } else {
        *flip = !*flip;
        h ^ usize::from(*flip)
    };
    rtag[w] = RTag { key, st: cur };
    rval[w] = *o;
}

/// The two outcomes are the same bit for bit.
fn same_bits(a: &LotOut, b: &LotOut) -> bool {
    (a.exit_ms, a.kind, a.takes, a.unres) == (b.exit_ms, b.kind, b.takes, b.unres)
        && a.gross.to_bits() == b.gross.to_bits()
        && a.fees.to_bits() == b.fees.to_bits()
        && a.funding.to_bits() == b.funding.to_bits()
}

/// `Wo::of(&combine(..))` without the whole-signal record: lot 1, and lot 2 when it was run (the money added in the order lot 1, lot 2; a stop on either lot is the signal's stop).
fn combine_wo(r1: &LotOut, r2: Option<&LotOut>) -> Wo {
    let (mut gross, mut fees, mut funding) = (r1.gross, r1.fees, r1.funding);
    let (mut exit, mut stop, mut unres) = (r1.exit_ms, r1.kind == X_STOP, r1.unres);
    if let Some(r2) = r2 {
        gross += r2.gross;
        fees += r2.fees;
        funding += r2.funding;
        exit = exit.max(r2.exit_ms);
        stop |= r2.kind == X_STOP;
        unres |= r2.unres;
    }
    Wo::of(&SigOut {
        exit_all: exit,
        stop,
        unres,
        net: gross - fees + funding,
        ..SigOut::default()
    })
}

/// The stop group's search for a lot: the stop level and the first tick at or below it.
pub(super) fn stop_entry(cx: &Cx, key: i64) -> StopE {
    let sb = cx.e - mdiv(cx.ea, key, 1, 100_000);
    let (s1, s1g) = if cx.p > sb {
        first_after(cx.tk, cx.ix, cx.memo, 0, sb)
    } else {
        (-1, 0)
    };
    StopE { st: 0, sb, s1, s1g }
}

/// The trail group's search for a lot: the arming head and the first trail hit.
pub(super) fn trl_entry(cx: &Cx, (a_m, r_m): (i64, i64)) -> TrE {
    let a_dist = nat(cx.ea, cx.unit_tr, a_m);
    let r_dist = nat(cx.ea, cx.unit_tr, r_m);
    let mut t = TrE {
        st: 0,
        ok: a_dist > 0 && r_dist > 0,
        armed: false,
        arm_ord: -1,
        r_dist,
        trail: -1,
        trail_seg: 0,
    };
    if t.ok {
        t.armed = cx.lot.p0.max(cx.p) - cx.e >= a_dist;
        t.arm_ord = if t.armed {
            0
        } else {
            let x = cx.e + a_dist;
            let i = cx.ix.rpo.partition_point(|&(p, _)| p < x);
            let o = cx.ix.rpo.get(i).map_or(-1, |&(_, o)| i64::from(o));
            if o > 0 {
                o
            } else {
                -1
            }
        };
        if t.arm_ord >= 0 {
            (t.trail, t.trail_seg) = trail_after(cx.tk, cx.ix, cx.memo, t.arm_ord as usize, r_dist);
        }
    }
    t
}

/// The return group's search for a lot: the touch of the level and the first return tick.
pub(super) fn ret_entry(cx: &Cx, key: i64) -> RetE {
    let rt_d = mdiv(cx.lp.abs(), key, 1, 100_000);
    let touched = cx.lot.pre != 0 || cx.p >= cx.lp;
    let early = touched && rt_d > 0 && cx.p <= cx.lp - rt_d;
    let mut t = RetE {
        st: 0,
        early,
        touch: -1,
        l1: cx.lp - rt_d,
        ret: -1,
    };
    if rt_d > 0 && !early {
        let touch = if touched {
            Some(0)
        } else if cx.ix.t_ord != NO_ORD {
            Some(cx.ix.t_ord as usize)
        } else {
            None
        };
        if let Some(kt0) = touch {
            t.touch = kt0 as i64;
            t.ret = first_after(cx.tk, cx.ix, cx.memo, kt0, t.l1).0;
        }
    }
    t
}

/// How a lot meets a rule (`None`: no rule at the signal).
pub(super) fn rx_entry(cx: &Cx, rule: Option<Rule>) -> RxE {
    let tk = cx.tk;
    let mut t = RxE {
        st: 0,
        mode: RX_PLAIN,
        ..RxE::default()
    };
    if let Some(r) = rule {
        t.rule = r;
        if tk.first().is_none_or(|t0| r.fire_ms <= t0.ms) {
            // already in force at the lot's first trade (or no stored tick): rung 7's whole-lot path
            t.mode = RX_OLD;
        } else if r.fire_ms <= cx.lot.last_ms {
            let kcut = tk.partition_point(|x| x.ms < r.fire_ms);
            if tk.get(kcut).is_some_and(|x| x.ms == r.fire_ms) {
                // a stored trade at exactly the moment: the engine checks the stops and the takes on it before the rule, rung 7's path does that
                t.mode = RX_OLD;
            } else {
                t.mode = RX_CUT;
                t.kcut = kcut;
            }
        }
    }
    t
}

/// The levels and head ordinals of the multiples `mult` (ascending) for a lot, in one pass along the lot's R heads (`rp` rises strictly, the multiples ascend, so the levels do too: each
/// search resumes by galloping from the one before; a level that falls below its predecessor — not expected — is searched from the start).
pub(super) fn mults_fill(cx: &Cx, mult: &[i64], lvl: &mut [i64], ord: &mut [i32]) {
    let rp = &cx.ix.rpo;
    let (mut prev_i, mut prev_tp) = (0usize, i64::MIN);
    for (j, &m) in mult.iter().enumerate() {
        let tp = cx.e + nat(cx.ea, cx.unit_tp, m);
        lvl[j] = tp;
        let from = if tp >= prev_tp { prev_i } else { 0 };
        let i = from + gallop(&rp[from..], tp);
        (prev_i, prev_tp) = (i, tp);
        ord[j] = rp.get(i).map_or(-1, |&(_, o)| o);
    }
}

/// The partition point of `p <= x` over the rising R-head prices `rp` (pairs of price and ordinal), found by galloping from its start (the same as `rp.partition_point(|&(p, _)| p <= x)`).
#[inline]
fn gallop(rp: &[(i64, i32)], x: i64) -> usize {
    let mut hi = 1usize;
    while hi < rp.len() && rp[hi - 1].0 <= x {
        hi <<= 1;
    }
    let end = hi.min(rp.len());
    let lo = hi >> 1;
    lo + rp[lo..end].partition_point(|&(p, _)| p <= x)
}

/// The lot `(lot, ix)` of a signal as the tables see it; `(memo, lotno)`: the lot's memo and its number in the signal; `(gv, lot_ix)`: the group tables of the window and the lot's row.
pub(super) fn cx_of<'a>(
    tb: &'a Table,
    sg: &Sig,
    (lot, ix): (&'a Lot, &'a LotIdx),
    (memo, lotno): (&'a Memo, usize),
    (gv, lot_ix): (Option<&'a GtView>, usize),
) -> Cx<'a> {
    let tk = &tb.ticks[lot.tick_lo as usize..lot.tick_hi as usize];
    Cx {
        lot,
        tk,
        ix,
        funds: &tb.fund[lot.fund_lo as usize..lot.fund_hi as usize],
        lp: sg.lp,
        unit_tp: sg.unit_tp,
        unit_tr: sg.unit_tr,
        e: lot.e,
        ea: lot.e.abs(),
        p: ix
            .hd
            .first()
            .and_then(|&h| tk.get(h as usize))
            .map_or(0, |t| t.p),
        memo,
        lotno,
        gv,
        lot_ix,
    }
}

fn li_of<'a>(c: &'a ExitC, cx: &Cx<'a>) -> LotIn<'a> {
    LotIn {
        rule: None,
        lot: cx.lot,
        ticks: cx.tk,
        lp: cx.lp,
        unit_tp: cx.unit_tp,
        unit_tr: cx.unit_tr,
        notional: if cx.lotno == 0 { c.n1 } else { c.n2 },
        lots: if cx.lotno == 0 { &c.lots1 } else { &c.lots2 },
        ix: cx.ix,
        memo: cx.memo,
    }
}

/// Rung 7's own path for a lot the block's quick class does not cover.
fn old_lot(c: &ExitC, cx: &Cx, rule: Option<Rule>) -> LotOut {
    let mut li = li_of(c, cx);
    li.rule = rule;
    lot_out(c, Kernel::Fast, &li, cx.funds)
}

/// Rung 12: `ret_rk` of the lot's return entry `re` and the ordinal `ord0` of the first take level, as `Blk::rq_e` calls it (`-1`: the first tick is not calm or the return is not touched).
pub(super) fn rk_entry(cx: &Cx, re: &RetE, ord0: i32) -> i64 {
    if re.early || re.touch < 0 {
        -1
    } else {
        ret_rk(cx, ord0, re.touch as usize, re.l1)
    }
}

/// The return tick of a config with `rk` (the distance is 0 once a take has filled): `kernel::search` for a lot with no take filled on the first tick (`ord0`: the ordinal of the first R head
/// above the first take level, `-1`: none).
fn ret_rk(cx: &Cx, ord0: i32, kt0: usize, l1: i64) -> i64 {
    let (ix, tk, memo) = (cx.ix, cx.tk, cx.memo);
    let hd = &ix.hd;
    let lp = cx.lp;
    let (h1, o1) = if ord0 >= 0 {
        (hd[ord0 as usize] as usize, ord0 as usize)
    } else {
        (NONE, 0)
    };
    let t0 = hd[kt0] as usize;
    let mut ret = -1;
    if t0 < h1 {
        // touched before the first take: the distance `rt_d` up to it, then the level itself
        let ra = first_after(tk, ix, memo, kt0, l1).0;
        if ra >= 0 && ra as usize <= h1 {
            ret = ra;
        } else if h1 != NONE {
            ret = if tk[h1].p <= lp {
                h1 as i64
            } else {
                first_after(tk, ix, memo, o1, lp).0
            };
        }
    } else if kt0 > 0 && tk[t0].p <= lp {
        // touched on or after the take: the touch tick itself can return (a price exactly at the level)
        ret = t0 as i64;
    } else {
        ret = first_after(tk, ix, memo, kt0, lp).0;
    }
    ret
}
