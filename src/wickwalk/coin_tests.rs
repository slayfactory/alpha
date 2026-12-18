//! Tests of the coin levers (`coin.rs`): the gate off is the walker as it was; a pause / a bar / a floor refuses exactly the fills the rule names, and sees a closed stack only after its close.

use super::coin::*;
use super::kernel::*;
use std::path::PathBuf;

const T: i64 = 1_790_000_000_000;

fn fill(ie: usize, sec: i64) -> Fill {
    Fill {
        sd: 1.0,
        ie,
        ep: 100.0,
        level: 100.0,
        tgt: 101.0,
        sec,
    }
}

/// A tape of `n` prints, 100 ms apart, at 100.0; after every fill in `lose` the price drops to 98.9 for 350 prints (the 1 % stack stop loses the stack: -114.9 bps = -5.745 $), after every fill in `win` it rises to 101.2 (the centre
/// 101 is hit at once: +97.2 bps = +4.86 $).
fn scene(n: usize, lose: &[usize], win: &[usize]) -> (Vec<i64>, Vec<f64>) {
    let t: Vec<i64> = (0..n)
        .map(|i| T + i64::try_from(i).unwrap() * 100)
        .collect();
    let mut p = vec![100.0; n];
    for &f in lose {
        for v in p.iter_mut().skip(f + 50).take(350) {
            *v = 98.9;
        }
    }
    for &f in win {
        for v in p.iter_mut().skip(f + 50).take(350) {
            *v = 101.2;
        }
    }
    (t, p)
}

fn win_of<'a>(t: &'a [i64], p: &'a [f64], gcx: &'a [f64]) -> Window<'a> {
    Window {
        t,
        p,
        tick: 0.01,
        lat: 4,
        gcx,
        own_gc: true,
        w0: t[0],
    }
}

fn stop1() -> [f64; NPAR] {
    let mut par = [0.0; NPAR];
    par[P_STOPPX] = 1.0;
    par
}

fn walk_rows(
    t: &[i64],
    p: &[f64],
    fills: &[Fill],
    natf: &[f64],
    gate: Option<&mut CoinGate>,
) -> Vec<[f64; 8]> {
    let gcx = vec![101.0; 400];
    let mut x = vec![[0.0; 8]; fills.len()];
    stack_walk_gate(
        &win_of(t, p, &gcx),
        fills,
        natf,
        0.0,
        &stop1(),
        None,
        &[],
        &mut Vec::new(),
        gate,
        &mut x,
    );
    x
}

fn skipped(x: &[[f64; 8]]) -> Vec<bool> {
    x.iter().map(|r| r[0] == -1.0 && r[3] == -1.0).collect()
}

fn pol() -> CoinPolicy {
    CoinPolicy {
        pause_h: 0.05,
        r_pct: 1.0,
        ..CoinPolicy::default()
    }
}

#[test]
fn a_gate_that_never_fires_is_the_walker_as_it_was() {
    let (t, p) = scene(3600, &[100, 600, 2100], &[1100]);
    let fills: Vec<Fill> = [100, 600, 1100, 1600, 2100, 3100]
        .iter()
        .map(|&i| fill(i, 0))
        .collect();
    let natf = vec![f64::NAN; fills.len()];
    let base = walk_rows(&t, &p, &fills, &natf, None);
    let mut g = CoinGate::new(
        CoinPolicy {
            lost_n: 1000,
            day_r: 1000.0,
            bar_r: 1000.0,
            ..pol()
        },
        1000.0,
        None,
    );
    let gated = walk_rows(&t, &p, &fills, &natf, Some(&mut g));
    for (a, b) in base.iter().zip(&gated) {
        for (x, y) in a.iter().zip(b) {
            assert_eq!(x.to_bits(), y.to_bits(), "{a:?} vs {b:?}");
        }
    }
    assert_eq!(g.stat.skip_pause + g.stat.skip_bar + g.stat.skip_q24, 0);
    assert!(CoinPolicy::default().is_off());
    assert!(pol().is_off(), "a pause length and R alone are not a lever");
}

#[test]
fn two_lost_stacks_in_a_row_pause_the_coin_for_the_hours() {
    let (t, p) = scene(3600, &[100, 600, 1100, 1600, 2100, 3100], &[]);
    let fills: Vec<Fill> = [100, 600, 1100, 1600, 2100, 3100]
        .iter()
        .map(|&i| fill(i, 0))
        .collect();
    let natf = vec![f64::NAN; fills.len()];
    let base = walk_rows(&t, &p, &fills, &natf, None);
    assert!(skipped(&base).iter().all(|&s| !s));
    assert!((base[0][4] + 114.9).abs() < 1e-9, "net {}", base[0][4]);
    let mut g = CoinGate::new(CoinPolicy { lost_n: 2, ..pol() }, 1000.0, None);
    let x = walk_rows(&t, &p, &fills, &natf, Some(&mut g));
    // the stack of fill 600 closes at print 651 (65.1 s); the pause runs 180 s: fills at 110 s, 160 s, 210 s are refused, the one at 310 s is not
    assert_eq!(skipped(&x), [false, false, true, true, true, false]);
    assert_eq!(x[2], [-1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0]);
    assert_eq!(
        x[0], base[0],
        "a refused fill later does not touch the earlier ones"
    );
    assert_eq!(x[5][4].to_bits(), base[5][4].to_bits());
    let r = g.report(3, 7);
    assert_eq!((r[0], r[1]), (3.0, 7.0));
    assert_eq!((r[2], r[6]), (3.0, 1.0), "3 skipped by the pause, 1 pause");
    assert_eq!((r[8], r[9]), (3.0, 3.0), "3 stacks closed, 3 lost");
    assert!((r[10] + 3.0 * 5.745).abs() < 1e-9, "cum {}", r[10]);
}

#[test]
fn a_win_in_between_resets_the_count() {
    let (t, p) = scene(3600, &[100, 1100, 1600, 2100, 3100], &[600]);
    let fills: Vec<Fill> = [100, 600, 1100, 1600, 2100, 3100]
        .iter()
        .map(|&i| fill(i, 0))
        .collect();
    let natf = vec![f64::NAN; fills.len()];
    let mut g = CoinGate::new(CoinPolicy { lost_n: 2, ..pol() }, 1000.0, None);
    let x = walk_rows(&t, &p, &fills, &natf, Some(&mut g));
    assert!((x[1][4] - 97.2).abs() < 1e-9, "the win {}", x[1][4]);
    // lost, WON, lost, lost: the win resets the count, so the pause starts only when the stack of 1600 closes (160.1 s) and runs to 340.1 s: the fills at 210 s and 310 s are refused (with no win the pause would start at 65.1 s)
    assert_eq!(skipped(&x), [false, false, false, false, true, true]);
}

#[test]
fn the_days_loss_in_r_pauses_the_coin() {
    let (t, p) = scene(3600, &[100, 600, 1100, 1600, 2100, 3100], &[]);
    let fills: Vec<Fill> = [100, 600, 1100, 1600, 2100, 3100]
        .iter()
        .map(|&i| fill(i, 0))
        .collect();
    let natf = vec![f64::NAN; fills.len()];
    // R = 1 % of 1 000 $ = 10 $: two stacks lose 11.49 $ = 1.149 R, so 1 R fires at the second close, 2 R at the fourth (4 x 5.745 = 22.98 $)
    let mut one = CoinGate::new(
        CoinPolicy {
            day_r: 1.0,
            ..pol()
        },
        1000.0,
        None,
    );
    let x1 = walk_rows(&t, &p, &fills, &natf, Some(&mut one));
    assert_eq!(skipped(&x1), [false, false, true, true, true, false]);
    let mut two = CoinGate::new(
        CoinPolicy {
            day_r: 2.0,
            ..pol()
        },
        1000.0,
        None,
    );
    let x2 = walk_rows(&t, &p, &fills, &natf, Some(&mut two));
    // -22.98 $ after the fourth close (165.1 s) crosses -20 $: the pause runs to 345.1 s
    assert_eq!(skipped(&x2), [false, false, false, false, true, true]);
}

#[test]
fn the_running_loss_bars_the_coin_for_the_rest_of_the_walk() {
    let (t, p) = scene(3600, &[100, 600, 1100, 1600, 2100, 3100], &[]);
    let fills: Vec<Fill> = [100, 600, 1100, 1600, 2100, 3100]
        .iter()
        .map(|&i| fill(i, 0))
        .collect();
    let natf = vec![f64::NAN; fills.len()];
    // R = 10 $; bar at -1.5 R = -15 $: crossed by the third close (-17.235 $)
    let mut g = CoinGate::new(
        CoinPolicy {
            bar_r: 1.5,
            ..pol()
        },
        1000.0,
        None,
    );
    let x = walk_rows(&t, &p, &fills, &natf, Some(&mut g));
    assert_eq!(skipped(&x), [false, false, false, true, true, true]);
    assert!(g.stat.barred_at > 0);
    // carried to the coin's next window: still barred
    let (t2, p2) = scene(400, &[], &[]);
    let x2 = walk_rows(&t2, &p2, &[fill(100, 0)], &[f64::NAN], Some(&mut g));
    assert_eq!(skipped(&x2), [true]);
    assert_eq!(g.report(0, 0)[3], 4.0);
}

#[test]
fn the_shortlist_reads_the_24h_volume_at_the_decision_hour() {
    let (t, p) = scene(400, &[], &[]);
    let h0 = usize::try_from((T - T0_MS).div_euclid(HOUR_MS)).unwrap();
    let mut q24 = vec![f64::NAN; NH];
    q24[h0] = 5.0e5;
    q24[h0 + 2] = 3.0e6;
    let fills = [fill(50, 0), fill(60, 3600), fill(70, 7200)];
    let natf = [f64::NAN; 3];
    let mut g = CoinGate::new(
        CoinPolicy {
            floor_q24: 1.0e6,
            ..CoinPolicy::default()
        },
        1000.0,
        Some(&q24),
    );
    let x = walk_rows(&t, &p, &fills, &natf, Some(&mut g));
    assert_eq!(
        skipped(&x),
        [true, true, false],
        "0.5 M$, no table (NaN), 3 M$"
    );
    assert_eq!(g.stat.skip_q24, 2);
    // a coin without a table is on no shortlist
    let mut none = CoinGate::new(
        CoinPolicy {
            floor_q24: 1.0e6,
            ..CoinPolicy::default()
        },
        1000.0,
        None,
    );
    let xn = walk_rows(&t, &p, &fills, &natf, Some(&mut none));
    assert!(skipped(&xn).iter().all(|&s| s));
}

#[test]
fn the_natr_floor_refuses_a_low_or_unknown_natr() {
    let (t, p) = scene(400, &[], &[]);
    let fills = [fill(50, 0), fill(60, 0), fill(70, 0)];
    let mut g = CoinGate::new(
        CoinPolicy {
            floor_natf: 0.01,
            ..CoinPolicy::default()
        },
        1000.0,
        None,
    );
    let x = walk_rows(&t, &p, &fills, &[0.001, f64::NAN, 0.02], Some(&mut g));
    assert_eq!(skipped(&x), [true, true, false]);
    assert_eq!(g.stat.skip_natf, 2);
}

#[test]
fn a_close_is_seen_only_after_its_close_and_the_order_delay() {
    let mut g = CoinGate::new(
        CoinPolicy {
            lost_n: 1,
            pause_h: 1.0,
            r_pct: 1.0,
            ..CoinPolicy::default()
        },
        1000.0,
        None,
    );
    g.admit(0, 0, true);
    g.stack_closed(0, 1000, -5.0, false);
    assert_eq!(
        g.verdict(1003, 4, 0, f64::NAN),
        0,
        "the cancel of the pause would arrive at 1004"
    );
    assert_eq!(g.verdict(1004, 4, 0, f64::NAN), BY_PAUSE);
    assert_eq!(g.verdict(1000 + HOUR_MS - 1, 4, 0, f64::NAN), BY_PAUSE);
    assert_eq!(
        g.verdict(1000 + HOUR_MS, 4, 0, f64::NAN),
        0,
        "the pause is over after the hours"
    );
    assert_eq!(g.stat.pauses, 1);
}

#[test]
fn the_day_counter_restarts_at_the_utc_day() {
    let mut cross = CoinGate::new(
        CoinPolicy {
            day_r: 1.0,
            pause_h: 1.0,
            r_pct: 1.0,
            ..CoinPolicy::default()
        },
        1000.0,
        None,
    ); // R = 10 $
    cross.admit(0, 0, true);
    cross.stack_closed(0, DAY_MS - 1000, -6.0, false);
    cross.admit(0, 1, true);
    cross.stack_closed(0, DAY_MS + 1000, -6.0, false);
    assert_eq!(
        cross.verdict(DAY_MS + 2000, 4, 0, f64::NAN),
        0,
        "-6 $ a day each, never -10 $"
    );
    let mut same = CoinGate::new(
        CoinPolicy {
            day_r: 1.0,
            pause_h: 1.0,
            r_pct: 1.0,
            ..CoinPolicy::default()
        },
        1000.0,
        None,
    );
    same.admit(0, 0, true);
    same.stack_closed(0, 1000, -6.0, false);
    same.admit(0, 1, true);
    same.stack_closed(0, 2000, -6.0, false);
    assert_eq!(same.verdict(3000, 4, 0, f64::NAN), BY_PAUSE);
}

fn tmp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("wickwalk-coin-{}-{name}", std::process::id()))
}

#[test]
fn the_coin_cells_file_is_read_and_checked() {
    let f = tmp("cells.tsv");
    std::fs::write(
        &f,
        "# name lost_n day_r pause_h bar_r r_pct floor_q24 floor_natf\nc-a\t2\t0\t4\t0\t1\t0\t0\nc-b\t0\t0\t0\t0\t0\t3000000\t0\nc-off\t0\t0\t0\t0\t0\t0\t0\n",
    )
    .unwrap();
    let m = read_coin_cells(&f).unwrap();
    assert_eq!(m.len(), 3);
    assert_eq!(m["c-a"].lost_n, 2);
    assert!((m["c-b"].floor_q24 - 3.0e6).abs() < 1e-6);
    assert!(m["c-off"].is_off() && !m["c-a"].is_off() && !m["c-b"].is_off());
    std::fs::write(&f, "c-a\t2\t0\t0\t0\t1\t0\t0\n").unwrap();
    assert!(read_coin_cells(&f).is_err(), "a pause with no hours");
    std::fs::write(&f, "c-a\t0\t2\t4\t0\t0\t0\t0\n").unwrap();
    assert!(read_coin_cells(&f).is_err(), "a day loss in R with no R");
    std::fs::write(&f, "c-a\t2\t0\t4\t0\t1\t0\n").unwrap();
    assert!(read_coin_cells(&f).is_err(), "seven fields");
    std::fs::write(&f, "c-a\t2\t0\t4\t0\t1\t0\t0\nc-a\t3\t0\t4\t0\t1\t0\t0\n").unwrap();
    assert!(read_coin_cells(&f).is_err(), "listed twice");
    std::fs::remove_file(&f).ok();
}

#[test]
fn the_watch_reader_takes_the_column_of_a_coin() {
    let d = tmp("watch");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("syms.txt"), "AAAUSDT\nBBBUSDT\n").unwrap();
    let mut bytes = Vec::new();
    for h in 0..NH {
        bytes.extend_from_slice(&(h as f64).to_le_bytes());
        bytes.extend_from_slice(&(h as f64 + 0.5).to_le_bytes());
    }
    std::fs::write(d.join("q24.f64"), &bytes).unwrap();
    let m = read_watch_q24(&d, &["BBBUSDT".to_string(), "ZZZUSDT".to_string()]).unwrap();
    assert_eq!(m.len(), 1);
    let b = &m["BBBUSDT"];
    assert_eq!((b.len(), b[0], b[17]), (NH, 0.5, 17.5));
    std::fs::write(d.join("q24.f64"), &bytes[..bytes.len() - 8]).unwrap();
    assert!(read_watch_q24(&d, &[]).is_err(), "a short table");
    std::fs::remove_dir_all(&d).ok();
}

// ---- the block null (`blocknull.rs`) ----

use super::blocknull::{
    coin_dd, eval, in_iv, label_of, merge_floors, merge_iv, placed, sign_p, Blk, CellSummary, Eval,
    FillM, Side,
};

/// The dense scan of `walk_coin` over the whole series, the reference of the sparse one.
fn dense_dd(fills: &[FillM], n: usize) -> f64 {
    let (mut su, mut ss) = (vec![0.0f64; n], vec![0.0f64; n]);
    for f in fills {
        for (k, m) in f.marks.iter().enumerate() {
            su[f.ia + k] += m;
        }
        ss[f.io] += f.net_bps * 1e-4 * POS;
    }
    let (mut cs, mut peak, mut best) = (0.0f64, 0.0f64, 0.0f64);
    for (s, u) in ss.iter().zip(&su) {
        cs += s;
        let v = cs + u;
        if v > peak {
            peak = v;
        }
        if peak - v > best {
            best = peak - v;
        }
    }
    best
}

fn fm(ia: usize, marks: &[f64], net_bps: f64) -> FillM {
    FillM {
        t_in: i64::try_from(ia).unwrap() * 1000,
        ia,
        io: ia + marks.len(),
        marks: marks.to_vec(),
        net_bps,
    }
}

#[test]
fn the_sparse_scan_equals_the_dense_scan_bit_for_bit() {
    let fills = vec![
        fm(100, &[-1.0, -3.0, -2.0, 4.0], -50.0),
        fm(102, &[-0.5, -6.0, 1.0], 20.0),
        fm(5000, &[2.0, -8.0, -9.0, 1.0, 3.0], -120.0),
        fm(9000, &[], 10.0),
        fm(9001, &[1.0, 1.0], 30.0),
    ];
    let n = 12_000;
    let want = dense_dd(&fills, n);
    let (mut su, mut ss) = (vec![0.0f64; n], vec![0.0f64; n]);
    let o = coin_dd(&fills, |_| true, &mut su, &mut ss);
    assert_eq!(o.dd.to_bits(), want.to_bits(), "{} vs {want}", o.dd);
    assert!(
        su.iter().chain(&ss).all(|&v| v == 0.0),
        "the buffers are zero again"
    );
    // a kept subset equals the dense scan of the subset
    let sub: Vec<FillM> = fills
        .iter()
        .filter(|f| f.ia != 102)
        .map(|f| fm(f.ia, &f.marks, f.net_bps))
        .collect();
    let o2 = coin_dd(&fills, |f| f.ia != 102, &mut su, &mut ss);
    assert_eq!(o2.dd.to_bits(), dense_dd(&sub, n).to_bits());
    assert!((o2.money - 500.0 * (-50.0 - 120.0 + 10.0 + 30.0) / 1e4).abs() < 1e-12);
}

#[test]
fn a_block_is_replaced_by_its_draw_and_coin_alone_and_wraps() {
    let (ms0, ms1) = (0i64, 1_000_000_000i64);
    let b = [
        Blk {
            kind: 1,
            start: 5,
            len: 400_000_000,
        },
        Blk {
            kind: 2,
            start: 900_000_000,
            len: 0,
        },
    ];
    let a = placed(&b, 7, 11, ms0, ms1, &[]);
    assert_eq!(
        a,
        placed(&b, 7, 11, ms0, ms1, &[]),
        "the same draw and coin give the same pattern"
    );
    assert_ne!(a, placed(&b, 8, 11, ms0, ms1, &[]));
    assert_ne!(a, placed(&b, 7, 12, ms0, ms1, &[]));
    // the bar keeps its remaining-month length (100 M ms), a pause its own; every piece lies inside the month and the total length is kept
    let total: i64 = a.iter().map(|&(s, e)| e - s).sum();
    assert_eq!(total, 400_000_000 + 100_000_000);
    assert!(a.iter().all(|&(s, e)| ms0 <= s && s <= e && e <= ms1));
    // the j-th block does not depend on the other blocks
    assert_eq!(placed(&b[..1], 7, 11, ms0, ms1, &[]).first(), a.first());
}

#[test]
fn the_sign_test_is_exact_two_sided() {
    assert!((sign_p(0, 5) - 0.0625).abs() < 1e-12);
    assert!((sign_p(3, 3) - 1.0).abs() < 1e-12);
    assert!((sign_p(1, 4) - 0.375).abs() < 1e-12);
    assert_eq!(sign_p(0, 0), 1.0);
}

#[test]
fn the_thesis_counts_parts_carriers_risers_and_the_money_rule() {
    let uai = [false; 4];
    let ptb = [false, false, false, true];
    let side = |dd: [f64; 4], m: f64| Side {
        dd: dd.to_vec(),
        money: [m, m],
    };
    let s: Vec<Side> = (0..4).map(|_| side([10.0; 4], 100.0)).collect();
    // every coin falls 5 pp; money 95 of 100 passes, 89 does not (the 4th part)
    let x: Vec<Side> = [95.0, 95.0, 95.0, 89.0]
        .iter()
        .map(|&m| side([5.0; 4], m))
        .collect();
    let e = eval(&s, &x, &uai, &ptb);
    assert_eq!((e.a, e.a_all, e.a_xp), (3, 3, 3));
    assert_eq!((e.carriers, e.risers), (4, 0));
    assert_eq!((e.n_fall, e.n_rise), (4, 0));
    assert!((e.sign_p - 0.125).abs() < 1e-12);
    assert!(!e.pass(), "3 of 4 parts is below 5");
    // PTB rises by 2 pp while the others fall: the worst coin is PTB (12 > 10), no part passes ex-UAI, and without PTB all four do
    let x2: Vec<Side> = (0..4).map(|_| side([5.0, 5.0, 5.0, 12.0], 95.0)).collect();
    let e2 = eval(&s, &x2, &uai, &ptb);
    assert_eq!((e2.a, e2.a_xp, e2.carriers), (0, 4, 0));
    assert_eq!(
        e2.risers, 1,
        "PTB rises 2 pp in all 4 parts although no part passes"
    );
    assert_eq!((e2.n_fall, e2.n_rise), (3, 1));
    assert!((e2.sign_p - 0.625).abs() < 1e-12);
    // a base with money <= 0 asks only money >= the base's
    let s3: Vec<Side> = (0..4).map(|_| side([10.0; 4], -50.0)).collect();
    let x3: Vec<Side> = [-40.0, -60.0, -50.0, -10.0]
        .iter()
        .map(|&m| side([5.0; 4], m))
        .collect();
    assert_eq!(eval(&s3, &x3, &uai, &ptb).a, 3);
    // a mean change under 1 pp is neither a fall nor a rise
    let x4: Vec<Side> = (0..4).map(|_| side([9.5; 4], 100.0)).collect();
    let e4 = eval(&s, &x4, &uai, &ptb);
    assert_eq!((e4.n_fall, e4.n_rise, e4.carriers, e4.risers), (0, 0, 0, 0));
    assert_eq!(
        e4.a, 4,
        "the drawdown is still below the base's in every part"
    );
}

#[test]
fn a_block_starts_inside_the_coins_active_time() {
    let (ms0, ms1) = (0i64, 1_000_000i64);
    let active = [(100_000i64, 200_000i64), (500_000, 600_000)];
    let b: Vec<Blk> = (0..60)
        .map(|j| Blk {
            kind: 1,
            start: j,
            len: 1_000,
        })
        .collect();
    let a = placed(&b, 5, 9, ms0, ms1, &active);
    assert_eq!(a.len(), 60);
    assert!(
        a.iter().all(|&(s, e)| (100_000..200_000).contains(&s)
            || (500_000..600_000).contains(&s) && e - s == 1_000),
        "every start is a time the coin trades"
    );
    assert!(a.iter().any(|&(s, _)| s < 200_000) && a.iter().any(|&(s, _)| s >= 500_000));
    // the same fractions in another part's spans: the same draw, a mapped start
    assert_eq!(a, placed(&b, 5, 9, ms0, ms1, &active));
    assert_ne!(a, placed(&b, 5, 9, ms0, ms1, &[(0, 1_000_000)]));
}

#[test]
fn the_floors_hours_merge_into_runs_and_the_binary_search_equals_the_scan() {
    let h = 3_600_000i64;
    let blk = |kind: u8, start: i64, len: i64| Blk { kind, start, len };
    let v = [
        blk(3, 2 * h, h),
        blk(3, 3 * h, h),
        blk(1, 3 * h + 5, h),
        blk(3, 4 * h, h),
        blk(3, 9 * h, h),
        blk(2, 20 * h, 0),
    ];
    let m = merge_floors(&v);
    let key: Vec<(u8, i64, i64)> = m.iter().map(|b| (b.kind, b.start, b.len)).collect();
    assert_eq!(
        key,
        vec![
            (3, 2 * h, 3 * h),
            (1, 3 * h + 5, h),
            (3, 9 * h, h),
            (2, 20 * h, 0)
        ],
        "three touching hours are one run of three, the pause and the bar pass"
    );
    // the binary search equals the scan over the merged intervals
    let iv = merge_iv(vec![(10, 20), (15, 30), (40, 41), (5, 6), (30, 35)]);
    assert_eq!(iv, vec![(5, 6), (10, 35), (40, 41)]);
    for t in -2..50 {
        let scan = iv.iter().any(|&(a, b)| a <= t && t < b);
        assert_eq!(in_iv(&iv, t), scan, "t = {t}");
    }
}

#[test]
fn the_blocks_of_a_gate_are_recorded_for_the_block_null() {
    // R = 10 $: a pause of 1 h after every lost stack, a bar at -1 R
    let mut g = CoinGate::new(
        CoinPolicy {
            lost_n: 1,
            pause_h: 1.0,
            r_pct: 1.0,
            bar_r: 1.0,
            ..CoinPolicy::default()
        },
        1000.0,
        None,
    );
    g.admit(0, 0, true);
    g.stack_closed(0, 1000, -5.0, false);
    g.admit(0, 1, true);
    g.stack_closed(0, 2 * HOUR_MS, -7.0, true);
    assert_eq!(g.verdict(3 * HOUR_MS, 4, 0, f64::NAN), BY_BAR);
    // a pause per lost stack and the bar at the second close; the forced close of the tape fired both of the second
    assert_eq!(
        g.blocks(),
        vec![
            (1, 1000, HOUR_MS),
            (1, 2 * HOUR_MS, HOUR_MS),
            (2, 2 * HOUR_MS, 0)
        ]
    );
    assert_eq!((g.stat.pauses, g.stat.eot_fires), (2, 2));
    // a floor refuses coin-hours: one block per hour, repeats inside the hour are one
    let mut f = CoinGate::new(
        CoinPolicy {
            floor_q24: 1.0e6,
            ..CoinPolicy::default()
        },
        1000.0,
        None,
    );
    let d5 = T0_MS + 5 * HOUR_MS + 100;
    assert_eq!(f.verdict(d5 + 1000, 4, d5, f64::NAN), BY_Q24);
    assert_eq!(f.verdict(d5 + 2000, 4, d5 + 50, f64::NAN), BY_Q24);
    let d7 = T0_MS + 7 * HOUR_MS;
    assert_eq!(f.verdict(d7 + 1000, 4, d7, f64::NAN), BY_Q24);
    assert_eq!(
        f.blocks(),
        vec![
            (3, T0_MS + 5 * HOUR_MS, HOUR_MS),
            (3, T0_MS + 7 * HOUR_MS, HOUR_MS)
        ]
    );
    assert_eq!(f.stat.eot_fires, 0);
}

fn summary(a: usize, carriers: usize, a_xp: usize) -> CellSummary {
    CellSummary {
        test: "c".into(),
        parts: 8,
        obs: Some(Eval {
            a,
            a_xp,
            carriers,
            ..Eval::default()
        }),
        carrier_syms: Vec::new(),
        q_pass: 0.01,
        unmatched: Some(0),
        below_null: 6,
        dd_below: 0,
        dd_above: 0,
        no_reach: 0,
        top_coin: String::new(),
        top_share: 0.3,
        reasons: [0; 4],
        base_fills: 0,
        null_refused_p50: 0.0,
        money_ex: (90.0, 100.0),
        money_all: (90.0, 100.0),
    }
}

#[test]
fn the_labels_follow_the_pre_registered_order() {
    let c = summary(6, 4, 6);
    assert_eq!(label_of(&c, 0.10), "carried and selective");
    assert_eq!(
        label_of(&c, 0.30),
        "cuts, within luck",
        "the family sum is too large"
    );
    let mut nr = summary(6, 4, 6);
    nr.unmatched = Some(4);
    assert!(!nr.q_read());
    assert_eq!(
        label_of(&nr, 0.10),
        "cuts, within luck",
        "a not-read cell is never selective"
    );
    let mut bn = summary(6, 4, 6);
    bn.below_null = 4;
    assert_eq!(label_of(&bn, 0.10), "cuts, within luck");
    assert_eq!(label_of(&summary(6, 2, 6), 0.10), "one coin");
    assert_eq!(
        label_of(&summary(5, 4, 4), 0.10),
        "one coin",
        "PTB out leaves 4 parts"
    );
    let mut tc = summary(6, 4, 6);
    tc.top_share = 0.6;
    assert_eq!(
        label_of(&tc, 0.10),
        "one coin",
        "one coin has most refusals"
    );
    let mut cost = summary(3, 4, 3);
    cost.dd_below = 6;
    assert_eq!(label_of(&cost, 0.10), "cuts by cost");
    let mut worse = summary(0, 0, 0);
    worse.dd_above = 5;
    assert_eq!(label_of(&worse, 0.10), "worse");
    let mut nrc = summary(0, 0, 0);
    nrc.no_reach = 5;
    assert_eq!(label_of(&nrc, 0.10), "does not reach");
    let mut mixed = summary(0, 0, 0);
    (mixed.dd_below, mixed.dd_above) = (3, 5);
    assert_eq!(
        label_of(&mixed, 0.10),
        "worse",
        "5 above is worse whatever the 3 below"
    );
    assert_eq!(label_of(&summary(2, 1, 2), 0.10), "not shown");
}
