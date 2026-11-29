//! TK-754: тесты вселенной интерактивной воронки.

use super::params::parse_variant;
use super::universe::{free_port, pareto, Grids, NATR, NAX, T1H, T24, WAIT, ZONES};

fn q(v: [u8; NAX]) -> [u8; NAX] {
    v
}

#[test]
fn pareto_keeps_only_minutes_not_covered_by_earlier() {
    // оси: natr, t1h, t24, wait, share, touch, close, r24, r72, rlife
    let rows = [
        (0b11u16, q([3, 2, 1, 0, 0, 0, 1, 0, 0, 0])), // первая — на обеих ступенях зоны
        (0b11, q([3, 2, 1, 0, 0, 0, 1, 0, 0, 0])),    // равная первой — не нужна
        (0b11, q([4, 1, 1, 0, 0, 0, 1, 0, 0, 0])),    // выше по NATR, ниже по обороту — нужна
        (0b01, q([3, 2, 1, 1, 0, 0, 1, 0, 0, 0])), // выше по ожиданию, но только ступень 0 — нужна там
        (0b10, q([2, 1, 0, 0, 0, 0, 0, 0, 0, 0])), // ниже первой — не нужна (ступень 1)
    ];
    let k = pareto(&rows);
    assert_eq!(k, vec![0b11, 0, 0b11, 0b01, 0]);
}

#[test]
fn pareto_zone_steps_are_independent() {
    // минута 0 есть только на ступени 0, минута 1 (слабее) — на ступени 1: на ступени 1 она первая
    let rows = [(0b01u16, q([5; NAX])), (0b10, q([1; NAX]))];
    assert_eq!(pareto(&rows), vec![0b01, 0b10]);
}

#[test]
fn grids_match_engine_key_parsing() {
    // пороги сетки — те же целые, что получает движок из ключей `natr_min`, `t1h`, `t24`, `e`
    let g = Grids::new();
    for (s, v) in NATR.iter().zip(&g.natr) {
        let (_, p) = parse_variant(&format!("v natr_min={s}")).unwrap();
        assert_eq!(p.sig.natr_min_pm * 1000, *v, "natr {s}");
    }
    for (s, v) in T1H.iter().zip(&g.t1h) {
        let (_, p) = parse_variant(&format!("v t1h={s}")).unwrap();
        assert_eq!(p.sig.t1h_u, *v, "t1h {s}");
    }
    for (s, v) in T24.iter().zip(&g.t24) {
        let (_, p) = parse_variant(&format!("v t24={s}")).unwrap();
        assert_eq!(p.sig.t24_u, *v, "t24 {s}");
    }
    assert!(g.natr.windows(2).all(|w| w[0] < w[1]));
    assert!(WAIT.windows(2).all(|w| w[0] < w[1]));
    assert!(ZONES.iter().all(|z| z.parse::<f64>().unwrap() <= 2.0));
}

#[test]
fn free_portfolio_blocks_nothing() {
    let (_, p) = parse_variant("v busy=1 c=5 m=3 s_glob=4 p=8").unwrap();
    let f = free_port(&p.port);
    assert!(!f.busy && f.cool_min == 0 && f.p == usize::MAX && f.reentry == 2);
    assert_eq!(f.m_stops, usize::MAX);
    assert_eq!(f.s_glob, usize::MAX);
}

#[test]
fn settle_promotes_rows_closed_by_rejected_minutes() {
    use super::universe::settle;
    // строка 0 закрывает строки 1 и 2, но входа на ней не было: границу считаем заново — строка 1 (равная строке 2) нужна, строка 2 — нет
    let lv = vec![vec![
        (0b1u16, q([5; NAX])),
        (0b1, q([4; NAX])),
        (0b1, q([3; NAX])),
    ]];
    let mut asked: Vec<Vec<(usize, usize)>> = Vec::new();
    let (km, st) = settle(&lv, |b| {
        asked.push(b.to_vec());
        b.iter().map(|&(_, i)| i != 0).collect()
    });
    assert_eq!(asked, vec![vec![(0, 0)], vec![(0, 1)]]);
    assert_eq!(km, vec![vec![0, 0b1, 0]]);
    assert_eq!(st, vec![vec![2, 1, 0]]);
}

#[test]
fn settle_without_rejections_simulates_front_once() {
    use super::universe::settle;
    let lv = vec![vec![
        (0b11u16, q([2; NAX])),
        (0b11, q([1; NAX])),
        (0b01, q([3; NAX])),
    ]];
    let mut rounds = 0;
    let (km, st) = settle(&lv, |b| {
        rounds += 1;
        vec![true; b.len()]
    });
    assert_eq!(rounds, 1);
    assert_eq!(km, vec![vec![0b11, 0, 0b01]]);
    assert_eq!(st, vec![vec![1, 0, 1]]);
}

#[test]
fn squeeze_axes_are_named_in_the_headers_and_steps_go_from_loose_to_strict() {
    use super::universe::{AX_NAMES, ROW_HEADER, RS, SETUP_HEADER};
    for h in [ROW_HEADER, SETUP_HEADER] {
        let cols: Vec<&str> = h.trim_end().split(',').collect();
        for a in AX_NAMES {
            assert!(cols.contains(&a), "{a} в заголовке");
        }
    }
    assert_eq!(NAX, 10);
    assert!(
        RS.windows(2).all(|w| w[0] > w[1]),
        "от мягкой (1,0) к жёсткой (0,5)"
    );
}
