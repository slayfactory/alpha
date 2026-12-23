//! The trade on made-up prints.

use super::data::{assemble, lag_of};
use super::report::{granted, net, Trade};
use super::sim::*;
use crate::wickentry::book::hour::TradeRow;
use std::collections::BTreeSet;

/// The trigger's ms: 11 min 40 s into hour 0.
const T: i64 = 700_000;

/// Eleven minutes of calm on both exchanges at 100: a sale and a purchase a second, the receive lag 100 ms.
fn calm() -> (Prints, Prints) {
    let (mut bn, mut by) = (Prints::default(), Prints::default());
    for s in 0..700 {
        for p in [&mut bn, &mut by] {
            p.push(s * 1_000, 100.0, true, 1_000.0, 100.0);
            p.push(s * 1_000, 100.0, false, 1_000.0, 100.0);
        }
    }
    (bn, by)
}

/// A price of the burst, mirrored about 100 for a fall.
fn at(dir: f64, rise: f64) -> f64 {
    100.0 + dir * rise
}

/// Binance jumps to 2.9 % at T: the one who leaves it is there first (the trigger print), then the one who enters.
fn burst(dir: f64) -> (Prints, Prints) {
    let (mut bn, by) = calm();
    bn.push(T, at(dir, 2.9), dir > 0.0, 5_000.0, 100.0);
    bn.push(T, at(dir, 3.0), dir < 0.0, 5_000.0, 100.0);
    (bn, by)
}

/// Bybit takers of our side (`enter`) or of the other after the trigger.
fn by_print(by: &mut Prints, dir: f64, ms: i64, rise: f64, enter: bool, usd: f64) {
    let sell = if enter { dir < 0.0 } else { dir > 0.0 };
    by.push(T + ms, at(dir, rise), sell, usd, 100.0);
}

fn bn_print(bn: &mut Prints, dir: f64, ms: i64, rise: f64, leaving: bool) {
    let sell = if leaving { dir > 0.0 } else { dir < 0.0 };
    bn.push(T + ms, at(dir, rise), sell, 1_000.0, 100.0);
}

fn flat() -> Cfg {
    cells()[1]
}

fn measured() -> Cfg {
    cells()[0]
}

fn trig(bn: &Prints, by: &Prints, dir: f64) -> Trig {
    let i = bn.t.iter().position(|&t| t == T).unwrap();
    let st = standing(bn, by, bn.t[refs(bn)[i].unwrap()]).unwrap();
    Trig {
        i,
        dir,
        st,
        late: Late {
            bn_base: calm_median(bn, T),
            by_base: calm_median(by, T),
            ..Late::default()
        },
    }
}

fn have() -> BTreeSet<i64> {
    BTreeSet::from([0])
}

#[test]
fn the_cells_keep_the_page_s_five_ms_in_parts() {
    let c = cells();
    assert_eq!(c[0].name, "measured");
    assert_eq!(c[1].name, "flat");
    // Binance print -> order at Bybit: 5 ms; Bybit print -> order: 6 ms
    assert_eq!(BN_FEED_MS + c[1].our_ms + c[1].way_ms, 5);
    assert_eq!(c[1].by_feed_ms + c[1].our_ms + c[1].way_ms, 6);
    for (name, ms) in [("arr3", 3), ("arr9", 9), ("arr35", 35)] {
        let x = c.iter().find(|x| x.name == name).unwrap();
        assert_eq!(x.our_ms + x.way_ms, ms, "{name}");
    }
}

#[test]
fn the_move_is_read_from_a_print_a_second_old() {
    let (bn, _) = burst(1.0);
    let rf = refs(&bn);
    let i = bn.t.iter().position(|&t| t == T).unwrap();
    assert_eq!(bn.t[rf[i].unwrap()], T - 1_000);
    assert!((move_of(&bn, rf[i].unwrap(), i) - 0.029).abs() < 1e-12);
}

#[test]
fn the_order_long_and_short() {
    for dir in [1.0, -1.0] {
        let (bn, by) = burst(dir);
        let tr = trig(&bn, &by, dir);
        assert!((tr.st - 1.0).abs() < 1e-12);
        let o = order(&flat(), &bn, &by, &tr).unwrap();
        assert_eq!(o.arrive, T + 5);
        assert!((o.le - at(dir, 2.9)).abs() < 1e-12);
        assert!((o.en - 100.0).abs() < 1e-12);
        assert!((o.gap - 0.029).abs() < 1e-12);
    }
}

#[test]
fn nothing_after_the_decision_moves_the_order() {
    for dir in [1.0, -1.0] {
        for cell in [flat(), measured()] {
            let (bn, mut by) = burst(dir);
            // Bybit's print of the ms before is known, the one of the trigger's own ms is not (1 ms late)
            by_print(&mut by, dir, -1, 0.3, true, 100.0);
            let tr = trig(&bn, &by, dir);
            let want = order(&cell, &bn, &by, &tr).unwrap();
            assert!((want.en - at(dir, 0.3)).abs() < 1e-12);
            let (mut bn2, mut by2) = (bn.clone(), by.clone());
            // everything the robot does not hold at the decision, changed
            for k in tr.i + 1..bn2.len() {
                bn2.p[k] = at(dir, -20.0);
                bn2.lag[k] = 9_000.0;
            }
            for dt in [0, 1, 3, 50] {
                by_print(&mut by2, dir, dt, 2.8, true, 1e6);
                by_print(&mut by2, dir, dt, 2.8, false, 1e6);
                bn_print(&mut bn2, dir, dt + 1, -9.0, true);
            }
            let got = order(&cell, &bn2, &by2, &trig(&bn2, &by2, dir)).unwrap();
            assert_eq!(got.arrive, want.arrive);
            assert_eq!(
                (got.le, got.en, got.gap),
                (want.le, want.en, want.gap),
                "{} {dir}",
                cell.name
            );
        }
    }
}

#[test]
fn no_gap_to_lock_no_order() {
    let (mut bn, mut by) = calm();
    // Binance's far side is up 3 %, the one who sells there still gets 100.2: only 0.2 % beyond Bybit's ask
    bn.push(T - 2, 100.2, true, 1_000.0, 100.0);
    bn.push(T, 103.0, false, 1_000.0, 100.0);
    by.push(T - 1, 100.0, false, 1_000.0, 100.0);
    let tr = trig(&bn, &by, 1.0);
    assert!(order(&flat(), &bn, &by, &tr).is_none());
    // by the last prints of either side there would be 3 %
    let old = cells().into_iter().find(|c| c.name == "lastgap").unwrap();
    assert!(order(&old, &bn, &by, &tr).is_some());
}

#[test]
fn the_fill_takes_what_others_took_after_the_arrival() {
    for dir in [1.0, -1.0] {
        let (bn, mut by) = burst(dir);
        // the arrival's own ms is not ours
        by_print(&mut by, dir, 5, 0.0, true, 1_000.0);
        by_print(&mut by, dir, 6, 0.2, true, 200.0);
        // the other side and a price past the limit (2.9 % less 0.5 %) are not ours either
        by_print(&mut by, dir, 7, 0.1, false, 1_000.0);
        by_print(&mut by, dir, 7, 2.5, true, 1_000.0);
        by_print(&mut by, dir, 10, 1.0, true, 400.0);
        by_print(&mut by, dir, 11, 0.1, true, 400.0);
        let tr = trig(&bn, &by, dir);
        let o = order(&flat(), &bn, &by, &tr).unwrap();
        let f = fill(&flat(), &by, &tr, &o);
        assert_eq!(f.kind, Kind::Window);
        assert!((f.usd - 500.0).abs() < 1e-9);
        let coins = 200.0 / at(dir, 0.2) + 300.0 / at(dir, 1.0);
        assert!((f.px - 500.0 / coins).abs() < 1e-9, "{dir} {}", f.px);
        let own = Cfg {
            own_ms: true,
            ..flat()
        };
        assert!((fill(&own, &by, &tr, &o).px - 100.0).abs() < 1e-9);
        let rpi = Cfg {
            cut: 0.65,
            ..flat()
        };
        let f = fill(&rpi, &by, &tr, &o);
        assert!((f.usd - 390.0).abs() < 1e-9, "{}", f.usd);
    }
}

#[test]
fn the_quote_that_stood() {
    let dir = 1.0;
    let (bn, mut by) = burst(dir);
    by_print(&mut by, dir, 900, 0.4, true, 120.0);
    let tr = trig(&bn, &by, dir);
    let o = order(&flat(), &bn, &by, &tr).unwrap();
    let f = fill(&flat(), &by, &tr, &o);
    assert_eq!((f.kind, f.usd), (Kind::Quote, 120.0));
    assert!((f.px - 100.4).abs() < 1e-12);
    // the next one of our side got a worse price: no trade
    let (bn, mut by) = burst(dir);
    by_print(&mut by, dir, 8, 2.8, true, 120.0);
    by_print(&mut by, dir, 900, 0.4, true, 120.0);
    let tr = trig(&bn, &by, dir);
    assert_eq!(fill(&flat(), &by, &tr, &o).kind, Kind::Worse);
    // nobody within 1 s
    let (bn, mut by) = burst(dir);
    by_print(&mut by, dir, 1_006, 0.4, true, 120.0);
    let tr = trig(&bn, &by, dir);
    assert_eq!(fill(&flat(), &by, &tr, &o).kind, Kind::Silent);
}

/// Prints put in any order, in time order.
fn sorted(p: &Prints) -> Prints {
    let mut order: Vec<usize> = (0..p.len()).collect();
    order.sort_by_key(|&k| p.t[k]);
    let mut out = Prints::default();
    for k in order {
        out.push(p.t[k], p.p[k], p.sell[k], p.usd[k], p.lag[k]);
    }
    out
}

/// The trade filled at 100 at T + 6 and what closes it.
fn trade(cell: &Cfg, dir: f64, add: impl Fn(&mut Prints, &mut Prints)) -> Leave {
    let (mut bn, mut by) = burst(dir);
    by_print(&mut by, dir, 6, 0.0, true, 500.0);
    add(&mut bn, &mut by);
    let by = sorted(&by);
    let tr = trig(&bn, &by, dir);
    let o = order(cell, &bn, &by, &tr).unwrap();
    let f = fill(cell, &by, &tr, &o);
    assert_eq!(f.kind, Kind::Window);
    leave(cell, &bn, &by, &tr, &o, f.px, end_of(o.arrive, &have()))
}

#[test]
fn bybit_reaches_binance() {
    for dir in [1.0, -1.0] {
        let l = trade(&flat(), dir, |bn, by| {
            bn_print(bn, dir, 10, 2.9, true);
            // an old print of the one who leaves, before the arrival, would close at once: it must not
            by_print(by, dir, 3, 5.0, false, 100.0);
            by_print(by, dir, 20, 2.95, false, 100.0);
            by_print(by, dir, 30, 2.7, false, 100.0);
        });
        assert_eq!((l.how, l.call, l.x), ('a', T + 21, T + 26), "{dir}");
        // the worse of the print before the arrival of the exit and the first after it
        assert!((l.px - at(dir, 2.7)).abs() < 1e-12, "{dir} {}", l.px);
        assert!(!l.stale);
        assert!(l.follow > 0.029 && l.mfe > 0.029);
    }
}

#[test]
fn binance_comes_back() {
    for dir in [1.0, -1.0] {
        let l = trade(&flat(), dir, |bn, by| {
            bn_print(bn, dir, 30, -0.1, true);
            by_print(by, dir, 35, -0.1, false, 100.0);
        });
        assert_eq!((l.how, l.call, l.x), ('b', T + 30, T + 35), "{dir}");
        assert!((l.px - at(dir, -0.1)).abs() < 1e-12);
    }
}

#[test]
fn bybit_goes_against_us_as_far_as_the_gap() {
    for dir in [1.0, -1.0] {
        // entry 100, the gap 2.9 %: the stop stands 2.9 % against us
        let l = trade(&flat(), dir, |_, by| {
            by_print(by, dir, 40, -2.8, false, 100.0);
            by_print(by, dir, 50, -2.95, false, 100.0);
        });
        assert_eq!((l.how, l.call, l.x), ('c', T + 51, T + 56), "{dir}");
        assert!(l.mae < -0.029);
    }
}

#[test]
fn neither_until_the_end_of_the_hour() {
    let l = trade(&flat(), 1.0, |_, by| {
        by_print(by, 1.0, 40, 1.0, false, 100.0);
        by_print(by, 1.0, 2_000_000, 1.5, false, 100.0);
    });
    assert_eq!(l.how, 'o');
    assert_eq!(l.x, T + 2_000_000);
    assert!((l.px - 101.5).abs() < 1e-12);
    // past the hour's end nothing is read
    let l = trade(&flat(), 1.0, |_, by| {
        by_print(by, 1.0, 40, 1.0, false, 100.0);
        by_print(by, 1.0, HOUR_MS, 2.95, false, 100.0);
    });
    assert_eq!((l.how, l.x), ('o', T + 40));
}

#[test]
fn a_late_entry_reads_the_next_hour() {
    let both = BTreeSet::from([0, 1]);
    assert_eq!(end_of(HOUR_MS - 1, &both), 2 * HOUR_MS);
    assert_eq!(end_of(HOUR_MS - 1, &have()), HOUR_MS);
    assert_eq!(end_of(HOUR_MS - TAIL_MS - 1, &both), HOUR_MS);
    assert_eq!(end_of(DEC_1 - 1, &both), DEC_1);
}

#[test]
fn the_feed_s_lateness_moves_the_arrival_and_the_exit() {
    let (mut bn, mut by) = burst(1.0);
    // the trigger print comes 7.4 ms later than the calm prints
    let i = bn.t.iter().position(|&t| t == T).unwrap();
    bn.lag[i] = 107.4;
    by_print(&mut by, 1.0, 6, 0.0, true, 500.0);
    by_print(&mut by, 1.0, 13, 0.2, true, 500.0);
    let tr = trig(&bn, &by, 1.0);
    assert_eq!(order(&flat(), &bn, &by, &tr).unwrap().arrive, T + 5);
    let o = order(&measured(), &bn, &by, &tr).unwrap();
    assert_eq!(o.arrive, T + 12);
    assert!((fill(&measured(), &by, &tr, &o).px - 100.2).abs() < 1e-12);
    // a late print calls the exit late: 3 ms late -> 6 + 3 after it
    by.push(T + 40, 103.0, true, 100.0, 103.0);
    bn_print(&mut bn, 1.0, 30, 2.9, true);
    let tr = trig(&bn, &by, 1.0);
    let l = leave(&measured(), &bn, &by, &tr, &o, 100.2, HOUR_MS);
    assert_eq!((l.how, l.x), ('a', T + 49));
}

#[test]
fn the_calm_five_minutes() {
    let (mut p, _) = calm();
    assert_eq!(calm_median(&p, T), Some(100.0));
    // the last five seconds are not calm
    for k in p.upto(T - 5_001)..p.len() {
        p.lag[k] = 500.0;
    }
    assert_eq!(calm_median(&p, T), Some(100.0));
    assert_eq!(calm_median(&p, 3_000_000), None);
    assert_eq!([class(99), class(100), class(1_000)], [0, 1, 2]);
}

#[test]
fn the_vendor_s_rows_and_the_lag_of_a_stored_print() {
    let row = |t, id, px: i64, sell| TradeRow {
        t,
        id,
        sell,
        px,
        px_inexact: false,
        qty: 2,
        dec: 0,
    };
    let v = assemble(vec![
        (row(20, 3, 200_000_000, true), 142_000_000),
        (row(10, 1, 100_000_000, false), 131_000_000),
        (row(10, 1, 100_000_000, false), 190_000_000),
        (row(10, 2, 100_000_000, false), 133_000_000),
    ]);
    assert_eq!(v.t, [10, 10, 20]);
    assert_eq!(v.usd, [2.0, 2.0, 4.0]);
    assert!((lag_of(&v, 10, 1.0, false) - 121.0).abs() < 1e-9);
    assert!((lag_of(&v, 20, 2.0, true) - 122.0).abs() < 1e-9);
    assert!(lag_of(&v, 30, 2.0, true).is_nan());
}

#[test]
fn one_order_a_coin_and_side() {
    let cells = [flat()];
    let day = |add: &dyn Fn(&mut Prints, &mut Prints)| {
        let (mut bn, mut by) = burst(1.0);
        add(&mut bn, &mut by);
        let vbn = bn.clone();
        Day {
            from: 0,
            to: DAY_MS,
            bn,
            vbn,
            by,
            have: have(),
        }
    };
    let run = |d: &Day| run_day(&cells, &mut [State::default()], d, None).recs;
    // filled, the trade is on until Bybit arrives: the later prints of the burst give no second order
    let d = day(&|bn, by| {
        by_print(by, 1.0, 6, 0.0, true, 500.0);
        bn_print(bn, 1.0, 10, 2.9, true);
        by_print(by, 1.0, 20, 2.95, false, 100.0);
        bn_print(bn, 1.0, 22, 3.5, true);
        // Bybit's last buyer is still at 100: after the exit a new gap can be locked
        bn_print(bn, 1.0, 40, 4.0, true);
    });
    let r = run(&d);
    assert_eq!(r.len(), 2);
    assert_eq!((r[0].t, r[1].t), (T, T + 40));
    assert_eq!(r[1].since, 40);
    // unfilled: nothing until the print has stood under 2.5 %
    let d = day(&|bn, _| {
        bn_print(bn, 1.0, 20, 3.5, true);
        bn_print(bn, 1.0, 30, 1.0, true);
        bn_print(bn, 1.0, 40, 3.5, true);
    });
    let r = run(&d);
    assert_eq!(r.len(), 2);
    assert_eq!((r[0].fill.kind, r[1].t), (Kind::Silent, T + 40));
}

#[test]
fn one_deposit_first_come() {
    let t = |arrive, x, usd| Trade {
        arrive,
        x,
        usd,
        t: arrive,
        ..Trade::default()
    };
    let v = [t(10, 100, 400.0), t(20, 30, 200.0), t(100, 110, 500.0)];
    let all: Vec<&Trade> = v.iter().collect();
    let took: Vec<i64> = granted(&all).iter().map(|r| r.arrive).collect();
    assert_eq!(took, [10, 100]);
}

#[test]
fn the_fees_are_paid_both_ways() {
    let want = 0.01 - 0.00035 * 2.01;
    assert!((net(1.0, 100.0, 101.0) - want).abs() < 1e-12);
    let want = 0.01 - 0.00035 * 1.99;
    assert!((net(-1.0, 100.0, 99.0) - want).abs() < 1e-12);
}
