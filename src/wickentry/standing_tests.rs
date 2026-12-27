//! TK-1125 `sb=1`: the price stands beyond the stop when the stop is armed (the shape of the A2ZUSDT short of 24 March 2026:
//! a print beyond the stop in the fill's own ms, the next print 1.37 s later and further away).

use super::macd::{macd_exit, MacdCfg, MacdMode, PosIn};
use super::walk::{walk_centre_stop_fill, Exit, TakerFill, HOW_STOP};

const TICK: f64 = 0.000_000_1;
const LAT: i64 = 4;
const EP: f64 = 0.001_263_5;
const STOP: f64 = 0.001_264_087;
const STANDS: f64 = 0.001_264_4;
const LATER: f64 = 0.001_276_5;

/// A short filled at 1 000 ms; `tail` follows the fill's two prints.
fn walk(t: &[i64], p: &[f64], tf: TakerFill) -> Exit {
    // a target far below: nothing but the stop or the end of the tape ends the walk
    let gc = vec![0.001; 8];
    walk_centre_stop_fill(
        t,
        p,
        0,
        EP,
        -1.0,
        TICK,
        LAT,
        &gc,
        0,
        0.001,
        0.001,
        STOP,
        i64::MIN,
        tf,
    )
    .unwrap()
}

fn on() -> TakerFill {
    TakerFill::NONE.standing(true)
}

#[test]
fn the_next_print_fires_the_stop_with_the_key_off() {
    let t = [1_000, 1_000, 2_370];
    let p = [EP, STANDS, LATER];
    let x = walk(&t, &p, TakerFill::NONE);
    assert_eq!((x.kt, x.kx, x.how), (2, 2, HOW_STOP));
    assert_eq!(x.xp, LATER);
}

#[test]
fn the_standing_price_fires_the_stop_at_once_with_the_key_on() {
    let t = [1_000, 1_000, 2_370];
    let p = [EP, STANDS, LATER];
    let x = walk(&t, &p, on());
    assert_eq!((x.kt, x.kx, x.how), (1, 1, HOW_STOP));
    assert_eq!(x.xp, STANDS);
}

#[test]
fn a_price_that_comes_back_still_stopped_the_lot() {
    let t = [1_000, 1_000, 2_370, 9_000];
    let p = [EP, STANDS, EP, EP];
    assert_eq!(walk(&t, &p, TakerFill::NONE).how, 3);
    let x = walk(&t, &p, on());
    assert_eq!((x.kx, x.how, x.xp), (1, HOW_STOP, STANDS));
}

#[test]
fn the_order_takes_what_stands_when_it_arrives() {
    // armed at 1 004, the order flies 4 ms: the print of 1 007 stands at its arrival, the one of 1 009 is too late
    let t = [1_000, 1_000, 1_007, 1_009];
    let p = [EP, STANDS, EP, LATER];
    let x = walk(
        &t,
        &p,
        TakerFill {
            delay_ms: 4,
            ..on()
        },
    );
    assert_eq!((x.kt, x.kx, x.xp), (1, 2, EP));
}

#[test]
fn a_price_inside_the_stop_at_the_arming_is_the_stored_walk() {
    let t = [1_000, 1_000, 1_002, 2_370];
    let p = [EP, STANDS, EP, LATER];
    let a = walk(&t, &p, TakerFill::NONE);
    let b = walk(&t, &p, on());
    assert_eq!((a.kt, a.kx, a.how, a.xp), (b.kt, b.kx, b.how, b.xp));
}

#[test]
fn the_signal_race_fires_it_too() {
    let t = [1_000, 1_000, 2_370];
    let p = [EP, STANDS, LATER];
    let walked = Some(walk(&t, &p, TakerFill::NONE));
    let pos = PosIn {
        t: &t,
        p: &p,
        ie: 0,
        entry_p: EP,
        sd: -1.0,
        lat: LAT,
        tick: TICK,
        stop: STOP,
        arm_t: i64::MIN,
        bm: None,
    };
    let cfg = MacdCfg {
        mode: MacdMode::Only,
        ..MacdCfg::OFF
    };
    let exit = |standing| {
        let cfg = MacdCfg {
            stop_standing: standing,
            ..cfg
        };
        let x = macd_exit(&pos, &cfg, walked).unwrap().0;
        (x.kx, x.how, x.xp)
    };
    assert_eq!(exit(false), (2, HOW_STOP, LATER));
    assert_eq!(exit(true), (1, HOW_STOP, STANDS));
}
