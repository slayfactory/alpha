//! The tape slicer of the entry engines is the walker's (`src/wickwalk/tape.rs`: the Python rules of `coin_fit.CoinTape.slice` and the `.tk` day reader). It was a byte-for-byte copy while the walker was on another branch; both are on master, so the copy is one re-export.

pub use crate::wickwalk::tape::{
    extend_last_day_to_month, last_readable_day, tick_of, CoinTape, Slice, DAY0, DAY1, DAY_MS, ROOT,
};
