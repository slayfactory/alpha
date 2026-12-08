//! State-free null and baseline policies (amendment 8 §6): the action at a decision point depends on the point only, never on
//! the session's own state. They run on the same engine and the same dense starts as the learned policy.

#![allow(clippy::needless_range_loop)]

use super::{
    Act, Exec, Ord2, DIMS, EXPO_GRID, FLAT_ACT, HOLD_USD, N_DIM, N_PRED, RULE_CAP_USD, RULE_LEV,
};
use crate::pump::label::FEE;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Rule {
    /// One unit ($1,500) long (PS-1251 §8a).
    Hold,
    /// ± cap, market, leverage 3.
    Long,
    Short,
    /// Sign / minus sign of the 5-minute return.
    Mom,
    Mr,
    /// Sign of the median 60-minute move when it beats the round-trip taker cost, else flat.
    GreedyMedian,
    /// Keyed random draws from the learned policy's per-hour marginals.
    Rnd(u64),
}

/// Columns of the market predictions (`mpreds.bin`, kb/task/TK-965/mlabels-sanity.md): U_5m, D_5m, U_60m, D_60m (each q 0.1 /
/// 0.5 / 0.9), U_nd q50, U_nd q90, D_nd q50, D_nd q90, S_1, S_2, S_4. Only greedy-median reads them: the median 60-minute move
/// = U_60m q50 − D_60m q50 (the market models have no R_h model).
pub const COL_U60_Q50: usize = 7;
pub const COL_D60_Q50: usize = 10;
const _: () = assert!(COL_D60_Q50 < N_PRED);

fn splitmix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Keyed draw in [0, 1): splitmix64 over (seed, decision point, tag).
pub fn keyed_unif(seed: u64, d: u64, tag: u64) -> f64 {
    let z = splitmix(
        splitmix(seed ^ 0xA076_1D64_78BD_642F)
            .wrapping_add(d)
            .wrapping_mul(0xE703_7ED1_A0B4_28DB)
            ^ tag,
    );
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// Per-hour marginal distribution of every action dimension (cumulative, for inverse-CDF draws).
pub struct Marginals {
    pub hours: Vec<[Vec<f32>; N_DIM]>,
}

impl Marginals {
    /// usage[hour][dim][option] = how many greedy sessions used the option in that hour.
    pub fn from_usage(usage: &[[Vec<u64>; N_DIM]]) -> Self {
        let hours = usage
            .iter()
            .map(|h| {
                let mut out: [Vec<f32>; N_DIM] = Default::default();
                for d in 0..N_DIM {
                    let tot: u64 = h[d].iter().sum();
                    let mut acc = 0.0f32;
                    out[d] = if tot == 0 {
                        // nothing was recorded (before the first round): the flat action
                        (0..DIMS[d])
                            .map(|k| if k >= FLAT_ACT[d] as usize { 1.0 } else { 0.0 })
                            .collect()
                    } else {
                        h[d].iter()
                            .map(|&c| {
                                acc += c as f32 / tot as f32;
                                acc
                            })
                            .collect()
                    };
                }
                out
            })
            .collect();
        Marginals { hours }
    }
}

/// The action of `rule` at decision point d. `ret5` = the 5-minute return feature, `pred` = the 19 market predictions of the
/// point, `sig` = σ5 (price fraction), `hour` = hour index of the point.
pub fn rule_action(
    rule: Rule,
    d: usize,
    ret5: f32,
    pred: &[f32],
    sig: f64,
    hour: usize,
    marg: Option<&Marginals>,
) -> Act {
    let mk = |target: f64| Act {
        target_usd: target,
        exec: Exec::Market,
        lev: RULE_LEV,
        stop: Ord2::None,
        take: Ord2::None,
        keep_size: true,
    };
    match rule {
        Rule::Hold => mk(HOLD_USD),
        Rule::Long => mk(RULE_CAP_USD),
        Rule::Short => mk(-RULE_CAP_USD),
        Rule::Mom | Rule::Mr => {
            if !ret5.is_finite() || ret5 == 0.0 {
                // no signal: the target is flat
                return mk(0.0);
            }
            let s = if ret5 > 0.0 { 1.0 } else { -1.0 };
            mk(if rule == Rule::Mom { s } else { -s } * RULE_CAP_USD)
        }
        Rule::GreedyMedian => {
            let (u, dn) = (pred[COL_U60_Q50], pred[COL_D60_Q50]);
            if !u.is_finite() || !dn.is_finite() {
                return mk(0.0);
            }
            let mv = (u - dn) as f64;
            let cost = 2.0 * FEE / sig;
            if mv.abs() > cost {
                mk(mv.signum() * RULE_CAP_USD)
            } else {
                mk(0.0)
            }
        }
        Rule::Rnd(seed) => {
            let marg = marg.expect("RND needs the marginals");
            let h = hour.min(marg.hours.len() - 1);
            let mut a = [0u8; N_DIM];
            for dim in 0..N_DIM {
                let cdf = &marg.hours[h][dim];
                let u = keyed_unif(seed, d as u64, dim as u64 + 1) as f32;
                a[dim] = cdf.partition_point(|&c| c <= u).min(cdf.len() - 1) as u8;
            }
            super::decode(&a)
        }
    }
}

/// Exposure value of the exposure grid index (for reports).
pub fn expo_of(idx: u8) -> f64 {
    EXPO_GRID[idx as usize]
}
