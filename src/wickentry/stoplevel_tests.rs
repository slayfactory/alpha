//! TK-1125: the stop's level is a product, a print exactly on it triggers; `sl` delays the stop's order alone.

use super::grid::second_arrays;
use super::macd::{macd_exit, macd_exit_from, ExitCtx, ExitKind, MacdCfg, MacdMode, PosIn, RULE_P};
use super::run::{base_name, parse_base};
use super::walk::{
    stop_hit, walk_centre_stop_fill, walk_centre_stop_secs_fill, Exit, SecIdx, TakerFill, HOW_STOP,
};

const W0: i64 = 1_790_000_000_000;
const LAT: i64 = 4;

#[test]
fn a_print_on_the_level_triggers_and_one_tick_short_does_not() {
    // PARTIUSDT 29.10.2026 18:45:48: a long at 0.06, the stop 1 % below; the product is under the print by the last bit
    let long = 0.06 * (1.0 - 0.01);
    assert!(long < 0.0594);
    assert!(stop_hit(1.0, long, 0.0594));
    assert!(!stop_hit(1.0, long, 0.05941));
    // a short whose product is over the print by the last bit
    let short = 0.07 * (1.0 + 0.01);
    assert!(short > 0.0707);
    assert!(stop_hit(-1.0, short, 0.0707));
    assert!(!stop_hit(-1.0, short, 0.07069));
    // one tick is 1e-6 of the price (the finest grid of the coins): still far above the tolerance
    assert!(!stop_hit(1.0, 100_000.0, 100_000.1));
    assert!(!stop_hit(-1.0, 100_000.0, 99_999.9));
}

/// Both walks (print by print and second by second) of a position filled at print 0, its target far away.
fn walks(
    prints: &[(i64, f64)],
    entry: f64,
    sd: f64,
    tick: f64,
    stop: f64,
    tf: TakerFill,
) -> [Exit; 2] {
    let t: Vec<i64> = prints.iter().map(|x| W0 + x.0).collect();
    let p: Vec<f64> = prints.iter().map(|x| x.1).collect();
    let ns = usize::try_from((t[t.len() - 1] - W0) / 1000 + 3).unwrap_or(0);
    let tgt = entry * (1.0 + sd * 0.5);
    let gc = vec![tgt; ns];
    let sa = second_arrays(&t, &p, W0, LAT, ns);
    let sec = SecIdx {
        send: &sa.send,
        smin: &sa.smin,
        smax: &sa.smax,
    };
    let a = walk_centre_stop_fill(
        &t,
        &p,
        0,
        entry,
        sd,
        tick,
        LAT,
        &gc,
        W0,
        entry,
        tgt,
        stop,
        i64::MIN,
        tf,
    );
    let b = walk_centre_stop_secs_fill(
        &t,
        &p,
        0,
        entry,
        sd,
        tick,
        LAT,
        &gc,
        W0,
        entry,
        tgt,
        stop,
        i64::MIN,
        tf,
        sec,
    );
    [a.expect("walked"), b.expect("walked")]
}

#[test]
fn the_walk_stops_on_the_exact_level() {
    for (sd, entry, short_of, level) in
        [(1.0, 0.06, 0.05941, 0.0594), (-1.0, 0.07, 0.07069, 0.0707)]
    {
        // the level's print sits in a second of its own: the second-skipping walk must not cross it
        let prints = [
            (100, entry),
            (200, short_of),
            (1_500, short_of),
            (2_500, level),
            (3_500, entry),
        ];
        let stop = entry * (1.0 - sd * 0.01);
        for x in walks(&prints, entry, sd, 0.00001, stop, TakerFill::NONE) {
            assert_eq!((x.kx, x.how), (3, HOW_STOP), "{sd}");
        }
    }
}

#[test]
fn a_delayed_stop_order_fills_at_the_later_print() {
    let prints = [(100, 100.0), (1_000, 99.0), (1_100, 98.9), (1_250, 98.5)];
    let ml = TakerFill::new(100, 0, 0.01);
    for x in walks(&prints, 100.0, 1.0, 0.01, 99.0, ml.delayed(0)) {
        assert_eq!((x.kt, x.kx), (1, 2));
    }
    for x in walks(&prints, 100.0, 1.0, 0.01, 99.0, ml.delayed(150)) {
        assert_eq!((x.kt, x.kx), (1, 3));
    }
}

/// Flat at 100, the fill at 1 000 ms, two rising bars that arm rule P, a fall at 1 950 ms (through the stop 99, and the close of the bar ending at 2 000 ms that breaks).
const RACE: [(i64, f64); 12] = [
    (100, 100.0),
    (350, 100.0),
    (600, 100.0),
    (850, 100.0),
    (1_000, 100.0),
    (1_300, 100.2),
    (1_550, 100.9),
    (1_950, 98.9),
    (2_060, 98.7),
    (2_110, 98.6),
    (2_200, 98.5),
    (2_600, 98.5),
];

fn signal_exit(sl: i64, early: Option<usize>) -> (usize, u8) {
    let t: Vec<i64> = RACE.iter().map(|x| W0 + x.0).collect();
    let p: Vec<f64> = RACE.iter().map(|x| x.1).collect();
    let pos = PosIn {
        t: &t,
        p: &p,
        ie: 4,
        entry_p: 100.0,
        sd: 1.0,
        lat: LAT,
        tick: 0.01,
        stop: 99.0,
        arm_t: i64::MIN,
        bm: None,
    };
    let cfg = MacdCfg {
        mode: MacdMode::Only,
        kind: ExitKind::Macd,
        rule: RULE_P,
        fast: 2,
        slow: 4,
        sig: 2,
        lat_ms: 100,
        stop_lat_ms: sl,
        ..MacdCfg::OFF
    };
    let walked = Some(Exit {
        standing: None,
        kx: t.len() - 1,
        kt: t.len() - 1,
        xp: 98.5,
        how: 3,
        net: 0.0,
        mfe: 0.0,
        mae: 0.0,
    });
    let out = match early {
        Some(k) => macd_exit_from(&pos, &cfg, walked, None, &ExitCtx::default(), Some(k)),
        None => macd_exit(&pos, &cfg, walked),
    };
    let x = out.expect("walked").0;
    (x.kx, x.how)
}

#[test]
fn a_signal_that_fills_inside_the_stops_wait_wins() {
    // the stop sent at 1 950 ms fills at 2 060; the break's order fills at 2 110
    assert_eq!(signal_exit(0, None), (8, HOW_STOP));
    let (kx, how) = signal_exit(150, None);
    assert_eq!(kx, 9);
    assert_ne!(how, HOW_STOP);
    // the same race for a stop already triggered before the exit order's arrival
    assert_eq!(signal_exit(0, Some(7)), (8, HOW_STOP));
    assert_eq!(signal_exit(150, Some(7)).0, 9);
}

#[test]
fn the_stop_delay_key_parses_prints_back_and_is_refused_where_nothing_would_read_it() {
    let plain = "r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10";
    let stop = "ihs=1.5;sr=a;mx=1;mr=P;ml=100";
    let b = parse_base(&format!("{plain};{stop};sl=150")).unwrap();
    assert_eq!(b.extras().macd.stop_lat_ms, 150);
    assert!(base_name(&b).contains(";sl=150"));
    assert_eq!(
        parse_base(&format!("{plain};{stop};sl=0")).unwrap(),
        parse_base(&format!("{plain};{stop}")).unwrap()
    );
    assert!(parse_base(&format!("{plain};mx=1;mr=P;rs=0.25;rx=b;rq=1;sl=150")).is_ok());
    for bad in [
        format!("{plain};{stop};sl=-1"),
        format!("{plain};{stop};sl=10001"),
        format!("{plain};mx=1;mr=P;sl=150"),
        format!("{plain};mx=1;mr=P;rs=0.25;rx=m;sl=150"),
    ] {
        assert!(parse_base(&bad).is_err(), "{bad} must not parse");
    }
}
