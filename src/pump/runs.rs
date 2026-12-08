//! Roguelike runs over the shared labels and predictions (PS-1251 §4, §6–§8a; amendment 4). A run = lives from a start
//! point to W end; a life dies at an account drawdown ≥ `death_usd` from its peak (marked at every unit close and every
//! decision point with open units); open units are force-closed at market, the next life starts at once.
//! Variants differ only in the policy (which decision points enter, which side, which frame).

use super::label::{simulate, templates, Outcome, Template, KIND_LIQ, KIND_STOP, LAT_NS, UNIT_USD};
use super::pass::{Decisions, Market, NF, NS_MIN};

pub const N_FRAMES: usize = 3240;
pub const N_CAND: usize = 128;
pub const PAUSE_NS: i64 = 30 * NS_MIN;
pub const MIN_ORDER_GAP_NS: i64 = 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pos {
    One,
    UpTo3,
    Add,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub id: usize,
    pub tmpl: usize,
    pub pos: Pos,
    pub conf_size: bool,
    pub pause: bool,
    /// Minimum past-prediction percentile to enter (0 = any positive prediction).
    pub theta: f64,
}

/// Frame `id` of the 3,240: template-major order tmpl × pos × size × pause × θ.
pub fn frame(id: usize) -> Frame {
    let th = id % 3;
    let pa = (id / 3) % 2;
    let sz = (id / 6) % 2;
    let po = (id / 12) % 3;
    let tmpl = id / 36;
    Frame {
        id,
        tmpl,
        pos: [Pos::One, Pos::UpTo3, Pos::Add][po],
        conf_size: sz == 1,
        pause: pa == 1,
        theta: [0.0, 0.5, 0.8][th],
    }
}

/// The default frame A: full · bracket 1.5 · k_sl 1 · H 15 (template 1) · one · fixed · pause off · θ 0.
pub fn frame_a() -> Frame {
    frame(36)
}

pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn unif(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.unif() * n as f64) as usize % n.max(1)
    }
}

/// The 128 candidate frame ids drawn with seed 965 (partial Fisher–Yates over 0..3240).
pub fn candidates() -> Vec<usize> {
    let mut v: Vec<usize> = (0..N_FRAMES).collect();
    let mut r = Rng(965);
    for i in 0..N_CAND {
        let j = i + r.below(N_FRAMES - i);
        v.swap(i, j);
    }
    v.truncate(N_CAND);
    v
}

/// Shared inputs of every run.
pub struct Ctx<'a> {
    pub m: &'a Market,
    pub dec: &'a Decisions,
    pub tmpls: Vec<Template>,
    /// outs[tmpl][side 0 long / 1 short][decision]; empty for templates not needed.
    pub outs: Vec<[Vec<Option<Outcome>>; 2]>,
    pub w1_ns: i64,
}

impl<'a> Ctx<'a> {
    pub fn new(m: &'a Market, dec: &'a Decisions, w1_ns: i64) -> Self {
        let tmpls = templates();
        let outs = (0..tmpls.len()).map(|_| [Vec::new(), Vec::new()]).collect();
        Ctx {
            m,
            dec,
            tmpls,
            outs,
            w1_ns,
        }
    }

    pub fn n(&self) -> usize {
        self.dec.t.len()
    }

    /// Outcomes of `tmpl` for every decision, both sides (parallel).
    pub fn fill_template(&mut self, tmpl: usize, threads: usize) {
        if !self.outs[tmpl][0].is_empty() {
            return;
        }
        let idx: Vec<usize> = (0..self.n()).collect();
        let (m, dec, tp) = (self.m, self.dec, self.tmpls[tmpl]);
        let res = crate::breakout::par_map(&idx, threads, |&d| {
            let sg = dec.sigma5[d] as f64;
            [
                simulate(m, dec.t[d], 1, sg, &tp, UNIT_USD),
                simulate(m, dec.t[d], -1, sg, &tp, UNIT_USD),
            ]
        });
        self.outs[tmpl] = [
            res.iter().map(|x| x[0]).collect(),
            res.iter().map(|x| x[1]).collect(),
        ];
    }

    /// 5-min return feature at decision d (feature index 3).
    pub fn ret5(&self, d: usize) -> f32 {
        self.dec.feat[d * NF + 3]
    }
}

/// Predictions of one model family (live or PLACEBO): pred[model][d] and its percentile among the model's own past
/// predictions (decisions < d with a finite prediction).
pub struct Preds {
    pub pred: Vec<Vec<f32>>,
    pub pctl: Vec<Vec<f32>>,
}

impl Preds {
    pub fn new(pred: Vec<Vec<f32>>) -> Self {
        let pctl = pred.iter().map(|p| past_pctl(p)).collect();
        Preds { pred, pctl }
    }
}

/// Fraction of earlier finite values ≤ v[d] (NaN when v[d] is NaN or nothing earlier). Fenwick tree over value ranks.
pub fn past_pctl(v: &[f32]) -> Vec<f32> {
    let mut vals: Vec<f32> = v.iter().copied().filter(|x| x.is_finite()).collect();
    vals.sort_by(|a, b| a.total_cmp(b));
    vals.dedup();
    let mut bit = vec![0u32; vals.len() + 1];
    let mut cnt = 0u32;
    let mut out = vec![f32::NAN; v.len()];
    for (d, &x) in v.iter().enumerate() {
        if !x.is_finite() {
            continue;
        }
        let r = vals.partition_point(|&y| y <= x); // rank 1..=len of x (count ≤ x among distinct)
        if cnt > 0 {
            let mut s = 0u32;
            let mut i = r;
            while i > 0 {
                s += bit[i];
                i &= i - 1;
            }
            out[d] = s as f32 / cnt as f32;
        }
        let mut i = r;
        while i < bit.len() {
            bit[i] += 1;
            i += i & i.wrapping_neg();
        }
        cnt += 1;
    }
    out
}

/// One trade of a run (for logs and stats).
#[derive(Debug, Clone, Copy)]
pub struct TradeRec {
    pub d: u32,
    pub t_in: i64,
    pub t_out: i64,
    pub side: i8,
    pub tmpl: u16,
    pub frame: u16,
    pub size: f32,
    pub net: f32,
    pub r_usd: f32,
    pub kind: u8,
    pub life: u16,
    pub expo_h: f32,
}

#[derive(Debug, Clone, Default)]
pub struct RunRes {
    pub start_ns: i64,
    pub pnl: f64,
    pub lives: u32,
    pub first_death_ns: i64,
    pub trades: u32,
    pub entries_long: u32,
    pub expo_h: f64,
    pub max_dd: f64,
    /// $ by time third of W (by close time).
    pub thirds: [f64; 3],
    /// Entries per hour index from the run start (for RND matching).
    pub entries_by_hour: Vec<u32>,
    /// Equity (realised) at each hour boundary from the start.
    pub eq_hourly: Vec<f32>,
}

/// What a policy may see / decide at a decision point.
pub struct State {
    pub n_open: usize,
    pub open_side: i64,
    pub open_pnl_r: f64,
    pub time_in_pos_min: f64,
    pub dd_to_death: f64,
    pub life: u32,
    pub t: i64,
}

pub trait Policy {
    /// Frame for a life starting at t.
    fn life_frame(&mut self, t: i64) -> Frame;
    /// At decision d with frame f: Some((side, size)) to enter one unit.
    fn decide(&mut self, ctx: &Ctx, d: usize, f: &Frame, st: &State) -> Option<(i64, f64)>;
}

struct Open {
    o: Outcome,
    side: i64,
    size: f64,
    d: usize,
    tmpl: usize,
    frame: usize,
    /// Time at which the unit first shows +1 R (add-on trigger, E8), i64::MAX if never before it closes.
    add_t: i64,
    life: u32,
}

/// Simulate one run from decision index `d0` (start time `t_start`). `death_usd` = None → immortal (shadow / stream).
#[allow(clippy::too_many_arguments)]
pub fn run(
    ctx: &Ctx,
    pol: &mut dyn Policy,
    d0: usize,
    t_start: i64,
    death_usd: Option<f64>,
    thirds_bounds: [i64; 2],
    mut log: Option<&mut Vec<TradeRec>>,
) -> RunRes {
    let m = ctx.m;
    let mut res = RunRes {
        start_ns: t_start,
        first_death_ns: i64::MAX,
        ..Default::default()
    };
    let n_hours = ((ctx.w1_ns - t_start) / (60 * NS_MIN) + 1).max(1) as usize;
    res.entries_by_hour = vec![0; n_hours];
    res.eq_hourly = vec![0.0; n_hours];
    let mut eq = 0.0f64; // realised
    let mut peak = 0.0f64; // life peak (marked)
    let mut life_base = 0.0f64;
    let mut glob_peak = 0.0f64;
    let mut life = 0u32;
    let mut frame = pol.life_frame(t_start);
    let mut open: Vec<Open> = Vec::with_capacity(4);
    let mut stops_row = 0u32;
    let mut pause_until = i64::MIN;
    let mut last_order = i64::MIN / 2;
    let mut next_hour = 1usize;
    let third = |t: i64| -> usize {
        if t < thirds_bounds[0] {
            0
        } else if t < thirds_bounds[1] {
            1
        } else {
            2
        }
    };

    // realise a unit at (net, time)
    let mut book_close = |u: &Open,
                          net: f64,
                          t_out: i64,
                          kind: u8,
                          eq: &mut f64,
                          res: &mut RunRes,
                          stops_row: &mut u32,
                          log: &mut Option<&mut Vec<TradeRec>>| {
        // outcomes are simulated at the unit's own notional ($1,500 × size): no scaling here
        let v = net;
        *eq += v;
        res.pnl += v;
        res.trades += 1;
        res.expo_h += u.o.expo_h as f64;
        res.thirds[third(t_out)] += v;
        if kind == KIND_STOP || kind == KIND_LIQ {
            *stops_row += 1;
        } else if v > 0.0 {
            *stops_row = 0;
        }
        if let Some(l) = log.as_deref_mut() {
            l.push(TradeRec {
                d: u.d as u32,
                t_in: u.o.first_ns,
                t_out,
                side: u.side as i8,
                tmpl: u.tmpl as u16,
                frame: u.frame as u16,
                size: u.size as f32,
                net: v as f32,
                r_usd: u.o.r_usd,
                kind,
                life: u.life as u16,
                expo_h: u.o.expo_h,
            });
        }
    };

    let mark = |open: &Vec<Open>, t: i64| -> f64 {
        let px = m.px_before(t) as f64;
        open.iter()
            .filter(|u| u.o.first_ns <= t)
            .map(|u| u.o.mark(u.side, t, px))
            .sum()
    };

    let n = ctx.n();
    let mut d = d0;
    loop {
        let t_next = if d < n {
            ctx.dec.t[d].min(ctx.w1_ns)
        } else {
            ctx.w1_ns
        };
        // internal events before t_next: unit closes and add-on triggers, in time order
        loop {
            let mut best: Option<(i64, usize, bool)> = None; // (time, idx, is_close)
            for (k, u) in open.iter().enumerate() {
                if u.o.last_ns < t_next && best.map(|b| u.o.last_ns < b.0).unwrap_or(true) {
                    best = Some((u.o.last_ns, k, true));
                }
                if u.add_t < t_next
                    && u.add_t < u.o.last_ns
                    && best.map(|b| u.add_t < b.0).unwrap_or(true)
                {
                    best = Some((u.add_t, k, false));
                }
            }
            let Some((te, k, is_close)) = best else { break };
            if is_close {
                let u = open.swap_remove(k);
                book_close(
                    &u,
                    u.o.net_usd as f64,
                    u.o.last_ns,
                    u.o.kind,
                    &mut eq,
                    &mut res,
                    &mut stops_row,
                    &mut log,
                );
                if frame.pause && stops_row >= 3 {
                    pause_until = te + PAUSE_NS;
                    stops_row = 0;
                }
            } else {
                open[k].add_t = i64::MAX;
                if open.len() < 3 && te - last_order >= MIN_ORDER_GAP_NS {
                    let (side, size, d_src, tm) =
                        (open[k].side, open[k].size, open[k].d, open[k].tmpl);
                    if let Some(o) = simulate(
                        m,
                        te,
                        side,
                        ctx.dec.sigma5[d_src] as f64,
                        &ctx.tmpls[tm],
                        UNIT_USD * size,
                    ) {
                        let add_t = plus1r_time(m, &o, side);
                        open.push(Open {
                            o,
                            side,
                            size,
                            d: d_src,
                            tmpl: tm,
                            frame: frame.id,
                            add_t,
                            life,
                        });
                        last_order = te;
                    }
                }
            }
            // death check at a unit close
            if let Some(du) = death_usd {
                let mv = eq + mark(&open, te);
                peak = peak.max(mv);
                if peak - mv >= du {
                    die(
                        ctx,
                        &mut open,
                        te,
                        &mut eq,
                        &mut res,
                        &mut stops_row,
                        &mut log,
                        &mut book_close,
                    );
                    life += 1;
                    res.lives = life;
                    if res.first_death_ns == i64::MAX {
                        res.first_death_ns = te;
                    }
                    peak = eq;
                    life_base = eq;
                    frame = pol.life_frame(te);
                    if frame.pause {
                        pause_until = te + PAUSE_NS;
                    }
                }
            }
        }
        // hourly equity
        while next_hour < n_hours && t_start + next_hour as i64 * 60 * NS_MIN <= t_next {
            res.eq_hourly[next_hour] = eq as f32;
            next_hour += 1;
        }
        glob_peak = glob_peak.max(eq);
        res.max_dd = res.max_dd.max(glob_peak - eq);
        if d >= n || ctx.dec.t[d] >= ctx.w1_ns {
            break;
        }
        let t = ctx.dec.t[d];
        // death check at a decision point with open units
        let mv = eq + mark(&open, t);
        if let Some(du) = death_usd {
            if !open.is_empty() {
                peak = peak.max(mv);
                if peak - mv >= du {
                    die(
                        ctx,
                        &mut open,
                        t,
                        &mut eq,
                        &mut res,
                        &mut stops_row,
                        &mut log,
                        &mut book_close,
                    );
                    life += 1;
                    res.lives = life;
                    if res.first_death_ns == i64::MAX {
                        res.first_death_ns = t;
                    }
                    peak = eq;
                    life_base = eq;
                    frame = pol.life_frame(t);
                    if frame.pause {
                        pause_until = t + PAUSE_NS;
                    }
                }
            }
        }
        let (n_open, open_side) = (open.len(), open.first().map(|u| u.side).unwrap_or(0));
        let st = State {
            n_open,
            open_side,
            open_pnl_r: if let Some(u) = open.first() {
                (mv - eq) / u.o.r_usd.max(1e-9) as f64
            } else {
                0.0
            },
            time_in_pos_min: open
                .first()
                .map(|u| (t - u.o.first_ns) as f64 / NS_MIN as f64)
                .unwrap_or(0.0),
            dd_to_death: death_usd
                .map(|du| du - (peak - mv))
                .unwrap_or(f64::INFINITY),
            life,
            t,
        };
        let _ = life_base;
        let can = t >= pause_until
            && t - last_order >= MIN_ORDER_GAP_NS
            && match frame.pos {
                Pos::One | Pos::Add => n_open == 0,
                Pos::UpTo3 => n_open < 3,
            };
        if can {
            if let Some((side, size)) = pol.decide(ctx, d, &frame, &st) {
                let si = if side > 0 { 0 } else { 1 };
                let tm = frame.tmpl;
                let o = if size == 1.0 {
                    ctx.outs[tm][si].get(d).copied().flatten()
                } else {
                    simulate(
                        m,
                        ctx.dec.t[d],
                        side,
                        ctx.dec.sigma5[d] as f64,
                        &ctx.tmpls[tm],
                        UNIT_USD * size,
                    )
                };
                if let Some(o) = o {
                    let add_t = if frame.pos == Pos::Add {
                        plus1r_time(m, &o, side)
                    } else {
                        i64::MAX
                    };
                    open.push(Open {
                        o,
                        side,
                        size,
                        d,
                        tmpl: tm,
                        frame: frame.id,
                        add_t,
                        life,
                    });
                    last_order = t;
                    if side > 0 {
                        res.entries_long += 1;
                    }
                    let h = ((t - t_start) / (60 * NS_MIN)) as usize;
                    if h < res.entries_by_hour.len() {
                        res.entries_by_hour[h] += 1;
                    }
                }
            }
        }
        d += 1;
    }
    // W end: force-close what is still open
    let te = ctx.w1_ns;
    let rest: Vec<Open> = std::mem::take(&mut open);
    for u in rest {
        if u.o.last_ns <= te + LAT_NS {
            book_close(
                &u,
                u.o.net_usd as f64,
                u.o.last_ns,
                u.o.kind,
                &mut eq,
                &mut res,
                &mut stops_row,
                &mut log,
            );
        } else {
            let (v, tx) = u.o.force_close(m, u.side, te + LAT_NS);
            book_close(&u, v, tx, 0, &mut eq, &mut res, &mut stops_row, &mut log);
        }
    }
    while next_hour < n_hours {
        res.eq_hourly[next_hour] = eq as f32;
        next_hour += 1;
    }
    res
}

#[allow(clippy::too_many_arguments)]
fn die(
    ctx: &Ctx,
    open: &mut Vec<Open>,
    t: i64,
    eq: &mut f64,
    res: &mut RunRes,
    stops_row: &mut u32,
    log: &mut Option<&mut Vec<TradeRec>>,
    book_close: &mut impl FnMut(
        &Open,
        f64,
        i64,
        u8,
        &mut f64,
        &mut RunRes,
        &mut u32,
        &mut Option<&mut Vec<TradeRec>>,
    ),
) {
    let q = t + LAT_NS;
    for u in std::mem::take(open) {
        if u.o.first_ns > q {
            // entry order not yet filled: cancelled (no cost)
            continue;
        }
        if u.o.last_ns <= q {
            book_close(
                &u,
                u.o.net_usd as f64,
                u.o.last_ns,
                u.o.kind,
                eq,
                res,
                stops_row,
                log,
            );
        } else {
            let (v, tx) = u.o.force_close(ctx.m, u.side, q);
            book_close(&u, v, tx, KIND_DEATH, eq, res, stops_row, log);
        }
    }
    *stops_row = 0;
}

pub const KIND_DEATH: u8 = 6;

/// First trade time after the first fill at which the unit's first leg shows +1 R (price ≥ p0 + R for a long), before
/// it closes; i64::MAX if never.
pub fn plus1r_time(m: &Market, o: &Outcome, side: i64) -> i64 {
    let p0 = o.leg_px[0] as f64;
    let r = o.r_usd as f64 / UNIT_USD;
    let lvl = p0 * (1.0 + side as f64 * r);
    let (up, dn) = if side > 0 {
        (lvl, f64::NEG_INFINITY)
    } else {
        (f64::INFINITY, lvl)
    };
    let mut i = m.tr_from(o.first_ns + 1);
    // tick scan to the end of the first second, then the first-touch index
    let s_end = m.sec_of(o.last_ns);
    while i < m.tr_ts.len() && m.tr_ts[i] < o.last_ns {
        let sec = m.sec_of(m.tr_ts[i]);
        if m.sec_first[sec] as usize == i && sec < s_end {
            let s2 = m.first_touch(sec, s_end, up, dn);
            if s2 > sec {
                i = m.sec_first[s2] as usize;
                if s2 >= s_end {
                    // continue tick by tick in the last second
                }
                if i >= m.tr_ts.len() {
                    break;
                }
            }
        }
        let p = m.tr_px[i] as f64;
        if (side > 0 && p >= up) || (side < 0 && p <= dn) {
            return m.tr_ts[i];
        }
        i += 1;
    }
    i64::MAX
}

// ───────────────────────────── policies ─────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideMode {
    Model,
    Long,
    Short,
    Mom,
    Mr,
}

/// Frame chooser: fixed frame, or the best candidate score at the life's start (shadow streams).
pub enum Chooser<'s> {
    Fixed(Frame),
    Score(&'s Scores),
}

impl Chooser<'_> {
    pub fn pick(&self, t: i64) -> Frame {
        match self {
            Chooser::Fixed(f) => *f,
            Chooser::Score(s) => s.best(t),
        }
    }
}

/// The LightGBM policy (B / A / LONG / SHORT / MOM / MR / PLACEBO).
pub struct ModelPolicy<'s> {
    pub preds: &'s Preds,
    pub chooser: Chooser<'s>,
    pub side_mode: SideMode,
}

/// The frame's entry signal at d: Some((model side, size)) when the frame would enter.
pub fn frame_signal(preds: &Preds, d: usize, f: &Frame) -> Option<(i64, f64)> {
    let (ml, ms) = (2 * f.tmpl, 2 * f.tmpl + 1);
    let (pl, ps) = (preds.pred[ml][d], preds.pred[ms][d]);
    let (side, p, pc) = match (pl.is_finite(), ps.is_finite()) {
        (false, false) => return None,
        (true, false) => (1, pl, preds.pctl[ml][d]),
        (false, true) => (-1, ps, preds.pctl[ms][d]),
        (true, true) => {
            if pl >= ps {
                (1, pl, preds.pctl[ml][d])
            } else {
                (-1, ps, preds.pctl[ms][d])
            }
        }
    };
    if p <= 0.0 {
        return None;
    }
    let pc = pc as f64;
    if f.theta > 0.0 && (pc.is_nan() || pc < f.theta) {
        return None;
    }
    let size = if f.conf_size {
        if !pc.is_finite() || pc < 1.0 / 3.0 {
            0.5
        } else if pc < 2.0 / 3.0 {
            1.0
        } else {
            1.5
        }
    } else {
        1.0
    };
    Some((side, size))
}

impl Policy for ModelPolicy<'_> {
    fn life_frame(&mut self, t: i64) -> Frame {
        self.chooser.pick(t)
    }
    fn decide(&mut self, ctx: &Ctx, d: usize, f: &Frame, _st: &State) -> Option<(i64, f64)> {
        let (side, size) = frame_signal(self.preds, d, f)?;
        let side = match self.side_mode {
            SideMode::Model => side,
            SideMode::Long => 1,
            SideMode::Short => -1,
            SideMode::Mom | SideMode::Mr => {
                let r = ctx.ret5(d);
                if !r.is_finite() || r == 0.0 {
                    return None;
                }
                let s = if r > 0.0 { 1 } else { -1 };
                if self.side_mode == SideMode::Mom {
                    s
                } else {
                    -s
                }
            }
        };
        Some((side, size))
    }
}

/// RND: side- and hour-matched to a reference run: in each hour the same number of entries at random decision points of
/// that hour, side long with the reference long share; frame schedule = the reference chooser.
pub struct RndPolicy<'s> {
    pub chooser: Chooser<'s>,
    /// RL-matched: one position, no pause, fixed size (the RL env's rules).
    pub plain: bool,
    pub chosen: Vec<bool>,
    pub long_share: f64,
    pub rng: Rng,
}

impl<'s> RndPolicy<'s> {
    pub fn new(
        ctx: &Ctx,
        d0: usize,
        t_start: i64,
        reference: &RunRes,
        chooser: Chooser<'s>,
        seed: u64,
    ) -> Self {
        let mut rng = Rng(seed);
        let n = ctx.n();
        let mut chosen = vec![false; n];
        let mut d = d0;
        let mut h = 0usize;
        while d < n && ctx.dec.t[d] < ctx.w1_ns {
            let h_end = t_start + (h as i64 + 1) * 60 * NS_MIN;
            let a = d;
            while d < n && ctx.dec.t[d] < h_end.min(ctx.w1_ns) {
                d += 1;
            }
            let k = reference.entries_by_hour.get(h).copied().unwrap_or(0) as usize;
            let pool = d - a;
            // k distinct indices of [a, d) (partial Fisher–Yates on offsets)
            let mut off: Vec<usize> = (0..pool).collect();
            for i in 0..k.min(pool) {
                let j = i + rng.below(pool - i);
                off.swap(i, j);
                chosen[a + off[i]] = true;
            }
            h += 1;
        }
        let long_share = if reference.trades > 0 {
            reference.entries_long as f64
                / reference.entries_by_hour.iter().sum::<u32>().max(1) as f64
        } else {
            0.5
        };
        RndPolicy {
            chooser,
            plain: false,
            chosen,
            long_share,
            rng,
        }
    }
}

impl Policy for RndPolicy<'_> {
    fn life_frame(&mut self, t: i64) -> Frame {
        let mut f = self.chooser.pick(t);
        if self.plain {
            f.pos = Pos::One;
            f.pause = false;
            f.conf_size = false;
        }
        f
    }
    fn decide(&mut self, _ctx: &Ctx, d: usize, f: &Frame, _st: &State) -> Option<(i64, f64)> {
        if !self.chosen[d] {
            return None;
        }
        let side = if self.rng.unif() < self.long_share {
            1
        } else {
            -1
        };
        let _ = f;
        Some((side, 1.0))
    }
}

// ───────────────────────────── shadow-stream scores ─────────────────────────────

/// Per candidate: closed shadow trades sorted by close time with cumulative $, exposure and stops.
pub struct Scores {
    pub cands: Vec<Frame>,
    pub close_t: Vec<Vec<i64>>,
    pub cum_usd: Vec<Vec<f64>>,
    pub cum_expo: Vec<Vec<f64>>,
    pub cum_stops: Vec<Vec<u32>>,
    pub default: Frame,
}

impl Scores {
    pub fn build(
        ctx: &Ctx,
        preds: &Preds,
        cands: &[Frame],
        d0: usize,
        t0: i64,
        threads: usize,
    ) -> Self {
        let res = crate::breakout::par_map(cands, threads, |f| {
            let mut pol = ModelPolicy {
                preds,
                chooser: Chooser::Fixed(*f),
                side_mode: SideMode::Model,
            };
            let mut log = Vec::new();
            run(
                ctx,
                &mut pol,
                d0,
                t0,
                None,
                [i64::MAX, i64::MAX],
                Some(&mut log),
            );
            log.sort_by_key(|r| r.t_out);
            let mut ct = Vec::with_capacity(log.len());
            let (mut cu, mut ce, mut cs) = (vec![0.0], vec![0.0], vec![0u32]);
            for r in &log {
                ct.push(r.t_out);
                cu.push(cu.last().copied().unwrap_or(0.0) + r.net as f64);
                ce.push(ce.last().copied().unwrap_or(0.0) + r.expo_h as f64);
                cs.push(
                    cs.last().copied().unwrap_or(0)
                        + u32::from(r.kind == KIND_STOP || r.kind == KIND_LIQ),
                );
            }
            (ct, cu, ce, cs)
        });
        let mut s = Scores {
            cands: cands.to_vec(),
            close_t: vec![],
            cum_usd: vec![],
            cum_expo: vec![],
            cum_stops: vec![],
            default: frame_a(),
        };
        for (ct, cu, ce, cs) in res {
            s.close_t.push(ct);
            s.cum_usd.push(cu);
            s.cum_expo.push(ce);
            s.cum_stops.push(cs);
        }
        s
    }

    /// (score, n closed, stops) of candidate k from trades closed < t.
    pub fn score(&self, k: usize, t: i64) -> (f64, usize, u32) {
        let j = self.close_t[k].partition_point(|&x| x < t);
        let e = self.cum_expo[k][j];
        (
            if e > 0.0 { self.cum_usd[k][j] / e } else { 0.0 },
            j,
            self.cum_stops[k][j],
        )
    }

    /// The best eligible candidate (≥ 20 closed); tie → fewer stops, then lower index; none → A.
    pub fn best(&self, t: i64) -> Frame {
        let mut best: Option<(f64, u32, usize)> = None;
        for k in 0..self.cands.len() {
            let (sc, n, st) = self.score(k, t);
            if n < 20 {
                continue;
            }
            let better = match best {
                None => true,
                Some((bs, bst, _)) => sc > bs || (sc == bs && st < bst),
            };
            if better {
                best = Some((sc, st, k));
            }
        }
        best.map(|(_, _, k)| self.cands[k]).unwrap_or(self.default)
    }

    /// Candidate rank (0 = best) of each candidate by final score.
    pub fn final_scores(&self) -> Vec<(usize, f64, usize)> {
        (0..self.cands.len())
            .map(|k| {
                let (s, n, _) = self.score(k, i64::MAX);
                (self.cands[k].id, s, n)
            })
            .collect()
    }
}

/// HOLD: one unit long from the start (fills by the engine), the same death rule (marked at every decision point);
/// at death closed and re-entered at once. Returns (run $, lives, hourly equity).
pub fn hold(ctx: &Ctx, d0: usize, t_start: i64, death_usd: f64, thirds_bounds: [i64; 2]) -> RunRes {
    let m = ctx.m;
    let mut res = RunRes {
        start_ns: t_start,
        first_death_ns: i64::MAX,
        ..Default::default()
    };
    let n_hours = ((ctx.w1_ns - t_start) / (60 * NS_MIN) + 1).max(1) as usize;
    res.eq_hourly = vec![0.0; n_hours];
    let enter = |t: i64| -> Option<(i64, f64)> { m.fill(t + LAT_NS, true, UNIT_USD) };
    let close_v = |t_in: i64, p0: f64, q: i64| -> (f64, i64) {
        let (tx, px) = m
            .fill(q, false, UNIT_USD)
            .unwrap_or((q, m.px_before(q) as f64));
        let mut v = UNIT_USD * (px / p0 - 1.0) - 2.0 * UNIT_USD * super::label::FEE;
        for &(ft, rate) in &m.funding {
            if ft > t_in && ft <= tx {
                v -= rate * UNIT_USD;
            }
        }
        (v, tx)
    };
    let third = |t: i64| -> usize {
        if t < thirds_bounds[0] {
            0
        } else if t < thirds_bounds[1] {
            1
        } else {
            2
        }
    };
    let mut pos = enter(t_start);
    let mut eq = 0.0;
    let mut peak = 0.0f64;
    let mut glob_peak = 0.0f64;
    let mut next_hour = 1usize;
    let mut d = d0;
    let n = ctx.n();
    while d < n && ctx.dec.t[d] < ctx.w1_ns {
        let t = ctx.dec.t[d];
        while next_hour < n_hours && t_start + next_hour as i64 * 60 * NS_MIN <= t {
            res.eq_hourly[next_hour] = eq as f32;
            next_hour += 1;
        }
        if let Some((t_in, p0)) = pos {
            if t_in <= t {
                let px = m.px_before(t) as f64;
                let mv = eq + UNIT_USD * (px / p0 - 1.0) - 2.0 * UNIT_USD * super::label::FEE;
                peak = peak.max(mv);
                if peak - mv >= death_usd {
                    let (v, tx) = close_v(t_in, p0, t + LAT_NS);
                    eq += v;
                    res.pnl += v;
                    res.thirds[third(tx)] += v;
                    res.trades += 1;
                    res.expo_h += (tx - t_in) as f64 / 3600e9;
                    res.lives += 1;
                    if res.first_death_ns == i64::MAX {
                        res.first_death_ns = t;
                    }
                    peak = eq;
                    pos = enter(tx);
                }
            }
        } else {
            pos = enter(t);
        }
        glob_peak = glob_peak.max(eq);
        res.max_dd = res.max_dd.max(glob_peak - eq);
        d += 1;
    }
    if let Some((t_in, p0)) = pos {
        let (v, tx) = close_v(t_in, p0, ctx.w1_ns + LAT_NS);
        eq += v;
        res.pnl += v;
        res.thirds[third(tx)] += v;
        res.trades += 1;
        res.expo_h += (tx - t_in) as f64 / 3600e9;
    }
    while next_hour < n_hours {
        res.eq_hourly[next_hour] = eq as f32;
        next_hour += 1;
    }
    res
}

/// Matched baseline of an RL arm: enters at the RL run's own entry decisions with a side rule (LONG / SHORT / MOM / MR),
/// the RL arm's template schedule, one position, no pause.
pub struct FixedPolicy<'s> {
    pub chooser: Chooser<'s>,
    pub chosen: Vec<bool>,
    pub side_mode: SideMode,
}

impl Policy for FixedPolicy<'_> {
    fn life_frame(&mut self, t: i64) -> Frame {
        let mut f = self.chooser.pick(t);
        f.pos = Pos::One;
        f.pause = false;
        f.conf_size = false;
        f
    }
    fn decide(&mut self, ctx: &Ctx, d: usize, _f: &Frame, _st: &State) -> Option<(i64, f64)> {
        if !self.chosen[d] {
            return None;
        }
        let side = match self.side_mode {
            SideMode::Long | SideMode::Model => 1,
            SideMode::Short => -1,
            SideMode::Mom | SideMode::Mr => {
                let r = ctx.ret5(d);
                if !r.is_finite() || r == 0.0 {
                    return None;
                }
                let s = if r > 0.0 { 1 } else { -1 };
                if self.side_mode == SideMode::Mom {
                    s
                } else {
                    -s
                }
            }
        };
        Some((side, 1.0))
    }
}
