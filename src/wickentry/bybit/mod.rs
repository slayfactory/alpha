//! TK-1125, H-507 / PS-1513: the same frozen rule on Bybit's own prints. The blind stage: `universe` (the contracts both venues list), `gate` (one coin-day read back), `fetch` (the days the hourly candles ask for,
//! streamed; the blows found, the days the contexts need written as `.tk`, the contexts), `blind` (the counts after the engine pass). `price` is the exit price rule of the protocol, for the read after the word is
//! due. No money is read or printed anywhere here.

pub mod blind;
pub mod candles;
pub mod fetch;
pub mod http;
pub mod price;
pub mod reader;
pub mod scan;
pub mod universe;

use anyhow::Result;

#[derive(clap::Subcommand, Debug)]
pub enum BybitCmd {
    /// the crypto contracts both venues list
    Universe(universe::UniverseArgs),
    /// one coin-day fetched, written to a store and read back
    Gate(fetch::GateArgs),
    /// the asked days of every contract: blows, days kept, contexts
    Fetch(fetch::FetchArgs),
    /// the blind table
    Blind(blind::BlindArgs),
    /// the exit price of a run's lots by the protocol's rule
    Price(price::PriceArgs),
}

pub fn run(cmd: BybitCmd) -> Result<()> {
    match cmd {
        BybitCmd::Universe(a) => universe::run(&a),
        BybitCmd::Gate(a) => fetch::gate(&a),
        BybitCmd::Fetch(a) => fetch::run(&a),
        BybitCmd::Blind(a) => blind::run(&a),
        BybitCmd::Price(a) => price::run(&a),
    }
}

#[cfg(test)]
mod tests;
