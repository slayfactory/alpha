use super::blind::around;
use super::candles::{e8, parse_cache, Candle, Candles};
use super::gate::causes;
use super::hours::{holed, minute_pages, read_hours, runs, HourStat};
use super::price::{exit_at, worst_quarter};
use super::reader::{day_trades, parse_day, vendor_prints, vendor_rows};
use super::scan::LevelScan;
use super::universe::base;
use crate::breakout::store::{SrcMeta, StoreOpts, TickStore};
use crate::breakout::xgrid::xcols::read_day_file;
use crate::wickentry::book::hour::{trades, TradeRow};

fn candle(high: i64, low: i64) -> Candle {
    Candle {
        high,
        low,
        close: low,
        size: 1,
        turnover: 0.0,
    }
}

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
fn hours_around_a_spanning_pair_are_read_and_one_file_more_is_asked() {
    // hours 23 of day 10 and 0 of day 11 together span 5.2 %; two hours far apart are not neighbours
    let c: Candles = [
        (10 * 24 + 23, candle(1005, 1000)),
        (11 * 24, candle(1052, 1040)),
        (20 * 24, candle(1005, 1000)),
        (20 * 24 + 5, candle(1049, 1000)),
    ]
    .into();
    let read = read_hours(&c, 0, 1_000, |d| d >= 11);
    assert_eq!(
        read.iter().copied().collect::<Vec<_>>(),
        (260..=265).collect::<Vec<_>>()
    );
    assert_eq!(runs(&read), [(260, 265)]);
    assert!(read_hours(&c, 0, 1_000, |d| d == 5).is_empty());
    // one request covers lead, the pair and the hour after; the next pair far off gets its own
    let pages = minute_pages(&[264, 265, 400]);
    assert_eq!(pages, [263 * 60 - 6, 399 * 60 - 6]);
    // a long stretch of pair hours is covered without a hole, each page giving the close before its first minute
    let many: Vec<i64> = (100..140).collect();
    let pages = minute_pages(&many);
    assert!(pages.windows(2).all(|w| w[1] == w[0] + 999));
    assert!(pages.last().is_some_and(|&p| p + 1_000 >= 141 * 60));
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

/// A trade hour file as the vendor writes it (the columns that are read, one row group).
fn trade_file(rows: &[(i64, i64, bool, &str, &str)]) -> Vec<u8> {
    use parquet::data_type::{BoolType, ByteArray, ByteArrayType, Int64Type};
    use parquet::file::properties::WriterProperties;
    use parquet::file::writer::SerializedFileWriter;
    use parquet::schema::parser::parse_message_type;
    use std::sync::Arc;

    let schema = Arc::new(
        parse_message_type(
            "message hour { required int64 trade_time; required int64 trade_id; required boolean is_buyer_maker;
             required binary price (UTF8); required binary quantity (UTF8); }",
        )
        .unwrap(),
    );
    let mut file = Vec::new();
    let props = Arc::new(WriterProperties::builder().build());
    let mut w = SerializedFileWriter::new(&mut file, schema, props).unwrap();
    let mut rg = w.next_row_group().unwrap();
    let mut col = 0;
    while let Some(mut c) = rg.next_column().unwrap() {
        match col {
            0 | 1 => {
                let v: Vec<i64> = rows
                    .iter()
                    .map(|r| if col == 0 { r.0 } else { r.1 })
                    .collect();
                c.typed::<Int64Type>().write_batch(&v, None, None).unwrap();
            }
            2 => {
                let v: Vec<bool> = rows.iter().map(|r| r.2).collect();
                c.typed::<BoolType>().write_batch(&v, None, None).unwrap();
            }
            _ => {
                let v: Vec<ByteArray> = rows
                    .iter()
                    .map(|r| ByteArray::from(if col == 3 { r.3 } else { r.4 }))
                    .collect();
                c.typed::<ByteArrayType>()
                    .write_batch(&v, None, None)
                    .unwrap();
            }
        }
        c.close().unwrap();
        col += 1;
    }
    rg.close().unwrap();
    w.close().unwrap();
    file
}

#[test]
fn the_vendors_rows_become_the_prints_the_public_reader_gives() {
    // out of time order, two fills of one ms, side and price, one row given twice
    let file = trade_file(&[
        (2_000, 7, true, "0.5", "3"),
        (1_000, 1, false, "0.25", "1.5"),
        (1_000, 2, false, "0.25", "2"),
        (1_000, 2, false, "0.25", "2"),
        (1_000, 3, true, "0.25", "1"),
    ]);
    let (rows, twice) = vendor_rows(trades(&file).unwrap());
    assert_eq!((rows.len(), twice), (4, 1));
    let p = vendor_prints(&rows).unwrap();
    assert_eq!(p.t, [1_000, 1_000, 2_000]);
    assert_eq!(p.px, [25_000_000, 25_000_000, 50_000_000]);
    assert_eq!(p.sell, [false, true, true]);
    assert_eq!((p.qty.as_slice(), p.dec), ([35u64, 10, 30].as_slice(), 1));
}

#[test]
fn an_empty_file_is_no_print_and_a_broken_one_is_an_error() {
    assert!(trades(&trade_file(&[])).unwrap().is_empty());
    assert!(trades(b"not a parquet file").is_err());
}

#[test]
fn a_missing_or_short_hour_is_holed_and_never_a_quiet_one() {
    let row = |t: i64, px: i64, qty: u64| TradeRow {
        t,
        id: t,
        sell: false,
        px,
        px_inexact: false,
        qty,
        dec: 0,
    };
    let stat = HourStat::of(&[row(1_000, 100, 2), row(61_000, 104, 3)], &[100, 104]);
    let second = stat.minutes[1];
    let k = |high, low, size: u128| Candle {
        high,
        low,
        close: high,
        size: size * 100_000_000,
        turnover: 0.0,
    };
    // the close before (102) is taken into both
    assert!(!holed(second.as_ref(), &k(104, 102, 3), Some(102), false));
    assert!(holed(second.as_ref(), &k(104, 104, 3), Some(102), false));
    assert!(holed(second.as_ref(), &k(104, 102, 4), Some(102), false));
    // no file, or no print, while the candle has size
    assert!(holed(second.as_ref(), &k(104, 102, 3), Some(102), true));
    assert!(holed(None, &k(104, 102, 1), Some(102), false));
    // the venue says nothing traded: a quiet minute, file or not
    assert!(!holed(None, &k(102, 102, 0), Some(102), true));
}

#[test]
fn a_candle_cache_gives_exact_sizes_and_tells_an_unknown_contract_from_a_silent_one() {
    let text = "open_ms\thigh\tlow\tclose\tvolume\tturnover\n3600000\t0.5\t0.4\t0.45\t12.5\t6\n";
    let c = parse_cache(text, 3_600_000).unwrap().unwrap();
    assert_eq!((c[&1].high, c[&1].size), (50_000_000, 1_250_000_000));
    assert_eq!(e8(b"0.00000001"), Some(1));
    assert!(parse_cache("unknown\n", 60_000).unwrap().is_none());
    assert!(
        parse_cache("open_ms\thigh\tlow\tclose\tvolume\tturnover\n", 60_000)
            .unwrap()
            .is_some_and(|c| c.is_empty())
    );
}

#[test]
fn a_difference_from_the_public_file_is_named_by_its_cause() {
    let a = [(1, false, 10, 1u128), (1, false, 11, 1), (2, true, 10, 5)];
    assert!(causes(&a, &a).starts_with("equal"));
    assert!(causes(&a, &[a[1], a[0], a[2]]).contains("another order"));
    assert!(causes(&a, &[a[0], a[1]]).contains("only in the public file 1"));
    assert!(causes(&a, &[a[0], a[1], (3, true, 10, 5)]).contains("a ms apart 1"));
}
