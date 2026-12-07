//! TK-832 (В-246, «перепробой после закола»): ключи `sw`, `swr`, `swd`, `swt`, `swf`, `swc` (второй заход, PS-1135) — прокол ближнего уровня не убивает сетап, а открывает окно возврата;
//! случаи (б) / (в) / (а), срок возврата, глубина, цена перепробоя, второй закол, `sw = 0` — как R2. Мир: лонг, уровень пивотов (100,05 первый, 100,0 ближний).

use super::*;
use crate::breakout::levels::{build_levels_far, pivot_minutes};
use crate::breakout::tests::HB;
use crate::breakout::tick::{Cand, SwTag, TickResult};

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

/// Мир второго захода: закол (в) на `TP`, возврат на следующей минуте, касание цены перепробоя (high = 100,08) на `TP + 35` — правило `fw` (ожидание 30 мин и касание) снимается только при `swf = 1`.
fn fw_world() -> Cols {
    let mut c = sweep_world(100.08, 1);
    set(&mut c, TP + 35, 99.9, 100.08, 99.85, 99.9);
    c
}

#[test]
fn swf_one_signals_from_the_minute_after_return_zero_waits_fw() {
    let k = |swf: &'static str| params(&[("sw", "2"), ("fw", "30"), ("swf", swf)]);
    // swf = 1: сигналы с минуты после возврата (возврат на TP + 1, рождение TP + 2), без ожидания и касания
    let on = cands(fw_world(), &k("1"), Side::Long);
    assert!(!on.is_empty());
    assert_eq!(on[0].t as usize, TP + 2, "{:?}", on[0].sw);
    assert!(on.iter().all(|c| c.sw.case == 2));
    // swf = 0: ни одного кандидата раньше `fw` от минуты экстремума (TP + 30) и раньше касания (TP + 35 → кандидат с TP + 36)
    let off = cands(fw_world(), &k("0"), Side::Long);
    assert!(!off.is_empty());
    assert!(off.iter().all(|c| c.t as usize >= TP + 30), "{off:?}");
    assert_eq!(off[0].t as usize, TP + 36);
    // swf = 1 не трогает обычный уровень: без закола (sw = 2 есть, но прокола нет) кандидаты те же, что при swf = 0
    let plain = |swf: &'static str| {
        cands_from(world(), &k(swf), Side::Long, 0)
            .iter()
            .map(|c| (c.t, c.lp))
            .collect::<Vec<_>>()
    };
    assert_eq!(plain("0"), plain("1"));
    // ключи: умолчание 0, swf / swc требуют sw > 0, swf — fw > 0
    let q = params(&[("sw", "2"), ("fw", "30"), ("swf", "1"), ("swc", "1")]);
    assert_eq!((q.sig.swf, q.sig.swc), (1, 1));
    assert_eq!((params(&[]).sig.swf, params(&[]).sig.swc), (0, 0));
    let mut bad = params(&[]);
    bad.set("swc", "1").unwrap();
    assert!(bad.validate().is_err());
    let mut bad = params(&[("sw", "2")]);
    bad.set("swf", "1").unwrap();
    assert!(bad.validate().is_err(), "swf без fw");
    // отпечаток: при sw = 0 ключи не читаются, при sw > 0 различаются
    let mut off = params(&[]);
    off.sig.swf = 1;
    assert_eq!(fingerprint(&off), fingerprint(&params(&[])));
    assert_ne!(
        fingerprint(&params(&[("sw", "2"), ("fw", "30"), ("swf", "1")])),
        fingerprint(&params(&[("sw", "2"), ("fw", "30")]))
    );
}

/// Три сигнала одного уровня подряд: обычный (сделка по заколотому уровню), два рождённых; ключ счёта рождённого — по `swc`.
fn swc_run(own: bool) -> TickResult {
    let p = lv_params();
    let t1 = BORN + 100;
    let ts = [t1, t1 + 60, t1 + 120];
    let mut c = level_world();
    for t in ts {
        for m in t - 5..t {
            set(&mut c, m, 99.5, 99.6, 99.4, 99.5);
        }
    }
    let s = Sym::from_cols("TEST", c, Vec::new());
    let (mut ticks, mut sigs) = (Vec::new(), Vec::new());
    for (i, t) in ts.into_iter().enumerate() {
        sigs.push(TSig {
            ms: (t as i64 / 1440) * DAY_MS + (t as i64 % 1440) * MIN_MS + 10_000,
            sym: 0,
            level: 0,
            dist: 0,
            t: t as u32,
            day: (t / 1440) as u16,
            idx: ticks.len() as u32 + 1,
            lp: px(100.0),
            far: px(100.0),
            ws: false,
            nxt: 0,
            lx: 0,
            zone: 0,
            pa: 0,
            lv: [0; 8],
            lv_n: 0,
            sw: if i == 0 {
                SwTag::default()
            } else {
                SwTag {
                    case: 2,
                    own,
                    ..SwTag::default()
                }
            },
            deep: 0,
        });
        ticks.push(tk(t, 0, 99.6, false));
        ticks.push(tk(t, 10_000, 99.8, false)); // сигнал
        ticks.push(tk(t, 20_000, 100.0, false)); // вход
        ticks.push(tk(t, 30_000, 105.0, false)); // тейки, трейл взведён
        ticks.push(tk(t, 40_000, 104.0, true)); // выход по трейлу
    }
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), t1 / 1440), Arc::new(ticks));
    let src = MemSrc(m);
    run_tick(
        &[s],
        &sigs,
        Side::Long,
        &p.exit,
        &p.port,
        &src,
        RunOpts::default(),
    )
}

#[test]
fn swc_one_gives_the_reborn_level_its_own_single_trade() {
    // swc = 1: сделка по заколотому уровню не занимает рождённый; рождённый торгует один раз, третий сигнал — «уровень исчерпан»
    let on = swc_run(true);
    assert_eq!(on.trades.len(), 2, "отказы: {:?}", on.rej);
    assert_eq!(on.rej[0], 1);
    assert_eq!(on.sw_rej[0], 1);
    // swc = 0: общий ключ уровня — оба рождённых сигнала отказаны, как в первом заходе
    let off = swc_run(false);
    assert_eq!(off.trades.len(), 1, "отказы: {:?}", off.rej);
    assert_eq!(off.rej[0], 2);
    assert_eq!(off.sw_rej[0], 2);
}

#[test]
fn swc_tag_follows_the_key() {
    let cs = |swc: &'static str| {
        cands(
            sweep_world(100.08, 1),
            &params(&[("sw", "2"), ("swc", swc)]),
            Side::Long,
        )
    };
    assert!(cs("1").iter().all(|c| c.sw.own));
    assert!(cs("0").iter().all(|c| !c.sw.own));
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------
// Третий заход (PS-1136, `swb`): пробой цены `E` рождённого уровня — вход, а не смерть; на подходе входа нет.
// ---------------------------------------------------------------------------------------------------------------------------------------------------

/// Минута пробоя `E = 100,08` — `TP + 50`: high 100,12 (шаг цены 0,01 → допуск 0,01, порог 100,09); минута `TP + 30` касается `E` (high = 100,08), но не пробивает.
fn swb_world() -> Cols {
    let mut c = sweep_world(100.08, 1);
    set(&mut c, TP + 30, 99.9, 100.08, 99.85, 99.9);
    set(&mut c, TP + 50, 99.9, 100.12, 99.85, 100.1);
    c
}

fn swb_params(swb: &'static str) -> Params {
    params(&[
        ("sw", "2"),
        ("swc", "1"),
        ("swb", swb),
        ("ew", "200"),
        ("lat", "200"),
    ])
}

#[test]
fn swb_one_candidate_on_the_first_minute_through_e_no_entry_on_the_approach() {
    let cs = cands(swb_world(), &swb_params("1"), Side::Long);
    // одна кандидат-минута на рождённый уровень: пробой `E`; подхода (зона `e`, касание `E` на TP + 30) нет
    assert_eq!(cs.len(), 1, "{cs:?}");
    let c = cs[0];
    assert_eq!(c.t as usize, TP + 50);
    assert_eq!((c.sw.case, c.sw.brk, c.sw.own), (2, 1, true));
    assert_eq!((c.lp, c.sw.e), (px(100.08), px(100.08)));
    // ближайший к `E` заколотый член сетапа — 100,05
    assert_eq!(c.sw.n, px(100.05));
    // swb = 0: вход на подходе, кандидаты с минуты после возврата
    let z = cands(swb_world(), &swb_params("0"), Side::Long);
    assert!(z.len() > 1 && z[0].t as usize == TP + 2, "{z:?}");
    assert!(z.iter().all(|c| c.sw.brk == 0));
    // swb = 2 — тот же кандидат
    let c2 = cands(swb_world(), &swb_params("2"), Side::Long);
    assert_eq!(c2.len(), 1);
    assert_eq!((c2[0].t, c2[0].sw.brk), (c.t, 2));
}

#[test]
fn swb_touch_of_e_does_not_kill_and_the_level_lives_1440_minutes() {
    // касание `E` без сделки через порог — не пробой: уровень жив, кандидат — позже
    let mut c = sweep_world(100.08, 1);
    set(&mut c, TP + 30, 99.9, 100.08, 99.85, 99.9);
    assert!(cands(c.clone(), &swb_params("1"), Side::Long).is_empty());
    let late = TP + 1 + 400;
    set(&mut c, late, 99.9, 100.2, 99.85, 100.1);
    let cs = cands(c, &swb_params("1"), Side::Long);
    assert_eq!(cs.len(), 1);
    assert_eq!(cs[0].t as usize, late);
}

#[test]
fn swb_one_candidate_per_born_level_even_with_later_breaks() {
    // вторая и третья минуты пробоя `E` того же рождённого уровня — кандидата не добавляют (одна сделка на уровень)
    let mut c = swb_world();
    set(&mut c, TP + 80, 99.9, 100.2, 99.85, 100.1);
    set(&mut c, TP + 300, 99.9, 100.3, 99.85, 100.2);
    let cs = cands(c, &swb_params("1"), Side::Long);
    assert_eq!(cs.len(), 1, "{cs:?}");
    assert_eq!(cs[0].t as usize, TP + 50);
}

#[test]
fn swb_short_side_mirrors_long() {
    let l = cands(swb_world(), &swb_params("1"), Side::Long);
    let s = cands(mirror(&swb_world()), &swb_params("1"), Side::Short);
    assert_eq!(l.len(), 1);
    assert_eq!(
        l.iter().map(|c| c.t).collect::<Vec<_>>(),
        s.iter().map(|c| c.t).collect::<Vec<_>>()
    );
    assert_eq!(s[0].lp, -(px(200.0) - px(100.08)));
}

fn swb_ticks() -> Vec<Tick> {
    let t = TP + 50;
    vec![
        tk(t, 1_000, 99.9, false),
        tk(t, 2_000, 100.05, false),
        tk(t, 3_000, 100.08, false), // касание `E`: не срабатывание (порог 100,09)
        tk(t, 4_000, 100.09, false), // срабатывание: первая сделка не ближе `E` + допуск
        tk(t, 4_100, 100.20, false), // через 100 мс — последняя сделка стороны до прихода заявки (`lat` 200 мс)
        tk(t, 9_000, 100.30, false),
    ]
}

fn swb_signals(p: &Params, c: Cols) -> (Vec<TSig>, MemSrc, Sym) {
    let s = Sym::from_cols("TEST", c, Vec::new());
    let mut m = HashMap::new();
    m.insert(
        ("TEST".to_string(), (TP + 50) / 1440),
        Arc::new(swb_ticks()),
    );
    let src = MemSrc(m);
    let jobs = vec![(p.sig.clone(), Side::Long)];
    let mut outs = vec![Vec::new()];
    let mut ctrs = vec![TickCtr::default()];
    signals_for_coin(&s, 0, &jobs, &src, &mut outs, &mut ctrs);
    (outs.remove(0), src, s)
}

#[test]
fn swb_signal_is_the_first_trade_through_e_stop_is_h_plus_one_tick() {
    let p = swb_params("1");
    let (sigs, src, s) = swb_signals(&p, swb_world());
    assert_eq!(sigs.len(), 1);
    let g = sigs[0];
    let day = ((TP + 50) / 1440) as i64;
    // сделка 4: 100,09 (первая не ближе `E + допуск`); касание 100,08 — не она
    assert_eq!(g.idx, 3);
    assert_eq!(g.ms, day * DAY_MS + i64::from(swb_ticks()[3].off()));
    assert_eq!((g.lx, g.zone, g.dist), (0, 0, 0));
    // `H` (для лонга — наименьшая цена с минуты возврата): low минут возврата и после — 99,85; `N` = 100,05 выше → стоп `H − шаг` = 99,84
    assert_eq!(g.sw.stop, px(99.84));
    assert_eq!(g.sw.n, px(100.05));
    // swb = 2: стоп R2 считает фаза 2 от `E`, фаза 1 его не пишет
    let (s2, _, _) = swb_signals(&swb_params("2"), swb_world());
    assert_eq!((s2[0].sw.brk, s2[0].sw.stop, s2[0].idx), (2, 0, 3));
    // вход: рыночный, приход `sig.ms + lat`, цена — последняя сделка стороны до прихода (100,20), отказа `Beyond` нет; без метки тот же вход отвергается
    let mut ex = p.exit.clone();
    ex.ent_x_bp = 1;
    assert_eq!(
        entry_decision(&src, &s, Side::Long, &g, &ex),
        EntryDec::Fill {
            ms: g.ms + 200,
            p0: px(100.20)
        }
    );
    let mut g0 = g;
    g0.sw = SwTag::default();
    assert_eq!(
        entry_decision(&src, &s, Side::Long, &g0, &ex),
        EntryDec::Reject(EntryRej::Beyond)
    );
}

#[test]
fn swb_signal_reads_no_trade_after_the_trigger() {
    // содержимое после срабатывания (следующая минута) меняется — сигнал и стоп те же
    let p = swb_params("1");
    let a = swb_signals(&p, swb_world()).0[0];
    let mut c = swb_world();
    set(&mut c, TP + 51, 50.0, 200.0, 10.0, 77.0);
    let b = swb_signals(&p, c).0[0];
    assert_eq!(
        (a.ms, a.idx, a.sw.stop, a.sw.n),
        (b.ms, b.idx, b.sw.stop, b.sw.n)
    );
}

/// Позиция по сигналу `swb = 1`: стоп — `sw.stop`, а не `s` от цены входа; без метки (`brk = 0`) тот же ход цены стоп не берёт.
fn swb_run(sw: SwTag) -> TickResult {
    let p = lv_params();
    // вход по ленте (`ew > 0`, как требует `swb`): `Next` — старый путь `simulate_tick`, стоп сигнала он не несёт
    let mut ex = p.exit.clone();
    ex.lat_ms = 4;
    ex.ent_w_ms = 200;
    ex.ent_x_bp = 1_000;
    let t1 = BORN + 100;
    let mut c = level_world();
    for m in t1 - 5..t1 {
        set(&mut c, m, 99.5, 99.6, 99.4, 99.5);
    }
    let s = Sym::from_cols("TEST", c, Vec::new());
    let ticks = vec![
        tk(t1, 0, 99.6, false),
        tk(t1, 10_000, 100.1, false), // сигнал: пробой `E` = 100,0; заявка приходит через 4 мс — вход по этой сделке
        tk(t1, 20_000, 100.2, false),
        tk(t1, 25_000, 99.85, false), // ниже стопа сигнала 99,9
        tk(t1, 30_000, 105.0, false),
        tk(t1, 40_000, 104.0, true),
    ];
    let sig = TSig {
        ms: (t1 as i64 / 1440) * DAY_MS + (t1 as i64 % 1440) * MIN_MS + 10_000,
        sym: 0,
        level: 0,
        dist: 0,
        t: t1 as u32,
        day: (t1 / 1440) as u16,
        idx: 1,
        lp: px(100.0),
        far: px(100.0),
        ws: false,
        nxt: 0,
        lx: 0,
        zone: 0,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw,
        deep: 0,
    };
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), t1 / 1440), Arc::new(ticks));
    run_tick(
        &[s],
        &[sig],
        Side::Long,
        &ex,
        &p.port,
        &MemSrc(m),
        RunOpts::default(),
    )
}

#[test]
fn swb_position_stop_is_the_one_from_the_signal() {
    let tag = SwTag {
        case: 2,
        own: true,
        brk: 1,
        e: px(100.0),
        n: px(99.95),
        stop: px(99.9),
        ..SwTag::default()
    };
    let on = swb_run(tag);
    assert_eq!(on.trades.len(), 1);
    assert_eq!(on.trades[0].kind, ExitKind::HardStop);
    let off = swb_run(SwTag {
        brk: 0,
        stop: 0,
        ..tag
    });
    assert_eq!(off.trades.len(), 1);
    assert_ne!(off.trades[0].kind, ExitKind::HardStop);
}

#[test]
fn swb_keys_validation_and_fingerprint() {
    // умолчание 0; swb = 0 не меняет отпечаток
    assert_eq!(params(&[]).sig.swb, 0);
    let mut z = params(&[("sw", "2"), ("swc", "1")]);
    let base = fingerprint(&z);
    z.sig.swb = 0;
    assert_eq!(fingerprint(&z), base);
    assert_ne!(fingerprint(&swb_params("1")), fingerprint(&swb_params("2")));
    assert_ne!(fingerprint(&swb_params("1")), fingerprint(&swb_params("0")));
    // swb требует sw > 0, swc = 1, ew > 0, swt = 0; значения 0…2
    let bad = |keys: &[(&str, &str)]| {
        let mut p = lv_params();
        for (k, v) in [("lm", "1"), ("pp", "1")].iter().chain(keys) {
            p.set(k, v).expect("ключ");
        }
        p.validate().is_err()
    };
    assert!(bad(&[("swb", "1"), ("ew", "200")]), "без sw");
    assert!(bad(&[("sw", "2"), ("swb", "1"), ("ew", "200")]), "без swc");
    assert!(bad(&[("sw", "2"), ("swc", "1"), ("swb", "1")]), "без ew");
    assert!(
        bad(&[
            ("sw", "2"),
            ("swc", "1"),
            ("swb", "1"),
            ("ew", "200"),
            ("swt", "1")
        ]),
        "swt = 1"
    );
    assert!(bad(&[
        ("sw", "2"),
        ("swc", "1"),
        ("swb", "3"),
        ("ew", "200")
    ]));
    assert!(!bad(&[
        ("sw", "2"),
        ("swc", "1"),
        ("swb", "2"),
        ("ew", "200")
    ]));
}
