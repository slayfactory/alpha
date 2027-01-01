//! TK-1129 (В-406): the core of the live bot. The rule is `kb/task/TK-1125/spec.md` (section 16A where the bot differs from the backtest),
//! the borders of the modules are `kb/task/TK-1129/contract.md`.
//!
//! The core is one state machine: [`types::Timed`] events in, [`types::Out`] orders out. It never reads a clock, a file or a socket, and after the
//! warm-up it does not allocate. The same code runs on the stored tape (`bot/replay`) and on the exchange.

pub mod bars;
pub mod blow;
pub mod coin;

pub mod exits;
pub mod main_loop;
pub mod quiet;
pub mod sim;
pub mod size;
pub mod types;
