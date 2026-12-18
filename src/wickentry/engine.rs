//! The entry engine of one window: the first fill of every rung of the two-sided ladder, the fills taken in the order of their entry print, each one walked once with the base exit (`walk::walk_centre`) and entered in the
//! one-price ledger of the coin (carried across the coin's windows). It is `wick_r3_kernel.gen_r3` (R0's gate cell: the approach-share gate refuses at the fill and drops the rung) and `wick_r2_kernel.gen_candidates_r2`
//! (W10s10: the gate is a mask on the armed seconds, so the engine itself has no gate) in ONE function: with `share_min = 0`, `cap_n = 0`, `reentry = false` the control flow of `gen_r3` is that of `gen_candidates_r2`.
//!
//! Order of the refusals of one fill, at its entry print: target guard (`dist <= 0`, re-armed) -> gate (`share < share_min`, dropped, not re-armed) -> one order per price (a same-side open position of the coin at the same
//! price within half a tick, re-armed at the next decision second) -> cap (`cap_n` same-side positions open; `cap_mode` 1 re-armed, 0 dropped). Re-entry (a): after a centre exit the same rung is re-armed at the next print.
//! Time comes from the event timestamps only; the per-window buffers are `Vec`s of the research pass, not the live decision path.

use super::scan::{sec_of, Entry, Scan};
use super::walk::walk_centre;

/// The ledger of the coin's open positions (exit time, price, side), the Python's three arrays of 4096.
pub const LEDGER: usize = 4096;

/// One open position of the ledger: its exit time, its entry price and its side (`sell` = a short leg).
#[derive(Clone, Copy)]
struct Pos {
    t: i64,
    p: f64,
    sell: bool,
}

pub struct Ledger {
    pos: Vec<Pos>,
}

impl Default for Ledger {
    fn default() -> Self {
        Self::new()
    }
}

impl Ledger {
    pub fn new() -> Ledger {
        Ledger {
            pos: Vec::with_capacity(LEDGER),
        }
    }
    pub fn len(&self) -> usize {
        self.pos.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pos.is_empty()
    }
    /// Drop the positions closed at or before `te` (an exit time `<= te` is closed); the ledger is pruned as it is read.
    pub fn prune(&mut self, te: i64) {
        self.pos.retain(|x| x.t > te);
    }
    pub fn push(&mut self, t_out: i64, price: f64, sell: bool) {
        if self.pos.len() < LEDGER {
            self.pos.push(Pos {
                t: t_out,
                p: price,
                sell,
            });
        }
    }
    /// The open legs of one side: how many there are, and whether one of them sits within `half_tick` of `price` (the one-price rule).
    /// The side is a flag, not a float compared with `==` (`clippy::float_cmp`): the old ledger kept `sd = +-1.0` and compared it exactly.
    pub fn same_side(&self, sell: bool, price: f64, half_tick: f64) -> (u32, bool) {
        let mut n = 0u32;
        let mut one_price = false;
        for x in self.pos.iter().filter(|x| x.sell == sell) {
            n += 1;
            if (x.p - price).abs() < half_tick {
                one_price = true;
            }
        }
        (n, one_price)
    }
}

/// The engine's own arguments beyond the window arrays.
pub struct Params<'a> {
    /// R0's gate: refuse a fill whose approach share `r10[sf] / r60[sf]` is below this (0 = no gate)
    pub share_min: f64,
    /// the share arrays (R of the 10-s and the 60-s window); only read when `share_min > 0` or for the `share` column
    pub r10: &'a [f64],
    pub r60: &'a [f64],
    pub cap_n: i64,
    pub cap_mode: i64,
    pub reentry: bool,
    /// the ladder multiples of the burst unit
    pub lad: &'a [f64],
}

/// One accepted fill with its base exit (the columns of `gen_r3`'s `out` row, plus the exit price).
#[derive(Clone, Copy, Debug)]
pub struct Fill {
    pub rung: usize,
    pub sd: f64,
    pub ie: usize,
    pub t_in: i64,
    pub p_in: f64,
    pub level: f64,
    pub centre: f64,
    pub sigma: f64,
    pub unit: f64,
    pub target: f64,
    pub sec: i64,
    pub kx: usize,
    pub t_out: i64,
    pub p_out: f64,
    pub how: u8,
    pub net: f64,
    pub mfe: f64,
    pub mae: f64,
    pub nth: u32,
    pub share: f64,
    pub nsame: u32,
}

/// Refusal counters (target guard, gate, one price, cap).
#[derive(Default, Clone, Copy, Debug)]
pub struct Rej {
    pub target: u64,
    pub gate: u64,
    pub price: u64,
    pub cap: u64,
}

/// The fills of one window, in the order they are accepted; the entries are scanned over the prints `i0..i1` (the window `[D, wend]`). `led` is updated in place.
pub fn gen(
    sc: &Scan,
    i0: usize,
    i1: usize,
    prm: &Params,
    led: &mut Ledger,
    out: &mut Vec<Fill>,
) -> Rej {
    let n = sc.t.len();
    let ns = sc.gc.len() as i64;
    let nr = prm.lad.len();
    let nk = 2 * nr;
    let mut has = vec![false; nk];
    let mut ck: Vec<Option<Entry>> = vec![None; nk];
    let mut nth = vec![0u32; nk];
    let mut rej = Rej::default();
    for key in 0..nk {
        let sdi = usize::from(key >= nr);
        let sd = if sdi == 0 { 1.0 } else { -1.0 };
        ck[key] = sc.next_entry(i0, i1, sdi, sd, prm.lad[key % nr]);
        has[key] = ck[key].is_some();
    }
    loop {
        let mut best = usize::MAX;
        let mut bi = n + 5;
        for key in 0..nk {
            if has[key] {
                let i = ck[key].map_or(usize::MAX, |e| e.i);
                if i < bi {
                    bi = i;
                    best = key;
                }
            }
        }
        if best == usize::MAX {
            break;
        }
        let e = ck[best].unwrap_or_else(|| unreachable!("has[best] without an entry"));
        let sdi = usize::from(best >= nr);
        let sd = if sdi == 0 { 1.0 } else { -1.0 };
        let r = best % nr;
        let ie = bi;
        let te = sc.t[ie];
        let entry_p = e.price;
        let dist = sd * (e.centre - entry_p);
        let mut sf = sec_of(te, sc.lat, sc.w0);
        if sf < 0 {
            sf = 0;
        }
        if sf >= ns {
            sf = ns - 1;
        }
        let sfu = sf as usize;
        let mut share = f64::NAN;
        if prm.r60[sfu] > 0.0 {
            share = prm.r10[sfu] / prm.r60[sfu];
        }
        // 1 target guard, 2 one price, 3 cap, 4 gate
        let mut refuse = 0u8;
        let mut nsame = 0u32;
        if dist <= 0.0 {
            refuse = 1;
            rej.target += 1;
        } else if prm.share_min > 0.0 && share < prm.share_min {
            refuse = 4;
            rej.gate += 1;
        } else {
            led.prune(te);
            let (n, one_price) = led.same_side(sdi == 1, entry_p, 0.5 * sc.tick);
            nsame = n;
            if one_price {
                refuse = 2;
            }
            if refuse == 2 {
                rej.price += 1;
            } else if prm.cap_n > 0 && i64::from(nsame) >= prm.cap_n {
                refuse = 3;
                rej.cap += 1;
            }
        }
        if refuse == 4 || (refuse == 3 && prm.cap_mode == 0) {
            has[best] = false; // dropped, not re-armed
            continue;
        }
        if refuse != 0 {
            let mut jn = sc.send[sfu];
            if jn <= ie {
                jn = ie + 1;
            }
            ck[best] = sc.next_entry(jn, i1, sdi, sd, prm.lad[r]);
            has[best] = ck[best].is_some();
            continue;
        }
        let x = walk_centre(
            sc.t, sc.p, ie, entry_p, sd, sc.tick, sc.lat, sc.gc, sc.w0, e.price, e.target,
        );
        out.push(Fill {
            rung: r,
            sd,
            ie,
            t_in: te,
            p_in: entry_p,
            level: e.price,
            centre: e.centre,
            sigma: e.sigma,
            unit: e.unit,
            target: e.target,
            sec: sf,
            kx: x.kx,
            t_out: sc.t[x.kx],
            p_out: x.xp,
            how: x.how,
            net: x.net,
            mfe: x.mfe,
            mae: x.mae,
            nth: nth[best],
            share,
            nsame,
        });
        led.push(sc.t[x.kx], entry_p, sdi == 1);
        if prm.reentry && x.how == 0 {
            nth[best] += 1;
            ck[best] = sc.next_entry(x.kx + 1, i1, sdi, sd, prm.lad[r]);
            has[best] = ck[best].is_some();
        } else {
            has[best] = false;
        }
    }
    rej
}
