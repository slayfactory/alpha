//! TK-1125, the entry on a blow (`blow.rs`) and the stop from the average entry (`sr=a`): hand tapes, each built so that the rule it names decides the outcome.

use super::blow::{blow_fills, second_fill, BlowCfg, BlowFill, BLOW_RUNG, BLOW_RUNG2};
use super::engine::{gen_blow, gen_counted, Fill, Ledger, Params};
use super::macd::MacdCfg;
use super::walk::{StopCfg, StopRef, HOW_STOP};

const TICK: f64 = 0.01;
const LAT: i64 = 4;
const W0: i64 = 1_790_000_000_000;

fn cfg() -> BlowCfg {
    BlowCfg {
        x: 0.04,
        ..BlowCfg::OFF
    }
}

/// The buy fills of `prints` (ms, price) with every second armed.
fn buys(prints: &[(i64, f64)], cfg: &BlowCfg) -> Vec<BlowFill> {
    let t: Vec<i64> = prints.iter().map(|x| x.0).collect();
    let p: Vec<f64> = prints.iter().map(|x| x.1).collect();
    let mut out = [Vec::new(), Vec::new()];
    blow_fills(
        &t,
        &p,
        TICK,
        0,
        t.len(),
        cfg,
        &mut [None; 2],
        &|_| true,
        &mut out,
    );
    let [buys, _] = out;
    buys
}

#[test]
fn the_blow_is_measured_from_the_last_print_at_or_before_t_minus_the_window() {
    // 97 is 500 ms old at the blow print: the reference is the 100 before it
    let far = [
        (0, 100.0),
        (1_500, 97.0),
        (2_000, 95.9),
        (2_299, 96.5),
        (2_400, 95.8),
    ];
    assert_eq!(
        buys(&far, &cfg()),
        [BlowFill {
            i: 4,
            price: 95.9,
            base: 95.9
        }]
    );
    // here 97 is older than the window: 95 is 2 % below it, no blow
    let near = [(0, 100.0), (500, 97.0), (2_000, 95.0), (2_400, 94.0)];
    assert!(buys(&near, &cfg()).is_empty());
}

#[test]
fn the_order_rests_at_the_extreme_seen_and_fills_only_strictly_through() {
    let prints = [
        (0, 100.0),
        (2_000, 95.0),
        (2_100, 94.0),
        // after the last print the order reads (2 250): not in the price
        (2_260, 93.0),
        (2_299, 94.5),
        (2_400, 94.0),
        (2_500, 93.9),
    ];
    assert_eq!(
        buys(&prints, &cfg()),
        [BlowFill {
            i: 6,
            price: 94.0,
            base: 94.0
        }]
    );
    let off = BlowCfg { off: 0.01, ..cfg() };
    assert!(buys(&prints, &off).is_empty(), "93.06 is never passed");
}

#[test]
fn an_order_is_not_sent_when_the_price_is_already_beyond_it() {
    let prints = [
        (0, 100.0),
        (2_000, 95.0),
        (2_100, 94.0),
        (2_299, 93.5),
        (2_400, 94.5),
        (2_500, 93.0),
    ];
    assert!(buys(&prints, &cfg()).is_empty());
}

#[test]
fn the_order_lives_its_life_from_the_moment_it_is_live() {
    let at = |fill: i64| {
        buys(
            &[(0, 100.0), (2_000, 94.0), (2_299, 95.0), (fill, 93.9)],
            &cfg(),
        )
        .len()
    };
    assert_eq!((at(7_300), at(7_301)), (1, 0));
}

#[test]
fn a_blow_within_the_quiet_time_of_the_last_one_is_not_taken() {
    let prints = |second: i64| {
        [
            (0, 100.0),
            (2_000, 95.0),
            (2_400, 94.9),
            (20_000, 100.0),
            (second, 95.0),
            (second + 400, 94.9),
        ]
    };
    assert_eq!(buys(&prints(62_000), &cfg()).len(), 1);
    assert_eq!(buys(&prints(62_001), &cfg()).len(), 2);
}

#[test]
fn the_second_order_is_live_a_hundred_ms_after_the_first_fill_and_fills_strictly() {
    let c = BlowCfg {
        second: 0.005,
        ..cfg()
    };
    let second = |before_live: f64| {
        let t = [2_500, 2_550, 2_599, 2_700, 2_800];
        let p = [93.9, 93.0, before_live, 93.53, 93.5];
        second_fill(&t, &p, TICK, 0, 94.0, 1.0, &c)
    };
    // a print beyond before it is live does not fill it; the last one before it is live is not beyond
    let f = second(94.2).expect("a fill");
    assert_eq!(f.i, 4);
    assert!((f.price - 93.53).abs() < 1e-9, "{f:?}");
    assert!(
        second(93.0).is_none(),
        "already beyond when it would be sent"
    );
}

#[test]
fn a_bounce_arms_the_order_and_a_deeper_extreme_in_flight_asks_for_a_new_one() {
    let c = BlowCfg {
        bounce: 0.01,
        ..cfg()
    };
    let prints = [
        (0, 100.0),
        (2_000, 95.0),
        (2_100, 94.0),
        // 1 % back from 94: live at 2 250
        (2_200, 95.0),
        // deeper while it flies: the level moves to 93
        (2_230, 93.0),
        (2_300, 93.2),
        // the second bounce: live at 2 450
        (2_400, 94.0),
        (2_460, 92.9),
    ];
    assert_eq!(
        buys(&prints, &c),
        [BlowFill {
            i: 7,
            price: 93.0,
            base: 93.0
        }]
    );
    let short = BlowCfg { life_ms: 450, ..c };
    assert!(
        buys(&prints, &short).is_empty(),
        "the life runs from the blow"
    );
}

struct Scene {
    d: super::tests::ScanData,
}

impl Scene {
    /// A tape of prints `(ms from the grid's start, price)` with the centre at 101, unit 1 and the whole window armed.
    fn new(prints: &[(i64, f64)]) -> Scene {
        let t: Vec<i64> = prints.iter().map(|x| W0 + x.0).collect();
        let p: Vec<f64> = prints.iter().map(|x| x.1).collect();
        let ns = usize::try_from((t[t.len() - 1] - W0) / 1000 + 3).unwrap_or(0);
        let sa = super::grid::second_arrays(&t, &p, W0, LAT, ns);
        let gy = (0..ns)
            .map(|s| {
                let k = t.partition_point(|&v| v < W0 + LAT + 1000 * s as i64);
                k.checked_sub(1).map_or(f64::NAN, |k| p[k])
            })
            .collect();
        Scene {
            d: super::tests::ScanData {
                t,
                p,
                w0: W0,
                sa,
                gy,
                gc: vec![101.0; ns],
                gs: vec![1.0; ns],
                low: vec![101.0; ns],
                high: vec![101.0; ns],
                v: vec![1.0; ns],
                act: vec![true; ns],
                r10: vec![1.0; ns],
                r60: vec![1.0; ns],
            },
        }
    }

    /// The ladder `lad` (if any) and then the blow entry `c`, both with the stop `stop`.
    fn run(&self, lad: &[f64], c: Option<&BlowCfg>, stop: StopCfg) -> Vec<Fill> {
        let d = &self.d;
        let nact = super::scan::next_armed(&d.act);
        let sc = super::tests::scan_of(d, &d.act, &nact, (0.0, 0.0), None);
        let prm = Params {
            share_min: 0.0,
            r10: &d.r10,
            r60: &d.r60,
            cap_n: 0,
            cap_mode: 1,
            reentry: false,
            lad,
            macd: MacdCfg {
                stop,
                ..MacdCfg::OFF
            },
        };
        let (mut led, mut out) = (Ledger::new(), Vec::new());
        let mut dr = super::drops::Drops::default();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let i1 = d.t.len();
        gen_counted(&sc, i0, i1, &prm, &mut led, &mut out, None, &mut dr);
        if let Some(c) = c {
            gen_blow(
                &sc,
                i0,
                i1,
                &prm,
                c,
                &|_| true,
                &mut led,
                &mut out,
                None,
                &mut dr,
            );
        }
        assert!(out.iter().all(|f| f.sd > 0.0), "{out:?}");
        out
    }

    fn at(&self, ms: i64) -> i64 {
        self.d.w0 + ms
    }
}

fn avg_stop(grace_ms: i64) -> StopCfg {
    StopCfg {
        x: 0.05,
        refr: StopRef::Average,
        grace_ms,
        restart: true,
    }
}

/// The blow order at 94 (the extreme of a fall from 100), then `after`.
fn fall(after: &[(i64, f64)]) -> Scene {
    let mut prints = vec![(700, 100.0), (2_000, 95.0), (2_100, 94.0), (2_299, 94.5)];
    prints.extend_from_slice(after);
    Scene::new(&prints)
}

#[test]
fn the_average_moves_with_the_second_fill_and_both_lots_leave_together() {
    let c = BlowCfg {
        second: 0.04,
        ..cfg()
    };
    // first at 94 (stop 89.30), second at 90.24 (average 92.08, stop 87.47): 89 is above it, 87.4 is not
    let s = fall(&[
        (2_400, 93.9),
        (2_600, 91.0),
        (2_700, 90.2),
        (3_000, 89.0),
        (4_000, 87.4),
        (5_000, 87.3),
    ]);
    let out = s.run(&[], Some(&c), avg_stop(0));
    let got: Vec<(usize, i64, u8)> = out.iter().map(|f| (f.rung, f.t_out, f.how)).collect();
    assert_eq!(
        got,
        [
            (BLOW_RUNG, s.at(4_000), HOW_STOP),
            (BLOW_RUNG2, s.at(4_000), HOW_STOP)
        ]
    );
}

#[test]
fn a_fill_print_beyond_the_averages_stop_leaves_at_once() {
    // the print that fills the 94 order is at 85, below 89.30
    let s = fall(&[(2_400, 85.0), (2_600, 85.1), (3_000, 85.2)]);
    let out = s.run(&[], Some(&cfg()), avg_stop(0));
    let f = &out[0];
    assert_eq!(
        (out.len(), f.t_in, f.t_out, f.how),
        (1, s.at(2_400), s.at(2_400), HOW_STOP)
    );
    assert!((f.p_out - 85.0).abs() < 1e-9);
}

#[test]
fn with_no_window_the_stop_is_awake_from_the_fill_itself() {
    // 2 ms after the fill, before the exit order's arrival of 4 ms
    let s = fall(&[(2_400, 93.9), (2_402, 89.0), (2_600, 93.0), (3_000, 93.1)]);
    let out = s.run(&[], Some(&cfg()), avg_stop(0));
    assert_eq!((out[0].t_out, out[0].how), (s.at(2_402), HOW_STOP));
    let slept = s.run(&[], Some(&cfg()), avg_stop(10_000));
    assert_ne!(slept[0].how, HOW_STOP);
}

#[test]
fn no_second_order_after_the_first_lot_has_left() {
    let c = BlowCfg {
        second: 0.04,
        ..cfg()
    };
    // the first leaves by the take at the centre (101), then the price falls through 90.24
    let s = fall(&[
        (2_400, 93.9),
        (5_000, 101.5),
        (70_000, 90.0),
        (71_000, 90.1),
    ]);
    let out = s.run(&[], Some(&c), StopCfg::OFF);
    let rungs: Vec<usize> = out.iter().map(|f| f.rung).collect();
    assert_eq!(rungs, [BLOW_RUNG], "{out:?}");
}

#[test]
fn a_blow_beside_the_ladder_is_a_position_of_its_own() {
    // the blow order at 96, the ladder rung at 95 (101 - 6): the blow lot's average is its own (stop 91.20), not the two lots' (90.73)
    let s = Scene::new(&[
        (700, 101.0),
        (2_000, 96.0),
        (2_299, 96.5),
        (2_400, 95.9),
        (3_100, 94.9),
        (4_000, 91.0),
        (5_000, 90.0),
        (6_000, 90.1),
    ]);
    let alone = s.run(&[6.0], None, avg_stop(0));
    let both = s.run(&[6.0], Some(&cfg()), avg_stop(0));
    assert_eq!(alone.len(), 1, "{alone:?}");
    assert_eq!(both.len(), 2, "{both:?}");
    assert_eq!(
        format!("{:?}", alone[0]),
        format!("{:?}", both[0]),
        "the ladder is as without the blow"
    );
    assert_eq!(
        (both[1].rung, both[1].t_out, both[0].t_out),
        (BLOW_RUNG, s.at(4_000), s.at(5_000))
    );
}

#[test]
fn the_blow_keys_round_trip_and_refuse_what_does_not_fit() {
    let base = "r2:120:2.5:a0.275@2:10:1:1:2880:0";
    let go = |tail: &str| super::run::parse_base(&format!("{base};{tail}"));
    for tail in [
        "be=4;ba=1",
        "be=4;bw=500;bd=150;bl=5300;bo=0.5;b2=0.5;bq=1000",
        "be=4;bb=2;bl=5300;ihs=5;sr=a;mx=1;mr=P;mf=12;ms=104;mg=42",
    ] {
        let a = go(tail).expect(tail);
        let name = super::run::base_name(&a);
        let (_, keys) = name.split_once(';').expect(tail);
        let back = super::run::parse_base(&format!("{base};{keys}")).expect(tail);
        assert_eq!(a, back, "{tail} -> {name}");
    }
    for bad in [
        "ba=1",
        "bw=500",
        "be=4;bb=1;bd=200",
        "be=4;fc=100",
        "be=4;cb=1",
        "be=4;bl=0",
        "be=-1",
        "ihs=5;sr=a;mx=1;mr=P;hs=1;hh=100;hl=1",
    ] {
        assert!(go(bad).is_err(), "{bad}");
    }
}
