//! The lockstep sweep over the decision points (amendment 8 §4–§6). One `Arm` = one policy (an RL seed on real or placebo
//! predictions, or a state-free rule) over ALL start points at once:
//!
//! * evaluation: one greedy session from every decision point to W end. Sessions with the identical full state (`Sess::key`)
//!   at a decision point are one class (exact: their futures are identical); the stretch bookkeeping (`Seg::then`) gives
//!   every start its own result afterwards;
//! * training: at every decision point K rollouts start from sessions sampled uniformly (keyed RNG) over the started sessions,
//!   ε-greedy per action dimension, 32 steps or death; n-step targets cut at the first exploratory action (Watkins),
//!   bootstrapped from the target net; a reservoir of 64 transitions per decision point;
//! * update rounds on the replay clock: ≥ 200 newly closed decision points AND ≥ 30 min of clock; transitions are usable
//!   only when realised strictly before the round's decision time (asserted).

#![allow(clippy::needless_range_loop, clippy::too_many_arguments)]

use super::env::{Env, Fill, NoLog, Seg, Sess, VecLog, KEY_LEN, NK};
use super::net::{self, Adam, Bw, HeadTab, Net, Work, N_PARAM};
use super::rules::{keyed_unif, rule_action, Marginals, Rule};
use super::{
    decode, Act, BATCH, DIMS, EPS_EXPLORE, FLAT_ACT, K_ROLL, LR, MIN_STEPS, N_DIM, N_IN, N_MKT,
    N_OUT_PAD, N_OWN, N_PRED, RESERVOIR, ROLL_LEN, ROUND_GAP_NS, ROUND_POINTS,
};
use crate::pump::pass::{Decisions, NF};
use crate::pump::runs::Rng;
use std::io::Write;
use std::time::Instant;

/// CPU seconds of the calling thread (robust against a loaded host).
pub(crate) fn cpu() -> f64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: plain libc call writing into a local timespec.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) };
    ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9
}

const NONE: u32 = u32::MAX;
const TAG_START: u64 = 0x5354;
const TAG_EPS: u64 = 0x4550;
const TAG_SEL: u64 = 0x5345;
const TAG_TRAIN: u64 = 0x5452;

// ───────────────────────────── inputs ─────────────────────────────

/// Market inputs of the policy per decision point: 19 predictions (signed log), σ5, spread, funding rate, time to funding.
pub fn build_mf(dec: &Decisions, preds: &[f32], e: &Env) -> Vec<f32> {
    let n = e.n();
    assert!(
        preds.len() >= n * N_PRED,
        "predictions: {} < {} × {}",
        preds.len(),
        n,
        N_PRED
    );
    let mut mf = vec![0f32; n * N_MKT];
    for d in 0..n {
        let r = &mut mf[d * N_MKT..(d + 1) * N_MKT];
        for k in 0..N_PRED {
            let v = preds[d * N_PRED + k];
            r[k] = if v.is_finite() {
                v.signum() * v.abs().ln_1p()
            } else {
                0.0
            };
        }
        let f = &dec.feat[d * NF..(d + 1) * NF];
        r[N_PRED] = ((e.pts[d].sig * 1e4) / 50.0).ln() as f32;
        r[N_PRED + 1] = if f[22].is_finite() {
            f[22].max(0.0).ln_1p() / 2.0
        } else {
            0.0
        };
        r[N_PRED + 2] = if f[35].is_finite() {
            (f[35] * 2000.0).clamp(-3.0, 3.0)
        } else {
            0.0
        };
        r[N_PRED + 3] = if f[36].is_finite() {
            (f[36] / 480.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
    }
    mf
}

// ───────────────────────────── structures ─────────────────────────────

#[derive(Clone, Copy)]
pub(crate) struct Cls {
    s: Sess,
    members: u32,
    node: u32,
    /// Smallest start index of the class.
    root: u32,
}

pub(crate) struct Node {
    seg: Seg,
    next: u32,
}

/// One replayed transition (a selected rollout step).
#[derive(Clone, Copy)]
pub(crate) struct Slot {
    pub(crate) own: [f32; N_OWN],
    pub(crate) act: [u8; N_DIM],
    /// Σ rewards ($/100) from this step to the cut.
    pub(crate) g: f32,
    /// Decision point at which the target closed (bootstrap state / death) and the bootstrap own state.
    pub(crate) closed_d: u32,
    pub(crate) boot_own: [f32; N_OWN],
    /// 0 pending, 1 closed with a bootstrap, 2 terminal (death).
    pub(crate) state: u8,
    pub(crate) next: u32,
}

#[cfg(test)]
impl Slot {
    pub(crate) fn test_complete(d: u32) -> Slot {
        Slot {
            own: [0.0; N_OWN],
            act: FLAT_ACT,
            g: 0.1,
            closed_d: d,
            boot_own: [0.0; N_OWN],
            state: 1,
            next: NONE,
        }
    }
}

pub(crate) struct Roll {
    s: Sess,
    steps: u32,
    m_prev: f64,
    deaths: u32,
    pend: u32,
    serial: u64,
}

/// Buffers of one gradient step.
#[derive(Default)]
pub(crate) struct StepBufs {
    w_on: Work,
    w_tg: Work,
    w_x: Work,
    u: Vec<f32>,
    c: Vec<f32>,
    qv: Vec<f32>,
    qt: Vec<f32>,
    a_star: Vec<[u8; N_DIM]>,
    y: Vec<f32>,
    dq: Vec<f32>,
    g: Vec<f32>,
    bw: Bw,
}

/// One batch of BATCH transitions: the states, the closing states, the actions, the n-step sums, the terminal flags.
pub(crate) struct Batch<'a> {
    pub x: &'a [f32],
    pub x2: &'a [f32],
    pub acts: &'a [[u8; N_DIM]],
    pub gret: &'a [f32],
    pub term: &'a [bool],
}

/// One Double-DQN gradient step (Huber, Adam). The online net picks the arg-max action of the closing state (full heads), the
/// target net values it (trunk + gather), the chosen actions of the batch are valued and differentiated in the gather form.
/// `tm` accumulates CPU seconds: [online forward on x2, target trunk + gather, online trunk + gather, td, backward, adam].
/// Returns (Σ huber, Σ q, Σ y, Σ |td|) of the batch.
pub(crate) fn train_step(
    net: &mut Net,
    target: &Net,
    tab_tg: &HeadTab,
    adam: &mut Adam,
    b: &Batch,
    s: &mut StepBufs,
    tm: &mut [f64; 6],
) -> [f64; 4] {
    let n = BATCH;
    let c0 = cpu();
    net::forward(&net.p, b.x2, n, &mut s.w_on);
    s.a_star.clear();
    for i in 0..n {
        s.a_star
            .push(net::greedy(&s.w_on.o[i * N_OUT_PAD..(i + 1) * N_OUT_PAD]));
    }
    let c1 = cpu();
    net::trunk(&target.p, b.x2, n, &mut s.w_tg);
    tab_tg.gather(&s.a_star, n, &mut s.u, &mut s.c);
    s.qt.resize(n, 0.0);
    net::q_gather(&s.w_tg, &s.u, &s.c, n, &mut s.qt);
    s.y.resize(n, 0.0);
    for i in 0..n {
        s.y[i] = b.gret[i] + if b.term[i] { 0.0 } else { s.qt[i] };
    }
    let c2 = cpu();
    let tab = HeadTab::new(&net.p);
    net::trunk(&net.p, b.x, n, &mut s.w_x);
    tab.gather(b.acts, n, &mut s.u, &mut s.c);
    s.qv.resize(n, 0.0);
    net::q_gather(&s.w_x, &s.u, &s.c, n, &mut s.qv);
    let c3 = cpu();
    s.dq.resize(n, 0.0);
    let (mut loss, mut sq, mut sy, mut satd) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for i in 0..n {
        let td = s.qv[i] - s.y[i];
        loss += if td.abs() <= 1.0 {
            0.5 * (td * td) as f64
        } else {
            (td.abs() - 0.5) as f64
        };
        sq += s.qv[i] as f64;
        sy += s.y[i] as f64;
        satd += td.abs() as f64;
        s.dq[i] = td.clamp(-1.0, 1.0) / n as f32;
    }
    s.g.clear();
    s.g.resize(N_PARAM, 0.0);
    let c4 = cpu();
    net::backward_gather(
        &net.p, b.x, n, &s.w_x, &s.u, &s.dq, b.acts, &mut s.g, &mut s.bw,
    );
    let c5 = cpu();
    adam.step(&mut net.p, &s.g, LR);
    let c6 = cpu();
    for (k, (a, z)) in [(c0, c1), (c1, c2), (c2, c3), (c3, c4), (c4, c5), (c5, c6)]
        .iter()
        .enumerate()
    {
        tm[k] += z - a;
    }
    [loss, sq, sy, satd]
}

pub struct ArmCfg {
    pub name: String,
    pub seed: u64,
    pub rule: Option<Rule>,
    pub merge: bool,
    pub marg: Option<std::sync::Arc<Marginals>>,
    /// Keep per-round weights on disk (the policy version per clock time).
    pub save_weights: Option<std::path::PathBuf>,
    /// Tests: act with the (untrained) network from the first point instead of the flat action.
    pub force_net: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RoundStat {
    pub round: usize,
    pub d: usize,
    pub t: i64,
    pub new_points: usize,
    pub generated: u64,
    pub steps: usize,
    pub loss: f64,
    pub mean_q: f64,
    pub mean_y: f64,
    pub mean_abs_td: f64,
    pub ms: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Timing {
    /// scan A, checkpoint + merge, rollout bookkeeping, observation rows, forward, phase B + act, training (seconds).
    pub s: [f64; 7],
    pub cls_steps: u64,
    pub unmerged_steps: u64,
    pub roll_steps: u64,
    pub grad_steps: u64,
    pub points: u64,
    /// Observation rows of the points and the distinct ones among them (each goes through the network once).
    pub rows: u64,
    pub uniq_rows: u64,
    /// CPU seconds of the whole arm (its thread).
    pub cpu_s: f64,
    /// CPU seconds of the gradient-step stages (see `train_step`).
    pub step_s: [f64; 6],
}

pub const TM_NAMES: [&str; 7] = [
    "scan_a",
    "checkpoint_merge",
    "rollouts",
    "obs",
    "forward",
    "act",
    "train",
];

pub struct ArmOut {
    pub name: String,
    /// Result of every start point (index = decision point).
    pub starts: Vec<Seg>,
    pub stream: Vec<Fill>,
    /// Stream hourly (hour, realised $, marked $).
    pub hourly: Vec<(usize, f64, f64)>,
    pub rounds: Vec<RoundStat>,
    /// usage[hour][dim][option] of the greedy evaluation sessions (members counted).
    pub usage: Vec<[Vec<u64>; N_DIM]>,
    /// Calibration: per round (mean predicted max Q, mean realised 32-step return, n) on the stream states.
    pub calib: Vec<(usize, f64, f64, usize)>,
    pub timing: Timing,
    pub final_net: Option<Vec<f32>>,
    /// The stream result from the merged chain (must equal the stream session's own result).
    pub stream_seg: Seg,
    pub stream_own: Seg,
}

// ───────────────────────────── the arm ─────────────────────────────

pub struct Arm<'a> {
    pub(crate) e: &'a Env<'a>,
    pub(crate) dec: &'a Decisions,
    pub(crate) preds: &'a [f32],
    pub(crate) mf: Vec<f32>,
    pub(crate) cfg: ArmCfg,
    pub(crate) n: usize,
    pub(crate) t_first: i64,
    // evaluation
    pub(crate) cls: Vec<Cls>,
    pub(crate) parent: Vec<u32>,
    pub(crate) root_pos: Vec<u32>,
    pub(crate) nodes: Vec<Node>,
    pub(crate) start_node: Vec<u32>,
    pub(crate) strm: Sess,
    pub(crate) slog: VecLog,
    pub(crate) hourly: Vec<(usize, f64, f64)>,
    pub(crate) m_strm: Vec<f64>,
    pub(crate) v_strm: Vec<f32>,
    pub(crate) death_strm: Vec<u32>,
    pub(crate) usage: Vec<[Vec<u64>; N_DIM]>,
    // policy
    pub(crate) net: Net,
    pub(crate) target: Net,
    pub(crate) adam: Adam,
    pub(crate) rounds: Vec<RoundStat>,
    pub(crate) last_round_t: i64,
    pub(crate) last_closed: usize,
    // rollouts and replay
    pub(crate) rolls: Vec<Roll>,
    pub(crate) serial: u64,
    pub(crate) n_done: usize,
    pub(crate) slots: Vec<Slot>,
    pub(crate) p_off: Vec<u32>,
    pub(crate) p_n: Vec<u16>,
    pub(crate) p_gen: Vec<u32>,
    // scratch
    pub(crate) work: Work,
    pub(crate) xb: Vec<f32>,
    pub(crate) greedy: Vec<[u8; N_DIM]>,
    pub(crate) dd_tab: Vec<u32>,
    pub(crate) dd_map: Vec<u32>,
    pub(crate) xu: Vec<f32>,
    pub(crate) greedy_u: Vec<[u8; N_DIM]>,
    pub(crate) tm: Timing,
    pub(crate) table: Vec<u32>,
    pub(crate) hashes: Vec<u64>,
}

fn key_hash(k: &[u64; KEY_LEN]) -> u64 {
    let mut h = 0u64;
    for &x in k {
        h = (h.rotate_left(5) ^ x).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    h ^ (h >> 29)
}

impl<'a> Arm<'a> {
    pub fn new(e: &'a Env<'a>, dec: &'a Decisions, preds: &'a [f32], cfg: ArmCfg) -> Self {
        let n = e.n();
        let mut rng = Rng(cfg.seed);
        let net = Net::new(&mut rng);
        let n_hours = ((e.pts[n - 1].t - e.pts[0].t) / 3_600_000_000_000) as usize + 2;
        let mf = build_mf(dec, preds, e);
        for d in 1..n {
            assert!(
                e.pts[d].t > e.pts[d - 1].t,
                "decision times must increase strictly"
            );
        }
        Arm {
            e,
            dec,
            preds,
            mf,
            n,
            t_first: e.pts[0].t,
            cls: Vec::new(),
            parent: vec![NONE; n],
            root_pos: vec![NONE; n],
            nodes: Vec::new(),
            start_node: vec![NONE; n],
            strm: Sess::flat(),
            slog: VecLog::default(),
            hourly: Vec::new(),
            m_strm: vec![0.0; n],
            v_strm: vec![f32::NAN; n],
            death_strm: vec![0; n],
            usage: (0..n_hours)
                .map(|_| std::array::from_fn(|d| vec![0u64; DIMS[d]]))
                .collect(),
            target: net.clone(),
            net,
            adam: Adam::new(),
            rounds: Vec::new(),
            last_round_t: i64::MIN / 2,
            last_closed: 0,
            rolls: Vec::new(),
            serial: 0,
            n_done: 0,
            slots: Vec::new(),
            p_off: vec![0; n],
            p_n: vec![0; n],
            p_gen: vec![0; n],
            work: Work::default(),
            xb: Vec::new(),
            greedy: Vec::new(),
            dd_tab: Vec::new(),
            dd_map: Vec::new(),
            xu: Vec::new(),
            greedy_u: Vec::new(),
            tm: Timing::default(),
            table: Vec::new(),
            hashes: Vec::new(),
            cfg,
        }
    }

    fn is_rl(&self) -> bool {
        self.cfg.rule.is_none()
    }

    fn find(&mut self, mut i: u32) -> u32 {
        while self.parent[i as usize] != i {
            let p = self.parent[i as usize];
            self.parent[i as usize] = self.parent[p as usize];
            i = self.parent[i as usize];
        }
        i
    }

    // ─────────────── merging ───────────────

    fn merge(&mut self, d: usize) {
        if !self.cfg.merge || self.cls.len() < 2 {
            return;
        }
        let floor = self.e.pts[d].ia;
        let nc = self.cls.len();
        let cap = (2 * nc + 2).next_power_of_two();
        self.table.clear();
        self.table.resize(cap, NONE);
        self.hashes.clear();
        let mask = cap - 1;
        let mut dead = vec![false; nc];
        let mut branched = vec![false; nc];
        let mut any = false;
        let last_px = self.e.pts[d].last_px;
        for i in 0..nc {
            let key = self.cls[i].s.key(floor);
            let h = key_hash(&key);
            self.hashes.push(h);
            let mut slot = h as usize & mask;
            loop {
                let j = self.table[slot];
                if j == NONE {
                    self.table[slot] = i as u32;
                    break;
                }
                let j = j as usize;
                if self.hashes[j] == h && self.cls[j].s.key(floor) == key {
                    // absorb class i into class j (j < i: the smaller start index survives)
                    if !branched[j] {
                        let c = self.nodes.len() as u32;
                        self.nodes.push(Node {
                            seg: Seg::default(),
                            next: NONE,
                        });
                        let cj = &mut self.cls[j];
                        self.nodes[cj.node as usize] = Node {
                            seg: cj.s.seg,
                            next: c,
                        };
                        cj.node = c;
                        cj.s.seg = Seg::default();
                        let u = cj.s.open_pnl(last_px);
                        cj.s.seg.observe(u);
                        branched[j] = true;
                    }
                    let (ci_node, ci_seg, ci_members, ci_root) = {
                        let ci = &self.cls[i];
                        (ci.node, ci.s.seg, ci.members, ci.root)
                    };
                    let jn = self.cls[j].node;
                    self.nodes[ci_node as usize] = Node {
                        seg: ci_seg,
                        next: jn,
                    };
                    self.cls[j].members += ci_members;
                    let rj = self.cls[j].root;
                    self.parent[ci_root as usize] = rj;
                    dead[i] = true;
                    any = true;
                    break;
                }
                slot = (slot + 1) & mask;
            }
        }
        if any {
            let mut w = 0;
            for r in 0..nc {
                if !dead[r] {
                    if w != r {
                        self.cls.swap(w, r);
                    }
                    self.root_pos[self.cls[w].root as usize] = w as u32;
                    w += 1;
                }
            }
            self.cls.truncate(w);
        }
    }

    // ─────────────── one decision point ───────────────

    pub fn step(&mut self, d: usize) {
        let e = self.e;
        let p = e.pts[d];
        let rl = self.is_rl();
        if rl {
            self.maybe_round(d);
        }
        let t1 = cpu();
        // phase A: everything open advances to t_d
        if d > 0 {
            let wa = e.win_a(d);
            for c in self.cls.iter_mut() {
                c.s.scan(e, &wa, &mut NoLog);
            }
            self.strm.scan(e, &wa, &mut self.slog);
            for r in self.rolls.iter_mut() {
                r.s.scan(e, &wa, &mut NoLog);
            }
        }
        // the new start
        let node = self.nodes.len() as u32;
        self.nodes.push(Node {
            seg: Seg::default(),
            next: NONE,
        });
        self.start_node[d] = node;
        self.parent[d] = d as u32;
        self.root_pos[d] = self.cls.len() as u32;
        self.cls.push(Cls {
            s: Sess::flat(),
            members: 1,
            node,
            root: d as u32,
        });
        self.slog.d = d as u32;
        for c in self.cls.iter_mut() {
            c.s.checkpoint(e, d, &mut NoLog);
        }
        self.strm.checkpoint(e, d, &mut self.slog);
        for r in self.rolls.iter_mut() {
            r.s.checkpoint(e, d, &mut NoLog);
        }
        self.m_strm[d] = self.strm.marked(p.last_px);
        self.death_strm[d] = self.strm.seg.deaths;
        let t2 = cpu();
        self.tm.s[0] += t2 - t1;
        self.merge(d);
        self.tm.cls_steps += self.cls.len() as u64;
        self.tm.unmerged_steps += d as u64 + 1;
        let t3 = cpu();
        self.tm.s[1] += t3 - t2;
        if rl {
            self.rollout_book(d);
        }
        let t4 = cpu();
        self.tm.s[2] += t4 - t3;
        // observation rows: classes, stream, rollouts
        let (nc, nr) = (self.cls.len(), self.rolls.len());
        let rows = nc + 1 + nr;
        let net_on = rl && (self.cfg.force_net || !self.rounds.is_empty());
        let mut acts_idx: Vec<[u8; N_DIM]> = Vec::new();
        let mut v_stream = f32::NAN;
        if rl {
            self.xb.resize(rows * N_IN, 0.0);
            let mfp = &self.mf[d * N_MKT..(d + 1) * N_MKT];
            for r in 0..rows {
                let s = if r < nc {
                    &self.cls[r].s
                } else if r == nc {
                    &self.strm
                } else {
                    &self.rolls[r - nc - 1].s
                };
                // the market part is shared by every row (`forward_shared`); only the own part is stored
                s.own_feat(e, d, &mut self.xb[r * N_IN + N_MKT..(r + 1) * N_IN]);
            }
            let t5 = cpu();
            self.tm.s[3] += t5 - t4;
            self.greedy.clear();
            if net_on {
                // identical own-state rows give identical outputs (the market part is shared by all rows): every distinct
                // row goes through the network once
                const CH: usize = 192;
                let cap = (2 * rows).next_power_of_two().max(16);
                self.dd_tab.clear();
                self.dd_tab.resize(cap, NONE);
                self.dd_map.clear();
                self.xu.clear();
                let mut nu = 0usize;
                for r in 0..rows {
                    let row = &self.xb[r * N_IN..(r + 1) * N_IN];
                    let mut h = 0u64;
                    for &x in &row[N_MKT..] {
                        h = (h.rotate_left(5) ^ x.to_bits() as u64)
                            .wrapping_mul(0x517c_c1b7_2722_0a95);
                    }
                    let mut sl = (h ^ (h >> 29)) as usize & (cap - 1);
                    let u = loop {
                        let c = self.dd_tab[sl];
                        if c == NONE {
                            self.dd_tab[sl] = nu as u32;
                            self.xu.extend_from_slice(row);
                            nu += 1;
                            break nu - 1;
                        }
                        let cu = c as usize;
                        if self.xu[cu * N_IN + N_MKT..(cu + 1) * N_IN] == row[N_MKT..] {
                            break cu;
                        }
                        sl = (sl + 1) & (cap - 1);
                    };
                    self.dd_map.push(u as u32);
                }
                self.greedy_u.clear();
                let su = self.dd_map[nc] as usize;
                let mut r0 = 0;
                while r0 < nu {
                    let m = (nu - r0).min(CH);
                    net::forward_shared(
                        &self.net.p,
                        mfp,
                        &self.xu[r0 * N_IN..(r0 + m) * N_IN],
                        m,
                        &mut self.work,
                    );
                    for i in 0..m {
                        let o = &self.work.o[i * N_OUT_PAD..(i + 1) * N_OUT_PAD];
                        self.greedy_u.push(net::greedy(o));
                        if r0 + i == su {
                            v_stream = net::q_max(o);
                        }
                    }
                    r0 += m;
                }
                for r in 0..rows {
                    let g = self.greedy_u[self.dd_map[r] as usize];
                    self.greedy.push(g);
                }
                self.tm.rows += rows as u64;
                self.tm.uniq_rows += nu as u64;
            } else {
                self.greedy.resize(rows, FLAT_ACT);
            }
            self.v_strm[d] = v_stream;
            acts_idx = self.greedy.clone();
            self.tm.s[4] += cpu() - t5;
        }
        let t6 = cpu();
        // usage of the greedy evaluation sessions per hour
        let hour = ((p.t - self.t_first) / 3_600_000_000_000) as usize;
        // actions of the classes and the stream (a rule gives one action for all of them)
        let mut acts: Vec<Act> = Vec::with_capacity(nc + 1);
        if rl {
            for a in acts_idx.iter().take(nc + 1) {
                acts.push(decode(a));
            }
        } else {
            let pr = &self.preds[d * N_PRED..(d + 1) * N_PRED];
            let a = rule_action(
                self.cfg.rule.expect("rule"),
                d,
                self.dec.feat[d * NF + 3],
                pr,
                p.sig,
                hour,
                self.cfg.marg.as_deref(),
            );
            acts.resize(nc + 1, a);
        }
        if rl {
            for r in 0..nc {
                let m = self.cls[r].members as u64;
                for dim in 0..N_DIM {
                    self.usage[hour][dim][acts_idx[r][dim] as usize] += m;
                }
            }
        }
        // phase B and the action
        let wb = e.win_b(d);
        for (c, a) in self.cls.iter_mut().zip(&acts) {
            c.s.run_pending(e, &mut NoLog);
            c.s.scan(e, &wb, &mut NoLog);
            c.s.act(e, d, a, &mut NoLog);
        }
        self.strm.run_pending(e, &mut self.slog);
        self.strm.scan(e, &wb, &mut self.slog);
        self.strm.act(e, d, &acts[nc], &mut self.slog);
        if rl {
            self.roll_act(d, nc, &acts_idx);
        }
        self.tm.s[5] += cpu() - t6;
        self.tm.points += 1;
        // stream hourly equity
        let hh = hour;
        if self.hourly.last().map(|x| x.0 != hh).unwrap_or(true) {
            self.hourly.push((hh, self.strm.seg.d_eq, self.m_strm[d]));
        }
    }

    // ─────────────── rollouts ───────────────

    fn finalize(slots: &mut [Slot], mut head: u32, d: u32, boot: Option<&[f32]>) -> usize {
        let mut n = 0;
        while head != NONE {
            n += 1;
            let s = &mut slots[head as usize];
            s.closed_d = d;
            match boot {
                Some(o) => {
                    s.boot_own.copy_from_slice(o);
                    s.state = 1;
                }
                None => s.state = 2,
            }
            head = s.next;
        }
        n
    }

    /// Rewards of the rollouts, their closing (death, length), the spawn of this point's K rollouts.
    fn rollout_book(&mut self, d: usize) {
        let e = self.e;
        let p = e.pts[d];
        // rewards and closes
        let mut own = [0f32; N_OWN];
        let mut i = 0;
        while i < self.rolls.len() {
            let r = &mut self.rolls[i];
            let m_now = r.s.marked(p.last_px);
            let rew = ((m_now - r.m_prev) / 100.0) as f32;
            let mut h = r.pend;
            while h != NONE {
                self.slots[h as usize].g += rew;
                h = self.slots[h as usize].next;
            }
            let died = r.s.seg.deaths > r.deaths;
            if died {
                self.n_done += Self::finalize(&mut self.slots, r.pend, d as u32, None);
                self.rolls.swap_remove(i);
            } else if r.steps as usize >= ROLL_LEN {
                r.s.own_feat(e, d, &mut own);
                self.n_done += Self::finalize(&mut self.slots, r.pend, d as u32, Some(&own));
                self.rolls.swap_remove(i);
            } else {
                r.m_prev = m_now;
                i += 1;
            }
        }
        // spawn K rollouts from uniformly drawn started sessions (the draw is over the starts, so merged and unmerged
        // evaluation give the same rollouts)
        for k in 0..K_ROLL {
            let u = keyed_unif(self.cfg.seed, d as u64, TAG_START ^ (k as u64) << 16);
            let st = ((u * (d + 1) as f64) as usize).min(d) as u32;
            let root = self.find(st);
            let pos = self.root_pos[root as usize] as usize;
            let mut s = self.cls[pos].s;
            s.seg = Seg::default();
            let m0 = s.open_pnl(p.last_px);
            s.seg.observe(m0);
            self.serial += 1;
            self.rolls.push(Roll {
                s,
                steps: 0,
                m_prev: m0,
                deaths: 0,
                pend: NONE,
                serial: self.serial,
            });
        }
    }

    /// ε-greedy actions of the rollouts at d, the reservoir selection, the slots, phase B and the action.
    fn roll_act(&mut self, d: usize, nc: usize, greedy: &[[u8; N_DIM]]) {
        let e = self.e;
        let nr = self.rolls.len();
        self.p_gen[d] = nr as u32;
        self.p_off[d] = self.slots.len() as u32;
        // keyed partial Fisher–Yates: RESERVOIR of the nr transitions of this point
        let mut idx: Vec<u32> = (0..nr as u32).collect();
        let take = RESERVOIR.min(nr);
        let mut sel = vec![false; nr];
        for j in 0..take {
            let u = keyed_unif(self.cfg.seed, d as u64, TAG_SEL ^ (j as u64) << 16);
            let pick = j + ((u * (nr - j) as f64) as usize).min(nr - j - 1);
            idx.swap(j, pick);
            sel[idx[j] as usize] = true;
        }
        let wb = e.win_b(d);
        for i in 0..nr {
            let row = nc + 1 + i;
            let mut a = greedy[row];
            let ser = self.rolls[i].serial;
            let mut explore = false;
            for dim in 0..N_DIM {
                let key = self.cfg.seed ^ ser.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if keyed_unif(key, d as u64, TAG_EPS ^ (dim as u64) << 16) < EPS_EXPLORE {
                    let u = keyed_unif(key, d as u64, TAG_EPS ^ ((dim as u64) << 16) ^ 0xFFFF);
                    a[dim] = ((u * DIMS[dim] as f64) as usize).min(DIMS[dim] - 1) as u8;
                    explore = true;
                }
            }
            let own: [f32; N_OWN] = self.xb[row * N_IN + N_MKT..(row + 1) * N_IN]
                .try_into()
                .expect("own features");
            let r = &mut self.rolls[i];
            if explore && r.pend != NONE {
                self.n_done += Self::finalize(&mut self.slots, r.pend, d as u32, Some(&own));
                r.pend = NONE;
            }
            if sel[i] {
                let id = self.slots.len() as u32;
                self.slots.push(Slot {
                    own,
                    act: a,
                    g: 0.0,
                    closed_d: NONE,
                    boot_own: [0.0; N_OWN],
                    state: 0,
                    next: r.pend,
                });
                r.pend = id;
            }
            let act = decode(&a);
            r.s.run_pending(e, &mut NoLog);
            r.s.scan(e, &wb, &mut NoLog);
            r.s.act(e, d, &act, &mut NoLog);
            r.steps += 1;
            self.tm.roll_steps += 1;
        }
        self.p_n[d] = (self.slots.len() as u32 - self.p_off[d]) as u16;
    }

    // ─────────────── update rounds ───────────────

    fn maybe_round(&mut self, d: usize) {
        let closed = d.saturating_sub(1);
        let new_pts = closed - self.last_closed;
        let t = self.e.pts[d].t;
        if new_pts < ROUND_POINTS
            || (!self.rounds.is_empty() && t - self.last_round_t < ROUND_GAP_NS)
            || self.n_done < 256
        {
            return;
        }
        let gen: u64 = self.p_gen[self.last_closed..closed]
            .iter()
            .map(|&x| x as u64)
            .sum();
        let t0 = cpu();
        let st = self.train_round(d, new_pts, gen);
        self.tm.s[6] += cpu() - t0;
        if let Some(st) = st {
            self.last_round_t = t;
            self.last_closed = closed;
            if let Some(dir) = &self.cfg.save_weights {
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(dir.join("weights.bin"))
                {
                    let mut b = Vec::with_capacity(16 + 4 * N_PARAM);
                    b.extend_from_slice(&(st.round as u64).to_le_bytes());
                    b.extend_from_slice(&t.to_le_bytes());
                    for v in &self.net.p {
                        b.extend_from_slice(&v.to_le_bytes());
                    }
                    let _ = f.write_all(&b);
                }
            }
            self.rounds.push(st);
        }
    }

    /// One round: `max(MIN_STEPS, ⌈generated / BATCH⌉)` Double-DQN steps on batches drawn uniformly over the closed
    /// decision points, then uniformly inside the reservoir (only transitions realised strictly before t_d).
    pub(crate) fn train_round(&mut self, d: usize, new_pts: usize, gen: u64) -> Option<RoundStat> {
        let e = self.e;
        let steps = MIN_STEPS.max(gen.div_ceil(BATCH as u64) as usize);
        let limit = d.saturating_sub(1); // points 0..limit are closed strictly before t_d
        let mut rng = Rng(self.cfg.seed
            ^ (self.rounds.len() as u64 + 1).wrapping_mul(0x9E37_79B9)
            ^ TAG_TRAIN);
        let mut x = vec![0f32; BATCH * N_IN];
        let mut x2 = vec![0f32; BATCH * N_IN];
        let mut acts = vec![[0u8; N_DIM]; BATCH];
        let mut gret = vec![0f32; BATCH];
        let mut term = vec![false; BATCH];
        let mut bufs = StepBufs::default();
        let tab_tg = HeadTab::new(&self.target.p);
        let t0 = cpu();
        let (mut loss, mut sq, mut sy, mut satd) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        let mut done_steps = 0;
        let mut tm = [0f64; 6];
        for _ in 0..steps {
            let mut cnt = 0;
            let mut tries = 0usize;
            while cnt < BATCH {
                tries += 1;
                if tries > 200 * BATCH {
                    break;
                }
                let pt = rng.below(limit.max(1));
                let np = self.p_n[pt] as usize;
                if np == 0 {
                    continue;
                }
                let sl = &self.slots[self.p_off[pt] as usize + rng.below(np)];
                if sl.state == 0 || sl.closed_d as usize >= d {
                    continue;
                }
                assert!(
                    e.pts[sl.closed_d as usize].t < e.pts[d].t,
                    "a transition closed at or after the round time was drawn"
                );
                x[cnt * N_IN..cnt * N_IN + N_MKT]
                    .copy_from_slice(&self.mf[pt * N_MKT..(pt + 1) * N_MKT]);
                x[cnt * N_IN + N_MKT..(cnt + 1) * N_IN].copy_from_slice(&sl.own);
                let cd = sl.closed_d as usize;
                x2[cnt * N_IN..cnt * N_IN + N_MKT]
                    .copy_from_slice(&self.mf[cd * N_MKT..(cd + 1) * N_MKT]);
                x2[cnt * N_IN + N_MKT..(cnt + 1) * N_IN].copy_from_slice(&sl.boot_own);
                acts[cnt] = sl.act;
                gret[cnt] = sl.g;
                term[cnt] = sl.state == 2;
                cnt += 1;
            }
            if cnt < BATCH {
                break;
            }
            let b = Batch {
                x: &x,
                x2: &x2,
                acts: &acts,
                gret: &gret,
                term: &term,
            };
            let st = train_step(
                &mut self.net,
                &self.target,
                &tab_tg,
                &mut self.adam,
                &b,
                &mut bufs,
                &mut tm,
            );
            loss += st[0];
            sq += st[1];
            sy += st[2];
            satd += st[3];
            done_steps += 1;
        }
        self.tm.grad_steps += done_steps as u64;
        for k in 0..6 {
            self.tm.step_s[k] += tm[k];
        }
        break_round(self, d, new_pts, gen, done_steps, loss, sq, sy, satd, t0)
    }

    // ─────────────── finish ───────────────

    pub fn finish(mut self) -> ArmOut {
        let e = self.e;
        for c in self.cls.iter_mut() {
            c.s.finish(e, &mut NoLog);
            self.nodes[c.node as usize] = Node {
                seg: c.s.seg,
                next: NONE,
            };
        }
        self.strm.finish(e, &mut self.slog);
        let stream_own = self.strm.seg;
        // resolve every stretch chain: node ids grow along a chain
        let nn = self.nodes.len();
        let mut total: Vec<Seg> = vec![Seg::default(); nn];
        for i in (0..nn).rev() {
            let nd = &self.nodes[i];
            total[i] = if nd.next == NONE {
                nd.seg
            } else {
                nd.seg.then(&total[nd.next as usize])
            };
        }
        let starts: Vec<Seg> = (0..self.n)
            .map(|d| total[self.start_node[d] as usize])
            .collect();
        // calibration of the value head on the stream states: realised 32-step return per round
        let mut calib = Vec::new();
        if !self.rounds.is_empty() {
            let mut bounds: Vec<usize> = self.rounds.iter().map(|r| r.d).collect();
            bounds.push(self.n);
            for r in 0..self.rounds.len() {
                let (mut sp, mut sr, mut cnt) = (0.0f64, 0.0f64, 0usize);
                for d in bounds[r]..bounds[r + 1] {
                    let d2 = d + ROLL_LEN;
                    if d2 >= self.n || !self.v_strm[d].is_finite() {
                        continue;
                    }
                    // the realised return stops at the first death inside the horizon (terminal)
                    let mut end = d2;
                    for k in d + 1..=d2 {
                        if self.death_strm[k] > self.death_strm[d] {
                            end = k;
                            break;
                        }
                    }
                    sp += self.v_strm[d] as f64;
                    sr += (self.m_strm[end] - self.m_strm[d]) / 100.0;
                    cnt += 1;
                }
                if cnt > 0 {
                    calib.push((r, sp / cnt as f64, sr / cnt as f64, cnt));
                }
            }
        }
        let stream_seg = starts[0];
        ArmOut {
            name: self.cfg.name.clone(),
            starts,
            stream: std::mem::take(&mut self.slog.v),
            hourly: std::mem::take(&mut self.hourly),
            rounds: std::mem::take(&mut self.rounds),
            usage: std::mem::take(&mut self.usage),
            calib,
            timing: self.tm.clone(),
            final_net: if self.is_rl() {
                Some(self.net.p.clone())
            } else {
                None
            },
            stream_seg,
            stream_own,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn break_round(
    a: &mut Arm,
    d: usize,
    new_pts: usize,
    gen: u64,
    steps: usize,
    loss: f64,
    sq: f64,
    sy: f64,
    satd: f64,
    t0: f64,
) -> Option<RoundStat> {
    if steps == 0 {
        return None;
    }
    a.target = a.net.clone();
    let rows = (steps * BATCH) as f64;
    Some(RoundStat {
        round: a.rounds.len() + 1,
        d,
        t: a.e.pts[d].t,
        new_points: new_pts,
        generated: gen,
        steps,
        loss: loss / rows,
        mean_q: sq / rows,
        mean_y: sy / rows,
        mean_abs_td: satd / rows,
        ms: (cpu() - t0) * 1e3,
    })
}

/// Run one arm over the first `max_points` decision points (all when None).
pub fn run_arm<'a>(
    e: &'a Env<'a>,
    dec: &'a Decisions,
    preds: &'a [f32],
    cfg: ArmCfg,
    log_every: usize,
) -> ArmOut {
    let t0 = Instant::now();
    let c0 = cpu();
    let name = cfg.name.clone();
    let mut arm = Arm::new(e, dec, preds, cfg);
    let n = arm.n;
    for d in 0..n {
        arm.step(d);
        if log_every > 0 && d % log_every == 0 && d > 0 {
            eprintln!(
                "[{}] point {}/{}: {} classes, {} rollouts, {} rounds, {:.0} s",
                name,
                d,
                n,
                arm.cls.len(),
                arm.rolls.len(),
                arm.rounds.len(),
                t0.elapsed().as_secs_f64()
            );
        }
    }
    arm.tm.cpu_s = cpu() - c0;
    arm.finish()
}

/// Exposure-kind labels for the CSV header.
pub fn kind_header() -> String {
    super::env::KIND_NAMES
        .iter()
        .map(|k| format!("pnl_{k}"))
        .collect::<Vec<_>>()
        .join(",")
}

pub const _NK: usize = NK;
