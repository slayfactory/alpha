//! TK-1049: the funding coverage line (`data::fund_line`): coins with no funding row and coins whose last row is older than 9 h before the last bar are counted and flagged.

use super::*;
use crate::breakout::data::{fund_line, Fund, FUND_STALE_MIN};

fn coin(bars_to: usize, fund_min: &[u32]) -> Sym {
    let f = fund_min
        .iter()
        .map(|&min| Fund {
            min,
            rate_e8: 1_000,
            mark: px(100.0),
        })
        .collect();
    Sym::from_cols("TEST", flat(bars_to, 100.0), f)
}

#[test]
fn gap_is_minutes_between_last_row_and_last_bar() {
    assert_eq!(coin(0, &[]).fund_gap_min(), None);
    assert_eq!(coin(1000, &[]).fund_gap_min(), Some(None));
    assert_eq!(coin(1000, &[100, 480]).fund_gap_min(), Some(Some(519)));
}

#[test]
fn line_warns_on_missing_and_stale_funding_only() {
    let ok = [coin(1000, &[900]), coin(1000, &[500])];
    let l = fund_line(&ok);
    assert!(
        !l.contains("WARNING") && l.contains("without any row 0") && l.contains("bar 0"),
        "{l}"
    );
    let n = FUND_STALE_MIN as usize;
    let bad = [
        coin(1000, &[]),
        coin(n + 1000, &[1000]),
        coin(n + 1002, &[1000]),
        coin(1000, &[1]),
    ];
    let l = fund_line(&bad);
    assert!(
        l.starts_with("WARNING ")
            && l.contains("coins 4, without any row 1, last row > 9 h before the last bar 2"),
        "{l}"
    );
}
