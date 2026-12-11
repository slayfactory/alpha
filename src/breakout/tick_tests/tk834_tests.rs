//! TK-834 (PS-1132, В-247): `xc` — выход срабатывает только на сделке стороны, противоположной заявке (шорт: продавец-агрессор, бид), `xp` — цена рыночного выхода к приходу
//! заявки (1 — последняя сделка стороны выхода ≤ приход, 2 — худшая из неё и последней противоположной). Оба по умолчанию 0 = выкл. (исход прежний).
//! Шорт: вход 100 в 1000 мс, жёсткий стоп 5 % (105), задержка выхода 200 мс, `xs = 1`; `bm = false` — покупатель-агрессор (аск), `bm = true` — продавец (бид).

use super::*;
use crate::breakout::fingerprint::exit_text;
use crate::breakout::params::{parse_variant, ExitCfg};
use crate::breakout::tick::{FillOpts, LevelCtx};

fn ex_x(latx: i64, xc: i64, xp: i64) -> ExitCfg {
    let mut ex = ex_test();
    ex.x_side = true;
    ex.lat_exit_ms = latx;
    ex.xc = xc;
    ex.xp = xp;
    ex
}

fn run(ticks: Vec<(i64, f64, bool)>, ex: &ExitCfg, lc: Option<LevelCtx>) -> TickOut {
    sim_fill(
        &mut stream(ticks),
        1000,
        -px(100.0),
        Side::Short,
        NATR,
        ex,
        FillOpts {
            lc,
            ..FillOpts::default()
        },
    )
}

fn last_px(o: &TickOut) -> i64 {
    o.legs.last().map(|l| l.px).expect("нога выхода")
}

/// Всплеск аска: покупатель 105,5 (2000 мс, за стопом 105) → срабатывание; продавец 104,0 (2050) — бид стопа не пересёк; покупатель 104,2 (2100); продавец 104,6 (2150, «свежее»
/// и выше последнего покупателя); приход заявки — 2200; первый покупатель после прихода — 104,5 (2250).
fn spike() -> Vec<(i64, f64, bool)> {
    vec![
        (1500, 100.2, false),
        (2000, 105.5, false),
        (2050, 104.0, true),
        (2100, 104.2, false),
        (2150, 104.6, true),
        (2250, 104.5, false),
        (2300, 104.3, true),
    ]
}

#[test]
fn xp_three_models_give_three_prices_and_arrival_time_for_1_and_2() {
    let o0 = run(spike(), &ex_x(200, 0, 0), None);
    assert_eq!((o0.kind, o0.exit_ms), (ExitKind::HardStop, 2250));
    assert_eq!(
        last_px(&o0),
        px(104.5),
        "xp = 0: первая сделка покупателя ≥ приход"
    );
    let o1 = run(spike(), &ex_x(200, 0, 1), None);
    assert_eq!(
        (o1.kind, o1.exit_ms),
        (ExitKind::HardStop, 2200),
        "время — приход"
    );
    assert_eq!(
        last_px(&o1),
        px(104.2),
        "xp = 1: последний покупатель ≤ приход"
    );
    let o2 = run(spike(), &ex_x(200, 0, 2), None);
    assert_eq!((o2.kind, o2.exit_ms), (ExitKind::HardStop, 2200));
    assert_eq!(
        last_px(&o2),
        px(104.6),
        "xp = 2: худшая для нас — продавец 104,6 выше покупателя 104,2"
    );
}

#[test]
fn xp_uses_a_print_before_the_trigger_and_the_print_at_the_arrival_moment() {
    // покупатель 104,9 в момент прихода (2200) — известен к приходу
    let t = vec![
        (1500, 100.2, false),
        (2000, 105.5, false),
        (2200, 104.9, false),
        (2300, 104.0, false),
    ];
    let o1 = run(t.clone(), &ex_x(200, 0, 1), None);
    assert_eq!((o1.exit_ms, last_px(&o1)), (2200, px(104.9)));
    let o0 = run(t, &ex_x(200, 0, 0), None);
    assert_eq!(
        (o0.exit_ms, last_px(&o0)),
        (2200, px(104.9)),
        "xp = 0: та же сделка"
    );
    // срабатывание — первая сделка стороны выхода после входа, предыдущей нет: цена — она сама (последняя сделка покупателя ≤ приход)
    let first = vec![(1100, 105.5, false), (1500, 104.0, false)];
    let o1 = run(first, &ex_x(200, 0, 1), None);
    assert_eq!((o1.exit_ms, last_px(&o1)), (1300, px(105.5)));
}

#[test]
fn xp_trigger_by_a_seller_print_with_a_stale_lower_buyer_print_takes_the_seller_price() {
    // xc = 4: срабатывает продавец 105,5 (2000); последний покупатель — 100,2 (1500), давно и ниже; приход — 2200, покупатель после прихода — 105,1
    let t = vec![
        (1500, 100.2, false),
        (2000, 105.5, true),
        (2300, 105.1, false),
    ];
    let o0 = run(t.clone(), &ex_x(200, 4, 0), None);
    assert_eq!(
        (o0.kind, o0.exit_ms, last_px(&o0)),
        (ExitKind::HardStop, 2300, px(105.1))
    );
    let o1 = run(t.clone(), &ex_x(200, 4, 1), None);
    assert_eq!(
        (o1.exit_ms, last_px(&o1)),
        (2200, px(100.2)),
        "xp = 1: устаревший покупатель — оптимистично"
    );
    let o2 = run(t, &ex_x(200, 4, 2), None);
    assert_eq!(
        (o2.exit_ms, last_px(&o2)),
        (2200, px(105.5)),
        "xp = 2: цена продавца"
    );
}

#[test]
fn xp_takes_before_arrival_fill_as_before_and_the_arrival_print_does_not_fill_takes() {
    // тейк 1 шорта — 99,5; продавец 99,4 внутри окна задержки (2100 < 2200) его исполняет; на 2200 — продавец 99,4 снова: тейк уже исполнен, а второй (99,0) не трогается
    let t = vec![
        (1500, 100.2, false),
        (2000, 105.5, false),
        (2100, 99.4, true),
        (2150, 104.0, false),
        (2300, 104.1, false),
    ];
    let o0 = run(t.clone(), &ex_x(200, 0, 0), None);
    let o1 = run(t.clone(), &ex_x(200, 0, 1), None);
    assert_eq!(
        (o0.takes, o1.takes),
        (1, 1),
        "тейк в окне задержки исполнен и при xp = 1"
    );
    assert_eq!(o1.legs.len(), 2);
    assert_eq!((o1.exit_ms, last_px(&o1)), (2200, px(104.0)));
    // тейк на сделке ровно в момент прихода (2200): заявка выхода приходит раньше — тейк не берётся при xp > 0, берётся при xp = 0
    let t2 = vec![
        (1500, 100.2, false),
        (2000, 105.5, false),
        (2200, 99.4, true),
        (2300, 104.1, false),
    ];
    assert_eq!(run(t2.clone(), &ex_x(200, 0, 0), None).takes, 1);
    assert_eq!(run(t2, &ex_x(200, 0, 1), None).takes, 0);
}

#[test]
fn xp_without_an_exit_side_print_since_entry_falls_back_to_the_first_one_after_arrival() {
    // единственная сделка до прихода — продавец; стороны выхода с входа не было → как xp = 0: первая сделка покупателя после прихода
    let t = vec![
        (2000, 105.5, true),
        (2300, 105.0, false),
        (2400, 104.0, false),
    ];
    for xp in [0, 1, 2] {
        let o = run(t.clone(), &ex_x(200, 4, xp), None);
        assert_eq!((o.exit_ms, last_px(&o)), (2300, px(105.0)), "xp = {xp}");
    }
}

#[test]
fn xc_stop_buyer_print_past_the_stop_does_not_exit_a_seller_print_does() {
    // покупатель 105,5 (2000) за стопом; продавец 104,0 (2100) — бид не пересёк; продавец 105,2 (2200) — пересёк; приход 2400; покупатель после — 104,6 (2450)
    let t = vec![
        (1500, 100.2, false),
        (2000, 105.5, false),
        (2100, 104.0, true),
        (2200, 105.2, true),
        (2300, 104.8, false),
        (2450, 104.6, false),
    ];
    let off = run(t.clone(), &ex_x(200, 0, 0), None);
    assert_eq!(
        (off.exit_ms, last_px(&off)),
        (2300, px(104.8)),
        "xc = 0: срабатывание на покупателе 2000, приход 2200"
    );
    let on = run(t.clone(), &ex_x(200, 4, 0), None);
    assert_eq!(
        (on.kind, on.exit_ms, last_px(&on)),
        (ExitKind::HardStop, 2450, px(104.6))
    );
    // без продавца за стопом — выхода нет вовсе
    let only_ask = vec![
        (1500, 100.2, false),
        (2000, 105.5, false),
        (2300, 105.9, false),
    ];
    assert_eq!(run(only_ask, &ex_x(200, 4, 0), None).kind, ExitKind::Forced);
    // xc = 3 (возврат и трейл) стоп не затрагивает: срабатывает на покупателе, как xc = 0
    let t3 = run(t, &ex_x(200, 3, 0), None);
    assert_eq!((t3.exit_ms, last_px(&t3)), (2300, px(104.8)));
}

/// Шорт: два тейка исполнены продавцами 99,4 и 98,0, трейл взведён (`a = r = 1 NATR = 0,5`): макс. в рамe −98 → стоп трейла на цене 98,5; безубыток — 100.
fn trail_cfg(latx: i64, xc: i64, xp: i64) -> ExitCfg {
    let mut ex = ex_x(latx, xc, xp);
    ex.a_m = 1000;
    ex.r_m = 1000;
    ex
}

fn trail_tape(rest: &[(i64, f64, bool)]) -> Vec<(i64, f64, bool)> {
    let mut t = vec![(1100, 99.4, true), (1200, 98.0, true)];
    t.extend_from_slice(rest);
    t
}

#[test]
fn xc_trail_buyer_print_above_the_trail_does_not_exit_a_seller_print_does() {
    // покупатель 98,6 (1300) выше стопа трейла 98,5; продавец 98,7 (1400) — бид выше; приход 1600 (latx = 200); покупатель после — 98,8 (1700)
    let t = trail_tape(&[
        (1300, 98.6, false),
        (1400, 98.7, true),
        (1500, 98.65, false),
        (1700, 98.8, false),
    ]);
    let off = run(t.clone(), &trail_cfg(0, 0, 0), None);
    assert_eq!(
        (off.kind, off.exit_ms, last_px(&off)),
        (ExitKind::Trail, 1300, px(98.6)),
        "xc = 0, latx = 0: покупатель-срабатывание исполняется сразу"
    );
    let on = run(t.clone(), &trail_cfg(200, 2, 0), None);
    assert_eq!(
        (on.kind, on.exit_ms, last_px(&on)),
        (ExitKind::Trail, 1700, px(98.8))
    );
    // xc = 1 (только возврат) трейл не затрагивает
    let one = run(t, &trail_cfg(0, 1, 0), None);
    assert_eq!((one.kind, one.exit_ms), (ExitKind::Trail, 1300));
}

#[test]
fn xc_marked_trail_leaves_the_unmarked_stop_active_on_exit_side_prints() {
    // покупатель 105,5 пересекает и трейл (98,5), и безубыток (100): xc = 2 — трейл не срабатывает, остаётся безубыток на той же сделке; xc = 6 — оба отложены до сделки продавца
    let t = trail_tape(&[
        (1300, 105.5, false),
        (1400, 100.5, true),
        (1500, 100.6, false),
    ]);
    let a = run(t.clone(), &trail_cfg(0, 0, 0), None);
    assert_eq!((a.kind, a.exit_ms), (ExitKind::Trail, 1300));
    let b = run(t.clone(), &trail_cfg(0, 2, 0), None);
    assert_eq!(
        (b.kind, b.exit_ms, last_px(&b)),
        (ExitKind::BreakEven, 1300, px(105.5))
    );
    let c = run(t, &trail_cfg(0, 6, 0), None);
    assert_eq!(
        (c.kind, c.exit_ms, last_px(&c)),
        (ExitKind::Trail, 1500, px(100.6)),
        "продавец 100,5 (1400) срабатывает, исполняет покупатель 1500"
    );
}

fn rt_lc() -> LevelCtx {
    LevelCtx {
        lp: -px(100.0),
        far: -px(100.0),
        rng: None,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: None,
        pre: None,
        tk_ext: None,
        ext24: 0,
        l2s_ms: None,
        s1_end: None,
        sk: Default::default(),
        ps: 0,
        lv: [0; 8],
        lv_n: 0,
        rm_tk: 0,
        lot2: false,
        xd_ms: None,
        xbe_ms: None,
    }
}

fn rt_cfg(latx: i64, xc: i64) -> ExitCfg {
    let mut ex = ex_x(latx, xc, 0);
    ex.rt_f_pm = 200; // порог возврата 100,0 + 0,2 % = 100,2
    ex.rt_s = 1; // выдержка 1 с
    ex
}

/// Касание 99,7 (1100); продавец 100,3 (2000) за порогом — старт выдержки; покупатель 100,0 (2400) ниже порога — при `xc = 0` сбрасывает выдержку; продавец 100,4 (3100);
/// покупатель 100,5 (3200); продавец 100,6 (4200); покупатель 100,7 (4300).
fn rt_tape() -> Vec<(i64, f64, bool)> {
    vec![
        (1100, 99.7, true),
        (2000, 100.3, true),
        (2400, 100.0, false),
        (3100, 100.4, true),
        (3200, 100.5, false),
        (4200, 100.6, true),
        (4300, 100.7, false),
    ]
}

#[test]
fn xc_return_buyer_prints_neither_reset_nor_start_the_hold_timer() {
    let off = run(rt_tape(), &rt_cfg(0, 0), Some(rt_lc()));
    assert_eq!(
        (off.kind, off.exit_ms),
        (ExitKind::Return, 4300),
        "xc = 0: покупатель 100,0 сбросил выдержку на 3100 → хватило к 4200"
    );
    let on = run(rt_tape(), &rt_cfg(0, 1), Some(rt_lc()));
    assert_eq!(
        (on.kind, on.exit_ms, last_px(&on)),
        (ExitKind::Return, 3200, px(100.5)),
        "xc = 1: выдержка с 2000 идёт, 3100 — 1,1 с"
    );
    // покупатель за порогом выдержку не запускает: лента только из покупателей за порогом — возврата нет
    let asks = vec![
        (1100, 99.7, true),
        (2000, 100.3, false),
        (4000, 100.4, false),
        (5000, 100.5, false),
    ];
    assert_eq!(
        run(asks.clone(), &rt_cfg(0, 1), Some(rt_lc())).kind,
        ExitKind::Forced
    );
    assert_eq!(
        run(asks, &rt_cfg(0, 0), Some(rt_lc())).kind,
        ExitKind::Return,
        "xc = 0: покупатель 100,3 запускает выдержку"
    );
    // xc = 6 (трейл и стоп) возврат не затрагивает
    let six = run(rt_tape(), &rt_cfg(0, 6), Some(rt_lc()));
    assert_eq!((six.kind, six.exit_ms), (ExitKind::Return, 4300));
}

#[test]
fn keys_default_off_validate_and_fingerprint_only_when_on() {
    let (_, p0) = parse_variant("x ew=5").expect("разбор");
    assert_eq!((p0.exit.xc, p0.exit.xp), (0, 0));
    let d0 = exit_text(&p0.exit);
    assert!(
        !d0.contains("xc: ") && !d0.contains("xp: "),
        "выключено — полей нет в отпечатке"
    );
    let (_, z) = parse_variant("x ew=5 xc=0 xp=0").expect("разбор");
    assert_eq!(exit_text(&z.exit), d0, "явные нули — тот же отпечаток");
    let (_, p) = parse_variant("x ew=5 xc=7 xp=2").expect("разбор");
    assert_eq!((p.exit.xc, p.exit.xp), (7, 2));
    let d = exit_text(&p.exit);
    assert!(d.contains("xc: 7") && d.contains("xp: 2"));
    for bad in ["x xc=8", "x xc=-1", "x xp=3", "x xp=-1"] {
        assert!(parse_variant(bad).is_err(), "{bad}");
    }
    // минутный движок ключи отвергает
    for line in ["x xc=1", "x xp=2"] {
        let (_, q) = parse_variant(line).expect("разбор");
        assert!(
            crate::breakout::cli::reject_tick_only(&q, line).is_err(),
            "{line}"
        );
    }
}
