use super::*;
use crate::types::usd_of;

fn usd(v: i64) -> Usd {
    v * E8
}

#[test]
fn stop_is_a_quarter_of_the_blow_inside_its_bounds() {
    // Spec 17: reference 0.98501, extreme 1.0353: 1.276 %.
    let s = stop_share(98_501_000, 103_530_000);
    assert_eq!(
        s,
        StopShare {
            num: 5_029_000,
            den: 394_004_000
        }
    );
    assert_eq!(
        stop_share(1_000_000, 1_001_000),
        StopShare { num: 3, den: 1_000 }
    );
    assert_eq!(
        stop_share(1_000_000, 1_500_000),
        StopShare { num: 1, den: 20 }
    );
    // Exactly on a bound is the value itself.
    assert_eq!(stop_share(1_000_000, 1_012_000).num, 12_000);
    assert_eq!(stop_share(1_000_000, 800_000).num, 200_000);
}

#[test]
fn size_of_the_traded_example() {
    let set = Settings::default();
    let full = full_usd(&set, stop_share(98_501_000, 103_530_000));
    // 377.25 $ (spec 17).
    assert_eq!((full + 500_000) / 1_000_000, 37_725);
    // The exchange takes whole quantity steps: 364.5 coins of 364.57 at a step of 0.1.
    let qty = coins(full, 103_479_000, 10_000_000);
    assert_eq!(qty, 36_450_000_000);
    assert!(usd_of(103_479_000, qty) <= full);
}

#[test]
fn size_is_never_over_the_largest() {
    let set = Settings {
        risk: usd(50),
        ..Settings::default()
    };
    assert_eq!(full_usd(&set, StopShare { num: 3, den: 1_000 }), usd(500));
}

#[test]
fn book_factor_borders() {
    let x1 = Border::X1;
    let at = |side, list, b| beside_book(&x1, side, list, usd(100), b);
    assert_eq!(at(Side::Long, true, Some(usd(35_425))), usd(100));
    assert!(at(Side::Long, true, Some(usd(35_425) - 1_000_000)) < usd(100));
    assert_eq!(at(Side::Long, true, None), usd(100));
    assert_eq!(at(Side::Short, true, Some(usd(50_067))), usd(100));
    assert_eq!(at(Side::Long, true, Some(usd(35_425) / 2)), usd(50));
    // x1 leaves the still coin alone, x2 does not and its border is twice as far.
    assert_eq!(at(Side::Long, false, Some(0)), usd(100));
    assert_eq!(
        beside_book(&Border::X2, Side::Long, false, usd(100), Some(usd(35_425))),
        usd(50)
    );
}

#[test]
fn brake_marks_on_at_the_mark_and_off_only_under_the_lower() {
    let dep = usd(500);
    let mut b = Brake::default();
    b.closed(-usd(20) + 1, dep);
    assert_eq!(b.share(), Share::Full);
    b.closed(-1, dep);
    assert_eq!(b.share(), Share::Half);
    b.closed(usd(10), dep);
    assert_eq!(b.share(), Share::Half);
    b.closed(1, dep);
    assert_eq!(b.share(), Share::Full);
    b.closed(-usd(25) - 1, dep);
    assert_eq!(b.fall(), usd(35));
    assert_eq!(b.share(), Share::Quarter);
    b.closed(usd(35) - usd(35) / 2, dep);
    assert_eq!(b.share(), Share::Quarter);
    b.closed(1, dep);
    assert_eq!(b.share(), Share::Half);
}

#[test]
fn launch_rule_from_the_twentieth_lot_over_the_line() {
    let set = Settings::default();
    let mut r = Risk::default();
    // 8.6 % of 500 $ = 43 $.
    r.piece(&set, -usd(43) - 1, usd(100), usd(100));
    for _ in 0..19 {
        r.lot(&set, false);
    }
    assert!(!r.launch.small);
    r.lot(&set, false);
    assert!(r.launch.small);
    // Exactly on the line is not over it.
    let mut on = Risk::default();
    on.piece(&set, -usd(43), usd(100), usd(100));
    for _ in 0..25 {
        on.lot(&set, false);
    }
    assert!(!on.launch.small);
    // Back under 7 % = 35 $; on it the small size stays.
    let back = r.brake.fall() - usd(35);
    r.piece(&set, back, usd(20), usd(20));
    assert!(r.launch.small);
    r.piece(&set, 1, usd(20), usd(20));
    assert!(!r.launch.small);
}

#[test]
fn launch_rule_counts_the_paper_size_and_switches_off() {
    let set = Settings::default();
    let mut r = Risk::default();
    r.piece(&set, -usd(1), usd(20), usd(80));
    assert_eq!(r.brake.sum, -usd(4));
    for _ in 0..99 {
        r.lot(&set, true);
    }
    assert!(!r.launch.off);
    r.lot(&set, true);
    assert!(r.launch.off);
    assert_eq!(
        size(
            &set,
            &r,
            Side::Long,
            true,
            StopShare { num: 1, den: 100 },
            None
        ),
        None
    );
}

#[test]
fn state_is_read_back_equal() {
    let set = Settings::default();
    let mut r = Risk::default();
    r.piece(&set, -usd(36), usd(100), usd(100));
    r.lot(&set, true);
    assert_eq!(Risk::from_words(r.to_words()), r);
    assert!(r.brake.quarter && r.launch.small_lots == 1);
}

#[test]
fn what_goes_out() {
    let set = Settings::default();
    let s = StopShare { num: 1, den: 100 };
    let mut r = Risk::default();
    let go = |set: &Settings, r: &Risk| size(set, r, Side::Long, true, s, Some(usd(35_425) / 2));
    let full = full_usd(&set, s);
    assert_eq!(go(&set, &r).map(|x| x.sent), Some(full / 2));
    r.brake.quarter = true;
    assert_eq!(go(&set, &r).map(|x| x.sent), Some(full / 4 / 2));
    r.launch.small = true;
    assert_eq!(
        go(&set, &r).map(|x| (x.sent, x.paper, x.small)),
        Some((usd(20), full / 4 / 2, true))
    );
    let flat = Settings {
        flat: Some(usd(20)),
        ..set
    };
    assert_eq!(
        go(&flat, &r).map(|x| (x.sent, x.small)),
        Some((usd(20), false))
    );
}

#[test]
fn room_takes_the_equal_sum() {
    let set = Settings::default();
    assert!(fits(&set, usd(300), usd(100), usd(100)));
    assert!(!fits(&set, usd(300), usd(100), usd(100) + 1));
}
