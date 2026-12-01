//! TK-773b (`jw`): наклонная линия на минутках — выбор линии, причинность, пороги и ключи.

use super::super::jline::{JLine, JPar, Ln};
use super::super::params::parse_variant;
use crate::breakout::fingerprint::{exit_text, sig_text};

const LP: i64 = -1000;
const BAND: (i64, i64) = (-1002, -1010);

fn par() -> JPar {
    JPar {
        k: 2,
        g: 15,
        a: 120,
        x_pm: 0,
        tol: 0,
        n: 1,
    }
}

/// Рама: фон −1030, пивоты P1 (минута 10, −1001) и P2 (минута 40, −1005), остальное — из `extra`.
fn world(extra: &[(usize, i64)]) -> Vec<i64> {
    let mut h = vec![-1030i64; 200];
    h[10] = -1001;
    h[40] = -1005;
    for &(m, v) in extra {
        h[m] = v;
    }
    h
}

/// Шаги минут `0..to`; возвращает (минута срабатывания, порог) и линию после шага 43.
fn run(h: &[i64], p: &JPar, to: usize) -> (Option<(usize, i64)>, Option<Ln>) {
    let hi = |m: usize| Some(h[m]);
    let mut jl = JLine::default();
    let (mut fire, mut at43) = (None, None);
    for t in 0..to {
        if let Some(thr) = jl.step(&hi, p, (LP, 0, t), BAND) {
            fire.get_or_insert((t, thr));
        }
        if t == 43 {
            at43 = jl.act;
        }
    }
    (fire, at43)
}

#[test]
fn line_through_hull_points_fires_on_first_cross() {
    let h = world(&[(45, -1003)]);
    let (fire, ln) = run(&h, &par(), 60);
    let want = Ln {
        x1: 10,
        v1: -1001,
        x2: 40,
        v2: -1005,
    };
    assert_eq!(ln, Some(want));
    // линия(45) = −1001 − 4·35/30 = −1005 (усечение)
    assert_eq!(fire, Some((45, -1005)));
}

#[test]
fn pivot_is_not_visible_before_confirmation() {
    let h = world(&[(42, -1003)]);
    // минута 42 за линией, но пивот 40 подтверждается только закрытием 42 → линии ещё нет
    let (fire, _) = run(&h, &par(), 42 + 1);
    assert_eq!(fire, None);
}

#[test]
fn a_low_through_the_line_rejects_it() {
    let h = world(&[(25, -1002), (26, -1002)]);
    let (fire, ln) = run(&h, &par(), 60);
    assert_eq!(ln, None);
    assert_eq!(fire, None);
}

#[test]
fn gap_slope_and_band_limits() {
    // P2 ближе jg к P1
    let mut h = vec![-1030i64; 200];
    h[10] = -1001;
    h[20] = -1005;
    assert_eq!(run(&h, &par(), 60).1, None);
    // наклон 4/30 мин = 8 /ч при цене ~1005: 0,8 %/ч > jx = 0,5 %
    let p = JPar { x_pm: 500, ..par() };
    assert_eq!(run(&world(&[]), &p, 60).1, None);
    let p = JPar {
        x_pm: 1000,
        ..par()
    };
    assert!(run(&world(&[]), &p, 60).1.is_some());
    // линия вне полосы (ближе к уровню, чем край зоны)
    let hi_world = {
        let mut h = vec![-1030i64; 200];
        h[10] = -1000;
        h[40] = -1001;
        h
    };
    assert_eq!(run(&hi_world, &par(), 60).1, None);
}

#[test]
fn line_dies_when_old_point_ages_out() {
    let p = JPar { a: 40, ..par() };
    // P1 = 10, ja = 40: с минуты 51 линия мертва, пересечение на 55 сигнала не даёт
    let h = world(&[(55, -1003)]);
    assert_eq!(run(&h, &p, 60).0, None);
}

#[test]
fn keys_and_validation() {
    let base = "v ew=5 e=0.15 e2=0.05";
    let (_, p0) = parse_variant(base).unwrap();
    let (_, p1) = parse_variant(&format!("{base} jw=33")).unwrap();
    assert_eq!(
        (p1.sig.jw_pct, p1.exit.jw_pct, p1.exit.je_pm),
        (33, 33, 150)
    );
    // ключ e после jw тоже даёт край зоны e1
    let (_, p2) = parse_variant("v ew=5 jw=33 e=0.2 e2=0.05").unwrap();
    assert_eq!(p2.exit.je_pm, 200);
    // выкл. — печать ключей прежняя
    assert!(!sig_text(&p0.sig).contains("jw"));
    assert!(!exit_text(&p0.exit).contains("jw"));
    assert!(sig_text(&p1.sig).contains("jw_pct: 33"));
    for bad in [
        "v ew=5 e=0.15 jw=33",
        "v ew=5 e=0.15 e2=0.05 jw=99",
        "v ew=5 e=0.15 e2=0.05 jk=3",
        "v ew=5 e=0.15 e2=0.05 jw=33 jm=2",
        "v ew=5 e=0.15 e2=0.05 jw=33 jd=0.1",
    ] {
        assert!(parse_variant(bad).is_err(), "{bad}");
    }
}
