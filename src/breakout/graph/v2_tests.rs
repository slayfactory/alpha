use super::*;
use crate::breakout::fingerprint::fingerprint;
use crate::breakout::graph::keys_line;
use crate::breakout::params::parse_variant;
use std::collections::HashMap;

/// Строка движка живого прогона «Сделок» `fx300rk` (как в `graph/tests.rs`).
const FX300RK: &str = "lat=4 latx=4 pk=1 pb=1 fh=4 fk=120 fm=50 fb=0.5 ew=5 ex=0 tt=20 tb=0.1 rf=0.2 rs=2 bm=1 e=0.15 e2=0.05 t24=12 \
pk=0 pb=0 fh=0 fm=0 tt=0 tb=0 rs=0 ban=0 bm=1 e=0.15 e2=0.05 ew=5 fc=0 ft=0 fw=30 fx=300 lat=4 latx=4 li=1 lm=1 lr=1 lz=1 pp=1 rf=0.2 rk=1 s=4 t24=12";

fn default_graph() -> Value {
    serde_json::from_str(DEFAULT_GRAPH).unwrap()
}

fn blocks(g: &mut Value) -> &mut Vec<Value> {
    g["blocks"].as_array_mut().unwrap()
}

fn wires(g: &mut Value) -> &mut Vec<Value> {
    g["wires"].as_array_mut().unwrap()
}

fn drop_block(g: &mut Value, id: &str) {
    blocks(g).retain(|b| b["id"] != id);
    let pre = format!("{id}.");
    wires(g).retain(|w| {
        !w[0].as_str().unwrap().starts_with(&pre) && !w[1].as_str().unwrap().starts_with(&pre)
    });
}

fn refused(g: &Value) -> String {
    format!("{:#}", lower(g).unwrap_err())
}

/// G-A (arch-776v3 §6): предустановка `default` (граф v2) = ключи fx300rk — `Params`, отпечаток и строка ключей.
#[test]
fn default_preset_is_fx300rk() {
    let (_, want) = parse_variant(&format!("k7450001 {FX300RK}")).unwrap();
    let got = lower(&default_graph()).unwrap();
    assert_eq!(fingerprint(&got), fingerprint(&want));
    assert!(got == want);
    assert_eq!(keys_line(&got).unwrap(), keys_line(&want).unwrap());
    // через общий вход `graph::lower` (как `--graph`)
    assert!(crate::breakout::graph::lower(&default_graph()).unwrap() == want);
}

#[test]
fn off_validates() {
    let p = Params::off();
    p.validate().unwrap();
    assert!(!p.exit.tr && p.exit.q_pct == 0 && p.exit.n_tp == 2 && p.port.p == 100_000);
    assert!(fingerprint(&p).contains("tr: false"));
    assert!(!fingerprint(&Params::base()).contains("tr:"));
}

/// Каждый ключ `Params::set` — ровно в одном виде v2 или в ключах проводов `WIRED_KEYS`.
#[test]
fn every_set_key_is_in_one_kind() {
    let src = include_str!("../params.rs");
    let body = &src[src.find("pub fn set(").unwrap()..src.find("pub fn validate(").unwrap()];
    let mut keys = Vec::new();
    for l in body.lines() {
        if let Some(rest) = l.trim_start().strip_prefix('"') {
            if let Some((k, tail)) = rest.split_once('"') {
                if tail.trim_start().starts_with("=>") && k != "lo" && k != "hi" {
                    keys.push(k.to_string());
                }
            }
        }
    }
    let mut n: HashMap<&str, usize> = HashMap::new();
    for kd in KINDS.iter().filter(|x| !is_vol(x)) {
        for (k, _, _) in kd.keys {
            *n.entry(k).or_default() += 1;
        }
    }
    for k in WIRED_KEYS {
        *n.entry(k).or_default() += 1;
    }
    for k in &keys {
        assert_eq!(n.get(k.as_str()), Some(&1), "ключ {k}");
    }
    assert_eq!(n.len(), keys.len());
}

/// Снятый блок = его механика выключена; NATR → ATR Wilder на всех проводах = `ug`/`ue`.
#[test]
fn remove_and_rewire() {
    let mut g = default_graph();
    drop_block(&mut g, "trail");
    let p = lower(&g).unwrap();
    assert!(!p.exit.tr);
    let mut want = lower(&default_graph()).unwrap();
    want.exit.tr = false;
    assert!(p == want);

    let mut g = default_graph();
    blocks(&mut g).push(json!({"id": "atr", "kind": "vol.atrw", "p": {"p": 30}}));
    wires(&mut g).push(json!(["m1.bars", "atr.bars"]));
    for w in wires(&mut g).iter_mut() {
        if w[0] == "natr.vol" {
            w[0] = json!("atr.vol");
        }
    }
    drop_block(&mut g, "natr");
    let p = lower(&g).unwrap();
    assert_eq!(p.sig.ug, Some(ColSpec::AtrW(30)));
    assert_eq!(p.exit.ue, Some(ColSpec::AtrW(30)));
    assert!(keys_line(&p).unwrap().contains("ug=atrw30 ue=atrw30"));
}

/// Один период на блок индикатора: второй NATR (15) на гнёздах выхода, NATR 30 — на «Живости» → старые ключи `natr_exit_p` / `natr_p`.
#[test]
fn two_natr_blocks_lower_to_old_keys() {
    let mut g = default_graph();
    blocks(&mut g).push(json!({"id": "natr15", "kind": "vol.natr", "p": {"p": 15}}));
    wires(&mut g).push(json!(["m1.bars", "natr15.bars"]));
    for w in wires(&mut g).iter_mut() {
        if w[0] == "natr.vol" && w[1] != "live.mera" {
            w[0] = json!("natr15.vol");
        }
    }
    let p = lower(&g).unwrap();
    assert_eq!((p.sig.natr_p, p.exit.natr_p), (30, 15));
    assert_eq!((p.sig.ug, p.exit.ue), (None, None));
}

type Edit = Box<dyn Fn(&mut Value)>;

#[test]
fn refusals() {
    let cases: Vec<(Edit, &str)> = vec![
        (
            Box::new(|g| drop_block(g, "natr")),
            "не подключено: Живость · mera",
        ),
        (Box::new(|g| drop_block(g, "entry")), "e2 требует ew"),
        (
            Box::new(|g| {
                drop_block(g, "entry");
                drop_block(g, "entry2");
            }),
            "нет входа",
        ),
        (
            Box::new(|g| drop_block(g, "stop")),
            "«Стоп от входа» — он обязателен",
        ),
        (
            Box::new(|g| drop_block(g, "zone")),
            "«Зона входа» — он обязателен",
        ),
        (
            Box::new(|g| drop_block(g, "exec")),
            "«Исполнение» — он обязателен",
        ),
        (Box::new(|g| drop_block(g, "levels")), "не подключено"),
        (
            Box::new(|g| wires(g).push(json!(["m1.bars", "live.mera"]))),
            "типы не совпадают (bars → vol)",
        ),
        (
            Box::new(|g| wires(g).push(json!(["natr.vol", "live.mera"]))),
            "второй провод",
        ),
        (
            Box::new(|g| wires(g).retain(|w| w[1] != "zone.ok" && w[0] != "zone.ok")),
            "Зона входа · ok",
        ),
        (
            Box::new(|g| blocks(g).push(json!({"id": "z2", "kind": "sens.zone"}))),
            "повторён",
        ),
        (
            Box::new(|g| blocks(g).push(json!({"id": "x", "kind": "warp"}))),
            "неизвестный вид",
        ),
        (
            Box::new(|g| wires(g).push(json!(["natr.vol", "zone.nope"]))),
            "нет гнезда «nope»",
        ),
        (
            Box::new(|g| {
                blocks(g).push(json!({"id": "rng", "kind": "vol.rng", "p": {"n": 60}}));
                wires(g).push(json!(["m1.bars", "rng.bars"]));
                wires(g).push(json!(["rng.vol", "kill.mera"]));
                blocks(g).push(json!({"id": "kill", "kind": "sens.kill", "p": {"fg": 1}}));
                wires(g).push(json!(["levels.levels", "kill.levels"]));
                wires(g).push(json!(["kill.ok", "and.in"]));
            }),
            "разные единицы у живости",
        ),
        (
            Box::new(|g| {
                blocks(g).push(json!({"id": "pv2", "kind": "lvl.source", "p": {"lx": 1}}));
                wires(g).push(json!(["m1.bars", "pv2.bars"]));
            }),
            "источник уровней — один",
        ),
    ];
    for (f, want) in cases {
        let mut g = default_graph();
        f(&mut g);
        let e = refused(&g);
        assert!(e.contains(want), "{want}: {e}");
    }
}

#[test]
fn catalog_has_every_kind_with_ports() {
    let c = catalog().unwrap();
    let kinds = c["kinds"].as_object().unwrap();
    assert_eq!(kinds.len(), KINDS.len());
    assert_eq!(c["ports"].as_object().unwrap().len(), 12);
    let lad = &kinds["take.ladder"];
    assert_eq!(lad["ins"][1]["unless"], "tpp");
    let q = lad["keys"]
        .as_array()
        .unwrap()
        .iter()
        .find(|k| k["key"] == "q")
        .unwrap();
    assert_eq!((q["def"].as_i64(), q["off"].as_i64()), (Some(50), Some(0)));
    for kd in KINDS {
        assert!(GROUPS.contains(&kd.group), "{}", kd.kind);
    }
}
