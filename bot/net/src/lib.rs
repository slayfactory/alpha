//! The bot's connections (TK-1129): [`conn`] one WebSocket over TLS read and written from one thread without allocating, [`record`] the
//! TLS records under it, [`ws`] the frames, [`http`] plain HTTPS requests on the side, [`clock`] the clocks,
//! [`skew`] the exchange's time when it refuses ours, [`addr`] names resolved once and kept. Moved out of `bot/live`
//! so that the feed, the orders and the safety program use one code.

pub mod addr;
pub mod clock;
pub mod conn;
pub mod http;
pub mod probe;
pub mod record;
pub mod skew;
pub mod ws;
