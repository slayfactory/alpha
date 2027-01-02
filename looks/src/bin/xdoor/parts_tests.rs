use super::*;
use crate::xtape::Tape;
use crate::{Door, Entry, Sale, MAKER, OURS};
use std::collections::HashSet;

/// A long of 100 $ filled at 100.00 at 1 000, stop 1 % below.
fn entry() -> Entry {
    Entry {
        sd: 1,
        send: 900,
        arrive: 904,
        fill: 1_000,
        from: 0,
        p_in: 100.0e8,
        size: 100.0,
        s: 0.01,
        still: true,
        fee_in: MAKER,
    }
}

/// (ms, price, $): takers who sold.
fn tape(prints: &[(i64, f64, f64)]) -> Tape {
    let mut t = Tape::default();
    for &(ms, px, usd) in prints {
        t.t.push(ms);
        #[allow(clippy::cast_possible_truncation)]
        t.p.push((px * 1e8).round() as i64);
        t.v.push(usd);
        t.bm.push(true);
    }
    t
}

fn sale<'a>(tape: &'a Tape, e: &'a Entry) -> Sale<'a> {
    Sale {
        tape,
        e,
        step: 1.0e6,
        decide: 10_000,
        fees: OURS,
    }
}

fn plan() -> Plan {
    Plan {
        arms: Vec::new(),
        busy: HashSet::new(),
        door: Door {
            calm: 4,
            crowd: 11,
            prints: 294,
        },
    }
}

const HALVES: Parts = Parts { n: 2, gap: 100 };

#[test]
fn two_halves_take_the_prints_of_their_own_ms() {
    let t = tape(&[
        (1_000, 100.0, 50.0),
        (10_004, 101.0, 500.0),
        (10_104, 103.0, 500.0),
    ]);
    let e = entry();
    let s = sale(&t, &e);
    let got = exit(&plan(), &s, HALVES);
    let want = 0.5 * s.net(101.0e8, TAKER) + 0.5 * s.net(103.0e8, TAKER);
    assert!((got.exit.net - want).abs() < 1e-12, "{}", got.exit.net);
    assert_eq!(got.exit.t, 10_104);
}

#[test]
fn a_stop_reached_before_the_second_half_takes_it() {
    let t = tape(&[
        (1_000, 100.0, 50.0),
        (10_004, 101.0, 500.0),
        (10_050, 98.0, 500.0),
        (10_060, 98.0, 500.0),
        (10_200, 103.0, 500.0),
    ]);
    let e = entry();
    let s = sale(&t, &e);
    let got = exit(&plan(), &s, HALVES);
    let (stop, _) = plan().stop_exit(&s, 10_051);
    let want = 0.5 * s.net(101.0e8, TAKER) + 0.5 * stop.net;
    assert!((got.exit.net - want).abs() < 1e-12, "{}", got.exit.net);
}

#[test]
fn the_prints_before_the_decision_set_the_number_of_parts() {
    let e = entry();
    let n = |usd: f64| {
        let t = tape(&[(1_000, 100.0, 500.0), (9_500, 101.0, usd)]);
        by_prints(&sale(&t, &e))
    };
    assert_eq!((n(200.0), n(60.0), n(30.0), n(1.0)), (1, 2, 4, 4));
}
