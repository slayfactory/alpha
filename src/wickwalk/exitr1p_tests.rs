//! Tests of `exitr1p.rs` and `exitmae.rs` (TK-1125 exit T1, F4 c): the R1′ table over one continuous tape and its carried flag, the draw on given tables equal to the stock draw, the profile of a drawdown in time.

use super::cache::WinCache;
use super::exitcarry::{r1p_draw, r1p_prepare, r1p_table, r1p_table_on, Tape, Touched};
use super::exitmae::{max_adverse, profile};
use super::exitr1p::{draw_tables, group_rng};

fn cwin(c: f64) -> WinCache {
    WinCache {
        coin: 0,
        d: 0.0,
        wend: 0.0,
        src: 0.0,
        w0: 0,
        tick: 0.01,
        k0: 0,
        t: (0..400).map(|i| i * 100).collect(),
        p: vec![99.5; 400],
        y: vec![0.0; 40],
        c: vec![c; 40],
        sg: vec![0.0; 40],
    }
}

#[test]
fn the_r1p_table_over_one_tape_gives_the_exit_or_the_open_mark_and_flags_the_carried_leg() {
    // a long at 99.5, the centre 99.0 on the whole tape: the print 99.5 goes through it (exit at 99.0), 98.0 and 98.5 do not
    let (t, p, c) = (
        [1_000_000i64, 1_001_000, 1_002_000, 1_003_000],
        [98.0f64, 99.5, 98.5, 99.6],
        [99.0f64; 6],
    );
    let tp = Tape {
        t: &t,
        p: &p,
        c: &c,
        w0: 1_000_000,
    };
    let ds = [0i64, 500_000_000, 1_000_000_000];
    let tab = r1p_table_on(&[tp], 1.0, 99.5, 1, 39_900, 0.01, &ds);
    let exit_99 = 500.0 * ((99.0 - 99.5) / 99.5 * 1e4 - 2.8) / 1e4;
    let open = 500.0 * ((99.6 - 99.5) / 99.5 * 1e4 - 1.4) / 1e4;
    assert!(
        tab.first().is_some_and(|x| (x.0 - exit_99).abs() < 1e-9),
        "{tab:?}"
    );
    // the exit lies in the first (only) tape: not carried; a delay past the last print: open, carried
    assert_eq!(tab.first().map(|x| x.1), Some(false));
    assert!(tab.get(2).is_some_and(|x| (x.0 - open).abs() < 1e-9 && x.1));
    // two tapes: the exit in the second one is the carried leg
    let (t2, p2, c2) = ([2_000_000i64], [99.5f64], [99.0f64; 4]);
    let a = Tape {
        t: &t[..1],
        p: &p[..1],
        c: &c,
        w0: 1_000_000,
    };
    let b = Tape {
        t: &t2,
        p: &p2,
        c: &c2,
        w0: 2_000_000,
    };
    let two = r1p_table_on(&[a, b], 1.0, 99.5, 1, 39_900, 0.01, &[0]);
    assert_eq!(two.first().map(|x| x.1), Some(true));
    assert!(two.first().is_some_and(|x| (x.0 - exit_99).abs() < 1e-9));
}

#[test]
fn the_draw_on_given_tables_equals_the_stock_draw() {
    let w = cwin(101.0);
    let (t, p, c) = (
        [1_000_000i64, 1_001_000, 1_002_000],
        [98.0f64, 99.5, 99.6],
        [99.0f64; 6],
    );
    let mk = |avg: f64| {
        let later = vec![Tape {
            t: &t,
            p: &p,
            c: &c,
            w0: 1_000_000,
        }];
        Touched {
            sd: 1.0,
            avg_in: avg,
            n_fills: 1,
            t_close: 39_900,
            base_usd: -3.0,
            win: &w,
            later,
        }
    };
    let ts = vec![mk(99.5), mk(99.4)];
    let pool = [0i64, 100_000, 961_100, 2_000_000, 962_100];
    let pre = r1p_prepare(&ts, &pool);
    let base: Vec<f64> = ts.iter().map(|x| x.base_usd).collect();
    let tabs: Vec<&[f64]> = pre.tables.iter().map(Vec::as_slice).collect();
    let (mut r1, mut r2) = (group_rng("A-r0-ph0", 1, 3), group_rng("A-r0-ph0", 1, 3));
    for _ in 0..20 {
        let a = r1p_draw(&ts, &pre, &mut r1);
        let b = draw_tables(&base, &pre.ranks, &tabs, &mut r2);
        assert!((a - b).abs() < 1e-12, "{a} {b}");
    }
    // the generic table of the single window plus the later tape is the stock table
    let mut sorted = pool.to_vec();
    sorted.sort_unstable();
    let mut ws = vec![Tape::of(&w)];
    ws.extend(ts.first().map(|x| x.later.clone()).unwrap_or_default());
    let g: Vec<f64> = r1p_table_on(&ws, 1.0, 99.5, 1, 39_900, 0.01, &sorted)
        .into_iter()
        .map(|x| x.0)
        .collect();
    let s = r1p_table(&mk(99.5), &sorted);
    assert_eq!(g, s);
}

#[test]
fn the_profile_of_a_short_that_is_squeezed_gives_the_worst_mark_the_minutes_beyond_and_the_fast_move(
) {
    // a short at 100, 2 lots (1000 `$`): the price goes 100, 101, 120, 210, 215, 150, 99 at 0, 60, 120, 130, 140, 200, 260 s
    let t: Vec<i64> = [0i64, 60, 120, 130, 140, 200, 260]
        .iter()
        .map(|s| s * 1000)
        .collect();
    let p = [100.0f64, 101.0, 120.0, 210.0, 215.0, 150.0, 99.0];
    let pr = profile(-1.0, 100.0, 2, 0, 300_000, &t, &p);
    assert_eq!(pr.n_prints, 7);
    let (wt, wp, wu) = pr.worst.unwrap_or_default();
    assert_eq!((wt, wp), (140_000, 215.0));
    assert!((wu + 1150.0).abs() < 1e-9, "{wu}");
    assert_eq!(pr.first_beyond, Some(130_000));
    // beyond the notional (mark ≤ −1000) from 130 s to the next print that is not (200 s): 70 s, 2 prints
    assert!(
        (pr.under_min - 70.0 / 60.0).abs() < 1e-9,
        "{}",
        pr.under_min
    );
    assert!((pr.longest_under_min - 70.0 / 60.0).abs() < 1e-9);
    assert_eq!(pr.longest_under_prints, 2);
    // 2 min window: 101 at 60 s to 215 at 140 s = +114 (% of the entry); 5 min window: 100 at 0 s to 215 = +115
    let two = pr.adverse.get(1).copied().unwrap_or_default();
    assert!(
        (two.0 - 114.0).abs() < 1e-9 && two.1 == 60_000 && two.2 == 140_000,
        "{two:?}"
    );
    let five = pr.adverse.get(2).copied().unwrap_or_default();
    assert!((five.0 - 115.0).abs() < 1e-9, "{five:?}");
    // a long: the adverse move is the fall, 215 at 140 s to 99 at 260 s
    let (d, ti, tj) = max_adverse(1.0, &t, &p, 400_000);
    assert!(
        (d - 116.0).abs() < 1e-9 && ti == 140_000 && tj == 260_000,
        "{d} {ti} {tj}"
    );
}
