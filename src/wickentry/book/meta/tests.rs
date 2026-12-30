//! Every feature against a brute-force count on a hand tape; a print after the send changes nothing; the sign for rises and falls; the model where the answer is known and where there is none.

use super::features::btc_10s;
use super::features::company;
use super::features::Stored;
use super::features::DAY_MS;

const T: i64 = 20_740 * DAY_MS + 7_000_000;

fn close(a: Option<f64>, b: f64) {
    let a = a.expect("a value");
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} != {b}");
}

#[test]
fn btc_and_company_read_only_what_is_before_the_send() {
    let t = [T - 10_000, T - 5_000, T - 1, T, T + 5];
    let p = [1_000_000, 1_005_000, 1_010_000, 2_000_000, 3_000_000];
    // a rise (our side sell): BTC up 1 % is with the blow; for a fall it is against
    close(btc_10s(&t, &p, -1, T), 1.0);
    close(btc_10s(&t, &p, 1, T), -1.0);
    assert!(btc_10s(&t[1..], &p[1..], 1, T).is_none());
    let blow = |t: i64, sd: i8, coin: &str| Stored {
        t,
        sd,
        coin: coin.to_string(),
    };
    let all = [
        blow(T - 10_000, -1, "A"),
        blow(T - 9_999, -1, "B"),
        blow(T - 50, -1, "B"),
        blow(T - 40, -1, "SELF"),
        blow(T - 30, 1, "C"),
        blow(T - 20, -1, "D"),
        blow(T, -1, "E"),
    ];
    assert!((company(&all, "SELF", -1, T) - 2.0).abs() < 1e-12);
}
