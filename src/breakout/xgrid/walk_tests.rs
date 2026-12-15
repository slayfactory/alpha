//! TK-1114 part S: the stake weight as a fold over the trade list. A weight changes no decision of the book, only the money of each accepted trade, so (1) every weight at 1 returns the plain walk bit
//! for bit, (2) a weight of 2 doubles every money field and keeps every count, (3) the money of a weighted cell is the engine trade's times its weight (a reference built here from the trace of
//! the unweighted walk, first come included), (4) the trade list kept for the next weight value (`WSlot`) gives the result and the region of keys of a new walk, and is not used when the outcomes
//! behind it changed, (5) the box search walks the cells that differ in `wt` only one after the other, so the kept list is hit for every weight value after the first, and the boxes cover
//! the grid with the metrics of their cells, (6) the readers of a weight column (`plug::weight_from`) and the spec side (`spec.rs`, `pgrid.rs`).

use super::*;
use crate::breakout::params::Params;
use crate::breakout::xgrid::kernel::{ExitC, Kernel, Memo2, SigOut};
use crate::breakout::xgrid::pgrid::{PGrid, PKey, Rect};
use crate::breakout::xgrid::plug;
use crate::breakout::xgrid::spec::{self, parse_spec, Source};
use crate::breakout::xgrid::table::{Lot, Meta, Sig, Table, F_DROPPED, F_OWNED, F_WOULD};
use crate::breakout::xgrid::xcols::{KnownAt, ValCol};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// The windows of a run, each with its outcome buffer (what `LazyOuts` reads: two columns, stride 2, column 1 holds other outcomes) and the whole outcomes of column 0 (the trace).
struct Run {
    views: Vec<View>,
    outs: Vec<Vec<Wo>>,
    full: Vec<Vec<SigOut>>,
}

const T0: i64 = 1_760_000_000_000;
const MIN: i64 = 60_000;

/// One window of `n` signals on four coins and six levels: a minute-grid signal clock, trades of 1–120 minutes, a quarter of them stops, a tenth outside the owned months, a few dropped
/// candidates (some of which would have traded), an unresolved lot now and then. The outcomes are the buffer an evaluator would have filled: nothing here runs a kernel.
fn window(seed: u64, n: usize) -> (View, Vec<Wo>, Vec<SigOut>) {
    let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let (mut sigs, mut lots, mut outs, mut full) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut t = 0i64;
    for i in 0..n {
        t += (r.below(20) as i64 + 1) * MIN;
        let sym = r.below(4) as u16;
        let level = r.below(6) as u32;
        let dropped = r.below(20) == 0;
        let own = r.below(10) != 0;
        let mut flags = if own { F_OWNED } else { 0 };
        if dropped {
            flags |= F_DROPPED;
            if r.below(2) == 0 {
                flags |= F_WOULD;
            }
        }
        sigs.push(Sig {
            sig_ms: t,
            level,
            lot_lo: if dropped { u32::MAX } else { i as u32 },
            kid: u32::from(sym) * 6 + level,
            ent_day: 20_301 + r.below(420) as i32,
            sym,
            flags,
            ..Sig::default()
        });
        lots.push(Lot {
            present: 1,
            entry_ms: t + 1000,
            ..Lot::default()
        });
        let stop = r.below(4) == 0;
        let net = if stop {
            -(8.0 + r.below(100) as f64 / 10.0)
        } else {
            (r.below(300) as f64 - 120.0) / 10.0
        };
        let so = SigOut {
            exit_all: t + 1000 + (r.below(120) as i64 + 1) * MIN,
            stop,
            net,
            unres: r.below(15) == 0,
            gross: net + 1.37,
            fees: 0.71,
            funding: -0.33,
            ..SigOut::default()
        };
        outs.push(Wo::of(&so));
        // column 1: another exit config's outcome of the same signal
        outs.push(Wo::of(&SigOut {
            exit_all: so.exit_all + 3 * MIN,
            stop: !so.stop,
            net: -so.net / 2.0,
            ..so
        }));
        full.push(so);
    }
    let meta = Meta {
        window: format!("w{seed}"),
        t0_epoch_ms: T0,
        syms: ["AAA", "BBB", "CCC", "DDD"].map(String::from).to_vec(),
        ..Meta::default()
    };
    let v = View::new(Table {
        meta,
        sigs,
        lots,
        ..Table::default()
    });
    (v, outs, full)
}

fn run_of(seeds: &[u64], n: usize) -> Run {
    let mut r = Run {
        views: Vec::new(),
        outs: Vec::new(),
        full: Vec::new(),
    };
    for &s in seeds {
        let (v, o, f) = window(s, n);
        r.views.push(v);
        r.outs.push(o);
        r.full.push(f);
    }
    r
}

/// Weights in units of 2^-20 for every row of every window: `kind` 0 — random in [0, 1], 1 — every row 1, 2 — every row 2, 3 — one of 0, 1/8, 1/2, 1 (a quarter of the rows each),
/// 4 — every row 0.
fn give_weights(run: &mut Run, seed: u64, kind: u8) {
    let mut r = Rng(seed | 1);
    for v in &mut run.views {
        let q: Vec<u32> = (0..v.tb.sigs.len())
            .map(|_| match kind {
                0 => r.below(u64::from(WT_ONE) + 1) as u32,
                1 => WT_ONE,
                3 => [0, WT_ONE / 8, WT_ONE / 2, WT_ONE][r.below(4) as usize],
                4 => 0,
                _ => 2 * WT_ONE,
            })
            .collect();
        let max_q = q.iter().copied().max().unwrap_or(0);
        v.wts = vec![WtCol {
            name: "wcol".into(),
            q,
            unknown: 0,
            max_q,
        }];
    }
}

/// The first view's weights as the second weight column of every view (a second column to walk beside the first).
fn add_weight_col(run: &mut Run, seed: u64) {
    let mut r = Rng(seed | 1);
    for v in &mut run.views {
        let q: Vec<u32> = (0..v.tb.sigs.len())
            .map(|_| r.below(u64::from(WT_ONE) + 1) as u32)
            .collect();
        let max_q = q.iter().copied().max().unwrap_or(0);
        v.wts.push(WtCol {
            name: "wcol2".into(),
            q,
            unknown: 0,
            max_q,
        });
    }
}

fn base_pc() -> PortC {
    PortC::new(&Params::base()).unwrap()
}

/// Portfolio configs of every kind of key.
fn cells() -> Vec<PortC> {
    let b = base_pc();
    let mut v = vec![b];
    for (c, m, mm, sg, w, ww, p) in [
        (5, 1, 30, 2, 60, 20, 1),
        (0, 2, 0, 3, 120, 0, 2),
        (15, 3, 60, 1, 30, 40, 3),
        (60, 1, 15, 2, 240, 10, 1),
    ] {
        v.push(PortC {
            cool_ms: c * MIN,
            m_stops: m,
            mm_ms: mm * MIN,
            s_glob: sg,
            w_ms: w * MIN,
            ww_ms: ww * MIN,
            p,
            ..b
        });
    }
    for (busy, reentry, fu) in [(false, 0, false), (true, 1, false), (true, 0, true)] {
        v.push(PortC {
            busy,
            reentry,
            fu,
            ..PortC { p: 2, ..b }
        });
    }
    v
}

fn exit_c() -> ExitC {
    ExitC::new(&Params::base().exit, -1, 0).unwrap()
}

/// The walk of every window in turn for one cell, the first-come state carried over: `eval::walk_all` over the outcome buffers of `run`. `gen` and `col` are what the evaluator stamps a config's
/// buffer with. `trace` collects the accepted trades of every window (the parity trace), with the whole outcomes.
fn walk_all<const REC: bool>(
    sc: &mut Scratch,
    run: &mut Run,
    (gen, col): (u32, usize),
    pc: &PortC,
    fc_on: bool,
) -> VarOut {
    let c = exit_c();
    let memo = Memo2::default();
    let mut acc = Acc::new(0);
    let mut fc = Fc {
        on: fc_on,
        busy_until: i64::MIN,
    };
    for ((v, outs), full) in run
        .views
        .iter()
        .zip(run.outs.iter_mut())
        .zip(run.full.iter_mut())
    {
        let mut lz = LazyOuts {
            c: &c,
            tb: &v.tb,
            seg: Kernel::Fast,
            rules: &v.rules,
            outs,
            stride: 2,
            col,
            stamp: &mut [],
            gen,
            memo: &memo,
            full: sc.trace.is_some().then_some(full.as_mut_slice()),
            eager: true,
        };
        walk::<REC>(sc, v, &mut lz, pc, &mut acc, &mut fc);
    }
    acc.out
}

fn same_out(a: &VarOut, b: &VarOut) -> bool {
    a.ntr == b.ntr
        && a.n == b.n
        && a.unres == b.unres
        && a.net
            .iter()
            .zip(&b.net)
            .all(|(x, y)| x.to_bits() == y.to_bits())
        && a.sum
            .iter()
            .zip(&b.sum)
            .all(|(x, y)| x.to_bits() == y.to_bits())
}

fn same_mg(a: &Margin, b: &Margin) -> bool {
    a.lo == b.lo && a.hi == b.hi
}

/// A walk that keeps nothing (no weight axis in the scratch's views) of the plain run, the reference of «outputs are those of before the weights».
fn plain(run: &mut Run, pc: &PortC, fc_on: bool) -> (VarOut, Margin) {
    let mut sc = Scratch::new(&run.views);
    assert!(!sc.wc_on);
    sc.mg = Margin::open();
    let o = walk_all::<true>(&mut sc, run, (1, 0), pc, fc_on);
    (o, sc.mg)
}

// ─────────────────────────────────────────── (1) every weight at 1 ───────────────────────────────────────────

#[test]
fn every_weight_at_one_is_the_plain_walk() {
    let mut most = 0;
    for seed in [3u64, 11, 29] {
        let mut run = run_of(&[seed, seed + 100], 400);
        let mut with = run_of(&[seed, seed + 100], 400);
        give_weights(&mut with, 5, 1);
        for fc_on in [false, true] {
            for pc in cells() {
                let (want, wmg) = plain(&mut run, &pc, fc_on);
                // a cell of the weight column (wt = 1): the weighted fold, a weight of 1 on every row
                let mut sc = Scratch::new(&with.views);
                assert!(sc.wc_on);
                sc.mg = Margin::open();
                let got =
                    walk_all::<true>(&mut sc, &mut with, (1, 0), &PortC { wt: 1, ..pc }, fc_on);
                assert!(
                    same_out(&want, &got),
                    "seed {seed} fc {fc_on}: {want:?} vs {got:?}"
                );
                assert!(same_mg(&wmg, &sc.mg));
                // and the cell `one` (wt = 0) of the same run
                let mut sc = Scratch::new(&with.views);
                sc.mg = Margin::open();
                let got = walk_all::<true>(&mut sc, &mut with, (1, 0), &pc, fc_on);
                assert!(same_out(&want, &got));
                assert!(same_mg(&wmg, &sc.mg));
                most = most.max(want.ntr);
            }
        }
    }
    assert!(most > 20, "the fixture takes trades: {most}");
}

// ─────────────────────────────────────────── (2) every weight at 2 ───────────────────────────────────────────

#[test]
fn every_weight_at_two_doubles_the_money_and_keeps_the_counts() {
    let mut run = run_of(&[7, 8], 500);
    let mut two = run_of(&[7, 8], 500);
    give_weights(&mut two, 9, 2);
    for fc_on in [false, true] {
        for pc in cells() {
            let (a, _) = plain(&mut run, &pc, fc_on);
            let mut sc = Scratch::new(&two.views);
            let b = walk_all::<false>(&mut sc, &mut two, (1, 0), &PortC { wt: 1, ..pc }, fc_on);
            assert_eq!((a.ntr, a.n, a.unres), (b.ntr, b.n, b.unres));
            for k in 0..NB {
                assert_eq!(b.net[k].to_bits(), (2.0 * a.net[k]).to_bits(), "month {k}");
            }
            for k in 0..3 {
                assert_eq!(b.sum[k].to_bits(), (2.0 * a.sum[k]).to_bits());
            }
            assert!(a.net.iter().any(|&x| x != 0.0));
        }
    }
}

#[test]
fn a_weight_changes_the_money_never_the_class_or_the_place_of_a_trade() {
    let mut run = run_of(&[7, 8], 500);
    let (mut wins, mut stops) = (0u32, 0u32);
    for kind in [3u8, 4] {
        let mut wr = run_of(&[7, 8], 500);
        give_weights(&mut wr, 21, kind);
        for fc_on in [false, true] {
            for pc in cells() {
                let (a, _) = plain(&mut run, &pc, fc_on);
                let mut sc = Scratch::new(&wr.views);
                let b = walk_all::<false>(&mut sc, &mut wr, (1, 0), &PortC { wt: 1, ..pc }, fc_on);
                // the book decides the same trades, the engine's class of each stays: a win at weight 0 is still a win
                assert_eq!((a.ntr, a.n, a.unres), (b.ntr, b.n, b.unres), "kind {kind}");
                wins = wins.max(a.n[2]);
                stops = stops.max(a.n[0]);
                if kind == 4 {
                    assert!(b.net.iter().all(|&x| x == 0.0) && b.sum.iter().all(|&x| x == 0.0));
                } else {
                    // every class holds money of its own sign (zero or the engine's sign): wins ≥ 0, the others ≤ 0
                    assert!(b.sum[2] >= 0.0 && b.sum[0] <= 0.0 && b.sum[1] <= 0.0);
                    assert!(b.sum[2] <= a.sum[2] && b.sum[0] >= a.sum[0]);
                }
            }
        }
    }
    assert!(
        wins > 10 && stops > 10,
        "the fixture holds wins and stops: {wins} {stops}"
    );
}

// ─────────────────────────────────────────── (3) engine trade × weight ───────────────────────────────────────────

/// The money of a weighted cell, from the unweighted trace alone: for each accepted trade of the engine (the trace of the plain walk: rows in the order the book took them) the net times the
/// weight of its row (an exact division by 2^20), the first-come filter written out again (stable sort by (entry, coin), one place), months summed in that order.
fn reference(
    run: &Run,
    trace: &[Vec<TraceRow>],
    q: &dyn Fn(usize, u32) -> u32,
    fc_on: bool,
) -> VarOut {
    let mut out = VarOut::default();
    let mut busy_until = i64::MIN;
    for (wi, rows) in trace.iter().enumerate() {
        let v = &run.views[wi];
        let mut list: Vec<(i64, i64, u16, u8, bool, f64, u32)> = rows
            .iter()
            .filter(|r| v.bucket[r.row as usize] != 255)
            .map(|r| {
                (
                    v.t0 + r.entry_ms,
                    v.t0 + r.out.exit_all,
                    r.sym,
                    v.bucket[r.row as usize],
                    r.out.stop,
                    r.out.net,
                    q(wi, r.row),
                )
            })
            .collect();
        out.unres += rows
            .iter()
            .filter(|r| v.bucket[r.row as usize] != 255 && r.out.unres)
            .count() as u32;
        if fc_on {
            list.sort_by_key(|x| (x.0, x.2));
        }
        for (ent, ext, _, b, stop, net, w) in list {
            if fc_on {
                if ent < busy_until {
                    continue;
                }
                busy_until = ext;
            }
            let money = (net * f64::from(w)) / f64::from(WT_ONE);
            let pct = money / 5.0;
            out.net[usize::from(b)] += pct;
            let c = if stop {
                0
            } else if net > 0.0 {
                2
            } else {
                1
            };
            out.n[c] += 1;
            out.sum[c] += pct;
            out.ntr += 1;
        }
    }
    out
}

fn trace_of(run: &mut Run, pc: &PortC, fc_on: bool) -> Vec<Vec<TraceRow>> {
    // one window at a time: the trace of each
    let n = run.views.len();
    let mut out = Vec::new();
    for wi in 0..n {
        let mut one = Run {
            views: vec![std::mem::replace(
                &mut run.views[wi],
                View::new(Table::default()),
            )],
            outs: vec![std::mem::take(&mut run.outs[wi])],
            full: vec![std::mem::take(&mut run.full[wi])],
        };
        let mut sc = Scratch::new(&one.views);
        sc.trace = Some(Vec::new());
        let _ = walk_all::<false>(&mut sc, &mut one, (1, 0), pc, fc_on);
        out.push(sc.trace.take().unwrap_or_default());
        run.views[wi] = one.views.remove(0);
        run.outs[wi] = one.outs.remove(0);
        run.full[wi] = one.full.remove(0);
    }
    out
}

#[test]
fn the_money_of_a_weighted_cell_is_the_engine_trade_times_its_weight() {
    let mut run = run_of(&[21, 22, 23], 450);
    give_weights(&mut run, 77, 0);
    for fc_on in [false, true] {
        for pc in cells() {
            // the engine's trades: the trace of the cell at the engine's stake (wt = 0)
            let tr = trace_of(&mut run, &pc, fc_on);
            let wq = |w: usize, r: u32| run.views[w].wts[0].q[r as usize];
            let want = reference(&run, &tr, &wq, fc_on);
            let mut sc = Scratch::new(&run.views);
            sc.mg = Margin::open();
            let got = walk_all::<true>(&mut sc, &mut run, (1, 0), &PortC { wt: 1, ..pc }, fc_on);
            assert!(want.ntr > 10);
            assert!(
                same_out(&want, &got),
                "fc {fc_on}: reference {want:?} vs the walk {got:?}"
            );
            // the weights are not all alike, so this is not the engine's money
            let mut sc0 = Scratch::new(&run.views);
            let engine = walk_all::<false>(&mut sc0, &mut run, (1, 0), &pc, fc_on);
            assert_eq!(engine.n, got.n);
            assert!(engine.net.iter().zip(&got.net).any(|(a, b)| a != b));
        }
    }
}

#[test]
fn the_parity_trace_of_a_weighted_cell_holds_the_engine_money_times_the_weight() {
    let mut run = run_of(&[41], 300);
    give_weights(&mut run, 3, 0);
    let pc = cells()[1];
    let engine = trace_of(&mut run, &pc, false);
    let weighted = trace_of(&mut run, &PortC { wt: 1, ..pc }, false);
    assert_eq!(engine[0].len(), weighted[0].len());
    assert!(engine[0].len() > 20);
    for (e, w) in engine[0].iter().zip(&weighted[0]) {
        assert_eq!((e.row, e.sym, e.sig_ms), (w.row, w.sym, w.sig_ms));
        let q = run.views[0].wts[0].q[e.row as usize];
        for (x, y) in [
            (e.out.gross, w.out.gross),
            (e.out.fees, w.out.fees),
            (e.out.funding, w.out.funding),
            (e.out.net, w.out.net),
        ] {
            assert_eq!(
                y.to_bits(),
                ((x * f64::from(q)) / f64::from(WT_ONE)).to_bits()
            );
        }
    }
}

// ─────────────────────────────────────────── (4) the kept trade list ───────────────────────────────────────────

/// A walk of a cell that keeps nothing: the trace switch sends the margin walk through the path that does not read the slots.
fn fresh(run: &mut Run, pc: &PortC, key: (u32, usize), fc_on: bool) -> (VarOut, Margin) {
    let mut sc = Scratch::new(&run.views);
    sc.trace = Some(Vec::new());
    sc.mg = Margin::open();
    let o = walk_all::<true>(&mut sc, run, key, pc, fc_on);
    (o, sc.mg)
}

#[test]
fn the_kept_list_gives_the_result_and_the_region_of_a_new_walk() {
    let mut run = run_of(&[51, 52, 53], 400);
    give_weights(&mut run, 4, 0);
    add_weight_col(&mut run, 6);
    for fc_on in [false, true] {
        let mut sc = Scratch::new(&run.views);
        assert!(sc.wc_on);
        let (mut walks, mut distinct) = (0u64, 0u64);
        for pc in cells() {
            distinct += 1;
            // the weight values of one cell one after the other, as the box search does
            for wt in [0u16, 1, 2, 1, 0] {
                let c = PortC { wt, ..pc };
                sc.mg = Margin::open();
                let got = walk_all::<true>(&mut sc, &mut run, (4, 0), &c, fc_on);
                let gmg = sc.mg;
                walks += 1;
                let (want, wmg) = fresh(&mut run, &c, (4, 0), fc_on);
                assert!(
                    same_out(&want, &got),
                    "fc {fc_on} wt {wt}: {want:?} vs {got:?}"
                );
                assert!(same_mg(&wmg, &gmg), "the region of keys differs at wt {wt}");
            }
        }
        // 3 windows a walk: the first walk of a cell misses in every window, the four after it hit (the kept list does not depend on the weight)
        let views = run.views.len() as u64;
        assert_eq!(sc.wc_miss, distinct * views, "fc {fc_on}");
        assert_eq!(sc.wc_hits, (walks - distinct) * views);
    }
}

#[test]
fn without_the_kept_list_every_weight_value_walks_the_book_again() {
    let mut run = run_of(&[55, 56], 400);
    give_weights(&mut run, 4, 0);
    let mut kept = Scratch::new(&run.views);
    let mut off = Scratch::new(&run.views);
    off.wc_keep = false;
    for fc_on in [false, true] {
        for pc in cells() {
            for wt in [0u16, 1, 0, 1] {
                let c = PortC { wt, ..pc };
                kept.mg = Margin::open();
                off.mg = Margin::open();
                let a = walk_all::<true>(&mut kept, &mut run, (1, 0), &c, fc_on);
                let b = walk_all::<true>(&mut off, &mut run, (1, 0), &c, fc_on);
                assert!(same_out(&a, &b));
                assert!(same_mg(&kept.mg, &off.mg));
            }
        }
    }
    assert!(kept.wc_hits > 0);
    assert_eq!((off.wc_hits, off.wc_miss), (0, 0));
}

#[test]
fn a_changed_buffer_is_not_a_hit() {
    let mut run = run_of(&[61, 62], 400);
    give_weights(&mut run, 4, 0);
    let pc = PortC {
        wt: 1,
        ..cells()[1]
    };
    let mut sc = Scratch::new(&run.views);
    let a = walk_all::<true>(&mut sc, &mut run, (1, 0), &pc, false);
    let again = walk_all::<true>(&mut sc, &mut run, (1, 0), &pc, false);
    assert!(same_out(&a, &again));
    assert_eq!(sc.wc_hits, 2);
    // the next exit config of the block: another stamp over the same memory, other outcomes in it
    for o in &mut run.outs {
        for (i, w) in o.iter_mut().enumerate() {
            if i % 6 == 0 {
                *w = Wo::of(&SigOut {
                    exit_all: w.exit_all() + 5 * MIN,
                    stop: !w.stop(),
                    net: -w.net,
                    ..SigOut::default()
                });
            }
        }
    }
    let hits = sc.wc_hits;
    let b = walk_all::<true>(&mut sc, &mut run, (2, 0), &pc, false);
    assert_eq!(sc.wc_hits, hits, "a new stamp is a new walk");
    let (want, _) = fresh(&mut run, &pc, (2, 0), false);
    assert!(same_out(&want, &b));
    assert!(!same_out(&a, &b), "the outcomes changed");
    // another column of the block matrix, another config's outcomes
    let hits = sc.wc_hits;
    let _ = walk_all::<true>(&mut sc, &mut run, (2, 1), &pc, false);
    assert_eq!(sc.wc_hits, hits, "another column is a new walk");
    // another portfolio key
    let hits = sc.wc_hits;
    let other = PortC {
        cool_ms: 7 * MIN,
        ..pc
    };
    let c = walk_all::<true>(&mut sc, &mut run, (2, 1), &other, false);
    assert_eq!(sc.wc_hits, hits, "another key is a new walk");
    let (want, _) = fresh(&mut run, &other, (2, 1), false);
    assert!(same_out(&want, &c));
    // the first-come switch is part of the key
    let hits = sc.wc_hits;
    let _ = walk_all::<true>(&mut sc, &mut run, (2, 1), &other, true);
    assert_eq!(sc.wc_hits, hits);
}

#[test]
fn the_buffers_of_a_weighted_walk_do_not_grow_after_the_first_pass() {
    let mut run = run_of(&[71, 72], 500);
    give_weights(&mut run, 4, 0);
    let mut sc = Scratch::new(&run.views);
    // the first pass over the cells sizes every buffer; the second, on other outcomes (another stamp), must not grow one. The scratch's list and the slots' lists change places at each miss,
    // so the capacities are compared as a set.
    let pass = |sc: &mut Scratch, run: &mut Run, gen: u32| {
        for fc_on in [false, true] {
            for p in cells() {
                for wt in [0u16, 1] {
                    sc.mg = Margin::open();
                    let _ = walk_all::<true>(sc, run, (gen, 0), &PortC { wt, ..p }, fc_on);
                }
            }
        }
    };
    let caps = |sc: &Scratch| {
        let mut c: Vec<usize> = sc.wc.iter().map(|s| s.trades.capacity()).collect();
        c.push(sc.trades.capacity());
        c.sort_unstable();
        (c, sc.wc.len(), sc.open.capacity(), sc.touched.capacity())
    };
    pass(&mut sc, &mut run, 1);
    let before = caps(&sc);
    pass(&mut sc, &mut run, 2);
    assert_eq!(before, caps(&sc));
    assert_eq!(before.1, 2, "one slot a window");
}

// ─────────────────────────────────────────── (5) the box search and the axis ───────────────────────────────────────────

fn grid(spec_text: &str) -> PGrid {
    PGrid::new(&Params::base(), &parse_spec(spec_text).unwrap(), &[]).unwrap()
}

/// The evaluator's box search for one exit config (`eval.rs`, `Worker::walks`): the box of every walked cell, from the margin of its walk.
fn boxes(
    g: &PGrid,
    sc: &mut Scratch,
    run: &mut Run,
    key: (u32, usize),
    fc_on: bool,
) -> Vec<(Rect, VarOut)> {
    let mut out = Vec::new();
    let mut stack: Vec<Rect> = g.full().into_iter().collect();
    while let Some(r) = stack.pop() {
        let cell = r.lo;
        let pc = g.portc(&cell);
        if !g.valid(&pc) {
            let b = g.box_invalid(&r, &cell);
            g.split(&r, &b, &mut stack);
            continue;
        }
        sc.mg = Margin::open();
        let o = walk_all::<true>(sc, run, key, &pc, fc_on);
        let b = g.box_of(&r, &cell, &sc.mg);
        g.split(&r, &b, &mut stack);
        out.push((b, o));
    }
    out
}

#[test]
fn the_axis_wt_is_exact_and_last_whatever_the_spec_order() {
    let g = grid("wt = one wcol wcol2\nc = 0 5 15\nm = 1 2\nbusy = 1\n");
    let keys: Vec<PKey> = g.axes.iter().map(|a| a.key).collect();
    assert_eq!(*keys.last().unwrap(), PKey::Wt);
    assert_eq!(keys.iter().filter(|k| **k == PKey::Wt).count(), 1);
    assert_eq!(g.wt_names(), ["wcol", "wcol2"]);
    let a = g.axes.last().unwrap();
    assert_eq!(a.vals, [0, 1, 2], "one = 0, then the columns from 1");
    assert!(a.key.margin_axis().is_none(), "exact");
    assert_eq!(g.np_all, 3 * 3 * 2);
    // the list holds the columns only: `wcol2` is the first, whatever its place in the spec
    let g = grid("wt = wcol2 one\nc = 0 5\n");
    assert_eq!(g.axes.last().unwrap().vals, [1, 0]);
    assert_eq!(g.wt_names(), ["wcol2"]);
    assert!(g.describe(0).contains("wt=wcol2"), "{}", g.describe(0));
    // `wt = one` alone is the engine's stake and does not appear in the text of a variant; with another value beside it, it does
    let g = grid("wt = one\nc = 0 5\n");
    assert_eq!(g.describe(1), "c=5");
    let g = grid("wt = one wcol\nc = 0 5\n");
    assert_eq!(g.describe(0), "c=0 wt=one");
    assert_eq!(g.describe(3), "c=5 wt=wcol");
    // the control column is a name like another
    assert_eq!(grid("wt = one two\n").wt_names(), ["two"]);
    // refusals
    assert!(PGrid::new(
        &Params::base(),
        &parse_spec("wt = a\nwt = b\n").unwrap(),
        &[]
    )
    .is_err());
    assert!(PGrid::new(&Params::base(), &parse_spec("wt = a a\n").unwrap(), &[]).is_err());
    // TK-1110's R4 spec has ten portfolio axes: the weight axis is the eleventh
    let g = grid(
        "c = 0 5 30\nm = 2 3 5\nmm = 60 240\ns_glob = 3 4 6\nw = 10\nww = 60 240\np = 1 3 5\nbusy = 0 1\nfu = 0 1\nreentry = 0\nwt = one wcol\n",
    );
    assert_eq!(g.n_axes(), 11);
    assert_eq!(g.axes.last().unwrap().key, PKey::Wt);
    // no `wt` axis: no weight list, no `wt` axis in the grid, ids as before
    let g = grid("c = 0 5\nm = 1 2\n");
    assert!(g.wt_names().is_empty());
    assert!(g.axes.iter().all(|a| a.key != PKey::Wt));
}

#[test]
fn the_box_search_walks_the_weight_values_of_a_cell_in_a_row() {
    let mut run = run_of(&[81, 82, 83], 450);
    give_weights(&mut run, 4, 0);
    add_weight_col(&mut run, 6);
    let text = "wt = one wcol wcol2\nc = 0 5 10 20 40\nm = 1 2 3\nmm = 0 30\np = 1 2\n";
    let g = grid(text);
    let windows = run.views.len() as u64;
    for fc_on in [false, true] {
        let mut sc = Scratch::new(&run.views);
        let got = boxes(&g, &mut sc, &mut run, (1, 0), fc_on);
        // the same grid without the weight axis: the boxes of the engine's stake
        let g0 = grid("c = 0 5 10 20 40\nm = 1 2 3\nmm = 0 30\np = 1 2\n");
        let plain_boxes = {
            // views without weights: no kept lists
            let mut bare = run_of(&[81, 82, 83], 450);
            let mut sc = Scratch::new(&bare.views);
            boxes(&g0, &mut sc, &mut bare, (1, 0), fc_on)
        };
        let nb = plain_boxes.len() as u64;
        assert_eq!(
            got.len() as u64,
            3 * nb,
            "a box a cell of the weight axis, the others as without it"
        );
        // the cells covered: every cell of the grid once
        let covered: u64 = got.iter().map(|(b, _)| b.count(g.n_axes())).sum();
        assert_eq!(covered, g.np_kept());
        // the walks of a cell's weight values come one after the other: the kept list serves all but the first
        assert_eq!(sc.wc_miss, nb * windows, "fc {fc_on}");
        assert_eq!(sc.wc_hits, 2 * nb * windows, "fc {fc_on}");
        // every box has the metrics of its corner cells walked on their own (no kept list)
        let mut sc1 = Scratch::new(&run.views);
        sc1.trace = Some(Vec::new());
        for (b, o) in &got {
            for cell in [b.lo, b.hi] {
                let pc = g.portc(&cell);
                if !g.valid(&pc) {
                    continue;
                }
                let w = walk_all::<false>(&mut sc1, &mut run, (1, 0), &pc, fc_on);
                assert!(same_out(&w, o), "box {b:?}: {w:?} vs {o:?}");
            }
        }
        // the boxes of `wt = one` are the boxes of the grid without the axis, metric for metric
        let ones: Vec<&VarOut> = got
            .iter()
            .filter(|(b, _)| g.portc(&b.lo).wt == 0)
            .map(|(_, o)| o)
            .collect();
        assert_eq!(ones.len() as u64, nb);
        let key = |o: &VarOut| {
            (
                o.ntr,
                o.n,
                o.unres,
                o.net.map(f64::to_bits),
                o.sum.map(f64::to_bits),
            )
        };
        let mut a: Vec<_> = ones.iter().map(|o| key(o)).collect();
        let mut b: Vec<_> = plain_boxes.iter().map(|(_, o)| key(o)).collect();
        a.sort_by(|x, y| format!("{x:?}").cmp(&format!("{y:?}")));
        b.sort_by(|x, y| format!("{x:?}").cmp(&format!("{y:?}")));
        assert_eq!(a, b);
    }
}

// ─────────────────────────────────────────── (6) the readers ───────────────────────────────────────────

#[test]
fn a_weight_is_the_value_rounded_to_a_millionth_in_units_of_two_to_minus_20() {
    assert_eq!(plug::weight_q(1000, 1000), WT_ONE);
    assert_eq!(plug::weight_q(0, 1000), 0);
    assert_eq!(plug::weight_q(500, 1000), WT_ONE / 2);
    assert_eq!(plug::weight_q(1, 1), WT_ONE);
    let mut r = Rng(99);
    for _ in 0..2000 {
        let scale = [1i64, 10, 1000, 100_000, 1_000_000][r.below(5) as usize];
        let v = r.below(scale as u64 + 1) as i32;
        let want = (f64::from(v) * f64::from(WT_ONE) / scale as f64).round() as u32;
        assert_eq!(plug::weight_q(v, scale), want, "{v}/{scale}");
    }
}

fn vc(v: &[i32], scale: i64, known_at: Option<KnownAt>) -> ValCol<'_> {
    ValCol { scale, known_at, v }
}

#[test]
fn a_weight_column_is_read_as_a_stake_set_at_the_signal() {
    let v = [0, 250, 1000, i32::MIN, 333];
    let c = plug::weight_from(&vc(&v, 1000, Some(KnownAt::Signal)), "c", 5, "w1").unwrap();
    assert_eq!(c.q[..3], [0, WT_ONE / 4, WT_ONE]);
    assert_eq!((c.q[3], c.unknown), (0, 1), "no value: weight 0, counted");
    assert_eq!(c.q[4], plug::weight_q(333, 1000));
    assert_eq!(c.max_q, WT_ONE);
    // known later than the order is placed: look-ahead
    for k in [Some(KnownAt::Entry), Some(KnownAt::Fire), None] {
        let e = plug::weight_from(&vc(&v, 1000, k), "c", 5, "w1").unwrap_err();
        assert!(format!("{e}").contains("wt=c"), "{e}");
    }
    // above the cap (leverage), below 0, the wrong number of rows
    let e = plug::weight_from(
        &vc(&[1000, 1001], 1000, Some(KnownAt::Signal)),
        "c",
        2,
        "w1",
    )
    .unwrap_err();
    assert!(format!("{e}").contains("leverage"), "{e}");
    let e =
        plug::weight_from(&vc(&[-1, 5], 1000, Some(KnownAt::Signal)), "c", 2, "w1").unwrap_err();
    assert!(format!("{e}").contains("negative"), "{e}");
    assert!(plug::weight_from(&vc(&v, 1000, Some(KnownAt::Signal)), "c", 4, "w1").is_err());
    // the parity control
    let t = plug::weight_col(None, "two", 3, "w1").unwrap();
    assert_eq!((t.q.clone(), t.max_q), (vec![2 * WT_ONE; 3], 2 * WT_ONE));
    assert!(plug::weight_col(None, "c", 3, "w1").is_err());
}

#[test]
fn the_spec_and_the_cell_lines_name_the_weight_columns() {
    assert_eq!(
        spec::weight_names_in("c = 0 5\nwt = one a b a\n", true).unwrap(),
        ["a", "b"]
    );
    assert!(spec::weight_names_in("c = 0 5\n", true).unwrap().is_empty());
    assert_eq!(
        spec::weight_names_in(
            "x1 c=5 wt=b\nx2 c=5\n# x3 wt=zzz\nx4 c=0 wt=a\nx5 wt=b\n",
            false
        )
        .unwrap(),
        ["b", "a"]
    );
    assert_eq!(spec::weight_index("one", &[]), Some(0));
    assert_eq!(spec::weight_index("b", &["a".into(), "b".into()]), Some(2));
    assert_eq!(spec::weight_index("z", &["a".into()]), None);
    // cell lines: `wt=` is taken out of the line before the engine parses it, and is the cell's `PortC::wt`
    let text = "x1 c=5 wt=b\nx2 c=5\nx3 c=0 wt=a\nx4 c=0 wt=one\n";
    let Source::List { ports, names, .. } =
        Source::from_lines(&Params::base(), text, -1, 0, &[], &[]).unwrap()
    else {
        panic!("a list");
    };
    assert_eq!(names, ["x1", "x2", "x3", "x4"]);
    assert_eq!(ports.iter().map(|p| p.wt).collect::<Vec<_>>(), [1, 0, 2, 0]);
    assert_eq!(ports[0].cool_ms, 5 * MIN);
    // the grid of a spec
    let Source::Grid { pgrid, .. } = Source::from_spec(
        &Params::base(),
        parse_spec("c = 0 5\nwt = one a\n").unwrap(),
        -1,
        0,
        &[],
        &[],
    )
    .unwrap() else {
        panic!("a grid");
    };
    assert_eq!(pgrid.wt_names(), ["a"]);
    assert_eq!(pgrid.np_all, 4);
}
