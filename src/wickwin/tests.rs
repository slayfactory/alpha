//! Unit tests of the window builder (`alpha::wickwin`). The reference values in `tests_ref.rs` are printed by the Python originals (`tools/p42/tk1125/wickwin_testref.py`: `levers.build_windows`, `levers.gate_masks`,
//! `levers.run_cfg(LEVERS[0])`, `coin_fit_agg.choose`, `levers.coin_job` on a coin without a tape); the equality of the whole A / B run with the stored `frozen.npz` / `skipped.npz` / shard rows is the gate in the task card
//! (`tools/p42/tk1125/wickwin_inputs.py npz | windows`).

use super::decide::{choose, sets, sets_with};
use super::io::{read_attrs, read_events, read_inputs, read_rank, CoinEv};
use super::kernel::{machines_base, Prints, Row, Seconds};
use super::run::{epoch_day, run, Opts};
use super::tape::{WinTape, DAY_MS};
use super::tests_ref::*;
use super::watch::{hours, series_span, store_coins, write_rank};
use super::windows::{build_windows, coin_job, gate_masks_nh, Bursts, Job, Span, WinRow};
use crate::breakout::bars42::{encode_day, store_bytes};
use crate::wickfit::bars::{read_minutes_into_span, Minutes};
use crate::wickfit::levers::{px, return_flags, second_arrays, SELECTORS};
use crate::wickfit::watch::{rank_table, HourSeries};
use crate::wickfit::{DAY0, DM, NH};
use crate::wickwalk::kernel::grid_filter;
use crate::wickwalk::num::i64_from_f64;
use crate::wickwalk::tape::{tick_of, DAY1};
use std::fs;
use std::path::{Path, PathBuf};

fn t0() -> i64 {
    DAY0 * DAY_MS
}

pub(super) fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("tk1125-wickwin-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn ranks(v: &[i64]) -> Vec<i16> {
    v.iter().map(|&x| i16::try_from(x).unwrap()).collect()
}

#[test]
fn span_of_the_stored_months_and_of_month_c() {
    let ab = Span::new(DAY1);
    assert_eq!(ab.nh(), 8_088);
    assert_eq!(ab.t0(), DAY0 * DAY_MS);
    assert_eq!(ab.t_end(), (DAY1 + 1) * DAY_MS - 700_000);
    // the last day of the stored months and of month C
    assert_eq!(epoch_day("2026-11-13").unwrap(), DAY1);
    let c = Span::new(epoch_day("2026-12-13").unwrap());
    assert_eq!(c.day1, DAY1 + 30);
    assert_eq!(c.nh(), 8_808);
    assert_eq!(c.t_end(), (DAY1 + 31) * DAY_MS - 700_000);
    assert!(epoch_day("2026-13-40").is_err());
}

fn pairs(v: &[i64]) -> Vec<(i64, i64)> {
    v.chunks_exact(2)
        .map(|c| (c.first().copied().unwrap(), c.get(1).copied().unwrap()))
        .collect()
}

#[test]
fn build_windows_equals_levers_build_windows() {
    let span = Span::new(DAY0 + 1);
    for (name, tk, rank, out) in [
        ("A", BW_A_TK, BW_A_RANK, BW_A_OUT),
        ("B", BW_B_TK, BW_B_RANK, BW_B_OUT),
        ("C", BW_C_TK, BW_C_RANK, BW_C_OUT),
    ] {
        let got = build_windows(tk, &ranks(rank), span);
        assert_eq!(got, pairs(out), "case {name}");
    }
    // shape of case A: one stretch from the first wick to t_end cut into 2-h pieces, the last clamped to t_end
    let a = build_windows(BW_A_TK, &ranks(BW_A_RANK), span);
    assert_eq!(a.first().map(|x| x.0), BW_A_TK.first().copied());
    assert_eq!(a.last().map(|x| x.1), Some(span.t_end()));
    assert!(a
        .iter()
        .all(|&(d, e)| e - d <= 7_200_000 && e - d >= 60_000));
    // case C: no wick, no window
    assert!(BW_C_OUT.is_empty());
}

fn runs_of(m: &[i8]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < m.len() {
        if m.get(i).copied().unwrap_or(0) != 0 {
            let a = i;
            while m.get(i).copied().unwrap_or(0) != 0 {
                i += 1;
            }
            out.push((a, i));
        } else {
            i += 1;
        }
    }
    out
}

#[test]
fn gate_masks_equal_levers_gate_masks_for_every_selector() {
    let tk_f: Vec<f64> = GM_TK.iter().map(|&x| x as f64).collect();
    let tx_f: Vec<f64> = GM_TX.iter().map(|&x| x as f64).collect();
    let (retk, retflag) = return_flags(&tk_f, &tx_f, GM_HALF);
    let rank = ranks(GM_RANK);
    let us: Vec<i64> = (0..GM_US_N)
        .map(|k| GM_US0 + i64::try_from(k).unwrap() * GM_US_STEP)
        .collect();
    assert_eq!(GM_RUNS.len(), 2 * SELECTORS.len());
    for &(si, pred_a, runs) in GM_RUNS {
        let m = gate_masks_nh(
            &us,
            GM_TK,
            &retk,
            &retflag,
            &rank,
            &SELECTORS[si],
            pred_a,
            t0(),
        );
        assert_eq!(runs_of(&m), runs.to_vec(), "selector {si} predA {pred_a}");
    }
}

/// The synthetic tape of `wickwin_testref.py`: a print every 0.4 s, 0.01 ticks, a wick down at print 2000 and one up at print 2500, an integer LCG walk (seed 7).
fn kernel_tape() -> (Vec<i64>, Vec<i64>) {
    let mut s = 7u64;
    let mut next = || {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        i64::try_from(s >> 33).unwrap()
    };
    let (mut t, mut pe8) = (Vec::new(), Vec::new());
    let mut v = 0i64;
    for i in 0..3000i64 {
        v += next() % 3 - 1;
        let off = if (2000..2040).contains(&i) {
            -40
        } else if (2040..2080).contains(&i) {
            -40 + (i - 2040 + 1)
        } else if (2500..2530).contains(&i) {
            50
        } else if (2530..2580).contains(&i) {
            50 - (i - 2530 + 1)
        } else {
            0
        };
        t.push(KT_T0 + i * 400);
        pe8.push(10_000_000_000 + (v + off) * 1_000_000);
    }
    (t, pe8)
}

/// The four base variants over the synthetic tape with the arming mask `act`.
fn kernel_rows(act_from: usize) -> Vec<Row> {
    let (t, pe8) = kernel_tape();
    let p: Vec<f64> = pe8.iter().map(|&x| px(x)).collect();
    let i0 = t.partition_point(|&v| v < KT_T0 + 600_000);
    assert_eq!(i0, KT_I0);
    let tick = tick_of(&pe8[i0..]);
    assert_eq!(tick, KT_TICK);
    let (y, c, sg) = grid_filter(&t, &p, KT_W0, KT_NS);
    let (send, smin, smax) = second_arrays(&t, &pe8, KT_W0, 4, KT_NS + 1);
    let smin_f: Vec<f64> = smin.iter().map(|&x| px(x)).collect();
    let smax_f: Vec<f64> = smax.iter().map(|&x| px(x)).collect();
    let mut act = vec![0i8; KT_NS + 1];
    for a in act.iter_mut().skip(act_from) {
        *a = 1;
    }
    let pr = Prints { t: &t, p: &p };
    let sec = Seconds {
        gy: &y,
        gc: &c,
        gs: &sg,
        act: &act,
        send: &send,
        smin: &smin_f,
        smax: &smax_f,
    };
    let mut rows = Vec::new();
    let mut n = 0;
    for v in 0..4 {
        n += machines_base(
            &pr,
            &sec,
            (i0, t.len()),
            KT_W0,
            &[2.0, 4.0, 8.0],
            tick,
            v,
            &mut rows,
        );
    }
    assert_eq!(n, rows.len());
    rows
}

#[test]
fn base_kernel_equals_run_cfg_of_the_base_lever() {
    let rows = kernel_rows(0);
    assert_eq!(rows.len(), KT_ROWS.len());
    for (k, (g, e)) in rows.iter().zip(KT_ROWS).enumerate() {
        assert_eq!(g, e, "fill {k}");
    }
    // both sides trade: before and after the instant between the wicks (w0 + 895 s)
    assert!(rows
        .iter()
        .any(|r| r[1] > 0.0 && r[3] < 1_765_498_500_000.0));
    assert!(rows
        .iter()
        .any(|r| r[1] < 0.0 && r[3] > 1_765_498_500_000.0));
}

#[test]
fn base_kernel_respects_the_arming_mask() {
    let rows = kernel_rows(900);
    assert_eq!(rows.len(), KT2_ROWS.len());
    for (k, (g, e)) in rows.iter().zip(KT2_ROWS).enumerate() {
        assert_eq!(g, e, "fill {k}");
    }
    // nothing from the seconds before 900 s is filled: the first entry is after w0 + 900 s
    assert!(rows.iter().all(|r| r[3] >= (KT_W0 + 900_000) as f64));
    assert!(rows.len() < kernel_rows(0).len());
}

fn pool() -> Vec<(f64, usize)> {
    CH_POOL
        .iter()
        .enumerate()
        .map(|(i, &(tl, _))| (tl, i))
        .collect()
}

#[test]
fn choose_equals_coin_fit_agg_choose() {
    let p = pool();
    let money = |w: usize| CH_POOL.get(w).map_or([0.0; 4], |x| x.1);
    for &(dm, want) in CH_OUT {
        let d = (t0() + dm * 60_000) as f64;
        let got = choose(&p, &money, d).map_or(9, |v| v);
        assert_eq!(got, want, "D = T0 + {dm} min");
    }
}

#[test]
fn choose_stands_aside_on_a_non_positive_best_and_takes_the_first_of_a_tie() {
    let p: Vec<(f64, usize)> = (0..5).map(|i| (f64::from(i) * 1.0e6, i as usize)).collect();
    let d = 1.0e9;
    // all negative: -1
    let neg = |_w: usize| [-1.0, -2.0, -3.0, -4.0];
    assert_eq!(choose(&p, &neg, d), Some(-1));
    // best exactly zero: not above zero, -1
    let zero = |_w: usize| [0.0, 0.0, 0.0, 0.0];
    assert_eq!(choose(&p, &zero, d), Some(-1));
    // a tie of the best: the first variant (argmax)
    let tie = |_w: usize| [0.0, 1.0, 1.0, 0.5];
    assert_eq!(choose(&p, &tie, d), Some(1));
    // fewer than three known earlier windows: not decided; a window whose last event + 20 min is after D is not known
    assert_eq!(choose(&p, &tie, 2.0e6 + 1_200_000.0 - 1.0), None);
    assert_eq!(choose(&p, &tie, 2.0e6 + 1_200_000.0), Some(1));
    assert_eq!(choose(&[], &tie, d), None);
}

fn wr(coin: usize, fam: u8, id: usize, d: f64, status: i32) -> WinRow {
    WinRow {
        coin,
        fam,
        id,
        d,
        wend: d + 1.0e6,
        status,
        nk: if fam == 0 { 3 } else { 7 },
        t_first: f64::NAN,
        t_last: f64::NAN,
        money: [0.0; 4],
        armed_main: false,
        selmask: 0,
        nw: 0,
        fills: Vec::new(),
    }
}

fn hist(coin: usize, id: usize, t_first: f64, money: [f64; 4]) -> WinRow {
    let mut r = wr(coin, 0, id, t_first - 3.6e6, 0);
    r.t_first = t_first;
    r.t_last = t_first + 1.0e6;
    r.money = money;
    r
}

fn armed(coin: usize, id: usize, d: f64, status: i32, main: bool) -> WinRow {
    let mut r = wr(coin, 1, id, d, status);
    r.armed_main = main;
    r
}

fn fill(vid: f64, net: f64) -> Row {
    [vid, 1.0, 0.0, 1.0, 2.0, 3.0, 4.0, 0.0, net, 5.0, 6.0]
}

#[test]
fn frozen_and_skipped_sets() {
    let mut rows: Vec<WinRow> = Vec::new();
    // w 0..4: coin 7, five burst windows; the money sums are v0 2, v1 0, v2 -1, v3 2.5 -> variant 3
    for (k, m) in [
        [1.0, 0.0, -1.0, 2.0],
        [2.0, -1.0, 0.0, -1.0],
        [-3.0, 0.0, 0.0, 1.0],
        [1.0, 1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, 0.5],
    ]
    .into_iter()
    .enumerate()
    {
        rows.push(hist(7, k, 1.0e8 * (k as f64 + 1.0), m));
    }
    // w 5: coin 7, decided (variant 3), its base fills of the four variants; w 6: only two earlier windows known: not decided
    let mut a5 = armed(7, 0, 1.0e9, 0, true);
    a5.fills = vec![
        fill(0.0, 1.0),
        fill(3.0, 2.0),
        fill(3.0, 3.0),
        fill(1.0, 4.0),
    ];
    rows.push(a5);
    rows.push(armed(7, 1, 2.05e8, 0, true));
    // w 7..9: coin 2, three burst windows with variant 1 ahead; w 10, 11: two armed windows listed out of the order of D
    for k in 0..3 {
        rows.push(hist(2, k, 1.0e8 * (k as f64 + 1.0), [0.0, 5.0, 0.0, 0.0]));
    }
    let mut a10 = armed(2, 0, 9.0e8, 0, true);
    a10.fills = vec![fill(1.0, 7.0), fill(2.0, 8.0)];
    let mut a11 = armed(2, 1, 8.0e8, 0, true);
    a11.fills = vec![fill(1.0, 9.0)];
    rows.push(a10);
    rows.push(a11);
    // w 12..14: coin 4, three negative burst windows; w 15: a burst window that did not run (status 1) is not in the pool
    for k in 0..3 {
        rows.push(hist(
            4,
            k,
            1.0e8 * (k as f64 + 1.0),
            [-1.0, -2.0, -3.0, -4.0],
        ));
    }
    let mut h15 = hist(4, 3, 4.0e8, [9.0, 9.0, 9.0, 9.0]);
    h15.status = 1;
    rows.push(h15);
    // w 16: stands aside; w 17: not armed by the main selector; w 18: the tape was missing
    rows.push(armed(4, 0, 9.0e8, 0, true));
    rows.push(armed(4, 1, 9.0e8, 0, false));
    rows.push(armed(4, 2, 9.0e8, 1, true));
    let st = sets(&rows);
    assert_eq!(st.n_armed, 5);
    assert_eq!(st.n_decided, 4);
    assert_eq!(st.n_run, 3);
    assert_eq!(st.variants, [0, 2, 0, 1]);
    // frozen: sorted by (coin, D): coin 2 D 8e8 (w 11), coin 2 D 9e8 (w 10), coin 7 D 1e9 (w 5)
    assert_eq!(
        st.frozen,
        vec![
            [11.0, 2.0, 8.0e8, 8.01e8, 1.0, 7.0],
            [10.0, 2.0, 9.0e8, 9.01e8, 1.0, 7.0],
            [5.0, 7.0, 1.0e9, 1.001e9, 3.0, 7.0],
        ]
    );
    // skipped in the order of w: w 6 not decided (why 1), w 16 stood aside (why 0)
    assert_eq!(
        st.skipped,
        vec![
            [6.0, 7.0, 2.05e8, 2.06e8, 0.0, 7.0, 1.0],
            [16.0, 4.0, 9.0e8, 9.01e8, 0.0, 7.0, 0.0],
        ]
    );
    // the base fills of the frozen variant only, in the order of w
    let bf: Vec<(f64, f64, f64, f64)> = st.bf.iter().map(|r| (r[0], r[1], r[2], r[10])).collect();
    assert_eq!(
        bf,
        vec![
            (5.0, 7.0, 3.0, 2.0),
            (5.0, 7.0, 3.0, 3.0),
            (10.0, 2.0, 1.0, 7.0),
            (11.0, 2.0, 1.0, 9.0),
        ]
    );
}

#[test]
fn flat_inputs_are_read() {
    let d = tmp("io");
    fs::write(d.join("syms.txt"), "AAA\nBBB\n").unwrap();
    fs::write(
        d.join("attrs.tsv"),
        "coin\tt_first\tt_last\tdepth_sig\tcls\n0\t1000\t2000\t1.5\t1\n1\t3000\t4000\tnan\t0\n",
    )
    .unwrap();
    fs::write(
        d.join("events.tsv"),
        "sym\ttk\ttx\thalf\tside\nAAA\t10\t5\t3.5\t1\nBBB\t7\t1\tnan\t-1\nAAA\t20\t15\tnan\t1\n",
    )
    .unwrap();
    // two coins x three hours, little endian i16: hour 0 = [1, 2], hour 1 = [3, 4], hour 2 = [5, -6]
    let bytes: Vec<u8> = [1i16, 2, 3, 4, 5, -6]
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .collect();
    fs::write(d.join("rank.i16"), bytes).unwrap();
    let inp = read_inputs(&d, None).unwrap();
    assert_eq!(inp.syms, vec!["AAA", "BBB"]);
    assert_eq!(inp.attrs.rows.len(), 2);
    let r1 = &inp.attrs.rows[1];
    assert_eq!(r1[inp.attrs.cols.coin], 1.0);
    assert_eq!(r1[inp.attrs.cols.t_last], 4000.0);
    assert!(r1[inp.attrs.cols.depth_sig].is_nan());
    let a = inp.events.get("AAA").unwrap();
    assert_eq!((a.tk.clone(), a.tx.clone()), (vec![10, 20], vec![5, 15]));
    assert!(a.half[0] == 3.5 && a.half[1].is_nan());
    assert_eq!(inp.events.get("BBB").unwrap().side, vec![-1]);
    // the rank table: the symbols fall back to syms.txt when rank-syms.txt is absent
    assert_eq!(inp.rank.nh, 3);
    assert_eq!(inp.rank.column("BBB"), vec![2, 4, -6]);
    assert_eq!(inp.rank.column("AAA"), vec![1, 3, 5]);
    assert_eq!(inp.rank.column("ZZZ"), vec![0, 0, 0]);
    // wrong inputs are refused
    // a row with fewer fields than the header, a header without a column the builder reads, a field that is no number
    let head = "coin\tt_first\tt_last\tdepth_sig\tcls\n";
    fs::write(d.join("bad.tsv"), format!("{head}0\t1\t2\t3\n")).unwrap();
    assert!(read_attrs(&d.join("bad.tsv")).is_err());
    fs::write(d.join("bad2.tsv"), "coin\tt_first\n0\t1\n").unwrap();
    assert!(read_attrs(&d.join("bad2.tsv")).is_err());
    fs::write(d.join("bad4.tsv"), format!("{head}0\t1\t2\tx\t3\n")).unwrap();
    assert!(read_attrs(&d.join("bad4.tsv")).is_err());
    fs::write(d.join("bad3.tsv"), "sym\ttk\n").unwrap();
    assert!(read_events(&d.join("bad3.tsv")).is_err());
    let r = tmp("io-rank");
    fs::write(r.join("rank-syms.txt"), "AAA\nBBB\n").unwrap();
    fs::write(r.join("rank.i16"), [0u8; 6]).unwrap();
    assert!(read_rank(&r).is_err());
    let _ = fs::remove_dir_all(&d);
    let _ = fs::remove_dir_all(&r);
}

#[test]
fn a_missing_tape_is_not_ok() {
    let mut tape = WinTape::new("/nonexistent-tk1125-tick-store", "AAA", DAY0, DAY0 + 2);
    let s = tape.slice(t0(), t0() + 3_600_000, t0());
    assert!(!s.ok && s.t.is_empty() && s.pe8.is_empty());
    // a day outside [day0, day1] is missing as well
    let mut out = WinTape::new("/nonexistent-tk1125-tick-store", "AAA", DAY0, DAY0 + 2);
    let s = out.slice(
        t0() + 10 * DAY_MS,
        t0() + 10 * DAY_MS + 1000,
        t0() + 10 * DAY_MS,
    );
    assert!(!s.ok && s.t.is_empty());
}

fn job_rows(wicks: &[i64]) -> Vec<(u8, usize, i64, i64, i32, usize)> {
    job_rows_span(wicks, Span::new(DAY0 + 3))
}

fn job_rows_span(wicks: &[i64], span: Span) -> Vec<(u8, usize, i64, i64, i32, usize)> {
    job_winrows(wicks, span, &rk(0))
        .iter()
        .map(|r| {
            (
                r.fam,
                r.id,
                i64_from_f64(r.d) - t0(),
                i64_from_f64(r.wend) - t0(),
                r.status,
                r.nk,
            )
        })
        .collect()
}

/// An hour-rank row of the 96 hours of `Span::new(DAY0 + 3)`: every hour at rank `r` (0 = outside every list).
fn rk(r: i16) -> Vec<i16> {
    vec![r; 96]
}

/// The rows of `coin_job` of the coin without a tape (bursts `CJ_BURSTS`), with the hour-rank row `rank` (96 hours for `Span::new(DAY0 + 3)`).
fn job_winrows(wicks: &[i64], span: Span, rank: &[i16]) -> Vec<WinRow> {
    let t0 = t0();
    let b = Bursts {
        t_first: CJ_BURSTS.iter().map(|x| (t0 + x.0) as f64).collect(),
        t_last: CJ_BURSTS.iter().map(|x| (t0 + x.1) as f64).collect(),
        depth: CJ_BURSTS.iter().map(|x| x.2).collect(),
        cls: CJ_BURSTS.iter().map(|x| x.3).collect(),
    };
    let tk: Vec<i64> = wicks.iter().map(|&x| t0 + x).collect();
    let ev = CoinEv {
        tx: tk.iter().map(|&x| x - 25_000).collect(),
        half: vec![f64::NAN; tk.len()],
        side: vec![1; tk.len()],
        tk,
    };
    let job = Job {
        coin: 3,
        sym: "SYM",
        bursts: &b,
        ev: &ev,
        rank_c: rank,
    };
    coin_job(
        &job,
        span,
        Path::new("/nonexistent-tk1125-tick-store"),
        true,
    )
}

#[test]
fn a_coin_without_a_tape_gets_the_statuses_of_levers_coin_job() {
    // case A: the burst windows without a ladder (-1), the nested one inside the earlier window (0, no tape needed), the others tape missing (1); the armed windows
    // of one wick, the last piece of one minute with no selector armed (-2)
    assert_eq!(job_rows(CJ_A_TK), CJ_A_OUT.to_vec(), "case A");
    // case B: the armed windows with fewer than MINKNOWN known bursts are not rows at all (their ids are skipped), the order is by D with the burst windows first on a tie
    let b = job_rows(CJ_B_TK);
    assert_eq!(b, CJ_B_OUT.to_vec(), "case B");
    assert_eq!(b.iter().filter(|r| r.0 == 1).map(|r| r.1).min(), Some(5));
    assert!(b.iter().all(|r| r.0 == 0 || r.5 >= 5));
}

#[test]
fn a_run_past_13_11_needs_six_bursts_known_at_d() {
    // the default follows the last day: the stored A / B run (to 13.11.2026) keeps the Python rule of 5 known bursts, a longer run is strict (6: the coin list keeps a coin with 6 bursts over the WHOLE run,
    // so a window with exactly 5 known at D exists only because a later burst made the coin count)
    assert_eq!(Span::new(DAY1).min_known, 5);
    assert_eq!(Span::new(DAY1 + 1).min_known, 6);
    assert_eq!(Span::new_with(DAY1, true).min_known, 6);
    assert_eq!(Span::new_with(DAY1 + 30, false).min_known, 5);
    // one wick at 52.8e6 ms arms 2-hour pieces from 52.8e6; the piece at 81.6e6 has exactly 5 bursts known (the sixth, last event 82.8e6, is known from 84e6), the pieces after it 6
    let wick = [52_800_000i64];
    let loose = job_rows_span(&wick, Span::new_with(DAY0 + 3, false));
    let strict = job_rows_span(&wick, Span::new_with(DAY0 + 3, true));
    assert_eq!(
        job_rows(&wick),
        loose,
        "the stored rule is the default of a short run"
    );
    let armed_nk = |v: &[(u8, usize, i64, i64, i32, usize)]| -> Vec<usize> {
        v.iter().filter(|r| r.0 == 1).map(|r| r.5).collect()
    };
    assert!(armed_nk(&loose).contains(&5), "{:?}", armed_nk(&loose));
    assert!(
        armed_nk(&strict).iter().all(|&n| n >= 6),
        "{:?}",
        armed_nk(&strict)
    );
    assert!(armed_nk(&strict).len() < armed_nk(&loose).len());
    // the rule is a filter of the armed rows: the burst windows and the armed windows with 6 known are the same rows
    let kept: Vec<_> = loose
        .iter()
        .filter(|r| r.0 == 0 || r.5 >= 6)
        .cloned()
        .collect();
    assert_eq!(strict, kept);
}

#[test]
fn the_driver_writes_the_files_of_a_coin_without_a_tape() {
    let d = tmp("run");
    let inp = d.join("in");
    fs::create_dir_all(&inp).unwrap();
    fs::write(inp.join("syms.txt"), "SYM\n").unwrap();
    let mut attrs = String::from("coin\tt_first\tt_last\tdepth_sig\tcls\n");
    for x in CJ_BURSTS {
        attrs.push_str(&format!(
            "0\t{}\t{}\t{}\t{}\n",
            t0() + x.0,
            t0() + x.1,
            x.2,
            x.3
        ));
    }
    fs::write(inp.join("attrs.tsv"), attrs).unwrap();
    let wick = t0() + CJ_A_TK[0];
    fs::write(
        inp.join("events.tsv"),
        format!(
            "sym\ttk\ttx\thalf\tside\nSYM\t{wick}\t{}\tnan\t1\n",
            wick - 25_000
        ),
    )
    .unwrap();
    fs::write(inp.join("rank-syms.txt"), "SYM\n").unwrap();
    fs::write(inp.join("rank.i16"), vec![0u8; 96 * 2]).unwrap();
    let opts = |span: Span, out: &str| Opts {
        inputs: inp.clone(),
        rank_dir: None,
        root: PathBuf::from("/nonexistent-tk1125-tick-store"),
        span,
        nsh: 8,
        threads: 2,
        want_fills: true,
        coin_min_bursts: Opts::COIN_MIN_BURSTS,
        all_armed: false,
        only: Vec::new(),
        out: d.join(out),
    };
    let s = run(&opts(Span::new(DAY0 + 3), "out")).unwrap();
    assert_eq!(s.sets.n_armed, 0);
    let w = fs::read_to_string(d.join("out/windows.tsv")).unwrap();
    assert_eq!(w.lines().count(), 1 + CJ_A_OUT.len());
    let status: Vec<&str> = w
        .lines()
        .skip(1)
        .map(|l| l.split('\t').nth(6).unwrap())
        .collect();
    let want: Vec<String> = CJ_A_OUT.iter().map(|r| r.4.to_string()).collect();
    assert_eq!(status, want.iter().map(String::as_str).collect::<Vec<_>>());
    for f in ["frozen.tsv", "skipped.tsv", "bf.tsv"] {
        assert_eq!(
            fs::read_to_string(d.join("out").join(f))
                .unwrap()
                .lines()
                .count(),
            1,
            "{f}"
        );
    }
    assert!(fs::read_to_string(d.join("out/summary.txt"))
        .unwrap()
        .starts_with("coins 1, window rows 20"));
    // a rank table of another length than the span is refused
    assert!(run(&opts(Span::new(DAY0), "out2")).is_err());
    let _ = fs::remove_dir_all(&d);
}

/// One day of the minute store: a close that rises by 0.01 a minute, a quote volume of 5e4 a minute.
pub(super) fn m42_day(k: i64) -> [i64; 5 * DM] {
    let mut day = [0i64; 5 * DM];
    for i in 0..DM {
        let c = 10_000_000_000i64 + (k * 1440 + i64::try_from(i).unwrap()) * 1_000_000;
        day[i] = c - 500_000;
        day[DM + i] = c + 700_000;
        day[2 * DM + i] = c - 900_000;
        day[3 * DM + i] = c;
        day[4 * DM + i] = 5_000_000_000;
    }
    day
}

/// A minute store of one coin with the days `DAY0 - 1 ..= DAY0 - 1 + ndays - 1`.
pub(super) fn write_m42(dir: &Path, sym: &str, ndays: i64) {
    let chunks: Vec<(i32, Vec<u8>)> = (0..ndays)
        .map(|k| {
            (
                i32::try_from(DAY0 - 1 + k).unwrap(),
                encode_day(&m42_day(k), 3).unwrap(),
            )
        })
        .collect();
    fs::write(dir.join(format!("{sym}.m42")), store_bytes(&chunks, &[])).unwrap();
}

#[test]
fn the_watch_table_follows_the_last_day() {
    assert_eq!(hours(DAY1), NH);
    assert_eq!(hours(DAY1 + 30), 8_808);
    let d = tmp("watch");
    let (m42, root, out) = (d.join("m42"), d.join("ticks"), d.join("out"));
    for p in [&m42, &root, &out] {
        fs::create_dir_all(p).unwrap();
    }
    // a store of 8 days (DAY0 - 1 ..= DAY0 + 6); the window ends on DAY0 + 4: the days after it are not read
    write_m42(&m42, "AAAUSDT", 8);
    for c in ["BBBUSDT", "AAAUSDT", "NONEUSDT"] {
        fs::create_dir_all(root.join(c)).unwrap();
    }
    fs::write(root.join("not-a-coin.txt"), "x").unwrap();
    let syms = store_coins(&root, &[]).unwrap();
    assert_eq!(syms, vec!["AAAUSDT", "BBBUSDT", "NONEUSDT"]);
    assert_eq!(
        store_coins(&root, &["BBBUSDT".to_string()]).unwrap(),
        vec!["BBBUSDT"]
    );
    let day1 = DAY0 + 4;
    let mut m = Minutes::with_len(6 * DM);
    assert!(read_minutes_into_span(&m42.join("AAAUSDT.m42"), &mut m, day1).unwrap());
    // the look-back day is minute 0, the last day of the window ends at minute 6 x DM; nothing past it
    assert_eq!(m.c[5], m42_day(0)[3 * DM + 5] as f64 / 1e8);
    assert_eq!(m.c[6 * DM - 1], m42_day(5)[3 * DM + DM - 1] as f64 / 1e8);
    let series = series_span(&m42, &syms, 2, day1).unwrap();
    // BBBUSDT and NONEUSDT have no minute file: dropped
    assert_eq!(series.len(), 1);
    assert_eq!(series[0].sym, "AAAUSDT");
    assert_eq!(series[0].natr.len(), hours(day1));
    assert!(series[0].natr.iter().all(|x| x.is_finite()));
    assert!(series[0].q24.iter().all(|&q| (q - 7.2e7).abs() < 1.0));
    let (nc, nh) = write_rank(&out, &series).unwrap();
    assert_eq!((nc, nh), (1, hours(day1)));
    let r = read_rank(&out).unwrap();
    assert_eq!(r.nh, hours(day1));
    assert_eq!(r.column("AAAUSDT"), vec![1i16; hours(day1)]);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn the_rank_files_are_hours_by_coins() {
    let s = |sym: &str, natr: [f32; 3], q: [f64; 3]| HourSeries {
        sym: sym.to_string(),
        natr: natr.to_vec(),
        q24: q.to_vec(),
    };
    // hour 0: BBB 2.0 > AAA 1.0; hour 1: BBB has less than 1 M$ of quote volume; hour 2: AAA has no NATR
    let series = vec![
        s("AAA", [1.0, 3.0, f32::NAN], [2e6, 2e6, 2e6]),
        s("BBB", [2.0, 1.0, 5.0], [2e6, 5e5, 2e6]),
    ];
    assert_eq!(rank_table(&series), vec![2, 1, 1, 0, 0, 1]);
    let d = tmp("rankfiles");
    assert_eq!(write_rank(&d, &series).unwrap(), (2, 3));
    let r = read_rank(&d).unwrap();
    assert_eq!(r.syms, vec!["AAA", "BBB"]);
    assert_eq!(r.column("AAA"), vec![2, 1, 0]);
    assert_eq!(r.column("BBB"), vec![1, 0, 1]);
    let _ = fs::remove_dir_all(&d);
}

// ---- TK-1125 open windows: the switches of D7 (top-20 selector), C1 (coin floor), D4 (known floor) and the columns ----

#[test]
fn the_open_switches_default_to_the_stored_rules() {
    assert_eq!(Opts::COIN_MIN_BURSTS, 6);
    assert!(!Span::new(DAY1).record_sel);
    let s = Span::new_with(DAY0 + 3, true);
    assert_eq!(s.with_min_known(0).min_known, 0);
    assert_eq!(s.with_min_known(0).day1, s.day1);
    assert!(s.with_record_sel(true).record_sel);
    // the index the driver names «top 40» is the selector «top 40, armed 24 h», the main one «top 20, armed 24 h»
    assert_eq!(SELECTORS[9].name, "top 40, armed 24 h");
    assert_eq!(
        SELECTORS[crate::wickfit::levers::MAIN_SEL].name,
        "top 20, armed 24 h"
    );
    assert_eq!(SELECTORS[0].n, 0);
}

#[test]
fn d4_off_keeps_every_armed_window_with_its_known_count() {
    let loose = Span::new_with(DAY0 + 3, false);
    // one wick at 36.0e6 ms (the first burst's start) arms 2-hour pieces from there: known bursts at D 0, 1, 2, 2, 3, 4, 4, then 6
    let wick = [36_000_000i64];
    let stored = job_rows_span(&wick, loose);
    let open = job_rows_span(&wick, loose.with_min_known(0));
    // the stored rows are the open rows with 5 or more known (and the burst windows), in the same order
    let kept: Vec<_> = open
        .iter()
        .filter(|r| r.0 == 0 || r.5 >= 5)
        .cloned()
        .collect();
    assert_eq!(kept, stored);
    // besides them the armed windows with fewer than 5 known, ids 0 ..= 4, each with its own count; under 2 known there is no ladder (-1), a window with 2 - 4 reaches the tape (1)
    let extra: Vec<_> = open.iter().filter(|r| r.0 == 1 && r.5 < 5).collect();
    assert_eq!(
        extra.iter().map(|r| r.1).collect::<Vec<_>>(),
        vec![0, 1, 2, 3, 4, 5, 6]
    );
    assert_eq!(
        extra.iter().map(|r| r.5).collect::<Vec<_>>(),
        vec![0, 1, 2, 2, 3, 4, 4]
    );
    assert!(extra
        .iter()
        .all(|r| if r.5 < 2 { r.4 == -1 } else { r.4 == 1 }));
    // the count is the number of bursts known at D: it never falls from one armed piece to the next
    assert!(extra.windows(2).all(|p| p[0].5 <= p[1].5));
}

#[test]
fn the_selector_mask_marks_the_selectors_that_arm_a_second() {
    // D4 off, so that the first armed pieces (ids 0 ..= 4, fewer than 5 known bursts) are rows
    let span = Span::new_with(DAY0 + 3, false).with_min_known(0);
    // a coin outside every top list: only the «no list» selector and none of the top-N ones arm a second inside 24 h of the wick
    let flat = job_winrows(CJ_B_TK, span, &rk(0));
    let first = flat.iter().find(|r| r.fam == 1 && r.id == 5).unwrap();
    assert_eq!(first.selmask & 1, 1, "no list arms");
    assert_eq!(first.selmask & (1 << 1), 0, "top 20 does not");
    assert_eq!(first.selmask & (1 << 9), 0, "top 40 does not");
    assert!(!first.armed_main, "armed_main is bit 1");
    // the same coin at rank 5 in every hour: the top-N selectors arm too, the stored D7 flag (`armed_main`) follows the main selector
    let top = job_winrows(CJ_B_TK, span, &rk(5));
    let first = top.iter().find(|r| r.fam == 1 && r.id == 5).unwrap();
    for bit in [0, 1, 8, 9] {
        assert_eq!(first.selmask & (1 << bit), 1 << bit, "selector {bit}");
    }
    // rank 15: inside the top 20 and the top 40, outside the top 10
    let mid = job_winrows(CJ_B_TK, span, &rk(15));
    let first = mid.iter().find(|r| r.fam == 1 && r.id == 5).unwrap();
    assert_eq!(first.selmask & (1 << 8), 0, "top 10 does not");
    assert_eq!(first.selmask & (1 << 1), 1 << 1);
    assert_eq!(first.selmask & (1 << 9), 1 << 9);
    // the wicks before D: both wicks of the case lie before the window of id 5 (86.4e6 ms), none strictly before the piece the first wick opens
    assert_eq!(first.nw, 2);
    let w0 = flat.iter().find(|r| r.fam == 1 && r.id == 0).unwrap();
    assert_eq!(w0.nw, 0);
}

#[test]
fn recording_the_mask_changes_no_row_and_reaches_the_windows_without_a_ladder() {
    let loose = Span::new_with(DAY0 + 3, false);
    let wick = [36_000_000i64];
    for span in [loose, loose.with_min_known(0)] {
        let off = job_winrows(&wick, span, &rk(5));
        let on = job_winrows(&wick, span.with_record_sel(true), &rk(5));
        let key = |v: &[WinRow]| -> Vec<(u8, usize, i64, i64, i32, usize, bool)> {
            v.iter()
                .map(|r| {
                    (
                        r.fam,
                        r.id,
                        i64_from_f64(r.d),
                        i64_from_f64(r.wend),
                        r.status,
                        r.nk,
                        r.armed_main,
                    )
                })
                .collect()
        };
        assert_eq!(key(&off), key(&on));
        // a window with a ladder carries its mask either way
        for (a, b) in off.iter().zip(&on) {
            if a.status != -1 {
                assert_eq!(a.selmask, b.selmask);
            }
        }
    }
    // with D4 off the armed windows under 2 known (no ladder, status -1) have a mask only when it is asked for
    let open = loose.with_min_known(0);
    let off = job_winrows(&wick, open, &rk(5));
    let on = job_winrows(&wick, open.with_record_sel(true), &rk(5));
    let no_ladder = |v: &[WinRow]| -> Vec<u16> {
        v.iter()
            .filter(|r| r.fam == 1 && r.status == -1)
            .map(|r| r.selmask)
            .collect()
    };
    assert!(!no_ladder(&off).is_empty());
    assert!(no_ladder(&off).iter().all(|&m| m == 0));
    assert!(
        no_ladder(&on).iter().all(|&m| m & 3 == 3),
        "{:?}",
        no_ladder(&on)
    );
}

#[test]
fn d7_off_keeps_the_windows_the_main_selector_does_not_arm() {
    let mut rows: Vec<WinRow> = Vec::new();
    for (k, m) in [
        [1.0, 0.0, -1.0, 2.0],
        [2.0, -1.0, 0.0, -1.0],
        [-3.0, 0.0, 0.0, 1.0],
        [1.0, 1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, 0.5],
    ]
    .into_iter()
    .enumerate()
    {
        rows.push(hist(7, k, 1.0e8 * (k as f64 + 1.0), m));
    }
    let mut a = armed(7, 0, 1.0e9, 0, true);
    a.fills = vec![fill(3.0, 2.0)];
    rows.push(a);
    // a window with tape the main selector does not arm: out of the stored sets, in the open ones, with the same decision
    rows.push(armed(7, 1, 2.0e9, 0, false));
    // a window without tape stays out in both
    rows.push(armed(7, 2, 3.0e9, 1, false));
    let st = sets(&rows);
    let open = sets_with(&rows, true);
    assert_eq!((st.n_armed, st.frozen.len(), st.skipped.len()), (1, 1, 0));
    assert_eq!(
        (open.n_armed, open.frozen.len(), open.skipped.len()),
        (2, 2, 0)
    );
    assert_eq!(open.frozen.first(), st.frozen.first());
    assert_eq!(open.frozen.get(1).map(|r| (r[2], r[4])), Some((2.0e9, 3.0)));
    assert_eq!(sets_with(&rows, false).frozen, st.frozen);
    // the base fills are the stored ones (the extra window ran no kernel)
    assert_eq!(open.bf, st.bf);
}

/// `syms.txt attrs.tsv events.tsv rank-*` of one coin with the bursts `CJ_BURSTS` and the wicks `wicks` (ms after T0), for the driver; returns (dir, inputs).
fn driver_in(tag: &str, wicks: &[i64]) -> (PathBuf, PathBuf) {
    let d = tmp(tag);
    let inp = d.join("in");
    fs::create_dir_all(&inp).unwrap();
    fs::write(inp.join("syms.txt"), "SYM\n").unwrap();
    let mut attrs = String::from("coin\tt_first\tt_last\tdepth_sig\tcls\n");
    for x in CJ_BURSTS {
        attrs.push_str(&format!(
            "0\t{}\t{}\t{}\t{}\n",
            t0() + x.0,
            t0() + x.1,
            x.2,
            x.3
        ));
    }
    fs::write(inp.join("attrs.tsv"), attrs).unwrap();
    let mut ev = String::from("sym\ttk\ttx\thalf\tside\n");
    for w in wicks {
        let w = t0() + w;
        ev.push_str(&format!("SYM\t{w}\t{}\tnan\t1\n", w - 25_000));
    }
    fs::write(inp.join("events.tsv"), ev).unwrap();
    fs::write(inp.join("rank-syms.txt"), "SYM\n").unwrap();
    fs::write(inp.join("rank.i16"), vec![0u8; 96 * 2]).unwrap();
    (d, inp)
}

fn drv_opts(d: &Path, inp: &Path, span: Span, out: &str) -> Opts {
    Opts {
        inputs: inp.to_path_buf(),
        rank_dir: None,
        root: PathBuf::from("/nonexistent-tk1125-tick-store"),
        span,
        nsh: 8,
        threads: 2,
        want_fills: false,
        coin_min_bursts: Opts::COIN_MIN_BURSTS,
        all_armed: false,
        only: Vec::new(),
        out: d.join(out),
    }
}

#[test]
fn the_driver_writes_the_open_columns_and_the_stored_ones_stay() {
    let (d, inp) = driver_in("open-cols", CJ_B_TK);
    let stored = Span::new_with(DAY0 + 3, false);
    run(&drv_opts(&d, &inp, stored, "plain")).unwrap();
    run(&drv_opts(&d, &inp, stored.with_record_sel(true), "cols")).unwrap();
    let rd = |o: &str, f: &str| fs::read_to_string(d.join(o).join(f)).unwrap();
    // windows.tsv: the first ten columns are the stored table byte for byte, seven columns follow
    let cut = |t: &str, n: usize| -> String {
        t.lines()
            .map(|l| l.split('\t').take(n).collect::<Vec<_>>().join("\t"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let (p, c) = (rd("plain", "windows.tsv"), rd("cols", "windows.tsv"));
    assert_eq!(cut(&c, 10), p.trim_end());
    let head: Vec<&str> = c.lines().next().unwrap().split('\t').collect();
    assert_eq!(
        &head[10..],
        [
            "nw",
            "nb_run",
            "nw_run",
            "selmask",
            "sel_nolist",
            "sel_top20",
            "sel_top40"
        ]
    );
    for l in c.lines().skip(1) {
        let v: Vec<&str> = l.split('\t').collect();
        assert_eq!(v[11], "7", "bursts of the coin over the run");
        assert_eq!(v[12], "2", "wicks of the coin over the run");
        let m: u16 = v[13].parse().unwrap();
        assert_eq!(v[14], (m & 1).to_string());
        assert_eq!(v[15], ((m >> 1) & 1).to_string());
        assert_eq!(v[16], ((m >> 9) & 1).to_string());
    }
    // frozen / skipped: the stored columns, then selmask
    for f in ["frozen.tsv", "skipped.tsv"] {
        let (a, b) = (rd("plain", f), rd("cols", f));
        let h = b.lines().next().unwrap();
        assert!(h.ends_with("\tselmask"), "{f}: {h}");
        assert_eq!(a.lines().next().unwrap(), h.trim_end_matches("\tselmask"));
    }
    assert!(!rd("plain", "summary.txt").contains("open columns"));
    assert!(rd("cols", "summary.txt").contains("open columns"));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn c1_and_d4_off_in_the_driver_add_coins_and_windows_and_remove_none() {
    let (d, inp) = driver_in("open-c1", CJ_B_TK);
    let stored = Span::new_with(DAY0 + 3, false);
    // C1: the coin has 7 bursts over the run; a floor of 8 removes it, of 7 keeps it
    let mut o = drv_opts(&d, &inp, stored, "c1-8");
    o.coin_min_bursts = 8;
    let s8 = run(&o).unwrap();
    assert!(s8.text.starts_with("coins 0, window rows 0"), "{}", s8.text);
    let mut o = drv_opts(&d, &inp, stored, "c1-7");
    o.coin_min_bursts = 7;
    assert!(run(&o).unwrap().text.starts_with("coins 1,"));
    // a floor of 1 and 0 are the same: every coin with a burst
    for (k, floor) in [(0usize, 1usize), (1, 0)] {
        let mut o = drv_opts(&d, &inp, stored, &format!("c1-{k}"));
        o.coin_min_bursts = floor;
        assert!(run(&o).unwrap().text.starts_with("coins 1,"));
    }
    // D4 off: the rows of the stored build are all in, in the same order, with the armed windows of fewer than 5 known besides
    let rows = |o: &str| -> Vec<String> {
        fs::read_to_string(d.join(o).join("windows.tsv"))
            .unwrap()
            .lines()
            .skip(1)
            .map(|l| l.split('\t').skip(2).take(6).collect::<Vec<_>>().join("\t"))
            .collect()
    };
    run(&drv_opts(&d, &inp, stored, "plain")).unwrap();
    run(&drv_opts(&d, &inp, stored.with_min_known(0), "d4")).unwrap();
    let (p, q) = (rows("plain"), rows("d4"));
    assert!(q.len() > p.len());
    let mut it = q.iter();
    for r in &p {
        assert!(
            it.any(|x| x == r),
            "stored row {r} is not in the open table"
        );
    }
    let _ = fs::remove_dir_all(&d);
}
