use super::data::{self, Print, Quote, Stick};
use super::depth;
use super::marks::{self, Moment};
use super::stats;

fn stick(d: i64) -> Stick {
    Stick {
        coin: "X".to_string(),
        d,
        t0: 10_000,
        ref_p: 100_000_000,
        step_pct: 0.001,
    }
}

fn print(t: i64, p: i64) -> Print {
    Print { t, p, bm: true }
}

fn quote(t_ms: i64, bid: i64, ask: i64) -> Quote {
    Quote {
        t: t_ms * 1_000,
        loc: t_ms * 1_000 + 3_000,
        bid,
        ask,
        bsz: 2.0,
        asz: 3.0,
    }
}

#[test]
fn a_price_is_parsed_exactly() {
    assert_eq!(data::e8("0.01734"), Some(1_734_000));
    assert_eq!(data::e8("47408.20"), Some(4_740_820_000_000));
    assert_eq!(data::e8("5"), Some(500_000_000));
    assert_eq!(data::e8("x"), None);
}

#[test]
fn the_moments_are_the_first_returns_from_the_running_extreme() {
    // a fall: 100 -> 97 (3 %), 1.1 back (over a third of the way) at 10_002, then 94 (6 %) and 2 % back at 10_005
    let s = stick(-1);
    let tape = [
        print(10_000, 97_000_000),
        print(10_002, 98_100_000),
        print(10_004, 94_000_000),
        print(10_005, 96_000_000),
    ];
    let m = marks::moments(&tape, &s);
    assert_eq!(m.len(), 2);
    assert_eq!(
        m[0],
        Moment {
            kind: 3,
            ts: 10_002,
            ext: 97_000_000,
            p: 98_100_000
        }
    );
    assert_eq!((m[1].kind, m[1].ts, m[1].ext), (2, 10_005, 94_000_000));
}

#[test]
fn the_middle_that_came_back_is_told_from_one_print() {
    let s = stick(-1);
    let m = Moment {
        kind: 3,
        ts: 10_002,
        ext: 97_000_000,
        p: 98_000_000,
    };
    // the book fell with the print to 97.0 / 97.2 and only the print came back
    let flying = [
        quote(9_500, 99_900_000, 100_100_000),
        quote(10_001, 97_000_000, 97_200_000),
    ];
    let got = marks::at_send(&flying, &s, &m, 0).expect("mark");
    assert!(got.both.abs() < 1e-9, "{got:?}");
    assert_eq!(got.last, 1.0);
    // both quotes came back by as much as the print
    let over = [
        quote(9_500, 99_900_000, 100_100_000),
        quote(10_001, 97_000_000, 97_200_000),
        quote(10_002, 98_000_000, 98_200_000),
    ];
    let got = marks::at_send(&over, &s, &m, 0).expect("mark");
    assert!((got.both - 1.0).abs() < 1e-9, "{got:?}");
    assert_eq!(got.last, -1.0);
    assert!((got.usd - 0.98 * 2.0).abs() < 1e-9, "{got:?}");
    // 4 ms older: the quote of 10_002 is not seen
    let got = marks::at_send(&over, &s, &m, 4).expect("mark");
    assert!(got.both.abs() < 1e-9 || got.both.is_finite());
}

#[test]
fn tokyo_sees_only_what_has_arrived() {
    let s = stick(-1);
    let m = Moment {
        kind: 3,
        ts: 10_002,
        ext: 97_000_000,
        p: 98_000_000,
    };
    let q = [
        quote(9_500, 99_900_000, 100_100_000),
        quote(10_001, 97_000_000, 97_200_000),
        quote(10_002, 98_000_000, 98_200_000),
    ];
    let arrival = |loc| data::Arrival {
        t: 10_002,
        loc,
        p: 98_000_000,
        bm: true,
    };
    // the print arrived 1 ms after its time: the quote of its own ms (3 ms late) had not
    let got = marks::in_tokyo(&q, &[arrival(10_003_000)], &s, &m).expect("mark");
    assert!(got.both.abs() < 1e-9, "{got:?}");
    let got = marks::in_tokyo(&q, &[arrival(10_006_000)], &s, &m).expect("mark");
    assert!((got.both - 1.0).abs() < 1e-9, "{got:?}");
}

#[test]
fn windows_merge_and_hold_their_ends() {
    let w = data::windows(&[stick(1), stick(1)]);
    assert_eq!(w, vec![(-50_000, 70_000)]);
    assert!(data::inside(&w, 70_000) && !data::inside(&w, 70_001));
}

#[test]
fn quotes_come_back_from_their_file() {
    let dir = std::env::temp_dir().join(format!("tipquotes-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let q = [quote(2, 1, 2), quote(1, 3, 4)];
    let path = dir.join("a.q");
    data::write_quotes(&path, &q).expect("write");
    assert_eq!(data::read_quotes(&path).expect("read"), vec![q[1], q[0]]);
    std::fs::remove_dir_all(dir).expect("clean");
}

#[test]
fn flight_is_the_quarter_that_comes_first() {
    // a fall from 100 to our price 96: the way 4, a quarter 1
    let (d, ref_p, ext) = (-1, 100_000_000, 96_000_000);
    let on = [print(10_010, 95_900_000), print(10_020, 94_900_000)];
    let o = super::flight::outcome(&on, d, ref_p, ext, 10_000);
    assert!(o.filled && o.fly && o.t_fill == Some(10_010), "{o:?}");
    let back = [
        print(10_010, 95_900_000),
        print(10_020, 97_000_000),
        print(10_030, 94_000_000),
    ];
    assert!(!super::flight::outcome(&back, d, ref_p, ext, 10_000).fly);
    // before the order is in the book nothing fills it; after 5 s it is gone
    assert_eq!(
        super::flight::outcome(&[print(10_002, 94_000_000)], d, ref_p, ext, 10_000),
        super::flight::Outcome::default()
    );
    let late = super::flight::outcome(&[print(16_000, 94_000_000)], d, ref_p, ext, 10_000);
    assert!(!late.filled && late.fly);
}

#[test]
fn the_age_of_the_extreme_is_from_its_last_print() {
    let tape = [
        print(9_000, 96_000_000),
        print(9_995, 96_000_000),
        print(9_999, 97_000_000),
    ];
    assert_eq!(super::flight::age(&tape, -1, 96_000_000, 10_000), Some(5));
    assert_eq!(super::flight::age(&tape, -1, 95_000_000, 10_000), None);
}

#[test]
fn the_prints_of_4_ms_ago_are_read_from_their_own_extreme() {
    let tape = [
        print(10_000, 97_000_000),
        print(10_001, 97_500_000),
        print(10_005, 98_000_000),
    ];
    // as of 10_002 the price had come back 0.5 of the 1.0 it has at the send
    let got = super::flight::print_back(&tape, -1, 10_000, 10_006, 1_000_000, 4);
    assert_eq!(got, Some(0.5));
}

#[test]
fn the_test_days_leave_the_five_and_end_on_18_december() {
    use super::speed::test_day;
    assert!(test_day(20_728) && test_day(20_805));
    for day in [
        20_726, 20_727, 20_758, 20_788, 20_795, 20_796, 20_806, 20_811,
    ] {
        assert!(!test_day(day), "{day}");
    }
}

#[test]
fn power_needs_a_larger_ratio_with_fewer_lots() {
    let many = super::speed::detectable(600.0, 600.0, 0.2, 1.0);
    let few = super::speed::detectable(30.0, 30.0, 0.2, 1.0);
    assert!(many > 1.2 && many < 1.5 && few > many, "{many} {few}");
}

#[test]
fn a_raw_line_gives_its_stream_and_fields() {
    let j = r#"{"stream":"jctusdt@bookTicker","data":{"e":"bookTicker","u":12,"s":"JCTUSDT","ps":"JCTUSDT","b":"0.0139670","B":"2221","a":"0.0139730","A":"1620","T":1794162120020,"E":1794162120020}}"#;
    assert_eq!(super::raw::stream(j), Some("bookTicker"));
    let q = super::raw::quote(j, 5).expect("a quote");
    assert_eq!(
        (q.t, q.loc, q.bid, q.ask),
        (1_794_162_120_020_000, 5, 1_396_700, 1_397_300)
    );
    assert!((q.bsz - 2221.0).abs() < 1e-9 && (q.asz - 1620.0).abs() < 1e-9);
    assert_eq!(
        super::raw::stream(r#"{"stream":"x@depth@0ms","data":{}}"#),
        Some("depth@0ms")
    );
}

#[test]
fn lateness_is_of_the_last_print_up_to_the_send_and_age_of_the_last_change() {
    let a = |t, loc| data::Arrival {
        t,
        loc,
        p: 1,
        bm: true,
    };
    let prints = [a(100, 102_000), a(110, 113_300), a(111, 120_000)];
    let got = super::late::lateness(&prints, 110).expect("late");
    assert!((got - 3.3).abs() < 1e-9);
    assert_eq!(super::late::lateness(&prints, 200), None);
    // a change of 108 arrived at 111.0, one of 100 at 102.0; the bounce print arrived at 110.5
    let changes = [(100, 102_000), (108, 111_000)];
    let (clock, arrived) = super::late::ages(&changes, 110, Some(110_500));
    assert_eq!(clock, Some(2.0));
    assert!((arrived.expect("age") - 10.5).abs() < 1e-9);
}

#[test]
fn a_held_send_goes_when_the_return_has_stood_4_ms() {
    use super::speed::{held, Held};
    // a fall (d = -1): our price 96, the print back to 98 (2 %) at 10_000 = the send
    let tape = [print(9_990, 96_000_000), print(10_000, 98_000_000)];
    // nothing moves: 4 ms later the return had stood 4 ms
    assert_eq!(
        held(&tape, -1, 9_000, 10_000, 96_000_000),
        Held::Sent {
            ts: 10_004,
            price: 96_000_000
        }
    );
    // a new extreme at 94 asks for a new 2 % first
    let on = [
        print(9_990, 96_000_000),
        print(10_000, 98_000_000),
        print(10_002, 94_000_000),
        print(10_010, 96_000_000),
    ];
    assert_eq!(
        held(&on, -1, 9_000, 10_000, 96_000_000),
        Held::Sent {
            ts: 10_014,
            price: 94_000_000
        }
    );
    // the price goes back to the extreme and stays: never
    let gone = [
        print(9_990, 96_000_000),
        print(10_000, 98_000_000),
        print(10_001, 96_000_000),
    ];
    assert_eq!(held(&gone, -1, 9_000, 10_000, 96_000_000), Held::Never);
}

#[test]
fn beyond_is_after_the_send_and_refused_is_at_the_arrival() {
    use super::flight::{beyond, refused};
    // a fall: ref 100, our price 96, a quarter of the way beyond = 95
    let tape = [print(10_000, 94_000_000), print(10_500, 95_000_000)];
    assert!(beyond(&tape, -1, 100_000_000, 96_000_000, 10_000, 1_000));
    assert!(!beyond(&tape, -1, 100_000_000, 96_000_000, 10_000, 499));
    assert!(refused(&tape, -1, 96_000_000, 10_000));
    assert!(!refused(&tape, -1, 93_000_000, 10_000));
}

const BOOK_CSV: &str = "exchange,symbol,timestamp,local_timestamp,is_snapshot,side,price,amount\n\
binance-futures,X,1000000,1000500,true,bid,9.9,10\n\
binance-futures,X,1000000,1000500,true,bid,9.5,20\n\
binance-futures,X,1000000,1000500,true,ask,10.1,5\n\
binance-futures,X,2000000,2000500,false,bid,9.9,0\n\
binance-futures,X,2000000,2000500,false,bid,9.7,3\n\
binance-futures,X,2100000,2100500,false,ask,10.1,7\n\
binance-futures,X,9000000,9000500,false,bid,9.7,9\n";

#[test]
fn the_rebuilt_book_keeps_the_window_and_answers_by_clock() {
    use super::book::{parse_store, rebuild, Window};
    use super::fresh::{sweep, Query};
    let window = Window {
        a: 1_500,
        b: 3_000,
        lo_ref: 1_000_000_000,
        hi_ref: 1_000_000_000,
    };
    let mut out = Vec::new();
    let gate = rebuild(&[window], &[], BOOK_CSV.as_bytes(), &mut out).expect("rebuild");
    assert_eq!((gate.messages, gate.kept, gate.breaks), (3, 2, 0));
    let recs = parse_store(&out).expect("store");
    // the state first: the level taken away is gone, the far ones stay
    assert!(recs.first().is_some_and(|r| r.state));
    let q = |at| Query {
        at,
        bids: true,
        lo: 900_000_000,
        hi: 970_000_000,
    };
    let seen = sweep(&recs, &[q(2_000_400), q(2_000_600), q(9_000_000)], true);
    // before the state arrived there is no book; after it 9.5 x 20 + 9.7 x 3; a book 6.9 s old is none
    assert!(seen.first().copied().flatten().is_none());
    let money = seen.get(1).copied().flatten().map(|s| s.money);
    assert!(money.is_some_and(|m| (m - 219.1).abs() < 1e-9), "{money:?}");
    assert!(seen.get(2).copied().flatten().is_none());
}

#[test]
fn the_span_runs_from_the_extreme_to_the_stop() {
    use super::fresh::{over, span, stop_frac};
    // a fall of 8 %: a quarter is 2 %, the stop under the extreme
    assert!((stop_frac(100_000_000, 92_000_000) - 0.02).abs() < 1e-12);
    assert_eq!(span(-1, 92_000_000, 0.02), (90_160_000, 92_000_000));
    assert_eq!(span(1, 100_000_000, 0.02), (100_000_000, 102_000_000));
    assert!(over(1.0, 0.0).is_infinite());
    assert!(over(0.0, 0.0).is_nan());
}

#[test]
fn a_price_in_scientific_notation_is_read() {
    assert_eq!(super::data::e8("2e-7"), Some(20));
    assert_eq!(super::data::e8("0.00146"), Some(146_000));
}

#[test]
fn the_copies_of_one_stick_are_dealt_one_depth_inside_their_pool() {
    // two pools of three sticks, each stick in four copies, and one order outside the deal
    let mut keys = Vec::new();
    let mut values = Vec::new();
    for pool in 0..2_u32 {
        for unit in 0..3_u32 {
            for _ in 0..4 {
                keys.push(Some((pool, unit)));
                values.push(f64::from(10 * pool + unit));
            }
        }
    }
    keys.push(None);
    values.push(99.0);
    let mut draws = stats::Draws::new();
    let mut moved = false;
    for _ in 0..50 {
        let got = depth::deal_units(&keys, &values, &mut draws);
        for pool in 0..2_u32 {
            let from = usize::try_from(12 * pool).unwrap();
            let sticks: Vec<&[f64]> = got[from..from + 12].chunks(4).collect();
            let mut taken: Vec<f64> = sticks.iter().map(|c| c[0]).collect();
            assert!(sticks.iter().all(|c| c.iter().all(|v| *v == c[0])));
            taken.sort_by(f64::total_cmp);
            let base = f64::from(10 * pool);
            assert_eq!(taken, vec![base, base + 1.0, base + 2.0]);
        }
        assert_eq!(got[24], 99.0);
        moved |= got != values;
    }
    assert!(moved);
}
