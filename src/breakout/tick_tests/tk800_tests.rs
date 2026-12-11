//! Тесты TK-800 (владелец 30.11 «сначала отход от правил»): `xs` — рыночный выход исполняет только сделка стороны выхода (шорт — покупатель-агрессор,
//! лонг — продавец); `ez` — вход дальше верхнего края зоны не берётся; `rp` по умолчанию 1 (B2); `rd` (D1) — порог `rt` = уровень после тейка любого лота позиции.

use super::*;
use crate::breakout::fingerprint::exit_text;
use crate::breakout::params::{parse_variant, ExitCfg, Params};
use crate::breakout::tick::{
    ek_decision, entry_decision, sim_fill_mem, xb_decision, zone_top, EntryDec, EntryRej, LevelCtx,
    TSig, Units,
};

fn xs_exit(xs: bool, lat: i64) -> ExitCfg {
    let mut ex = ex_test();
    ex.x_side = xs;
    ex.lat_exit_ms = lat;
    ex
}

/// Шорт: вход 100 в 1000 мс, стоп 5 % = 105. Стоп срабатывает сделкой продавца 105,5 (2000 мс); дальше продавец 105,6 (2004) и покупатель 105,8 (2006).
fn short_stop(ex: &ExitCfg) -> TickOut {
    let t = vec![
        (1500, 100.2, false),
        (2000, 105.5, true),
        (2004, 105.6, true),
        (2006, 105.8, false),
        (3000, 106.0, true),
    ];
    sim_fill(
        &mut stream(t),
        1000,
        -px(100.0),
        Side::Short,
        NATR,
        ex,
        FillOpts::default(),
    )
}

#[test]
fn xs_short_exit_fills_on_the_first_buyer_trade_after_the_order_arrives() {
    let on = short_stop(&xs_exit(true, 4));
    assert_eq!(on.kind, ExitKind::HardStop);
    assert_eq!(
        (on.exit_ms, on.legs.last().map(|l| l.px)),
        (2006, Some(px(105.8))),
        "покупка — по сделке покупателя-агрессора (аск)"
    );
    let off = short_stop(&xs_exit(false, 4));
    assert_eq!(
        (off.exit_ms, off.legs.last().map(|l| l.px)),
        (2004, Some(px(105.6))),
        "xs = 0: первая сделка любой стороны не раньше прихода заявки (до TK-800)"
    );
}

#[test]
fn xs_without_latency_waits_for_the_exit_side_too() {
    // задержка 0: сработавший на сделке продавца выход исполняет первая сделка покупателя; сделка покупателя-триггер исполняет сразу
    let on = short_stop(&xs_exit(true, 0));
    assert_eq!(
        (on.exit_ms, on.legs.last().map(|l| l.px)),
        (2006, Some(px(105.8)))
    );
    let off = short_stop(&xs_exit(false, 0));
    assert_eq!(
        (off.exit_ms, off.legs.last().map(|l| l.px)),
        (2000, Some(px(105.5)))
    );
}

#[test]
fn xs_long_exit_is_a_sell_filled_by_a_seller_trade() {
    // лонг: вход 100, стоп 95; триггер — покупатель 94,5, исполнение — первая сделка продавца
    let t = vec![(2000, 94.5, false), (2004, 94.4, false), (2007, 94.2, true)];
    let on = sim_fill(
        &mut stream(t.clone()),
        1000,
        px(100.0),
        Side::Long,
        NATR,
        &xs_exit(true, 4),
        FillOpts::default(),
    );
    assert_eq!(
        (on.exit_ms, on.legs.last().map(|l| l.px)),
        (2007, Some(px(94.2)))
    );
    let off = sim_fill(
        &mut stream(t),
        1000,
        px(100.0),
        Side::Long,
        NATR,
        &xs_exit(false, 4),
        FillOpts::default(),
    );
    assert_eq!(off.exit_ms, 2004);
}

#[test]
fn xs_takes_still_fill_while_the_exit_waits() {
    // тейки-лимитки не зависят от стороны; ожидание стороны выхода не теряет тейки и не трогает их цену
    let t = vec![(2000, 99.4, true), (2010, 99.0, true)];
    let a = sim_fill(
        &mut stream(t.clone()),
        1000,
        -px(100.0),
        Side::Short,
        NATR,
        &xs_exit(true, 4),
        FillOpts::default(),
    );
    let b = sim_fill(
        &mut stream(t),
        1000,
        -px(100.0),
        Side::Short,
        NATR,
        &xs_exit(false, 4),
        FillOpts::default(),
    );
    assert_eq!(a.takes, b.takes);
    assert_eq!(
        a.legs.first().map(|l| (l.ms, l.px)),
        b.legs.first().map(|l| (l.ms, l.px))
    );
}

fn zsig(lx: i64, zone: i64) -> TSig {
    TSig {
        ms: 0,
        sym: 0,
        level: 0,
        dist: 0,
        t: 0,
        day: 0,
        idx: 0,
        lp: -px(100.0),
        far: -px(100.0),
        ws: false,
        nxt: 0,
        lx,
        zone,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw: Default::default(),
        deep: 0,
    }
}

/// Лента шорта (сутки 3, минута 0): сделка продавца-агрессора 100,61 в 0 мс (устаревший заменитель), продавец 100,25 в 6 мс, покупатель 100,2 в 8 мс.
fn ez_src(late_px: f64) -> MemSrc {
    let mut m = HashMap::new();
    let v = vec![
        tk(0, 0, 100.61, true),
        tk(0, 6, late_px, true),
        tk(0, 8, 100.2, false),
    ];
    m.insert(("TEST".to_string(), 3usize), Arc::new(v));
    MemSrc(m)
}

#[test]
fn ez_entry_above_the_zone_top_is_rejected_or_refilled_in_the_zone() {
    let sym = Sym::from_cols("TEST", level_world(), Vec::new());
    let t = 3 * DAY_MS + 4; // приход заявки
    let mut ex = ex_test();
    ex.ent_w_ms = 5;
    let sig = zsig(0, E_E8); // уровень 100, зона 0,3 % — верх 100,3
    let fill = |p: f64| EntryDec::Fill { ms: t, p0: -px(p) };
    let src = ez_src(100.25);
    let go =
        |ex: &ExitCfg, sig: &TSig, d: EntryDec| zone_top(&src, &sym, Side::Short, sig, ex, t, d);
    for ez in [1, 2] {
        ex.ez = ez;
        assert_eq!(go(&ex, &sig, fill(100.29)), fill(100.29));
        assert_eq!(go(&ex, &sig, fill(100.3)), fill(100.3), "на краю — в зоне");
        assert_eq!(
            go(&ex, &sig, fill(99.9)),
            fill(99.9),
            "ниже уровня — дело `ex`"
        );
    }
    ex.ez = 1;
    assert_eq!(
        go(&ex, &sig, fill(100.61)),
        EntryDec::Reject(EntryRej::Zone)
    );
    // ez = 2: первая сделка продавца не раньше прихода заявки (6 мс ≤ 4 + 5) — в зоне: вход по ней
    ex.ez = 2;
    assert_eq!(
        go(&ex, &sig, fill(100.61)),
        EntryDec::Fill {
            ms: 3 * DAY_MS + 6,
            p0: -px(100.25)
        }
    );
    // она тоже выше зоны — отказ
    let hi = ez_src(100.4);
    assert_eq!(
        zone_top(&hi, &sym, Side::Short, &sig, &ex, t, fill(100.61)),
        EntryDec::Reject(EntryRej::Zone)
    );
    // критик FIX-1: окно вперёд без потолка `ew` — сделка продавца через 2 мс при `ew = 1` всё равно заменитель
    ex.ent_w_ms = 1;
    assert_eq!(
        go(&ex, &sig, fill(100.61)),
        EntryDec::Fill {
            ms: 3 * DAY_MS + 6,
            p0: -px(100.25)
        }
    );
    // ключ выключен, сигнал линии, ширина зоны неизвестна, не вход — без проверки
    ex.ez = 0;
    assert_eq!(go(&ex, &sig, fill(100.61)), fill(100.61));
    ex.ez = 2;
    assert_eq!(go(&ex, &zsig(-px(100.5), E_E8), fill(100.61)), fill(100.61));
    assert_eq!(go(&ex, &zsig(0, 0), fill(100.61)), fill(100.61));
    let r = EntryDec::Reject(EntryRej::Stale);
    assert_eq!(go(&ex, &sig, r), r);
}

/// Проверяющий FIX: `ek`/`xb` верх зоны не проверяют — опора выше зоны (100,61) при `ez = 2` даёт то же решение, что при `ez = 0`;
/// простой вход при `ez = 2` перезаполняется в зоне.
#[test]
fn ez_does_not_touch_ek_and_xb_anchor() {
    let sym = Sym::from_cols("TEST", level_world(), Vec::new());
    let src = ez_src(100.25);
    let mut sig = zsig(0, E_E8);
    sig.ms = 3 * DAY_MS;
    sig.day = 3;
    let mut ex = ex_test();
    ex.ent_w_ms = 5;
    ex.lat_ms = 4;
    let run = |ex: &ExitCfg| {
        (
            ek_decision(&src, &sym, Side::Short, &sig, ex, 10),
            xb_decision(&src, &sym, Side::Short, &sig, ex, 0, 400),
        )
    };
    ex.ez = 0;
    let off = run(&ex);
    assert_eq!(
        entry_decision(&src, &sym, Side::Short, &sig, &ex),
        EntryDec::Fill {
            ms: 3 * DAY_MS + 4,
            p0: -px(100.61)
        }
    );
    ex.ez = 2;
    assert_eq!(run(&ex), off);
    assert_eq!(
        entry_decision(&src, &sym, Side::Short, &sig, &ex),
        EntryDec::Fill {
            ms: 3 * DAY_MS + 6,
            p0: -px(100.25)
        }
    );
}

#[test]
fn tk800_defaults_and_keys() {
    let e = Params::base().exit;
    assert!(
        e.x_side && e.ez == 2 && e.rt_p && !e.rt_d1,
        "правила — по умолчанию, D1 выключен"
    );
    assert!(!exit_text(&e).contains("x_side") && !exit_text(&e).contains("rt_d1"));
    let (_, p) = parse_variant("x xs=0 ez=0 rp=0 rd=1").expect("разбор");
    assert!(!p.exit.x_side && p.exit.ez == 0 && !p.exit.rt_p && p.exit.rt_d1);
    let d = exit_text(&p.exit);
    for k in ["x_side: false", "ez: 0", "rt_p: false", "rt_d1: true"] {
        assert!(d.contains(k), "{k} в описании");
    }
}

/// Лонг, уровень 100,3, `rf = 0,2 %` (порог 100,0994), `rk`, `rs = 0`. Вход 99,9 (+20 с); касание 100,35 (+25 с); откат 100,2 (+30 с, +35 с) — выше порога `rf`,
/// но ниже уровня: возврат только если порог уже уровень (тейк).
fn d1_out(rd_ext: Option<i64>, rk: bool) -> TickOut {
    let base = 3 * DAY_MS;
    let ticks = vec![
        tk(0, 20_000, 99.9, false),
        tk(0, 25_000, 100.35, true),
        tk(0, 30_000, 100.2, true),
        tk(0, 35_000, 100.2, true),
        tk(0, 50_000, 100.25, true),
    ];
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), 3usize), Arc::new(ticks));
    let src = MemSrc(m);
    let mut ex = ex_test();
    ex.rt_f_pm = 200;
    ex.rt_s = 0;
    ex.rt_k = rk;
    ex.rt_d1 = true;
    let lc = LevelCtx {
        lp: px(100.3),
        far: px(99.9),
        rng: None,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: None,
        pre: None,
        tk_ext: rd_ext.map(|x| base + x),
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
    sim_fill_mem(
        &src,
        "TEST",
        base + 20_000,
        px(99.9),
        Side::Long,
        Units::from(NATR),
        &ex,
        lc,
        NOTIONAL_U,
        0,
        None,
    )
}

#[test]
fn rd_take_of_another_lot_moves_the_return_threshold_to_the_level() {
    let base = 3 * DAY_MS;
    assert_eq!(
        d1_out(None, true).kind,
        ExitKind::Forced,
        "своего тейка нет — порог L − rf"
    );
    let a = d1_out(Some(28_000), true);
    assert_eq!((a.kind, a.exit_ms), (ExitKind::Return, base + 30_000));
    let b = d1_out(Some(32_000), true);
    assert_eq!(
        (b.kind, b.exit_ms),
        (ExitKind::Return, base + 35_000),
        "с момента тейка другого лота"
    );
    assert_eq!(
        d1_out(Some(28_000), false).kind,
        ExitKind::Forced,
        "без `rk` D1 не действует"
    );
}
