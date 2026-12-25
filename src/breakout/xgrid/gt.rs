//! TK-1108 rung 11: the group tables of the run, built once.
//!
//! At rung 8 to 10 every block of exit configs derives, for every lot, the searches of its own groups (the stop level, the trail, the return distance, the take multiples; the rule column at
//! rung 10) into small stamped tables: the same (lot, key) search is run again by every block that holds the key, and the blocks of a small spec are small (a sixth of a thread's share), so
//! about a third of the evaluation of spec E is that repetition (profile in `kb/task/TK-1108.md`, rung 11). Here the distinct keys of the whole run are collected first (one pass over the exit
//! configs) and each (lot, key) entry is searched once, by the same functions the block would call (`blk::stop_entry`, `trl_entry`, `ret_entry`, `rx_entry`, `mults_fill`), so an entry is equal
//! to the one a block derives. The layout is group-major: a group's entries for the lots of a window are one array, so a block that holds a few groups reads a few sequential streams, and a
//! block copies an entry into its own stamped table the first time a config of it asks for the group at the lot.

//!
//! TK-1108 rung 12: the same tables built by one pool over all windows (`Gt::build_flat`: signals of every window from one counter in small chunks, no thread start per window), the exit
//! classes of the run (`classes`: one representative per distinct `ExitC::fp` and equal inputs) and the result table of the run (`ResTab`): the outcome of a lot under a class and a trigger,
//! computed by the first block that needs it and read by every other block and thread.

use super::blk::{
    cx_of, mults_fill, ret_entry, rk_entry, rx_entry, stop_entry, trl_entry, RetE, RxE, StopE, TrE,
};
use super::eval::thread_cpu_ns;
use super::kernel::{ExitC, LotOut, Memo2};
use super::spec::Source;
use super::table::F_DROPPED;
use super::walk::View;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

/// The entries of one window: row `g * nl + lot` is group `g` at the table's lot `lot`.
#[derive(Default)]
pub struct GtView {
    pub(super) nl: usize,
    /// Rung 12: the lots of the windows before this one (a lot's number in the run is `lot_base + lot`).
    pub(super) lot_base: u32,
    pub(super) stop: Vec<StopE>,
    pub(super) trl: Vec<TrE>,
    pub(super) ret: Vec<RetE>,
    pub(super) rx: Vec<RxE>,
    pub(super) mlvl: Vec<i64>,
    pub(super) mord: Vec<i32>,
    /// Rung 12: the return tick of each (return group, first take multiple) pair of `Gt::rk_pairs` at each lot, `[pair * nl + lot]` (`-1`: none, or not searched).
    pub(super) rk: Vec<i64>,
}

/// The group tables of a run: the sorted distinct keys and the entries of each window.
#[derive(Default)]
pub struct Gt {
    pub(super) stop_keys: Vec<i64>,
    pub(super) trl_keys: Vec<(i64, i64)>,
    pub(super) ret_keys: Vec<i64>,
    pub(super) mults: Vec<i64>,
    pub(super) rl_keys: Vec<usize>,
    /// Rung 12: the pairs (return key, first take multiple) of the configs with a return that restarts after a take (`rt_k`), collected only when `rk_on`.
    rk_keys: Vec<(i64, i64)>,
    /// Rung 12: the same pairs as positions in `ret_keys` and `mults` (sorted); a block finds its pair here.
    pub(super) rk_pairs: Vec<(u32, u32)>,
    /// Collect `rk_keys` (rung 12's builders).
    rk_on: bool,
    pub views: Vec<GtView>,
    /// Rung 12: one representative per distinct class of the run's exit configs (`fp` and equal inputs), sorted by `fp`; the class number is the index.
    pub(super) classes: Vec<ExitC>,
    /// Rung 12: the outcomes of lots by (lot, class, trigger), shared by every block and thread.
    pub(super) res: Option<Arc<ResTab>>,
    /// CPU nanoseconds the threads that built the tables spent (the evaluator adds it to its own, so a per-config CPU figure carries the pre-pass).
    pub cpu_ns: u64,
    /// Wall seconds by phase (diagnostics): the keys collected, the keys sorted, the entries searched (all windows), the entries scattered into the group-major tables (all windows).
    pub phase_s: [f64; 4],
}

/// A chunk of the result table and its number, as one thread builds it.
type TabChunk = (usize, Box<[Slot]>);

/// A slot of the run's result table: the tag (`EMPTY`, `BUSY` while it is written, or the key of the lot and the trigger plus 2), the key of the class and the kind, the outcome in five words.
#[repr(align(64))]
struct Slot {
    tag: AtomicU64,
    k2: AtomicU64,
    w: [AtomicU64; 5],
}

impl Slot {
    fn new() -> Slot {
        Slot {
            tag: AtomicU64::new(EMPTY),
            k2: AtomicU64::new(0),
            w: [const { AtomicU64::new(0) }; 5],
        }
    }
}

const EMPTY: u64 = 0;
const BUSY: u64 = 1;
/// Slots a lookup looks at before it gives up (a full neighbourhood: the outcome is computed and not kept).
const PROBE: usize = 8;
/// Slots a chunk of the table holds (the table is built chunk by chunk by the pool).
const CHUNK_BITS: u32 = 12;

/// The result table of the run (rung 12). An outcome of a lot is fixed by the class of the exit config (`ExitC::fp` and equal inputs: the ladder, the lots' sizes, the notionals, the slippage,
/// the side) and the trigger (the tick and the kind): the per-block result cache keeps it for one lot and one block, this table for the whole run. Entries are written once and never changed:
/// a writer takes an empty slot (`BUSY`), writes the key and the words, then publishes the tag with release; a reader that sees the tag with acquire reads a complete entry. A thread that
/// finds a slot busy goes on to the next, a full neighbourhood drops the write; both only cost a recomputation, never a wrong value.
pub struct ResTab {
    chunks: Vec<Box<[Slot]>>,
    /// A lot has a region of `1 << rbits` slots of its own, so one lot's outcomes sit together (the lookups of one pass over a lot touch a few pages, not one page each).
    rbits: u32,
}

impl ResTab {
    fn from_chunks(mut parts: Vec<TabChunk>, rbits: u32) -> ResTab {
        parts.sort_by_key(|p| p.0);
        ResTab {
            chunks: parts.into_iter().map(|p| p.1).collect(),
            rbits,
        }
    }

    /// An empty table of `lots` regions of `1 << rbits` slots, built on this thread (a test, or a block read outside a run).
    pub(super) fn with_lots(lots: usize, rbits: u32) -> ResTab {
        let parts = (0..chunks_for(lots, rbits))
            .map(|i| {
                let c: Vec<Slot> = (0..1usize << CHUNK_BITS).map(|_| Slot::new()).collect();
                (i, c.into_boxed_slice())
            })
            .collect();
        ResTab::from_chunks(parts, rbits)
    }

    #[inline(always)]
    fn at(&self, i: usize) -> &Slot {
        &self.chunks[i >> CHUNK_BITS][i & ((1 << CHUNK_BITS) - 1)]
    }

    /// The region of the lot in the key and the slot in it the key starts at.
    #[inline(always)]
    fn home(&self, k1: u64, k2: u64) -> (usize, usize) {
        let h = (k1 & 0xFFFF_FFFF).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ k2.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        let h = h.wrapping_mul(0xD6E8_FEB8_6659_FD93) >> 32;
        (((k1 >> 32) as usize) << self.rbits, h as usize)
    }

    /// The outcome under the key (`k1`: lot and trigger tick, `k2`: class and kind), if some block has kept it.
    #[inline]
    pub fn get(&self, k1: u64, k2: u64) -> Option<LotOut> {
        let tag = k1 + 2;
        let (base, h) = self.home(k1, k2);
        let mask = (1usize << self.rbits) - 1;
        for p in 0..PROBE {
            let s = self.at(base + ((h + p) & mask));
            let t = s.tag.load(Ordering::Acquire);
            if t == tag && s.k2.load(Ordering::Relaxed) == k2 {
                let w1 = s.w[1].load(Ordering::Relaxed);
                return Some(LotOut {
                    exit_ms: s.w[0].load(Ordering::Relaxed) as i64,
                    kind: w1 as u8,
                    takes: (w1 >> 8) as u32,
                    unres: (w1 >> 40) & 1 != 0,
                    gross: f64::from_bits(s.w[2].load(Ordering::Relaxed)),
                    fees: f64::from_bits(s.w[3].load(Ordering::Relaxed)),
                    funding: f64::from_bits(s.w[4].load(Ordering::Relaxed)),
                });
            }
            if t == EMPTY {
                return None;
            }
        }
        None
    }

    /// Keeps the outcome under the key: a key already there, or a full neighbourhood, leaves the table as it is. (Two writers of one key at the same moment may each keep a copy: the values are equal.)
    #[inline]
    pub fn put(&self, k1: u64, k2: u64, o: &LotOut) -> bool {
        let tag = k1 + 2;
        let (base, h) = self.home(k1, k2);
        let mask = (1usize << self.rbits) - 1;
        for p in 0..PROBE {
            let s = self.at(base + ((h + p) & mask));
            match s
                .tag
                .compare_exchange(EMPTY, BUSY, Ordering::AcqRel, Ordering::Acquire)
            {
                Ok(_) => {
                    s.k2.store(k2, Ordering::Relaxed);
                    s.w[0].store(o.exit_ms as u64, Ordering::Relaxed);
                    s.w[1].store(
                        u64::from(o.kind) | (u64::from(o.takes) << 8) | (u64::from(o.unres) << 40),
                        Ordering::Relaxed,
                    );
                    s.w[2].store(o.gross.to_bits(), Ordering::Relaxed);
                    s.w[3].store(o.fees.to_bits(), Ordering::Relaxed);
                    s.w[4].store(o.funding.to_bits(), Ordering::Relaxed);
                    s.tag.store(tag, Ordering::Release);
                    return true;
                }
                Err(t) if t == tag && s.k2.load(Ordering::Relaxed) == k2 => return false,
                Err(_) => {}
            }
        }
        false
    }

    /// Slots in use.
    pub fn used(&self) -> usize {
        self.chunks
            .iter()
            .flat_map(|c| c.iter())
            .filter(|s| s.tag.load(Ordering::Relaxed) > BUSY)
            .count()
    }
}

/// The most memory the result table may take (a slot is 64 bytes): a run with many lots gets smaller regions, and none (no table) when even 64 slots a lot do not fit.
const RES_MAX_BYTES: usize = 512 << 20;

/// Bits of a lot's region for a run of `n_e` exit configs and `lots` lots: a region of about `n_e / 32` slots (a lot's distinct outcomes were about a hundredth of the configs on the benches),
/// 128 to 512 slots, fewer when the table would pass `RES_MAX_BYTES`; `None` below 64 slots.
fn region_bits(n_e: u64, lots: usize) -> Option<u32> {
    let mut bits = (n_e / 32)
        .max(1)
        .next_power_of_two()
        .trailing_zeros()
        .clamp(7, 9);
    while bits >= 6 && (lots << bits).saturating_mul(std::mem::size_of::<Slot>()) > RES_MAX_BYTES {
        bits -= 1;
    }
    (bits >= 6).then_some(bits)
}

/// Chunks of `CHUNK_BITS` that hold `lots` regions of `1 << rbits` slots.
fn chunks_for(lots: usize, rbits: u32) -> usize {
    ((lots << rbits) >> CHUNK_BITS).max(1) + 1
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
    rk: Vec<i64>,
}

/// Signals a thread takes from a window at a time.
const SIG_CHUNK: usize = 64;
/// Exit configs a thread takes at a time when the keys are collected.
const CFG_CHUNK: u64 = 256;
/// Rung 12: signals of a window a thread takes at a time (a window holds about a hundred, so the chunks of 64 left most threads without a share), and exit configs when the keys are collected.
const FLAT_CHUNK: usize = 8;
const FLAT_CFG_CHUNK: u64 = 32;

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
        if self.rk_on && c.rt_f_pm > 0 && c.rt_k && c.n_tp >= 1 {
            self.rk_keys.push((c.rt_f_pm, c.mults[0]));
        }
        if let Some(col) = c.rule {
            self.rl_keys.push(col);
        }
    }

    fn merge(&mut self, o: Gt) {
        self.stop_keys.extend(o.stop_keys);
        self.trl_keys.extend(o.trl_keys);
        self.ret_keys.extend(o.ret_keys);
        self.mults.extend(o.mults);
        self.rk_keys.extend(o.rk_keys);
        self.rl_keys.extend(o.rl_keys);
        self.classes.extend(o.classes);
        self.cpu_ns += o.cpu_ns;
    }

    /// The two configs are of one class of the result table: the inputs `fp` stands for and, besides them, the exit latency and the fees (they follow from the run's options today, so they are equal
    /// across a run; the table does not rely on that).
    fn same_class(a: &ExitC, b: &ExitC) -> bool {
        a.same_inputs(b)
            && a.lat_ms == b.lat_ms
            && a.fee_m.to_bits() == b.fee_m.to_bits()
            && a.fee_t.to_bits() == b.fee_t.to_bits()
    }

    /// Keeps `c` as the representative of its class unless the list has one (`fp` and equal inputs) already; the list stays sorted by `fp`.
    fn note_class(v: &mut Vec<ExitC>, c: &ExitC) {
        let i = v.partition_point(|o| o.fp < c.fp);
        let run = v[i..].iter().take_while(|o| o.fp == c.fp).count();
        if !v[i..i + run].iter().any(|o| Gt::same_class(o, c)) {
            v.insert(i + run, c.clone());
        }
    }

    /// The classes of all threads as one list sorted by `fp`, each class once.
    fn merge_classes(v: &mut Vec<ExitC>) {
        v.sort_by_key(|c| c.fp);
        let mut out: Vec<ExitC> = Vec::with_capacity(v.len());
        for c in v.drain(..) {
            let i = out.partition_point(|o| o.fp < c.fp);
            if !out[i..].iter().any(|o| Gt::same_class(o, &c)) {
                out.push(c);
            }
        }
        *v = out;
    }

    /// The number of `c`'s class in the run (`None`: the run has no class of its own `fp` and inputs, as for a block built outside the run or with a salted fingerprint).
    pub(super) fn class_of(&self, c: &ExitC) -> Option<u32> {
        let i = self.classes.partition_point(|o| o.fp < c.fp);
        self.classes[i..]
            .iter()
            .take_while(|o| o.fp == c.fp)
            .position(|o| Gt::same_class(o, c))
            .map(|p| (i + p) as u32)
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
        self.rk_keys.sort_unstable();
        self.rk_keys.dedup();
        self.rk_pairs = self
            .rk_keys
            .iter()
            .filter_map(|(f, m)| {
                let g = self.ret_keys.binary_search(f).ok()?;
                let i = self.mults.binary_search(m).ok()?;
                Some((g as u32, i as u32))
            })
            .collect();
        self.rk_keys.clear();
    }

    /// The group tables for every exit config of `src` (`(side, lat_ms)` as the evaluator compiles them), searched by `threads` threads.
    pub fn build(views: &[View], src: &Source, (side, lat_ms): (i64, i64), threads: usize) -> Gt {
        let threads = threads.max(1);
        let t_keys = std::time::Instant::now();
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
        gt.phase_s[0] = t_keys.elapsed().as_secs_f64();
        gt.fill(views, threads)
    }

    /// Rung 12: the group tables of the run (the same entries as `build`), the classes and the result table. The keys are collected by `threads` threads in small chunks and, in the same pass, the
    /// result table is allocated and set empty chunk by chunk; the signals of all windows are then searched from one counter (`fill_flat`).
    pub fn build_flat(
        views: &[View],
        src: &Source,
        (side, lat_ms): (i64, i64),
        threads: usize,
    ) -> Gt {
        let threads = threads.max(1);
        let t_keys = std::time::Instant::now();
        let n_e = src.e_count();
        let n_lots: usize = views.iter().map(|v| v.tb.lots.len()).sum();
        let rbits = region_bits(n_e, n_lots);
        let n_chunks = rbits.map_or(0, |b| chunks_for(n_lots, b));
        let (next, next_chunk) = (AtomicU64::new(0), AtomicUsize::new(0));
        let parts: Vec<(Gt, Vec<TabChunk>)> = std::thread::scope(|sc| {
            let hs: Vec<_> = (0..threads)
                .map(|_| {
                    let (next, next_chunk) = (&next, &next_chunk);
                    sc.spawn(move || {
                        let mut k = Gt {
                            rk_on: true,
                            ..Gt::default()
                        };
                        loop {
                            let e0 = next.fetch_add(FLAT_CFG_CHUNK, Ordering::Relaxed);
                            if e0 >= n_e {
                                break;
                            }
                            for e in e0..(e0 + FLAT_CFG_CHUNK).min(n_e) {
                                if let Ok(c) = src.exit_at(e, side, lat_ms) {
                                    k.add(&c);
                                    Gt::note_class(&mut k.classes, &c);
                                }
                            }
                        }
                        let mut chunks = Vec::new();
                        loop {
                            let i = next_chunk.fetch_add(1, Ordering::Relaxed);
                            if i >= n_chunks {
                                break;
                            }
                            let slots: Vec<Slot> =
                                (0..1usize << CHUNK_BITS).map(|_| Slot::new()).collect();
                            chunks.push((i, slots.into_boxed_slice()));
                        }
                        k.cpu_ns = thread_cpu_ns();
                        (k, chunks)
                    })
                })
                .collect();
            hs.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        let mut gt = Gt::default();
        let mut tab = Vec::with_capacity(n_chunks);
        for (p, c) in parts {
            gt.merge(p);
            tab.extend(c);
        }
        Gt::merge_classes(&mut gt.classes);
        gt.res = rbits.map(|b| Arc::new(ResTab::from_chunks(tab, b)));
        gt.phase_s[0] = t_keys.elapsed().as_secs_f64();
        gt.fill_flat(views, threads)
    }

    /// The group tables for the listed exit configs only (the trace of one config).
    pub fn from_configs(views: &[View], cs: &[ExitC]) -> Gt {
        let mut gt = Gt::default();
        for c in cs {
            gt.add(c);
        }
        gt.fill(views, 1)
    }

    /// `from_configs` with the classes of the listed configs and a small result table (rung 12's reading of a block, for a test or a trace).
    pub fn from_configs_shared(views: &[View], cs: &[ExitC]) -> Gt {
        let mut gt = Gt {
            rk_on: true,
            ..Gt::default()
        };
        for c in cs {
            gt.add(c);
            Gt::note_class(&mut gt.classes, c);
        }
        let n_lots: usize = views.iter().map(|v| v.tb.lots.len()).sum();
        gt.res = Some(Arc::new(ResTab::with_lots(n_lots, 7)));
        gt.fill(views, 1)
    }

    /// With the keys collected: sort them and search every (lot, key) once.
    fn fill(mut self, views: &[View], threads: usize) -> Gt {
        let t_sort = std::time::Instant::now();
        self.sort();
        self.phase_s[1] = t_sort.elapsed().as_secs_f64();
        let mut base = 0u32;
        for v in views {
            let t_w = std::time::Instant::now();
            let (g, cpu, sc) = self.window(v, threads, base);
            base += v.tb.lots.len() as u32;
            self.phase_s[2] += t_w.elapsed().as_secs_f64() - sc;
            self.phase_s[3] += sc;
            self.views.push(g);
            self.cpu_ns += cpu;
        }
        self
    }

    /// The entries of one window: the signals in chunks over `threads` threads, the rows of each lot written group-major afterwards.
    fn window(&self, v: &View, threads: usize, lot_base: u32) -> (GtView, u64, f64) {
        let tb = &v.tb;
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
                                self.search_signal(v, i, &mut rows, &memo);
                            }
                        }
                        (rows, thread_cpu_ns())
                    })
                })
                .collect();
            hs.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        let cpu: u64 = parts.iter().map(|p| p.1).sum();
        let t_sc = std::time::Instant::now();
        let g = self.assemble(v, parts.iter().map(|p| &p.0), lot_base);
        (g, cpu, t_sc.elapsed().as_secs_f64())
    }

    /// The entries of signal `i` of a window (both lots), appended to `rows` lot-major.
    fn search_signal(&self, v: &View, i: usize, rows: &mut Rows, memo: &Memo2) {
        let tb = &v.tb;
        let sg = &tb.sigs[i];
        if sg.lot_lo == u32::MAX || sg.flags & F_DROPPED != 0 {
            return;
        }
        let lo = sg.lot_lo as usize;
        let (h1, h2) = tb.idx_of(lo);
        for (lotno, (lot_ix, ix)) in [(lo, h1), (lo + 1, h2)].into_iter().enumerate() {
            let Some(lot) = tb.lots.get(lot_ix) else {
                continue;
            };
            // the block builds the second lot's tables only when the lot is present
            if lotno == 1 && lot.present == 0 {
                continue;
            }
            memo.m[lotno].bind(lot);
            let cx = cx_of(tb, sg, (lot, ix), (&memo.m[lotno], lotno), (None, lot_ix));
            rows.lots.push(lot_ix);
            for &col in &self.rl_keys {
                rows.rx.push(rx_entry(&cx, v.rules.at(Some(col), i)));
            }
            // a lot with no stored tick never reaches the searches (`Blk::quick` turns it away first): its entries stay as they are
            let at = rows.mlvl.len();
            rows.mlvl.resize(at + self.mults.len(), 0);
            rows.mord.resize(at + self.mults.len(), -1);
            if ix.hd.is_empty() {
                rows.stop
                    .resize(rows.stop.len() + self.stop_keys.len(), StopE::default());
                rows.trl
                    .resize(rows.trl.len() + self.trl_keys.len(), TrE::default());
                rows.ret
                    .resize(rows.ret.len() + self.ret_keys.len(), RetE::default());
                rows.rk.resize(rows.rk.len() + self.rk_pairs.len(), -1);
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
            mults_fill(&cx, &self.mults, &mut rows.mlvl[at..], &mut rows.mord[at..]);
            // the return tick of a return that restarts after a take, once per (return group, first take multiple) and lot
            let at_ret = rows.ret.len() - self.ret_keys.len();
            for &(g, m) in &self.rk_pairs {
                let re = rows.ret[at_ret + g as usize];
                let ord0 = rows.mord[at + m as usize];
                rows.rk.push(rk_entry(&cx, &re, ord0));
            }
        }
    }

    /// The group-major tables of a window from the lot-major rows of the threads that searched it.
    fn assemble<'a>(
        &self,
        v: &View,
        parts: impl Iterator<Item = &'a Rows>,
        lot_base: u32,
    ) -> GtView {
        let nl = v.tb.lots.len();
        let mut g = GtView {
            nl,
            lot_base,
            stop: vec![StopE::default(); self.stop_keys.len() * nl],
            trl: vec![TrE::default(); self.trl_keys.len() * nl],
            ret: vec![RetE::default(); self.ret_keys.len() * nl],
            rx: vec![RxE::default(); self.rl_keys.len() * nl],
            mlvl: vec![0; self.mults.len() * nl],
            mord: vec![-1; self.mults.len() * nl],
            rk: vec![-1; self.rk_pairs.len() * nl],
        };
        for r in parts {
            for (n, &l) in r.lots.iter().enumerate() {
                scatter(&mut g.stop, (&r.stop, n), (self.stop_keys.len(), nl, l));
                scatter(&mut g.trl, (&r.trl, n), (self.trl_keys.len(), nl, l));
                scatter(&mut g.ret, (&r.ret, n), (self.ret_keys.len(), nl, l));
                scatter(&mut g.rx, (&r.rx, n), (self.rl_keys.len(), nl, l));
                scatter(&mut g.mlvl, (&r.mlvl, n), (self.mults.len(), nl, l));
                scatter(&mut g.mord, (&r.mord, n), (self.mults.len(), nl, l));
                scatter(&mut g.rk, (&r.rk, n), (self.rk_pairs.len(), nl, l));
            }
        }
        g
    }

    /// Rung 12: the keys sorted, then every (window, signal chunk) task of the run from one counter by `threads` threads (a thread keeps the rows of each window it touched), the windows
    /// assembled at the end.
    fn fill_flat(mut self, views: &[View], threads: usize) -> Gt {
        let t_sort = std::time::Instant::now();
        self.sort();
        self.phase_s[1] = t_sort.elapsed().as_secs_f64();
        let t_search = std::time::Instant::now();
        let mut tasks: Vec<(usize, usize)> = Vec::new();
        for (vi, v) in views.iter().enumerate() {
            tasks.extend((0..v.tb.sigs.len()).step_by(FLAT_CHUNK).map(|a| (vi, a)));
        }
        let next = AtomicUsize::new(0);
        let parts: Vec<(Vec<Rows>, u64)> = std::thread::scope(|sc| {
            let hs: Vec<_> = (0..threads)
                .map(|_| {
                    let (next, tasks, this) = (&next, &tasks, &self);
                    sc.spawn(move || {
                        let mut rows: Vec<Rows> =
                            (0..views.len()).map(|_| Rows::default()).collect();
                        let memo = Memo2::default();
                        loop {
                            let t = next.fetch_add(1, Ordering::Relaxed);
                            let Some(&(vi, a)) = tasks.get(t) else {
                                break;
                            };
                            let v = &views[vi];
                            for i in a..(a + FLAT_CHUNK).min(v.tb.sigs.len()) {
                                this.search_signal(v, i, &mut rows[vi], &memo);
                            }
                        }
                        (rows, thread_cpu_ns())
                    })
                })
                .collect();
            hs.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        self.phase_s[2] = t_search.elapsed().as_secs_f64();
        let t_sc = std::time::Instant::now();
        let mut base = 0u32;
        let mut built = Vec::with_capacity(views.len());
        for (vi, v) in views.iter().enumerate() {
            built.push(self.assemble(v, parts.iter().map(|p| &p.0[vi]), base));
            base += v.tb.lots.len() as u32;
        }
        self.views = built;
        self.cpu_ns += parts.iter().map(|p| p.1).sum::<u64>();
        self.phase_s[3] = t_sc.elapsed().as_secs_f64();
        self
    }
}

/// Row `n` of a thread's lot-major rows (`ng` entries a lot) into the group-major table: entry `g` of lot `l` goes to `g * nl + l`.
fn scatter<T: Copy>(dst: &mut [T], (src, n): (&[T], usize), (ng, nl, l): (usize, usize, usize)) {
    for (g, &e) in src[n * ng..(n + 1) * ng].iter().enumerate() {
        dst[g * nl + l] = e;
    }
}
