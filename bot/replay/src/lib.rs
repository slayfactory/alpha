//! M8 (TK-1129, `kb/task/TK-1129/contract.md`): the bot's core over the stored tape, and its sends, refusals, fills and exits beside the
//! engine's. [`drive`] runs one coin, [`rows`] holds the table and the differences, [`engine`] makes the engine's side of it, [`tape`] reads;
//! [`live`] sets the dry run's record beside them; [`sticks`] counts how late an order would have reached the variant C's sticks;
//! [`road`] sets the live record beside the exchange's stamps; [`dummies`] reads the exchange's wait off the dummy orders.

pub mod beside;
pub mod drive;
pub mod dummies;
pub mod engine;
pub mod grid;
pub mod live;
pub mod quiet;
pub mod road;
pub mod rows;
pub mod spoil;
pub mod sticks;
pub mod tape;
pub mod troubles;

use alpha_bot::types::{Out, Timed};

pub use alpha_bot::main_loop::Core;

/// Sends nothing: the path from the store to the table without the bot.
pub struct Stub;

impl Core for Stub {
    fn on(&mut self, _: Timed, _: &mut Out) {}
}
