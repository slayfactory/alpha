//! TK-1125 (В-393): the counting of a book at any money setting. `alpha-look assembly --site` writes a book's feed (every order of
//! grid 0 with what prices its fill, take and exit at any size) and counts with [`count::deal`]; the site's page runs the same code
//! as wasm ([`wasm`]). No file, thread or clock here.

pub mod book;
pub mod brake;
pub mod cap;
pub mod count;
pub mod feed;
pub mod wasm;

/// The deposit a book is studied from, $.
pub const DEPOSIT: f64 = 500.0;
/// The fees, shares of the notional.
pub const MAKER: f64 = 1.4e-4;
pub const TAKER: f64 = 3.5e-4;

#[cfg(test)]
mod tests;
