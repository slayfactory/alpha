//! The session engine of the learned policy (TK-965 amendment 8 §3, §5). One session = the account of one start point:
//! a signed position (quantity in `usd / price_e8` units, VWAP), leverage with isolated margin and liquidation on the mark
//! price, a resting entry limit, a stop-market and a reduce-only take (fixed or trailing), the life's drawdown gap and the
//! counters of the result. Between decision points the session advances exactly over the trade / mark / funding streams:
//! whole seconds in which no level can be touched are skipped through the first-touch sparse tables, the touched seconds are
//! walked trade by trade.
//!
//! Timeline of a decision point d (t = decision time, q = t + 4 ms):
//!   phase A  events strictly before t (an exit whose market order would arrive after t stays in flight: `pend`);
//!   checkpoint at t: mark at the last trade, life peak, death;      → observation → action (made from data < t only)
//!   phase B  events in [t, q] (the in-flight exit executes first);
//!   act at q: cancel / keep / place orders, market fills by the exact book walk at q.
//! Data at or after t reaches the state only through phase B and `act`, i.e. after the observation was taken.

#![allow(clippy::too_many_arguments, clippy::needless_range_loop)]

use super::{tier, Act, Exec, Ord2, CAPITAL_USD, DD_SCALE_USD, L_MAX, MIN_ORDER_USD, N_OWN};
use crate::pump::label::{FEE, FEE_MAKER, LAT_NS, R_FLOOR};
use crate::pump::pass::{Decisions, Market, NO_LADDER, NS_S};

pub const NK: usize = 8;
pub const K_MARKET: u8 = 0;
pub const K_LIMIT: u8 = 1;
pub const K_STOP: u8 = 2;
pub const K_TAKE: u8 = 3;
pub const K_LIQ: u8 = 4;
pub const K_DEATH: u8 = 5;
pub const K_END: u8 = 6;
pub const K_FUND: u8 = 7;
pub const KIND_NAMES: [&str; NK] = [
    "market",
    "limit",
    "stop",
    "take",
    "liquidation",
    "death",
    "end",
    "funding",
];

const NO_PEND: i64 = i64::MIN;
const PEND_STOP: u8 = 1;
const PEND_DEATH: u8 = 2;
const PEND_TAKE: u8 = 3;

// ───────────────────────────── per-point precomputation ─────────────────────────────

/// Everything about decision point d that every session at d shares.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pt {
    pub t: i64,
    pub q: i64,
    /// Mid price (e8) of the exact book at t; the last trade price on an unverified book.
    pub p0: f64,
    /// σ5 as a price fraction, floored (R_FLOOR = 20 bps).
    pub sig: f64,
    /// Last trade price strictly before t.
    pub last_px: f64,
    /// Ladder id of the book at q (NO_LADDER when unverified).
    pub lad_q: u32,
    /// First trade with ts ≥ t / first with ts > q; marks (ts ≥ t / ts ≤ q); funding settlements likewise.
    pub ia: u32,
    pub ib: u32,
    pub ma: u32,
    pub mb: u32,
    pub fa: u32,
    pub fb: u32,
}

pub struct Env<'a> {
    pub m: &'a Market,
    pub pts: Vec<Pt>,
    pub tick: f64,
    pub w1: i64,
    /// End-of-W window boundaries (trades / marks / funding up to w1 inclusive).
    pub end_ti: u32,
    pub end_mj: u32,
    pub end_fi: u32,
}

/// One scan window: index ranges of the trade / mark / funding streams.
#[derive(Debug, Clone, Copy)]
pub struct Win {
    pub ti0: u32,
    pub ti1: u32,
    pub mj0: u32,
    pub mj1: u32,
    pub fi0: u32,
    pub fi1: u32,
    /// An exit whose market order arrives after this time stays in flight (phase A: the decision time).
    pub defer_after: i64,
}

pub fn ladder_at(m: &Market, q: i64) -> u32 {
    let j = m.b_ts.partition_point(|&x| x <= q);
    if j == 0 {
        NO_LADDER
    } else {
        m.b_lad[j - 1]
    }
}

/// Allowed leverage of a position of this notional: ≥ the minimum that keeps the isolated margin notional / L ≤ the life's
/// wallet `wal`, ≤ the bracket's maximum.
pub fn lev_bounds(notional: f64, wal: f64) -> (u32, u32) {
    let hi = tier(notional).0;
    let lo = ((notional / wal.max(1e-9)) - 1e-9).ceil().max(1.0) as u32;
    (lo.min(hi), hi)
}

/// Max high / min low over the seconds [a, b) from a sparse table (two overlapping blocks; a < b ≤ table length).
fn range_hl(hi: &[Vec<i64>], lo: &[Vec<i64>], a: usize, b: usize) -> (i64, i64) {
    let k = (usize::BITS - 1 - (b - a).leading_zeros()) as usize;
    let w = 1usize << k;
    (hi[k][a].max(hi[k][b - w]), lo[k][a].min(lo[k][b - w]))
}

fn lad_sides(m: &Market, k: u32) -> (&[[f32; 2]], &[[f32; 2]]) {
    let (a, b) = (
        m.lad_start[k as usize] as usize,
        m.lad_start[k as usize + 1] as usize,
    );
    let na = m.lad_na[k as usize] as usize;
    (&m.lad[a..a + na], &m.lad[a + na..b])
}

impl<'a> Env<'a> {
    pub fn new(m: &'a Market, dec: &Decisions, w1: i64, tick: f64) -> Self {
        let n = dec.t.iter().take_while(|&&t| t < w1).count();
        let mut pts = Vec::with_capacity(n);
        for d in 0..n {
            let t = dec.t[d];
            let q = t + LAT_NS;
            let last = m.px_before(t) as f64;
            let lt = ladder_at(m, t);
            let p0 = if lt != NO_LADDER {
                let (asks, bids) = lad_sides(m, lt);
                if asks.is_empty() || bids.is_empty() {
                    last
                } else {
                    (asks[0][0] as f64 + bids[0][0] as f64) / 2.0
                }
            } else {
                last
            };
            let s5 = dec.sigma5[d] as f64;
            pts.push(Pt {
                t,
                q,
                p0,
                sig: if s5.is_finite() {
                    s5.max(R_FLOOR)
                } else {
                    R_FLOOR
                },
                last_px: last,
                lad_q: ladder_at(m, q),
                ia: m.tr_from(t) as u32,
                ib: m.tr_from(q + 1) as u32,
                ma: m.mk_ts.partition_point(|&x| x < t) as u32,
                mb: m.mk_ts.partition_point(|&x| x <= q) as u32,
                fa: m.funding.partition_point(|x| x.0 < t) as u32,
                fb: m.funding.partition_point(|x| x.0 <= q) as u32,
            });
        }
        Env {
            m,
            pts,
            tick,
            w1,
            end_ti: m.tr_from(w1 + 1) as u32,
            end_mj: m.mk_ts.partition_point(|&x| x <= w1) as u32,
            end_fi: m.funding.partition_point(|x| x.0 <= w1) as u32,
        }
    }

    pub fn n(&self) -> usize {
        self.pts.len()
    }

    /// Phase A window of point d (events since the previous action up to, not including, t_d).
    pub fn win_a(&self, d: usize) -> Win {
        let p = &self.pts[d];
        let (ti0, mj0, fi0) = if d == 0 {
            (p.ia, p.ma, p.fa)
        } else {
            let q = &self.pts[d - 1];
            (q.ib, q.mb, q.fb)
        };
        Win {
            ti0,
            ti1: p.ia,
            mj0,
            mj1: p.ma,
            fi0,
            fi1: p.fa,
            defer_after: p.t,
        }
    }

    /// Phase B window of point d: [t, q].
    pub fn win_b(&self, d: usize) -> Win {
        let p = &self.pts[d];
        Win {
            ti0: p.ia,
            ti1: p.ib,
            mj0: p.ma,
            mj1: p.mb,
            fi0: p.fa,
            fi1: p.fb,
            defer_after: i64::MAX,
        }
    }

    /// Final window: from the last action to W end.
    pub fn win_end(&self) -> Win {
        let p = &self.pts[self.pts.len() - 1];
        Win {
            ti0: p.ib,
            ti1: self.end_ti,
            mj0: p.mb,
            mj1: self.end_mj,
            fi0: p.fb,
            fi1: self.end_fi,
            defer_after: i64::MAX,
        }
    }

    fn round(&self, px: f64) -> f64 {
        (px / self.tick).round() * self.tick
    }
    fn floor(&self, px: f64) -> f64 {
        (px / self.tick).floor() * self.tick
    }
    fn ceil(&self, px: f64) -> f64 {
        (px / self.tick).ceil() * self.tick
    }
}

// ───────────────────────────── logging ─────────────────────────────

/// One fill (market, limit, stop, take, liquidation, death close, W-end close) for the trade list of the audit.
#[derive(Debug, Clone, Copy)]
pub struct Fill {
    pub t: i64,
    pub d: u32,
    pub kind: u8,
    /// Signed notional of the fill ($, positive = buy).
    pub usd: f32,
    pub px: f64,
    /// Realised $ of this fill, fee included.
    pub pnl: f32,
    pub fee: f32,
    /// Position notional after the fill at its price ($, signed).
    pub pos_usd: f32,
    pub life: u16,
    /// Leverage of the position after the fill and its distance to the liquidation price on the mark, in bps of the fill price (0 when flat).
    pub lev: u16,
    pub liq_dist_bps: f32,
}

pub trait Log {
    const ON: bool;
    fn fill(&mut self, f: Fill);
}

pub struct NoLog;
impl Log for NoLog {
    const ON: bool = false;
    #[inline(always)]
    fn fill(&mut self, _f: Fill) {}
}

#[derive(Default)]
pub struct VecLog {
    pub v: Vec<Fill>,
    /// Current decision index (stamped on the fills).
    pub d: u32,
}
impl Log for VecLog {
    const ON: bool = true;
    fn fill(&mut self, mut f: Fill) {
        f.d = self.d;
        self.v.push(f);
    }
}

// ───────────────────────────── result accumulator (a monoid) ─────────────────────────────

/// What a stretch of a session adds to its result. Stretches compose (`then`) exactly, so sessions that merge keep their own
/// past and share the future: result(start) = seg(start) ⊕ seg(next) ⊕ …
#[derive(Debug, Clone, Copy)]
pub struct Seg {
    /// Realised $ (fees, funding, liquidations included).
    pub d_eq: f64,
    /// Min / max of the marked equity relative to the stretch start (realised so far + open P&L), and the largest drawdown.
    pub mn: f64,
    pub mx: f64,
    pub maxdd: f64,
    pub fills: u32,
    pub trips: u32,
    pub deaths: u32,
    pub liqs: u32,
    pub lev_raised: u32,
    pub lev_capped: u32,
    pub first_death: i64,
    /// $ of market orders and of the part of them filled outside the ladder (prints).
    pub usd_mkt: f64,
    pub usd_out: f64,
    pub kind_pnl: [f64; NK],
    pub kind_n: [u32; NK],
}

impl Default for Seg {
    fn default() -> Self {
        Seg {
            d_eq: 0.0,
            mn: f64::INFINITY,
            mx: f64::NEG_INFINITY,
            maxdd: 0.0,
            fills: 0,
            trips: 0,
            deaths: 0,
            liqs: 0,
            lev_raised: 0,
            lev_capped: 0,
            first_death: i64::MAX,
            usd_mkt: 0.0,
            usd_out: 0.0,
            kind_pnl: [0.0; NK],
            kind_n: [0; NK],
        }
    }
}

impl Seg {
    #[inline]
    pub fn observe(&mut self, x: f64) {
        self.mn = self.mn.min(x);
        self.mx = self.mx.max(x);
        self.maxdd = self.maxdd.max(self.mx - x);
    }

    /// self followed by `q`.
    pub fn then(&self, q: &Seg) -> Seg {
        let mut r = *self;
        r.d_eq = self.d_eq + q.d_eq;
        r.mn = self.mn.min(self.d_eq + q.mn);
        r.mx = self.mx.max(self.d_eq + q.mx);
        r.maxdd = self.maxdd.max(q.maxdd).max(self.mx - (self.d_eq + q.mn));
        r.fills += q.fills;
        r.trips += q.trips;
        r.deaths += q.deaths;
        r.liqs += q.liqs;
        r.lev_raised += q.lev_raised;
        r.lev_capped += q.lev_capped;
        if self.first_death == i64::MAX {
            r.first_death = q.first_death;
        }
        r.usd_mkt += q.usd_mkt;
        r.usd_out += q.usd_out;
        for k in 0..NK {
            r.kind_pnl[k] += q.kind_pnl[k];
            r.kind_n[k] += q.kind_n[k];
        }
        r
    }
}

// ───────────────────────────── session state ─────────────────────────────

/// Resting entry limit (the exposure change).
#[derive(Debug, Clone, Copy, Default)]
pub struct Lim {
    pub on: bool,
    pub buy: bool,
    pub px: f64,
    /// Quantity (positive) and its notional at the limit price.
    pub dq: f64,
    pub usd: f64,
    pub queue: f64,
    pub cum: f64,
    pub strict: bool,
}

/// Protective stop-market.
#[derive(Debug, Clone, Copy, Default)]
pub struct Trig {
    pub on: bool,
    pub dir: i8,
    pub trail: bool,
    pub px: f64,
    /// Distance as a price fraction (k · σ5 at the time it was set).
    pub dist: f64,
    pub best: f64,
}

/// Reduce-only take (resting limit).
#[derive(Debug, Clone, Copy, Default)]
pub struct Tk {
    pub on: bool,
    pub dir: i8,
    pub trail: bool,
    pub px: f64,
    pub dist: f64,
    pub best: f64,
    pub queue: f64,
    pub cum: f64,
    pub strict: bool,
    /// Trailing take: activated (a print reached `px` in profit); `best` then trails the best price.
    pub act: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Sess {
    /// Signed quantity in `usd / price_e8` units; notional at price p = qty · p.
    pub qty: f64,
    pub vwap: f64,
    pub lev: u32,
    pub open_t: i64,
    /// Life peak of the marked equity minus the realised equity (≥ the open P&L at the peak): drawdown = gap − open P&L.
    pub gap: f64,
    /// Wallet of the life ($, amendment 12): $1,500 at the life start + the life's realised $ (fees, funding, liquidation
    /// included); the isolated margin of the position (notional / L) comes from it.
    pub wal: f64,
    pub lim: Lim,
    pub stop: Trig,
    pub take: Tk,
    pub pend_t: i64,
    pub pend_k: u8,
    /// Print-consumption cursors of the market orders of this session: (first not fully consumed print index, remaining $
    /// of that print or −1 untouched), for buy-aggressor and sell-aggressor prints.
    pub cb: (u32, f64),
    pub cs: (u32, f64),
    pub seg: Seg,
}

pub const KEY_LEN: usize = 40;

impl Sess {
    pub fn flat() -> Self {
        Sess {
            qty: 0.0,
            vwap: 0.0,
            lev: 1,
            open_t: 0,
            gap: 0.0,
            wal: CAPITAL_USD,
            lim: Lim::default(),
            stop: Trig::default(),
            take: Tk::default(),
            pend_t: NO_PEND,
            pend_k: 0,
            cb: (0, -1.0),
            cs: (0, -1.0),
            seg: Seg::default(),
        }
    }

    /// Liquidation price on the mark (isolated margin, the bracket's maintenance rate and cumulative amount).
    fn liq_px(&self) -> f64 {
        let n0 = self.qty.abs() * self.vwap;
        let (_, mm, cum) = tier(n0);
        let l = self.lev as f64;
        if self.qty > 0.0 {
            self.vwap * (1.0 - 1.0 / l - cum / n0) / (1.0 - mm)
        } else {
            self.vwap * (1.0 + 1.0 / l + cum / n0) / (1.0 + mm)
        }
    }

    #[inline]
    fn armed(&self) -> bool {
        self.qty != 0.0 || self.lim.on
    }

    /// Canonical bits of everything that decides the future of the session (the result counters are not part of it). Print
    /// cursors that lie before the first trade a future order can reach are normalised away (`i_floor` = first trade index
    /// with ts ≥ the next arrival).
    pub fn key(&self, i_floor: u32) -> [u64; KEY_LEN] {
        let mut k = [0u64; KEY_LEN];
        let b = |x: f64| x.to_bits();
        k[0] = b(self.qty);
        k[1] = b(self.vwap);
        // leverage is a property of a position or of a pending order; flat and idle sessions are alike
        let lev = if self.qty == 0.0 && !self.lim.on {
            1
        } else {
            self.lev
        };
        k[2] = lev as u64 | (self.pend_k as u64) << 32;
        k[3] = self.open_t as u64;
        k[4] = b(self.gap);
        k[26] = b(self.wal);
        let l = &self.lim;
        if l.on {
            k[5] = 1 | (l.buy as u64) << 1 | (l.strict as u64) << 2;
            k[6] = b(l.px);
            k[7] = b(l.dq);
            k[8] = b(l.usd);
            k[9] = b(l.queue);
            k[10] = b(l.cum);
        }
        let s = &self.stop;
        if s.on {
            k[11] = 1 | (s.trail as u64) << 1 | ((s.dir as i64 + 1) as u64) << 2;
            k[12] = b(s.px);
            k[13] = b(s.dist);
            k[14] = b(s.best);
        }
        let t = &self.take;
        if t.on {
            k[15] = 1
                | (t.trail as u64) << 1
                | ((t.dir as i64 + 1) as u64) << 2
                | (t.strict as u64) << 4
                | (t.act as u64) << 5;
            k[16] = b(t.px);
            k[17] = b(t.dist);
            k[18] = b(t.best);
            k[19] = b(t.queue);
            k[20] = b(t.cum);
        }
        k[21] = self.pend_t as u64;
        // a cursor that no order arriving from the floor on can reach is the same as none (an untouched print at the floor
        // index also; only a partly consumed print at the floor index or anything beyond it matters)
        let keep = |c: (u32, f64)| c.0 > i_floor || (c.0 == i_floor && c.1 >= 0.0);
        if keep(self.cb) {
            k[22] = self.cb.0 as u64;
            k[23] = b(self.cb.1);
        }
        if keep(self.cs) {
            k[24] = self.cs.0 as u64;
            k[25] = b(self.cs.1);
        }
        k
    }

    /// Open P&L ($) at price px.
    #[inline]
    pub fn open_pnl(&self, px: f64) -> f64 {
        if self.qty == 0.0 {
            0.0
        } else {
            self.qty * (px - self.vwap)
        }
    }

    /// Marked equity relative to the stretch start.
    #[inline]
    pub fn marked(&self, px: f64) -> f64 {
        self.seg.d_eq + self.open_pnl(px)
    }

    fn book(&mut self, v: f64, kind: u8) {
        self.seg.d_eq += v;
        self.gap -= v;
        self.wal += v;
        self.seg.kind_pnl[kind as usize] += v;
        self.seg.kind_n[kind as usize] += 1;
    }

    fn new_life(&mut self, t: i64) {
        self.seg.deaths += 1;
        if self.seg.first_death == i64::MAX {
            self.seg.first_death = t;
        }
        self.qty = 0.0;
        self.vwap = 0.0;
        self.lev = 1;
        self.open_t = 0;
        self.gap = 0.0;
        self.wal = CAPITAL_USD;
        self.lim = Lim::default();
        self.stop = Trig::default();
        self.take = Tk::default();
        self.pend_t = NO_PEND;
        self.pend_k = 0;
    }

    /// Apply a fill of `dq` coins at `px` (fee rate `fee_rate`) at time `ts`: realised P&L, VWAP, counters, margin
    /// feasibility, life peak. Returns true when the wallet is bust (amendment 12).
    fn apply_fill<L: Log>(
        &mut self,
        dq: f64,
        px: f64,
        fee_rate: f64,
        ts: i64,
        kind: u8,
        log: &mut L,
    ) -> bool {
        if dq == 0.0 {
            return false;
        }
        let q0 = self.qty;
        let mut real = 0.0;
        let mut q1 = q0 + dq;
        if q1.abs() <= q0.abs().max(dq.abs()) * 1e-12 {
            q1 = 0.0;
        }
        let reducing = q0 != 0.0 && (q0 > 0.0) != (dq > 0.0);
        if reducing {
            let closed = dq.abs().min(q0.abs()) * q0.signum();
            real = closed * (px - self.vwap);
        }
        if q0 == 0.0 || !reducing {
            self.vwap = (q0.abs() * self.vwap + dq.abs() * px) / (q0.abs() + dq.abs());
        } else if q1 != 0.0 && (q1 > 0.0) != (q0 > 0.0) {
            self.vwap = px;
        }
        let fee = fee_rate * dq.abs() * px;
        let flip = reducing && q1 != 0.0 && (q1 > 0.0) != (q0 > 0.0);
        if q0 == 0.0 || flip {
            self.open_t = ts;
        }
        if reducing && (q1 == 0.0 || flip) {
            self.seg.trips += 1;
        }
        self.qty = q1;
        self.seg.fills += 1;
        self.book(real - fee, kind);
        if q1 == 0.0 {
            self.vwap = 0.0;
            self.open_t = 0;
            self.stop = Trig::default();
            self.take = Tk::default();
        } else if flip {
            self.stop = Trig::default();
            self.take = Tk::default();
        }
        if q1 != 0.0 {
            let (lo, hi) = lev_bounds(q1.abs() * self.vwap, self.wal);
            if self.lev < lo {
                self.lev = lo;
                self.seg.lev_raised += 1;
            } else if self.lev > hi {
                self.lev = hi;
                self.seg.lev_capped += 1;
            }
        }
        let u = self.open_pnl(px);
        self.gap = self.gap.max(u);
        self.seg.observe(self.seg.d_eq + u);
        if L::ON {
            log.fill(Fill {
                t: ts,
                d: 0,
                kind,
                usd: (dq * px) as f32,
                px,
                pnl: (real - fee) as f32,
                fee: fee as f32,
                pos_usd: (q1 * px) as f32,
                life: self.seg.deaths as u16,
                lev: self.lev as u16,
                liq_dist_bps: if q1 != 0.0 {
                    ((self.liq_px() - px).abs() / px * 1e4) as f32
                } else {
                    0.0
                },
            });
        }
        self.bust()
    }

    /// Bust (amendment 12): the wallet (posted margin included) is below the margin of the exchange minimum order at the
    /// largest leverage — no position can be opened; the life ends.
    #[inline]
    fn bust(&self) -> bool {
        self.wal < MIN_ORDER_USD / L_MAX as f64
    }

    // ─────────────── market orders ───────────────

    /// A market order of `qty` coins (buy or sell) arriving at `arrival`: the exact book walk on the ladder `lad`, the
    /// remainder (thinner book, unverified book) from the subsequent same-side prints by their volume at their prices, no
    /// print used by two orders of this session. Returns (filled qty, VWAP, last fill time, $ filled outside the ladder).
    fn market_walk(
        &mut self,
        e: &Env,
        arrival: i64,
        lad: u32,
        buy: bool,
        qty: f64,
    ) -> (f64, f64, i64, f64) {
        let m = e.m;
        let mut left = qty;
        let mut cost = 0.0;
        let mut t_last = arrival;
        let mut usd_out = 0.0;
        if lad != NO_LADDER {
            let (asks, bids) = lad_sides(m, lad);
            let side = if buy { asks } else { bids };
            let mut prev = 0.0f64;
            for en in side {
                let lvl = en[1] as f64 - prev;
                prev = en[1] as f64;
                let px = en[0] as f64;
                if lvl <= 0.0 || px <= 0.0 {
                    continue;
                }
                let take = (lvl / px).min(left);
                cost += take * px;
                left -= take;
                if left <= qty * 1e-12 {
                    left = 0.0;
                    break;
                }
            }
        }
        if left > 0.0 {
            let cur = if buy { &mut self.cb } else { &mut self.cs };
            let mut i = (cur.0 as usize).max(m.tr_from(arrival));
            let n = m.tr_ts.len();
            while i < n && left > 0.0 {
                if m.tr_buy[i] == buy {
                    let px = m.tr_px[i] as f64;
                    let usd_avail = if cur.0 as usize == i && cur.1 >= 0.0 {
                        cur.1
                    } else {
                        m.tr_usd[i]
                    };
                    let avail = usd_avail / px;
                    let take = avail.min(left);
                    cost += take * px;
                    usd_out += take * px;
                    left -= take;
                    t_last = m.tr_ts[i];
                    if take < avail {
                        *cur = (i as u32, usd_avail - take * px);
                        left = 0.0;
                        break;
                    }
                    *cur = (i as u32 + 1, -1.0);
                }
                i += 1;
            }
            if left > 0.0 {
                // the stream ended: the rest at the last trade price
                let px = (m.px_before(i64::MAX) as f64).max(1.0);
                cost += left * px;
                usd_out += left * px;
                left = 0.0;
            }
        }
        let _ = left;
        (qty, cost / qty, t_last, usd_out)
    }

    /// Market order for the signed `dq` coins at `arrival` (taker fee), accounted as one fill. Returns the death flag.
    fn market<L: Log>(
        &mut self,
        e: &Env,
        arrival: i64,
        lad: u32,
        dq: f64,
        kind: u8,
        log: &mut L,
    ) -> bool {
        if dq == 0.0 {
            return false;
        }
        let (q, px, t_last, usd_out) = self.market_walk(e, arrival, lad, dq > 0.0, dq.abs());
        self.seg.usd_mkt += q * px;
        self.seg.usd_out += usd_out;
        self.apply_fill(dq, px, FEE, t_last, kind, log)
    }

    /// Close the whole position at market (arrival time).
    fn close_all<L: Log>(&mut self, e: &Env, arrival: i64, kind: u8, log: &mut L) {
        if self.qty != 0.0 {
            let lad = ladder_at(e.m, arrival);
            let dq = -self.qty;
            let _ = self.market(e, arrival, lad, dq, kind, log);
        }
    }

    /// Death (bust): close at market, a new life starts flat at once.
    fn die<L: Log>(&mut self, e: &Env, arrival: i64, log: &mut L) {
        self.close_all(e, arrival, K_DEATH, log);
        self.new_life(arrival);
    }

    /// A triggered exit (stop, death) arriving at `arrival`: executes now, or stays in flight when it arrives after the
    /// decision time of phase A.
    fn exit<L: Log>(&mut self, e: &Env, w: &Win, arrival: i64, kind: u8, log: &mut L) {
        if arrival > w.defer_after {
            self.pend_t = arrival;
            self.pend_k = kind;
        } else {
            self.run_exit(e, arrival, kind, log);
        }
    }

    fn run_exit<L: Log>(&mut self, e: &Env, arrival: i64, kind: u8, log: &mut L) {
        match kind {
            PEND_STOP | PEND_TAKE => {
                let lad = ladder_at(e.m, arrival);
                let dq = -self.qty;
                let fk = if kind == PEND_TAKE { K_TAKE } else { K_STOP };
                let dead = self.market(e, arrival, lad, dq, fk, log);
                if dead {
                    self.die(e, arrival, log);
                }
            }
            _ => self.die(e, arrival, log),
        }
    }

    /// The in-flight exit (if any) executes first thing in phase B.
    pub fn run_pending<L: Log>(&mut self, e: &Env, log: &mut L) {
        if self.pend_t != NO_PEND {
            let (t, k) = (self.pend_t, self.pend_k);
            self.pend_t = NO_PEND;
            self.pend_k = 0;
            if self.qty != 0.0 {
                self.run_exit(e, t, k, log);
            }
        }
    }

    fn pay_funding(&mut self, e: &Env, fi: &mut u32, fi1: u32, upto: i64) {
        while *fi < fi1 {
            let (ft, rate) = e.m.funding[*fi as usize];
            if ft > upto {
                break;
            }
            if self.qty != 0.0 {
                let mk = e.m.mark_before(ft) as f64;
                let mk = if mk > 0.0 { mk } else { self.vwap };
                let pay = self.qty * mk * rate;
                self.book(-pay, K_FUND);
            }
            *fi += 1;
        }
    }

    // ─────────────── the scan ───────────────

    /// Thresholds (trade prices, mark prices) whose touch can change the session.
    fn thresholds(&self) -> [f64; 4] {
        let (mut up, mut dn, mut mup, mut mdn) = (
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        );
        if self.lim.on {
            if self.lim.buy {
                dn = dn.max(self.lim.px);
            } else {
                up = up.min(self.lim.px);
            }
        }
        if self.qty != 0.0 && self.pend_t == NO_PEND {
            let dir: i8 = if self.qty > 0.0 { 1 } else { -1 };
            if self.stop.on && self.stop.dir == dir {
                if dir > 0 {
                    dn = dn.max(self.stop.px);
                } else {
                    up = up.min(self.stop.px);
                }
                if self.stop.trail {
                    if dir > 0 {
                        up = up.min(self.stop.best + 0.5);
                    } else {
                        dn = dn.max(self.stop.best - 0.5);
                    }
                }
            }
            if self.take.on && self.take.dir == dir {
                let k = &self.take;
                if !k.trail {
                    // fixed: a resting limit on the profit side
                    if dir > 0 {
                        up = up.min(k.px);
                    } else {
                        dn = dn.max(k.px);
                    }
                } else if !k.act {
                    // trailing, dormant: the activation level
                    if dir > 0 {
                        up = up.min(k.px);
                    } else {
                        dn = dn.max(k.px);
                    }
                } else if dir > 0 {
                    // trailing, active: a new best, or the callback level
                    up = up.min(k.best + 0.5);
                    dn = dn.max(Self::trail_level(k));
                } else {
                    dn = dn.max(k.best - 0.5);
                    up = up.min(Self::trail_level(k));
                }
            }
            let liq = self.liq_px();
            if dir > 0 {
                mdn = mdn.max(liq);
            } else {
                mup = mup.min(liq);
            }
        }
        [up, dn, mup, mdn]
    }

    /// Advance the session over the window `w` (see the module doc). `fi` is the funding cursor.
    pub fn scan<L: Log>(&mut self, e: &Env, w: &Win, log: &mut L) {
        let m = e.m;
        let (mut ti, ti1) = (w.ti0 as usize, w.ti1 as usize);
        let (mut mj, mj1) = (w.mj0 as usize, w.mj1 as usize);
        let mut fi = w.fi0;
        let mut t_hi = i64::MIN;
        if ti1 > ti {
            t_hi = t_hi.max(m.tr_ts[ti1 - 1]);
        }
        if mj1 > mj {
            t_hi = t_hi.max(m.mk_ts[mj1 - 1]);
        }
        while self.armed() && t_hi != i64::MIN {
            let t_tr = if ti < ti1 { m.tr_ts[ti] } else { i64::MAX };
            let t_mk = if mj < mj1 { m.mk_ts[mj] } else { i64::MAX };
            let t_next = t_tr.min(t_mk);
            if t_next == i64::MAX {
                break;
            }
            let sa = m.sec_of(t_next);
            let sb = (m.sec_of(t_hi) + 1).min(m.sec_hi.len());
            if sa >= sb {
                break;
            }
            let [up, dn, mup, mdn] = self.thresholds();
            // O(1) screen: can anything in the whole window touch a level at all?
            let (hi, lo) = range_hl(&m.st_hi, &m.st_lo, sa, sb);
            let (mhi, mlo) = range_hl(&m.mst_hi, &m.mst_lo, sa, sb);
            if !((hi as f64) >= up
                || (lo as f64) <= dn
                || (mhi as f64) >= mup
                || (mlo as f64) <= mdn)
            {
                break;
            }
            let s2 = m
                .first_touch(sa, sb, up, dn)
                .min(m.first_touch_mark(sa, sb, mup, mdn));
            if s2 >= sb {
                break;
            }
            let t_sec = m.sec0 + s2 as i64 * NS_S;
            if s2 > sa {
                ti = ti.max(m.sec_first[s2] as usize);
                mj = mj.max(m.mk_ts.partition_point(|&x| x < t_sec));
            }
            let t_end = t_sec + NS_S;
            let mut th = [up, dn, mup, mdn];
            loop {
                if !self.armed() {
                    break;
                }
                // items that cannot touch any level are no-ops: skip them without looking at the state
                while ti < ti1 && m.tr_ts[ti] < t_end {
                    let px = m.tr_px[ti] as f64;
                    if px >= th[0] || px <= th[1] {
                        break;
                    }
                    ti += 1;
                }
                while mj < mj1 && m.mk_ts[mj] < t_end {
                    let mk = m.mk_px[mj] as f64;
                    if mk >= th[2] || mk <= th[3] {
                        break;
                    }
                    mj += 1;
                }
                let t_tr = if ti < ti1 { m.tr_ts[ti] } else { i64::MAX };
                let t_mk = if mj < mj1 { m.mk_ts[mj] } else { i64::MAX };
                if t_tr.min(t_mk) >= t_end {
                    break;
                }
                if t_mk <= t_tr {
                    self.on_mark(e, w, mj, &mut fi, log);
                    mj += 1;
                } else {
                    self.on_trade(e, w, ti, &mut fi, log);
                    ti += 1;
                }
                th = self.thresholds();
            }
            if ti >= ti1 && mj >= mj1 {
                break;
            }
        }
        self.pay_funding(e, &mut fi, w.fi1, i64::MAX);
    }

    fn on_mark<L: Log>(&mut self, e: &Env, w: &Win, j: usize, fi: &mut u32, log: &mut L) {
        if self.qty == 0.0 || self.pend_t != NO_PEND {
            return;
        }
        let (ts, mk) = (e.m.mk_ts[j], e.m.mk_px[j] as f64);
        let lq = self.liq_px();
        let liq = if self.qty > 0.0 { mk <= lq } else { mk >= lq };
        if liq {
            self.pay_funding(e, fi, w.fi1, ts);
            let margin = self.qty.abs() * self.vwap / self.lev as f64;
            let (usd, pos_px) = (self.qty * self.vwap, self.vwap);
            self.seg.liqs += 1;
            self.seg.fills += 1;
            self.seg.trips += 1;
            self.book(-margin, K_LIQ);
            if L::ON {
                log.fill(Fill {
                    t: ts,
                    d: 0,
                    kind: K_LIQ,
                    usd: -usd as f32,
                    px: pos_px,
                    pnl: -margin as f32,
                    fee: 0.0,
                    pos_usd: 0.0,
                    life: self.seg.deaths as u16,
                    lev: self.lev as u16,
                    liq_dist_bps: 0.0,
                });
            }
            self.qty = 0.0;
            self.vwap = 0.0;
            self.open_t = 0;
            self.stop = Trig::default();
            self.take = Tk::default();
            self.seg.observe(self.seg.d_eq);
            // amendment 12: the liquidation is the death; a new life with a fresh wallet
            self.new_life(ts);
        }
    }

    fn on_trade<L: Log>(&mut self, e: &Env, w: &Win, i: usize, fi: &mut u32, log: &mut L) {
        let m = e.m;
        let (ts, px, buy, usd) = (m.tr_ts[i], m.tr_px[i] as f64, m.tr_buy[i], m.tr_usd[i]);
        // 1. the resting entry limit
        if self.lim.on {
            let l = &mut self.lim;
            let through = if l.buy { px <= l.px } else { px >= l.px };
            if through {
                if l.buy != buy {
                    l.cum += usd;
                }
                if (l.buy && px < l.px) || (!l.buy && px > l.px) {
                    l.strict = true;
                }
                if l.strict && l.cum >= l.queue + l.usd {
                    let (dq, lpx) = (if l.buy { l.dq } else { -l.dq }, l.px);
                    self.lim = Lim::default();
                    self.pay_funding(e, fi, w.fi1, ts);
                    if self.apply_fill(dq, lpx, FEE_MAKER, ts, K_LIMIT, log) {
                        self.after_death_check(e, w, ts, log);
                    }
                }
            }
        }
        if self.qty == 0.0 || self.pend_t != NO_PEND {
            return;
        }
        let dir: i8 = if self.qty > 0.0 { 1 } else { -1 };
        // 2a. the trailing take: dormant until a print reaches the activation level in profit, then it trails the best price
        // and closes the whole position by a reduce-only market order on a print at or through best ∓ callback
        if self.take.on && self.take.trail && self.take.dir == dir {
            let (act, lvl) = (self.take.act, Self::trail_level(&self.take));
            if !act {
                let reached = if dir > 0 {
                    px >= self.take.px && px > self.vwap
                } else {
                    px <= self.take.px && px < self.vwap
                };
                if reached {
                    self.take.act = true;
                    self.take.best = px;
                }
            } else {
                let hit = if dir > 0 { px <= lvl } else { px >= lvl };
                if hit {
                    self.pay_funding(e, fi, w.fi1, ts);
                    self.exit(e, w, ts + LAT_NS, PEND_TAKE, log);
                    return;
                }
                if (dir > 0 && px > self.take.best) || (dir < 0 && px < self.take.best) {
                    self.take.best = px;
                }
            }
        }
        // 2. the fixed take (a resting limit on the profit side: sell above for a long)
        if self.take.on && !self.take.trail && self.take.dir == dir {
            let sell = dir > 0;
            let k = &mut self.take;
            let through = if sell { px >= k.px } else { px <= k.px };
            if through {
                if sell == buy {
                    k.cum += usd;
                }
                if (sell && px > k.px) || (!sell && px < k.px) {
                    k.strict = true;
                }
                if k.strict && k.cum >= k.queue + self.qty.abs() * k.px {
                    let kpx = k.px;
                    let dq = -self.qty;
                    self.take = Tk::default();
                    self.pay_funding(e, fi, w.fi1, ts);
                    if self.apply_fill(dq, kpx, FEE_MAKER, ts, K_TAKE, log) {
                        self.after_death_check(e, w, ts, log);
                    }
                    return;
                }
            }
        }
        // 3. the stop (trade at or through → market at + 4 ms)
        if self.stop.on && self.stop.dir == dir {
            let hit = if dir > 0 {
                px <= self.stop.px
            } else {
                px >= self.stop.px
            };
            if hit {
                self.pay_funding(e, fi, w.fi1, ts);
                self.exit(e, w, ts + LAT_NS, PEND_STOP, log);
                return;
            }
        }
        // 4. trailing levels follow the best trade price
        if self.stop.on && self.stop.trail && self.stop.dir == dir {
            let s = &mut self.stop;
            if (dir > 0 && px > s.best) || (dir < 0 && px < s.best) {
                s.best = px;
                let lvl = e.round(px * (1.0 - dir as f64 * s.dist));
                if (dir > 0 && lvl > s.px) || (dir < 0 && lvl < s.px) {
                    s.px = lvl;
                }
            }
        }
    }

    /// Callback level of an active trailing take: best price ∓ the callback, .
    fn trail_level(k: &Tk) -> f64 {
        k.best * (1.0 - k.dir as f64 * k.dist)
    }

    /// The wallet went bust at a fill at time ts: flat → new life at once, else the close is scheduled.
    fn after_death_check<L: Log>(&mut self, e: &Env, w: &Win, ts: i64, log: &mut L) {
        if self.qty == 0.0 {
            self.new_life(ts);
        } else {
            self.exit(e, w, ts + LAT_NS, PEND_DEATH, log);
        }
    }

    // ─────────────── decision point ───────────────

    /// Checkpoint at t_d: the life's peak at the last trade (drawdown observation), the bust rule (the close arrives at q).
    pub fn checkpoint<L: Log>(&mut self, e: &Env, d: usize, log: &mut L) {
        let p = &e.pts[d];
        let u = self.open_pnl(p.last_px);
        self.gap = self.gap.max(u);
        self.seg.observe(self.seg.d_eq + u);
        if self.bust() && self.pend_k != PEND_DEATH {
            self.die(e, p.q, log);
            self.seg.observe(self.seg.d_eq);
        }
    }

    /// Own-state features of the observation (all derived from the state and the point).
    pub fn own_feat(&self, e: &Env, d: usize, out: &mut [f32]) {
        let p = &e.pts[d];
        let c = |x: f64, lo: f64, hi: f64| x.clamp(lo, hi) as f32;
        let flat = self.qty == 0.0;
        out[..N_OWN].fill(0.0);
        if !flat {
            let u = self.open_pnl(p.last_px);
            out[0] = c(self.qty * p.p0 / super::BOUND_USD, -1.5, 1.5);
            out[1] = self.lev as f32 / super::L_MAX as f32;
            out[2] = c((self.vwap / p.p0 - 1.0) / p.sig / 5.0, -2.0, 2.0);
            out[3] = c(u / 100.0, -5.0, 5.0);
            out[5] = (1.0 + (p.t - self.open_t).max(0) as f64 / 60e9).ln() as f32 / 5.0;
        }
        let u = self.open_pnl(p.last_px);
        out[4] = c((self.gap - u) / DD_SCALE_USD, 0.0, 1.0);
        if self.stop.on {
            out[6] = c(
                (p.p0 - self.stop.px) * self.stop.dir as f64 / p.p0 / p.sig / 8.0,
                -2.0,
                2.0,
            );
            out[7] = self.stop.trail as u8 as f32;
        }
        if self.take.on {
            out[8] = c(
                (self.take.px - p.p0) * self.take.dir as f64 / p.p0 / p.sig / 8.0,
                -2.0,
                2.0,
            );
            out[9] = self.take.trail as u8 as f32;
        }
        if self.lim.on {
            out[10] = c((self.lim.px - p.p0) / p.p0 / p.sig / 3.0, -2.0, 2.0);
        }
    }

    /// Cancel / keep / place the orders of action `a` at arrival q_d and execute the market part by the exact book walk.
    pub fn act<L: Log>(&mut self, e: &Env, d: usize, a: &Act, log: &mut L) {
        let p = &e.pts[d];
        let m = e.m;
        if !matches!(a.exec, Exec::Keep) {
            self.lim = Lim::default();
        }
        let cur_usd = self.qty * p.p0;
        // amendment 12: the isolated margin at the bracket's maximum leverage must fit the life's wallet (binds only when
        // the wallet is below $250: 20× of $5,000)
        let cap = self.wal.max(0.0) * tier(a.target_usd.abs()).0 as f64;
        let target = if a.target_usd.abs() > cap {
            self.seg.lev_capped += 1;
            a.target_usd.signum() * cap
        } else {
            a.target_usd
        };
        let delta = target - cur_usd;
        let held =
            a.keep_size && self.qty != 0.0 && target != 0.0 && (self.qty > 0.0) == (target > 0.0);
        let want = if matches!(a.exec, Exec::Keep) || delta.abs() < MIN_ORDER_USD || held {
            0.0
        } else {
            delta / p.p0
        };
        // leverage: the grid value, raised to the minimum that keeps notional / L ≤ the wallet and capped by the bracket's maximum
        let (lo, hi) = lev_bounds(cur_usd.abs().max(target.abs()), self.wal);
        let lev = a.lev.clamp(lo, hi);
        if lev > a.lev {
            self.seg.lev_raised += 1;
        } else if lev < a.lev {
            self.seg.lev_capped += 1;
        }
        self.lev = lev;
        match a.exec {
            Exec::Market if want != 0.0 => {
                if self.market(e, p.q, p.lad_q, want, K_MARKET, log) {
                    self.die(e, p.q, log);
                }
            }
            Exec::Limit(delta_sig) if want != 0.0 => {
                let buy = want > 0.0;
                let lpx = if buy {
                    e.floor(p.p0 * (1.0 - delta_sig * p.sig))
                } else {
                    e.ceil(p.p0 * (1.0 + delta_sig * p.sig))
                };
                if lpx > 0.0 {
                    let dq = want.abs() * p.p0 / lpx;
                    self.lim = Lim {
                        on: true,
                        buy,
                        px: lpx,
                        dq,
                        usd: dq * lpx,
                        queue: queue_at(m, p.lad_q, buy, lpx, e.tick),
                        cum: 0.0,
                        strict: false,
                    };
                }
            }
            _ => {}
        }
        // direction the protective orders refer to
        let dir: i8 = if self.qty > 0.0 {
            1
        } else if self.qty < 0.0 {
            -1
        } else if self.lim.on {
            if self.lim.buy {
                1
            } else {
                -1
            }
        } else {
            0
        };
        match a.stop {
            Ord2::Keep => {
                if self.stop.on && self.stop.dir != dir {
                    self.stop = Trig::default();
                }
            }
            Ord2::None => self.stop = Trig::default(),
            Ord2::New(k, trail) => {
                self.stop = Trig::default();
                if dir != 0 {
                    let dist = k * p.sig;
                    self.stop = Trig {
                        on: true,
                        dir,
                        trail,
                        px: e.round(p.p0 * (1.0 - dir as f64 * dist)),
                        dist,
                        best: p.p0,
                    };
                }
            }
        }
        match a.take {
            Ord2::Keep => {
                if self.take.on && self.take.dir != dir {
                    self.take = Tk::default();
                }
            }
            Ord2::None => self.take = Tk::default(),
            Ord2::New(k, trail) => {
                self.take = Tk::default();
                if dir != 0 {
                    let dist = k * p.sig;
                    let tpx = if dir > 0 {
                        e.ceil(p.p0 * (1.0 + dist))
                    } else {
                        e.floor(p.p0 * (1.0 - dist))
                    };
                    self.take = Tk {
                        on: true,
                        dir,
                        trail,
                        px: tpx,
                        dist,
                        best: p.p0,
                        // a fixed take of a long is a sell limit: it queues on the ask side (and the other way round); a
                        // trailing take is a market exit after its activation at `px`: no queue
                        queue: if trail {
                            0.0
                        } else {
                            queue_at(m, p.lad_q, dir < 0, tpx, e.tick)
                        },
                        cum: 0.0,
                        strict: false,
                        act: false,
                    };
                }
            }
        }
    }

    /// W end: the last window, then the open position is closed at market (`K_END`).
    pub fn finish<L: Log>(&mut self, e: &Env, log: &mut L) {
        self.run_pending(e, log);
        let w = e.win_end();
        self.scan(e, &w, log);
        self.run_pending(e, log);
        let q = e.w1 + LAT_NS;
        self.lim = Lim::default();
        self.close_all(e, q, K_END, log);
        self.seg.observe(self.seg.d_eq);
    }
}

/// $ resting at price `px` on the passive side of a buy (bid ladder) or sell (ask ladder) limit placed on ladder `lad`; 0
/// when the price is inside the spread, between two levels or beyond the stored ladder.
fn queue_at(m: &Market, lad: u32, buy: bool, px: f64, tick: f64) -> f64 {
    if lad == NO_LADDER {
        return 0.0;
    }
    let (asks, bids) = lad_sides(m, lad);
    let side = if buy { bids } else { asks };
    let mut prev = 0.0f64;
    for en in side {
        let lvl = en[1] as f64 - prev;
        prev = en[1] as f64;
        if (en[0] as f64 - px).abs() < tick * 0.5 {
            return lvl.max(0.0);
        }
    }
    0.0
}
