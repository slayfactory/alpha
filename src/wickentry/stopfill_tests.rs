//! TK-1125 sabotage audit (F9 / F10 / F13): the cost of a taker exit ORDER. A stop is an order sent at its trigger print: it fills at the first print at or after the trigger plus `ml` ms, `mt` ticks worse against the
//! position (`walk::TakerFill`), as the signal exits of `macd_exit` do. The defaults (`ml` -1, `mt` 0) are the stored walk bit for bit.

use super::filter::{grid_filter, tick_round, STEP};
use super::grid::second_arrays;
use super::macd::{macd_exit, ExitKind, MacdCfg, MacdMode, PosIn};
use super::walk::{
    taker_fill_at, walk_centre_stop_at, walk_centre_stop_fill, walk_centre_stop_secs_at,
    walk_centre_stop_secs_fill, Exit, SecIdx, TakerFill, HOW_STOP, MK, TK,
};

const T0: i64 = 1_790_000_000_000;
const TICK: f64 = 0.01;
const LAT: i64 = 4;

fn tape() -> (Vec<i64>, Vec<f64>) {
    let mut s: u64 = 17;
    let (mut t, mut p) = (Vec::new(), Vec::new());
    let (mut tt, mut pp) = (T0, 10_000i64);
    for _ in 0..60_000 {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        tt += 50 + i64::try_from((s >> 33) % 300).unwrap_or(0);
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        pp += i64::try_from((s >> 33) % 7).unwrap_or(0) - 3;
        t.push(tt);
        p.push(f64::from(i32::try_from(pp).unwrap_or(0)) / 100.0);
    }
    (t, p)
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn same_exit(a: &Exit, b: &Exit) -> bool {
    a.kx == b.kx
        && a.kt == b.kt
        && a.how == b.how
        && same(a.xp, b.xp)
        && same(a.net, b.net)
        && same(a.mfe, b.mfe)
        && same(a.mae, b.mae)
}

/// One position of the random sweep: entry print, side, entry price, target, stop price, the time the stop arms.
#[derive(Clone, Copy, Debug)]
struct Pos {
    ie: usize,
    sd: f64,
    ep: f64,
    tgt: f64,
    stop: f64,
    arm_t: i64,
}

struct Fx {
    t: Vec<i64>,
    p: Vec<f64>,
    w0: i64,
    ns: usize,
    gc: Vec<f64>,
}

fn fx() -> Fx {
    let (t, p) = tape();
    let w0 = T0 - 3_600_000;
    let ns = usize::try_from((t[t.len() - 1] - w0).div_euclid(STEP) + 1).unwrap_or(0);
    let (_, gc, _) = grid_filter(&t, &p, w0, ns);
    Fx { t, p, w0, ns, gc }
}

/// A sweep of positions over the tape, the same for every test (seeded).
fn sweep(f: &Fx, seed: u64) -> Vec<Pos> {
    let mut s = seed;
    let mut next = |m: u64| {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (s >> 33) % m
    };
    let mut v = Vec::new();
    let mut ie = 50usize;
    while ie < f.t.len() - 600 {
        let sd = if next(2) == 0 { 1.0 } else { -1.0 };
        let ep = f.p[ie];
        // some targets already behind the price at the arrival (a taker `how` 1), most ahead of it
        let off = f64::from(i32::try_from(next(30)).unwrap_or(0)) - 4.0;
        let tgt = tick_round(ep + sd * off * TICK, sd, TICK);
        let stop = ep - sd * (f64::from(i32::try_from(next(15)).unwrap_or(0)) + 1.0) * TICK;
        let arm_t = match next(3) {
            0 => i64::MIN,
            _ => f.t[ie] + i64::try_from(next(3_000)).unwrap_or(0),
        };
        v.push(Pos {
            ie,
            sd,
            ep,
            tgt,
            stop,
            arm_t,
        });
        ie += 7 + usize::try_from(next(60)).unwrap_or(0);
    }
    v
}

fn plain(f: &Fx, q: &Pos) -> Option<Exit> {
    walk_centre_stop_at(
        &f.t, &f.p, q.ie, q.ep, q.sd, TICK, LAT, &f.gc, f.w0, q.ep, q.tgt, q.stop, q.arm_t,
    )
}

fn filled(f: &Fx, q: &Pos, tf: TakerFill) -> Option<Exit> {
    walk_centre_stop_fill(
        &f.t, &f.p, q.ie, q.ep, q.sd, TICK, LAT, &f.gc, f.w0, q.ep, q.tgt, q.stop, q.arm_t, tf,
    )
}

/// FNV-1a over the exits of the stored walks (the print-by-print one and the second-skipping one) of three sweeps of the tape: the entry, the exit print, `how`, the exit price, the net, the excursions - bit for bit.
fn fingerprint(f: &Fx) -> u64 {
    let sa = second_arrays(&f.t, &f.p, f.w0, LAT, f.ns);
    let sec = SecIdx {
        send: &sa.send,
        smin: &sa.smin,
        smax: &sa.smax,
    };
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut put = |x: u64| {
        for b in x.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    for seed in [41u64, 43, 47] {
        for q in sweep(f, seed) {
            let a = plain(f, &q);
            let b = walk_centre_stop_secs_at(
                &f.t, &f.p, q.ie, q.ep, q.sd, TICK, LAT, &f.gc, f.w0, q.ep, q.tgt, q.stop, q.arm_t,
                sec,
            );
            for x in [a, b] {
                put(u64::try_from(q.ie).unwrap_or(0));
                match x {
                    Some(x) => {
                        put(u64::try_from(x.kx).unwrap_or(0));
                        put(u64::from(x.how));
                        for v in [x.xp, x.net, x.mfe, x.mae] {
                            put(v.to_bits());
                        }
                    }
                    None => put(u64::MAX),
                }
            }
        }
    }
    h
}

/// The stored walk, as the OLD code (before `TakerFill`, the tree of 9f75f1125) produced it on the same three sweeps: its fingerprint, computed there and written here (`0xfcb3499a6636e2c5`). The current functions must give exactly
/// it, but for one change since: a print on the stop's level triggers by `walk::stop_hit`, the sweeps' stops being products; hence the new value.
const OLD_WALK_FINGERPRINT: u64 = 0xc31ad6c75913b4b1;

#[test]
fn the_walks_equal_the_fingerprint_of_the_old_code() {
    assert_eq!(
        format!("{:016x}", fingerprint(&fx())),
        format!("{OLD_WALK_FINGERPRINT:016x}"),
        "FAILED the stored walk moved"
    );
}

/// `ml` -1 and `mt` 0 (the defaults) and `ml` 0 are the stored walk bit for bit, through the print-by-print walk and the second-skipping one; a stop exit's trigger is its own print.
#[test]
fn the_default_taker_cost_is_the_stored_walk_bit_for_bit() {
    let f = fx();
    let sa = second_arrays(&f.t, &f.p, f.w0, LAT, f.ns);
    let sec = SecIdx {
        send: &sa.send,
        smin: &sa.smin,
        smax: &sa.smax,
    };
    let (mut cases, mut stops, mut takers) = (0usize, 0usize, 0usize);
    for q in sweep(&f, 41) {
        let Some(u) = plain(&f, &q) else { continue };
        cases += 1;
        stops += usize::from(u.how == HOW_STOP);
        takers += usize::from(u.how == 1);
        assert_eq!(u.kt, u.kx, "a stored exit is sent and filled at one print");
        for tf in [
            TakerFill::NONE,
            TakerFill::new(-1, 0, TICK),
            TakerFill::new(0, 0, TICK),
        ] {
            let x = filled(&f, &q, tf).unwrap();
            assert!(same_exit(&u, &x), "{q:?}: {u:?} vs {x:?}");
            let y = walk_centre_stop_secs_fill(
                &f.t, &f.p, q.ie, q.ep, q.sd, TICK, LAT, &f.gc, f.w0, q.ep, q.tgt, q.stop, q.arm_t,
                tf, sec,
            )
            .unwrap();
            let z = walk_centre_stop_secs_at(
                &f.t, &f.p, q.ie, q.ep, q.sd, TICK, LAT, &f.gc, f.w0, q.ep, q.tgt, q.stop, q.arm_t,
                sec,
            )
            .unwrap();
            assert!(same_exit(&y, &z) && same_exit(&y, &u), "{q:?}: secs {y:?}");
        }
    }
    assert!(
        cases > 300 && stops > 20 && takers > 0,
        "FAILED {cases} {stops} {takers}"
    );
}

/// A stop sent at its trigger print fills at the first print `ml` ms later, `mt` ticks worse; a target print in between ends the walk first; a tape that ends first closes the position at its last print. Every other exit is
/// the stored one, except that a target already through at the arrival (`how` 1, a taker order too) pays the slippage.
#[test]
fn a_delayed_stop_fills_at_the_first_print_after_the_delay_less_the_slip() {
    let f = fx();
    let last = f.t.len() - 1;
    let (mut late, mut maker_first, mut tape_end, mut slipped, mut gap_ms) =
        (0usize, 0usize, 0usize, 0usize, 0i64);
    for (d, slip) in [
        (1i64, 0u32),
        (50, 2),
        (250, 1),
        (1_000, 3),
        (5_000, 2),
        (0, 4),
    ] {
        let tf = TakerFill::new(d, slip, TICK);
        let px = |k: usize, sd: f64| {
            if slip > 0 {
                f.p[k] - sd * (f64::from(slip) * TICK)
            } else {
                f.p[k]
            }
        };
        for q in sweep(&f, 43) {
            let (Some(u), Some(x)) = (plain(&f, &q), filled(&f, &q, tf)) else {
                continue;
            };
            let net = |xp: f64, fee: f64| q.sd * (xp - q.ep) / q.ep * 1e4 - MK - fee;
            if u.how != HOW_STOP {
                // no stop order was sent: the walk is the stored one (a taker `how` 1 pays the slippage)
                assert_eq!((x.kx, x.kt, x.how), (u.kx, u.kx, u.how), "{q:?}");
                if u.how == 1 {
                    assert!(same(x.xp, px(u.kx, q.sd)), "{q:?}: {x:?}");
                    assert!(same(x.net, net(x.xp, TK)));
                    slipped += usize::from(slip > 0);
                } else {
                    assert!(same_exit(&u, &x), "{q:?}: {u:?} vs {x:?}");
                }
                continue;
            }
            let (kt, dl) = (u.kx, f.t[u.kx] + d);
            match x.how {
                HOW_STOP => {
                    assert_eq!(x.kt, kt, "the order is sent at the stored trigger print");
                    assert!(f.t[x.kx] >= dl && x.kx >= kt, "{q:?}: {x:?}");
                    assert!(
                        (kt..x.kx).all(|m| f.t[m] < dl),
                        "{q:?}: not the first print after the delay"
                    );
                    assert!(same(x.xp, px(x.kx, q.sd)), "{q:?}: price {x:?}");
                    assert!(same(x.net, net(x.xp, TK)));
                    late += usize::from(x.kx != u.kx);
                    gap_ms += f.t[x.kx] - f.t[kt];
                }
                0 => {
                    // the resting target filled while the stop order was in flight
                    assert!(
                        x.kx >= kt && f.t[x.kx] < dl && x.kt == x.kx,
                        "FAILED {q:?}: {x:?}"
                    );
                    maker_first += 1;
                }
                3 => {
                    assert!(x.kx == last && f.t[last] < dl, "{q:?}: {x:?}");
                    tape_end += 1;
                }
                h => panic!("{q:?}: how {h}"),
            }
        }
    }
    assert!(
        late > 20 && maker_first > 0 && slipped > 0 && gap_ms > 0,
        "FAILED {late} {maker_first} {tape_end} {slipped} {gap_ms}"
    );
}

/// Crossing a second at once changes nothing while a stop order is in flight, with any delay and slippage.
#[test]
fn the_second_skipping_walk_equals_the_plain_walk_with_a_delayed_stop() {
    let f = fx();
    let sa = second_arrays(&f.t, &f.p, f.w0, LAT, f.ns);
    let sec = SecIdx {
        send: &sa.send,
        smin: &sa.smin,
        smax: &sa.smax,
    };
    let (mut cases, mut stops) = (0usize, 0usize);
    for (d, slip) in [(1i64, 0u32), (300, 1), (2_500, 2), (30_000, 3)] {
        let tf = TakerFill::new(d, slip, TICK);
        for q in sweep(&f, 47) {
            let want = filled(&f, &q, tf);
            let got = walk_centre_stop_secs_fill(
                &f.t, &f.p, q.ie, q.ep, q.sd, TICK, LAT, &f.gc, f.w0, q.ep, q.tgt, q.stop, q.arm_t,
                tf, sec,
            );
            match (want, got) {
                (Some(a), Some(b)) => {
                    assert!(same_exit(&a, &b), "{q:?} d {d}: {a:?} vs {b:?}");
                    stops += usize::from(a.how == HOW_STOP);
                }
                (None, None) => {}
                (a, b) => panic!("{q:?}: {a:?} vs {b:?}"),
            }
            cases += 1;
        }
    }
    assert!(cases > 1_000 && stops > 100, "FAILED {cases} {stops}");
}

fn timer_cfg(timer_k: u32, lat_ms: i64, slip: u32) -> MacdCfg {
    MacdCfg {
        mode: MacdMode::Only,
        kind: ExitKind::Timer,
        timer_k,
        lat_ms,
        slip,
        ..MacdCfg::OFF
    }
}

fn pos_in<'a>(f: &'a Fx, q: &Pos, stop: f64) -> PosIn<'a> {
    PosIn {
        t: &f.t,
        p: &f.p,
        ie: q.ie,
        entry_p: q.ep,
        sd: q.sd,
        lat: LAT,
        tick: TICK,
        stop,
        arm_t: q.arm_t,
        bm: None,
    }
}

/// The signal exit's stop (`Only`: the stop is the signal's one rival) is the same order as the base walk's: sent at its trigger print, filled after `ml` ms, `mt` ticks worse; a signal that fills before the stop's fill
/// wins, a tie goes to the stop, and with the defaults the stop is the trigger print itself, as stored.
#[test]
fn the_signal_exits_stop_pays_the_same_delay_and_slippage() {
    let f = fx();
    let (mut stop_wins, mut signal_wins, mut checked) = (0usize, 0usize, 0usize);
    for (d, slip) in [(-1i64, 0u32), (0, 0), (100, 0), (400, 2), (3_000, 1)] {
        let tf = TakerFill::new(d, slip, TICK);
        // a timer of 40 bars (10 s) races the stop; a timer that never fires leaves the stop alone
        let (race, alone) = (timer_cfg(40, d, slip), timer_cfg(100_000, d, slip));
        for q in sweep(&f, 53) {
            let walked = plain(&f, &q);
            let Some(u) = walked else { continue };
            // the stop alone, against the walk's own stop trigger (the walk may take the target first: then the trigger is the print the stop-only race finds, independent of the target, so only the walk's stop cases are compared)
            let Some((xs, _)) = macd_exit(&pos_in(&f, &q, q.stop), &alone, walked) else {
                continue;
            };
            let Some((xt, _)) = macd_exit(&pos_in(&f, &q, 0.0), &race, walked) else {
                continue;
            };
            let Some((xr, _)) = macd_exit(&pos_in(&f, &q, q.stop), &race, walked) else {
                continue;
            };
            if u.how == HOW_STOP {
                // the walk's stop trigger is the first armed print through the stop from the arrival: the same one in `Only`
                let (kx, xp) =
                    taker_fill_at(&f.t, &f.p, u.kx, q.sd, &tf).unwrap_or((usize::MAX, 0.0));
                if kx != usize::MAX && xs.how == HOW_STOP {
                    assert_eq!((xs.kt, xs.kx), (u.kx, kx), "{q:?} d {d}");
                    assert!(same(xs.xp, xp), "{q:?} d {d}: {xs:?}");
                    if d <= 0 && slip == 0 {
                        // the defaults: the stop is the stored one (the excursion is the walk's own business)
                        assert!(
                            (u.kx, u.how) == (xs.kx, xs.how)
                                && same(u.xp, xs.xp)
                                && same(u.net, xs.net),
                            "defaults: {u:?} vs {xs:?}"
                        );
                    }
                    checked += 1;
                }
            }
            // the race: the earlier fill print wins, a tie goes to the stop
            if xs.how == HOW_STOP && xt.how != HOW_STOP && xt.kx < xs.kx {
                assert_eq!(
                    (xr.kx, xr.how),
                    (xt.kx, xt.how),
                    "{q:?} d {d}: the signal fills first"
                );
                signal_wins += 1;
            } else if xs.how == HOW_STOP {
                assert_eq!(
                    (xr.kx, xr.how, xr.kt),
                    (xs.kx, HOW_STOP, xs.kt),
                    "{q:?} d {d}: the stop fills first"
                );
                stop_wins += 1;
            }
        }
    }
    assert!(
        checked > 50 && stop_wins > 10 && signal_wins > 10,
        "FAILED {checked} {stop_wins} {signal_wins}"
    );
}
