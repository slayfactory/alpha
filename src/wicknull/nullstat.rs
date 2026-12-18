//! The §1.2 tail rule's null (`wick_p1r2_agg.Ref` / `null_draws`): the ungated reference of a phase is thinned at random, an episode (or a fill) at a time, and the eight tail statistics of the thinned list are read
//! 1 000 times (seed 7). The draws are numpy's own (`rng.random(n) >= q`, `rng::Pcg64`), draw `k` starts at the stream place `k x n`, so the draws run on threads and the numbers do not depend on the thread count.
//!
//! The statistics (`STAT`), all % of the coin's one capital unless named: the largest drawdown of the realised $ over the coins (all / without the excluded coin), the number of episodes worse than -2 % (all / without the excluded coin),
//! the sum of the ten worst episodes as a loss in pp (all / without), the money $ without the excluded coin, the book drawdown in % of the book's own capital (the most positions open at one instant x 500 $, of the kept fills).

use super::metrics::Fill;
use super::rng::Pcg64;
use super::stats::{np_sum, percentile_sorted};
use super::POS;
use crate::wickwalk::num::f64_from_usize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const STAT: [&str; 8] = [
    "largest dd %",
    "largest dd % ex-UAI",
    "episodes < -2 %",
    "episodes < -2 % ex-UAI",
    "ten worst episodes, loss pp",
    "ten worst episodes, loss pp ex-UAI",
    "ex-UAI money $",
    "book dd % of book capital",
];
pub const J_DD: usize = 0;
pub const J_DD_EX: usize = 1;
pub const J_EPS: usize = 2;
pub const J_EPS_EX: usize = 3;
pub const J_W10: usize = 4;
pub const J_W10_EX: usize = 5;
pub const J_MONEY: usize = 6;
pub const J_BOOK: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    /// every episode of the reference is kept with probability 1 - q
    Episode,
    /// every fill is kept with probability 1 - q
    Fill,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Episode => "episode",
            Mode::Fill => "fill",
        }
    }
}

/// The reference list prepared for the null: per coin (sorted by symbol) the fills in the entry order with their episode ids, the global arrays for the book.
pub struct Ref {
    pub syms: Vec<String>,
    pub cap: Vec<f64>,
    pub n: usize,
    pub n_epi: usize,
    t_out: Vec<f64>,
    usd: Vec<f64>,
    epi: Vec<u32>,
    coin: Vec<u32>,
    /// per coin: the global fill indexes in the order of exit
    cidx: Vec<Vec<u32>>,
    /// the global fill indexes in the order of exit
    oo: Vec<u32>,
    /// the 2n events (entry +1, exit -1) in the order of time, exits first at one instant: the index (< n: entry of fill i, >= n: exit of fill i - n)
    evo: Vec<u32>,
    epi_coin: Vec<u32>,
    /// the coin index excluded from the `ex-` statistics (-1: none)
    pub excl: i64,
}

/// The names and the capitals of the coins, indexed by coin id.
pub struct CoinTable {
    pub sym: Vec<String>,
    pub cap: Vec<f64>,
}

impl Ref {
    pub fn new(fills: &[Fill], coins: &CoinTable) -> Result<Ref, String> {
        let mut ids: Vec<u32> = fills.iter().map(|f| f.coin).collect();
        ids.sort_unstable();
        ids.dedup();
        ids.sort_by(|&a, &b| coins.sym.get(a as usize).cmp(&coins.sym.get(b as usize)));
        let mut by: HashMap<u32, Vec<&Fill>> = HashMap::new();
        for f in fills {
            by.entry(f.coin).or_default().push(f);
        }
        let mut r = Ref {
            syms: Vec::new(),
            cap: Vec::new(),
            n: 0,
            n_epi: 0,
            t_out: Vec::new(),
            usd: Vec::new(),
            epi: Vec::new(),
            coin: Vec::new(),
            cidx: Vec::new(),
            oo: Vec::new(),
            evo: Vec::new(),
            epi_coin: Vec::new(),
            excl: -1,
        };
        let mut t_in = Vec::new();
        let mut base = 0u32;
        for (ci, id) in ids.iter().enumerate() {
            let mut g = by.remove(id).unwrap_or_default();
            g.sort_by(|a, b| a.t_in.total_cmp(&b.t_in));
            let (Some(sym), Some(&c)) = (coins.sym.get(*id as usize), coins.cap.get(*id as usize))
            else {
                return Err(format!("coin id {id} is not in the coin table"));
            };
            if c.is_nan() || c <= 0.0 {
                return Err(format!("coin {sym} has no capital"));
            }
            r.syms.push(sym.clone());
            r.cap.push(c);
            let (mut end, mut cur) = (-1.0f64, -1i64);
            for f in &g {
                if f.t_in >= end {
                    cur += 1;
                    end = f.t_out;
                } else {
                    end = end.max(f.t_out);
                }
                r.epi.push(base + u32::try_from(cur).unwrap_or(0));
                r.coin.push(u32::try_from(ci).unwrap_or(u32::MAX));
                t_in.push(f.t_in);
                r.t_out.push(f.t_out);
                r.usd.push(f.usd());
            }
            for _ in 0..(cur + 1) {
                r.epi_coin.push(u32::try_from(ci).unwrap_or(u32::MAX));
            }
            base += u32::try_from(cur + 1).unwrap_or(0);
        }
        r.n = r.usd.len();
        r.n_epi = base as usize;
        let n = r.n;
        let n32 = u32::try_from(n).unwrap_or(u32::MAX);
        let mut oo: Vec<u32> = (0..n32).collect();
        let t_out_of = |g: u32| r.t_out.get(g as usize).copied().unwrap_or(f64::NAN);
        oo.sort_by(|&a, &b| t_out_of(a).total_cmp(&t_out_of(b)));
        r.oo = oo;
        r.cidx = vec![Vec::new(); r.syms.len()];
        for &g in &r.oo {
            if let Some(&c) = r.coin.get(g as usize) {
                if let Some(v) = r.cidx.get_mut(c as usize) {
                    v.push(g);
                }
            }
        }
        let mut evo: Vec<u32> = (0..2 * n32).collect();
        let key = |e: u32| -> (f64, i32) {
            let i = e as usize;
            if i < n {
                (t_in.get(i).copied().unwrap_or(f64::NAN), 1)
            } else {
                (r.t_out.get(i - n).copied().unwrap_or(f64::NAN), -1)
            }
        };
        evo.sort_by(|&a, &b| {
            let (ta, wa) = key(a);
            let (tb, wb) = key(b);
            ta.total_cmp(&tb).then(wa.cmp(&wb))
        });
        r.evo = evo;
        r.set_excl(None);
        Ok(r)
    }

    /// The coin left out of the `ex-` statistics (a symbol not in the list: none is left out, as `coins.index(x) if x in coins else -1`).
    pub fn set_excl(&mut self, sym: Option<&str>) {
        self.excl = sym
            .and_then(|s| self.syms.iter().position(|x| x == s))
            .map_or(-1, |i| i64::try_from(i).unwrap_or(-1));
    }

    pub fn n_coins(&self) -> usize {
        self.syms.len()
    }

    /// `Ref.stat(keep)`: `keep` is 0 / 1 per fill (the order of this list) -> the eight statistics.
    pub fn stat(&self, keep: &[f64], sc: &mut Scratch) -> [f64; 8] {
        let n = self.n;
        sc.usd.clear();
        sc.usd.extend(self.usd.iter().zip(keep).map(|(u, k)| u * k));
        let usd = &sc.usd;
        let mut dd_all = f64::NEG_INFINITY;
        let mut dd_ex = f64::NEG_INFINITY;
        for (i, (cix, &cap)) in self.cidx.iter().zip(&self.cap).enumerate() {
            let (mut cum, mut peak, mut best) = (0.0f64, 0.0f64, 0.0f64);
            for &g in cix {
                cum += usd.get(g as usize).copied().unwrap_or(0.0);
                if cum > peak {
                    peak = cum;
                }
                if peak - cum > best {
                    best = peak - cum;
                }
            }
            let dd = best / cap * 100.0;
            if dd > dd_all {
                dd_all = dd;
            }
            if (self.excl < 0 || i as i64 != self.excl) && dd > dd_ex {
                dd_ex = dd;
            }
        }
        if dd_ex == f64::NEG_INFINITY {
            dd_ex = f64::NAN;
        }
        sc.ep.clear();
        sc.ep.resize(self.n_epi, 0.0);
        for (&e, &u) in self.epi.iter().zip(usd) {
            if let Some(x) = sc.ep.get_mut(e as usize) {
                *x += u;
            }
        }
        sc.all.clear();
        sc.ex.clear();
        for (&c, &s) in self.epi_coin.iter().zip(&sc.ep) {
            let cap = self.cap.get(c as usize).copied().unwrap_or(f64::NAN);
            let v = s / cap * 100.0;
            sc.all.push(v);
            if i64::from(c) != self.excl {
                sc.ex.push(v);
            }
        }
        let (c_all, w_all) = tail_of(&mut sc.all);
        let (c_ex, w_ex) = tail_of(&mut sc.ex);
        sc.masked.clear();
        sc.masked.extend(
            self.coin
                .iter()
                .zip(usd)
                .filter(|(&c, _)| i64::from(c) != self.excl)
                .map(|(_, &u)| u),
        );
        let mon = np_sum(&sc.masked);
        let (mut cur, mut bcap_n) = (0.0f64, f64::NEG_INFINITY);
        for &e in &self.evo {
            let e = e as usize;
            let w = if e < n {
                keep.get(e).copied().unwrap_or(0.0)
            } else {
                -keep.get(e - n).copied().unwrap_or(0.0)
            };
            cur += w;
            if cur > bcap_n {
                bcap_n = cur;
            }
        }
        let bcap = bcap_n * POS;
        let (mut cum, mut peak, mut bdd) = (0.0f64, 0.0f64, 0.0f64);
        for &g in &self.oo {
            cum += usd.get(g as usize).copied().unwrap_or(0.0);
            if cum > peak {
                peak = cum;
            }
            if peak - cum > bdd {
                bdd = peak - cum;
            }
        }
        [
            dd_all,
            dd_ex,
            c_all,
            c_ex,
            -w_all,
            -w_ex,
            mon,
            if bcap > 0.0 {
                bdd / bcap * 100.0
            } else {
                f64::NAN
            },
        ]
    }
}

/// (the number of values below -2, the sum of the ten smallest) of the episode values; reorders the buffer.
fn tail_of(v: &mut [f64]) -> (f64, f64) {
    let cnt = f64_from_usize(v.iter().filter(|&&x| x < -2.0).count());
    let k = v.len().min(10);
    if k == 0 {
        return (cnt, 0.0);
    }
    if v.len() > k {
        v.select_nth_unstable_by(k - 1, f64::total_cmp);
    }
    let Some(head) = v.get_mut(..k) else {
        return (cnt, 0.0);
    };
    head.sort_by(f64::total_cmp);
    (cnt, np_sum(head))
}

#[derive(Default)]
pub struct Scratch {
    usd: Vec<f64>,
    ep: Vec<f64>,
    all: Vec<f64>,
    ex: Vec<f64>,
    masked: Vec<f64>,
}

/// One null set to draw: the reference, the probability `q` of refusing, the mode.
pub struct DrawTask<'a> {
    pub r: &'a Ref,
    pub q: f64,
    pub mode: Mode,
}

/// Draws per queue item (one stream place per item: `advance(start x size)`), so a null set of 1 000 draws is 8 items and a thread never waits for a whole set.
pub const CHUNK: usize = 125;

/// The flat work queue (TK-1125, speed convention В-324 / `src/breakout/grid`): every (null set, draw chunk) of all the tasks is one item of one atomic counter; `threads` workers on the resident references pull items until the queue is empty. A chunk starts at its own place of the stream, so the draws are the numbers of numpy's `rng.random(size)` per draw whatever the chunk size and the thread count. Returns the `ndraw` draws of every task, in the order of the tasks. No allocation per draw (buffers per worker, one result buffer per chunk).
pub fn null_draws_queue(
    tasks: &[DrawTask],
    ndraw: usize,
    seed: u32,
    threads: usize,
    chunk: usize,
) -> Vec<Vec<[f64; 8]>> {
    let chunk = chunk.max(1);
    let per = ndraw.div_ceil(chunk);
    let total = tasks.len() * per;
    let (mut max_n, mut max_e) = (0usize, 0usize);
    for t in tasks {
        max_n = max_n.max(t.r.n);
        max_e = max_e.max(t.r.n_epi);
    }
    let base = Pcg64::new(seed);
    let next = AtomicUsize::new(0);
    let nt = threads.clamp(1, total.max(1));
    let work = || {
        let mut sc = Scratch::default();
        let mut keep = vec![0.0f64; max_n];
        let mut ke = vec![0.0f64; max_e];
        let mut done: Vec<(usize, Vec<[f64; 8]>)> = Vec::new();
        loop {
            let g = next.fetch_add(1, Ordering::Relaxed);
            if g >= total {
                break;
            }
            let (ti, ci) = (g / per, g % per);
            let Some(t) = tasks.get(ti) else {
                continue;
            };
            let size = match t.mode {
                Mode::Episode => t.r.n_epi,
                Mode::Fill => t.r.n,
            };
            let (lo, hi) = (ci * chunk, ((ci + 1) * chunk).min(ndraw));
            let mut rng = base.clone();
            rng.advance(lo as u64 * size as u64);
            let mut res = vec![[0.0f64; 8]; hi - lo];
            match t.mode {
                Mode::Episode => {
                    let (Some(keep), Some(ke)) = (keep.get_mut(..t.r.n), ke.get_mut(..t.r.n_epi))
                    else {
                        continue;
                    };
                    for slot in res.iter_mut() {
                        for k in ke.iter_mut() {
                            *k = f64::from(rng.next_f64() >= t.q);
                        }
                        for (kp, &e) in keep.iter_mut().zip(&t.r.epi) {
                            *kp = ke.get(e as usize).copied().unwrap_or(0.0);
                        }
                        *slot = t.r.stat(keep, &mut sc);
                    }
                }
                Mode::Fill => {
                    let Some(keep) = keep.get_mut(..t.r.n) else {
                        continue;
                    };
                    for slot in res.iter_mut() {
                        for k in keep.iter_mut() {
                            *k = f64::from(rng.next_f64() >= t.q);
                        }
                        *slot = t.r.stat(keep, &mut sc);
                    }
                }
            }
            done.push((g, res));
        }
        done
    };
    let mut parts: Vec<(usize, Vec<[f64; 8]>)> = if nt == 1 {
        work()
    } else {
        std::thread::scope(|s| {
            let hs: Vec<_> = (0..nt).map(|_| s.spawn(work)).collect();
            hs.into_iter()
                .flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
                .collect()
        })
    };
    parts.sort_unstable_by_key(|p| p.0);
    let mut out: Vec<Vec<[f64; 8]>> = (0..tasks.len())
        .map(|_| Vec::with_capacity(ndraw))
        .collect();
    for (g, res) in parts {
        if let Some(o) = out.get_mut(g / per) {
            o.extend(res);
        }
    }
    out
}

/// `null_draws(ref, q, mode)`: `ndraw` draws of the `STAT` row of the reference thinned at random with probability `q` of refusing; seed as numpy's `default_rng(seed)`; one null set through the queue.
pub fn null_draws(
    r: &Ref,
    q: f64,
    mode: Mode,
    ndraw: usize,
    seed: u32,
    threads: usize,
) -> Vec<[f64; 8]> {
    null_draws_queue(&[DrawTask { r, q, mode }], ndraw, seed, threads, CHUNK)
        .pop()
        .unwrap_or_default()
}

/// One row of the null table: the observed value against the draws of one statistic.
#[derive(Clone, Debug)]
pub struct NullStat {
    pub obs: f64,
    pub p5: f64,
    pub p50: f64,
    pub p95: f64,
    /// the share of draws at least as good as the observed one (money: `>=`, every other statistic: `<=`)
    pub share: f64,
}

/// A null set after its draws: the eight columns sorted once, so the percentiles and the share of any observed value (the 89 cells of a base-phase read the same set) cost no new sort.
pub struct SortedSet {
    cols: Vec<Vec<f64>>,
    nan: [bool; 8],
}

impl SortedSet {
    pub fn new(draws: &[[f64; 8]]) -> SortedSet {
        let mut nan = [false; 8];
        let mut cols: Vec<Vec<f64>> = (0..8).map(|_| Vec::with_capacity(draws.len())).collect();
        for d in draws {
            for (c, &v) in cols.iter_mut().zip(d) {
                c.push(v);
            }
        }
        for (c, has_nan) in cols.iter_mut().zip(nan.iter_mut()) {
            *has_nan = c.iter().any(|x| x.is_nan());
            c.sort_by(f64::total_cmp);
        }
        SortedSet { cols, nan }
    }

    /// p5 / p50 / p95 (NaN when the column has a NaN, numpy's rule) and the share of draws at least as good as `obs` (money: `>=`, every other statistic: `<=`).
    pub fn summarise(&self, obs: &[f64; 8]) -> Vec<NullStat> {
        self.cols
            .iter()
            .zip(&self.nan)
            .zip(obs)
            .enumerate()
            .map(|(j, ((s, &has_nan), &ob))| {
                let pc = |p: f64| {
                    if has_nan {
                        f64::NAN
                    } else {
                        percentile_sorted(s, p)
                    }
                };
                let cnt = if ob.is_nan() {
                    0
                } else if has_nan {
                    s.iter()
                        .filter(|&&x| if j == J_MONEY { x >= ob } else { x <= ob })
                        .count()
                } else if j == J_MONEY {
                    s.len() - s.partition_point(|&x| x < ob)
                } else {
                    s.partition_point(|&x| x <= ob)
                };
                NullStat {
                    obs: ob,
                    p5: pc(5.0),
                    p50: pc(50.0),
                    p95: pc(95.0),
                    share: f64_from_usize(cnt) / f64_from_usize(s.len().max(1)),
                }
            })
            .collect()
    }
}

pub fn summarise(draws: &[[f64; 8]], obs: &[f64; 8]) -> Vec<NullStat> {
    SortedSet::new(draws).summarise(obs)
}

/// `f(0) .. f(n - 1)` on `threads` workers pulling indexes from one atomic counter; the results in the order of the index.
pub fn par_map<T: Send>(n: usize, threads: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done: Vec<(usize, T)> = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= n {
                break;
            }
            done.push((i, f(i)));
        }
        done
    };
    let nt = threads.clamp(1, n.max(1));
    let mut parts: Vec<(usize, T)> = if nt == 1 {
        work()
    } else {
        std::thread::scope(|s| {
            let hs: Vec<_> = (0..nt).map(|_| s.spawn(work)).collect();
            hs.into_iter()
                .flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
                .collect()
        })
    };
    parts.sort_unstable_by_key(|p| p.0);
    parts.into_iter().map(|p| p.1).collect()
}

/// Every fill and every episode kept.
pub fn all_kept(n: usize) -> Vec<f64> {
    vec![1.0; n]
}
