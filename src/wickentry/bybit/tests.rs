use super::blind::around;
use super::candles::{days_asked, Candles};
use super::price::{exit_at, worst_quarter};
use super::reader::{day_trades, parse_day};
use super::scan::LevelScan;
use super::universe::base;
use crate::breakout::store::{SrcMeta, StoreOpts, TickStore};
use crate::breakout::xgrid::xcols::read_day_file;

/// The first eight rows of PIPPINUSDT 4 December 2026.
const SAMPLE: &[u8] = include_bytes!("testdata/sample.csv");
const DAY: i64 = 20_791;

#[test]
fn rows_of_one_ms_side_and_price_are_one_print() {
    let d = parse_day(SAMPLE, DAY).unwrap();
    assert_eq!(
        (d.rows, d.rpi_rows, d.outside, d.unsorted),
        (8, 0, 0, false)
    );
    let p = &d.prints;
    assert_eq!(
        p.t,
        [1_796_342_401_221, 1_796_342_401_222, 1_796_342_404_631]
    );
    assert_eq!(p.px, [1_229_000, 1_230_000, 1_228_000]);
    assert_eq!(p.sell, [false, false, true]);
    assert_eq!(
        (p.qty.as_slice(), p.dec),
        ([192, 46_624, 28_692].as_slice(), 0)
    );
}

#[test]
fn an_rpi_row_is_out_and_kept_only_beside() {
    let text = "timestamp,side,size,price,RPI\n1796342401.0,Buy,1.5,0.5,0\n1796342401.0,Buy,2,0.5,1\n1796342401.0,Sell,3,0.4,1\n1796342401.0,Buy,0.25,0.5,0\n";
    let d = parse_day(text.as_bytes(), DAY).unwrap();
    assert_eq!((d.rows, d.rpi_rows), (4, 2));
    assert_eq!(d.prints.qty, [175]);
    assert_eq!(d.prints.dec, 2);
    assert_eq!(d.with_rpi.qty, [350, 300, 25]);
}

#[test]
fn a_file_out_of_order_is_sorted_by_ms_keeping_the_file_order_inside_one() {
    let text = "timestamp,side,size,price\n1796342402,Buy,1,2\n1796342401,Buy,1,3\n1796342401,Sell,1,4\n1796000000,Buy,1,9\n";
    let d = parse_day(text.as_bytes(), DAY).unwrap();
    assert!(d.unsorted);
    assert_eq!(d.outside, 1);
    assert_eq!(d.prints.px, [300_000_000, 400_000_000, 200_000_000]);
}

#[test]
fn a_written_day_is_read_by_the_engines_decoder() {
    let d = parse_day(SAMPLE, DAY).unwrap();
    let dir = std::env::temp_dir().join(format!("tk1125-bybit-{}", std::process::id()));
    let store = TickStore::open(&StoreOpts {
        dir: dir.clone(),
        cap_gb: 1,
        min_free_gb: 0,
    })
    .unwrap();
    let meta = SrcMeta {
        size: 1,
        mtime_s: 0,
        mtime_ns: 0,
    };
    store.write(
        "PIPPINUSDT",
        "2026-12-04",
        &meta,
        &day_trades(&d.prints, DAY, false).unwrap(),
    );
    let back = read_day_file(&store.path("PIPPINUSDT", "2026-12-04"), DAY).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(back.t, d.prints.t);
    assert_eq!(back.p, d.prints.px);
    assert_eq!(back.bm, d.prints.sell);
    assert!((back.v[1] - 0.0123 * 46_624.0).abs() < 1e-9);
}

#[test]
fn a_fall_of_five_percent_in_a_second_is_one_blow_and_half_of_it_is_timed() {
    let t = [0, 500, 1_200, 1_400, 1_500];
    let p = [100.0, 100.0, 97.0, 94.0, 93.0];
    let mut scan = LevelScan::new(5);
    let mut out = Vec::new();
    scan.day(&t, &p, 86_400_000, 0, &mut out);
    assert_eq!(out.len(), 1);
    assert_eq!((out[0].sd, out[0].t, out[0].half), (1, 1_400, 1_200));
    assert!((out[0].ref_p - 100.0).abs() < 1e-12);
}

#[test]
fn the_base_coin_ignores_either_exchanges_multiplier() {
    for (a, b) in [
        ("1000PEPEUSDT", "PEPE"),
        ("SHIB1000USDT", "SHIB"),
        ("1000000BOBUSDT", "BOB"),
        ("1MBABYDOGEUSDT", "BABYDOGE"),
        ("10000SATSUSDT", "SATS"),
        ("1INCHUSDT", "1INCH"),
        ("BTCUSDT", "BTC"),
    ] {
        assert_eq!(base(a), b, "{a}");
    }
}

#[test]
fn a_day_is_asked_when_two_neighbouring_hours_span_five_percent_and_so_is_the_day_before() {
    const H: i64 = 3_600_000;
    let day = 86_400_000;
    let mut c = Candles::new();
    // day 10, hours 23 and day 11 hour 0: 100 .. 105.2
    c.insert(10 * day + 23 * H, (100.5, 100.0));
    c.insert(11 * day, (105.2, 104.0));
    // day 20: two hours far apart in time, not neighbours
    c.insert(20 * day, (100.5, 100.0));
    c.insert(20 * day + 5 * H, (106.0, 105.0));
    assert_eq!(
        days_asked(&c, 0, 30).into_iter().collect::<Vec<_>>(),
        [9, 10, 11]
    );
    assert_eq!(days_asked(&Candles::new(), 3, 5).len(), 3);
}

#[test]
fn binances_largest_move_in_the_window_and_the_half_way_print() {
    let t = [0, 2_000, 2_500, 2_600, 9_000];
    let p = [100.0, 100.0, 97.0, 94.0, 100.0];
    let a = around(&t, &p, 1.0, 1_000, 8_000, 2_700).unwrap();
    assert!((a.max_move - 0.06).abs() < 1e-12);
    assert_eq!(a.half, Some(2_500));
    assert!((a.price - 94.0).abs() < 1e-12);
    // the other side saw no fall of its own inside the window
    assert!(around(&t, &p, -1.0, 1_000, 8_000, 2_700).unwrap().max_move <= 0.0);
}

#[test]
fn the_exit_is_the_worse_of_our_sides_two_prints() {
    let t = [100, 900, 1_000, 1_400, 2_500];
    let p = [10.0, 9.0, 20.0, 8.0, 7.0];
    let sell = [true, true, false, true, true];
    // long, arrival 1 000: the sale before (9.0 at 900) and the sale after (8.0 at 1 400)
    let e = exit_at(&t, &p, &sell, 1, 1_000);
    assert_eq!((e.own, e.sides, e.any), (Some(8.0), 2, Some(20.0)));
    // short: only the purchase at the arrival itself, counted by both looks
    let e = exit_at(&t, &p, &sell, -1, 1_000);
    assert_eq!((e.own, e.sides), (Some(20.0), 2));
    assert_eq!(exit_at(&t, &p, &sell, -1, 9_000).sides, 0);
    assert!((worst_quarter(&mut [0.0, 0.04, 0.02, 0.01, 0.03]) - 0.035).abs() < 1e-12);
}
