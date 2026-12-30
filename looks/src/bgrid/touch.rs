//! The touch test (`bounce-grid.md`): live's orders the strict rule left unfilled although the price stood exactly at them after their
//! arrival; the takers' $ at that price, the $ resting there ahead of us in the stored book, and live's row under three rules.
//! A touch fill takes its exit from the near limit's lot on the same blow (no engine runs): the entry moves to live's price.

use std::collections::HashMap;

use super::load::Part;

#[cfg(test)]
mod tests;

pub(super) type Lots<'a> = HashMap<(u32, &'a str, i8, i64), &'a Part>;
