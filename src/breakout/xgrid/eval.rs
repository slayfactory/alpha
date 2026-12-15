//! TK-1108: the evaluator driver — worker threads over exit configs; per exit config the outcomes of all signals once (`kernel::sig_out`), then every portfolio config walks them
//! (`walk::walk`); a streaming top-K and an optional binary dump take the per-variant records. Output of a run: `top.csv`, `run.json`, `dump-<k>.bin`.

use super::kernel::{kind_name, sig_out, ExitC, SigOut};
use super::pgrid::Rect;
use super::spec::Source;
use super::table::F_DROPPED;
use super::walk::{walk, Acc, Fc, Margin, Scratch, VarOut, View, NB};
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

pub struct EvalOpts {
    pub threads: usize,
    pub topk: usize,
    pub fc: bool,
    pub rank: Rank,
    pub dump: Option<PathBuf>,
    pub side: i64,
    pub lat_ms: i64,
    pub verify: usize,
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
    variants: u64,
    walks: u64,
    box_checked: u64,
    box_bad: u64,
    invalid: u64,
    unres_variants: u64,
    sig_evals: u64,
}

pub struct EvalRes {
    pub top: Vec<VarOut>,
    pub variants: u64,
    pub walks: u64,
    pub box_checked: u64,
    pub box_bad: u64,
    pub invalid: u64,
    pub unres_variants: u64,
    pub sig_evals: u64,
    pub wall_s: f64,
    pub threads: usize,
}

/// Binary record of one box of equal variants for the dump: id u64 (its first variant), cells u64 (how many variants share the metrics), 17 × f32 net, 3 × u32 n, 3 × f32 sum, u32 unres = 8 + 8 + 68 + 12 + 12 + 4 = 112 bytes.
pub const DUMP_BYTES: usize = 112;

fn dump_rec(b: &mut Vec<u8>, v: &VarOut) {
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

/// The margin-box proof: re-walk cells of the box one by one (both corners, then pseudo-random ones) and compare every metric of the box's result bit for bit.
fn verify_box(
    (views, outs): (&[View], &[Vec<SigOut>]),
    (pgrid, b): (&super::pgrid::PGrid, &Rect),
    (e, fc_on, nchk): (u64, bool, usize),
    scratch: &mut Scratch,
    want: &VarOut,
    cn: &mut Counters,
) {
    let n = pgrid.n_axes();
    let mut rng = want.id ^ 0x9E37_79B9_7F4A_7C15;
    for k in 0..nchk {
        let mut cell = b.lo;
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
        let mut fc = Fc {
            on: fc_on,
            busy_until: i64::MIN,
        };
        for (v, out) in views.iter().zip(outs.iter()) {
            walk::<false>(scratch, v, out, &pc, &mut acc, &mut fc);
        }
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

pub fn run(views: &[View], src: &Source, o: &EvalOpts) -> Result<EvalRes> {
    let t0 = Instant::now();
    let n_e = src.e_count();
    let next = AtomicU64::new(0);
    let threads = o.threads.max(1);
    if let Some(d) = &o.dump {
        fs::create_dir_all(d)?;
    }
    let parts: Vec<(TopK, Counters)> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads)
            .map(|w| {
                let next = &next;
                sc.spawn(move || {
                    let mut scratch = Scratch::new(views);
                    let mut outs: Vec<Vec<SigOut>> = views
                        .iter()
                        .map(|v| vec![SigOut::default(); v.tb.sigs.len()])
                        .collect();
                    let mut top = TopK {
                        k: o.topk,
                        rank: o.rank,
                        heap: BinaryHeap::new(),
                    };
                    let mut cn = Counters::default();
                    let mut stack: Vec<Rect> = Vec::new();
                    let mut dump: Vec<u8> = Vec::new();
                    let mut dfile = o
                        .dump
                        .as_ref()
                        .and_then(|d| fs::File::create(d.join(format!("dump-{w}.bin"))).ok());
                    loop {
                        let e = next.fetch_add(1, AO::Relaxed);
                        if e >= n_e {
                            break;
                        }
                        let np_all = match src {
                            Source::Grid { pgrid, .. } => pgrid.np_all,
                            Source::List { .. } => 1,
                        };
                        let c = match src.exit_at(e, o.side, o.lat_ms) {
                            Ok(c) => c,
                            Err(_) => {
                                cn.invalid += np_all;
                                continue;
                            }
                        };
                        for (v, out) in views.iter().zip(outs.iter_mut()) {
                            for (sg, slot) in v.tb.sigs.iter().zip(out.iter_mut()) {
                                if sg.lot_lo == u32::MAX || sg.flags & F_DROPPED != 0 {
                                    continue;
                                }
                                *slot = sig_out(&c, &v.tb, sg);
                                cn.sig_evals += 1;
                            }
                        }
                        let mut emit = |acc: &Acc, cn: &mut Counters| {
                            cn.variants += acc.out.cells;
                            cn.walks += 1;
                            if acc.out.unres > 0 {
                                cn.unres_variants += acc.out.cells;
                            }
                            top.push(&acc.out);
                            if dfile.is_some() {
                                dump_rec(&mut dump, &acc.out);
                                if dump.len() >= 8 << 20 {
                                    if let Some(f) = dfile.as_mut() {
                                        let _ = f.write_all(&dump);
                                    }
                                    dump.clear();
                                }
                            }
                        };
                        match src {
                            Source::Grid { pgrid, .. } => {
                                cn.invalid += pgrid.np_all - pgrid.np_kept();
                                let n = pgrid.n_axes();
                                stack.clear();
                                stack.extend(pgrid.full());
                                while let Some(r) = stack.pop() {
                                    let cell = r.lo;
                                    let pc = pgrid.portc(&cell);
                                    if !pgrid.valid(&pc) {
                                        let b = pgrid.box_invalid(&r, &cell);
                                        cn.invalid += b.count(n);
                                        pgrid.split(&r, &b, &mut stack);
                                        continue;
                                    }
                                    scratch.mg = Margin::open();
                                    let mut acc = Acc::new(pgrid.id_of(e, &cell));
                                    let mut fc = Fc {
                                        on: o.fc,
                                        busy_until: i64::MIN,
                                    };
                                    for (v, out) in views.iter().zip(outs.iter()) {
                                        walk::<true>(&mut scratch, v, out, &pc, &mut acc, &mut fc);
                                    }
                                    let b = pgrid.box_of(&r, &cell, &scratch.mg);
                                    acc.out.cells = b.count(n);
                                    if o.verify > 0 {
                                        verify_box(
                                            (views, &outs),
                                            (pgrid, &b),
                                            (e, o.fc, o.verify),
                                            &mut scratch,
                                            &acc.out,
                                            &mut cn,
                                        );
                                    }
                                    emit(&acc, &mut cn);
                                    pgrid.split(&r, &b, &mut stack);
                                }
                            }
                            Source::List { ports, .. } => {
                                let mut acc = Acc::new(e);
                                let mut fc = Fc {
                                    on: o.fc,
                                    busy_until: i64::MIN,
                                };
                                for (v, out) in views.iter().zip(outs.iter()) {
                                    walk::<false>(
                                        &mut scratch,
                                        v,
                                        out,
                                        &ports[e as usize],
                                        &mut acc,
                                        &mut fc,
                                    );
                                }
                                emit(&acc, &mut cn);
                            }
                        }
                    }
                    if let Some(f) = dfile.as_mut() {
                        let _ = f.write_all(&dump);
                    }
                    (top, cn)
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
    let mut cn = Counters::default();
    for (t, c) in parts {
        for Reverse(s) in t.heap {
            top.push(&s.1);
        }
        cn.variants += c.variants;
        cn.walks += c.walks;
        cn.box_checked += c.box_checked;
        cn.box_bad += c.box_bad;
        cn.invalid += c.invalid;
        cn.unres_variants += c.unres_variants;
        cn.sig_evals += c.sig_evals;
    }
    let mut v: Vec<(f64, VarOut)> = top.heap.into_iter().map(|Reverse(s)| (s.0, s.1)).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.id.cmp(&b.1.id)));
    Ok(EvalRes {
        top: v.into_iter().map(|x| x.1).collect(),
        variants: cn.variants,
        walks: cn.walks,
        box_checked: cn.box_checked,
        box_bad: cn.box_bad,
        invalid: cn.invalid,
        unres_variants: cn.unres_variants,
        sig_evals: cn.sig_evals,
        wall_s: t0.elapsed().as_secs_f64(),
        threads,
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
pub fn trace_csv(v: &View, c: &ExitC, pc: &super::walk::PortC) -> String {
    let mut outs = vec![SigOut::default(); v.tb.sigs.len()];
    for (sg, slot) in v.tb.sigs.iter().zip(outs.iter_mut()) {
        if sg.lot_lo != u32::MAX && sg.flags & F_DROPPED == 0 {
            *slot = sig_out(c, &v.tb, sg);
        }
    }
    let mut sc = Scratch::new(std::slice::from_ref(v));
    sc.trace = Some(Vec::new());
    let mut acc = Acc::new(0);
    let mut fc = Fc {
        on: false,
        busy_until: i64::MIN,
    };
    walk::<false>(&mut sc, v, &outs, pc, &mut acc, &mut fc);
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
