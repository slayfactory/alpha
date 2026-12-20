//! Tests of the retune driver: the axes and the cells, the account book against `wickwalk::calmonth::span_row`, the driver's cell runner against `run::run_phase_ext`, the block / event helpers.

use super::axes::{
    control_cells, control_levels, profile_cells, stage1_cells, Axes, B0, E1, E2, E4, N_AXES,
};
use super::book::{
    block_levels, block_of, block_peaks, block_row, pack_ev, Block, BlockIn, LotAgg, PosRec, DAY_MS,
};
use super::driver::{
    account, overlap_flags, parse_blocks, phase_base, plan_cells, run_cell, CoinCp, GroupArrays,
};
use crate::wickentry::engine::{Fill, Ledger, WalkMemo};
use crate::wickentry::filter::filter_from_y_fp;
use crate::wickentry::io::{CoinCtx, Win};
use crate::wickentry::run::{parse_base, run_phase_ext, Config, Prof, TapeWin, LAT, T0_MS};
use crate::wickentry::NH;
use crate::wickwalk::calmonth::{span_row, Lot, Pos, Span};
use std::cell::OnceCell;

fn axes() -> Axes {
    Axes::read(std::path::Path::new("kb/task/TK-1125/retune/axes.tsv")).unwrap()
}

fn lcg(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *s >> 33
}

// ---------------------------------------------------------------- axes and cells

#[test]
fn the_axes_file_has_20_axes_and_101_levels() {
    let ax = axes();
    assert_eq!((ax.n_entry, ax.n_filter), (512, 32));
    assert_eq!((ax.seed_entry, ax.seed_filter), (1125001, 1125002));
    assert_eq!(ax.values.iter().map(Vec::len).sum::<usize>(), 101);
    assert_eq!(ax.values.len(), N_AXES);
}

#[test]
fn stage1_is_512_by_32_cells_that_parse_and_carry_np() {
    let ax = axes();
    let cells = stage1_cells(&ax).unwrap();
    assert_eq!(cells.len(), 16_384);
    let ids: std::collections::HashSet<u32> = cells.iter().map(|c| c.id).collect();
    assert_eq!(ids.len(), 16_384);
    let n_r3 = cells.iter().filter(|c| c.base.starts_with("r3:")).count();
    assert_eq!(n_r3, 256 * 32, "the first axis is balanced over 512 points");
    for c in cells.iter().step_by(37) {
        let b = parse_base(&c.base).unwrap();
        assert!(b.extras().np, "{}", c.base);
        let r3 = c.base.starts_with("r3:");
        assert_eq!(c.lv[E1] == -1, r3, "E1 is inert exactly on R3");
        assert_eq!(c.lv[E2] == -1, r3);
        assert_eq!(c.lv[E4] == -1, r3);
        // ln is clipped so that lk + ln <= 12 (the parser refuses otherwise)
        let ex = b.extras();
        assert!(ex.lk + ex.ln <= 12);
    }
    // every level of every axis is used by stage 1 (the design covers the lists)
    for a in 0..N_AXES {
        let used: std::collections::HashSet<i32> =
            cells.iter().map(|c| c.lv[a]).filter(|l| *l >= 0).collect();
        assert_eq!(used.len(), ax.n_levels(a), "axis {a}");
    }
}

#[test]
fn the_controls_are_the_stored_bases_with_np() {
    let ax = axes();
    let cs = control_cells(&ax).unwrap();
    assert_eq!(cs.len(), 3);
    assert_eq!(
        parse_base(&cs[0].base).unwrap(),
        parse_base("r3:0.33:0:1:0;np=1").unwrap()
    );
    assert_eq!(
        parse_base(&cs[1].base).unwrap(),
        parse_base("r2:10:p15:a0.33@1;np=1").unwrap()
    );
    assert_eq!(
        parse_base(&cs[2].base).unwrap(),
        parse_base("r2:60:2:a0.33@0;np=1").unwrap()
    );
    assert_eq!(cs[1].lv[E2], -2, "the live R2 floor is p15, off the grid");
}

#[test]
fn profiles_hold_one_axis_at_a_time() {
    let ax = axes();
    for (name, want) in [("ctrl-r2best", 82usize), ("ctrl-r2", 83), ("ctrl-r3", 64)] {
        let lv = control_levels(&ax, name).unwrap();
        let rows = profile_cells(&ax, &lv, name, 100).unwrap();
        assert_eq!(rows.len(), want, "{name}");
        let bases: std::collections::HashSet<&str> = rows.iter().map(|r| r.base.as_str()).collect();
        assert_eq!(bases.len(), rows.len(), "{name}: no duplicate cell");
        let centre = &rows[0];
        // every other cell differs from the centre in exactly one axis
        for r in &rows[1..] {
            let diff = (0..N_AXES).filter(|&a| r.lv[a] != centre.lv[a]).count();
            assert!(
                (1..=4).contains(&diff),
                "{name}: {} axes differ (B0 flips unhide E1 / E2 / E4)",
                diff
            );
        }
        assert!(rows.iter().all(|r| r.lv[B0] >= 0));
    }
}

#[test]
fn blocks_parse_and_find_their_instant() {
    let b = parse_blocks(
        "2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18",
    )
    .unwrap();
    assert_eq!(
        b.iter().map(|x| x.days()).collect::<Vec<_>>(),
        vec![31, 30, 18]
    );
    assert_eq!(block_of(&b, b[1].t_lo()), Some(1));
    assert_eq!(block_of(&b, b[1].t_lo() - 1), Some(0));
    assert_eq!(block_of(&b, b[2].t_hi()), None);
    assert_eq!(block_of(&b, b[0].t_lo() - 1), None);
    assert!(parse_blocks("a:2026-10-05:2026-10-06,b:2026-10-01:2026-10-02").is_err());
}

// ---------------------------------------------------------------- the account book

fn syms() -> Vec<String> {
    vec!["AAAUSDT".into(), "BBBUSDT".into(), "CCCUSDT".into()]
}

/// The book's row for random positions and lots equals `span_row` of the calendar table, column by column.
#[test]
fn block_row_equals_span_row_on_random_books() {
    let sy = syms();
    for seed in 1..40u64 {
        let mut s = seed;
        let blk = Block {
            key: "m".into(),
            lo: 20_700,
            hi: 20_731,
        };
        let (t_lo, t_hi) = (blk.t_lo(), blk.t_hi());
        let n_pos = usize::try_from(lcg(&mut s) % 300).unwrap();
        let mut pos: Vec<PosRec> = Vec::new();
        let mut cpos: Vec<Pos> = Vec::new();
        for _ in 0..n_pos {
            // a few positions before and after the block, ties at the second
            let t = t_lo - 3 * 3_600_000
                + i64::try_from(lcg(&mut s) % u64::try_from(t_hi - t_lo + 6 * 3_600_000).unwrap())
                    .unwrap();
            let t = if lcg(&mut s).is_multiple_of(5) {
                t.div_euclid(1000) * 1000
            } else {
                t
            };
            let coin = u16::try_from(lcg(&mut s) % 3).unwrap();
            let usd = (f64::from(i32::try_from(lcg(&mut s) % 4001).unwrap()) - 1900.0) / 100.0;
            pos.push(PosRec {
                t_close: t,
                usd,
                coin,
            });
            cpos.push(Pos {
                sym: sy[usize::from(coin)].clone(),
                t_close: t,
                usd,
            });
        }
        let mut lots: Vec<Lot> = Vec::new();
        let mut ev: Vec<u64> = Vec::new();
        let mut per_coin: Vec<Vec<u64>> = vec![Vec::new(); 3];
        for _ in 0..usize::try_from(lcg(&mut s) % 900).unwrap() {
            let t_in = t_lo - 2 * 3_600_000
                + i64::try_from(lcg(&mut s) % u64::try_from(t_hi - t_lo + 4 * 3_600_000).unwrap())
                    .unwrap();
            let t_out = t_in + i64::try_from(lcg(&mut s) % 7_200_000).unwrap();
            let coin = usize::try_from(lcg(&mut s) % 3).unwrap();
            lots.push(Lot {
                sym: sy[coin].clone(),
                t_in,
                t_out,
                size: 500.0,
            });
            if t_out > t_in {
                for e in [pack_ev(t_in, true), pack_ev(t_out, false)] {
                    ev.push(e);
                    per_coin[coin].push(e);
                }
            }
        }
        let sp = Span {
            key: "m".into(),
            name: "m".into(),
            lo: blk.lo,
            hi: blk.hi,
        };
        let want = span_row(&sp, &cpos, &lots, Some(10_000.0));
        pos.sort_by_key(|p| (p.t_close, p.coin));
        ev.sort_unstable();
        // the best coin's peak: the highest, the lowest id among equals
        let mut best = (0i64, 0u16);
        for (c, e) in per_coin.iter_mut().enumerate() {
            e.sort_unstable();
            let pk = block_peaks(e, std::slice::from_ref(&blk))[0];
            if pk > best.0 {
                best = (pk, u16::try_from(c).unwrap());
            }
        }
        let agg = LotAgg::default();
        let got = block_row(&BlockIn {
            blk: &blk,
            pos: &pos,
            ev: &ev,
            agg: &agg,
            max_lots: best,
            syms: &sy,
            d0: 10_000.0,
        });
        assert_eq!(got.n_pos, want.positions, "seed {seed}");
        assert_eq!(got.coins, want.coins, "seed {seed}");
        assert!((got.net - want.usd).abs() < 1e-6, "seed {seed}: net");
        assert!((got.dd - want.dd_usd).abs() < 1e-6, "seed {seed}: dd");
        assert!((got.wr - want.wr).abs() < 1e-9, "seed {seed}: wr");
        assert_eq!(got.loss_run, want.loss_run, "seed {seed}");
        assert_eq!(
            (got.perehai, got.perehai_open),
            (want.perehai, want.perehai_open),
            "seed {seed}"
        );
        assert_eq!((got.n_win, got.n_loss), (want.n_win, want.n_loss));
        assert!(
            (got.usd_win - want.usd_win).abs() < 1e-6
                && (got.usd_loss - want.usd_loss).abs() < 1e-6
        );
        assert!(
            (got.no_best - want.no_best).abs() < 1e-6,
            "seed {seed}: no_best"
        );
        assert!(
            (got.no_top3 - want.no_top3).abs() < 1e-6,
            "seed {seed}: no_top3"
        );
        assert_eq!(got.best_coin, want.best_coin, "seed {seed}");
        if want.sharpe.is_nan() {
            assert!(got.sharpe.is_nan());
        } else {
            assert!(
                (got.sharpe - want.sharpe).abs() < 1e-9,
                "seed {seed}: sharpe"
            );
        }
        if want.rr.is_nan() {
            assert!(got.rr.is_nan());
        } else {
            assert!((got.rr - want.rr).abs() < 1e-9);
        }
        assert!(
            (got.peak_open - want.peak).abs() < 1e-6,
            "seed {seed}: peak {} {}",
            got.peak_open,
            want.peak
        );
        assert_eq!(
            f64::from(i32::try_from(got.max_lots).unwrap()),
            want.max_lots,
            "seed {seed}: max lots"
        );
        assert_eq!(
            got.max_lots_coin, want.max_lots_sym,
            "seed {seed}: the coin of the most lots"
        );
        assert!((got.daily.iter().sum::<f64>() - got.net).abs() < 1e-6);
        assert!((got.best - want.best).abs() < 1e-9 && (got.worst - want.worst).abs() < 1e-9);
    }
}

#[test]
fn levels_of_a_hand_made_stream() {
    // lot A 0..100 ms, lot B 50..150, in a block that starts at 0 and ends at 200: levels 1 (0-50), 2 (50-100), 1 (100-150), 0 (150-200)
    let mut ev = vec![
        pack_ev(0, true),
        pack_ev(100, false),
        pack_ev(50, true),
        pack_ev(150, false),
    ];
    ev.sort_unstable();
    let lv = block_levels(&ev, 0, 200);
    assert_eq!(lv.peak, 2);
    assert!((lv.area - (50.0 + 100.0 + 50.0)).abs() < 1e-9);
    assert_eq!(lv.inmkt_ms, 150);
    assert_eq!(
        lv.p99, 2,
        "level 2 lasts 25 % of the time, so the 99th percentile of the time reaches it"
    );
    // exits before entries at one ms: a lot closing at 10 and one opening at 10 are never open together
    let mut e2 = vec![
        pack_ev(0, true),
        pack_ev(10, false),
        pack_ev(10, true),
        pack_ev(20, false),
    ];
    e2.sort_unstable();
    assert_eq!(block_levels(&e2, 0, 30).peak, 1);
}

// ---------------------------------------------------------------- the driver's cell runner against run_phase_ext

const T0: i64 = 1_790_000_000_000;
const N: usize = 150_000;
const DFL: f64 = 3.0;
const WIN1: (i64, i64) = (T0 + 3 * 3_600_000, T0 + 4 * 3_600_000);
const WIN2: (i64, i64) = (T0 + 4 * 3_600_000, T0 + 5 * 3_600_000 + 1_800_000);

/// The integer tape generator of the golden test (`wick_entry_golden.synth_tape`).
fn synth_tape() -> (Vec<i64>, Vec<f64>) {
    let mut s: u64 = 11;
    let (mut t, mut p) = (Vec::with_capacity(N), Vec::with_capacity(N));
    let (mut tt, mut pp) = (T0, 10_000i64);
    for k in 0..N {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let dt = 50 + i64::try_from((s >> 33) % 300).unwrap();
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let st = i64::try_from((s >> 33) % 5).unwrap() - 2;
        tt += dt;
        pp += st;
        let (m, j) = (k / 2500, k % 2500);
        let mut bump = 0i64;
        if (100..140).contains(&j) {
            let u = i64::try_from(j - 100).unwrap();
            let mag = if u < 15 {
                4 * u
            } else {
                (56 - 3 * (u - 15)).max(0)
            };
            bump = if m % 2 == 0 { -mag } else { mag };
        }
        t.push(tt);
        p.push(f64::from(i32::try_from(pp + bump).unwrap()) / 100.0);
    }
    (t, p)
}

fn ctx_of(tk: Vec<i64>, rank: Vec<i16>, wins: Vec<Win>) -> CoinCtx {
    CoinCtx {
        coin: 1,
        sym: "TESTUSDT".into(),
        wins,
        tk,
        rank,
        natr: Vec::new(),
    }
}

fn fill_bits(f: &Fill) -> Vec<u64> {
    vec![
        u64::try_from(f.rung).unwrap(),
        f.sd.to_bits(),
        u64::try_from(f.ie).unwrap(),
        u64::try_from(f.t_in).unwrap(),
        f.p_in.to_bits(),
        f.level.to_bits(),
        f.centre.to_bits(),
        f.sigma.to_bits(),
        f.unit.to_bits(),
        f.target.to_bits(),
        u64::try_from(f.sec).unwrap(),
        u64::try_from(f.kx).unwrap(),
        u64::try_from(f.t_out).unwrap(),
        f.p_out.to_bits(),
        u64::from(f.how),
        f.net.to_bits(),
        f.mfe.to_bits(),
        f.mae.to_bits(),
        u64::from(f.nth),
        f.share.to_bits(),
        u64::from(f.nsame),
    ]
}

/// The retune driver's per-cell path gives, fill by fill and bit by bit, the fills of `run_phase_ext` for the same bases (np = 1), over two windows in a row with the ledger carried across, two phases.
#[test]
fn driver_fills_equal_run_phase_ext() {
    let (t, p) = synth_tape();
    let tk = vec![T0 + 3_600_000];
    let mut rank = vec![5i16; NH];
    let h_off = (T0 + 4 * 3_600_000 + 20 * 60_000 - T0_MS) / 3_600_000;
    rank[usize::try_from(h_off).unwrap()] = 25;
    let wins: Vec<Win> = [WIN1, WIN2]
        .iter()
        .map(|&(d, wend)| Win {
            coin: 1,
            d,
            wend,
            src: 0,
            dfl: DFL,
        })
        .collect();
    let ctx = ctx_of(tk.clone(), rank.clone(), wins.clone());
    let specs = [
        "r3:0.33:0:1:0;np=1",
        "r2:10:p15:a0.33@1;np=1",
        "r2:60:2:a0.33@0;np=1",
        "r2:10:p15:a0.33@1;np=1;kg=0.025;cl=2.5;nw=600;sf=0.0004",
        "r2:20:1:a0.2@2:2:1:1:720:1;np=1;taux=40;topn=12;rg=1.25;dmax=10;ls=0.75;lk=1;ln=8",
        "r3:0.4:3:1:1:1440:2;np=1;taux=80;topn=30;rg=2;dmax=6;ls=1.5;lk=2;ln=10;kg=0.14",
        "r2:10:none:a0@0:1:1:0:1440:1;np=1;rg=1",
        "r2:30:0.5:a0.33@1;np=1;kg=0.07;taux=14.285714285714286",
    ];
    let cells: Vec<(u32, String, _)> = specs
        .iter()
        .enumerate()
        .map(|(i, s)| {
            (
                u32::try_from(i).unwrap(),
                (*s).to_string(),
                parse_base(s).unwrap(),
            )
        })
        .collect();
    let plan = plan_cells(&cells).unwrap();
    let mut total_fills = 0usize;
    for phase in [0i64, 500] {
        // the reference: one call per base (the caller of run_phase_ext groups by the shared axes)
        let cfgs: Vec<Config> = cells
            .iter()
            .map(|(_, _, b)| Config {
                base: b.clone(),
                phase,
                lat: LAT,
            })
            .collect();
        let mut ref_leds: Vec<Ledger> = cfgs.iter().map(|_| Ledger::new()).collect();
        let mut my_leds: Vec<Ledger> = cfgs.iter().map(|_| Ledger::lazy()).collect();
        for w in &wins {
            let i0 = t.partition_point(|&x| x < w.d);
            let i1 = t.partition_point(|&x| x <= w.wend);
            let tw = TapeWin {
                t: t.clone(),
                p: p.clone(),
                i0,
                i1,
                tick: 0.01,
            };
            let pb = phase_base(&tw, w.d, w.wend, phase, &plan).unwrap();
            for (ci, cell) in plan.cells.iter().enumerate() {
                let res = run_phase_ext(
                    &tw,
                    w.d,
                    w.wend,
                    w.dfl,
                    &tk,
                    &rank,
                    phase,
                    &cfgs,
                    &[ci],
                    &mut ref_leds,
                    &mut Prof::default(),
                    false,
                );
                let want = &res[0].1;
                let g = plan.groups.iter().find(|g| g.cells.contains(&ci)).unwrap();
                let (_, c, sg) = filter_from_y_fp(pb.y.clone(), pb.first, &g.fp);
                let ga = GroupArrays {
                    c,
                    sg,
                    k2: (0..g.n_taux).map(|_| OnceCell::new()).collect(),
                    pct: (0..g.n_pct).map(|_| OnceCell::new()).collect(),
                };
                let mut memo = WalkMemo::new();
                let mut out = Vec::new();
                let status = run_cell(
                    &plan,
                    cell,
                    &tw,
                    &ctx,
                    w.dfl,
                    &pb,
                    &ga,
                    &mut my_leds[ci],
                    &mut memo,
                    &mut out,
                );
                assert_eq!(
                    status, want.status,
                    "cell {ci} {} phase {phase}: status",
                    specs[ci]
                );
                assert_eq!(
                    out.len(),
                    want.fills.len(),
                    "cell {ci} {}: fills",
                    specs[ci]
                );
                for (a, b) in out.iter().zip(&want.fills) {
                    assert_eq!(fill_bits(a), fill_bits(b), "cell {ci} {}", specs[ci]);
                }
                total_fills += out.len();
            }
        }
    }
    assert!(
        total_fills > 50,
        "the test has fills to compare ({total_fills})"
    );
}

// ---------------------------------------------------------------- positions and lots

#[test]
fn account_conserves_money_and_counts() {
    let (t, p) = synth_tape();
    let tk = vec![T0 + 3_600_000];
    let mut rank = vec![5i16; NH];
    let h_off = (T0 + 4 * 3_600_000 + 20 * 60_000 - T0_MS) / 3_600_000;
    rank[usize::try_from(h_off).unwrap()] = 25;
    let w = Win {
        coin: 1,
        d: WIN2.0,
        wend: WIN2.1,
        src: 0,
        dfl: DFL,
    };
    let ctx = ctx_of(tk, rank, vec![w.clone()]);
    let cells = vec![(
        0u32,
        String::new(),
        parse_base("r2:10:p15:a0.2@1;np=1;topn=30;ls=0.5;taux=40").unwrap(),
    )];
    let plan = plan_cells(&cells).unwrap();
    let i0 = t.partition_point(|&x| x < w.d);
    let i1 = t.partition_point(|&x| x <= w.wend);
    let tw = TapeWin {
        t,
        p,
        i0,
        i1,
        tick: 0.01,
    };
    let pb = phase_base(&tw, w.d, w.wend, 0, &plan).unwrap();
    let g = &plan.groups[0];
    let (_, c, sg) = filter_from_y_fp(pb.y.clone(), pb.first, &g.fp);
    let ga = GroupArrays {
        c,
        sg,
        k2: (0..g.n_taux).map(|_| OnceCell::new()).collect(),
        pct: (0..g.n_pct).map(|_| OnceCell::new()).collect(),
    };
    let mut out = Vec::new();
    let mut led = Ledger::lazy();
    assert_eq!(
        run_cell(
            &plan,
            &plan.cells[0],
            &tw,
            &ctx,
            w.dfl,
            &pb,
            &ga,
            &mut led,
            &mut WalkMemo::new(),
            &mut out
        ),
        0
    );
    assert!(out.len() > 5, "{} fills", out.len());
    let blocks = vec![Block {
        key: "all".into(),
        lo: (T0 / DAY_MS) - 1,
        hi: (T0 / DAY_MS) + 3,
    }];
    let mut cp = CoinCp::default();
    cp.agg = vec![LotAgg::default(); 1];
    account(
        &mut cp,
        &out,
        &w,
        0,
        true,
        i64::MAX,
        &blocks,
        &mut Vec::new(),
    );
    let money: f64 = out.iter().map(|f| f.net * 500.0 * 1e-4).sum();
    let pos_money: f64 = cp.pos.iter().map(|q| q.usd).sum();
    assert!(
        (money - pos_money).abs() < 1e-9,
        "positions hold the money of the fills"
    );
    assert!((cp.agg[0].sum_net - money).abs() < 1e-9);
    assert_eq!(cp.agg[0].n, out.len() as u64);
    assert_eq!(
        cp.agg[0].n_ov,
        out.len() as u64,
        "every fill of an overlapped window is flagged"
    );
    assert!(!cp.pos.is_empty() && cp.pos.len() <= out.len());
    assert_eq!(
        cp.agg[0].n_net,
        out.iter().filter(|f| f.how == 21).count() as u64
    );
    // a cut at the first entry's print drops that fill and everything after
    let mut cp2 = CoinCp::default();
    cp2.agg = vec![LotAgg::default(); 1];
    account(
        &mut cp2,
        &out,
        &w,
        0,
        false,
        out[out.len() / 2].t_in,
        &blocks,
        &mut Vec::new(),
    );
    assert!(cp2.agg[0].n < cp.agg[0].n);
    // the entry fingerprint does not depend on the exit side, the book fingerprint does
    assert_ne!(cp.agg[0].fp_in, 0);
    assert_ne!(cp.agg[0].fp_in, cp.agg[0].fp_all);
}

#[test]
fn overlapping_windows_are_flagged_on_both_sides() {
    let w = |d: i64, wend: i64| Win {
        coin: 1,
        d,
        wend,
        src: 0,
        dfl: 1.0,
    };
    let wins = vec![
        w(0, 100),
        w(50, 150),
        w(300, 400),
        w(500, 600),
        w(550, 700),
        w(560, 570),
    ];
    assert_eq!(
        overlap_flags(&wins),
        vec![true, true, false, true, true, true]
    );
}
