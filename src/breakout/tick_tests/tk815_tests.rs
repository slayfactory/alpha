//! TK-815 (вытягивание R:R, `e2x`): второй лот — стоп-заявка за уровнем вместо лимитки `e2`; выкл. по умолчанию.

use super::*;
use crate::breakout::tick::{lot2_dist, lot2x_decision};

const D: i64 = EDAY as i64 * DAY_MS;

fn keys(kv: &[(&str, &str)]) -> anyhow::Result<Params> {
    let mut p = lv_params();
    for (k, v) in kv {
        p.set(k, v)?;
    }
    p.validate()?;
    Ok(p)
}

#[test]
fn e2x_is_off_by_default_validated_and_fingerprinted_only_when_on() {
    let p0 = Params::base();
    assert_eq!(p0.exit.e2x_bp, 0);
    assert!(!exit_text(&p0.exit).contains("e2x"));
    let ok = keys(&[("ew", "5"), ("e2", "0.05"), ("e2x", "15")]).expect("e2x при e2");
    assert_eq!(ok.exit.e2x_bp, 15);
    assert!(exit_text(&ok.exit).contains("e2x_bp: 15"));
    // без e2 — опечатка; вместе с e2t, mk, gk, pl — одно правило второго входа
    assert!(keys(&[("ew", "5"), ("e2x", "15")]).is_err());
    assert!(keys(&[("ew", "5"), ("e2t", "3"), ("e2x", "15")]).is_err());
    assert!(keys(&[("ew", "5"), ("e2", "0.05"), ("e2x", "15"), ("mk", "1")]).is_err());
    assert!(keys(&[
        ("ew", "5"),
        ("e2", "0.05"),
        ("e2x", "15"),
        ("s", "5"),
        ("gk", "3")
    ])
    .is_err());
    assert!(keys(&[("ew", "5"), ("e2", "0.05"), ("e2x", "501")]).is_err());
    assert!(keys(&[("ew", "5"), ("e2", "0.05"), ("e2x", "-1")]).is_err());
    // второй лот включён и без e2x — прежний путь, отпечаток прежний
    let old = keys(&[("ew", "5"), ("e2", "0.05")]).expect("e2");
    assert!(!exit_text(&old.exit).contains("e2x"));
    assert!(old.exit.split());
}

#[test]
fn lot2x_long_enters_only_after_price_goes_beyond_the_level_by_x() {
    // уровень 100,0; X = 10 bps → 100,10; лот 1 вошёл в 1 004 по 99,70; лот 1 закрыт в 9 000
    let mut ex = etape_cfg(100, 0);
    ex.e2_pm = 50;
    ex.e2x_bp = 10;
    let sg = esig(0, 100.0);
    let dx = lot2_dist(sg.lp, ex.e2x_bp * 10);
    assert_eq!(dx, px(100.0) / 1000, "10 bps от 100,0 = 0,10");
    let run = |ticks: Vec<Tick>, lot1_exit: i64| {
        lot2x_decision(
            &esrc(ticks),
            &esym(),
            Side::Long,
            &sg,
            &ex,
            (D + 1004, px(99.70)),
            D + lot1_exit,
            dx,
        )
    };
    // у уровня и за ним, но ближе X — лота 2 нет; за X — вход рыночный по ленте на T2 = 5 004: последняя сделка стороны ≤ T2
    let t = vec![
        et(1000, 99.70, false),  // сигнальная сделка (индекс 0)
        et(2000, 99.95, false),  // зона лимитки e2 — для e2x не повод
        et(3000, 100.02, false), // за уровнем, ближе X
        et(5000, 100.12, false), // за X → срабатывание
        et(5100, 100.30, false),
    ];
    let (dec, m, _) = run(t.clone(), 9000);
    assert_eq!(
        dec,
        Lot2Dec::Fill {
            ms: D + 5004,
            p0: px(100.12),
            immediate: false
        }
    );
    assert_eq!(m, D + 5000, "заявка сработала на сделке 5 000");
    // лот 1 закрыт раньше срабатывания — снято
    assert_eq!(run(t.clone(), 4000).0, Lot2Dec::Cancel);
    // закрыт на срабатывании: T2 = 5 004 не раньше выхода — снято
    assert_eq!(run(t, 5004).0, Lot2Dec::Cancel);
    // не дошла до L + X — снято по выходу лота 1
    let near = vec![
        et(1000, 99.70, false),
        et(2000, 99.95, false),
        et(3000, 100.09, false),
    ];
    assert_eq!(run(near, 9000).0, Lot2Dec::Cancel);
    // сделка стороны старше окна ленты — отказ, лот 1 остаётся полусделкой
    let stale = vec![
        et(1000, 99.70, false),
        et(2000, 99.95, false),
        et(3000, 100.20, true),
    ];
    assert_eq!(run(stale, 9000).0, Lot2Dec::Reject);
}

#[test]
fn lot2x_short_mirrors_long_in_the_negated_frame() {
    // шорт: уровень 100,0 в раме −100,0; X = 15 bps → цена ≤ 99,85; лот 1 вошёл по 100,30; сделки продавца-тейкера (bm = true)
    let mut ex = etape_cfg(100, 0);
    ex.e2_pm = 50;
    ex.e2x_bp = 15;
    let mut sg = esig(0, 100.0);
    sg.lp = -px(100.0);
    let dx = lot2_dist(sg.lp, ex.e2x_bp * 10);
    assert_eq!(dx, px(100.0) * 15 / 10_000, "dx > 0 и у шорта (|lp|)");
    let t = vec![
        et(1000, 100.30, true), // сигнальная сделка (индекс 0)
        et(2000, 100.05, true), // зона лимитки e2 у шорта (≤ 100,05) — не повод
        et(3000, 99.90, true),  // за уровнем, ближе X
        et(5000, 99.84, true),  // за X (≤ 99,85)
    ];
    let dec = lot2x_decision(
        &esrc(t),
        &esym(),
        Side::Short,
        &sg,
        &ex,
        (D + 1004, -px(100.30)),
        D + 9000,
        dx,
    )
    .0;
    assert_eq!(
        dec,
        Lot2Dec::Fill {
            ms: D + 5004,
            p0: -px(99.84),
            immediate: false
        }
    );
    // на 99,86 (дальше X от уровня нет) — лота 2 нет
    let none = vec![
        et(1000, 100.30, true),
        et(2000, 100.05, true),
        et(3000, 99.86, true),
    ];
    let dec = lot2x_decision(
        &esrc(none),
        &esym(),
        Side::Short,
        &sg,
        &ex,
        (D + 1004, -px(100.30)),
        D + 9000,
        dx,
    )
    .0;
    assert_eq!(dec, Lot2Dec::Cancel);
}

#[test]
fn e2x_end_to_end_second_lot_is_a_stop_order_not_a_limit_at_the_level() {
    // e2 (лимитка у уровня) входит на 99,95 в зоне; e2x = 5 bps (100,05) — на 100,06 за уровнем
    let ticks = [
        (0, 99.6, false),
        (10_000, 99.7, false), // сигнал
        (20_000, 99.95, false),
        (30_000, 100.02, false), // за уровнем, ближе X
        (40_000, 100.06, false), // за X
        (50_000, 85.0, true),
    ];
    let mut w = e2_world();
    w.ex.t_low_m = 50_000;
    w.ex.t_high_m = 60_000; // тейки далеко: выходы лотов — только стоп на 85,0
    let old = w.run(&ticks);
    let l2 = old.trades[0].lot2.as_ref().expect("e2: лот 2 на 99,95");
    assert_eq!((l2.entry_ms, l2.entry_px), (w.abs(20_004), px(99.95)));
    w.ex.e2x_bp = 5;
    let r = w.run(&ticks);
    assert_eq!(r.lot2, [0, 1, 0, 0]);
    let t = &r.trades[0];
    let l2 = t.lot2.as_ref().expect("e2x: лот 2 за уровнем");
    assert_eq!(
        (t.entry_ms, l2.entry_ms, l2.entry_px),
        (w.abs(10_004), w.abs(40_004), px(100.06))
    );
    assert_eq!((t.exit_ms, l2.exit_ms), (w.abs(50_000), w.abs(50_000)));
    // не дошла до X — лота 2 нет, лот 1 — полусделка
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.95, false),
        (30_000, 100.02, false),
        (50_000, 85.0, true),
    ]);
    assert_eq!(r.lot2, [0, 0, 1, 0]);
    assert!(r.trades[0].lot2.is_none());
}
