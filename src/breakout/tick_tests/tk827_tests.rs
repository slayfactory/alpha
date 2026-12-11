//! TK-827 (В-242, управление позицией): `rnt` — цель у круглого, `rns` — якорь трейла за пройденным круглым, `lvs` — за пройденным уровнем; сетка gd2 на целых e8;
//! все три по умолчанию 0 = выкл. (исход прежний). Шорт: вход 100 (или 0,56), NATR 0,5 %, ступени 2 × 25 %, остаток 50 % уходит безубытком или якорем.

use super::*;
use crate::breakout::fingerprint::exit_text;
use crate::breakout::params::{parse_variant, ExitCfg};
use crate::breakout::tick::{
    beyond_levels, grid_step, level_anchor, round_above, round_anchor, round_below, round_ceil,
    snap_take, FillOpts, LevelCtx,
};

fn run(entry: f64, ticks: Vec<(i64, f64, bool)>, ex: &ExitCfg, lc: Option<LevelCtx>) -> TickOut {
    sim_fill(
        &mut stream(ticks),
        1000,
        -px(entry),
        Side::Short,
        NATR,
        ex,
        FillOpts {
            lc,
            ..FillOpts::default()
        },
    )
}

fn lc_with(lp: f64, lv: &[f64]) -> LevelCtx {
    let mut a = [0i64; 8];
    for (i, &x) in lv.iter().enumerate() {
        a[i] = -px(x);
    }
    LevelCtx {
        lp: -px(lp),
        far: -px(lp),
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
        lv: a,
        lv_n: lv.len() as u8,
        rm_tk: 0,
        lot2: false,
        xd_ms: None,
        xbe_ms: None,
    }
}

#[test]
fn grid_gd2_has_two_significant_digits_on_e8_integers() {
    // (цена, круглое не выше, круглое выше) — e8
    let cases: [(i64, i64, i64); 6] = [
        (980_000, 980_000, 990_000),                                // 0,0098
        (53_721_000, 53_000_000, 54_000_000),                       // 0,53721
        (100_000_000, 100_000_000, 110_000_000),                    // 1,0
        (999_000_000, 990_000_000, 1_000_000_000),                  // 9,99 → 9,9 / 10
        (12_345_000_000, 12_000_000_000, 13_000_000_000),           // 123,45 → 120 / 130
        (9_999_900_000_000, 9_900_000_000_000, 10_000_000_000_000), // 99 999 → 99 000 / 100 000
    ];
    for (p, lo, hi) in cases {
        assert_eq!((round_below(p), round_above(p)), (lo, hi), "p = {p}");
        assert_eq!(round_below(lo), lo);
        assert_eq!(round_ceil(lo), lo);
        assert_eq!(round_ceil(lo + 1), hi);
        assert!(lo <= p && p < hi);
    }
    assert_eq!(grid_step(53_721_000), 1_000_000);
    assert_eq!((round_below(0), round_above(-5), round_ceil(0)), (0, 0, 0));
    // одна-две цифры e8: шаг 1, сетка — все целые
    assert_eq!(
        (round_below(7), round_above(7), round_below(95)),
        (7, 8, 95)
    );
}

#[test]
fn snap_take_moves_a_take_to_just_before_the_round_number_within_0_3_percent() {
    // шорт, рама отрицательная: тейк 0,5395 → круглое 0,54, цена перед ним 0,54·1,001 = 0,54054
    let v = snap_take(-1, -53_950_000, 100).expect("есть круглое");
    assert_eq!(v, -54_054_000);
    // круглого в окне 0,3 % нет: 0,545 → ближайшее 0,55, перенос на 1 % — не применяется
    assert_eq!(snap_take(-1, -54_500_000, 100), None);
    // rnt = 0 — правило выключено
    assert_eq!(snap_take(-1, -53_950_000, 0), None);
    // лонг зеркально: тейк 0,5405 выше круглого 0,54 → 0,54·(1 − 0,001) = 0,53946 (перед круглым)
    assert_eq!(snap_take(1, 54_050_000, 100), Some(53_946_000));
    assert_eq!(snap_take(1, 54_500_000, 100), None);
}

#[test]
fn rnt_moves_the_take_before_the_round_number_and_leaves_other_takes() {
    let mut ex = ex_test();
    // ступени: 99,5 (круглого в 0,3 % нет) и 99,0 → 99·1,001 = 99,099
    let ticks = vec![
        (2_000, 99.6, false),
        (3_000, 99.4, false),
        (4_000, 99.09, false),
        (5_000, 100.5, false),
    ];
    let base = run(100.0, ticks.clone(), &ex, None);
    assert_eq!(base.takes, 1);
    assert_eq!(base.legs.len(), 2, "тейк 1 и остаток по безубытку");
    ex.rnt_pm = 100;
    let out = run(100.0, ticks, &ex, None);
    assert_eq!(
        out.takes, 2,
        "99,09 ≤ 99,099 — второй тейк исполнен перед круглым 99"
    );
    assert_eq!(out.legs[0].px, px(99.5));
    assert_eq!(out.legs[1].px, px(99.099));
    assert!(out.legs[1].maker);
    assert_eq!(out.kind, ExitKind::BreakEven);
}

#[test]
fn rns_anchors_the_stop_behind_the_passed_round_number_only_in_profit() {
    let mut ex = ex_test();
    ex.rns_pm = 1000; // 1 %
                      // вход 0,56; цена 0,5396 прошла 0,54 на ≥ 0,05 % → якорь 0,54·1,01 = 0,5454; 0,546 выше якоря → выход `rn`
    let ticks = vec![(2_000, 0.5396, false), (3_000, 0.546, false)];
    let out = run(0.56, ticks.clone(), &ex, None);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::RoundAnchor, 3_000));
    assert_eq!(out.kind.name(), "rn");
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(0.546)));
    // без ключа — стоп безубытка на входе, тот же ход до конца ленты
    let off = run(0.56, ticks, &ex_test(), None);
    assert_eq!(off.kind, ExitKind::Forced);
    // круглое 0,56 пройдено на 0,0594: якорь 0,5656 выше входа — не взводится (всегда в плюсе)
    let ticks = vec![(2_000, 0.5594, false), (3_000, 0.564, false)];
    assert_eq!(run(0.56, ticks, &ex, None).kind, ExitKind::Forced);
}

#[test]
fn round_anchor_and_level_anchor_arithmetic() {
    // шорт: 0,5396 → круглое 0,54, якорь −0,5454 в рамe
    assert_eq!(round_anchor(-1, -53_960_000, 1000), -54_540_000);
    // цена не прошла 0,54 на 0,05 % (0,53975 > 0,54·0,9995 = 0,53973): ближайшее пройденное — 0,55
    assert_eq!(round_anchor(-1, -53_975_000, 1000), -55_550_000);
    // лонг зеркально: цена 0,5406 прошла 0,54 на ≥ 0,05 % → якорь 0,54·(1 − 0,01)
    assert_eq!(round_anchor(1, 54_060_000, 1000), 53_460_000);
    assert_eq!(round_anchor(-1, 0, 1000), i64::MIN);
    // уровень −0,55 в рамe: цена −0,5446 прошла → якорь −0,5555; не прошла (−0,54999) — нет
    assert_eq!(level_anchor(-55_000_000, -54_460_000, 1000), -55_550_000);
    assert_eq!(level_anchor(-55_000_000, -54_999_000, 1000), i64::MIN);
    assert_eq!(level_anchor(0, 1, 1000), i64::MIN);
}

#[test]
fn lvs_anchors_the_stop_behind_a_passed_level_and_ignores_none() {
    let mut ex = ex_test();
    ex.lvs_pm = 1000;
    // уровни ниже входа 0,55 и 0,52; цена 0,5446 прошла 0,55 → якорь 0,5555, 0,556 — выход `lv`
    let ticks = vec![(2_000, 0.5446, false), (3_000, 0.556, false)];
    let lc = lc_with(0.56, &[0.55, 0.52]);
    let out = run(0.56, ticks.clone(), &ex, Some(lc));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::LevelAnchor, 3_000));
    assert_eq!(out.kind.name(), "lv");
    // без уровней (0) — якоря нет
    assert_eq!(
        run(0.56, ticks.clone(), &ex, Some(lc_with(0.56, &[]))).kind,
        ExitKind::Forced
    );
    // ключ выключен — уровни игнорируются
    assert_eq!(
        run(
            0.56,
            ticks.clone(),
            &ex_test(),
            Some(lc_with(0.56, &[0.55]))
        )
        .kind,
        ExitKind::Forced
    );
    // девять уровней: массив держит 8
    let nine: Vec<f64> = (1..=8).map(|i| 0.56 - 0.001 * f64::from(i)).collect();
    assert_eq!(lc_with(0.56, &nine).lv_n, 8);
}

#[test]
fn beyond_levels_takes_the_eight_nearest_alive_levels_beyond_the_level_price() {
    let lvl = |born: u32, end: u32, p: f64| Level {
        born,
        end,
        segs: vec![(0, px(p))],
        first_bar: 0,
        mem: Vec::new(),
        src: 0,
        why: 0,
        fresh: Vec::new(),
        ext: Vec::new(),
    };
    // сам уровень и уровень выше по цене — не «за уровнем» по ходу шорта
    let mut v = vec![lvl(0, u32::MAX, 0.56), lvl(0, u32::MAX, 0.57)];
    for i in 1..=9 {
        v.push(lvl(0, u32::MAX, 0.56 - 0.01 * f64::from(i)));
    }
    v.push(lvl(0, 50, 0.555)); // умер до минуты 100
    v.push(lvl(200, u32::MAX, 0.554)); // ещё не родился
    let (a, n) = beyond_levels(&v, -1, -px(0.56), 100);
    assert_eq!(n, 8);
    // по возрастанию в рамe: ближайший к 0,56 — 0,55 первым, дальше 0,54 … 0,48; 0,47 отброшен
    assert_eq!(a[0], -px(0.55));
    assert_eq!(a[7], -px(0.48));
    assert!(a.windows(2).all(|w| w[0] < w[1]));
    let (_, n0) = beyond_levels(&v[..2], -1, -px(0.56), 100);
    assert_eq!(n0, 0);
    let (b, n1) = beyond_levels(&v[..3], -1, -px(0.56), 100);
    assert_eq!((n1, b[0], b[1]), (1, -px(0.55), 0));
}

#[test]
fn keys_default_off_validate_and_fingerprint_only_when_on() {
    let (_, p0) = parse_variant("x ew=5").expect("разбор");
    let e = &p0.exit;
    assert_eq!((e.rnt_pm, e.rns_pm, e.lvs_pm), (0, 0, 0));
    assert!(!e.pos_tools_opts());
    let d0 = exit_text(e);
    for f in ["rnt_pm", "rns_pm", "lvs_pm"] {
        assert!(!d0.contains(f), "выключено — поля нет в отпечатке: {f}");
    }
    // явные нули — тот же отпечаток
    let (_, z) = parse_variant("x ew=5 rnt=0 rns=0 lvs=0").expect("разбор");
    assert_eq!(exit_text(&z.exit), d0);
    let (_, p) = parse_variant("x ew=5 rnt=100 rns=300 lvs=300").expect("разбор");
    assert_eq!(
        (p.exit.rnt_pm, p.exit.rns_pm, p.exit.lvs_pm),
        (100, 300, 300)
    );
    assert!(p.exit.pos_tools_opts() && p.exit.lvl_exit_opts());
    let d = exit_text(&p.exit);
    assert!(d.contains("rnt_pm: 100") && d.contains("rns_pm: 300") && d.contains("lvs_pm: 300"));
    for bad in ["x rnt=-1", "x rns=1001", "x lvs=-5"] {
        assert!(parse_variant(bad).is_err(), "{bad}");
    }
    let (_, q) = parse_variant("x rnt=100").expect("разбор");
    assert!(
        crate::breakout::cli::reject_tick_only(&q, "x rnt=100").is_err(),
        "минутный движок отвергает"
    );
}
