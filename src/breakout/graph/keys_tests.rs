use super::*;
use crate::breakout::graph::v2::catalog;
use std::collections::HashMap;

const SECTIONS: &[&str] = &[
    "Уровень",
    "Сигнал и фильтры",
    "Вход",
    "Выход",
    "Портфель",
    "Издержки",
];

#[test]
fn every_block_key_has_one_row_and_back() {
    let rows = rows().unwrap();
    let mut n: HashMap<&str, usize> = HashMap::new();
    for r in &rows {
        *n.entry(r.key).or_default() += 1;
        assert!(ty_of(r.key).is_some(), "keys.tsv: {} нет в BLOCKS", r.key);
        assert!(
            SECTIONS.contains(&r.section),
            "{}: раздел {}",
            r.key,
            r.section
        );
        assert!(
            r.field.contains('.') || ["mk", "ek", "xb"].contains(&r.field),
            "{}: поле {}",
            r.key,
            r.field
        );
    }
    for b in BLOCKS {
        for (k, _) in b.keys {
            assert_eq!(
                n.get(k),
                Some(&1),
                "ключ {k}: строк в keys.tsv {:?}",
                n.get(k)
            );
        }
    }
    assert_eq!(n.len(), rows.len());
}

#[test]
fn tips_are_short() {
    for r in rows().unwrap() {
        let w = r.tip.split_whitespace().count();
        assert!(
            (1..=TIP_WORDS).contains(&w),
            "{}: подсказка {w} слов: {}",
            r.key,
            r.tip
        );
    }
}

#[test]
fn table_defaults_are_base() {
    let t = table().unwrap();
    let base = Params::base();
    for r in t.as_array().unwrap() {
        let k = r["key"].as_str().unwrap();
        assert_eq!(r["def"], get(&base, k).unwrap(), "{k}");
    }
    let nr = t
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["key"] == "nr")
        .unwrap();
    assert_eq!(nr["ty"], "milli");
}

#[test]
fn presets_parse_and_compose() {
    check_presets().unwrap();
    let p = presets().unwrap();
    assert_eq!(
        p["v1-own"]["line"],
        "fh=0 lm=1 lz=1 pp=1 li=1 pb=0 ban=0 pk=0 lr=1 fw=30 ft=0 fm=0 fc=0"
    );
    assert_eq!(
        p["funnel"]["line"],
        "fh=0 lm=1 lz=1 pp=1 li=1 pb=0 ban=0 pk=0 lr=1 fk=30 fb=1"
    );
    assert_eq!(
        preset_full("V0nt").unwrap(),
        "bm=1 e=0.15 e2=0.05 ew=5 fh=4 fm=50 lat=4 latx=4 pb=1 pk=1 rf=0.2 rs=2 s=4 t24=12 tb=0.1 tt=20 tt=0"
    );
    assert!(preset_full("нет").is_err());
}

/// `tools/p42/engine_keys.json` and the page's `catalog.json` — the output of `alpha breakout keys --json` of this code
/// (regenerate: `alpha breakout keys --json > tools/p42/engine_keys.json`, the same file goes to `trades-app/src/ctor/catalog.json`).
#[test]
fn generated_files_are_fresh() {
    let cat = catalog().unwrap();
    for (name, text) in [
        (
            "tools/p42/engine_keys.json",
            include_str!("../../../tools/p42/engine_keys.json"),
        ),
        (
            "tools/p42/trades-app/src/ctor/catalog.json",
            include_str!("../../../tools/p42/trades-app/src/ctor/catalog.json"),
        ),
    ] {
        let v: Value = serde_json::from_str(text).unwrap();
        assert!(
            v == cat,
            "{name} устарел: пересобрать `alpha breakout keys --json`"
        );
    }
}

fn p(line: &str) -> Result<Params> {
    parse_variant(&format!("x {line}")).map(|(_, p)| p)
}

#[test]
fn nr_is_a_share_with_legacy_milli() {
    let a = p("nq=1 nr=0.7").unwrap();
    assert_eq!(a.sig.nr_m, 700);
    assert!(
        a == p("nq=1 nr=700").unwrap(),
        "прежняя запись ×1000 — то же"
    );
    assert_eq!(get(&a, "nr").unwrap(), Value::from(0.7));
    assert_eq!(p("nq=1 nr=1").unwrap().sig.nr_m, 1000);
    assert_eq!(p("nq=1 nr=10").unwrap().sig.nr_m, 10);
    assert!(p("nq=1 nr=700.5").is_err());
    assert!(p("nq=1 nr=-0.5").is_err());
    assert!(p("nq=1 nr=0.0001").is_err(), "0 при nq>0 — ошибка validate");
}

#[test]
fn set_is_strict() {
    for bad in [
        "fw=-30", "ft=300", "pp=0.4", "pp=2", "k=2.5", "lx=-1", "busy=-1", "p=1.5", "q=nan",
        "fw=inf", "zz=1", "fh=-4",
    ] {
        assert!(p(bad).is_err(), "{bad} должно быть ошибкой");
    }
    assert_eq!(p("fw=30.0").unwrap().sig.fw_min, 30);
    assert_eq!(p("fh=1.5").unwrap().sig.fr_h_min, 90);
    assert_eq!(p("kd=2").unwrap().sig.lv.kd, 0, "kd=2 — прежнее имя базы");
    assert!(p("pp=1 pk=0").unwrap().sig.lv.pp);
}
