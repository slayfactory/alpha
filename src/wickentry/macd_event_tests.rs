//! TK-1125, the event bars (`ck` / `cs`, `macd_events.rs`): hand-made tapes with the bars written out, the calibration hour, the closing print as the last one read, and the exit end to end.

use std::sync::Arc;

use super::macd::{
    macd_exit_memo, MacdCfg, MacdMemo, MacdMode, MacdState, PosIn, Shape, HOW_MACD, KIND_COLD,
    RULE_P,
};
use super::macd_events::{
    bar_closes, bar_size, loss_ms, Clock, EvCfg, EvState, EventHist, EventMemo,
};
use super::walk::Exit;

fn hist(t: &[i64], p: &[f64], v: &[f64], bm: &[bool]) -> EventHist {
    EventHist {
        t: t.to_vec(),
        p: p.to_vec(),
        v: v.to_vec(),
        bm: bm.to_vec(),
        ..EventHist::default()
    }
}

/// Seven prints: two pairs in one millisecond and a silence of 5 s after the fourth.
fn tape() -> EventHist {
    hist(
        &[0, 10, 10, 20, 5_000, 5_000, 9_000],
        &[100.0, 100.5, 101.0, 100.0, 100.0, 99.0, 99.2],
        &[10.0, 20.0, 30.0, 5.0, 40.0, 10.0, 1.0],
        &[false, false, true, false, true, true, false],
    )
}

fn closes(h: &EventHist, clock: Clock, size: f64) -> Vec<u32> {
    bar_closes(h, 0, h.t.len(), clock, size)
}

#[test]
fn every_clock_closes_its_bars_on_the_print_that_reaches_the_size() {
    let h = tape();
    // trades: every 2nd, then every 3rd print; the seventh stays open
    assert_eq!(closes(&h, Clock::Trades, 2.0), [1, 3, 5]);
    assert_eq!(closes(&h, Clock::Trades, 3.0), [2, 5]);
    // $: 10+20 | 30 | 5+40 | 10+1 open
    assert_eq!(closes(&h, Clock::Dollars, 30.0), [1, 2, 4]);
    // signed $ since the open: +10 +30 -30 +5 -40 = -35 | -10 +1 open
    assert_eq!(closes(&h, Clock::Flow, 35.0), [4]);
    // 0.5 % from the bar's first price: 100 -> 100.5 | 101 -> 100 | 100 -> 99 | 99.2 open
    assert_eq!(closes(&h, Clock::Price, 0.005), [1, 3, 5]);
}

#[test]
fn one_millisecond_in_tape_order_and_a_silence_closes_nothing() {
    let h = tape();
    // every print a bar: the two of one millisecond are two bars, both ending then
    assert_eq!(closes(&h, Clock::Trades, 1.0), [0, 1, 2, 3, 4, 5, 6]);
    // a bar of five stays open over the 5 s of silence and closes at the first print after it
    assert_eq!(closes(&h, Clock::Trades, 5.0), [4]);
}

#[test]
fn no_print_after_the_closing_one_is_read() {
    let h = tape();
    for (clock, size) in [
        (Clock::Trades, 2.0),
        (Clock::Dollars, 30.0),
        (Clock::Flow, 35.0),
        (Clock::Price, 0.005),
    ] {
        let full = closes(&h, clock, size);
        for &j in &full {
            let cut = usize::try_from(j).unwrap() + 1;
            let prefix = bar_closes(&h, 0, cut, clock, size);
            assert_eq!(prefix.last(), Some(&j), "{clock:?}");
            assert!(full.starts_with(&prefix), "{clock:?}");
        }
    }
}

#[test]
fn the_calibration_hour_stops_one_minute_before_the_anchor() {
    let anchor = 10_000_000i64;
    let h = hist(
        &[
            anchor - 3_660_001,
            anchor - 3_660_000,
            anchor - 60_001,
            anchor - 60_000,
        ],
        &[1.0; 4],
        &[999.0, 100.0, 300.0, 999.0],
        &[false, false, true, false],
    );
    let size = |clock, size| bar_size(&h, anchor, EvCfg { clock, size });
    // 14 400 quarter seconds in the hour: k = 14 400 is the hour's total
    assert_eq!(size(Clock::Trades, 14_400.0), Some(2.0));
    assert_eq!(size(Clock::Dollars, 14_400.0), Some(400.0));
    assert_eq!(size(Clock::Flow, 14_400.0), Some(400.0));
    assert_eq!(size(Clock::Price, 0.5), Some(0.005));
    let empty = EvCfg {
        clock: Clock::Dollars,
        size: 1.0,
    };
    assert_eq!(bar_size(&h, anchor + 10_000_000, empty), None);
}

#[test]
fn the_keys_come_in_pairs_and_the_forms_they_do_not_cover_are_refused() {
    let mut ev = EvCfg::OFF;
    assert!(!ev.set("mw", "250").unwrap());
    assert!(ev.check().is_ok());
    assert!(ev.set("ck", "t").unwrap());
    assert!(ev.check().is_err());
    assert!(ev.set("cs", "25").unwrap());
    assert!(ev.check().is_ok());
    assert!(ev.set("ck", "x").is_err());
    assert!(ev.set("cs", "0").is_err());

    let ok = MacdCfg {
        mode: MacdMode::Only,
        rule: RULE_P,
        ev,
        ..MacdCfg::OFF
    };
    assert!(ok.check_events().is_ok());
    for bad in [
        MacdCfg { off_ms: 125, ..ok },
        MacdCfg { bar_ms: 100, ..ok },
        MacdCfg {
            mode: MacdMode::OrTake,
            ..ok
        },
        MacdCfg {
            intrabar: true,
            ..ok
        },
        MacdCfg { count: 2, ..ok },
        MacdCfg { flow: true, ..ok },
    ] {
        assert!(bad.check_events().is_err(), "{bad:?}");
    }
    // without the keys nothing is refused here
    let time = MacdCfg {
        off_ms: 125,
        ..MacdCfg::OFF
    };
    assert!(time.check_events().is_ok());
}

#[test]
fn the_time_in_a_loss_is_the_time_the_last_print_stands_against_the_lot() {
    let t = [0, 1_000, 1_000, 3_000, 4_000, 9_000];
    let p = [100.0, 99.0, 101.0, 99.5, 100.0, 90.0];
    // long at 100 from the print 0, out at 5 000: 99 stands 0 ms, 99.5 stands 1 000
    assert_eq!(loss_ms(&t, &p, 0, 1.0, 100.0, 0, 5_000), 1_000);
    // short: against it is 101, 1 000 .. 3 000
    assert_eq!(loss_ms(&t, &p, 0, -1.0, 100.0, 0, 5_000), 2_000);
    // the last print holds until the exit
    assert_eq!(loss_ms(&t, &p, 5, 1.0, 100.0, 9_000, 9_500), 500);
}

#[test]
fn a_netted_lot_keeps_its_event_bars_and_a_cold_one_stays_cold() {
    let ev = EvState {
        set: true,
        warm: 3,
        bars5: 4,
        calm: 5,
    };
    let cold = Shape {
        kind: KIND_COLD,
        ev,
        stop_sent: 7,
        ..Shape::NONE
    };
    let n = cold.netted();
    assert_eq!(
        (n.kind, n.ev, n.stop_sent, n.loss_ms),
        (KIND_COLD, ev, 0, -1)
    );
    assert_eq!(Shape { kind: 30, ..cold }.netted().kind, Shape::NONE.kind);
}

/// 5 000 prints a second apart on a wave; with a size below one print every print is a bar, so the histogram is the plain MACD over the prints.
fn wave() -> EventHist {
    let n = 5_000u32;
    let t: Vec<i64> = (0..n).map(|i| i64::from(i) * 1_000).collect();
    let p: Vec<f64> = (0..n)
        .map(|i| 100.0 + (f64::from(i) / 9.0).sin() + (f64::from(i) / 57.0).sin())
        .collect();
    let v = vec![1.0; p.len()];
    let bm = vec![false; p.len()];
    hist(&t, &p, &v, &bm)
}

fn event_cfg() -> MacdCfg {
    MacdCfg {
        mode: MacdMode::Only,
        rule: RULE_P,
        fast: 2,
        slow: 5,
        sig: 3,
        ev: EvCfg {
            clock: Clock::Trades,
            size: 1e-6,
        },
        ..MacdCfg::OFF
    }
}

fn run(h: &EventHist, ie: usize, sd: f64) -> (Exit, Shape) {
    run_with(h, ie, sd, event_cfg())
}

fn run_with(h: &EventHist, ie: usize, sd: f64, cfg: MacdCfg) -> (Exit, Shape) {
    let mut memo = MacdMemo::default();
    memo.set_events(EventMemo::new(Arc::new(h.clone()), 0));
    let pos = PosIn {
        t: &h.t,
        p: &h.p,
        ie,
        entry_p: h.p[ie],
        sd,
        lat: 100,
        tick: 0.001,
        stop: 0.0,
        arm_t: i64::MIN,
        bm: None,
    };
    let base = Exit {
        standing: None,
        kx: h.t.len() - 1,
        kt: h.t.len() - 1,
        xp: h.p[h.p.len() - 1],
        how: 3,
        net: 0.0,
        mfe: 0.0,
        mae: 0.0,
    };
    macd_exit_memo(&pos, &cfg, Some(base), Some(&mut memo)).unwrap()
}

#[test]
fn rule_p_on_event_bars_leaves_at_the_print_after_the_closing_one() {
    let h = wave();
    let ie = 4_000;
    for sd in [-1.0, 1.0] {
        // rule P by hand over the prints: armed at a cross into favour from the fill's bar on, fired by the first lower bar after it
        let mut st = MacdState::new(2, 5, 3);
        let hs: Vec<f64> = h.p.iter().map(|&x| st.push(x)).collect();
        let mut armed = false;
        let mut fired = None;
        for gb in ie..hs.len() {
            let (u, up) = (sd * hs[gb], sd * hs[gb - 1]);
            armed |= u > 0.0 && up <= 0.0;
            if gb > ie && armed && up > 0.0 && u < up {
                fired = Some(gb);
                break;
            }
        }
        let gb = fired.unwrap();
        let (x, sh) = run(&h, ie, sd);
        assert_eq!((x.kx, x.how), (gb + 1, HOW_MACD), "sd {sd}");
        assert_eq!(sh.t_sig, h.t[gb]);
        assert_eq!((sh.ev.warm, sh.ev.bars5, sh.ev.calm), (4_000, 5, 60));
    }
}

#[test]
fn event_bars_warm_over_ten_slow_periods_and_a_lot_with_fewer_gets_no_signal() {
    let h = wave();
    // slow 5: 50 bars are needed, not the time bars' 40 x 5 = 200
    let (_, sh) = run(&h, 100, -1.0);
    assert_eq!((sh.kind == KIND_COLD, sh.ev.warm), (false, 100));
    // slow 10: exactly the 100 bars closed before the fill; slow 11: ten short
    let slow = |slow| MacdCfg {
        slow,
        ..event_cfg()
    };
    let (_, sh) = run_with(&h, 100, -1.0, slow(10));
    assert_ne!(sh.kind, KIND_COLD);
    let (x, sh) = run_with(&h, 100, -1.0, slow(11));
    assert_eq!(sh.kind, KIND_COLD);
    assert_eq!((x.kx, x.how), (h.t.len() - 1, 3));
}
