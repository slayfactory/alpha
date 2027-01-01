//! A run folder of the bot (`rows-DATE.tsv`, `events-DATE.log`, `minutes-DATE.tsv`, `ticks-DATE.tsv`, `state.txt`) as the page
//! «Бот» reads it. Only whole lines are read: a half written one waits for its end. Nothing is guessed: a line that does not
//! parse is left out.

pub mod chart;
pub mod follow;
pub mod maker;
pub mod report;
pub mod run;
pub mod tape;

pub use report::{report, Days};
pub use run::Run;

#[cfg(test)]
mod tests;
