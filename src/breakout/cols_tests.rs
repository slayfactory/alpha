//! TK-776 V1 (arch-776v3 §4.1–4.4): источники `vol` (`ColSpec`, `Sym::col`), построители ATR Уайлдера / ширины Боллинджера / диапазона,
//! ключи `ug`/`ue` (разбор, проверка, `Debug`, текст ключа кэша сигналов), точки вызова (`gate_unit`, `exit_natr`), граф v1 с блоками `vol.*`.

use super::data::{ColSpec, ColTable, Cols, MAX_COLS, N_MIN, SCALE};
use super::graph::{keys_line, lower};
use super::params::{parse_col, parse_variant, Params};
use super::sigcache::cfg_key_text;
use super::tests::{flat, set, sym};
use super::tick::{exit_natr, gate_unit};
use crate::breakout::fingerprint::fingerprint;

/// Минутки 0…`upto` со случайным блужданием цены (детерминированно) и дырами (каждая `gap`-я минута пуста).
fn walk(upto: usize, seed: u64, gap: usize) -> Cols {
    let mut c = Cols::new();
    let mut r = seed;
    let mut next = || {
        r = r
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (r >> 33) as i64
    };
    let mut p = 100.0f64;
    for m in 0..upto {
        let step = (next() % 2001 - 1000) as f64 / 10_000.0;
        let o = p;
        p = (p + step).max(1.0);
        let h = o.max(p) + (next() % 500) as f64 / 10_000.0;
        let l = o.min(p) - (next() % 500) as f64 / 10_000.0;
        if gap == 0 || m % gap != gap - 1 {
            set(&mut c, m, o, h, l, p);
        }
    }
    c
}

fn truncated(c: &Cols, t: usize) -> Cols {
    let mut x = c.clone();
    for m in t + 1..N_MIN {
        x.o[m] = 0;
        x.h[m] = 0;
        x.l[m] = 0;
        x.c[m] = 0;
    }
    x
}

const NEW: [ColSpec; 3] = [
    ColSpec::AtrW(30),
    ColSpec::BbW { n: 20, k_m: 2000 },
    ColSpec::Range(60),
];

#[test]
fn constant_tr_atr_wilder_equals_natr() {
    let mut c = flat(3000, 100.0);
    for m in 0..3000 {
        set(&mut c, m, 100.0, 101.0, 99.0, 100.0);
    }
    let s = sym(c);
    let a = s.col(ColSpec::AtrW(30)).unwrap().to_vec();
    let n = s.natr_for(30).unwrap();
    assert_eq!(a[28], -1);
    assert_eq!(a[29], 2 * SCALE as i32 / 100);
    assert_eq!(&a[..], n, "ATR Уайлдера при постоянном TR = NATR");
}

#[test]
fn builders_are_past_only() {
    let c = walk(2000, 7, 13);
    let s = sym(c.clone());
    for spec in NEW {
        let full = s.col(spec).unwrap().to_vec();
        assert!(
            full[..2000].iter().filter(|&&v| v > 0).count() > 1500,
            "{spec}"
        );
        for t in [0, 5, 29, 30, 59, 60, 61, 333, 1000, 1999] {
            let cut = sym(truncated(&c, t));
            assert_eq!(
                &cut.col(spec).unwrap()[..=t],
                &full[..=t],
                "{spec}: значение на t зависит от минут после t"
            );
        }
    }
}

#[test]
fn gap_minutes_have_no_value() {
    let c = walk(2000, 11, 7);
    let s = sym(c);
    for spec in NEW {
        let v = s.col(spec).unwrap();
        for m in (6..2000).step_by(7) {
            assert_eq!(v[m], -1, "{spec}: минута без данных {m}");
        }
        assert!(v[2000..].iter().all(|&x| x == -1), "{spec}: после данных");
    }
}

#[test]
fn bollinger_width_of_constant_price_is_zero() {
    let s = sym(flat(500, 42.0));
    let v = s.col(ColSpec::BbW { n: 20, k_m: 2000 }).unwrap();
    assert!(v[..18].iter().all(|&x| x == -1));
    assert!(v[19..500].iter().all(|&x| x == 0));
}

#[test]
#[allow(clippy::needless_range_loop)] // t индексирует ряд и минутки
fn bollinger_width_matches_float() {
    let c = walk(800, 5, 0);
    let s = sym(c.clone());
    let v = s.col(ColSpec::BbW { n: 20, k_m: 2500 }).unwrap();
    for t in 19..800 {
        let w: Vec<f64> = (t - 19..=t).map(|m| c.c[m] as f64).collect();
        let mean = w.iter().sum::<f64>() / 20.0;
        let sd = (w.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / 20.0).sqrt();
        let want = 2.0 * 2.5 * sd / mean * SCALE as f64;
        assert!(
            (f64::from(v[t]) - want).abs() <= 2.0,
            "t {t}: {} vs {want}",
            v[t]
        );
    }
}

#[test]
#[allow(clippy::needless_range_loop)] // t индексирует ряд и минутки
fn range_matches_brute_force() {
    let c = walk(3000, 3, 17);
    let s = sym(c.clone());
    for n in [1usize, 2, 60, 241] {
        let v = s.col(ColSpec::Range(n as u16)).unwrap();
        for t in 0..3000usize {
            let a = (t + 1).saturating_sub(n);
            let data: Vec<usize> = (a..=t).filter(|&m| c.o[m] != 0).collect();
            let want = if c.o[t] == 0 || t + 1 < n || data.len() * 2 < n {
                -1
            } else {
                let hi = data.iter().map(|&m| c.h[m]).max().unwrap();
                let lo = data.iter().map(|&m| c.l[m]).min().unwrap();
                (i128::from(hi - lo) * i128::from(SCALE) / i128::from(c.c[t])) as i32
            };
            assert_eq!(v[t], want, "n {n} t {t}");
        }
    }
}

#[test]
fn native_specs_are_the_old_series() {
    let s = sym(walk(500, 9, 0));
    assert!(std::ptr::eq(
        s.col(ColSpec::Natr(30)).unwrap(),
        s.natr_for(30).unwrap()
    ));
    assert!(std::ptr::eq(
        s.col(ColSpec::Natr(5)).unwrap(),
        s.vol_for(1).unwrap()
    ));
    assert!(std::ptr::eq(
        s.col(ColSpec::Rv(60)).unwrap(),
        s.vol_for(8).unwrap()
    ));
    assert!(s.col(ColSpec::Natr(7)).is_none());
    // новые источники: свой слот, повторное обращение — тот же ряд; слоты кончаются — `None`
    let a = s.col(ColSpec::AtrW(14)).unwrap().as_ptr();
    let b = s.col(ColSpec::Range(30)).unwrap().as_ptr();
    assert_ne!(a, b);
    assert_eq!(s.col(ColSpec::AtrW(14)).unwrap().as_ptr(), a);
    for p in 0..MAX_COLS - 2 {
        assert!(s.col(ColSpec::AtrW(100 + p as u16)).is_some());
    }
    assert!(s.col(ColSpec::AtrW(999)).is_none());
    assert_eq!(s.col(ColSpec::Range(30)).unwrap().as_ptr(), b);
}

#[test]
fn col_table_dedups_and_caps() {
    let t = ColTable::build([
        ColSpec::Natr(30),
        ColSpec::AtrW(30),
        ColSpec::AtrW(30),
        ColSpec::Rv(60),
    ])
    .unwrap();
    assert_eq!(t.len(), 1);
    assert!(ColTable::build((2..2 + MAX_COLS as u16).map(ColSpec::AtrW)).is_ok());
    assert!(ColTable::build((2..3 + MAX_COLS as u16).map(ColSpec::AtrW)).is_err());
}

#[test]
fn spec_text_round_trip() {
    for (t, s) in [
        ("natr30", ColSpec::Natr(30)),
        ("natr5", ColSpec::Natr(5)),
        ("rv60", ColSpec::Rv(60)),
        ("atrw30", ColSpec::AtrW(30)),
        ("bbw20k2", ColSpec::BbW { n: 20, k_m: 2000 }),
        ("bbw20k2.5", ColSpec::BbW { n: 20, k_m: 2500 }),
        ("bbw50k0.125", ColSpec::BbW { n: 50, k_m: 125 }),
        ("rng60", ColSpec::Range(60)),
    ] {
        assert_eq!(parse_col(t).unwrap(), s, "{t}");
        assert_eq!(s.to_string(), t);
    }
    for bad in [
        "natr7", "rv1", "atrw1", "atrw1441", "bbw20", "bbw20k0", "bbw1k2", "rng0", "rng", "ema20",
        "atrw-3",
    ] {
        assert!(parse_col(bad).is_err(), "{bad}");
    }
}

#[test]
fn keys_ug_ue_parse_validate_print() {
    let (_, base) = parse_variant("a s=4").unwrap();
    let (_, p) = parse_variant("a s=4 ug=atrw30 ue=bbw20k2").unwrap();
    p.validate().unwrap();
    assert_eq!(p.sig.ug, Some(ColSpec::AtrW(30)));
    assert_eq!(p.exit.ue, Some(ColSpec::BbW { n: 20, k_m: 2000 }));
    let (d0, d1) = (fingerprint(&base), fingerprint(&p));
    assert!(!d0.contains(" ug:") && !d0.contains(" ue:"), "{d0}");
    assert!(
        d1.contains("ug: atrw30") && d1.contains("ue: bbw20k2"),
        "{d1}"
    );
    let (k0, k1) = (cfg_key_text(&base.sig), cfg_key_text(&p.sig));
    assert!(!k0.contains("ug="));
    assert_eq!(k1, format!("{k0},ug=atrw30"));
    let e = format!("{:#}", parse_variant("a ug=rng60 nf=8").unwrap_err());
    assert!(e.contains("nf ≠ 0 несовместимы"), "{e}");
    assert!(parse_variant("a ug=foo").is_err());
    // строка ключей графа печатает ug/ue только когда заданы
    assert!(!keys_line(&base).unwrap().contains("ug="));
    let kl = keys_line(&p).unwrap();
    assert!(
        kl.contains("ug=atrw30") && kl.contains("ue=bbw20k2"),
        "{kl}"
    );
}

#[test]
fn gate_and_exit_units_follow_keys() {
    let s = sym(walk(1000, 21, 0));
    let (_, base) = parse_variant("a").unwrap();
    let (_, p) = parse_variant("a ug=natr30 ue=natr30").unwrap();
    let (_, q) = parse_variant("a ug=atrw30 ue=rng60").unwrap();
    assert!(std::ptr::eq(
        gate_unit(&s, &base.sig).unwrap(),
        gate_unit(&s, &p.sig).unwrap()
    ));
    let atr = s.col(ColSpec::AtrW(30)).unwrap();
    assert!(std::ptr::eq(gate_unit(&s, &q.sig).unwrap(), atr));
    let rng = s.col(ColSpec::Range(60)).unwrap();
    for t in [100, 500, 999] {
        assert_eq!(exit_natr(&s, &base.exit, t), exit_natr(&s, &p.exit, t));
        assert_eq!(exit_natr(&s, &q.exit, t), i64::from(rng[t - 1]));
    }
}

fn lower_text(g: &str) -> anyhow::Result<Params> {
    lower(&serde_json::from_str(g).unwrap())
}

#[test]
fn graph_vol_sources_lower_to_keys() {
    // ATR Уайлдера вместо NATR во всех гнёздах единицы → ug/ue
    let g = r#"{"v":1,"ind":[{"id":"atr","kind":"vol.atrw","p":{"p":30}}],
        "sens":[{"id":"live","kind":"live","in":{"unit":"atr"}}],
        "act":[{"id":"lad","kind":"ladder","in":{"unit":"atr"}},{"id":"tr","kind":"trail","in":{"unit":"atr"}},
               {"id":"kl","kind":"kill_level","in":{"unit":"atr"}}]}"#;
    let p = lower_text(g).unwrap();
    assert_eq!(
        (p.sig.ug, p.exit.ue),
        (Some(ColSpec::AtrW(30)), Some(ColSpec::AtrW(30)))
    );
    assert_eq!(keys_line(&p).unwrap(), "ug=atrw30 ue=atrw30");
    // NATR — прежние ключи (natr_p / natr_exit_p), без ug/ue
    let g = r#"{"v":1,"ind":[{"id":"n","kind":"vol.natr","p":{"p":60}},{"id":"b","kind":"vol.bbw","p":{"n":20,"k":2}}],
        "sens":[{"id":"live","kind":"live","in":{"unit":"n"}}],
        "act":[{"id":"s","kind":"stop","in":{"unit":"n"}}]}"#;
    let p = lower_text(g).unwrap();
    assert_eq!((p.sig.natr_p, p.exit.natr_p), (60, 60));
    assert_eq!((p.sig.ug, p.exit.ue), (None, None));
    assert_eq!(keys_line(&p).unwrap(), "natr_p=60 natr_exit_p=60");
    // NATR 5 у выхода — не прежний период выхода → ue
    let g = r#"{"v":1,"ind":[{"id":"n","kind":"vol.natr","p":{"p":5}}],"act":[{"id":"s","kind":"stop","in":{"unit":"n"}}]}"#;
    assert_eq!(lower_text(g).unwrap().exit.ue, Some(ColSpec::Natr(5)));
    // без проводов — как раньше
    let g = r#"{"v":1,"ind":[{"id":"atr","kind":"vol.atrw","p":{"p":30}}]}"#;
    assert!(lower_text(g).unwrap() == Params::base());
}

#[test]
fn graph_vol_refusals() {
    for (g, want) in [
        (
            r#"{"v":1,"ind":[{"id":"a","kind":"vol.atrw","p":{"p":30}},{"id":"r","kind":"vol.rng","p":{"n":60}}],
               "act":[{"id":"l","kind":"ladder","in":{"unit":"a"}},{"id":"s","kind":"stop","in":{"unit":"r"}}]}"#,
            "разные единицы у выходов",
        ),
        (
            r#"{"v":1,"act":[{"id":"l","kind":"ladder","in":{"unit":"zz"}}]}"#,
            "нет источника vol с id «zz»",
        ),
        (
            r#"{"v":1,"ind":[{"id":"a","kind":"vol.atrw","p":{"p":30}}],"sens":[{"id":"z","kind":"zone","in":{"unit":"a"}}]}"#,
            "нет гнезда «unit»",
        ),
        (
            r#"{"v":1,"ind":[{"id":"a","kind":"vol.atrw","p":{"n":30}}]}"#,
            "нет ключа «n»",
        ),
        (
            r#"{"v":1,"ind":[{"id":"a","kind":"vol.atrw","p":{"p":1}}]}"#,
            "вне 2…1440",
        ),
        (
            r#"{"v":1,"act":[{"id":"a","kind":"vol.atrw","p":{"p":30}}]}"#,
            "слой ind",
        ),
        (
            r#"{"v":1,"ind":[{"id":"a","kind":"vol.atrw","p":{"p":30}},{"id":"a","kind":"vol.rng","p":{"n":5}}]}"#,
            "повтор id",
        ),
    ] {
        let e = format!("{:#}", lower_text(g).unwrap_err());
        assert!(e.contains(want), "{g}: {e}");
    }
}
