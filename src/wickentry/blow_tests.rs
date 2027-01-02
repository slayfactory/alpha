//! TK-1125, the entry on a blow (`blow.rs`) and the stop from the average entry (`sr=a`): hand tapes, each built so that the rule it names decides the outcome.

use super::blow::{
    blow_fills, move_at_fill, second_fill, state_fill, BlowCfg, BlowCtx, BlowFill, BlowOrder, Gone,
    Side, With, BLOW_RUNG, BLOW_RUNG2, BLOW_RUNG_NEXT,
};
use super::engine::{
    crossed_entry_fee, gen_blow, gen_counted, net_sets, taker_entry_fee, Fill, Ledger, Params,
    HOW_NET,
};
use super::fillcap::FillView;
use super::macd::{MacdCfg, MacdMode, HOW_MACD, RULE_P};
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

/// The buy fills and orders of `prints` (ms, price) with every second armed; `accept` = the prints that may fill, `wave` = the wave's close by the anchor print's time.
fn orders(
    prints: &[(i64, f64)],
    cfg: &BlowCfg,
    accept: &dyn Fn(usize) -> bool,
    wave: &dyn Fn(i64) -> i64,
) -> (Vec<BlowFill>, Vec<BlowOrder>) {
    let t: Vec<i64> = prints.iter().map(|x| x.0).collect();
    let p: Vec<f64> = prints.iter().map(|x| x.1).collect();
    let mut out = [Vec::new(), Vec::new()];
    let mut log = Vec::new();
    let ctx = BlowCtx {
        armed: &|_| true,
        accept: &|k, _, _| accept(k),
        wave: &|k, _| wave(t[k]),
        bars: (0, 250),
        slip: 2.0 * TICK,
        marks: &[],
        crossed: &|_, _, _| false,
    };
    blow_fills(
        &t,
        &p,
        TICK,
        0,
        t.len(),
        cfg,
        &ctx,
        &mut [None; 2],
        &mut out,
        &mut log,
    );
    let [buys, _] = out;
    log.retain(|o| o.sd > 0.0);
    (buys, log)
}

fn buys(prints: &[(i64, f64)], cfg: &BlowCfg) -> Vec<BlowFill> {
    orders(prints, cfg, &|_| true, &|_| i64::MAX).0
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
    // live at 2 300, 5 000 ms in the book, then the 50 ms the cancel flies
    assert_eq!((at(7_350), at(7_351)), (1, 0));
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
        let ctx = BlowCtx {
            armed: &|_| true,
            accept: &|_, _, _| true,
            wave: &|_, _| i64::MAX,
            bars: (0, 250),
            slip: 2.0 * TICK,
            marks: &[],
            crossed: &|_, _, _| false,
        };
        second_fill(&t, &p, TICK, 0, 94.0, 1.0, &c, &ctx)
            .expect("an order")
            .0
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
    // a print deeper than 93 before the second bounce moves the extreme again and asks for a new one: the print at 2 460 is then not beyond it. A rule that kept the first bounce would fill at 93 at 2 350
    let mut deeper = prints.to_vec();
    deeper.insert(6, (2_350, 92.9));
    assert!(buys(&deeper, &c).is_empty());
    let short = BlowCfg { life_ms: 400, ..c };
    assert!(
        buys(&prints, &short).is_empty(),
        "the life runs from the blow"
    );
}

#[test]
fn the_flight_is_paid_when_the_order_is_sent_and_when_it_is_taken_away() {
    let prints = [
        (0, 100.0),
        (2_000, 94.0),
        // 1 % back: sent here
        (2_100, 95.0),
        (2_250, 93.9),
    ];
    let c = |flight_ms| BlowCfg {
        bounce: 0.01,
        flight_ms,
        ..cfg()
    };
    assert_eq!(buys(&prints, &c(150)).len(), 1, "in the book at 2 250");
    assert!(buys(&prints, &c(151)).is_empty(), "not yet in the book");
    // the wave closes at 2 200: the order still fills 50 ms later
    let w = BlowCfg {
        wave: Some(BlowCfg::WAVE),
        ..c(50)
    };
    let at = |fill: i64| {
        let prints = [(0, 100.0), (2_000, 94.0), (2_100, 95.0), (fill, 93.9)];
        orders(&prints, &w, &|_| true, &|_| 2_200)
    };
    assert_eq!(at(2_250).0.len(), 1);
    let (fills, log) = at(2_251);
    assert!(fills.is_empty());
    assert_eq!(
        (log[0].why, log[0].t_order, log[0].t_gone),
        (Gone::Wave, 2_150, 2_250)
    );
}

#[test]
fn a_new_extreme_before_the_order_is_in_the_book_starts_the_wave_again() {
    let c = BlowCfg {
        bounce: 0.01,
        wave: Some(BlowCfg::WAVE),
        ..cfg()
    };
    let prints = [
        (0, 100.0),
        (2_000, 95.0),
        // a new extreme inside the first wave: the wave is counted from here
        (2_900, 93.0),
        (3_600, 94.0),
        (3_700, 92.9),
    ];
    // a wave ends 1 000 ms after its anchor: the first at 3 000, the second at 3 900
    let (fills, log) = orders(&prints, &c, &|_| true, &|t| t + 1_000);
    assert_eq!(
        (fills.len(), log[0].why, log[0].price),
        (1, Gone::Filled, 93.0)
    );
    // the same wave counted from the blow alone would be over at the bounce
    let (none, log) = orders(&prints, &c, &|_| true, &|_| 3_000);
    assert_eq!((none.len(), log[0].why), (0, Gone::NotSent));
}

#[test]
fn a_print_the_cap_does_not_take_leaves_the_order_resting() {
    let prints = [
        (0, 100.0),
        (2_000, 94.0),
        (2_299, 95.0),
        (2_400, 93.9),
        (2_500, 93.8),
    ];
    let (fills, log) = orders(&prints, &cfg(), &|k| k != 3, &|_| i64::MAX);
    assert_eq!(
        (fills[0].i, log[0].i_fill, log[0].why),
        (4, 4, Gone::Filled)
    );
}

#[test]
fn every_order_is_written_with_its_times_and_the_largest_move_in_one_second() {
    // a fall of 0.6 every 1.5 s: 4 % inside the 10-s window, never 0.7 % inside 1 s
    let prints: Vec<(i64, f64)> = (0..=10u8)
        .map(|k| (1_500 * i64::from(k), 100.0 - 0.6 * f64::from(k)))
        .collect();
    let c = BlowCfg {
        win_ms: 10_000,
        ..cfg()
    };
    let (_, log) = orders(&prints, &c, &|_| true, &|_| i64::MAX);
    assert_eq!(log.len(), 1, "{log:?}");
    let o = log[0];
    assert_eq!((o.t_blow, o.t_order, o.ref_p), (10_500, 10_800, 100.0));
    assert_eq!((o.why, o.t_gone), (Gone::Filled, 12_000));
    assert!(o.max1s > 0.005 && o.max1s < 0.007, "{o:?}");
    // a price already beyond the order when it would arrive: written as not sent
    let prints = [(0, 100.0), (2_000, 94.0), (2_299, 93.0), (2_400, 95.0)];
    let (_, log) = orders(&prints, &cfg(), &|_| true, &|_| i64::MAX);
    assert_eq!(
        (log[0].why, log[0].t_order, log[0].t_gone),
        (Gone::NotSent, 0, 2_300)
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

#[test]
fn the_wave_takes_the_order_away_where_the_clock_would_leave_it() {
    // the fall to 94, a rise and the fall back: rule P leaves a position of the extreme long before the print at 6 000 comes back to it
    let mut prints = vec![(700, 100.0), (2_000, 95.0), (2_100, 94.0), (2_299, 94.5)];
    prints.extend([
        (2_600, 95.0),
        (2_850, 96.0),
        (3_100, 97.0),
        (3_350, 97.2),
        (3_600, 96.0),
        (3_850, 95.0),
        (6_000, 93.9),
        (7_000, 94.0),
    ]);
    let s = Scene::new(&prints);
    let d = &s.d;
    let nact = super::scan::next_armed(&d.act);
    let sc = super::tests::scan_of(d, &d.act, &nact, (0.0, 0.0), None);
    let run = |c: &BlowCfg| {
        let prm = Params {
            share_min: 0.0,
            r10: &d.r10,
            r60: &d.r60,
            cap_n: 0,
            cap_mode: 1,
            reentry: false,
            lad: &[],
            macd: MacdCfg::OFF,
        };
        let (mut led, mut out) = (Ledger::new(), Vec::new());
        let mut dr = super::drops::Drops::default();
        gen_blow(
            &sc,
            0,
            d.t.len(),
            &prm,
            c,
            &|_| true,
            &mut led,
            &mut out,
            None,
            &mut dr,
        );
        (out.len(), led.blow_orders()[0])
    };
    let (n, o) = run(&cfg());
    assert_eq!((n, o.why), (1, Gone::Filled));
    let wave = BlowCfg {
        wave: Some((2, 3, 2)),
        ..cfg()
    };
    let (n, o) = run(&wave);
    assert_eq!((n, o.why), (0, Gone::Wave), "{o:?}");
    let gone = o.t_gone - W0;
    assert!(gone > 2_500 && gone < 5_000, "{gone}");
    assert_eq!((gone - 50) % 250, 0, "a bar close and the flight");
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
        // a ten-second blow, a 15-s quiet, the bounce and the wave, no % stop at all
        "be=4;bw=10000;bq=15000;bb=2;bl=w;ba=1;mx=1;mr=P;mf=12;ms=104;mg=42",
        "be=4;bl=w;wf=12;ws=104;wg=42;bf=100;fc=100",
        // TK-1125: the time-bar controls and the event bars, the wave on its own 250-ms bars
        "be=4;bl=w;ba=1;mx=1;mr=P;mf=12;ms=104;mg=42;mo=62;mw=125;wo=125",
        "be=4;bl=w;ba=1;mx=1;mr=P;mf=12;ms=104;mg=42;mo=374;mw=500;wo=187",
        "be=4;bl=w;ba=1;mx=1;mr=P;mf=12;ms=104;mg=42;ck=d;cs=12;wo=187",
        // TK-1125, PS-1515: the order short of the extreme
        "be=4;bb=2;bl=w;ba=1;bx=2;bo=-0.1",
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
        "bf=100",
        "be=4;wf=6",
        "be=4;bl=w;wf=60;ws=52",
        // `wo` is the offset of the wave's 250-ms bars: it needs the wave
        "wo=125",
        "be=4;wo=125",
        "be=4;bl=w;wo=250",
        "be=4;bl=w;wo=-1",
        "be=4;cb=1",
        "be=4;b2=0.5;np=1",
        "be=4;bo=-100",
        "bo=-0.1",
        "be=4;bs=f;bg=x;bb=2;bo=-1;mx=1;mr=P",
        "be=4;bl=0",
        "be=-1",
        "ihs=5;sr=a;mx=1;mr=P;hs=1;hh=100;hl=1",
    ] {
        assert!(go(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_waves_bars_are_the_exits_unless_wo_says_them() {
    assert_eq!(cfg().wave_bars((62, 125)), (62, 125));
    let own = BlowCfg {
        wave_off: Some(187),
        ..cfg()
    };
    assert_eq!(own.wave_bars((62, 125)), (187, 250));
}

/// The fills of the buy and the sell lots and every order of `prints`, every second armed, `refused` = a print that may not fill.
fn both(
    prints: &[(i64, f64)],
    cfg: &BlowCfg,
    refused: usize,
) -> ([Vec<BlowFill>; 2], Vec<BlowOrder>) {
    both_under(prints, cfg, refused, i64::MAX)
}

/// `both` with the wave of `bl=w` closing at `end`.
fn both_under(
    prints: &[(i64, f64)],
    cfg: &BlowCfg,
    refused: usize,
    end: i64,
) -> ([Vec<BlowFill>; 2], Vec<BlowOrder>) {
    let t: Vec<i64> = prints.iter().map(|x| x.0).collect();
    let p: Vec<f64> = prints.iter().map(|x| x.1).collect();
    let mut out = [Vec::new(), Vec::new()];
    let mut log = Vec::new();
    let ctx = BlowCtx {
        armed: &|_| true,
        accept: &|k, _, _| k != refused,
        wave: &|_, _| end,
        bars: (0, 250),
        slip: 2.0 * TICK,
        marks: &[],
        crossed: &|_, _, _| false,
    };
    blow_fills(
        &t,
        &p,
        TICK,
        0,
        t.len(),
        cfg,
        &ctx,
        &mut [None; 2],
        &mut out,
        &mut log,
    );
    (out, log)
}

/// The same tape upside down around 100: a fall becomes a rise.
fn mirror(prints: &[(i64, f64)]) -> Vec<(i64, f64)> {
    prints.iter().map(|&(t, p)| (t, 200.0 - p)).collect()
}

fn follow(with: With, bounce: f64) -> BlowCfg {
    BlowCfg {
        with,
        bounce,
        ..cfg()
    }
}

#[test]
fn with_the_blow_at_once_is_a_taker_after_the_flight_on_the_side_of_the_move() {
    let fall = [
        (0, 100.0),
        (2_000, 95.0),
        (2_040, 94.0),
        (2_050, 93.8),
        (2_060, 93.9),
    ];
    for (prints, side, price) in [(fall.to_vec(), 1, 93.78), (mirror(&fall), 0, 106.22)] {
        let (out, log) = both(&prints, &follow(With::Now, 0.0), usize::MAX);
        assert_eq!((out[side].len(), out[1 - side].len()), (1, 0), "{log:?}");
        let (f, o) = (out[side][0], log[0]);
        assert_eq!(
            (f.i, o.t_blow, o.t_order, o.t_gone),
            (3, 2_000, 2_050, 2_050)
        );
        assert!((f.price - price).abs() < 1e-9, "{f:?}");
        assert_eq!(o.sd > 0.0, side == 0, "the record is the order's side");
        // a print of the other aggressor at that moment: the next one
        let (out, _) = both(&prints, &follow(With::Now, 0.0), 3);
        assert_eq!(out[side][0].i, 4);
    }
}

#[test]
fn with_the_blow_at_the_break_waits_for_the_bounce_and_then_for_the_extreme() {
    let fall = [
        (0, 100.0),
        (2_000, 95.0),
        (2_100, 94.0),
        // deeper before any bounce: the extreme moves, nothing is sent
        (2_200, 93.5),
        (2_300, 94.2),
        // not beyond the extreme
        (2_400, 93.8),
        (2_500, 93.4),
        (2_540, 93.3),
        (2_550, 93.2),
    ];
    for (prints, side, price, ext) in [
        (fall.to_vec(), 1, 93.18, 93.5),
        (mirror(&fall), 0, 106.82, 106.5),
    ] {
        let c = follow(With::Break, 0.005);
        let (out, log) = both(&prints, &c, usize::MAX);
        assert_eq!((out[side].len(), out[1 - side].len()), (1, 0), "{log:?}");
        let (f, o) = (out[side][0], log[0]);
        assert_eq!(
            (f.i, o.t_bounce, o.t_order, o.why),
            (8, 2_300, 2_550, Gone::Filled)
        );
        assert!(
            (f.price - price).abs() < 1e-9 && (o.ext - ext).abs() < 1e-9,
            "{o:?}"
        );
        // the life ends before the break: the armed wait is taken away
        let short = BlowCfg { life_ms: 400, ..c };
        let (out, log) = both(&prints, &short, usize::MAX);
        assert!(out[side].is_empty());
        assert_eq!((log[0].why, log[0].t_order), (Gone::Clock, 0));
        // no bounce of 5 %: never sent
        let (out, log) = both(&prints, &follow(With::Break, 0.05), usize::MAX);
        assert!(out[side].is_empty());
        assert_eq!(log[0].why, Gone::NotSent);
    }
}

#[test]
fn the_blows_with_and_against_are_the_same_list() {
    let prints = [
        (0, 100.0),
        (2_000, 95.0),
        (2_400, 94.9),
        (20_000, 100.0),
        (90_000, 100.0),
        (92_000, 105.0),
        (92_400, 105.2),
    ];
    let blows = |c: &BlowCfg| {
        both(&prints, c, usize::MAX)
            .1
            .iter()
            .map(|o| o.t_blow)
            .collect::<Vec<_>>()
    };
    let against = blows(&cfg());
    // the falls first, then the rises (the climb back at 20 000 is one)
    assert_eq!(against, [2_000, 20_000, 92_000]);
    assert_eq!(against, blows(&follow(With::Now, 0.0)));
    assert_eq!(against, blows(&follow(With::Break, 0.005)));
}

#[test]
fn a_lot_with_the_blow_is_stopped_above_its_entry_and_pays_a_taker_entry() {
    // a stop 1 % away: reached before the MACD signal and by a rise too small for a blow of its own
    let s = fall(&[
        (2_600, 95.0),
        (3_000, 97.0),
        (4_100, 99.0),
        (4_300, 99.1),
        (4_500, 99.2),
    ]);
    let d = &s.d;
    let nact = super::scan::next_armed(&d.act);
    let sc = super::tests::scan_of(d, &d.act, &nact, (0.0, 0.0), None);
    let prm = Params {
        share_min: 0.0,
        r10: &d.r10,
        r60: &d.r60,
        cap_n: 0,
        cap_mode: 1,
        reentry: false,
        lad: &[],
        macd: MacdCfg {
            mode: MacdMode::Only,
            rule: RULE_P,
            slip: 2,
            stop: StopCfg {
                x: 0.01,
                ..avg_stop(0)
            },
            ..MacdCfg::OFF
        },
    };
    let (mut led, mut out) = (Ledger::new(), Vec::new());
    let mut dr = super::drops::Drops::default();
    gen_blow(
        &sc,
        0,
        d.t.len(),
        &prm,
        &follow(With::Now, 0.0),
        &|_| true,
        &mut led,
        &mut out,
        None,
        &mut dr,
    );
    assert_eq!(out.len(), 1, "{out:?}");
    let f = out[0];
    // sold at the first print from 2 050 (94.0 at 2 100), two ticks lower; the stop 1 % above it
    assert_eq!((f.sd, f.t_in, f.how), (-1.0, s.at(2_100), HOW_STOP));
    assert!((f.p_in - 93.98).abs() < 1e-9, "{f:?}");
    assert_eq!(f.t_out, s.at(2_600), "{f:?}");

    // the netting pass of the driver charges the entry with the blow, and only it
    for (c, paid) in [(follow(With::Now, 0.0), 2.1), (cfg(), 0.0)] {
        let mut one = [f];
        net_sets(&d.t, &d.p, LAT, &mut one, &c, None);
        assert!((f.net - one[0].net - paid).abs() < 1e-9, "{paid}");
    }

    // `bx=1`: the lot of a crossed order alone pays the taker entry
    let order = BlowOrder {
        sd: f.sd,
        rung: f.rung,
        t_blow: 0,
        t_bounce: 0,
        t_break: 0,
        t_order: 0,
        t_gone: 0,
        why: Gone::Filled,
        price: f.p_in,
        ref_p: f.p_in,
        ext: f.p_in,
        max1s: 0.0,
        i_fill: f.ie,
        parent: usize::MAX,
        taker: true,
        rejected: 0,
        old_ext: false,
        i_blow: 0,
        i_ref: 0,
        blow_move: f64::NAN,
        way_move: f64::NAN,
        drops: Default::default(),
        t_ref: 0,
        t_end: 0,
    };
    let mut other = f;
    other.ie += 1;
    other.t_in += 1;
    let mut pair = [f, other];
    crossed_entry_fee(&mut pair, &[order]);
    assert!((f.net - pair[0].net - 2.1).abs() < 1e-9);
    assert!((f.net - pair[1].net).abs() < 1e-9);

    let mut lots = [f, f, f];
    lots[1].how = HOW_NET;
    lots[2].how = HOW_NET;
    lots[2].t_out = lots[2].t_in;
    taker_entry_fee(&mut lots);
    let paid: Vec<f64> = lots.iter().map(|g| f.net - g.net).collect();
    assert!(
        (paid[0] - 2.1).abs() < 1e-9 && (paid[1] - 4.2).abs() < 1e-9 && paid[2] == 0.0,
        "{paid:?}"
    );
}

#[test]
fn the_keys_with_the_blow_round_trip_and_refuse_what_does_not_fit() {
    let base = "r2:120:2.5:a0.275@2:10:1:1:2880:0";
    let go = |tail: &str| super::run::parse_base(&format!("{base};{tail}"));
    for tail in [
        "be=4;bs=f;bg=n;ba=1;mx=1;mr=P;mf=6;ms=52;mg=21;ihs=1;sr=a;bt=500;pa=1",
        "be=6;bs=f;bg=x;bb=0.5;bl=w;ba=1;mx=1;mr=P;mf=12;ms=104;mg=42;ihs=2;sr=a",
        "be=4;bs=f;bg=x;bb=2;bk=250;bo=1;bl=w;ba=1;mx=1;mr=P",
    ] {
        let a = go(tail).expect(tail);
        let name = super::run::base_name(&a);
        let (_, keys) = name.split_once(';').expect(tail);
        let back = super::run::parse_base(&format!("{base};{keys}")).expect(tail);
        assert_eq!(a, back, "{tail} -> {name}");
    }
    let ok = "be=4;bs=f;bg=n;mx=1;mr=P";
    assert!(go(ok).is_ok());
    for bad in [
        "be=4;bg=n;mx=1;mr=P",
        "be=4;bs=f;mx=1;mr=P",
        "be=4;bs=f;bg=x;mx=1;mr=P",
        "be=4;bs=f;bg=n;bb=1;mx=1;mr=P",
        "be=4;bs=f;bg=n;bl=w;mx=1;mr=P",
        "be=4;bs=f;bg=n",
        "be=4;bs=f;bg=n;mx=1;mr=P;b2=0.5",
        "be=4;bs=f;bg=n;mx=1;mr=P;ihs=1",
        "be=4;bt=500;mx=1;mr=P",
        "be=4;bs=f;bg=n;mx=1;mr=P;bo=1",
        "be=4;bs=f;bg=n;mx=1;mr=P;bk=250",
        "be=4;bk=250",
        "be=4;bs=f;bg=n;mx=1;mr=P;bt=0",
    ] {
        assert!(go(bad).is_err(), "{bad}");
    }
}

/// The lots and the first order of the blow entry alone over `prints`, stop `stop`, the take at the centre (101).
fn lots(prints: &[(i64, f64)], stop: StopCfg) -> (Scene, Vec<Fill>) {
    let s = Scene::new(prints);
    let d = &s.d;
    let nact = super::scan::next_armed(&d.act);
    let sc = super::tests::scan_of(d, &d.act, &nact, (0.0, 0.0), None);
    let prm = Params {
        share_min: 0.0,
        r10: &d.r10,
        r60: &d.r60,
        cap_n: 0,
        cap_mode: 1,
        reentry: false,
        lad: &[],
        macd: MacdCfg {
            stop,
            ..MacdCfg::OFF
        },
    };
    let (mut led, mut out) = (Ledger::new(), Vec::new());
    let mut dr = super::drops::Drops::default();
    gen_blow(
        &sc,
        0,
        d.t.len(),
        &prm,
        &cfg(),
        &|_| true,
        &mut led,
        &mut out,
        None,
        &mut dr,
    );
    (s, out)
}

#[test]
fn a_sell_side_blow_is_the_buy_side_one_upside_down_to_the_stop_and_the_exit() {
    // a rise of 6 % : the order rests at 106 and a print through it sells; the price climbs on to the stop 5 % above the entry
    let up = [
        (700, 100.0),
        (2_000, 105.0),
        (2_100, 106.0),
        (2_299, 105.5),
        (2_400, 106.1),
        (3_500, 108.0),
        (4_600, 111.4),
        (4_700, 111.5),
    ];
    let (s, out) = lots(&up, avg_stop(0));
    assert_eq!(out.len(), 1, "{out:?}");
    let f = out[0];
    assert_eq!(
        (f.rung, f.sd, f.t_in, f.t_out, f.how),
        (BLOW_RUNG, -1.0, s.at(2_400), s.at(4_600), HOW_STOP)
    );
    assert!(
        (f.p_in - 106.0).abs() < 1e-9 && (f.p_out - 111.4).abs() < 1e-9,
        "{f:?}"
    );
    // the same entry, the price comes back through the centre: the lot leaves at it
    let back = [
        (700, 100.0),
        (2_000, 105.0),
        (2_100, 106.0),
        (2_299, 105.5),
        (2_400, 106.1),
        (3_500, 103.0),
        (4_600, 100.9),
        (4_700, 100.8),
    ];
    let (s, out) = lots(&back, avg_stop(0));
    let f = out[0];
    assert_eq!((f.sd, f.t_out, f.how), (-1.0, s.at(4_600), 0), "{f:?}");
    assert!((f.p_out - 101.0).abs() < 1e-9 && f.net > 0.0, "{f:?}");
}

#[test]
fn a_taker_order_looks_for_its_print_for_bt_and_no_longer() {
    for (at, filled) in [(3_050, true), (3_051, false)] {
        let fall = [(0, 100.0), (2_000, 95.0), (at, 94.9)];
        for (prints, lot) in [(fall.to_vec(), 1), (mirror(&fall), 0)] {
            let (out, log) = both(&prints, &follow(With::Now, 0.0), usize::MAX);
            assert_eq!(out[lot].len(), usize::from(filled), "{at} {log:?}");
            let why = if filled { Gone::Filled } else { Gone::NoPrint };
            assert_eq!(
                (log[0].t_order, log[0].t_gone, log[0].why),
                (2_050, 3_050, why),
                "{at}"
            );
        }
    }
}

#[test]
fn with_the_blow_the_wait_for_the_break_ends_with_the_wave_itself() {
    let c = BlowCfg {
        wave: Some(BlowCfg::WAVE),
        ..follow(With::Break, 0.002)
    };
    let fall = [
        (0, 100.0),
        (2_000, 95.0),
        (2_100, 94.0),
        (2_300, 94.3),
        // the break
        (2_500, 93.9),
        (2_600, 93.8),
    ];
    for (prints, lot) in [(fall.to_vec(), 1), (mirror(&fall), 0)] {
        // the wave that closes at the break still sends; one that closed 1 ms before does not, no flight is added: nothing rests in the book
        for (end, why) in [(2_500, Gone::Filled), (2_499, Gone::Wave)] {
            let (out, log) = both_under(&prints, &c, usize::MAX, end);
            assert_eq!(log[0].why, why, "{end} {log:?}");
            assert_eq!(out[lot].len(), usize::from(why == Gone::Filled));
        }
    }
}

#[test]
fn the_taker_entry_takes_a_print_of_its_own_aggressor_and_is_capped_by_them() {
    let fall = [
        (700, 100.0),
        (2_000, 95.0),
        // after the flight, but the other side's aggressor
        (2_100, 94.0),
        (2_200, 93.9),
        (4_000, 93.9),
    ];
    // `bm` of the prints that fill the order: a sell takes a seller's print (the buyer was the maker), a buy a buyer's
    for (prints, own) in [(fall.to_vec(), true), (mirror(&fall), false)] {
        let s = Scene::new(&prints);
        let d = &s.d;
        let nact = super::scan::next_armed(&d.act);
        let bm = [!own, !own, !own, own, !own];
        let v = [1_000.0, 1_000.0, 1_000.0, 100.0, 1_000.0];
        let mut sc = super::tests::scan_of(d, &d.act, &nact, (0.0, 0.0), None);
        sc.fill = Some(FillView {
            v: &v,
            bm: &bm,
            cap: 1.0,
            lot_usd: 500.0,
        });
        let prm = Params {
            share_min: 0.0,
            r10: &d.r10,
            r60: &d.r60,
            cap_n: 0,
            cap_mode: 1,
            reentry: false,
            lad: &[],
            macd: MacdCfg {
                mode: MacdMode::Only,
                rule: RULE_P,
                slip: 2,
                ..MacdCfg::OFF
            },
        };
        let (mut led, mut out) = (Ledger::new(), Vec::new());
        let mut dr = super::drops::Drops::default();
        gen_blow(
            &sc,
            0,
            d.t.len(),
            &prm,
            &follow(With::Now, 0.0),
            &|_| true,
            &mut led,
            &mut out,
            None,
            &mut dr,
        );
        assert_eq!(out.len(), 1, "{out:?}");
        assert_eq!(out[0].t_in, s.at(2_200), "{out:?}");
        // 100 $ traded on its side in its second: a fifth of the 500 $ lot
        assert!((out[0].w - 0.2).abs() < 1e-9, "{out:?}");
    }
}

#[test]
fn a_break_sooner_than_bk_after_the_extreme_only_moves_it() {
    let fall = [
        (0, 100.0),
        (2_000, 95.0),
        (2_100, 94.0),
        (2_150, 94.3),
        // the break 100 ms after the extreme
        (2_200, 93.9),
        (2_250, 94.2),
        // the break 300 ms after the new extreme
        (2_500, 93.8),
        (2_600, 93.7),
    ];
    for (prints, lot) in [(fall.to_vec(), 1), (mirror(&fall), 0)] {
        // `bk`, then the break that sends: its time, the bounce it followed, the print that fills
        for (bk, sent) in [
            (0, Some((2_200, 2_150, 5))),
            (250, Some((2_500, 2_250, 7))),
            (300, Some((2_500, 2_250, 7))),
            (301, None),
        ] {
            let c = BlowCfg {
                break_ms: bk,
                ..follow(With::Break, 0.002)
            };
            let (out, log) = both(&prints, &c, usize::MAX);
            let got = out[lot]
                .first()
                .map(|f| (log[0].t_break, log[0].t_bounce, f.i));
            assert_eq!(got, sent, "{bk} {log:?}");
        }
    }
}

#[test]
fn under_bo_the_break_is_at_the_level_beyond_the_extreme() {
    let fall = [
        (0, 100.0),
        (2_000, 95.0),
        (2_100, 94.0),
        (2_300, 94.3),
        // beyond the extreme, short of the level 1 % beyond it
        (2_500, 93.5),
        // past the level
        (2_600, 92.9),
        (2_700, 92.8),
    ];
    for (prints, lot) in [(fall.to_vec(), 1), (mirror(&fall), 0)] {
        for (off, t_break, i) in [(0.0, 2_500, 5), (0.01, 2_600, 6)] {
            let c = BlowCfg {
                off,
                ..follow(With::Break, 0.002)
            };
            let (out, log) = both(&prints, &c, usize::MAX);
            assert_eq!(out[lot].first().map(|f| f.i), Some(i), "{off} {log:?}");
            assert_eq!(log[0].t_break, t_break);
            // the extreme stays where the bounce left it
            assert!((log[0].ext - prints[2].1).abs() < 1e-9, "{log:?}");
        }
    }
}

#[test]
fn under_bo_and_bk_the_print_at_the_level_is_taken_only_bk_after_the_extreme() {
    let fall = [
        (0, 100.0),
        (2_000, 95.0),
        (2_100, 94.0),
        (2_150, 94.3),
        // 1 % beyond the extreme 100 ms after it: not taken, it becomes the extreme
        (2_200, 92.9),
        (2_250, 93.2),
        // 1 % beyond the new extreme 300 ms after it
        (2_500, 91.8),
        (2_600, 91.7),
    ];
    for (prints, lot) in [(fall.to_vec(), 1), (mirror(&fall), 0)] {
        for (bk, t_break, i) in [(0, 2_200, 5), (250, 2_500, 7)] {
            let c = BlowCfg {
                off: 0.01,
                break_ms: bk,
                ..follow(With::Break, 0.002)
            };
            let (out, log) = both(&prints, &c, usize::MAX);
            assert_eq!(out[lot].first().map(|f| f.i), Some(i), "{bk} {log:?}");
            assert_eq!(log[0].t_break, t_break, "{bk}");
        }
    }
}

/// The bounce entry, `bx` as given, flight 100 ms: blow to 94.0 at 2 000, 1 % back at 2 100 (sent at 94.0, arrives 2 200), then `rest`.
fn flight_as(bx: u8, whole: bool, rest: &[(i64, f64)]) -> (Vec<BlowFill>, Vec<BlowOrder>) {
    let mut prints = vec![(0, 100.0), (2_000, 94.0), (2_100, 95.0)];
    prints.extend_from_slice(rest);
    let c = BlowCfg {
        bounce: 0.01,
        flight_ms: 100,
        bx,
        whole,
        ..cfg()
    };
    orders(&prints, &c, &|_| true, &|_| i64::MAX)
}

fn flight(bx: u8, rest: &[(i64, f64)]) -> (Vec<BlowFill>, Vec<BlowOrder>) {
    flight_as(bx, false, rest)
}

#[test]
fn bx_an_order_beyond_the_market_at_its_arrival_crosses_at_its_own_limit() {
    // 93.5 in the very ms of the arrival counts as before it: we cross, at our limit, on the first print after
    let (fills, log) = flight(1, &[(2_200, 93.5), (2_250, 93.8)]);
    assert_eq!((fills[0].i, fills[0].price, fills[0].base), (4, 94.0, 94.0));
    let o = log[0];
    assert_eq!(
        (o.taker, o.t_order, o.t_gone, o.why),
        (true, 2_200, 2_250, Gone::Filled)
    );
    // one ms later the same print finds the order resting: a maker fill at the limit
    let (fills, log) = flight(1, &[(2_201, 93.5)]);
    assert_eq!(
        (fills[0].price, log[0].taker, log[0].old_ext),
        (94.0, false, false)
    );
    // the stored form takes that print as its fill in the tie too
    assert_eq!(flight(0, &[(2_200, 93.5)]).0.len(), 1);
}

#[test]
fn bx_an_order_in_flight_is_not_taken_back_it_rests_at_the_old_extreme() {
    // a new extreme 93.5 in flight, back above 94.0 by the arrival; then 93.9, strictly beyond our price only
    let rest = [(2_150, 93.5), (2_200, 94.5), (2_300, 93.9)];
    let (fills, log) = flight(1, &rest);
    assert_eq!((fills[0].i, fills[0].price, fills[0].base), (5, 94.0, 94.0));
    assert_eq!(
        (log[0].old_ext, log[0].taker, log[0].t_order),
        (true, false, 2_200)
    );
    assert_eq!(flight(2, &rest).0, fills, "post-only rests the same");
    // the stored form moved the order to 93.5 and 93.9 does not reach it
    assert!(flight(0, &rest).0.is_empty());
    // the robot of `bx=3` cancels on the 93.5: the cancel arrives at 2 250, the 93.9 of 2 300 finds nothing
    assert!(flight(3, &rest).0.is_empty());
    // the dropped send is kept: sent 2 100, on the exchange 2 200, the cancel there at 2 250
    let drops = flight(3, &rest).1[0].drops;
    let d: Vec<_> = drops
        .kept()
        .map(|d| (d.sent, d.arrive, d.gone, d.price, d.cancel))
        .collect();
    assert_eq!(drops.n, d.len());
    assert_eq!(d.first(), Some(&(2_100, 2_200, 2_250, 94.0, true)));
    // a fill before the cancel arrives stands
    let early = [(2_150, 93.5), (2_200, 94.5), (2_250, 93.9)];
    assert_eq!(flight(3, &early).0.len(), 1);
}

#[test]
fn bx_post_only_is_rejected_and_sends_again() {
    // rejected at the arrival (93.5 last), known at 2 300; no print 1 % back from 93.5 by then: the next one sends
    let rest = [
        (2_200, 93.5),
        (2_250, 93.6),
        (2_300, 93.6),
        (2_301, 94.6),
        (2_500, 93.4),
    ];
    let (fills, log) = flight(2, &rest);
    assert_eq!((fills[0].i, fills[0].price, fills[0].base), (7, 93.5, 93.5));
    let o = log[0];
    assert_eq!(
        (o.rejected, o.taker, o.t_bounce, o.t_order),
        (1, false, 2_301, 2_401)
    );
    // the print 1 % back is already there when the robot learns of the rejection: it sends at once, at 2 300
    let rest = [(2_200, 93.5), (2_250, 94.6), (2_500, 93.4)];
    let (fills, log) = flight(2, &rest);
    assert_eq!(fills[0].price, 93.5);
    assert_eq!(
        (log[0].rejected, log[0].t_bounce, log[0].t_order),
        (1, 2_300, 2_400)
    );
}

#[test]
fn br_the_whole_ms_of_the_bounce_is_read_before_the_order_is_sent() {
    // 2 400 holds a print 1 % back and then a new extreme: `first` sends at 94.0, `whole` does not
    let prints = [
        (0, 100.0),
        (2_000, 94.0),
        (2_400, 95.0),
        (2_400, 93.0),
        (2_600, 94.0),
        (2_800, 92.9),
    ];
    let c = |whole| BlowCfg {
        bounce: 0.01,
        flight_ms: 100,
        bx: 2,
        whole,
        ..cfg()
    };
    let at = |whole| {
        let o = orders(&prints, &c(whole), &|_| true, &|_| i64::MAX).1[0];
        (o.rejected, o.t_bounce, o.price)
    };
    // `first` was rejected at 2 500 and sends again when it knows, `whole` never sent at 94.0
    assert_eq!(at(false), (1, 2_600, 93.0));
    assert_eq!(at(true), (0, 2_600, 93.0));
}

/// `bx=2` waiting `bn` ms: blow to 94.0 at 2 000, 1 % back at 2 100, then `rest`; flight 100 ms.
fn waits(bn: i64, arrival_first: bool, rest: &[(i64, f64)]) -> (Vec<BlowFill>, Vec<BlowOrder>) {
    let mut prints = vec![(0, 100.0), (2_000, 94.0), (2_100, 95.0)];
    prints.extend_from_slice(rest);
    let c = BlowCfg {
        bounce: 0.01,
        flight_ms: 100,
        bx: 2,
        wait_ms: bn,
        arrival_first,
        ..cfg()
    };
    orders(&prints, &c, &|_| true, &|_| i64::MAX)
}

#[test]
fn bn_the_order_is_sent_at_exactly_n_ms_after_the_extreme_whatever_the_price_there() {
    // the bounce of 2 100 is seen; 2 199 is 1 ms short; 2 200 is no bounce print and sends
    let (fills, log) = waits(200, false, &[(2_199, 94.5), (2_200, 94.5), (2_400, 93.9)]);
    assert_eq!(
        (fills[0].price, log[0].t_bounce, log[0].t_order),
        (94.0, 2_200, 2_300)
    );
    // without the wait the bounce print itself sends
    let (_, log) = waits(0, false, &[(2_199, 94.5), (2_200, 94.5), (2_400, 93.9)]);
    assert_eq!(log[0].t_bounce, 2_100);
}

#[test]
fn bn_a_new_extreme_starts_the_bounce_and_the_wait_anew() {
    // 93.5 at 2 150: the wait is over at 2 350, but the bounce of 2 100 does not count any more
    let rest = [(2_150, 93.5), (2_360, 93.6), (2_370, 94.5), (2_600, 93.4)];
    let (fills, log) = waits(200, false, &rest);
    assert_eq!((fills[0].price, log[0].t_bounce), (93.5, 2_370));
    // the bounce is there at 2 200, the wait is not: the first print at 2 350 or later sends, near the extreme
    let rest = [
        (2_150, 93.5),
        (2_200, 94.5),
        (2_349, 94.4),
        (2_350, 93.7),
        (2_600, 93.4),
    ];
    let (fills, log) = waits(200, false, &rest);
    assert_eq!((fills[0].price, log[0].t_bounce), (93.5, 2_350));
}

#[test]
fn bn_after_a_rejection_the_send_waits_for_a_print() {
    // rejected at 2 200 by the 93.5, known at 2 300; 1 % back from 93.5 at 2 250: the first print after 2 300 sends
    let rest = [(2_200, 93.5), (2_250, 94.6), (2_500, 93.6), (2_700, 93.4)];
    let (fills, log) = waits(1, false, &rest);
    assert_eq!(fills[0].price, 93.5);
    assert_eq!(
        (log[0].rejected, log[0].t_bounce, log[0].t_order),
        (1, 2_500, 2_600)
    );
    // without the wait it sends when it learns
    assert_eq!(waits(0, false, &rest).1[0].t_bounce, 2_300);
}

#[test]
fn bi_the_prints_of_the_arrival_ms_stand_after_the_order_and_may_fill_it() {
    // the 93.5 of 2 200: before the order it rejects the post-only one, after it fills it at 94.0
    assert!(waits(0, false, &[(2_200, 93.5)]).0.is_empty());
    let (fills, log) = waits(0, true, &[(2_200, 93.5)]);
    assert_eq!(fills[0].price, 94.0);
    assert_eq!(
        (log[0].rejected, log[0].t_order, log[0].t_gone),
        (0, 2_200, 2_200)
    );
    // whether it crosses is said by the print before that ms
    let (_, log) = waits(0, true, &[(2_199, 93.5), (2_200, 94.5), (2_300, 93.4)]);
    assert_eq!(log[0].rejected, 1);
}

/// `wx` over a fall from 100 to 94.0 at 2 000: `back` at 2 100 sends the order at 94.0 (in the book at 2 200), 93.9 at 2 500 would fill it, then `rest`.
fn next_tape(back: f64, rest: &[(i64, f64)]) -> Vec<(i64, f64)> {
    let mut prints = vec![
        (0, 100.0),
        (2_000, 94.0),
        (2_100, back),
        (2_300, 94.6),
        (2_500, 93.9),
    ];
    prints.extend_from_slice(rest);
    prints
}

fn wx_cfg(wx: u8) -> BlowCfg {
    BlowCfg {
        bounce: 0.01,
        flight_ms: 100,
        bx: 2,
        wx,
        ..cfg()
    }
}

/// The second extreme at 93.0, 1 % back from it at 2 800 (sent, in the book at 2 900), through it at 3 000.
const SECOND: [(i64, f64); 4] = [(2_600, 93.0), (2_700, 93.4), (2_800, 94.1), (3_000, 92.9)];

#[test]
fn wx_1_fills_at_the_first_extreme_and_2_lets_it_go_and_fills_at_the_next_in_falls_and_rises() {
    let fall = next_tape(95.2, &SECOND);
    for (prints, side, first, second) in [
        (fall.clone(), 0, 94.0, 93.0),
        (mirror(&fall), 1, 106.0, 107.0),
    ] {
        let (fills, log) = both(&prints, &wx_cfg(1), usize::MAX);
        assert_eq!((fills[side].len(), log.len()), (1, 1));
        assert!((fills[side][0].price - first).abs() < 1e-9);
        let (fills, log) = both(&prints, &wx_cfg(2), usize::MAX);
        assert_eq!(fills[side].len(), 1, "{log:?}");
        assert!((fills[side][0].price - second).abs() < 1e-9, "{log:?}");
        assert_eq!(
            (
                log[0].why,
                log[0].t_gone,
                log[1].why,
                log[1].t_bounce,
                log[1].t_order
            ),
            (Gone::Passed, 2_500, Gone::Filled, 2_800, 2_900)
        );
        assert!((log[0].price - first).abs() < 1e-9);
        // the blow (6 %) is larger than the way from the low (95.2, mirrored 104.8) to E'
        let low: f64 = if side == 0 { 95.2 } else { 104.8 };
        assert!((log[1].blow_move - 0.06).abs() < 1e-3, "{:?}", log[1]);
        assert!((log[1].way_move - (second - low).abs() / low).abs() < 1e-9);
        assert!(log[0].blow_move.is_nan());
    }
}

#[test]
fn wx_2_takes_the_stop_from_the_way_from_the_low_when_that_is_larger() {
    // back to 99.0 before the new extreme: 99 -> 93 is more than the blow 100 -> 94
    let (_, log) = both(&next_tape(99.0, &SECOND), &wx_cfg(2), usize::MAX);
    assert!(
        (log[1].way_move - 6.0 / 99.0).abs() < 1e-9 && log[1].way_move > log[1].blow_move,
        "{:?}",
        log[1]
    );
}

#[test]
fn wx_2_the_second_order_does_not_carry_the_dropped_sends_of_the_let_go_one() {
    // the first order is rejected at its arrival (93.9 last), sends again, rests and is let go at 93.8; the second rests at 93.8
    let prints = [
        (0, 100.0),
        (2_000, 94.0),
        (2_100, 95.2),
        (2_150, 93.9),
        (2_400, 95.0),
        (2_500, 95.1),
        (2_800, 93.8),
        (2_900, 95.0),
        (3_200, 93.7),
    ];
    let (_, log) = both(&prints, &wx_cfg(2), usize::MAX);
    let log: Vec<_> = log.into_iter().filter(|o| o.sd > 0.0).collect();
    assert_eq!(
        (log[0].why, log[0].rejected, log[0].drops.n),
        (Gone::Passed, 1, 1),
        "{log:?}"
    );
    assert_eq!(
        (log[1].why, log[1].rejected, log[1].drops.n),
        (Gone::Filled, 0, 0),
        "{log:?}"
    );
}

#[test]
fn wx_2_an_order_taken_away_before_its_first_fill_gives_nothing() {
    let c = BlowCfg {
        wave: Some((2, 3, 2)),
        ..wx_cfg(2)
    };
    // the wave of 94.0 closes before the print that would have filled the order
    let (fills, log) = both_under(&next_tape(95.0, &SECOND), &c, usize::MAX, 2_300);
    assert!(fills[0].is_empty());
    assert_eq!((log.len(), log[0].why), (1, Gone::Wave), "{log:?}");
}

#[test]
fn wx_a_new_counted_blow_takes_the_waiting_second_order_away() {
    // 89.0 at 3 100 is 6 % below the print 1 s before: a second blow once the quiet time of 1 s is over; the bounce from 89.0 comes after it
    let tape = next_tape(
        95.0,
        &[
            (2_600, 93.0),
            (2_700, 93.4),
            (3_100, 89.0),
            (3_300, 90.0),
            (3_500, 88.9),
        ],
    );
    let quiet = |quiet_ms| BlowCfg {
        quiet_ms,
        ..wx_cfg(2)
    };
    let (fills, log) = both(&tape, &quiet(60_000), usize::MAX);
    assert!((fills[0][0].price - 89.0).abs() < 1e-9, "{log:?}");
    let (fills, log) = both(&tape, &quiet(1_000), usize::MAX);
    assert!(fills[0].is_empty(), "{log:?}");
    assert_eq!(
        (log[1].why, log[1].t_gone),
        (Gone::NotSent, 3_200),
        "{log:?}"
    );
}

#[test]
fn wx_2_with_no_further_extreme_fills_nothing() {
    // the order goes to the new extreme 93.9 at its bounce and no print goes through it
    let (fills, log) = both(
        &next_tape(95.0, &[(2_600, 96.0), (3_000, 97.0)]),
        &wx_cfg(2),
        usize::MAX,
    );
    assert!(fills[0].is_empty());
    assert_eq!((log[0].why, log[1].t_bounce), (Gone::Passed, 2_600));
    assert!((log[1].price - 93.9).abs() < 1e-9 && log[1].why != Gone::Filled);
    // no bounce after the let-go print: nothing is sent
    let (_, log) = both(&next_tape(95.0, &[(2_600, 93.8)]), &wx_cfg(2), usize::MAX);
    assert_eq!(
        (log[1].why, log[1].t_order, log[1].t_bounce),
        (Gone::NotSent, 0, 0)
    );
}

/// The lots of the blow entry `c` over `prints` with a 5 % stop from the average, and its orders.
fn wx_lots(prints: &[(i64, f64)], c: &BlowCfg) -> (Scene, Vec<Fill>, Vec<BlowOrder>) {
    let s = Scene::new(prints);
    let d = &s.d;
    let nact = super::scan::next_armed(&d.act);
    let sc = super::tests::scan_of(d, &d.act, &nact, (0.0, 0.0), None);
    let prm = Params {
        share_min: 0.0,
        r10: &d.r10,
        r60: &d.r60,
        cap_n: 0,
        cap_mode: 1,
        reentry: false,
        lad: &[],
        macd: MacdCfg {
            stop: avg_stop(0),
            ..MacdCfg::OFF
        },
    };
    let (mut led, mut out) = (Ledger::new(), Vec::new());
    let mut dr = super::drops::Drops::default();
    gen_blow(
        &sc,
        0,
        d.t.len(),
        &prm,
        c,
        &|_| true,
        &mut led,
        &mut out,
        None,
        &mut dr,
    );
    let log = led.blow_orders().to_vec();
    (s, out, log)
}

#[test]
fn wx_12_sends_the_next_order_after_the_stop_of_the_first_lot_and_both_are_lots() {
    // the lot of 94.0 stops at 88.5 (stop 89.3); E' = 88.0, 1.4 % back at 3 300, filled through at 3 500
    let fall = next_tape(
        95.2,
        &[
            (3_000, 88.5),
            (3_100, 88.0),
            (3_300, 89.2),
            (3_500, 87.9),
            (4_500, 101.5),
            (4_600, 101.6),
        ],
    );
    for (prints, sd, e1, e2) in [
        (fall.clone(), 1.0, 94.0, 88.0),
        (mirror(&fall), -1.0, 106.0, 112.0),
    ] {
        let (s, out, log) = wx_lots(&prints, &wx_cfg(12));
        assert_eq!(out.len(), 2, "{out:?} {log:?}");
        assert_eq!(
            (out[0].rung, out[0].t_in, out[0].how, out[0].sd),
            (BLOW_RUNG, s.at(2_500), HOW_STOP, sd)
        );
        assert_eq!(
            (out[1].rung, out[1].t_in),
            (BLOW_RUNG_NEXT, s.at(3_500)),
            "{log:?}"
        );
        assert!((out[0].p_in - e1).abs() < 1e-9 && (out[1].p_in - e2).abs() < 1e-9);
        assert!(out[1].t_in > out[0].t_out, "never two at once");
        // the cell without wx takes the first lot only
        assert_eq!(wx_lots(&prints, &wx_cfg(1)).1.len(), 1);
    }
}

#[test]
fn wx_12_gives_no_next_order_while_the_first_lot_is_open_or_after_it_closed_in_plus() {
    // E' comes while the first lot is held; it leaves at the take
    let fall = next_tape(
        95.0,
        &[
            (2_600, 93.0),
            (2_800, 94.2),
            (3_000, 92.9),
            (5_000, 101.5),
            (5_100, 101.6),
        ],
    );
    let (_, out, mut log) = wx_lots(&fall, &wx_cfg(12));
    // the rise to the take is a blow of the other side: its order is not of this wave
    log.retain(|o| o.sd > 0.0);
    assert_eq!((out.len(), log.len()), (1, 1), "{out:?} {log:?}");
    assert!(out[0].net > 0.0);
}

#[test]
fn wx_12_sends_only_after_the_stops_exit_to_the_furthest_print_since_the_first_fill() {
    // bounces of the open lot send nothing; the stop at 89.3 goes at 89.0, E' = 89.0, 1.1 % back from it at 3 400
    let fall = next_tape(
        95.0,
        &[
            (2_600, 92.0),
            (2_800, 93.5),
            (3_100, 89.0),
            (3_200, 89.1),
            (3_400, 90.0),
            (4_500, 101.5),
            (4_600, 101.6),
        ],
    );
    let (_, out, log) = wx_lots(&fall, &wx_cfg(12));
    let o = log.last().unwrap_or_else(|| panic!("{out:?}"));
    assert_eq!(o.rung, BLOW_RUNG_NEXT, "{log:?}");
    assert!(
        o.t_bounce == W0 + 3_400 && (o.ext - 89.0).abs() < 1e-9,
        "{log:?}"
    );
}

#[test]
fn the_key_wx_round_trips_and_refuses_what_does_not_fit() {
    let base = "r2:120:2.5:a0.275@2:10:1:1:2880:0";
    let go = |tail: &str| super::run::parse_base(&format!("{base};{tail}"));
    for (tail, wx) in [("", 1), (";wx=1", 1), (";wx=2", 2), (";wx=12", 12)] {
        let c = go(&format!("be=4;bb=2;bx=2;ba=1{tail}")).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(c.extras().blow.wx, wx, "{tail}");
    }
    for bad in [
        "be=4;bb=2;bx=2;ba=1;wx=3",
        "be=4;bb=2;bx=2;ba=1;wx=0",
        "be=4;bb=2;ba=1;wx=2",
        "be=4;bb=2;bx=1;ba=1;wx=12",
        "wx=2",
    ] {
        assert!(go(bad).is_err(), "{bad}");
    }
}

/// PS-1515, the gate's three tapes, long and short: blow to 94.0 (mirrored 106.0), 2 % back (sent, arrives 2 200), then `rest`; `bo` = -0.1 %:
/// the buy stands at 94.09 (94.094 to the step on the extreme's side), the sell at 105.90 (105.894).
fn short_of_the_extreme(off: f64, rest: &[(i64, f64)]) -> [(Vec<BlowFill>, Vec<BlowOrder>); 2] {
    let mut long = vec![(0, 100.0), (2_000, 94.0), (2_100, 96.0)];
    long.extend_from_slice(rest);
    let c = BlowCfg {
        bounce: 0.01,
        flight_ms: 100,
        bx: 2,
        off,
        ..cfg()
    };
    [(long.clone(), 0, 1.0), (mirror(&long), 1, -1.0)].map(|(prints, lot, sd)| {
        let (mut out, mut log) = both(&prints, &c, usize::MAX);
        log.retain(|o| o.sd * sd > 0.0);
        (std::mem::take(&mut out[lot]), log)
    })
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn bo_under_zero_a_turn_between_our_price_and_the_extreme_fills_us() {
    let rest = [(2_200, 96.0), (2_300, 94.05), (2_400, 96.0)];
    for ((fills, log), (price, extreme)) in short_of_the_extreme(-0.001, &rest)
        .iter()
        .zip([(94.09, 94.0), (105.90, 106.0)])
    {
        assert_eq!(fills.len(), 1, "{log:?}");
        assert!(near(fills[0].price, price) && near(fills[0].base, extreme));
        assert!(
            near(log[0].ext, extreme),
            "the blow is still to the extreme"
        );
    }
    // at the extreme nothing reaches the order
    assert!(short_of_the_extreme(0.0, &rest)
        .iter()
        .all(|(fills, _)| fills.is_empty()));
}

#[test]
fn bo_under_zero_a_turn_before_our_price_does_not_fill() {
    // 94.10 is short of the buy at 94.09; mirrored 105.90 only touches the sell
    let rest = [(2_200, 96.0), (2_300, 94.10), (2_400, 96.0)];
    for (fills, log) in short_of_the_extreme(-0.001, &rest) {
        assert!(fills.is_empty(), "{log:?}");
        assert_eq!((log[0].t_order, log[0].rejected), (2_200, 0));
    }
}

#[test]
fn bo_under_zero_our_price_crossed_in_flight_is_rejected_and_sent_again() {
    // 94.05 in the ms of the arrival: beyond our price, short of the extreme; the next send goes at 2 300 and rests
    let rest = [(2_200, 94.05), (2_400, 96.0), (2_500, 94.07)];
    for ((fills, log), price) in short_of_the_extreme(-0.001, &rest)
        .iter()
        .zip([94.09, 105.90])
    {
        assert_eq!((log[0].rejected, log[0].t_order), (1, 2_400), "{log:?}");
        assert_eq!(fills.len(), 1, "{log:?}");
        assert!(near(fills[0].price, price));
    }
}

#[test]
fn bo_under_zero_by_less_than_a_step_leaves_the_order_at_the_extreme() {
    // 0.005 % of 94 is under the step 0.01: the order stays at 94.0 (106.0)
    let off = -0.000_05;
    let short = [(2_200, 96.0), (2_300, 94.0), (2_400, 96.0)];
    assert!(short_of_the_extreme(off, &short)
        .iter()
        .all(|(fills, log)| fills.is_empty() && near(log[0].price, log[0].ext)));
    let through = [(2_200, 96.0), (2_300, 93.99)];
    for ((fills, _), price) in short_of_the_extreme(off, &through)
        .iter()
        .zip([94.0, 106.0])
    {
        assert!(fills.len() == 1 && near(fills[0].price, price));
    }
}

// TK-1125 `bh=1`: our own order or lot, not the quiet time, keeps a side from the next blow.

fn held() -> BlowCfg {
    BlowCfg {
        state: true,
        ..cfg()
    }
}

/// The orders of both sides of one window under `bh=1`, each side up to its first fill (the lot then stays open); the wave of `bl=w` closes 1 000 ms after its anchor.
fn held_orders(prints: &[(i64, f64)], cfg: &BlowCfg) -> Vec<BlowOrder> {
    let t: Vec<i64> = prints.iter().map(|x| x.0).collect();
    let p: Vec<f64> = prints.iter().map(|x| x.1).collect();
    let ctx = BlowCtx {
        armed: &|_| true,
        accept: &|_, _, _| true,
        wave: &|k, _| t[k] + 1_000,
        bars: (0, 250),
        slip: 2.0 * TICK,
        marks: &[],
        crossed: &|_, _, _| false,
    };
    let mut log = Vec::new();
    for sd in [1.0, -1.0] {
        let mut side = Side::NEW;
        side.window(0);
        state_fill(&t, &p, TICK, t.len(), cfg, &ctx, sd, &mut side, &mut log);
    }
    log
}

fn blows(log: &[BlowOrder]) -> Vec<(f64, i64)> {
    log.iter().map(|o| (o.sd, o.t_blow)).collect()
}

/// The blow prints of the buy side's orders (the rises between the falls are sell blows of their own).
fn bought(log: &[BlowOrder]) -> Vec<i64> {
    log.iter()
        .filter(|o| o.sd > 0.0)
        .map(|o| o.t_blow)
        .collect()
}

#[test]
fn held_a_second_move_while_the_order_rests_is_not_taken() {
    // the order of the blow at 2 000 is live from 2 300 for 5 000 ms and 50 ms of flight: gone at 7 350. The moves at 5 200 and 8 100 read a reference from before that, the one at 8 400 from it
    let prints = [
        (0, 100.0),
        (2_000, 95.0),
        (4_000, 100.0),
        (5_200, 95.5),
        (7_000, 100.0),
        (8_100, 95.5),
    ];
    let log = held_orders(&prints, &held());
    assert_eq!(bought(&log), [2_000], "{log:?}");
    assert_eq!(log[0].t_gone, 7_350);
    let after = [(0, 100.0), (2_000, 95.0), (7_350, 100.0), (8_400, 95.5)];
    let log = held_orders(&after, &held());
    assert_eq!(bought(&log), [2_000, 8_400], "{log:?}");
    // the quiet time takes the first alone
    let (_, log) = orders(&after, &cfg(), &|_| true, &|_| i64::MAX);
    assert_eq!(bought(&log), [2_000], "{log:?}");
}

#[test]
fn held_the_other_side_is_not_touched() {
    let prints = [(0, 100.0), (2_000, 95.0), (4_000, 95.2), (4_900, 99.5)];
    let log = held_orders(&prints, &held());
    assert_eq!(blows(&log), [(1.0, 2_000), (-1.0, 4_900)], "{log:?}");
}

#[test]
fn held_a_blow_without_a_bounce_ends_when_the_engine_gives_it_up() {
    let c = BlowCfg {
        bounce: 0.02,
        bx: 2,
        wave: Some(BlowCfg::WAVE),
        ..held()
    };
    // no print 2 % back from 95 before the wave ends (3 000, and 50 ms of flight)
    let prints = [
        (0, 100.0),
        (2_000, 95.0),
        (2_900, 95.2),
        (3_100, 100.0),
        (4_150, 95.5),
    ];
    let log = held_orders(&prints, &c);
    assert_eq!(bought(&log), [2_000, 4_150], "{log:?}");
    assert_eq!(
        (log[0].why, log[0].t_order, log[0].t_gone),
        (Gone::NotSent, 0, 3_050),
        "{log:?}"
    );
}

#[test]
fn held_an_open_lot_keeps_its_side_and_after_the_stop_the_move_is_made_anew() {
    // lot 1 at 95 from 2 400, stop 90.25. 4 600 = a 4 % move while it is open; 5 000 = the stop; 5 500 = a move whose reference (98, at 3 500) is from before the stop; 7 100 = one whose reference (90, at 6 000) is after it
    let prints = [
        (700, 100.0),
        (2_000, 95.0),
        (2_299, 95.5),
        (2_400, 94.9),
        (3_500, 98.0),
        (4_600, 94.0),
        (5_000, 90.0),
        (5_500, 86.5),
        (6_000, 90.0),
        (7_100, 85.0),
        (7_500, 84.9),
        (8_000, 101.1),
    ];
    let s = Scene::new(&prints);
    let out = s.run(&[], Some(&held()), avg_stop(0));
    let got: Vec<(i64, i64, u8)> = out.iter().map(|f| (f.t_in, f.t_out, f.how)).collect();
    assert_eq!(
        got,
        [
            (s.at(2_400), s.at(5_000), HOW_STOP),
            (s.at(7_500), s.at(8_000), 0)
        ],
        "{out:?}"
    );
    // the quiet time of 60 s takes the first alone; with no quiet time and no state the move made while the lot is open is taken too
    assert_eq!(s.run(&[], Some(&cfg()), avg_stop(0)).len(), 1);
    let free = BlowCfg {
        quiet_ms: 0,
        ..cfg()
    };
    assert!(s.run(&[], Some(&free), avg_stop(0)).len() > 2);
}

#[test]
fn held_is_a_key_of_the_cell_and_off_is_the_stored_cell() {
    let base = "r2:120:2.5:a0.275@2:10:1:1:2880:0;be=5;bb=2;bl=w;ba=1;bx=2;mx=1;mr=P";
    let go = |tail: &str| super::run::parse_base(&format!("{base}{tail}"));
    let (stored, off, on) = (go("").unwrap(), go(";bh=0").unwrap(), go(";bh=1").unwrap());
    assert_eq!(stored, off);
    assert_ne!(stored, on);
    let name = super::run::base_name(&on);
    assert!(name.contains(";bh=1"), "{name}");
    let (_, keys) = name.split_once(';').unwrap();
    let back =
        super::run::parse_base(&format!("r2:120:2.5:a0.275@2:10:1:1:2880:0;{keys}")).unwrap();
    assert_eq!(back, on);
    // `bh=2` is the state and the wait for the turn after a stop
    let turn = go(";bh=2").unwrap();
    assert_ne!(turn, on);
    let name = super::run::base_name(&turn);
    let (_, keys) = name.split_once(';').unwrap();
    let back =
        super::run::parse_base(&format!("r2:120:2.5:a0.275@2:10:1:1:2880:0;{keys}")).unwrap();
    assert!(name.contains(";bh=2") && back == turn, "{name}");
    for bad in [";bh=3", ";bh=1;b2=0.5", ";bh=2;wx=2"] {
        assert!(go(bad).is_err(), "{bad}");
    }
}

#[test]
fn held_five_percent_printed_again_before_the_bounce_is_the_same_blow() {
    let c = BlowCfg {
        bounce: 0.02,
        bx: 2,
        wave: Some(BlowCfg::WAVE),
        ..held()
    };
    // no bounce between 95 and 90: the second print is 10 % under the one 1 s back, the side is held, the wave starts anew from it
    let log = held_orders(
        &[(0, 100.0), (2_000, 95.0), (2_500, 90.0), (3_600, 90.1)],
        &c,
    );
    assert_eq!(bought(&log), [2_000], "{log:?}");
    assert_eq!((log[0].t_gone, log[0].t_end), (3_550, 3_550), "{log:?}");
}

#[test]
fn held_a_refusal_is_no_end_the_same_blow_sends_again() {
    let c = BlowCfg {
        bounce: 0.02,
        bx: 2,
        wave: Some(BlowCfg::WAVE),
        ..held()
    };
    // sent at 2 100 at 95, a print under it before the arrival: rejected; sent again at 2 300 at 94.9, filled at 2 500
    let log = held_orders(
        &[
            (0, 100.0),
            (2_000, 95.0),
            (2_100, 97.0),
            (2_140, 94.9),
            (2_300, 97.0),
            (2_400, 97.0),
            (2_500, 94.8),
        ],
        &c,
    );
    assert_eq!(bought(&log), [2_000], "{log:?}");
    assert_eq!((log[0].rejected, log[0].why), (1, Gone::Filled), "{log:?}");
}

#[test]
fn held_a_move_made_in_the_first_second_after_the_end_counts() {
    // the end is 7 350; at 7 500 the reference 1 s back is older than it, so the move is measured from the first print after it (100 at 7 360)
    let prints = [(0, 100.0), (2_000, 95.0), (7_360, 100.0), (7_500, 95.5)];
    let log = held_orders(&prints, &held());
    assert_eq!(bought(&log), [2_000, 7_500], "{log:?}");
    assert_eq!((log[0].t_end, log[1].t_ref), (7_350, 7_360), "{log:?}");
}

#[test]
fn held_a_wave_that_does_not_end_ends_with_its_window_and_the_state_is_carried() {
    let c = BlowCfg {
        wave: Some(BlowCfg::WAVE),
        ..held()
    };
    let prints = [
        (0, 100.0),
        (2_000, 95.0),
        (2_900, 95.2),
        (3_100, 100.0),
        (4_150, 95.5),
    ];
    let t: Vec<i64> = prints.iter().map(|x| x.0).collect();
    let p: Vec<f64> = prints.iter().map(|x| x.1).collect();
    let run = |wave: &dyn Fn(usize, f64) -> i64| {
        let ctx = BlowCtx {
            armed: &|_| true,
            accept: &|_, _, _| true,
            wave,
            bars: (0, 250),
            slip: 2.0 * TICK,
            marks: &[],
            crossed: &|_, _, _| false,
        };
        let (mut side, mut log) = (Side::NEW, Vec::new());
        // two windows: the prints 0..3 and 3..
        for (i0, i1) in [(0, 3), (3, t.len())] {
            side.window(i0);
            state_fill(&t, &p, TICK, i1, &c, &ctx, 1.0, &mut side, &mut log);
        }
        log
    };
    let log = run(&|_, _| i64::MAX);
    assert_eq!(bought(&log), [2_000, 4_150], "{log:?}");
    assert_eq!((log[0].t_gone, log[0].t_end), (i64::MAX, 2_900), "{log:?}");
    // a wave that ends past the window holds the side in the next one
    let log = run(&|_, _| 5_000);
    assert_eq!(bought(&log), [2_000], "{log:?}");
}

#[test]
fn held_the_state_of_an_open_lot_goes_into_the_next_window() {
    let prints = [
        (700, 100.0),
        (2_000, 95.0),
        (2_299, 95.5),
        (2_400, 94.9),
        (3_500, 98.0),
        (4_600, 94.0),
        (5_000, 90.0),
        (5_500, 86.5),
        (6_000, 90.0),
        (7_100, 85.0),
        (7_500, 84.9),
        (8_000, 101.1),
    ];
    let s = Scene::new(&prints);
    let d = &s.d;
    let nact = super::scan::next_armed(&d.act);
    let sc = super::tests::scan_of(d, &d.act, &nact, (0.0, 0.0), None);
    let prm = Params {
        share_min: 0.0,
        r10: &d.r10,
        r60: &d.r60,
        cap_n: 0,
        cap_mode: 1,
        reentry: false,
        lad: &[],
        macd: MacdCfg {
            stop: avg_stop(0),
            ..MacdCfg::OFF
        },
    };
    let (mut led, mut out) = (Ledger::new(), Vec::new());
    let mut dr = super::drops::Drops::default();
    // the first window ends before the move made while the lot of 2 400 is open
    for (i0, i1) in [(0, 5), (5, d.t.len())] {
        gen_blow(
            &sc,
            i0,
            i1,
            &prm,
            &held(),
            &|_| true,
            &mut led,
            &mut out,
            None,
            &mut dr,
        );
    }
    let got: Vec<(i64, i64)> = out.iter().map(|f| (f.t_in, f.t_out)).collect();
    assert_eq!(
        got,
        [(s.at(2_400), s.at(5_000)), (s.at(7_500), s.at(8_000))],
        "{out:?}"
    );
}

// TK-1125 `bh=2`: after a stop the side also waits for the turn of the lot's exit MACD.

/// The exit MACD of the tests below: rule P, 3 / 8 / 3 on 250-ms bars.
const PERIODS: (u32, u32, u32) = (3, 8, 3);

/// The buy of 95 filled at 2 400 ms; its stop is 90.25.
const BOUGHT: [(i64, f64); 4] = [(700, 100.0), (2_000, 95.0), (2_299, 95.5), (2_400, 94.9)];
/// An ever faster fall into the stop: the histogram stays below zero up to it.
const FALL: [(i64, f64); 5] = [
    (2_500, 94.7),
    (2_750, 94.2),
    (3_000, 93.4),
    (3_250, 92.3),
    (3_500, 90.0),
];
/// Right after the stop another 5 % (85.4 at 3 900), then the bounce and a flat.
const BOUNCE: [(i64, f64); 11] = [
    (3_700, 90.0),
    (3_760, 90.0),
    (3_900, 85.4),
    (4_250, 86.0),
    (4_500, 87.0),
    (4_750, 88.0),
    (5_000, 89.0),
    (5_250, 89.5),
    (5_500, 89.6),
    (6_000, 89.6),
    (7_000, 89.6),
];
/// A new move of 5 % long after.
const LATE: [(i64, f64); 4] = [
    (20_000, 89.6),
    (20_500, 85.0),
    (20_900, 84.9),
    (21_000, 101.0),
];

fn tape(parts: &[&[(i64, f64)]]) -> Vec<(i64, f64)> {
    let mut v = parts.concat();
    v.sort_by_key(|x| x.0);
    v
}

/// The test's own reading of the turn for a buy filled at `fill`: closed 250-ms bars from the first print on, the EMAs seeded with its close, from the fill's bar on the cross of the histogram above zero and then the first lower bar; the end of
/// that bar, ms. `None`: no such bar is proven over by a later print.
fn own_turn(prints: &[(i64, f64)], fill: i64) -> Option<i64> {
    let alpha = |n: u32| 2.0 / f64::from(n + 1);
    let (fast, slow, sig) = PERIODS;
    let (first, last) = (prints[0].0 / 250, prints[prints.len() - 1].0 / 250);
    let (mut ef, mut es, mut eg) = (prints[0].1, prints[0].1, 0.0);
    let (mut close, mut prev, mut arm) = (prints[0].1, f64::NAN, false);
    for b in first..last {
        for x in prints.iter().filter(|x| x.0 / 250 == b) {
            close = x.1;
        }
        let h = if b == first {
            (ef, es) = (close, close);
            0.0
        } else {
            ef += alpha(fast) * (close - ef);
            es += alpha(slow) * (close - es);
            eg += alpha(sig) * ((ef - es) - eg);
            (ef - es) - eg
        };
        if b >= fill / 250 {
            arm |= h > 0.0 && prev <= 0.0;
            if arm && prev > 0.0 && h < prev {
                return Some((b + 1) * 250);
            }
        }
        prev = h;
    }
    None
}

/// The orders and the lots of both sides of `prints` under `bh=1` or (`turn`) `bh=2`, the lots leaving by the MACD of `PERIODS` or the stop 5 % from the average, 4 ms of latency. Times are ms from the grid's start.
fn turned(prints: &[(i64, f64)], turn: bool) -> (Vec<BlowOrder>, Vec<Fill>) {
    let s = Scene::new(prints);
    let d = &s.d;
    let nact = super::scan::next_armed(&d.act);
    let sc = super::tests::scan_of(d, &d.act, &nact, (0.0, 0.0), None);
    let prm = Params {
        share_min: 0.0,
        r10: &d.r10,
        r60: &d.r60,
        cap_n: 0,
        cap_mode: 1,
        reentry: false,
        lad: &[],
        macd: MacdCfg {
            mode: MacdMode::Only,
            rule: RULE_P,
            fast: PERIODS.0,
            slow: PERIODS.1,
            sig: PERIODS.2,
            bar_ms: 250,
            off_ms: 0,
            lat_ms: LAT,
            stop: avg_stop(0),
            ..MacdCfg::OFF
        },
    };
    let c = BlowCfg { turn, ..held() };
    let (mut led, mut out) = (Ledger::new(), Vec::new());
    let mut dr = super::drops::Drops::default();
    let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
    gen_blow(
        &sc,
        i0,
        d.t.len(),
        &prm,
        &c,
        &|_| true,
        &mut led,
        &mut out,
        None,
        &mut dr,
    );
    let rel = |t: i64| if t == 0 { 0 } else { t - d.w0 };
    let mut log = led.blow_orders().to_vec();
    for o in &mut log {
        (o.t_blow, o.t_ref, o.t_end) = (rel(o.t_blow), rel(o.t_ref), rel(o.t_end));
    }
    for f in &mut out {
        (f.t_in, f.t_out) = (rel(f.t_in), rel(f.t_out));
    }
    (log, out)
}

/// The first lot of the buy side: its exit time and kind.
fn first_lot(lots: &[Fill]) -> (i64, u8) {
    let f = lots.iter().find(|f| f.sd > 0.0).expect("a lot");
    (f.t_out, f.how)
}

/// The end of the buy side's first order.
fn first_end(log: &[BlowOrder]) -> i64 {
    log.iter().find(|o| o.sd > 0.0).map_or(-1, |o| o.t_end)
}

fn sold(log: &[BlowOrder]) -> Vec<i64> {
    log.iter()
        .filter(|o| o.sd < 0.0)
        .map(|o| o.t_blow)
        .collect()
}

#[test]
fn turn_a_move_of_5_between_the_stop_and_the_turn_is_not_taken() {
    let prints = tape(&[&BOUGHT, &FALL, &BOUNCE, &LATE]);
    let turn = own_turn(&prints, 2_400).expect("a turn");
    assert!(turn > 3_900 && turn < 20_000, "{turn}");
    let ((s1, _), (s2, lots)) = (turned(&prints, false), turned(&prints, true));
    assert_eq!(first_lot(&lots), (3_700, HOW_STOP), "{lots:?}");
    assert_eq!(bought(&s1), [2_000, 3_900, 20_500], "{s1:?}");
    assert_eq!(bought(&s2), [2_000, 20_500], "{s2:?}");
    assert_eq!((first_end(&s1), first_end(&s2)), (3_750, turn + 50));
}

#[test]
fn turn_a_bar_closed_before_the_exit_print_frees_the_side_at_the_exit_print() {
    // no print from the stop's trigger to 20 000: the bars turn on the carried close, the stop fills only then
    let after: [(i64, f64); 5] = [
        (20_000, 90.0),
        (20_100, 90.0),
        (20_200, 85.0),
        (20_600, 84.9),
        (21_000, 101.0),
    ];
    let prints = tape(&[&BOUGHT, &FALL, &after]);
    let turn = own_turn(&prints, 2_400).expect("a turn");
    assert!(turn > 3_500 && turn < 20_000, "{turn}");
    let (log, lots) = turned(&prints, true);
    assert_eq!(first_lot(&lots), (20_000, HOW_STOP), "{lots:?}");
    assert_eq!(first_end(&log), 20_050, "{log:?}");
    assert_eq!(bought(&log), [2_000, 20_200], "{log:?}");
}

#[test]
fn turn_a_new_extreme_while_held_changes_nothing() {
    let deeper: [(i64, f64); 1] = [(4_100, 84.0)];
    let prints = tape(&[&BOUGHT, &FALL, &BOUNCE, &deeper, &LATE]);
    let turn = own_turn(&prints, 2_400).expect("a turn");
    let (log, _) = turned(&prints, true);
    assert_eq!(first_end(&log), turn + 50, "{log:?}");
    assert_eq!(bought(&log), [2_000, 20_500], "{log:?}");
}

#[test]
fn turn_a_cross_before_the_stop_needs_only_the_first_weaker_bar_after_it() {
    // up to 98 (the cross), then through the stop within one bar: that bar is the weaker one
    let rest: [(i64, f64); 12] = [
        (2_600, 95.6),
        (2_850, 96.6),
        (3_100, 98.0),
        (3_260, 90.0),
        (3_270, 90.0),
        (3_330, 90.0),
        (3_400, 85.0),
        (3_600, 90.0),
        (3_700, 85.0),
        (4_200, 84.9),
        (4_700, 85.0),
        (4_800, 101.0),
    ];
    let prints = tape(&[&BOUGHT, &rest]);
    assert_eq!(own_turn(&prints, 2_400), Some(3_500));
    let ((s1, _), (s2, lots)) = (turned(&prints, false), turned(&prints, true));
    assert_eq!(first_lot(&lots), (3_270, HOW_STOP), "{lots:?}");
    assert_eq!(first_end(&s2), 3_550, "{s2:?}");
    assert_eq!(bought(&s1)[..2], [2_000, 3_400], "{s1:?}");
    assert_eq!(bought(&s2)[..2], [2_000, 3_700], "{s2:?}");
}

#[test]
fn turn_after_an_exit_by_the_macd_and_an_order_given_up_the_side_is_free_as_under_bh_1() {
    // the lot leaves by the signal; the order of the blow at 5 100 never fills and ends with its clock
    let rest: [(i64, f64); 12] = [
        (2_600, 95.6),
        (2_850, 96.6),
        (3_100, 98.0),
        (3_350, 98.2),
        (3_600, 97.9),
        (3_900, 97.9),
        (5_000, 97.9),
        (5_100, 92.9),
        (5_600, 93.0),
        (12_000, 93.0),
        (12_500, 88.0),
        (13_000, 88.1),
    ];
    let prints = tape(&[&BOUGHT, &rest]);
    let ((s1, a), (s2, b)) = (turned(&prints, false), turned(&prints, true));
    assert_eq!(first_lot(&b).1, HOW_MACD, "{b:?}");
    assert_eq!(bought(&s2), [2_000, 5_100, 12_500], "{s2:?}");
    assert_eq!(format!("{s1:?}{a:?}"), format!("{s2:?}{b:?}"));
}

#[test]
fn turn_that_never_comes_holds_the_side_to_the_tape_s_end() {
    let end: [(i64, f64); 4] = [(3_700, 90.0), (3_760, 90.0), (3_900, 85.4), (4_250, 86.0)];
    let prints = tape(&[&BOUGHT, &FALL, &end]);
    assert_eq!(own_turn(&prints, 2_400), None);
    let ((s1, _), (s2, _)) = (turned(&prints, false), turned(&prints, true));
    assert_eq!(bought(&s1), [2_000, 3_900], "{s1:?}");
    assert_eq!(bought(&s2), [2_000], "{s2:?}");
    assert_eq!(first_end(&s2), 4_250, "{s2:?}");
}

#[test]
fn turn_the_other_side_is_not_touched() {
    // a rise of 10 % while the buy side is held
    let rise: [(i64, f64); 1] = [(4_900, 94.0)];
    let prints = tape(&[&BOUGHT, &FALL, &BOUNCE, &rise, &LATE]);
    let turn = own_turn(&prints, 2_400).expect("a turn");
    let ((s1, _), (s2, _)) = (turned(&prints, false), turned(&prints, true));
    assert!(turn > 4_900, "{turn}");
    assert!(sold(&s2).contains(&4_900), "{s2:?}");
    assert_eq!(sold(&s1), sold(&s2), "{s1:?} {s2:?}");
    assert_eq!(first_end(&s2), turn + 50, "{s2:?}");
}

fn with_hold(hold_ms: i64) -> BlowCfg {
    BlowCfg {
        bounce: 0.01,
        bx: 2,
        flight_ms: 4,
        hold_ms,
        wave: Some(BlowCfg::WAVE),
        ..cfg()
    }
}

#[test]
fn a_new_extreme_inside_the_hold_voids_the_bounce() {
    let prints = [
        (0, 100.0),
        (2_000, 94.0),
        // the signal
        (2_100, 95.0),
        (2_120, 93.9),
        // the next bounce, a new hold
        (2_200, 95.0),
        (2_300, 93.8),
    ];
    let run = |hold| orders(&prints, &with_hold(hold), &|_| true, &|_| 5_000);
    let (fills, log) = run(0);
    assert_eq!(
        (fills[0].price, log[0].t_bounce, log[0].t_order),
        (94.0, 2_100, 2_104)
    );
    let (fills, log) = run(50);
    assert_eq!(
        (fills[0].price, log[0].t_bounce, log[0].t_order),
        (93.9, 2_250, 2_254)
    );
    // a print at the very ms of the send is read before it
    let at = [(0, 100.0), (2_000, 94.0), (2_100, 95.0), (2_150, 93.9)];
    let (fills, log) = orders(&at, &with_hold(50), &|_| true, &|_| 5_000);
    assert!(fills.is_empty());
    assert_eq!((log[0].why, log[0].t_order), (Gone::NotSent, 0));
}

#[test]
fn the_life_over_inside_the_hold_is_no_order_and_the_send_reads_no_later_print() {
    let prints = [
        (0, 100.0),
        (2_000, 94.0),
        (2_100, 95.0),
        // after the send at 2 150: the order stays at the extreme it was sent at
        (2_200, 92.0),
    ];
    let (fills, log) = orders(&prints, &with_hold(50), &|_| true, &|_| 5_000);
    assert_eq!((fills[0].price, log[0].t_order), (94.0, 2_154));
    // the wave closes at 2 250, the hold ends at 2 300
    let late = [(0, 100.0), (2_000, 94.0), (2_100, 95.0), (2_400, 94.5)];
    let (fills, log) = orders(&late, &with_hold(200), &|_| true, &|_| 2_250);
    assert!(fills.is_empty());
    assert_eq!((log[0].why, log[0].t_order), (Gone::NotSent, 0));
    // the tape ends inside the hold: the order still leaves
    let (_, log) = orders(&prints[..3], &with_hold(50), &|_| true, &|_| 5_000);
    assert_eq!(log[0].t_order, 2_154);
}

/// The bounce entry, post-only, flight 4 ms, the news of a refusal `nr` ms after the arrival: (price, sent, arrived, refused) of the order.
fn refused(prints: &[(i64, f64)], nr: Option<i64>) -> (f64, i64, i64, u32) {
    let c = BlowCfg {
        news_ms: nr,
        ..with_hold(0)
    };
    let (fills, log) = orders(prints, &c, &|_| true, &|_| 5_000);
    assert_eq!(fills.len(), 1, "{log:?}");
    let o = log[0];
    assert_eq!(fills[0].price, o.price);
    (o.price, o.t_bounce, o.t_order, o.rejected)
}

#[test]
fn a_refused_send_goes_again_at_the_news_and_the_flight() {
    // sent at 2 100 at 94.0; the last print before the arrival 2 104 is 93.95, beyond it: refused; 1 % back from 93.0 is already there
    let prints = [
        (0, 100.0),
        (2_000, 94.0),
        (2_100, 95.0),
        (2_102, 93.0),
        (2_103, 93.95),
        (2_200, 92.5),
    ];
    assert_eq!(refused(&prints, Some(0)), (93.0, 2_104, 2_108, 1));
    assert_eq!(refused(&prints, Some(2)), (93.0, 2_106, 2_110, 1));
    assert_eq!(refused(&prints, Some(4)), (93.0, 2_108, 2_112, 1));
    // the news at `bf` is the form without the key
    assert_eq!(refused(&prints, None), refused(&prints, Some(4)));
}

#[test]
fn a_send_at_the_news_reads_no_later_print_and_may_be_refused_again() {
    let prints = [
        (0, 100.0),
        (2_000, 94.0),
        (2_100, 95.0),
        (2_102, 93.0),
        (2_103, 93.95),
        // after the news at 0, before the news at 2
        (2_105, 92.5),
        (2_106, 93.6),
        (2_200, 91.0),
    ];
    assert_eq!(refused(&prints, Some(0)), (93.0, 2_104, 2_108, 1));
    assert_eq!(refused(&prints, Some(2)), (92.5, 2_106, 2_110, 1));
    // the second send meets a lower print at its own arrival: refused twice, the third one rests
    let twice = [
        (0, 100.0),
        (2_000, 94.0),
        (2_100, 95.0),
        (2_102, 93.0),
        (2_103, 93.95),
        (2_106, 92.0),
        (2_107, 92.2),
        (2_109, 93.1),
        (2_200, 91.0),
    ];
    assert_eq!(refused(&twice, Some(0)), (92.0, 2_109, 2_113, 2));
    assert_eq!(refused(&twice, Some(4)), (92.0, 2_109, 2_113, 1));
}

/// `bm=0.244` on the live form (`bx=2;br=w`, bounce 1 %, flight 4 ms): (sent, price, held by `bn`).
fn marked_send(bn: i64, rest: &[(i64, f64)]) -> (i64, f64) {
    let mut prints = vec![(0, 100.0), (1_995, 97.0), (2_000, 94.0)];
    prints.extend_from_slice(rest);
    let c = BlowCfg {
        bounce: 0.01,
        flight_ms: 4,
        bx: 2,
        whole: true,
        mark: 0.244,
        wait_ms: bn,
        ..cfg()
    };
    let (_, log) = orders(&prints, &c, &|_| true, &|_| i64::MAX);
    (log[0].t_bounce, log[0].price)
}

#[test]
fn bm_a_send_with_a_low_mark_is_held_until_the_way_back_has_stood() {
    // at 2 002 the price of 4 ms earlier is the far one: held; 2 003 alike; at 2 006 the way back of 2 002 stands
    let rest = [(2_002, 95.0), (2_003, 95.0), (2_006, 95.0)];
    assert_eq!(marked_send(0, &rest), (2_006, 94.0));
    // a held order follows the extreme
    let rest = [(2_002, 95.0), (2_004, 93.0), (2_005, 94.0), (2_009, 94.0)];
    assert_eq!(marked_send(0, &rest), (2_009, 93.0));
    // a mark at or above the border is not held: the way back of 2 001 is half of that of the send
    let rest = [(2_001, 94.5), (2_100, 95.0), (2_200, 95.0)];
    assert_eq!(marked_send(0, &rest), (2_100, 94.0));
}

#[test]
fn bm_with_bn_releases_the_held_order_by_the_age_of_the_extreme() {
    let rest = [(2_002, 95.0), (2_003, 95.0), (2_004, 95.0), (2_006, 95.0)];
    assert_eq!(marked_send(4, &rest), (2_004, 94.0));
}

/// `flight_fill`'s bounce entry under `bx`, flight 100 ms, the send arriving at 2 200; `quote` = the arrivals the best quote crosses.
fn flight_quote(bx: u8, quote: &[i64], rest: &[(i64, f64)]) -> (Vec<BlowFill>, Vec<BlowOrder>) {
    let mut prints = vec![(0, 100.0), (2_000, 94.0), (2_100, 94.94)];
    prints.extend_from_slice(rest);
    let cfg = BlowCfg {
        bounce: 0.01,
        bx,
        flight_ms: 100,
        life_ms: 60_000,
        ..cfg()
    };
    let t: Vec<i64> = prints.iter().map(|x| x.0).collect();
    let p: Vec<f64> = prints.iter().map(|x| x.1).collect();
    let mut out = [Vec::new(), Vec::new()];
    let mut log = Vec::new();
    let ctx = BlowCtx {
        armed: &|_| true,
        accept: &|_, _, _| true,
        wave: &|_, _| i64::MAX,
        bars: (0, 250),
        slip: 2.0 * TICK,
        marks: &[],
        crossed: &|at, _, _| quote.contains(&at),
    };
    blow_fills(
        &t,
        &p,
        TICK,
        0,
        t.len(),
        &cfg,
        &ctx,
        &mut [None; 2],
        &mut out,
        &mut log,
    );
    let [buys, _] = out;
    (buys, log)
}

#[test]
fn a_post_only_send_the_print_refused_rests_and_fills_unless_the_quote_crosses() {
    // the last print before the arrival, 93.9, is under the buy's 94.0
    let rest = [(2_150, 93.9), (2_300, 93.8), (2_400, 94.9), (2_600, 93.7)];
    let (fills, orders) = flight_quote(2, &[], &rest);
    assert!(orders.iter().any(|o| o.rejected > 0));
    assert!(fills.iter().all(|f| f.i != 4));
    let (fills, orders) = flight_quote(4, &[], &rest);
    assert_eq!(orders.first().map(|o| o.rejected), Some(0));
    assert_eq!(fills.first().map(|f| (f.i, f.price)), Some((4, 94.0)));
    // the quote crosses at the arrival: refused, and sent again at the extreme of then
    let (fills, orders) = flight_quote(4, &[2_200], &rest);
    assert_eq!(orders.first().map(|o| o.rejected), Some(1));
    assert_eq!(fills.first().map(|f| f.price), Some(93.8));
}

/// H-653: the stop's move at the fill takes the extreme of every print up to the fill's ms, that ms included, and never a later one.
#[test]
fn move_at_fill_reads_to_the_fills_ms() {
    let t = [1_000, 2_000, 2_005, 2_009, 2_009, 2_010];
    let p = [100.0, 94.0, 96.0, 97.0, 92.0, 90.0];
    let o = (2_000, 1.0, 100.0, 94.0);
    assert!((move_at_fill(&t, &p, o, 2) - 0.06).abs() < 1e-12);
    assert!((move_at_fill(&t, &p, o, 3) - 0.08).abs() < 1e-12);
}
