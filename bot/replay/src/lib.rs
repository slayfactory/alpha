//! M8 (TK-1129, `kb/task/TK-1129/contract.md`): the bot's core over the stored tape, and its sends, refusals, fills and exits beside the
//! engine's. [`drive`] runs one coin, [`rows`] holds the table and the differences, [`engine`] makes the engine's side of it, [`tape`] reads.

pub mod drive;
pub mod engine;
pub mod rows;
pub mod tape;

use alpha_bot::types::{Ns, Out, Timed};

/// The contract's row 9: what the main loop will meet.
pub trait Core {
    /// One event; what it makes is added to `out`, which the caller has cleared.
    fn on(&mut self, ev: &Timed, out: &mut Out);
    /// The time at which a [`alpha_bot::types::Event::Clock`] is wanted.
    fn deadline(&self) -> Option<Ns>;
}

/// Sends nothing: the path from the store to the table, before the main loop exists.
pub struct Stub;

impl Core for Stub {
    fn on(&mut self, _: &Timed, _: &mut Out) {}

    fn deadline(&self) -> Option<Ns> {
        None
    }
}
