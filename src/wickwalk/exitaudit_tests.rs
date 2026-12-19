//! Tests of `exitaudit.rs` (TK-1125, В-345): the gap and its categories, the bands, the adverse excursion, the return of a fill, the causal history of a coin, and a join of a tiny walk end to end.

use super::cache::WinCache;
use super::exitarith::{first_beyond, removal, t1_cell, trigger_time};
use super::exitaudit::{
    adverse, band_of, build_part, category, class_of, classify, gap_bps, parse_eps, parse_fills,
    returned, Class, FillRet, History, Tsv, DIST_EDGES, FALL_EDGES,
};
use std::collections::HashMap;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn gap_and_category_by_side() {
    // a long that exits 1 % under its entry, a short that exits 1 % over its entry: both lose
    assert!(close(gap_bps(1.0, 100.0, 99.0), -100.0));
    assert!(close(gap_bps(-1.0, 100.0, 101.0), -100.0));
    assert!(close(gap_bps(-1.0, 100.0, 99.0), 100.0));
    assert_eq!(category(-0.0001), 0);
    assert_eq!(category(0.0), 1);
    assert_eq!(category(2.0), 1);
    assert_eq!(category(3.0), 2);
}

#[test]
fn bands_of_the_fixed_edges() {
    assert_eq!(band_of(0.1, &FALL_EDGES), 0);
    assert_eq!(band_of(0.25, &FALL_EDGES), 1);
    assert_eq!(band_of(0.49, &FALL_EDGES), 1);
    assert_eq!(band_of(0.5, &FALL_EDGES), 2);
    assert_eq!(band_of(9.0, &FALL_EDGES), FALL_EDGES.len());
    assert_eq!(band_of(f64::NAN, &FALL_EDGES), FALL_EDGES.len() + 1);
    assert_eq!(band_of(99.0, &DIST_EDGES), 0);
    assert_eq!(band_of(800.0, &DIST_EDGES), 4);
}

#[test]
fn adverse_is_capped_at_the_end_and_starts_at_the_first_fill() {
    let t = [0i64, 10, 20, 30, 40];
    let p = [90.0, 100.0, 99.0, 98.0, 101.0];
    // the print at t = 0 is before the first fill (t0 = 10): not read, although it is lower
    let (a, ta, pa) = adverse(1.0, 100.0, &t, &p, 10, 40);
    assert!(close(a, 2.0) && ta == 30 && close(pa, 98.0));
    // capped at the exit time 20: the low of 98 comes later and is not seen
    let (a, ta, _) = adverse(1.0, 100.0, &t, &p, 10, 20);
    assert!(close(a, 1.0) && ta == 20);
    // a short is hurt by a rise
    let (a, _, pa) = adverse(-1.0, 100.0, &t, &p, 10, 40);
    assert!(close(a, 1.0) && close(pa, 101.0));
    // the tape never goes against the side: zero at the first fill's own time and price
    let (a, ta, pa) = adverse(1.0, 90.0, &t, &p, 10, 40);
    assert!(close(a, 0.0) && ta == 10 && close(pa, 90.0));
}

#[test]
fn returned_reads_only_after_the_fill_and_needs_the_horizon() {
    let t = [0i64, 50, 100, 130];
    // long, in at 98, decision centre 100: the target is 99
    let p = [99.5, 98.5, 99.0, 98.0];
    // the print at t_in itself (99.5) is not read; 99.0 at t = 100 is
    assert_eq!(returned(1.0, 98.0, 100.0, &t, &p, 0, 120), Some(true));
    let p2 = [99.5, 98.5, 98.9, 98.0];
    assert_eq!(returned(1.0, 98.0, 100.0, &t, &p2, 0, 120), Some(false));
    // the tape ends before t_in + n: not eligible
    assert_eq!(returned(1.0, 98.0, 100.0, &t[..3], &p[..3], 0, 120), None);
    // a short in at 102, centre 100: the target is 101; touching it counts
    let ps = [100.0, 101.5, 101.0, 102.0];
    assert_eq!(returned(-1.0, 102.0, 100.0, &t, &ps, 0, 120), Some(true));
}

#[test]
fn history_counts_only_fills_whose_outcome_is_known_before_the_time() {
    let h = History::new(vec![
        FillRet {
            t_in: 200_000,
            ret: Some(false),
        },
        FillRet {
            t_in: 0,
            ret: Some(true),
        },
        FillRet {
            t_in: 100_000,
            ret: Some(true),
        },
        FillRet {
            t_in: 300_000,
            ret: None,
        },
    ]);
    // the fill at 0 resolves at 120 000: strictly before the asked time only
    assert_eq!(h.at(120_000), (0, 0));
    assert_eq!(h.at(120_001), (1, 1));
    assert_eq!(h.at(220_001), (2, 2));
    assert_eq!(h.at(320_001), (3, 2));
    // the fill that never reached its horizon is never eligible
    assert_eq!(h.at(9_000_000), (3, 2));
    assert_eq!(History::new(vec![]).at(5), (0, 0));
}

#[test]
fn class_needs_five_earlier_fills_and_half_returned() {
    assert_eq!(class_of(4, 4).0, Class::Unknown);
    assert!(class_of(4, 4).1.is_nan());
    assert_eq!(class_of(5, 2).0, Class::Stick);
    assert_eq!(class_of(5, 3).0, Class::Spike);
    assert_eq!(class_of(6, 3).0, Class::Spike);
    assert!(close(class_of(6, 3).1, 0.5));
}

/// A window of one coin: prints every 10 s for 400 s, the price 100 at 0, 98 from 10 s, 95 from 70 s, 99 from 200 s, 100 from 310 s; the centre 100 for 60 s, then 97.
fn tiny_window() -> WinCache {
    let t: Vec<i64> = (0..=40).map(|i| i * 10_000).collect();
    let p: Vec<f64> = (0..=40)
        .map(|i| match i {
            0 => 100.0,
            1..=6 => 98.0,
            7..=19 => 95.0,
            20..=30 => 99.0,
            _ => 100.0,
        })
        .collect();
    let c: Vec<f64> = (0..=400)
        .map(|s| if s < 60 { 100.0 } else { 97.0 })
        .collect();
    WinCache {
        coin: 0,
        d: 1000.0,
        wend: 400_000.0,
        src: 0.0,
        w0: 0,
        tick: 0.01,
        k0: 0,
        t,
        p,
        y: vec![0.0; 401],
        c,
        sg: vec![0.0; 401],
    }
}

fn eps_text(n_fills: usize) -> String {
    format!(
        "ep\tsym\tsd\tt_open\tt_close\tn_fills\tmax_size\tavg_in\tavg_out\tusd\thow\tn_forced\tn_stop\n0\tXUSDT\t1\t10000\t200000\t{n_fills}\t1000\t98\t97\t-1\t0\t0\t0\n"
    )
}

fn fills_text() -> String {
    let mut s = String::from("sym\tD\tsrc\tie\tt_in\tt_out\tsd\trung\trungm\tlevel\tcentre\tp_in\tp_out\thow\tnet_bps\tusd\tmult\tmfe\tmae\tep\n");
    s.push_str(
        "XUSDT\t1000\t1\t1\t10000\t200000\t1\t8\t12\t98\t100\t98\t97\t0\t-100\t-0.5\t1\t0\t0\t0\n",
    );
    s.push_str(
        "XUSDT\t1000\t1\t4\t40000\t200000\t1\t9\t16\t98\t100\t98\t97\t0\t-100\t-0.5\t1\t0\t0\t0\n",
    );
    s
}

#[test]
fn a_tiny_position_is_joined_end_to_end() {
    let eps = parse_eps(&Tsv::parse(&eps_text(2)).unwrap()).unwrap();
    let fl = parse_fills(&Tsv::parse(&fills_text()).unwrap()).unwrap();
    let coin_of: HashMap<String, u32> = [("XUSDT".to_string(), 0u32)].into_iter().collect();
    let mut out = build_part("A", &eps, &fl, &[tiny_window()], &coin_of).unwrap();
    assert_eq!(out.pos.len(), 1);
    assert_eq!(out.t_open_eq, 1);
    {
        let p = out.pos.first().unwrap();
        // the exit 97 against the average entry 98 on a long: 102 bps under
        assert!(close(p.gap, (97.0 - 98.0) / 98.0 * 1e4));
        assert_eq!(category(p.gap), 0);
        assert!(p.all_target);
        // the worst move from the first fill's 98 is the print of 95 at 70 s: inside the first minute (to 70 s, inclusive)
        assert!(close(p.fall[0], 3.0 / 98.0 * 100.0));
        assert!(close(p.fall[2], 3.0 / 98.0 * 100.0));
        assert!(close(p.fall_full, 3.0 / 98.0 * 100.0));
        assert!(close(p.t_low_s, 60.0));
        // the centre at the first fill's reading second (10 000 − 4 ms → second 9) is 100: the entry sits 2 / 98 under it
        assert!(close(p.dk_fill, 2.0 / 98.0 * 1e4));
        assert!(close(p.dk_dec, 2.0 / 98.0 * 1e4));
        // the exit target is the centre at 200 s: 97, three points under the centre of the first fill
        assert!(close(p.c_exit, 97.0));
        assert!(close(p.c_drop, 3.0 / 98.0 * 1e4));
        // the live centre sits under the average entry 98 from second 60 on; the first fill reads second 9: 51 s
        assert!(close(p.t_cross_s, 51.0));
        // T1: the floor 98 + 2.8 bps, tick-rounded up = 98.03; the tape prints 99 at the base exit second itself
        assert!(p.t1.iter().all(|r| r.touched));
        assert_eq!(p.t1.first().and_then(|r| r.ret_ms), Some(0));
        // T3: Dk 204 bps at the first fill: fires at 100 and 200 only; the lot at 40 s is filled after the first one and would be removed
        let t3 = p.t3;
        assert!(t3
            .first()
            .is_some_and(|a| a.fired && a.n_rm == 1 && close(a.usd_rm, -0.5)));
        assert!(t3.get(1).is_some_and(|a| a.fired && a.n_rm == 1));
        assert!(t3.get(2).is_some_and(|a| !a.fired));
        // T2: a 2 % fall inside the first minute fires at 70 s, after both lots: nothing to remove
        assert!(p.t2.get(2).is_some_and(|a| a.fired && a.n_rm == 0));
    }
    // the first fill did not return half way (99) within 120 s, the second neither
    assert!(out.fills.iter().all(|(_, f)| f.ret == Some(false)));
    classify(&mut out.pos, out.fills);
    let p = out.pos.first().unwrap();
    assert_eq!(p.class, Class::Unknown);
    assert_eq!(p.past_n, 0);
}

#[test]
fn a_position_whose_fills_do_not_add_up_stops_the_run() {
    let eps = parse_eps(&Tsv::parse(&eps_text(3)).unwrap()).unwrap();
    let fl = parse_fills(&Tsv::parse(&fills_text()).unwrap()).unwrap();
    let coin_of: HashMap<String, u32> = [("XUSDT".to_string(), 0u32)].into_iter().collect();
    assert!(build_part("A", &eps, &fl, &[tiny_window()], &coin_of).is_err());
    // a fill whose window is not in the cache stops the run too
    let mut w = tiny_window();
    w.d = 2000.0;
    let eps2 = parse_eps(&Tsv::parse(&eps_text(2)).unwrap()).unwrap();
    assert!(build_part("A", &eps2, &fl, &[w], &coin_of).is_err());
}

#[test]
fn first_beyond_needs_more_than_half_a_tick_on_the_side() {
    let t = [0i64, 10, 20, 30];
    let p = [100.0, 99.0, 101.0, 102.0];
    assert_eq!(first_beyond(1.0, 100.0, 0.005, &t, &p, 5), Some(20));
    assert_eq!(first_beyond(1.0, 100.0, 0.005, &t, &p, 25), Some(30));
    assert_eq!(first_beyond(1.0, 103.0, 0.005, &t, &p, 0), None);
    // a print exactly at the level is not through it
    assert_eq!(first_beyond(1.0, 100.0, 0.005, &t, &p, 0), Some(20));
    // a short exits downward
    assert_eq!(first_beyond(-1.0, 99.5, 0.005, &t, &p, 0), Some(10));
}

#[test]
fn trigger_is_the_first_print_in_the_window_that_reaches_the_fall() {
    let t = [0i64, 10, 20, 30];
    let p = [100.0, 99.5, 98.9, 97.0];
    assert_eq!(trigger_time(1.0, 100.0, 1.0, &t, &p, 0, 30), Some(20));
    // capped at the window end: the print at 20 is outside
    assert_eq!(trigger_time(1.0, 100.0, 1.0, &t, &p, 0, 15), None);
    // prints before the first fill are not read
    assert_eq!(trigger_time(1.0, 100.0, 1.0, &t, &p, 25, 30), Some(30));
}

#[test]
fn removal_takes_the_lots_after_the_latency_only() {
    let lots = [
        (0i64, -1.0),
        (100, -2.0),
        (104, -4.0),
        (105, -3.0),
        (5000, -5.0),
    ];
    let a = removal(&lots, Some(100));
    // 104 is still filled (the cancel arrives 4 ms after the trigger), 105 and 5000 are removed
    assert!(a.fired && a.n_rm == 2 && close(a.usd_rm, -8.0));
    let n = removal(&lots, None);
    assert!(!n.fired && n.n_rm == 0);
}

#[test]
fn t1_counts_the_return_the_forced_close_and_the_joining_fills() {
    let others = [
        (150i64, 1.0, -1.5),
        (120, -1.0, -9.0),
        (50, 1.0, -7.0),
        (300, 1.0, -2.0),
    ];
    // returns: the floor 100.03 is passed at 300
    let t = [100i64, 200, 300];
    let p = [99.0, 100.02, 100.5];
    let r = t1_cell(1.0, 100.0, 2, 0.0, 2.8, 0.01, &t, &p, 100, &others);
    assert!(r.touched && r.ret_ms == Some(200));
    assert!((r.t1_usd - 0.02).abs() < 1e-6);
    // joining: the same side, after the base exit, up to the return (150 and 300 are; 120 is the other side, 50 is before)
    assert_eq!(r.adds_n, 2);
    assert!(close(r.adds_usd, -3.5));
    // never returns: marked at the last print, maker in 1.4, taker out 3.5
    let p2 = [99.0, 99.5];
    let r2 = t1_cell(1.0, 100.0, 2, 0.0, 2.8, 0.01, &t[..2], &p2, 100, &others);
    assert!(r2.ret_ms.is_none() && r2.forced_ms == 100);
    assert!((r2.t1_usd - 1000.0 * (-50.0 - 1.4 - 3.5) / 1e4).abs() < 1e-9);
    // the joining fill at 150 is inside the window, 300 is after its end
    assert_eq!(r2.adds_n, 1);
    assert!(close(r2.adds_usd, -1.5));
}
