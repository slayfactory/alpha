//! TK-776 V3 (arch-776v3 §4.4, §6 G-E): единица каждой механики выхода (`utp`…`uxb`, `Units`), источники гнёзд `slope`/`vx`/`prio`
//! (`ulsl`, `uvx`, `upr`), `ev`/`vs`/`vz` текстом; опускание графа v2 с разными источниками у гнёзд выхода.

use super::cli::reject_tick_only;
use super::data::{ColSpec, Cols, SCALE, VOL_COL};
use super::graph::{keys_line, lower};
use super::params::{parse_variant, Params, N_UNITS, UNIT_KEYS, U_LS, U_TP, U_TR, U_XB};
use super::sigcache::cfg_key_text;
use super::tests::{set, sym};
use super::tick::{entry_stop_px, exit_natr, exit_units, unit_used, LevelCtx, Units};
use super::Side;
use crate::breakout::fingerprint::fingerprint;
use serde_json::{json, Value};

fn walk(upto: usize, seed: u64) -> Cols {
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
        let o = p;
        p = (p + (next() % 2001 - 1000) as f64 / 10_000.0).max(1.0);
        let h = o.max(p) + (next() % 500) as f64 / 10_000.0;
        let l = o.min(p) - (next() % 500) as f64 / 10_000.0;
        set(&mut c, m, o, h, l, p);
    }
    c
}

fn all_units(spec: &str) -> String {
    UNIT_KEYS
        .iter()
        .map(|k| format!("{k}={spec}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Ключи `u*`: разбор, `Debug` (только заданные), ничего не меняют без задания; `breakout run` их отвергает.
#[test]
fn unit_keys_parse_and_print() {
    let (_, base) = parse_variant("a").unwrap();
    let (_, p) = parse_variant(&format!("a {}", all_units("natr30"))).unwrap();
    for (i, k) in UNIT_KEYS.iter().enumerate() {
        assert_eq!(p.exit.um[i], Some(ColSpec::Natr(30)), "{k}");
    }
    let d = fingerprint(&p);
    for k in UNIT_KEYS {
        assert!(d.contains(&format!("{k}: natr30")), "{k}: {d}");
    }
    assert!(!fingerprint(&base).contains("utp"));
    assert_eq!(base.exit.um, [None; N_UNITS]);
    // сигнальная часть и её ключ кэша не меняются
    assert_eq!(cfg_key_text(&p.sig), cfg_key_text(&base.sig));
    assert!(reject_tick_only(&p, "a").is_err());
    assert!(reject_tick_only(&base, "a").is_ok());
    assert!(parse_variant("a utr=foo").is_err());
    let kl = keys_line(&p).unwrap();
    assert!(
        kl.contains("utp=natr30") && kl.contains("uxb=natr30"),
        "{kl}"
    );
}

/// `ev`/`vs`/`vz` текстом: источник с кодом — код (прежний `Debug`), иной — `VOL_COL` + источник; `uvx`/`upr`/`ulsl` требуют своей механики.
#[test]
fn source_keys_accept_any_spec() {
    let (_, a) = parse_variant("a ev=3 ea=1").unwrap();
    let (_, b) = parse_variant("a ev=natr30 ea=1").unwrap();
    assert!(a == b);
    assert_eq!(fingerprint(&a), fingerprint(&b));
    let (_, c) = parse_variant("a ev=atrw30 ea=1").unwrap();
    assert_eq!((c.sig.ev, c.sig.evc), (VOL_COL, Some(ColSpec::AtrW(30))));
    assert!(fingerprint(&c).contains("ev: atrw30"));
    assert!(cfg_key_text(&c.sig).contains(",ev=atrw30,"));
    // число после текста снимает источник
    let (_, d) = parse_variant("a ev=atrw30 ev=3 ea=1").unwrap();
    assert!(d == a);

    let (_, v) = parse_variant("a vf=1 vs=rng60 va=1").unwrap();
    assert_eq!((v.exit.vs, v.exit.vsc), (VOL_COL, Some(ColSpec::Range(60))));
    assert!(fingerprint(&v).contains("vs: rng60"));
    assert!(parse_variant("a vf=1 vs=rng60 va=1 vz=rng60 vr=1").is_err());
    assert!(parse_variant("a vf=1 vs=rng60 va=1 vz=atrw30 vr=1").is_ok());
    assert!(parse_variant("a vs=rng60").is_err(), "vs без vf");

    for (line, want) in [
        ("a uvx=atrw30", "uvx"),
        ("a upr=atrw30", "upr"),
        ("a ulsl=atrw30", "ulsl"),
    ] {
        let e = format!("{:#}", parse_variant(line).unwrap_err());
        assert!(e.contains(want), "{line}: {e}");
    }
    let (_, x) = parse_variant("a vx=1 uvx=atrw30 pr=1 upr=bbw20k2").unwrap();
    assert_eq!(
        (x.sig.uvx, x.port.upr),
        (
            Some(ColSpec::AtrW(30)),
            Some(ColSpec::BbW { n: 20, k_m: 2000 })
        )
    );
    assert!(cfg_key_text(&x.sig).ends_with(",uvx=atrw30"));
    assert!(fingerprint(&x).contains("upr: bbw20k2"));
    let specs: Vec<ColSpec> = x.col_specs().collect();
    assert_eq!(specs.len(), 2);
    assert!(x.has_v3_units());
    let (_, base) = parse_variant("a").unwrap();
    assert!(!base.has_v3_units());
}

/// `exit_units`: без `u*` все слоты = единица выхода; `u*` — ряд своего источника на той же минуте; явные `u*=natr30` = без них (G-E в малом).
#[test]
fn exit_units_read_their_source() {
    let s = sym(walk(1200, 7));
    let (_, base) = parse_variant("a").unwrap();
    let (_, all) = parse_variant(&format!("a {}", all_units("natr30"))).unwrap();
    let (_, tr) = parse_variant("a utr=rng60").unwrap();
    let rng = s.col(ColSpec::Range(60)).unwrap();
    for t in [100, 600, 1100] {
        let n = exit_natr(&s, &base.exit, t);
        assert_eq!(exit_units(&s, &base.exit, t), Units::from(n));
        assert_eq!(exit_units(&s, &all.exit, t), Units::from(n));
        let u = exit_units(&s, &tr.exit, t);
        assert_eq!(u.v[U_TR], i64::from(rng[t - 1]));
        assert_eq!((u.base, u.v[U_TP]), (n, n));
    }
}

/// Условие входа: каждая включённая механика с единицей > 0; без `u*` — прежнее `natr > 0`.
#[test]
fn entry_needs_every_used_unit() {
    let (_, base) = parse_variant("a").unwrap();
    let ex = &base.exit;
    let used = unit_used(ex, false);
    assert!(used[U_TP] && used[U_TR] && !used[U_LS] && !used[U_XB]);
    assert!(Units::from(5).ok(ex, false));
    assert!(!Units::from(-1).ok(ex, false));
    // единица выхода без значения, но обе включённые механики со своей единицей — вход есть
    let mut u = Units::from(-1);
    u.v[U_TP] = 7;
    u.v[U_TR] = 7;
    assert!(u.ok(ex, false));
    assert!(!u.ok(ex, true), "xb включён — его единица нужна");
    u.v[U_TR] = -1;
    assert!(!u.ok(ex, false));
    // трейл снят — его единица не нужна
    let (_, p) = parse_variant("a tr=0").unwrap();
    assert!(u.ok(&p.exit, false));
}

/// Механика берёт свою единицу: стоп за зоной (`ls`) — `v[U_LS]`, смена единицы лестницы его не трогает.
#[test]
fn pos_uses_unit_of_its_mechanic() {
    let (_, p) = parse_variant("a ls=1").unwrap();
    let px = 100 * SCALE;
    let lc = LevelCtx {
        lp: px,
        far: px,
        rng: None,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: None,
        pre: None,
        tk_ext: None,
        ext24: 0,
        ps: 0,
        lv: [0; 8],
        lv_n: 0,
        rm_tk: 0,
        lot2: false,
        xd_ms: None,
        xbe_ms: None,
        l2s_ms: None,
        s1_end: None,
        sk: Default::default(),
    };
    let one = SCALE / 100; // 1 % цены
    let st = |u: Units| entry_stop_px(px, Side::Long, u, &p.exit, Some(lc), 0);
    assert_eq!(st(Units::from(one)), px - px / 100);
    let mut u = Units::from(one);
    u.v[U_LS] = 2 * one;
    assert_eq!(st(u), px - 2 * px / 100);
    let mut u = Units::from(one);
    u.v[U_TP] = 3 * one;
    assert_eq!(st(u), px - px / 100);
}

const DEFAULT: &str = include_str!("graph/default.graph.json");

fn g0() -> Value {
    serde_json::from_str(DEFAULT).unwrap()
}

fn add_src(g: &mut Value, id: &str, kind: &str, p: Value) {
    g["blocks"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": id, "kind": kind, "p": p}));
    g["wires"]
        .as_array_mut()
        .unwrap()
        .push(json!(["m1.bars", format!("{id}.bars")]));
}

fn rewire(g: &mut Value, to: &str, from: &str) {
    for w in g["wires"].as_array_mut().unwrap() {
        if w[1] == to {
            w[0] = json!(from);
        }
    }
}

/// V3: каждое гнездо выхода — свой источник; единица выхода — источник большинства (прежний ключ), прочие — `u*`.
#[test]
fn graph_v2_lowers_unit_per_exit_socket() {
    let base = lower(&g0()).unwrap();
    // трейл — диапазон 60, лестница — NATR 30 (большинство с «Живостью» не считается: гнёзд выхода два, ничья — первое по каталогу, лестница)
    let mut g = g0();
    add_src(&mut g, "rng", "vol.rng", json!({"n": 60}));
    rewire(&mut g, "trail.unit", "rng.vol");
    let p = lower(&g).unwrap();
    assert_eq!(p.exit.um[U_TR], Some(ColSpec::Range(60)));
    assert_eq!((p.exit.natr_p, p.exit.ue), (30, None));
    let mut want = base.clone();
    want.exit.um[U_TR] = Some(ColSpec::Range(60));
    assert!(p == want);
    let kl = keys_line(&p).unwrap();
    assert!(kl.contains("utr=rng60") && !kl.contains("ue="), "{kl}");
    // лестница — ATR Wilder 30, трейл — NATR 30: ничья, единица выхода — лестницы (ue), трейл — utr=natr30
    let mut g = g0();
    add_src(&mut g, "atr", "vol.atrw", json!({"p": 30}));
    rewire(&mut g, "ladder.unit", "atr.vol");
    let p = lower(&g).unwrap();
    assert_eq!(p.exit.ue, Some(ColSpec::AtrW(30)));
    assert_eq!(p.exit.um[U_TR], Some(ColSpec::Natr(30)));
    assert_eq!(p.exit.um[U_TP], None);
}

/// V3: `width`/`src`/`regime`, `mera` потолка, `prio`, `slope` — любой источник.
#[test]
fn graph_v2_lowers_any_source_sockets() {
    let mut g = g0();
    add_src(&mut g, "atr", "vol.atrw", json!({"p": 30}));
    for b in g["blocks"].as_array_mut().unwrap() {
        match b["id"].as_str().unwrap() {
            "zone" => b["p"]["ea"] = json!(1),
            "slots" => b["p"]["pr"] = json!(1),
            _ => {}
        }
    }
    let w = g["wires"].as_array_mut().unwrap();
    w.push(json!(["atr.vol", "zone.width"]));
    w.push(json!(["atr.vol", "slots.prio"]));
    let p = lower(&g).unwrap();
    assert_eq!((p.sig.ev, p.sig.evc), (VOL_COL, Some(ColSpec::AtrW(30))));
    assert_eq!(p.port.upr, Some(ColSpec::AtrW(30)));
    // прежний источник — прежний ключ (код / без `upr`)
    let mut g = g0();
    for b in g["blocks"].as_array_mut().unwrap() {
        match b["id"].as_str().unwrap() {
            "zone" => b["p"]["ea"] = json!(1),
            "slots" => b["p"]["pr"] = json!(1),
            _ => {}
        }
    }
    let w = g["wires"].as_array_mut().unwrap();
    w.push(json!(["natr.vol", "zone.width"]));
    w.push(json!(["natr.vol", "slots.prio"]));
    let p = lower(&g).unwrap();
    assert_eq!((p.sig.ev, p.sig.evc, p.port.upr), (3, None, None));
    // потолок по ATR Wilder
    let mut g = g0();
    add_src(&mut g, "atr", "vol.atrw", json!({"p": 30}));
    g["blocks"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "cap", "kind": "sens.volcap", "p": {"vx": 2}}));
    let w = g["wires"].as_array_mut().unwrap();
    w.push(json!(["atr.vol", "cap.mera"]));
    w.push(json!(["cap.ok", "and.in"]));
    let p = lower(&g).unwrap();
    assert_eq!((p.sig.vx_pm, p.sig.uvx), (2000, Some(ColSpec::AtrW(30))));
    let q: Params = p.clone();
    assert!(q.col_specs().any(|s| s == ColSpec::AtrW(30)));
}
