//! TK-1108: the evaluator driver — worker threads over exit configs; per exit config the outcomes of all signals once (`kernel::sig_out`), then every portfolio config walks them
//! (`walk::walk`); a streaming top-K and an optional binary dump take the per-variant records. Output of a run: `top.csv`, `run.json`, `dump-<k>.bin`.

use super::blk::Blk;
use super::gt::Gt;
use super::kernel::{kind_name, resolve_fingerprints, sig_out, ExitC, Kernel, Memo2, SigOut};
use super::nullrun::{Budget, Collected, Collector};
use super::pgrid::Rect;
use super::spec::Source;
use super::table::F_DROPPED;
use super::walk::{walk, Acc, Fc, LazyOuts, Margin, PortC, Scratch, VarOut, View, Wo, NB};
use anyhow::Result;
use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering as AO};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rank {
    /// Σ of the 16 monthly buckets (% of the 500 $ stake).
    Sum16,
    /// The worst monthly bucket.
    Worst,
    /// Σ16 without its two best months.
    Robust,
}

impl Rank {
    pub fn parse(s: &str) -> Option<Rank> {
        match s {
            "sum16" => Some(Rank::Sum16),
            "worst" => Some(Rank::Worst),
            "robust" => Some(Rank::Robust),
            _ => None,
        }
    }
    pub fn score(self, v: &VarOut) -> f64 {
        match self {
            Rank::Sum16 => v.sum16(),
            Rank::Worst => v.worst(),
            Rank::Robust => {
                let mut m = v.net[..16].to_vec();
                m.sort_by(|a, b| b.total_cmp(a));
                v.sum16() - m[0] - m[1]
            }
        }
    }
}

#[derive(Clone)]
pub struct EvalOpts {
    pub threads: usize,
    pub topk: usize,
    pub fc: bool,
    pub rank: Rank,
    pub dump: Option<PathBuf>,
    pub side: i64,
    pub lat_ms: i64,
    pub verify: usize,
    pub rung: u8,
    pub eblock: usize,
    /// TK-1112 part D: keep the per-month panel of the run in memory for the null, at most this many rows (counted per thread). `None`: no panel.
    pub panel_rows: Option<u64>,
    /// TK-1112 part D: count the distinct result vectors, at most this many hashes (counted per thread; past it «не посчитано»). `None`: the emitted boxes are not hashed at all — with both
    /// options `None` the evaluator does what it did before part D.
    pub distinct_cap: Option<u64>,
}

struct Scored(f64, VarOut);

impl PartialEq for Scored {
    fn eq(&self, o: &Self) -> bool {
        self.0.total_cmp(&o.0) == Ordering::Equal && self.1.id == o.1.id
    }
}
impl Eq for Scored {}
impl PartialOrd for Scored {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Scored {
    fn cmp(&self, o: &Self) -> Ordering {
        self.0.total_cmp(&o.0).then(o.1.id.cmp(&self.1.id))
    }
}

struct TopK {
    k: usize,
    rank: Rank,
    heap: BinaryHeap<Reverse<Scored>>,
}

impl TopK {
    fn push(&mut self, v: &VarOut) {
        if self.k == 0 {
            return;
        }
        let sc = self.rank.score(v);
        if sc.is_nan() {
            return;
        }
        if self.heap.len() == self.k {
            if let Some(Reverse(min)) = self.heap.peek() {
                if sc <= min.0 {
                    return;
                }
            }
        }
        self.heap.push(Reverse(Scored(sc, v.clone())));
        if self.heap.len() > self.k {
            self.heap.pop();
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Counters {
    cpu_ns: u64,
    variants: u64,
    walks: u64,
    box_checked: u64,
    box_bad: u64,
    invalid: u64,
    unres_variants: u64,
    sig_evals: u64,
    fast_lots: u64,
    fell_lots: u64,
    why: [u64; 2],
    looks: u64,
    miss: u64,
    rhit: u64,
    fp_salted: u64,
    rule_lots: [u64; 3],
    /// Rung 12: outcomes read from the run's result table, written to it, and found different on recomputation (`XGRID_VERIFY_RES`).
    sh: [u64; 3],
    /// The thread's timeline in seconds from the start of `run` (diagnostics): spawned, first claim, last block done, end, blocks claimed, voluntary and involuntary switches, minor faults.
    tl: [f64; 11],
}

pub struct EvalRes {
    /// CPU time of the worker threads (evaluation only), seconds.
    pub cpu_s: f64,
    pub top: Vec<VarOut>,
    pub variants: u64,
    pub walks: u64,
    pub box_checked: u64,
    pub box_bad: u64,
    pub invalid: u64,
    pub unres_variants: u64,
    pub sig_evals: u64,
    /// Lots run by the decomposed kernel (rung 7) and lots it handed to the event kernel (outside its class).
    pub fast_lots: u64,
    pub fell_lots: u64,
    pub fell_why: [u64; 2],
    /// Lookups and misses of the per-lot search memos.
    pub memo: (u64, u64),
    /// Lots whose result came from the per-lot result cache.
    pub res_hits: u64,
    /// Fingerprints that had to be salted to keep the caches exact (a 64-bit collision; expected 0).
    pub fp_salted: u64,
    /// Rung 10: lots by how they met a rule column — the own exit first (or the rule does not fire in the tape), the rule's exit from the block tables, rung 7's path.
    pub rule_lots: [u64; 3],
    /// Rung 12: outcomes read from the run's result table, written to it, and found different on recomputation (`XGRID_VERIFY_RES`, must be 0).
    pub shared: [u64; 3],
    /// TK-1112 part D: the distinct result vectors of the run and, when asked, its per-month panel (`nullrun.rs`); `None` when neither was asked for.
    pub collected: Option<Collected>,
    pub wall_s: f64,
    /// Rung 11: wall seconds the group tables took to build (inside `wall_s`, and their CPU inside `cpu_s`).
    pub gt_s: f64,
    /// Wall seconds of the group tables by phase (`Gt::phase_s`).
    pub gt_phase_s: [f64; 4],
    pub threads: usize,
    /// Per worker thread: spawned, first claim, last block done, end (seconds from the start of `run`), blocks claimed, CPU seconds, voluntary and involuntary switches, minor faults.
    pub timeline: Vec<[f64; 12]>,
}

/// Binary record of one box of equal variants for the dump: id u64 (its first variant), cells u64 (how many variants share the metrics), 17 × f32 net, 3 × u32 n, 3 × f32 sum, u32 unres = 8 + 8 + 68 + 12 + 12 + 4 = 112 bytes.
pub const DUMP_BYTES: usize = 112;

pub(crate) fn dump_rec(b: &mut Vec<u8>, v: &VarOut) {
    b.extend_from_slice(&v.id.to_le_bytes());
    b.extend_from_slice(&v.cells.to_le_bytes());
    for x in &v.net {
        b.extend_from_slice(&(*x as f32).to_le_bytes());
    }
    for x in &v.n {
        b.extend_from_slice(&x.to_le_bytes());
    }
    for x in &v.sum {
        b.extend_from_slice(&(*x as f32).to_le_bytes());
    }
    b.extend_from_slice(&v.unres.to_le_bytes());
}

/// CPU time of the calling thread, ns (0 where the clock is not available).
pub(super) fn thread_cpu_ns() -> u64 {
    #[cfg(unix)]
    {
        let mut ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `ts` is a valid out-pointer for the duration of the call.
        let rc = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) };
        if rc == 0 {
            return ts.tv_sec as u64 * 1_000_000_000 + ts.tv_nsec as u64;
        }
    }
    0
}

/// Voluntary and involuntary context switches and minor page faults of the calling thread (a thread that blocks switches voluntarily, a thread the machine takes a core from involuntarily).
fn thread_switches() -> [f64; 3] {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: `rusage` is a plain struct of integers, valid with every field zero.
        let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
        // SAFETY: `ru` is a valid out-pointer for the duration of the call.
        if unsafe { libc::getrusage(libc::RUSAGE_THREAD, &mut ru) } == 0 {
            return [ru.ru_nvcsw as f64, ru.ru_nivcsw as f64, ru.ru_minflt as f64];
        }
    }
    [0.0; 3]
}

/// Per-thread buffers of the outcomes of every window under the current exit config (see `walk::LazyOuts`).
struct Buf {
    outs: Vec<Vec<Wo>>,
    stamp: Vec<Vec<u32>>,
    gen: u32,
    /// The lot memos of the lazy rungs (4, 5); an eager buffer (rung 8) never computes in the walk and keeps none.
    memo: Option<Memo2>,
    /// Every outcome is computed up front and kept (rung 8: no stamps).
    eager: bool,
    /// The outcome of signal `i` for the config in column `col` is `outs[v][i * stride + col]` (one config a buffer: stride 1; the block matrix of rung 9: stride = the block size).
    stride: usize,
    col: usize,
}

impl Buf {
    fn new(views: &[View], eager: bool, stride: usize) -> Buf {
        Buf {
            outs: views
                .iter()
                .map(|v| vec![Wo::default(); v.tb.sigs.len() * stride])
                .collect(),
            stamp: views
                .iter()
                .map(|v| vec![0u32; if eager { 0 } else { v.tb.sigs.len() }])
                .collect(),
            gen: 0,
            memo: (!eager).then(Memo2::default),
            eager,
            stride,
            col: 0,
        }
    }
}

/// One variant over all windows: the walk of every window in turn, the first-come state carried over.
fn walk_all<const REC: bool>(
    scratch: &mut Scratch,
    views: &[View],
    (buf, fb): (&mut Buf, &Memo2),
    (c, seg): (&ExitC, Kernel),
    pc: &PortC,
    fc_on: bool,
    acc: &mut Acc,
) {
    let mut fc = Fc {
        on: fc_on,
        busy_until: i64::MIN,
    };
    for ((v, out), st) in views
        .iter()
        .zip(buf.outs.iter_mut())
        .zip(buf.stamp.iter_mut())
    {
        let mut lz = LazyOuts {
            c,
            tb: &v.tb,
            seg,
            rules: &v.rules,
            outs: out,
            stride: buf.stride,
            col: buf.col,
            stamp: st,
            gen: buf.gen,
            memo: buf.memo.as_ref().unwrap_or(fb),
            full: None,
            eager: buf.eager,
        };
        walk::<REC>(scratch, v, &mut lz, pc, acc, &mut fc);
    }
}

/// The margin-box proof: re-walk cells of the box one by one (both corners, then pseudo-random ones) and compare every metric of the box's result bit for bit.
#[allow(clippy::too_many_arguments)]
fn verify_box(
    views: &[View],
    bufs: (&mut Buf, &Memo2),
    ec: (&ExitC, Kernel),
    (pgrid, b): (&super::pgrid::PGrid, &Rect),
    (e, fc_on, nchk): (u64, bool, usize),
    scratch: &mut Scratch,
    want: &VarOut,
    cn: &mut Counters,
) {
    let (buf, fb) = bufs;
    let n = pgrid.n_axes();
    let mut rng = want.id ^ 0x9E37_79B9_7F4A_7C15;
    for k in 0..nchk {
        let mut cell = b.lo;
        #[allow(clippy::needless_range_loop)]
        for a in 0..n {
            let span = u64::from(b.hi[a] - b.lo[a]) + 1;
            cell[a] = match k {
                0 => b.hi[a],
                1 => b.lo[a],
                _ => {
                    rng ^= rng << 13;
                    rng ^= rng >> 7;
                    rng ^= rng << 17;
                    b.lo[a] + (rng % span) as u16
                }
            };
        }
        let pc = pgrid.portc(&cell);
        if !pgrid.valid(&pc) {
            continue;
        }
        let mut acc = Acc::new(pgrid.id_of(e, &cell));
        walk_all::<false>(scratch, views, (buf, fb), ec, &pc, fc_on, &mut acc);
        cn.box_checked += 1;
        let (a, w) = (&acc.out, want);
        let same = a.ntr == w.ntr
            && a.n == w.n
            && a.unres == w.unres
            && a.net
                .iter()
                .zip(&w.net)
                .all(|(x, y)| x.to_bits() == y.to_bits())
            && a.sum
                .iter()
                .zip(&w.sum)
                .all(|(x, y)| x.to_bits() == y.to_bits());
        if !same {
            cn.box_bad += 1;
            if cn.box_bad <= 5 {
                eprintln!(
                    "xgrid verify: box of variant {} (cells {}) differs at variant {}: trades {} vs {}, sum16 {} vs {}",
                    w.id,
                    w.cells,
                    a.id,
                    w.ntr,
                    a.ntr,
                    w.sum16(),
                    a.sum16()
                );
            }
        }
    }
}

/// One worker thread: its scratch, its top-K and dump, and the loop over the portfolio grid of one exit config.
struct Worker<'a> {
    views: &'a [View],
    src: &'a Source,
    o: &'a EvalOpts,
    scratch: Scratch,
    /// The memo an eager buffer's `LazyOuts` points at (never used: nothing is computed in the walk).
    fb: Memo2,
    top: TopK,
    cn: Counters,
    stack: Vec<Rect>,
    dump: Vec<u8>,
    dfile: Option<fs::File>,
    /// The distinct result vectors and the rows of the null's panel (one hash and one row lookup per emitted box).
    col: Option<Collector>,
}

impl Worker<'_> {
    fn emit(&mut self, acc: &Acc) {
        let cn = &mut self.cn;
        cn.variants += acc.out.cells;
        cn.walks += 1;
        if acc.out.unres > 0 {
            cn.unres_variants += acc.out.cells;
        }
        self.top.push(&acc.out);
        if let Some(c) = self.col.as_mut() {
            c.push(&acc.out);
        }
        if self.dfile.is_some() {
            dump_rec(&mut self.dump, &acc.out);
            if self.dump.len() >= 8 << 20 {
                if let Some(f) = self.dfile.as_mut() {
                    let _ = f.write_all(&self.dump);
                }
                self.dump.clear();
            }
        }
    }

    /// Every portfolio config of the run for exit config `e` (compiled to `c`, its outcomes in `buf`).
    fn walks(&mut self, e: u64, ec: (&ExitC, Kernel), buf: &mut Buf) {
        let (views, o) = (self.views, self.o);
        match self.src {
            Source::Grid { pgrid, .. } if o.rung >= 2 => {
                self.cn.invalid += pgrid.np_all - pgrid.np_kept();
                let n = pgrid.n_axes();
                self.stack.clear();
                self.stack.extend(pgrid.full());
                while let Some(r) = self.stack.pop() {
                    let cell = r.lo;
                    let pc = pgrid.portc(&cell);
                    if !pgrid.valid(&pc) {
                        let b = pgrid.box_invalid(&r, &cell);
                        self.cn.invalid += b.count(n);
                        pgrid.split(&r, &b, &mut self.stack);
                        continue;
                    }
                    self.scratch.mg = Margin::open();
                    let mut acc = Acc::new(pgrid.id_of(e, &cell));
                    walk_all::<true>(
                        &mut self.scratch,
                        views,
                        (buf, &self.fb),
                        ec,
                        &pc,
                        o.fc,
                        &mut acc,
                    );
                    let b = pgrid.box_of(&r, &cell, &self.scratch.mg);
                    acc.out.cells = b.count(n);
                    if o.verify > 0 {
                        verify_box(
                            views,
                            (buf, &self.fb),
                            ec,
                            (pgrid, &b),
                            (e, o.fc, o.verify),
                            &mut self.scratch,
                            &acc.out,
                            &mut self.cn,
                        );
                    }
                    self.emit(&acc);
                    pgrid.split(&r, &b, &mut self.stack);
                }
            }
            Source::Grid { pgrid, .. } => {
                // rung 1: every variant on its own
                self.cn.invalid += pgrid.np_all - pgrid.np_kept();
                let n = pgrid.n_axes();
                let Some(full) = pgrid.full() else { return };
                let mut cell = full.lo;
                'cells: loop {
                    let pc = pgrid.portc(&cell);
                    if pgrid.valid(&pc) {
                        let mut acc = Acc::new(pgrid.id_of(e, &cell));
                        walk_all::<false>(
                            &mut self.scratch,
                            views,
                            (buf, &self.fb),
                            ec,
                            &pc,
                            o.fc,
                            &mut acc,
                        );
                        self.emit(&acc);
                    } else {
                        self.cn.invalid += 1;
                    }
                    let mut a = n;
                    loop {
                        if a == 0 {
                            break 'cells;
                        }
                        a -= 1;
                        if cell[a] < full.hi[a] {
                            cell[a] += 1;
                            break;
                        }
                        cell[a] = full.lo[a];
                    }
                }
            }
            Source::List { ports, .. } => {
                let mut acc = Acc::new(e);
                walk_all::<false>(
                    &mut self.scratch,
                    views,
                    (buf, &self.fb),
                    ec,
                    &ports[e as usize],
                    o.fc,
                    &mut acc,
                );
                self.emit(&acc);
            }
        }
    }
}

/// The kernel of a rung of the ladder.
pub fn kernel_of(rung: u8) -> Kernel {
    match rung {
        0..=2 => Kernel::Reference,
        3..=4 => Kernel::Segment,
        5..=6 => Kernel::Event,
        _ => Kernel::Fast,
    }
}

/// Signals whose outcomes the block holds before they are written to the configs' buffers (rung 11).
const TILE: usize = 8;

/// The held outcomes (`tile`: a row a signal, `blk` columns, the signal rows `rows`) of the block's configs into their buffers: per config one look at its buffer for the whole tile, in place of
/// one per signal.
fn flush_tile(bufs: &mut [Buf], vi: usize, (tile, rows): (&[Wo], &[usize]), bk: &Blk) {
    let stride = tile.len() / TILE;
    for (k, b) in bufs.iter_mut().enumerate().take(bk.tmp.len()) {
        if bk.is_none(k) {
            continue;
        }
        let o = &mut b.outs[vi];
        for (t, &i) in rows.iter().enumerate() {
            o[i] = tile[t * stride + k];
        }
    }
}

pub fn run(views: &[View], src: &Source, o: &EvalOpts) -> Result<EvalRes> {
    let t0 = Instant::now();
    let n_e = src.e_count();
    let threads = o.threads.max(1);
    if let Some(d) = &o.dump {
        fs::create_dir_all(d)?;
    }
    // the ladder: 1 reference kernel and every variant walked one by one; 2 + margin boxes; 3 + segment kernel; 4 + outcomes computed when a walk first accepts a signal;
    // 5 + event kernel; 6 + exit configs in blocks, lot by lot (a lot's index stays in the cache while the block's configs run over it), every outcome computed up front;
    // 10 = 8 + the rule exits (`xr`) served by the block's tables; 11 = 10 + the group tables of the run built once (`gt.rs`), lean triggers, tiled scatter;
    // 12 = 11 + the group tables built by one pool over all windows, the run's result table (`ResTab`), the shared return search and the one-pass second lot (`blk.rs`)
    let lazy = (4..6).contains(&o.rung);
    let kernel = kernel_of(o.rung);
    // the block: `--eblock 0` is the rung's own size; at rung 8 and 9 a block is at most a sixth of a thread's share of the exit configs (but not under 16), so a small spec does not leave threads idle
    let eb = match (o.eblock, o.rung >= 8) {
        (0, true) => 512,
        (0, false) => 128,
        (n, _) => n as u64,
    };
    let blk = match o.rung {
        0..=5 => 1,
        6..=7 => eb,
        _ => eb.min(n_e.div_ceil(threads as u64 * 6).max(16)),
    };
    // rung 11: the searches every block would repeat are made once for the run (`gt.rs`)
    let (main_cpu, gt_t0) = (thread_cpu_ns(), Instant::now());
    let gt = (o.rung >= 11).then(|| {
        if o.rung >= 12 {
            Gt::build_flat(views, src, (o.side, o.lat_ms), threads)
        } else {
            Gt::build(views, src, (o.side, o.lat_ms), threads)
        }
    });
    let verify_res = std::env::var_os("XGRID_VERIFY_RES").is_some();
    let gt_cpu = gt
        .as_ref()
        .map_or(0, |g| g.cpu_ns + thread_cpu_ns() - main_cpu);
    let gt_s = gt_t0.elapsed().as_secs_f64();
    let gt_phase_s = gt.as_ref().map_or([0.0; 4], |g| g.phase_s);
    let gt = gt.as_ref();
    // exit configs are claimed in blocks of `blk` from one counter
    let next = AtomicU64::new(0);
    let budget = std::sync::Arc::new(Budget::default());
    let want_col = o.panel_rows.is_some() || o.distinct_cap.is_some();
    let parts: Vec<(TopK, Counters, Option<Collector>)> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads)
            .map(|w| {
                let next = &next;
                let budget = std::sync::Arc::clone(&budget);
                sc.spawn(move || {
                    let t_spawn = t0.elapsed().as_secs_f64();
                    let (mut t_first, mut t_last, mut n_blocks) = (-1.0f64, 0.0f64, 0u32);
                    let mut wk = Worker {
                        views,
                        src,
                        o,
                        scratch: Scratch::new(views),
                        fb: Memo2::default(),
                        top: TopK {
                            k: o.topk,
                            rank: o.rank,
                            heap: BinaryHeap::new(),
                        },
                        cn: Counters::default(),
                        stack: Vec::new(),
                        dump: Vec::new(),
                        dfile: o
                            .dump
                            .as_ref()
                            .and_then(|d| fs::File::create(d.join(format!("dump-{w}.bin"))).ok()),
                        col: want_col.then(|| Collector::new(o.distinct_cap, o.panel_rows, budget)),
                    };
                    let t_worker = t0.elapsed().as_secs_f64();
                    // rung 9: one matrix for the block (a row a signal, a column a config); before it one buffer a config
                    let mut bufs: Vec<Buf> = if o.rung == 9 {
                        vec![Buf::new(views, true, blk as usize)]
                    } else {
                        (0..blk).map(|_| Buf::new(views, o.rung >= 8, 1)).collect()
                    };
                    let t_bufs = t0.elapsed().as_secs_f64();
                    let mm = Memo2::default();
                    // rung 11: the outcomes of `TILE` signals of the block (a row a signal, a column a config) and their signal rows
                    let mut tile =
                        vec![Wo::default(); if o.rung >= 11 { TILE * blk as usize } else { 0 }];
                    let mut tile_i = [0usize; TILE];
                    // rung 10: the configs with a rule column are served by the block's tables too
                    let mut bk = Blk::new(o.rung >= 10)
                        .lean(o.rung >= 11)
                        .rung12(o.rung >= 12)
                        .verify_res(verify_res);
                    let np_all = match src {
                        Source::Grid { pgrid, .. } => pgrid.np_all,
                        Source::List { .. } => 1,
                    };
                    let t_ready = t0.elapsed().as_secs_f64();
                    loop {
                        let e0 = next.fetch_add(blk, AO::Relaxed);
                        if e0 >= n_e {
                            break;
                        }
                        if n_blocks == 0 {
                            t_first = t0.elapsed().as_secs_f64();
                        }
                        n_blocks += 1;
                        let e1 = (e0 + blk).min(n_e);
                        let mut cs: Vec<Option<ExitC>> = (e0..e1)
                            .map(|e| src.exit_at(e, o.side, o.lat_ms).ok())
                            .collect();
                        // the result and ladder caches are keyed by fingerprints: made exact here, per block, and nothing carries over from the block before
                        wk.cn.fp_salted += resolve_fingerprints(&mut cs) as u64;
                        mm.reset();
                        for b in bufs.iter_mut().take(cs.len()) {
                            b.gen = b.gen.wrapping_add(1).max(1);
                        }
                        if o.rung >= 8 {
                            // rung 8: the block's configs in groups, the searches once per group and lot (`blk.rs`); the outcomes go to the buffers of the configs
                            bk.begin_g(&cs, gt);
                            for (vi, v) in views.iter().enumerate() {
                                // rung 11: the outcomes of `TILE` signals are held and written to each config's buffer together
                                let mut nt = 0;
                                for (i, sg) in v.tb.sigs.iter().enumerate() {
                                    if sg.lot_lo == u32::MAX || sg.flags & F_DROPPED != 0 {
                                        continue;
                                    }
                                    let gv = gt.and_then(|g| g.views.get(vi));
                                    bk.signal_v(&cs, (&v.tb, sg, i), &v.rules, &mm, gv);
                                    if o.rung >= 11 {
                                        let at = nt * blk as usize;
                                        tile[at..at + cs.len()]
                                            .copy_from_slice(&bk.tmp[..cs.len()]);
                                        tile_i[nt] = i;
                                        nt += 1;
                                        if nt == TILE {
                                            flush_tile(&mut bufs, vi, (&tile, &tile_i[..nt]), &bk);
                                            nt = 0;
                                        }
                                        continue;
                                    }
                                    if o.rung == 9 {
                                        let at = i * blk as usize;
                                        bufs[0].outs[vi][at..at + cs.len()]
                                            .copy_from_slice(&bk.tmp[..cs.len()]);
                                        continue;
                                    }
                                    for (k, b) in bufs.iter_mut().take(cs.len()).enumerate() {
                                        if !bk.is_none(k) {
                                            b.outs[vi][i] = bk.tmp[k];
                                        }
                                    }
                                }
                                if nt > 0 {
                                    flush_tile(&mut bufs, vi, (&tile, &tile_i[..nt]), &bk);
                                }
                            }
                            let (a, b, c) = bk.rule_counts();
                            wk.cn.rule_lots[0] += a;
                            wk.cn.rule_lots[1] += b;
                            wk.cn.rule_lots[2] += c;
                        } else if !lazy {
                            // every outcome up front: lot by lot, the block's configs over one lot
                            for (vi, v) in views.iter().enumerate() {
                                for (i, sg) in v.tb.sigs.iter().enumerate() {
                                    if sg.lot_lo == u32::MAX || sg.flags & F_DROPPED != 0 {
                                        continue;
                                    }
                                    for (c, b) in cs.iter().zip(bufs.iter_mut()) {
                                        if let Some(c) = c {
                                            b.outs[vi][i] = Wo::of(&sig_out(
                                                c,
                                                &v.tb,
                                                sg,
                                                kernel,
                                                v.rules.at(c.rule, i),
                                                &mm,
                                            ));
                                            b.stamp[vi][i] = b.gen;
                                        }
                                    }
                                }
                            }
                        }
                        for (k, c) in cs.iter().enumerate() {
                            match c {
                                Some(c) => {
                                    let b = &mut bufs[if o.rung == 9 { 0 } else { k }];
                                    b.col = if o.rung == 9 { k } else { 0 };
                                    wk.walks(e0 + k as u64, (c, kernel), b);
                                }
                                None => wk.cn.invalid += np_all,
                            }
                        }
                        t_last = t0.elapsed().as_secs_f64();
                    }
                    wk.cn.sh = {
                        let (a, b, c) = bk.shared_counts();
                        [a, b, c]
                    };
                    wk.cn.cpu_ns = thread_cpu_ns();
                    let sw = thread_switches();
                    wk.cn.tl = [
                        t_spawn,
                        t_first,
                        t_last,
                        0.0,
                        f64::from(n_blocks),
                        sw[0],
                        sw[1],
                        sw[2],
                        t_ready,
                        t_worker,
                        t_bufs,
                    ];
                    let (f, b) = bufs
                        .iter()
                        .filter_map(|b| b.memo.as_ref())
                        .map(|m| m.counts())
                        .fold(mm.counts(), |a, x| (a.0 + x.0, a.1 + x.1));
                    wk.cn.fast_lots = f;
                    wk.cn.fell_lots = b;
                    for m in bufs
                        .iter()
                        .filter_map(|b| b.memo.as_ref())
                        .chain(std::iter::once(&mm))
                    {
                        let (l, x) = m.memo_counts();
                        wk.cn.looks += l;
                        wk.cn.miss += x;
                        wk.cn.rhit += m.res_hits();
                    }
                    for m in bufs
                        .iter()
                        .filter_map(|b| b.memo.as_ref())
                        .chain(std::iter::once(&mm))
                    {
                        for (a, x) in wk.cn.why.iter_mut().zip(m.why()) {
                            *a += x;
                        }
                    }
                    if let Some(f) = wk.dfile.as_mut() {
                        let _ = f.write_all(&wk.dump);
                    }
                    wk.cn.tl[3] = t0.elapsed().as_secs_f64();
                    (wk.top, wk.cn, wk.col)
                })
            })
            .collect();
        hs.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    let mut top = TopK {
        k: o.topk,
        rank: o.rank,
        heap: BinaryHeap::new(),
    };
    let mut cn = Counters {
        cpu_ns: gt_cpu,
        ..Counters::default()
    };
    let mut col = want_col.then(|| Collector::new(o.distinct_cap, o.panel_rows, budget));
    let mut timeline = Vec::new();
    for (t, c, k) in parts {
        timeline.push([
            c.tl[0],
            c.tl[1],
            c.tl[2],
            c.tl[3],
            c.tl[4],
            c.cpu_ns as f64 / 1e9,
            c.tl[5],
            c.tl[6],
            c.tl[7],
            c.tl[8],
            c.tl[9],
            c.tl[10],
        ]);
        if let (Some(all), Some(k)) = (col.as_mut(), k) {
            all.merge(k);
        }
        for Reverse(s) in t.heap {
            top.push(&s.1);
        }
        cn.variants += c.variants;
        cn.walks += c.walks;
        cn.cpu_ns += c.cpu_ns;
        cn.box_checked += c.box_checked;
        cn.box_bad += c.box_bad;
        cn.invalid += c.invalid;
        cn.unres_variants += c.unres_variants;
        cn.sig_evals += c.sig_evals;
        cn.fast_lots += c.fast_lots;
        cn.fell_lots += c.fell_lots;
        cn.looks += c.looks;
        cn.miss += c.miss;
        cn.rhit += c.rhit;
        cn.fp_salted += c.fp_salted;
        for (a, x) in cn.rule_lots.iter_mut().zip(c.rule_lots) {
            *a += x;
        }
        for (a, x) in cn.sh.iter_mut().zip(c.sh) {
            *a += x;
        }
        for (a, x) in cn.why.iter_mut().zip(c.why) {
            *a += x;
        }
    }
    let mut v: Vec<(f64, VarOut)> = top.heap.into_iter().map(|Reverse(s)| (s.0, s.1)).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.id.cmp(&b.1.id)));
    Ok(EvalRes {
        cpu_s: cn.cpu_ns as f64 / 1e9,
        top: v.into_iter().map(|x| x.1).collect(),
        variants: cn.variants,
        walks: cn.walks,
        box_checked: cn.box_checked,
        box_bad: cn.box_bad,
        invalid: cn.invalid,
        unres_variants: cn.unres_variants,
        sig_evals: cn.sig_evals,
        fast_lots: cn.fast_lots,
        fell_lots: cn.fell_lots,
        fell_why: cn.why,
        memo: (cn.looks, cn.miss),
        res_hits: cn.rhit,
        fp_salted: cn.fp_salted,
        rule_lots: cn.rule_lots,
        shared: cn.sh,
        collected: col.map(|c| c.finish(o.panel_rows.is_some())),
        wall_s: t0.elapsed().as_secs_f64(),
        gt_s,
        gt_phase_s,
        threads,
        timeline,
    })
}

/// `top.csv` of a run (every figure is «seen, not pre-registered»: the grid is a tool, not a verdict).
pub fn write_top(dir: &Path, src: &Source, res: &EvalRes, rank: Rank) -> Result<()> {
    fs::create_dir_all(dir)?;
    let mut s = String::from(
        "rank_score,id,cells,keys,sum16,worst,months_lt0,trades,n_stop,sum_stop,n_small,sum_small,n_win,sum_win,unres",
    );
    for m in 1..=16 {
        s.push_str(&format!(",m{m:02}"));
    }
    s.push_str(",b17\n");
    for v in &res.top {
        s.push_str(&format!(
            "{:.6},{},{},\"{}\",{:.6},{:.6},{},{},{},{:.6},{},{:.6},{},{:.6},{}",
            rank.score(v),
            v.id,
            v.cells,
            src.describe(v.id),
            v.sum16(),
            v.worst(),
            v.neg_months(),
            v.ntr,
            v.n[0],
            v.sum[0],
            v.n[1],
            v.sum[1],
            v.n[2],
            v.sum[2],
            v.unres
        ));
        for i in 0..NB {
            s.push_str(&format!(",{:.6}", v.net[i]));
        }
        s.push('\n');
    }
    fs::write(dir.join("top.csv"), s)?;
    Ok(())
}

/// Per-trade rows of one exit config in the engine's `short-trades.csv` column order with the full-precision money — for the trade-by-trade parity against the engine's in-process
/// reference (`xref-<cell>.csv`).
pub fn trace_csv(
    v: &View,
    c: &ExitC,
    pc: &super::walk::PortC,
    (kernel, rung): (Kernel, u8),
) -> String {
    let mut outs = vec![Wo::default(); v.tb.sigs.len()];
    let mut full = vec![SigOut::default(); v.tb.sigs.len()];
    let mut stamp = vec![0u32; v.tb.sigs.len()];
    let memo = Memo2::default();
    // rung 10: every outcome from the block's tables (a block of this one config), the walk reads them as the evaluator's does
    let eager = rung >= 10;
    if eager {
        let mut bk = Blk::new(true).lean(rung >= 11);
        bk.keep_full = true;
        let cs = [Some(c.clone())];
        // rung 11: the group tables of this one config (the same entries a run holds for it)
        let gt = (rung >= 11)
            .then(|| Gt::from_configs(std::slice::from_ref(v), std::slice::from_ref(c)));
        bk.begin_g(&cs, gt.as_ref());
        let gv = gt.as_ref().and_then(|g| g.views.first());
        for (i, sg) in v.tb.sigs.iter().enumerate() {
            if sg.lot_lo == u32::MAX || sg.flags & F_DROPPED != 0 {
                continue;
            }
            bk.signal_v(&cs, (&v.tb, sg, i), &v.rules, &memo, gv);
            outs[i] = bk.tmp[0];
            full[i] = bk.full[0];
        }
    }
    let mut lz = LazyOuts {
        c,
        tb: &v.tb,
        seg: kernel,
        rules: &v.rules,
        outs: &mut outs,
        stride: 1,
        col: 0,
        stamp: &mut stamp,
        gen: 1,
        memo: &memo,
        full: Some(&mut full),
        eager,
    };
    let mut sc = Scratch::new(std::slice::from_ref(v));
    sc.trace = Some(Vec::new());
    let mut acc = Acc::new(0);
    let mut fc = Fc {
        on: false,
        busy_until: i64::MIN,
    };
    walk::<false>(&mut sc, v, &mut lz, pc, &mut acc, &mut fc);
    let mut s = String::from(
        "sym,level,sig_ms,entry_ms,exit_ms,entry_px_e8,kind,takes,gross,fees,funding,net,unres\n",
    );
    for r in sc.trace.unwrap_or_default() {
        let name =
            v.tb.meta
                .syms
                .get(usize::from(r.sym))
                .map_or("?", |x| x.as_str());
        s.push_str(&format!(
            "{name},{},{},{},{},{},{},{},{:?},{:?},{:?},{:?},{}\n",
            r.level,
            r.sig_ms,
            r.entry_ms,
            r.out.exit_all,
            r.out.entry_px,
            kind_name(r.out.kind),
            r.out.takes,
            r.out.gross,
            r.out.fees,
            r.out.funding,
            r.out.net,
            u8::from(r.out.unres)
        ));
    }
    s
}
