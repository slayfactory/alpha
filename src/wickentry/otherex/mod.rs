//! TK-1125, PS-1517 (amends PS-1500 / PS-1502): did Bybit move too when Binance had its blow - the marks of every order of the live cell, one test, two rows.
//! `alpha-wickentry other events|...`; note `kb/task/TK-1125/other-exchange.md`.
//! Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом».

// counts of orders and lots (under 2^52) are turned into means and shares of a report
#![allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]

pub mod blind;
pub mod data;
pub mod deposit;
pub mod events;
pub mod late;
pub mod marks;
pub mod names;
pub mod pass;
pub mod quotes;
pub mod read;
pub mod table;

use anyhow::Result;
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum OtherCmd {
    /// the orders, lots and events of cell 1504 from the stored base, and the gate on the stored money
    Events(events::Args),
    /// the two print series of every event and its marks: Binance from the tick store, Bybit from the vendor's hour files
    Mark(pass::Args),
    /// the blind counts of PS-1517 from the marks: no money
    Blind(blind::Args),
    /// H-509: Bybit's book at the late blows (counts, no money)
    Quotes(quotes::Args),
    /// H-513: which exchange is the latest in Binance's burst (counts, no money)
    Late(late::Args),
    /// the one test, the rule's row, the 90 % row and the rows beside
    Read(read::Args),
}

pub fn run(cmd: &OtherCmd) -> Result<()> {
    match cmd {
        OtherCmd::Events(a) => events::run(a),
        OtherCmd::Mark(a) => pass::run(a),
        OtherCmd::Blind(a) => blind::run(a),
        OtherCmd::Read(a) => read::run(a),
        OtherCmd::Quotes(a) => quotes::run(a),
        OtherCmd::Late(a) => late::run(a),
    }
}
