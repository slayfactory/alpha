//! TK-814 (владелец 01.12 «отрабатывать ее там где она есть в хорошем виде»): форма пробоя линии — оборот 15 мин до пробоя `jv`, возраст линии `jn`;
//! отвергнутая линия — сигнала линии нет, уровень на минуте пробоя торгуется зоной `e` (как R2).

use super::*;
use crate::breakout::jline::Ln;
use crate::breakout::params::parse_variant;
use crate::breakout::tick::line_form_ok;

fn with_keys(keys: &[(&str, &str)]) -> Params {
    let mut p = lv_params();
    for (k, v) in [("ew", "5"), ("e2", "0.05"), ("pl", "1")]
        .iter()
        .chain(keys)
    {
        p.set(k, v).expect("ключ");
    }
    p.validate().expect("проверка");
    p
}

/// Кандидаты фазы 1: (минута, порог `lx`).
fn cands(c: Cols, p: &Params) -> Vec<(usize, i64)> {
    let s = sym(c);
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let mut cs = Vec::new();
    candidates(&s, &lv, &p.sig, Side::Long, &mut cs);
    cs.iter().map(|x| (x.t as usize, x.lx)).collect()
}

/// Мир `level_world` (уровень 100,025 на `BORN`), с `BORN + 10` — 99,3; нисходящая линия максимумов: P1 `BORN + 20` 99,7, P2 `BORN + 50` 99,6
/// (−0,2 %/ч); `BORN + 80` — пробой линии (99,5) максимумом 99,8 в зоне `e` (край 99,725). Оборот — 1 000 на каждой минуте.
fn world() -> Cols {
    let mut c = level_world();
    for m in BORN + 10..BORN + 300 {
        set(&mut c, m, 99.3, 99.3, 99.3, 99.3);
    }
    set(&mut c, BORN + 20, 99.3, 99.7, 99.3, 99.3);
    set(&mut c, BORN + 50, 99.3, 99.6, 99.3, 99.3);
    set(&mut c, BORN + 80, 99.3, 99.8, 99.3, 99.3);
    for v in c.qv.iter_mut() {
        *v = 1000;
    }
    c
}

const T: usize = BORN + 80;

#[test]
fn rejected_line_leaves_the_break_minute_to_zone_e() {
    // форма выкл. — сигнал линии (порог ≠ 0), зона `e` на минуте пробоя выключена
    let on = cands(world(), &with_keys(&[]));
    let at: Vec<i64> = on.iter().filter(|x| x.0 == T).map(|x| x.1).collect();
    assert_eq!(at.len(), 1, "{on:?}");
    assert!(at[0] != 0);
    // линия моложе `jn` (60 < 100) — сигнала линии нет, кандидат зоны `e` (порог 0) на той же минуте
    let young = cands(world(), &with_keys(&[("jn", "100")]));
    assert!(young.contains(&(T, 0)), "{young:?}");
    assert!(young.iter().all(|x| x.1 == 0));
    // возраст 60 ≥ 50 — сигнал линии как без формы
    assert_eq!(cands(world(), &with_keys(&[("jn", "50")])), on);
    // оборот 15 мин = среднему (100 %): jv 100 — линия, jv 101 — зона `e`
    assert_eq!(cands(world(), &with_keys(&[("jv", "100")])), on);
    let quiet = cands(world(), &with_keys(&[("jv", "101")]));
    assert!(
        quiet.contains(&(T, 0)) && quiet.iter().all(|x| x.1 == 0),
        "{quiet:?}"
    );
}

#[test]
fn jv_uses_only_minutes_before_the_break() {
    let p = with_keys(&[("jv", "150")]);
    let t = 3000;
    let mk = |edit: &[(usize, i64)]| {
        let mut c = flat(4000, 100.0);
        for v in c.qv.iter_mut() {
            *v = 100;
        }
        for &(m, v) in edit {
            c.qv[m] = v;
        }
        sym(c)
    };
    // ровный оборот — 100 % < 150 %
    assert!(!line_form_ok(&mk(&[]), &p.sig, None, t));
    // минута пробоя `t` и позже — не в счёте
    assert!(!line_form_ok(
        &mk(&[(t, 1_000_000), (t + 1, 1_000_000)]),
        &p.sig,
        None,
        t
    ));
    // +750 в окне [t − 15, t): 2 250 / 1 500 = 150 % — проходит (граница включена); +749 — нет
    assert!(line_form_ok(&mk(&[(t - 1, 850)]), &p.sig, None, t));
    assert!(line_form_ok(&mk(&[(t - 15, 850)]), &p.sig, None, t));
    assert!(!line_form_ok(&mk(&[(t - 1, 849)]), &p.sig, None, t));
    // база — 1 425 мин [t − 1440, t − 15): рост базы до окна поднимает планку
    assert!(!line_form_ok(
        &mk(&[(t - 1, 850), (t - 16, 2000)]),
        &p.sig,
        None,
        t
    ));
    assert!(line_form_ok(
        &mk(&[(t - 1, 850), (t - 1441, 1_000_000)]),
        &p.sig,
        None,
        t
    ));
    // меньше суток данных — не проходит
    assert!(!line_form_ok(&mk(&[]), &p.sig, None, 1439));
    // выкл. — всегда проходит
    let off = with_keys(&[]);
    assert!(line_form_ok(&mk(&[]), &off.sig, None, t));
}

#[test]
fn jn_is_line_age_at_the_break() {
    let p = with_keys(&[("jn", "50")]);
    let s = sym(flat(10, 100.0));
    let ln = |x1| {
        Some(Ln {
            x1,
            v1: 0,
            x2: x1 + 20,
            v2: -1,
        })
    };
    assert!(line_form_ok(&s, &p.sig, ln(100), 150));
    assert!(!line_form_ok(&s, &p.sig, ln(101), 150));
    assert!(!line_form_ok(&s, &p.sig, None, 150));
}

#[test]
fn jv_jn_keys_validate_and_print_only_when_on() {
    let ok = |v: &str| parse_variant(v).and_then(|(_, p)| p.validate().map(|_| p));
    assert!(ok("v ew=5 e2=0.05 pl=1 jv=70 jn=50").is_ok());
    assert!(ok("v ew=5 e2=0.05 jw=33 jv=70").is_ok());
    for bad in [
        "v ew=5 e2=0.05 jv=70",
        "v ew=5 e2=0.05 jn=50",
        "v ew=5 e2=0.05 pl=2 jv=70",
        "v ew=5 e2=0.05 pl=1 jv=-1",
        "v ew=5 e2=0.05 pl=1 jn=1441",
    ] {
        assert!(ok(bad).is_err(), "{bad}");
    }
    let st = crate::breakout::fingerprint::sig_text;
    let off = st(&ok("v ew=5 e2=0.05 pl=1").unwrap().sig);
    assert!(!off.contains("jv_pct") && !off.contains("jn_min"));
    let on = st(&ok("v ew=5 e2=0.05 pl=1 jv=70 jn=50").unwrap().sig);
    assert!(on.contains("jv_pct: 70") && on.contains("jn_min: 50"));
}
