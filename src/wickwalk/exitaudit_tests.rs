//! Tests of `exitaudit.rs` (TK-1125, В-345): the gap and its categories, the bands, the adverse excursion, the return of a fill, the causal history of a coin, and a join of a tiny walk end to end.

use super::cache::WinCache;
use super::exitarith::{first_beyond, removal, t1_cell, trigger_time};
use super::exitaudit::{
    adverse, band_of, build_part, category, class_of, classify, gap_bps, parse_eps, parse_fills,
    returned, Class, FillRet, History, Tsv, DIST_EDGES, FALL_EDGES,
};
use super::exitwin::{
    build_windows, cell_real, controls, removal_of, Win, NCELL, NTRIG, REFUSE_ALL,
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

fn win(sym: &str, t_first: i64, fills: &[(i64, f64)], pos_open: &[i64]) -> Win {
    Win {
        sym: sym.to_string(),
        t_first,
        fills: fills.to_vec(),
        pos_open: pos_open.to_vec(),
        ev: [None; NCELL],
    }
}

#[test]
fn window_removal_drops_every_fill_after_the_latency_and_counts_the_stay() {
    // fills at 0, 3 (inside lat after a trigger at 0: stays), 10 (removed), 5000 (a later position: gone whole)
    let w = win(
        "X",
        0,
        &[(0, 1.0), (3, 2.0), (10, 4.0), (5000, 8.0)],
        &[0, 5000],
    );
    let r = removal_of(&w, 0);
    assert_eq!((r.n, r.stay, r.gone), (2, 1, 1));
    assert!(close(r.usd, 12.0));
    // a trigger after the last fill removes nothing
    let r = removal_of(&w, 6000);
    assert_eq!((r.n, r.stay, r.gone), (0, 0, 0));
    // the refusal of a window removes every fill and every position
    let r = removal_of(&w, REFUSE_ALL);
    assert_eq!((r.n, r.stay, r.gone), (4, 0, 2));
    assert!(close(r.usd, 15.0));
}

#[test]
fn the_window_trigger_is_the_earliest_of_its_positions_and_t4_refuses_the_whole_window() {
    let eps = parse_eps(&Tsv::parse(&eps_text(2)).unwrap()).unwrap();
    let fl = parse_fills(&Tsv::parse(&fills_text()).unwrap()).unwrap();
    let coin_of: HashMap<String, u32> = [("XUSDT".to_string(), 0u32)].into_iter().collect();
    let mut out = build_part("A", &eps, &fl, &[tiny_window()], &coin_of).unwrap();
    classify(&mut out.pos, out.fills);
    let wins = build_windows(&out.pos, &fl);
    assert_eq!(wins.len(), 1);
    let w = wins.first().unwrap();
    assert_eq!(w.fills.len(), 2);
    assert_eq!(w.pos_open.len(), 1);
    // T3 cells (index 9 + k): Dk 204 bps fires at the first fill for 100 and 200 only, offset 0 from the window's first fill
    assert_eq!(w.ev.get(NTRIG - 4).copied().flatten(), Some(0));
    assert_eq!(w.ev.get(NTRIG - 3).copied().flatten(), Some(0));
    assert_eq!(w.ev.get(NTRIG - 2).copied().flatten(), None);
    // the coin has no earlier fills: class unknown, T4 never refuses it
    assert!(w.ev.iter().skip(NTRIG).all(|e| e.is_none()));
    // the removal agrees with the per-position lot arithmetic: the second lot is removed, the first stays
    let r = cell_real(&wins, NTRIG - 4);
    assert_eq!((r.fired, r.rm.n), (1, 1));
}

#[test]
fn the_controls_are_reproducible_and_give_nothing_for_a_cell_that_never_fired() {
    let mut a = win("X", 0, &[(0, 1.0), (10, 4.0), (20, 2.0)], &[0]);
    let mut b = win("X", 100_000, &[(100_000, -3.0), (100_010, 5.0)], &[100_000]);
    let c = win("X", 200_000, &[(200_000, 1.5), (200_010, 1.0)], &[200_000]);
    if let Some(e) = a.ev.get_mut(0) {
        *e = Some(0);
    }
    if let Some(e) = b.ev.get_mut(0) {
        *e = Some(5);
    }
    let wins = vec![a, b, c];
    let k1 = controls(&wins, "A");
    let k2 = controls(&wins, "A");
    assert_eq!(k1.len(), NCELL);
    let (r1, r4) = k1.first().copied().flatten().unwrap();
    let (s1, s4) = k2.first().copied().flatten().unwrap();
    assert!(close(r1.mean, s1.mean) && close(r4.p5, s4.p5));
    assert!(k1.get(1).is_some_and(Option::is_none));
    // a rotation of two fired flags over three windows draws removed sums from the three windows' own lots
    assert!(r4.mean.is_finite() && r1.mean.is_finite());
}

use super::cache::WinCache as Wc;
use super::exitcarry::{
    carry, delayed_centre_exit, floor_of, r1p_draw, r1p_prepare, r1p_table, r1p_usd, walk_tapes,
    Start, Tape, Touched,
};

fn cwin(c: f64) -> Wc {
    Wc {
        coin: 0,
        d: 0.0,
        wend: 0.0,
        src: 0.0,
        w0: 0,
        tick: 0.01,
        k0: 0,
        t: (0..400).map(|i| i * 100).collect(),
        p: (0..400)
            .map(|i| {
                if i < 100 {
                    99.5
                } else if i < 200 {
                    99.3
                } else {
                    100.02
                }
            })
            .collect(),
        y: vec![0.0; 40],
        c: vec![c; 40],
        sg: vec![0.0; 40],
    }
}

const START: Start = Start {
    last_price: 99.0,
    mae_usd: -1.0,
};

#[test]
fn a_carried_position_exits_at_the_floor_on_a_later_window_or_stays_open_marked_to_market() {
    // a long entered at 100: floor 100 + 2.8 bps = 100.03 (tick-rounded up)
    assert!((floor_of(1.0, 100.0, 0.0, 0.01) - 100.03).abs() < 1e-9);
    let (t1, p1, c1) = ([1_000_000i64, 1_001_000], [99.0f64, 98.0], [50.0f64; 4]);
    let (t2, p2, c2) = ([4_000_000i64, 4_001_000], [99.5f64, 100.04], [50.0f64; 4]);
    let later = [
        Tape {
            t: &t1,
            p: &p1,
            c: &c1,
            w0: 1_000_000,
        },
        Tape {
            t: &t2,
            p: &p2,
            c: &c2,
            w0: 4_000_000,
        },
    ];
    let c = carry(1.0, 100.0, 1, 0.0, 0.01, 500_000, START, &later);
    assert!(c.reached && c.t_end == 4_001_000 && c.n_windows == 2);
    assert!((c.end_price - 100.03).abs() < 1e-9);
    assert!(!c.at_centre && !c.gap_exit && c.bound_usd == 0.0);
    // 500 $ at +3 bps gross less two maker fees (2.8 bps)
    assert!(
        (c.usd - 500.0 * (3.0 - 2.8) / 1e4).abs() < 1e-6,
        "{}",
        c.usd
    );
    // the worst gross mark was 98 against 100: −2 % of 500 $ = −10 $ (the in-window −1 $ is not worse)
    assert!((c.mae_usd + 10.0).abs() < 1e-9, "{}", c.mae_usd);
    // the gaps: 500 s to the first window's first print, then 2 999 s from its last print to the second window's first print
    assert!((c.gap_s - (500.0 + 2999.0)).abs() < 1e-9, "{}", c.gap_s);
    assert!((c.locked_usd_h - 500.0 * 3501.0 / 3600.0).abs() < 1e-6);
    // never reached: open at the last cached print, entry fee only; the bound is the floor `$` over the open `$`
    let o = carry(1.0, 100.0, 1, 0.0, 0.01, 500_000, START, &later[..1]);
    assert!(!o.reached && o.t_end == 1_001_000 && (o.end_price - 98.0).abs() < 1e-9);
    assert!(
        (o.usd - 500.0 * (-200.0 - 1.4) / 1e4).abs() < 1e-6,
        "{}",
        o.usd
    );
    assert!((o.bound_usd - (500.0 * (3.0 - 2.8) / 1e4 - o.usd)).abs() < 1e-6);
}

#[test]
fn c1_a_coin_with_no_later_window_is_marked_at_the_base_windows_last_print_not_at_the_entry() {
    let o = carry(1.0, 100.0, 2, 0.0, 0.01, 500_000, START, &[]);
    assert!(!o.reached && o.n_windows == 0 && o.t_end == 500_000);
    // marked at 99.0 (the last print of its own window), 1 000 bps of 1 % under 100: −1 % of 1 000 $ less the entry fee on 1 000 $
    assert!((o.end_price - 99.0).abs() < 1e-9);
    assert!(
        (o.usd - 1000.0 * (-100.0 - 1.4) / 1e4).abs() < 1e-6,
        "{}",
        o.usd
    );
    // the in-window worst mark is kept
    assert!((o.mae_usd + 1.0).abs() < 1e-9);
}

#[test]
fn c2_the_later_windows_centre_lifts_the_order_above_the_floor() {
    // a centre at 100.5 sits over the floor 100.03: the order rests at 100.5 and the print 100.04 does not fill it; 100.6 does, at 100.5
    let (t, p, c) = (
        [1_000i64, 2_000, 3_000],
        [100.04f64, 100.2, 100.6],
        [100.5f64; 4],
    );
    let later = [Tape {
        t: &t,
        p: &p,
        c: &c,
        w0: 0,
    }];
    let x = carry(1.0, 100.0, 1, 0.0, 0.01, 0, START, &later);
    assert!(x.reached && x.t_end == 3_000 && (x.end_price - 100.5).abs() < 1e-9);
    assert!(x.at_centre && !x.gap_exit);
    assert!(
        (x.usd - 500.0 * (50.0 - 2.8) / 1e4).abs() < 1e-6,
        "{}",
        x.usd
    );
    // a centre under the floor leaves the floor: the first print 100.04 fills at 100.03 and, being the window's first print, is a gap exit
    let c_lo = [50.0f64; 4];
    let later = [Tape {
        t: &t,
        p: &p,
        c: &c_lo,
        w0: 0,
    }];
    let y = carry(1.0, 100.0, 1, 0.0, 0.01, 0, START, &later);
    assert!(y.reached && y.t_end == 1_000 && (y.end_price - 100.03).abs() < 1e-9);
    assert!(!y.at_centre && y.gap_exit);
    // a short mirrors it: the floor 99.97 (rounded down), the centre above lifts nothing
    let (ps, cs) = ([99.0f64, 99.96], [150.0f64; 4]);
    let ts = [1_000i64, 2_000];
    let later = [Tape {
        t: &ts,
        p: &ps,
        c: &cs,
        w0: 0,
    }];
    let z = walk_tapes(
        -1.0,
        100.0,
        1,
        Some(floor_of(-1.0, 100.0, 0.0, 0.01)),
        0.01,
        0,
        0,
        START,
        &later,
    );
    assert!(
        z.reached && z.t_end == 1_000 && (z.end_price - 99.97).abs() < 1e-9,
        "{z:?}"
    );
}

#[test]
fn the_delayed_centre_exit_reads_the_live_centre_after_the_delay() {
    let w = cwin(99.0);
    // centre 99.0: the first print after 5 s that is more than half a tick above it is the print at 5 000 ms itself (99.5)
    let e = delayed_centre_exit(&w, 1.0, 5_000).unwrap();
    assert_eq!(e.0, 5_000);
    assert!((e.1 - 99.0).abs() < 1e-9);
    // a centre above every print: no exit
    assert!(delayed_centre_exit(&cwin(101.0), 1.0, 0).is_none());
    let w = cwin(99.0);
    let tp = Touched {
        sd: 1.0,
        avg_in: 99.5,
        n_fills: 1,
        t_close: 0,
        base_usd: -2.5,
        win: &w,
        later: Vec::new(),
    };
    let u0 = r1p_usd(&tp, 0);
    assert!(
        (u0 - 500.0 * ((99.0 - 99.5) / 99.5 * 1e4 - 2.8) / 1e4).abs() < 1e-6,
        "{u0}"
    );
    let mut rng = 7u64;
    let pre = r1p_prepare(std::slice::from_ref(&tp), &[0, 1_000]);
    let d = r1p_draw(std::slice::from_ref(&tp), &pre, &mut rng);
    assert!((d - (u0 + 2.5)).abs() < 1e-6, "{d}");
    let none = r1p_prepare(&[], &[]);
    assert_eq!(r1p_draw(&[], &none, &mut rng).to_bits(), 0.0f64.to_bits());
}

#[test]
fn c3_r1p_without_an_exit_in_its_window_is_carried_like_t1_and_not_forced_closed() {
    // the centre 101 sits over every print of the base window: no centre exit there; the delayed order is carried to the later window, centre 99.0, print 99.5 → exit at 99.0
    let w = cwin(101.0);
    let (t, p, c) = ([1_000_000i64, 1_001_000], [98.0f64, 99.5], [99.0f64; 4]);
    let later = vec![Tape {
        t: &t,
        p: &p,
        c: &c,
        w0: 1_000_000,
    }];
    let tp = Touched {
        sd: 1.0,
        avg_in: 99.5,
        n_fills: 1,
        t_close: 39_900,
        base_usd: -3.0,
        win: &w,
        later,
    };
    let u = r1p_usd(&tp, 0);
    assert!(
        (u - 500.0 * ((99.0 - 99.5) / 99.5 * 1e4 - 2.8) / 1e4).abs() < 1e-6,
        "{u}"
    );
    // a delay that ends after the last cached print leaves the position open at the last print (99.5, no loss against the entry): entry fee only
    let o = r1p_usd(&tp, 10_000_000);
    assert!((o - 500.0 * (0.0 - 1.4) / 1e4).abs() < 1e-6, "{o}");
}

#[test]
fn the_r1p_table_sweeps_the_delays_and_equals_the_single_delay_result() {
    // base window centre 101 (no exit in it), later window centre 99.0 with prints 98 (no), 99.5 (exit at 99.0), 98.5 (no), 99.6 (exit)
    let w = cwin(101.0);
    let (t, p, c) = (
        [1_000_000i64, 1_001_000, 1_002_000, 1_003_000],
        [98.0f64, 99.5, 98.5, 99.6],
        [99.0f64; 6],
    );
    let later = vec![Tape {
        t: &t,
        p: &p,
        c: &c,
        w0: 1_000_000,
    }];
    let tp = Touched {
        sd: 1.0,
        avg_in: 99.5,
        n_fills: 1,
        t_close: 39_900,
        base_usd: 0.0,
        win: &w,
        later,
    };
    let ds = [
        0i64, 100_000, 961_100, 962_100, 963_100, 2_000_000, 2_000_000,
    ];
    let tab = r1p_table(&tp, &ds);
    assert_eq!(tab.len(), ds.len());
    for (d, v) in ds.iter().zip(&tab) {
        assert!((r1p_usd(&tp, *d) - v).abs() < 1e-12, "d {d}");
    }
    // delays up to 961 100 ms (t_from 1 001 000) exit at the 99.5 print (centre 99.0); 962 100 → the 99.6 print; later → open at the last print 99.6
    let exit_99 = 500.0 * ((99.0 - 99.5) / 99.5 * 1e4 - 2.8) / 1e4;
    assert!((tab[0] - exit_99).abs() < 1e-9 && (tab[2] - exit_99).abs() < 1e-9);
    assert!((tab[4] - exit_99).abs() < 1e-9);
    let open = 500.0 * ((99.6 - 99.5) / 99.5 * 1e4 - 1.4) / 1e4;
    assert!((tab[5] - open).abs() < 1e-9 && (tab[6] - open).abs() < 1e-9);
}
