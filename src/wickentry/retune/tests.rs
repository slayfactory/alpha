//! Tests of the retune driver: the axes and the cells, the account book against `wickwalk::calmonth::span_row`, the driver's cell runner against `run::run_phase_ext`, the block / event helpers.

use super::axes::{
    control_cells, control_levels, profile_cells, stage1_cells, Axes, Centre, B0, E1, E2, E4,
    N_AXES,
};
use super::axes::{read_centre, write_cells, E11, E12, E3, E6, E7, E8, E9, K1, K2};
use super::book::{
    block_levels, block_of, block_peaks, block_row, coin3, coin3_line, header_line, pack_ev,
    row_line, Block, BlockIn, LotAgg, PosRec, COLUMNS, DAY_MS,
};
use super::driver::{
    account, overlap_flags, parse_blocks, phase_base, plan_cells, run_cell, run_coin_job, CoinCp,
    GroupArrays, JobCtx, NatIn, PosNat,
};
use super::stages::{
    edge_cells, fine_levels, joint_cells, neigh_cells, parse_collapse, parse_levels, region_cells,
    ring_cells, subset_file,
};
use super::{generate, GenArgs};
use crate::wickentry::drops::{Drops, DROP_COLUMNS};
use crate::wickentry::engine::{Fill, Ledger, WalkMemo};
use crate::wickentry::filter::{filter_from_y_fp, STEP};
use crate::wickentry::io::{CoinCtx, Win};
use crate::wickentry::run::{
    arm_of, natr_at, parse_base, run_phase_ext, Config, Prof, TapeWin, LAT, T0_MS, WARM,
};
use crate::wickentry::NH;
use crate::wickwalk::calmonth::{span_row, Lot, Pos, Span};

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
        let rows = profile_cells(&ax, &Centre::on_grid(lv), name, 100).unwrap();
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
        natr24: Vec::new(),
        ticks: None,
        ban: None,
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
    let mut tot = Drops::default();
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
                mm: Default::default(),
                fill: None,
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
                let ga = GroupArrays::new(c, sg, g);
                let mut memo = WalkMemo::new();
                let mut out = Vec::new();
                let mut dr = Drops::default();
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
                    &mut dr,
                    &mut -1i64,
                );
                assert_eq!(
                    status, want.status,
                    "cell {ci} {} phase {phase}: status",
                    specs[ci]
                );
                // the counters of the call: one call, the status in its own counter, the seconds and the attempts close
                assert_eq!(dr.calls, 1);
                assert_eq!(dr.st6, u64::from(status == 6));
                assert_eq!(
                    dr.st5_sel + dr.st5_rg + dr.st5_sh,
                    u64::from(status == 5),
                    "cell {ci}: {dr:?}"
                );
                assert_eq!(dr.sel_s, dr.rg_s + dr.sh_s + dr.arm_s, "cell {ci}: {dr:?}");
                // the same funnel over the seconds that hold a print, a part of each line above
                assert_eq!(
                    dr.sel_pr,
                    dr.rg_pr + dr.sh_pr + dr.arm_pr,
                    "cell {ci}: {dr:?}"
                );
                assert!(
                    dr.sel_pr <= dr.sel_s
                        && dr.rg_pr <= dr.rg_s
                        && dr.sh_pr <= dr.sh_s
                        && dr.arm_pr <= dr.arm_s,
                    "cell {ci}: {dr:?}"
                );
                assert_eq!(dr.acc, out.len() as u64);
                assert_eq!(
                    dr.att,
                    dr.rej_target + dr.rej_gate + dr.rej_price + dr.rej_cap + dr.noexit + dr.acc,
                    "cell {ci}: {dr:?}"
                );
                if specs[ci].starts_with("r2") {
                    assert_eq!(dr.rej_gate, 0, "an R2 cell has no gate at the fill (F4)");
                } else {
                    assert_eq!(dr.sh_s, 0, "an R3 cell has no share mask on the seconds");
                }
                if status == 0 {
                    assert!(dr.arm_s > 0);
                } else {
                    assert_eq!(dr.att + dr.acc, 0);
                }
                tot.add(&dr);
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
    // the test reaches the counters: refusals at the seconds and at the fills
    assert!(
        tot.rg_s > 0 && tot.rs_floor > 0 && tot.rs_far > 0 && tot.att > 50 && tot.acc > 50,
        "{tot:?}"
    );
    assert!(tot.sel_pr > 0 && tot.rg_pr > 0 && tot.arm_pr > 0, "{tot:?}");
}

/// TK-1125 liquidity ban (В-352): the key `cb` is off by default and a cell without it (or with `cb=0`) is the stored cell bit for bit, whatever the coin's ban codes are; a cell with `cb` = 1 / 2 / 3 on a coin-day that is
/// not banned under ITS rule gives the same fills and the same counters; in a banned block (or a coin without a table row) not one second is armed, so no fill and `sel_s` = 0.
#[test]
fn coinban_off_is_bit_equal_and_a_banned_block_arms_nothing() {
    use crate::wickentry::coinban::BanCodes;
    // the bit of rule k in the code of an hour: 1 P, 2 S1, 3 S2
    const BIT_P: u32 = 1;
    const BIT_S1: u32 = 2;
    const BIT_S2: u32 = 4;
    use crate::wickentry::run::base_name;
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
    let base = "r2:10:p15:a0.33@1;np=1";
    // `cb=0` is the stored base: it parses to the plain base and prints back without the key
    assert_eq!(
        parse_base(&format!("{base};cb=0")).unwrap(),
        parse_base(base).unwrap()
    );
    assert!(!base_name(&parse_base(&format!("{base};cb=0")).unwrap()).contains("cb="));
    assert!(base_name(&parse_base(&format!("{base};cb=2")).unwrap()).ends_with(";cb=2"));
    assert!(parse_base(&format!("{base};cb=33")).is_err());
    let specs = [
        base.to_string(),
        format!("{base};cb=1"),
        format!("{base};cb=2"),
        format!("{base};cb=3"),
    ];
    let cells: Vec<(u32, String, _)> = specs
        .iter()
        .enumerate()
        .map(|(i, s)| (u32::try_from(i).unwrap(), s.clone(), parse_base(s).unwrap()))
        .collect();
    let plan = plan_cells(&cells).unwrap();
    // one arming per ArmKey: the ban rule is part of the key
    assert_eq!(plan.groups.iter().map(|g| g.n_arm).sum::<usize>(), 4);
    let (d_lo, d_hi) = (WIN1.0.div_euclid(DAY_MS) - 2, WIN2.1.div_euclid(DAY_MS) + 2);
    let n_days = usize::try_from(d_hi - d_lo + 1).unwrap();
    let ctx_with = |ban: Option<u32>| {
        let mut c = ctx_of(tk.clone(), rank.clone(), wins.clone());
        c.ban = ban.map(|code| BanCodes {
            hour0: d_lo * 24,
            codes: vec![code; n_days * 24],
        });
        c
    };
    let run = |ci: usize, ctx: &CoinCtx| -> (Vec<Vec<u64>>, Drops, Vec<u8>) {
        let mut led = Ledger::lazy();
        let (mut bits, mut tot, mut sts) = (Vec::new(), Drops::default(), Vec::new());
        for w in &wins {
            let i0 = t.partition_point(|&x| x < w.d);
            let i1 = t.partition_point(|&x| x <= w.wend);
            let tw = TapeWin {
                t: t.clone(),
                p: p.clone(),
                i0,
                i1,
                tick: 0.01,
                mm: Default::default(),
                fill: None,
            };
            let pb = phase_base(&tw, w.d, w.wend, 0, &plan).unwrap();
            let cell = &plan.cells[ci];
            let g = plan.groups.iter().find(|g| g.cells.contains(&ci)).unwrap();
            let (_, c, sg) = filter_from_y_fp(pb.y.clone(), pb.first, &g.fp);
            let ga = GroupArrays::new(c, sg, g);
            let mut memo = WalkMemo::new();
            let mut out = Vec::new();
            let mut dr = Drops::default();
            let st = run_cell(
                &plan, cell, &tw, ctx, w.dfl, &pb, &ga, &mut led, &mut memo, &mut out, &mut dr,
                &mut -1i64,
            );
            bits.extend(out.iter().map(fill_bits));
            tot.add(&dr);
            sts.push(st);
        }
        (bits, tot, sts)
    };
    let none = ctx_with(None);
    let reference = run(0, &none);
    assert!(
        reference.0.len() >= 5,
        "the test has fills to compare ({})",
        reference.0.len()
    );
    assert!(reference.1.sel_s > 0);
    // the stored cell never reads the codes: every table gives its own result
    for code in [0, BIT_P, BIT_S1, BIT_S2, BIT_P | BIT_S1 | BIT_S2] {
        assert_eq!(
            run(0, &ctx_with(Some(code))),
            reference,
            "cb off, code {code}"
        );
    }
    // a ban rule on a block that is not banned under it: the same fills, the same counters, the same statuses
    for (ci, code) in [
        (1, 0),
        (2, 0),
        (3, 0),
        (1, BIT_S1 | BIT_S2),
        (2, BIT_P | BIT_S2),
        (3, BIT_P | BIT_S1),
    ] {
        assert_eq!(
            run(ci, &ctx_with(Some(code))),
            reference,
            "cell {ci}, code {code}"
        );
    }
    // a banned block: nothing is armed (the selector's seconds are refused before the range gate)
    for (ci, code) in [
        (1, BIT_P),
        (2, BIT_S1),
        (3, BIT_S2),
        (1, BIT_P | BIT_S1 | BIT_S2),
    ] {
        let (bits, dr, sts) = run(ci, &ctx_with(Some(code)));
        assert!(
            bits.is_empty(),
            "cell {ci}, code {code}: {} fills",
            bits.len()
        );
        assert_eq!(dr.sel_s, 0, "cell {ci}, code {code}: {dr:?}");
        assert!(sts.iter().all(|&s| s == 5), "cell {ci}: {sts:?}");
    }
    // a coin without a row in the table is banned in every block for a cell that asks
    for ci in [1, 2, 3] {
        let (bits, dr, _) = run(ci, &none);
        assert!(bits.is_empty() && dr.sel_s == 0, "cell {ci}");
    }
}

/// TK-1125 engine speed-up: the cells of one filter group that share one `GroupArrays` (one arming per `ArmKey`, the first entries of the rungs in the `EntryMemo`) give, fill by fill and counter by counter, what the same
/// cells give with a `GroupArrays` of their own: ladder cells that differ in the rung count, the inner start, the spacing, the cap, the stop, the exit memory and the range gate, over two windows (ledgers carried) and two phases.
#[test]
fn shared_group_arrays_equal_own_arrays() {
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
    let ctx = ctx_of(tk, rank, wins.clone());
    let b = "r2:10:p15:a0.33@1";
    let bc = "r2:10:p15:a0.33@1:3:1:1";
    let specs = [
        format!("{b};np=1;ls=0.75;lk=0;ln=6"),
        format!("{b};np=1;ls=0.75;lk=0;ln=8"),
        format!("{b};np=1;ls=0.75;lk=1;ln=8"),
        format!("{bc};np=1;ls=0.75;lk=0;ln=8"),
        format!("{b};np=1;ls=0.75;lk=0;ln=8;lr=1.4"),
        format!("{b};np=1;ls=0.75;lk=0;ln=6;lr=1.4;ihs=0.1"),
        format!("{b};np=1;ls=0.75;lk=0;ln=8;lr=1.4;ihs=0.2"),
        format!("{b};np=1;ihs=0.1"),
        format!("{b};np=1;taux=40;ls=0.75;lk=0;ln=8"),
        format!("{b};np=1;rg=1.25;ls=0.75;lk=0;ln=6"),
        format!("{b};np=1;dmax=10;ls=0.75;lk=0;ln=6"),
        // the MACD exit runs after the memoised walk: the shared memos give its cells the same exits
        format!("{b};np=1;ls=0.75;lk=0;ln=6;mx=2;mr=R;mf=2;ms=5;mg=3"),
        format!("{b};np=1;ls=0.75;lk=0;ln=8;mx=1;mr=RG;mf=2;ms=5;mg=3;mi=1"),
    ];
    let cells: Vec<(u32, String, _)> = specs
        .iter()
        .enumerate()
        .map(|(i, s)| (u32::try_from(i).unwrap(), s.clone(), parse_base(s).unwrap()))
        .collect();
    let plan = plan_cells(&cells).unwrap();
    let mut own_leds: Vec<Ledger> = cells.iter().map(|_| Ledger::lazy()).collect();
    let mut shared_leds: Vec<Ledger> = cells.iter().map(|_| Ledger::lazy()).collect();
    let (mut fills_seen, mut asked, mut hits, mut arms_built) = (0usize, 0u64, 0u64, 0usize);
    for phase in [0i64, 500] {
        for w in &wins {
            let i0 = t.partition_point(|&x| x < w.d);
            let i1 = t.partition_point(|&x| x <= w.wend);
            let tw = TapeWin {
                t: t.clone(),
                p: p.clone(),
                i0,
                i1,
                tick: 0.01,
                mm: Default::default(),
                fill: None,
            };
            let pb = phase_base(&tw, w.d, w.wend, phase, &plan).unwrap();
            for g in &plan.groups {
                let (_, c, sg) = filter_from_y_fp(pb.y.clone(), pb.first, &g.fp);
                let shared = GroupArrays::new(c.clone(), sg.clone(), g);
                let mut memos: Vec<WalkMemo> = (0..g.n_taux).map(|_| WalkMemo::new()).collect();
                for &ci in &g.cells {
                    let cell = &plan.cells[ci];
                    let (mut out_a, mut dr_a, mut fa_a) = (Vec::new(), Drops::default(), -2i64);
                    let own = GroupArrays::new(c.clone(), sg.clone(), g);
                    let st_a = run_cell(
                        &plan,
                        cell,
                        &tw,
                        &ctx,
                        w.dfl,
                        &pb,
                        &own,
                        &mut own_leds[ci],
                        &mut WalkMemo::new(),
                        &mut out_a,
                        &mut dr_a,
                        &mut fa_a,
                    );
                    let (mut out_b, mut dr_b, mut fa_b) = (Vec::new(), Drops::default(), -2i64);
                    let st_b = run_cell(
                        &plan,
                        cell,
                        &tw,
                        &ctx,
                        w.dfl,
                        &pb,
                        &shared,
                        &mut shared_leds[ci],
                        &mut memos[cell.taux_ix],
                        &mut out_b,
                        &mut dr_b,
                        &mut fa_b,
                    );
                    let what = format!("cell {ci} {} phase {phase} window {}", specs[ci], w.d);
                    assert_eq!(st_a, st_b, "{what}: status");
                    assert_eq!(fa_a, fa_b, "{what}: first armed second");
                    assert_eq!(dr_a, dr_b, "{what}: counters");
                    assert_eq!(out_a.len(), out_b.len(), "{what}: fills");
                    for (x, y) in out_a.iter().zip(&out_b) {
                        assert_eq!(fill_bits(x), fill_bits(y), "{what}");
                    }
                    fills_seen += out_a.len();
                }
                let (a, h, n) = shared.memo_stats();
                (asked, hits, arms_built) = (asked + a, hits + h, arms_built + n);
            }
        }
    }
    assert!(
        fills_seen > 50,
        "the test has fills to compare ({fills_seen})"
    );
    assert!(
        hits > 0 && hits < asked,
        "the memo is used and not always ({hits} of {asked})"
    );
    assert!(
        arms_built <= 8,
        "the armings are shared: {arms_built} built for 4 (window, phase) scopes x 2 range gates, 44 cells"
    );
}

/// TK-1125 engine speed-up: the arrays of a (window, phase) read from the window's shared tape index are those of the scans, bit for bit, for the four phases of the 250 ms grid and for a phase off it (scanned).
#[test]
fn phase_base_from_the_tape_index_equals_the_scans() {
    use super::driver::phase_base_with;
    use crate::wickentry::filter::STEP;
    use crate::wickentry::grid::TapeIndex;
    let (t, p) = synth_tape();
    let cells = vec![(
        0u32,
        String::new(),
        parse_base("r2:10:p15:a0.33@1;np=1").unwrap(),
    )];
    let plan = plan_cells(&cells).unwrap();
    for (d, wend) in [WIN1, WIN2] {
        let i0 = t.partition_point(|&x| x < d);
        let i1 = t.partition_point(|&x| x <= wend);
        let tw = TapeWin {
            t: t.clone(),
            p: p.clone(),
            i0,
            i1,
            tick: 0.01,
            mm: Default::default(),
            fill: None,
        };
        let idx = TapeIndex::build(&tw.t, &tw.p, (d - WARM).div_euclid(STEP) * STEP, LAT);
        for phase in [0i64, 250, 500, 750, 100] {
            let a = phase_base_with(&tw, d, wend, phase, &plan, Some(&idx)).unwrap();
            let b = phase_base_with(&tw, d, wend, phase, &plan, None).unwrap();
            assert!(
                a.bits() == b.bits(),
                "window {d} phase {phase}: the index and the scans differ"
            );
        }
    }
}

// ---------------------------------------------------------------- TK-1125 volatility cut-off: the NATR bounds of a cell

/// TK-1125 short windows: a window whose range gate leaves no second to the ladder still gives its blow to the blow entry (it was refused with status 6, the order never looked for).
#[test]
fn a_blow_is_taken_in_a_window_the_range_gate_leaves_empty() {
    let (t, mut p) = synth_tape();
    let k = t.partition_point(|&x| x < (WIN2.0 + WIN2.1) / 2);
    for x in p.iter_mut().skip(k).take(20) {
        *x *= 0.9;
    }
    let w = Win {
        coin: 1,
        d: WIN2.0,
        wend: WIN2.1,
        src: 0,
        dfl: DFL,
    };
    let ctx = ctx_of(Vec::new(), Vec::new(), vec![w.clone()]);
    let base = "r2:10:p15:a0.2@1:0:1:0:1440:0;np=1;topn=0;rg=1000000000;be=4;ba=1";
    let cells = vec![(0u32, String::new(), parse_base(base).unwrap())];
    let plan = plan_cells(&cells).unwrap();
    let (i0, i1) = (
        t.partition_point(|&x| x < w.d),
        t.partition_point(|&x| x <= w.wend),
    );
    let tw = TapeWin {
        t,
        p,
        i0,
        i1,
        tick: 0.01,
        mm: Default::default(),
        fill: None,
    };
    let pb = phase_base(&tw, w.d, w.wend, 0, &plan).unwrap();
    let g = &plan.groups[0];
    let (_, c, sg) = filter_from_y_fp(pb.y.clone(), pb.first, &g.fp);
    let ga = GroupArrays::new(c, sg, g);
    let mut led = Ledger::lazy();
    let st = run_cell(
        &plan,
        &plan.cells[0],
        &tw,
        &ctx,
        w.dfl,
        &pb,
        &ga,
        &mut led,
        &mut WalkMemo::new(),
        &mut Vec::new(),
        &mut Drops::default(),
        &mut -2i64,
    );
    assert_eq!(st, 0);
    assert!(!led.blow_orders().is_empty());
}

/// Runs one R2 cell on WIN2 with the given NATR series (a fraction of the price per minute from `T0_MS`) and returns its status, fills and the grid start of the phase.
fn run_with_natr(
    base: &str,
    natr: Vec<f32>,
    natr24: Vec<f32>,
) -> (u8, Vec<Fill>, i64, Vec<PosNat>, i64) {
    let (t, p) = synth_tape();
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
    let mut ctx = ctx_of(vec![T0 + 3_600_000], rank, vec![w.clone()]);
    ctx.natr = natr;
    ctx.natr24 = natr24;
    let cells = vec![(0u32, String::new(), parse_base(base).unwrap())];
    let plan = plan_cells(&cells).unwrap();
    let i0 = t.partition_point(|&x| x < w.d);
    let i1 = t.partition_point(|&x| x <= w.wend);
    let tw = TapeWin {
        t,
        p,
        i0,
        i1,
        tick: 0.01,
        mm: Default::default(),
        fill: None,
    };
    let pb = phase_base(&tw, w.d, w.wend, 0, &plan).unwrap();
    let g = &plan.groups[0];
    let (_, c, sg) = filter_from_y_fp(pb.y.clone(), pb.first, &g.fp);
    let ga = GroupArrays::new(c, sg, g);
    let mut out = Vec::new();
    let mut first_arm = -2i64;
    let st = run_cell(
        &plan,
        &plan.cells[0],
        &tw,
        &ctx,
        w.dfl,
        &pb,
        &ga,
        &mut Ledger::lazy(),
        &mut WalkMemo::new(),
        &mut out,
        &mut Drops::default(),
        &mut first_arm,
    );
    let w0 = ((w.d - WARM).div_euclid(STEP)) * STEP;
    let blocks = vec![Block {
        key: "all".into(),
        lo: (T0 / DAY_MS) - 1,
        hi: (T0 / DAY_MS) + 3,
    }];
    let mut cp = CoinCp::default();
    cp.agg = vec![LotAgg::default(); 1];
    let nat = NatIn {
        n3: &ctx.natr,
        n24: &ctx.natr24,
        rank: &ctx.rank,
        w0,
    };
    account(
        &mut cp,
        &out,
        &w,
        0,
        false,
        i64::MAX,
        &blocks,
        &mut Vec::new(),
        Some(&nat),
    );
    assert_eq!(
        cp.nat.len(),
        cp.pos.len(),
        "one volatility record per position"
    );
    (st, out, w0, cp.nat, first_arm)
}

#[test]
fn the_natr_bounds_arm_only_seconds_inside_the_band() {
    const BASE: &str = "r2:10:p15:a0.2@1;np=1;topn=30;ls=0.5;taux=40";
    let nmin = usize::try_from((T0 + 12 * 3_600_000 - T0_MS) / 60_000).unwrap();
    let mid = usize::try_from(((WIN2.0 + WIN2.1) / 2 - T0_MS) / 60_000).unwrap();
    let flat = |v: f32| vec![v; nmin];
    // a flat 1.5625 % NATR (2^-6: exact in f32, so that the strict bounds are tested on a tie): a band that holds it changes nothing, bit for bit
    let (st0, plain, _, _, fa0) = run_with_natr(BASE, flat(0.015625), flat(0.03125));
    assert_eq!(st0, 0);
    assert!(fa0 >= 0, "an armed window reports its first armed second");
    assert!(plain.len() > 5, "{} fills", plain.len());
    let (st1, inside, _, _, fa1) = run_with_natr(
        &format!("{BASE};nlo=0.5;nhi=2"),
        flat(0.015625),
        flat(0.03125),
    );
    assert_eq!((st1, fa1), (0, fa0));
    assert_eq!(
        inside
            .iter()
            .map(|f| (f.t_in, f.ie, f.sd.to_bits()))
            .collect::<Vec<_>>(),
        plain
            .iter()
            .map(|f| (f.t_in, f.ie, f.sd.to_bits()))
            .collect::<Vec<_>>()
    );
    // the bounds are strict, a band that misses the value arms nothing (status 5), also an unknown NATR
    for b in [
        "nlo=1.5625",
        "nlo=2",
        "nhi=1.5625",
        "nhi=0.5",
        "nlo=2;nhi=3",
    ] {
        let (st, out, _, _, fa) =
            run_with_natr(&format!("{BASE};{b}"), flat(0.015625), flat(0.03125));
        assert_eq!((st, out.len(), fa), (5, 0, -1), "{b}");
    }
    let (stn, outn, _, _, _) = run_with_natr(&format!("{BASE};nlo=0.5"), Vec::new(), flat(0.03125));
    assert_eq!((stn, outn.len()), (5, 0), "an unknown NATR is never inside");
    // the 24-h series is read by nsrc=24 only: 3.125 % there
    let (st24, out24, _, _, _) = run_with_natr(
        &format!("{BASE};nsrc=24;nlo=2.5;nhi=4"),
        flat(0.015625),
        flat(0.03125),
    );
    assert_eq!(st24, 0);
    assert!(!out24.is_empty());
    let (st3, out3, _, _, _) = run_with_natr(
        &format!("{BASE};nlo=2.5;nhi=4"),
        flat(0.015625),
        flat(0.03125),
    );
    assert_eq!((st3, out3.len()), (5, 0));
    // a step: 3 % before the middle of the window, 1 % after; the band 0.5 - 2 keeps only fills of the second half, and their volatility is in the position records
    let step: Vec<f32> = (0..nmin)
        .map(|m| if m < mid { 0.046875 } else { 0.015625 })
        .collect();
    let (sts, outs, w0, nat, fas) = run_with_natr(
        &format!("{BASE};nlo=0.5;nhi=2"),
        step.clone(),
        flat(0.03125),
    );
    assert_eq!(sts, 0);
    assert!(!outs.is_empty());
    assert!(
        fas >= 0 && natr_at(&step, w0, fas) * 100.0 < 2.0,
        "the first armed second is inside the band"
    );
    for f in &outs {
        let v = natr_at(&step, w0, f.sec) * 100.0;
        assert!(
            v > 0.5 && v < 2.0,
            "fill at second {} has NATR {v} %",
            f.sec
        );
    }
    assert!(!nat.is_empty());
    for n in &nat {
        assert!(
            (n.n3 - 1.5625).abs() < 1e-5 && (n.n24 - 3.125).abs() < 1e-5,
            "{} {}",
            n.n3,
            n.n24
        );
        assert!(
            n.rank == 5 || n.rank == 25,
            "the hour rank of the fill is read: {}",
            n.rank
        );
    }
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
        mm: Default::default(),
        fill: None,
    };
    let pb = phase_base(&tw, w.d, w.wend, 0, &plan).unwrap();
    let g = &plan.groups[0];
    let (_, c, sg) = filter_from_y_fp(pb.y.clone(), pb.first, &g.fp);
    let ga = GroupArrays::new(c, sg, g);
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
            &mut out,
            &mut Drops::default(),
            &mut -1i64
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
        None,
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
        None,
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

// ---------------------------------------------------------------- schema v2: names, groups, finer levels, ring, neighbourhood, subset, the new columns

fn tmp(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("tk1125-retune-test-{}-{name}", std::process::id()))
}

fn texts(v: &[(i32, String)]) -> Vec<String> {
    v.iter().map(|x| x.1.clone()).collect()
}

#[test]
fn controls_carry_names_and_the_group_ctrl() {
    let ax = axes();
    let cs = control_cells(&ax).unwrap();
    assert_eq!(
        cs.iter()
            .map(|c| (c.group.as_str(), c.name.as_str()))
            .collect::<Vec<_>>(),
        vec![
            ("ctrl", "live-r3"),
            ("ctrl", "live-r2"),
            ("ctrl", "best-r2-w60")
        ]
    );
    let f = tmp("controls.tsv");
    write_cells(&f, &cs, &ax).unwrap();
    let text = std::fs::read_to_string(&f).unwrap();
    let head: Vec<&str> = text.lines().next().unwrap().split('\t').collect();
    assert_eq!(
        &head[..7],
        &["cell", "group", "base", "canon", "ep", "fpt", "name"]
    );
    assert!(text.lines().nth(1).unwrap().contains("\tlive-r3\t"));
    let _ = std::fs::remove_file(f);
}

#[test]
fn finer_levels_follow_the_half_step_lattice() {
    let ax = axes();
    // E9 = top-N 8,12,16,20,30,40,60: centre 20 -> 16, 18, 20, 25, 30
    assert_eq!(
        texts(&fine_levels(&ax, E9, 3).unwrap()),
        ["16", "18", "20", "25", "30"]
    );
    // the window shifts at the ends of the list
    assert_eq!(
        texts(&fine_levels(&ax, K1, 5).unwrap()),
        ["0.07", "0.085", "0.1", "0.12", "0.14"]
    );
    assert_eq!(
        texts(&fine_levels(&ax, K1, 0).unwrap()),
        ["0.025", "0.03", "0.035", "0.0425", "0.05"]
    );
    // an integer axis rounds the midpoint half up
    assert_eq!(
        texts(&fine_levels(&ax, E1, 0).unwrap()),
        ["5", "8", "10", "13", "15"]
    );
    // an axis with a non-numeric level takes five consecutive list levels
    assert_eq!(
        texts(&fine_levels(&ax, E2, 4).unwrap()),
        ["1", "1.5", "2", "2.5", "3"]
    );
    // an axis with at most five levels enters with all of them
    assert_eq!(fine_levels(&ax, E4, 1).unwrap().len(), 3);
    assert_eq!(fine_levels(&ax, super::axes::K3, 2).unwrap().len(), 5);
}

#[test]
fn region_ring_neigh_and_subset_round_trip_through_a_cell_file() {
    let ax = axes();
    let s1 = stage1_cells(&ax).unwrap();
    // an R2 cell of stage 1 as the region's centre
    let cen = s1.iter().find(|c| c.base.starts_with("r2:")).unwrap();
    let f1 = tmp("s1.tsv");
    write_cells(&f1, &s1, &ax).unwrap();
    let (c, g) = read_centre(&ax, &f1, cen.id).unwrap();
    assert_eq!(g, "s1");
    assert!(c.ov.is_empty(), "a stage-1 cell sits on the lists");
    let vary = [E9, K1];
    let reg = region_cells(&ax, &c, &vary, "s2:r1", 7000).unwrap();
    assert_eq!(reg.len(), 25);
    assert!(reg.iter().all(|r| parse_base(&r.base).unwrap().extras().np));
    assert_eq!(reg.first().unwrap().id, 7000);
    let f2 = tmp("s2.tsv");
    write_cells(&f2, &reg, &ax).unwrap();
    // the centre's own cell is in the region, and the file holds the finer values
    assert!(
        reg.iter().any(|r| r.base == cen.base),
        "the region contains its centre"
    );
    let mid = reg.iter().find(|r| r.base == cen.base).unwrap();
    let (cm, gm) = read_centre(&ax, &f2, mid.id).unwrap();
    assert_eq!(gm, "s2:r1");
    // the ring: the 14 fixed axes one level up and down (B0 included), the six varied axes untouched
    let (cc, _) = read_centre(&ax, &f2, reg[0].id).unwrap();
    assert!(!cc.ov.is_empty() || reg[0].ov.is_empty());
    let ring = ring_cells(&ax, &cm, &vary, "ring:s2:x", 9000).unwrap();
    assert!(
        !ring.is_empty() && ring.len() <= 2 * 18,
        "ring {}",
        ring.len()
    );
    for r in &ring {
        assert_ne!(r.base, mid.base);
        let diff = (0..N_AXES).filter(|&a| r.lv[a] != mid.lv[a]).count();
        assert!(
            (1..=4).contains(&diff),
            "{} axes differ (B0 unhides E1 / E2 / E4)",
            diff
        );
        assert!(!vary
            .iter()
            .any(|&a| r.lv[a] != mid.lv[a] && !r.ov.iter().any(|x| x.0 == a)));
    }
    // the stage-3 neighbourhood: 3 x 3 values of the two varied axes around the middle of the grid
    let mid_cell = reg
        .iter()
        .find(|r| r.ov.iter().any(|x| x.0 == E9) && r.ov.iter().any(|x| x.0 == K1))
        .unwrap();
    let nb = neigh_cells(&ax, &f2, mid_cell.id, &vary, "s3:r1", 100).unwrap();
    assert!(nb.len() <= 9 && nb.len() >= 4, "{}", nb.len());
    assert!(
        nb.iter().any(|r| r.base == mid_cell.base),
        "the neighbourhood contains the centre"
    );
    // the subset keeps the ids and replaces the group
    let ids = tmp("ids.txt");
    std::fs::write(&ids, format!("{} {}\n", s1[3].id, s1[10].id)).unwrap();
    let f3 = tmp("sub.tsv");
    let n = subset_file(&f1, &[s1[3].id, s1[10].id], "s3:cal", &f3).unwrap();
    assert_eq!(n, 2);
    let t3 = std::fs::read_to_string(&f3).unwrap();
    assert_eq!(t3.lines().count(), 3);
    assert!(t3
        .lines()
        .skip(1)
        .all(|l| l.split('\t').nth(1) == Some("s3:cal")));
    assert!(subset_file(&f1, &[u32::MAX], "x", &f3).is_err());
    for f in [f1, f2, f3, ids] {
        let _ = std::fs::remove_file(f);
    }
}

#[test]
fn edge_cells_move_one_axis_past_the_list_and_cross_the_pair() {
    let ax = axes();
    let s1 = stage1_cells(&ax).unwrap();
    let cen = s1.iter().find(|c| c.base.starts_with("r2:")).unwrap();
    let f1 = tmp("edge-s1.tsv");
    write_cells(&f1, &s1, &ax).unwrap();
    let (c, _) = read_centre(&ax, &f1, cen.id).unwrap();
    let lv = parse_levels("E1=150,180,240; E11=0 ;K2=0.25;K5=0.00005;K4=5400,7200").unwrap();
    assert_eq!(lv.len(), 5);
    assert!(parse_levels("B0=r3").is_err() && parse_levels("E1=a").is_err());
    assert!(parse_levels("E1=1;E1=2").is_err() && parse_levels("").is_err());
    let rows = edge_cells(&ax, &c, &lv, Some((E1, E11)), "edge:s2:x", 500).unwrap();
    // the centre, 3 + 1 + 1 + 1 + 2 single cells, the 3 x 1 pair
    assert_eq!(rows.len(), 1 + 8 + 3, "{}", rows.len());
    assert_eq!(rows[0].id, 500);
    assert_eq!(rows[0].base, cen.base, "row 0 is the centre itself");
    for r in &rows {
        assert!(parse_base(&r.base).unwrap().extras().np);
        assert_eq!(r.group, "edge:s2:x");
    }
    // a single-axis cell differs from the centre in that axis' text only; E11 = 0 carries `:0` as the wick count
    let k0 = rows.iter().find(|r| r.base.contains(":0;np=1")).unwrap();
    assert!(k0.base.contains("r2:") && k0.ov.iter().any(|(a, t)| *a == E11 && t == "0"));
    let e1 = rows
        .iter()
        .find(|r| r.base.starts_with("r2:240:") && r.ov.len() == 1)
        .unwrap();
    assert_ne!(e1.base, cen.base);
    let pair = rows
        .iter()
        .filter(|r| r.ov.iter().any(|(a, _)| *a == E1) && r.ov.iter().any(|(a, _)| *a == E11))
        .count();
    assert_eq!(pair, 3);
    // the file round-trips: an edge cell read back as a centre keeps the off-list value
    let f2 = tmp("edge-out.tsv");
    write_cells(&f2, &rows, &ax).unwrap();
    let (back, _) = read_centre(&ax, &f2, e1.id).unwrap();
    assert!(back.ov.iter().any(|(a, t)| *a == E1 && t == "240"));
    // K2 f = 0.25 turns into the exit-centre memory 1 / (f kg) seconds; K4 5400 stays under the 7200 s cap
    assert!(rows.iter().any(|r| r.base.contains("taux=")
        && !r.base.contains("taux=0;")
        && r.ov.iter().any(|(a, t)| *a == K2 && t == "0.25")));
    assert!(parse_levels("K4=7201")
        .and_then(|l| edge_cells(&ax, &c, &l, None, "g", 0))
        .is_err());
    // an R3 centre: E1 is inert, the cells that hold it are left out
    let r3 = s1.iter().find(|c| c.base.starts_with("r3:")).unwrap();
    write_cells(&f1, &s1, &ax).unwrap();
    let (c3, _) = read_centre(&ax, &f1, r3.id).unwrap();
    let rows3 = edge_cells(&ax, &c3, &lv, Some((E1, E11)), "edge:s2:y", 0).unwrap();
    assert_eq!(rows3.len(), 1 + 5, "{}", rows3.len());
    for f in [f1, f2] {
        let _ = std::fs::remove_file(f);
    }
}

#[test]
fn joint_cells_cross_every_level_and_leave_an_inert_axis_at_the_centre() {
    let ax = axes();
    let s1 = stage1_cells(&ax).unwrap();
    let cen = s1.iter().find(|c| c.base.starts_with("r2:")).unwrap();
    let f1 = tmp("joint-s1.tsv");
    write_cells(&f1, &s1, &ax).unwrap();
    let (c, _) = read_centre(&ax, &f1, cen.id).unwrap();
    let lv = parse_levels("E11=0,1;E12=4320,5760;E1=300,360;K2=0.125,0.25").unwrap();
    assert_eq!(parse_collapse(" E12@E11=0 ").unwrap(), (E12, E11, 0.0));
    assert!(parse_collapse("E12").is_err() && parse_collapse("E12@E11=x").is_err());
    // no collapse: the full product 2 x 2 x 2 x 2 and the centre
    let all = joint_cells(&ax, &c, &lv, None, "joint:s2:x", 700).unwrap();
    assert_eq!(all.len(), 1 + 16);
    assert_eq!(all[0].id, 700);
    assert_eq!(all[0].base, cen.base, "row 0 is the centre itself");
    // collapse E12 where E11 = 0: 4 cells at E11 = 0 (E12 untouched), 8 at E11 = 1
    let rows = joint_cells(&ax, &c, &lv, Some((E12, E11, 0.0)), "joint:s2:x", 700).unwrap();
    assert_eq!(rows.len(), 1 + 4 + 8, "{}", rows.len());
    let k0: Vec<_> = rows
        .iter()
        .skip(1)
        .filter(|r| r.ov.iter().any(|(a, t)| *a == E11 && t == "0"))
        .collect();
    assert_eq!(k0.len(), 4);
    assert!(k0.iter().all(|r| !r.ov.iter().any(|(a, _)| *a == E12)));
    assert_eq!(
        rows.iter()
            .skip(1)
            .filter(|r| r.ov.iter().any(|(a, t)| *a == E12 && t == "5760"))
            .count(),
        4
    );
    for r in &rows {
        assert!(parse_base(&r.base).unwrap().extras().np);
        assert_eq!(r.group, "joint:s2:x");
    }
    // a collapse over an axis that is not in the levels, an empty list
    assert!(joint_cells(&ax, &c, &lv, Some((E12, E3, 0.0)), "g", 0).is_err());
    assert!(joint_cells(&ax, &c, &[], None, "g", 0).is_err());
    // an R3 centre: E1 is inert and left out: the centre, 2 cells at E11 = 0 and 4 at E11 = 1 (E12 x K2)
    let r3 = s1.iter().find(|c| c.base.starts_with("r3:")).unwrap();
    write_cells(&f1, &s1, &ax).unwrap();
    let (c3, _) = read_centre(&ax, &f1, r3.id).unwrap();
    let rows3 = joint_cells(&ax, &c3, &lv, Some((E12, E11, 0.0)), "joint:s2:y", 0).unwrap();
    assert_eq!(rows3.len(), 1 + 2 + 4, "{}", rows3.len());
    let _ = std::fs::remove_file(f1);
}

#[test]
fn the_arming_window_is_inert_at_zero_wicks() {
    use crate::wickentry::grid::{sel_mask, Selector};
    // one known wick 2.5 days before the window start: inside a 4 320 / 5 760 min window, outside a 2 880 min one
    let h = 3_600_000i64;
    let w0 = 400 * h;
    let tk = [w0 - 60 * h];
    let rank = vec![1i16; 600];
    let ns1 = 120usize;
    let mask = |k: i64, minutes: i64| {
        let s = Selector {
            n: 20,
            k,
            w_ms: minutes * 60_000,
        };
        sel_mask(&s, w0, 0, ns1, ns1, &tk, &rank, 0)
    };
    assert!(
        mask(1, 2880).iter().all(|x| !x),
        "k = 1: the wick is outside 2 880 min"
    );
    assert!(
        mask(1, 5760).iter().all(|x| *x),
        "k = 1: the wick is inside 5 760 min"
    );
    for m in [360, 720, 1440, 2880, 4320, 5760] {
        assert_eq!(
            mask(0, m),
            mask(0, 2880),
            "k = 0: the window of {m} min changes nothing"
        );
        assert!(
            mask(0, m).iter().all(|x| *x),
            "k = 0 arms by the hour rank alone"
        );
    }
}

#[test]
fn an_arm_of_zero_wicks_parses_and_a_negative_one_does_not() {
    let b = parse_base("r2:75:2.5:a0.275@2:10:1:1:2880:0").unwrap();
    assert_eq!(arm_of(&b), (2880, 0));
    assert!(parse_base("r3:0.33:0:1:0:1440:0").is_ok());
    assert!(parse_base("r3:0.33:0:1:0:1440:-1").is_err());
    assert!(parse_base("r3:0.33:0:1:0:0:1").is_err());
}

#[test]
fn the_default_groups_are_stage_qualified() {
    let ax_path = std::path::Path::new("kb/task/TK-1125/retune/axes.tsv");
    let out = tmp("prof.tsv");
    let n = generate(&GenArgs {
        axes: ax_path,
        kind: "profile",
        out: &out,
        centre: Some("ctrl-r2"),
        group: None,
        first_id: 1000,
        pilot_ep: 0,
        pilot_fp: 0,
        vary: None,
        region: None,
        centre_stage: None,
        ids: None,
        levels: None,
        pair: None,
        collapse: None,
        ln_wide: false,
    })
    .unwrap();
    assert_eq!(n, 83);
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(text
        .lines()
        .skip(1)
        .all(|l| l.split('\t').nth(1) == Some("prof:ctrl:1")));
    let _ = std::fs::remove_file(out);
}

#[test]
fn the_book_has_block_equity_loss_run_ends_and_coin_nets() {
    let sy = syms();
    let blk = Block {
        key: "m".into(),
        lo: 20_700,
        hi: 20_703,
    };
    let t = blk.t_lo();
    // exits at 1 s, 2 s, 3 s (a tie at 3 s), 4 s, 5 s, 6 s: -1 -2 +5 +1 -3 -4 ($)
    let pos: Vec<PosRec> = [
        (1, -1.0, 0u16),
        (2, -2.0, 1),
        (3, 5.0, 2),
        (3, 1.0, 0),
        (4, -3.0, 1),
        (5, -4.0, 2),
    ]
    .iter()
    .map(|&(s, usd, coin)| PosRec {
        t_close: t + s * 1000,
        usd,
        coin,
    })
    .collect();
    let agg = LotAgg::default();
    let r = block_row(&BlockIn {
        blk: &blk,
        pos: &pos,
        ev: &[],
        agg: &agg,
        max_lots: (0, 0),
        syms: &sy,
        d0: 10_000.0,
    });
    // equity at the end of each second: -1, -3, +3 (the two exits of the third second together), 0, -4
    assert!((r.eq_hi - 3.0).abs() < 1e-9, "{}", r.eq_hi);
    assert!((r.eq_lo - (-4.0)).abs() < 1e-9, "{}", r.eq_lo);
    assert_eq!((r.lr_head, r.lr_tail), (2, 2));
    assert_eq!(r.loss_run, 2);
    // the best three coins of the span: coin 2 (+1), coin 0 (0), coin 1 (-5)
    let c = coin3(&pos, |t| t >= blk.t_lo() && t < blk.t_hi(), &sy);
    assert_eq!(c.coins, 3);
    assert_eq!(c.top[0].0, "CCCUSDT");
    assert!((c.top[0].1 - 1.0).abs() < 1e-9);
    let line = coin3_line(5, 500, "tune", &c);
    assert!(line.starts_with("5\t500\ttune\t3\tCCCUSDT\t1\t"), "{line}");
    let none = coin3(&[], |_| true, &sy);
    assert_eq!(coin3_line(1, 0, "x", &none), "1\t0\tx\t0\t-\t0\t-\t0\t-\t0");
}

#[test]
fn the_book_row_carries_the_counters_after_the_v2_columns() {
    let sy = syms();
    let blk = Block {
        key: "m".into(),
        lo: 20_700,
        hi: 20_703,
    };
    let t = blk.t_lo();
    let pos = [PosRec {
        t_close: t + 1000,
        usd: 2.5,
        coin: 0,
    }];
    let mut agg = LotAgg::default();
    agg.drops.att = 11;
    agg.drops.rej_gate = 3;
    agg.drops.rs_touch = 7;
    agg.drops.spent = 5;
    agg.drops.rg_pr = 9;
    agg.drops.rs_none = 4;
    let r = block_row(&BlockIn {
        blk: &blk,
        pos: &pos,
        ev: &[],
        agg: &agg,
        max_lots: (0, 0),
        syms: &sy,
        d0: 10_000.0,
    });
    let line = row_line(7, 250, "m", &r);
    let f: Vec<&str> = line.split('\t').collect();
    let head = header_line();
    let h: Vec<&str> = head.split('\t').collect();
    assert_eq!(f.len(), COLUMNS.len() + DROP_COLUMNS.len());
    assert_eq!(h.len(), f.len(), "header and row have the same width");
    // the v2 columns keep their names and places, `daily` is still the last of them
    assert_eq!(&h[..COLUMNS.len()], &COLUMNS[..]);
    assert_eq!(h[COLUMNS.len() - 1], "daily");
    assert_eq!(f[COLUMNS.len() - 1].split(',').count(), 3);
    assert_eq!(&h[COLUMNS.len()..], DROP_COLUMNS);
    let at = |name: &str| f[h.iter().position(|x| *x == name).unwrap()];
    assert_eq!(
        (
            at("d_att"),
            at("d_rej_gate"),
            at("d_rs_touch"),
            at("d_spent")
        ),
        ("11", "3", "7", "5")
    );
    assert_eq!((at("d_rg_pr"), at("d_rs_none")), ("9", "4"));
    // the first 26 counter columns keep their places (books of the first v3 set), the four of the print-holding funnel and `rs_none` are appended
    assert_eq!(h[COLUMNS.len() + 25], "d_spent");
    assert_eq!(h[COLUMNS.len() + 26], "d_sel_pr");
    assert_eq!(at("d_calls"), "0");
    // the names are unique and prefixed, so that no counter shadows a money column
    for (i, n) in DROP_COLUMNS.iter().enumerate() {
        assert!(n.starts_with("d_"), "{n}");
        assert!(!COLUMNS.contains(n), "{n}");
        assert!(!DROP_COLUMNS[..i].contains(n), "{n} twice");
    }
    // lots and counters of a block add up independently
    let mut a = LotAgg::default();
    a.add(&agg);
    a.add(&agg);
    assert_eq!((a.drops.att, a.drops.rej_gate), (22, 6));
}

// ---------------------------------------------------------------- the coin floor of a window (TK-1125 run G)

/// One window with the given floor through `run_coin_job` on a tape root that does not exist (a window that reaches the tape counts as «tape missing», one that does not is skipped before it): returns the job's
/// counters `(ran, tape missing, no floor whole window, windows without a floor, cell calls skipped for the floor)`.
fn floor_job(specs: &[&str], dfl: f64) -> (u64, u64, u64, u64, u64) {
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
    let blocks = parse_blocks("2026-09:2026-09-20:2026-09-30").unwrap();
    let root = tmp("no-tape-root");
    let phases = [0i64, 500];
    let jc = JobCtx {
        plan: &plan,
        root: &root,
        phases: &phases,
        blocks: &blocks,
        ms1: blocks.last().map_or(0, |b| b.t_hi()),
        bi: 0,
        dump_pos: false,
        marks_ms0: None,
        dump: false,
        overlays: true,
        dump_bars: false,
        last_day: None,
        run_last: None,
        lot_drop: None,
        mark_rows: None,
    };
    let win = Win {
        coin: 1,
        d: WIN1.0,
        wend: WIN1.1,
        src: 0,
        dfl,
    };
    let ctx = ctx_of(vec![T0 + 3_600_000], vec![5i16; NH], vec![win]);
    let (_, st) = run_coin_job(&jc, &ctx, 1);
    (
        st.wins[0],
        st.wins[1],
        st.wins[4],
        st.wins_floor_nan,
        st.cell_floor_skips,
    )
}

#[test]
fn a_window_without_a_floor_is_skipped_only_by_the_cells_that_read_it_and_counted() {
    let r3 = "r3:0.33:0:1:0;np=1"; // reads the coin floor (P15)
    let r2p = "r2:10:p15:a0.33@1;np=1"; // reads it
    let r2n = "r2:10:none:a0@0:1:1:0:1440:1;np=1;rg=1"; // does not: no floor
    let r2c = "r2:60:2:a0.33@0;np=1"; // does not: a floor in % of the price
                                      // every cell reads the floor: the window is skipped whole (status 4, as before), every (cell, phase) call is a counted skip, the tape is never touched
    assert_eq!(floor_job(&[r3, r2p], f64::NAN), (0, 0, 1, 1, 4));
    // a cell that does not read it keeps the window: it goes on to the tape; nothing is counted as a whole-window skip
    assert_eq!(floor_job(&[r3, r2n], f64::NAN), (0, 1, 0, 1, 0));
    assert_eq!(floor_job(&[r2c, r2n], f64::NAN), (0, 1, 0, 1, 0));
    // a window with a floor (the stored contexts: every window has one): reaches the tape, no counter moves
    assert_eq!(floor_job(&[r3, r2p], 3.0), (0, 1, 0, 0, 0));
    assert_eq!(floor_job(&[r3, r2n], 3.0), (0, 1, 0, 0, 0));
}

/// `--marks`: the series of one (cell, phase) is the sum over coins, cut into the blocks with the equity restarted at 0 in each; positions count by the block of their close; the coins open at the worst instant are named; the marks are freed.
#[test]
fn marks_of_sums_the_coins_and_cuts_the_blocks() {
    use super::driver::{marks_of, CpData};
    use crate::wickentry::marks::MarkRun;
    let blocks = parse_blocks("a:2026-10-01:2026-10-01,b:2026-10-02:2026-10-02").unwrap();
    let ms0 = blocks.first().map_or(0, |b| b.t_lo());
    let mut g = CpData::default();
    // block a = the first 86 400 seconds, block b the next 86 400: coin 1 is open at seconds 0 .. 3, coin 2 at 1 .. 3 (block a), coin 1 again at the first seconds of b
    for (coin, s_in, u, w, net) in [
        (
            1u16,
            0i64,
            vec![-10.0, -20.0, -30.0],
            vec![-12.0, -25.0, -40.0],
            -5.0,
        ),
        (2, 1, vec![-5.0, -5.0], vec![-6.0, -8.0], 20.0),
        (1, 86_400, vec![-4.0, -4.0], vec![-5.0, -5.0], 7.0),
    ] {
        g.mk.push(MarkRun {
            coin,
            pos: 0,
            blk: 0,
            sd: 1.0,
            s_in,
            s_out: s_in + i64::try_from(u.len()).unwrap(),
            u,
            w,
            net_usd: net,
        });
    }
    for (t_close, usd) in [
        (ms0 + 2_000, -7.5),
        (ms0 + 3_000, 12.0),
        (ms0 + 86_400_000 + 1_000, -3.0),
    ] {
        g.pos.push(PosRec {
            t_close,
            usd,
            coin: 1,
        });
    }
    let r = marks_of(&mut g, 2 * 86_400, ms0, &blocks, 1_000.0);
    assert_eq!(r.len(), 2);
    assert_eq!((r[0].n_pos, r[1].n_pos), (2, 1));
    assert_eq!((r[0].worst_pos_usd, r[1].worst_pos_usd), (-7.5, -3.0));
    // block a: close marks -10, -25, -35 -> fall 35, worst print -48 -> fall 48; the worst instant is second 2 with coin 1 and coin 2 open, one lot each
    assert!((r[0].out.close.dd_mtm - 35.0).abs() < 1e-12);
    assert!((r[0].out.worst.dd_mtm - 48.0).abs() < 1e-12);
    assert_eq!(r[0].coins_umin, vec![(1, 1), (2, 1)]);
    // block b restarts at 0: its only lot marks -4, -4 (worst -5, -5): fall 4 / 5, realised +7 at its exit
    assert!((r[1].out.close.dd_mtm - 4.0).abs() < 1e-12);
    assert!((r[1].out.worst.dd_mtm - 5.0).abs() < 1e-12);
    assert!((r[1].out.close.final_real - 7.0).abs() < 1e-12);
    assert!(g.mk.is_empty());
}

// ---------------------------------------------------------------- `--dump-fills` (the site layer of the retune books)

/// The lots of two positions of one coin come out as `fills.tsv` rows and two `positions-all.tsv` rows; the label of the first position is joined by `(job, coin, pos)`, the second carries none; the money of the position is the sum of its lots; the end-of-tape lot is counted.
#[test]
fn dump_writes_every_lot_and_every_position_with_the_label_of_its_key() {
    use super::driver::{write_dump, CpData, DumpLot, RunArgs};
    use super::margin::{LabelledPos, MarginOut};
    let fill =
        |sd: f64, ie: usize, t_in: i64, p_in: f64, t_out: i64, p_out: f64, how: u8, net: f64| {
            Fill {
                rung: 2,
                sd,
                ie,
                t_in,
                p_in,
                level: p_in,
                centre: 1.5,
                sigma: 0.0,
                unit: 0.0,
                target: 0.0,
                sec: 0,
                kx: ie,
                t_out,
                p_out,
                how,
                net,
                mfe: 4.0,
                mae: -3.0,
                nth: 0,
                share: 0.0,
                nsame: 0,
                shape: crate::wickentry::macd::Shape::NONE,
                w: 1.0,
                m_in: f64::NAN,
                parts: 0,
                r: 0.0,
            }
        };
    let cells = vec![(
        7u32,
        "r3:0.33:0:1:0;np=1".to_string(),
        parse_base("r3:0.33:0:1:0;np=1").unwrap(),
    )];
    let plan = plan_cells(&cells).unwrap();
    let blocks = parse_blocks("a:2026-10-01:2026-10-01").unwrap();
    let out = tmp("dump");
    std::fs::create_dir_all(&out).unwrap();
    let args = RunArgs {
        stage: "t".to_string(),
        cells: out.join("none.tsv"),
        ctx_root: out.clone(),
        blocks,
        phases: vec![0],
        threads: 1,
        d0: 10_000.0,
        out: out.clone(),
        root: None,
        only: Vec::new(),
        pilot: false,
        marks: true,
        timeout_s: None,
        dump_pos: false,
        dump_fills: true,
        no_overlays: false,
        coin_ban: None,
        dump_bars: false,
        lot_drop: None,
        mark_rows: Vec::new(),
        crossed_first_pass: false,
    };
    let t0 = args.blocks[0].t_lo() + 1_000;
    let lot = |pos: u32, f: Fill| DumpLot {
        coin: 0,
        job: 0,
        pos,
        win_d: t0 - 500,
        f,
        touch: None,
    };
    let mut g = CpData::default();
    // position 1 (a long, two lots, the second closed by the end of the tape) opens at t0; position 2 (a short, one lot, a netted exit) opens later
    g.fd.push(lot(
        2,
        fill(-1.0, 9, t0 + 50_000, 10.0, t0 + 60_000, 9.9, 21, 99.0),
    ));
    g.fd.push(lot(
        1,
        fill(1.0, 5, t0 + 4_000, 9.5, t0 + 9_000, 10.0, 3, -10.0),
    ));
    g.fd.push(lot(1, fill(1.0, 3, t0, 10.0, t0 + 7_000, 10.5, 0, 200.0)));
    g.mg = MarginOut {
        blocks: Vec::new(),
        pos: vec![LabelledPos {
            coin: 0,
            job: 0,
            pos: 1,
            side: 1.0,
            block: 0,
            t_open_ms: t0,
            t_close_ms: t0 + 9_000,
            lots: 2,
            notional_max: 1_000.0,
            worst_move: 0.5,
            t_worst_ms: t0 + 2_000,
            net_usd: 0.0,
            exit_pct: 0.0,
            liq: [None, None, None, Some(-123.5), Some(-98.0), Some(-45.0)],
        }],
    };
    let mut cps = vec![g];
    write_dump(&args, &plan, &mut cps, &["AAAUSDT".to_string()]).unwrap();
    let f = std::fs::read_to_string(out.join("fills.tsv")).unwrap();
    let p = std::fs::read_to_string(out.join("positions-all.tsv")).unwrap();
    let fr: Vec<Vec<&str>> = f.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    let pr: Vec<Vec<&str>> = p.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    assert_eq!((fr.len(), pr.len()), (3, 2));
    assert!(f.lines().all(|l| l.split('\t').count() == 22), "{f}");
    assert!(p.lines().all(|l| l.split('\t').count() == 25), "{p}");
    // the lots of position 1 are in the order of their entry index: ep 1, lots 1 and 2; position 2 is ep 2
    assert_eq!(
        (fr[0][3], fr[0][5], fr[0][6], fr[0][17]),
        ("1", "1", "1", "0")
    );
    assert_eq!((fr[1][3], fr[1][6], fr[1][17]), ("1", "2", "3"));
    assert_eq!((fr[2][3], fr[2][5], fr[2][17]), ("2", "2", "21"));
    // net $ = bps x 500 / 1e4: 200 bps = 10 $, -10 bps = -0.5 $
    assert_eq!(fr[0][19], "10");
    assert_eq!(fr[1][19], "-0.5");
    // position 1: long, 2 lots, max 2 open, average entry (10 + 9.5) / 2, average exit (10.5 + 10) / 2, 9.5 $, one end-of-tape lot, last exit code 3, labelled with the isolated labels
    assert_eq!(
        (pr[0][3], pr[0][4], pr[0][5], pr[0][8], pr[0][10]),
        ("1", "AAAUSDT", "long", "2", "2")
    );
    assert_eq!(pr[0][11], "9.75");
    assert_eq!(pr[0][12], "10.25");
    assert_eq!(
        (pr[0][13], pr[0][14], pr[0][15], pr[0][16]),
        ("9.5", "1", "3", "a")
    );
    assert_eq!((pr[0][17], pr[0][18]), ("1", "50"));
    assert_eq!(
        (pr[0][19], pr[0][20], pr[0][21], pr[0][22], pr[0][23], pr[0][24]),
        ("", "", "", "-123.5", "-98", "-45")
    );
    // position 2: a short with one lot, no label
    assert_eq!(
        (pr[1][3], pr[1][5], pr[1][8], pr[1][17]),
        ("2", "short", "1", "0")
    );
    assert!(pr[1][18..].iter().all(|x| x.is_empty()));
    let _ = std::fs::remove_dir_all(&out);
}

/// The overlays of `--dump-fills` on the synthetic tape: the traced run gives the fills of the plain run bit for bit; for every fill the dumped Kalman centre of its decision second equals the engine's `centre`, the armed mask is on at that second, and one dumped
/// limit order carries the fill (same side, rung, price, the fill print as `filled_t_ms`); the centre series is one point per second.
#[test]
fn overlay_centre_at_a_fill_is_the_engines_centre_and_every_fill_has_its_limit() {
    use super::driver::{run_cell_with, write_dump, CpData, DumpLot, RunArgs};
    use super::overlay::OvSink;
    use crate::wickentry::filter::STEP;
    use crate::wickentry::run::WARM;
    use std::collections::HashMap;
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
        mm: Default::default(),
        fill: None,
    };
    let pb = phase_base(&tw, w.d, w.wend, 0, &plan).unwrap();
    let g = &plan.groups[0];
    let (_, c, sg) = filter_from_y_fp(pb.y.clone(), pb.first, &g.fp);
    let ga = GroupArrays::new(c, sg, g);
    let mut sink = OvSink::new(0, 0, w.d, i64::MAX);
    let mut out = Vec::new();
    let st = run_cell_with(
        &plan,
        &plan.cells[0],
        &tw,
        &ctx,
        w.dfl,
        &pb,
        &ga,
        &mut Ledger::lazy(),
        &mut WalkMemo::new(),
        &mut out,
        &mut Drops::default(),
        &mut -1i64,
        Some(&mut sink),
    );
    assert_eq!(st, 0);
    assert!(out.len() > 5, "{} fills", out.len());
    // the traced run changes nothing: the plain run's fills
    let mut plain = Vec::new();
    run_cell(
        &plan,
        &plan.cells[0],
        &tw,
        &ctx,
        w.dfl,
        &pb,
        &ga,
        &mut Ledger::lazy(),
        &mut WalkMemo::new(),
        &mut plain,
        &mut Drops::default(),
        &mut -1i64,
    );
    assert_eq!(out.len(), plain.len());
    for (a, b) in out.iter().zip(&plain) {
        assert_eq!(fill_bits(a), fill_bits(b));
    }
    assert!(!sink.parts.is_empty());
    // every fill is a position of its own; the dump writes the overlays beside fills.tsv
    let blocks = parse_blocks("a:2026-10-01:2026-10-01").unwrap();
    let dir = tmp("overlay");
    std::fs::create_dir_all(&dir).unwrap();
    let args = RunArgs {
        stage: "t".to_string(),
        cells: dir.join("none.tsv"),
        ctx_root: dir.clone(),
        blocks,
        phases: vec![0],
        threads: 1,
        d0: 10_000.0,
        out: dir.clone(),
        root: None,
        only: Vec::new(),
        pilot: false,
        marks: true,
        timeout_s: None,
        dump_pos: false,
        dump_fills: true,
        no_overlays: false,
        coin_ban: None,
        dump_bars: false,
        lot_drop: None,
        mark_rows: Vec::new(),
        crossed_first_pass: false,
    };
    let mut cp = CpData::default();
    for (k, f) in out.iter().enumerate() {
        cp.fd.push(DumpLot {
            coin: 0,
            job: 0,
            pos: u32::try_from(k + 1).unwrap(),
            win_d: w.d,
            f: *f,
            touch: None,
        });
    }
    cp.ov = std::mem::take(&mut sink.parts);
    let mut cps = vec![cp];
    write_dump(&args, &plan, &mut cps, &["TESTUSDT".to_string()]).unwrap();
    let rows = |name: &str| -> Vec<Vec<String>> {
        std::fs::read_to_string(dir.join(name))
            .unwrap()
            .lines()
            .skip(1)
            .map(|l| l.split('\t').map(str::to_string).collect())
            .collect()
    };
    let (fr, kr, sr, lr) = (
        rows("fills.tsv"),
        rows("overlay-kalman.tsv"),
        rows("overlay-signals.tsv"),
        rows("overlay-limits.tsv"),
    );
    // ep of every lot by its entry print
    let ep_of: HashMap<usize, String> = fr
        .iter()
        .map(|r| (r[9].parse::<usize>().unwrap(), r[3].clone()))
        .collect();
    let w0 = (w.d - WARM).div_euclid(STEP) * STEP;
    let mut n_limit = 0;
    for f in &out {
        let ep = &ep_of[&f.ie];
        // the centre: the last dumped second at or before the entry print less the latency is the decision second of the fill
        let ks: Vec<(i64, f64)> = kr
            .iter()
            .filter(|r| &r[2] == ep)
            .map(|r| (r[3].parse().unwrap(), r[4].parse().unwrap()))
            .collect();
        assert!(
            ks.windows(2).all(|x| x[1].0 - x[0].0 == STEP),
            "one point per second"
        );
        let at = ks.iter().rev().find(|k| k.0 <= f.t_in - LAT).unwrap();
        assert_eq!(at.0, w0 + f.sec * STEP, "the decision second of the fill");
        assert_eq!(
            at.1.to_bits(),
            f.centre.to_bits(),
            "the dumped centre is the engine's"
        );
        // the signal: armed at the decision second, for the side of the fill
        let side = if f.sd > 0.0 { "1" } else { "-1" };
        let last = sr
            .iter()
            .rev()
            .find(|r| &r[2] == ep && r[4] == side && r[3].parse::<i64>().unwrap() <= at.0)
            .expect("an arm event before the fill");
        assert_eq!(last[5], "arm");
        // the limit order of the fill
        let hit = lr.iter().filter(|r| {
            &r[2] == ep
                && r[8] == f.t_in.to_string()
                && r[5].parse::<f64>().unwrap().to_bits() == f.p_in.to_bits()
                && r[6] == side
                && r[7] == f.rung.to_string()
        });
        assert_eq!(hit.count(), 1, "the limit of the fill at {}", f.t_in);
        n_limit += 1;
    }
    assert_eq!(n_limit, out.len());
    // a limit never ends before it starts (a filled one may end at its fill print)
    assert!(lr
        .iter()
        .all(|r| r[3].parse::<i64>().unwrap() < r[4].parse::<i64>().unwrap() || !r[8].is_empty()));
    // every dumped fill time is the print of a fill of the run (the same order shows in the window of a neighbour position, so rows can repeat)
    assert!(lr
        .iter()
        .filter(|r| !r[8].is_empty())
        .all(|r| out.iter().any(|f| {
            r[8] == f.t_in.to_string() && r[5].parse::<f64>().unwrap().to_bits() == f.p_in.to_bits()
        })));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The coins of a block enter the global sums in the rank of the coin order whatever order the threads finish them (TK-1125 engine speed-up): every arrival order of 7 ranks drains 0..7 in order, nothing early, nothing lost.
#[test]
fn the_merge_queue_drains_in_rank_order_for_every_arrival_order() {
    use super::driver::MergeQueue;
    fn perms(v: &mut Vec<usize>, k: usize, out: &mut Vec<Vec<usize>>) {
        if k == v.len() {
            out.push(v.clone());
            return;
        }
        for i in k..v.len() {
            v.swap(k, i);
            perms(v, k + 1, out);
            v.swap(k, i);
        }
    }
    let mut all = Vec::new();
    perms(&mut (0..7).collect(), 0, &mut all);
    assert_eq!(all.len(), 5040);
    for arrival in all {
        let mut q = MergeQueue::new(7);
        let mut drained = Vec::new();
        let mut seen = [false; 7];
        for &k in &arrival {
            seen[k] = true;
            let got = q.put(k, k);
            drained.extend(got);
            // what is out is exactly the run of ranks 0, 1, 2 .. that have all arrived
            assert_eq!(drained.len(), seen.iter().take_while(|&&s| s).count());
        }
        assert_eq!(drained, (0..7).collect::<Vec<_>>(), "arrival {arrival:?}");
    }
    // a rank that never finishes holds back every later one
    let mut q = MergeQueue::new(4);
    assert!(q.put(1, 1).is_empty() && q.put(2, 2).is_empty() && q.put(3, 3).is_empty());
    assert_eq!(q.put(0, 0), vec![0, 1, 2, 3]);
}

/// After the workers are done the queue must be empty: a rank that never finished is reported by `missing`, which the block run turns into an error (TK-1125 engine speed-up, the verifier's nit).
#[test]
fn the_merge_queue_names_the_first_rank_that_never_finished() {
    use super::driver::MergeQueue;
    // an empty block has nothing to wait for
    assert_eq!(MergeQueue::<u8>::new(0).missing(), None);
    let mut q = MergeQueue::new(5);
    assert_eq!(q.missing(), Some(0));
    // ranks 0, 1 and 3, 4 finish, rank 2 is skipped: 0 and 1 drain, 3 and 4 stay filed behind it
    assert_eq!(q.put(0, 0), vec![0]);
    assert_eq!(q.put(1, 1), vec![1]);
    assert!(q.put(3, 3).is_empty() && q.put(4, 4).is_empty());
    assert_eq!(q.missing(), Some(2));
    // once the skipped rank arrives everything drains and nothing is missing
    assert_eq!(q.put(2, 2), vec![2, 3, 4]);
    assert_eq!(q.missing(), None);
}

/// TK-1125 run M: with `ln_wide` the generator keeps `ln` as asked (the caller appends `lr`), without it `ln` is clipped to `12 - lk` as in every earlier run; a wide base without `lr` is not a valid cell.
#[test]
fn the_wide_ladder_flag_lifts_the_clip_of_ln_and_only_it() {
    let mut ax = axes();
    let lv = control_levels(&ax, "ctrl-r2").unwrap();
    let ov = |ln: &str| {
        vec![
            (E8, "1".to_string()),
            (E7, ln.to_string()),
            (E6, "0.45".to_string()),
        ]
    };
    // off: clipped
    let off = ax.base_spec_ov(&lv, &ov("15")).unwrap();
    assert!(off.ends_with(";ls=0.45;lk=1;ln=11"), "{off}");
    // inside the old range the two modes give the same string, byte for byte
    let off9 = ax.base_spec_ov(&lv, &ov("9")).unwrap();
    ax.ln_wide = true;
    let on9 = ax.base_spec_ov(&lv, &ov("9")).unwrap();
    assert_eq!(off9, on9);
    // on: kept; it parses once a ratio is appended, and not without one
    for ln in [13usize, 15] {
        let on = ax.base_spec_ov(&lv, &ov(&ln.to_string())).unwrap();
        assert!(on.ends_with(&format!(";ls=0.45;lk=1;ln={ln}")), "{on}");
        assert!(parse_base(&on).is_err(), "no lr: not a cell");
        assert_eq!(
            parse_base(&format!("{on};lr=1.1"))
                .unwrap()
                .extras()
                .ladder()
                .len(),
            ln
        );
    }
    // beyond the cap of a geometric ladder the generator refuses
    assert!(ax.base_spec_ov(&lv, &ov("17")).is_err());
}

#[test]
fn the_first_touches_are_counted_from_the_fill_on_both_sides() {
    // +1 % at 20, -1 % at 30, +2 % at 40; +3 % only after the hour
    let t = [0, 10, 20, 30, 40, 50, 3_600_011];
    let up = [100.0, 99.5, 101.0, 99.0, 102.0, 102.9, 103.0];
    let down: Vec<f64> = up.iter().map(|p| 200.0 - p).collect();
    for (p, sd) in [(up.to_vec(), 1.0), (down, -1.0)] {
        // only the print, the time, the price and the side are read
        let f = Fill {
            rung: 100,
            sd,
            ie: 0,
            t_in: 0,
            p_in: 100.0,
            level: 100.0,
            centre: 100.0,
            sigma: 0.0,
            unit: 0.0,
            target: 0.0,
            sec: 0,
            kx: 0,
            t_out: 50,
            p_out: 100.0,
            how: 0,
            net: 0.0,
            mfe: 0.0,
            mae: 0.0,
            nth: 0,
            share: 0.0,
            nsame: 0,
            shape: crate::wickentry::macd::Shape::NONE,
            w: 1.0,
            m_in: f64::NAN,
            parts: 0,
            r: 0.0,
        };
        assert_eq!(super::driver::touches(&t, &p, &f), [30, 20, 40, 0], "{sd}");
    }
}

// ---------------------------------------------------------------- the job over a tape on disk: the print floor and the price steps

/// One day `.tk` of `secs.len()` prints (price x 1e8 `px[i]` at second `secs[i]` of epoch day `d`) under `root`.
fn store_day(root: &std::path::Path, sym: &str, d: i64, secs: &[u32], px: &[i64]) {
    let ticks: Vec<crate::breakout::tick::Tick> = secs
        .iter()
        .zip(px)
        .map(|(&s, &x)| crate::breakout::tick::Tick::new(x, s * 1_000, false))
        .collect();
    let raw = crate::breakout::store::encode(&ticks).unwrap();
    let qraw = vec![1_u8; secs.len()];
    let a = zstd::bulk::compress(&raw, 3).unwrap();
    let q = zstd::bulk::compress(&qraw, 3).unwrap();
    let mut file = vec![0_u8; 96];
    let size = |v: &[u8]| u32::try_from(v.len()).unwrap().to_le_bytes();
    let n = u32::try_from(secs.len()).unwrap().to_le_bytes();
    for (at, x) in [
        (0, b"TK42".to_vec()),
        (
            4,
            crate::breakout::store::STORE_VERSION.to_le_bytes().to_vec(),
        ),
        (28, n.to_vec()),
        (64, size(&raw).to_vec()),
        (68, size(&a).to_vec()),
        (76, 3_u32.to_le_bytes().to_vec()),
        (80, 10_u64.to_le_bytes().to_vec()),
        (88, size(&qraw).to_vec()),
        (92, size(&q).to_vec()),
    ] {
        for (slot, byte) in file.iter_mut().skip(at).zip(x) {
            *slot = byte;
        }
    }
    file.extend(a);
    file.extend(q);
    let coin = root.join(sym);
    std::fs::create_dir_all(&coin).unwrap();
    let date = crate::breakout::xgrid::xcols::date_of_day(d);
    std::fs::write(coin.join(format!("{sym}-{date}.tk")), file).unwrap();
}

/// One blow cell through `run_coin_job` over `n` prints a second apart from the window's start (100 with a fall of 10 % for 20 prints
/// in the middle), the price steps `ticks` given: the job's (windows run, windows short of prints) and the blow orders' prices.
/// The blow alone (`ba=1`) and the same blow beside the ladder.
const FREE: &str = "r2:10:p15:a0.2@1:0:1:0:1440:0;np=1;topn=0;rg=1000000000;be=4;bo=0.5;ba=1";
const BESIDE: &str = "r2:10:p15:a0.2@1:0:1:0:1440:0;np=1;topn=0;rg=1000000000;be=4;bo=0.5";

fn tape_job(
    name: &str,
    n: usize,
    ticks: Option<crate::wickentry::io::DaySteps>,
) -> ((u64, u64), Vec<f64>) {
    let (st, prices) = tape_job_of(name, n, ticks, &[FREE], (0, None));
    ((st.0, st.1), prices.concat())
}

fn tape_job_of(
    name: &str,
    n: usize,
    ticks: Option<crate::wickentry::io::DaySteps>,
    bases: &[&str],
    ends: (i64, Option<i64>),
) -> ((u64, u64, u64), Vec<Vec<f64>>) {
    let root = tmp(name);
    let day = WIN1.0.div_euclid(86_400_000);
    let from = u32::try_from((WIN1.0 - day * 86_400_000) / 1_000).unwrap();
    let secs: Vec<u32> = (0..u32::try_from(n).unwrap()).map(|k| from + k).collect();
    let px: Vec<i64> = (0..n)
        .map(|k| {
            if (n / 2..n / 2 + 20).contains(&k) {
                9_000_000_000
            } else {
                10_000_000_000 + i64::try_from(k % 2).unwrap() * 1_000_000
            }
        })
        .collect();
    store_day(&root, "TESTUSDT", day, &secs, &px);
    let cells: Vec<(u32, String, _)> = bases
        .iter()
        .zip(0u32..)
        .map(|(b, i)| (i, String::new(), parse_base(b).unwrap()))
        .collect();
    let plan = plan_cells(&cells).unwrap();
    let blocks = parse_blocks("2026-09:2026-09-20:2026-09-30").unwrap();
    let phases = [0i64];
    let jc = JobCtx {
        plan: &plan,
        root: &root,
        phases: &phases,
        blocks: &blocks,
        ms1: blocks.last().map_or(0, |b| b.t_hi()),
        bi: 0,
        dump_pos: false,
        marks_ms0: Some(blocks.first().map_or(0, |b| b.t_lo())),
        dump: true,
        overlays: false,
        dump_bars: false,
        last_day: Some(day + ends.0),
        run_last: ends.1.map(|x| day + x),
        lot_drop: None,
        mark_rows: None,
    };
    let win = Win {
        coin: 1,
        d: WIN1.0,
        wend: WIN1.1,
        src: 0,
        dfl: DFL,
    };
    let mut ctx = ctx_of(Vec::new(), Vec::new(), vec![win]);
    ctx.ticks = ticks;
    let (cps, st) = run_coin_job(&jc, &ctx, 1);
    let prices = cps
        .iter()
        .map(|c| c.bo.iter().map(|b| b.o.price).collect())
        .collect();
    let out = ((st.wins[0], st.wins[2], st.wins_free_only), prices);
    std::fs::remove_dir_all(&root).unwrap();
    out
}

#[test]
fn a_cell_without_a_ladder_has_no_minimum_of_prints_and_a_ladder_cell_beside_it_still_skips() {
    let (st, prices) = tape_job_of("thin-both", 999, None, &[FREE, BESIDE], (0, None));
    assert_eq!(st, (0, 1, 1));
    assert!(!prices[0].is_empty() && prices[1].is_empty(), "{prices:?}");
    let (st, prices) = tape_job_of("full-both", 1_000, None, &[FREE, BESIDE], (0, None));
    assert_eq!(st, (1, 0, 0));
    assert!(!prices[0].is_empty() && !prices[1].is_empty(), "{prices:?}");
    // under ten prints: no panic, the window is still counted short
    let (st, _) = tape_job_of("thin-eight", 8, None, &[FREE, BESIDE], (0, None));
    assert_eq!(st, (0, 1, 1));
}

#[test]
fn a_cell_without_a_ladder_reads_past_its_block_up_to_the_runs_last_day() {
    // the block's last day is the day before the window: the ladder cell's rule drops it
    let (st, prices) = tape_job_of("cut-one", 1_000, None, &[FREE, BESIDE], (-1, Some(0)));
    assert_eq!(st, (0, 0, 1));
    assert!(!prices[0].is_empty() && prices[1].is_empty(), "{prices:?}");
    // the run ends there too: nobody reads it
    let (st, prices) = tape_job_of("cut-none", 1_000, None, &[FREE], (-1, Some(-1)));
    assert_eq!((st.2, prices.concat().len()), (0, 0));
}

#[test]
fn a_window_of_fewer_than_1000_prints_is_skipped_and_counted() {
    assert_eq!(tape_job("floor-999", 999, None).0, (0, 1));
    assert_eq!(tape_job("floor-1000", 1_000, None).0, (1, 0));
}

#[test]
fn the_job_rounds_to_the_step_of_the_step_file() {
    let day = WIN1.0.div_euclid(86_400_000);
    let steps = crate::wickentry::io::DaySteps::from([(day, 7.0)]);
    let (_, from_prints) = tape_job("step-prints", 2_000, None);
    let (_, from_file) = tape_job("step-file", 2_000, Some(steps));
    let in_sevens = |p: f64| (p / 7.0 - (p / 7.0).round()).abs() < 1e-9;
    assert!(!from_prints.is_empty() && !from_file.is_empty());
    assert!(from_file.iter().all(|&p| in_sevens(p)), "{from_file:?}");
    assert!(
        !from_prints.iter().all(|&p| in_sevens(p)),
        "{from_prints:?}"
    );
}
