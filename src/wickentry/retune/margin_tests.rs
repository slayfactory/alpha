//! Tests of the margin label (`retune::margin`, TK-1125 run J): the isolated line at `1 / L - mmr`, the lots closed before / not yet entered at the liquidation second, the cross line over the portfolio, the block bookkeeping.

use super::margin::{gmt4, label, theta, MarginOut};
use crate::wickentry::marks::{MarkRun, PortSeries};
use crate::wickwalk::kernel::POS;
use crate::wickwalk::mtm::MK_BPS;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// One long lot of a position: `adv[i]` = its adverse move (a share of its notional) at the worst print of second `s_in + i`; the mark carries the entry fee as the engine's marks do.
fn lot(coin: u16, pos: u32, s_in: i64, adv: &[f64], net: f64) -> MarkRun {
    let fee = MK_BPS * 1e-4 * POS;
    let w: Vec<f64> = adv.iter().map(|a| -a * POS - fee).collect();
    MarkRun {
        coin,
        pos,
        blk: 0,
        sd: 1.0,
        s_in,
        s_out: s_in + i64::try_from(adv.len()).unwrap(),
        u: w.clone(),
        w,
        net_usd: net,
    }
}

fn series(n: usize, mk: &[MarkRun]) -> PortSeries {
    let mut ps = PortSeries::new(n);
    for r in mk {
        ps.add(r);
    }
    ps
}

fn run(mk: &[MarkRun], n: usize, spans: &[(usize, usize)], d0: f64) -> MarginOut {
    label(mk, &series(n, mk), 1_000_000, spans, d0)
}

#[test]
fn the_isolated_lines_are_one_over_l_minus_one_percent() {
    assert!(near(theta(2), 0.49) && near(theta(5), 0.19) && near(theta(10), 0.09));
    assert!((theta(3) - 0.323_333_333).abs() < 1e-8);
}

/// One lot, adverse move 0 / 5 / 10 / 25 / 20 / 0 %: 10x (9 %) is crossed at the third second, 5x (19 %) at the fourth, 3x (32.3 %) and 2x (49 %) never; the result is `-(1 / L - mmr) x notional`.
#[test]
fn a_lot_is_liquidated_when_its_adverse_move_reaches_the_line() {
    let mk = [lot(7, 1, 0, &[0.0, 0.05, 0.10, 0.25, 0.20, 0.0], 3.0)];
    let o = run(&mk, 100, &[(0, 50), (50, 100)], 10_000.0);
    assert_eq!(o.pos.len(), 1);
    let p = &o.pos[0];
    assert_eq!((p.coin, p.lots, p.block), (7, 1, 0));
    assert!(near(p.worst_move, 0.25) && near(p.net_usd, 3.0) && near(p.notional_max, 500.0));
    assert!(near(p.exit_pct, 100.0 * 3.0 / 500.0));
    assert_eq!(p.t_worst_ms, 1_000_000 + 3_000);
    assert!(p.liq[..4].iter().all(Option::is_none)); // A1, A2.5, B2, B3
    assert!(near(p.liq[4].unwrap(), -0.19 * 500.0)); // B5
    assert!(near(p.liq[5].unwrap(), -0.09 * 500.0)); // B10
    assert_eq!((o.blocks[0].n_pos, o.blocks[0].n_beyond), (1, [0, 0]));
}

/// The block bookkeeping of the same lot: B5 is iso index 2 (L = 5), B10 index 3.
#[test]
fn the_label_moves_the_stored_net_out_and_the_liquidation_loss_in() {
    let mk = [lot(7, 1, 0, &[0.0, 0.05, 0.10, 0.25, 0.20, 0.0], 3.0)];
    let o = run(&mk, 100, &[(0, 50), (50, 100)], 10_000.0);
    let b = &o.blocks[0];
    // iso[0] 2x, iso[1] 3x: no label; iso[2] 5x and iso[3] 10x
    assert_eq!(
        (b.iso[0].n, b.iso[1].n, b.iso[2].n, b.iso[3].n),
        (0, 0, 1, 1)
    );
    assert!(near(b.iso[2].net_usd, 3.0) && near(b.iso[2].liq_usd, -95.0));
    assert!(near(b.iso[2].delta_usd, -3.0 - 95.0));
    assert!(near(b.iso[3].liq_usd, -45.0) && near(b.iso[3].delta_usd, -3.0 - 45.0));
    // the second block holds nothing
    assert_eq!(o.blocks[1].n_pos, 0);
}

/// A position of three lots: lot A closes (+4) before the liquidation second and keeps its net, lot B is open then (-10, exit in the next block), lot C would enter later (+2): not traded.
#[test]
fn lots_closed_before_stay_and_lots_not_yet_entered_are_dropped() {
    let a = lot(1, 1, 0, &[0.0, 0.02], 4.0);
    let b = lot(1, 1, 1, &[0.04, 0.10, 0.30, 0.30, 0.0, 0.0], -10.0);
    let c = lot(1, 1, 5, &[0.0, 0.0, 0.0, 0.0], 2.0);
    let mk = [a, b, c];
    let o = run(&mk, 100, &[(0, 6), (6, 100)], 10_000.0);
    assert_eq!(o.pos.len(), 1);
    let p = &o.pos[0];
    assert_eq!((p.lots, p.block), (3, 1)); // closes at second 9, in the second block
    assert!(near(p.net_usd, 4.0 - 10.0 + 2.0));
    // the position's move at second 2: lot B alone, 10 %: 10x line (9 %) first; at second 3: 30 %: 5x line (19 %)
    assert!(near(p.liq[5].unwrap(), 4.0 - 0.09 * 500.0));
    assert!(near(p.liq[4].unwrap(), 4.0 - 0.19 * 500.0));
    assert!(p.liq[3].is_none() && p.liq[2].is_none()); // 3x (32.3 %) and 2x (49 %) are never reached: the move peaks at 30 %
                                                       // 5x: the loss is booked at second 3 (block 0); B's -10 and C's +2 leave block 1
    let (b0, b1) = (&o.blocks[0].iso[2], &o.blocks[1].iso[2]);
    assert!(near(b0.delta_usd, -0.19 * 500.0));
    assert!(near(b1.delta_usd, 10.0 - 2.0));
    assert_eq!((b0.n, b1.n), (0, 1)); // counted in the block of the close
    assert!(near(b1.net_usd, -4.0) && near(b1.liq_usd, 4.0 - 95.0));
}

/// Two coins open at once, the account at 1 000 $: at second 2 the marks sum to -985 $, equity 15 $ against a margin of 25 $ (2.5 % of 1 000 $) and 10 $ (1 %): only the 2.5 % line is crossed; both open positions are labelled, the third (later) is not.
#[test]
fn a_cross_breach_labels_every_position_open_at_that_second() {
    let fee = MK_BPS * 1e-4 * POS;
    let x = lot(1, 1, 0, &[0.0, 0.2, (480.0 - fee) / POS, 0.0], 1.0);
    let y = lot(2, 1, 0, &[0.0, 0.2, (505.0 - fee) / POS, 0.0], -2.0);
    let z = lot(3, 1, 10, &[0.0, 0.0], 5.0);
    let mk = [x, y, z];
    let o = run(&mk, 100, &[(0, 100)], 1_000.0);
    let b = &o.blocks[0];
    assert_eq!(o.pos.len(), 2);
    let (c1, c25) = (&b.cross[0], &b.cross[1]);
    assert_eq!((c1.breach_s, c1.lab.n), (0, 0));
    assert_eq!((c25.breach_s, c25.lab.n), (1, 2));
    assert_eq!(c25.first_unix_s, 1_000 + 2);
    assert!(near(c25.worst_equity, 15.0) && near(c25.worst_loss_usd, 985.0));
    // each position's result = its marks at that second (its lot is still open: nothing closed before)
    let by_coin = |c: u16| o.pos.iter().find(|p| p.coin == c).unwrap();
    assert!(near(by_coin(1).liq[1].unwrap(), -480.0) && near(by_coin(2).liq[1].unwrap(), -505.0));
    assert!(by_coin(1).liq[0].is_none());
    // delta: both lots' stored nets (1 and -2, exit at second 4 in block 0) leave and their marks come in
    assert!(near(c25.lab.delta_usd, (-1.0 - 480.0) + (2.0 - 505.0)));
    assert!(near(b.eq_min, 15.0));
    assert!(b.ratio_min < 0.025);
    // without a breach the account-level fields stay empty
    let quiet = run(
        &[lot(1, 1, 0, &[0.0, 0.1, 0.0], 1.0)],
        100,
        &[(0, 100)],
        10_000.0,
    );
    assert_eq!(quiet.blocks[0].cross[0].breach_s, 0);
    assert_eq!(quiet.blocks[0].cross[0].first_unix_s, -1);
    assert!(quiet.blocks[0].cross[0].worst_equity.is_nan());
}

/// F1 (TK-1125): `pos` restarts at 1 in every coin job and there is one job per calendar block, so one coin can carry position 1 in block 0 and position 1 in block 1; they are two positions, each closed in its own block,
/// never one position from the first entry to the last exit (the merged key `(coin, pos)` gave one position of two months and the isolated lines were read over both).
#[test]
fn the_same_pos_id_of_one_coin_in_two_blocks_is_two_positions() {
    let mut a = lot(5, 1, 10, &[0.0, 0.30, 0.0], 2.0); // block 0: 30 % adverse, 5x (19 %) crossed, 3x (32.3 %) not
    a.blk = 0;
    let mut b = lot(5, 1, 60, &[0.0, 0.10, 0.0], -1.0); // block 1: 10 %, only 10x (9 %) crossed
    b.blk = 1;
    let o = run(&[a, b], 100, &[(0, 50), (50, 100)], 10_000.0);
    assert_eq!(o.pos.len(), 2);
    assert_eq!((o.pos[0].block, o.pos[0].lots), (0, 1));
    assert_eq!((o.pos[1].block, o.pos[1].lots), (1, 1));
    // no position spans the block boundary
    let blk_of_ms = |ms: i64| usize::from(ms / 1000 >= 1_050); // series origin 1 000 s, the boundary at second 50
    assert!(o
        .pos
        .iter()
        .all(|p| blk_of_ms(p.t_open_ms) == p.block && blk_of_ms(p.t_close_ms) == p.block));
    assert!(near(o.pos[0].net_usd, 2.0) && near(o.pos[1].net_usd, -1.0));
    assert!(near(o.pos[0].worst_move, 0.30) && near(o.pos[1].worst_move, 0.10));
    assert_eq!((o.blocks[0].n_pos, o.blocks[1].n_pos), (1, 1));
    // 5x: only block 0's position; 10x: both, each booked in its own block
    assert_eq!((o.blocks[0].iso[2].n, o.blocks[1].iso[2].n), (1, 0));
    assert_eq!((o.blocks[0].iso[3].n, o.blocks[1].iso[3].n), (1, 1));
    // the merged key would have been one position of two lots in block 1 with a 30 % move
    let mut m = lot(5, 1, 10, &[0.0, 0.30, 0.0], 2.0);
    m.blk = 1;
    let mut n = lot(5, 1, 60, &[0.0, 0.10, 0.0], -1.0);
    n.blk = 1;
    assert_eq!(
        run(&[m, n], 100, &[(0, 50), (50, 100)], 10_000.0).pos.len(),
        1
    );
}

#[test]
fn a_position_that_closes_after_the_last_block_is_not_counted() {
    let mk = [lot(1, 1, 90, &[0.5; 20], 1.0)]; // seconds 90 .. 110, the series ends at 100
    let o = run(&mk, 100, &[(0, 100)], 10_000.0);
    assert_eq!(o.blocks[0].n_pos, 0);
    assert!(o.pos.is_empty());
}

#[test]
fn the_time_is_gmt_plus_four() {
    assert_eq!(gmt4(0), "1970-01-01 04:00:00");
    assert_eq!(gmt4(86_400_000 - 1_000), "1970-01-02 03:59:59");
}
