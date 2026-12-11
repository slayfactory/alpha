//! TK-999 (`sk`): the BUSY flag (median of rolling sums, history, day boundaries, flow side), the state machine `SkCtx` (carry of empty seconds, 10 bps close, decision moment), the allocation gate.

use super::super::stops::Guard;
use super::*;
use crate::breakout::params::Params;
use crate::breakout::store::DayTrades;
use crate::breakout::tick::Tick;
use crate::breakout::trade::ExitKind;
use std::collections::HashMap;
use std::sync::Arc;

const DAY_S: i64 = 86_400;

fn px8(x: f64) -> i64 {
    (x * 1e8).round() as i64
}

/// A day with whole-number quantities (`qty_dec = 0`): rows `(second of the day, price, taker-sell, quantity)`, one trade per row at the start of the second.
fn day_of(rows: &[(i64, f64, bool, u64)]) -> Arc<DayTrades> {
    Arc::new(DayTrades {
        ticks: rows
            .iter()
            .map(|&(s, p, bm, _)| Tick::new(px8(p), (s * 1000) as u32, bm))
            .collect(),
        qty: rows.iter().map(|r| r.3).collect(),
        qty_dec: 0,
        ..DayTrades::default()
    })
}

struct QSrc(HashMap<usize, Arc<DayTrades>>);

impl TradeSrc for QSrc {
    fn day(&self, _: &str, d: usize) -> Option<Arc<Vec<Tick>>> {
        self.0.get(&d).map(|x| Arc::new(x.ticks.clone()))
    }

    fn qty_day(&self, _: &str, d: usize) -> Option<Arc<DayTrades>> {
        self.0.get(&d).cloned()
    }
}

/// One sell of `q` units at price 10 in every second of `from..=to` (a bin = `10e8 · q`).
fn sells(from: i64, to: i64, q: u64) -> Vec<(i64, f64, bool, u64)> {
    (from..=to).map(|s| (s, 10.0, true, q)).collect()
}

/// Bins `[hist history, the fill second, the n window seconds]`.
fn bins(hist: &[i128], entry: i128, win: &[i128]) -> Vec<i128> {
    let mut v = hist.to_vec();
    v.push(entry);
    v.extend_from_slice(win);
    v
}

#[test]
fn median_of_an_even_count_is_the_mean_of_the_two_middle_windows() {
    // n = 2, history 1 2 3 4 5 → windows 3 5 7 9 (4 of them), median (5 + 7) / 2 = 6
    let h = [1, 2, 3, 4, 5];
    assert!(busy_core(&bins(&h, 999, &[3, 3]), 5, 2), "X = 6 = median");
    assert!(!busy_core(&bins(&h, 999, &[3, 2]), 5, 2), "X = 5 < 6");
    assert!(busy_core(&bins(&h, 0, &[4, 3]), 5, 2), "X = 7 > 6");
}

#[test]
fn median_of_an_odd_count_is_the_middle_window() {
    // history 1 2 3 4 → windows 3 5 7, median 5
    let h = [1, 2, 3, 4];
    assert!(busy_core(&bins(&h, 0, &[2, 3]), 4, 2), "X = 5 = median");
    assert!(!busy_core(&bins(&h, 0, &[2, 2]), 4, 2), "X = 4 < 5");
    // the windows are unsorted in time: 9 1 1 → median 1 whatever the order
    assert!(busy_core(&bins(&[9, 1, 1, 1, 1], 0, &[1, 1]), 5, 2));
}

#[test]
fn x_must_be_positive_even_against_a_zero_median() {
    let zero = [0; 6];
    assert!(
        !busy_core(&bins(&zero, 7, &[0, 0]), 6, 2),
        "X = 0 → not busy"
    );
    assert!(
        busy_core(&bins(&zero, 7, &[0, 1]), 6, 2),
        "X > 0 ≥ median 0"
    );
}

#[test]
fn the_fill_second_is_excluded_from_history_and_from_the_window() {
    let h = [1, 1, 1, 1];
    // a huge fill second changes neither the windows (median 2) nor X (= 1 + 0)
    assert!(!busy_core(&bins(&h, 1_000_000, &[1, 0]), 4, 2));
    assert!(busy_core(&bins(&h, 1_000_000, &[1, 1]), 4, 2));
}

#[test]
fn a_history_shorter_than_the_window_is_not_busy() {
    assert!(
        !busy_core(&bins(&[5], 0, &[9, 9]), 1, 2),
        "no window of 2 in 1"
    );
    assert!(
        busy_core(&bins(&[0, 0], 0, &[9, 9]), 2, 2),
        "exactly one window"
    );
    // the flag: the fill second 100 → a0 = 0 → 100 history seconds, window 200 → quiet without reading the tape
    let src = QSrc(HashMap::new());
    assert_eq!(busy_flag(&src, "T", true, 100, 200), 2);
    // history 30 min or the start of time, whichever is later
    assert_eq!(busy_flag(&src, "T", true, 5, 10), 2, "5 seconds of history");
}

#[test]
fn busy_flag_reads_the_flow_of_the_two_sides_apart() {
    let ke = 5000;
    let mut rows = sells(ke - 1800, ke - 1, 10);
    rows.extend((ke + 1..=ke + 10).map(|s| (s, 10.0, false, 100))); // a buyer-aggressor flow in the window
    let src = QSrc(HashMap::from([(0, day_of(&rows))]));
    assert_eq!(
        busy_flag(&src, "T", true, ke, 10),
        2,
        "short: the window has no sells"
    );
    // for a long (buyers) the history is empty and the window is busy
    assert_eq!(busy_flag(&src, "T", false, ke, 10), 1);
}

#[test]
fn busy_flag_takes_the_history_from_the_previous_day() {
    let ke = DAY_S + 100;
    let n = 10;
    // day 0: heavy selling up to midnight (windows of 10 → 1e11); day 1: a lighter window after the fill (5e9 · 10 = 5e10)
    let d0 = day_of(&sells(DAY_S - 1700, DAY_S - 1, 10));
    let d1 = day_of(
        &sells(ke + 1, ke + n, 5)
            .iter()
            .map(|&(s, p, b, q)| (s - DAY_S, p, b, q))
            .collect::<Vec<_>>(),
    );
    let with_prev = QSrc(HashMap::from([(0, d0), (1, d1.clone())]));
    assert_eq!(
        busy_flag(&with_prev, "T", true, ke, n),
        2,
        "the median of day 0 is above the window"
    );
    // without day 0 the history is empty (median 0) and the window X > 0 is busy
    let no_prev = QSrc(HashMap::from([(1, d1)]));
    assert_eq!(busy_flag(&no_prev, "T", true, ke, n), 1);
}

#[test]
fn busy_flag_takes_the_window_from_the_next_day() {
    let ke = DAY_S - 5;
    let n = 10;
    // the whole flow is in day 1, 2 s into it: the window seconds ke + 1 … ke + 10 end at 86405
    let d1 = day_of(&[(2, 10.0, true, 3)]);
    let both = QSrc(HashMap::from([
        (0, day_of(&[(5, 10.0, false, 1)])),
        (1, d1),
    ]));
    assert_eq!(busy_flag(&both, "T", true, ke, n), 1);
    let only0 = QSrc(HashMap::from([(0, day_of(&[(5, 10.0, false, 1)]))]));
    assert_eq!(busy_flag(&only0, "T", true, ke, n), 2, "no day 1 → X = 0");
    // a flow only in the fill second is nobody's flow
    let fill_only = QSrc(HashMap::from([(0, day_of(&[(DAY_S - 5, 10.0, true, 99)]))]));
    assert_eq!(busy_flag(&fill_only, "T", true, ke, n), 2);
}

#[test]
fn busy_flag_is_unknown_without_a_quantity_block() {
    struct Plain(Arc<Vec<Tick>>);
    impl TradeSrc for Plain {
        fn day(&self, _: &str, _: usize) -> Option<Arc<Vec<Tick>>> {
            Some(self.0.clone())
        }
    }
    let src = Plain(Arc::new(vec![Tick::new(px8(10.0), 1000, true)]));
    assert_eq!(busy_flag(&src, "T", true, 5000, 10), 0);
}

#[test]
fn a_day_with_a_coarser_quantity_scale_is_brought_to_the_common_one() {
    // day 0 quantities in units of 0.1 (dec 1), day 1 in units of 1 (dec 0): the same flow (1.0 coin a second) is the same bin
    let ke = DAY_S + 100;
    let n = 10;
    let mut d0 = (*day_of(&sells(DAY_S - 1700, DAY_S - 1, 10))).clone();
    d0.qty_dec = 1; // 10 units of 0.1 = 1.0 coin
    let d1 = (*day_of(
        &(ke + 1..=ke + n)
            .map(|s| (s - DAY_S, 10.0, true, 1))
            .collect::<Vec<_>>(),
    ))
    .clone(); // 1.0 coin a second, dec 0
    let src = QSrc(HashMap::from([(0, Arc::new(d0)), (1, Arc::new(d1))]));
    // history windows: 10 s of 1.0 coin = 10 coins; X = 10 coins → X ≥ median → busy (a mismatch of scales would make X 10 times too large or small)
    assert_eq!(busy_flag(&src, "T", true, ke, n), 1);
}

// ---- the state machine

fn armed(ke: i64, n: i64, e_real: f64) -> SkCtx {
    SkCtx {
        follow: None,
        tau: (ke + n + 1) * 1000,
        e: -px8(e_real),
        sec: ke,
        px: -px8(e_real),
        first_bar: ke + 1,
        dead: false,
    }
}

/// A short: the frame price is minus the real one.
fn feed(sk: &mut SkCtx, ms: i64, real: f64) -> bool {
    sk.step(ms, -px8(real))
}

#[test]
fn fires_on_the_first_trade_at_or_after_tau() {
    let (ke, n) = (1000, 60);
    let mut sk = armed(ke, n, 100.0);
    for s in ke..=ke + n {
        assert!(!feed(&mut sk, s * 1000 + 300, 100.0));
    }
    // tau = (ke + 61) · 1000: a trade 1 ms before it is the last of bar ke + 60
    assert!(!feed(&mut sk, (ke + n + 1) * 1000 - 1, 100.0));
    assert!(feed(&mut sk, (ke + n + 1) * 1000, 100.02));
    assert_eq!(sk.tau, 0, "decided once");
}

#[test]
fn empty_seconds_carry_the_previous_close_and_the_decision_waits_for_a_trade() {
    let (ke, n) = (1000, 60);
    // the only trade after the fill is at ke + 10 and is 15 bps our way (real 99.85): every later bar carries that close
    let mut sk = armed(ke, n, 100.0);
    assert!(!feed(&mut sk, ke * 1000 + 100, 100.0));
    assert!(!feed(&mut sk, (ke + 10) * 1000 + 100, 99.85));
    assert!(
        !feed(&mut sk, (ke + 75) * 1000, 100.0),
        "the carried close broke the state at bar ke + 11"
    );
    // the same path with a quiet close carried: the decision is the first trade after the gap, whenever it comes
    let mut sk = armed(ke, n, 100.0);
    assert!(!feed(&mut sk, ke * 1000 + 100, 100.0));
    assert!(!feed(&mut sk, (ke + 10) * 1000 + 100, 100.04));
    assert!(
        feed(&mut sk, (ke + 75) * 1000, 99.0),
        "decision trade at ke + 75: the price of the trade does not matter"
    );
}

#[test]
fn the_carry_of_the_fill_second_is_the_close_of_a_first_empty_second() {
    let (ke, n) = (1000, 60);
    // the fill second closed 12 bps our way (its last trade), then silence: bars ke + 1 … carry it
    let mut sk = armed(ke, n, 100.0);
    assert!(!feed(&mut sk, ke * 1000 + 100, 100.0));
    assert!(!feed(&mut sk, ke * 1000 + 900, 99.88));
    assert!(!feed(&mut sk, (ke + 70) * 1000, 100.0));
    // but bar ke itself is not tested: the dip and the recovery inside the fill second do not break the state
    let mut sk = armed(ke, n, 100.0);
    assert!(!feed(&mut sk, ke * 1000 + 100, 99.5));
    assert!(!feed(&mut sk, ke * 1000 + 900, 100.0));
    assert!(feed(&mut sk, (ke + 70) * 1000, 100.0));
}

#[test]
fn a_one_second_close_ten_bps_our_way_breaks_the_state_exactly_at_ten_bps() {
    let (ke, n) = (1000, 60);
    let run = |dip: f64| {
        let mut sk = armed(ke, n, 100.0);
        assert!(!feed(&mut sk, ke * 1000, 100.0));
        for s in ke + 1..=ke + n {
            let p = if s == ke + 20 { dip } else { 100.0 };
            assert!(!feed(&mut sk, s * 1000, p));
        }
        feed(&mut sk, (ke + n + 1) * 1000, 100.0)
    };
    assert!(!run(99.9), "exactly 10 bps: broken");
    assert!(!run(99.5));
    assert!(run(99.9001), "9.99 bps: not broken");
    assert!(run(100.5), "against us: not broken");
}

#[test]
fn only_the_close_of_a_second_counts_not_its_extremes() {
    let (ke, n) = (1000, 60);
    let mut sk = armed(ke, n, 100.0);
    assert!(!feed(&mut sk, ke * 1000, 100.0));
    for s in ke + 1..=ke + n {
        if s == ke + 20 {
            assert!(!feed(&mut sk, s * 1000, 99.0)); // a deep dip …
            assert!(!feed(&mut sk, s * 1000 + 500, 100.0)); // … and a close back at the entry
        } else {
            assert!(!feed(&mut sk, s * 1000, 100.0));
        }
    }
    assert!(feed(&mut sk, (ke + n + 1) * 1000, 100.0));
}

#[test]
fn the_last_bar_must_close_at_or_above_the_entry() {
    let (ke, n) = (1000, 60);
    let run = |last: f64| {
        let mut sk = armed(ke, n, 100.0);
        assert!(!feed(&mut sk, ke * 1000, 100.0));
        for s in ke + 1..=ke + n - 1 {
            assert!(!feed(&mut sk, s * 1000, 100.01));
        }
        assert!(!feed(&mut sk, (ke + n) * 1000 + 500, last));
        feed(&mut sk, (ke + n + 1) * 1000 + 1, 100.0)
    };
    assert!(run(100.0), "close = entry: fires");
    assert!(run(100.2));
    assert!(
        !run(99.95),
        "5 bps under the entry (in profit, not stuck enough)"
    );
}

#[test]
fn a_bar_after_the_window_is_not_tested() {
    // the bars after ke + n are outside the state (the machine is decided at the first trade ≥ tau)
    let (ke, n) = (1000, 10);
    let mut sk = armed(ke, n, 100.0);
    assert!(!feed(&mut sk, ke * 1000, 100.0));
    assert!(!feed(&mut sk, (ke + 5) * 1000, 100.0));
    assert!(feed(&mut sk, (ke + n + 1) * 1000 + 3, 99.0));
}

// ---- the allocation gate

#[test]
fn the_state_machine_allocates_nothing_per_trade() {
    let (ke, n) = (1000, 60);
    let mut sk = armed(ke, n, 100.0);
    // warm-up (the first call may touch lazily initialised statics)
    let _ = feed(&mut sk, ke * 1000, 100.0);
    let (fired, c) = crate::alloc_count::measure(|| {
        let mut f = false;
        for i in 0..4000i64 {
            f |= feed(&mut sk, ke * 1000 + 20 * i, 100.0 + (i % 3) as f64 * 0.001);
        }
        f
    });
    assert!(fired, "the decision happened inside the measured loop");
    assert_eq!(c.allocations, 0, "zero allocations per event: {c:?}");
}

#[test]
fn the_guard_with_the_rule_allocates_nothing_per_trade_after_warm_up() {
    let mut ex = Params::base().exit;
    ex.sk = 60;
    ex.skf = 0;
    let e = -px8(100.0);
    let (ke, n) = (1000, 60);
    let lc = LevelCtx {
        lp: -px8(99.0),
        far: -px8(99.5),
        rng: None,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: None,
        pre: None,
        tk_ext: None,
        ext24: 0,
        ps: 0,
        lv: [0; 8],
        lv_n: 0,
        rm_tk: 0,
        l2s_ms: None,
        s1_end: None,
        lot2: false,
        xd_ms: None,
        xbe_ms: None,
        sk: armed(ke, n, 100.0),
    };
    let mut g =
        Guard::new(-1, e, ke * 1000, &ex, Some(&lc), 500_000).expect("the rule builds a guard");
    assert_ne!(g.sk.tau, 0);
    assert_eq!(g.on_trade(ke * 1000 + 100, -px8(100.0), true), None);
    let (kinds, c) = crate::alloc_count::measure(|| {
        let mut last = None;
        for i in 1..4000i64 {
            if let Some(k) = g.on_trade(ke * 1000 + 100 + 20 * i, -px8(100.0), true) {
                last.get_or_insert(k);
            }
        }
        last
    });
    assert_eq!(kinds, Some(ExitKind::StuckBusy));
    assert_eq!(c.allocations, 0, "zero allocations per event: {c:?}");
}
