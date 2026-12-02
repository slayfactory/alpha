//! TK-832 (В-246, «перепробой после закола»): ключи `sw`, `swr`, `swd`, `swt` — прокол ближнего уровня не убивает сетап, а открывает окно возврата;
//! случаи (б) / (в) / (а), срок возврата, глубина, цена перепробоя, второй закол, `sw = 0` — как R2. Мир: лонг, уровень пивотов (100,05 первый, 100,0 ближний).

use super::*;
use crate::breakout::levels::{build_levels_far, pivot_minutes};
use crate::breakout::tests::HB;
use crate::breakout::tick::Cand;

/// Мир: часовые бары пивотов — 100,05 (бар 1, первый и самый дальний по ходу пробоя) и 100,0 (бар 5, ближний, цена уровня при `lm = 1`); уровень рождён на `BORN`.
/// Дальше шумовая полоса 99,0 ± 0,1 (NATR около 0,2 %).
fn world() -> Cols {
    let mut c = flat(HB * 60 + 3000, 90.0);
    let hs = [99.0, 100.05, 99.0, 98.0, 99.0, 100.0, 99.0, 98.5];
    for (i, h) in hs.iter().enumerate() {
        let b = (HB + i) * 60;
        let close = h - 0.4;
        for m in b..b + 60 {
            set(&mut c, m, close, close, close, close);
        }
        set(&mut c, b, close, *h, h - 0.5, close);
    }
    for m in BORN..BORN + 700 {
        set(&mut c, m, 99.0, 99.1, 98.9, 99.0);
    }
    c
}

const TP: usize = BORN + 100;

/// Закол на минуте `TP`: максимум `e`, закрытие ниже уровня; дальше цена держится у 99,9 (в зоне входа любого уровня 100,0…100,3) до конца окна.
fn sweep_world(e: f64, ret_gap: usize) -> Cols {
    let mut c = world();
    set(&mut c, TP, 99.5, e, 99.5, 99.9);
    for m in TP + 1..BORN + 600 {
        let up = m >= TP + ret_gap;
        // до возврата — закрытия выше ближнего уровня; с возврата — 99,9
        if up {
            set(&mut c, m, 99.9, 99.95, 99.85, 99.9);
        } else {
            set(&mut c, m, 100.1, 100.2, 100.05, 100.1);
        }
    }
    c
}

fn params(keys: &[(&str, &str)]) -> Params {
    let mut p = lv_params();
    for (k, v) in [("lm", "1"), ("pp", "1")].iter().chain(keys) {
        p.set(k, v).expect("ключ");
    }
    p.validate().expect("проверка");
    p
}

/// Кандидаты строго после минуты прокола `t0`: обычный пробой на самой минуте прокола — поведение R2 (`pp` убивает уровень со следующей минуты), его не считаем.
fn cands_from(c: Cols, p: &Params, side: Side, t0: usize) -> Vec<Cand> {
    let s = sym(c);
    let lv = build_levels_far(&s, &p.sig.lv, side);
    let mut cs = Vec::new();
    candidates(&s, &lv, &p.sig, side, &mut cs);
    cs.retain(|c| c.t as usize > t0);
    cs
}

fn cands(c: Cols, p: &Params, side: Side) -> Vec<Cand> {
    cands_from(c, p, side, TP)
}

fn mirror(c: &Cols) -> Cols {
    let mut m = c.clone();
    for i in 0..c.o.len() {
        if c.o[i] != 0 {
            m.o[i] = px(200.0) - c.o[i];
            m.h[i] = px(200.0) - c.l[i];
            m.l[i] = px(200.0) - c.h[i];
            m.c[i] = px(200.0) - c.c[i];
        }
    }
    m
}

#[test]
fn sw_off_is_r2_and_keys_parse() {
    let p = params(&[]);
    assert_eq!(
        (p.sig.sw, p.sig.swr, p.sig.swd_m, p.sig.swt),
        (0, 60, 2000, 0)
    );
    let q = params(&[("sw", "6"), ("swr", "30"), ("swd", "1.5"), ("swt", "1")]);
    assert_eq!(
        (q.sig.sw, q.sig.swr, q.sig.swd_m, q.sig.swt),
        (6, 30, 1500, 1)
    );
    // закол (в), но sw = 0: после прокола уровень мёртв — кандидатов нет
    let cs = cands(sweep_world(100.08, 1), &p, Side::Long);
    assert!(cs.is_empty(), "{cs:?}");
    // ключи не меняют отпечаток при sw = 0
    let mut off = params(&[]);
    off.sig.swr = 30;
    assert_eq!(fingerprint(&off), fingerprint(&p));
}

#[test]
fn case_v_returns_in_time_and_enters_at_extreme() {
    let p = params(&[("sw", "2")]);
    let cs = cands(sweep_world(100.08, 1), &p, Side::Long);
    assert!(!cs.is_empty());
    for c in &cs {
        assert_eq!(c.sw.case, 2);
        assert_eq!(c.lp, px(100.08), "зона входа строится от экстремума закола");
        assert_eq!(c.sw.e, px(100.08));
        assert_eq!((c.sw.tp as usize, c.sw.tr as usize), (TP, TP + 1));
        assert!(c.t as usize > TP + 1, "кандидат — после минуты возврата");
    }
    assert_eq!(cs[0].t as usize, TP + 2);
    // глубина — тысячные NATR минуты прокола: 0,03 % / ≈ 0,2 % NATR
    assert!(
        cs[0].sw.depth_m > 0 && cs[0].sw.depth_m < 500,
        "{:?}",
        cs[0].sw
    );
}

#[test]
fn return_after_swr_means_no_entry() {
    // возврат на 4-й минуте после прокола
    let c = || sweep_world(100.08, 4);
    assert!(cands(c(), &params(&[("sw", "2"), ("swr", "3")]), Side::Long).is_empty());
    let cs = cands(c(), &params(&[("sw", "2"), ("swr", "4")]), Side::Long);
    assert_eq!(cs[0].t as usize, TP + 5);
    assert_eq!(cs[0].sw.tr as usize, TP + 4);
}

#[test]
fn depth_over_swd_kills_the_setup() {
    // 100,18: 0,13 % за дальним членом (100,05) — около 0,6 NATR минуты прокола; зона входа от 100,18 (0,3 % вниз) держит цену 99,9
    let c = || sweep_world(100.18, 1);
    assert!(cands(c(), &params(&[("sw", "2"), ("swd", "0.5")]), Side::Long).is_empty());
    let cs = cands(c(), &params(&[("sw", "2"), ("swd", "1")]), Side::Long);
    assert!(!cs.is_empty());
    assert!(
        cs[0].sw.depth_m > 300 && cs[0].sw.depth_m < 1000,
        "{:?}",
        cs[0].sw
    );
}

#[test]
fn masks_pick_the_case() {
    // 100,04: заход за ближний (100,0) и не за первый (100,05) — случай (б)
    let b = || sweep_world(100.04, 1);
    let cs = cands(b(), &params(&[("sw", "1")]), Side::Long);
    assert!(!cs.is_empty() && cs.iter().all(|c| c.sw.case == 1 && c.lp == px(100.04)));
    assert!(cands(b(), &params(&[("sw", "2")]), Side::Long).is_empty());
    assert!(cands(b(), &params(&[("sw", "4")]), Side::Long).is_empty());
    assert_eq!(
        cands(b(), &params(&[("sw", "7")]), Side::Long)[0].sw.case,
        1
    );
    // 100,08: за первым — случай (в); (б) его не берёт
    let v = || sweep_world(100.08, 1);
    assert!(cands(v(), &params(&[("sw", "1")]), Side::Long).is_empty());
    // (а) в 5 = 1 | 4: экстремум без пивота — случая нет
    assert!(cands(v(), &params(&[("sw", "5")]), Side::Long).is_empty());
    assert_eq!(
        cands(v(), &params(&[("sw", "7")]), Side::Long)[0].sw.case,
        2
    );
}

#[test]
fn near_level_when_swt_is_one() {
    let cs = cands(
        sweep_world(100.08, 1),
        &params(&[("sw", "2"), ("swt", "1")]),
        Side::Long,
    );
    assert!(!cs.is_empty());
    assert!(cs.iter().all(|c| c.lp == px(100.0) && c.sw.e == px(100.08)));
}

#[test]
fn second_pierce_kills_the_reborn_level() {
    let mut c = sweep_world(100.08, 1);
    let t2 = TP + 40;
    set(&mut c, t2, 99.9, 100.3, 99.9, 99.9);
    let cs = cands(c, &params(&[("sw", "2")]), Side::Long);
    assert!(!cs.is_empty());
    assert!(
        cs.iter().all(|c| (c.t as usize) <= t2),
        "после второго прокола кандидатов нет"
    );
    // и нового заола не рождает: уровень один раз
    assert!(cs.iter().all(|c| c.sw.e == px(100.08)));
}

#[test]
fn short_side_mirrors_long() {
    let p = params(&[("sw", "7")]);
    let l = cands(sweep_world(100.08, 1), &p, Side::Long);
    let s = cands(mirror(&sweep_world(100.08, 1)), &p, Side::Short);
    assert!(!l.is_empty());
    let key = |v: &[Cand]| v.iter().map(|c| (c.t, c.sw.case)).collect::<Vec<_>>();
    assert_eq!(key(&l), key(&s));
    // глубина — доля цены: зеркало сдвигает цену на ≈ 2 %, допуск 5 %
    for (a, b) in l.iter().zip(&s) {
        let (a, b) = (i64::from(a.sw.depth_m), i64::from(b.sw.depth_m));
        assert!((a - b).abs() * 20 <= a, "{a} {b}");
    }
    // цена в раме шорта — минус настоящая
    assert_eq!(s[0].lp, -(px(200.0) - px(100.08)));
}

/// Случай (а): экстремум закола — максимум часового бара `HB + 8` (пивот при `k = 1`, откат ≥ 0,3 % в баре `HB + 9`); сигналы — только с подтверждения пивота.
#[test]
fn case_a_waits_for_the_pivot_confirmation() {
    let mut c = world();
    let tp = (HB + 8) * 60 + 5;
    set(&mut c, tp, 99.5, 100.08, 99.5, 99.9);
    for m in tp + 1..BORN + 600 {
        set(&mut c, m, 99.9, 99.95, 99.85, 99.9);
    }
    // откат внутри бара HB + 9: low 99,5 ≤ 100,08 · 0,997
    set(&mut c, (HB + 9) * 60 + 5, 99.9, 99.95, 99.5, 99.9);
    let p = params(&[("sw", "4")]);
    let s = sym(c.clone());
    let pv = pivot_minutes(&s, &p.sig.lv, Side::Long);
    let (_, conf) = pv[&((HB + 8) as u32, px(100.08))];
    assert_eq!(conf as usize, (HB + 10) * 60);
    let cs = cands_from(c.clone(), &p, Side::Long, tp);
    assert!(!cs.is_empty());
    assert!(cs.iter().all(|x| x.sw.case == 4 && x.lp == px(100.08)));
    assert_eq!(
        cs[0].t as usize, conf as usize,
        "до подтверждения пивота сигналов нет"
    );
    // в (в) тот же закол — вход сразу после возврата
    let v = cands_from(c, &params(&[("sw", "2")]), Side::Long, tp);
    assert_eq!(v[0].t as usize, tp + 2);
}

#[test]
fn counters_and_tags_flow_to_signals() {
    // метка и счётчики кандидатов: [проколов, без возврата, с возвратом, (б), (в), (а), мимо маски, глубже, поздно, кандидат-минут]
    let p = params(&[("sw", "2")]);
    let s = sym(sweep_world(100.08, 1));
    let lv = build_levels_far(&s, &p.sig.lv, Side::Long);
    let mut outs = [Vec::new()];
    let mut dg = crate::breakout::tick::Diag::default();
    candidates_group(
        &s,
        &lv,
        &[&p.sig],
        Side::Long,
        &mut outs,
        &mut [[0; 4]],
        CandOpts {
            diag: Some(&mut dg),
            ..CandOpts::default()
        },
    );
    assert_eq!(dg.sw[..9], [1, 0, 1, 0, 1, 0, 0, 0, 0]);
    assert_eq!(
        dg.sw[9] as usize,
        outs[0].iter().filter(|c| c.sw.case != 0).count()
    );
}
