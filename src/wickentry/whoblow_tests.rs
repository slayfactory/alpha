use super::whoblow::{blows_of, marks, twin_share, Table, Tape};
use super::whoblow_read::{
    bootstrap, borders, capped_not_above_model, class, deposit_takes, holm, repriced, size_bin,
    third, word, Trade, M,
};

/// `(t, price, quantity, buyer was the maker)`
type Print = (i64, i64, i64, bool);

fn columns(v: &[Print]) -> (Vec<i64>, Vec<i64>, Vec<i64>, Vec<bool>) {
    (
        v.iter().map(|x| x.0).collect(),
        v.iter().map(|x| x.1).collect(),
        v.iter().map(|x| x.2).collect(),
        v.iter().map(|x| x.3).collect(),
    )
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// A rise (our side -1) from 1000 to 1100: the way is made 20 in the first moving millisecond, 70 in the second, 10 in the third.
#[test]
fn one_orders_place_of_a_rise() {
    let (t, p, q, bm) = columns(&[
        (10_000, 1000, 1, false),
        (20_000, 1020, 5, false),
        (20_003, 1040, 5, false),
        (20_003, 1090, 5, false),
        (20_004, 1080, 5, true),
        (20_009, 1100, 5, false),
        (20_010, 1050, 5, true),
    ]);
    let tp = Tape {
        t: &t,
        p: &p,
        q: &q,
        bm: &bm,
    };
    let m = marks(&tp, -1, 20_000, Some(1100));
    assert_eq!(m.status, "ok");
    assert_eq!(m.ref_tape, 1000);
    assert!(close(m.one, 0.7), "{}", m.one);
    assert!(close(m.place, 0.2), "{}", m.place);
    // the millisecond with a seller's print alone does not count
    assert_eq!(m.orders, 3);
    assert_eq!(m.t_e, 20_009);
}

/// The millisecond that reaches `E` = 1100 goes on to 1300 after the bounce: nothing past `E` is read.
#[test]
fn the_millisecond_of_the_extreme_is_cut_at_it() {
    let (t, p, q, bm) = columns(&[
        (10_000, 1000, 1, false),
        (20_000, 1050, 5, false),
        (20_003, 1100, 5, false),
        (20_003, 1070, 5, true),
        (20_003, 1300, 5, false),
    ]);
    let tp = Tape {
        t: &t,
        p: &p,
        q: &q,
        bm: &bm,
    };
    let m = marks(&tp, -1, 20_000, Some(1100));
    assert_eq!((m.status, m.t_e, m.orders), ("ok", 20_003, 2));
    assert!(close(m.one, 0.5) && close(m.max1s, 10.0), "{m:?}");
}

#[test]
fn a_blow_with_no_print_a_second_before_is_unknown() {
    let (t, p, q, bm) = columns(&[(20_000, 1020, 5, false)]);
    let tp = Tape {
        t: &t,
        p: &p,
        q: &q,
        bm: &bm,
    };
    let m = marks(&tp, -1, 20_000, Some(1100));
    assert_eq!(m.status, "no-ref");
    assert!(m.one.is_nan() && m.twins.is_nan());
}

#[test]
fn twins_counts_quantities_that_stand_three_times_on_the_own_side() {
    let mut v: Vec<Print> = (0..3).map(|i| (100 + i, 10, 7, false)).collect();
    v.extend([(200, 10, 8, false), (201, 10, 8, false), (202, 10, 9, true)]);
    let (t, p, q, bm) = columns(&v);
    let tp = Tape {
        t: &t,
        p: &p,
        q: &q,
        bm: &bm,
    };
    let (share, n) = twin_share(&tp, 1, 0, 1000);
    assert_eq!(n, 5);
    assert!(close(share, 0.6), "{share}");
}

#[test]
fn a_list_keeps_the_cells_asked_and_drops_the_coin() {
    let tab = Table::parse(
        "cell\tcoin\tsd\tt_blow_ms\tt_bounce_ms\tref_price\textreme\n401\tAAA\t1\t5\t6\t2.0\t1.5\n421\tAAA\t1\t7\t8\t2.0\t1.5\n401\tLYNUSDT\t1\t9\t10\t2.0\t1.5\n",
    );
    let b = blows_of(&tab, &[401], "LYNUSDT");
    assert_eq!(b.len(), 1);
    assert_eq!(b.first().map(|x| (x.t0, x.t_bounce)), Some((5, 6)));
}

#[test]
fn thirds_come_from_the_marks_alone() {
    let b = borders(&[9.0, 1.0, f64::NAN, 5.0, 2.0, 8.0, 7.0, 3.0]).expect("borders");
    assert!(close(b.0, 3.0) && close(b.1, 7.0), "{b:?}");
    assert_eq!(third(3.0, b), -1);
    assert_eq!(third(5.0, b), 0);
    assert_eq!(third(7.0, b), 1);
}

#[test]
fn holm_steps_down_and_stays_monotone() {
    let h = holm(&[0.04, 0.001, 0.03, 0.5]);
    for (got, want) in h.iter().zip([0.09, 0.004, 0.09, 0.5]) {
        assert!(close(*got, want), "{h:?}");
    }
}

#[test]
fn bootstrap_of_equal_clusters_has_no_noise() {
    let c = vec![[0.0, 1.0, 1.0, 1.0]; 20];
    let b = bootstrap(&c);
    assert!(close(b.diff, 1.0) && close(b.se, 0.0));
    assert!(close(b.lo, 1.0) && b.p < 0.001);
}

#[test]
fn the_word_needs_the_same_sign_everywhere() {
    assert_eq!(word(0.7, 0.01, 0.5, 0.9, 0.6, 0.2), "seen");
    assert_eq!(
        word(0.7, 0.01, -0.5, 0.9, 0.6, 0.2),
        "less than 0.56 R is not excluded"
    );
}

#[test]
fn bins_and_classes() {
    assert_eq!(size_bin(4.999), "4-5");
    assert_eq!(size_bin(5.0), "5-6");
    assert_eq!(class(3.0, 14.9), "wild");
    assert_eq!(class(-4.0, 20.0), "strong");
}

/// A long of 100 $ walked out at 101 for +98 bps: at 100 it makes 100 bps less; an empty price keeps the walked one.
#[test]
fn a_lot_priced_at_another_exit() {
    assert!(close(
        repriced(100.0, 98.0, 1.0, 100.0, 101.0, 100.0),
        -0.02
    ));
    assert!(close(
        repriced(100.0, 98.0, -1.0, 100.0, 101.0, 100.0),
        1.98
    ));
    assert!(close(
        repriced(100.0, 98.0, 1.0, 100.0, 101.0, f64::NAN),
        0.98
    ));
}

fn lot(usds: [f64; 4]) -> Trade {
    Trade {
        coin: "AAA".into(),
        sd: 1,
        day: 0,
        oct: true,
        r: 0.0,
        usd: 0.0,
        real_price: true,
        usds,
        rs: [0.0; 4],
        m: M {
            one: 0.0,
            twins: 0.0,
            place: 0.0,
            orders: 0.0,
            step: 0.0,
            n0: 0.0,
            m1: 0.0,
            h1: 0.0,
            wave: 0,
            max1s: 0.0,
        },
        grid: 0,
        phase: String::new(),
        job: String::new(),
        pos: String::new(),
        t_in: 0,
        t_out: 0,
        size: 0.0,
    }
}

/// 300 $ held: the next 300 $ does not fit until the first has left; another grid has its own 500 $.
#[test]
fn one_deposit_a_grid_refuses_the_lot_that_does_not_fit() {
    let at = |grid, t_in, t_out| Trade {
        grid,
        t_in,
        t_out,
        size: 300.0,
        ..lot([0.0; 4])
    };
    let all = [at(0, 10, 50), at(0, 20, 30), at(0, 50, 60), at(1, 20, 30)];
    let took: Vec<(usize, i64)> = deposit_takes(&all)
        .iter()
        .map(|t| (t.grid, t.t_in))
        .collect();
    assert_eq!(took, [(0, 10), (0, 50), (1, 20)]);
}

/// One lot may beat the model; the sum of the same lots may not.
#[test]
fn a_capped_sum_above_the_model_stops_the_reading() {
    let ok = [lot([2.0, 0.0, 0.0, 1.0]), lot([-1.0, 0.0, 0.0, 1.0])];
    assert!(capped_not_above_model(&ok).is_ok());
    let bad = [lot([1.0, 3.0, 0.0, 2.0])];
    assert!(capped_not_above_model(&bad).is_err());
}
