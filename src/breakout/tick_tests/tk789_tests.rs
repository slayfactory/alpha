//! Тесты TK-789 (P-42 §13.88, защиты от стопа 4 %): `lt` — непрерывное время в убытке до касания уровня; `av`/`aw` — уход против от лучшей цены окна
//! до касания; `sx`/`sxk`/`sxw` — ситуационный стоп TK-786 (далеко от экстремума 24 ч и закрытие 1-с бара дальше `sxk`·NATR против в первые `sxw` мин).
//! Шорт: вход 100 в 1000 мс, уровень 99,7 (касание — сделка ≤ 99,7), NATR 0,5 % (1 NATR = 0,5).

use super::*;
use crate::breakout::fingerprint::exit_text;
use crate::breakout::params::{parse_variant, ExitCfg};
use crate::breakout::tick::{FillOpts, LevelCtx};

fn short_lc(ticks: Vec<(i64, f64, bool)>, ex: &ExitCfg, low24: f64) -> TickOut {
    let lc = LevelCtx {
        lp: -px(99.7),
        far: -px(99.9),
        rng: None,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: None,
        pre: None,
        tk_ext: None,
        ext24: if low24 > 0.0 { -px(low24) } else { 0 },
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
    };
    sim_fill(
        &mut stream(ticks),
        1000,
        -px(100.0),
        Side::Short,
        NATR,
        ex,
        FillOpts {
            lc: Some(lc),
            ..FillOpts::default()
        },
    )
}

#[test]
fn guard_keys_parse_validate_default_off_and_keep_the_params_debug_string() {
    let (_, p0) = parse_variant("x ew=5").expect("разбор");
    let e = &p0.exit;
    assert_eq!(
        (e.lt_min, e.av_bps, e.aw_s, e.sx_pm, e.sxk_m, e.sxw_min),
        (0, 0, 60, 0, 3000, 10)
    );
    assert!(!e.guard_opts() && !e.level_opts());
    let d0 = exit_text(e);
    for f in ["lt_min", "av_bps", "aw_s", "sx_pm", "sxk_m", "sxw_min"] {
        assert!(
            !d0.contains(f),
            "выключено — поля нет в Debug (meta.json прежний): {f}"
        );
    }
    let (_, p) = parse_variant("x lt=15").expect("разбор");
    assert!(p.exit.guard_opts() && p.exit.level_opts());
    assert!(exit_text(&p.exit).ends_with("lt_min: 15 }"));
    let (_, p) = parse_variant("x av=150 aw=30").expect("разбор");
    assert!(exit_text(&p.exit).ends_with("av_bps: 150, aw_s: 30 }"));
    let (_, p) = parse_variant("x sx=10").expect("разбор");
    assert!(exit_text(&p.exit).ends_with("sx_pm: 10000, sxk_m: 3000, sxw_min: 10 }"));
    for bad in [
        "x lt=-1",
        "x av=-5",
        "x av=100 aw=0",
        "x sx=10 sxk=0",
        "x sx=10 sxw=0",
    ] {
        assert!(parse_variant(bad).is_err(), "{bad}");
    }
    let (_, p) = parse_variant("x lt=5").expect("разбор");
    assert!(
        crate::breakout::cli::reject_tick_only(&p, "x lt=5").is_err(),
        "минутный движок отвергает"
    );
}

#[test]
fn lt_exits_after_t_minutes_of_continuous_loss_before_touch_and_resets_on_profit() {
    let mut ex = ex_test();
    ex.lt_min = 1;
    // убыток с 2000 мс непрерывно → выход на первой сделке не раньше 62 000
    let t = vec![
        (2_000, 100.1, false),
        (61_999, 100.3, false),
        (62_000, 100.2, false),
        (63_000, 100.2, false),
    ];
    let out = short_lc(t, &ex, 0.0);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::LossTime, 62_000));
    assert_eq!(out.kind.name(), "lt");
    // сделка по входу (не убыток) обнуляет отсчёт: новый отрезок с 31 000 → выход в 91 000
    let t = vec![
        (2_000, 100.1, false),
        (30_000, 100.0, false),
        (31_000, 100.2, false),
        (90_999, 100.2, false),
        (91_000, 100.2, false),
    ];
    let out = short_lc(t, &ex, 0.0);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::LossTime, 91_000));
    // касание уровня — правило не действует
    let t = vec![
        (2_000, 99.7, false),
        (3_000, 100.1, false),
        (70_000, 100.2, false),
    ];
    let out = short_lc(t, &ex, 0.0);
    assert_eq!(out.kind, ExitKind::Forced);
}

#[test]
fn av_exits_on_adverse_move_from_window_best_before_touch_only() {
    let mut ex = ex_test();
    ex.av_bps = 100; // 1,00 при входе 100
    ex.aw_s = 60;
    // лучшая цена окна 99,8 (2000), 50 000: 100,81 − 99,8 = 1,01 ≥ 1,00 → выход
    let t = vec![
        (2_000, 99.8, false),
        (30_000, 100.5, false),
        (50_000, 100.81, false),
    ];
    let out = short_lc(t, &ex, 0.0);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Adverse, 50_000));
    assert_eq!(out.kind.name(), "av");
    // лучшая цена вышла из окна 60 с — хода нет
    let t = vec![(2_000, 99.8, false), (70_000, 100.81, false)];
    assert_eq!(short_lc(t, &ex, 0.0).kind, ExitKind::Forced);
    // 0,99 — меньше порога
    let t = vec![(2_000, 99.8, false), (50_000, 100.79, false)];
    assert_eq!(short_lc(t, &ex, 0.0).kind, ExitKind::Forced);
    // после касания не действует
    let t = vec![(2_000, 99.7, false), (50_000, 100.9, false)];
    assert_eq!(short_lc(t, &ex, 0.0).kind, ExitKind::Forced);
}

#[test]
fn ax_exits_when_price_moves_x_percent_against_entry_before_touch_only() {
    let (_, p) = parse_variant("x ax=1.5").expect("разбор");
    assert_eq!(p.exit.ax_pm, 1500);
    assert!(p.exit.guard_opts() && exit_text(&p.exit).ends_with("ax_pm: 1500 }"));
    assert!(parse_variant("x ax=-1").is_err());
    let mut ex = ex_test();
    ex.ax_pm = 1000; // 1 % → 101,0
    let t = vec![
        (2_000, 99.8, false),
        (3_000, 100.99, false),
        (4_000, 101.0, false),
        (5_000, 101.5, false),
    ];
    let out = short_lc(t, &ex, 0.0);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::AgainstEntry, 4_000));
    assert_eq!(out.kind.name(), "ax");
    // после касания не действует
    let t = vec![(2_000, 99.7, false), (4_000, 101.5, false)];
    assert_eq!(short_lc(t, &ex, 0.0).kind, ExitKind::Forced);
}

#[test]
fn sx_exits_on_one_second_close_beyond_k_natr_in_window_only_when_far_from_24h_low() {
    let mut ex = ex_test();
    ex.sx_pm = 10_000; // 10 %
    ex.sxk_m = 3000; // 3 NATR = 1,5 → закрытие 1-с бара > 101,5
    ex.sxw_min = 10;
    let path = |t0: i64| {
        vec![
            (t0, 101.6, false),
            (t0 + 400, 101.4, false), // закрытие секунды 101,4 — не дальше порога
            (t0 + 1_100, 101.0, false),
            (t0 + 2_000, 101.7, false), // закрытие следующей — 101,0; этой — 101,7
            (t0 + 3_000, 101.2, false), // первая сделка следующей секунды → выход
            (t0 + 4_000, 101.2, false),
        ]
    };
    // минимум 24 ч 90: 100 ≥ 90 · 1,1 = 99 — контекст «далеко»
    let out = short_lc(path(5_000), &ex, 90.0);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Situational, 8_000));
    assert_eq!(out.kind.name(), "sx");
    // минимум 24 ч 95: 100 < 104,5 — ключ не действует
    assert_eq!(short_lc(path(5_000), &ex, 95.0).kind, ExitKind::Forced);
    // нет данных 24 ч — не действует
    assert_eq!(short_lc(path(5_000), &ex, 0.0).kind, ExitKind::Forced);
    // бар закрылся позже окна 10 мин от входа — не действует
    assert_eq!(short_lc(path(601_000), &ex, 90.0).kind, ExitKind::Forced);
}
