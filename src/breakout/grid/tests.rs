//! TK-790: правила прохода портфеля, метрики отрезков и ключи клетки `breakout grid` на синтетических исходах.
//! Равенство сделок настоящему `breakout tick` — гейт `tools/p42/archive/tk790_gate.py` (байт в байт, обе окна).

use super::super::params::PortCfg;
use super::*;

fn out(sym: u16, entry_ms: i64, exit_ms: i64, net: f64, takes: u32, hard: bool) -> Outcome {
    Outcome {
        ok: true,
        hard,
        kind: if hard { "stop" } else { "rt" },
        sym,
        level: 0,
        sig_min: 0,
        sig_ms: entry_ms,
        entry_ms,
        exit_ms,
        entry_px: 1,
        takes,
        gross: net,
        fees: 0.0,
        funding: 0.0,
        net,
    }
}

fn no_trade() -> Outcome {
    let mut o = out(0, 0, 0, 0.0, 0, false);
    o.ok = false;
    o
}

fn pc(p: usize, cool_min: usize, m_stops: usize) -> PortCfg {
    PortCfg {
        cool_min,
        m_stops,
        mm_min: 60,
        s_glob: 99,
        w_min: 10,
        ww_min: 0,
        p,
        reentry: 0,
        zn: 0,
        sre: 0,
        srm: 0,
        busy: true,
        pr: 0,
        pw_ms: 0,
        upr: None,
    }
}

fn ent(ms: i64, slot: u32, lid: u32, sym: u16) -> Ent {
    Ent {
        ms,
        slot,
        lid,
        w: 0,
        sym,
        rn: 4,
        r1: 5,
        r24: 3,
        setok: true,
    }
}

/// Номера принятых слотов прохода по всем записям списка.
fn accepted(ents: &[Ent], outs: &[Outcome], pc: &PortCfg) -> Vec<u32> {
    let mut sc = Scratch::new(4, 8, 1);
    sc.pass = (0..ents.len() as u32).collect();
    let f = |s: u32| &outs[s as usize];
    run_pass(&mut sc, ents, pc, &f);
    sc.acc.clone()
}

#[test]
fn axes_give_19200_cells_per_set_and_9216000_nominal() {
    let per_set = E.len() * E2.len() * NATR.len() * T1H.len() * T24.len() * NW;
    assert_eq!(per_set, 19_200);
    // номинал протокола: окна 4 × 5 (fw = 0 — пять копий по fx), наборов уровней 4·3·4·2·4 = 384
    assert_eq!(per_set / NW * 20 * 384, 9_216_000);
}

#[test]
fn window_index_maps_to_fw_fx() {
    assert_eq!(win_of(0), (0, 0));
    assert_eq!(win_of(1), (30, 240));
    assert_eq!(win_of(5), (30, 900));
    assert_eq!(win_of(6), (60, 240));
    assert_eq!(win_of(15), (120, 900));
}

#[test]
fn cell_keys_have_engine_form() {
    assert_eq!(
        cell_keys(0, 0, 0, 0, 0, 0),
        "e=0.05 e2=0 natr_min=0.1 t1h=0.3 t24=20 fw=0 fx=0 ft=1 fc=1"
    );
    assert_eq!(
        cell_keys(4, 3, 3, 4, 2, 15),
        "e=0.3 e2=0.1 natr_min=0.4 t1h=0.7 t24=100 fw=120 fx=900"
    );
}

#[test]
fn rank_counts_thresholds_reached() {
    let thr = [10, 20, 30];
    assert_eq!(rank(9, &thr), 0);
    assert_eq!(rank(10, &thr), 1);
    assert_eq!(rank(29, &thr), 2);
    assert_eq!(rank(30, &thr), 3);
}

#[test]
fn level_is_spent_by_first_trade_only() {
    let o = [
        out(0, 0, 1_000, 1.0, 1, false),
        out(0, 0, 1_000, 2.0, 1, false),
    ];
    // одна запись уровня 0 дважды: вторая — после выхода первой, но уровень израсходован
    let e = [ent(0, 0, 0, 0), ent(MIN_MS * 5, 1, 0, 0)];
    assert_eq!(accepted(&e, &o, &pc(5, 0, 99)), vec![0]);
    // первая запись без сделки (нет исхода) уровень не расходует
    let o2 = [no_trade(), out(0, MIN_MS * 5, MIN_MS * 6, 2.0, 1, false)];
    assert_eq!(accepted(&e, &o2, &pc(5, 0, 99)), vec![1]);
}

#[test]
fn busy_coin_and_position_cap_reject() {
    let long = out(0, 0, MIN_MS * 10, 1.0, 1, false);
    let o = [
        long,
        out(0, MIN_MS, MIN_MS * 2, 1.0, 1, false),
        out(1, MIN_MS, MIN_MS * 2, 1.0, 1, false),
    ];
    // монета 0 занята до 10-й минуты → вторая запись монеты 0 отвергнута, монета 1 — принята
    let e = [ent(0, 0, 0, 0), ent(MIN_MS, 1, 1, 0), ent(MIN_MS, 2, 2, 1)];
    assert_eq!(accepted(&e, &o, &pc(5, 0, 99)), vec![0, 2]);
    // потолок P = 1: пока открыта первая сделка, остальные отвергнуты
    assert_eq!(accepted(&e, &o, &pc(1, 0, 99)), vec![0]);
}

#[test]
fn cooldown_and_coin_pause_after_hard_stop() {
    let stop = out(0, 0, MIN_MS, -3.0, 0, true);
    let again = out(0, MIN_MS * 2, MIN_MS * 3, 1.0, 1, false);
    let o = [stop, again];
    let e = [ent(0, 0, 0, 0), ent(MIN_MS * 2, 1, 1, 0)];
    // без пауз вторая принимается; cool_min = 5 мин — отвергнута (2 мин после выхода)
    assert_eq!(accepted(&e, &o, &pc(5, 0, 99)), vec![0, 1]);
    assert_eq!(accepted(&e, &o, &pc(5, 5, 99)), vec![0]);
    // подряд m_stops = 1 жёстких стопов → пауза монеты mm_min = 60 мин
    assert_eq!(accepted(&e, &o, &pc(5, 0, 1)), vec![0]);
}

#[test]
fn segment_metrics_peak_trough_drawdown() {
    // выходы по порядку: +3, −5, +1 → кривая 3, −2, −1: пик 3, дно −2, просадка 5, Σ −1
    let o = [
        out(0, DAY_MS * 2, DAY_MS * 2 + 10, 3.0, 1, false),
        out(1, DAY_MS * 2 + 5, DAY_MS * 2 + 20, -5.0, 0, true),
        out(2, DAY_MS * 3, DAY_MS * 3 + 1, 1.0, 2, false),
        out(3, DAY_MS * 9, DAY_MS * 9 + 1, 7.0, 1, false),
    ];
    let mut sc = Scratch::new(4, 4, 2);
    sc.acc = vec![0, 1, 2, 3];
    let f = |s: u32| &o[s as usize];
    let mut res = vec![SegM::default(); 2];
    seg_metrics(&mut sc, &[(2, 3), (9, 9)], &f, &mut res);
    assert_eq!((res[0].n, res[0].nt), (3, 2));
    assert!((res[0].sum + 1.0).abs() < 1e-12);
    assert!((res[0].peak - 3.0).abs() < 1e-12);
    assert!((res[0].trough + 2.0).abs() < 1e-12);
    assert!((res[0].dd - 5.0).abs() < 1e-12);
    assert!((res[0].sq - 35.0).abs() < 1e-12, "Σ net² = 9 + 25 + 1");
    assert_eq!((res[1].n, res[1].nt), (1, 1));
    assert!((res[1].sum - 7.0).abs() < 1e-12 && res[1].dd == 0.0);
}

#[test]
fn trades_csv_header_matches_tick() {
    let o: [Outcome; 0] = [];
    let f = |s: u32| &o[s as usize];
    let t = trades_csv(&[], &[], &f);
    assert!(t.starts_with("sym,level,sig_min,entry_min,exit_min,entry_px_e8,kind,takes,gross,fees,funding,net,entry_day,sig_ms,entry_ms,exit_ms\n"));
    assert_eq!(t.lines().count(), 1, "без сделок — одна строка заголовка");
}

/// TK-792: свеча 15 мин — в списке движка; все свечи делят сутки (сетка баров целая), `validate` принимает 15, чужую (7) отвергает;
/// бары 15 мин совпадают с эталонной сборкой (общий цикл по `TF_MINUTES` — `store_tests`).
#[test]
fn tf15_is_supported_and_every_tf_divides_the_day() {
    use super::super::data::{N_MIN, TF_MINUTES};
    assert!(TF_MINUTES.contains(&15));
    assert!(TF_MINUTES
        .iter()
        .all(|&t| 1440usize.is_multiple_of(t) && N_MIN.is_multiple_of(t)));
    let mut p = Params::base();
    p.sig.lv.tf_min = 15;
    assert!(p.validate().is_ok());
    p.sig.lv.tf_min = 7;
    assert!(p.validate().is_err());
    let (_, q) = parse_variant_on("L384 tf=15 k=2 d=0.5 n_bounce=2 tau=0.2", &Params::base())
        .expect("разбор");
    assert_eq!(q.sig.lv.tf_min, 15);
}
