//! TK-1125, the state exit keys (`hs` / `pn` / `mq` / `zq` / `hh`): the count of weaker bars, the flow MACD and the state handover, each against a reference written here from its definition; the memo keyed by the series; the handover
//! through the engine, where the average a break reads is that of the lots filled by then, the later ladder fills included.

use super::engine::{Fill, Ledger, Params};
use super::macd::{
    bar_of, macd_exit, macd_exit_ctx, BookAt, ExitCtx, MacdCfg, MacdMemo, MacdMode, PosIn,
    SecondSet, Shape, HOW_MACD, RULE_P,
};
use super::walk::{Exit, MK, TK};

const T0: i64 = 1_797_609_000_000;
const LEAD: usize = 400;
const W: i64 = 100;
const LAT: i64 = 4;
const TICK: f64 = 0.01;
const SEEDS: u64 = 60;

fn ref_hist(c: &[f64], set: (u32, u32, u32)) -> Vec<f64> {
    let ema = |xs: &[f64], n: u32| -> Vec<f64> {
        let a = 2.0 / (f64::from(n) + 1.0);
        let mut e: Vec<f64> = Vec::with_capacity(xs.len());
        for &x in xs {
            e.push(e.last().map_or(x, |&prev: &f64| a * x + (1.0 - a) * prev));
        }
        e
    };
    let (ef, es) = (ema(c, set.0), ema(c, set.1));
    let m: Vec<f64> = ef.iter().zip(&es).map(|(a, b)| a - b).collect();
    let sg = ema(&m, set.2);
    m.iter().zip(&sg).map(|(a, b)| a - b).collect()
}

struct Tape {
    t: Vec<i64>,
    p: Vec<f64>,
    v: Vec<f64>,
    bm: Vec<bool>,
}

/// `LEAD` flat bars, then a seeded walk whose step keeps its direction for several bars; one print a bar (so bar i is print i), a last print 400 ms later. Each print has a random $ and aggressor, unrelated to the price.
fn tape(seed: u64) -> Tape {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut rnd = |n: u64| {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (s >> 33) % n
    };
    let (mut t, mut p, mut v, mut bm) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut x, mut step, mut side) = (10_000i32, 0i32, false);
    for i in 0..LEAD + 400 {
        if i >= LEAD {
            if rnd(9) == 0 {
                step = i32::try_from(rnd(13)).unwrap_or(0) - 6;
            }
            x += step + i32::try_from(rnd(3)).unwrap_or(0) - 1;
        }
        if rnd(7) == 0 {
            side = !side;
        }
        t.push(T0 + i64::try_from(i).unwrap_or(0) * W + 10);
        p.push(f64::from(x) / 100.0);
        v.push(f64::from(u32::try_from(rnd(900)).unwrap_or(0) + 100));
        bm.push(side);
    }
    t.push(t[t.len() - 1] + 400);
    p.push(p[p.len() - 1]);
    v.push(100.0);
    bm.push(false);
    Tape { t, p, v, bm }
}

fn base_cfg() -> MacdCfg {
    MacdCfg {
        mode: MacdMode::Only,
        rule: RULE_P,
        bar_ms: W,
        ..MacdCfg::OFF
    }
}

const WIDE: SecondSet = SecondSet {
    fast: 4,
    slow: 78,
    sig: 30,
    zero: false,
};

fn pos(x: &Tape, ie: usize, sd: f64) -> PosIn<'_> {
    PosIn {
        t: &x.t,
        p: &x.p,
        ie,
        entry_p: x.p[ie],
        sd,
        lat: LAT,
        tick: TICK,
        stop: 0.0,
        arm_t: i64::MIN,
        bm: None,
    }
}

fn walked(x: &Tape) -> Option<Exit> {
    let last = x.t.len() - 1;
    Some(Exit {
        standing: None,
        kx: last,
        kt: last,
        xp: x.p[last],
        how: 0,
        net: 0.0,
        mfe: 0.0,
        mae: 0.0,
    })
}

fn run(x: &Tape, ie: usize, sd: f64, cfg: &MacdCfg, ctx: &ExitCtx) -> (Exit, Shape) {
    macd_exit_ctx(&pos(x, ie, sd), cfg, walked(x), None, ctx).expect("a walked position")
}

/// The bar of rule P with `n` weaker bars in a row on `u` (the histogram in the position's favour), the fill on bar `b0`.
fn expect_break(u: &[f64], b0: usize, n: u32) -> Option<usize> {
    let arm = (b0..u.len()).find(|&b| u[b] > 0.0 && u[b - 1] <= 0.0)?;
    let mut count = 0;
    for b in b0 + 1..u.len() {
        count = if u[b] < u[b - 1] && (count > 0 || (arm <= b && u[b - 1] > 0.0)) {
            count + 1
        } else {
            0
        };
        if count >= n {
            return Some(b);
        }
    }
    None
}

fn favour(series: &[f64], set: (u32, u32, u32), sd: f64) -> Vec<f64> {
    ref_hist(&series[..series.len() - 1], set)
        .iter()
        .map(|h| sd * h)
        .collect()
}

/// `expect_break` under `pa=1`: a lot entered when the last closed bar is in its favour is armed from that bar, every other lot waits for the cross. The fill's own bar is never the signal bar.
fn expect_break_armed(u: &[f64], b0: usize, n: u32) -> Option<usize> {
    if u[b0 - 1] <= 0.0 {
        return expect_break(u, b0, n);
    }
    let mut count = 0;
    for b in b0 + 1..u.len() {
        count = if u[b] < u[b - 1] && (count > 0 || u[b - 1] > 0.0) {
            count + 1
        } else {
            0
        };
        if count >= n {
            return Some(b);
        }
    }
    None
}

const FIRST: (u32, u32, u32) = (2, 39, 15);
const SECOND: (u32, u32, u32) = (4, 78, 30);

#[test]
fn the_count_needs_n_weaker_bars_in_a_row() {
    let (mut fired, mut later) = (0, 0);
    for seed in 0..SEEDS {
        let x = tape(seed);
        for sd in [1.0, -1.0] {
            let ie = LEAD + 40;
            let u = favour(&x.p, FIRST, sd);
            let mut prev = None;
            for n in 1..=4u32 {
                let cfg = MacdCfg {
                    count: n,
                    ..base_cfg()
                };
                let (ex, _) = run(&x, ie, sd, &cfg, &ExitCtx::default());
                let Some(b) = expect_break(&u, ie, n) else {
                    continue;
                };
                assert_eq!(
                    (ex.how, ex.kx),
                    (HOW_MACD, b + 1),
                    "seed {seed} sd {sd} n {n}"
                );
                fired += 1;
                later += usize::from(prev.is_some_and(|k| k < ex.kx));
                prev = Some(ex.kx);
            }
        }
    }
    assert!(fired > 300 && later > 100, "{fired} {later}");
}

#[test]
fn under_pa_a_lot_entered_in_its_colour_leaves_at_the_first_weaker_bar() {
    // lots entered in favour that leave earlier than without `pa`, lots entered against, and lots whose own bar is already weaker (it must not fire)
    let (mut earlier, mut against, mut weak_at_fill) = (0, 0, 0);
    for seed in 0..SEEDS {
        let x = tape(seed);
        for sd in [1.0, -1.0] {
            let u = favour(&x.p, FIRST, sd);
            for ie in (LEAD + 40..LEAD + 200).step_by(7) {
                for n in [1, 3] {
                    let Some(b) = expect_break_armed(&u, ie, n) else {
                        continue;
                    };
                    let plain = MacdCfg {
                        count: n,
                        ..base_cfg()
                    };
                    let cfg = MacdCfg {
                        armed_at_entry: true,
                        ..plain
                    };
                    let (ex, _) = run(&x, ie, sd, &cfg, &ExitCtx::default());
                    assert_eq!(
                        (ex.how, ex.kx),
                        (HOW_MACD, b + 1),
                        "seed {seed} sd {sd} ie {ie} n {n}"
                    );
                    // the shared series reads the same
                    let mut memo = MacdMemo::default();
                    let (shared, _) = macd_exit_ctx(
                        &pos(&x, ie, sd),
                        &cfg,
                        walked(&x),
                        Some(&mut memo),
                        &ExitCtx::default(),
                    )
                    .expect("a walked position");
                    assert_eq!((shared.how, shared.kx), (ex.how, ex.kx));
                    let (old, _) = run(&x, ie, sd, &plain, &ExitCtx::default());
                    if u[ie - 1] <= 0.0 {
                        assert_eq!((ex.how, ex.kx), (old.how, old.kx));
                        against += 1;
                    } else {
                        assert!(ex.kx <= old.kx);
                        earlier += usize::from(ex.kx < old.kx);
                        weak_at_fill += usize::from(u[ie] < u[ie - 1]);
                    }
                }
            }
        }
    }
    assert!(
        earlier > 300 && against > 300 && weak_at_fill > 100,
        "{earlier} {against} {weak_at_fill}"
    );
}

#[test]
fn the_flow_macd_reads_buys_minus_sells() {
    let (mut fired, mut told_apart) = (0, 0);
    let set = (4, 16, 8);
    for seed in 0..SEEDS {
        let x = tape(seed);
        let mut sum = 0.0;
        let cum: Vec<f64> =
            x.v.iter()
                .zip(&x.bm)
                .map(|(&v, &sell)| {
                    sum += if sell { -v } else { v };
                    sum
                })
                .collect();
        for sd in [1.0, -1.0] {
            let ie = LEAD + 40;
            let cfg = MacdCfg {
                flow: true,
                fast: set.0,
                slow: set.1,
                sig: set.2,
                ..base_cfg()
            };
            let ctx = ExitCtx {
                flow: Some((&x.v, &x.bm)),
                book: None,
                join: 0,
                own: 1.0,
            };
            let (ex, _) = run(&x, ie, sd, &cfg, &ctx);
            let Some(b) = expect_break(&favour(&cum, set, sd), ie, 1) else {
                continue;
            };
            assert_eq!((ex.how, ex.kx), (HOW_MACD, b + 1), "seed {seed} sd {sd}");
            fired += 1;
            // the same prints with the aggressors swapped: a flipped sign would give these exits
            let flipped: Vec<bool> = x.bm.iter().map(|&m| !m).collect();
            let other = ExitCtx {
                flow: Some((&x.v, &flipped)),
                book: None,
                join: 0,
                own: 1.0,
            };
            told_apart += usize::from(run(&x, ie, sd, &cfg, &other).0.kx != ex.kx);
        }
    }
    assert!(fired > 80 && told_apart > fired / 2, "{fired} {told_apart}");
}

#[test]
fn a_flow_cell_without_the_aggressor_side_is_refused() {
    let x = tape(1);
    let cfg = MacdCfg {
        flow: true,
        ..base_cfg()
    };
    assert!(macd_exit(&pos(&x, LEAD + 40, 1.0), &cfg, walked(&x)).is_none());
}

#[test]
fn one_memo_keeps_the_price_and_the_flow_series_apart() {
    let mut differ = 0;
    for seed in 0..SEEDS {
        let x = tape(seed);
        let mut memo = MacdMemo::default();
        let ctx = ExitCtx {
            flow: Some((&x.v, &x.bm)),
            book: None,
            join: 0,
            own: 1.0,
        };
        // a count of 2 puts the price reading on the keyed scan too, on the same series key but for the source
        let price = MacdCfg {
            count: 2,
            ..base_cfg()
        };
        let flow = MacdCfg {
            flow: true,
            ..price
        };
        for ie in [LEAD + 20, LEAD + 90] {
            let mut got = Vec::new();
            for cfg in [price, flow, price, flow] {
                let (ex, _) =
                    macd_exit_ctx(&pos(&x, ie, 1.0), &cfg, walked(&x), Some(&mut memo), &ctx)
                        .expect("a walked position");
                assert_eq!(
                    ex.kx,
                    run(&x, ie, 1.0, &cfg, &ctx).0.kx,
                    "seed {seed} ie {ie}"
                );
                got.push(ex.kx);
            }
            differ += usize::from(got[0] != got[1]);
        }
    }
    assert!(differ > 60, "{differ}");
}

/// A book of one other lot at price `q`, filled long ago.
fn one_other(q: f64) -> impl Fn(i64) -> BookAt {
    move |_| BookAt {
        sum_inv: 1.0 / q,
        weight: 1.0,
        first: T0,
        newest: T0,
    }
}

/// The position's result at the close of bar `g`, lots at `lots`.
fn net_at(x: &Tape, g: usize, sd: f64, lots: &[f64]) -> f64 {
    let out = x.p[g] - sd * 2.0 * TICK;
    lots.iter().map(|&q| sd * (out - q) / q * 1e4).sum::<f64>() / lots.len() as f64 - MK - TK
}

#[test]
fn a_position_in_plus_is_handed_over_and_one_in_minus_leaves_at_the_break() {
    let (mut held, mut left, mut moved, mut turned, mut strict_cut) = (0, 0, 0, 0, 0);
    let cfg = MacdCfg {
        handover: true,
        second: Some(WIDE),
        ..base_cfg()
    };
    let strict = MacdCfg {
        strict: true,
        ..cfg
    };
    for seed in 0..SEEDS {
        let x = tape(seed);
        for sd in [1.0, -1.0] {
            for ie in [LEAD + 20, LEAD + 77, LEAD + 140] {
                let u = favour(&x.p, FIRST, sd);
                let Some(b) = expect_break(&u, ie, 1) else {
                    continue;
                };
                let s = favour(&x.p, SECOND, sd);
                let entry = x.p[ie];
                // no other lot, a far better one, a far worse one
                let mut signs = Vec::new();
                for other in [None, Some(entry - sd * 3.0), Some(entry + sd * 3.0)] {
                    let lots: Vec<f64> = std::iter::once(entry).chain(other).collect();
                    let net = net_at(&x, b, sd, &lots);
                    let book = other.map(one_other);
                    let ctx = ExitCtx {
                        flow: None,
                        book: book.as_ref().map(|f| f as &dyn Fn(i64) -> BookAt),
                        join: 0,
                        own: 1.0,
                    };
                    let (ex, sh) = run(&x, ie, sd, &cfg, &ctx);
                    assert!((sh.hs.net - net).abs() < 1e-7, "{} {net}", sh.hs.net);
                    assert_eq!(bar_of(sh.hs.t - W, 0, W), bar_of(x.t[b], 0, W));
                    signs.push(net > 0.0);
                    if net <= 0.0 {
                        assert_eq!((ex.how, ex.kx), (HOW_MACD, b + 1), "seed {seed} sd {sd}");
                        assert_eq!(sh.hs.hand, 0);
                        left += 1;
                        continue;
                    }
                    held += 1;
                    assert_eq!(sh.hs.hand, sh.hs.t);
                    let Some(g) = (b..s.len()).find(|&g| s[g] < s[g - 1]) else {
                        continue;
                    };
                    assert_eq!((ex.how, ex.kx), (HOW_MACD, g + 1), "seed {seed} sd {sd}");
                    moved += usize::from(g > b);
                    let minus = (b + 1..=g)
                        .filter(|&k| net_at(&x, k, sd, &lots) <= 0.0)
                        .count();
                    assert!((sh.hs.minus_s - 0.1 * minus as f64).abs() < 1e-9);
                    // strict: gone at the first bar close in minus
                    let want = (b + 1..g)
                        .find(|&k| net_at(&x, k, sd, &lots) <= 0.0)
                        .unwrap_or(g);
                    let (ex, _) = run(&x, ie, sd, &strict, &ctx);
                    assert_eq!(ex.kx, want + 1, "seed {seed} sd {sd} strict");
                    strict_cut += usize::from(want < g);
                }
                turned += usize::from(signs.windows(2).any(|w| w[0] != w[1]));
            }
        }
    }
    assert!(
        held > 100 && left > 100 && moved > 30 && turned > 50 && strict_cut > 3,
        "{held} {left} {moved} {turned} {strict_cut}"
    );
}

#[test]
fn the_average_is_weighted_by_the_dollars_filled() {
    let cfg = MacdCfg {
        handover: true,
        second: Some(WIDE),
        ..base_cfg()
    };
    let mut told_apart = 0;
    for seed in 0..SEEDS {
        let x = tape(seed);
        for sd in [1.0, -1.0] {
            let ie = LEAD + 40;
            let Some(b) = expect_break(&favour(&x.p, FIRST, sd), ie, 1) else {
                continue;
            };
            let (entry, out) = (x.p[ie], x.p[b] - sd * 2.0 * TICK);
            // a lot far worse than the price now, filled with a twentieth of a lot
            let (q, small) = (entry + sd * 3.0, 0.05);
            let r = |p: f64| sd * (out - p) / p * 1e4;
            let filled = (r(entry) + small * r(q)) / (1.0 + small) - MK - TK;
            let equal = (r(entry) + r(q)) / 2.0 - MK - TK;
            let book = move |_| BookAt {
                sum_inv: small / q,
                weight: small,
                first: T0,
                newest: T0,
            };
            let ctx = ExitCtx {
                flow: None,
                book: Some(&book),
                join: 0,
                own: 1.0,
            };
            let (_, sh) = run(&x, ie, sd, &cfg, &ctx);
            assert!((sh.hs.net - filled).abs() < 1e-7, "{} {filled}", sh.hs.net);
            assert_eq!(sh.hs.hand != 0, filled > 0.0, "seed {seed} sd {sd}");
            told_apart += usize::from((filled > 0.0) != (equal > 0.0));
        }
    }
    assert!(told_apart > 10, "{told_apart}");
}

#[test]
fn a_hold_of_zero_is_rule_p_and_a_longer_one_moves_only_positions_in_plus() {
    let (mut same, mut moved) = (0, 0);
    for seed in 0..SEEDS {
        let x = tape(seed);
        for sd in [1.0, -1.0] {
            let ie = LEAD + 40;
            let hold = |ms| MacdCfg {
                handover: true,
                hold_ms: ms,
                ..base_cfg()
            };
            let (p, _) = run(&x, ie, sd, &base_cfg(), &ExitCtx::default());
            let (h0, _) = run(&x, ie, sd, &hold(0), &ExitCtx::default());
            let (h5, sh) = run(&x, ie, sd, &hold(500), &ExitCtx::default());
            assert_eq!(
                (p.kx, p.xp.to_bits()),
                (h0.kx, h0.xp.to_bits()),
                "seed {seed}"
            );
            same += usize::from(p.how == HOW_MACD);
            if sh.hs.net > 0.0 && h5.how == HOW_MACD {
                assert_eq!(h5.kx, p.kx + 5, "seed {seed} sd {sd}");
                moved += 1;
            } else if sh.hs.net <= 0.0 {
                assert_eq!(h5.kx, p.kx, "seed {seed} sd {sd}");
            }
        }
    }
    assert!(same > 60 && moved > 20, "{same} {moved}");
}

/// A hand-made long: a fall fills the rung at 99.00, a rise arms rule P, the rise flattening breaks it in plus (handed over, held 20 s); then a fall through the rung at 97.00 while the position is held. `back` = where the bar of that fill
/// closes (the new average is 98.00).
fn refill_scene(back: f64) -> (super::tests::ScanData, usize) {
    const N: usize = 700;
    let w0 = 1_790_000_000_000i64;
    let t: Vec<i64> = (0..N).map(|k| w0 + 10 + 100 * k as i64).collect();
    let p: Vec<f64> = (0..N)
        .map(|k| match k {
            0..=199 => 99.5,
            200 => 98.9,
            201..=230 => 98.95 + 0.022 * (k - 200) as f64,
            231..=259 => 99.61,
            260 => 96.9,
            _ => back,
        })
        .collect();
    let ns = usize::try_from((t[N - 1] - w0) / 1000 + 3).unwrap_or(0);
    let sa = super::grid::second_arrays(&t, &p, w0, LAT, ns);
    let gy = (0..ns)
        .map(|s| {
            let k = t.partition_point(|&v| v < w0 + LAT + 1000 * s as i64);
            k.checked_sub(1).map_or(f64::NAN, |k| p[k])
        })
        .collect();
    let d = super::tests::ScanData {
        t,
        p,
        w0,
        sa,
        gy,
        gc: vec![100.0; ns],
        gs: vec![1.0; ns],
        low: vec![100.0; ns],
        high: vec![100.0; ns],
        v: vec![1.0; ns],
        act: vec![true; ns],
        r10: vec![1.0; ns],
        r60: vec![1.0; ns],
    };
    (d, 260)
}

#[test]
fn a_rung_filled_while_the_position_is_held_joins_it_and_the_state_is_read_again() {
    use super::engine::gen_counted;
    for (back, minus) in [(96.9, true), (98.5, false)] {
        let (d, deep) = refill_scene(back);
        let nact = super::scan::next_armed(&d.act);
        let sc = super::tests::scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
        let prm = Params {
            share_min: 0.0,
            r10: &d.r10,
            r60: &d.r60,
            cap_n: 0,
            cap_mode: 1,
            reentry: false,
            lad: &[1.0, 3.0],
            macd: MacdCfg {
                handover: true,
                hold_ms: 20_000,
                bar_ms: 250,
                fast: 6,
                slow: 52,
                sig: 21,
                ..base_cfg()
            },
        };
        let (mut led, mut out) = (Ledger::new(), Vec::new());
        let mut dr = super::drops::Drops::default();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        gen_counted(
            &sc,
            i0,
            d.t.len() - 50,
            &prm,
            &mut led,
            &mut out,
            None,
            &mut dr,
        );
        assert_eq!(out.len(), 2, "{out:?}");
        let (a, b) = (&out[0], &out[1]);
        assert_eq!((a.p_in, b.p_in, b.ie), (99.0, 97.0, deep));
        let (ha, hb) = (a.shape.hs, b.shape.hs);
        assert!(ha.hand > 0 && ha.net > 0.0 && ha.hand < d.t[deep], "{ha:?}");
        // the fill bar of the deep rung ends 4 bars after the grid's bar 104
        let e_in = d.w0 + 26_250;
        assert!(hb.joined && hb.t == e_in, "{hb:?}");
        let first = |at: i64| d.t.partition_point(|&x| x < at + LAT);
        if minus {
            assert!(hb.net <= 0.0 && hb.hand == 0, "{hb:?}");
            assert_eq!((a.kx, b.kx), (first(e_in), first(e_in)));
        } else {
            assert!(hb.net > 0.0 && hb.hand == e_in, "{hb:?}");
            // each counts its hold from its own handover: the first from the break, the joined lot from its join bar
            assert_eq!(
                (a.kx, b.kx),
                (first(ha.hand + 20_000), first(e_in + 20_000))
            );
        }
    }
}

#[test]
fn the_engine_reads_the_average_of_the_lots_filled_by_the_break() {
    engine_handover(false);
}

#[test]
fn under_the_fill_cap_the_engine_weighs_each_lot_by_its_filled_dollars() {
    engine_handover(true);
}

/// The engine's handover over random scan data, the positions recounted from the fills; `capped`: the fill cap over random small prints, so lots are part-filled.
fn engine_handover(capped: bool) {
    use super::engine::gen_counted;
    use super::fillcap::FillView;
    use super::macd::{bar_end, HOW_TIMER};
    let (mut read, mut with_others, mut with_later, mut held) = (0usize, 0usize, 0usize, 0usize);
    let (mut joined, mut refills, mut weighed) = (0usize, 0usize, 0usize);
    // the wide set as the second exit, and a fixed hold: the set's histogram falls with the price, so only the hold is still on when a fall reaches a deeper rung
    for (seed, hold_ms) in (0..40u64).flat_map(|s| [(s, -1i64), (s, 5_000)]) {
        let d = super::tests::random_scan_data(700 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let nact = super::scan::next_armed(&d.act);
        // $ and aggressor per print: a few hundred $, so a 500 $ lot is often filled in part
        let v: Vec<f64> = (0..n).map(|k| ((k * 37 + 11) % 97) as f64 * 3.0).collect();
        let bm: Vec<bool> = (0..n).map(|k| (k * 29 + k / 7) % 5 < 2).collect();
        let mut sc = super::tests::scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
        if capped {
            sc.fill = Some(FillView {
                v: &v,
                bm: &bm,
                cap: 1.0,
                lot_usd: 500.0,
            });
        }
        let prm = Params {
            share_min: 0.0,
            r10: &d.r10,
            r60: &d.r60,
            cap_n: 0,
            cap_mode: 1,
            reentry: true,
            lad: &super::run::LAD,
            macd: MacdCfg {
                handover: true,
                hold_ms,
                second: (hold_ms < 0).then_some(WIDE),
                bar_ms: 250,
                fast: 6,
                slow: 52,
                sig: 21,
                ..base_cfg()
            },
        };
        let (mut led, mut out) = (Ledger::new(), Vec::new());
        let mut dr = super::drops::Drops::default();
        gen_counted(&sc, i0, n - 100, &prm, &mut led, &mut out, None, &mut dr);
        // the result of lot `i`'s position at the bar end `at`, counted from the fills themselves
        let position = |i: usize, at: i64| -> (f64, Vec<&Fill>) {
            let f = &out[i];
            let others: Vec<&Fill> = out
                .iter()
                .enumerate()
                .filter(|&(j, g)| j != i && g.sd == f.sd && sc.t[g.ie] < at && g.t_out > at)
                .map(|(_, g)| g)
                .collect();
            // the price close of the bar: the last print before its end
            let close = sc.p[sc.t.partition_point(|&t| t < at) - 1];
            let x = close - f.sd * 2.0 * sc.tick;
            let lots = || {
                others
                    .iter()
                    .map(|g| (g.p_in, g.w))
                    .chain(std::iter::once((f.p_in, f.w)))
            };
            let net = lots()
                .map(|(q, w)| w * f.sd * (x - q) / q * 1e4)
                .sum::<f64>()
                / lots().map(|l| l.1).sum::<f64>()
                - MK
                - TK;
            (net, others)
        };
        // the first print of the exit order's arrival; under the fill rules, of the exit's own aggressor side
        let sent = |at: i64, sd: f64| {
            let mut k = sc.t.partition_point(|&t| t < at + LAT);
            while capped && k < n && bm[k] != (sd > 0.0) {
                k += 1;
            }
            k
        };
        for (i, f) in out.iter().enumerate() {
            assert_ne!(f.how, HOW_TIMER);
            let hs = f.shape.hs;
            if hs.t == 0 {
                continue;
            }
            let (net, others) = position(i, hs.t);
            assert!(
                (hs.net - net).abs() < 1e-7,
                "seed {seed} lot {i}: {} read, {net} from the fills",
                hs.net
            );
            read += 1;
            // the state an equal weight a lot would give
            let close = sc.p[sc.t.partition_point(|&t| t < hs.t) - 1] - f.sd * 2.0 * sc.tick;
            let equal = others
                .iter()
                .map(|g| g.p_in)
                .chain(std::iter::once(f.p_in))
                .map(|q| f.sd * (close - q) / q * 1e4)
                .sum::<f64>()
                / (others.len() + 1) as f64
                - MK
                - TK;
            weighed += usize::from((equal > 0.0) != (hs.net > 0.0));
            joined += usize::from(hs.joined);
            with_others += usize::from(!others.is_empty());
            with_later += usize::from(others.iter().any(|g| g.ie > f.ie));
            // in minus: gone there, at the first print after the order's delay
            if hs.net <= 0.0 && f.how == HOW_MACD {
                assert_eq!(f.kx, sent(hs.t, f.sd), "seed {seed} lot {i}");
            }
            if hs.hand == 0 {
                continue;
            }
            held += usize::from(f.t_out > hs.t + 250);
            // a lot filled into the handed position: the state read again at its bar, in minus all leave
            for g in out.iter().filter(|g| g.sd == f.sd && sc.t[g.ie] >= hs.hand) {
                let e = bar_end(bar_of(sc.t[g.ie], 0, 250), 0, 250);
                if e < f.t_out && e < n as i64 + sc.t[n - 1] && position(i, e).0 <= 0.0 {
                    let by = sent(e, f.sd);
                    assert!(
                        f.kx <= by,
                        "seed {seed} lot {i}: held past a refill in minus"
                    );
                    refills += 1;
                }
            }
        }
    }
    assert!(
        read > 100 && with_others > 10 && with_later > 3 && held > 10 && joined > 0 && refills > 0,
        "{read} {with_others} {with_later} {held} {joined} {refills}"
    );
    assert!(
        capped == (weighed > 0),
        "lots the equal weight would have read the other way: {weighed}"
    );
}

/// The engine over a hand-made tape of prints `(ms from the grid's start, price)` with two sides of ladder `lad` around 101: the long rungs sit at `101 - lad[i]`, the shorts above 102 are never reached.
fn scene(prints: &[(i64, f64)], lad: &[f64], macd: MacdCfg) -> (Vec<Fill>, super::tests::ScanData) {
    use super::engine::gen_counted;
    let w0 = 1_790_000_000_000i64;
    let t: Vec<i64> = prints.iter().map(|x| w0 + x.0).collect();
    let p: Vec<f64> = prints.iter().map(|x| x.1).collect();
    let ns = usize::try_from((t[t.len() - 1] - w0) / 1000 + 3).unwrap_or(0);
    let sa = super::grid::second_arrays(&t, &p, w0, LAT, ns);
    let gy = (0..ns)
        .map(|s| {
            let k = t.partition_point(|&v| v < w0 + LAT + 1000 * s as i64);
            k.checked_sub(1).map_or(f64::NAN, |k| p[k])
        })
        .collect();
    let d = super::tests::ScanData {
        t,
        p,
        w0,
        sa,
        gy,
        gc: vec![101.0; ns],
        gs: vec![1.0; ns],
        low: vec![101.0; ns],
        high: vec![101.0; ns],
        v: vec![1.0; ns],
        act: vec![true; ns],
        r10: vec![1.0; ns],
        r60: vec![1.0; ns],
    };
    let out = {
        let nact = super::scan::next_armed(&d.act);
        let sc = super::tests::scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
        let prm = Params {
            share_min: 0.0,
            r10: &d.r10,
            r60: &d.r60,
            cap_n: 0,
            cap_mode: 1,
            reentry: false,
            lad,
            macd,
        };
        let (mut led, mut out) = (Ledger::new(), Vec::new());
        let mut dr = super::drops::Drops::default();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        gen_counted(
            &sc,
            i0,
            d.t.len() - 5,
            &prm,
            &mut led,
            &mut out,
            None,
            &mut dr,
        );
        out
    };
    (out, d)
}

fn held_cfg() -> MacdCfg {
    MacdCfg {
        handover: true,
        hold_ms: 20_000,
        bar_ms: 250,
        fast: 6,
        slow: 52,
        sig: 21,
        ..base_cfg()
    }
}

/// One print each 100 ms from 10 ms on, the prices of `f(k)` for `k < n`.
fn each_100(n: usize, f: impl Fn(usize) -> f64) -> Vec<(i64, f64)> {
    (0..n).map(|k| (10 + 100 * k as i64, f(k))).collect()
}

/// Verifier item 1: L at 100.00 (print 200), a quickening rise; in bar 96 the price falls to 99.00 (M) and closes at 99.80, where rule P breaks L in plus against the average 99.50: L is held. M breaks later near 99.40, in minus, and
/// leaves. F at 97.00 (print 350) fills long after: nothing it does may reach back past the decisions already made.
#[test]
fn a_later_fill_does_not_rewrite_the_read_of_a_lot_held_beside_a_sibling_that_left() {
    let prints = each_100(500, |k| match k {
        0..=199 => 100.5,
        200 => 99.95,
        201..=240 => 99.96 + 0.0004 * ((k - 200) * (k - 200)) as f64,
        241 => 98.95,
        242 => 99.8,
        243..=247 => 99.8 - 0.1 * (k - 242) as f64,
        248..=262 => 99.3,
        263..=300 => 99.3 + 0.0001 * ((k - 262) * (k - 262)) as f64,
        301..=349 => 99.44,
        350 => 96.9,
        _ => 99.2,
    });
    let (out, d) = scene(&prints, &[1.0, 2.0, 4.0], held_cfg());
    let at: Vec<f64> = out.iter().map(|f| f.p_in).collect();
    assert_eq!(at, [100.0, 99.0, 97.0], "{out:?}");
    let e1 = d.w0 + 24_250;
    let (l, m) = (&out[0], &out[1]);
    assert!(
        l.shape.hs.hand == e1 && l.shape.hs.net > 0.0,
        "{:?}",
        l.shape.hs
    );
    assert!(
        m.shape.hs.hand == 0 && m.shape.hs.net <= 0.0 && m.t_out < d.w0 + 35_000,
        "{:?} {}",
        m.shape.hs,
        m.t_out - d.w0
    );
    assert_eq!(
        l.kx,
        d.t.partition_point(|&x| x < e1 + 20_000 + LAT),
        "{:?}",
        l.shape.hs
    );
}

/// Verifier item 2: a handed lot's stop triggers at 35.010 s and its order (100 ms) fills at 35.110 s; a deeper rung fills at 35.060 s. The restart of the stop's window must leave the sent order alone.
#[test]
fn a_stop_order_already_sent_is_not_taken_back_by_a_later_fill() {
    let mut prints = each_100(500, |k| match k {
        0..=199 => 100.5,
        200 => 99.95,
        201..=240 => 99.96 + 0.0004 * ((k - 200) * (k - 200)) as f64,
        241..=349 => 100.6,
        350 => 98.9,
        _ => 98.5,
    });
    prints.insert(351, (35_060, 96.9));
    let cfg = MacdCfg {
        lat_ms: 100,
        stop: super::walk::StopCfg {
            x: 0.01,
            refr: super::walk::StopRef::Fill,
            grace_ms: 10_000,
            restart: true,
        },
        ..held_cfg()
    };
    let (out, d) = scene(&prints, &[1.0, 4.0], cfg);
    assert_eq!(
        out.iter().map(|f| f.p_in).collect::<Vec<_>>(),
        [100.0, 97.0],
        "{out:?}"
    );
    let l = &out[0];
    assert!(l.shape.hs.hand > 0, "{:?}", l.shape.hs);
    assert_eq!(
        (l.how, l.t_out - d.w0),
        (super::walk::HOW_STOP, 35_110),
        "{:?}",
        l.shape.hs
    );
}

/// Three rungs fill one after the other while the first lot's stop sleeps (10 s, restarted by
/// every fill). The second fill moves that stop; the third comes after the OLD trigger time and
/// before the new one, so the order was never sent and the stop has to move again.
#[test]
fn a_stop_moved_by_a_fill_is_not_read_as_sent_by_the_next_one() {
    let down = |m: f64| 99.95 - 0.007 * m - 3.7e-5 * m * m;
    let mut prints = each_100(800, |k| {
        let m = k as f64 - 200.0;
        match k {
            0..=199 => 100.5,
            200..=351 => down(m),
            352..=410 => down(151.0) + 0.00025 * (k as f64 - 351.0).powi(2),
            411..=419 => down(151.0) + 0.00025 * 59.0 * 59.0,
            _ => 99.5,
        }
    });
    let at = prints.partition_point(|x| x.0 < 35_000);
    prints.insert(at, (35_000, 96.9));
    let run = |handover: bool, hold_ms: i64| {
        let cfg = MacdCfg {
            lat_ms: 100,
            handover,
            hold_ms,
            stop: super::walk::StopCfg {
                x: 0.01,
                refr: super::walk::StopRef::Fill,
                grace_ms: 10_000,
                restart: true,
            },
            ..held_cfg()
        };
        let (out, d) = scene(&prints, &[1.0, 2.0, 4.0], cfg);
        out.iter()
            .map(|f| (f.t_in - d.w0, f.t_out - d.w0, f.how))
            .collect::<Vec<_>>()
    };
    let plain = run(false, -1);
    assert_eq!(plain.len(), 3, "{plain:?}");
    assert!(
        plain[2].0 >= 35_000 && plain[0].1 > plain[2].0,
        "the third fill comes while the first lot is open: {plain:?}"
    );
    assert_eq!(run(true, 0), plain, "leave at once = rule P");
}

/// The later fill restarts the stop's window inside its own bar: without it the stop would have taken the handed lot before the bar's end, so the lot is held there and the new one joins it.
#[test]
fn a_fill_that_restarts_the_stop_inside_its_own_bar_joins_the_held_lot() {
    // the rung at 97.00 fills 10 ms before the first lot's grace ends; the prints after it are under that lot's stop (99.00) and over the average
    let mut prints = each_100(500, |k| match k {
        0..=199 => 100.5,
        200 => 99.95,
        201..=240 => 99.96 + 0.0004 * ((k - 200) * (k - 200)) as f64,
        241..=299 => 100.6,
        _ => 98.9,
    });
    prints.insert(300, (30_000, 96.9));
    let cfg = MacdCfg {
        lat_ms: 100,
        stop: super::walk::StopCfg {
            x: 0.01,
            refr: super::walk::StopRef::Fill,
            grace_ms: 10_000,
            restart: true,
        },
        ..held_cfg()
    };
    let (out, d) = scene(&prints, &[1.0, 4.0], cfg);
    assert_eq!(
        out.iter().map(|f| f.p_in).collect::<Vec<_>>(),
        [100.0, 97.0],
        "{out:?}"
    );
    let (l, f) = (&out[0], &out[1]);
    assert!(l.shape.hs.hand > 0 && l.t_out > d.w0 + 31_000, "{l:?}");
    assert!(f.shape.hs.joined, "{:?}", f.shape.hs);
}

/// Verifier items 1 - 4 as a property: fills taken only up to a print `cut` (the tape and the grid are the whole ones) give the same lots as the full run up to there, and every exit decided before the cut is the same: nothing that
/// happens later rewrites a decision.
#[test]
fn a_later_fill_changes_no_decision_taken_before_it() {
    use super::engine::gen_counted;
    use super::walk::{StopCfg, StopRef};
    let (mut compared, mut held) = (0usize, 0usize);
    for seed in 0..30u64 {
        let d = super::tests::random_scan_data(900 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let nact = super::scan::next_armed(&d.act);
        let sc = super::tests::scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
        for (hold_ms, strict, x) in [
            (5_000i64, false, 0.0),
            (5_000, true, 0.0),
            (-1, true, 0.0),
            (5_000, false, 0.002),
            (-1, false, 0.002),
        ] {
            let run = |to: usize| {
                let prm = Params {
                    share_min: 0.0,
                    r10: &d.r10,
                    r60: &d.r60,
                    cap_n: 0,
                    cap_mode: 1,
                    reentry: true,
                    lad: &super::run::LAD,
                    macd: MacdCfg {
                        hold_ms,
                        strict,
                        second: (hold_ms < 0).then_some(WIDE),
                        stop: StopCfg {
                            x,
                            refr: StopRef::Fill,
                            grace_ms: 3_000,
                            restart: true,
                        },
                        ..held_cfg()
                    },
                };
                let (mut led, mut out) = (Ledger::new(), Vec::new());
                let mut dr = super::drops::Drops::default();
                gen_counted(&sc, i0, to, &prm, &mut led, &mut out, None, &mut dr);
                out
            };
            let full = run(n - 100);
            for cut in [n / 4, n / 2, 3 * n / 4] {
                let short = run(cut);
                let lots = |v: &[Fill]| -> Vec<(bool, usize, usize)> {
                    let mut l: Vec<_> = v
                        .iter()
                        .filter(|f| f.ie < cut)
                        .map(|f| (f.sd > 0.0, f.rung, f.ie))
                        .collect();
                    l.sort_unstable();
                    l
                };
                assert_eq!(
                    lots(&short),
                    lots(&full),
                    "seed {seed} hh {hold_ms} strict {strict} x {x} cut {cut}: the lots"
                );
                // an exit decided before the cut: the signal's decision, or the stop's trigger (its fill here: no delay)
                let t_cut = d.t[cut - 1];
                for f in &short {
                    let sent = if f.shape.t_sig > 0 {
                        f.shape.t_sig
                    } else {
                        f.t_out
                    };
                    if sent >= t_cut {
                        continue;
                    }
                    let g = full
                        .iter()
                        .find(|g| (g.sd > 0.0, g.rung, g.ie) == (f.sd > 0.0, f.rung, f.ie))
                        .expect("the same lot");
                    assert_eq!(
                        (f.kx, f.how),
                        (g.kx, g.how),
                        "seed {seed} hh {hold_ms} strict {strict} x {x} cut {cut}: lot at {} of {:?} / {:?}",
                        f.ie,
                        f.shape.hs,
                        g.shape.hs
                    );
                    compared += 1;
                    held += usize::from(f.shape.hs.hand > 0);
                }
            }
        }
    }
    assert!(compared > 2000 && held > 200, "{compared} {held}");
}

#[test]
fn the_keys_round_trip_and_refuse_what_does_not_fit() {
    let base = "r2:120:2.5:a0.275@2:10:1:1:2880:0";
    let go = |tail: &str| super::run::parse_base(&format!("{base};{tail}"));
    for tail in [
        "mx=1;mr=P;mf=6;ms=52;mg=21;hs=1;zf=12;zs=104;zg=42",
        "mx=1;mr=P;mf=6;ms=52;mg=21;hs=1;zn=3;zf=6;zs=52;zg=21",
        "mx=1;mr=P;mf=6;ms=52;mg=21;hs=1;zf=16;zs=64;zg=32;zq=f",
        "mx=1;mr=P;mf=6;ms=52;mg=21;hs=1;hh=4000",
        "mx=1;mr=P;mf=6;ms=52;mg=21;hs=1;zf=12;zs=104;zg=42;hx=1",
        "mx=1;mr=P;mf=6;ms=52;mg=21;hs=1;hh=0;hl=1",
        "mx=1;mr=P;mf=6;ms=52;mg=21;pn=3",
        "mx=1;mr=P;mf=6;ms=52;mg=21;pn=3;pa=1",
        "mx=1;mr=P;mf=16;ms=64;mg=32;mq=f",
        "mx=1;mr=P;mf=6;ms=52;mg=21;hs=1;hh=0;fc=100;rn=1",
    ] {
        let a = go(tail).expect(tail);
        let name = super::run::base_name(&a);
        let (_, keys) = name.split_once(';').expect(tail);
        let back = super::run::parse_base(&format!("{base};{keys}")).expect(tail);
        assert_eq!(a, back, "{tail} -> {name}");
        assert!(a.extras().macd.keyed(), "{tail}");
    }
    for bad in [
        "mx=1;mr=P;hs=1",
        "mx=1;mr=P;hs=1;hh=100;zf=12;zs=104;zg=42",
        "mx=1;mr=P;hh=100",
        "mx=1;mr=P;zn=3;zf=6;zs=52;zg=21",
        "mx=1;mr=P;zq=f;hs=1;hh=1",
        "mx=1;mr=R;pn=2",
        "mx=1;mr=P;pn=0",
        "pa=1",
        "mx=1;mr=R;pa=1",
        "mx=1;mr=P;pa=1;zf=12;zs=104;zg=42",
        "mx=1;mr=P;pa=1;hs=1;hh=100",
        "mx=1;mr=P;hx=1",
        "mx=1;mr=P;hl=1",
        "mx=1;mr=P;pn=2;zf=12;zs=104;zg=42",
        "mq=f",
        "mx=2;mr=P;hs=1;hh=100;fc=100",
        "mx=1;mr=P;hs=1;hh=100;fs=1",
    ] {
        assert!(go(bad).is_err(), "{bad}");
    }
}

/// The same three fills under `sr=a`, where every fill moves the average and so every open lot's stop: the second fill's new trigger is what the third fill must read, not the old one.
#[test]
fn the_average_stop_moved_by_a_fill_is_not_read_as_sent_by_the_next_one() {
    let down = |m: f64| 99.95 - 0.007 * m - 3.7e-5 * m * m;
    let mut prints = each_100(800, |k| {
        let m = k as f64 - 200.0;
        match k {
            0..=199 => 100.5,
            200..=351 => down(m),
            352..=410 => down(151.0) + 0.00025 * (k as f64 - 351.0).powi(2),
            411..=419 => down(151.0) + 0.00025 * 59.0 * 59.0,
            _ => 99.5,
        }
    });
    let at = prints.partition_point(|x| x.0 < 35_000);
    prints.insert(at, (35_000, 96.9));
    let run = |handover: bool, hold_ms: i64| {
        let cfg = MacdCfg {
            lat_ms: 100,
            handover,
            hold_ms,
            stop: super::walk::StopCfg {
                x: 0.01,
                refr: super::walk::StopRef::Average,
                grace_ms: 10_000,
                restart: true,
            },
            ..held_cfg()
        };
        let (out, d) = scene(&prints, &[1.0, 2.0, 4.0], cfg);
        out.iter()
            .map(|f| (f.t_in - d.w0, f.t_out - d.w0, f.how))
            .collect::<Vec<_>>()
    };
    let plain = run(false, -1);
    assert_eq!(plain.len(), 3, "{plain:?}");
    // the first lot's stop from its own price (99.00) is due when its window ends at 30 s: the second fill moves it, the third comes while the lot is still open
    assert!(
        plain[2].0 >= 35_000 && plain[0].1 > plain[2].0,
        "the third fill comes while the first lot is open: {plain:?}"
    );
    assert_eq!(run(true, 0), plain, "leave at once = rule P");
}

/// One ladder rung at 100 under the stop from the average (`sr=a;sg=0`): the fill at print 200 (20 010 ms) at `filled_by`, one print 50 ms later at `inside` (before the exit order's arrival, `ml` 100), then a
/// quickening rise and a flat top.
fn stop_line_early(
    filled_by: f64,
    inside: f64,
    stop_x: f64,
    sl: i64,
) -> (Vec<Fill>, super::tests::ScanData) {
    let mut prints = each_100(500, |k| match k {
        0..=199 => 100.5,
        200 => filled_by,
        201..=240 => 99.96 + 0.0004 * ((k - 200) * (k - 200)) as f64,
        _ => 100.6,
    });
    prints.insert(201, (20_060, inside));
    let cfg = MacdCfg {
        lat_ms: 100,
        stop_lat_ms: sl,
        fast: 6,
        slow: 52,
        sig: 21,
        bar_ms: 250,
        stop: super::walk::StopCfg {
            x: stop_x,
            refr: super::walk::StopRef::Average,
            grace_ms: 0,
            restart: true,
        },
        ..base_cfg()
    };
    scene(&prints, &[1.0], cfg)
}

/// The check before the exit order's arrival reads the one trigger: `100 x (1 - 0.0007)` is under 99.93 by the last bit. The print on the level is the fill's own, which the walk from the latency on never reads.
#[test]
fn stop_line_the_early_check_takes_a_print_on_a_level_off_by_the_last_bit() {
    let (out, d) = stop_line_early(99.93, 99.96, 0.0007, 0);
    let l = &out[0];
    assert_eq!(l.p_in, 100.0, "{out:?}");
    assert_eq!(
        (l.how, l.t_out - d.w0),
        (super::walk::HOW_STOP, 20_110),
        "{l:?}"
    );
}

/// A stop sent before the exit order's arrival waits `sl`; the break that fills inside the wait takes the lot.
#[test]
fn stop_line_a_break_inside_the_wait_of_an_early_stop_wins() {
    let (out, d) = stop_line_early(99.95, 98.9, 0.01, 0);
    assert_eq!(out[0].how, super::walk::HOW_STOP, "{out:?}");
    let (out, d2) = stop_line_early(99.95, 98.9, 0.01, 20_000);
    let l = &out[0];
    assert_eq!(l.how, HOW_MACD, "{l:?}");
    assert!(l.t_out - d2.w0 < 40_000, "{l:?}");
    assert_eq!(l.shape.stop_sent - d.w0, 20_060, "{l:?}");
}

/// Two lots of a ladder under `sl`: the first lot's stop order left (35 010 ms) before the second lot filled (35 060 ms), and its handed hold ends long after: the order sent first counts, the first lot is not
/// walked again on the two lots' average (it would leave at once, its average in minus).
#[test]
fn stop_line_a_stop_order_on_its_way_is_not_taken_back_when_the_signal_wins() {
    let mut prints = each_100(500, |k| match k {
        0..=199 => 100.5,
        200 => 99.95,
        201..=240 => 99.96 + 0.0004 * ((k - 200) * (k - 200)) as f64,
        241..=349 => 100.6,
        350 => 98.9,
        _ => 98.5,
    });
    prints.insert(351, (35_060, 96.9));
    let cfg = MacdCfg {
        lat_ms: 100,
        stop_lat_ms: 10_000,
        stop: super::walk::StopCfg {
            x: 0.01,
            refr: super::walk::StopRef::Fill,
            grace_ms: 10_000,
            restart: true,
        },
        ..held_cfg()
    };
    let (out, d) = scene(&prints, &[1.0, 4.0], cfg);
    assert_eq!(
        out.iter().map(|f| f.p_in).collect::<Vec<_>>(),
        [100.0, 97.0],
        "{out:?}"
    );
    let l = &out[0];
    let end = l.shape.hs.hand + 20_000;
    assert!(l.shape.hs.hand > 0, "{l:?}");
    assert_eq!(l.how, HOW_MACD, "{l:?}");
    assert_eq!(l.shape.stop_sent - d.w0, 35_010, "{l:?}");
    assert!(
        l.t_out >= end + 100 && l.t_out < end + 200,
        "{} {end}",
        l.t_out
    );
}
