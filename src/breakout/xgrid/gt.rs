//! TK-1108 rung 11: the group tables of the run, built once.
//!
//! At rung 8 to 10 every block of exit configs derives, for every lot, the searches of its own groups (the stop level, the trail, the return distance, the take multiples; the rule column at
//! rung 10) into small stamped tables: the same (lot, key) search is run again by every block that holds the key, and the blocks of a small spec are small (a sixth of a thread's share), so
//! about a third of the evaluation of spec E is that repetition (profile in `kb/task/TK-1108.md`, rung 11). Here the distinct keys of the whole run are collected first (one pass over the exit
//! configs) and each (lot, key) entry is searched once, by the same functions the block would call (`blk::stop_entry`, `trl_entry`, `ret_entry`, `rx_entry`, `mults_fill`), so an entry is equal
//! to the one a block derives. The layout is group-major: a group's entries for the lots of a window are one array, so a block that holds a few groups reads a few sequential streams, and a
//! block copies an entry into its own stamped table the first time a config of it asks for the group at the lot.

use super::blk::{
    cx_of, mults_fill, ret_entry, rx_entry, stop_entry, trl_entry, RetE, RxE, StopE, TrE,
};
use super::eval::thread_cpu_ns;
use super::kernel::{ExitC, Memo2};
use super::spec::Source;
use super::table::F_DROPPED;
use super::walk::View;

/// The entries of one window: row `g * nl + lot` is group `g` at the table's lot `lot`.
#[derive(Default)]
pub struct GtView {
    pub(super) nl: usize,
    pub(super) stop: Vec<StopE>,
    pub(super) trl: Vec<TrE>,
    pub(super) ret: Vec<RetE>,
    pub(super) rx: Vec<RxE>,
    pub(super) mlvl: Vec<i64>,
    pub(super) mord: Vec<i32>,
}

/// The group tables of a run: the sorted distinct keys and the entries of each window.
#[derive(Default)]
pub struct Gt {
    pub(super) stop_keys: Vec<i64>,
    pub(super) trl_keys: Vec<(i64, i64)>,
    pub(super) ret_keys: Vec<i64>,
    pub(super) mults: Vec<i64>,
    pub(super) rl_keys: Vec<usize>,
    pub views: Vec<GtView>,
    /// CPU nanoseconds the threads that built the tables spent (the evaluator adds it to its own, so a per-config CPU figure carries the pre-pass).
    pub cpu_ns: u64,
}

/// Lots whose entries one thread computed, lot-major.
#[derive(Default)]
struct Rows {
    lots: Vec<usize>,
    stop: Vec<StopE>,
    trl: Vec<TrE>,
    ret: Vec<RetE>,
    rx: Vec<RxE>,
    mlvl: Vec<i64>,
    mord: Vec<i32>,
}

/// Signals a thread takes from a window at a time.
const SIG_CHUNK: usize = 64;
/// Exit configs a thread takes at a time when the keys are collected.
const CFG_CHUNK: u64 = 256;

impl Gt {
    fn add(&mut self, c: &ExitC) {
        self.stop_keys.push(c.s_pm);
        if c.tr {
            self.trl_keys.push((c.a_m, c.r_m));
        }
        if c.rt_f_pm > 0 {
            self.ret_keys.push(c.rt_f_pm);
        }
        self.mults.extend_from_slice(&c.mults[..c.n_tp]);
        if let Some(col) = c.rule {
            self.rl_keys.push(col);
        }
    }

    fn merge(&mut self, o: Gt) {
        self.stop_keys.extend(o.stop_keys);
        self.trl_keys.extend(o.trl_keys);
        self.ret_keys.extend(o.ret_keys);
        self.mults.extend(o.mults);
        self.rl_keys.extend(o.rl_keys);
        self.cpu_ns += o.cpu_ns;
    }

    fn sort(&mut self) {
        self.stop_keys.sort_unstable();
        self.stop_keys.dedup();
        self.trl_keys.sort_unstable();
        self.trl_keys.dedup();
        self.ret_keys.sort_unstable();
        self.ret_keys.dedup();
        self.mults.sort_unstable();
        self.mults.dedup();
        self.rl_keys.sort_unstable();
        self.rl_keys.dedup();
    }

    /// The group tables for every exit config of `src` (`(side, lat_ms)` as the evaluator compiles them), searched by `threads` threads.
    pub fn build(views: &[View], src: &Source, (side, lat_ms): (i64, i64), threads: usize) -> Gt {
        let threads = threads.max(1);
        let n_e = src.e_count();
        let next = std::sync::atomic::AtomicU64::new(0);
        let parts: Vec<Gt> = std::thread::scope(|sc| {
            let hs: Vec<_> = (0..threads)
                .map(|_| {
                    let next = &next;
                    sc.spawn(move || {
                        let mut k = Gt::default();
                        loop {
                            let e0 =
                                next.fetch_add(CFG_CHUNK, std::sync::atomic::Ordering::Relaxed);
                            if e0 >= n_e {
                                break;
                            }
                            for e in e0..(e0 + CFG_CHUNK).min(n_e) {
                                if let Ok(c) = src.exit_at(e, side, lat_ms) {
                                    k.add(&c);
                                }
                            }
                        }
                        k.cpu_ns = thread_cpu_ns();
                        k
                    })
                })
                .collect();
            hs.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        let mut gt = Gt::default();
        for p in parts {
            gt.merge(p);
        }
        gt.fill(views, threads)
    }

    /// The group tables for the listed exit configs only (the trace of one config).
    pub fn from_configs(views: &[View], cs: &[ExitC]) -> Gt {
        let mut gt = Gt::default();
        for c in cs {
            gt.add(c);
        }
        gt.fill(views, 1)
    }

    /// With the keys collected: sort them and search every (lot, key) once.
    fn fill(mut self, views: &[View], threads: usize) -> Gt {
        self.sort();
        for v in views {
            let (g, cpu) = self.window(v, threads);
            self.views.push(g);
            self.cpu_ns += cpu;
        }
        self
    }

    /// The entries of one window: the signals in chunks over `threads` threads, the rows of each lot written group-major afterwards.
    fn window(&self, v: &View, threads: usize) -> (GtView, u64) {
        let tb = &v.tb;
        let nl = tb.lots.len();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let n_sig = tb.sigs.len();
        let parts: Vec<(Rows, u64)> = std::thread::scope(|sc| {
            let hs: Vec<_> = (0..threads)
                .map(|_| {
                    let next = &next;
                    sc.spawn(move || {
                        let mut rows = Rows::default();
                        let memo = Memo2::default();
                        loop {
                            let a = next.fetch_add(SIG_CHUNK, std::sync::atomic::Ordering::Relaxed);
                            if a >= n_sig {
                                break;
                            }
                            for i in a..(a + SIG_CHUNK).min(n_sig) {
                                let sg = &tb.sigs[i];
                                if sg.lot_lo == u32::MAX || sg.flags & F_DROPPED != 0 {
                                    continue;
                                }
                                let lo = sg.lot_lo as usize;
                                let (h1, h2) = tb.idx_of(lo);
                                for (lotno, (lot_ix, ix)) in
                                    [(lo, h1), (lo + 1, h2)].into_iter().enumerate()
                                {
                                    let Some(lot) = tb.lots.get(lot_ix) else {
                                        continue;
                                    };
                                    // the block builds the second lot's tables only when the lot is present
                                    if lotno == 1 && lot.present == 0 {
                                        continue;
                                    }
                                    memo.m[lotno].bind(lot);
                                    let cx = cx_of(
                                        tb,
                                        sg,
                                        (lot, ix),
                                        (&memo.m[lotno], lotno),
                                        (None, lot_ix),
                                    );
                                    rows.lots.push(lot_ix);
                                    for &col in &self.rl_keys {
                                        rows.rx.push(rx_entry(&cx, v.rules.at(Some(col), i)));
                                    }
                                    // a lot with no stored tick never reaches the searches (`Blk::quick` turns it away first): its entries stay as they are
                                    let at = rows.mlvl.len();
                                    rows.mlvl.resize(at + self.mults.len(), 0);
                                    rows.mord.resize(at + self.mults.len(), -1);
                                    if ix.hd.is_empty() {
                                        rows.stop.resize(
                                            rows.stop.len() + self.stop_keys.len(),
                                            StopE::default(),
                                        );
                                        rows.trl.resize(
                                            rows.trl.len() + self.trl_keys.len(),
                                            TrE::default(),
                                        );
                                        rows.ret.resize(
                                            rows.ret.len() + self.ret_keys.len(),
                                            RetE::default(),
                                        );
                                        continue;
                                    }
                                    for &k in &self.stop_keys {
                                        rows.stop.push(stop_entry(&cx, k));
                                    }
                                    for &k in &self.trl_keys {
                                        rows.trl.push(trl_entry(&cx, k));
                                    }
                                    for &k in &self.ret_keys {
                                        rows.ret.push(ret_entry(&cx, k));
                                    }
                                    mults_fill(
                                        &cx,
                                        &self.mults,
                                        &mut rows.mlvl[at..],
                                        &mut rows.mord[at..],
                                    );
                                }
                            }
                        }
                        (rows, thread_cpu_ns())
                    })
                })
                .collect();
            hs.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        let mut g = GtView {
            nl,
            stop: vec![StopE::default(); self.stop_keys.len() * nl],
            trl: vec![TrE::default(); self.trl_keys.len() * nl],
            ret: vec![RetE::default(); self.ret_keys.len() * nl],
            rx: vec![RxE::default(); self.rl_keys.len() * nl],
            mlvl: vec![0; self.mults.len() * nl],
            mord: vec![-1; self.mults.len() * nl],
        };
        let cpu: u64 = parts.iter().map(|p| p.1).sum();
        for (r, _) in &parts {
            for (n, &l) in r.lots.iter().enumerate() {
                scatter(&mut g.stop, (&r.stop, n), (self.stop_keys.len(), nl, l));
                scatter(&mut g.trl, (&r.trl, n), (self.trl_keys.len(), nl, l));
                scatter(&mut g.ret, (&r.ret, n), (self.ret_keys.len(), nl, l));
                scatter(&mut g.rx, (&r.rx, n), (self.rl_keys.len(), nl, l));
                scatter(&mut g.mlvl, (&r.mlvl, n), (self.mults.len(), nl, l));
                scatter(&mut g.mord, (&r.mord, n), (self.mults.len(), nl, l));
            }
        }
        (g, cpu)
    }
}

/// Row `n` of a thread's lot-major rows (`ng` entries a lot) into the group-major table: entry `g` of lot `l` goes to `g * nl + l`.
fn scatter<T: Copy>(dst: &mut [T], (src, n): (&[T], usize), (ng, nl, l): (usize, usize, usize)) {
    for (g, &e) in src[n * ng..(n + 1) * ng].iter().enumerate() {
        dst[g * nl + l] = e;
    }
}
