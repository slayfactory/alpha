//! TK-813 (развитие наклонки): линия по барам `jt`, стоп первой пачки по отмене идеи `ps`, доля второго лота на сигналах линии `jq`.

use super::*;
use crate::breakout::jline::{JLine, JPar, Ln};
use crate::breakout::params::parse_variant;
use crate::breakout::tick::{level_ctx, FillOpts, LevelCtx, TSig};

const LP: i64 = -1000;
const BAND: (i64, i64) = (-1002, -1010);

fn par3() -> JPar {
    JPar {
        k: 2,
        g: 15,
        a: 400,
        x_pm: 0,
        tol: 0,
        n: 3,
    }
}

/// Рама: фон −1030; P1 — минута 31 (бар 10), −1001; P2 — минута 121 (бар 40), −1005; остальное — из `extra`.
fn world3(extra: &[(usize, i64)]) -> Vec<i64> {
    let mut h = vec![-1030i64; 400];
    h[31] = -1001;
    h[121] = -1005;
    for &(m, v) in extra {
        h[m] = v;
    }
    h
}

/// Шаги минут `0..to`: (первое срабатывание, линия по минутам `at`); воронка `(why, died)` — в `FUNNEL` потока.
fn run3(h: &[i64], p: &JPar, to: usize, at: &[usize]) -> (Option<(usize, i64)>, Vec<Option<Ln>>) {
    let hi = |m: usize| Some(h[m]);
    let mut jl = JLine::default();
    let (mut fire, mut seen) = (None, vec![None; at.len()]);
    for t in 0..to {
        if let Some(thr) = jl.step(&hi, p, (LP, 0, t), BAND) {
            fire.get_or_insert((t, thr));
        }
        if let Some(i) = at.iter().position(|&m| m == t) {
            seen[i] = jl.act;
        }
    }
    FUNNEL.with(|f| f.set((jl.why, jl.died)));
    (fire, seen)
}

thread_local! {
    static FUNNEL: std::cell::Cell<(u8, u8)> = const { std::cell::Cell::new((0, 0)) };
}

#[test]
fn jt_bars_build_the_line_from_bar_extremes_and_a_minute_triggers_it() {
    let h = world3(&[(135, -1003)]);
    let (fire, seen) = run3(&h, &par3(), 200, &[128, 129]);
    let want = Ln {
        x1: 31,
        v1: -1001,
        x2: 121,
        v2: -1005,
    };
    // бар 40 (минуты 120…122) — пивот, подтверждён закрытием бара 42 (минута 128) → линия с минуты 129
    assert_eq!(seen, vec![None, Some(want)]);
    // линия(135) = −1001 − 4·104/90 = −1005 (усечение); минута 135 за ней → срабатывание
    assert_eq!(fire, Some((135, -1005)));
    // воронка выписки: линия принята (6), умерла пробоем (3)
    assert_eq!(FUNNEL.with(std::cell::Cell::get), (6, 3));
}

#[test]
fn jt_a_bar_above_the_line_between_the_points_rejects_it() {
    // бары 23 и 24 с равными максимумами −1001 (не пивоты) выше линии 31 → 121 → линии нет
    let h = world3(&[(70, -1001), (73, -1001), (135, -1003)]);
    let (fire, seen) = run3(&h, &par3(), 200, &[129]);
    assert_eq!((fire, seen), (None, vec![None]));
    // воронка к минуте 129: пара 31 → 121, минимумы растут, наклон не ограничен (`jx = 0`) — отвергнута барами 23, 24 за линией (дальний этап 4)
    let _ = run3(&h, &par3(), 130, &[129]);
    assert_eq!(FUNNEL.with(std::cell::Cell::get), (4, 0));
    let _ = run3(&h, &par3(), 200, &[129]);
    // воронка к минуте 199: пивот 135 (−1003, подтверждён в 144) даёт линию 31 → 135, бары 23, 24 на ней (−1001), не за ней —
    // принята (6) и жива (0); срабатывания нет — минуты после 144 ниже линии
    assert_eq!(FUNNEL.with(std::cell::Cell::get), (6, 0));
}

#[test]
fn jt_keys_validate_and_print_only_when_on() {
    let ok = |v: &str| parse_variant(v).and_then(|(_, p)| p.validate().map(|_| p));
    assert!(ok("v ew=5 e2=0.05 pl=1 jt=3").is_ok());
    assert!(ok("v ew=5 e2=0.05 jw=33 jt=5").is_ok());
    for bad in [
        "v ew=5 e2=0.05 jt=3",
        "v ew=5 e2=0.05 pl=2 jt=3",
        "v ew=5 e2=0.05 pl=1 jt=0",
        "v ew=5 e2=0.05 pl=1 jt=16",
    ] {
        assert!(ok(bad).is_err(), "{bad}");
    }
    let st = crate::breakout::fingerprint::sig_text;
    assert!(!st(&ok("v ew=5 e2=0.05 pl=1").unwrap().sig).contains("jt"));
    assert!(st(&ok("v ew=5 e2=0.05 pl=1 jt=3").unwrap().sig).contains("jt: 3"));
}

/// Шорт: вход 100 в 1000 мс, уровень 99,7; `ps` — стоп по отмене идеи (рама; 0 — выкл.).
fn short_ps(ticks: Vec<(i64, f64, bool)>, ps: i64) -> TickOut {
    let lc = LevelCtx {
        lp: -px(99.7),
        far: -px(99.7),
        rng: None,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: None,
        pre: None,
        tk_ext: None,
        ext24: 0,
        l2s_ms: None,
        s1_end: None,
        sk: Default::default(),
        ps,
        lv: [0; 8],
        lv_n: 0,
        rm_tk: 0,
        lot2: false,
        xd_ms: None,
        xbe_ms: None,
    };
    sim_fill(
        &mut stream(ticks),
        1000,
        -px(100.0),
        Side::Short,
        NATR,
        &ex_test(),
        FillOpts {
            lc: Some(lc),
            ..FillOpts::default()
        },
    )
}

#[test]
fn ps_stop_is_the_tightest_and_s_stays_the_ceiling() {
    // стоп 101 (ближе стопа s 5 % по умолчанию = 105): цена 101,05 — стоп; без ps — позиция живёт
    let t = vec![(2_000, 100.5, false), (3_000, 101.05, false)];
    let on = short_ps(t.clone(), -px(101.0));
    assert_eq!((on.kind, on.exit_ms), (ExitKind::HardStop, 3_000));
    let off = short_ps(t, 0);
    assert_ne!(off.kind, ExitKind::HardStop);
    // стоп 106 дальше s: действует s (105)
    let t = vec![(2_000, 104.0, false), (3_000, 105.1, false)];
    let far = short_ps(t.clone(), -px(106.0));
    let base = short_ps(t, 0);
    assert_eq!((far.kind, far.exit_ms), (ExitKind::HardStop, 3_000));
    assert_eq!((base.kind, base.exit_ms), (ExitKind::HardStop, 3_000));
}

fn sig(lx: i64, pa: i64) -> TSig {
    TSig {
        ms: 0,
        sym: 0,
        level: 0,
        dist: 0,
        t: (BORN + 50) as u32,
        day: 0,
        idx: 0,
        lp: -px(99.7),
        far: -px(99.7),
        ws: false,
        nxt: 0,
        lx,
        zone: 0,
        pa,
        lv: [0; 8],
        lv_n: 0,
        sw: Default::default(),
        deep: 0,
    }
}

#[test]
fn ps_is_set_only_for_the_first_lot_of_a_placed_signal() {
    let s = sym(level_world());
    let ex = |v: &str| parse_variant(v).expect("разбор").1.exit;
    let on = ex("v ew=5 e2=0.05 pl=2 ps=0.3");
    // опора 101 (рама −101) − 0,3 % от 99,7 = −101,2991
    assert_eq!(
        level_ctx(&s, Side::Short, &sig(-px(100.5), -px(101.0)), &on).ps,
        -px(101.2991)
    );
    // сигнал зоны (lx = 0), нет опоры, ключ выкл. — стопа по отмене идеи нет
    assert_eq!(level_ctx(&s, Side::Short, &sig(0, -px(101.0)), &on).ps, 0);
    assert_eq!(level_ctx(&s, Side::Short, &sig(-px(100.5), 0), &on).ps, 0);
    let off = ex("v ew=5 e2=0.05 pl=2");
    assert_eq!(
        level_ctx(&s, Side::Short, &sig(-px(100.5), -px(101.0)), &off).ps,
        0
    );
}

#[test]
fn ps_and_jq_keys_validate_split_lots_and_print_only_when_on() {
    let ok = |v: &str| parse_variant(v).and_then(|(_, p)| p.validate().map(|_| p));
    assert!(ok("v ew=5 e2=0.05 pl=2 ps=0.3").is_ok());
    assert!(ok("v ew=5 e2=0.05 pl=1 w2=67 jq=50").is_ok());
    for bad in [
        "v ew=5 e2=0.05 ps=0.3",
        "v ew=5 e2=0.05 pl=2 ps=11",
        "v ew=5 e2=0.05 pl=2 jq=50",
        "v ew=5 e2=0.05 pl=1 jq=100",
    ] {
        assert!(ok(bad).is_err(), "{bad}");
    }
    let p = ok("v ew=5 e2=0.05 pl=1 w2=67 jq=50").unwrap();
    assert_eq!(p.exit.lots_sig(1500, true), (750, 750), "сигнал линии — jq");
    assert_eq!(
        p.exit.lots_sig(1500, false),
        (495, 1005),
        "сигнал зоны — w2"
    );
    let q = ok("v ew=5 e2=0.05 pl=1 w2=67").unwrap();
    assert_eq!(
        q.exit.lots_sig(1500, true),
        q.exit.lots(1500),
        "jq выкл. — w2"
    );
    let xt = crate::breakout::fingerprint::exit_text;
    assert!(!xt(&q.exit).contains("ps_pm") && !xt(&q.exit).contains("jq_pct"));
    assert!(xt(&p.exit).contains("jq_pct: 50"));
    assert!(xt(&ok("v ew=5 e2=0.05 pl=2 ps=0.3").unwrap().exit).contains("ps_pm: 300"));
}
