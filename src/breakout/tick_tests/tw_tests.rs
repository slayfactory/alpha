//! Тесты TK-799 (`tw`, адаптивный трейл): отдача доли хода, трейл по пивотам баров, «люстра» от живого ATR, шаг по тейкам; `tw = 0` — прежний трейл.
//! Лонг, вход 100, NATR 0,5 % (1 NATR = 0,5); взвод `a = 1` NATR, откат `rr = 1` NATR; тейки далеко, безубыток выключен.

use super::*;
use crate::breakout::fingerprint::exit_text;
use crate::breakout::params::ExitCfg;

fn tw_exit(tw: u8) -> ExitCfg {
    let mut ex = ex_test();
    ex.a_m = 1000;
    ex.r_m = 1000;
    ex.be = false;
    ex.t_low_m = 40_000;
    ex.t_high_m = 50_000;
    ex.tw = tw;
    ex
}

fn run(t: Vec<(i64, f64, bool)>, ex: &ExitCfg) -> TickOut {
    sim_stream(&mut stream(t), 0, Side::Long, NATR, ex).expect("исход")
}

#[test]
fn giveback_widens_with_the_move_and_never_below_classic() {
    let t = vec![
        (10, 100.0, false),
        (20, 104.0, false), // ход 4: отдача 0,5·4 = 2 > rr 0,5 → трейл 102
        (30, 102.5, true),  // прежний (103,5) выходит здесь
        (40, 102.0, true),  // отдача: ≤ 102 → выход
    ];
    let out = run(t.clone(), &tw_exit(0));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 30));
    let mut ex = tw_exit(1);
    ex.tg_m = 500;
    let out = run(t, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 40));
    // малый ход: отдача 0,5·0,6 = 0,3 < rr 0,5 → как прежний
    let t = vec![(10, 100.0, false), (20, 100.6, false), (30, 100.1, true)];
    assert_eq!(run(t, &ex).exit_ms, 30);
}

#[test]
fn structure_trail_follows_confirmed_pivots_only() {
    let t = vec![
        (10, 100.0, false),
        (20_000, 100.6, false),  // бар 0: взвод, старт 100,6 − 0,5 = 100,1
        (61_000, 100.3, false),  // бар 1: низ 100,3
        (70_000, 101.5, false),  // прежний трейл → 101,0
        (121_000, 100.9, true),  // бар 2: прежний выходит; пивот бара 1 ещё не подтверждён
        (130_000, 102.0, false), //
        (181_000, 101.8, false), // бар 3 открыт → бар 2 закрыт: низы 100,6 / 100,3 / 100,9 — пивот 100,3
        (190_000, 100.3, true),  // ≤ 100,3 → выход
    ];
    let out = run(t.clone(), &tw_exit(0));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 121_000));
    let mut ex = tw_exit(2);
    ex.tk = 1;
    let out = run(t.clone(), &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 190_000));
    // отступ за пивот 0,2 NATR (0,1): трейл 100,2 → 100,3 не выбивает
    ex.tsx_m = 200;
    let out = run(t, &ex);
    assert_eq!(out.kind, ExitKind::Forced);
}

#[test]
fn chandelier_uses_live_atr_of_closed_bars() {
    let t = vec![
        (10, 100.0, false),
        (20_000, 98.5, true),   // бар 0 широкий, до взвода
        (30_000, 100.4, false), // TR бара 0 = 1,9
        (61_000, 100.2, false), // бар 0 закрыт: ATR = 0,5 + (1,9 − 0,5)/2 = 1,2
        (70_000, 101.0, false), // взвод: прежний 100,5; люстра 101 − 1,2 = 99,8
        (80_000, 100.4, true),  // прежний выходит
        (90_000, 99.8, true),   // люстра выходит
    ];
    let out = run(t.clone(), &tw_exit(0));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 80_000));
    let mut ex = tw_exit(3);
    ex.tan = 2;
    let out = run(t, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 90_000));
}

#[test]
fn step_by_takes_scales_distance_with_filled_takes() {
    let mut ex = tw_exit(4);
    ex.t_low_m = 1000; // тейк 1 — 100,5
    ex.t_high_m = 10_000;
    ex.tsd_m = 1000; // после 1 тейка откат ×2 = 1,0
    let t = vec![
        (10, 100.0, false),
        (20, 100.6, false), // тейк 1 исполнен, взвод: 100,6 − 1,0 = 99,6
        (30, 100.1, true),  // прежний (100,1) выходит
        (40, 99.6, true),
    ];
    let mut old = ex.clone();
    old.tw = 0;
    assert_eq!(run(t.clone(), &old).exit_ms, 30);
    let out = run(t, &ex);
    assert_eq!((out.kind, out.exit_ms, out.takes), (ExitKind::Trail, 40, 1));
}

#[test]
fn trail_keys_parse_and_validate() {
    let ok = |kv: &[(&str, &str)]| {
        let mut p = Params::base();
        for (k, v) in kv {
            p.set(k, v).unwrap();
        }
        p.validate().is_ok()
    };
    assert!(ok(&[]));
    assert!(ok(&[("tw", "1"), ("tg", "0.4")]));
    assert!(!ok(&[("tw", "1")]));
    assert!(ok(&[
        ("tw", "2"),
        ("tk", "2"),
        ("tbm", "5"),
        ("tsx", "0.5")
    ]));
    assert!(!ok(&[("tw", "2"), ("tk", "11")]));
    assert!(ok(&[("tw", "3"), ("tan", "14")]));
    assert!(!ok(&[("tw", "5")]));
    assert!(!ok(&[("tw", "1"), ("tg", "0.4"), ("trp", "1")]));
    let mut p = Params::base();
    p.set("tw", "1").unwrap();
    p.set("tg", "0.4").unwrap();
    assert!(exit_text(&p.exit).contains("tw: 1, tg_m: 400"));
    assert!(!exit_text(&Params::base().exit).contains("tw"));
}
