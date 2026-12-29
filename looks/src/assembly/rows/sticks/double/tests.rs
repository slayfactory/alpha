use super::{cell_of, specs, DEPOSIT, WIDE};

#[test]
fn a_delay_takes_the_cell_of_its_whole_ms() {
    for (delay, chance, cell) in [
        (2.9, 0.9, 3),
        (3.9, 0.1, 3),
        (4.0, 0.9, 4),
        (5.5, 0.2, 4),
        (5.5, 0.7, 6),
        (6.1, 0.2, 6),
        (7.9, 0.7, 8),
        (30.0, 0.0, 8),
    ] {
        assert_eq!(cell_of(delay, chance), cell, "{delay} ms, chance {chance}");
    }
}

#[test]
fn only_d_has_the_wide_room_and_c_can_be_left_out() {
    for s in specs(true) {
        assert_eq!(
            s.cap,
            if s.name.starts_with('d') {
                WIDE
            } else {
                DEPOSIT
            }
        );
    }
    assert!(specs(false).iter().all(|s| !s.c));
    assert_eq!(specs(true).len(), specs(false).len() + 2);
}
