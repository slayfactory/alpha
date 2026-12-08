//! RL arms (amendment 4 PS-1253, 4a PS-1254, 5 PS-1255): RL-A is RL alone on frame A's template; RL-C is LightGBM,
//! the frame and RL together (the current B frame's template, LightGBM predictions and the frame id in the observation).
//! LOCKSTEP: every run of an arm is an environment on ONE replay clock; one shared Double-DQN learner per arm and seed.
//! The transition of decision point d (all runs) closes when the clock reaches the next decision point t_{d+1}; an update
//! round at decision point D uses only transitions closed before t_D (assert) and fires when ≥ 200 newly closed unique
//! decision points AND ≥ 30 min of clock since the last round (amendment 6); the batch samples a decision point uniformly, then a run uniformly among those alive there.
#![allow(clippy::needless_range_loop)]

use super::label::{simulate, Outcome, LAT_NS, R_FLOOR, UNIT_USD};
use super::label::{KIND_LIQ, KIND_STOP};
use super::pass::{NF, NS_MIN};
use super::runs::{frame_a, Ctx, Frame, Preds, Rng, RunRes, Scores, TradeRec, KIND_DEATH};

pub const N_ACT: usize = 5;
pub const A_SIT: usize = 0;
pub const A_LONG: usize = 1;
pub const A_SHORT: usize = 2;
pub const A_EXIT: usize = 3;
pub const A_ADD: usize = 4;
const HID: usize = 64;
const N_ET: usize = 12;
const N_OWN: usize = 6;
const N_FRAME_IN: usize = 129;

/// Learner hyper-parameters (fixed in PS-1253 §5).
pub const LR: f32 = 1e-3;
pub const BATCH: usize = 256;
pub const ROUND_EVERY: usize = 200;
/// Deviation 08.12: replay keeps every closed decision point of the last 20k; older ones 1-in-4 with weight 4.
pub const REPLAY_RECENT: usize = 20_000;

/// The fixed 1-in-4 subsample of decision ids (seed 965), identical to `keep_mask` in `tools/pump/tk965_fit.py`.
pub fn keep_old(d: usize) -> bool {
    let mut x = (d as u64 ^ 965).wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (x ^ (x >> 31)).is_multiple_of(4)
}
/// Amendment 6: ≥ 30 min of clock between update rounds.
pub const ROUND_GAP_NS: i64 = 30 * 60 * 1_000_000_000;
pub const STEPS_PER_ROUND: usize = 50;
pub const HALF_LIFE_NS: f64 = 60.0 * NS_MIN as f64;
pub const EPS0: f64 = 0.2;
pub const EPS1: f64 = 0.02;
pub const EPS_DECAY_NS: i64 = 6 * 60 * NS_MIN;

// ───────────────────────────── MLP + Adam ─────────────────────────────

#[derive(Clone)]
pub struct Mlp {
    pub n_in: usize,
    /// w1 [n_in × HID], b1, w2 [HID × HID], b2, w3 [HID × N_ACT], b3 — one flat parameter vector.
    pub p: Vec<f32>,
}

struct Adam {
    m: Vec<f32>,
    v: Vec<f32>,
    t: i32,
}

impl Mlp {
    fn sizes(n_in: usize) -> [usize; 6] {
        [n_in * HID, HID, HID * HID, HID, HID * N_ACT, N_ACT]
    }

    pub fn new(n_in: usize, rng: &mut Rng) -> Self {
        let s = Self::sizes(n_in);
        let mut p = Vec::with_capacity(s.iter().sum());
        for (k, &len) in s.iter().enumerate() {
            let fan_in = [n_in, 1, HID, 1, HID, 1][k] as f64;
            let lim = if k % 2 == 0 {
                (6.0 / fan_in).sqrt()
            } else {
                0.0
            };
            for _ in 0..len {
                p.push(((rng.unif() * 2.0 - 1.0) * lim) as f32);
            }
        }
        Mlp { n_in, p }
    }

    fn offs(&self) -> [usize; 6] {
        let s = Self::sizes(self.n_in);
        let mut o = [0; 6];
        for k in 1..6 {
            o[k] = o[k - 1] + s[k - 1];
        }
        o
    }

    /// Q values of one observation; also returns the hidden activations (for backprop).
    fn fwd(&self, x: &[f32], h1: &mut [f32; HID], h2: &mut [f32; HID]) -> [f32; N_ACT] {
        let o = self.offs();
        let p = &self.p;
        for j in 0..HID {
            h1[j] = p[o[1] + j];
        }
        for (i, &xi) in x.iter().enumerate() {
            if xi != 0.0 {
                let w = &p[o[0] + i * HID..o[0] + (i + 1) * HID];
                for j in 0..HID {
                    h1[j] += xi * w[j];
                }
            }
        }
        for v in h1.iter_mut() {
            *v = v.max(0.0);
        }
        for j in 0..HID {
            h2[j] = p[o[3] + j];
        }
        for i in 0..HID {
            let a = h1[i];
            if a != 0.0 {
                let w = &p[o[2] + i * HID..o[2] + (i + 1) * HID];
                for j in 0..HID {
                    h2[j] += a * w[j];
                }
            }
        }
        for v in h2.iter_mut() {
            *v = v.max(0.0);
        }
        let mut q = [0f32; N_ACT];
        for (a, qa) in q.iter_mut().enumerate() {
            *qa = p[o[5] + a];
        }
        for i in 0..HID {
            let a = h2[i];
            if a != 0.0 {
                for (k, qk) in q.iter_mut().enumerate() {
                    *qk += a * p[o[4] + i * N_ACT + k];
                }
            }
        }
        q
    }

    pub fn q(&self, x: &[f32]) -> [f32; N_ACT] {
        let (mut h1, mut h2) = ([0f32; HID], [0f32; HID]);
        self.fwd(x, &mut h1, &mut h2)
    }

    /// Accumulate the gradient of 0.5·huber(q[a] − y) into g.
    fn backward(&self, x: &[f32], a: usize, y: f32, g: &mut [f32]) {
        let o = self.offs();
        let p = &self.p;
        let (mut h1, mut h2) = ([0f32; HID], [0f32; HID]);
        let q = self.fwd(x, &mut h1, &mut h2);
        let dq = (q[a] - y).clamp(-1.0, 1.0); // Huber, δ = 1
        g[o[5] + a] += dq;
        let mut d2 = [0f32; HID];
        for i in 0..HID {
            g[o[4] + i * N_ACT + a] += h2[i] * dq;
            d2[i] = if h2[i] > 0.0 {
                p[o[4] + i * N_ACT + a] * dq
            } else {
                0.0
            };
        }
        let mut d1 = [0f32; HID];
        for i in 0..HID {
            if h1[i] == 0.0 {
                continue;
            }
            let w = &p[o[2] + i * HID..o[2] + (i + 1) * HID];
            let gw = &mut g[o[2] + i * HID..o[2] + (i + 1) * HID];
            let mut s = 0.0;
            for j in 0..HID {
                gw[j] += h1[i] * d2[j];
                s += w[j] * d2[j];
            }
            d1[i] = s;
        }
        for j in 0..HID {
            g[o[3] + j] += d2[j];
            g[o[1] + j] += d1[j];
        }
        for (i, &xi) in x.iter().enumerate() {
            if xi != 0.0 {
                let gw = &mut g[o[0] + i * HID..o[0] + (i + 1) * HID];
                for j in 0..HID {
                    gw[j] += xi * d1[j];
                }
            }
        }
    }

    fn adam(&mut self, g: &[f32], st: &mut Adam, n: f32) {
        st.t += 1;
        let (b1, b2, eps) = (0.9f32, 0.999f32, 1e-8f32);
        let c1 = 1.0 - b1.powi(st.t);
        let c2 = 1.0 - b2.powi(st.t);
        for k in 0..self.p.len() {
            let gk = g[k] / n;
            st.m[k] = b1 * st.m[k] + (1.0 - b1) * gk;
            st.v[k] = b2 * st.v[k] + (1.0 - b2) * gk * gk;
            self.p[k] -= LR * (st.m[k] / c1) / ((st.v[k] / c2).sqrt() + eps);
        }
    }
}

// ───────────────────────────── observation ─────────────────────────────

/// Causal standardisation of the shared features: running mean / variance over decision points already passed.
struct Norm {
    n: f64,
    mean: Vec<f64>,
    m2: Vec<f64>,
}

impl Norm {
    fn new() -> Self {
        Norm {
            n: 0.0,
            mean: vec![0.0; NF],
            m2: vec![0.0; NF],
        }
    }
    fn push(&mut self, f: &[f32]) {
        self.n += 1.0;
        for j in 0..NF {
            let x = f[j] as f64;
            if !x.is_finite() {
                continue;
            }
            let d = x - self.mean[j];
            self.mean[j] += d / self.n;
            self.m2[j] += d * (x - self.mean[j]);
        }
    }
    fn z(&self, j: usize, x: f32) -> f32 {
        if !x.is_finite() || self.n < 2.0 {
            return 0.0;
        }
        let sd = (self.m2[j] / (self.n - 1.0)).sqrt();
        if sd <= 0.0 {
            return 0.0;
        }
        (((x as f64 - self.mean[j]) / sd).clamp(-5.0, 5.0)) as f32
    }
}

/// Own state of a run at a decision point (the stored part of a transition).
#[derive(Clone, Copy, Default)]
struct Own {
    s: [f32; N_OWN],
    pred: [f32; 2],
    frame_in: u8,
}

#[derive(Clone, Copy, Default)]
struct Entry {
    own: Own,
    act: u8,
    rew: f32,
}

// ───────────────────────────── environment (one run) ─────────────────────────────

struct Unit {
    o: Outcome,
    side: i64,
    d: usize,
    tmpl: usize,
}

struct Env {
    t_start: i64,
    eq: f64,
    peak: f64,
    glob_peak: f64,
    life: u32,
    frame: Frame,
    open: Vec<Unit>,
    last_order: i64,
    last_mv: f64,
    last_r: f64,
    res: RunRes,
    log: Option<Vec<TradeRec>>,
    entries: Vec<(u32, i8)>,
    next_hour: usize,
    death: Option<f64>,
}

pub struct ArmCfg<'a> {
    /// RL-C when Some: LightGBM predictions + the B frame schedule.
    pub c: Option<(&'a Preds, &'a Scores)>,
    pub seed: u64,
    pub placebo: bool,
    pub death: f64,
    pub threads: usize,
    pub thirds: [i64; 2],
    /// Update round cadence in closed unique decision points (PS-1254: 200; tests use fewer).
    pub round_every: usize,
    /// Minimum clock between update rounds (amendment 6: 30 min; tests use 0).
    pub round_gap_ns: i64,
}

impl Env {
    fn new(
        ctx: &Ctx,
        _d0: usize,
        t_start: i64,
        frame: Frame,
        death: Option<f64>,
        log: bool,
    ) -> Self {
        let n_hours = ((ctx.w1_ns - t_start) / (60 * NS_MIN) + 1).max(1) as usize;
        Env {
            t_start,
            eq: 0.0,
            peak: 0.0,
            glob_peak: 0.0,
            life: 0,
            frame,
            open: Vec::new(),
            last_order: i64::MIN / 2,
            last_mv: 0.0,
            last_r: 1.0,
            res: RunRes {
                start_ns: t_start,
                first_death_ns: i64::MAX,
                entries_by_hour: vec![0; n_hours],
                eq_hourly: vec![0.0; n_hours],
                ..Default::default()
            },
            log: if log { Some(Vec::new()) } else { None },
            entries: Vec::new(),
            next_hour: 1,
            death,
        }
    }

    fn third(b: [i64; 2], t: i64) -> usize {
        if t < b[0] {
            0
        } else if t < b[1] {
            1
        } else {
            2
        }
    }

    fn book(&mut self, u: &Unit, net: f64, t_out: i64, kind: u8, tb: [i64; 2]) {
        self.eq += net;
        self.res.pnl += net;
        self.res.trades += 1;
        self.res.expo_h += u.o.expo_h as f64;
        self.res.thirds[Self::third(tb, t_out)] += net;
        if let Some(l) = self.log.as_mut() {
            l.push(TradeRec {
                d: u.d as u32,
                t_in: u.o.first_ns,
                t_out,
                side: u.side as i8,
                tmpl: u.tmpl as u16,
                frame: self.frame.id as u16,
                size: 1.0,
                net: net as f32,
                r_usd: u.o.r_usd,
                kind,
                life: self.life as u16,
                expo_h: u.o.expo_h,
            });
        }
    }

    fn mark(&self, ctx: &Ctx, t: i64) -> f64 {
        let px = ctx.m.px_before(t) as f64;
        self.eq
            + self
                .open
                .iter()
                .filter(|u| u.o.first_ns <= t)
                .map(|u| u.o.mark(u.side, t, px))
                .sum::<f64>()
    }

    fn close_all(&mut self, ctx: &Ctx, q: i64, kind: u8, tb: [i64; 2]) {
        for u in std::mem::take(&mut self.open) {
            if u.o.first_ns > q {
                continue;
            }
            if u.o.last_ns <= q {
                self.book(&u, u.o.net_usd as f64, u.o.last_ns, u.o.kind, tb);
            } else {
                let (v, tx) = u.o.force_close(ctx.m, u.side, q);
                self.book(&u, v, tx, kind, tb);
            }
        }
    }

    /// Process unit closes before t (and death checks at each), then the death check at t. Returns the marked equity at t.
    fn advance(&mut self, ctx: &Ctx, t: i64, tb: [i64; 2], chooser: &dyn Fn(i64) -> Frame) -> f64 {
        loop {
            let k = (0..self.open.len())
                .filter(|&k| self.open[k].o.last_ns < t)
                .min_by_key(|&k| self.open[k].o.last_ns);
            let Some(k) = k else { break };
            let u = self.open.swap_remove(k);
            let te = u.o.last_ns;
            self.book(&u, u.o.net_usd as f64, te, u.o.kind, tb);
            self.death_check(ctx, te, tb, chooser);
        }
        while self.next_hour < self.res.eq_hourly.len()
            && self.t_start + self.next_hour as i64 * 60 * NS_MIN <= t
        {
            self.res.eq_hourly[self.next_hour] = self.eq as f32;
            self.next_hour += 1;
        }
        if !self.open.is_empty() {
            self.death_check(ctx, t, tb, chooser);
        }
        self.glob_peak = self.glob_peak.max(self.eq);
        self.res.max_dd = self.res.max_dd.max(self.glob_peak - self.eq);
        self.mark(ctx, t)
    }

    fn death_check(&mut self, ctx: &Ctx, t: i64, tb: [i64; 2], chooser: &dyn Fn(i64) -> Frame) {
        let Some(du) = self.death else { return };
        let mv = self.mark(ctx, t);
        self.peak = self.peak.max(mv);
        if self.peak - mv >= du {
            self.close_all(ctx, t + LAT_NS, KIND_DEATH, tb);
            self.life += 1;
            self.res.lives = self.life;
            if self.res.first_death_ns == i64::MAX {
                self.res.first_death_ns = t;
            }
            self.peak = self.eq;
            self.frame = chooser(t);
        }
    }

    /// Apply an action at decision d (time t). Invalid actions are no-ops.
    fn act(&mut self, ctx: &Ctx, d: usize, a: usize, tb: [i64; 2]) {
        let t = ctx.dec.t[d];
        if t - self.last_order < 1_000_000_000 || a == A_SIT {
            return;
        }
        let tm = self.frame.tmpl;
        match a {
            A_LONG | A_SHORT if self.open.is_empty() => {
                let side = if a == A_LONG { 1 } else { -1 };
                if let Some(o) = ctx.outs[tm][if side > 0 { 0 } else { 1 }]
                    .get(d)
                    .copied()
                    .flatten()
                {
                    self.open.push(Unit {
                        o,
                        side,
                        d,
                        tmpl: tm,
                    });
                    self.last_order = t;
                    self.entries.push((d as u32, side as i8));
                    if side > 0 {
                        self.res.entries_long += 1;
                    }
                    let h = ((t - self.t_start) / (60 * NS_MIN)) as usize;
                    if h < self.res.entries_by_hour.len() {
                        self.res.entries_by_hour[h] += 1;
                    }
                }
            }
            A_EXIT if !self.open.is_empty() => {
                self.close_all(ctx, t + LAT_NS, 0, tb);
                self.last_order = t;
            }
            A_ADD if !self.open.is_empty() && self.open.len() < 3 => {
                let side = self.open[0].side;
                let tmu = self.open[0].tmpl;
                if let Some(o) = simulate(
                    ctx.m,
                    t,
                    side,
                    ctx.dec.sigma5[d] as f64,
                    &ctx.tmpls[tmu],
                    UNIT_USD,
                ) {
                    self.open.push(Unit {
                        o,
                        side,
                        d,
                        tmpl: tmu,
                    });
                    self.last_order = t;
                }
            }
            _ => {}
        }
    }

    fn own(
        &self,
        ctx: &Ctx,
        d: usize,
        mv: f64,
        preds: Option<&Preds>,
        frame_slot: Option<usize>,
    ) -> Own {
        let t = ctx.dec.t[d];
        let n = self.open.len();
        let side = self.open.first().map(|u| u.side).unwrap_or(0);
        let r = self.r_now(ctx, d);
        let open_r = if n > 0 { (mv - self.eq) / r } else { 0.0 };
        let tin = self
            .open
            .first()
            .map(|u| (t - u.o.first_ns).max(0) as f64 / (60.0 * NS_MIN as f64))
            .unwrap_or(0.0);
        let dd = self
            .death
            .map(|du| (du - (self.peak - mv)) / du)
            .unwrap_or(1.0);
        let mut o = Own {
            s: [
                n as f32 / 3.0,
                side as f32,
                (open_r / 3.0).clamp(-3.0, 3.0) as f32,
                tin.min(5.0) as f32,
                dd as f32,
                ((self.life as f32) + 1.0).ln() / 3.0,
            ],
            ..Default::default()
        };
        if let Some(p) = preds {
            let tm = self.frame.tmpl;
            for s in 0..2 {
                let v = p.pred[2 * tm + s][d];
                o.pred[s] = if v.is_finite() {
                    (v / 3.0).clamp(-1.0, 1.0)
                } else {
                    0.0
                };
            }
            o.frame_in = frame_slot.unwrap_or(128) as u8;
        }
        o
    }

    /// R ($) for the reward: the open position's R, else 1 R of the current template at d.
    fn r_now(&self, ctx: &Ctx, d: usize) -> f64 {
        if let Some(u) = self.open.first() {
            return (u.o.r_usd as f64).max(1e-6);
        }
        let tp = ctx.tmpls[self.frame.tmpl];
        UNIT_USD * (tp.k_sl * ctx.dec.sigma5[d] as f64).max(R_FLOOR)
    }
}

fn obs(x: &mut Vec<f32>, norm: &Norm, feat: &[f32], et: u8, own: &Own, c: bool) {
    x.clear();
    for j in 0..NF {
        if j != 44 {
            x.push(norm.z(j, feat[j]));
        }
    }
    for k in 0..N_ET {
        x.push(if k == et as usize { 1.0 } else { 0.0 });
    }
    x.extend_from_slice(&own.s);
    if c {
        x.extend_from_slice(&own.pred);
        for k in 0..N_FRAME_IN {
            x.push(if k == own.frame_in as usize { 1.0 } else { 0.0 });
        }
    }
}

fn n_in(c: bool) -> usize {
    NF - 1 + N_ET + N_OWN + if c { 2 + N_FRAME_IN } else { 0 }
}

/// Result of one RL arm × seed.
pub struct ArmOut {
    pub runs: Vec<RunRes>,
    pub stream: Vec<TradeRec>,
    /// Per run: (decision, side) of every entry (for the matched baselines).
    pub entries: Vec<Vec<(u32, i8)>>,
    pub rounds: usize,
}

/// Run one RL arm in lockstep over all start points (+ one immortal stream env from the first start, not learning).
pub fn run_arm(ctx: &Ctx, starts: &[(usize, i64)], cfg: &ArmCfg) -> ArmOut {
    let c = cfg.c.is_some();
    let mut rng = Rng(cfg.seed);
    let mut net = Mlp::new(n_in(c), &mut rng);
    let mut target = net.clone();
    let mut adam = Adam {
        m: vec![0.0; net.p.len()],
        v: vec![0.0; net.p.len()],
        t: 0,
    };
    let chooser = |t: i64| -> Frame {
        match cfg.c {
            Some((_, sc)) => sc.best(t),
            None => frame_a(),
        }
    };
    let slot = |f: &Frame| -> Option<usize> {
        cfg.c
            .map(|(_, sc)| sc.cands.iter().position(|x| x.id == f.id).unwrap_or(128))
    };
    let preds = cfg.c.map(|(p, _)| p);
    let mut envs: Vec<Env> = starts
        .iter()
        .map(|&(d0, t0)| Env::new(ctx, d0, t0, chooser(t0), Some(cfg.death), false))
        .collect();
    let mut stream = Env::new(
        ctx,
        starts[0].0,
        starts[0].1,
        chooser(starts[0].1),
        None,
        true,
    );
    let n = ctx.n();
    let d_first = starts[0].0;
    let t_first = starts[0].1;
    // replay: entries per decision d for runs 0..alive[d]
    let mut off: Vec<usize> = Vec::with_capacity(n + 1);
    let mut alive: Vec<u32> = Vec::with_capacity(n);
    let mut store: Vec<Entry> = Vec::new();
    let mut norm = Norm::new();
    for d in 0..d_first {
        norm.push(&ctx.dec.feat[d * NF..(d + 1) * NF]);
    }
    off.resize(d_first + 1, 0);
    alive.resize(d_first, 0);
    let mut closed_unique = 0usize;
    let mut next_round = cfg.round_every;
    let mut last_round_t = i64::MIN / 2;
    let mut rounds = 0usize;
    let mut x = Vec::new();
    let mut d = d_first;
    while d < n && ctx.dec.t[d] < ctx.w1_ns {
        let t = ctx.dec.t[d];
        // transitions of d − 1 close at t (rewards below); those of d − 2 and earlier are closed before t
        let usable_to = d.saturating_sub(1); // decision points [d_first, usable_to) are closed strictly before t
        let n_closed = usable_to.saturating_sub(d_first);
        if n_closed > closed_unique {
            closed_unique = n_closed;
        }
        if closed_unique >= next_round && t - last_round_t >= cfg.round_gap_ns {
            train(
                ctx,
                &mut net,
                &mut target,
                &mut adam,
                &norm,
                &store,
                &off,
                &alive,
                d_first,
                usable_to,
                c,
                cfg.placebo,
                &mut rng,
            );
            rounds += 1;
            last_round_t = t;
            next_round = closed_unique + cfg.round_every;
        }
        let k_alive = starts.partition_point(|&(_, t0)| t0 <= t);
        let feat = &ctx.dec.feat[d * NF..(d + 1) * NF];
        let et = ctx.dec.etype[d];
        let eps = if rounds == 0 {
            -1.0 // no trades from an untrained net: sit out until the first round
        } else {
            let fr = ((t - t_first) as f64 / EPS_DECAY_NS as f64).clamp(0.0, 1.0);
            EPS0 + (EPS1 - EPS0) * fr
        };
        // step every alive env (parallel): advance, reward of the previous entry, observe, act
        let tb = cfg.thirds;
        let base_seed = cfg.seed.wrapping_mul(1_000_003).wrapping_add(d as u64);
        let results: Vec<(Own, u8, f32)> = {
            let chunk = k_alive.div_ceil(cfg.threads.max(1)).max(1);
            let mut out: Vec<(Own, u8, f32)> = vec![(Own::default(), 0, 0.0); k_alive];
            std::thread::scope(|sc| {
                for (ci, (es, os)) in envs[..k_alive]
                    .chunks_mut(chunk)
                    .zip(out.chunks_mut(chunk))
                    .enumerate()
                {
                    let (net, norm) = (&net, &norm);
                    let chooser = &chooser;
                    let slot = &slot;
                    sc.spawn(move || {
                        let mut x = Vec::new();
                        let mut r = Rng(base_seed ^ (ci as u64 * 0x9E37));
                        for (e, o) in es.iter_mut().zip(os.iter_mut()) {
                            let mv = e.advance(ctx, t, tb, chooser);
                            let rew = (((mv - e.last_mv) / e.last_r) as f32).clamp(-3.0, 3.0);
                            let own = e.own(ctx, d, mv, preds, slot(&e.frame));
                            let a = if eps < 0.0 {
                                A_SIT
                            } else if r.unif() < eps {
                                r.below(N_ACT)
                            } else {
                                obs(&mut x, norm, feat, et, &own, c);
                                argmax(&net.q(&x))
                            };
                            e.act(ctx, d, a, tb);
                            e.last_mv = e.mark(ctx, t);
                            e.last_r = e.r_now(ctx, d);
                            *o = (own, a as u8, rew);
                        }
                    });
                }
            });
            out
        };
        // the reward observed now belongs to the previous decision's entries (closed at t)
        if d > d_first {
            let (a0, k_prev) = (off[d - 1], alive[d - 1] as usize);
            for (j, res) in results.iter().enumerate().take(k_prev) {
                store[a0 + j].rew = res.2;
            }
        }
        off.push(off[d] + k_alive);
        alive.push(k_alive as u32);
        for (own, a, _) in &results {
            store.push(Entry {
                own: *own,
                act: *a,
                rew: 0.0,
            });
        }
        // the immortal stream env (not learning)
        {
            let mv = stream.advance(ctx, t, tb, &chooser);
            let own = stream.own(ctx, d, mv, preds, slot(&stream.frame));
            let a = if eps < 0.0 {
                A_SIT
            } else if rng.unif() < eps {
                rng.below(N_ACT)
            } else {
                obs(&mut x, &norm, feat, et, &own, c);
                argmax(&net.q(&x))
            };
            stream.act(ctx, d, a, tb);
        }
        norm.push(feat);
        d += 1;
    }
    let tb = cfg.thirds;
    let t_end = ctx.w1_ns;
    for e in envs.iter_mut().chain(std::iter::once(&mut stream)) {
        e.advance(ctx, t_end, tb, &chooser);
        e.close_all(ctx, t_end + LAT_NS, 0, tb);
        while e.next_hour < e.res.eq_hourly.len() {
            e.res.eq_hourly[e.next_hour] = e.eq as f32;
            e.next_hour += 1;
        }
    }
    let entries = envs
        .iter_mut()
        .map(|e| std::mem::take(&mut e.entries))
        .collect();
    ArmOut {
        runs: envs.into_iter().map(|e| e.res).collect(),
        stream: stream.log.unwrap_or_default(),
        entries,
        rounds,
    }
}

fn argmax(q: &[f32; N_ACT]) -> usize {
    let mut b = 0;
    for a in 1..N_ACT {
        if q[a] > q[b] {
            b = a;
        }
    }
    b
}

/// One update round: STEPS_PER_ROUND Double-DQN steps on batches from decision points [d_first, usable_to) (closed before
/// the current clock), then the target net is synced.
#[allow(clippy::too_many_arguments)]
fn train(
    ctx: &Ctx,
    net: &mut Mlp,
    target: &mut Mlp,
    adam: &mut Adam,
    norm: &Norm,
    store: &[Entry],
    off: &[usize],
    alive: &[u32],
    d_first: usize,
    usable_to: usize,
    c: bool,
    placebo: bool,
    rng: &mut Rng,
) {
    // a transition (d, run) needs its next state (d + 1, run): d + 1 < usable_to + 1 → d ≤ usable_to − 1
    if usable_to <= d_first + 1 {
        return;
    }
    // deviation 08.12 (critic): every closed decision point of the last REPLAY_RECENT; older ones 1-in-4 by a fixed hash of
    // the decision id (the same as the LightGBM fit subsample) drawn with weight 4
    let recent0 = usable_to.saturating_sub(REPLAY_RECENT).max(d_first);
    let old: Vec<usize> = (d_first..recent0).filter(|&d| keep_old(d)).collect();
    let total = 4 * old.len() + (usable_to - recent0);
    let draw = |rng: &mut Rng| -> usize {
        let u = rng.below(total);
        if u < 4 * old.len() {
            old[u / 4]
        } else {
            recent0 + (u - 4 * old.len())
        }
    };
    let mut g = vec![0f32; net.p.len()];
    let (mut x, mut x2) = (Vec::new(), Vec::new());
    for _ in 0..STEPS_PER_ROUND {
        g.iter_mut().for_each(|v| *v = 0.0);
        for _ in 0..BATCH {
            let d = draw(rng);
            assert!(
                d < usable_to && ctx.dec.t[d + 1] <= ctx.dec.t[usable_to],
                "transition not closed before the update"
            );
            let k = alive[d] as usize;
            if k == 0 {
                continue;
            }
            let j = rng.below(k);
            let e = store[off[d] + j];
            let rew = if placebo {
                // rewards permuted in time inside the replay set: the reward of a uniformly drawn closed transition
                let d2 = draw(rng);
                let k2 = alive[d2] as usize;
                if k2 == 0 {
                    0.0
                } else {
                    store[off[d2] + rng.below(k2)].rew
                }
            } else {
                e.rew
            };
            let nxt = store[off[d + 1] + j];
            let dt = (ctx.dec.t[d + 1] - ctx.dec.t[d]) as f64;
            let gamma = 0.5f64.powf(dt / HALF_LIFE_NS) as f32;
            obs(
                &mut x2,
                norm,
                &ctx.dec.feat[(d + 1) * NF..(d + 2) * NF],
                ctx.dec.etype[d + 1],
                &nxt.own,
                c,
            );
            let a2 = argmax(&net.q(&x2));
            let y = rew + gamma * target.q(&x2)[a2];
            obs(
                &mut x,
                norm,
                &ctx.dec.feat[d * NF..(d + 1) * NF],
                ctx.dec.etype[d],
                &e.own,
                c,
            );
            net.backward(&x, e.act as usize, y, &mut g);
        }
        net.adam(&g, adam, BATCH as f32);
    }
    *target = net.clone();
}

/// Stop-like closes counted for the report.
pub fn is_stop(kind: u8) -> bool {
    kind == KIND_STOP || kind == KIND_LIQ
}
