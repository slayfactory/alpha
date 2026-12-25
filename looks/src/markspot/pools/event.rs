//! The price after a swap, out of the pool's own event.

use super::{Kind, Pool};

/// `Swap` of a PancakeSwap v3 pool.
pub const V3: &str = "0x19b47279256b2a23a1665c810c8d55a1758940ee09377d4f8d26497a3577dc83";
/// `Swap` of a Uniswap v3 pool: the same third word as PancakeSwap's.
pub const UNI3: &str = "0xc42079f94a6350d7e6235f29174924f928cc2ac818eb64fed8004e115fbcca67";
/// `Sync` of a v2 pair.
pub const SYNC: &str = "0x1c411e9a96e071241c2f21f7726b17ae89e3cab4c78be50e062b03a9fffbbad1";
/// `Swap` of PancakeSwap Infinity's CL pool manager; the pool's id is the first topic after it.
pub const INFINITY: &str = "0x04206ad2b7c0f463bff3dd4f33c5735b0f2957a351e4f79763a4fa9e775dd237";

/// The `n`-th 32-byte word of an event's data as a number (an unsigned one).
pub fn word(data: &str, n: usize) -> Option<f64> {
    let hex = data.strip_prefix("0x")?;
    let w = hex.get(n * 64..(n + 1) * 64)?;
    w.chars()
        .try_fold(0.0, |v, c| Some(v * 16.0 + f64::from(c.to_digit(16)?)))
}

/// Is the token the pool's first one: a pool orders its two by address.
pub fn is_token0(pool: &Pool) -> bool {
    pool.token.to_ascii_lowercase() < pool.quote.to_ascii_lowercase()
}

/// The token's price in the quote after the event; `None`: not a price event of this pool. Both have 18 decimals.
pub fn price(pool: &Pool, address: &str, topics: &[&str], data: &str) -> Option<f64> {
    let kind = *topics.first()?;
    let ours = match pool.kind {
        Kind::V2 => kind == SYNC && address.eq_ignore_ascii_case(pool.id),
        Kind::V3 => (kind == V3 || kind == UNI3) && address.eq_ignore_ascii_case(pool.id),
        Kind::Infinity => {
            kind == INFINITY
                && topics
                    .get(1)
                    .is_some_and(|t| t.eq_ignore_ascii_case(pool.id))
        }
    };
    if !ours {
        return None;
    }
    // token1 for one token0
    let p = match pool.kind {
        Kind::V2 => word(data, 1)? / word(data, 0)?,
        // amount0, amount1, sqrtPriceX96, ...
        Kind::V3 | Kind::Infinity => (word(data, 2)? / 2f64.powi(96)).powi(2),
    };
    let p = if is_token0(pool) { p } else { 1.0 / p };
    (p.is_finite() && p > 0.0).then_some(p)
}

/// The `n`-th word as the size of a signed amount (its low 16 bytes: no amount of these tokens is over 2^127).
pub fn size(data: &str, n: usize) -> Option<f64> {
    let at = 2 + n * 64;
    let negative = u8::from_str_radix(data.get(at..at + 1)?, 16).ok()? >= 8;
    let low = u128::from_str_radix(data.get(at + 32..at + 64)?, 16).ok()?;
    Some(if negative { low.wrapping_neg() } else { low } as f64)
}

/// What a swap of a concentrated-liquidity pool moved: (the token, the quote). A v2 `Sync` tells no amounts.
pub fn amounts(pool: &Pool, data: &str) -> Option<(f64, f64)> {
    if pool.kind == Kind::V2 {
        return None;
    }
    let (a, b) = (size(data, 0)?, size(data, 1)?);
    let (token, quote) = if is_token0(pool) { (a, b) } else { (b, a) };
    (token > 0.0 && quote > 0.0).then_some((token, quote))
}
