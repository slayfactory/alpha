//! The blow of a print, as `book::newdays` reads it.

use super::features::last_at;
use super::features::WIN_MS;
use crate::wickwalk::num::f64_from_i64;

/// Whether a print of `[from, to)` stands `pct` % or more from the last print 1 s before it.
pub(crate) fn blew(t: &[i64], p: &[i64], from: i64, to: i64, pct: f64) -> bool {
    let (a, b) = (
        t.partition_point(|&x| x < from),
        t.partition_point(|&x| x < to),
    );
    (a..b).any(|k| {
        let (Some(&at), Some(&price)) = (t.get(k), p.get(k)) else {
            return false;
        };
        last_at(t, at - WIN_MS)
            .and_then(|q| p.get(q))
            .is_some_and(|&was| {
                (f64_from_i64(price) / f64_from_i64(was) - 1.0).abs() * 100.0 >= pct - 1e-9
            })
    })
}
