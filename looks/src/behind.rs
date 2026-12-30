//! What is left of TK-1125 H-540 (`git show archive/before-clean-2026-12-30:looks/src/behind.rs`): the book-hour fetch `riskset` calls.

use alpha::wickentry::book::fetch::{Client, Fetched};
use anyhow::Result;

pub(crate) fn fetch_hour(vendor: &Client, coin: &str, hour: i64) -> Result<Fetched> {
    let mut got = vendor.hour(coin, hour);
    for k in 1..3 {
        if got.is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(2 * k));
        got = vendor.hour(coin, hour);
    }
    got
}
