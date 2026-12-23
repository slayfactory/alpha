//! Hand cases of `book stophole`: a long's and a short's stop, the books it reads (first at or after, $ to a bound), a thin book, an old
//! one, a size over the depth, and the word of the gate.

use super::super::hour::{Dec, Raw, Table};
use super::*;

fn prints<'a>(t: &'a [i64], p: &'a [f64], bm: &'a [bool]) -> Tape<'a> {
    Tape { t, p, bm }
}

#[test]
fn the_stop_fires_at_the_print_whose_fill_is_the_stored_one() {
    let t = [100, 105, 110, 112, 120, 130];
    // a long sells into buyers: its own prints are the sell-aggressor ones
    let p = [10.0, 9.9, 9.4, 9.3, 9.2, 9.1];
    let bm = [false, false, true, false, true, true];
    let tape = prints(&t, &p, &bm);
    let at = |t_out| stop_fired(&tape, 100, t_out, 1.0, 9.5, 4);
    assert_eq!(at(120).map(|f| (f.t, f.first)), Some((110, true)));
    assert_eq!(at(130).map(|f| (f.t, f.first)), Some((120, false)));
    assert_eq!(at(112), None);
    // the short mirrored
    let p = [10.0, 10.1, 10.6, 10.7, 10.8, 10.9];
    let bm = [true, true, false, true, false, false];
    let tape = prints(&t, &p, &bm);
    let fired = stop_fired(&tape, 100, 120, -1.0, 10.5, 4);
    assert_eq!(fired.map(|f| (f.t, f.first)), Some((110, true)));
}

#[test]
fn the_bound_lies_beyond_the_stop_on_the_loss_side() {
    assert!((bound(1, 100.0, 0.2) - 99.8).abs() < 1e-12);
    assert!((bound(-1, 100.0, 0.2) - 100.2).abs() < 1e-12);
}

fn dec(m: u64) -> Dec {
    Dec { m, dp: 0 }
}

fn raw(tx: i64, u: i64, snap: bool, bid: bool, price: u64, qty: u64) -> Raw {
    Raw {
        tx,
        u,
        pu: if snap { -1 } else { u - 1 },
        snap,
        bid,
        price: dec(price),
        qty: dec(qty),
    }
}

/// a snapshot at 1000; at 1010 the best bid is gone and a lower one stands; at 1050 that one shrinks
fn stored() -> store::Stored {
    let mut table = Table::default();
    for r in [
        raw(1000, 10, true, true, 100, 2),
        raw(1000, 10, true, false, 101, 1),
        raw(1010, 11, false, true, 100, 0),
        raw(1010, 11, false, true, 99, 5),
        raw(1050, 12, false, true, 99, 1),
    ] {
        table.push(&r);
    }
    let bytes = store::encode(&table, 1, &store::ALL).unwrap();
    store::Stored::from_bytes(bytes).unwrap()
}

#[test]
fn the_first_book_is_the_one_stamped_at_or_after_the_arrival() {
    let s = stored();
    let got = s.first_from(&[1005, 1010, 1011, 1051]).unwrap();
    let seen: Vec<_> = got.iter().map(|a| a.book.map(|b| (b.bid, b.age))).collect();
    assert_eq!(
        seen,
        vec![Some((99.0, 5)), Some((99.0, 0)), Some((99.0, 39)), None]
    );
    // the stored walk's reader asks the last book at or before
    let before = s.answer(&[1005]).unwrap();
    assert_eq!(
        before.first().and_then(|a| a.book).map(|b| (b.bid, b.age)),
        Some((100.0, 5))
    );
}

#[test]
fn the_money_to_a_bound_counts_the_levels_from_the_best_to_it() {
    let s = stored();
    let ask = |t, price, bid| LevelAsk { t, price, bid };
    let got = s
        .bound_usd(&[
            ask(1000, 100.0, true),
            ask(1000, 101.0, false),
            ask(1010, 99.5, true),
            ask(1010, 99.0, true),
            ask(1010, 100.5, false),
        ])
        .unwrap();
    assert_eq!(
        got,
        vec![Some(200.0), Some(101.0), Some(0.0), Some(495.0), Some(0.0)]
    );
}

fn lot(sd: i8, notional: f64) -> Lot {
    Lot {
        file: 0,
        cell: CELL,
        phase: "0".into(),
        job: "2026-10".into(),
        coin: "X".into(),
        pos: "1".into(),
        lot: "1".into(),
        sd,
        rung: "100".into(),
        t_in: 0,
        p_in: 100.0,
        t_out: 10,
        p_out: 99.0,
        how: HOW_STOP,
        net_bps: 0.0,
        net_usd: 0.0,
        mfe_bps: 0.0,
        mae_bps: 0.0,
        size_usd: Some(notional),
        taker_netted: false,
        planned: None,
    }
}

fn thin(age: i64) -> Book {
    Book {
        bid: 100.0,
        ask: 100.1,
        age,
        sgap: -1,
        b: [500.0; 14],
        a: [500.0; 14],
    }
}

#[test]
fn a_thin_book_an_old_one_and_a_size_over_the_depth() {
    // 1 000 $ into 500 $ of bids: the first 500 $ cost the mean of the first band, the rest lies 12 % away
    let lots = [lot(1, 1000.0)];
    let books = |b: Book| Books::from([("X".to_string(), HashMap::from([(10, Some(b))]))]);
    let w = walk::walk(&lots, &books(thin(3)), 0, MAX_AGE_MS);
    let px = w.first().and_then(|w| w.real).map(|r| r.0).unwrap();
    assert!((px - 93.9875).abs() < 1e-9, "{px}");
    assert!(over_depth(&thin(3), 1, 10.0));
    assert!(!over_depth(&thin(3), 1, 4.0));
    let w = walk::walk(&lots, &books(thin(MAX_AGE_MS + 1)), 0, MAX_AGE_MS);
    assert_eq!(w.first().map(|w| w.status), Some(Status::Frozen));
}

fn rec(sd: i8, day: i64, px: [f64; TIMES]) -> Rec {
    Rec {
        stop: true,
        sd,
        day,
        fine: Some(false),
        fast: false,
        notional: 1000.0,
        p_in: 100.0,
        level: Some(99.0),
        own: Some(98.0),
        px: px.iter().map(|&p| [Some(p); 4]).collect(),
    }
}

#[test]
fn the_word_is_the_best_of_four_delays_over_100_usd_with_its_band() {
    // times: walk, 0, 10, 25, 50, 100, ... ; a long gains 2 % at 25 ms, a short (price down is its gain) 1 % at 50 ms
    let long = rec(
        1,
        FIRST_DAY,
        [
            98.0, 98.0, 98.0, 100.0, 98.0, 98.0, 98.0, 98.0, 98.0, 98.0, 98.0,
        ],
    );
    let short = rec(
        -1,
        FIRST_DAY + 3,
        [
            98.0, 98.0, 98.0, 98.0, 97.0, 98.0, 98.0, 98.0, 98.0, 98.0, 98.0,
        ],
    );
    assert!((long.gain(100.0, 98.0) - 20.0).abs() < 1e-9);
    assert!((short.gain(97.0, 98.0) - 10.0).abs() < 1e-9);
    let many: Vec<Rec> = (0..BLOCKS)
        .flat_map(|b| {
            let day = FIRST_DAY + 3 * i64::try_from(b).unwrap();
            let mut x = long.clone();
            x.day = day;
            std::iter::repeat_with(move || x.clone()).take(10)
        })
        .collect();
    let of: Vec<&Rec> = many.iter().collect();
    let (d, sum, lo, _, hole) = best_of(&of, FIRST, 1.0);
    assert_eq!(d, 25);
    assert!((sum - 20.0 * 270.0).abs() < 1e-6 && lo > 0.0 && hole);
    let one = [&short];
    let (d, sum, _, _, hole) = best_of(&one, FIRST, 1.0);
    assert_eq!((d, hole), (50, false));
    assert!((sum - 10.0).abs() < 1e-9);
}

#[test]
fn ranks_and_tails() {
    let v = [-5.0, -1.0, 0.0, 2.0];
    assert!((quantile(&v, 0.5) - -1.0).abs() < 1e-12);
    assert!((quantile(&v, 0.75) - 0.0).abs() < 1e-12);
    assert!((tail_sum(&v, 0.05) - -5.0).abs() < 1e-12);
    assert!((tail_sum(&v, 0.5) - -6.0).abs() < 1e-12);
}
