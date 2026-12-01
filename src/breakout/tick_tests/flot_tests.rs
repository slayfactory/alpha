//! TK-808 (`gk`, `gs`, `gp`): лесенка первой пачки — размеры и цены ступеней, разбор ленты (исполнение, снятие), сделка целиком, ключи.

use super::*;
use crate::breakout::flot::{limits, scan, sizes, StepEnd};
use crate::breakout::params::parse_variant;
use crate::breakout::tick::TickTrade;

#[test]
fn sizes_follow_gp_and_sum_to_the_first_lot() {
    assert_eq!(sizes(1000, 4, 0), vec![100, 200, 300, 400], "1:2:3:4");
    assert_eq!(sizes(1000, 4, 1), vec![250, 250, 250, 250], "поровну");
    assert_eq!(sizes(1500, 4, 2), vec![100, 200, 400, 800], "удвоение");
    // TK-812 (`gp = 3`): убывают 4:3:2:1 — первая ступень крупнее
    assert_eq!(sizes(1000, 4, 3), vec![400, 300, 200, 100], "4:3:2:1");
    let d = sizes(1001, 3, 3);
    assert_eq!(d, vec![500, 333, 168], "3:2:1, остаток — последней ступени");
    assert_eq!(d.iter().sum::<i64>(), 1001);
    let v = sizes(1001, 3, 0);
    assert_eq!(v, vec![166, 333, 502], "остаток — последней ступени");
    assert_eq!(v.iter().sum::<i64>(), 1001);
}

#[test]
fn limits_step_by_share_of_the_stop_and_round_toward_entry() {
    let mut ex = Params::base().exit;
    ex.gk = 4;
    ex.gs_pct = 25;
    ex.s_pm = 4000; // 4 %: шаг 1 %
    let p0 = px(100.0);
    assert_eq!(
        limits(p0, &ex, None),
        vec![px(99.0), px(98.0), px(97.0)],
        "лонг (рама = цена): лимитки ниже входа на 1, 2, 3 %"
    );
    // шорт: рама −100 → лимитки −101, −102, −103 (настоящие 101, 102, 103 — выше входа)
    assert_eq!(
        limits(-p0, &ex, None),
        vec![-px(101.0), -px(102.0), -px(103.0)]
    );
    // шаг цены 0,3: расстояние 1,0 → 0,9 (к входу), 2,0 → 1,8, 3,0 → 3,0
    assert_eq!(
        limits(p0, &ex, Some(px(0.3))),
        vec![px(99.1), px(98.2), px(97.0)]
    );
}

fn tk(v: Vec<(i64, f64)>) -> impl FnMut() -> Option<(i64, i64, bool)> {
    let mut it = v.into_iter();
    move || it.next().map(|(ms, p)| (ms, px(p), false))
}

#[test]
fn scan_fills_only_after_placement_and_cancels_on_level_or_until() {
    let lims = [px(99.0), px(98.0), px(97.0)];
    let mut filled = Vec::new();
    // 105 — до постановки (live = 110): не исполняет; 120 — ступень 2; 130 — ступени 3 и 4 одной сделкой
    let e = scan(
        &mut tk(vec![(105, 96.0), (120, 98.9), (130, 96.5)]),
        1,
        px(100.0),
        110,
        &lims,
        (1000, "step 1 closed"),
        &mut |k, ms| {
            filled.push((k, ms));
            None
        },
    );
    assert_eq!(filled, vec![(0, 120), (1, 130), (2, 130)]);
    assert!(e.iter().all(|x| x.filled));
    // сделка на уровне снимает оставшиеся
    let e = scan(
        &mut tk(vec![(120, 98.9), (150, 100.0), (160, 96.0)]),
        1,
        px(100.0),
        110,
        &lims,
        (1000, "step 1 closed"),
        &mut |_, _| None,
    );
    assert!(e[0].filled);
    assert_eq!(
        e[1],
        StepEnd {
            ms: 150,
            filled: false,
            why: "trade at or beyond the level"
        }
    );
    // выход ступени 1 раньше подхода — снятие в его момент
    let e = scan(
        &mut tk(vec![(120, 99.5), (1000, 96.0)]),
        1,
        px(100.0),
        110,
        &lims,
        (900, "step 1 closed"),
        &mut |_, _| None,
    );
    assert!(e
        .iter()
        .all(|x| !x.filled && x.ms == 900 && x.why == "step 1 closed"));
    // первый тейк исполненной ступени снимает оставшиеся
    let e = scan(
        &mut tk(vec![(120, 98.9), (200, 99.6), (300, 97.9)]),
        1,
        px(100.0),
        110,
        &lims,
        (1000, "step 1 closed"),
        &mut |_, _| Some(250),
    );
    assert!(e[0].filled && !e[1].filled);
    assert_eq!((e[1].ms, e[1].why), (250, "first take of a ladder step"));
}

/// Мир двух входов (лонг, уровень 100, e2 = 0,1 %), стоп 2 %, лесенка 4 ступени по 25 % стопа: лимитки 99,7 − 0,5 / 1,0 / 1,5 %.
fn ladder_world() -> E2World {
    let mut w = e2_world();
    w.ex.s_pm = 2000;
    w.ex.gk = 4;
    w.ex.gs_pct = 25;
    w
}

#[test]
fn all_steps_fill_and_stop_at_the_step_1_stop() {
    let w = ladder_world();
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false), // сигнал; вход ступени 1 — 99,7 в 10 004
        (20_000, 99.1, false), // ступень 2 (лимит 99,2015)
        (30_000, 98.0, false), // ступени 3 (98,703) и 4 (98,2045)
        (40_000, 97.5, true),  // стоп ступени 1: 99,7 · 0,98 = 97,706
        (50_000, 97.4, true),
    ]);
    assert_eq!(r.trades.len(), 1);
    let t = &r.trades[0];
    assert_eq!(t.lad.len(), 3);
    let lot1 = NOTIONAL_U / 2;
    assert_eq!(
        t.lad.iter().map(|g| g.u).collect::<Vec<_>>(),
        vec![lot1 * 2 / 10, lot1 * 3 / 10, lot1 * 4 / 10]
    );
    for g in &t.lad {
        let o = g.out.as_ref().expect("ступень исполнена");
        assert_eq!(o.entry_px, g.limit, "цена — лимит");
        assert_eq!(o.kind, ExitKind::HardStop, "ступень {}", g.j);
        assert_eq!(g.stop, t.lad[0].stop);
    }
    assert_eq!(t.lad[0].out.as_ref().unwrap().entry_ms, w.abs(20_000));
    assert_eq!(t.lad[2].out.as_ref().unwrap().entry_ms, w.abs(30_000));
    assert_eq!(t.kind, ExitKind::HardStop);
    // убыток по стопу: средний вход ниже p0 → убыток первой пачки меньше, чем у той же пачки одним входом
    let mut one = e2_world();
    one.ex.s_pm = 2000;
    let r1 = one.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.1, false),
        (30_000, 98.0, false),
        (40_000, 97.5, true),
        (50_000, 97.4, true),
    ]);
    let n1 = |x: &TickTrade| x.net1.unwrap();
    assert!(
        n1(t) > n1(&r1.trades[0]),
        "{} vs {}",
        n1(t),
        n1(&r1.trades[0])
    );
}

#[test]
fn unfilled_steps_are_cancelled_by_a_trade_at_the_level() {
    let w = ladder_world();
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.5, false),
        (30_000, 100.0, false), // на уровне: ступени сняты
        (40_000, 98.0, false),
        (50_000, 85.0, true),
    ]);
    let t = &r.trades[0];
    assert_eq!(t.lad.len(), 3);
    for g in &t.lad {
        assert!(g.out.is_none());
        assert_eq!(
            (g.end.ms, g.end.why),
            (w.abs(30_000), "trade at or beyond the level")
        );
    }
    // те же сделки без лесенки: сделка та же, кроме размера лота 1
    let off = e2_world().run(&[
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.5, false),
        (30_000, 100.0, false),
        (40_000, 98.0, false),
        (50_000, 85.0, true),
    ]);
    assert!(off.trades[0].lad.is_empty());
    assert_eq!(off.trades[0].exit_ms, t.exit_ms);
}

#[test]
fn ladder_keys_are_strict() {
    let p = |l: &str| parse_variant(&format!("x {l}")).map(|(_, p)| p);
    let ok = p("ew=5 e2=0.05 gk=4 gs=25 gp=0").unwrap();
    assert_eq!((ok.exit.gk, ok.exit.gs_pct, ok.exit.gp), (4, 25, 0));
    let xt = crate::breakout::fingerprint::exit_text;
    assert!(xt(&ok.exit).contains("gk: 4"));
    assert!(!xt(&Params::base().exit).contains("gk"));
    assert!(p("ew=5 e2=0.05 gs=20").is_err(), "gs без gk — опечатка");
    assert!(p("ew=5 e2=0.05 gk=1").is_err(), "gk ∈ [2, 8]");
    assert!(p("ew=5 e2=0.05 gk=4 gs=34").is_err(), "(gk − 1)·gs < 100");
    assert!(p("ew=5 e2=0.05 gk=4 gp=4").is_err());
    let dec = p("ew=5 e2=0.05 gk=4 gs=12 gp=3").unwrap();
    assert_eq!(
        (dec.exit.gk, dec.exit.gs_pct, dec.exit.gp),
        (4, 12, 3),
        "TK-812: gp = 3 убывают"
    );
    assert!(p("ew=5 gk=4").is_err(), "нужен второй вход");
    assert!(p("e2=0.05 gk=4").is_err(), "нужен вход по ленте");
    assert!(p("ew=5 e2=0.05 gk=4 mk=1").is_err());
}
