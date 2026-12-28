use super::{fate, further, parse_rows, Fate, Kind, Lot, Stored, Tape};
use crate::wickentry::blow::{BlowOrder, Dropped, Drops, Gone, BLOW_RUNG};
use crate::wickentry::walk::HOW_STOP;

/// A long's order sent at the extreme 94 of a blow from 100, over `t` / `p`.
fn order(why: Gone, t_order: i64, t_gone: i64) -> BlowOrder {
    BlowOrder {
        sd: 1.0,
        rung: BLOW_RUNG,
        t_blow: 1_000,
        t_bounce: 0,
        t_break: 0,
        t_order,
        t_gone,
        why,
        price: 94.05,
        ref_p: 100.0,
        ext: 94.0,
        max1s: f64::NAN,
        i_fill: usize::MAX,
        parent: usize::MAX,
        taker: false,
        rejected: 0,
        old_ext: false,
        i_blow: 1,
        i_ref: 0,
        blow_move: f64::NAN,
        way_move: f64::NAN,
        drops: Drops::default(),
        t_ref: 0,
        t_end: 0,
    }
}

fn tape(prints: &[(i64, f64)]) -> Tape {
    Tape {
        t: prints.iter().map(|x| x.0).collect(),
        p: prints.iter().map(|x| x.1).collect(),
        v: vec![1.0; prints.len()],
        bm: vec![false; prints.len()],
    }
}

fn stored(gone: &str) -> Stored {
    Stored {
        coin: "X".into(),
        job: "j".into(),
        sd: 1.0,
        t_blow: 1_000,
        t_order: 0,
        gone: gone.into(),
        price: 94.05,
        rejected: 0,
    }
}

#[test]
fn a_further_extreme_needs_the_stop_distance_and_waits_for_the_first_to_be_over() {
    // a blow of 6 %: the stop's distance 1.5 %, so 94 x 0.985 = 92.59 is the line
    let x = tape(&[
        (0, 100.0),
        (1_000, 94.0),
        (1_100, 96.0),
        (2_000, 92.7),
        (3_000, 92.5),
        (4_000, 93.0),
        (5_000, 94.0),
    ]);
    let first = order(Gone::Filled, 1_104, 2_000);
    let (at, e1) = further(&x, Kind::Stop, &first, 0, 0).unwrap();
    assert_eq!((at, e1.to_bits()), (4, 94.0_f64.to_bits()));
    // over only at 4 500: the bounce is waited for after the last print before it
    assert_eq!(further(&x, Kind::Stop, &first, 0, 4_500).unwrap().0, 5);
    // 0.05 % is enough for the control
    assert_eq!(further(&x, Kind::Near, &first, 0, 0).unwrap().0, 3);
    // no new 5 % in one second
    assert!(further(&x, Kind::Impulse, &first, 0, 0).is_none());
}

#[test]
fn a_further_extreme_after_a_minute_is_none() {
    let x = tape(&[(0, 100.0), (1_000, 94.0), (61_001, 90.0)]);
    assert!(further(&x, Kind::Near, &order(Gone::Wave, 1_104, 2_000), 0, 0).is_none());
}

#[test]
fn a_new_impulse_counts_only_after_the_first_order_is_over() {
    let x = tape(&[
        (0, 100.0),
        (1_000, 94.0),
        (3_000, 93.0),
        (4_500, 87.0),
        (9_000, 87.0),
    ]);
    let first = order(Gone::Wave, 1_104, 2_000);
    assert_eq!(further(&x, Kind::Impulse, &first, 0, 2_004).unwrap().0, 3);
    assert!(further(&x, Kind::Impulse, &first, 0, 5_000).is_none());
}

#[test]
fn the_first_orders_end() {
    let stop = Lot {
        t_in: 2_000,
        p_in: 94.05,
        t_out: 5_000,
        p_out: 92.0,
        how: HOW_STOP,
        r_pct: 1.5,
        size: 100.0,
    };
    let filled = order(Gone::Filled, 1_104, 2_000);
    let s = stored("filled");
    assert_eq!(
        fate(&s, &filled, Some(&stop), true, 4),
        Fate::Stopped(5_112)
    );
    let colour = Lot { how: 30, ..stop };
    assert_eq!(fate(&s, &filled, Some(&colour), true, 4), Fate::None);
    // a fill 2 s after the arrival: on the list an order taken back after 1 s, off the list a lot
    let late = order(Gone::Filled, 1_104, 3_200);
    assert_eq!(fate(&s, &late, Some(&stop), true, 4), Fate::Unfilled(2_112));
    assert_eq!(fate(&s, &late, Some(&stop), false, 4), Fate::Stopped(5_112));
    let wave = order(Gone::Wave, 1_104, 9_000);
    let w = stored("wave");
    assert_eq!(fate(&w, &wave, None, true, 4), Fate::Unfilled(2_112));
    assert_eq!(fate(&w, &wave, None, false, 4), Fate::Unfilled(9_004));
    let unsent = order(Gone::NotSent, 0, 9_000);
    assert_eq!(
        fate(&stored("not sent"), &unsent, None, true, 4),
        Fate::None
    );
}

#[test]
fn rows_are_read_by_their_letter() {
    let rows = parse_rows(&["9201:a".into(), "9202:b".into()]).unwrap();
    assert_eq!(rows, vec![(9201, Kind::Stop), (9202, Kind::Impulse)]);
    assert!(parse_rows(&["9203:z".into()]).is_err());
}

#[test]
fn after_a_refusal_the_first_extreme_is_the_first_sends() {
    // refused at the extreme 95 and sent again at 92: the stop's distance 2 % is measured from 95, after the first send's arrival
    let mut first = order(Gone::Filled, 1_100, 2_000);
    first.ext = 92.0;
    first.drops.push(Dropped {
        sent: 1_000,
        arrive: 1_004,
        ext: 95.0,
        ..Dropped::default()
    });
    let x = tape(&[(0, 100.0), (1_002, 95.0), (1_050, 93.0), (1_100, 92.0)]);
    let (at, e1) = further(&x, Kind::Stop, &first, 0, 0).unwrap();
    assert_eq!((at, e1.to_bits()), (2, 95.0_f64.to_bits()));
}

#[test]
fn a_new_impulse_is_five_per_cent() {
    // against 93 a second earlier: 4.9 % is none, 5.1 % is one
    let first = order(Gone::Wave, 1_104, 2_000);
    let at = |p: f64| {
        let x = tape(&[(0, 100.0), (1_000, 94.0), (3_000, 93.0), (4_500, p)]);
        further(&x, Kind::Impulse, &first, 0, 2_004).map(|f| f.0)
    };
    assert_eq!(at(93.0 * 0.951), None);
    assert_eq!(at(93.0 * 0.949), Some(3));
}
