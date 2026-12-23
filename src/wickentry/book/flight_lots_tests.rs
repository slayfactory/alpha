use super::*;

fn lot(sd: i8, p_in: f64) -> Trade {
    Trade {
        phase: "0".into(),
        job: "2026-10".into(),
        coin: "BULLAUSDT".into(),
        pos: "1".into(),
        lot: "1".into(),
        sd,
        t_in: 0,
        t_out: 1,
        how: 4,
        p_in,
        p_out: p_in,
        filled: 500.0,
        mfe: 0.0,
        mae: 0.0,
        size: 500.0,
        planned: 500.0,
        partial: false,
        net: 0.0,
        real: 0.0,
        deep: 0.0,
        unknown: false,
        taken: true,
    }
}

#[test]
fn a_long_and_a_short_of_one_position_number_keep_their_own_entries() {
    let (long, short) = (lot(1, 0.11047), lot(-1, 0.11809));
    let e = entries(&[&long, &short]);
    for t in [&long, &short] {
        let &(pv, v) = e.get(&pos(t)).expect("its position");
        assert!((pv / v - t.p_in).abs() < 1e-12, "{} {}", t.sd, pv / v);
    }
    assert_ne!(id(&long), id(&short));
}

#[test]
fn the_step_of_the_day_before_cuts_and_the_days_own_stands_in() {
    let steps = Steps::from([(("AAAUSDT".to_string(), 10), 0.0001)]);
    assert!(step_under(&steps, "AAAUSDT", 10, 2.0, 1e-4));
    assert!(step_under(&steps, "AAAUSDT", 11, 2.0, 1e-4));
    assert!(!step_under(&steps, "AAAUSDT", 10, 0.5, 1e-4));
    assert!(!step_under(&steps, "AAAUSDT", 12, 2.0, 1e-4));
    assert!(!step_under(&steps, "BBBUSDT", 10, 2.0, 1e-4));
    let coarse_before = Steps::from([
        (("AAAUSDT".to_string(), 9), 0.01),
        (("AAAUSDT".to_string(), 10), 0.0001),
    ]);
    assert!(!step_under(&coarse_before, "AAAUSDT", 10, 2.0, 1e-4));
}
