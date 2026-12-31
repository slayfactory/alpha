use super::*;

fn step(prices: impl IntoIterator<Item = Px>) -> Option<Px> {
    let mut c = StepCount::default();
    for p in prices {
        c.print(p);
    }
    c.finish()
}

#[test]
fn step_holds_with_a_fifth_off_and_not_with_one_more() {
    // 1.1: 8 of 10 prints on 1000, 2 off: equality passes.
    let mut p = vec![100_000; 8];
    p.extend([100_100, 100_100]);
    assert_eq!(step(p.clone()), Some(10_000));
    // 3 off of 10: the coarse steps fail, 100 holds all ten.
    p[0] = 100_100;
    assert_eq!(step(p), Some(100));
}

#[test]
fn step_floor_of_a_fifth_and_the_tenth_of_the_first_print() {
    // n = 9: at most floor(9/5) = 1 off.
    let mut p = vec![1_000; 8];
    p.push(1_001);
    // top = 1000 / 10 = 100: nothing coarser is tried though all are multiples of 500.
    assert_eq!(step(p.clone()), Some(100));
    p[1] = 1_001;
    assert_eq!(step(p), Some(1));
}

#[test]
fn step_of_two_and_five_and_no_step() {
    assert_eq!(step([2_000_000, 2_000_020, 2_000_040]), Some(20));
    assert_eq!(step([2_000_000, 2_000_050, 2_000_150]), Some(50));
    assert_eq!(step([9]), None);
    assert_eq!(step([]), None);
}

#[test]
fn list_is_strict() {
    assert!(listed(1, 10_001));
    assert!(!listed(1, 10_000));
    assert!(!listed(0, 10_000));
}

fn still(closes: &[(i64, Px)]) -> Still {
    let mut s = Still::default();
    for &(m, p) in closes {
        s.print(m * MINUTE_MS + 5, p);
    }
    s
}

#[test]
fn still_is_strictly_under_a_tenth_of_the_lowest() {
    let at = 1_000 * MINUTE_MS + 30_000;
    assert!(still(&[(990, 1_000), (999, 1_099)]).quiet(at));
    // Equal 0.10 is out; over the highest it would have passed.
    assert!(!still(&[(990, 1_000), (999, 1_100)]).quiet(at));
}

#[test]
fn still_takes_240_complete_minutes_before_the_sticks_minute() {
    let at = 1_000 * MINUTE_MS;
    // Minute 759 is the 241st before and minute 1000 is the stick's own: neither counts.
    let s = still(&[(759, 2_000), (760, 1_000), (999, 1_000), (1_000, 3_000)]);
    assert!(s.quiet(at));
    assert!(!still(&[(760, 2_000), (999, 1_000)]).quiet(at));
    assert!(!still(&[]).quiet(at));
}

#[test]
fn still_close_is_the_last_print_of_the_minute() {
    let mut s = still(&[(998, 1_000)]);
    s.print(999 * MINUTE_MS + 1, 5_000);
    s.print(999 * MINUTE_MS + 2, 1_000);
    assert!(s.quiet(1_000 * MINUTE_MS));
}

#[test]
fn rounding_of_the_entry_and_the_take() {
    // Spec 17: the extreme 1.0353, step 0.00001: we sell at 1.03479 (1.03478235 rounded up).
    assert_eq!(toward_extreme(Side::Short, 103_530_000, 1_000), 103_479_000);
    assert_eq!(toward_extreme(Side::Long, 100_000_000, 1_000), 100_050_000);
    assert_eq!(toward_extreme(Side::Long, 100_001_000, 1_000), 100_051_000);
    // The take of that lot: 1.00892025 rounded down, away from the entry.
    assert_eq!(take_px(Side::Short, 103_479_000, 1_000), 100_892_000);
    assert_eq!(take_px(Side::Long, 100_000_000, 1_000), 102_500_000);
    assert_eq!(take_px(Side::Long, 100_001_000, 1_000), 102_502_000);
    assert_eq!(lots(36_457_000_000, 10_000_000), 36_450_000_000);
}

#[test]
fn a_coin_without_a_whole_day_or_trading_is_not_traded() {
    assert!(Rules::new(1, 1, 5, true, false, Some(1)).traded);
    assert!(!Rules::new(1, 1, 5, true, false, None).traded);
    assert!(!Rules::new(1, 1, 5, false, false, Some(1)).traded);
    assert!(!Rules::new(1, 1, 5, true, true, Some(1)).traded);
}
