//! TK-1125 `sb=1`: the price stands beyond the stop when the stop is armed (the shape of the A2ZUSDT short of 24 March 2026:
//! a print beyond the stop in the fill's own ms, the next print 1.37 s later and further away). The lot is gone when the
//! order arrives, and everything that reads the time of the exit reads that.

use super::engine::{push_exit, LotPart};
use super::macd::{macd_exit, ExitKind, MacdCfg, MacdMode, PosIn, Shape};
use super::macd_ref;
use super::walk::{walk_centre_stop_fill_bm, Exit, Standing, TakerFill, HOW_STOP};

const TICK: f64 = 0.000_000_1;
const LAT: i64 = 4;
const EP: f64 = 0.001_263_5;
const STOP: f64 = 0.001_264_087;
const STANDS: f64 = 0.001_264_4;
const LATER: f64 = 0.001_276_5;

/// A short filled at 1 000 ms; the stop is armed at 1 004.
fn walk_of(t: &[i64], p: &[f64], tf: TakerFill, bm: Option<&[bool]>) -> Exit {
    // a target far below: nothing but the stop or the end of the tape ends the walk
    let gc = vec![0.001; 8];
    walk_centre_stop_fill_bm(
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
        bm,
        None,
    )
    .unwrap()
}

fn walk(t: &[i64], p: &[f64], tf: TakerFill) -> Exit {
    walk_of(t, p, tf, None)
}

/// `sb=1` with the order 4 ms on its way, so that it arrives at 1 008.
fn on() -> TakerFill {
    TakerFill {
        delay_ms: 4,
        ..TakerFill::NONE.standing(true)
    }
}

const ARRIVES: Standing = Standing {
    sent: 1_004,
    arrives: 1_008,
};

#[test]
fn the_next_print_fires_the_stop_with_the_key_off() {
    let t = [1_000, 1_000, 2_370];
    let p = [EP, STANDS, LATER];
    let x = walk(&t, &p, TakerFill::NONE);
    assert_eq!((x.kt, x.kx, x.how, x.standing), (2, 2, HOW_STOP, None));
    assert_eq!(
        (x.xp, x.when(&t), x.sent(&t)),
        (LATER, Some(2_370), Some(2_370))
    );
}

#[test]
fn the_standing_price_is_sold_when_the_order_arrives() {
    let t = [1_000, 1_000, 2_370];
    let p = [EP, STANDS, LATER];
    let x = walk(&t, &p, on());
    assert_eq!((x.kt, x.kx, x.how, x.xp), (1, 1, HOW_STOP, STANDS));
    assert_eq!(x.standing, Some(ARRIVES));
    assert_eq!((x.when(&t), x.sent(&t)), (Some(1_008), Some(1_004)));
}

#[test]
fn a_price_that_comes_back_still_stopped_the_lot() {
    let t = [1_000, 1_000, 2_370, 9_000];
    let p = [EP, STANDS, EP, EP];
    assert_eq!(walk(&t, &p, TakerFill::NONE).how, 3);
    let x = walk(&t, &p, on());
    assert_eq!(
        (x.kx, x.how, x.xp, x.when(&t)),
        (1, HOW_STOP, STANDS, Some(1_008))
    );
}

#[test]
fn the_order_takes_what_stands_when_it_arrives() {
    // the print of 1 007 stands at the arrival, the one of 1 009 is after it: what looks past `kx` looks from 1 009
    let t = [1_000, 1_000, 1_007, 1_009];
    let p = [EP, STANDS, EP, LATER];
    let x = walk(&t, &p, on());
    assert_eq!((x.kt, x.kx, x.xp, x.when(&t)), (1, 2, EP, Some(1_008)));
}

#[test]
fn the_sale_is_at_our_own_side_and_kx_is_still_the_arrival() {
    // a short buys from the ask (`bm` false): the print of 1 006 is a seller's, the price is the one of 1 000
    let t = [1_000, 1_000, 1_006, 1_009];
    let p = [EP, STANDS, EP, LATER];
    let x = walk_of(&t, &p, on(), Some(&[false, false, true, false]));
    assert_eq!((x.kx, x.xp, x.when(&t)), (2, STANDS, Some(1_008)));
}

#[test]
fn with_no_print_of_our_side_the_first_later_one_fills() {
    let t = [1_000, 1_000, 2_370];
    let p = [EP, STANDS, LATER];
    let x = walk_of(&t, &p, on(), Some(&[true, true, false]));
    assert_eq!((x.kx, x.xp, x.when(&t)), (2, LATER, Some(2_370)));
}

#[test]
fn a_price_inside_the_stop_at_the_arming_is_the_stored_walk() {
    let t = [1_000, 1_000, 1_002, 2_370];
    let p = [EP, STANDS, EP, LATER];
    let a = walk(&t, &p, TakerFill::NONE.delayed(4));
    let b = walk(&t, &p, on());
    assert_eq!(
        (a.kt, a.kx, a.how, a.xp, a.standing),
        (b.kt, b.kx, b.how, b.xp, b.standing)
    );
}

#[test]
fn the_part_of_the_lot_is_gone_at_the_arrival() {
    // the ledger (the freed deposit) reads the parts' times
    let t = [1_000, 1_000, 2_370];
    let p = [EP, STANDS, LATER];
    let mut parts: Vec<LotPart> = Vec::new();
    push_exit(
        &mut parts,
        &t,
        (0, 0, false),
        1.0,
        &walk(&t, &p, on()),
        &Shape::NONE,
    );
    assert_eq!(parts.len(), 1);
    assert_eq!(parts.first().map(|x| x.t_out), Some(1_008));
}

/// (kx, how, price, when, seconds held)
type Out = (usize, u8, f64, Option<i64>, f64);

/// The signal race of the two copies, the engine's and the reference: the fixed target as the signal, `sb` as given.
fn race(t: &[i64], p: &[f64], standing: bool, tgt_pct: f64) -> [Out; 2] {
    let walked = Some(walk(t, p, TakerFill::NONE));
    let pos = PosIn {
        t,
        p,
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
        kind: ExitKind::Target,
        tgt_pct,
        lat_ms: 4,
        stop_standing: standing,
        ..MacdCfg::OFF
    };
    [
        macd_exit(&pos, &cfg, walked).unwrap(),
        macd_ref::macd_exit(&pos, &cfg, walked).unwrap(),
    ]
    .map(|(x, sh)| (x.kx, x.how, x.xp, x.when(t), sh.hold_s))
}

#[test]
fn the_signal_race_and_the_reference_read_the_arrival() {
    // the signal race's stop is a taker with the order's 4 ms: key off it needs a print from 2 374 to fill at
    let t = [1_000, 1_000, 2_370, 2_374];
    let p = [EP, STANDS, LATER, LATER];
    for x in race(&t, &p, false, 50.0) {
        assert_eq!((x.0, x.1, x.2, x.3), (3, HOW_STOP, LATER, Some(2_374)));
    }
    for x in race(&t, &p, true, 50.0) {
        assert_eq!((x.0, x.1, x.2, x.3), (1, HOW_STOP, STANDS, Some(1_008)));
        assert!((x.4 - 0.008).abs() < 1e-12, "held {} s", x.4);
    }
}

#[test]
fn a_target_filled_before_the_arrival_beats_the_standing_stop() {
    // the target 1 % below the entry: a print through it at 1 006 fills before the stop's order arrives at 1 008
    let low = 0.001_24;
    let t = [1_000, 1_000, 1_006, 2_370];
    let p = [EP, STANDS, low, LATER];
    for x in race(&t, &p, true, 1.0) {
        assert_eq!((x.0, x.3), (2, Some(1_006)));
        assert_ne!(x.1, HOW_STOP);
    }
    // at 1 008 the order has arrived: the stop wins
    let t = [1_000, 1_000, 1_008, 2_370];
    for x in race(&t, &p, true, 1.0) {
        assert_eq!((x.1, x.3), (HOW_STOP, Some(1_008)));
    }
}
