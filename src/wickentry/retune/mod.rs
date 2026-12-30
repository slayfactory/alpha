//! TK-1125 retune (SPEC v4): the joint re-tune of the base cell `ctrl-live-onepos` over 20 axes.
//!
//! * `sobol`: the randomised Sobol sequence of the crossed screening design;
//! * `axes`: the axes file, the cells (level vectors -> base strings), the cell file, the generators of stage 1, the pilot, the controls and the one-at-a-time profiles;
//! * `book`: the account book — positions, lots and the open-notional events reduced to one row per (cell, phase, calendar block), the definitions of `wickwalk::calmonth`;
//! * `driver`: `alpha-wickentry retune run` — the windows' tape decoded once, the filter once per setting, every cell streamed into the book, the tape guard.
//!
//! `kb/task/TK-1125/retune/book-schema.md` is the output schema; `kb/task/TK-1125/retune/README.md` the record of the runs.

pub mod axes;
pub mod barsdump;
pub mod book;
pub mod driver;
pub mod lotdrop;
pub mod margin;
pub mod overlay;
pub mod risk;
pub mod rr_tables;
pub mod stageclock;

#[cfg(test)]
mod barsdump_tests;
#[cfg(test)]
mod lotdrop_tests;
#[cfg(test)]
mod margin_tests;
#[cfg(test)]
mod pool_tests;
#[cfg(test)]
mod risk_tests;
#[cfg(test)]
mod tests;
