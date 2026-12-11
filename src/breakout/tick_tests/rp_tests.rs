//! Тесты TK-787 (`rp`, владелец 30.11 «пробитие же было. значит работает возврат к уровню»): сделка за уровнем между сигналом и заполнением входа — касание;
//! `rt`, `tt`, `tb` дальше как после касания. `rp = 0` — прежний счёт; сделки позже заполнения и до сигнала в касание внутри задержки не входят.

use super::*;
use crate::breakout::fingerprint::exit_text;
use crate::breakout::params::ExitCfg;
use crate::breakout::tick::{sim_fill_mem, simulate_tick, LevelCtx, TSig, Units};

/// Сутки ленты и минута сигнала.
const D: usize = 3;
const M: usize = 100;

/// Выход возврата: `rf = 0,2 %`, `rs = 2` с; задержка входа 0 (вход — первая сделка стороны после сигнала).
fn rt_exit(rp: bool) -> ExitCfg {
    let mut ex = ex_test();
    ex.rt_f_pm = 200;
    ex.rt_s = 2;
    ex.lat_ms = 0;
    ex.rt_p = rp;
    ex
}

fn abs(ms: u32) -> i64 {
    D as i64 * DAY_MS + (M as i64) * MIN_MS + i64::from(ms)
}

fn src_of(ticks: Vec<Tick>) -> MemSrc {
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), D), Arc::new(ticks));
    MemSrc(m)
}

/// Сигнал на ленте: сигнальная сделка — индекс `idx`, уровень `lp` (длинная рама, сторона `s`).
fn sig_at(idx: u32, s: i64, lp: f64) -> TSig {
    TSig {
        ms: abs(0),
        sym: 0,
        level: 0,
        dist: 0,
        t: M as u32,
        day: D as u16,
        idx,
        lp: s * px(lp),
        far: s * px(lp - 0.4),
        ws: false,
        nxt: 0,
        lx: 0,
        zone: 0,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw: Default::default(),
        deep: 0,
    }
}

fn run(src: &MemSrc, side: Side, sig: &TSig, ex: &ExitCfg) -> TickOut {
    let s = Sym::from_cols("TEST", level_world(), Vec::new());
    simulate_tick(src, &s, side, sig, NATR, ex).expect("вход")
}

/// Лонг, уровень 100,3. Сигнал 99,0; прокол 100,5 (не вход: продавец) на +10 с; вход 99,9 на +20 с; после входа цена ниже порога возврата 99,0994.
fn long_tape(pierce_at: u32, pierce_px: f64) -> Vec<Tick> {
    let mut v = vec![
        tk(M, 0, 99.0, false),
        tk(M, 20_000, 99.9, false),
        tk(M, 30_000, 99.95, false),
        tk(M, 33_000, 99.95, false),
    ];
    v.insert(1, tk(M, pierce_at, pierce_px, true));
    v.sort_by_key(|t| t.off());
    v
}

#[test]
fn rp_pierce_inside_the_latency_arms_the_return_exit() {
    let sig = sig_at(0, 1, 100.3);
    let src = src_of(long_tape(10_000, 100.5));
    // rp = 0: после входа цена до уровня не доходит — касания нет, возврата нет
    let off = run(&src, Side::Long, &sig, &rt_exit(false));
    assert_eq!(off.kind, ExitKind::Forced);
    // rp = 1: сделка 100,5 до заполнения — касание; на первой сделке после входа ниже порога идёт отсчёт `rs`, выход через 2 с
    let on = run(&src, Side::Long, &sig, &rt_exit(true));
    assert_eq!((on.kind, on.exit_ms), (ExitKind::Return, abs(33_000)));
    assert_eq!(on.entry_ms, abs(20_000));
}

#[test]
fn rp_off_is_the_old_run_even_with_a_pierce_inside_the_latency() {
    // ключ выключен: результат тот же, что у прогона без прокола внутри задержки (прокол после входа не нужен — его нет)
    let sig = sig_at(0, 1, 100.3);
    let with = run(
        &src_of(long_tape(10_000, 100.5)),
        Side::Long,
        &sig,
        &rt_exit(false),
    );
    let without = run(
        &src_of(long_tape(10_000, 99.5)),
        Side::Long,
        &sig,
        &rt_exit(false),
    );
    assert_eq!(
        (with.kind, with.exit_ms, with.legs.len()),
        (without.kind, without.exit_ms, without.legs.len())
    );
}

#[test]
fn rp_counts_only_trades_between_the_signal_and_the_fill() {
    let sig = sig_at(0, 1, 100.3);
    // прокол после заполнения (+25 с > +20 с): не касание внутри задержки — результат rp = 1 равен rp = 0
    let late = src_of(long_tape(25_000, 100.5));
    let (a, b) = (
        run(&late, Side::Long, &sig, &rt_exit(false)),
        run(&late, Side::Long, &sig, &rt_exit(true)),
    );
    assert_eq!(
        (a.kind, a.exit_ms, a.legs.len()),
        (b.kind, b.exit_ms, b.legs.len()),
        "сделки позже заполнения не читаются"
    );
    // прокол до сигнала (сигнальная сделка — индекс 1, прокол — индекс 0): не касание
    let mut v = vec![
        tk(M, 0, 100.6, true),
        tk(M, 5_000, 99.0, false),
        tk(M, 20_000, 99.9, false),
        tk(M, 30_000, 99.95, false),
        tk(M, 33_000, 99.95, false),
    ];
    v.sort_by_key(|t| t.off());
    let mut before = sig_at(1, 1, 100.3);
    before.ms = abs(5_000);
    let src = src_of(v);
    let out = run(&src, Side::Long, &before, &rt_exit(true));
    assert_eq!(out.kind, ExitKind::Forced, "прокол до сигнала не считается");
}

#[test]
fn rp_short_mirrors_the_long() {
    // шорт, уровень 99,7 (рама −99,7): сигнал 100,0; прокол вниз 99,6 на +10 с; вход (продавец-агрессор) 100,1 на +20 с; затем 100,05 — выше порога возврата (рама)
    let sig = sig_at(0, -1, 99.7);
    let mut v = vec![
        tk(M, 0, 100.0, true),
        tk(M, 10_000, 99.6, false),
        tk(M, 20_000, 100.1, true),
        tk(M, 30_000, 100.05, true),
        tk(M, 33_000, 100.05, true),
    ];
    v.sort_by_key(|t| t.off());
    let src = src_of(v);
    let off = run(&src, Side::Short, &sig, &rt_exit(false));
    assert_eq!(off.kind, ExitKind::Forced);
    let on = run(&src, Side::Short, &sig, &rt_exit(true));
    assert_eq!((on.kind, on.exit_ms), (ExitKind::Return, abs(33_000)));
}

#[test]
fn rp_time_exit_counts_from_the_pierce_and_a_deep_pierce_cancels_it() {
    // `tt = 1` мин: выход по времени через минуту после касания; `tb = 0,3 %` — сделка не ниже `уровень + 0,3 %` (100,6) отменяет его
    let mut ex = rt_exit(true);
    ex.rt_f_pm = 0;
    ex.rt_s = 0;
    ex.tx_min = 1;
    ex.tx_x_pm = 300;
    let tape = |pierce: f64| {
        let mut v = vec![
            tk(M, 0, 99.0, false),
            tk(M, 10_000, pierce, true),
            tk(M, 20_000, 99.9, false),
            tk(M, 30_000, 99.95, false),
            tk(M, 75_000, 99.95, false),
        ];
        v.sort_by_key(|t| t.off());
        src_of(v)
    };
    let sig = sig_at(0, 1, 100.3);
    let out = run(&tape(100.5), Side::Long, &sig, &ex);
    assert_eq!(
        (out.kind, out.exit_ms),
        (ExitKind::TimeExit, abs(75_000)),
        "касание +10 с, выход на первой сделке не раньше +70 с"
    );
    let out = run(&tape(100.7), Side::Long, &sig, &ex);
    assert_eq!(
        out.kind,
        ExitKind::Forced,
        "глубокий прокол — «пробой», выхода по времени нет"
    );
}

#[test]
fn rp_fill_path_reads_the_tape_up_to_the_fill_only() {
    // вход по ленте (`ew > 0`): `sim_fill_mem` читает ленту от сигнала до `entry_ms` включительно
    let sig = sig_at(0, 1, 100.3);
    let src = src_of(long_tape(10_000, 100.5));
    let lc = |rp: bool| LevelCtx {
        lp: px(100.3),
        far: px(99.9),
        rng: None,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: rp.then_some((D, sig.idx as usize + 1)),
        pre: None,
        tk_ext: None,
        ext24: 0,
        l2s_ms: None,
        s1_end: None,
        sk: Default::default(),
        ps: 0,
        lv: [0; 8],
        lv_n: 0,
        rm_tk: 0,
        lot2: false,
        xd_ms: None,
        xbe_ms: None,
    };
    let go = |rp: bool, entry: u32| {
        sim_fill_mem(
            &src,
            "TEST",
            abs(entry),
            px(99.9),
            Side::Long,
            Units::from(NATR),
            &rt_exit(rp),
            lc(rp),
            NOTIONAL_U,
            0,
            None,
        )
    };
    assert_eq!(go(false, 20_000).kind, ExitKind::Forced);
    let on = go(true, 20_000);
    assert_eq!((on.kind, on.exit_ms), (ExitKind::Return, abs(33_000)));
    // заполнение до прокола (+5 с < +10 с): прокол позже заполнения — не внутри задержки, результат как при rp = 0
    let early = go(true, 5_000);
    let base = go(false, 5_000);
    assert_eq!(
        (early.kind, early.exit_ms, early.legs.len()),
        (base.kind, base.exit_ms, base.legs.len())
    );
}

#[test]
fn rp_key_parses_and_is_on_by_default_since_tk800() {
    use crate::breakout::params::parse_variant;
    // TK-800 (B2): лот, вошедший на касании или после, взводит `rt` — `rp = 1` по умолчанию; в описании — только `rp = 0`
    let (_, p) = parse_variant("x rf=0.2 rs=2").expect("разбор");
    assert!(p.exit.rt_p);
    assert!(!exit_text(&p.exit).contains("rt_p"));
    let (_, p) = parse_variant("x rf=0.2 rs=2 rp=0").expect("разбор");
    assert!(!p.exit.rt_p);
    assert!(exit_text(&p.exit).contains("rt_p: false"));
}
