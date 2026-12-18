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
    g.stack_closed(0, 1000, -5.0);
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
    cross.stack_closed(0, DAY_MS - 1000, -6.0);
    cross.admit(0, 1, true);
    cross.stack_closed(0, DAY_MS + 1000, -6.0);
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
    same.stack_closed(0, 1000, -6.0);
    same.admit(0, 1, true);
    same.stack_closed(0, 2000, -6.0);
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
