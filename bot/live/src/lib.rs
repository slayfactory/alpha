//! TK-1129 (В-406): the live side of the bot. No key, no signed request, no order: the public trade feed, public REST, the public
//! daily archive. `kb/task/TK-1129/live.md` says what is kept and how much it weighs.
//!
//! Three threads. The first ([`engine`]) reads the sockets, parses, counts each print once, asks the core and pushes records into a
//! ring of fixed size ([`ring`]); after the start it allocates nothing. The disk thread ([`disk`]) writes. The slow one ([`slow`])
//! makes connections, reads `exchangeInfo` and measures the clock's offset against the exchange.

pub mod address;
pub mod away;
pub mod blind;
pub mod core;
pub mod disk;
pub mod drill;
pub mod engine;
pub mod groups;
pub mod ids;
pub mod join;
pub mod line;
pub mod lines;
pub mod live;
pub mod pack;
pub mod parse;
pub mod pick;
pub mod pool;
pub mod preflight;
pub mod prepare;
pub mod ring;
pub mod risk;
pub mod settings;
pub mod slow;
pub mod sound;
pub mod steps;
pub mod trades;
pub mod warm;
pub mod zip;

// the connection code, shared with the orders and the safety program
pub use alpha_bot_net::{clock, conn, http, record, ws};
