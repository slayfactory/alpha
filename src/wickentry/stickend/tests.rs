//! Hand tapes: the reference 1.000 (x1e8), a rise of 5 % and more, its answers, the no-look-ahead of the marks.

use super::stick::{answer, marks, moments, stick_of, Blow, EndWhy, First, Kind, Print};
use super::store::{decode, encode, thin, Want, MAIN};

const REF: i64 = 100_000_000;

fn p(t: i64, pct: f64, bm: bool, usd: f64) -> Print {
    Print {
        t,
        p: REF + crate::wickwalk::num::i64_from_f64((pct * 1e6).round()),
        bm,
        usd,
    }
}

fn blow() -> Blow {
    Blow {
        d: 1,
        ref_p: REF,
        t_blow: 100,
        x: 0.05,
    }
}

/// Quiet at the reference, up to 5 % at 100 ms, 6 % at 120, back 1 % of the price, on to 8 %, then down past half.
fn tape() -> Vec<Print> {
    vec![
        p(0, 0.0, false, 10.0),
        p(90, 0.0, false, 10.0),
        p(92, 1.0, false, 100.0),
        p(100, 5.0, false, 100.0),
        p(120, 6.0, false, 200.0),
        p(121, 4.5, true, 50.0),
        p(130, 7.0, false, 300.0),
        p(150, 8.0, false, 900.0),
        p(160, 6.5, true, 80.0),
        p(200, 3.0, true, 90.0),
    ]
}

#[test]
fn the_stick_starts_before_its_move_and_ends_half_way_back() {
    let s = stick_of(&tape(), &blow()).unwrap();
    assert_eq!((s.t0, s.far, s.t_far), (90, REF + 8_000_000, 150));
    assert_eq!((s.t_end, s.why), (200, EndWhy::Half));
}

#[test]
fn the_moments_stand_at_the_first_extreme_of_each_level_and_return() {
    let t = tape();
    let s = stick_of(&t, &blow()).unwrap();
    let m = moments(&t, &blow(), &s);
    let ext: Vec<(f64, i64)> = m
        .iter()
        .filter(|m| m.kind == Kind::Ext)
        .map(|m| (m.level, m.t))
        .collect();
    assert_eq!(ext, [(5.0, 100), (6.0, 120), (8.0, 150)]);
    let back: Vec<(Kind, f64, i64)> = m
        .iter()
        .filter(|m| m.kind != Kind::Ext)
        .map(|m| (m.kind, m.level, m.t))
        .collect();
    // 1.4 % of 1.06 back at 121 ms: the 1 % moment; the 2 % one waits for 160 ms (1.4 % of 1.08 is under it: 200 ms)
    assert_eq!(back[0], (Kind::Bounce1, 6.0, 121));
    assert_eq!(back[1], (Kind::Bounce2, 8.0, 200));
}

#[test]
fn the_answer_counts_from_four_ms_after_the_moment() {
    let t = tape();
    let b = blow();
    let s = stick_of(&t, &b).unwrap();
    let m = moments(&t, &b, &s);
    // at 6 % (120 ms): 7 % at 130 fills, then the price goes 1.5 % (a quarter of 6) further: at 150 it is 2 % beyond
    let six = m
        .iter()
        .find(|m| m.kind == Kind::Ext && m.level == 6.0)
        .unwrap();
    let a = answer(&t, &b, &s, six);
    assert_eq!((a.fill, a.first), (Some(6), Some(First::Stop)));
    assert!((a.left - 2.0 / 6.0).abs() < 1e-9 && a.over4 == 0.0);
    // at 8 %: nothing goes beyond, half back at 200 ms
    let eight = m
        .iter()
        .find(|m| m.kind == Kind::Ext && m.level == 8.0)
        .unwrap();
    let a = answer(&t, &b, &s, eight);
    assert_eq!((a.fill, a.first, a.left), (None, None, 0.0));
}

#[test]
fn a_mark_at_t_does_not_read_a_print_after_t() {
    let t = tape();
    let b = blow();
    let s = stick_of(&t, &b).unwrap();
    for m in moments(&t, &b, &s) {
        let whole = marks(
            t.get(..m.k).unwrap(),
            &b,
            (s.i0, s.t0),
            m.t,
            Some(0.06),
            Some(0.15),
        );
        let cut: Vec<Print> = t.iter().copied().filter(|q| q.t <= m.t).collect();
        let s2 = stick_of(&cut, &b).unwrap();
        let again = marks(&cut, &b, (s2.i0, s2.t0), m.t, Some(0.06), Some(0.15));
        assert_eq!(format!("{whole:?}"), format!("{again:?}"));
    }
}

#[test]
fn the_marks_of_a_hand_tape() {
    let t = tape();
    let b = blow();
    let s = stick_of(&t, &b).unwrap();
    let m = moments(&t, &b, &s);
    let eight = m
        .iter()
        .find(|m| m.kind == Kind::Ext && m.level == 8.0)
        .unwrap();
    let got = marks(
        t.get(..eight.k).unwrap(),
        &b,
        (s.i0, s.t0),
        eight.t,
        Some(0.04),
        Some(0.16),
    );
    // $ of the buys after 90 ms: 100 + 100 + 200 + 300 + 900 = 1600; from 5.33 % (6 % at 120): 200 + 300 + 900
    assert!((got[2].unwrap() - 3.0 * 1400.0 / 1600.0).abs() < 1e-9);
    // the last D = 10 ms of 60: (140, 150] holds 900
    assert!((got[3].unwrap() - (1.0 - (900.0 / 10.0) / (1600.0 / 60.0))).abs() < 1e-9);
    // the largest ms is the last one, in the last tenth of the way
    assert!((got[5].unwrap() - 900.0 / 1600.0).abs() < 1e-9);
    assert!((got[6].unwrap() - 2.0).abs() < 1e-9 && (got[7].unwrap() - 0.5).abs() < 1e-9);
}

#[test]
fn a_path_file_reads_back_and_the_tail_keeps_only_new_extremes() {
    let mut t = tape();
    for k in 0..5i64 {
        t.push(p(
            70_000 + k,
            2.0 + f64::from(u8::try_from(k % 2).unwrap_or(0)),
            true,
            1.0,
        ));
    }
    let b = blow();
    let s = stick_of(&t, &b).unwrap();
    let kept = thin(t.clone(), &s);
    // after 61 s past the end: only 2.0 (the lowest since the far print) is new, 3.0 and the repeats are not
    assert_eq!(kept.len(), tape().len() + 1);
    let w = Want {
        list: MAIN,
        t_blow: 100,
        d: 1,
        ref_p: REF,
    };
    let mut raw = Vec::new();
    encode(&mut raw, &w, &kept);
    let got = decode(&raw).unwrap();
    assert_eq!(got[0].want, w);
    assert_eq!(got[0].prints, kept);
}

/// From the reference to 5.5 % inside one millisecond: the sweep is the stick, not a blow without one.
#[test]
fn a_sweep_of_one_millisecond_is_a_stick() {
    let t = vec![
        p(0, 0.0, false, 10.0),
        p(100, 0.0, false, 10.0),
        p(100, 3.0, false, 100.0),
        p(100, 5.5, false, 100.0),
        p(101, 2.0, true, 10.0),
    ];
    let s = stick_of(&t, &blow()).unwrap();
    assert_eq!((s.t0, s.i0, s.far), (100, 2, REF + 5_500_000));
    assert_eq!((s.t_end, s.why), (101, EndWhy::Half));
    let m = moments(&t, &blow(), &s);
    assert_eq!(
        (m[0].kind, m[0].level, m[0].t, m[0].k),
        (Kind::Ext, 5.0, 100, 4)
    );
}

/// A sweep with one print far back inside a millisecond goes on; the return is what stands at the end of a millisecond.
#[test]
fn one_low_print_inside_a_sweep_is_not_a_return() {
    let t = vec![
        p(0, 0.0, false, 10.0),
        p(100, 5.5, false, 100.0),
        p(101, 0.5, false, 1.0),
        p(101, 6.0, false, 100.0),
        p(120, 2.0, true, 10.0),
    ];
    let s = stick_of(&t, &blow()).unwrap();
    assert_eq!((s.far, s.t_end), (REF + 6_000_000, 120));
    let m = moments(&t, &blow(), &s);
    let a = answer(&t, &blow(), &s, &m[0]);
    assert_eq!((a.fill, a.over4), (None, 0.5 / 5.5));
}

/// Nothing of the stick's side since the last extreme and money against it: the largest `answer`, not the smallest.
#[test]
fn answer_is_plus_infinity_when_only_the_other_side_trades() {
    let t = vec![
        p(0, 0.0, false, 10.0),
        p(100, 5.5, false, 100.0),
        p(101, 4.0, true, 30.0),
    ];
    let got = marks(&t, &blow(), (1, 0), 101, None, None);
    assert_eq!(got[4], Some(f64::INFINITY));
}

/// The last print of a millisecond is a sale far behind while its best print stands at the top: no return.
#[test]
fn a_far_sale_at_the_end_of_a_millisecond_is_not_a_return() {
    let t = vec![
        p(0, 0.0, false, 10.0),
        p(100, 5.5, false, 100.0),
        p(101, 6.0, false, 100.0),
        p(101, 0.5, true, 1.0),
        p(120, 2.0, true, 10.0),
    ];
    let s = stick_of(&t, &blow()).unwrap();
    assert_eq!((s.far, s.t_end), (REF + 6_000_000, 120));
    let m = moments(&t, &blow(), &s);
    assert_eq!(answer(&t, &blow(), &s, &m[0]).fill, None);
}
