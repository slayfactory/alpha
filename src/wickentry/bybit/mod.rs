//! TK-1125, H-507 / PS-1513 + PS-1516: the same frozen rule on Bybit's own prints, taken from our paid vendor's recording. The blind stage: `universe` (the contracts both venues list and the vendor holds),
//! `gate` (a held public day against the vendor's hours), `estimate` (what a pass will ask), `fetch` (the hours the hourly candles ask for; the blows, the days the contexts need written as `.tk`, the minutes held
//! against Bybit's one-minute candles), `blind` (the counts after the engine pass). `price` is the exit price rule of the protocol, for the read after the word is due. No money is read or printed anywhere here.

pub mod blind;
pub mod candles;
pub mod coin;
pub mod fetch;
pub mod gate;
pub mod hours;
pub mod http;
pub mod price;
pub mod reader;
pub mod scan;
pub mod universe;
pub mod vendor;

use anyhow::Result;

#[derive(clap::Subcommand, Debug)]
pub enum BybitCmd {
    /// the crypto contracts both venues list and the vendor holds
    Universe(universe::UniverseArgs),
    /// a held public coin-day against the vendor's hours
    Gate(gate::GateArgs),
    /// hours, files, GB and minutes a pass will ask
    Estimate(fetch::EstimateArgs),
    /// the asked hours of every contract: blows, days kept, contexts, holes
    Fetch(fetch::FetchArgs),
    /// the blind table
    Blind(blind::BlindArgs),
    /// the exit price of a run's lots by the protocol's rule
    Price(price::PriceArgs),
}

pub fn run(cmd: BybitCmd) -> Result<()> {
    match cmd {
        BybitCmd::Universe(a) => universe::run(&a),
        BybitCmd::Gate(a) => gate::run(&a),
        BybitCmd::Estimate(a) => fetch::estimate(&a),
        BybitCmd::Fetch(a) => fetch::run(&a),
        BybitCmd::Blind(a) => blind::run(&a),
        BybitCmd::Price(a) => price::run(&a),
    }
}

#[cfg(test)]
mod tests;
