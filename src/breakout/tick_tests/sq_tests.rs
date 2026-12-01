//! Тесты TK-756 (`nq`, `nr`, `nb`): сжатие NATR `r` вместо абсолютного порога — ряд TR, окна, заглядывание вперёд, постановка уровня для `rlife`, ключи и кэш.

use super::*;
use crate::breakout::fingerprint::sig_text;
use crate::breakout::levels::pivot_minutes;
use crate::breakout::params::parse_variant;
use crate::breakout::sigcache::cfg_key_text;
use crate::breakout::tests::HB;
use crate::breakout::tick::squeeze_of;

const T: usize = 6000;

fn with_keys(keys: &[(&str, &str)]) -> Params {
    let mut p = lv_params();
    for (k, v) in keys {
        p.set(k, v).expect("ключ");
    }
    p.validate().expect("проверка");
    p
}

/// Монета: минуты `[a, b)` — закрытие 100, диапазон `rng` (high = 100 + rng/2, low = 100 − rng/2); остальное — плоско 100,0.
fn ranged(parts: &[(usize, usize, f64)]) -> Cols {
    let mut c = flat(9000, 100.0);
    for &(a, b, rng) in parts {
        for m in a..b {
            set(
                &mut c,
                m,
                100.0,
                100.0 + rng / 2.0,
                100.0 - rng / 2.0,
                100.0,
            );
        }
    }
    c
}

/// База суток `[T − 30 − 1440, T − 30)` — диапазон 0,1; короткое окно `[T − 30, T)` — `short`.
fn world(short: f64) -> Cols {
    ranged(&[(T - 30 - 1440, T - 30, 0.1), (T - 30, T, short)])
}

#[test]
fn r_is_above_one_when_range_grows_and_below_one_when_it_shrinks() {
    assert_eq!(
        sym(world(0.2)).squeeze(T, T - 30, 1440),
        2000,
        "TR вдвое выше базы"
    );
    assert_eq!(
        sym(world(0.05)).squeeze(T, T - 30, 1440),
        500,
        "TR вдвое ниже базы"
    );
    assert_eq!(sym(world(0.1)).squeeze(T, T - 30, 1440), 1000);
    // ключевой путь движка: nq = 1, база 1440
    assert_eq!(squeeze_of(&sym(world(0.05)), 1, 1440, 0, T), 500);
    // три суток: в первых двух суток базы TR втрое выше → среднее выше, r72 ниже r24
    let c = ranged(&[
        (T - 30 - 4320, T - 30 - 1440, 0.3),
        (T - 30 - 1440, T - 30, 0.1),
        (T - 30, T, 0.1),
    ]);
    let s = sym(c);
    assert_eq!(s.squeeze(T, T - 30, 1440), 1000);
    assert!(
        s.squeeze(T, T - 30, 4320) < 600,
        "r72 = 0,1 / (0,3·2/3 + 0,1/3)"
    );
    assert_eq!(squeeze_of(&s, 1, 4320, 0, T), s.squeeze(T, T - 30, 4320));
}

#[test]
fn r_has_no_value_without_enough_data_or_with_a_dead_base() {
    // база без данных вовсе
    let mut c = world(0.1);
    for m in T - 30 - 1440..T - 30 {
        set(&mut c, m, 0.0, 0.0, 0.0, 0.0);
    }
    assert_eq!(sym(c).squeeze(T, T - 30, 1440), -1);
    // ровно половина минут базы с данными (720) — значение есть; на минуту меньше — нет
    let gap = |n: usize| {
        let mut c = world(0.1);
        for m in T - 30 - 1440..T - 30 - 1440 + n {
            set(&mut c, m, 0.0, 0.0, 0.0, 0.0);
        }
        sym(c).squeeze(T, T - 30, 1440)
    };
    assert_eq!(gap(720), 1000);
    assert_eq!(gap(721), -1);
    // короткое окно: 15 минут с данными из 30 — есть, 14 — нет
    let short = |n: usize| {
        let mut c = world(0.1);
        for m in T - 30..T - 30 + n {
            set(&mut c, m, 0.0, 0.0, 0.0, 0.0);
        }
        sym(c).squeeze(T, T - 30, 1440)
    };
    assert_eq!(short(15), 1000);
    assert_eq!(short(16), -1);
    // цена стояла сутки (ATR базы = 0) — значения нет, не ноль и не «бесконечность»
    assert_eq!(
        sym(ranged(&[(T - 30, T, 0.1)])).squeeze(T, T - 30, 1440),
        -1
    );
    // прогрев: база не помещается в сетку (или кончается позже `t − 30`) — значения нет
    let s = sym(world(0.1));
    assert_eq!(s.squeeze(1469, 1439, 1440), -1);
    assert_eq!(s.squeeze(T, T - 29, 1440), -1);
    assert_eq!(s.squeeze(29, 0, 1), -1);
    assert_eq!(
        squeeze_of(&s, 1, 1440, 0, 1500),
        -1,
        "минута 1500: база [30, 1470) — есть данные, но ATR базы нулевой (плоско)"
    );
    assert_eq!(
        squeeze_of(&s, 1, 1440, 0, 1469),
        -1,
        "первые сутки + 30 минут сетки — значения нет"
    );
}

#[test]
fn r_does_not_depend_on_minutes_from_t_onward() {
    let base = world(0.07);
    let (r1, r2) = (
        sym(base.clone()).squeeze(T, T - 30, 1440),
        sym(base.clone()).squeeze(T, 2000, 30),
    );
    assert!(r1 > 0, "{r1}");
    assert_eq!(r2, -1, "база [1970, 2000) плоская — ATR базы нулевой");
    // подмена будущего (минуты ≥ T) на дикие диапазоны и пропуски не меняет значение на T
    for wild in [5.0, 0.0] {
        let mut c = base.clone();
        for m in T..T + 800 {
            if wild == 0.0 {
                set(&mut c, m, 0.0, 0.0, 0.0, 0.0);
            } else {
                set(
                    &mut c,
                    m,
                    100.0,
                    100.0 + wild,
                    100.0 - wild,
                    100.0 + wild / 2.0,
                );
            }
        }
        let s = sym(c);
        assert_eq!(s.squeeze(T, T - 30, 1440), r1);
        assert_eq!(squeeze_of(&s, 1, 1440, 0, T), r1);
    }
    // а минута T − 1 (закрытая, внутри короткого окна) значение меняет
    let mut c = base;
    set(&mut c, T - 1, 100.0, 105.0, 95.0, 100.0);
    assert!(sym(c).squeeze(T, T - 30, 1440) > r1);
}

#[test]
fn rlife_needs_thirty_minutes_after_the_set_minute() {
    // постановка в 2000: ATR30 [1970, 2000) = 0,2, ATR30 [T − 30, T) = 0,1 → r = 0,5
    let s = sym(ranged(&[(1970, 2000, 0.2), (T - 30, T, 0.1)]));
    let t_set = 2000;
    assert_eq!(squeeze_of(&s, 2, 1440, t_set, T), 500);
    let t_ok = t_set + 30;
    let s2 = sym(ranged(&[(1970, 2000, 0.2), (t_ok - 30, t_ok, 0.1)]));
    assert_eq!(
        squeeze_of(&s2, 2, 1440, t_set, t_ok),
        500,
        "окна смыкаются (t − t_set = 30) — значение есть"
    );
    assert_eq!(
        squeeze_of(&s2, 2, 1440, t_set, t_ok - 1),
        -1,
        "t − t_set = 29: окна перекрываются — правило не сдано"
    );
    assert_eq!(squeeze_of(&s2, 2, 1440, t_set, t_set), -1);
    assert_eq!(
        squeeze_of(&s2, 2, 1440, t_set + 1, t_set),
        -1,
        "постановка позже t — значения нет"
    );
    // нет данных на постановке — значения нет
    let mut c = ranged(&[(1970, 2000, 0.2), (T - 30, T, 0.1)]);
    for m in 1970..2000 {
        set(&mut c, m, 0.0, 0.0, 0.0, 0.0);
    }
    assert_eq!(sym(c).squeeze(T, 2000, 30), -1);
    // значение не зависит от минут ≥ t (подмена будущего)
    let mut c = ranged(&[(1970, 2000, 0.2), (T - 30, T, 0.1)]);
    for m in T..T + 100 {
        set(&mut c, m, 100.0, 120.0, 80.0, 100.0);
    }
    assert_eq!(sym(c).squeeze(T, 2000, 30), 500);
}

#[test]
fn level_set_minute_is_the_confirmation_not_the_extremum() {
    // уровень мира `level_world`: пивоты баров HB+1 (100,00) и HB+5 (100,05); постановка — подтверждение последнего присоединившегося (HB+5): минута (HB+7)·60, а не минута его экстремума (HB+5)·60
    let p = with_keys(&[]);
    let s = sym(level_world());
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let pm = pivot_minutes(&s, &p.sig.lv, Side::Long);
    let (ext, conf) = pm[&(HB as u32 + 5, px(100.05))];
    assert_eq!(
        (ext as usize, conf as usize),
        ((HB + 5) * 60, (HB + 7) * 60)
    );
    assert_eq!(
        lv[0].fresh_at(0),
        conf as usize,
        "постановка = подтверждение"
    );
    assert!(
        lv[0].fresh_at(0) > ext as usize,
        "не минута экстремума: знаменатель rlife не знает будущего"
    );
    assert_eq!(lv[0].fresh_at(0), lv[0].born as usize);
}

fn cand_minutes(c: Cols, p: &Params) -> Vec<usize> {
    let s = sym(c);
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let mut cs = Vec::new();
    candidates(&s, &lv, &p.sig, Side::Long, &mut cs);
    cs.iter().map(|x| x.t as usize).collect()
}

fn approach(touch: usize) -> Cols {
    let mut c = level_world();
    for m in BORN + 10..BORN + 200 {
        set(&mut c, m, 99.8, 99.8, 99.8, 99.8);
    }
    set(&mut c, touch, 99.8, 100.0, 99.8, 99.8);
    c
}

#[test]
fn nq_keeps_only_candidates_whose_r_is_within_the_threshold() {
    let off = cand_minutes(approach(BORN + 12), &with_keys(&[]));
    assert!(off.len() > 40, "{off:?}");
    let s = sym(approach(BORN + 12));
    let lv = build_levels(&s, &with_keys(&[]).sig.lv, Side::Long);
    let set_at = lv[0].fresh_at(0);
    let r_at = |t: usize| squeeze_of(&s, 1, 1440, set_at, t);
    // всплеск диапазона (BORN + 12) уходит из короткого окна к BORN + 42 — r падает до нуля (плоско); порог 1 (r ≤ 0,001) режет минуты со всплеском в окне
    let thr = 1;
    assert!(
        r_at(off[off.len() - 1]) <= thr && r_at(off[0]) > thr,
        "r падает после ухода всплеска: {} → {}",
        r_at(off[0]),
        r_at(off[off.len() - 1])
    );
    let on = cand_minutes(
        approach(BORN + 12),
        &with_keys(&[("nq", "1"), ("nr", "0.001")]), // D6 (TK-804): nr — доля, 0,001 = порог 1 (тысячные)
    );
    let expect: Vec<usize> = off
        .iter()
        .copied()
        .filter(|&t| (0..=thr).contains(&r_at(t)))
        .collect();
    assert_eq!(on, expect);
    assert!(
        !on.is_empty() && on.len() < off.len(),
        "порог режет часть кандидатов, не все"
    );
    assert!(on.iter().all(|t| off.contains(t)), "подмножество прежних");
    // порог выше любого r — все кандидаты со значением; rlife (nq = 2) — окна смыкаются через 30 минут после постановки
    let big = cand_minutes(
        approach(BORN + 12),
        &with_keys(&[("nq", "1"), ("nr", "10000")]),
    );
    assert_eq!(
        big,
        off.iter()
            .copied()
            .filter(|&t| r_at(t) >= 0)
            .collect::<Vec<_>>()
    );
    let life = cand_minutes(
        approach(BORN + 12),
        &with_keys(&[("nq", "2"), ("nr", "10000")]),
    );
    assert!(life.iter().all(|&t| t >= set_at + 30), "{life:?}");
    // нижний пол NATR остаётся: natr_min выше NATR монеты режет при любом r
    let floor = cand_minutes(
        approach(BORN + 12),
        &with_keys(&[("nq", "1"), ("nr", "10000"), ("natr_min", "5")]),
    );
    assert!(floor.is_empty());
}

#[test]
fn nq_keys_validate_and_enter_the_cache_key_only_when_on() {
    let bad = |line: &str| parse_variant(line).is_err();
    assert!(!bad("x nq=1 nr=800") && !bad("x nq=1 nr=800 nb=4320") && !bad("x nq=2 nr=800"));
    assert!(
        bad("x nr=800") && bad("x nb=4320"),
        "nr, nb без nq — опечатка"
    );
    assert!(bad("x nq=1"), "без nr порога нет");
    assert!(bad("x nq=3 nr=800") && bad("x nq=1 nr=0") && bad("x nq=1 nr=800 nb=1000"));
    assert!(bad("x nq=2 nr=800 nb=4320"), "nb только при nq = 1");
    let off = with_keys(&[]);
    let on = with_keys(&[("nq", "1"), ("nr", "800")]);
    assert_eq!(off.sig.nq, 0);
    assert!(!sig_text(&off.sig).contains("nq") && sig_text(&on.sig).contains("nq: 1"));
    assert!(
        !cfg_key_text(&off.sig).contains("nq"),
        "выкл. — ключ прежний"
    );
    let k = |keys: &[(&str, &str)]| cfg_key_text(&with_keys(keys).sig);
    assert_ne!(
        k(&[("nq", "1"), ("nr", "800")]),
        k(&[("nq", "1"), ("nr", "801")])
    );
    assert_ne!(
        k(&[("nq", "1"), ("nr", "800")]),
        k(&[("nq", "1"), ("nr", "800"), ("nb", "4320")])
    );
    assert_ne!(
        k(&[("nq", "1"), ("nr", "800")]),
        k(&[("nq", "2"), ("nr", "800")])
    );
    // состояние уровня от ключа не зависит (группа делит проход)
    assert_eq!(
        crate::breakout::tick::level_state_key(&on.sig),
        crate::breakout::tick::level_state_key(&off.sig)
    );
}
