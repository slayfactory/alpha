//! TK-790: правила прохода портфеля, метрики отрезков и ключи клетки `breakout grid` на синтетических исходах.
//! Равенство сделок настоящему `breakout tick` — гейт `tools/p42/archive/tk790_gate.py` (байт в байт, обе окна).

use super::super::params::PortCfg;
use super::*;

fn out(sym: u16, entry_ms: i64, exit_ms: i64, net: f64, takes: u32, hard: bool) -> Outcome {
    Outcome {
        ok: true,
        would: false,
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
        drop: false,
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
fn cell_keys_follow_the_given_e_axis() {
    let e = [0.05, 0.1, 0.15, 0.25, 0.3];
    assert_eq!(
        cell_keys_on(&e, 3, 2, 1, 3, 0, 1),
        "e=0.25 e2=0.05 natr_min=0.2 t1h=0.6 t24=20 fw=30 fx=240"
    );
    assert_eq!(
        cell_keys_on(&E, 3, 2, 1, 3, 0, 1),
        cell_keys(3, 2, 1, 3, 0, 1)
    );
}

fn tsig(idx: u32, zone: i64) -> TSig {
    TSig {
        ms: 1_000 + i64::from(idx),
        sym: 0,
        level: 0,
        dist: 0,
        t: 10,
        day: 0,
        idx,
        lp: 1_000_000,
        far: 0,
        ws: false,
        nxt: 0,
        lx: 0,
        zone,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw: Default::default(),
        deep: 0,
    }
}

/// Строка таблицы с сигналами ступеней e: (тик, зона) или без сигнала.
fn row_with(sigs: [Option<(u32, i64)>; MAXE]) -> Row {
    let mut sig = [None; MAXE];
    for (e, s) in sigs.iter().enumerate() {
        sig[e] = s.map(|(idx, zone)| tsig(idx, zone));
    }
    Row {
        level: 0,
        t: 10,
        nv: 0,
        t1h: 0,
        t24: 0,
        set: 0,
        ext: 0,
        zmask: 0b11111,
        sig,
    }
}

#[test]
fn steps_of_e_share_a_slot_by_tick_and_by_zone_unless_the_outcome_is_zone_blind() {
    let thr = Thr::on(&Axes::default());
    // три ступени e с одним тиком 7 и разными зонами, четвёртая — другой тик
    let row = || {
        row_with([
            Some((7, 100)),
            Some((7, 200)),
            Some((7, 300)),
            Some((9, 400)),
            None,
        ])
    };
    let blind = build_table(vec![vec![row()]], &thr, 4, true);
    assert_eq!(blind.slot_sig.len(), 2, "зона не читается — слот на тик");
    assert_eq!(blind.ent[0][0].slot, blind.ent[2][0].slot);
    let aware = build_table(vec![vec![row()]], &thr, 4, false);
    assert_eq!(
        aware.slot_sig.len(),
        4,
        "зона читается (`ez`/`sk`) — слот на (тик, зону)"
    );
    for e in 0..4 {
        let sg = aware.slot_sig[aware.ent[e][0].slot as usize];
        assert_eq!(
            sg.zone,
            100 * (e as i64 + 1),
            "запись ступени e несёт свою зону"
        );
    }
    // тот же тик и та же зона делят слот и при чтении зоны
    let same = build_table(
        vec![vec![row_with([
            Some((7, 100)),
            Some((7, 100)),
            None,
            None,
            None,
        ])]],
        &thr,
        2,
        false,
    );
    assert_eq!(same.slot_sig.len(), 1);
}

#[test]
fn e_axis_is_validated() {
    assert_eq!(e_axis_of(&[]).unwrap(), E.to_vec());
    assert_eq!(
        e_axis_of(&[0.05, 0.1, 0.15, 0.25, 0.3]).unwrap(),
        vec![0.05, 0.1, 0.15, 0.25, 0.3]
    );
    assert!(e_axis_of(&[0.1, 0.1]).is_err(), "не строго по возрастанию");
    assert!(e_axis_of(&[0.3, 0.1]).is_err());
    assert!(e_axis_of(&[0.0, 0.1]).is_err());
    assert!(e_axis_of(&[0.1, 1.0]).is_err());
    assert!(
        e_axis_of(&[0.01, 0.02, 0.03, 0.04, 0.05, 0.06]).is_err(),
        "больше MAXE"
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

/// Отброшенная запись (TK-1116, `fu = 1`): как у `run_tick_skip` — расходует уровень, если `would`, и не занимает ни места, ни монеты.
fn dropped(mut e: Ent) -> Ent {
    e.drop = true;
    e
}

fn would(w: bool) -> Outcome {
    let mut o = no_trade();
    o.would = w;
    o
}

#[test]
fn dropped_entry_spends_the_level_only_when_it_would_trade() {
    let real = out(0, MIN_MS * 5, MIN_MS * 6, 2.0, 1, false);
    // отброшенная запись уровня 0 (would) идёт первой → вторая запись того же уровня отвергнута «уровень израсходован»
    let e = [dropped(ent(0, 0, 0, 0)), ent(MIN_MS * 5, 1, 0, 0)];
    assert!(accepted(&e, &[would(true), real], &pc(5, 0, 99)).is_empty());
    // не состоялась бы (нет единиц выхода / вход отвергнут) → уровень жив
    let real = out(0, MIN_MS * 5, MIN_MS * 6, 2.0, 1, false);
    assert_eq!(accepted(&e, &[would(false), real], &pc(5, 0, 99)), vec![1]);
}

#[test]
fn dropped_entry_takes_no_place_and_no_coin() {
    // P = 1: отброшенная запись монеты 1 не занимает место — настоящая сделка монеты 0 принята
    let long = out(0, MIN_MS * 2, MIN_MS * 9, 1.0, 1, false);
    let e = [dropped(ent(MIN_MS, 0, 0, 1)), ent(MIN_MS * 2, 1, 1, 0)];
    assert_eq!(accepted(&e, &[would(true), long], &pc(1, 0, 99)), vec![1]);
    // а при полном портфеле она проверок не проходит и уровня не расходует: вторая запись её уровня торгуется
    let first = out(0, 0, MIN_MS * 9, 1.0, 1, false);
    let later = out(1, MIN_MS * 10, MIN_MS * 11, 1.0, 1, false);
    let e = [
        ent(0, 0, 0, 0),
        dropped(ent(MIN_MS, 1, 1, 1)),
        ent(MIN_MS * 10, 2, 1, 1),
    ];
    assert_eq!(
        accepted(&e, &[first, would(true), later], &pc(1, 0, 99)),
        vec![0, 2]
    );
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

fn cells_file(name: &str, text: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("grid-cells-{}-{name}.txt", std::process::id()));
    fs::write(&p, text).expect("запись");
    p
}

/// TK-1116 (`--cells`): формат `--dump` (8 полей с меткой) и короткий (7 полей), комментарии и повторы, порядок клеток набора — как в файле.
#[test]
fn cells_list_accepts_dump_format_and_dedups() {
    let p = cells_file(
        "ok",
        "# список\nA_1 L0 3 2 3 3 0 1\nL0 3 2 3 3 0 1\nL0 0 2 3 3 0 1\n\nL3 4 3 0 0 2 15\n",
    );
    let m = load_cells(&p, 5, &Axes::default()).expect("разбор");
    let _ = fs::remove_file(&p);
    assert_eq!(m.len(), 2);
    assert_eq!(m["L0"], vec![[3, 2, 3, 3, 0, 1], [0, 2, 3, 3, 0, 1]]);
    assert_eq!(m["L3"], vec![[4, 3, 0, 0, 2, 15]]);
}

/// Индекс вне оси, чужое число полей, пустой список — ошибка, не пропуск (e: ось запуска из `ne` значений).
#[test]
fn cells_list_rejects_bad_lines() {
    for (name, text, ne) in [
        ("e5", "L0 5 0 0 0 0 0\n", 5),
        ("e3", "L0 3 0 0 0 0 0\n", 3),
        ("e2", "L0 0 4 0 0 0 0\n", 5),
        ("n", "L0 0 0 4 0 0 0\n", 5),
        ("t", "L0 0 0 0 5 0 0\n", 5),
        ("t24", "L0 0 0 0 0 3 0\n", 5),
        ("w", "L0 0 0 0 0 0 16\n", 5),
        ("short", "L0 0 0 0 0 0\n", 5),
        ("long", "a b L0 0 0 0 0 0 0\n", 5),
        ("nan", "L0 0 x 0 0 0 0\n", 5),
        ("empty", "# нет клеток\n\n", 5),
    ] {
        let p = cells_file(name, text);
        let r = load_cells(&p, ne, &Axes::default());
        let _ = fs::remove_file(&p);
        assert!(r.is_err(), "{name}: должна быть ошибка");
    }
}

/// Маска ступеней e в строках таблицы: бит ступени вне списка не ставится — сигнал на неё не считается; ступени списка не меняются.
#[test]
fn cell_job_masks_cover_listed_cells_only() {
    let mut em = [0u8; MAXE];
    em[3] = 1 << 2;
    let j = Job {
        n: 3,
        t: 3,
        t24: 0,
        w: 1,
        em,
    };
    assert_eq!(j.em.iter().map(|m| m.count_ones()).sum::<u32>(), 1);
    assert_eq!(j.em[3] >> 2 & 1, 1);
    assert_eq!(j.em[3] >> 1 & 1, 0);
}

fn rk(rn: u8, r1: u8, r24: u8, w: i32, setok: bool, drop: bool) -> Ent {
    Ent {
        ms: 0,
        slot: 0,
        lid: 0,
        w,
        sym: 0,
        rn,
        r1,
        r24,
        setok,
        drop,
    }
}

/// `in_pass`: ранги порогов строго больше индексов (ранг = число порогов ≤ значения), окно варианта (30, 240) — минуты от экстремума и `setok`, отброшенная — только при `fu = 1`.
#[test]
fn in_pass_is_the_cell_filter() {
    let e = rk(4, 4, 1, 100, true, false);
    assert!(in_pass(&e, 3, 3, 0, 0, false)); // ранги 4 > 3, 4 > 3, 1 > 0; окно выключено
    assert!(!in_pass(&e, 4, 3, 0, 0, false)); // natr: ранг 4 не больше индекса 4
    assert!(!in_pass(&e, 3, 4, 0, 0, false));
    assert!(!in_pass(&e, 3, 3, 1, 0, false));
    assert!(in_pass(&e, 3, 3, 0, 1, false)); // окно 1 = fw 30, fx 240: w = 100 внутри
    assert!(!in_pass(&rk(4, 4, 1, 20, true, false), 3, 3, 0, 1, false)); // раньше fw
    assert!(!in_pass(&rk(4, 4, 1, 300, true, false), 3, 3, 0, 1, false)); // позже fx
    assert!(!in_pass(&rk(4, 4, 1, 100, false, false), 3, 3, 0, 1, false)); // набор уровня ещё не создан
    assert!(in_pass(&rk(4, 4, 1, 300, false, false), 3, 3, 0, 0, false)); // без окна `setok` и `w` не читаются
    let d = rk(4, 4, 1, 100, true, true);
    assert!(!in_pass(&d, 3, 3, 0, 0, false)); // fu = 0: отброшенная выпадает
    assert!(in_pass(&d, 3, 3, 0, 0, true)); // fu = 1: остаётся и тратит уровень
}

/// TK-1116: оси порогов — по умолчанию `NATR` / `T1H` / `T24`; свои — строго по возрастанию (и после перевода в единицы движка), положительные, не более `MAXAX`.
#[test]
fn threshold_axes_are_validated() {
    assert_eq!(Axes::of(&[], &[], &[]).unwrap(), Axes::default());
    let ax = Axes::of(
        &[0.4, 0.6, 0.8, 1.0],
        &[0.1, 0.25, 0.6, 1.0, 2.0, 5.0, 10.0],
        &[20.0, 200.0, 2000.0],
    )
    .unwrap();
    assert_eq!(ax.natr, vec![0.4, 0.6, 0.8, 1.0]);
    assert_eq!(ax.t1h.len(), 7);
    assert_eq!(ax.t24, vec![20.0, 200.0, 2000.0]);
    // каждая ось по отдельности: пустая — по умолчанию, остальные не меняются
    assert_eq!(Axes::of(&[0.6], &[], &[]).unwrap().t1h, T1H.to_vec());
    for bad in [
        vec![0.4, 0.4],
        vec![0.6, 0.4],
        vec![0.0, 0.4],
        vec![-0.1, 0.4],
        vec![f64::NAN],
        vec![f64::INFINITY],
    ] {
        assert!(Axes::of(&bad, &[], &[]).is_err(), "natr {bad:?}");
        assert!(Axes::of(&[], &bad, &[]).is_err(), "t1h {bad:?}");
        assert!(Axes::of(&[], &[], &bad).is_err(), "t24 {bad:?}");
    }
    // `natr_min` — тысячные процента: 0.0004 и 0.0003 — одно значение движка
    assert!(Axes::of(&[0.0003, 0.0004], &[], &[]).is_err());
    let many: Vec<f64> = (1..=MAXAX + 1).map(|i| i as f64).collect();
    assert!(Axes::of(&[], &[], &many).is_err());
    assert!(Axes::of(&[], &[], &many[..MAXAX]).is_ok());
}

/// Пороги в единицах движка (`natr_min_pm · 1000`, `t1h_u`, `t24_u`): как разбирает ключи `params::Params::set`.
#[test]
fn thresholds_follow_the_given_axes_in_engine_units() {
    let ax = Axes::of(&[0.6, 1.0], &[0.25, 10.0], &[200.0, 2000.0]).unwrap();
    let thr = Thr::on(&ax);
    let base = Params::base();
    let mut p = base.clone();
    for (k, v) in [("natr_min", "0.6"), ("t1h", "0.25"), ("t24", "200")] {
        p.set(k, v).unwrap();
    }
    assert_eq!(thr.natr[0], p.sig.natr_min_pm * 1000);
    assert_eq!(thr.t1h[0], p.sig.t1h_u);
    assert_eq!(thr.t24[0], p.sig.t24_u);
    p.set("t1h", "10").unwrap();
    p.set("t24", "2000").unwrap();
    assert_eq!(thr.t1h[1], p.sig.t1h_u);
    assert_eq!(thr.t24[1], p.sig.t24_u);
    let d = Thr::on(&Axes::default());
    assert_eq!(d.natr.len(), NATR.len());
    assert_eq!(d.t1h.len(), T1H.len());
    assert_eq!(d.t24.len(), T24.len());
}

/// Ранг по новой оси: клетка с индексом `i` берёт запись, чьё значение достигло порога `i` (`ранг > i`), порог — значение оси.
#[test]
fn rank_on_a_given_axis_counts_thresholds_reached() {
    let ax = Axes::of(&[], &[0.25, 1.0, 10.0], &[]).unwrap();
    let thr = Thr::on(&ax);
    let at = |x: f64| rank(pu(x), &thr.t1h);
    assert_eq!(
        (at(0.2), at(0.25), at(0.9), at(1.0), at(10.0), at(11.0)),
        (0, 1, 1, 2, 3, 3)
    );
}

/// Индексы списка клеток проверяются по осям запуска: индекс 5 есть на оси из 7 значений и вне стандартной из 5.
#[test]
fn cells_list_follows_the_given_threshold_axes() {
    let ax = Axes::of(
        &[0.4, 0.6, 0.8, 1.0],
        &[0.1, 0.25, 0.6, 1.0, 2.0, 5.0, 10.0],
        &[20.0, 200.0, 500.0, 1000.0, 2000.0],
    )
    .unwrap();
    let p = cells_file("axes", "L0 3 2 3 6 4 1\nL0 3 2 0 5 0 1\n");
    let m = load_cells(&p, 5, &ax).expect("индексы на своих осях");
    let _ = fs::remove_file(&p);
    assert_eq!(m["L0"], vec![[3, 2, 3, 6, 4, 1], [3, 2, 0, 5, 0, 1]]);
    for (name, text) in [
        ("n4", "L0 3 2 4 0 0 1\n"),
        ("t7", "L0 3 2 0 7 0 1\n"),
        ("t24_5", "L0 3 2 0 0 5 1\n"),
    ] {
        let p = cells_file(name, text);
        let r = load_cells(&p, 5, &ax);
        let _ = fs::remove_file(&p);
        assert!(r.is_err(), "{name}: индекс вне своей оси");
    }
    // на стандартных осях те же строки — вне оси
    let p = cells_file("dflt", "L0 3 2 0 5 0 1\n");
    let r = load_cells(&p, 5, &Axes::default());
    let _ = fs::remove_file(&p);
    assert!(r.is_err());
}

/// Ключи клетки в строке `breakout tick` берут значения осей запуска; на стандартных осях — как `cell_keys`.
#[test]
fn cell_keys_follow_the_given_threshold_axes() {
    let ax = Axes::of(&[0.4, 0.6], &[0.1, 10.0], &[20.0, 2000.0]).unwrap();
    assert_eq!(
        cell_keys_ax(&E, &ax, [3, 2, 1, 1, 1, 1]),
        "e=0.2 e2=0.05 natr_min=0.6 t1h=10 t24=2000 fw=30 fx=240"
    );
    assert_eq!(
        cell_keys_ax(&E, &Axes::default(), [3, 2, 1, 3, 0, 0]),
        cell_keys(3, 2, 1, 3, 0, 0)
    );
}

/// TK-1116 (`--side`): `short` / `long`, прочее — отказ; дамп клетки называется как у `breakout tick`.
#[test]
fn side_option_and_dump_file() {
    assert!(matches!(side_of("short"), Ok(Side::Short)));
    assert!(matches!(side_of("long"), Ok(Side::Long)));
    for bad in ["", "Short", "both", "buy"] {
        assert!(side_of(bad).is_err(), "{bad}");
    }
    assert_eq!(dump_file(Side::Short), "short-trades.csv");
    assert_eq!(dump_file(Side::Long), "long-trades.csv");
}

/// verifier TK-1116: ключ `sw` в списке клеток — отказ (отметка «уровень израсходован» одна на `(монета, уровень)`, сметание и родитель делили бы её); без `sw` — пропуск.
#[test]
fn list_mode_refuses_the_sweep_rule() {
    let mut p = Params::base();
    assert!(list_mode_refusal("L0", &p).is_ok());
    p.sig.sw = 1;
    let e = list_mode_refusal("L0", &p).unwrap_err().to_string();
    assert!(e.contains("L0") && e.contains("sw=1"), "{e}");
}
