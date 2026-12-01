//! Тесты TK-811 «слабый пробой»: ступени каскада (пивот виден с `h + kk + 1`, закол, выбывание, полоса от версии цены, старение `kw`), нога с объёмом (`pq` руками),
//! фильтр кандидата `wm = 1` и пометка `wm = 2`, ключи, отпечаток, отказ вне диапазонов. Ключи выключены — кандидаты прежние.

use super::*;
use crate::breakout::fingerprint::fingerprint;
use crate::breakout::params::{parse_variant, SigCfg};
use crate::breakout::sigcache::cfg_key_text;
use crate::breakout::weak::{vol_leg, weak_at, CPar, Casc, W_CASC, W_VOL};

fn with_keys(keys: &[(&str, &str)]) -> Params {
    let mut p = lv_params();
    for (k, v) in keys {
        p.set(k, v).expect("ключ");
    }
    p.validate().expect("проверка");
    p
}

fn cand_list(c: Cols, p: &Params) -> Vec<usize> {
    let s = sym(c);
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let mut cs = Vec::new();
    candidates(&s, &lv, &p.sig, Side::Long, &mut cs);
    cs.iter().map(|x| x.t as usize).collect()
}

/// Пивот ступени `P` (high 100,5 на ровных 100), рама лонга; уровень 101 (ступень на 0,495 % ниже — в полосе 0,2…0,6 %).
const P: usize = 3000;
const LP: f64 = 101.0;

fn step_world() -> Cols {
    let mut c = flat(P + 4000, 100.0);
    set(&mut c, P, 100.0, 100.5, 100.0, 100.0);
    c
}

fn kc_cfg() -> SigCfg {
    with_keys(&[("kc", "1"), ("kk", "2")]).sig
}

/// `(ступеней в состоянии, заколотых в полосе)` к минуте `t` с нуля.
fn count_at(s: &Sym, cfg: &SigCfg, lp: f64, set_m: usize, t: usize) -> (usize, u32) {
    let p = CPar::of(cfg, px(lp), set_m, s.tick());
    let mut c = Casc::default();
    c.rebuild(s, 1, &p, t);
    (c.len(), c.count(cfg, px(lp), t))
}

#[test]
fn step_pivot_is_visible_only_from_h_plus_kk_plus_1_and_minute_t_is_not_used() {
    let cfg = kc_cfg();
    let mut c = step_world();
    // закол на P + 3: high 100,7 ≥ 100,5 + 0,101, закрытие 100,2 < 100,5
    set(&mut c, P + 3, 100.0, 100.7, 100.0, 100.2);
    let s = sym(c);
    assert_eq!(
        count_at(&s, &cfg, LP, 0, P + 2).0,
        0,
        "к P + kk пивот не виден"
    );
    assert_eq!(
        count_at(&s, &cfg, LP, 0, P + 3),
        (1, 0),
        "виден с P + kk + 1; минута t = P + 3 (закол) не берётся"
    );
    assert_eq!(
        count_at(&s, &cfg, LP, 0, P + 4),
        (1, 1),
        "закол засчитан со следующей минуты"
    );
    let lp = px(LP);
    assert_eq!(weak_at(&s, &cfg, 1, (lp, 0), P + 4).0, W_CASC);
    assert_eq!(weak_at(&s, &cfg, 1, (lp, 0), P + 3).0, 0);
}

#[test]
fn close_beyond_the_step_drops_it_and_a_swept_step_stays_swept() {
    let cfg = kc_cfg();
    // закрытие 100,55 ≥ ступени без закола (high < v + tol) — ступень выбыла, поздний закол не считается
    let mut c = step_world();
    set(&mut c, P + 3, 100.0, 100.55, 100.0, 100.55);
    set(&mut c, P + 4, 100.0, 100.55, 100.0, 100.55);
    set(&mut c, P + 6, 100.0, 100.7, 100.0, 100.2);
    let s = sym(c);
    assert_eq!(count_at(&s, &cfg, LP, 0, P + 10).1, 0);
    // прокол меньше допуска с закрытием ниже — не закол, ступень жива
    let mut c = step_world();
    set(&mut c, P + 3, 100.0, 100.55, 100.0, 100.2);
    let s = sym(c);
    assert_eq!(count_at(&s, &cfg, LP, 0, P + 10).1, 0);
    // закол, затем закрытие выше ступени — остаётся заколотой
    let mut c = step_world();
    set(&mut c, P + 3, 100.0, 100.7, 100.0, 100.2);
    set(&mut c, P + 5, 100.0, 100.9, 100.0, 100.8);
    let s = sym(c);
    assert_eq!(count_at(&s, &cfg, LP, 0, P + 10).1, 1);
}

#[test]
fn band_moves_with_the_price_version_and_steps_before_the_setting_drop() {
    let cfg = kc_cfg();
    let mut c = step_world();
    set(&mut c, P + 3, 100.0, 100.7, 100.0, 100.2);
    let s = sym(c);
    assert_eq!(count_at(&s, &cfg, LP, 0, P + 10).1, 1);
    assert_eq!(
        count_at(&s, &cfg, 100.6, 0, P + 10).1,
        0,
        "0,1 % — ближе kl"
    );
    assert_eq!(
        count_at(&s, &cfg, 102.0, 0, P + 10).1,
        0,
        "1,5 % — дальше kh"
    );
    assert_eq!(
        count_at(&s, &cfg, LP, P + 1, P + 10).1,
        0,
        "пивот до постановки версии не ступень"
    );
}

#[test]
fn sweeps_age_out_after_kw_and_steps_after_a_day() {
    let cfg = kc_cfg(); // kw = 120
    let mut c = step_world();
    set(&mut c, P + 3, 100.0, 100.7, 100.0, 100.2);
    let s = sym(c);
    assert_eq!(count_at(&s, &cfg, LP, 0, P + 3 + 120).1, 1);
    assert_eq!(count_at(&s, &cfg, LP, 0, P + 3 + 121).1, 0);
    // ступень старше суток к минуте после закола не учитывается
    let wide = with_keys(&[("kc", "1"), ("kk", "2"), ("kw", "1440")]).sig;
    let mut c = step_world();
    set(&mut c, P + 1500, 100.0, 100.7, 100.0, 100.2);
    let s = sym(c);
    assert_eq!(count_at(&s, &wide, LP, 0, P + 1440).0, 1);
    assert_eq!(count_at(&s, &wide, LP, 0, P + 1501).1, 0);
}

#[test]
fn incremental_steps_equal_rebuild_at_every_minute() {
    // псевдослучайные минутки вокруг 100 (и пустые), уровень 101; версия цены неизменна
    let mut c = flat(P + 3000, 100.0);
    let mut x: u64 = 7;
    for m in P..P + 3000 {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let r = (x >> 33) % 80;
        if r == 0 {
            c.o[m] = 0;
            c.h[m] = 0;
            c.l[m] = 0;
            c.c[m] = 0;
            continue;
        }
        let hi = 100.0 + r as f64 / 100.0;
        let cl = 100.0 + ((x >> 13) % 70) as f64 / 100.0;
        set(&mut c, m, cl, hi.max(cl), 99.9, cl);
    }
    let s = sym(c);
    let cfg = with_keys(&[("kc", "2"), ("kk", "3"), ("kt", "0.05"), ("kw", "300")]).sig;
    let lp = px(LP);
    let p = CPar::of(&cfg, lp, P, s.tick());
    let mut inc = Casc::default();
    inc.rebuild(&s, 1, &p, P + 10);
    let mut seen = 0;
    for t in P + 11..P + 3000 {
        inc.push(&s, 1, &p, t - 1);
        let mut re = Casc::default();
        re.rebuild(&s, 1, &p, t);
        let n = inc.count(&cfg, lp, t);
        assert_eq!(n, re.count(&cfg, lp, t), "минута {t}");
        seen += usize::from(n > 0);
    }
    assert!(seen > 100, "мир даёт заколы: {seen}");
}

/// Мир ноги: оборот 1 на минуту за сутки до ноги, в ноге `[t − ob − ow, t − ob)` — `leg`, в паузе и на минуте `t` — 1000 (не учитываются).
fn vol_world(t: usize, leg: i64) -> Cols {
    let mut c = flat(t + 10, 100.0);
    for m in t - 30 - 60 - 1440..t - 30 - 60 {
        c.qv[m] = 1;
    }
    for m in t - 30 - 60..t - 30 {
        c.qv[m] = leg;
    }
    for m in t - 30..=t {
        c.qv[m] = 1000;
    }
    c
}

fn vcfg(ov: &str, om: &str) -> SigCfg {
    with_keys(&[("ov", ov), ("ow", "60"), ("ob", "30"), ("om", om)]).sig
}

#[test]
fn volume_leg_window_and_base_by_hand() {
    let t = 5000;
    let s = sym(vol_world(t, 2));
    // Q = 120, B = 1440: (120 / 60) / (1440 / 1440) = 2,000
    assert_eq!(vol_leg(&s, &vcfg("2", "0"), 1, t), (false, 2000));
    assert_eq!(vol_leg(&s, &vcfg("2.001", "0"), 1, t), (true, 2000));
    // ход ноги: цена ровная — при om = 1 % слабый; рост на 1,2 % по ноге — нет
    assert!(vol_leg(&s, &vcfg("2", "1"), 1, t).0);
    let mut c = vol_world(t, 2);
    for m in t - 30 - 60 - 1..t + 10 {
        let k = (m + 91 - t).min(60) as f64;
        let p = 100.0 + 1.2 * k / 60.0;
        set(&mut c, m, p, p, p, p);
    }
    let s2 = sym(c);
    assert!(!vol_leg(&s2, &vcfg("2", "1"), 1, t).0);
    assert_eq!(
        weak_at(&s2, &vcfg("2", "1"), 1, (px(LP), 0), t),
        (0, 0, 2000)
    );
    // нет базы (оборот суток 0) — слабый, отношения нет
    let flat_s = sym(flat(t + 10, 100.0));
    assert_eq!(vol_leg(&flat_s, &vcfg("2", "0"), 1, t), (true, -1));
    assert_eq!(
        weak_at(&flat_s, &vcfg("2", "0"), 1, (px(LP), 0), t).0,
        W_VOL
    );
    // истории меньше ob + ow + 1440 — слабый
    assert_eq!(vol_leg(&s, &vcfg("2", "0"), 1, 1500), (true, -1));
}

/// Мир кандидатов: уровень 100,025 (`level_world`), с `BORN + 10` закрытия 99,0 (вне зоны), ступень — пивот `BORN + 40` (high 99,6, 0,425 % под уровнем),
/// закол на `BORN + 60` (high 99,71 — ниже зоны 99,725, закрытие 99,3); с `BORN + 100` закрытия 99,8 (в зоне 0,3 %).
fn casc_world() -> Cols {
    let mut c = level_world();
    for m in BORN + 10..BORN + 100 {
        set(&mut c, m, 99.0, 99.0, 99.0, 99.0);
    }
    for m in BORN + 100..BORN + 400 {
        set(&mut c, m, 99.8, 99.8, 99.8, 99.8);
    }
    set(&mut c, BORN + 40, 99.0, 99.6, 99.0, 99.0);
    set(&mut c, BORN + 60, 99.0, 99.71, 99.0, 99.3);
    c
}

#[test]
fn wm1_skips_weak_candidate_minutes_and_wm2_keeps_them() {
    let off = cand_list(casc_world(), &with_keys(&[]));
    assert_eq!(off.first(), Some(&(BORN + 100)));
    let on = cand_list(casc_world(), &with_keys(&[("kc", "1")]));
    // закол BORN + 60 учитывается kw = 120 минут: до BORN + 180 включительно
    assert_eq!(on.first(), Some(&(BORN + 181)), "{on:?}");
    assert!(on.iter().all(|t| off.contains(t)));
    assert_eq!(off.iter().filter(|&&t| t > BORN + 180).count(), on.len());
    let two = cand_list(casc_world(), &with_keys(&[("kc", "2")]));
    assert_eq!(two, off, "одна ступень — при kc = 2 не слабый");
    let mark = cand_list(casc_world(), &with_keys(&[("kc", "1"), ("wm", "2")]));
    assert_eq!(mark, off, "пометка — кандидаты прежние");
    // нога с объёмом: оборота нет — слабый везде
    assert!(cand_list(casc_world(), &with_keys(&[("ov", "2")])).is_empty());
    let vmark = cand_list(casc_world(), &with_keys(&[("ov", "2"), ("wm", "2")]));
    assert_eq!(vmark, off);
    // метка на выходе = фильтр прохода
    let p = with_keys(&[("kc", "1")]);
    let s = sym(casc_world());
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let (lp, set_m) = (lv[0].segs[0].1, lv[0].fresh_at(0));
    assert_eq!(weak_at(&s, &p.sig, 1, (lp, set_m), BORN + 150).0, W_CASC);
    assert_eq!(weak_at(&s, &p.sig, 1, (lp, set_m), BORN + 181), (0, 0, 0));
}

#[test]
fn weak_keys_fingerprint_and_ranges() {
    let base = with_keys(&[]);
    assert!(!fingerprint(&base).contains("kc"));
    assert!(!cfg_key_text(&base.sig).contains("kc"));
    let p = with_keys(&[("kc", "2"), ("kl", "0.3"), ("wm", "2")]);
    assert!(fingerprint(&p)
        .contains("kc: 2, kl_pm: 300, kh_pm: 600, kk: 5, kt_pm: 100, kw_min: 120, wm: 2"));
    assert!(
        cfg_key_text(&p.sig).contains(",kc=2,kl_pm=300,kh_pm=600,kk=5,kt_pm=100,kw_min=120,wm=2")
    );
    let v = with_keys(&[("ov", "3"), ("ob", "15")]);
    assert!(fingerprint(&v).contains("ov_m: 3000, ow_min: 60, ob_min: 15, om_pm: 1000, wm: 1"));
    assert!(parse_variant("v kc=1 ov=2").is_ok());
    let bad = |line: &str| parse_variant(&format!("v {line}")).is_err();
    for line in [
        "kc=6",
        "kl=0.3",
        "kc=1 kl=0.04",
        "kc=1 kl=0.5 kh=0.4",
        "kc=1 kh=2.5",
        "kc=1 kk=0",
        "kc=1 kk=31",
        "kc=1 kt=0.6",
        "kc=1 kw=4",
        "ow=30",
        "ov=0.5",
        "ov=21",
        "ov=2 om=0.05",
        "ov=2 ow=241",
        "wm=2",
        "kc=1 wm=3",
    ] {
        assert!(bad(line), "{line} должно быть отвергнуто");
    }
    assert!(!bad(
        "kc=5 kl=0.05 kh=2 kk=30 kt=0 kw=1440 ov=20 ow=5 ob=0 om=0 wm=2"
    ));
}
