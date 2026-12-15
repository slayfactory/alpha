//! TK-1114 part S: the stake weight as a fold over the trade list. A weight changes no decision of the book, only the money of each accepted trade, so (1) every weight at 1 returns the plain walk bit
//! for bit, (2) a weight of 2 doubles every money field and keeps every count, (3) the money of a weighted cell is the engine trade's times its weight (a reference built here from the trace of
//! the unweighted walk, first come included), (4) the trade list kept for the next weight value (`WSlot`) gives the result and the region of keys of a new walk, and is not used when the outcomes
//! behind it changed, (5) the box search walks the cells that differ in `wt` only one after the other, so the kept list is hit for every weight value after the first, and the boxes cover
//! the grid with the metrics of their cells, (6) the readers of a weight column (`plug::weight_from`) and the spec side (`spec.rs`, `pgrid.rs`).
//! TK-1114 part P (sections (7)-(9)): the rules on past trades of the first-come pass — what a rule reads (the counted trades closed at or before the signal, the boundary pinned both ways), what a
//! skipped candidate does not do (take the place), the series a skip uses up, the state of a variant (reset at its start, carried over its windows), the fold against a scan of the whole history
//! on random trade lists and on the book's own lists, the kept trade list serving every value of a rule, the box search, the spec side and the registry.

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

// ─────────────────────────────────────────── (7) rules on past trades: the pass ───────────────────────────────────────────

/// A `Write` the test can read back: the lines `fold_path` writes for the reader parity.
#[derive(Clone, Default)]
struct Mem(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Mem {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// A view whose rows have the given signal times (ms from `t0` = 0): what a list of trades points into by `row`.
fn path_view(sig_ms: &[i64]) -> View {
    let sigs = sig_ms
        .iter()
        .enumerate()
        .map(|(i, &t)| Sig {
            sig_ms: t,
            sym: (i % 4) as u16,
            level: i as u32,
            ..Sig::default()
        })
        .collect();
    View::new(Table {
        meta: Meta {
            window: "p".into(),
            t0_epoch_ms: 0,
            syms: ["AAA", "BBB", "CCC", "DDD"].map(String::from).to_vec(),
            ..Meta::default()
        },
        sigs,
        ..Table::default()
    })
}

/// A trade of the list: row `row`, entered at `ent`, exited at `ext`.
fn trd(row: u32, (ent, ext): (i64, i64), stop: bool, net: f64) -> Tr {
    Tr {
        ent,
        ext,
        sym: (row % 4) as u16,
        bucket: (row % 16) as u8,
        stop,
        net,
        row,
    }
}

/// The state a variant carries from window to window.
struct Carry {
    ps: PathSt,
    fc: Fc,
    acc: Acc,
}

fn carry() -> Carry {
    Carry {
        ps: PathSt::default(),
        fc: Fc {
            on: true,
            busy_until: i64::MIN,
        },
        acc: Acc::new(7),
    }
}

/// One window through `fold_path`; the lines it wrote are read back as (signal time, what the pass did): 0 place taken, 1 counted, 2 skipped by `ln`, 4 by `cd`, 6 by both.
fn pass_of(c: &mut Carry, v: &View, trades: &mut [Tr], pc: &PortC) -> Vec<(i64, u8)> {
    let mem = Mem::default();
    let mut kept = Some(Kept {
        w: Box::new(mem.clone()),
    });
    fold_path::<false>(
        &mut c.ps,
        &mut kept,
        (v, pc),
        trades,
        &[],
        (&mut c.acc, &mut c.fc),
    );
    let text = String::from_utf8(mem.0.lock().unwrap().clone()).unwrap();
    text.lines()
        .map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            assert_eq!((f[0], f[1]), ("7", "p"), "{l}");
            (f[4].parse().unwrap(), f[9].parse().unwrap())
        })
        .collect()
}

fn rule(ln: u32, cd_min: i64) -> PortC {
    PortC {
        ln,
        cd_ms: cd_min * MIN,
        ..base_pc()
    }
}

/// The rules written out again from their definition for one window — every candidate scans the whole history of counted trades, nothing is kept between candidates, no order of the history is
/// assumed — the reference of `fold_path`. `acc` is the history so far (counted trades, in the order they were counted), `base` its length at the last skip of the loss series, `busy` the exit
/// of the last counted trade.
fn path_ref(
    v: &View,
    trades: &[Tr],
    pc: &PortC,
    (acc, base, busy): (&mut Vec<Tr>, &mut usize, &mut i64),
) -> Vec<(i64, u8)> {
    let mut sorted = trades.to_vec();
    sorted.sort_by_key(|x| (x.ent, x.sym));
    let mut out = Vec::new();
    for tr in &sorted {
        let sg = v.tb.sigs[tr.row as usize].sig_ms;
        let sig = v.t0 + sg;
        let mut status = 0u8;
        if tr.ent >= *busy {
            // the counted trades that had closed by the signal, by their place in the history
            let closed: Vec<usize> = (0..acc.len()).filter(|&i| acc[i].ext <= sig).collect();
            if pc.ln != 0 {
                let mut series = 0u32;
                for &i in closed.iter().rev() {
                    if i < *base || acc[i].net >= 0.0 {
                        break;
                    }
                    series += 1;
                }
                if series >= pc.ln {
                    status |= 2;
                    *base = acc.len();
                }
            }
            if pc.cd_ms != 0 {
                if let Some(&i) = closed.iter().rev().find(|&&i| acc[i].stop) {
                    if sig - acc[i].ext < pc.cd_ms {
                        status |= 4;
                    }
                }
            }
            if status == 0 {
                status = 1;
                *busy = tr.ext;
                acc.push(*tr);
            }
        }
        out.push((sg, status));
    }
    out
}

fn fresh_ref() -> (Vec<Tr>, usize, i64) {
    (Vec::new(), 0, i64::MIN)
}

/// Rows 0.. given as (signal, entry, exit, stop, net).
fn hand(rows: &[(i64, i64, i64, bool, f64)]) -> (View, Vec<Tr>) {
    let v = path_view(&rows.iter().map(|r| r.0).collect::<Vec<_>>());
    let trades = rows
        .iter()
        .enumerate()
        .map(|(i, r)| trd(i as u32, (r.1, r.2), r.3, r.4))
        .collect();
    (v, trades)
}

fn statuses(p: &[(i64, u8)]) -> Vec<u8> {
    p.iter().map(|x| x.1).collect()
}

#[test]
fn a_skip_uses_the_series_up_and_the_count_starts_again_after_it() {
    // six losses in a row, 20 apart, ln = 2: counted, counted, skipped, counted, counted, skipped — the entry after a skip starts a new count of the losses after it
    let rows: Vec<_> = (0..6)
        .map(|i| (i * 20, i * 20 + 1, i * 20 + 10, false, -1.0))
        .collect();
    let (v, mut tr) = hand(&rows);
    let mut c = carry();
    let got = pass_of(&mut c, &v, &mut tr, &rule(2, 0));
    assert_eq!(statuses(&got), [1, 1, 2, 1, 1, 2]);
    assert_eq!(c.acc.out.ntr, 4);
    // ln = 1: every second candidate is skipped
    let mut c = carry();
    let got = pass_of(&mut c, &v, &mut tr, &rule(1, 0));
    assert_eq!(statuses(&got), [1, 2, 1, 2, 1, 2]);
    // ln off, cd off: the plain pass
    let mut c = carry();
    assert_eq!(statuses(&pass_of(&mut c, &v, &mut tr, &rule(0, 0))), [1; 6]);
}

#[test]
fn a_plus_or_a_zero_ends_the_series() {
    let rows = [
        (0, 1, 10, false, -1.0),
        (20, 21, 30, false, 0.0),
        (40, 41, 50, false, -1.0),
        (60, 61, 70, false, -1.0),
        (80, 81, 90, false, 2.0),
        (100, 101, 110, false, -1.0),
        (120, 121, 130, false, -1.0),
        (140, 141, 150, false, -1.0),
    ];
    let (v, mut tr) = hand(&rows);
    // ln = 2: the zero ends the first series; after (-1, -1) the candidate at 80 is skipped and the count restarts; the plus is not a loss; -1, -1 → the candidate at 140 is skipped
    let mut c = carry();
    let got = pass_of(&mut c, &v, &mut tr, &rule(2, 0));
    assert_eq!(statuses(&got), [1, 1, 1, 1, 2, 1, 1, 2]);
    // ln = 3 never reaches three in a row
    let mut c = carry();
    let got = pass_of(&mut c, &v, &mut tr, &rule(3, 0));
    assert_eq!(statuses(&got), [1; 8]);
}

#[test]
fn a_trade_that_closes_after_the_signal_is_not_read_and_one_that_closes_at_it_is() {
    // the candidate's signal is 10, it enters at 11; the counted loss exits at 10 (read) / at 11 (not read: it closed after the signal, before the entry) / at 9 (read)
    for (ext0, want) in [(10, 2u8), (11, 1), (9, 2)] {
        let (v, mut tr) = hand(&[(0, 1, ext0, false, -1.0), (10, 11, 30, false, -1.0)]);
        let mut c = carry();
        let got = pass_of(&mut c, &v, &mut tr, &rule(1, 0));
        assert_eq!(statuses(&got), [1, want], "the first trade exits at {ext0}");
    }
    // the same for a stop and the cooldown (T = 5 ms is not a whole minute: `cd_ms` set by hand)
    for (ext0, want) in [(10, 4u8), (11, 1)] {
        let (v, mut tr) = hand(&[(0, 1, ext0, true, -1.0), (10, 11, 30, false, -1.0)]);
        let mut c = carry();
        let pc = PortC {
            cd_ms: 5,
            ..base_pc()
        };
        let got = pass_of(&mut c, &v, &mut tr, &pc);
        assert_eq!(statuses(&got), [1, want], "the stop exits at {ext0}");
    }
}

#[test]
fn the_cooldown_after_a_stop_runs_from_its_close_to_the_signal() {
    // a stop closes at 100; T = 1 minute = 60 000 ms. Signals 59 999 and 60 000 after the close
    let rows = [
        (0, 1, 100, true, -5.0),
        (100 + 59_999, 100 + 60_001, 100 + 70_000, false, -1.0),
        (100 + 60_000, 100 + 70_001, 100 + 80_000, false, -1.0),
    ];
    let (v, mut tr) = hand(&rows);
    let mut c = carry();
    let got = pass_of(&mut c, &v, &mut tr, &rule(0, 1));
    assert_eq!(statuses(&got), [1, 4, 1]);
    // a loss that is not a stop starts no cooldown
    let rows = [
        (0, 1, 100, false, -5.0),
        (200, 201, 300, false, -1.0),
        (300, 301, 400, false, -1.0),
    ];
    let (v, mut tr) = hand(&rows);
    let mut c = carry();
    let got = pass_of(&mut c, &v, &mut tr, &rule(0, 1));
    assert_eq!(statuses(&got), [1, 1, 1]);
    // the cooldown follows the LATEST stop: a stop at 100, a win right after the first cooldown (counted), a stop at 60 500 → cooldown to 120 500
    let rows = [
        (0, 1, 100, true, -5.0),
        (60_100, 60_101, 60_200, false, 3.0),
        (60_300, 60_301, 60_500, true, -5.0),
        (60_600, 60_601, 60_700, false, 1.0),
        (120_500, 120_501, 120_600, false, 1.0),
    ];
    let (v, mut tr) = hand(&rows);
    let mut c = carry();
    let got = pass_of(&mut c, &v, &mut tr, &rule(0, 1));
    assert_eq!(statuses(&got), [1, 1, 1, 4, 1]);
}

#[test]
fn a_skipped_candidate_takes_no_place() {
    // ln = 1: a loss closes at 10; the candidate at 20 would hold the place until 500 and is skipped; the candidate at 30 (entry 31 < 500) enters because the place is free
    let rows = [
        (0, 1, 10, false, -1.0),
        (20, 21, 500, false, 1.0),
        (30, 31, 40, false, 1.0),
    ];
    let (v, mut tr) = hand(&rows);
    let mut c = carry();
    let got = pass_of(&mut c, &v, &mut tr, &rule(1, 0));
    assert_eq!(statuses(&got), [1, 2, 1]);
    assert_eq!(
        c.fc.busy_until, 40,
        "the skipped candidate left the place as it was"
    );
    // a candidate whose place is taken is neither counted nor skipped by a rule: status 0 (the second candidate enters at 21 < 100, the loss at 100 is the one the third reads)
    let rows = [
        (0, 1, 100, false, -1.0),
        (20, 21, 500, false, 1.0),
        (120, 121, 130, false, 1.0),
    ];
    let (v, mut tr) = hand(&rows);
    let mut c = carry();
    let got = pass_of(&mut c, &v, &mut tr, &rule(1, 0));
    assert_eq!(statuses(&got), [1, 0, 2]);
}

#[test]
fn both_rules_read_the_same_candidate_and_the_series_is_used_up_whatever_the_cooldown_says() {
    // a stop at 10 (a loss): ln = 1 and cd = 1 min both hold at 20 → status 6; the series is used up, so at 70 000 (cooldown over) the next entry is counted, not skipped again
    let rows = [
        (0, 1, 10, true, -5.0),
        (20, 21, 30, false, 1.0),
        (70_000, 70_001, 70_010, false, 1.0),
    ];
    let (v, mut tr) = hand(&rows);
    let mut c = carry();
    let got = pass_of(&mut c, &v, &mut tr, &rule(1, 1));
    assert_eq!(statuses(&got), [1, 6, 1]);
}

#[test]
fn the_state_is_reset_with_the_variant_and_carried_over_its_windows() {
    let (v1, mut t1) = hand(&[(0, 1, 10, false, -1.0), (20, 21, 30, false, -1.0)]);
    // the second window of the same variant: its first candidate is later than every trade of the first
    let (v2, mut t2) = hand(&[
        (1000, 1001, 1010, false, 1.0),
        (1020, 1021, 1030, false, 1.0),
    ]);
    let pc = rule(2, 0);
    let mut c = carry();
    let a = pass_of(&mut c, &v1, &mut t1, &pc);
    let b = pass_of(&mut c, &v2, &mut t2, &pc);
    assert_eq!(statuses(&a), [1, 1]);
    assert_eq!(
        statuses(&b),
        [2, 1],
        "the losses of the first window are read in the second"
    );
    // the next variant starts with a fresh `Fc` and the same scratch: nothing of the old history is read
    c.fc = Fc {
        on: true,
        busy_until: i64::MIN,
    };
    c.acc = Acc::new(7);
    let d = pass_of(&mut c, &v2, &mut t2, &pc);
    assert_eq!(
        statuses(&d),
        [1, 1],
        "a variant that starts on the second window reads no history"
    );
}

/// A random list of candidates for `path_view`: signal times in a small range with ties, entries a few ms after the signal (the order of entries differs from the order of signals), exits a
/// little later (a trade that closes in the latency gap of the next one is common), a quarter stops, nets of both signs and zero.
fn random_list(seed: u64, n: usize) -> (View, Vec<Tr>) {
    let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut sigs: Vec<i64> = (0..n).map(|_| r.below(400) as i64).collect();
    sigs.sort_unstable();
    let v = path_view(&sigs);
    let trades = sigs
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            let ent = s + 1 + r.below(25) as i64;
            let ext = ent + r.below(40) as i64;
            let stop = r.below(4) == 0;
            let net = [-3.0, -1.0, 0.0, 2.0, 5.0][r.below(5) as usize];
            trd(i as u32, (ent, ext), stop, if stop { -4.0 } else { net })
        })
        .collect();
    (v, trades)
}

#[test]
fn the_fold_equals_a_scan_of_the_whole_history_on_random_lists() {
    let mut seen = [0u32; 8];
    for seed in 1..=400u64 {
        let (v, trades) = random_list(seed, 30 + (seed % 40) as usize);
        for (ln, cd_ms) in [
            (0, 0),
            (1, 0),
            (2, 0),
            (3, 0),
            (0, 1),
            (0, 8),
            (0, 60),
            (1, 8),
            (2, 30),
            (3, 3),
        ] {
            let pc = PortC {
                ln,
                cd_ms,
                ..base_pc()
            };
            let mut c = carry();
            let mut tr = trades.clone();
            let got = pass_of(&mut c, &v, &mut tr, &pc);
            let mut h = fresh_ref();
            let want = path_ref(&v, &trades, &pc, (&mut h.0, &mut h.1, &mut h.2));
            assert_eq!(got, want, "seed {seed} ln {ln} cd {cd_ms}");
            // the totals of the accumulator are those of the counted trades, in the order they were counted
            assert_eq!(c.acc.out.ntr as usize, h.0.len());
            let mut net = [0.0f64; NB];
            for t in &h.0 {
                net[usize::from(t.bucket)] += t.net / 5.0;
            }
            assert!(c
                .acc
                .out
                .net
                .iter()
                .zip(&net)
                .all(|(a, b)| a.to_bits() == b.to_bits()));
            for &(_, s) in &got {
                seen[usize::from(s)] += 1;
            }
        }
    }
    // the check is not empty: every status happens many times
    for s in [0usize, 1, 2, 4, 6] {
        assert!(seen[s] > 200, "status {s} seen {} times", seen[s]);
    }
}

#[test]
fn two_windows_of_one_variant_are_one_history() {
    for seed in 1..=120u64 {
        let (v1, t1) = random_list(seed, 40);
        let (v2, mut t2) = random_list(seed + 1000, 40);
        // the second window is later than the first: shift its signals and trades past the end of the first window's trades
        let shift = 10_000;
        let v2s = path_view(
            &v2.tb
                .sigs
                .iter()
                .map(|s| s.sig_ms + shift)
                .collect::<Vec<_>>(),
        );
        for t in &mut t2 {
            t.ent += shift;
            t.ext += shift;
        }
        for (ln, cd_ms) in [(1, 0), (2, 0), (0, 12), (2, 12)] {
            let pc = PortC {
                ln,
                cd_ms,
                ..base_pc()
            };
            let mut c = carry();
            let mut a = t1.clone();
            let mut b = t2.clone();
            let ga = pass_of(&mut c, &v1, &mut a, &pc);
            let gb = pass_of(&mut c, &v2s, &mut b, &pc);
            let mut h = fresh_ref();
            let wa = path_ref(&v1, &t1, &pc, (&mut h.0, &mut h.1, &mut h.2));
            let wb = path_ref(&v2s, &t2, &pc, (&mut h.0, &mut h.1, &mut h.2));
            assert_eq!((ga, gb), (wa, wb), "seed {seed} ln {ln} cd {cd_ms}");
        }
    }
}

// ─────────────────────────────────────────── (8) rules on past trades: the walk ───────────────────────────────────────────

/// The entries of the fixture's trades move by up to 900 ms after the signal (the plain fixture has one second for all): the order of entries is no longer the order of signals.
fn jitter_entries(run: &mut Run, seed: u64) {
    let mut r = Rng(seed | 1);
    for v in &mut run.views {
        for (i, l) in v.tb.lots.iter_mut().enumerate() {
            let sig = v.tb.sigs[i].sig_ms;
            l.entry_ms = sig + 1 + r.below(900) as i64;
        }
    }
}

/// The reference of a whole cell with a rule, from the plain trace of the book: the first-come pass with the rules of `path_ref`, months summed in the order the trades were counted. Also the
/// number of candidates a rule skipped.
fn rule_reference(run: &Run, trace: &[Vec<TraceRow>], pc: &PortC) -> (VarOut, u32) {
    let mut out = VarOut::default();
    let (mut acc, mut base, mut busy) = fresh_ref();
    let mut skipped = 0;
    for (wi, rows) in trace.iter().enumerate() {
        let v = &run.views[wi];
        let owned: Vec<&TraceRow> = rows
            .iter()
            .filter(|r| v.bucket[r.row as usize] != 255)
            .collect();
        let list: Vec<Tr> = owned
            .iter()
            .map(|r| Tr {
                ent: v.t0 + r.entry_ms,
                ext: v.t0 + r.out.exit_all,
                sym: r.sym,
                bucket: v.bucket[r.row as usize],
                stop: r.out.stop,
                net: r.out.net,
                row: r.row,
            })
            .collect();
        out.unres += owned.iter().filter(|r| r.out.unres).count() as u32;
        let st = path_ref(v, &list, pc, (&mut acc, &mut base, &mut busy));
        skipped += st.iter().filter(|x| x.1 >= 2).count() as u32;
    }
    for t in &acc {
        let pct = t.net / 5.0;
        out.net[usize::from(t.bucket)] += pct;
        let c = if t.stop {
            0
        } else if t.net > 0.0 {
            2
        } else {
            1
        };
        out.n[c] += 1;
        out.sum[c] += pct;
        out.ntr += 1;
    }
    (out, skipped)
}

#[test]
fn the_walk_of_a_cell_with_a_rule_equals_the_reference_on_the_books_own_lists() {
    let (mut acted, mut differ) = (0u32, 0u32);
    for seed in [3u64, 11, 29] {
        let mut run = run_of(&[seed, seed + 100], 400);
        jitter_entries(&mut run, seed + 5);
        for pc in cells() {
            let tr = trace_of(&mut run, &pc, true);
            let (plain_out, _) = plain(&mut run, &pc, true);
            for (ln, cd_min) in [
                (0, 0),
                (1, 0),
                (2, 0),
                (3, 0),
                (0, 30),
                (0, 240),
                (2, 60),
                (1, 15),
            ] {
                let c = PortC {
                    ln,
                    cd_ms: cd_min * MIN,
                    ..pc
                };
                let (want, skipped) = rule_reference(&run, &tr, &c);
                // a scratch of its own per walk (the plain way) and the evaluator's way: the margin recorded
                let mut sc = Scratch::new(&run.views);
                let got = walk_all::<false>(&mut sc, &mut run, (1, 0), &c, true);
                assert!(
                    same_out(&want, &got),
                    "seed {seed} ln {ln} cd {cd_min}: {want:?} vs {got:?}"
                );
                let mut sc = Scratch::new(&run.views);
                sc.mg = Margin::open();
                let got = walk_all::<true>(&mut sc, &mut run, (1, 0), &c, true);
                assert!(
                    same_out(&want, &got),
                    "recorded: seed {seed} ln {ln} cd {cd_min}"
                );
                acted += u32::from(skipped > 0);
                differ += u32::from(!same_out(&plain_out, &got));
            }
        }
    }
    assert!(acted > 40, "the rules act in the fixture: {acted}");
    assert!(differ > 40, "and change the result: {differ}");
}

#[test]
fn a_rule_that_is_off_is_the_plain_pass_in_a_run_that_has_rules() {
    let mut run = run_of(&[7, 8], 400);
    for pc in cells() {
        let (want, wmg) = plain(&mut run, &pc, true);
        // one scratch: a rule cell first (it puts the run on the kept lists), then the cell with the rules off
        let mut sc = Scratch::new(&run.views);
        assert!(!sc.wc_on);
        let _ = walk_all::<true>(&mut sc, &mut run, (1, 0), &PortC { ln: 2, ..pc }, true);
        assert!(
            sc.wc_on,
            "a rule on past trades puts the scratch on the kept lists"
        );
        sc.mg = Margin::open();
        let got = walk_all::<true>(&mut sc, &mut run, (1, 0), &pc, true);
        assert!(same_out(&want, &got));
        assert!(same_mg(&wmg, &sc.mg));
    }
}

#[test]
fn the_kept_list_serves_every_value_of_a_rule() {
    let mut run = run_of(&[51, 52, 53], 400);
    jitter_entries(&mut run, 9);
    let mut sc = Scratch::new(&run.views);
    let (mut walks, mut distinct) = (0u64, 0u64);
    for pc in cells() {
        distinct += 1;
        for (ln, cd_min) in [(1u32, 0i64), (2, 0), (0, 30), (2, 30), (0, 0), (1, 0)] {
            let c = PortC {
                ln,
                cd_ms: cd_min * MIN,
                ..pc
            };
            sc.mg = Margin::open();
            let got = walk_all::<true>(&mut sc, &mut run, (4, 0), &c, true);
            let gmg = sc.mg;
            walks += 1;
            let (want, wmg) = fresh(&mut run, &c, (4, 0), true);
            assert!(
                same_out(&want, &got),
                "ln {ln} cd {cd_min}: {want:?} vs {got:?}"
            );
            assert!(
                same_mg(&wmg, &gmg),
                "the region of keys differs at ln {ln} cd {cd_min}"
            );
        }
    }
    // one miss per cell and window (its first walk), a hit for every other value, the rule-less cell included once the run is on the kept lists
    let views = run.views.len() as u64;
    assert_eq!(sc.wc_miss, distinct * views);
    assert_eq!(sc.wc_hits, (walks - distinct) * views);
}

#[test]
fn the_box_search_walks_the_values_of_a_rule_in_a_row_and_the_boxes_are_those_of_their_cells() {
    let mut run = run_of(&[81, 82, 83], 450);
    jitter_entries(&mut run, 3);
    let text = "c = 0 5 10 20 40\nm = 1 2 3\nmm = 0 30\np = 1 2\nln = 0 1 2\ncd = 0 30 120\n";
    let g = grid(text);
    assert_eq!(g.axes.last().unwrap().key, PKey::Cd);
    let mut sc = Scratch::new(&run.views);
    let got = boxes(&g, &mut sc, &mut run, (1, 0), true);
    let g0 = grid("c = 0 5 10 20 40\nm = 1 2 3\nmm = 0 30\np = 1 2\n");
    let plain_boxes = {
        let mut bare = run_of(&[81, 82, 83], 450);
        jitter_entries(&mut bare, 3);
        let mut sc = Scratch::new(&bare.views);
        boxes(&g0, &mut sc, &mut bare, (1, 0), true)
    };
    let nb = plain_boxes.len() as u64;
    // a box a cell of the two rule axes, the others as without them
    assert_eq!(got.len() as u64, 9 * nb);
    let covered: u64 = got.iter().map(|(b, _)| b.count(g.n_axes())).sum();
    assert_eq!(covered, g.np_kept());
    assert!(sc.wc_hits > 0);
    // every box has the metrics of its corner cells walked on their own (no kept list)
    let mut sc1 = Scratch::new(&run.views);
    sc1.trace = Some(Vec::new());
    for (b, o) in &got {
        for cell in [b.lo, b.hi] {
            let pc = g.portc(&cell);
            if !g.valid(&pc) {
                continue;
            }
            let w = walk_all::<false>(&mut sc1, &mut run, (1, 0), &pc, true);
            assert!(same_out(&w, o), "box {b:?}: {w:?} vs {o:?}");
        }
    }
    // the boxes of `ln = 0, cd = 0` are the boxes of the grid without the axes, metric for metric
    let key = |o: &VarOut| {
        (
            o.ntr,
            o.n,
            o.unres,
            o.net.map(f64::to_bits),
            o.sum.map(f64::to_bits),
        )
    };
    let mut a: Vec<_> = got
        .iter()
        .filter(|(b, _)| !g.portc(&b.lo).path_on())
        .map(|(_, o)| key(o))
        .collect();
    let mut b: Vec<_> = plain_boxes.iter().map(|(_, o)| key(o)).collect();
    a.sort_by(|x, y| format!("{x:?}").cmp(&format!("{y:?}")));
    b.sort_by(|x, y| format!("{x:?}").cmp(&format!("{y:?}")));
    assert_eq!(a, b);
}

#[test]
fn the_buffers_of_a_rule_walk_do_not_grow_after_the_first_pass() {
    let mut run = run_of(&[71, 72], 500);
    jitter_entries(&mut run, 2);
    let mut sc = Scratch::new(&run.views);
    let pass = |sc: &mut Scratch, run: &mut Run, gen: u32| {
        for p in cells() {
            for (ln, cd) in [(0u32, 0i64), (1, 0), (2, 60), (0, 30)] {
                sc.mg = Margin::open();
                let c = PortC {
                    ln,
                    cd_ms: cd * MIN,
                    ..p
                };
                let _ = walk_all::<true>(sc, run, (gen, 0), &c, true);
            }
        }
    };
    pass(&mut sc, &mut run, 1);
    let before = (sc.path.hist.capacity(), sc.wc.len());
    pass(&mut sc, &mut run, 2);
    assert_eq!(before, (sc.path.hist.capacity(), sc.wc.len()));
    assert!(before.0 > 0);
}

// ─────────────────────────────────────────── (9) the spec side and the registry ───────────────────────────────────────────

#[test]
fn the_rule_axes_are_exact_and_come_last_whatever_the_spec_order() {
    let g = grid("cd = 0 30 60\nc = 0 5\nln = 0 2 3\nwt = one\n");
    let keys: Vec<PKey> = g.axes.iter().map(|a| a.key).collect();
    assert_eq!(keys, [PKey::C, PKey::Wt, PKey::Ln, PKey::Cd]);
    assert!(g.axes.iter().skip(2).all(|a| a.key.margin_axis().is_none()));
    assert_eq!(g.axes[2].vals, [0, 2, 3]);
    assert_eq!(
        g.axes[3].vals,
        [0, 30 * MIN, 60 * MIN],
        "minutes in a spec, ms in the key"
    );
    assert_eq!(g.np_all, 2 * 3 * 3);
    let mut cell = [0u16; crate::breakout::xgrid::pgrid::MAXAX];
    cell[0] = 1;
    cell[2] = 1;
    cell[3] = 2;
    let pc = g.portc(&cell);
    assert_eq!((pc.cool_ms, pc.ln, pc.cd_ms), (5 * MIN, 2, 60 * MIN));
    assert!(pc.path_on());
    assert!(!g
        .portc(&[0; crate::breakout::xgrid::pgrid::MAXAX])
        .path_on());
    // the id of the text: the spec order of the values
    assert!(g.describe(0).contains("ln=0") && g.describe(0).contains("cd=0"));
    // thirteen axes at once (every port key but `en`, which needs the entries of a batch)
    let g = grid(
        "c = 0 5\nm = 2\nmm = 60\ns_glob = 3\nw = 10\nww = 60\np = 1\nbusy = 0\nfu = 0\nreentry = 0\nwt = one\nln = 0 2\ncd = 0 5\n",
    );
    assert_eq!(g.n_axes(), 13);
    // refusals: twice, a value that is not a whole number, a value listed twice
    for bad in [
        "ln = 1\nln = 2\n",
        "cd = 1.5\n",
        "ln = -1\n",
        "cd = x\n",
        "ln = 2 2\n",
    ] {
        assert!(
            PGrid::new(&Params::base(), &parse_spec(bad).unwrap(), &[]).is_err(),
            "{bad}"
        );
    }
    // no rule axes: the grid is the grid of before
    let g = grid("c = 0 5\nm = 1 2\n");
    assert!(g.axes.iter().all(|a| !matches!(a.key, PKey::Ln | PKey::Cd)));
}

#[test]
fn the_rule_keys_are_not_engine_keys_and_the_cell_lines_carry_them() {
    for k in ["ln", "cd"] {
        assert!(
            Params::base().set(k, "1").is_err(),
            "`{k}` is an engine key now"
        );
        assert!(spec::PORT_KEYS.contains(&k));
    }
    assert_eq!(spec::path_value("ln", "3").unwrap(), 3);
    assert_eq!(spec::path_value("cd", "30").unwrap(), 30 * MIN);
    for bad in [
        ("ln", "-1"),
        ("ln", "1.5"),
        ("cd", "x"),
        ("cd", ""),
        ("zz", "1"),
    ] {
        assert!(spec::path_value(bad.0, bad.1).is_err(), "{bad:?}");
    }
    let text = "x1 c=5 ln=2\nx2 c=5\nx3 cd=45 ln=1 wt=one\nx4 c=0 cd=0\n";
    let src = Source::from_lines(&Params::base(), text, -1, 0, &[], &[]).unwrap();
    assert_eq!(src.path_rules_used(), ["ln", "cd"]);
    let Source::List { ports, names, .. } = src else {
        panic!("a list");
    };
    assert_eq!(names, ["x1", "x2", "x3", "x4"]);
    assert_eq!(ports.iter().map(|p| p.ln).collect::<Vec<_>>(), [2, 0, 1, 0]);
    assert_eq!(
        ports.iter().map(|p| p.cd_ms).collect::<Vec<_>>(),
        [0, 0, 45 * MIN, 0]
    );
    assert_eq!(ports[0].cool_ms, 5 * MIN);
    let src = Source::from_lines(&Params::base(), "x c=5\n", -1, 0, &[], &[]).unwrap();
    assert!(src.path_rules_used().is_empty());
    assert!(Source::from_lines(&Params::base(), "x ln=1.5\n", -1, 0, &[], &[]).is_err());
    // the grid of a spec: a rule axis of the value 0 alone uses nothing
    let spec_of = |t: &str| {
        Source::from_spec(&Params::base(), parse_spec(t).unwrap(), -1, 0, &[], &[]).unwrap()
    };
    assert!(spec_of("c = 0 5\nln = 0\n").path_rules_used().is_empty());
    assert_eq!(spec_of("c = 0 5\nln = 0 2\n").path_rules_used(), ["ln"]);
    assert_eq!(spec_of("cd = 30\nln = 2\n").path_rules_used(), ["ln", "cd"]);
}

#[test]
fn the_registry_names_the_rules_with_the_class_of_a_column_known_at_the_signal() {
    assert_eq!(plug::PATH_RULES.len(), 2);
    for r in &plug::PATH_RULES {
        assert_eq!(
            r.known_at,
            KnownAt::Signal,
            "{}: a rule may read only what ended by the signal",
            r.key
        );
        assert!(spec::PORT_KEYS.contains(&r.key));
        assert!(r.name.starts_with("path:") && r.name.ends_with(r.key));
    }
    let src = Source::from_lines(&Params::base(), "x ln=2\ny cd=5\n", -1, 0, &[], &[]).unwrap();
    assert_eq!(plug::used_path_rules(&src), ["path:ln", "path:cd"]);
    let infos = plug::path_infos();
    assert!(infos
        .iter()
        .all(|i| i.family == "path" && !i.checked && !i.imported));
    let used = plug::used_path_rules(&src);
    let l = plug::ledger_line("s", "t", "e", 1, 2, 3, 4, 5, None, &used, &infos, 0);
    assert_eq!(l["columns_used_by_family"]["path"], 2);
    // never compared with the engine (it has no such key): named as such in the trial counter
    assert_eq!(l["unchecked_columns_used"], 2);
}

#[test]
fn a_run_with_a_rule_needs_the_first_come_pass_and_no_parity_trace() {
    use crate::breakout::xgrid::check_path_run;
    assert!(check_path_run(&[], false, true).is_ok(), "no rule: any run");
    assert!(check_path_run(&["ln"], true, false).is_ok());
    for (fc, parity) in [(false, false), (true, true), (false, true)] {
        let e = check_path_run(&["ln", "cd"], fc, parity).unwrap_err();
        assert!(format!("{e}").contains("--fc"), "{e}");
    }
}
