//! TK-1108: the per-lot index of the event kernel (`kernel::replay_ev`), derived from the stored ticks (`LotIdx::build`) when a table is read from `xtable.bin`; the mapped table (`xtable.xm`,
//! `table_map.rs`) stores it and its arrays are slices of the mapped file. What `build` computes is part of that file's identity: its fingerprint is in the file header (`table_map::idx_print`).
//!
//! A lot's stored ticks fall into segments: a head (the first tick, or an R / T tick) followed by A ticks (strictly falling prices). Per segment the index keeps the head price, the lowest price
//! (the last tick), the running maximum in force (`rb`: the price of the latest R head, `p0` before the first), the depth `rb − min` and two small block hierarchies that answer «the first
//! segment from here whose lowest price is at or below x» / «whose depth is at least d» in a few dozen comparisons. The R heads have strictly rising prices, so «the first R head above a take
//! level» is a binary search.

use super::table::{Col, Lot, XTick, K_R, K_T};

const B: usize = 16;

/// Block minima over a base array (blocks of 16, then of 256).
#[derive(Clone, Debug, Default)]
pub struct Hier {
    l1: Col<i64>,
    l2: Col<i64>,
}

impl Hier {
    pub fn build(l0: &[i64]) -> Hier {
        let l1: Vec<i64> = l0
            .chunks(B)
            .map(|c| c.iter().copied().min().unwrap_or(i64::MAX))
            .collect();
        let l2: Vec<i64> = l1
            .chunks(B)
            .map(|c| c.iter().copied().min().unwrap_or(i64::MAX))
            .collect();
        Hier {
            l1: l1.into(),
            l2: l2.into(),
        }
    }

    /// The two block levels (what the mapped table stores).
    pub(super) fn parts(&self) -> (&Col<i64>, &Col<i64>) {
        (&self.l1, &self.l2)
    }

    /// From stored levels.
    pub(super) fn from_parts(l1: Col<i64>, l2: Col<i64>) -> Hier {
        Hier { l1, l2 }
    }

    /// The first index `i` in `k0..lim` with `l0[i] ≤ x`.
    #[inline]
    pub fn first_le(&self, l0: &[i64], k0: usize, lim: usize, x: i64) -> Option<usize> {
        let n = lim.min(l0.len());
        let mut i = k0;
        while i < n {
            if i.is_multiple_of(B * B) && i + B * B <= n && self.l2[i / (B * B)] > x {
                i += B * B;
                continue;
            }
            if i.is_multiple_of(B) && i + B <= n && self.l1[i / B] > x {
                i += B;
                continue;
            }
            if l0[i] <= x {
                return Some(i);
            }
            i += 1;
        }
        None
    }
}

pub const NO_ORD: u32 = u32::MAX;

#[derive(Clone, Debug, Default)]
pub struct LotIdx {
    /// Local tick index of each segment head.
    pub hd: Col<u32>,
    /// Price of the head, the lowest price of the segment, the running maximum in force at the segment, minus the depth.
    pub hp: Col<i64>,
    pub smin: Col<i64>,
    pub rb: Col<i64>,
    pub nd: Col<i64>,
    pub h_smin: Hier,
    pub h_nd: Hier,
    /// Ordinals and prices of the R heads (prices strictly rising).
    pub rord: Col<u32>,
    pub rp: Col<i64>,
    /// The same R heads as `(price, head ordinal)` pairs in one array: a search over the prices reads the ordinal from the line it ended on (rung 9).
    pub rpo: Col<(i64, i32)>,
    /// Ordinal of the T head (the first touch of the level), `NO_ORD` — none.
    pub t_ord: u32,
}

impl LotIdx {
    pub fn build(lot: &Lot, ticks: &[XTick]) -> LotIdx {
        let mut ix = LotIdx {
            t_ord: NO_ORD,
            ..LotIdx::default()
        };
        if ticks.is_empty() {
            return ix;
        }
        let (mut hd, mut hp, mut smin_v, mut rb_v, mut nd) = (
            Vec::<u32>::new(),
            Vec::<i64>::new(),
            Vec::<i64>::new(),
            Vec::<i64>::new(),
            Vec::<i64>::new(),
        );
        let (mut rord, mut rp, mut rpo) = (
            Vec::<u32>::new(),
            Vec::<i64>::new(),
            Vec::<(i64, i32)>::new(),
        );
        for (i, t) in ticks.iter().enumerate() {
            if i == 0 || t.kind & (K_R | K_T) != 0 {
                hd.push(i as u32);
            }
        }
        let nh = hd.len();
        for k in 0..nh {
            let h = hd[k] as usize;
            let end = if k + 1 < nh {
                hd[k + 1] as usize
            } else {
                ticks.len()
            };
            let t = &ticks[h];
            let rb = if t.kind & K_R != 0 {
                t.p
            } else if k == 0 {
                lot.p0
            } else {
                rb_v[k - 1]
            };
            let smin = ticks[end - 1].p;
            hp.push(t.p);
            smin_v.push(smin);
            rb_v.push(rb);
            nd.push(smin - rb);
            if t.kind & K_R != 0 {
                rord.push(k as u32);
                rp.push(t.p);
                rpo.push((t.p, k as i32));
            }
            if t.kind & K_T != 0 && ix.t_ord == NO_ORD {
                ix.t_ord = k as u32;
            }
        }
        ix.h_smin = Hier::build(&smin_v);
        ix.h_nd = Hier::build(&nd);
        ix.hd = hd.into();
        ix.hp = hp.into();
        ix.smin = smin_v.into();
        ix.rb = rb_v.into();
        ix.nd = nd.into();
        ix.rord = rord.into();
        ix.rp = rp.into();
        ix.rpo = rpo.into();
        ix
    }
}
