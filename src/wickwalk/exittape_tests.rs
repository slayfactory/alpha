//! Tests of `exittape.rs` (TK-1125 T1 raw-tape read): the first floor print and its place (window / gap), the mark at the month end, the `$` at the floor and open, the walk on the continuous tape with a live centre,
//! the groups and kinds, the columns of the output.

use super::exitcarry::Carry;
use super::exitt1::Forced;
use super::exittape::{
    groups_of, kind_of, row_line, scan, usd_at, usd_open, walk_raw, Raw, Spec, TapeRow, HEAD,
};
use super::kernel::{MK, POS};

const DAY: i64 = 86_400_000;

fn spec<'a>(sd: f64, win: &'a [(i64, i64)]) -> Spec<'a> {
    Spec {
        sd,
        floor: if sd > 0.0 { 100.5 } else { 99.5 },
        tick: 0.1,
        t_close: 1_000,
        t_end: 5_000,
        ms1: 10 * DAY,
        after_ms: 40 * DAY,
        win,
    }
}

fn forced(sd: f64, reached: bool, at_centre: bool, gap_exit: bool, usd: f64) -> Forced {
    Forced {
        sym: "X".to_string(),
        d: 0,
        sd,
        t_close: 1_000,
        n_open: 2,
        avg_open: 100.0,
        walker_usd: -7.0,
        cr: Carry {
            reached,
            t_end: 5_000,
            end_price: 101.0,
            usd,
            at_centre,
            gap_exit,
            ..Carry::default()
        },
        joins_n: 0,
        joins_usd: 0.0,
    }
}

#[test]
fn long_first_print_through_the_floor_and_its_place() {
    let t = [500, 1_000, 2_000, 3_000, 5_000, 6_000];
    let p = [99.0, 98.0, 100.4, 100.6, 102.0, 103.0];
    // 100.4 is below the floor 100.5; 100.6 is 0.1 through it (more than half a tick 0.05): the first floor print
    let win = [(4_000_i64, 7_000_i64)];
    let r = scan(&spec(1.0, &win), &t, &p, 3_000);
    assert_eq!(r.t_floor, Some((3_000, 100.6)));
    // 3 000 is in the gap before the cached window (4 000 .. 7 000)
    assert_eq!(r.in_window, Some(false));
    assert_eq!(r.at_end, Some(102.0));
    assert_eq!(r.mark, Some((6_000, 103.0)));
    // prints 1 000, 2 000, 3 000 up to the end, longest silence 1 s
    assert_eq!(r.n_prints, 3);
    assert!((r.max_gap_s - 1.0).abs() < 1e-9);
    // the same print inside a cached window
    let win2 = [(2_500_i64, 3_500_i64)];
    assert_eq!(scan(&spec(1.0, &win2), &t, &p, 3_000).in_window, Some(true));
}

#[test]
fn short_uses_the_sign_and_a_touch_is_not_through() {
    let t = [1_000, 2_000, 3_000];
    // floor 99.5 for a short: 99.5 touches it (0 beyond), 99.4 is 0.1 through it
    let p = [101.0, 99.5, 99.4];
    let r = scan(&spec(-1.0, &[]), &t, &p, 3_000);
    assert_eq!(r.t_floor, Some((3_000, 99.4)));
    assert_eq!(r.in_window, Some(false));
}

#[test]
fn no_floor_print_in_the_month_marks_at_the_last_print_and_looks_after_it() {
    let t = [1_000, 2_000, 9 * DAY, 11 * DAY, 12 * DAY];
    let p = [99.0, 99.2, 98.0, 99.0, 101.0];
    let r = scan(&spec(1.0, &[]), &t, &p, 10 * DAY);
    assert_eq!(r.t_floor, None);
    assert_eq!(r.mark, Some((9 * DAY, 98.0)));
    // the first floor print after the month end (12 days) is informational only
    assert_eq!(r.t_after, Some((12 * DAY, 101.0)));
    // no print at all: nothing found
    let e = scan(&spec(1.0, &[]), &[], &[], 1_000);
    assert_eq!(e, Raw::default());
}

#[test]
fn money_at_the_floor_and_open() {
    // 2 lots = 1 000 $ at 100; floor 100.5 = +50 bps: two maker fees come off
    let f = usd_at(1.0, 100.0, 2, 100.5);
    assert!((f - 1_000.0 * (50.0 - 2.0 * MK) / 1e4).abs() < 1e-12);
    // open at 98 (long): −200 bps, one fee
    let o = usd_open(1.0, 100.0, 2, 98.0);
    assert!((o - 1_000.0 * (-200.0 - MK) / 1e4).abs() < 1e-12);
    assert!((POS - 500.0).abs() < 1e-12);
    // the short is the mirror
    let s = usd_open(-1.0, 100.0, 2, 98.0);
    assert!((s - 1_000.0 * (200.0 - MK) / 1e4).abs() < 1e-12);
}

#[test]
fn the_raw_walk_rests_at_the_live_centre_when_it_is_above_the_floor() {
    // the grid: 1 s steps from w0 = 0, the centre sits at 101.0 all the time (above the floor 100.5)
    let c = vec![101.0; 4_000];
    let f = forced(1.0, false, false, false, -30.0);
    // prints: below the floor, then 100.8 (through the floor but under the centre 101.0: no fill), then 101.2 (0.2 through the centre: fill at 101.0)
    let t = [500_i64, 1_000, 1_500, 2_000, 3_000];
    let p = [99.0, 99.0, 100.2, 100.8, 101.2];
    let cr = walk_raw(&f, 100.5, 0.1, &t, &p, &c, 0).expect("prints after t_close");
    assert!(cr.reached);
    assert_eq!(cr.t_end, 3_000);
    assert!((cr.end_price - 101.0).abs() < 1e-9);
    assert!(cr.at_centre);
    // a centre below the floor: the order is the floor, the fill is the first print 0.1 through it
    let c2 = vec![99.0; 4_000];
    let t2 = [1_000_i64, 2_000, 3_000];
    let p2 = [99.0, 100.4, 100.6];
    let cr2 = walk_raw(&f, 100.5, 0.1, &t2, &p2, &c2, 0).expect("prints");
    assert!(cr2.reached && !cr2.at_centre);
    assert_eq!(cr2.t_end, 3_000);
    assert!((cr2.end_price - 100.5).abs() < 1e-9);
    assert!((cr2.usd - usd_at(1.0, 100.0, 2, 100.5)).abs() < 1e-9);
    // no fill: open, marked at the last print before the month end
    let p3 = [99.0, 99.2, 99.3];
    let cr3 = walk_raw(&f, 100.5, 0.1, &t2, &p3, &c2, 0).expect("prints");
    assert!(!cr3.reached);
    assert_eq!(cr3.t_end, 3_000);
    assert!((cr3.usd - usd_open(1.0, 100.0, 2, 99.3)).abs() < 1e-9);
    // no print after t_close: nothing to walk
    assert!(walk_raw(&f, 100.5, 0.1, &[500_i64], &[99.0], &c2, 0).is_none());
}

#[test]
fn groups_and_kinds() {
    assert_eq!(
        groups_of(&forced(1.0, true, true, true, 80.0)),
        "centre+gap"
    );
    assert_eq!(groups_of(&forced(1.0, false, false, false, -30.0)), "open");
    assert_eq!(groups_of(&forced(1.0, true, false, false, 1.0)), "ctrl");
    let hit = Carry {
        reached: true,
        ..Carry::default()
    };
    let none = Carry::default();
    assert_eq!(kind_of(Some(&hit)), "exit");
    assert_eq!(kind_of(Some(&none)), "open");
    assert_eq!(kind_of(None), "nodata");
}

#[test]
fn a_row_has_as_many_columns_as_the_header() {
    let f = forced(1.0, true, true, true, 80.0);
    let mut r = TapeRow {
        part: "A-r0-ph0".to_string(),
        m: 0,
        groups: groups_of(&f),
        f,
        phase: 0,
        tick: 0.1,
        floor: 100.5,
        ms1: 10 * DAY,
        win: Vec::new(),
        raw: Raw::default(),
        real: None,
        missing_days: 0,
        fires: None,
    };
    let cols = |s: &str| s.trim_end_matches('\n').split('\t').count();
    assert_eq!(cols(&row_line(&r)), cols(HEAD));
    r.raw.t_floor = Some((3_000, 100.6));
    r.raw.in_window = Some(false);
    r.raw.mark = Some((6_000, 103.0));
    r.real = Some(Carry {
        reached: true,
        t_end: 3_000,
        end_price: 100.5,
        usd: 1.0,
        ..Carry::default()
    });
    assert_eq!(cols(&row_line(&r)), cols(HEAD));
    assert!((r.corrected_usd() - 1.0).abs() < 1e-12);
}
