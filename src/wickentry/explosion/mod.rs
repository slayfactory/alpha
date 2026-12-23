//! TK-1125, H-533 (PS-1541), «an explosion on the scale of minutes»: the entry along with it by a resting limit on the pullback. Owner: «а че мы ниче не придумали на резкий проброс или взрывной рост? на примере power 7 декабря».
//!
//! `explosion events` is the one pass over the tick store (`detect` the events, `sim` the orders and exits), `explosion blind` the counts of the page's point 1. Page: `kb/task/TK-1125/explosion-draft.md`.

pub mod blind;
pub mod days;
pub mod detect;
pub mod dump;
pub mod read;
pub mod run;
pub mod sim;
pub mod stats;
pub mod tables;

use anyhow::Result;

#[derive(clap::Subcommand, Debug)]
pub enum Cmd {
    /// the events, their orders, lots and exits
    Events(run::EventArgs),
    /// the counts and the standard errors, no mean
    Blind(blind::BlindArgs),
    /// the tables of points 2 to 5
    Tables(tables::TableArgs),
    /// the tape of one coin between two times
    Dump(dump::DumpArgs),
}

pub fn run(cmd: &Cmd) -> Result<()> {
    match cmd {
        Cmd::Events(a) => run::run(a),
        Cmd::Blind(a) => blind::run(a),
        Cmd::Tables(a) => tables::run(a),
        Cmd::Dump(a) => dump::run(a),
    }
}

#[cfg(test)]
mod tests;
