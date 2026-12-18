//! The base exit of one position: the resting maker limit at the LIVE centre, re-pegged every grid second, no stop, no take, no time-out (`wick_e1_kernel.walk_rule` with every parameter 0, which is the only rule the entry
//! engines call). The exits with a stop / take / trailing / breakeven / cut belong to the stack walker (`wickwalk`), not here.
//!
//! The ledger of the one-price rule needs the exit time of every accepted fill, so the base exit is part of the entry engine. Fees: maker 1.4 bps, taker 3.5 bps (`coin_fit.MK` / `TK`).

use super::filter::tick_round;
use super::scan::sec_of;

pub const MK: f64 = 1.4;
pub const TK: f64 = 3.5;

/// `how`: 0 the live centre (maker), 1 the target was already through at the arrival of the order (taker), 3 the end of the tape (taker).
#[derive(Clone, Copy, Debug)]
pub struct Exit {
    pub kx: usize,
    pub xp: f64,
    pub how: u8,
    pub net: f64,
    pub mfe: f64,
    pub mae: f64,
}

/// One position entered at print `ie` (maker at `entry_p`, side `sd`), under the zero rule. `lref` = the level, `tgt` = the target of the decision second, `gc` = the live centre per second.
#[allow(clippy::too_many_arguments)]
pub fn walk_centre(
    t: &[i64],
    p: &[f64],
    ie: usize,
    entry_p: f64,
    sd: f64,
    tick: f64,
    lat: i64,
    gc: &[f64],
    w0: i64,
    lref: f64,
    tgt: f64,
) -> Exit {
    let n = t.len();
    let half = 0.5 * tick;
    let ta = t[ie] + lat;
    let ns = gc.len() as i64;
    let mut j = ie;
    while j < n && t[j] < ta {
        j += 1;
    }
    let mut mfe = 0.0f64;
    let mut mae = 0.0f64;
    let kx;
    let xp;
    let how;
    let fee;
    if j >= n {
        kx = n - 1;
        xp = p[n - 1];
        how = 3;
        fee = TK;
    } else if sd * (p[j - 1] - tgt) > half {
        kx = j;
        xp = p[j];
        how = 1;
        fee = TK;
        let r = sd * (p[j] - entry_p) / entry_p * 1e4;
        if r > mfe {
            mfe = r;
        }
        if r < mae {
            mae = r;
        }
    } else {
        let mut k = j;
        let mut found: Option<(usize, f64)> = None;
        while k < n {
            let mut s = sec_of(t[k], lat, w0);
            if s < 0 {
                s = 0;
            }
            if s >= ns {
                s = ns - 1;
            }
            let tg = tick_round(lref + 1.0 * (gc[s as usize] - lref), sd, tick);
            let e = sd * (p[k] - entry_p);
            let r = e / entry_p * 1e4;
            if r > mfe {
                mfe = r;
            }
            if r < mae {
                mae = r;
            }
            if sd * (p[k] - tg) > half {
                found = Some((k, tg));
                break;
            }
            k += 1;
        }
        match found {
            Some((k, eff)) => {
                kx = k;
                xp = eff;
                how = 0;
                fee = MK;
            }
            None => {
                kx = n - 1;
                xp = p[n - 1];
                how = 3;
                fee = TK;
            }
        }
    }
    let net = sd * (xp - entry_p) / entry_p * 1e4 - MK - fee;
    Exit {
        kx,
        xp,
        how,
        net,
        mfe,
        mae,
    }
}
