//! TK-1125, H-532, protocol PS-1540: where a stick (a blow) ends, asked inside the stick. `alpha-wickentry stick-end paths` - one pass over the tick store writes the prints of every stick;
//! `stick-end read` - step 0 (the way left, the way back, our lots) and step 1 (eight marks against `stop first`, blind to money) from those files alone; `stick-end dump` - raw prints for a check by hand.

pub mod ceiling;
pub mod dump;
pub mod lots;
pub mod marks_table;
pub mod read;
pub mod stick;
pub mod store;

use anyhow::Result;

#[derive(clap::Subcommand, Debug)]
pub enum Cmd {
    /// the one pass over the tick store
    Paths(store::PathArgs),
    /// the tables of steps 0 and 1
    Read(read::ReadArgs),
    /// the raw prints of a coin between two times
    Dump(dump::DumpArgs),
}

pub fn run(cmd: &Cmd) -> Result<()> {
    match cmd {
        Cmd::Paths(a) => store::run(a),
        Cmd::Read(a) => read::run(a),
        Cmd::Dump(a) => dump::run(a),
    }
}

#[cfg(test)]
mod tests;
