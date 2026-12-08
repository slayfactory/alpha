//! One forward pass over the event stream (TK-965, PS-1251 §1–§2, §5 features): the book, the market arrays the fill engine
//! needs (trades, a 50 ms book grid with book-walk prices, funding events), decision points and their features.
//! Every feature and event at decision time t reads only state built from events with receive time ≤ the triggering event
//! (the decision itself is stamped one nanosecond after it); orders arrive at t + 200 ms.

use super::book::DenseBook;
use super::evc::{self, K_DIFF, K_LIQ, K_MARK, K_OI, K_SNAP, K_TRADE};
use anyhow::Result;
use std::collections::VecDeque;
use std::path::Path;

pub const NS_S: i64 = 1_000_000_000;
pub const NS_MIN: i64 = 60 * NS_S;
pub const GRID_NS: i64 = 50_000_000;
/// The book ladder stored after every book message covers at least this notional per side (amendment 5).
pub const LADDER_USD: f64 = 4500.0;
pub const NO_LADDER: u32 = u32::MAX;
pub const NF: usize = 47;

pub const E_BURST: u8 = 1;
pub const E_LARGE: u8 = 2;
pub const E_LIQ: u8 = 3;
pub const E_WALL_EATEN: u8 = 4;
pub const E_WALL_PULLED: u8 = 5;
pub const E_WALL_ADDED: u8 = 6;
pub const E_IMB: u8 = 7;
pub const E_HIGH: u8 = 8;
pub const E_LOW: u8 = 9;
pub const E_SWING: u8 = 10;
pub const E_HEART: u8 = 11;
pub const N_ETYPES: usize = 12;

/// Fixed thresholds (PS-1251 §2).
pub struct Cfg {
    pub w0_ns: i64,
    pub w1_ns: i64,
    pub step_e8: i64,
    pub n_levels: usize,
}

/// Market arrays for the fill engine and marks.
#[derive(Default)]
pub struct Market {
    pub tr_ts: Vec<i64>,
    pub tr_px: Vec<i64>,
    pub tr_buy: Vec<bool>,
    pub tr_usd: Vec<f64>,
    pub cum_usd: Vec<f64>,
    pub cum_buy: Vec<f64>,
    /// Exact book state after every book message (amendment 5): exchange time and the ladder id (NO_LADDER = book not
    /// verified). Ladder k = entries lad[lad_start[k]..lad_start[k+1]]: first lad_na[k] ask levels from the best up, then
    /// bid levels from the best down; entry = (price e8, cumulative $ of the side up to and including the level).
    pub b_ts: Vec<i64>,
    pub b_lad: Vec<u32>,
    pub lad_start: Vec<u32>,
    pub lad_na: Vec<u16>,
    pub lad: Vec<[f32; 2]>,
    /// Mark price (exchange time, e8) and per-second mark high / low + sparse tables (liquidation on mark).
    pub mk_ts: Vec<i64>,
    pub mk_px: Vec<i64>,
    pub msec_hi: Vec<i64>,
    pub msec_lo: Vec<i64>,
    pub mst_hi: Vec<Vec<i64>>,
    pub mst_lo: Vec<Vec<i64>>,
    /// 50 ms grid (features only): depth within ±1 % of mid.
    pub g0: i64,
    pub g_depth1: Vec<f32>,
    /// Funding settlements: (time ns, rate).
    pub funding: Vec<(i64, f64)>,
    /// Per-second trade index (for the label scan): first trade index of each second, high / low e8.
    pub sec0: i64,
    pub sec_first: Vec<u32>,
    pub sec_hi: Vec<i64>,
    pub sec_lo: Vec<i64>,
    /// Sparse tables over seconds: st_hi[k][s] = max of sec_hi over [s, s + 2^k), st_lo likewise min (the first-touch index, F1).
    pub st_hi: Vec<Vec<i64>>,
    pub st_lo: Vec<Vec<i64>>,
    /// Prefix sums of g_depth1 (for the 30-min depth mean feature).
    pub g_depth_cum: Vec<f64>,
}

impl Market {
    /// Index of the first trade with ts ≥ t.
    pub fn tr_from(&self, t: i64) -> usize {
        self.tr_ts.partition_point(|&x| x < t)
    }

    /// Last trade price strictly before t (e8), 0 if none.
    pub fn px_before(&self, t: i64) -> i64 {
        let i = self.tr_from(t);
        if i == 0 {
            0
        } else {
            self.tr_px[i - 1]
        }
    }

    fn usd_between(&self, a: i64, b: i64) -> (f64, f64, usize) {
        let (i, j) = (self.tr_from(a), self.tr_from(b));
        (
            self.cum_usd[j] - self.cum_usd[i],
            self.cum_buy[j] - self.cum_buy[i],
            j - i,
        )
    }

    /// Book-walk VWAP (e8) of a market order of `usd` arriving at q on the exact book state after the last book message
    /// with exchange time ≤ q. None when that book is not verified or thinner than `usd`.
    pub fn walk_at(&self, q: i64, buy: bool, usd: f64) -> Option<f64> {
        let j = self.b_ts.partition_point(|&x| x <= q);
        if j == 0 {
            return None;
        }
        let k = self.b_lad[j - 1];
        if k == NO_LADDER {
            return None;
        }
        let (a, b) = (
            self.lad_start[k as usize] as usize,
            self.lad_start[k as usize + 1] as usize,
        );
        let na = self.lad_na[k as usize] as usize;
        let side = if buy {
            &self.lad[a..a + na]
        } else {
            &self.lad[a + na..b]
        };
        let (mut left, mut prev, mut qsum) = (usd, 0.0f64, 0.0f64);
        for e in side {
            let lvl = e[1] as f64 - prev;
            prev = e[1] as f64;
            let take = lvl.min(left);
            qsum += take / e[0] as f64;
            left -= take;
            if left <= 1e-9 {
                return Some(usd / qsum);
            }
        }
        None
    }

    /// Last mark price (e8) at or before t, 0 if none.
    pub fn mark_before(&self, t: i64) -> i64 {
        let i = self.mk_ts.partition_point(|&x| x <= t);
        if i == 0 {
            0
        } else {
            self.mk_px[i - 1]
        }
    }

    /// Fallback fill: first trade at or after q with the needed aggressor side (buy order fills at the ask = a taker-buy print).
    pub fn first_aggr(&self, q: i64, buy: bool) -> Option<(i64, f64)> {
        let mut i = self.tr_from(q);
        while i < self.tr_ts.len() {
            if self.tr_buy[i] == buy {
                return Some((self.tr_ts[i], self.tr_px[i] as f64));
            }
            i += 1;
        }
        None
    }

    /// Fill (time, price e8) of a market order of `usd` arriving at q (amendment 5): the book-walk VWAP on the exact book
    /// state at q; on an unverified (or too thin) book the first opposite-aggressor trade with exchange time ≥ q.
    pub fn fill(&self, q: i64, buy: bool, usd: f64) -> Option<(i64, f64)> {
        match self.walk_at(q, buy, usd) {
            Some(w) => Some((q, w)),
            None => self.first_aggr(q, buy),
        }
    }

    /// First second in [a, b) whose MARK high ≥ up or low ≤ dn; b when none.
    pub fn first_touch_mark(&self, a: usize, b: usize, up: f64, dn: f64) -> usize {
        let b = b.min(self.msec_hi.len());
        let mut i = a;
        let touch =
            |k: usize, i: usize| self.mst_hi[k][i] as f64 >= up || self.mst_lo[k][i] as f64 <= dn;
        for k in (0..self.mst_hi.len()).rev() {
            let w = 1usize << k;
            if i + w <= b && !touch(k, i) {
                i += w;
            }
        }
        i.min(b)
    }

    /// Second index of time t (clamped to the index range).
    pub fn sec_of(&self, t: i64) -> usize {
        (((t - self.sec0).max(0)) / NS_S) as usize
    }

    /// First second s in [a, b) whose trade high ≥ up or trade low ≤ dn; b when none. O(log n) by the sparse tables.
    pub fn first_touch(&self, a: usize, b: usize, up: f64, dn: f64) -> usize {
        let b = b.min(self.sec_hi.len());
        let mut i = a;
        let touch =
            |k: usize, i: usize| self.st_hi[k][i] as f64 >= up || self.st_lo[k][i] as f64 <= dn;
        for k in (0..self.st_hi.len()).rev() {
            let w = 1usize << k;
            if i + w <= b && !touch(k, i) {
                i += w;
            }
        }
        i.min(b)
    }

    pub fn build_sec_index(&mut self) {
        let n = self.tr_ts.len();
        if n == 0 {
            return;
        }
        self.sec0 = self.tr_ts[0] / NS_S * NS_S;
        let ns = ((self.tr_ts[n - 1] - self.sec0) / NS_S + 2) as usize;
        self.sec_first = vec![u32::MAX; ns + 1];
        self.sec_hi = vec![i64::MIN; ns];
        self.sec_lo = vec![i64::MAX; ns];
        for i in 0..n {
            let s = ((self.tr_ts[i] - self.sec0) / NS_S) as usize;
            if self.sec_first[s] == u32::MAX {
                self.sec_first[s] = i as u32;
            }
            self.sec_hi[s] = self.sec_hi[s].max(self.tr_px[i]);
            self.sec_lo[s] = self.sec_lo[s].min(self.tr_px[i]);
        }
        let mut nxt = n as u32;
        for s in (0..=ns).rev() {
            if self.sec_first[s] == u32::MAX {
                self.sec_first[s] = nxt;
            } else {
                nxt = self.sec_first[s];
            }
        }
        self.msec_hi = vec![i64::MIN; ns];
        self.msec_lo = vec![i64::MAX; ns];
        for i in 0..self.mk_ts.len() {
            let t = self.mk_ts[i] - self.sec0;
            if t < 0 {
                continue;
            }
            let s = (t / NS_S) as usize;
            if s < ns {
                self.msec_hi[s] = self.msec_hi[s].max(self.mk_px[i]);
                self.msec_lo[s] = self.msec_lo[s].min(self.mk_px[i]);
            }
        }
        (self.st_hi, self.st_lo) = sparse(&self.sec_hi, &self.sec_lo);
        (self.mst_hi, self.mst_lo) = sparse(&self.msec_hi, &self.msec_lo);
    }
}

/// Sparse tables: level k = max (min) over [i, i + 2^k).
fn sparse(hi: &[i64], lo: &[i64]) -> (Vec<Vec<i64>>, Vec<Vec<i64>>) {
    let ns = hi.len();
    let (mut sh, mut sl) = (vec![hi.to_vec()], vec![lo.to_vec()]);
    let mut k = 1;
    while (1usize << k) <= ns {
        let h = 1usize << (k - 1);
        let len = ns + 1 - (1usize << k);
        let (ph, pl) = (&sh[k - 1], &sl[k - 1]);
        let nh: Vec<i64> = (0..len).map(|i| ph[i].max(ph[i + h])).collect();
        let nl: Vec<i64> = (0..len).map(|i| pl[i].min(pl[i + h])).collect();
        sh.push(nh);
        sl.push(nl);
        k += 1;
    }
    (sh, sl)
}

/// Decision points: time (ns), trigger type, features (row-major NF).
#[derive(Default)]
pub struct Decisions {
    pub t: Vec<i64>,
    pub etype: Vec<u8>,
    pub feat: Vec<f32>,
    pub sigma5: Vec<f32>,
    pub event_counts: [u64; N_ETYPES],
}

/// Rolling max / min over a time window (monotonic deque).
struct RollExt {
    q: VecDeque<(i64, i64)>,
    max: bool,
}

impl RollExt {
    fn new(max: bool) -> Self {
        Self {
            q: VecDeque::new(),
            max,
        }
    }
    fn push(&mut self, t: i64, v: i64) {
        while let Some(&(_, b)) = self.q.back() {
            if (self.max && b <= v) || (!self.max && b >= v) {
                self.q.pop_back();
            } else {
                break;
            }
        }
        self.q.push_back((t, v));
    }
    fn expire(&mut self, t_min: i64) {
        while let Some(&(a, _)) = self.q.front() {
            if a < t_min {
                self.q.pop_front();
            } else {
                break;
            }
        }
    }
    fn get(&self) -> Option<(i64, i64)> {
        self.q.front().copied()
    }
}

/// Sliding-window histogram of log10 order notional (0.01 decade bins) → p99.
struct RollHist {
    bins: Vec<u32>,
    n: u64,
    items: VecDeque<(i64, usize)>,
}

impl RollHist {
    fn bin(usd: f64) -> usize {
        ((usd.max(1.0).log10() * 100.0) as usize).min(999)
    }
    fn new() -> Self {
        Self {
            bins: vec![0; 1000],
            n: 0,
            items: VecDeque::new(),
        }
    }
    fn push(&mut self, t: i64, usd: f64) {
        let b = Self::bin(usd);
        self.bins[b] += 1;
        self.n += 1;
        self.items.push_back((t, b));
    }
    fn expire(&mut self, t_min: i64) {
        while let Some(&(a, b)) = self.items.front() {
            if a < t_min {
                self.bins[b] -= 1;
                self.n -= 1;
                self.items.pop_front();
            } else {
                break;
            }
        }
    }
    fn quantile(&self, q: f64) -> f64 {
        if self.n == 0 {
            return f64::INFINITY;
        }
        let target = (q * self.n as f64).ceil() as u64;
        let mut c = 0u64;
        for (b, &k) in self.bins.iter().enumerate() {
            c += k as u64;
            if c >= target {
                return 10f64.powf((b + 1) as f64 / 100.0);
            }
        }
        f64::INFINITY
    }
}

pub struct Pass {
    cfg: Cfg,
    pub book: DenseBook,
    pub mk: Market,
    pub dec: Decisions,
    // rolling state
    hi24: RollExt,
    lo24: RollExt,
    hist6h: RollHist,
    orders: Vec<(i64, f64)>,
    cur_order: (i64, i64, f64, i64), // (ex ms, side, usd, last recv ts)
    liqs: Vec<(i64, i64, f64)>,
    oi: Vec<(i64, f64)>,
    mark: (f64, f64, f64, i64), // mark e8, index e8, funding rate, next funding ms
    zz_dir: i64,
    zz_ext: i64,
    zz_ext_t: i64,
    zz_pivot: i64,
    zz_pivot_t: i64,
    imb_ring: VecDeque<f64>,
    med_ring: VecDeque<f64>,
    last_type_t: [i64; N_ETYPES],
    last_dec_t: i64,
    last_event_t: i64,
    next_grid: i64,
    clock: i64,
    /// Events whose exchange time was below the processed clock (clamped).
    pub late: u64,
    /// E4 wall threshold, recomputed once per second (median of the per-second medians over 10 min).
    wall_thr: f64,
    /// Trade-vs-book-top check on T ordering (first fill of each taker order): equal, better than the top, deeper.
    pub top_check: [u64; 3],
    /// Amendment 6 fill-bias measure: each real taker order (same ms, same side) — its VWAP vs the book-walk VWAP of
    /// the same notional on the book before its T; signed bps, > 0 = real fills worse. Rows: all orders, orders
    /// ≤ 10 s after an E3-qualifying liquidation, notional ≤ $5k; columns: n, Σ bps, Σ bps².
    pub fill_bias: [[f64; 3]; 3],
    /// Orders the book could not walk (notional beyond the dense range or book not ready).
    pub fill_bias_skip: u64,
    /// Trade rows with price ≤ 0 or quantity ≤ 0 (dropped).
    pub bad_trades: u64,
    fb_cur: (i64, i64, f64, f64, i64),
    last_e3_t: i64,
    ladder: Vec<[f32; 2]>,
    ladder_na: u16,
}

impl Pass {
    pub fn new(cfg: Cfg) -> Self {
        let book = DenseBook::new(cfg.step_e8, cfg.n_levels);
        Self {
            cfg,
            book,
            mk: Market::default(),
            dec: Decisions::default(),
            hi24: RollExt::new(true),
            lo24: RollExt::new(false),
            hist6h: RollHist::new(),
            orders: Vec::new(),
            cur_order: (-1, 0, 0.0, 0),
            liqs: Vec::new(),
            oi: Vec::new(),
            mark: (0.0, 0.0, 0.0, -1),
            zz_dir: 0,
            zz_ext: 0,
            zz_ext_t: 0,
            zz_pivot: 0,
            zz_pivot_t: 0,
            imb_ring: VecDeque::new(),
            med_ring: VecDeque::new(),
            last_type_t: [i64::MIN / 2; N_ETYPES],
            last_dec_t: i64::MIN / 2,
            last_event_t: i64::MIN / 2,
            next_grid: -1,
            clock: i64::MIN,
            late: 0,
            wall_thr: 20_000.0,
            top_check: [0; 3],
            fill_bias: [[0.0; 3]; 3],
            fill_bias_skip: 0,
            bad_trades: 0,
            fb_cur: (-1, 0, 0.0, 0.0, 0),
            last_e3_t: i64::MIN / 2,
            ladder: Vec::new(),
            ladder_na: 0,
        }
    }

    /// The whole stream in EXCHANGE-time order (amendment 5: one clock T for book, trades, liquidations, OI, mark).
    /// Files are by receive hour; an event of a later file can carry an earlier T, so events are held until T is
    /// ≥ 10 s older than the next file's hour start; a later event with T below the processed clock is clamped (counted).
    pub fn run_dir(&mut self, dir: &Path) -> Result<()> {
        let files = evc::list_hours(dir)?;
        let mut pend = evc::Hour::default();
        for (k, p) in files.iter().enumerate() {
            let h = evc::read_hour(p)?;
            pend.append(&h);
            let cutoff = if k + 1 < files.len() {
                match h.ts.first() {
                    // the next file starts one hour after this file's first receive hour
                    Some(&t0) => t0 / (3600 * NS_S) * (3600 * NS_S) + 3600 * NS_S - 10 * NS_S,
                    None => i64::MIN,
                }
            } else {
                i64::MAX
            };
            let (now, rest) = pend.split_by_ex(cutoff);
            let now = self.clamp_ex(now);
            self.hour(&now);
            pend = rest;
        }
        let now = self.clamp_ex(pend);
        self.hour(&now);
        self.mk.build_sec_index();
        Ok(())
    }

    /// In-memory hours (tests): the same T ordering, then the indexes.
    pub fn run_hours(&mut self, hs: Vec<evc::Hour>) {
        let mut all = evc::Hour::default();
        for h in &hs {
            all.append(h);
        }
        let now = self.clamp_ex(all);
        self.hour(&now);
        self.mk.build_sec_index();
    }

    /// Sort by T (stable) and clamp T below the processed clock; the engine clock is `ts` = T.
    fn clamp_ex(&mut self, mut h: evc::Hour) -> evc::Hour {
        h.sort_by_ex();
        for i in 0..h.len() {
            if h.ex[i] < self.clock {
                self.late += 1;
                h.ex[i] = self.clock;
            }
            self.clock = h.ex[i];
        }
        h.ts = h.ex.clone();
        h
    }

    fn grid_upto(&mut self, t: i64) {
        if self.next_grid < 0 {
            self.next_grid = t / GRID_NS * GRID_NS + GRID_NS;
            self.mk.g0 = self.next_grid;
        }
        while self.next_grid <= t {
            let g = self.next_grid;
            let ok = self.book.ready();
            let mut d1 = 0f32;
            if ok {
                let d = self.book.depth(0.01);
                d1 = (d.bid_usd + d.ask_usd) as f32;
                // E7: imbalance shift within 5 s (100 grid points); amendment 6: 0.30 → 0.60
                let imb = d.imbalance();
                if self.imb_ring.len() == 100 {
                    self.imb_ring.pop_front();
                }
                let (mn, mx) = self
                    .imb_ring
                    .iter()
                    .fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
                if !self.imb_ring.is_empty()
                    && ((imb - mn).abs() >= 0.60 || (imb - mx).abs() >= 0.60)
                {
                    self.event(g, E_IMB);
                }
                self.imb_ring.push_back(imb);
                // per-second median level notional within ±1 % (for the wall threshold)
                if g % NS_S == 0 {
                    let m = self.level_median_1pct();
                    if self.med_ring.len() == 600 {
                        self.med_ring.pop_front();
                    }
                    self.med_ring.push_back(m);
                    self.wall_thr = self.wall_threshold();
                }
            } else {
                self.imb_ring.clear();
            }
            self.mk.g_depth1.push(d1);
            let c = *self.mk.g_depth_cum.last().unwrap_or(&0.0);
            if self.mk.g_depth_cum.is_empty() {
                self.mk.g_depth_cum.push(0.0);
            }
            self.mk.g_depth_cum.push(c + d1 as f64);
            self.next_grid += GRID_NS;
        }
    }

    fn level_median_1pct(&self) -> f64 {
        let mid = self.book.mid_e8();
        let st = self.book.step_e8;
        let mut v: Vec<f64> = Vec::new();
        let lo = ((mid * 0.99) / st as f64).ceil() as i64;
        let hi = ((mid * 1.01) / st as f64).floor() as i64;
        for l in lo.max(0)..=hi {
            let px = l * st;
            for bid in [true, false] {
                let q = self.book.qty_at(bid, px);
                if q > 0 {
                    v.push(px as f64 * 1e-8 * q as f64 * 1e-8);
                }
            }
        }
        if v.is_empty() {
            return 0.0;
        }
        v.sort_by(|a, b| a.total_cmp(b));
        v[v.len() / 2]
    }

    fn wall_threshold(&self) -> f64 {
        let mut v: Vec<f64> = self.med_ring.iter().copied().collect();
        let med = if v.is_empty() {
            0.0
        } else {
            v.sort_by(|a, b| a.total_cmp(b));
            v[v.len() / 2]
        };
        (5.0 * med).max(20_000.0)
    }

    /// An event at time t: heartbeat bookkeeping, spacing, decision point.
    fn event(&mut self, t: i64, ty: u8) {
        self.dec.event_counts[ty as usize] += 1;
        self.last_event_t = t;
        if t - self.last_type_t[ty as usize] < NS_S {
            return;
        }
        self.last_type_t[ty as usize] = t;
        self.decide(t, ty);
    }

    fn decide(&mut self, t: i64, ty: u8) {
        if t < self.cfg.w0_ns
            || t >= self.cfg.w1_ns
            || !self.book.ready()
            || t - self.last_dec_t < 250_000_000
        {
            return;
        }
        let td = t + 1; // inputs ≤ t < td
        let f = self.features(td, ty);
        self.last_dec_t = t;
        self.dec.t.push(td);
        self.dec.etype.push(ty);
        self.dec.sigma5.push(f[45]);
        self.dec.feat.extend_from_slice(&f);
    }

    fn heartbeat_upto(&mut self, t: i64) {
        let last = self.last_event_t.max(self.last_dec_t);
        if last > i64::MIN / 4 && t - last >= 60 * NS_S {
            let hb = last + 60 * NS_S;
            self.dec.event_counts[E_HEART as usize] += 1;
            self.decide(hb, E_HEART);
            self.last_event_t = hb;
        }
    }

    pub fn hour(&mut self, h: &evc::Hour) {
        let n = h.len();
        let mut i = 0;
        while i < n {
            let t = h.ts[i];
            self.grid_upto(t);
            self.heartbeat_upto(t);
            let k = h.kind[i];
            if k == K_SNAP || k == K_DIFF {
                let (u, kk) = (h.u[i], k);
                let mut e = i;
                while e < n && h.kind[e] == kk && h.u[e] == u {
                    e += 1;
                }
                self.book_msg(h, i, e);
                i = e;
                continue;
            }
            match k {
                // the source has trade rows with price 0 and quantity 0 (a trade id, no fill): dropped and counted
                K_TRADE if h.px[i] <= 0 || h.qty[i] <= 0 => self.bad_trades += 1,
                K_TRADE => self.trade(t, h.ex[i], h.px[i], h.qty[i], h.side[i] > 0),
                K_LIQ => self.liq(t, h.side[i], h.aux[i], h.aux2[i]),
                K_OI => self.oi.push((t, h.aux[i] as f64 * 1e-8)),
                K_MARK => {
                    self.mk.mk_ts.push(t);
                    self.mk.mk_px.push(h.px[i]);
                    self.mark_row(h.px[i], h.aux[i], h.aux2[i], h.u[i])
                }
                _ => {}
            }
            i += 1;
        }
    }

    /// Close the current real taker order of the fill-bias measure on the book before its T (amendment 6).
    fn fill_bias_flush(&mut self) {
        let (ms, side, pq, q, t) = self.fb_cur;
        self.fb_cur = (-1, 0, 0.0, 0.0, 0);
        if ms < 0 || q <= 0.0 {
            return;
        }
        let usd = pq * 1e-16;
        let walk = if self.book.ready() {
            self.book.walk(side > 0, usd)
        } else {
            None
        };
        match walk {
            Some(w) if w > 0.0 => {
                let bps = side as f64 * (pq / q - w) / w * 1e4;
                let rows = [true, t - self.last_e3_t <= 10 * NS_S, usd <= 5_000.0];
                for (r, on) in self.fill_bias.iter_mut().zip(rows) {
                    if on {
                        r[0] += 1.0;
                        r[1] += bps;
                        r[2] += bps * bps;
                    }
                }
            }
            _ => self.fill_bias_skip += 1,
        }
    }

    fn book_msg(&mut self, h: &evc::Hour, i: usize, e: usize) {
        self.fill_bias_flush();
        let snap = h.kind[i] == K_SNAP;
        let t = h.ts[i];
        let was_ready = self.book.ready();
        self.book.begin(snap, h.u[i], h.pu[i]);
        let mid = if was_ready { self.book.mid_e8() } else { 0.0 };
        let thr = self.wall_thr;
        let mut wall: Option<u8> = None;
        for r in i..e {
            let bid = h.side[r] > 0;
            let old = self.book.set(bid, h.px[r], h.qty[r]);
            if snap || !was_ready || mid <= 0.0 {
                continue;
            }
            let px = h.px[r] as f64;
            if (px - mid).abs() > 0.01 * mid {
                continue;
            }
            let d_usd = (h.qty[r] - old).abs() as f64 * 1e-8 * px * 1e-8;
            if d_usd >= thr {
                wall = Some(if h.qty[r] > old {
                    E_WALL_ADDED
                } else if h.qty[r] == 0 && self.traded_at_recent(h.px[r], t) {
                    E_WALL_EATEN
                } else {
                    E_WALL_PULLED
                });
            }
        }
        self.book.end();
        self.store_ladder(t);
        if let Some(w) = wall {
            self.event(t, w);
        }
    }

    /// The ladder after a book message (deduplicated against the previous stored ladder).
    fn store_ladder(&mut self, t: i64) {
        self.mk.b_ts.push(t);
        if !self.book.ready() {
            self.mk.b_lad.push(NO_LADDER);
            return;
        }
        let mut lad: Vec<[f32; 2]> = Vec::with_capacity(16);
        let na = self.book.ladder(true, LADDER_USD, &mut lad);
        self.book.ladder(false, LADDER_USD, &mut lad);
        let same = !self.mk.lad_na.is_empty() && na as u16 == self.ladder_na && lad == self.ladder;
        if !same {
            if self.mk.lad_start.is_empty() {
                self.mk.lad_start.push(0);
            }
            self.mk.lad.extend_from_slice(&lad);
            self.mk.lad_start.push(self.mk.lad.len() as u32);
            self.mk.lad_na.push(na as u16);
            self.ladder = lad;
            self.ladder_na = na as u16;
        }
        self.mk.b_lad.push(self.mk.lad_na.len() as u32 - 1);
    }

    fn traded_at_recent(&self, px: i64, t: i64) -> bool {
        let mut j = self.mk.tr_ts.len();
        while j > 0 && self.mk.tr_ts[j - 1] >= t - NS_S {
            if self.mk.tr_px[j - 1] == px {
                return true;
            }
            j -= 1;
        }
        false
    }

    fn trade(&mut self, t: i64, ex: i64, px: i64, qty: i64, buy: bool) {
        // E2: the previous taker order completed when this trade has another (ms, side)
        let side = if buy { 1 } else { -1 };
        let ex_ms = ex / 1_000_000;
        if self.fb_cur.0 >= 0 && (self.fb_cur.0 != ex_ms || self.fb_cur.1 != side) {
            self.fill_bias_flush();
        }
        if self.fb_cur.0 < 0 {
            self.fb_cur = (ex_ms, side, 0.0, 0.0, t);
        }
        self.fb_cur.2 += px as f64 * qty as f64;
        self.fb_cur.3 += qty as f64;
        if self.cur_order.0 >= 0 && (self.cur_order.0 != ex_ms || self.cur_order.1 != side) {
            let usd = self.cur_order.2;
            self.hist6h.expire(t - 6 * 3600 * NS_S);
            let p99 = self.hist6h.quantile(0.99);
            if usd >= p99.max(5_000.0) {
                self.event(t, E_LARGE);
            }
            self.hist6h.push(self.cur_order.3, usd);
            self.orders.push((self.cur_order.3, usd));
            self.cur_order = (-1, 0, 0.0, 0);
        }
        let usd = px as f64 * 1e-8 * qty as f64 * 1e-8;
        if self.cur_order.0 < 0 {
            self.cur_order = (ex_ms, side, 0.0, t);
            if self.book.ready() {
                let top = if buy {
                    self.book.best_ask_e8()
                } else {
                    self.book.best_bid_e8()
                };
                let better = if buy { px < top } else { px > top };
                self.top_check[if px == top {
                    0
                } else if better {
                    1
                } else {
                    2
                }] += 1;
            }
        }
        self.cur_order.2 += usd;
        self.cur_order.3 = t;
        // E6 / E7 on prices before this trade
        self.hi24.expire(t - 24 * 3600 * NS_S);
        self.lo24.expire(t - 24 * 3600 * NS_S);
        let new_hi = self.hi24.get().map(|(_, v)| px > v).unwrap_or(false);
        let new_lo = self.lo24.get().map(|(_, v)| px < v).unwrap_or(false);
        // append the trade (state now includes it; the decision is stamped after it)
        let c = *self.mk.cum_usd.last().unwrap_or(&0.0);
        let cb = *self.mk.cum_buy.last().unwrap_or(&0.0);
        if self.mk.cum_usd.is_empty() {
            self.mk.cum_usd.push(0.0);
            self.mk.cum_buy.push(0.0);
        }
        self.mk.tr_ts.push(t);
        self.mk.tr_px.push(px);
        self.mk.tr_buy.push(buy);
        self.mk.tr_usd.push(usd);
        self.mk.cum_usd.push(c + usd);
        self.mk.cum_buy.push(cb + if buy { usd } else { 0.0 });
        self.hi24.push(t, px);
        self.lo24.push(t, px);
        if new_hi {
            self.event(t, E_HIGH);
        }
        if new_lo {
            self.event(t, E_LOW);
        }
        // zigzag 3 %
        if self.zz_dir == 0 {
            if self.zz_ext == 0 {
                self.zz_ext = px;
                self.zz_pivot = px;
                self.zz_ext_t = t;
                self.zz_pivot_t = t;
            } else if px as f64 >= self.zz_pivot as f64 * 1.03 {
                self.zz_dir = 1;
                self.zz_ext = px;
                self.zz_ext_t = t;
            } else if px as f64 <= self.zz_pivot as f64 * 0.97 {
                self.zz_dir = -1;
                self.zz_ext = px;
                self.zz_ext_t = t;
            }
        } else if (self.zz_dir > 0 && px > self.zz_ext) || (self.zz_dir < 0 && px < self.zz_ext) {
            self.zz_ext = px;
            self.zz_ext_t = t;
        } else if (self.zz_dir > 0 && px as f64 <= self.zz_ext as f64 * 0.97)
            || (self.zz_dir < 0 && px as f64 >= self.zz_ext as f64 * 1.03)
        {
            self.zz_pivot = self.zz_ext;
            self.zz_pivot_t = self.zz_ext_t;
            self.zz_dir = -self.zz_dir;
            self.zz_ext = px;
            self.zz_ext_t = t;
            self.event(t, E_SWING);
        }
        // E1 burst (amendment 6: one ×2 rescale, $2,000 / 3× → $4,000 / 6×)
        let (v5, _, _) = self.mk.usd_between(t - 5 * NS_S, t + 1);
        let (v30m, _, _) = self.mk.usd_between(t - 30 * NS_MIN, t - 5 * NS_S);
        if v5 >= 4_000.0 && v5 >= 6.0 * v30m / 359.0 {
            self.event(t, E_BURST);
        }
    }

    fn liq(&mut self, t: i64, side: i64, avg_e8: i64, filled_e8: i64) {
        let usd = avg_e8 as f64 * 1e-8 * filled_e8 as f64 * 1e-8;
        self.liqs.push((t, side, usd));
        let n10 = self
            .liqs
            .iter()
            .rev()
            .take_while(|x| x.0 >= t - 10 * NS_S)
            .count();
        if n10 >= 3 || usd >= 10_000.0 {
            self.last_e3_t = t;
            self.event(t, E_LIQ);
        }
    }

    fn mark_row(&mut self, mark: i64, index: i64, rate_e8: i64, next_ms: i64) {
        let rate = rate_e8 as f64 * 1e-8;
        if self.mark.3 > 0 && next_ms > self.mark.3 {
            // the previous funding time has passed: settle at the last rate seen before it
            self.mk.funding.push((self.mark.3 * 1_000_000, self.mark.2));
        }
        self.mark = (mark as f64, index as f64, rate, next_ms);
    }

    fn ret(&self, t: i64, back: i64, now: f64) -> f32 {
        let p = self.mk.px_before(t - back);
        if p > 0 && now > 0.0 {
            (now / p as f64).ln() as f32
        } else {
            f32::NAN
        }
    }

    fn rv(&self, t: i64, step: i64, n: usize) -> f64 {
        let mut prev = self.mk.px_before(t - step * n as i64) as f64;
        let mut acc = Vec::with_capacity(n);
        for k in (0..n).rev() {
            let p = self.mk.px_before(t - step * k as i64) as f64;
            if prev > 0.0 && p > 0.0 {
                acc.push((p / prev).ln());
            }
            prev = p;
        }
        if acc.len() < 2 {
            return f64::NAN;
        }
        let m = acc.iter().sum::<f64>() / acc.len() as f64;
        (acc.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (acc.len() - 1) as f64).sqrt()
    }

    /// Features at decision time t (inputs strictly before t). Order = PS-1251 §5 list; index 45 = σ5 (R base).
    pub fn features(&self, t: i64, ty: u8) -> [f32; NF] {
        let mut f = [f32::NAN; NF];
        let now = self.mk.px_before(t) as f64;
        for (k, back) in [
            5 * NS_S,
            30 * NS_S,
            NS_MIN,
            5 * NS_MIN,
            15 * NS_MIN,
            60 * NS_MIN,
        ]
        .iter()
        .enumerate()
        {
            f[k] = self.ret(t, *back, now);
        }
        f[6] = self.rv(t, 5 * NS_S, 12) as f32;
        f[7] = self.rv(t, 30 * NS_S, 10) as f32;
        f[8] = self.rv(t, NS_MIN, 60) as f32;
        for (k, w) in [5 * NS_S, 30 * NS_S, NS_MIN, 5 * NS_MIN].iter().enumerate() {
            let (v, b, _) = self.mk.usd_between(t - w, t);
            f[9 + k] = if v > 0.0 { (b / v) as f32 } else { f32::NAN };
        }
        let (v1, _, c1) = self.mk.usd_between(t - NS_MIN, t);
        let (v30, _, c30) = self.mk.usd_between(t - 30 * NS_MIN, t);
        f[13] = if v30 > 0.0 {
            (v1 / (v30 / 30.0)) as f32
        } else {
            f32::NAN
        };
        f[14] = if c30 > 0 {
            (c1 as f64 / (c30 as f64 / 30.0)) as f32
        } else {
            f32::NAN
        };
        let i5 = self.orders.partition_point(|x| x.0 < t - 5 * NS_MIN);
        f[15] = self.orders[i5..].iter().filter(|x| x.1 >= 5_000.0).count() as f32;
        if self.book.ready() {
            for (k, fr) in [0.0025, 0.005, 0.01, 0.02, 0.05].iter().enumerate() {
                f[16 + k] = self.book.depth(*fr).imbalance() as f32;
            }
            let (b, a) = (self.book.best_bid_e8(), self.book.best_ask_e8());
            f[21] = ((a - b) / self.book.step_e8) as f32;
            f[22] = ((a - b) as f64 / self.book.mid_e8() * 1e4) as f32;
            let d1 = self.book.depth(0.01);
            let g_hi = self.mk.g_depth1.len();
            let g_lo = g_hi.saturating_sub(36_000);
            let m: f64 = if g_hi > 0 {
                (self.mk.g_depth_cum[g_hi] - self.mk.g_depth_cum[g_lo]) / (g_hi - g_lo) as f64
            } else {
                0.0
            };
            f[23] = if m > 0.0 {
                ((d1.bid_usd + d1.ask_usd) / m) as f32
            } else {
                f32::NAN
            };
            let d2 = self.book.depth(0.02);
            let mid = self.book.mid_e8();
            f[24] = (d2.bid_wall_usd.max(1.0)).log10() as f32;
            f[25] = ((mid - d2.bid_wall_e8 as f64) / mid * 1e4) as f32;
            f[26] = (d2.ask_wall_usd.max(1.0)).log10() as f32;
            f[27] = ((d2.ask_wall_e8 as f64 - mid) / mid * 1e4) as f32;
        }
        let liq_sum = |w: i64, side: i64| -> f64 {
            self.liqs
                .iter()
                .rev()
                .take_while(|x| x.0 >= t - w)
                .filter(|x| x.1 == side)
                .map(|x| x.2)
                .sum()
        };
        f[28] = self
            .liqs
            .iter()
            .rev()
            .take_while(|x| x.0 >= t - 10 * NS_S)
            .count() as f32;
        f[29] = liq_sum(NS_MIN, 1) as f32;
        f[30] = liq_sum(NS_MIN, -1) as f32;
        f[31] = liq_sum(5 * NS_MIN, 1) as f32;
        f[32] = liq_sum(5 * NS_MIN, -1) as f32;
        if let Some(&(_, oi_now)) = self.oi.last() {
            for (k, w) in [5 * NS_MIN, 60 * NS_MIN].iter().enumerate() {
                let j = self.oi.partition_point(|x| x.0 <= t - w);
                if j > 0 && self.oi[j - 1].1 > 0.0 {
                    f[33 + k] = (oi_now / self.oi[j - 1].1 - 1.0) as f32;
                }
            }
        }
        if self.mark.3 > 0 {
            f[35] = self.mark.2 as f32;
            f[36] = ((self.mark.3 * 1_000_000 - t) as f64 / NS_MIN as f64) as f32;
            if self.mark.1 > 0.0 {
                f[37] = ((self.mark.0 - self.mark.1) / self.mark.1 * 1e4) as f32;
            }
        }
        if let (Some((th, vh)), Some((tl, vl))) = (self.hi24.get(), self.lo24.get()) {
            f[38] = ((now / vh as f64 - 1.0) * 1e4) as f32;
            f[39] = ((now / vl as f64 - 1.0) * 1e4) as f32;
            f[40] = ((t - th) as f64 / NS_MIN as f64) as f32;
            f[41] = ((t - tl) as f64 / NS_MIN as f64) as f32;
        }
        if self.zz_pivot > 0 {
            f[42] = ((now / self.zz_pivot as f64 - 1.0) * 1e4) as f32;
            f[43] = ((t - self.zz_pivot_t) as f64 / NS_MIN as f64) as f32;
        }
        f[44] = ty as f32;
        f[45] = (self.rv(t, NS_MIN, 60) * 5f64.sqrt()) as f32;
        f[46] = (c1 as f64 / 60.0) as f32;
        f
    }
}
