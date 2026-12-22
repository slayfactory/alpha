use super::entries::{self, slipped, taker, walk, Lot, MAKER};
use super::event::{before, round_dist, Minutes, Tape};
use super::events::{detect, e0_orders, wave, MOVE};
use super::stats::{binomial_tail, holm, ranks, spearman};
use super::tables::{class_of, join, jump, DIST_COLS, EVENT_COLS, TRADE_COLS};
use super::{path, tsv};
use crate::wickentry::blow::Gone;

/// A tape of `(ms, price x1e8, buyer was maker)`.
fn tape(rows: &[(i64, i64, bool)]) -> Tape {
    let mut t = Tape::default();
    for &(ms, p, bm) in rows {
        t.t.push(ms);
        t.p.push(p);
        t.pf.push(crate::wickwalk::num::f64_from_i64(p) / 1e8);
        t.v.push(1.0);
        t.bm.push(bm);
    }
    t
}

/// A blow up of 3 % at 1 000 ms, further to 104, back to 101.9 (a 2 % bounce), then a new extreme.
fn blow() -> Tape {
    tape(&[
        (0, 10_000, false),
        (500, 10_010, false),
        (1_000, 10_320, false),
        (1_100, 10_400, false),
        (1_200, 10_300, true),
        (1_300, 10_190, true),
        (1_400, 10_150, true),
        (2_000, 10_401, false),
        (3_000, 10_600, false),
    ])
}

#[test]
fn a_burst_counts_again_after_its_quiet_and_wave_reads_only_what_is_before_the_cause() {
    let t = tape(&[
        (0, 10_000, false),
        (500, 10_300, false),
        (900, 10_310, false),
        (10_000, 10_300, false),
        (10_500, 10_600, false),
    ]);
    // 500 and 10 500 are moves of 2.5 % within 1 s; 900 is the same burst
    assert_eq!(detect(&t, (0, t.len()), (MOVE, 1_000)), vec![(10_500, -1)]);
    let bursts = [(1_000, -1), (30_000, -1), (30_000, 1), (69_500, -1)];
    // a blow at 70 000: the minute before 69 000
    assert_eq!(wave(&bursts, -1, 70_000), 1);
}

#[test]
fn e0_is_the_engines_order_at_the_extreme_after_the_bounce() {
    let mut rows: Vec<(i64, i64, bool)> = blow()
        .t
        .iter()
        .zip(&blow().p)
        .map(|(&t, &p)| (t, p, false))
        .collect();
    // the sell order is filled by a buyer's print (the buyer was not the maker)
    rows.truncate(8);
    let t = tape(&rows);
    let mut last = [None; 2];
    let o = e0_orders(&t, (0, t.len()), 1e-8, (MOVE, 4), &mut last);
    let o = o.get(&(-1, 1_000)).copied();
    assert_eq!(o.map(|o| (o.t_bounce, o.ext)), Some((1_300, 10_400)));
    assert_eq!(
        o.map(|o| (o.why, o.t_order, o.price, o.t_fill)),
        Some((Gone::Filled, 1_304, 10_400, 2_000))
    );
}

#[test]
fn minutes_give_the_same_extremes_as_the_prints() {
    let rows: Vec<(i64, i64, bool)> = (0..2_000i64)
        .map(|k| (k * 1_700, 1_000 + (k * 37) % 911 - (k * 11) % 533, false))
        .collect();
    let t = tape(&rows);
    let m = Minutes::build(&t);
    for (a, end) in [
        (0, 2_000),
        (59_000, 61),
        (100_001, 1_500),
        (3_000_000, 1_999),
    ] {
        let start = t.at_or_after(a);
        let want =
            t.p.get(start..end)
                .and_then(|p| Some((*p.iter().min()?, *p.iter().max()?)));
        assert_eq!(m.range(&t, a, end), want, "{a} {end}");
    }
}

#[test]
fn features_read_nothing_after_the_reference_print() {
    let rows = [
        (0, 100, false),
        (3_500_000, 90, false),
        (3_590_000, 100, false),
        (3_600_000, 120, false),
    ];
    let t = tape(&rows);
    let m = Minutes::build(&t);
    // the reference print is the third one: the fourth is the blow
    let b = before(&t, &m, 2, 3_599_999, 1);
    assert_eq!(b.earlier[0], Some(100));
    assert_eq!(b.far_1h, Some(90));
    // the price a minute before is 90, the move into the blow is +11.1 %
    assert!(b.moves[0].is_some_and(|x| (x - 100.0 / 9.0).abs() < 1e-9));
    assert_eq!(b.moves[3], None);
}

#[test]
fn a_path_keeps_the_first_print_after_any_time_and_the_worst_of_its_millisecond() {
    let rows = [
        (10, 100, false),
        (11, 100, false),
        (12, 100, false),
        (20, 100, false),
        (30, 101, false),
        (30, 99, true),
        (30, 102, false),
        (40, 102, false),
        (50, 102, false),
    ];
    let full = tape(&rows);
    let mut w = path::Writer::default();
    w.take(&full, 0, 30);
    // a second segment over the same prints adds them once
    w.take(&full, 0, 100);
    let dir = tempfile::tempdir().expect("tempdir");
    let file = dir.path().join("X.bin");
    w.write(&file).expect("write");
    let kept = path::read(&file).expect("read");
    assert!(kept.len() < full.len());
    for at in 0..=50 {
        for buy in [true, false] {
            assert_eq!(
                taker(&kept, at, buy).1,
                taker(&full, at, buy).1,
                "{at} {buy}"
            );
        }
    }
}

fn lot(s: i64) -> Lot {
    Lot {
        s,
        entry: 1_000_000,
        raw: 1_000_000,
        r: 10_000,
        t_in: 0,
        entry_fee: MAKER,
        empty_in: false,
    }
}

#[test]
fn a_take_needs_a_print_beyond_it_and_a_stop_pays_the_worst_of_the_arrival_and_the_slip() {
    // short: the take rests at 970 000, a touch does not fill it
    let t = tape(&[
        (1, 970_000, false),
        (2, 969_999, false),
        (3, 1_010_000, false),
    ]);
    let w = walk(&t, 0, lot(-1), 4);
    assert_eq!((w.how, w.exit, w.t_out, w.hit2), ("take", 970_000, 2, true));
    // gross +3R, fees 0.02 % of 1 000 000 and of 970 000 over R = 10 000
    let (gross, net, _) = w.r.expect("closed");
    assert!((gross - 3.0).abs() < 1e-9);
    assert!((net - (3.0 - 0.0002 * 1_970_000.0 / 10_000.0)).abs() < 1e-9);
    // long: the stop is touched at 990 000, the order arrives 4 ms later, pays the worst print plus 0.07 %
    let t = tape(&[
        (1, 990_000, false),
        (5, 989_000, false),
        (5, 987_000, false),
        (6, 999_999, false),
    ]);
    let w = walk(&t, 0, lot(1), 4);
    assert_eq!(slipped(987_000, false), 986_309);
    assert_eq!(
        (w.how, w.exit, w.t_out, w.empty_out),
        ("stop", 986_309, 5, false)
    );
    let (gross, _, flat) = w.r.expect("closed");
    assert!((gross + 1.3691).abs() < 1e-9);
    // the flat row: the tape's price and 0.33 % of the entry
    assert!((flat + 1.63).abs() < 1e-9);
}

#[test]
fn without_a_touch_in_two_hours_the_lot_is_open() {
    let t = tape(&[(1, 1_005_000, false), (7_200_001, 1_040_000, false)]);
    let w = walk(&t, 0, lot(1), 4);
    assert_eq!((w.how, w.r, w.hit2), ("open", None, false));
}

#[test]
fn e3_buys_the_new_extreme_and_e2_waits_for_the_next_one() {
    // after the new extreme at 2 000: up to 108, 2 % back, then beyond 108 and down to the take
    let mut rows = vec![
        (0, 1_000_000, false),
        (1_000, 1_040_000, false),
        (1_300, 1_015_000, true),
        (2_000, 1_040_100, false),
        (2_500, 1_080_000, false),
        (2_600, 1_050_000, true),
        (3_000, 1_080_100, false),
        (4_000, 900_000, true),
    ];
    rows.push((4_100, 900_000, true));
    let t = tape(&rows);
    let b = entries::Blow {
        d: 1,
        ref_p: 1_000_000,
        ext: 1_040_000,
        t_e: 1_000,
        t_new: 2_000,
        tick: 1e-8,
    };
    let e3 = entries::e3(&t, &b, 4).expect("a new extreme");
    assert_eq!(
        (e3.0.s, e3.0.raw, e3.0.entry, e3.0.r),
        (1, 1_080_000, 1_080_756, 10_000)
    );
    let e2 = entries::e2(&t, &b, 4);
    assert_eq!(e2.len(), 1);
    let (lot, trade) = e2.first().copied().expect("one lot");
    // R = a quarter of the way 1 015 000 -> 1 080 000 in percent (6.4 %), larger than the blow's 4 %, of the price
    assert_eq!(
        (lot.s, lot.entry, lot.r, lot.t_in),
        (-1, 1_080_000, 17_291, 3_000)
    );
    assert_eq!(trade.how, "take");
}

#[test]
fn the_classes_the_round_price_and_the_statistics() {
    assert_eq!(class_of(Some(2.9), Some(15.0), 3.0, 15.0), "strong");
    assert_eq!(class_of(Some(3.0), Some(-20.0), 3.0, 15.0), "wild");
    assert_eq!(class_of(None, Some(1.0), 3.0, 15.0), "unknown");
    // two significant digits of 12 345: 12 000 / 13 000, 345 away
    assert_eq!(round_dist(12_345), (0.345, 1_000));
    assert_eq!(holm(&[0.01, 0.04, 0.03]), vec![0.03, 0.06, 0.06]);
    assert!((binomial_tail(2, 3, 0.5) - 0.5).abs() < 1e-12);
    assert_eq!(ranks(&[3.0, 1.0, 3.0]), vec![1.5, 0.0, 1.5]);
    assert_eq!(spearman(&[1.0, 2.0, 3.0], &[2.0, 4.0, 9.0]), Some(1.0));
    let x = [(4.5, 1.0), (4.6, 1.0), (5.5, 3.0), (5.6, 5.0), (6.5, 100.0)];
    // 4 - 1 over sqrt(0 / 2 + 2 / 2)
    assert_eq!(jump(&x, 5.0), Some((3.0, 3.0)));
    let t = tsv::parse("a\tb\n1\t\n");
    let r = t.rows().next().expect("a row");
    assert_eq!((r.i("a"), r.f("b"), r.str("c")), (1, None, ""));
}

#[test]
fn the_tables_read_only_columns_that_are_written_and_a_wrong_name_stops_them() {
    let events: Vec<&str> = super::events::HEADER.split('\t').collect();
    for c in EVENT_COLS.iter().chain(&DIST_COLS) {
        assert!(events.contains(c), "no column {c}");
    }
    let trades = tsv::parse(entries::HEADER);
    assert!(trades.require(&TRADE_COLS).is_ok());
    let full = tsv::parse(super::events::HEADER);
    assert!(join(&full, &trades).is_ok());
    let wrong = tsv::parse(&super::events::HEADER.replace("dist_open", "dist_day_open"));
    assert!(join(&wrong, &trades).is_err());
}
