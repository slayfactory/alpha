//! The words of `--range` and `--second-range`, on made-up days.

use super::spans;

#[test]
fn seven_words_of_range_are_one_span() {
    let words = ["d", "2026-02-01", "2026-07-31", "w", "1", "2", "3"].map(String::from);
    let got = spans(&words).unwrap();
    assert_eq!((got.len(), got[0].gate), (1, [1.0, 2.0, 3.0]));
    assert_eq!(got[0].to.to_string(), "2026-07-31");
    assert!(spans(&words[..6]).is_err());
}
