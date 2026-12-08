//! TK-965 amendment 8 (PS-1258): the learned policy over every lever. A branching dueling double DQN trained strictly forward
//! on rollouts over the decision points, evaluated densely (one greedy session from EVERY decision point, exact merging of
//! sessions with identical state), nulls on the same engine.
//!
//! * `env`   — the exact session engine: position, leverage / isolated margin / liquidation on mark, resting limit / stop /
//!   take (fixed or trailing), book-walk market fills, queue-aware maker fills, funding, death = Binance isolated liquidation on the mark (amendment 12; a fresh $1,500 wallet per life).
//! * `gemm`, `net` — f32 AVX2 kernels and the network.
//! * `sweep` — the lockstep sweep over decision points: evaluation classes, merging, rollouts, replay, update rounds.
//! * `rules` — state-free null policies (HOLD, LONG, SHORT, MOM, MR, greedy-median, keyed RND).
//!
//! Every grid, count and rate that the protocol fixes is a constant in this file (the critic may amend details).

pub mod env;
pub mod gemm;
pub mod net;
pub mod rules;
pub mod run;
pub mod sweep;

#[cfg(test)]
mod tests;

// ───────────────────────────── protocol constants (PS-1258) ─────────────────────────────

/// Account capital (a constant: the critic may change the starting capital; isolated margin = notional / L must stay ≤ it).
pub const CAPITAL_USD: f64 = 1500.0;
/// Position limit (owner 08.12): the notional of exposure 1.0 and the largest position the policy can ask for.
pub const BOUND_USD: f64 = 5000.0;
/// Exchange brackets of FIGHTUSDT (Binance, 08.12): (notional up to $, max leverage, maintenance rate, cumulative amount $).
pub const TIERS: [(f64, u32, f64, f64); 3] = [
    (5_000.0, 20, 0.025, 0.0),
    (10_000.0, 10, 0.05, 125.0),
    (50_000.0, 5, 0.10, 625.0),
];
/// A position placed at a bracket's limit may exceed it by the slippage of its fill: tolerance of the bracket lookup.
pub const TIER_TOL: f64 = 1.005;
/// The largest leverage of the first bracket (normalisation of the leverage observation).
pub const L_MAX: u32 = TIERS[0].1;

/// (max leverage, maintenance rate, cumulative amount) of the bracket of a position notional.
pub fn tier(notional: f64) -> (u32, f64, f64) {
    for &(hi, l, mm, cum) in &TIERS {
        if notional <= hi * TIER_TOL {
            return (l, mm, cum);
        }
    }
    let t = TIERS[TIERS.len() - 1];
    (t.1, t.2, t.3)
}

/// Scale of the drawdown observation: the life's drawdown from its peak / $300 (amendment 12: no drawdown death).
pub const DD_SCALE_USD: f64 = 300.0;
/// Minimum order notional (exchange): a smaller change of exposure is no order.
pub const MIN_ORDER_USD: f64 = 5.0;
/// Position size of the HOLD rule (PS-1251 §8a) and the cap of the other rules.
pub const HOLD_USD: f64 = 1500.0;
pub const RULE_CAP_USD: f64 = 4500.0;
pub const RULE_LEV: u32 = 3;

/// Leverage grid (each ≤ the first bracket's maximum).
pub const LEV_GRID: [u32; 6] = [1, 2, 3, 5, 10, 20];
pub const N_LEV: usize = LEV_GRID.len();
const _: () = assert!(LEV_GRID[N_LEV - 1] <= L_MAX);
/// Target exposure as a share of BOUND_USD (21 levels).
pub const EXPO_GRID: [f64; 21] = [
    -1.0, -0.75, -0.5, -0.375, -0.25, -0.1875, -0.125, -0.0625, -0.03125, -0.015625, 0.0, 0.015625,
    0.03125, 0.0625, 0.125, 0.1875, 0.25, 0.375, 0.5, 0.75, 1.0,
];
pub const EXPO_ZERO: usize = 10;
/// Offsets of a resting limit from p0 in σ5 (11 values).
pub const DELTA_GRID: [f64; 11] = [0.02, 0.05, 0.1, 0.2, 0.35, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0];
/// Stop / take distances from p0 in σ5 (12 values; "none" and "keep" are separate options).
pub const DIST_GRID: [f64; 12] = [0.1, 0.2, 0.35, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0];

/// Action dimensions: exposure, execution (0 market, 1..=11 limit δ, 12 keep), leverage, stop, take
/// (0 keep, 1 none, 2 + 2·dist + trail).
pub const N_DIM: usize = 5;
pub const DIMS: [usize; N_DIM] = [21, 13, N_LEV, 26, 26];
pub const EXEC_KEEP: usize = 12;
pub const N_ADV: usize = DIMS[0] + DIMS[1] + DIMS[2] + DIMS[3] + DIMS[4];
pub const N_OUT_PAD: usize = (N_ADV + 1).div_ceil(16) * 16;
pub const HID: usize = 128;
/// Observation: 19 market predictions + 4 context values + own state.
pub const N_PRED: usize = 19;
pub const N_MKT: usize = N_PRED + 4;
pub const N_OWN: usize = 11;
pub const N_IN: usize = N_MKT + N_OWN;

// learning (amendment 8 §3–§4, critic F4)
pub const LR: f32 = 1e-3;
pub const EPS_EXPLORE: f64 = 0.2;
pub const K_ROLL: usize = 64;
pub const ROLL_LEN: usize = 32;
pub const RESERVOIR: usize = 64;
pub const BATCH: usize = 4096;
/// Reference states of the RVI value f (amendment 11): sampled from the transitions closed before the round, per round.
pub const REF_STATES: usize = 4096;
pub const MIN_STEPS: usize = 100;
pub const ROUND_POINTS: usize = 200;
pub const ROUND_GAP_NS: i64 = 30 * 60 * 1_000_000_000;
pub const SEEDS: [u64; 5] = [965, 966, 967, 968, 969];

/// A decoded action.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Exec {
    Market,
    /// Resting limit at this offset (σ5) on the passive side.
    Limit(f64),
    Keep,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ord2 {
    Keep,
    None,
    /// Distance (σ5) from p0, trailing.
    New(f64, bool),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Act {
    /// Signed target notional ($) of the position.
    pub target_usd: f64,
    pub exec: Exec,
    pub lev: u32,
    pub stop: Ord2,
    pub take: Ord2,
    /// Rules: an open position of the target's sign is held as it is (no re-sizing to the target notional every point).
    pub keep_size: bool,
}

fn ord2(i: u8) -> Ord2 {
    match i {
        0 => Ord2::Keep,
        1 => Ord2::None,
        k => {
            let j = (k - 2) as usize;
            Ord2::New(DIST_GRID[j / 2], j % 2 == 1)
        }
    }
}

pub fn decode(a: &[u8; N_DIM]) -> Act {
    Act {
        target_usd: EXPO_GRID[a[0] as usize] * BOUND_USD,
        exec: match a[1] as usize {
            0 => Exec::Market,
            EXEC_KEEP => Exec::Keep,
            k => Exec::Limit(DELTA_GRID[k - 1]),
        },
        lev: LEV_GRID[a[2] as usize],
        stop: ord2(a[3]),
        take: ord2(a[4]),
        keep_size: false,
    }
}

/// The flat action (no exposure, market, lowest leverage, no stop / take): the policy before the first round.
pub const FLAT_ACT: [u8; N_DIM] = [EXPO_ZERO as u8, 0, 0, 1, 1];
