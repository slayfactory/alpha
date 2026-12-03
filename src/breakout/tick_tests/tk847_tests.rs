//! TK-847 (PS-1145, L-680): `nc24` — a candidate is a signal only if the coin has ≥ `nc24` aggTrades in the 1 440 closed minutes before the candidate minute
//! `[(t − 1440)·60 000, t·60 000)` (the window of `t24`). 0 = off: the run is the same. The count is read from the day arrays of trades in `signals_for_coin`.

use super::*;
use crate::breakout::fingerprint::sig_text;
use crate::breakout::params::parse_variant;
use crate::breakout::tick::nc24_count;

fn at(off_ms: u32) -> Tick {
    Tick::new(px(99.0), off_ms, false)
}

fn at_min(m: u32, ms: u32) -> Tick {
    at(m * 60_000 + ms)
}

#[test]
fn nc24_window_starts_at_the_same_minute_of_the_previous_day_and_ends_before_the_candidate_minute()
{
    // the candidate minute: minute 40 of a day (t % 1440 = 40) → the window = [prev day 00:40, this day 00:40)
    let t = 17 * 1440 + 40;
    let prev = vec![
        at_min(0, 0),         // before the window
        at_min(39, 59_999),   // the last ms before the window
        at_min(40, 0),        // the first ms of the window: counted
        at_min(1439, 59_999), // the last ms of the prev day: counted
    ];
    let cur = vec![
        at_min(0, 0),       // counted
        at_min(39, 59_999), // the last ms before the candidate minute: counted
        at_min(40, 0), // the candidate minute itself: NOT counted (strictly before, no look-ahead)
        at_min(40, 30_000),
        at_min(41, 0),
    ];
    assert_eq!(nc24_count(Some(&prev), &cur, t), (4, false));
    // no file of the previous day: only the current one is counted, the flag is set
    assert_eq!(nc24_count(None, &cur, t), (2, true));
    // a day boundary: minute 0 → the whole window is the previous day, the current day gives nothing
    assert_eq!(nc24_count(Some(&prev), &cur, 17 * 1440), (4, false));
    assert_eq!(nc24_count(Some(&[]), &[], t), (0, false));
}

/// The world of `end_to_end_trade_entered_before_the_break…`: a signal in minute `t1 = BORN + 100` (day 17, minute 40 of the day) on a long level; trades of the signal minute
/// + `a` filler trades of the current day before minute 40 + `b` of the previous day from minute 40 on + `junk` of the previous day before minute 40 (outside the window).
fn signals_with(nc24: u64, a: usize, b: usize, junk: usize, with_prev: bool) -> usize {
    let mut p = lv_params();
    p.sig.nc24 = nc24;
    let t1 = BORN + 100;
    let (d, m) = (t1 / 1440, (t1 % 1440) as u32);
    assert_eq!(m, 40);
    let mut c = level_world();
    for k in t1 - 5..t1 {
        set(&mut c, k, 99.5, 99.6, 99.4, 99.5);
    }
    set(&mut c, t1, 99.0, 100.10, 98.9, 100.00);
    let s = Sym::from_cols("TEST", c, Vec::new());
    let mut cur: Vec<Tick> = (0..a).map(|i| at_min(i as u32 % 40, i as u32)).collect();
    cur.extend([
        tk(t1, 0, 99.0, false),
        tk(t1, 10_000, 99.5, false),
        tk(t1, 20_000, 99.8, false), // signal
        tk(t1, 30_000, 100.10, false),
    ]);
    cur.sort_by_key(|x| x.off());
    let mut prev: Vec<Tick> = (0..b)
        .map(|i| at_min(40 + (i as u32 % 1000), i as u32))
        .collect();
    prev.extend((0..junk).map(|i| at_min(i as u32 % 40, i as u32)));
    prev.sort_by_key(|x| x.off());
    let mut mp = HashMap::new();
    mp.insert(("TEST".to_string(), d), Arc::new(cur));
    if with_prev {
        mp.insert(("TEST".to_string(), d - 1), Arc::new(prev));
    }
    let src = MemSrc(mp);
    let jobs = vec![(p.sig.clone(), Side::Long)];
    let mut outs = vec![Vec::new()];
    let mut ctrs = vec![TickCtr::default()];
    signals_for_coin(&s, 0, &jobs, &src, &mut outs, &mut ctrs);
    outs[0].len()
}

#[test]
fn nc24_filters_a_signal_by_the_count_in_the_window_and_zero_is_off() {
    let (a, b, junk) = (300, 500, 700);
    assert_eq!(
        signals_with(0, a, b, junk, true),
        1,
        "nc24 = 0: the signal as before"
    );
    assert_eq!(signals_with(800, a, b, junk, true), 1, "= a + b: passes (the window counts a + b, not the junk of the previous day before minute 40, not the signal minute)");
    assert_eq!(
        signals_with(801, a, b, junk, true),
        0,
        "one more than the count: rejected"
    );
    assert_eq!(signals_with(1_000_000, a, b, junk, true), 0);
    // without the previous day's file only the current day is counted
    assert_eq!(signals_with(300, a, b, junk, false), 1);
    assert_eq!(signals_with(301, a, b, junk, false), 0);
    assert_eq!(
        signals_with(0, a, b, junk, false),
        1,
        "off: the missing day does not matter"
    );
}

#[test]
fn nc24_key_default_off_parse_fingerprint_and_minute_engine_guard() {
    let (_, base) = parse_variant("x").expect("разбор");
    assert_eq!(base.sig.nc24, 0, "default off");
    let (_, p) = parse_variant("x nc24=225000").expect("разбор");
    assert_eq!(p.sig.nc24, 225_000);
    assert!(p.validate().is_ok());
    assert!(parse_variant("x nc24=-1").is_err());
    assert!(parse_variant("x nc24=1.5").is_err());
    // the fingerprint of a run with nc24 = 0 is the old one (the text has no `nc24`), with nc24 ≠ 0 — another
    let (_, zero) = parse_variant("x nc24=0").expect("разбор");
    assert_eq!(sig_text(&zero.sig), sig_text(&base.sig));
    assert!(!sig_text(&base.sig).contains("nc24"));
    assert_ne!(sig_text(&p.sig), sig_text(&base.sig));
    assert!(sig_text(&p.sig).contains("nc24"));
    // a tick-only key
    assert!(crate::breakout::cli::reject_tick_only(&p, "x nc24=225000").is_err());
    assert!(crate::breakout::cli::reject_tick_only(&base, "x").is_ok());
}
