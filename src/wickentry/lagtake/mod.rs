//! TK-1125, H-512 / PS-1522 with Amendment 1: take Bybit's old price while Binance is already gone, give it back when the gap has closed.
//! `alpha-wickentry lagtake run|blind|look`; rules: `kb/task/TK-1125/bybit-late-draft.md`, note: `kb/task/TK-1125/bybit-late.md`.
//! Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят».
//!
//! Layers: `sim` (the trade on made-up or real prints: trigger, fill, exits, one order a coin and side; no file, no clock), `data` (the tick
//! store, the vendor's trade files with their receive time), `pass` (coin by coin over 13 - 30 November), `report` (the blind counts and the look).

// prices and $ are research floats; indexes come from partition points and loops over the same vectors
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::indexing_slicing
)]

pub mod data;
pub mod okx;
pub mod pass;
pub mod report;
pub mod sim;
pub mod size;

#[cfg(test)]
mod tests;

use anyhow::Result;
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum LagCmd {
    /// every trigger of 13 - 30 November in every cell: orders, fills and exits into `trades.tsv`; prints no $ and no net %
    Run(pass::Args),
    /// the blind counts from `trades.tsv`: triggers, fills, lateness, the sd of the net % with its mean hidden, the floor
    Blind(report::Args),
    /// the look: $ and net % (a look, no word)
    Look(report::Args),
    /// H-515, PS-1525 + PS-1527: October's blind step on OKX (fills, size, who went to whom, spread)
    Size(size::Args),
}

pub fn run(cmd: &LagCmd) -> Result<()> {
    match cmd {
        LagCmd::Run(a) => pass::run(a),
        LagCmd::Blind(a) => report::blind(a),
        LagCmd::Look(a) => report::look(a),
        LagCmd::Size(a) => size::run(a),
    }
}
