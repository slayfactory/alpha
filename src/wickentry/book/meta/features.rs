//! What `calm::blew` reads of the features of PS-1498 / PS-1499.

/// The window of the blow, ms (`blow of 4 % in 1 s`).
pub const WIN_MS: i64 = 1_000;

/// The last print at or before `at`.
pub(super) fn last_at(t: &[i64], at: i64) -> Option<usize> {
    t.partition_point(|&x| x <= at).checked_sub(1)
}
