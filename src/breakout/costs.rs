//! Leg fees for the breakout engine (moved from the removed `lob::costs`, TK-981).
//!
//! Per-leg fee: maker 0.014 % / taker 0.035 % minus a 10 % rebate (В-63, the
//! owner's account terms 2026-09-18). Values unchanged from `lob::costs`.

/// Maker fee, bps: 0.014 % (В-63).
pub const MAKER_FEE_BPS: f64 = 1.4;

/// Taker fee, bps: 0.035 % (В-63).
pub const TAKER_FEE_BPS: f64 = 3.5;

/// Fee rebate share: 10 % of the fee paid, applied to every leg.
pub const FEE_REBATE_SHARE: f64 = 0.10;

/// Effective fee of one leg after the rebate, bps: maker 1.26, taker 3.15.
pub fn leg_fee_bps(taker: bool) -> f64 {
    (if taker { TAKER_FEE_BPS } else { MAKER_FEE_BPS }) * (1.0 - FEE_REBATE_SHARE)
}
