//! Tests of the `onepos` walker (`position.rs`): one position, the average price, one exit; the equality with `ctrl-live` lot by lot; an opposite fill reduces; no growth of the buffers per event; the parse of the cell mark.

use super::io::read_cells;
use super::kernel::*;
use super::mtm::mtm_add_sized;
use super::position::*;

fn win<'a>(t: &'a [i64], p: &'a [f64], gcx: &'a [f64]) -> Window<'a> {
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

fn long(ie: usize, ep: f64, tgt: f64) -> Fill {
    Fill {
        sd: 1.0,
        ie,
        ep,
        level: ep,
        tgt,
        sec: 0,
    }
}

/// 400 prints 100 ms apart: 99.5, then 99.3 from print 100, then 100.02 from print 200.
fn two_step_tape() -> (Vec<i64>, Vec<f64>) {
    let t: Vec<i64> = (0..400).map(|i| 1_790_000_000_000 + i * 100).collect();
    let mut p = vec![99.5; 400];
    for v in p.iter_mut().skip(100) {
        *v = 99.3;
    }
    for v in p.iter_mut().skip(200) {
        *v = 100.02;
    }
    (t, p)
}

#[test]
fn two_overlapping_fills_are_one_position_one_exit_at_the_average() {
    let (t, p) = two_step_tape();
    let gcx = vec![100.0; 100];
    let f = [long(50, 99.5, 100.0), long(120, 99.3, 100.0)];
    let mut x = [[0.0; 8]; 2];
    let mut out = PosOut::default();
    position_walk(&win(&t, &p, &gcx), &f, &mut x, &mut out);
    assert_eq!(out.pos.len(), 1, "one position");
    let pr = &out.pos[0];
    assert_eq!(
        (pr.fills(), pr.units_max, pr.n_exit),
        (2, 2, 1),
        "two adds, one exit"
    );
    let coins = 500.0 / 99.5 + 500.0 / 99.3;
    assert!(
        (pr.avg_entry - 1000.0 / coins).abs() < 1e-12,
        "average entry"
    );
    assert_eq!(
        (x[0][0], x[1][0]),
        (200.0, 200.0),
        "both leave at the first print through the centre"
    );
    assert_eq!((x[0][2], x[1][2]), (100.0, 100.0));
    assert!((pr.avg_exit() - 100.0).abs() < 1e-12);
    // the position's money = the sum of the lots' (the matching does not matter)
    let lots: f64 = x.iter().map(|r| r[4] * 500.0 * 1e-4).sum();
    assert!((pr.net() - lots).abs() < 1e-9, "{} vs {}", pr.net(), lots);
    // the exit is one order: the events are two adds and one close
    assert_eq!(out.ev.len(), 3);
    assert_eq!(out.ev.iter().filter(|e| e.dn < 0).count(), 1);
}

#[test]
fn an_opposite_fill_reduces_the_position_by_its_oldest_lot() {
    let t: Vec<i64> = (0..400).map(|i| 1_790_000_000_000 + i * 100).collect();
    let mut p = vec![99.5; 400];
    p[80] = 101.0;
    for v in p.iter_mut().skip(81) {
        *v = 99.0;
    }
    let gcx = vec![105.0; 100];
    let f = [
        long(50, 99.5, 105.0),
        long(60, 99.4, 105.0),
        Fill {
            sd: -1.0,
            ie: 80,
            ep: 101.0,
            level: 101.0,
            tgt: 95.0,
            sec: 0,
        },
    ];
    let mut x = [[0.0; 8]; 3];
    let mut out = PosOut::default();
    position_walk(&win(&t, &p, &gcx), &f, &mut x, &mut out);
    assert_eq!(out.pos.len(), 1);
    assert_eq!(out.pos[0].n_reduce, 1);
    // the opposite fill is a fill of the position: its block holds all three lots
    assert_eq!(out.pos[0].fills(), 3);
    assert_eq!(out.adds, vec![0, 1, 2]);
    assert_eq!(
        (x[0][3], x[0][2], x[0][0]),
        (21.0, 101.0, 80.0),
        "the oldest long leaves at the short's price"
    );
    assert_eq!(
        (x[2][3], x[2][4]),
        (21.0, 0.0),
        "the opposite fill is no position of its own"
    );
    assert_eq!(x[1][3], 3.0, "the newer long stays to the end of the tape");
    let want = (101.0 - 99.5) / 99.5 * 1e4 - 2.0 * MK;
    assert!((x[0][4] - want).abs() < 1e-9);
    let lots: f64 = x.iter().map(|r| r[4] * 500.0 * 1e-4).sum();
    assert!(
        (out.pos[0].net() - lots).abs() < 1e-9,
        "position {} vs lots {}",
        out.pos[0].net(),
        lots
    );
}

#[test]
fn two_separate_fills_are_two_positions() {
    let (t, p) = two_step_tape();
    let gcx = vec![100.0; 100];
    let mut p = p;
    // the second fill comes after the exit at print 200
    for v in p.iter_mut().skip(300) {
        *v = 99.0;
    }
    let f = [long(50, 99.5, 100.0), long(310, 99.0, 100.0)];
    let mut x = [[0.0; 8]; 2];
    let mut out = PosOut::default();
    position_walk(&win(&t, &p, &gcx), &f, &mut x, &mut out);
    assert_eq!(out.pos.len(), 2);
    assert_eq!((out.pos[0].fills(), out.pos[1].fills()), (1, 1));
    assert!(
        out.pos[1].end_tape,
        "the second one never reaches the centre: the tape end"
    );
}

/// A pseudo-random tape around 100 with a moving centre, and long / short fills of ONE side that overlap often.
fn random_case(seed: u64, sd: f64) -> (Vec<i64>, Vec<f64>, Vec<f64>, Vec<Fill>) {
    let mut s = seed;
    let mut next = || {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        i64::try_from(s >> 33).unwrap_or(0)
    };
    let n = 6000usize;
    let mut t = Vec::with_capacity(n);
    let mut p = Vec::with_capacity(n);
    let (mut tt, mut pp) = (1_790_000_000_000i64, 10_000i64);
    for _ in 0..n {
        tt += 5 + next() % 40;
        pp += next() % 5 - 2;
        t.push(tt);
        p.push(f64::from(i32::try_from(pp).unwrap_or(0)) / 100.0);
    }
    let secs = usize::try_from((tt - t[0]) / 1000).unwrap_or(0) + 3;
    let gcx: Vec<f64> = (0..secs)
        .map(|i| 100.0 + 0.35 * (f64::from(i32::try_from(i).unwrap_or(0)) / 9.0).sin())
        .collect();
    let mut fills = Vec::new();
    let mut ie = 20usize;
    while ie < n - 20 {
        ie += usize::try_from(3 + next() % 60).unwrap_or(3);
        if ie >= n - 20 {
            break;
        }
        let ep = p[ie];
        let sec = (t[ie] - t[0]) / 1000;
        let c = gcx[usize::try_from(sec).unwrap_or(0)];
        fills.push(Fill {
            sd,
            ie,
            ep,
            level: ep,
            tgt: tick_round(c, sd, 0.01),
            sec,
        });
    }
    (t, p, gcx, fills)
}

#[test]
fn onepos_equals_ctrl_live_lot_by_lot_and_in_the_marks() {
    for (seed, sd) in [(1u64, 1.0), (2, -1.0), (3, 1.0), (4, -1.0), (5, 1.0)] {
        let (t, p, gcx, fills) = random_case(seed, sd);
        let w = win(&t, &p, &gcx);
        let nf = vec![f64::NAN; fills.len()];
        let mut xa = vec![[0.0; 8]; fills.len()];
        stack_walk(&w, &fills, &nf, 0.0, &[0.0; NPAR], None, &mut xa);
        let mut xb = vec![[0.0; 8]; fills.len()];
        let mut out = PosOut::default();
        position_walk(&w, &fills, &mut xb, &mut out);
        let mut pos_fills = 0usize;
        for pr in &out.pos {
            pos_fills += pr.fills();
        }
        assert_eq!(
            pos_fills,
            fills.len(),
            "every fill is the add of a position"
        );
        assert!(
            out.pos.len() < fills.len(),
            "seed {seed}: some fills overlap"
        );
        for (i, (a, b)) in xa.iter().zip(&xb).enumerate() {
            for c in 0..8 {
                assert!(
                    a[c].to_bits() == b[c].to_bits() || (a[c].is_nan() && b[c].is_nan()),
                    "seed {seed} fill {i} column {c}: {} vs {}",
                    a[c],
                    b[c]
                );
            }
        }
        // the position's money = the lots' money to the cent, and the equity curve of the marks is the lots'
        let lots: f64 = xa
            .iter()
            .filter(|r| !r[4].is_nan())
            .map(|r| r[4] * 500.0 * 1e-4)
            .sum();
        let posn: f64 = out.pos.iter().map(PosRec::net).sum();
        assert!(
            (lots - posn).abs() < 1e-7,
            "seed {seed}: lots {lots} vs positions {posn}"
        );
        let ms0 = 1_790_000_000_000.0;
        let ns = 4000usize;
        let (mut ua, mut sa) = (vec![0.0; ns], vec![0.0; ns]);
        let (mut ub, mut sb) = (vec![0.0; ns], vec![0.0; ns]);
        mtm_add_sized(&t, &p, ms0, 0, &fills, &xa, &[], &mut ua, &mut sa);
        pos_mtm_add(&t, &p, ms0, 0, &out, &mut ub, &mut sb);
        let (mut ca, mut cb) = (0.0f64, 0.0f64);
        for i in 0..ns {
            ca += sa[i];
            cb += sb[i];
            assert!(
                ((ca + ua[i]) - (cb + ub[i])).abs() < 1e-7,
                "seed {seed} second {i}: equity {} vs {}",
                ca + ua[i],
                cb + ub[i]
            );
        }
    }
}

#[test]
fn onepos_with_an_own_exit_centre_takes_the_first_target_from_it_as_ctrl_live_does() {
    // `own_gc` false: the stored `tgt` of the fills is NOT used (here a wrong one), both walks round the first target from the exit centre at the decision second
    for (seed, sd) in [(1u64, 1.0), (2, -1.0), (3, 1.0)] {
        let (t, p, gcx, mut fills) = random_case(seed, sd);
        for f in &mut fills {
            f.tgt = 1.0;
        }
        let w = Window {
            own_gc: false,
            ..win(&t, &p, &gcx)
        };
        let nf = vec![f64::NAN; fills.len()];
        let mut xa = vec![[0.0; 8]; fills.len()];
        stack_walk(&w, &fills, &nf, 0.0, &[0.0; NPAR], None, &mut xa);
        let mut xb = vec![[0.0; 8]; fills.len()];
        let mut out = PosOut::default();
        position_walk(&w, &fills, &mut xb, &mut out);
        for (i, (a, b)) in xa.iter().zip(&xb).enumerate() {
            for c in 0..8 {
                assert!(
                    a[c].to_bits() == b[c].to_bits() || (a[c].is_nan() && b[c].is_nan()),
                    "seed {seed} fill {i} column {c}: {} vs {}",
                    a[c],
                    b[c]
                );
            }
        }
    }
}

#[test]
fn the_buffers_are_sized_once_and_do_not_grow_with_the_events() {
    let (t, p, gcx, fills) = random_case(9, 1.0);
    let mut x = vec![[0.0; 8]; fills.len()];
    let mut out = PosOut::default();
    position_walk(&win(&t, &p, &gcx), &fills, &mut x, &mut out);
    let nf = fills.len();
    assert!(out.ev.len() > nf && out.ev.len() <= 3 * nf + 4);
    // `reserve_exact` once: a push inside the reserved room never reallocates, so the capacity is the reserved one
    assert_eq!(out.ev.capacity(), 3 * nf + 4);
    assert_eq!(out.adds.capacity(), nf);
    assert_eq!(out.pos.capacity(), nf);
}

#[test]
fn the_cell_mark_parses_and_only_the_ctrl_live_row_may_carry_it() {
    let dir = std::env::temp_dir();
    let zero = vec!["0"; NPAR_STOPS].join("\t");
    let ok = dir.join(format!("onepos-ok-{}.tsv", std::process::id()));
    std::fs::write(
        &ok,
        format!("ctrl-live\t0.0\t0\t{zero}\nctrl-live-onepos\t0.0\t0\t{zero}\tonepos\n"),
    )
    .unwrap();
    let cells = read_cells(&ok).unwrap();
    assert_eq!(cells.len(), 2);
    assert!(!cells[0].onepos && cells[1].onepos);
    let bad = dir.join(format!("onepos-bad-{}.tsv", std::process::id()));
    let mut par = vec!["0"; NPAR_STOPS];
    par[P_STOPPX] = "1.0";
    std::fs::write(
        &bad,
        format!("x-onepos\t0.0\t0\t{}\tonepos\n", par.join("\t")),
    )
    .unwrap();
    assert!(read_cells(&bad).is_err(), "a stop row is refused in onepos");
    let _ = std::fs::remove_file(ok);
    let _ = std::fs::remove_file(bad);
}

#[test]
fn the_t1_floor_lifts_the_exit_order_to_the_average_entry_plus_fees_and_none_is_the_base_walk() {
    let (t, p) = two_step_tape();
    // the centre sits under the entry: the base order rests at 99.0 and fills at once on the print 99.5
    let gcx = vec![99.0; 100];
    let f = [long(50, 99.5, 100.0)];
    let (mut xb, mut ob) = ([[0.0; 8]; 1], PosOut::default());
    position_walk(&win(&t, &p, &gcx), &f, &mut xb, &mut ob);
    assert!(
        (xb[0][2] - 99.0).abs() < 1e-9,
        "base exit at the centre, under the entry"
    );
    let (mut xn, mut on) = ([[0.0; 8]; 1], PosOut::default());
    position_walk_with(&win(&t, &p, &gcx), &f, &mut xn, &mut on, None);
    assert_eq!(
        xb[0].map(f64::to_bits),
        xn[0].map(f64::to_bits),
        "None is the base walk"
    );
    // the floor: 99.5 + 2.8 bps = 99.5279, rounded up to the tick 99.53; the order waits for the print of 100.02 (print 200)
    let (mut xt, mut ot) = ([[0.0; 8]; 1], PosOut::default());
    position_walk_with(&win(&t, &p, &gcx), &f, &mut xt, &mut ot, Some(0.0));
    assert!(
        (xt[0][2] - 99.53).abs() < 1e-9,
        "exit at the floor: {}",
        xt[0][2]
    );
    assert!(
        (xt[0][0] - 200.0).abs() < 1e-9,
        "at the print 200: {}",
        xt[0][0]
    );
    assert_eq!(xt[0][3].to_bits(), 0.0f64.to_bits(), "a centre-class exit");
    assert!(ot.pos[0].gross > 0.0 && ob.pos[0].gross < 0.0);
    // a 10 bps margin lifts it further: 99.5 + 12.8 bps = 99.6274 → 99.63
    let (mut x10, mut o10) = ([[0.0; 8]; 1], PosOut::default());
    position_walk_with(&win(&t, &p, &gcx), &f, &mut x10, &mut o10, Some(10.0));
    assert!((x10[0][2] - 99.63).abs() < 1e-9, "{}", x10[0][2]);
}

#[test]
fn the_t1_cell_mark_parses_with_its_margin() {
    let dir = std::env::temp_dir();
    let zero = vec!["0"; NPAR_STOPS].join("\t");
    let ok = dir.join(format!("onepos-t1-{}.tsv", std::process::id()));
    std::fs::write(
        &ok,
        format!("a-onepos\t0.0\t0\t{zero}\tonepos\nb-t1\t0.0\t0\t{zero}\tonepos-t1m5\n"),
    )
    .unwrap();
    let cells = read_cells(&ok).unwrap();
    assert!(cells[0].t1_floor.is_none() && cells[0].onepos);
    assert!(cells[1].onepos && cells[1].t1_floor == Some(5.0));
    let _ = std::fs::remove_file(ok);
}

#[test]
fn c4_the_t1_floor_is_read_from_the_covered_lots_an_add_moves_it_only_lat_later() {
    // 100.0 for 100 prints, then 100.04; the centre sits at 99.0, far under both entries
    let t: Vec<i64> = (0..300).map(|i| 1_790_000_000_000 + i * 100).collect();
    let p: Vec<f64> = (0..300)
        .map(|i| if i < 100 { 100.0 } else { 100.04 })
        .collect();
    let gcx = vec![99.0; 100];
    // the first lot at print 50, a deeper add at print 100 (its order arrives at print 101, 100 ms later)
    let f = [long(50, 100.0, 101.0), long(100, 98.0, 101.0)];
    let (mut x, mut o) = ([[0.0; 8]; 2], PosOut::default());
    position_walk_with(&win(&t, &p, &gcx), &f, &mut x, &mut o, Some(0.0));
    // at print 100 only the first lot is covered: its floor is 100 + 2.8 bps = 100.03, not the lower floor of the average with the uncovered add (99.02)
    assert!(
        (x[0][0] - 100.0).abs() < 1e-9 && (x[0][2] - 100.03).abs() < 1e-9,
        "{:?}",
        x[0]
    );
    // the add leaves one print later at the centre (99.0 over its own floor 98.03)
    assert!(
        (x[1][0] - 101.0).abs() < 1e-9 && (x[1][2] - 99.0).abs() < 1e-9,
        "{:?}",
        x[1]
    );
}
