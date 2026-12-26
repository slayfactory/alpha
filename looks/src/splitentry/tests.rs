use super::sim::{self, Got, Print, Send, Stops, FEE};

fn send(sd: f64) -> Send {
    // the stop 3 % from the extreme, the step 0.01
    Send {
        sd,
        ts: 1_000,
        e: 100.0,
        d: 0.03,
        step: 0.01,
        flight: 4,
    }
}

fn print(t: i64, p: f64, bm: bool) -> Print {
    Print { t, p, p8: 0, bm }
}

fn ladder(s: &Send, stops: Stops, n: u8, live_total: bool) -> Vec<sim::Part> {
    let (mut parts, _, _) = sim::places(s, n);
    sim::size(s, stops, &mut parts, live_total);
    parts
}

#[test]
fn places_stand_thirds_of_the_stop_beyond_the_extreme_on_the_step() {
    let (parts, merged, beyond) = sim::places(&send(1.0), 3);
    let got: Vec<f64> = parts.iter().map(|p| p.price).collect();
    assert!(!merged && beyond == 0);
    for (a, b) in got.iter().zip([100.0, 99.0, 98.0]) {
        assert!((a - b).abs() < 1e-9, "{got:?}");
    }
    let (short, _, _) = sim::places(&send(-1.0), 3);
    assert!(short.iter().any(|p| (p.price - 102.0).abs() < 1e-9));
}

#[test]
fn a_coarse_step_puts_two_parts_on_one_place_and_drops_one_at_the_stop() {
    let s = Send {
        step: 2.0,
        ..send(1.0)
    };
    // 0, 0.6, 1.2, 1.8, 2.4 beyond: to the step 0, 0, 2, 2, 2; the stop is at 97
    let (parts, merged, beyond) = sim::places(&s, 5);
    assert!(merged && beyond == 0);
    assert_eq!(parts.iter().map(|p| p.n).collect::<Vec<_>>(), vec![2, 3]);
    let s = Send {
        step: 4.0,
        ..send(1.0)
    };
    let (parts, _, beyond) = sim::places(&s, 5);
    assert!(beyond > 0 && parts.iter().all(|p| p.price > 97.0));
}

#[test]
fn a_full_ladder_stopped_at_the_stop_price_costs_five_dollars() {
    let s = send(1.0);
    for stops in [Stops::Common, Stops::Own] {
        let parts = ladder(&s, stops, 3, false);
        let loss: f64 = parts
            .iter()
            .map(|p| {
                let stop = match stops {
                    Stops::Common => s.stop(),
                    Stops::Own => p.price * (1.0 - s.d),
                };
                p.usd * ((p.price - stop) / p.price + FEE)
            })
            .sum();
        assert!((loss - 5.0).abs() < 1e-9);
    }
    let total: f64 = ladder(&s, Stops::Common, 3, true)
        .iter()
        .map(|p| p.usd)
        .sum();
    assert!((total - s.live_usd()).abs() < 1e-9);
}

#[test]
fn one_part_is_live_and_a_price_that_turns_fills_only_the_first() {
    let s = send(1.0);
    let x = [
        print(900, 101.0, false),
        print(1_010, 99.9, true),
        print(1_020, 100.5, false),
        print(11_100, 101.0, true),
    ];
    let one = ladder(&s, Stops::Common, 1, false);
    let got = sim::play(&x, &s, Stops::Common, &one);
    let r = got.res().expect("filled");
    let want = s.live_usd() * (1.0 / 100.0 - FEE);
    assert!((r.pnl - want).abs() < 1e-9 && r.stop_ms.is_none());
    let got = sim::play(&x, &s, Stops::Common, &ladder(&s, Stops::Common, 3, false));
    let r = got.res().expect("filled");
    assert_eq!((r.parts, r.all), (1, false));
}

#[test]
fn a_gap_through_the_ladder_fills_all_and_the_common_stop_closes_all_at_the_worst() {
    let s = send(1.0);
    let x = [
        print(900, 101.0, false),
        print(1_010, 96.0, true),
        print(1_030, 95.0, true),
        print(1_030, 95.5, true),
    ];
    let parts = ladder(&s, Stops::Common, 3, false);
    let got = sim::play(&x, &s, Stops::Common, &parts);
    let r = got.res().expect("filled");
    assert!(r.all && r.parts == 3 && r.stop_ms == Some(0));
    let want: f64 = parts
        .iter()
        .map(|p| p.usd * (95.0 / p.price - 1.0 - FEE))
        .sum();
    assert!((r.pnl - want).abs() < 1e-9 && r.pnl < -5.0);
}

#[test]
fn a_part_already_passed_at_the_arrival_is_refused() {
    let s = send(1.0);
    // at the arrival the price stands at 99.5: the tip is refused, the two deeper parts rest
    let x = [
        print(1_002, 99.5, true),
        print(1_010, 97.9, true),
        print(20_000, 98.0, true),
    ];
    let parts = ladder(&s, Stops::Common, 3, false);
    let got = sim::play(&x, &s, Stops::Common, &parts);
    assert_eq!(got.res().map(|r| r.parts), Some(2));
    let one = ladder(&s, Stops::Common, 1, false);
    assert!(matches!(
        sim::play(&x, &s, Stops::Common, &one),
        Got::NoFill
    ));
}

#[test]
fn the_mark_is_the_return_four_ms_before_over_the_return_of_the_send() {
    let p = |t, p8| Print {
        t,
        p: 0.0,
        p8,
        bm: false,
    };
    // a rise: our limit at the top 110, the price before the stick 100
    let x = [p(0, 100), p(10, 110), p(96, 109), p(100, 106)];
    let got = super::mark(&x, 1, 0, 100, 110, 100).expect("a mark");
    assert!((got - 0.25).abs() < 1e-12, "{got}");
    assert!(super::mark(&x, 1, 0, 100, 106, 100).is_none());
}

#[test]
fn a_held_send_goes_to_the_further_extreme_once_its_return_has_stood() {
    let p = |t, p8: i64| Print {
        t,
        p: super::f64_from_i64(p8) / 1e8,
        p8,
        bm: false,
    };
    // a rise: our sale at 110, sent at 100 ms with the return made inside the last 4 ms; the price goes on to 120 and stays 3 % back
    let x = [p(0, 100), p(50, 110), p(100, 107), p(102, 120), p(130, 116)];
    let h = super::wait::hold(&x, 1, 0, 100, 110, false);
    let (at, price) = h.sent.expect("sent");
    assert_eq!(price, 120);
    assert_eq!(at, 134, "the return of 4 ms earlier stands from 134");
    let (first, _) = h.first.expect("first");
    assert_eq!(first, 34);
    // at a print only: the return stands from 134, the first print from then on is at 140
    let x = [
        p(0, 100),
        p(50, 110),
        p(100, 107),
        p(102, 120),
        p(130, 116),
        p(140, 116),
    ];
    let h = super::wait::hold(&x, 1, 0, 100, 110, true);
    assert_eq!(h.sent.map(|(at, _)| at), Some(140));
}
