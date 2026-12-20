//! The BASE lever of the ladder kernel: `levers.machines2` + `levers.exit_trade2` with the parameter vector `BASE_P` (latency 4 ms, time-out 600 s, no cancel-and-exit, no hard stop, no live target, no side-off, no cool-down,
//! the old exit convention, turn 25 %), the four variants of `levers.run_cfg` (resting / virtual rung x exit fraction 1 / 0.5). It is the only lever whose money the stand-aside decision reads
//! (`levers_agg.h_money(...)[0]` -> `coin_fit_agg.choose`), so the other 44 levers are not ported.
//!
//! Every expression keeps the operation order of the Python source: the same IEEE operations, so a fill is the numba kernel's bit for bit. Prices are `f64` (`pe8 / 1e8`, as the Python), times `i64` ms.
//! Reads outside an array cannot happen on the paths the algorithm takes; the accessors return a NaN / the type's extreme there instead of indexing (the lint gate bans `[i]`).

use crate::wickwalk::num::f64_from_i64;

/// `coin_fit.MK` / `coin_fit.TK`: maker / taker bps a leg.
pub const MK: f64 = 1.4;
pub const TK: f64 = 3.5;
/// `levers.CAP`: rows of the trade buffer of one window.
pub const CAP: usize = 400_000;
/// `coin_fit.STEP`.
pub const STEP: i64 = 1000;
/// `coin_fit.LAT` as the kernel gets it (`BASE_P[0]`), ms.
const LAT: i64 = 4;
/// `BASE_P[1]`, ms.
const TIMEOUT: i64 = 600_000;
/// `BASE_P[3]`: the turn of the price a virtual rung waits for.
const TURN: f64 = 0.25;
/// `levers.FS_BASE`: the exit fraction of the variants v0 .. v3 (v0 / v1 resting, v2 / v3 virtual).
pub const FS_BASE: [f64; 4] = [1.0, 0.5, 1.0, 0.5];
/// `levers.run_cfg`: variant -> (mode, index of the exit fraction); mode 0 = resting, 1 = virtual.
pub const VARIANT: [(u8, usize); 4] = [(0, 0), (0, 1), (1, 2), (1, 3)];

/// One fill row of the kernel (`out[:, 0..11]`): vid, side, rung, t_in, p_in, t_out, p_out, how, net, level, centre.
pub type Row = [f64; 11];

/// The prints of a window slice: `t` ms and `p` = `pe8 / 1e8`.
pub struct Prints<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
}

/// The per-second arrays of a window (`grid_filter`, the arming mask, `second_arrays` at the latency): one value per second, `ns + 1` of them.
pub struct Seconds<'a> {
    pub gy: &'a [f64],
    pub gc: &'a [f64],
    pub gs: &'a [f64],
    pub act: &'a [i8],
    pub send: &'a [i64],
    pub smin: &'a [f64],
    pub smax: &'a [f64],
}

fn tt(a: &[i64], i: usize) -> i64 {
    a.get(i).copied().unwrap_or(i64::MAX)
}

fn ff(a: &[f64], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(f64::NAN)
}

/// `levers.tick_round`: the target rounded in favour of the passive side: up for a buy position (`sd > 0`), down for a sell.
fn tick_round(x: f64, sd: f64, tick: f64) -> f64 {
    if sd > 0.0 {
        (x / tick - 1e-9).ceil() * tick
    } else {
        (x / tick + 1e-9).floor() * tick
    }
}

/// The exit of one position (`levers.exit_trade2` at the base parameters): (index of the exit print, exit price, how, net bps). how 0 maker at the target, 1 taker at the arming instant, 2 time-out taker, 3 end of tape taker.
fn exit_base(
    pr: &Prints,
    ie: usize,
    entry_p: f64,
    tgt: f64,
    sd: f64,
    fee_in: f64,
    tick: f64,
) -> (usize, f64, u8, f64) {
    let half = 0.5 * tick;
    let n = pr.t.len();
    let te = tt(pr.t, ie);
    let ta = te + LAT;
    let mut j = ie;
    while j < n && tt(pr.t, j) < ta {
        j += 1;
    }
    let (kx, xp, how, fee);
    if j >= n {
        kx = n - 1;
        xp = ff(pr.p, n - 1);
        how = 3u8;
        fee = TK;
    } else if sd * (ff(pr.p, j - 1) - tgt) > half {
        kx = j;
        xp = ff(pr.p, j);
        how = 1;
        fee = TK;
    } else {
        let mut hit: Option<(usize, f64, u8, f64)> = None;
        let mut k = j;
        while k < n {
            if sd * (ff(pr.p, k) - tgt) > half {
                hit = Some((k, tgt, 0, MK));
                break;
            }
            if tt(pr.t, k) - te > TIMEOUT {
                hit = Some((k, ff(pr.p, k), 2, TK));
                break;
            }
            k += 1;
        }
        let (a, b, c, d) = hit.unwrap_or((n - 1, ff(pr.p, n - 1), 3, TK));
        kx = a;
        xp = b;
        how = c;
        fee = d;
    }
    let net = sd * (xp - entry_p) / entry_p * 1e4 - fee_in - fee;
    (kx, xp, how, net)
}

/// `levers.machines2` at the base parameters: both sides x every rung of ONE variant over the prints `i0 .. i1` (entries); exits may run on to the end of the arrays. The rows are pushed on `out`; the return value counts every
/// fill, as the numba `nout` does (the caller compares the sum over the four variants with `CAP`; the numba buffer stops writing at `CAP` and the window is then dropped, so no row below the cap is lost here).
pub fn machines_base(
    pr: &Prints,
    sec: &Seconds,
    range: (usize, usize),
    w0: i64,
    ladder: &[f64],
    tick: f64,
    variant: usize,
    out: &mut Vec<Row>,
) -> usize {
    let (mode, fi) = VARIANT.get(variant).copied().unwrap_or((0, 0));
    let f = FS_BASE.get(fi).copied().unwrap_or(1.0);
    let vid = f64_from_i64(i64::try_from(variant).unwrap_or(0));
    let (i0, i1) = range;
    let ns = sec.gc.len();
    let half = 0.5 * tick;
    let mut nout = 0usize;
    for sdi in 0..2 {
        let sd = if sdi == 0 { 1.0 } else { -1.0 };
        for (r, &d) in ladder.iter().enumerate() {
            let rf = f64_from_i64(i64::try_from(r).unwrap_or(0));
            let mut i = i0;
            let mut touched = false;
            let mut tt0 = 0i64;
            let mut ext = 0.0;
            let mut c0 = 0.0;
            let mut l0 = 0.0;
            while i < i1 {
                let ti = tt(pr.t, i);
                let s = (ti - LAT - w0).div_euclid(STEP);
                let Some(s) = usize::try_from(s).ok().filter(|&s| s < ns) else {
                    i += 1;
                    continue;
                };
                let nxt = usize::try_from(sec.send.get(s).copied().unwrap_or(i64::MAX))
                    .unwrap_or(usize::MAX);
                if sec.act.get(s).copied().unwrap_or(0) == 0 {
                    touched = false;
                    i = nxt;
                    continue;
                }
                let ss = ff(sec.gs, s);
                if ss.is_nan() {
                    i = nxt;
                    continue;
                }
                let cc = ff(sec.gc, s);
                let raw = cc - sd * d * ss;
                let lv = if sd > 0.0 {
                    (raw / tick + 1e-9).floor() * tick
                } else {
                    (raw / tick - 1e-9).ceil() * tick
                };
                if !touched && sd * (ff(sec.gy, s) - lv) <= half {
                    i = nxt;
                    continue;
                }
                if !touched {
                    let fthr = if mode == 1 { -half } else { half };
                    if sd > 0.0 {
                        if ff(sec.smin, s) >= lv - fthr {
                            i = nxt;
                            continue;
                        }
                    } else if ff(sec.smax, s) <= lv + fthr {
                        i = nxt;
                        continue;
                    }
                }
                let pi = ff(pr.p, i);
                if mode == 0 {
                    let diff = sd * (lv - pi);
                    if diff > half {
                        let tgt = tick_round(lv + f * (cc - lv), sd, tick);
                        let (kx, xp, how, net) = exit_base(pr, i, lv, tgt, sd, MK, tick);
                        out.push([
                            vid,
                            sd,
                            rf,
                            f64_from_i64(ti),
                            lv,
                            f64_from_i64(tt(pr.t, kx)),
                            xp,
                            f64_from_i64(i64::from(how)),
                            net,
                            lv,
                            cc,
                        ]);
                        nout += 1;
                        i = kx + 1;
                        continue;
                    }
                    i += 1;
                } else if !touched {
                    if sd * (lv - pi) > -half {
                        touched = true;
                        tt0 = ti;
                        ext = pi;
                        c0 = cc;
                        l0 = lv;
                    }
                    i += 1;
                } else {
                    if sd * (ext - pi) > 0.0 {
                        ext = pi;
                    }
                    let full = sd * (c0 - ext);
                    let fire = full > 0.0 && sd * (pi - ext) >= TURN * full;
                    if fire {
                        let ta = ti + LAT;
                        let mut j = i + 1;
                        while j < pr.t.len() && tt(pr.t, j) < ta {
                            j += 1;
                        }
                        touched = false;
                        if j < pr.t.len() {
                            let tgt = tick_round(l0 + f * (c0 - l0), sd, tick);
                            let pj = ff(pr.p, j);
                            if sd * (tgt - pj) > half {
                                let (kx, xp, how, net) = exit_base(pr, j, pj, tgt, sd, TK, tick);
                                out.push([
                                    vid,
                                    sd,
                                    rf,
                                    f64_from_i64(tt(pr.t, j)),
                                    pj,
                                    f64_from_i64(tt(pr.t, kx)),
                                    xp,
                                    f64_from_i64(i64::from(how)),
                                    net,
                                    l0,
                                    c0,
                                ]);
                                nout += 1;
                                i = kx + 1;
                                continue;
                            }
                        }
                    } else if ti - tt0 > TIMEOUT {
                        touched = false;
                    }
                    i += 1;
                }
            }
        }
    }
    nout
}
