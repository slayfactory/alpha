//! Тесты TK-800 (владелец 30.11 «сначала отход от правил»): `xs` — рыночный выход исполняет только сделка стороны выхода (шорт — покупатель-агрессор,
//! лонг — продавец); `ez` — вход дальше верхнего края зоны не берётся; `rp` по умолчанию 1 (B2); `rd` (D1) — порог `rt` = уровень после тейка любого лота позиции.

use super::*;
use crate::breakout::params::{parse_variant, ExitCfg, Params};
use crate::breakout::tick::{sim_fill_mem, zone_top, EntryDec, EntryRej, LevelCtx, TSig, Units};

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
    sim_fill(&mut stream(t), 1000, -px(100.0), Side::Short, NATR, ex)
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
    );
    let b = sim_fill(
        &mut stream(t),
        1000,
        -px(100.0),
        Side::Short,
        NATR,
        &xs_exit(false, 4),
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
    }
}

#[test]
fn ez_rejects_a_short_entry_above_the_zone_top() {
    let mut ex = ex_test();
    ex.ez = true;
    let sig = zsig(0, E_E8); // уровень 100, зона 0,3 % — верх 100,3
    let fill = |p: f64| EntryDec::Fill { ms: 5, p0: -px(p) };
    assert_eq!(zone_top(fill(100.29), &sig, &ex), fill(100.29));
    assert_eq!(
        zone_top(fill(100.3), &sig, &ex),
        fill(100.3),
        "на краю — в зоне"
    );
    assert_eq!(
        zone_top(fill(100.61), &sig, &ex),
        EntryDec::Reject(EntryRej::Zone)
    );
    // ниже уровня — не дело `ez` (проверка «за уровнем» — `ex`)
    assert_eq!(zone_top(fill(99.9), &sig, &ex), fill(99.9));
    // ключ выключен, сигнал линии, ширина зоны неизвестна — без проверки
    ex.ez = false;
    assert_eq!(zone_top(fill(100.61), &sig, &ex), fill(100.61));
    ex.ez = true;
    assert_eq!(
        zone_top(fill(100.61), &zsig(-px(100.5), E_E8), &ex),
        fill(100.61)
    );
    assert_eq!(zone_top(fill(100.61), &zsig(0, 0), &ex), fill(100.61));
    let r = EntryDec::Reject(EntryRej::Stale);
    assert_eq!(zone_top(r, &sig, &ex), r);
}

#[test]
fn tk800_defaults_and_keys() {
    let e = Params::base().exit;
    assert!(
        e.x_side && e.ez && e.rt_p && !e.rt_d1,
        "правила — по умолчанию, D1 выключен"
    );
    assert!(!format!("{e:?}").contains("x_side") && !format!("{e:?}").contains("rt_d1"));
    let (_, p) = parse_variant("x xs=0 ez=0 rp=0 rd=1").expect("разбор");
    assert!(!p.exit.x_side && !p.exit.ez && !p.exit.rt_p && p.exit.rt_d1);
    let d = format!("{:?}", p.exit);
    for k in ["x_side: false", "ez: false", "rt_p: false", "rt_d1: true"] {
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
