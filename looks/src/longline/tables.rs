//! The months of a row of trades (`still.rs`).

use crate::fastturn::money::Stats;

pub(super) fn months(s: &Stats) -> String {
    let v: Vec<String> = s
        .months
        .iter()
        .map(|(m, x)| format!("{}:{x:.0}", m % 100))
        .collect();
    v.join(" ")
}
