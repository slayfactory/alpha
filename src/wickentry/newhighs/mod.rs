//! TK-1125, protocol PS-1493 «impulse new highs»: the approach before a blow, the new extreme after it, and why 5 %.
//! `alpha-wickentry new-highs events` — one pass over the tick store: every blow of 2.5 % or more within 1 s by the engine's own rule (`blow.rs`: `ref_print`, `short_of`, `take_quiet`), its causal features, its
//! bounce and new extreme (`events.tsv`), today's order E0 (`blow_fills`, the cell `be` / `bb=2` / `bl=w`), the reproduction against the engine's cell and the compact path of every coin (`paths/<SYM>.bin`).
//! `new-highs entries` — E0, E2 and E3 of every event over the paths (`trades.tsv`). `new-highs tables` — the tables of the protocol from the two files. Nothing of the tape is opened after `events`.

pub mod bound;
pub mod bound_look;
pub mod entries;
pub mod event;
pub mod events;
pub mod liq;
pub mod path;
pub mod repro;
pub mod spot;
pub mod spot_data;
pub mod spot_stats;
pub mod spot_tables;
pub mod stats;
pub mod tables;
pub mod tsv;
pub mod wall;
pub mod wall_stream;
pub mod wall_touch;

use anyhow::Result;

#[derive(clap::Subcommand, Debug)]
pub enum Cmd {
    /// the event table, the counts, the reproduction of the engine's cell and the paths
    Events(events::EventArgs),
    /// E0 / E2 / E3 of every event
    Entries(entries::EntryArgs),
    /// the tables of the protocol
    Tables(tables::TableArgs),
    /// TK-1125, PS-1532: the blows against the exchange's own bound of a market order, from the mark price
    Bound(bound::BoundArgs),
    /// TK-1125, H-534: the hours of the one-second mark stream that hold a blow, kept once
    WallFetch(wall_stream::FetchArgs),
    /// TK-1125, H-534 point 0: the blows against the wall of the second
    Wall(wall::WallArgs),
    /// TK-1125, H-535: the stick against the index
    Spot(spot::SpotArgs),
    /// TK-1125, H-537 step 0: the coin-hours near a wall
    BeforeWallHours(crate::wickentry::beforewall::hours::HoursArgs),
    /// TK-1125, H-537 step 0: the orders before the wall, blind
    BeforeWall(crate::wickentry::beforewall::read::ReadArgs),
    /// H-537 step 1: the stored fills walked to their exits
    BeforeWallExits(crate::wickentry::beforewall::exits::ExitArgs),
    /// H-537 steps 1 - 5: the tables of the lots
    BeforeWallReading(crate::wickentry::beforewall::reading::ReadingArgs),
    /// H-537, second page, step 0: can the order stand there
    BeforeWallStand(crate::wickentry::beforewall::stand::StandArgs),
    /// H-537, second page, step 1: the order held by one account, the lots and the fills for the book walk
    BeforeWallHeld(crate::wickentry::beforewall::held::HeldArgs),
    /// H-537, second page, step 1: the tables over the walked lots
    BeforeWallHeldRead(crate::wickentry::beforewall::heldread::HeldReadArgs),
}

pub fn run(cmd: &Cmd) -> Result<()> {
    match cmd {
        Cmd::Events(a) => events::run(a),
        Cmd::Entries(a) => entries::run(a),
        Cmd::Tables(a) => tables::run(a),
        Cmd::Bound(a) => bound::run(a),
        Cmd::WallFetch(a) => wall_stream::run(a),
        Cmd::Wall(a) => wall::run(a),
        Cmd::Spot(a) => spot::run(a),
        Cmd::BeforeWallHours(a) => crate::wickentry::beforewall::hours::run(a),
        Cmd::BeforeWall(a) => crate::wickentry::beforewall::read::run(a),
        Cmd::BeforeWallExits(a) => crate::wickentry::beforewall::exits::run(a),
        Cmd::BeforeWallReading(a) => crate::wickentry::beforewall::reading::run(a),
        Cmd::BeforeWallStand(a) => crate::wickentry::beforewall::stand::run(a),
        Cmd::BeforeWallHeld(a) => crate::wickentry::beforewall::held::run(a),
        Cmd::BeforeWallHeldRead(a) => crate::wickentry::beforewall::heldread::run(a),
    }
}

#[cfg(test)]
mod tests;
