//! The direct tests of the tape, the marks' closes and the month, brought back with their subjects in use (TK-1128).

use super::month::Month;
use super::mtm::window_closes;
use super::tape::{last_day_for, sum_usd, CoinTape, DAY1, DAY_MS};
use crate::breakout::xgrid::xcols::date_of_day;
use std::path::Path;

#[test]
fn last_day_follows_the_month_but_never_below_the_old_bound() {
    // A (14.10 - 13.11) and B (14.09 - 13.10) read exactly the days they read before; month C (14.11 - 18.12.2026) reads up to 18.12
    assert_eq!(last_day_for((DAY1 + 1) * DAY_MS), DAY1);
    assert_eq!(last_day_for(1_791_936_000_000), DAY1);
    let c18 = last_day_for(1_797_638_400_000);
    assert_eq!(date_of_day(c18), "2026-12-18");
    assert_eq!(c18, DAY1 + 35);
}

#[test]
fn sum_usd_is_half_open() {
    let t = [10, 20, 30, 40];
    let v = [1.0, 2.0, 4.0, 8.0];
    let sum = |a, b| sum_usd(&t, &v, a, b);
    assert!((sum(20, 40) - 6.0).abs() < 1e-9);
    assert!(sum(0, 10).abs() < 1e-9);
    assert!((sum(0, 100) - 15.0).abs() < 1e-9);
    assert!(sum(41, 100).abs() < 1e-9);
}

#[test]
fn window_closes_takes_the_last_print_of_each_second() {
    let t = [1_000_100i64, 1_000_900, 1_001_100, 1_003_500];
    let p = [1.0, 2.0, 3.0, 4.0];
    let (sa, cl) = window_closes(&t, &p, 1_000_000.0);
    assert_eq!(sa, 0);
    assert_eq!(cl, vec![2.0, 3.0, 3.0, 4.0]);
}

#[test]
fn month_parses_the_first_and_the_last_day() {
    assert_eq!(
        Month::parse("2026-10-14:2026-11-13").unwrap(),
        Month::DEFAULT
    );
    assert_eq!(Month::DEFAULT.days(), 31);
    let b = Month::parse("2026-09-14:2026-10-13").unwrap();
    assert_eq!(
        (b.ms0, b.ms1, b.days()),
        (1_789_344_000_000, 1_791_936_000_000, 30)
    );
    assert_eq!(
        b.ms1,
        Month::DEFAULT.ms0,
        "the second month ends where the first begins"
    );
    assert_eq!(Month::parse("2024-02-01:2024-02-29").unwrap().days(), 29);
    assert!(Month::parse("2026-10-14").is_err(), "no colon");
    assert!(
        Month::parse("2026-11-13:2026-10-14").is_err(),
        "last before first"
    );
    assert!(Month::parse("2026-02-30:2026-03-05").is_err(), "not a date");
    assert!(
        Month::parse("2026-01-01:2026-12-31").is_err(),
        "more than 62 days"
    );
    assert!((b.ms0_f() - 1_789_344_000_000.0).abs() < 0.5);
}

/// A day of the store by hand: the prints at `secs` of the day, all at one price.
fn store_day(dir: &Path, sym: &str, d: i64, secs: &[u32]) {
    let ticks: Vec<crate::breakout::tick::Tick> = secs
        .iter()
        .map(|&s| crate::breakout::tick::Tick::new(100_000_000, s * 1_000, false))
        .collect();
    let raw = crate::breakout::store::encode(&ticks).unwrap();
    // one quantity a print
    let qraw = vec![1_u8; secs.len()];
    let a = zstd::bulk::compress(&raw, 3).unwrap();
    let q = zstd::bulk::compress(&qraw, 3).unwrap();
    let mut file = vec![0_u8; 96];
    let size = |v: &[u8]| u32::try_from(v.len()).unwrap().to_le_bytes();
    let n = u32::try_from(secs.len()).unwrap().to_le_bytes();
    for (at, x) in [
        (0, b"TK42".to_vec()),
        (
            4,
            crate::breakout::store::STORE_VERSION.to_le_bytes().to_vec(),
        ),
        (28, n.to_vec()),
        (64, size(&raw).to_vec()),
        (68, size(&a).to_vec()),
        (76, 3_u32.to_le_bytes().to_vec()),
        (80, 10_u64.to_le_bytes().to_vec()),
        (88, size(&qraw).to_vec()),
        (92, size(&q).to_vec()),
    ] {
        for (slot, byte) in file.iter_mut().skip(at).zip(x) {
            *slot = byte;
        }
    }
    file.extend(a);
    file.extend(q);
    let coin = dir.join(sym);
    std::fs::create_dir_all(&coin).unwrap();
    let date = date_of_day(d);
    std::fs::write(coin.join(format!("{sym}-{date}.tk")), file).unwrap();
}

#[test]
fn a_tape_reads_no_day_after_its_own_last_one() {
    let dir = tempfile::tempdir().unwrap();
    let d = 20_727;
    let at = d * DAY_MS;
    store_day(dir.path(), "AAA", d, &[10, 20]);
    store_day(dir.path(), "AAA", d + 1, &[5]);
    let read =
        |last| CoinTape::with_last_day(dir.path(), "AAA", last).slice(at, at + 2 * DAY_MS, at);
    let own = read(d);
    assert_eq!(own.t, vec![at + 10_000, at + 20_000]);
    assert!(!own.ok, "the day after the last one is not whole");
    let next = read(d + 1);
    assert_eq!(next.t, vec![at + 10_000, at + 20_000, at + DAY_MS + 5_000]);
    assert!(next.ok);
}
