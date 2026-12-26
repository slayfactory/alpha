use super::{answer, day_of_date, month_of, Span};
use chrono::NaiveDate;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("a date")
}

#[test]
fn days_count_from_1970() {
    assert_eq!(day_of_date(date(2026, 10, 1)), 20_727);
    assert_eq!(day_of_date(date(2026, 12, 18)), 20_805);
}

#[test]
fn blocks_of_three_days_start_at_the_first_day() {
    let first = day_of_date(date(2026, 2, 1));
    let span = Span {
        first,
        days: 7,
        draws: 10,
        seed: 1,
    };
    let at = |d: i64| (first + d) * 86_400_000 + 5;
    assert_eq!(
        [0, 2, 3, 6, 9].map(|d| span.block(at(d), 3)),
        [0, 0, 1, 2, 2]
    );
}

#[test]
fn a_month_is_by_the_owners_clock() {
    // 31 October 2026, 21:00 UTC is 1 November at GMT+4
    assert_eq!(month_of(1_793_480_400_000), 202_611);
}

#[test]
fn a_band_across_zero_is_no_word() {
    assert_eq!(answer(0.1, 2.0), "yes");
    assert_eq!(answer(-2.0, -0.1), "the other way");
    assert_eq!(answer(-0.1, 0.1), "not told apart");
}
