//! TK-808 (`pl`, `pn`, `ph`, `pf`, `pv`, `pz`): место первой пачки внутри проторговки — цепь, разрыв, порог, откат на зону `e`, POC.

use super::*;
use crate::breakout::params::parse_variant;
use crate::breakout::place::{bin_w, PChain, Prof};
use crate::breakout::store::DayTrades;
use crate::breakout::tick::{LoadStat, Tick};

fn with_keys(keys: &[(&str, &str)]) -> Params {
    let mut p = lv_params();
    p.set("ew", "5").expect("ew");
    for (k, v) in keys {
        p.set(k, v).expect("ключ");
    }
    p.validate().expect("проверка");
    p
}

/// Кандидаты фазы 1: (минута, порог `lx`, начало цепи `pc`).
fn cands(c: Cols, p: &Params) -> Vec<(usize, i64, u32)> {
    let s = sym(c);
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let mut cs = Vec::new();
    candidates(&s, &lv, &p.sig, Side::Long, &mut cs);
    cs.iter().map(|x| (x.t as usize, x.lx, x.pc)).collect()
}

/// Мир `level_world` (уровень 100,025 поставлен на `BORN`; `BORN…BORN+9` — закрытие 98,1, вне полосы 1 %): `BORN+10 … BORN+39` — проторговка
/// 99,5 (0,525 % под уровнем, вне зоны `e` 0,3 %), `BORN + 40` — минута `top` (high = закрытию), дальше 99,5.
fn world(top: f64, edit: &[(usize, f64, f64)]) -> Cols {
    let mut c = level_world();
    for m in BORN + 10..BORN + 300 {
        set(&mut c, m, 99.5, 99.5, 99.5, 99.5);
    }
    set(&mut c, BORN + 40, 99.5, top, 99.5, top);
    for &(m, h, l) in edit {
        set(&mut c, m, l, h, l, l);
    }
    c
}

fn pl2(extra: &[(&str, &str)]) -> Params {
    let mut k = vec![("e2", "0.05"), ("pl", "2"), ("pf", "80")];
    k.extend_from_slice(extra);
    with_keys(&k)
}

#[test]
fn pl_off_by_default_and_zone_e_is_unchanged() {
    // 99,65 — вне зоны e (край 99,725): без pl кандидата нет
    let off = cands(world(99.65, &[]), &with_keys(&[("e2", "0.05")]));
    assert!(off.iter().all(|&(t, _, _)| t != BORN + 40));
    assert!(off.iter().all(|&(_, lx, pc)| lx == 0 && pc == 0));
}

#[test]
fn pl2_threshold_is_share_of_the_range_height() {
    // цепь BORN+10…BORN+39 (30 минут ≥ pn 15), верх 99,5, H = 0,525; pf 80 → d1 = 0,42 → порог 99,605
    let on = cands(world(99.65, &[]), &pl2(&[]));
    assert_eq!(on.first(), Some(&(BORN + 40, px(99.605), 0)));
    // глубже в цепи (low 99,1 на BORN+20, в полосе 1 %) — верх ниже, H = 0,925 → порог 99,285: кандидат и на 99,5
    let deep = cands(world(99.65, &[(BORN + 20, 99.5, 99.1)]), &pl2(&[]));
    assert_eq!(deep.first().map(|x| x.1), Some(px(99.285)));
    assert!(deep.first().unwrap().0 < BORN + 40);
}

#[test]
fn pl2_chain_must_reach_pn_and_breaks_on_a_minute_outside_the_band() {
    // pn 40 > 30 минут цепи — порога нет; 99,65 вне зоны e — кандидата нет
    let short = cands(world(99.65, &[]), &pl2(&[("pn", "40")]));
    assert!(short.iter().all(|&(t, _, _)| t != BORN + 40));
    // low 98,9 на BORN+30 (ниже полосы 99,025) рвёт цепь: на BORN+40 в цепи 9 минут < 15
    let broken = cands(world(99.65, &[(BORN + 30, 99.5, 98.9)]), &pl2(&[]));
    assert!(broken.iter().all(|&(t, _, _)| t != BORN + 40));
    // пустая минута цепь не рвёт и не считается
    let mut c = world(99.65, &[]);
    set(&mut c, BORN + 30, 0.0, 0.0, 0.0, 0.0);
    let gap = cands(c, &pl2(&[]));
    assert_eq!(gap.first(), Some(&(BORN + 40, px(99.605), 0)));
}

#[test]
fn no_valid_threshold_falls_back_to_zone_e_only_with_pz1() {
    // 99,8 — в зоне e; цепь короче pn: pz 1 — кандидат зоны (lx 0), pz 0 — ничего
    let z1 = cands(world(99.8, &[]), &pl2(&[("pn", "40")]));
    assert!(z1.contains(&(BORN + 40, 0, 0)));
    let z0 = cands(world(99.8, &[]), &pl2(&[("pn", "40"), ("pz", "0")]));
    assert!(z0.iter().all(|&(t, _, _)| t != BORN + 40));
    // порог не дальше второй пачки (pf 5: d1 = 0,02625 ≤ e2 0,05) — тоже нет порога, зона e
    let near = cands(world(99.8, &[]), &pl2(&[("pf", "5")]));
    assert!(near.contains(&(BORN + 40, 0, 0)));
    // годный порог выключает зону e на минуте: 99,8 даёт кандидата порога, не зоны
    let on = cands(world(99.8, &[]), &pl2(&[]));
    assert!(on.contains(&(BORN + 40, px(99.605), 0)));
    assert!(!on.contains(&(BORN + 40, 0, 0)));
}

#[test]
fn pl2_candidate_carries_the_chain_top_as_the_ps_anchor() {
    // TK-813 (`ps`): опора стопа первой пачки — верх цепи (рама), у кандидата зоны `e` — 0
    let p = pl2(&[]);
    let s = sym(world(99.65, &[]));
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let mut cs = Vec::new();
    candidates(&s, &lv, &p.sig, Side::Long, &mut cs);
    let c = cs
        .iter()
        .find(|c| c.t as usize == BORN + 40)
        .expect("кандидат");
    assert_eq!((c.lx, c.pa), (px(99.605), px(99.5)));
    assert!(cs.iter().filter(|c| c.lx == 0).all(|c| c.pa == 0));
}

#[test]
fn pl3_candidate_carries_the_chain_start() {
    let p = with_keys(&[("e2", "0.05"), ("pl", "3")]);
    let on = cands(world(99.65, &[]), &p);
    // фаза 1: кандидат до верха цепи (99,5) или зоны e, порог — у фазы 2; начало цепи BORN+10 (+1)
    let c40 = on.iter().find(|x| x.0 == BORN + 40).expect("кандидат");
    assert_eq!((c40.1, c40.2), (0, (BORN + 10) as u32 + 1));
}

#[test]
fn chain_push_matches_back_and_sees_only_closed_minutes() {
    let mut c = world(99.65, &[(BORN + 20, 99.5, 99.1), (BORN + 50, 99.5, 98.9)]);
    set(&mut c, BORN + 33, 0.0, 0.0, 0.0, 0.0);
    let s = sym(c);
    let lp = px(100.025);
    let a = (lp, crate::breakout::place::band_lim(lp, 1000), BORN);
    let mut ch = PChain::default();
    for t in BORN..BORN + 80 {
        assert_eq!(ch, PChain::back(&s, 1, a, t), "минута {t}");
        if s.o[t] != 0 {
            ch.push(&s, 1, a, t);
        }
    }
    let at45 = PChain::back(&s, 1, a, BORN + 45);
    assert_eq!((at45.n, at45.start, at45.top), (34, BORN + 10, px(99.1)));
}

fn day(trades: &[(usize, f64, u64)]) -> DayTrades {
    DayTrades {
        ticks: trades
            .iter()
            .map(|&(m, p, _)| Tick::new(px(p), (m * 60_000) as u32, false))
            .collect(),
        qty: trades.iter().map(|x| x.2).collect(),
        qty_dec: 0,
        flags: 0,
        stat: LoadStat::default(),
    }
}

#[test]
fn poc_is_heaviest_bin_ties_go_closer_to_the_level_and_ignores_minute_t() {
    let lp = px(100.0);
    let w = bin_w(lp, 50, 1);
    assert_eq!(w, px(0.05));
    // корзины: 99,97 → 0, 99,93 → 1, 99,88 → 2; минута 30 (= t) и минута 4 (до начала цепи) не в профиле
    let d = day(&[
        (4, 99.81, 100),
        (10, 99.97, 1),
        (11, 99.93, 5),
        (12, 99.88, 5),
        (30, 99.82, 100),
    ]);
    let mut p = Prof::new(w, 5);
    p.add_day(Some(&d), 0, 1, lp, 30);
    // ничья 1 и 2 — ближе к уровню: корзина 1, d1 = 0,075 → порог 99,925
    assert_eq!(p.thr(lp, px(0.05)), Some(px(99.925)));
    // порог не дальше второй пачки — нет
    assert_eq!(p.thr(lp, px(0.08)), None);
    // нет количества — POC не определён
    let mut q = Prof::new(w, 5);
    q.add_day(None, 0, 1, lp, 30);
    assert_eq!(q.thr(lp, px(0.05)), None);
}

#[test]
fn place_keys_validation() {
    let ok = |v: &str| parse_variant(v).and_then(|(_, p)| p.validate().map(|_| p));
    assert!(ok("v ew=5 e2=0.05 pl=2").is_ok());
    assert!(ok("v ew=5 pl=2").is_err(), "pl без e2");
    assert!(ok("v ew=5 e2=0.05 pn=20").is_err(), "pn без pl");
    assert!(ok("v ew=5 e2=0.05 pl=4").is_err());
    assert!(ok("v ew=5 e2=0.05 pl=2 jw=33").is_err());
    assert!(ok("v ew=5 e2=0.05 pl=2 ph=0.05").is_err(), "ph > e2");
    assert!(ok("v ew=5 e2=0.05 pl=1 jd=0.05").is_err(), "jd > e2");
    assert!(ok("v ew=5 e2=0.05 pl=2 jk=3").is_err(), "jk — только pl 1");
    let (_, p) = parse_variant("v ew=5 pl=2 e2=0.05").unwrap();
    assert_eq!(p.sig.pe2_pm, p.exit.e2_pm, "порядок ключей любой");
    // отпечаток: выкл. — полей нет; pl = 1 — и ключи линии (разные jk — разные отпечатки)
    let st = crate::breakout::fingerprint::sig_text;
    assert!(!st(&Params::base().sig).contains("pl:"));
    let l3 = ok("v ew=5 e2=0.05 pl=1 jk=3").unwrap();
    let l4 = ok("v ew=5 e2=0.05 pl=1 jk=4").unwrap();
    assert!(st(&l3.sig).contains("pl: 1"));
    assert_ne!(st(&l3.sig), st(&l4.sig));
}
