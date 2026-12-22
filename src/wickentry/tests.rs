//! Unit tests of the entry engines. The golden test holds the whole path (grid arrays, selector, arming, scan, ledger, base exit, both engines, cap / re-entry variants, two phases, two windows in a row with the ledger
//! carried across) to the numba kernels: `testdata/golden.txt` is written by `tools/p42/tk1125/wick_entry_golden.py` from the REAL Python code on the SAME synthetic tape (an integer generator, repeated below).
//! The equality on the month of the real tape is `tools/p42/tk1125/wick_entry_compare.py`.

use super::engine::{Fill, Ledger};
use super::filter::{
    ceil_f, filter_from_y, floor_f, grid_filter, tick_round, MedianWin, NW, SMIN, STEP,
};
use super::grid::{
    burst_base, burst_features, burst_features_at, gate_mask, grid_left, grid_right, move_r1,
    second_arrays, sel_mask, SecArrays, TapeIndex, MAIN_SELECTOR,
};
use super::run::{
    base_name, natr_at, parse_base, phase_arrays, phase_arrays_with, run_phase, Base, Config, Prof,
    TapeWin, ARM0, LAT, SHP, T0_MS, WARM,
};
use super::scan::sec_of;
use super::tape::{tick_of, DAY0};
use super::walk::{walk_centre, MK, TK};
use super::NH;
use crate::breakout::xgrid::xcols::date_of_day;

const GOLDEN: &str = include_str!("testdata/golden.txt");
const T0: i64 = 1_790_000_000_000;
const N: usize = 150_000;
const DFL: f64 = 3.0;
const TICK: f64 = 0.01;
const WIN1: (i64, i64) = (T0 + 3 * 3_600_000, T0 + 4 * 3_600_000);
const WIN2: (i64, i64) = (T0 + 4 * 3_600_000, T0 + 5 * 3_600_000 + 1_800_000);

/// The integer tape generator of `wick_entry_golden.synth_tape`.
fn synth_tape() -> (Vec<i64>, Vec<f64>) {
    let mut s: u64 = 11;
    let mut t = Vec::with_capacity(N);
    let mut p = Vec::with_capacity(N);
    let (mut tt, mut pp) = (T0, 10_000i64);
    for k in 0..N {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let dt = 50 + ((s >> 33) % 300) as i64;
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let st = ((s >> 33) % 5) as i64 - 2;
        tt += dt;
        pp += st;
        let (m, j) = (k / 2500, k % 2500);
        let mut bump = 0i64;
        if (100..140).contains(&j) {
            let u = (j - 100) as i64;
            let mag = if u < 15 {
                4 * u
            } else {
                (56 - 3 * (u - 15)).max(0)
            };
            bump = if m % 2 == 0 { -mag } else { mag };
        }
        t.push(tt);
        p.push((pp + bump) as f64 / 100.0);
    }
    (t, p)
}

fn ctx_arrays() -> (Vec<i64>, Vec<i16>) {
    let tk = vec![T0 + 3_600_000];
    let mut rank = vec![5i16; NH];
    let h_off = (T0 + 4 * 3_600_000 + 20 * 60_000 - T0_MS) / 3_600_000;
    rank[h_off as usize] = 25;
    (tk, rank)
}

fn same(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || a.to_bits() == b.to_bits()
}

struct GWin {
    d: i64,
    wend: i64,
    status: u8,
    n_act: usize,
    n_cand: usize,
    rows: Vec<Vec<f64>>,
}

struct GCase {
    name: String,
    phase: i64,
    wins: Vec<GWin>,
}

fn parse_f(x: &str) -> f64 {
    x.parse::<f64>().unwrap()
}

fn parse_golden() -> (Vec<GCase>, Vec<(i64, Vec<f64>)>) {
    let mut cases: Vec<GCase> = Vec::new();
    let mut grid: Vec<(i64, Vec<f64>)> = Vec::new();
    let mut gphase = 0i64;
    let mut in_grid = false;
    for ln in GOLDEN.lines() {
        if ln.starts_with('#') || ln.is_empty() {
            continue;
        }
        if let Some(r) = ln.strip_prefix("@case ") {
            let f: Vec<&str> = r.split(' ').collect();
            cases.push(GCase {
                name: f[0].to_string(),
                phase: f[1].parse().unwrap(),
                wins: Vec::new(),
            });
        } else if let Some(r) = ln.strip_prefix("@win ") {
            let f: Vec<&str> = r.split(' ').collect();
            cases.last_mut().unwrap().wins.push(GWin {
                d: f[0].parse().unwrap(),
                wend: f[1].parse().unwrap(),
                status: f[2].parse().unwrap(),
                n_act: f[3].parse().unwrap(),
                n_cand: f[4].parse().unwrap(),
                rows: Vec::new(),
            });
        } else if let Some(r) = ln.strip_prefix("@grid") {
            gphase = r.trim().parse().unwrap();
            in_grid = true;
        } else if ln.starts_with("@endgrid") {
            in_grid = false;
        } else if in_grid {
            grid.push((gphase, ln.split('\t').map(parse_f).collect()));
        } else {
            cases
                .last_mut()
                .unwrap()
                .wins
                .last_mut()
                .unwrap()
                .rows
                .push(ln.split('\t').map(parse_f).collect());
        }
    }
    (cases, grid)
}

#[test]
fn day_constants() {
    assert_eq!(date_of_day(DAY0), "2025-12-12");
    assert_eq!(T0_MS, 1_765_497_600_000);
    assert_eq!(NH, 8088);
}

#[test]
fn golden_fills_equal_the_numba_kernels() {
    let (t, p) = synth_tape();
    let (tk, rank) = ctx_arrays();
    let (cases, _) = parse_golden();
    assert!(cases.len() >= 10, "the fixture has {} cases", cases.len());
    let mut phases: Vec<i64> = cases.iter().map(|c| c.phase).collect();
    phases.dedup();
    let mut total_rows = 0usize;
    let mut with_fills = 0usize;
    for ph in phases {
        let cs: Vec<&GCase> = cases.iter().filter(|c| c.phase == ph).collect();
        let cfgs: Vec<Config> = cs
            .iter()
            .map(|c| Config {
                base: parse_base(&c.name).unwrap(),
                phase: ph,
                lat: LAT,
            })
            .collect();
        let idx: Vec<usize> = (0..cfgs.len()).collect();
        let mut leds: Vec<Ledger> = (0..cfgs.len()).map(|_| Ledger::new()).collect();
        for wi in 0..cs[0].wins.len() {
            let (d, wend) = (cs[0].wins[wi].d, cs[0].wins[wi].wend);
            let i0 = t.partition_point(|&x| x < d);
            let i1 = t.partition_point(|&x| x <= wend);
            let tw = TapeWin {
                t: t.clone(),
                p: p.clone(),
                i0,
                i1,
                tick: TICK,
                mm: Default::default(),
                fill: None,
            };
            let res = run_phase(
                &tw,
                d,
                wend,
                DFL,
                &tk,
                &rank,
                ph,
                &cfgs,
                &idx,
                &mut leds,
                &mut Prof::default(),
            );
            for (ci, o) in res {
                let g = &cs[ci].wins[wi];
                let tag = format!("{} ph{} win{}", cs[ci].name, ph, wi);
                assert_eq!((g.d, g.wend), (d, wend), "{tag}");
                assert_eq!(o.status, g.status, "{tag} status");
                assert_eq!(o.n_act, g.n_act, "{tag} n_act");
                assert_eq!(o.fills.len(), g.n_cand, "{tag} n_cand");
                assert_eq!(g.rows.len(), g.n_cand, "{tag} fixture rows");
                for (k, (f, r)) in o.fills.iter().zip(&g.rows).enumerate() {
                    let mine = [
                        f.rung as f64,
                        f.sd,
                        f.ie as f64,
                        f.t_in as f64,
                        f.p_in,
                        f.level,
                        f.centre,
                        f.sigma,
                        f.unit,
                        f.target,
                        f.sec as f64,
                        f.kx as f64,
                        f.t_out as f64,
                        f.p_out,
                        f64::from(f.how),
                        f.net,
                        f.mfe,
                        f.mae,
                        f64::from(f.nth),
                        f.share,
                        f64::from(f.nsame),
                    ];
                    let r3 = matches!(cfgs[ci].base, Base::R3 { .. });
                    for (c, (a, b)) in mine.iter().zip(r).enumerate() {
                        // gen_r3's row has no exit price; gen_candidates_r2's row has no nth / share / nsame
                        let skip = (c == 13 && r3) || (c >= 18 && !r3);
                        assert!(
                            skip || same(*a, *b),
                            "{tag} fill {k} col {c}: {a:?} vs {b:?}"
                        );
                    }
                }
                total_rows += g.rows.len();
                with_fills += usize::from(g.n_cand > 0);
            }
        }
    }
    assert!(total_rows >= 60, "the fixture holds {total_rows} fills");
    assert!(with_fills >= 12, "{with_fills} windows with fills");
}

#[test]
fn golden_grid_arrays() {
    let (t, p) = synth_tape();
    let (tk, rank) = ctx_arrays();
    let (_, grid) = parse_golden();
    assert!(grid.iter().filter(|(ph, _)| *ph == 0).count() > 100);
    let d = T0 + 3 * 3_600_000;
    let wend = T0 + 4 * 3_600_000;
    let w0 = (d - WARM).div_euclid(STEP) * STEP; // phase 0: the fixture dumps the first window of the first case at phase 0
    let ns = ((t[t.len() - 1] - w0).div_euclid(STEP) + 1) as usize;
    let (y, c, sg) = grid_filter(&t, &p, w0, ns);
    let ns1 = c.len();
    let lo = grid_left(w0, d, ns1);
    let hi = grid_right(w0, wend, ns1);
    let sel = sel_mask(&MAIN_SELECTOR, w0, lo, hi, ns1, &tk, &rank, T0_MS);
    let s0 = second_arrays(&t, &p, w0, 0, ns1);
    let r1 = move_r1(&s0, ns1);
    let bb = burst_base(&s0, ns1);
    let f10 = burst_features(&bb, &y, 10);
    let f60 = burst_features(&bb, &y, 60);
    let act = gate_mask(&sel, &r1, &sg, 1.5);
    let mut n = 0;
    for (_, r) in grid.iter().filter(|(ph, _)| *ph == 0) {
        let s = r[0] as usize;
        if s >= ns1 {
            continue;
        }
        let mine = [
            y[s],
            c[s],
            sg[s],
            r1[s],
            f10.low[s],
            f10.high[s],
            f10.r[s],
            f10.v[s],
            f60.r[s],
            f64::from(u8::from(sel[s])),
            f64::from(u8::from(act[s])),
        ];
        for (k, (a, b)) in mine.iter().zip(&r[1..]).enumerate() {
            assert!(same(*a, *b), "second {s} col {k}: {a:?} vs {b:?}");
        }
        n += 1;
    }
    assert!(n > 100, "{n} grid rows compared");
    assert!(
        act.iter().any(|x| *x),
        "no armed second in the fixture window"
    );
    assert!(sel.iter().any(|x| *x) && sel.iter().any(|x| !*x));
}

#[test]
fn roll_matches_the_naive_window() {
    let (t, p) = synth_tape();
    let ns1 = 3000;
    let s0 = second_arrays(&t[..20_000], &p[..20_000], T0, 0, ns1);
    let bb = burst_base(&s0, ns1);
    let y: Vec<f64> = (0..ns1).map(|s| 100.0 + (s % 7) as f64 * 0.01).collect();
    for w in [5usize, 10, 60] {
        let f = burst_features(&bb, &y, w);
        for s in 0..ns1 {
            let a = s.saturating_sub(w - 1);
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            let mut v = 0.0f64;
            for q in a..=s {
                let (l, h) = if q >= 1 && s0.smin[q - 1].is_finite() {
                    (s0.smin[q - 1], s0.smax[q - 1])
                } else {
                    (f64::INFINITY, f64::NEG_INFINITY)
                };
                lo = lo.min(l);
                hi = hi.max(h);
                if l.is_finite() {
                    v = v.max(h - l);
                }
            }
            let (lo, hi) = (lo.min(y[s]), hi.max(y[s]));
            assert!(
                same(f.low[s], lo)
                    && same(f.high[s], hi)
                    && same(f.r[s], hi - lo)
                    && same(f.v[s], v),
                "w {w} s {s}"
            );
        }
    }
}

#[test]
fn grid_search_helpers_match_a_linear_scan() {
    let w0 = 1_000_000;
    let n = 50;
    for x in [
        900_000i64, 1_000_000, 1_000_001, 1_024_999, 1_025_000, 1_049_000, 1_049_001, 2_000_000,
    ] {
        let left = (0..n).find(|s| w0 + (*s as i64) * STEP >= x).unwrap_or(n);
        let right = (0..n).filter(|s| w0 + (*s as i64) * STEP <= x).count();
        assert_eq!(grid_left(w0, x, n), left, "left {x}");
        assert_eq!(grid_right(w0, x, n), right, "right {x}");
    }
}

#[test]
fn tick_round_sides() {
    assert_eq!(tick_round(100.004, 1.0, 0.01), 100.01);
    assert_eq!(tick_round(100.004, -1.0, 0.01), 100.0);
}

#[test]
fn decision_second_of_a_print() {
    assert_eq!(sec_of(1_004, 4, 0), 1);
    assert_eq!(sec_of(1_003, 4, 0), 0);
    assert_eq!(sec_of(2, 4, 0), -1);
}

#[test]
fn selector_needs_a_wick_and_a_rank() {
    let w0 = T0_MS + 10 * 3_600_000;
    let ns1 = 7_300;
    let rank_ok = vec![3i16; NH];
    let mut rank_off = rank_ok.clone();
    rank_off[11] = 21; // hour 11 after T0: rank 21 is outside the top 20
    let wick = vec![w0 - 3_600_000];
    let m = sel_mask(&MAIN_SELECTOR, w0, 0, ns1, ns1, &wick, &rank_ok, T0_MS);
    assert!(m.iter().all(|x| *x));
    let m2 = sel_mask(&MAIN_SELECTOR, w0, 0, ns1, ns1, &wick, &rank_off, T0_MS);
    assert!(
        !m2[3_700] && m2[10] && m2[7_250],
        "hour 11 is off, hours 10 and 12 are on"
    );
    let m3 = sel_mask(
        &MAIN_SELECTOR,
        w0,
        0,
        ns1,
        ns1,
        &[w0 - 25 * 3_600_000],
        &rank_ok,
        T0_MS,
    );
    assert!(
        m3.iter().all(|x| !*x),
        "a wick older than 24 h arms nothing"
    );
    let m4 = sel_mask(&MAIN_SELECTOR, w0, 100, 200, ns1, &wick, &rank_ok, T0_MS);
    assert!(
        !m4[99] && m4[100] && m4[199] && !m4[200],
        "only seconds lo..hi"
    );
}

/// A resting buy at 100.00 filled at print 5, the live centre at 100.05, the price jumps to 100.06 at print 20: the exit is the centre, maker both legs.
#[test]
fn base_exit_at_the_live_centre() {
    let t: Vec<i64> = (0..40).map(|i| 1_000_000 + 100 * i).collect();
    let mut p = vec![100.00; 40];
    for v in p.iter_mut().skip(20) {
        *v = 100.06;
    }
    let gc = vec![100.05; 20];
    let x = walk_centre(
        &t, &p, 5, 100.00, 1.0, 0.01, 4, &gc, 1_000_000, 100.00, 100.05,
    )
    .unwrap();
    assert_eq!((x.kx, x.how), (20, 0));
    assert!((x.xp - 100.05).abs() < 1e-9);
    assert!(
        (x.net - 2.2).abs() < 1e-6,
        "5 bps less two maker legs: {}",
        x.net
    );
    assert!((x.mfe - 6.0).abs() < 1e-6 && x.mae == 0.0);
}

/// A print inside the latency window already beyond the target: the order arrives too late and is a taker at the first print after it.
#[test]
fn base_exit_taker_when_the_target_is_already_through() {
    let t = vec![1_000_000, 1_000_002, 1_000_010, 1_000_020];
    let p = vec![100.00, 100.09, 100.09, 100.09];
    let gc = vec![100.05; 5];
    let x = walk_centre(
        &t, &p, 0, 100.00, 1.0, 0.01, 4, &gc, 1_000_000, 100.00, 100.05,
    )
    .unwrap();
    assert_eq!((x.kx, x.how), (2, 1));
    assert!((x.xp - 100.09).abs() < 1e-9);
    assert!((x.net - (9.0 - 1.4 - 3.5)).abs() < 1e-6, "{}", x.net);
}

#[test]
fn base_exit_end_of_tape() {
    let t: Vec<i64> = (0..10).map(|i| 1_000_000 + 100 * i).collect();
    let p = vec![100.00; 10];
    let gc = vec![100.05; 5];
    let end = walk_centre(
        &t, &p, 9, 100.00, 1.0, 0.01, 4, &gc, 1_000_000, 100.00, 100.05,
    )
    .unwrap();
    assert_eq!(
        (end.kx, end.how),
        (9, 3),
        "no print after the order: the end of the tape"
    );
    let run = walk_centre(
        &t, &p, 2, 100.00, 1.0, 0.01, 4, &gc, 1_000_000, 100.00, 100.05,
    )
    .unwrap();
    assert_eq!(
        (run.kx, run.how),
        (9, 3),
        "the centre never reached: the end of the tape"
    );
}

/// The base exit as it was before the per-second target and the two-division mfe / mae: the target and `r` are computed at every print.
fn walk_print_by_print(
    t: &[i64],
    p: &[f64],
    ie: usize,
    px: (f64, f64, f64, f64, f64),
    tm: (i64, i64),
    gc: &[f64],
) -> (usize, f64, u8, f64, f64, f64) {
    let (entry_p, sd, tick, lref, tgt) = px;
    let (lat, w0) = tm;
    let n = t.len();
    let half = 0.5 * tick;
    let ta = t[ie] + lat;
    let ns = gc.len() as i64;
    let mut j = ie;
    while j < n && t[j] < ta {
        j += 1;
    }
    let (mut mfe, mut mae) = (0.0f64, 0.0f64);
    let (kx, xp, how, fee);
    if j >= n {
        (kx, xp, how, fee) = (n - 1, p[n - 1], 3u8, TK);
    } else if sd * (p[j - 1] - tgt) > half {
        (kx, xp, how, fee) = (j, p[j], 1u8, TK);
        let r = sd * (p[j] - entry_p) / entry_p * 1e4;
        if r > mfe {
            mfe = r;
        }
        if r < mae {
            mae = r;
        }
    } else {
        let mut found = None;
        let mut k = j;
        while k < n {
            let s = sec_of(t[k], lat, w0).clamp(0, ns - 1);
            let tg = tick_round(lref + 1.0 * (gc[s as usize] - lref), sd, tick);
            let r = sd * (p[k] - entry_p) / entry_p * 1e4;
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
        (kx, xp, how, fee) = match found {
            Some((k, eff)) => (k, eff, 0u8, MK),
            None => (n - 1, p[n - 1], 3u8, TK),
        };
    }
    let net = sd * (xp - entry_p) / entry_p * 1e4 - MK - fee;
    (kx, xp, how, net, mfe, mae)
}

#[test]
fn floor_f_and_ceil_f_are_the_libm_ones_bit_for_bit() {
    let mut v: Vec<f64> = vec![
        0.0,
        -0.0,
        0.5,
        -0.5,
        1.5,
        -1.5,
        2.5,
        -2.5,
        0.499_999_999_999_999_94,
        -0.499_999_999_999_999_94,
        1e-9,
        -1e-9,
        1.0 - 1e-16,
        -1.0 + 1e-16,
        4_503_599_627_370_495.5,
        -4_503_599_627_370_495.5,
        2_251_799_813_685_247.5,
        -2_251_799_813_685_247.5,
        2_251_799_813_685_248.0,
        -2_251_799_813_685_248.0,
        1e18,
        -1e18,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    let mut s: u64 = 99;
    for k in 0..400_000 {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let u = (s >> 11) as f64 / (1u64 << 53) as f64;
        let x = match k % 4 {
            0 => (u - 0.5) * 2e6,
            1 => (u - 0.5) * 6.0,
            2 => ((u - 0.5) * 2e5).floor() + [0.0, 1e-9, -1e-9, 0.5, 1.0 - 1e-9][k % 5],
            _ => (u - 0.5) * 2e15,
        };
        v.push(x);
    }
    for x in v {
        assert!(same(floor_f(x), x.floor()), "floor {x:e}");
        assert!(same(ceil_f(x), x.ceil()), "ceil {x:e}");
        if x.is_finite() {
            assert_eq!(
                floor_f(x).to_bits(),
                x.floor().to_bits(),
                "floor bits {x:e}"
            );
            assert_eq!(ceil_f(x).to_bits(), x.ceil().to_bits(), "ceil bits {x:e}");
        }
    }
}

#[test]
fn base_exit_equals_the_print_by_print_walk() {
    let (t, p) = synth_tape();
    let m = 30_000;
    let (t, p) = (&t[..m], &p[..m]);
    let w0 = (T0 - WARM).div_euclid(STEP) * STEP + 250;
    let ns = ((t[m - 1] - w0).div_euclid(STEP) + 1) as usize;
    // the live centre of a second: the last print in it, shifted by a few cents (carried over the seconds without prints)
    let mut gc = vec![f64::NAN; ns];
    for (&tk, &pk) in t.iter().zip(p) {
        let s = sec_of(tk, 0, w0) as usize;
        gc[s] = pk + 0.01 * (((s * 7) % 9) as f64 - 4.0);
    }
    let mut last = p[0];
    for g in gc.iter_mut() {
        if g.is_nan() {
            *g = last;
        }
        last = *g;
    }
    let (mut by_how, mut cmp) = ([0usize; 4], 0usize);
    for ie in (0..m - 1).step_by(31).chain([m - 2, m - 1]) {
        for sd in [1.0f64, -1.0] {
            let entry_p = p[ie] - sd * 0.01;
            let lref = entry_p + sd * 0.02;
            let tgt = lref + sd * 0.03;
            let px = (entry_p, sd, 0.01, lref, tgt);
            let want = walk_print_by_print(t, p, ie, px, (4, w0), &gc);
            let x = walk_centre(t, p, ie, entry_p, sd, 0.01, 4, &gc, w0, lref, tgt).unwrap();
            assert_eq!((x.kx, x.how), (want.0, want.2), "ie {ie} sd {sd}");
            assert!(
                same(x.xp, want.1)
                    && same(x.net, want.3)
                    && same(x.mfe, want.4)
                    && same(x.mae, want.5),
                "ie {ie} sd {sd}: {x:?} vs {want:?}"
            );
            by_how[usize::from(x.how)] += 1;
            cmp += 1;
        }
    }
    assert!(cmp > 500 && by_how[0] > 50 && by_how[3] > 0, "{by_how:?}");
}

#[test]
fn ledger_prunes_and_keeps_its_capacity() {
    let mut l = Ledger::new();
    for i in 0..5000 {
        l.push(1000 + i as i64, 100.0, false);
    }
    assert_eq!(l.len(), super::engine::LEDGER);
    l.prune(1000 + 4000);
    assert_eq!(l.len(), super::engine::LEDGER - 4001);
}

#[test]
fn base_names_and_parsing() {
    let r0 = parse_base("r3:0.33:0:1:0").unwrap();
    assert_eq!(base_name(&r0), "r3:gate0.33-capnone-reoff");
    let w = parse_base("r2:10:p15:a0.33@1").unwrap();
    assert_eq!(base_name(&w), "r2:W10-p15-a0.33@10/60");
    assert_eq!(SHP[1], (10, 60));
    assert_eq!(
        base_name(&parse_base("r3:0.33:2:0:0").unwrap()),
        "r3:gate0.33-cap2-reoff-capdrop"
    );
    assert_eq!(
        base_name(&parse_base("r3:0:2:1:1").unwrap()),
        "r3:nogate-cap2-reon"
    );
    assert!(parse_base("r2:10:none:none").is_err());
    assert!(parse_base("r2:10:p15:d10").is_err());
    assert!(parse_base("r4:1").is_err());
    assert_eq!(LAT, 4);
    // TK-1125 G128: the R2 base of record (floor 2 % of the price), W120, the cap / re-entry tail and the arm
    let r2 = parse_base("r2:60:2:a0.33@0").unwrap();
    assert_eq!(base_name(&r2), "r2:W60-f2-a0.33@5/30");
    assert!(matches!(
        r2,
        Base::R2 {
            floor: Floor::Pct(f),
            cap_n: 0,
            reentry: false,
            arm: ARM0,
            ..
        } if f == 2.0
    ));
    assert_eq!(
        base_name(&parse_base("r2:120:p15:a0.33@0").unwrap()),
        "r2:W120-p15-a0.33@5/30"
    );
    assert_eq!(
        base_name(&parse_base("r2:120:p15:a0.33@0:3:1:1").unwrap()),
        "r2:W120-p15-a0.33@5/30-cap3-reon"
    );
    assert_eq!(
        base_name(&parse_base("r2:60:2:a0.33@0:5:1:0:720:1").unwrap()),
        "r2:W60-f2-a0.33@5/30-cap5-reoff-arm720m1k"
    );
    assert_eq!(
        base_name(&parse_base("r2:60:2:a0.33@0:0:1:1").unwrap()),
        "r2:W60-f2-a0.33@5/30-capnone-reon"
    );
    assert_eq!(
        base_name(&parse_base("r3:0.33:2:1:0:720:1").unwrap()),
        "r3:gate0.33-cap2-reoff-arm720m1k"
    );
    assert!(
        parse_base("r2:60:0:a0.33@0").is_err(),
        "a zero floor is no floor"
    );
    assert!(parse_base("r2:60:-1:a0.33@0").is_err());
    assert!(
        parse_base("r2:60:2:a0.33@0:2").is_err(),
        "cap without mode and re"
    );
    assert!(
        parse_base("r2:60:2:a0.33@0:2:1:0:720").is_err(),
        "arm needs both fields"
    );
}

/// The arm is the selector's window: a wick 2 h before the window arms the 24 h and the 12 h arm, not the 1 h arm (`wick_p7.py`: the main selector with `w` and `k` changed); the cap / re-entry tail on an R2 base
/// changes nothing when it is off and never lets `cap_n` same-side positions be exceeded when it is on; the floor in percent drops rungs shallower than the floor and keeps the base at a floor of 0.
#[test]
fn r2_arm_cap_and_percent_floor() {
    let (t, p) = synth_tape();
    let (tk, rank) = ctx_arrays();
    let names = [
        "r2:10:p15:a0.33@1",
        "r2:10:p15:a0.33@1:0:1:0",
        "r2:10:p15:a0.33@1:0:1:0:720:1",
        "r2:10:p15:a0.33@1:0:1:0:60:1",
        "r2:10:p15:a0.33@1:1:1:0",
        "r2:10:p15:a0.33@1:1:1:1",
        "r2:10:0.0001:a0.33@1",
        "r2:10:50:a0.33@1",
    ];
    let cfgs: Vec<Config> = names
        .iter()
        .map(|n| Config {
            base: parse_base(n).unwrap(),
            phase: 0,
            lat: LAT,
        })
        .collect();
    let idx: Vec<usize> = (0..cfgs.len()).collect();
    let mut leds: Vec<Ledger> = (0..cfgs.len()).map(|_| Ledger::new()).collect();
    let mut fills: Vec<Vec<usize>> = vec![Vec::new(); cfgs.len()];
    let mut nsame_max = vec![0u32; cfgs.len()];
    let mut status = vec![Vec::new(); cfgs.len()];
    for (d, wend) in [WIN1, WIN2] {
        let i0 = t.partition_point(|&x| x < d);
        let i1 = t.partition_point(|&x| x <= wend);
        let tw = TapeWin {
            t: t.clone(),
            p: p.clone(),
            i0,
            i1,
            tick: TICK,
            mm: Default::default(),
            fill: None,
        };
        let res = run_phase(
            &tw,
            d,
            wend,
            DFL,
            &tk,
            &rank,
            0,
            &cfgs,
            &idx,
            &mut leds,
            &mut Prof::default(),
        );
        for (ci, o) in res {
            status[ci].push(o.status);
            for f in &o.fills {
                fills[ci].push(f.ie);
                nsame_max[ci] = nsame_max[ci].max(f.nsame);
            }
        }
    }
    assert!(!fills[0].is_empty(), "the plain base has fills");
    assert_eq!(
        fills[0], fills[1],
        "explicit cap 0 / re-entry off = the plain base"
    );
    assert_eq!(
        fills[0], fills[2],
        "the 12 h arm arms the same seconds (the wick is 2 h old)"
    );
    assert!(
        fills[3].is_empty() && status[3].iter().all(|s| *s == 5),
        "the 1 h arm has no wick in range: status 5, no fills"
    );
    assert!(
        nsame_max[4] < 1,
        "cap 1: no fill with a same-side position open"
    );
    assert!(
        fills[4].len() <= 2 * fills[0].len(),
        "cap 1 (refused rung re-armed) makes no more than a few fills per rung"
    );
    assert!(!fills[5].is_empty(), "cap 1 with re-entry has fills");
    // a floor in percent is a different ladder from p15 (`dfloor` 1 x pct x the live centre, not 3 sigma), so its fills are not a superset of the p15 fills: the bit-equal check
    // against the numba kernels is the golden file (`r2:60:0.45`, `r2:60:0.6`), not a property here.
    assert!(
        fills[7].is_empty() && status[7].iter().all(|s| *s == 5 || *s == 0),
        "a floor of 50 % of the price takes every rung off"
    );
}

#[test]
fn natr_lookup_by_minute() {
    let w0 = T0_MS + 60_000 * 10;
    let natr = vec![
        0.001f32, 0.002, 0.003, 0.004, 0.005, 0.006, 0.007, 0.008, 0.009, 0.01, 0.011, 0.012,
    ];
    assert!(
        same(natr_at(&natr, w0, 0), f64::from(0.011f32)),
        "minute 10"
    );
    assert!(
        same(natr_at(&natr, w0, 60), f64::from(0.012f32)),
        "minute 11"
    );
    assert!(natr_at(&natr, w0, 120).is_nan(), "past the stored minutes");
    assert!(natr_at(&[], w0, 0).is_nan());
}

/// The filter as the walker copied it (a copy and a selection of the window for every query): the reference of the incremental median.
fn grid_filter_selecting(
    t: &[i64],
    p: &[f64],
    w0: i64,
    ns: usize,
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    use super::filter::{CL, KG, NW, SMIN};
    let n = t.len();
    let mut y = vec![0.0; ns + 1];
    let mut c = vec![0.0; ns + 1];
    let mut sg = vec![f64::NAN; ns + 1];
    let mut inn = vec![0.0; ns + 1];
    let (mut j, mut last) = (0usize, p[0]);
    for (s, ys) in y.iter_mut().enumerate() {
        let u = w0 + (s as i64) * STEP;
        while j < n && t[j] < u {
            last = p[j];
            j += 1;
        }
        *ys = last;
    }
    c[0] = y[0];
    let mut sig = f64::NAN;
    for s in 1..=ns {
        let mut e = y[s] - c[s - 1];
        inn[s] = e.abs();
        if s >= SMIN {
            if s % 10 == 0 || sig.is_nan() {
                let lo = (s + 1).saturating_sub(NW).max(1);
                let mut v = inn[lo..=s].to_vec();
                let h = v.len() >> 1;
                v.sort_by(f64::total_cmp);
                let m = if v.len() & 1 == 1 {
                    v[h]
                } else {
                    (v[h - 1] + v[h]) / 2.0
                };
                sig = 1.4826 * m;
            }
            let fl = 2e-4 * c[s - 1];
            sg[s] = if sig > fl { sig } else { fl };
            let lim = CL * sg[s];
            if e > lim {
                e = lim;
            } else if e < -lim {
                e = -lim;
            }
        }
        c[s] = c[s - 1] + KG * e;
    }
    (y, c, sg)
}

#[test]
fn incremental_median_equals_the_selection() {
    // two tapes: the integer random walk of the golden (ties everywhere) and a flat tape with rare ticks (many exact zeros in the window)
    let (t, p) = synth_tape();
    let w0 = (T0 - WARM).div_euclid(STEP) * STEP + 250;
    let ns = ((t[t.len() - 1] - w0).div_euclid(STEP) + 1) as usize;
    assert!(ns > 20_000);
    let a = grid_filter(&t, &p, w0, ns);
    let b = grid_filter_selecting(&t, &p, w0, ns);
    for s in 0..=ns {
        assert!(
            same(a.0[s], b.0[s]) && same(a.1[s], b.1[s]) && same(a.2[s], b.2[s]),
            "walk: second {s}"
        );
    }
    let mut tf = Vec::new();
    let mut pf = Vec::new();
    for k in 0..6000i64 {
        tf.push(T0 + k * 7_000);
        pf.push(
            100.0
                + if k % 97 == 0 {
                    0.01 * (k % 5) as f64
                } else {
                    0.0
                },
        );
    }
    let ns = ((tf[tf.len() - 1] - w0).div_euclid(STEP) + 1) as usize;
    let a = grid_filter(&tf, &pf, w0, ns);
    let b = grid_filter_selecting(&tf, &pf, w0, ns);
    for s in 0..=ns {
        assert!(
            same(a.0[s], b.0[s]) && same(a.1[s], b.1[s]) && same(a.2[s], b.2[s]),
            "flat: second {s}"
        );
    }
}

#[test]
fn sparse_features_equal_the_full_ones_at_armed_seconds() {
    let (t, p) = synth_tape();
    let w0 = (T0 - WARM).div_euclid(STEP) * STEP + 500;
    let ns = ((t[t.len() - 1] - w0).div_euclid(STEP) + 1) as usize;
    let (y, c, _) = grid_filter(&t, &p, w0, ns);
    let ns1 = c.len();
    let s0 = second_arrays(&t, &p, w0, 0, ns1);
    let bb = burst_base(&s0, ns1);
    let act: Vec<bool> = (0..ns1)
        .map(|s| s < 4 || s % 7 == 3 || s % 1000 == 999)
        .collect();
    // the widths around a block of the running extreme: 1, a few, as long as the grid and longer
    for w in [1usize, 2, 5, 7, 10, 30, 60, 120, 999, ns1 - 1, ns1, ns1 + 5] {
        let full = burst_features(&bb, &y, w);
        let sp = burst_features_at(&bb, &y, w, &act);
        let mut n = 0;
        for s in 0..ns1 {
            if act[s] {
                n += 1;
                assert!(same(full.low[s], sp.low[s]), "w{w} s{s} low");
                assert!(same(full.high[s], sp.high[s]), "w{w} s{s} high");
                assert!(same(full.r[s], sp.r[s]), "w{w} s{s} r");
                assert!(same(full.v[s], sp.v[s]), "w{w} s{s} v");
            } else {
                assert!(sp.low[s].is_nan() && sp.v[s].is_nan());
            }
        }
        assert!(n > 1000);
    }
}

#[test]
fn share_mask_at_armed_seconds_equals_the_full_array_mask() {
    use super::gridrun::{armed_seconds, share_mask};
    use super::run::share_of;
    let n = 400usize;
    let act: Vec<bool> = (0..n).map(|s| s % 5 == 2 || s < 3).collect();
    // the ranges are NaN at the unarmed seconds (the sparse features) and the long range is 0 at some armed ones
    let ra: Vec<f64> = (0..n)
        .map(|s| {
            if act[s] {
                (s % 13) as f64 * 0.5
            } else {
                f64::NAN
            }
        })
        .collect();
    let rb: Vec<f64> = (0..n)
        .map(|s| if act[s] { (s % 7) as f64 } else { f64::NAN })
        .collect();
    let armed = armed_seconds(&act);
    assert_eq!(armed.len(), act.iter().filter(|x| **x).count());
    let sh = share_of(&ra, &rb);
    for th in [0.2, 0.33, 1.0, 50.0] {
        let want: Vec<bool> = (0..n).map(|s| act[s] && sh[s] >= th).collect();
        let (got, any) = share_mask(n, &armed, &ra, &rb, th);
        assert_eq!(got, want, "th {th}");
        assert_eq!(any, want.iter().any(|x| *x), "th {th}");
    }
}

// ---- TK-1125 gap 7: the R2 grid (cells, the depth gate, the marks of a cell, the plan) ----

use super::cell::{cell_name, cell_spec, grid_gates, parse_cell, Floor, Gate};
use super::gridrun::{plan, Kind};
use super::marks::{realised, Closes, MarkFill, SeriesAcc, SeriesOut};
use crate::wickwalk::mtm::mtm_add;

#[test]
fn cells_parse_and_name_as_the_python_does() {
    let c = parse_cell("60:2:a0.33@0").unwrap();
    assert_eq!(cell_name(&c), "W60-f2-a0.33@5/30");
    assert_eq!(cell_spec(&c), "60:2:a0.33@0");
    assert_eq!(c.floor, Floor::Pct(2.0));
    assert_eq!(c.gate, Gate::Share { th: 0.33, q: 0 });
    assert_eq!(
        cell_name(&parse_cell("10:p15:none").unwrap()),
        "W10-p15-none"
    );
    assert_eq!(
        cell_name(&parse_cell("30:none:d10").unwrap()),
        "W30-none-d10"
    );
    assert_eq!(
        cell_name(&parse_cell("10:1:a0.2@2").unwrap()),
        "W10-f1-a0.2@20/120"
    );
    assert!(parse_cell("10:p15").is_err());
    assert!(parse_cell("10:p15:a0.2@3").is_err());
    assert!(parse_cell("10:p15:x").is_err());
    assert_eq!(grid_gates().len(), 9);
    let b = parse_base("g2:60:2:a0.33@0").unwrap();
    assert_eq!(base_name(&b), "r2:W60-f2-a0.33@5/30");
}

#[test]
fn the_grid_plan_has_the_stored_cells() {
    let pl = plan();
    // 1 reference + 16 floor-only passes + 128 gate-inside runs
    assert_eq!(pl.passes.len(), 1 + 16 + 128);
    assert_eq!(pl.cells.len(), 1 + 16 * 9 + 128);
    let n = |k: Kind| pl.cells.iter().filter(|c| c.kind == k).count();
    assert_eq!((n(Kind::Ref), n(Kind::Flag), n(Kind::Run)), (1, 144, 128));
    let names: Vec<&str> = pl.cells.iter().map(|c| c.name.as_str()).collect();
    for want in [
        "grid W10 f1 a0.33@20/120",
        "grid RUN W60-f2-a0.33@5/30",
        "grid W10 none none",
        "grid W60 f2 d10",
        "grid W60 none a0.33@20/120",
    ] {
        assert!(names.contains(&want), "{want}");
    }
    let mut u = names.clone();
    u.sort_unstable();
    u.dedup();
    assert_eq!(u.len(), names.len(), "the cell names are unique");
}

/// The E1 base through the grid cell with the same floor and gate gives the same fills as `r2:W:p15:a<th>@<q>`.
#[test]
fn g2_p15_share_equals_the_r2_base() {
    let (t, p) = synth_tape();
    let (tk, rank) = ctx_arrays();
    let names = ["r2:20:p15:a0.2@2", "g2:20:p15:a0.2@2"];
    let cfgs: Vec<Config> = names
        .iter()
        .map(|n| Config {
            base: parse_base(n).unwrap(),
            phase: 250,
            lat: LAT,
        })
        .collect();
    let idx = [0usize, 1];
    let mut leds: Vec<Ledger> = (0..2).map(|_| Ledger::new()).collect();
    let (d, wend) = (T0 + 3 * 3_600_000, T0 + 4 * 3_600_000);
    let tw = TapeWin {
        i0: t.partition_point(|&x| x < d),
        i1: t.partition_point(|&x| x <= wend),
        t,
        p,
        tick: TICK,
        mm: Default::default(),
        fill: None,
    };
    let res = run_phase(
        &tw,
        d,
        wend,
        DFL,
        &tk,
        &rank,
        250,
        &cfgs,
        &idx,
        &mut leds,
        &mut Prof::default(),
    );
    let (a, b) = (&res[0].1, &res[1].1);
    assert_eq!((a.status, a.n_act, a.n_cand), (b.status, b.n_act, b.n_cand));
    assert!(!a.fills.is_empty(), "the window must have fills");
    for (x, y) in a.fills.iter().zip(&b.fills) {
        assert_eq!((x.ie, x.kx, x.rung), (y.ie, y.kx, y.rung));
        assert!(same(x.net, y.net) && same(x.p_in, y.p_in) && same(x.centre, y.centre));
    }
}

/// A depth gate refuses the deep rungs: the cell with `d1` has fills that are a subset (by entry print) of the ungated cell's, none deeper than 1 V from its centre, and fewer.
#[test]
fn the_depth_gate_refuses_deep_rungs() {
    let (t, p) = synth_tape();
    let (tk, rank) = ctx_arrays();
    let (d, wend) = (T0 + 3 * 3_600_000, T0 + 5 * 3_600_000 + 1_800_000);
    let tw = TapeWin {
        i0: t.partition_point(|&x| x < d),
        i1: t.partition_point(|&x| x <= wend),
        t,
        p,
        tick: TICK,
        mm: Default::default(),
        fill: None,
    };
    let run = |names: &[String]| {
        let cfgs: Vec<Config> = names
            .iter()
            .map(|n| Config {
                base: parse_base(n).unwrap(),
                phase: 0,
                lat: LAT,
            })
            .collect();
        let idx: Vec<usize> = (0..names.len()).collect();
        let mut leds: Vec<Ledger> = names.iter().map(|_| Ledger::new()).collect();
        run_phase(
            &tw,
            d,
            wend,
            DFL,
            &tk,
            &rank,
            0,
            &cfgs,
            &idx,
            &mut leds,
            &mut Prof::default(),
        )
    };
    let depth = |f: &Fill| f.sd * (f.centre - f.p_in) / f.unit;
    // the threshold is the middle of the ungated cell's own depths, so the gate must refuse some rungs and keep others
    let first = run(&["g2:10:none:none".to_string()]);
    let ds: Vec<f64> = first[0].1.fills.iter().map(depth).collect();
    let lo = ds.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = ds.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    assert!(lo < hi, "the synthetic tape has rungs of different depth");
    let thr = (lo + hi) / 2.0;
    let res = run(&["g2:10:none:none".to_string(), format!("g2:10:none:d{thr}")]);
    let (all, gated) = (&res[0].1, &res[1].1);
    assert!(all.fills.len() > gated.fills.len());
    assert!(!gated.fills.is_empty());
    for f in &gated.fills {
        assert!(depth(f) <= thr + 1e-9);
    }
    assert!(
        all.fills.iter().any(|f| depth(f) > thr),
        "the ungated cell has a deeper rung"
    );
}

#[test]
fn realised_metrics_by_hand() {
    // (t_in, t_out, net bps): money = 500 x bps / 1e4
    let f = [
        (0, 100, 10.0),
        (50, 100, -30.0),
        (60, 200, 20.0),
        (100, 150, 5.0),
    ];
    let r = realised(&f);
    assert_eq!(r.trades, 4);
    assert!((r.net_usd - 0.25).abs() < 1e-12);
    // by exit: +0.5, -1.5 (both at 100, in file order), +0.25 (150), +1.0 (200): cum 0.5, -1.0, -0.75, 0.25; the largest fall from the peak 0.5 is 1.5
    assert!((r.dd_real_usd - 1.5).abs() < 1e-12);
    // 3 open at t = 60; at t = 100 two exits are taken before the entry
    assert_eq!(r.max_open, 3);
    assert_eq!(realised(&[]), Default::default());
}

/// The streaming series of a cell equals the walker's two-step computation (`mtm_add` into full series, then the loop of `walk_coin`) bit for bit, with a window whose positions are still open when the next window starts.
#[test]
fn streaming_series_equal_the_walker() {
    let mut s: u64 = 99;
    let mut rnd = |m: u64| -> u64 {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (s >> 33) % m
    };
    let ms0 = 1_000_000i64;
    let off = 50i64;
    let ns_series = 2_000usize;
    let mut tapes: Vec<(Vec<i64>, Vec<f64>)> = Vec::new();
    for (a, b) in [(1_000i64, 300_000i64), (150_000, 500_000)] {
        let (mut t, mut p) = (Vec::new(), Vec::new());
        let (mut tt, mut pp) = (ms0 + a, 100_000i64);
        while tt < ms0 + b {
            tt += 20 + rnd(400) as i64;
            pp += rnd(9) as i64 - 4;
            t.push(tt);
            p.push(pp as f64 / 1000.0);
        }
        tapes.push((t, p));
    }
    let d_b = ms0 + 150_000;
    // fills: (window, ie, kx, sd, pin, net bps); window A's fills enter anywhere and some stay open past d_b, window B's enter at or after d_b
    let mut fills: Vec<(usize, usize, usize, f64, f64, f64)> = Vec::new();
    for w in 0..2usize {
        let (t, p) = &tapes[w];
        let first = if w == 0 {
            0
        } else {
            t.partition_point(|&x| x < d_b)
        };
        let last = if w == 0 {
            t.partition_point(|&x| x < d_b)
        } else {
            t.len() - 40
        };
        let mut ies: Vec<usize> = (0..30)
            .map(|_| first + rnd((last - first) as u64) as usize)
            .collect();
        ies.sort_unstable();
        for ie in ies {
            let kx = (ie + 1 + rnd(2_500) as usize).min(t.len() - 1);
            let sd = if rnd(2) == 0 { 1.0 } else { -1.0 };
            fills.push((w, ie, kx, sd, p[ie], rnd(60) as f64 - 25.0));
        }
    }
    // the walker: full series, windows in order, the loop of `walk_coin`
    let mut ser_u = vec![0.0f64; ns_series];
    let mut ser_s = vec![0.0f64; ns_series];
    let (mut lo, mut hi, mut nm_all) = (usize::MAX, 0usize, 0usize);
    for w in 0..2usize {
        let fw: Vec<_> = fills.iter().filter(|f| f.0 == w).collect();
        let (t, p) = &tapes[w];
        // the walker's `Fill` (entry index, side, entry price) and the rows `stack_walk` returns (column 0 the exit index, column 4 the net bps)
        let wfills: Vec<crate::wickwalk::kernel::Fill> = fw
            .iter()
            .map(|f| crate::wickwalk::kernel::Fill {
                sd: f.3,
                ie: f.1,
                ep: f.4,
                level: 0.0,
                tgt: 0.0,
                sec: 0,
            })
            .collect();
        let rows: Vec<[f64; 8]> = fw
            .iter()
            .map(|f| {
                let mut r = [0.0f64; 8];
                r[0] = f.2 as f64;
                r[4] = f.5;
                r
            })
            .collect();
        let (nm, l, h) = mtm_add(
            t, p, ms0 as f64, off, &wfills, &rows, &mut ser_u, &mut ser_s,
        );
        nm_all += nm;
        lo = lo.min(l);
        hi = hi.max(h);
    }
    let (mut cs, mut pk_m, mut bt_m, mut pk_r, mut bt_r, mut minu) =
        (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for i in lo..=hi + 1 {
        cs += ser_s[i];
        let v = cs + ser_u[i];
        pk_m = pk_m.max(v);
        bt_m = bt_m.max(pk_m - v);
        pk_r = pk_r.max(cs);
        bt_r = bt_r.max(pk_r - cs);
        minu = minu.min(ser_u[i]);
    }
    assert!(
        nm_all > 1_000 && bt_m > 0.0 && bt_r > 0.0,
        "the case must have marks and falls"
    );
    // the streaming series: window A, finalise before the second of d_b, window B
    let mut acc = SeriesAcc::new();
    for w in 0..2usize {
        let (t, p) = &tapes[w];
        let cl = Closes::of(t, p, ms0);
        for f in fills.iter().filter(|f| f.0 == w) {
            acc.add(
                &cl,
                off,
                &MarkFill {
                    s_in: (t[f.1] - ms0).div_euclid(1000),
                    s_out: (t[f.2] - ms0).div_euclid(1000),
                    sd: f.3,
                    pin: f.4,
                    net_bps: f.5,
                    w: 1.0,
                },
            );
        }
        if w == 0 {
            acc.finalise_before((d_b - ms0).div_euclid(1000) + off);
        }
    }
    let out = acc.finish();
    assert_eq!(
        out,
        SeriesOut {
            dd_mtm: bt_m,
            dd_real: bt_r,
            float_min: minu,
            n_marks: nm_all as u64
        }
    );
}

#[test]
fn nh_is_the_hours_of_the_stored_window() {
    assert_eq!(
        i64::try_from(super::NH).unwrap(),
        (super::tape::DAY1 - super::tape::DAY0 + 1) * 24
    );
}

// ---- TK-1125: the candidate-second scan against the second-by-second scan ----

/// A random tape with its per-second arrays for the scan: gaps, empty seconds, prints before the grid, NaN and non-positive units, NaN sigma / last print.
pub(super) struct ScanData {
    pub(super) t: Vec<i64>,
    pub(super) p: Vec<f64>,
    pub(super) w0: i64,
    pub(super) sa: super::grid::SecArrays,
    pub(super) gy: Vec<f64>,
    pub(super) gc: Vec<f64>,
    pub(super) gs: Vec<f64>,
    pub(super) low: Vec<f64>,
    pub(super) high: Vec<f64>,
    pub(super) v: Vec<f64>,
    pub(super) act: Vec<bool>,
    pub(super) r10: Vec<f64>,
    pub(super) r60: Vec<f64>,
}

fn lcg(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *s >> 33
}

pub(super) fn random_scan_data(seed: u64) -> ScanData {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(7);
    let w0 = T0 + 1_000 * (lcg(&mut s) % 500) as i64;
    let n = 5000 + (lcg(&mut s) % 1500) as usize;
    let (mut t, mut p) = (Vec::with_capacity(n), Vec::with_capacity(n));
    let (mut tt, mut pp) = (w0 + LAT - 1_500, 10_000i64);
    for _ in 0..n {
        let gap = match lcg(&mut s) % 20 {
            0 => 1_500 + (lcg(&mut s) % 4_000) as i64,
            1..=2 => 0,
            _ => 1 + (lcg(&mut s) % 400) as i64,
        };
        tt += gap;
        let vol = if lcg(&mut s).is_multiple_of(40) {
            30
        } else {
            2
        };
        pp += (lcg(&mut s) % (2 * vol + 1)) as i64 - vol as i64;
        t.push(tt);
        p.push(pp as f64 / 100.0);
    }
    let ns = ((tt - w0 - LAT).div_euclid(STEP) + 3) as usize;
    let sa = second_arrays(&t, &p, w0, LAT, ns);
    let (mut gy, mut gc, mut gs) = (Vec::new(), Vec::new(), Vec::new());
    let (mut low, mut high, mut v, mut act) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut r10, mut r60) = (Vec::new(), Vec::new());
    let (mut j, mut last) = (0usize, f64::NAN);
    for sec in 0..ns {
        while j < n && t[j] < w0 + LAT + sec as i64 * STEP {
            last = p[j];
            j += 1;
        }
        gy.push(last);
        let c = last + 0.01 * ((lcg(&mut s) % 9) as f64 - 4.0);
        gc.push(c);
        gs.push(if lcg(&mut s).is_multiple_of(30) {
            f64::NAN
        } else {
            0.01 * (1 + lcg(&mut s) % 6) as f64
        });
        low.push(if lcg(&mut s).is_multiple_of(97) {
            f64::NEG_INFINITY
        } else {
            c - 0.01 * (lcg(&mut s) % 6) as f64
        });
        high.push(c + 0.01 * (lcg(&mut s) % 6) as f64);
        v.push(match lcg(&mut s) % 50 {
            0..=1 => f64::NAN,
            2 => 0.0,
            3 => -0.01,
            4 => f64::INFINITY,
            k => 0.01 * (1 + k % 4) as f64,
        });
        act.push(lcg(&mut s) % 100 < 30);
        r10.push((lcg(&mut s) % 10) as f64);
        r60.push((lcg(&mut s) % 12) as f64);
    }
    ScanData {
        t,
        p,
        w0,
        sa,
        gy,
        gc,
        gs,
        low,
        high,
        v,
        act,
        r10,
        r60,
    }
}

pub(super) fn scan_of<'a>(
    d: &'a ScanData,
    act: &'a [bool],
    nact: &'a [u32],
    flo: (f64, f64),
    cands: Option<&'a super::scan::Cands>,
) -> super::scan::Scan<'a> {
    super::scan::Scan {
        t: &d.t,
        p: &d.p,
        w0: d.w0,
        lat: LAT,
        tick: 0.01,
        gy: &d.gy,
        gc: &d.gc,
        gx: &d.gc,
        gs: &d.gs,
        lbase: [&d.low, &d.high],
        lunit: [&d.v, &d.v],
        dfloor: flo.0,
        dmaxv: flo.1,
        ihs: 0.0,
        act,
        nact,
        send: &d.sa.send,
        smin: &d.sa.smin,
        smax: &d.sa.smax,
        cands,
        fill: None,
        flow: None,
    }
}

#[test]
fn the_candidate_scan_equals_the_second_by_second_scan_on_random_inputs() {
    use super::run::LAD;
    use super::scan::next_armed;
    let (mut cmp, mut some, mut partial) = (0usize, 0usize, 0usize);
    for seed in 0..12u64 {
        let d = random_scan_data(seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let i1 = if seed % 3 == 0 { n } else { n - 150 };
        let base_nact = next_armed(&d.act);
        let armed: Vec<usize> = (0..d.act.len()).filter(|&s| d.act[s]).collect();
        // a pass mask: the arming mask and a thinner one (a share gate), both inside the base one
        let mut s = seed + 99;
        let thin: Vec<bool> = d
            .act
            .iter()
            .map(|&a| a && lcg(&mut s).is_multiple_of(2))
            .collect();
        let thin_nact = next_armed(&thin);
        for flo in [(0.0, 0.0), (1.0, 0.0), (0.0, 3.0), (1.0, 8.0)] {
            let base = scan_of(&d, &d.act, &base_nact, (flo.0, 0.0), None);
            let cd = base.build_cands(&armed, i0, i1, &LAD);
            for (act, nact) in [(&d.act, &base_nact), (&thin, &thin_nact)] {
                let want_sc = scan_of(&d, act, nact, flo, None);
                let got_sc = scan_of(&d, act, nact, flo, Some(&cd));
                // starts: the window start, the next prints (a second entered after its first print), the start of seconds, the last prints, and starts the table does not cover
                let mut starts: Vec<usize> =
                    vec![i0, i0 + 1, i0 + 2, i1 - 1, i0.saturating_sub(40)];
                for _ in 0..40 {
                    starts.push(i0 + (lcg(&mut s) as usize) % (i1 - i0));
                    let sec = (lcg(&mut s) as usize) % d.sa.send.len();
                    starts.push(d.sa.send[sec].min(i1 - 1).max(i0));
                }
                for &st in &starts {
                    for (sdi, sd) in [(0usize, 1.0f64), (1, -1.0)] {
                        for (rung, &dd) in LAD.iter().enumerate() {
                            for i1x in [i1, i1 - 7] {
                                let want = want_sc.next_entry(st, i1x, sdi, sd, dd);
                                let got = got_sc.entry(st, i1x, sdi, rung, sd, dd);
                                assert_eq!(
                                    format!("{got:?}"),
                                    format!("{want:?}"),
                                    "seed {seed} flo {flo:?} start {st} i1 {i1x} side {sdi} rung {rung}"
                                );
                                cmp += 1;
                                some += usize::from(want.is_some());
                                partial += usize::from(
                                    want.is_some()
                                        && st > 0
                                        && d.t.get(st - 1).is_some_and(|&tp| {
                                            sec_of(tp, LAT, d.w0) == sec_of(d.t[st], LAT, d.w0)
                                        }),
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        cmp > 100_000 && some > 5_000 && partial > 500,
        "{cmp} {some} {partial}"
    );
}

#[test]
fn gen_with_the_candidate_scan_gives_the_same_fills() {
    use super::engine::{gen, Params};
    use super::run::LAD;
    use super::scan::next_armed;
    let (mut fills, mut refused, mut cases) = (0usize, 0u64, 0usize);
    for seed in 0..10u64 {
        let d = random_scan_data(100 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let i1 = n - 100;
        let nact = next_armed(&d.act);
        let armed: Vec<usize> = (0..d.act.len()).filter(|&s| d.act[s]).collect();
        for flo in [(0.0, 0.0), (1.0, 6.0)] {
            let base = scan_of(&d, &d.act, &nact, (flo.0, 0.0), None);
            let cd = base.build_cands(&armed, i0, i1, &LAD);
            let plain = scan_of(&d, &d.act, &nact, flo, None);
            let cand = scan_of(&d, &d.act, &nact, flo, Some(&cd));
            for (share_min, cap_n, cap_mode, reentry) in [
                (0.0, 0, 1, false),
                (0.0, 2, 1, true),
                (0.4, 1, 0, true),
                (0.0, 3, 0, false),
            ] {
                let prm = Params {
                    share_min,
                    r10: &d.r10,
                    r60: &d.r60,
                    cap_n,
                    cap_mode,
                    reentry,
                    lad: &LAD,
                    macd: super::macd::MacdCfg::OFF,
                };
                let (mut la, mut lb) = (Ledger::new(), Ledger::new());
                let (mut fa, mut fb) = (Vec::new(), Vec::new());
                let ra = gen(&plain, i0, i1, &prm, &mut la, &mut fa);
                let rb = gen(&cand, i0, i1, &prm, &mut lb, &mut fb);
                assert_eq!(
                    format!("{fa:?}"),
                    format!("{fb:?}"),
                    "seed {seed} flo {flo:?}"
                );
                assert_eq!(
                    format!("{ra:?}"),
                    format!("{rb:?}"),
                    "seed {seed} flo {flo:?}"
                );
                fills += fa.len();
                refused += ra.price + ra.cap + ra.target + ra.gate;
                cases += 1;
            }
        }
    }
    assert!(
        cases == 80 && fills > 300 && refused > 50,
        "{cases} {fills} {refused}"
    );
}

/// TK-1125 engine speed-up 3: the pass over several rungs (`Scan::first_entries`) returns, for every rung, the entry and the refusal counters of the single-rung scan, bit for bit: every gate of the scan (unit, floor, depth gate, the
/// impulse-extreme stop, thru, touch, far), both sides, duplicate and extra multiples, starts at the window start and inside a second, ends before the tape's, random arrays with NaN / zero / negative units.
#[test]
fn the_pass_over_several_rungs_equals_the_single_rung_scans() {
    use super::run::LAD;
    use super::scan::{next_armed, RungDelta};
    let (mut cmp, mut fills, mut nones) = (0usize, 0usize, 0u64);
    let mut tot = RungDelta::default();
    for seed in 0..14u64 {
        let d = random_scan_data(500 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let nact = next_armed(&d.act);
        let mut ds: Vec<f64> = LAD.to_vec();
        ds.extend([0.25, 0.5, 7.0, 40.0, LAD[3], LAD[0], 0.25]);
        let mut s = seed + 7;
        let mut starts = vec![i0, i0 + 1, i0 + 2, n - 3];
        for _ in 0..6 {
            starts.push(i0 + (lcg(&mut s) as usize) % (n - i0 - 10));
        }
        for flo in [(0.0, 0.0), (1.0, 0.0), (0.0, 3.0), (1.0, 8.0)] {
            for ihs in [0.0, 0.0004, 0.003] {
                let mut sc = scan_of(&d, &d.act, &nact, flo, None);
                sc.ihs = ihs;
                for &st in &starts {
                    for i1x in [n, n - 7, st + 1, st] {
                        for (sdi, sd) in [(0usize, 1.0f64), (1, -1.0)] {
                            let (mut out, mut live) = (Vec::new(), Vec::new());
                            assert!(sc.first_entries(st, i1x, sdi, sd, &ds, &mut out, &mut live));
                            assert_eq!(out.len(), ds.len());
                            for (k, &dd) in ds.iter().enumerate() {
                                let mut dl = RungDelta::default();
                                let want = sc.next_entry_cnt(st, i1x, sdi, sd, dd, &mut dl);
                                assert_eq!(
                                    format!("{:?}", out[k].0),
                                    format!("{want:?}"),
                                    "seed {seed} flo {flo:?} ihs {ihs} start {st} end {i1x} side {sdi} d {dd}"
                                );
                                assert_eq!(
                                    out[k].1, dl,
                                    "seed {seed} flo {flo:?} ihs {ihs} start {st} end {i1x} side {sdi} d {dd}"
                                );
                                cmp += 1;
                                fills += usize::from(want.is_some());
                                nones += dl.none;
                                tot.unit += dl.unit;
                                tot.floor += dl.floor;
                                tot.depth += dl.depth;
                                tot.thru += dl.thru;
                                tot.touch += dl.touch;
                                tot.far += dl.far;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        cmp > 50_000 && fills > 2_000 && nones > 100,
        "{cmp} {fills} {nones}"
    );
    assert!(
        tot.unit > 0
            && tot.floor > 0
            && tot.depth > 0
            && tot.thru > 0
            && tot.touch > 0
            && tot.far > 0,
        "a gate is not covered: {tot:?}"
    );
}

/// TK-1125 engine speed-up 3: `gen_counted_memo` (the first scans of the rungs of a side walked in one pass, the memo kept across cells and windows, recycled by `reset`) gives the fills, the refusals and the counters of `gen_counted`
/// without a memo, bit for bit, for cells that share rungs, and the memo answers the repeated scans.
#[test]
fn gen_with_the_entry_memo_and_the_rung_pass_equals_gen_without() {
    use super::drops::Drops;
    use super::engine::{gen_counted, gen_counted_memo, EntryMemo, Params};
    use super::run::LAD;
    use super::scan::next_armed;
    let (mut cases, mut fills, mut hits, mut asked) = (0usize, 0usize, 0u64, 0u64);
    let mut memo = EntryMemo::new();
    for seed in 0..8u64 {
        let d = random_scan_data(700 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let i1 = n - 100;
        let nact = next_armed(&d.act);
        memo.reset();
        // the cells of one group: the same scan class (the class says what the scan reads) and ladders that overlap
        let ladders: Vec<Vec<f64>> = vec![
            LAD.to_vec(),
            LAD.iter().take(4).copied().collect(),
            LAD.iter().skip(2).copied().collect(),
            LAD.iter().copied().chain([0.5]).collect(),
        ];
        for flo in [(0.0, 0.0), (1.0, 6.0)] {
            let sc = scan_of(&d, &d.act, &nact, flo, None);
            let class = (0u32, 0u32, 0u32, flo.0.to_bits(), flo.1.to_bits(), 0u64);
            for lad in &ladders {
                for (share_min, cap_n, cap_mode, reentry) in
                    [(0.0, 0, 1, false), (0.0, 2, 1, true), (0.4, 1, 0, true)]
                {
                    let prm = Params {
                        share_min,
                        r10: &d.r10,
                        r60: &d.r60,
                        cap_n,
                        cap_mode,
                        reentry,
                        lad,
                        macd: super::macd::MacdCfg::OFF,
                    };
                    let (mut la, mut lb) = (Ledger::new(), Ledger::new());
                    let (mut fa, mut fb) = (Vec::new(), Vec::new());
                    let (mut da, mut db) = (Drops::default(), Drops::default());
                    let ra = gen_counted(&sc, i0, i1, &prm, &mut la, &mut fa, None, &mut da);
                    let rb = gen_counted_memo(
                        &sc,
                        i0,
                        i1,
                        &prm,
                        &mut lb,
                        &mut fb,
                        None,
                        &mut db,
                        Some((&mut memo, class)),
                    );
                    assert_eq!(format!("{fa:?}"), format!("{fb:?}"), "seed {seed} {flo:?}");
                    assert_eq!(format!("{ra:?}"), format!("{rb:?}"), "seed {seed} {flo:?}");
                    assert_eq!(da, db, "seed {seed} {flo:?}: the refusal counters");
                    fills += fa.len();
                    cases += 1;
                }
            }
        }
        hits += memo.hits;
        asked += memo.asked;
    }
    assert!(
        cases == 8 * 2 * 4 * 3 && fills > 300 && hits > 0 && hits < asked,
        "{cases} {fills} {hits} {asked}"
    );
}

/// TK-1125 run K, the impulse-extreme stop: a stop far away changes nothing (fills equal bit for bit, counters equal); a near one gates the rungs at or beyond it (counted in `rs_depth`), every fill sits strictly inside its own stop, and a position the
/// stop closes is a taker exit at a print at or through the stop level (how 4, net by the stored formula); the candidate-list scan with the stop on is the plain scan.
#[test]
fn the_impulse_stop_gates_the_rungs_and_closes_at_the_trigger_print() {
    use super::drops::Drops;
    use super::engine::{gen, gen_counted, Params};
    use super::run::LAD;
    use super::scan::next_armed;
    use super::walk::{HOW_STOP, MK, TK};
    let (mut stopped, mut fills_on, mut fills_off, mut gated) = (0usize, 0usize, 0usize, 0u64);
    for seed in 0..10u64 {
        let d = random_scan_data(300 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let i1 = n - 100;
        let nact = next_armed(&d.act);
        let armed: Vec<usize> = (0..d.act.len()).filter(|&s| d.act[s]).collect();
        let off = scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
        let cd = off.build_cands(&armed, i0, i1, &LAD);
        let prm = Params {
            share_min: 0.0,
            r10: &d.r10,
            r60: &d.r60,
            cap_n: 3,
            cap_mode: 1,
            reentry: true,
            lad: &LAD,
            macd: super::macd::MacdCfg::OFF,
        };
        let run = |sc: &super::scan::Scan| {
            let mut led = Ledger::new();
            let mut out = Vec::new();
            let mut dr = Drops::default();
            gen_counted(sc, i0, i1, &prm, &mut led, &mut out, None, &mut dr);
            (out, dr)
        };
        let (f0, d0) = run(&off);
        // a stop 90 % away is never reached and gates nothing
        let mut far = scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
        far.ihs = 0.9;
        let (ff, df) = run(&far);
        assert_eq!(
            format!("{f0:?}"),
            format!("{ff:?}"),
            "seed {seed}: a far stop"
        );
        assert!(
            df.att == d0.att && df.acc == d0.acc && df.rs_depth >= d0.rs_depth,
            "seed {seed}: a far stop changes the fill chain"
        );
        // 5 bps: the rungs deeper than 0.05 are gated, the shallow ones are stopped out by the next 5 cents
        let ihs = 0.0005;
        let mut near = scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
        near.ihs = ihs;
        let (fn_, dn) = run(&near);
        assert!(dn.rs_depth > d0.rs_depth, "seed {seed}: nothing gated");
        gated += dn.rs_depth - d0.rs_depth;
        fills_off += f0.len();
        fills_on += fn_.len();
        for f in &fn_ {
            let sdi = usize::from(f.sd < 0.0);
            let bs = near.lbase[sdi][usize::try_from(f.sec).unwrap()];
            assert!(
                f.sd * (bs - f.level) < ihs * bs,
                "seed {seed}: a fill at or beyond its own stop"
            );
            if f.how == HOW_STOP {
                stopped += 1;
                let stop = bs * (1.0 - f.sd * ihs);
                assert!(
                    f.sd * (stop - f.p_out) >= 0.0,
                    "seed {seed}: exit print not through the stop"
                );
                assert!(f.p_out.to_bits() == d.p[f.kx].to_bits());
                let j = f.ie
                    + d.t[f.ie..]
                        .iter()
                        .take_while(|&&v| v < d.t[f.ie] + LAT)
                        .count();
                assert!(
                    (j..f.kx).all(|k| f.sd * (stop - d.p[k]) < 0.0),
                    "seed {seed}: an earlier print was through the stop"
                );
                let net = f.sd * (f.p_out - f.p_in) / f.p_in * 1e4 - MK - TK;
                assert!(
                    (f.net - net).abs() < 1e-9,
                    "seed {seed}: net {} vs {net}",
                    f.net
                );
            }
        }
        // the candidate-list scan with the stop on is the plain scan
        let mut cand = scan_of(&d, &d.act, &nact, (0.0, 0.0), Some(&cd));
        cand.ihs = ihs;
        let (mut la, mut lb) = (Ledger::new(), Ledger::new());
        let (mut fa, mut fb) = (Vec::new(), Vec::new());
        gen(&near, i0, i1, &prm, &mut la, &mut fa);
        gen(&cand, i0, i1, &prm, &mut lb, &mut fb);
        assert_eq!(format!("{fa:?}"), format!("{fb:?}"), "seed {seed}: cands");
    }
    assert!(
        stopped > 20 && gated > 200 && fills_off > 300 && fills_on > 100,
        "{stopped} {gated} {fills_off} {fills_on}"
    );
}

// ---- TK-1125: the refusal counters (`drops.rs`) ----

/// The rung-second counters of one scan counted independently: it walks the SECONDS (the scan itself jumps over unarmed runs by index): every armed second that holds a print at or after the start, up to the second of the
/// entry, is refused by exactly one gate (the gates are written out again, in the scan's own float comparisons) or holds the entry.
fn brute_rung_counts(
    sc: &super::scan::Scan,
    i0: usize,
    i1: usize,
    sdi: usize,
    sd: f64,
    d: f64,
) -> (Option<usize>, super::drops::Drops) {
    let mut c = super::drops::Drops::default();
    let half = 0.5 * sc.tick;
    let first = sc.t.partition_point(|&x| x < sc.w0 + sc.lat);
    for s in 0..sc.gc.len() {
        let start = if s == 0 { first } else { sc.send[s - 1] };
        let from = start.max(i0);
        if from >= sc.send[s] || from >= i1 || !sc.act[s] {
            continue;
        }
        let (cc, un, bs, ss) = (sc.gc[s], sc.lunit[sdi][s], sc.lbase[sdi][s], sc.gs[s]);
        if un.is_nan() || bs.is_nan() || ss.is_nan() || un <= 0.0 {
            c.rs_unit += 1;
            continue;
        }
        let raw = bs - sd * d * un;
        let l = if sd > 0.0 {
            floor_f(raw / sc.tick + 1e-9) * sc.tick
        } else {
            ceil_f(raw / sc.tick - 1e-9) * sc.tick
        };
        if sc.dfloor > 0.0 && sd * (cc - l) < sc.dfloor * ss {
            c.rs_floor += 1;
            continue;
        }
        if sc.dmaxv > 0.0 && sd * (cc - l) > sc.dmaxv * un {
            c.rs_depth += 1;
            continue;
        }
        if sd * (sc.gy[s] - l) <= half {
            c.rs_thru += 1;
            continue;
        }
        // no print through the level by more than half a tick in the second: the extreme print touches the level (within half a tick) or is farther
        let (not_through, touches) = if sd > 0.0 {
            (sc.smin[s] >= l - half, sc.smin[s] <= l + half)
        } else {
            (sc.smax[s] <= l + half, sc.smax[s] >= l - half)
        };
        if not_through {
            if touches {
                c.rs_touch += 1;
            } else {
                c.rs_far += 1;
            }
            continue;
        }
        if let Some(j) = (from..sc.send[s].min(i1)).find(|&j| sd * (l - sc.p[j]) > half) {
            return (Some(j), c);
        }
        // the second passed every gate but the print through the level is before the start (a restarted rung) or beyond `i1`: a visit with no entry
        c.rs_none += 1;
    }
    (None, c)
}

#[test]
fn the_rung_second_counters_equal_a_second_by_second_count() {
    use super::run::LAD;
    use super::scan::next_armed;
    let (mut scans, mut with_entry) = (0usize, 0usize);
    let mut tot = super::drops::Drops::default();
    for seed in 0..8u64 {
        let d = random_scan_data(200 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let i1 = n - 150;
        let nact = next_armed(&d.act);
        let mut s = seed + 5;
        for flo in [(0.0, 0.0), (1.0, 0.0), (0.0, 3.0), (1.0, 8.0)] {
            let sc = scan_of(&d, &d.act, &nact, flo, None);
            let mut starts: Vec<usize> = vec![i0, i0 + 1, i1 - 1];
            for _ in 0..20 {
                starts.push(i0 + (lcg(&mut s) as usize) % (i1 - i0));
            }
            for &st in &starts {
                for (sdi, sd) in [(0usize, 1.0f64), (1, -1.0)] {
                    for &dd in &LAD {
                        for i1x in [i1, i1 - 7] {
                            let mut got = super::drops::Drops::default();
                            let e = sc.next_entry_cnt(st, i1x, sdi, sd, dd, &mut got);
                            let plain = sc.next_entry(st, i1x, sdi, sd, dd);
                            assert_eq!(
                                format!("{e:?}"),
                                format!("{plain:?}"),
                                "counting changes the entry: seed {seed} flo {flo:?} start {st}"
                            );
                            let (want_i, want) = brute_rung_counts(&sc, st, i1x, sdi, sd, dd);
                            assert_eq!(
                                e.map(|x| x.i),
                                want_i,
                                "the brute entry: seed {seed} flo {flo:?} start {st} side {sdi} d {dd}"
                            );
                            assert_eq!(
                                got, want,
                                "seed {seed} flo {flo:?} start {st} i1 {i1x} side {sdi} d {dd}"
                            );
                            tot.add(&got);
                            scans += 1;
                            with_entry += usize::from(e.is_some());
                        }
                    }
                }
            }
        }
    }
    assert!(scans > 10_000 && with_entry > 1_000, "{scans} {with_entry}");
    for (name, v) in [
        ("rs_unit", tot.rs_unit),
        ("rs_floor", tot.rs_floor),
        ("rs_depth", tot.rs_depth),
        ("rs_thru", tot.rs_thru),
        ("rs_touch", tot.rs_touch),
        ("rs_far", tot.rs_far),
    ] {
        assert!(v > 100, "the test does not reach the branch {name}: {v}");
    }
    // visits that pass every gate and find no print through the level exist (starts inside a second, `i1` inside a second) and are counted
    assert!(tot.rs_none > 20, "rs_none: {}", tot.rs_none);
}

#[test]
fn the_print_holding_second_count_skips_the_seconds_without_a_print() {
    use super::drops::count_true_with_print;
    // `smin` is +inf on a second with no print
    let smin = [1.0, f64::INFINITY, 2.0, f64::INFINITY, 3.0];
    assert_eq!(
        count_true_with_print(&[true, true, false, true, true], &smin),
        2
    );
    assert_eq!(count_true_with_print(&[true; 5], &smin), 3);
    assert_eq!(count_true_with_print(&[false; 5], &smin), 0);
    // a shorter array bounds the count
    assert_eq!(count_true_with_print(&[true; 9], &smin), 3);
}

#[test]
fn the_fill_chain_counters_close_and_change_nothing() {
    use super::drops::Drops;
    use super::engine::{gen, gen_counted, Params};
    use super::run::LAD;
    use super::scan::next_armed;
    let (mut cases, mut dead, mut spent, mut late) = (0usize, 0u64, 0u64, 0u64);
    for seed in 0..10u64 {
        let d = random_scan_data(300 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let i1 = n - 100;
        let nact = next_armed(&d.act);
        for flo in [(0.0, 0.0), (1.0, 6.0)] {
            let sc = scan_of(&d, &d.act, &nact, flo, None);
            for (share_min, cap_n, cap_mode, reentry) in [
                (0.0, 0, 1, false),
                (0.0, 2, 1, true),
                (0.4, 1, 0, true),
                (0.0, 3, 0, false),
                (0.4, 0, 1, false),
            ] {
                let prm = Params {
                    share_min,
                    r10: &d.r10,
                    r60: &d.r60,
                    cap_n,
                    cap_mode,
                    reentry,
                    lad: &LAD,
                    macd: super::macd::MacdCfg::OFF,
                };
                let (mut la, mut lb) = (Ledger::new(), Ledger::new());
                let (mut fa, mut fb) = (Vec::new(), Vec::new());
                let ra = gen(&sc, i0, i1, &prm, &mut la, &mut fa);
                let mut c = Drops::default();
                let rb = gen_counted(&sc, i0, i1, &prm, &mut lb, &mut fb, None, &mut c);
                assert_eq!(format!("{fa:?}"), format!("{fb:?}"), "seed {seed}");
                assert_eq!(format!("{ra:?}"), format!("{rb:?}"), "seed {seed}");
                // every attempt ends in exactly one of: a refusal, no exit, a fill
                assert_eq!(
                    c.att,
                    c.rej_target + c.rej_gate + c.rej_price + c.rej_cap + c.noexit + c.acc,
                    "seed {seed} {share_min} {cap_n} {cap_mode} {reentry}: {c:?}"
                );
                assert_eq!(c.acc, fb.len() as u64);
                assert_eq!(
                    (c.rej_target, c.rej_gate, c.rej_price, c.rej_cap),
                    (rb.target, rb.gate, rb.price, rb.cap)
                );
                // a gate refusal always kills the rung; a cap refusal only in mode 0
                assert_eq!(c.dead_gate, c.rej_gate);
                assert_eq!(c.dead_cap, if cap_mode == 0 { c.rej_cap } else { 0 });
                if !reentry {
                    assert_eq!(
                        c.spent, c.acc,
                        "without re-entry every filled rung is spent"
                    );
                }
                assert!(c.spent <= c.acc);
                assert!(c.dead_s == 0 || c.dead_gate + c.dead_cap > 0);
                // a window with no gate and no cap kills no rung
                if share_min == 0.0 && (cap_n == 0 || cap_mode == 1) {
                    assert_eq!(c.dead_gate + c.dead_cap + c.dead_s, 0);
                }
                cases += 1;
                dead += c.dead_gate + c.dead_cap;
                spent += c.spent;
                late += c.rej_price + c.rej_target;
            }
        }
    }
    assert!(
        cases == 100 && dead > 20 && spent > 100 && late > 10,
        "{cases} {dead} {spent} {late}"
    );
}

// ---- TK-1125: the memo of the base exits against the plain walk ----

fn same_exit(a: Option<super::walk::Exit>, b: Option<super::walk::Exit>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => {
            x.kx == y.kx
                && x.how == y.how
                && x.xp.to_bits() == y.xp.to_bits()
                && x.net.to_bits() == y.net.to_bits()
                && x.mfe.to_bits() == y.mfe.to_bits()
                && x.mae.to_bits() == y.mae.to_bits()
        }
        _ => false,
    }
}

#[test]
fn the_walk_memo_equals_the_plain_walk_on_random_keys() {
    use super::engine::WalkMemo;
    let (mut asked, mut hits, mut walked) = (0u64, 0u64, 0usize);
    let da = random_scan_data(501);
    let db = random_scan_data(502);
    let (nact_a, nact_b) = (
        super::scan::next_armed(&da.act),
        super::scan::next_armed(&db.act),
    );
    let sa = scan_of(&da, &da.act, &nact_a, (0.0, 0.0), None);
    let sb = scan_of(&db, &db.act, &nact_b, (0.0, 0.0), None);
    let mut memo = WalkMemo::new();
    let mut s = 12_345u64;
    // keys drawn from small pools, so the same key comes back; the memo is moved between two scans (it must forget the first)
    for round in 0..6 {
        let sc = if round % 2 == 0 { &sa } else { &sb };
        let n = sc.t.len();
        let ies: Vec<usize> = (0..12)
            .map(|k| match k {
                0 => n,
                1 => n + 3,
                2 => n - 1,
                _ => (lcg(&mut s) as usize) % n,
            })
            .collect();
        let prices: Vec<f64> = (0..8)
            .map(|k| match k {
                0 => f64::NAN,
                1 => 0.0,
                2 => f64::INFINITY,
                _ => sc.p[(lcg(&mut s) as usize) % n] + 0.01 * ((lcg(&mut s) % 5) as f64 - 2.0),
            })
            .collect();
        for _ in 0..1500 {
            let ie = ies[(lcg(&mut s) as usize) % ies.len()];
            let sd = if lcg(&mut s).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            let entry_p = prices[(lcg(&mut s) as usize) % prices.len()];
            let lref = if lcg(&mut s).is_multiple_of(3) {
                prices[(lcg(&mut s) as usize) % prices.len()]
            } else {
                entry_p
            };
            let tgt = prices[(lcg(&mut s) as usize) % prices.len()];
            let want = walk_centre(
                sc.t, sc.p, ie, entry_p, sd, sc.tick, sc.lat, sc.gc, sc.w0, lref, tgt,
            );
            let got = memo.walk(sc, ie, entry_p, sd, lref, tgt, 0.0);
            assert!(
                same_exit(want, got),
                "round {round} ie {ie} sd {sd} entry {entry_p} lref {lref} tgt {tgt}: {want:?} vs {got:?}"
            );
            walked += usize::from(want.is_some());
        }
        asked += memo.asked;
        hits += memo.hits;
    }
    assert!(
        walked > 3_000 && hits > 2_000 && asked > hits,
        "{walked} {hits} {asked}"
    );
}

/// TK-1125 engine speed-up: the walk that crosses whole seconds at once (`walk_centre_stop_secs`) gives, bit for bit, the exit of the print-by-print walk (`walk_centre_stop`), with and without the impulse-extreme stop, from entries
/// in the middle of a second, at the start of one, before the grid and at the end of the tape.
#[test]
fn the_second_skipping_walk_equals_the_plain_walk_with_stops() {
    use super::walk::{walk_centre_stop_at, walk_centre_stop_secs_at, SecIdx};
    let mut hows = [0usize; 5];
    let mut cases = 0usize;
    for seed in 601..607u64 {
        let d = random_scan_data(seed);
        let nact = super::scan::next_armed(&d.act);
        let sc = scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
        let n = sc.t.len();
        let mut s = seed.wrapping_mul(0x2545_F491_4F6C_DD1D).wrapping_add(3);
        let sec = SecIdx {
            send: sc.send,
            smin: sc.smin,
            smax: sc.smax,
        };
        // entries at the first print of a second as well as inside one
        let starts: Vec<usize> = (1..sc.send.len()).map(|k| sc.send[k - 1]).collect();
        for _ in 0..4_000 {
            let ie = match lcg(&mut s) % 6 {
                0 => n - 1 - (lcg(&mut s) as usize) % 3,
                1 | 2 => starts[(lcg(&mut s) as usize) % starts.len()].min(n - 1),
                _ => (lcg(&mut s) as usize) % n,
            };
            let sd = if lcg(&mut s).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            let entry_p = sc.p[ie.min(n - 1)];
            let lref = entry_p + 0.01 * ((lcg(&mut s) % 7) as f64 - 3.0);
            let tgt = lref + 0.01 * ((lcg(&mut s) % 9) as f64 - 4.0) * sd;
            let stop = match lcg(&mut s) % 4 {
                0 => 0.0,
                _ => entry_p * (1.0 - sd * 0.0005 * (1 + lcg(&mut s) % 6) as f64),
            };
            // the grace window after the fill (TK-1125 combos): none, or up to 3 s from the fill's print
            let arm_t = match lcg(&mut s) % 3 {
                0 => i64::MIN,
                _ => sc.t[ie.min(n - 1)] + i64::try_from(lcg(&mut s) % 3_000).unwrap_or(0),
            };
            let want = walk_centre_stop_at(
                sc.t, sc.p, ie, entry_p, sd, sc.tick, sc.lat, sc.gx, sc.w0, lref, tgt, stop, arm_t,
            );
            let got = walk_centre_stop_secs_at(
                sc.t, sc.p, ie, entry_p, sd, sc.tick, sc.lat, sc.gx, sc.w0, lref, tgt, stop, arm_t,
                sec,
            );
            assert!(
                same_exit(want, got),
                "seed {seed} ie {ie} sd {sd} entry {entry_p} lref {lref} tgt {tgt} stop {stop} arm {arm_t}: {want:?} vs {got:?}"
            );
            if let Some(x) = want {
                hows[usize::from(x.how)] += 1;
            }
            cases += 1;
        }
    }
    // the cases end in every way: the live centre, the target already through, the end of the tape, the stop
    assert!(
        cases == 24_000 && hows[0] > 0 && hows[1] > 0 && hows[3] > 0 && hows[4] > 0,
        "{cases} {hows:?}"
    );
}

/// TK-1125 combos: the stop's window belongs to the position. Every fill of a side disarms the stop of the lots still open for the window from that fill, so a lot's exit equals its own walk with the arming time = the last fill of the
/// side during its life + the window (an oracle read from the fills the engine itself took), the walk memo changes nothing, the lot's rung is re-armed iff its lot no longer ends on the stop, and the restart does move exits
/// that the lot's own window leaves on the stop.
#[test]
fn the_stop_window_restarts_at_every_fill_of_the_side() {
    use super::drops::Drops;
    use super::engine::{gen_counted, gen_with, Params, WalkMemo};
    use super::macd::{is_signal_how, MacdCfg};
    use super::run::LAD;
    use super::scan::next_armed;
    use super::walk::{walk_centre_stop_at, StopCfg, StopRef, HOW_STOP};
    let (mut moved, mut fills_n, mut stop_n, mut rearmed, mut cases) =
        (0usize, 0usize, 0usize, 0usize, 0usize);
    for seed in 0..10u64 {
        let d = random_scan_data(300 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let i1 = n - 100;
        let nact = next_armed(&d.act);
        let sc = scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
        let x = 0.0004;
        for (reentry, grace_ms, refr) in [
            (true, 3_000i64, StopRef::Fill),
            (false, 3_000, StopRef::Fill),
            (true, 9_000, StopRef::Fill),
            (true, 3_000, StopRef::Wick),
            (false, 9_000, StopRef::Wick),
        ] {
            let prm = |restart: bool| Params {
                share_min: 0.0,
                r10: &d.r10,
                r60: &d.r60,
                cap_n: 0,
                cap_mode: 1,
                reentry,
                lad: &LAD,
                macd: MacdCfg {
                    stop: StopCfg {
                        x,
                        refr,
                        grace_ms,
                        restart,
                    },
                    ..MacdCfg::OFF
                },
            };
            let run = |restart: bool| {
                let mut led = Ledger::new();
                let mut out = Vec::new();
                let mut dr = Drops::default();
                gen_counted(
                    &sc,
                    i0,
                    i1,
                    &prm(restart),
                    &mut led,
                    &mut out,
                    None,
                    &mut dr,
                );
                (out, dr)
            };
            let (pos, dr) = run(true);
            // the memo changes nothing
            let mut memo = WalkMemo::new();
            let (mut lm, mut fm) = (Ledger::new(), Vec::new());
            gen_with(&sc, i0, i1, &prm(true), &mut lm, &mut fm, Some(&mut memo));
            assert_eq!(format!("{pos:?}"), format!("{fm:?}"), "seed {seed}: memo");
            // the oracle: the arming time of a lot is the last fill of its side during its life + the window
            let mut off_stop = std::collections::BTreeSet::new();
            for f in &pos {
                let last = pos
                    .iter()
                    .filter(|g| {
                        g.sd.to_bits() == f.sd.to_bits() && g.t_in >= f.t_in && f.t_out > g.t_in
                    })
                    .map(|g| g.t_in)
                    .max()
                    .unwrap_or(f.t_in);
                // the level: the fill's price, or the adverse extreme of the tape from the fill to the end of the window (the fill's own print is through the limit, so the rung's wick is never the extreme)
                let walk = |arm_t: i64| {
                    let mut r = f.p_in;
                    if refr == StopRef::Wick {
                        for (&tk, &pk) in sc.t.iter().zip(sc.p).skip(f.ie) {
                            if tk > arm_t {
                                break;
                            }
                            if f.sd * (pk - r) < 0.0 {
                                r = pk;
                            }
                        }
                    }
                    walk_centre_stop_at(
                        sc.t,
                        sc.p,
                        f.ie,
                        f.p_in,
                        f.sd,
                        sc.tick,
                        sc.lat,
                        sc.gx,
                        sc.w0,
                        f.level,
                        f.target,
                        r * (1.0 - f.sd * x),
                        arm_t,
                    )
                    .unwrap()
                };
                let w = walk(last + grace_ms);
                assert!(
                    (w.kx, w.how) == (f.kx, f.how)
                        && w.net.to_bits() == f.net.to_bits()
                        && w.xp.to_bits() == f.p_out.to_bits()
                        && sc.t[f.kx] == f.t_out,
                    "seed {seed} reentry {reentry} g {grace_ms} {refr:?} ie {}: {w:?} vs fill kx {} how {} net {}",
                    f.ie,
                    f.kx,
                    f.how,
                    f.net
                );
                let own_walk = walk(f.t_in + grace_ms);
                if (own_walk.kx, own_walk.how) != (f.kx, f.how) {
                    moved += 1;
                    if own_walk.how == HOW_STOP {
                        off_stop.insert((f.sd.to_bits(), f.rung, f.ie));
                    }
                }
                fills_n += 1;
                stop_n += usize::from(f.how == HOW_STOP);
            }
            // the rungs: a rung's next lot starts after the exit of the one before, and a rung goes on only after a centre take or a signal (never after a stop), only with re-entry
            let mut by_rung: std::collections::BTreeMap<(u64, usize), Vec<&Fill>> =
                Default::default();
            for f in &pos {
                by_rung.entry((f.sd.to_bits(), f.rung)).or_default().push(f);
            }
            for (key, v) in &mut by_rung {
                v.sort_by_key(|f| f.ie);
                assert!(
                    reentry || v.len() == 1,
                    "seed {seed}: one lot per rung without re-entry"
                );
                for w in v.windows(2) {
                    assert!(
                        w[1].ie > w[0].kx,
                        "seed {seed}: next lot inside the previous one"
                    );
                    assert!(
                        w[0].how == 0 || is_signal_how(w[0].how),
                        "seed {seed}: a rung goes on after how {}",
                        w[0].how
                    );
                    assert_eq!(w[1].nth, w[0].nth + 1);
                    // a rung that went on although the lot's own window would have left it on the stop
                    if off_stop.contains(&(key.0, key.1, w[0].ie)) {
                        rearmed += 1;
                    }
                }
            }
            // the spent counter: the lots whose rung did not go on (a stop or a taker exit, or no re-entry)
            let spent = pos
                .iter()
                .filter(|f| !(reentry && (f.how == 0 || is_signal_how(f.how))))
                .count();
            assert_eq!(
                dr.spent,
                u64::try_from(spent).unwrap_or(0),
                "seed {seed}: spent"
            );
            cases += 1;
        }
    }
    assert!(
        cases == 50 && fills_n > 800 && stop_n > 50 && moved > 5 && rearmed > 0,
        "{cases} {fills_n} {stop_n} {moved} {rearmed}"
    );
}

/// TK-1125 run M-MACD, F3 (PS-1444): the stop (`ihs` + `sg`, the window restarted by every fill of the side) on a 15-rung geometric `lr` ladder (`--ln-wide`: more rungs than the stored list). Each fill of a rung restarts the
/// position's window, so a lot's exit equals its own walk with the arming time = the last fill of the side during its life + the window (an oracle read from the fills the engine itself took); a stop print closes EVERY lot of the
/// side that is open at it and armed with its level through the print (no armed lot survives a print through its own stop); the deep rungs (12 - 14) do fill, and the restart does move exits that the lot's own window leaves on the stop.
#[test]
fn the_stop_window_restarts_at_every_rung_of_a_fifteen_rung_geometric_ladder() {
    use super::drops::Drops;
    use super::engine::{gen_counted, Params};
    use super::macd::MacdCfg;
    use super::run::Extras;
    use super::scan::next_armed;
    use super::walk::{walk_centre_stop_at, StopCfg, StopRef, HOW_STOP};
    let lad = Extras {
        ls: 0.5,
        lk: 1,
        ln: 15,
        lr: 1.2,
        ..Extras::LIVE
    }
    .ladder();
    assert_eq!(lad.len(), 15);
    let (mut deep_fills, mut fills_n, mut stop_n, mut moved, mut multi, mut crowded, mut cases) =
        (0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    for seed in 0..10u64 {
        let d = random_scan_data(500 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let i1 = n - 100;
        let nact = next_armed(&d.act);
        let sc = scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
        let x = 0.0004;
        for (grace_ms, refr) in [
            (3_000i64, StopRef::Wick),
            (9_000, StopRef::Wick),
            (3_000, StopRef::Fill),
        ] {
            let prm = Params {
                share_min: 0.0,
                r10: &d.r10,
                r60: &d.r60,
                cap_n: 0,
                cap_mode: 1,
                reentry: true,
                lad: &lad,
                macd: MacdCfg {
                    stop: StopCfg {
                        x,
                        refr,
                        grace_ms,
                        restart: true,
                    },
                    ..MacdCfg::OFF
                },
            };
            let mut led = Ledger::new();
            let (mut pos, mut dr) = (Vec::new(), Drops::default());
            gen_counted(&sc, i0, i1, &prm, &mut led, &mut pos, None, &mut dr);
            // the stop level of a lot for a window that ends at `arm_t` (the oracle of the combos test): the fill's price, or the adverse extreme of the tape from the fill to the end of the window
            let level = |f: &Fill, arm_t: i64| {
                let mut r = f.p_in;
                if refr == StopRef::Wick {
                    for (&tk, &pk) in sc.t.iter().zip(sc.p).skip(f.ie) {
                        if tk > arm_t {
                            break;
                        }
                        if f.sd * (pk - r) < 0.0 {
                            r = pk;
                        }
                    }
                }
                r * (1.0 - f.sd * x)
            };
            let walk = |f: &Fill, arm_t: i64| {
                walk_centre_stop_at(
                    sc.t,
                    sc.p,
                    f.ie,
                    f.p_in,
                    f.sd,
                    sc.tick,
                    sc.lat,
                    sc.gx,
                    sc.w0,
                    f.level,
                    f.target,
                    level(f, arm_t),
                    arm_t,
                )
                .unwrap()
            };
            let last_fill = |f: &Fill| {
                pos.iter()
                    .filter(|g| {
                        g.sd.to_bits() == f.sd.to_bits() && g.t_in >= f.t_in && f.t_out > g.t_in
                    })
                    .map(|g| g.t_in)
                    .max()
                    .unwrap_or(f.t_in)
            };
            for f in &pos {
                let arm_f = last_fill(f) + grace_ms;
                let w = walk(f, arm_f);
                assert!(
                    (w.kx, w.how) == (f.kx, f.how)
                        && w.net.to_bits() == f.net.to_bits()
                        && w.xp.to_bits() == f.p_out.to_bits()
                        && sc.t[f.kx] == f.t_out,
                    "seed {seed} g {grace_ms} {refr:?} rung {} ie {}: {w:?} vs fill kx {} how {} net {}",
                    f.rung,
                    f.ie,
                    f.kx,
                    f.how,
                    f.net
                );
                let own = walk(f, f.t_in + grace_ms);
                moved += usize::from((own.kx, own.how) != (f.kx, f.how));
                // a lot opened while another lot of the side is open sits in a position of more than one lot
                crowded += usize::from(pos.iter().any(|g| {
                    g.sd.to_bits() == f.sd.to_bits()
                        && g.ie != f.ie
                        && g.t_in <= f.t_in
                        && g.t_out > f.t_in
                }));
                fills_n += 1;
                deep_fills += usize::from(f.rung >= 12);
                if f.how != HOW_STOP {
                    continue;
                }
                stop_n += 1;
                // the stop print closes every other lot of the side that is open at it and armed with its level through the print; none survives it
                let tk = sc.t[f.kx];
                let mut closed_here = 0usize;
                for g in pos
                    .iter()
                    .filter(|g| g.sd.to_bits() == f.sd.to_bits() && g.ie != f.ie)
                {
                    if g.t_in > tk || g.t_out < tk {
                        continue;
                    }
                    let through = g.sd * (level(g, last_fill(g) + grace_ms) - sc.p[f.kx]) >= 0.0;
                    let armed = tk >= last_fill(g) + grace_ms;
                    if g.t_out == tk {
                        closed_here += usize::from(g.how == HOW_STOP);
                    } else {
                        assert!(
                            !(through && armed) || g.t_in == tk,
                            "seed {seed} g {grace_ms} {refr:?}: lot rung {} ie {} survives the stop print of rung {} ie {}",
                            g.rung,
                            g.ie,
                            f.rung,
                            f.ie
                        );
                    }
                }
                multi += usize::from(closed_here > 0);
            }
            cases += 1;
        }
    }
    assert!(
        cases == 30
            && deep_fills > 20
            && fills_n > 800
            && stop_n > 50
            && moved > 5
            && multi > 5
            && crowded > 200,
        "{cases} {deep_fills} {fills_n} {stop_n} {moved} {multi} {crowded}"
    );
}

#[test]
fn gen_with_the_walk_memo_gives_the_same_fills_across_passes() {
    use super::engine::{gen, gen_with, Params, WalkMemo};
    use super::run::LAD;
    use super::scan::next_armed;
    let (mut fills, mut hits, mut passes) = (0usize, 0u64, 0usize);
    for seed in 0..8u64 {
        let d = random_scan_data(300 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let i1 = n - 100;
        let base_nact = next_armed(&d.act);
        let armed: Vec<usize> = (0..d.act.len()).filter(|&s| d.act[s]).collect();
        let mut s = seed + 7;
        let thin: Vec<bool> = d
            .act
            .iter()
            .map(|&a| a && lcg(&mut s).is_multiple_of(2))
            .collect();
        let thin_nact = next_armed(&thin);
        // one memo for every pass of the window, as the grid shares it: two floors, two masks, three depth gates, a re-entry pass
        let mut memo = WalkMemo::new();
        for flo in [(0.0, 0.0), (1.0, 0.0)] {
            let base = scan_of(&d, &d.act, &base_nact, (flo.0, 0.0), None);
            let cd = base.build_cands(&armed, i0, i1, &LAD);
            for (act, nact) in [(&d.act, &base_nact), (&thin, &thin_nact)] {
                for dmax in [0.0, 3.0, 8.0] {
                    for reentry in [false, true] {
                        let sc = scan_of(&d, act, nact, (flo.0, dmax), Some(&cd));
                        let p2 = Params {
                            share_min: 0.0,
                            r10: &d.r10,
                            r60: &d.r60,
                            cap_n: 0,
                            cap_mode: 1,
                            reentry,
                            lad: &LAD,
                            macd: super::macd::MacdCfg::OFF,
                        };
                        let (mut la, mut lb) = (Ledger::new(), Ledger::new());
                        let (mut fa, mut fb) = (Vec::new(), Vec::new());
                        let ra = gen(&sc, i0, i1, &p2, &mut la, &mut fa);
                        let rb = gen_with(&sc, i0, i1, &p2, &mut lb, &mut fb, Some(&mut memo));
                        assert_eq!(
                            format!("{fa:?}"),
                            format!("{fb:?}"),
                            "seed {seed} flo {flo:?} dmax {dmax} reentry {reentry}"
                        );
                        assert_eq!(format!("{ra:?}"), format!("{rb:?}"));
                        fills += fa.len();
                        passes += 1;
                    }
                }
            }
        }
        hits += memo.hits;
    }
    assert!(
        passes == 192 && fills > 1_000 && hits > 500,
        "{passes} {fills} {hits}"
    );
}

#[test]
fn the_order_delay_moves_a_print_of_the_first_milliseconds_into_the_next_second() {
    // w0 = 0: second 1 holds the prints in [1000 + lat, 2000 + lat); the print at 1003 ms belongs to second 0 at 4 ms and to second 1 at 3 and 2 ms (a print exactly at `1000 + lat` opens the second)
    let t = [500i64, 1003, 1500, 2100];
    let p = [10.0, 9.0, 9.5, 9.7];
    for (lat, first_of_second_1, sec) in [(4i64, 2usize, 0i64), (2, 1, 1), (3, 1, 1)] {
        let sa = second_arrays(&t, &p, 0, lat, 3);
        assert_eq!(sa.send[0], first_of_second_1, "lat {lat}");
        assert_eq!(sec_of(1003, lat, 0), sec, "lat {lat}");
    }
}

#[test]
fn the_meta_line_names_the_delay_only_when_it_is_not_the_stored_one() {
    use super::io::{write_fills, Meta};
    let lad = [0.5, 1.0];
    for (lat, named) in [(LAT, false), (3, true), (6, true)] {
        let path = std::env::temp_dir().join(format!(
            "wickentry-meta-test-{}-{lat}.tsv",
            std::process::id()
        ));
        let meta = Meta {
            phase: 0,
            ms0: 0,
            ms1: 1,
            off: 0,
            lad: &lad,
            base: "b",
            lat,
        };
        write_fills(&path, &meta, &[]).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let first = text.lines().next().unwrap();
        assert_eq!(first.contains(" lat="), named, "{first}");
        if named {
            assert!(first.ends_with(&format!(" lat={lat}")), "{first}");
        }
        let _ = std::fs::remove_file(&path);
    }
}

/// A random tape for the tape-index tests: equal times, gaps that leave seconds empty, steps that land exactly on the 250 ms edges and on the latency edge, prints before the grid origin; `unsorted` swaps pairs of times (the scan, not the sort, defines the arrays).
fn random_index_tape(seed: u64, base: i64, unsorted: bool) -> (Vec<i64>, Vec<f64>) {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(11);
    let n = 3_000 + (lcg(&mut s) % 2_000) as usize;
    let mut t = Vec::with_capacity(n);
    let mut p = Vec::with_capacity(n);
    let mut tt = base - 4_000 + (lcg(&mut s) % 3_000) as i64;
    let mut pp = 10_000i64;
    for _ in 0..n {
        tt += match lcg(&mut s) % 30 {
            0 => 1_300 + (lcg(&mut s) % 6_000) as i64,
            1..=4 => 0,
            5..=6 => 250,
            7 => 1_000,
            8 => 246,
            9 => 4,
            _ => 1 + (lcg(&mut s) % 300) as i64,
        };
        pp += (lcg(&mut s) % 9) as i64 - 4;
        t.push(tt);
        p.push(pp as f64 / 100.0);
    }
    if unsorted {
        for _ in 0..40 {
            let a = (lcg(&mut s) as usize) % n;
            let b = (a + 1 + (lcg(&mut s) as usize) % 30).min(n - 1);
            t.swap(a, b);
        }
    }
    (t, p)
}

fn same_sec(a: &SecArrays, b: &SecArrays) -> bool {
    a.send == b.send
        && a.smin.len() == b.smin.len()
        && a.smax.len() == b.smax.len()
        && a.smin.iter().zip(&b.smin).all(|(&x, &y)| same(x, y))
        && a.smax.iter().zip(&b.smax).all(|(&x, &y)| same(x, y))
}

#[test]
fn the_tape_index_equals_the_plain_scans_on_random_tapes() {
    assert_eq!(TapeIndex::qoff(0), Some(0));
    assert_eq!(TapeIndex::qoff(750), Some(3));
    assert_eq!(TapeIndex::qoff(100), None);
    assert_eq!(TapeIndex::qoff(1000), None);
    assert_eq!(TapeIndex::qoff(-250), None);
    let mut seconds = 0usize;
    for seed in 0..32u64 {
        let base = T0 + 1_000 * (seed as i64 % 7);
        let (t, p) = random_index_tape(seed, base, seed % 8 == 7);
        let lat = [LAT, 0, 7, 250][(seed as usize / 8) % 4];
        let idx = TapeIndex::build(&t, &p, base, lat);
        let t_last = t.last().copied().unwrap_or(base);
        for ph in [0i64, 250, 500, 750] {
            let w0 = base + ph;
            let ns = usize::try_from(((t_last - w0).div_euclid(STEP) + 1).max(0)).unwrap_or(0);
            let q = TapeIndex::qoff(ph).unwrap();
            assert!(idx.covers(q, ns + 1), "seed {seed} ph {ph}: bins");
            let (ya, ca, ga) = grid_filter(&t, &p, w0, ns);
            let (yb, cb, gb) = filter_from_y(idx.last_prints(&p, q, ns + 1), p[0]);
            assert!(ya.len() == yb.len() && ca.len() == cb.len() && ga.len() == gb.len());
            for k in 0..ya.len() {
                assert!(
                    same(ya[k], yb[k]) && same(ca[k], cb[k]) && same(ga[k], gb[k]),
                    "seed {seed} ph {ph}: filter second {k}"
                );
            }
            let a0 = second_arrays(&t, &p, w0, 0, ns + 1);
            assert!(
                same_sec(&a0, &idx.seconds0(q, ns + 1)),
                "seed {seed} ph {ph}: lat 0"
            );
            let al = second_arrays(&t, &p, w0, lat, ns + 1);
            assert!(
                same_sec(&al, &idx.seconds_lat(q, ns + 1)),
                "seed {seed} ph {ph}: lat {lat}"
            );
            seconds += ns;
        }
    }
    assert!(seconds > 100_000, "{seconds} seconds compared");
}

#[test]
fn phase_arrays_with_the_index_equal_the_plain_ones() {
    let (t, p) = synth_tape();
    let (tk, rank) = ctx_arrays();
    for (d, wend) in [WIN1, WIN2] {
        let i0 = t.partition_point(|&x| x < d);
        let i1 = t.partition_point(|&x| x <= wend);
        let tw = TapeWin {
            t: t.clone(),
            p: p.clone(),
            i0,
            i1,
            tick: TICK,
            mm: Default::default(),
            fill: None,
        };
        let base = (d - WARM).div_euclid(STEP) * STEP;
        let idx = TapeIndex::build(&tw.t, &tw.p, base, LAT);
        // 100 is off the 250 ms grid: the plain scans run inside `phase_arrays_with`
        for ph in [0i64, 250, 500, 750, 100] {
            let a = phase_arrays(
                &tw,
                d,
                wend,
                &tk,
                &rank,
                ph,
                LAT,
                &[ARM0],
                &mut Prof::default(),
            );
            let b = phase_arrays_with(
                &tw,
                d,
                wend,
                &tk,
                &rank,
                ph,
                LAT,
                &[ARM0],
                &mut Prof::default(),
                Some(&idx),
            );
            let tag = format!("d {d} ph {ph}");
            assert_eq!(a.w0, b.w0, "{tag}");
            assert_eq!(a.n_acts, b.n_acts, "{tag}");
            assert_eq!(a.acts, b.acts, "{tag}");
            assert!(a.y.iter().zip(&b.y).all(|(&x, &y)| same(x, y)), "{tag} y");
            assert!(a.c.iter().zip(&b.c).all(|(&x, &y)| same(x, y)), "{tag} c");
            assert!(
                a.sg.iter().zip(&b.sg).all(|(&x, &y)| same(x, y)),
                "{tag} sg"
            );
            assert!(same_sec(&a.s4, &b.s4), "{tag} s4");
            for w in [5usize, 10, 60] {
                let (fa, fb) = (
                    burst_features(&a.bb, &a.y, w),
                    burst_features(&b.bb, &b.y, w),
                );
                for (x, y) in [
                    (&fa.low, &fb.low),
                    (&fa.high, &fb.high),
                    (&fa.r, &fb.r),
                    (&fa.v, &fb.v),
                ] {
                    assert!(
                        x.iter().zip(y).all(|(&u, &v)| same(u, v)),
                        "{tag} burst {w}"
                    );
                }
            }
        }
        // an index of another grid origin is ignored
        let other = TapeIndex::build(&tw.t, &tw.p, base + 1_000, LAT);
        let a = phase_arrays(
            &tw,
            d,
            wend,
            &tk,
            &rank,
            250,
            LAT,
            &[ARM0],
            &mut Prof::default(),
        );
        let b = phase_arrays_with(
            &tw,
            d,
            wend,
            &tk,
            &rank,
            250,
            LAT,
            &[ARM0],
            &mut Prof::default(),
            Some(&other),
        );
        assert!(a.c.iter().zip(&b.c).all(|(&x, &y)| same(x, y)));
    }
}

/// `np.median` of an ascending vector, the way the filter reads it.
fn median_of_sorted(v: &[f64]) -> f64 {
    let n = v.len();
    if n == 0 {
        f64::NAN
    } else if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

#[test]
fn the_median_zone_equals_a_sorted_vector_under_random_replacements() {
    let mut checked = 0usize;
    for seed in 0..12u64 {
        let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(5);
        // a draw: ties (small pool), zeros of both signs, infinities, NaN, tiny and large values; the scale jumps now and then (the median leaves the zone and it is rebuilt)
        let draw = |s: &mut u64, scale: f64| -> f64 {
            match lcg(s) % 16 {
                0 => 0.0,
                1 => -0.0,
                2 => f64::INFINITY,
                3 => f64::NAN,
                4..=7 => (lcg(s) % 6) as f64 * 0.25,
                8 => 1e-300,
                9 => 1e300,
                _ => scale * (lcg(s) % 100_000) as f64 / 7.0,
            }
        };
        let mut win = MedianWin::new();
        let mut scale = 1.0f64;
        let mut ring: Vec<f64> = (0..SMIN).map(|_| draw(&mut s, scale)).collect();
        let mut model = ring.clone();
        model.sort_unstable_by(f64::total_cmp);
        win.reset();
        assert!(
            same(win.median(&ring), median_of_sorted(&model)),
            "seed {seed}: reset"
        );
        // the window grows to NW (inserts), then each step one leaves (a random one) and one enters
        for step in 0..6_000usize {
            if step % 400 == 399 {
                scale = [1.0, 50.0, 0.02, 3_000.0][(lcg(&mut s) % 4) as usize];
            }
            let x = draw(&mut s, scale);
            if ring.len() <= NW && step % 3 != 2 {
                win.insert(x);
                ring.push(x);
                let j = model.partition_point(|a| a.total_cmp(&x).is_lt());
                model.insert(j, x);
            } else {
                let k = (lcg(&mut s) as usize) % ring.len();
                let old = ring[k];
                ring[k] = x;
                win.replace(old, x);
                let m = model.partition_point(|a| a.total_cmp(&old).is_lt());
                model.remove(m);
                let j = model.partition_point(|a| a.total_cmp(&x).is_lt());
                model.insert(j, x);
            }
            // a query every step (the filter asks every 10 s, and every second while sigma is unknown)
            assert!(
                same(win.median(&ring), median_of_sorted(&model)),
                "seed {seed} step {step}: median of {} values",
                model.len()
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 72_000);
}

/// The first form of `tick_of`: sort the first 200 000 prices, drop the repeats, gcd of the consecutive differences.
fn tick_of_sorted(pe8: &[i64]) -> f64 {
    fn gcd(a: i64, b: i64) -> i64 {
        let (mut a, mut b) = (a.abs(), b.abs());
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    }
    let mut u: Vec<i64> = pe8.iter().take(200_000).copied().collect();
    u.sort_unstable();
    u.dedup();
    if u.len() < 2 {
        return 1e-8;
    }
    let g = u
        .iter()
        .zip(u.iter().skip(1))
        .map(|(a, b)| b - a)
        .fold(0i64, gcd);
    g.max(1) as f64 / 1e8
}

#[test]
fn tick_of_without_the_sort_equals_the_sorted_gcd() {
    let mut s = 99u64;
    let mut cases: Vec<Vec<i64>> = vec![
        vec![],
        vec![7],
        vec![5, 5, 5],
        vec![10, 30],
        vec![30, 10, 10],
    ];
    for k in 0..300usize {
        let tick = [1i64, 10, 50, 100_000, 1_000_000, 7][k % 6];
        let n = 2 + (lcg(&mut s) % 400) as usize;
        let off = 10_000_000_000i64 + (lcg(&mut s) % 1_000) as i64;
        let steps = 1 + (lcg(&mut s) % 40) as i64;
        cases.push(
            (0..n)
                .map(|_| off + tick * ((lcg(&mut s) as i64) % steps))
                .collect(),
        );
    }
    // more than 200 000 prints: only the first 200 000 count (the tail breaks the tick)
    let mut long: Vec<i64> = (0..200_000i64)
        .map(|k| 5_000_000_000 + 50 * (k % 17))
        .collect();
    long.extend((0..100i64).map(|k| 5_000_000_001 + k));
    cases.push(long);
    for (i, c) in cases.iter().enumerate() {
        assert_eq!(
            tick_of(c).to_bits(),
            tick_of_sorted(c).to_bits(),
            "case {i}"
        );
    }
}

// ---- TK-1125: the signal exits (the MACD exit and its baselines) in the engine ----

#[test]
fn the_signal_exit_off_is_the_stored_walk_and_on_races_the_take() {
    use super::engine::{gen, Params};
    use super::macd::{is_signal_how, MacdCfg, MacdMode, Shape, RULE_G, RULE_P, RULE_R, RULE_T};
    use super::run::LAD;
    use super::scan::next_armed;
    let (mut n_off, mut n_sig, mut n_take, mut n_diff) = (0usize, 0usize, 0usize, 0usize);
    for seed in 0..8u64 {
        let d = random_scan_data(700 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let i1 = n - 100;
        let nact = next_armed(&d.act);
        let sc = scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
        let prm = |macd: MacdCfg| Params {
            share_min: 0.0,
            r10: &d.r10,
            r60: &d.r60,
            cap_n: 0,
            cap_mode: 1,
            reentry: false,
            lad: &LAD,
            macd,
        };
        let mut off = Vec::new();
        gen(
            &sc,
            i0,
            i1,
            &prm(MacdCfg::OFF),
            &mut Ledger::new(),
            &mut off,
        );
        // OFF: every fill's exit is `walk_centre` of its own entry, bit for bit, and no shape is measured
        for f in &off {
            let x = walk_centre(
                sc.t, sc.p, f.ie, f.p_in, f.sd, sc.tick, sc.lat, sc.gx, sc.w0, f.level, f.target,
            )
            .unwrap();
            assert_eq!(
                (
                    f.kx,
                    f.p_out.to_bits(),
                    f.how,
                    f.net.to_bits(),
                    f.mfe.to_bits(),
                    f.mae.to_bits()
                ),
                (
                    x.kx,
                    x.xp.to_bits(),
                    x.how,
                    x.net.to_bits(),
                    x.mfe.to_bits(),
                    x.mae.to_bits()
                )
            );
            assert_eq!(f.shape.kind, Shape::NONE.kind);
            n_off += 1;
        }
        for rule in [RULE_R, RULE_G, RULE_T, RULE_P] {
            for mode in [MacdMode::Only, MacdMode::OrTake] {
                for intrabar in [false, true] {
                    let c = MacdCfg {
                        mode,
                        rule,
                        intrabar,
                        ..MacdCfg::OFF
                    };
                    let mut on = Vec::new();
                    gen(&sc, i0, i1, &prm(c), &mut Ledger::new(), &mut on);
                    assert!(!on.is_empty());
                    // the first fill is untouched by the exit (the ledger has nothing yet)
                    assert_eq!(
                        (on[0].ie, on[0].p_in.to_bits(), on[0].level.to_bits()),
                        (off[0].ie, off[0].p_in.to_bits(), off[0].level.to_bits())
                    );
                    for f in &on {
                        let take = walk_centre(
                            sc.t, sc.p, f.ie, f.p_in, f.sd, sc.tick, sc.lat, sc.gx, sc.w0, f.level,
                            f.target,
                        )
                        .unwrap();
                        assert!(
                            f.kx >= f.ie && f.t_out > f.t_in,
                            "the exit is after the fill"
                        );
                        if is_signal_how(f.how) {
                            n_sig += 1;
                            // the decision is a bar's end or a print, the order reaches the book `lat` later
                            assert!(f.t_out >= f.shape.t_sig + LAT && f.shape.t_sig > f.t_in);
                            if mode == MacdMode::OrTake {
                                assert!(
                                    f.kx < take.kx,
                                    "the signal beat the take: {} {}",
                                    f.kx,
                                    take.kx
                                );
                            }
                        } else if mode == MacdMode::OrTake {
                            // the take came first: it is the stored exit of this entry, bit for bit
                            n_take += 1;
                            assert_eq!(
                                (f.kx, f.how, f.net.to_bits()),
                                (take.kx, take.how, take.net.to_bits())
                            );
                        } else {
                            assert_eq!(f.how, 3, "macd-only without a signal ends with the tape");
                        }
                        if f.how != take.how || f.kx != take.kx {
                            n_diff += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(
        n_off > 50 && n_sig > 100 && n_take > 20 && n_diff > 100,
        "{n_off} {n_sig} {n_take} {n_diff}"
    );
}

/// TK-1125 sabotage audit (F9 / F10 / F13): the stop is an order. Through the engine, with the position's grace window: (1) a walk memo shared by cells that differ only in the order's cost gives, for each cell, the fills of the plain
/// run (the cost is part of the memo key); (2) each lot's exit is its own walk with the arming time = the last fill of its side before its stop order was SENT (a fill that lands while the order is in flight does not disarm it) + the
/// window, the order filled `ml` ms after its trigger, `mt` ticks worse; (3) the defaults (`ml` -1, `mt` 0) are the stored run, fill for fill.
#[test]
fn the_stop_order_pays_its_delay_through_the_engine() {
    use super::drops::Drops;
    use super::engine::{gen_counted, gen_with, Params, WalkMemo};
    use super::macd::MacdCfg;
    use super::run::LAD;
    use super::scan::next_armed;
    use super::walk::{walk_centre_stop_fill, StopCfg, StopRef, TakerFill, HOW_STOP};
    let (mut fills_n, mut stop_n, mut delayed, mut cases, mut in_flight) =
        (0usize, 0usize, 0usize, 0usize, 0usize);
    for seed in 0..6u64 {
        let d = random_scan_data(300 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + LAT + 600);
        let i1 = n - 100;
        let nact = next_armed(&d.act);
        let sc = scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
        let x = 0.0004;
        let grace_ms = 3_000i64;
        let prm = |lat_ms: i64, slip: u32| Params {
            share_min: 0.0,
            r10: &d.r10,
            r60: &d.r60,
            cap_n: 0,
            cap_mode: 1,
            reentry: true,
            lad: &LAD,
            macd: MacdCfg {
                stop: StopCfg {
                    x,
                    refr: StopRef::Fill,
                    grace_ms,
                    restart: true,
                },
                lat_ms,
                slip,
                ..MacdCfg::OFF
            },
        };
        let run = |lat_ms: i64, slip: u32| {
            let mut led = Ledger::new();
            let mut out = Vec::new();
            let mut dr = Drops::default();
            gen_counted(
                &sc,
                i0,
                i1,
                &prm(lat_ms, slip),
                &mut led,
                &mut out,
                None,
                &mut dr,
            );
            out
        };
        let stored = run(-1, 0);
        // (3) the defaults and a zero delay are the stored run
        assert_eq!(
            format!("{stored:?}"),
            format!("{:?}", run(0, 0)),
            "seed {seed}: ml 0"
        );
        let mut memo = WalkMemo::new();
        let mut last_diff = 0usize;
        for (lat_ms, slip) in [
            (-1i64, 0u32),
            (500, 2),
            (2_500, 0),
            (0, 3),
            (500, 2),
            (-1, 0),
        ] {
            let plain = run(lat_ms, slip);
            // (1) one memo for every cost: the fills of the plain run
            let (mut lm, mut fm) = (Ledger::new(), Vec::new());
            gen_with(
                &sc,
                i0,
                i1,
                &prm(lat_ms, slip),
                &mut lm,
                &mut fm,
                Some(&mut memo),
            );
            assert_eq!(
                format!("{plain:?}"),
                format!("{fm:?}"),
                "seed {seed} ml {lat_ms} mt {slip}: the memo mixed two costs"
            );
            if plain.len() != stored.len() || format!("{plain:?}") != format!("{stored:?}") {
                last_diff += 1;
            }
            if lat_ms < 0 && slip == 0 {
                assert_eq!(format!("{plain:?}"), format!("{stored:?}"));
                continue;
            }
            // (2) the oracle: each lot's own walk with the arming time read from the fills of its side
            let tf = TakerFill::new(lat_ms, slip, sc.tick);
            for f in &plain {
                let stop = f.p_in * (1.0 - f.sd * x);
                let walk = |arm_t: i64| {
                    walk_centre_stop_fill(
                        sc.t, sc.p, f.ie, f.p_in, f.sd, sc.tick, sc.lat, sc.gx, sc.w0, f.level,
                        f.target, stop, arm_t, tf,
                    )
                    .unwrap()
                };
                let mut last = f.t_in;
                let (w, until) = loop {
                    let w = walk(last + grace_ms);
                    // the lot is closed, or its stop order sent, at this print: a fill of the side before it re-arms the window
                    let until = if w.how == HOW_STOP {
                        sc.t[w.kt]
                    } else {
                        sc.t[w.kx]
                    };
                    let nl = plain
                        .iter()
                        .filter(|g| {
                            g.sd.to_bits() == f.sd.to_bits() && g.t_in >= f.t_in && g.t_in < until
                        })
                        .map(|g| g.t_in)
                        .max()
                        .unwrap_or(f.t_in);
                    if nl == last {
                        break (w, until);
                    }
                    last = nl;
                };
                assert!(
                    (w.kx, w.how) == (f.kx, f.how)
                        && w.net.to_bits() == f.net.to_bits()
                        && w.xp.to_bits() == f.p_out.to_bits()
                        && sc.t[f.kx] == f.t_out,
                    "seed {seed} ml {lat_ms} mt {slip} ie {}: {w:?} vs fill kx {} how {} net {}",
                    f.ie,
                    f.kx,
                    f.how,
                    f.net
                );
                if f.how == HOW_STOP {
                    stop_n += 1;
                    delayed += usize::from(f.kx != w.kt);
                    // a fill of the side landed after the order was sent and before it filled: it did not disarm it
                    in_flight += usize::from(plain.iter().any(|g| {
                        g.sd.to_bits() == f.sd.to_bits() && g.t_in > until && g.t_in < f.t_out
                    }));
                }
                fills_n += 1;
            }
            cases += 1;
        }
        assert!(last_diff > 0, "seed {seed}: the cost changed nothing");
    }
    assert!(
        cases == 24 && fills_n > 800 && stop_n > 50 && delayed > 20,
        "FAILED {cases} {fills_n} {stop_n} {delayed} {in_flight}"
    );
}
