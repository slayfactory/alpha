use super::*;
use crate::breakout::fingerprint::fingerprint;
use crate::breakout::params::{parse_variant, parse_variant_on};
use std::collections::HashMap;

/// Engine line of the live «Trades» run `fx300rk` (`/data/p42-review/fx300rk/log/cells.log`: anchor V0nt + keys of meta.json).
const FX300RK: &str = "lat=4 latx=4 pk=1 pb=1 fh=4 fk=120 fm=50 fb=0.5 ew=5 ex=0 tt=20 tb=0.1 rf=0.2 rs=2 bm=1 e=0.15 e2=0.05 t24=12 \
pk=0 pb=0 fh=0 fm=0 tt=0 tb=0 rs=0 ban=0 bm=1 e=0.15 e2=0.05 ew=5 fc=0 ft=0 fw=30 fx=300 lat=4 latx=4 li=1 lm=1 lr=1 lz=1 pp=1 rf=0.2 rk=1 s=4 t24=12";

fn round_trip(p: &Params) -> Params {
    let text = export(p, "t", "short", "").unwrap();
    lower(&serde_json::from_str(&text).unwrap()).unwrap()
}

fn set_keys() -> Vec<String> {
    let src = include_str!("../params.rs");
    let body = &src[src.find("pub fn set(").unwrap()..src.find("pub fn validate(").unwrap()];
    let mut out = Vec::new();
    for l in body.lines() {
        let t = l.trim_start();
        if let Some(rest) = t.strip_prefix('"') {
            if let Some((k, tail)) = rest.split_once('"') {
                if tail.trim_start().starts_with("=>") && k != "lo" && k != "hi" {
                    out.push(k.to_string());
                }
            }
        }
    }
    out
}

#[test]
fn every_set_key_is_in_one_block() {
    let keys = set_keys();
    assert!(keys.len() > 120, "{}", keys.len());
    let mut n: HashMap<&str, usize> = HashMap::new();
    for b in BLOCKS {
        for (k, _) in b.keys {
            *n.entry(k).or_default() += 1;
        }
    }
    for k in &keys {
        assert_eq!(
            n.get(k.as_str()),
            Some(&1),
            "ключ {k}: блоков {:?}",
            n.get(k.as_str())
        );
    }
    assert_eq!(
        n.len(),
        keys.len(),
        "в блоках есть ключи, которых нет в Params::set"
    );
}

/// A value different from the default, in the key's units.
fn other(base: &Params, k: &str, ty: Ty) -> Value {
    let v = get(base, k).unwrap();
    match ty {
        Str => Value::from("ROW"),
        LoHi => Value::from("hi"),
        OptNum => Value::from(0.5),
        Flag => Value::from(1 - v.as_u64().unwrap()),
        Int => Value::from(v.as_i64().unwrap() + 1),
        Milli => Value::from(v.as_f64().unwrap() + 0.125),
        Musd | Hour => Value::from(v.as_f64().unwrap() + 0.5),
        Spec => Value::from("atrw14"),
    }
}

#[test]
fn each_key_reads_what_set_writes() {
    let base = Params::base();
    for b in BLOCKS {
        for &(k, ty) in b.keys {
            if let Some(t) = val_text(b.kind, k, ty, &get(&base, k).unwrap()).unwrap() {
                let mut p = base.clone();
                p.set(k, &t).unwrap();
                assert!(p == base, "{k}: умолчание {t} не возвращает базу");
            }
            let v = other(&base, k, ty);
            let mut p = base.clone();
            p.set(k, &val_text(b.kind, k, ty, &v).unwrap().unwrap())
                .unwrap();
            assert!(p != base, "{k}: значение {v} не меняет параметры");
            let g = get(&p, k).unwrap();
            let same = match (g.as_f64(), v.as_f64()) {
                (Some(a), Some(b)) => (a - b).abs() < 1e-9,
                _ => g == v,
            };
            assert!(same, "{k}: чтение не то поле ({g} ≠ {v})");
        }
    }
}

#[test]
fn round_trip_per_block() {
    let base = Params::base();
    for b in BLOCKS {
        let mut p = base.clone();
        for &(k, ty) in b.keys {
            p.set(
                k,
                &val_text(b.kind, k, ty, &other(&base, k, ty))
                    .unwrap()
                    .unwrap(),
            )
            .unwrap();
        }
        let q = round_trip(&p);
        assert_eq!(fingerprint(&q), fingerprint(&p), "блок {}", b.kind);
        assert!(q == p, "блок {}", b.kind);
        let mut r = base.clone();
        for kv in keys_line(&p).unwrap().split_whitespace() {
            let (k, v) = kv.split_once('=').unwrap();
            r.set(k, v).unwrap();
        }
        assert!(r == p, "блок {}: строка ключей графа", b.kind);
    }
}

#[test]
fn live_fx300rk_round_trip() {
    let (_, p) = parse_variant(&format!("k7450001 {FX300RK}")).unwrap();
    let q = round_trip(&p);
    q.validate().unwrap();
    assert_eq!(fingerprint(&q), fingerprint(&p));
    assert!(q == p);
    let (_, r) = parse_variant(&format!("x {}", keys_line(&p).unwrap())).unwrap();
    assert!(r == p);
    // an empty variant line over a graph = the graph; the line's keys go over the blocks
    let (_, v) = parse_variant_on("k7450001", &q).unwrap();
    assert!(v == p);
    let (_, v) = parse_variant_on("k7450001 e=0.2 fx=240", &q).unwrap();
    assert_eq!((v.sig.e_pm, v.sig.fx_min, v.sig.fw_min), (200, 240, 30));
}

fn refused(g: &str) -> String {
    format!(
        "{:#}",
        lower(&serde_json::from_str(g).unwrap()).unwrap_err()
    )
}

#[test]
fn refusals() {
    let ok = r#"{"v":1,"sens":[{"id":"zone","kind":"zone","p":{"e":0.2}}]}"#;
    assert_eq!(
        lower(&serde_json::from_str(ok).unwrap()).unwrap().sig.e_pm,
        200
    );
    for (g, want) in [
        (r#"{"v":3}"#, "v = 1"),
        (r#"{"v":1,"wires":[]}"#, "верхнего уровня"),
        (
            r#"{"v":1,"sens":[{"id":"z","kind":"zone","p":{"zz":1}}]}"#,
            "нет ключа «zz»",
        ),
        (
            r#"{"v":1,"sens":[{"id":"z","kind":"zone","p":{"s":4}}]}"#,
            "нет ключа «s»",
        ),
        (
            r#"{"v":1,"sens":[{"id":"z","kind":"warp"}]}"#,
            "неизвестный вид",
        ),
        (r#"{"v":1,"ind":[{"id":"z","kind":"zone"}]}"#, "слой sens"),
        (
            r#"{"v":1,"sens":[{"id":"a","kind":"zone"},{"id":"b","kind":"zone"}]}"#,
            "повторён",
        ),
        (
            r#"{"v":1,"sens":[{"id":"a","kind":"zone"},{"id":"a","kind":"fresh"}]}"#,
            "повтор id",
        ),
        (
            r#"{"v":1,"sens":[{"id":"z","kind":"zone","p":{"e":"0.2"}}]}"#,
            "не того типа",
        ),
        (
            r#"{"v":1,"sens":[{"id":"z","kind":"zone","x":1}]}"#,
            "поле блока",
        ),
        (
            r#"{"v":1,"sens":[{"id":"f","kind":"feature","p":{"fo":"mid"}}]}"#,
            "не того типа",
        ),
    ] {
        let e = refused(g);
        assert!(e.contains(want), "{g}: {e}");
    }
}
