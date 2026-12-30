//! `alpha-wickentry book meta features|model` (TK-1125, PS-1498 amended by PS-1499): the second model over the blows. Note: `kb/task/TK-1125/meta-label.md`.
//! Owner: «а че ты концепции лопеса де прадо и прочих ивент дривенов не разбираешь?» · «не только де прадо возьми».
//!
//! `features` reads the fills and the orders of a run and the tick store and writes the feature table and the gate tables; no result column is read.
//! `model` joins the real prices of `book walk`, prints the planted check and then reads the model.

pub(crate) mod calm;
#[cfg(test)]
mod calm_tests;
mod features;
#[cfg(test)]
mod tests;

use crate::wickentry::tape::DAY_MS;
use crate::wickwalk::num::f64_from_i64;
use anyhow::Context;

use std::fmt::Write as _;

/// Days of the store's clock as a number for the blocks.
fn day_of(t: i64) -> f64 {
    f64_from_i64(t.div_euclid(DAY_MS))
}
