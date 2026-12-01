//! Тесты TK-761 (В-233): `fq`/`fqb` — проторговка у уровня не короче `fq` минут подряд до входа без отрыва дальше полосы; `ra`/`raw` — отсев резкого подхода. Ключи выключены — кандидаты прежние.

use super::*;
use crate::breakout::fingerprint::fingerprint;
use crate::breakout::params::parse_variant;
use crate::breakout::sigcache::cfg_key_text;
use crate::breakout::tests::BORN;
use crate::breakout::tick::{approach_pm, fq_run_back};

fn with_keys(keys: &[(&str, &str)]) -> Params {
    let mut p = lv_params();
    for (k, v) in keys {
        p.set(k, v).expect("ключ");
    }
    p.validate().expect("проверка");
    p
}

fn cand_minutes(c: Cols, p: &Params) -> Vec<usize> {
    let s = sym(c);
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let mut cs = Vec::new();
    candidates(&s, &lv, &p.sig, Side::Long, &mut cs);
    cs.iter().map(|x| x.t as usize).collect()
}

/// Мир `level_world` (уровень 100,025 поставлен на `BORN`; минуты `BORN…BORN+9` — закрытие 98,1, 1,92 % под уровнем): с `BORN + 10` закрытия 99,8 (0,225 % под уровнем, в зоне входа 0,3 %);
/// минуты `drift` — закрытие `dpx` (отход от уровня), high = закрытию.
fn world(drift: std::ops::Range<usize>, dpx: f64) -> Cols {
    let mut c = level_world();
    for m in BORN + 10..BORN + 300 {
        set(&mut c, m, 99.8, 99.8, 99.8, 99.8);
    }
    for m in drift {
        set(&mut c, m, dpx, dpx, dpx, dpx);
    }
    c
}

#[test]
fn fq_entry_needs_fq_closed_minutes_in_band_ending_just_before_the_entry() {
    let off = cand_minutes(world(0..0, 0.0), &with_keys(&[]));
    assert_eq!(
        off.first(),
        Some(&(BORN + 10)),
        "без fq — с первой минуты в зоне"
    );
    // цепь с постановки (BORN): 98,1 и 99,8 — в полосе 2 %; 30 минут — вход с BORN + 30, 60 минут — с BORN + 60
    let on = cand_minutes(world(0..0, 0.0), &with_keys(&[("fq", "30"), ("fqb", "2")]));
    assert_eq!(on.first(), Some(&(BORN + 30)));
    assert!(on.iter().all(|t| off.contains(t)), "подмножество прежних");
    let on60 = cand_minutes(world(0..0, 0.0), &with_keys(&[("fq", "60"), ("fqb", "2")]));
    assert_eq!(on60.first(), Some(&(BORN + 60)));
    // полоса 1,5 %: закрытие 98,1 (1,92 %) после постановки — отрыв, уровень мёртв с BORN + 1
    let narrow = with_keys(&[("fq", "30"), ("fqb", "1.5")]);
    assert!(cand_minutes(world(0..0, 0.0), &narrow).is_empty());
}

#[test]
fn fq_drift_beyond_the_band_kills_the_setup_for_good() {
    // минуты BORN+80 … BORN+82 — закрытие 97,9 (2,12 % под уровнем): при полосе 2 % отрыв — после него кандидатов нет никогда; при 2,5 % — не отрыв
    let w = || world(BORN + 80..BORN + 83, 97.9);
    let off = cand_minutes(w(), &with_keys(&[]));
    assert!(off.contains(&(BORN + 83)), "без fq — сразу после возврата");
    let b2 = cand_minutes(w(), &with_keys(&[("fq", "30"), ("fqb", "2")]));
    assert!(b2.contains(&(BORN + 79)), "до отрыва — цепь 30+ минут");
    assert!(
        b2.iter().all(|&t| t < BORN + 80),
        "после отрыва — ничего: {b2:?}"
    );
    let b25 = cand_minutes(w(), &with_keys(&[("fq", "30"), ("fqb", "2.5")]));
    assert!(
        b25.contains(&(BORN + 83)),
        "2,12 % в полосе 2,5 % — не отрыв"
    );
    // закрытие за уровнем рвёт цепь (не убивает): минута BORN+70 закрыта на 100,03 (без ban: ложный пробой не убивает уровень)
    let mut c = world(0..0, 0.0);
    set(&mut c, BORN + 70, 99.8, 100.03, 99.8, 100.03);
    let beyond = cand_minutes(c, &with_keys(&[("fq", "30"), ("fqb", "2"), ("ban", "0")]));
    assert!(beyond.contains(&(BORN + 70)) && !beyond.contains(&(BORN + 71)));
    assert!(
        !beyond.contains(&(BORN + 100)) && beyond.contains(&(BORN + 101)),
        "{beyond:?}"
    );
}

#[test]
fn fq_run_counts_data_minutes_only_after_the_level_is_set() {
    let s = sym(world(BORN + 20..BORN + 25, 0.0));
    // минуты BORN+20 … BORN+24 пустые (o = 0) — не считаются и цепь не рвут
    let (lp, lim) = (px(100.025), px(100.025) / 200);
    assert_eq!(fq_run_back(&s, 1, lp, lim, 0, BORN + 40, usize::MAX), 25);
    assert_eq!(
        fq_run_back(&s, 1, lp, lim, BORN + 30, BORN + 40, usize::MAX),
        10,
        "с постановки"
    );
    assert_eq!(fq_run_back(&s, 1, lp, lim, 0, BORN + 40, 7), 7, "предел");
}

#[test]
fn ra_sharp_approach_toward_the_level_rejects_the_candidate() {
    // минуты BORN+10 … BORN+59 — 99,0 (вне зоны входа), с BORN+60 — 99,8: подъём на 0,81 % за минуту
    let mut c = level_world();
    for m in BORN + 10..BORN + 300 {
        let p = if m < BORN + 60 { 99.0 } else { 99.8 };
        set(&mut c, m, p, p, p, p);
    }
    let s = sym(c.clone());
    assert_eq!(approach_pm(&s, 1, BORN + 61, 15), Some(808));
    assert_eq!(
        approach_pm(&s, -1, BORN + 61, 15),
        Some(-808),
        "шорт: рост — от уровня"
    );
    assert_eq!(approach_pm(&s, 1, BORN + 76, 15), Some(0));
    let off = cand_minutes(c.clone(), &with_keys(&[]));
    assert_eq!(off.first(), Some(&(BORN + 60)));
    let ra = cand_minutes(c.clone(), &with_keys(&[("ra", "0.5"), ("raw", "15")]));
    // t − 1 − 15 < BORN + 60 до t = BORN + 76: подход ≥ 0,5 % — отсев; t = BORN + 60: c(t−1) = 99,0 — подход 0
    assert_eq!(ra.first(), Some(&(BORN + 60)));
    assert!(
        !ra.iter().any(|&t| (BORN + 61..BORN + 76).contains(&t)),
        "{ra:?}"
    );
    assert!(ra.contains(&(BORN + 76)));
    // raw без ra — только печать, кандидаты прежние
    assert_eq!(cand_minutes(c, &with_keys(&[("raw", "15")])), off);
}

#[test]
fn fq_ra_keys_validate_and_enter_the_cache_key_and_debug_only_when_on() {
    let bad = |line: &str| parse_variant(line).is_err();
    assert!(bad("x fq=30") && bad("x fqb=0.5") && bad("x ra=0.5"));
    assert!(!bad("x fq=30 fqb=0.5") && !bad("x ra=0.5 raw=15") && !bad("x raw=60"));
    let base = Params::base();
    let t0 = cfg_key_text(&base.sig);
    assert!(!t0.contains("fq_") && !t0.contains("ra_"));
    let dbg = fingerprint(&base);
    assert!(!dbg.contains("fq_") && !dbg.contains("ra_"));
    let (_, a) = parse_variant("x fq=30 fqb=0.5").unwrap();
    let (_, b) = parse_variant("x fq=30 fqb=1").unwrap();
    let (_, r) = parse_variant("x ra=0.5 raw=15").unwrap();
    let ks = [
        t0,
        cfg_key_text(&a.sig),
        cfg_key_text(&b.sig),
        cfg_key_text(&r.sig),
    ];
    let distinct: std::collections::HashSet<&String> = ks.iter().collect();
    assert_eq!(distinct.len(), ks.len(), "{ks:?}");
    assert_eq!((a.sig.fq_min, a.sig.fq_b_pm), (30, 500));
    assert_eq!((r.sig.ra_pm, r.sig.ra_w), (500, 15));
}
