//! Tests of `two_set_tables.rs`: hand-made lots with known answers for the pairing, the interpolation, the band (against a slow direct bootstrap), each label, the unmatched counts, the gate and the whole command on synthetic passes.

use super::combos_tables::draws_of;
use super::risk::DayRow;
use super::two_set_tables::{
    block_label, boot, bracket, cell_names, cmd_two_set_tables, gate, how_col, main_line,
    month_days, pair_phase, parse_runs, repeats, words, worst_pos_frac, BlockLabel, Cmp, Diff, Lot,
    Paired, SetCmps, TwoSetArgs, PHASES,
};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("two-set-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn lot(coin: u32, t_in: i64, rung: u32, net: f64) -> Lot {
    Lot {
        coin,
        long: true,
        rung,
        win_d: 100,
        t_in,
        t_out: t_in + 1000,
        p_out: 1.0,
        net_bps: net,
        net_usd: net / 20.0,
        how: 30,
        job: 0,
        pos: 1,
        kind: 8,
        brk_new: f64::NAN,
        entry_fav: f64::NAN,
        mid_s: f64::NAN,
        w: 1.0,
        parts: 1,
    }
}

#[test]
fn lots_pair_by_coin_side_window_rung_and_entry_and_the_rest_is_counted() {
    let arm = [
        lot(1, 10, 0, 7.0),
        lot(1, 20, 0, 4.0),
        lot(2, 10, 0, 1.0), // no partner
        lot(1, 10, 1, 1.0), // another rung: no partner
    ];
    let base = [lot(1, 10, 0, 2.0), lot(1, 20, 0, 5.0), lot(9, 1, 0, 3.0)];
    let mut p = Paired::default();
    pair_phase(
        &arm,
        &[&base],
        0.0,
        2,
        &|t| usize::try_from(t).unwrap() / 20,
        &mut p,
    );
    assert_eq!((p.un_arm, p.un_ref, p.dup), (2, 1, 0));
    let got: Vec<(f64, usize, usize, u32)> = p
        .diffs
        .iter()
        .map(|d| (d.d, d.day, d.phase, d.coin))
        .collect();
    assert_eq!(got, vec![(5.0, 0, 2, 1), (-1.0, 1, 2, 1)]);
}

#[test]
fn another_side_or_window_is_no_partner() {
    let arm = [lot(1, 10, 0, 7.0)];
    let mut short = lot(1, 10, 0, 2.0);
    short.long = false;
    let mut window = lot(1, 10, 0, 2.0);
    window.win_d += 1;
    for other in [short, window] {
        let mut p = Paired::default();
        pair_phase(&arm, &[&[other]], 0.0, 0, &|_| 0, &mut p);
        assert_eq!((p.diffs.len(), p.un_arm, p.un_ref), (0, 1, 1));
    }
}

#[test]
fn a_repeat_is_a_later_lot_of_the_rung_and_is_labelled_by_120_s() {
    // exits are 1 000 ms after the entries
    let a = lot(1, 0, 0, 0.0);
    let b = lot(1, 120_999, 0, 0.0); // 119.999 s after a's exit
    let c = lot(1, 241_999, 0, 0.0); // 120 s after b's
    let mut other = lot(1, 500_000, 0, 0.0);
    other.long = false;
    let v = [c, a, b, other, lot(1, 10, 1, 0.0)];
    let got: Vec<(i64, bool)> = repeats(&v).iter().map(|x| (x.0.t_in, x.1)).collect();
    assert_eq!(got, vec![(120_999, false), (241_999, true)]);
}

#[test]
fn a_key_used_twice_is_left_out_and_counted() {
    let arm = [lot(1, 10, 0, 7.0), lot(1, 10, 0, 8.0), lot(1, 30, 0, 1.0)];
    let base = [lot(1, 10, 0, 2.0), lot(1, 30, 0, 1.0)];
    let mut p = Paired::default();
    pair_phase(&arm, &[&base], 0.0, 0, &|_| 0, &mut p);
    assert_eq!((p.dup, p.diffs.len(), p.un_ref), (2, 1, 1));
}

#[test]
fn the_reference_is_interpolated_lot_by_lot_between_two_cells() {
    let pts = [(8.0, 3u32), (4.0, 1), (6.0, 2)];
    assert_eq!(bracket(&pts, 5.0), Some((1, 2, 0.5)));
    assert_eq!(bracket(&pts, 6.0), Some((1, 2, 1.0)));
    assert_eq!(bracket(&pts, 8.0), Some((2, 3, 1.0)));
    assert_eq!(bracket(&pts, 4.0), Some((1, 2, 0.0)));
    assert_eq!(bracket(&pts, 3.9), None);
    assert_eq!(bracket(&pts, 8.1), None);
    let arm = [lot(1, 10, 0, 10.0), lot(1, 20, 0, 10.0)];
    let lo = [lot(1, 10, 0, 2.0), lot(1, 20, 0, 4.0)];
    let hi = [lot(1, 10, 0, 6.0)];
    let mut p = Paired::default();
    pair_phase(&arm, &[&lo, &hi], 0.25, 0, &|_| 0, &mut p);
    // the second lot has no upper partner
    assert_eq!((p.diffs.len(), p.un_arm, p.un_ref), (1, 1, 1));
    assert!((p.diffs[0].d - (10.0 - (0.75 * 2.0 + 0.25 * 6.0))).abs() < 1e-12);
}

#[test]
fn the_band_equals_a_slow_direct_bootstrap() {
    let diffs: Vec<Diff> = (0..60u32)
        .map(|i| Diff {
            d: f64::from((i * 37) % 23) - 9.0,
            day: usize::try_from(i * 7 % 11).unwrap(),
            phase: 0,
            coin: i % 3,
        })
        .collect();
    let draws = draws_of(11, 5, 200, 7);
    let mut slow: Vec<f64> = draws
        .iter()
        .map(|idx| {
            let mut v = Vec::new();
            for &day in idx {
                v.extend(diffs.iter().filter(|d| d.day == day).map(|d| d.d));
            }
            v.iter().sum::<f64>() / v.len() as f64
        })
        .collect();
    let mean = slow.iter().sum::<f64>() / 200.0;
    let se = (slow.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / 200.0).sqrt();
    slow.sort_by(f64::total_cmp);
    let (s, lo, hi) = boot(&diffs, 11, &draws);
    assert!((s - se).abs() < 1e-9, "{s} {se}");
    assert!((lo - slow[10]).abs() < 1e-9 && (hi - slow[190]).abs() < 1e-9);
}

fn cmp(lo: f64, hi: f64) -> Cmp {
    Cmp {
        name: String::new(),
        arm: 0,
        matched: true,
        refs: String::new(),
        mean: (lo + hi) / 2.0,
        n: 1,
        un_arm: 0,
        un_ref: 0,
        dup: 0,
        se: 1.0,
        lo,
        hi,
        no_best_day: 0.0,
        no_top2_coins: 0.0,
        months: Vec::new(),
        phases: Vec::new(),
    }
}

/// a set: (x1, timer, alone, delayed) above 0 = true
fn set(x1: bool, timer: bool, alone: bool, delayed: Option<bool>) -> SetCmps {
    let c = |above: bool| if above { cmp(1.0, 3.0) } else { cmp(-1.0, 2.0) };
    SetCmps {
        x1: c(x1),
        timer: c(timer),
        alone: c(alone),
        delayed: delayed.map(c),
    }
}

#[test]
fn the_labels_follow_the_protocol() {
    let yes = |alone, d| set(true, true, alone, d);
    let no = || set(false, false, false, Some(false));
    // x1.5 and x2
    let l = block_label(&[yes(false, Some(true)), yes(false, Some(true)), no()]);
    assert_eq!(words(&l), "supports; the wider second set matters");
    // x2 and x2.5 without x1.5, two settings, the delayed P not beaten
    let l = block_label(&[no(), yes(true, Some(false)), yes(true, Some(true))]);
    assert_eq!(
        words(&l),
        "supports; a wider set, not a slightly wider one; two settings matter; holds longer, the second set is not shown"
    );
    // x1.5 and x2.5 are not adjacent
    let l = block_label(&[yes(false, Some(true)), no(), yes(false, Some(true))]);
    assert_eq!(words(&l), "not visible");
    // the timer comparison counts: without it no support
    let l = block_label(&[
        set(true, false, true, None),
        set(true, false, true, None),
        no(),
    ]);
    assert!(!l.supports);
    // a timer that found no match does not count
    let mut a = yes(false, None);
    a.timer.matched = false;
    assert!(!block_label(&[a, yes(false, None), no()]).supports);
    // against: the upper end of Z - x1 below 0 for all three sets
    let neg = || {
        let mut s = no();
        s.x1 = cmp(-3.0, -1.0);
        s
    };
    assert_eq!(words(&block_label(&[neg(), neg(), neg()])), "against");
    assert_eq!(words(&block_label(&[neg(), neg(), no()])), "not visible");
}

#[test]
fn the_result_line_carries_the_second_block() {
    let sup = BlockLabel {
        supports: true,
        wider_shown: Some(true),
        ..BlockLabel::default()
    };
    let none = BlockLabel::default();
    assert_eq!(
        main_line(&sup, &none),
        "this first set only (6 / 52 / 21 on 0.25 s); the wider second set matters | second block (2/39/15 on 0.1 s): not visible"
    );
    assert_eq!(
        main_line(&sup, &sup),
        "supports; the wider second set matters | second block (2/39/15 on 0.1 s): supports; the wider second set matters"
    );
    assert!(main_line(&none, &sup).starts_with(
        "not visible; not visible on the main block; a direction for a new protocol |"
    ));
}

#[test]
fn the_gate_needs_the_same_lots_exit_print_price_and_net() {
    let a = vec![lot(1, 10, 0, 2.0), lot(1, 20, 0, 3.0)];
    assert_eq!(gate(&a, &a), (2, 0));
    let mut b = a.clone();
    b[1].net_bps = 3.000_001;
    assert_eq!(gate(&a, &b), (1, 1));
    let mut b = a.clone();
    b[0].p_out = 1.1;
    assert_eq!(gate(&a, &b), (1, 1));
    let mut b = a.clone();
    b[0].t_out += 1;
    assert_eq!(gate(&a, &b), (1, 1));
    // a lot only on one side
    assert_eq!(gate(&a, &a[..1]), (1, 1));
    assert_eq!(gate(&a[..1], &a), (1, 1));
}

#[test]
fn worst_position_month_days_and_exit_columns() {
    let mut a = [lot(1, 10, 0, 0.0), lot(1, 11, 1, 0.0), lot(2, 10, 0, 0.0)];
    a[0].net_usd = -30.0;
    a[1].net_usd = 10.0;
    a[2].net_usd = -15.0;
    a[2].pos = 2;
    // position 1 of coin 1: -20 $ on 1000 $; position 2 of coin 2: -15 $ on 500 $
    assert!((worst_pos_frac(a.iter()) - 0.03).abs() < 1e-12);
    // a quarter of the lot granted: -15 $ on 125 $
    a[2].w = 0.25;
    assert!((worst_pos_frac(a.iter()) - 0.12).abs() < 1e-12);
    let d = |e: f64, up: f64, dn: f64| DayRow {
        e,
        up,
        dn,
        dd_in: 0.0,
    };
    let days = [d(10.0, 10.0, 0.0), d(-5.0, 0.0, -20.0), d(20.0, 20.0, 0.0)];
    let m = month_days(&days, &[(0, 2), (2, 1)], 1000.0);
    // month 1: peak 1010 at day 0, the trough 990; day 1 made no new high; day 2 made one
    assert!((m[0].0 - 2.0).abs() < 1e-12 && m[0].1 == 1);
    assert_eq!(m[1], (0.0, 0));
    assert_eq!(
        [0u8, 1, 3, 21, 30, 31, 32, 33, 4, 9].map(how_col),
        [0, 0, 1, 2, 3, 4, 5, 6, 7, 8]
    );
}

const FILLS_HEAD: &str = "cell\tphase\tjob\tep\tcoin\tpos\tlot\tsd\trung\tie\twin_d_ms\tt_in_ms\tp_in\tlevel\tcentre\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps\n";

/// The hold of a cell of the synthetic passes, ms: the timers hold 1 .. 6 s (5 s in the second block), Z 3.5 s, the delayed plain P 3 / 4 / 6 s, everything else 2.5 s.
fn hold_of(id: u32) -> i64 {
    match id {
        4010..=4015 => i64::from(id - 4009) * 1000,
        4110..=4114 => i64::from(id - 4109) * 1000,
        4001..=4003 | 4101..=4103 => 3500,
        4041 => 3000,
        4042 => 4000,
        4043 => 6000,
        _ => 2500,
    }
}

/// The net of every lot of a cell, bps: no two cells are equal (but the gate cell and its reference).
fn net_of(id: u32) -> f64 {
    if id == 4060 {
        return net_of(4000);
    }
    let block = if id >= 4100 { 0.0625 } else { 0.0 };
    let k = if id >= 4100 { id - 4100 } else { id - 4000 };
    block
        + match k {
            0 => 0.0,
            1..=3 => 10.0 + f64::from(k) / 8.0,
            4..=6 => 1.0 + f64::from(k) / 8.0,
            10..=15 => -1.0 - f64::from(k - 10) / 8.0,
            20 => 2.0,
            21..=23 => 20.0 + f64::from(k) / 8.0,
            41..=43 => 3.0 + f64::from(k) / 64.0,
            _ => 30.0 + f64::from(k) / 8.0,
        }
}

/// A synthetic pass of one phase: 3 days, every cell has the same 6 entries (coins C0 .. C3), all leaving by rule P, 4 bars after the middle.
fn write_pass(dir: &Path, phase: i64, gate_off: bool) {
    let day0 = chrono::NaiveDate::from_ymd_opt(2026, 10, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc()
        .timestamp_millis();
    let mut f = FILLS_HEAD.to_string();
    let mut s = String::from(
        "cell\tphase\tjob\tep\tlot\tmx_kind\tmx_brk_new\tmx_p_entry_fav\tmx_p_nrun\tmx_t_sig_ms\n",
    );
    let mut cap = String::from("cell\tphase\tjob\tep\tlot\tw\tparts\n");
    let mut risk = String::from("cell\tphase\tret_pct\tdd_pct\thi_days\tdays\tgap_max_h\tmonth_pct\tliq_iso2\tliq_iso3\tliq_iso5\tliq_iso10\tliq_eq0\tliq_cross1\n");
    let mut days = String::from("cell\tphase\tday\te\tup\tdn\tdd_in\n");
    let mut marks = String::from("cell\tphase\tblock\tseconds\n");
    let mut margin = String::from("cell\tphase\tblock\tB2_n\tB3_n\tB5_n\tB10_n\n");
    for (id, _) in cell_names(phase) {
        for i in 0..6i64 {
            let t_in = day0 + (i % 3) * 86_400_000 + i * 1000;
            let t_out = t_in + hold_of(id);
            let mut net = net_of(id);
            if gate_off && id == 4060 && i == 0 {
                net += 1.0;
            }
            writeln!(
                f,
                "{id}\t{phase}\t2026-10\t{i}\tC{}\t{i}\t1\t1\t0\t0\t0\t{t_in}\t1\t1\t1\t{t_out}\t1\t30\t{net}\t{}\t0\t0",
                i % 4,
                net / 20.0
            )
            .unwrap();
            writeln!(
                s,
                "{id}\t{phase}\t2026-10\t{i}\t1\t8\t{}\t{}\t4\t{}",
                if i == 0 { "" } else { "1" },
                i32::from(i == 1),
                t_out - 100
            )
            .unwrap();
            writeln!(
                cap,
                "{id}\t{phase}\t2026-10\t{i}\t1\t{}\t1",
                if i == 2 { 0.5 } else { 1.0 }
            )
            .unwrap();
        }
        writeln!(risk, "{id}\t{phase}\t1\t0.5\t2\t3\t24\t1\t0\t0\t0\t0\t0\t0").unwrap();
        for d in 0..3 {
            writeln!(days, "{id}\t{phase}\t{d}\t1\t1\t0\t0").unwrap();
        }
        writeln!(marks, "{id}\t{phase}\t2026-10\t{}", 3 * 86_400).unwrap();
        writeln!(margin, "{id}\t{phase}\t2026-10\t0\t0\t0\t0").unwrap();
    }
    std::fs::create_dir_all(dir).unwrap();
    for (n, t) in [
        ("fills.tsv", f),
        ("macd-shape.tsv", s),
        ("fills-cap.tsv", cap),
        ("risk.tsv", risk),
        ("risk-days.tsv", days),
        ("marks.tsv", marks),
        ("margin.tsv", margin),
    ] {
        std::fs::write(dir.join(n), t).unwrap();
    }
}

/// Write the four passes; `spoil` = (the text of one field of the first lot of phase 250, its replacement column).
fn passes(tag: &str, gate_off: bool, spoil: Option<(usize, &str)>) -> TwoSetArgs {
    let d = tmp(tag);
    let mut spec = Vec::new();
    for ph in PHASES {
        let p = d.join(format!("p{ph}"));
        write_pass(&p, ph, gate_off);
        if let (250, Some((col, text))) = (ph, spoil) {
            let file = p.join("fills.tsv");
            let mut rows: Vec<String> = std::fs::read_to_string(&file)
                .unwrap()
                .lines()
                .map(str::to_string)
                .collect();
            let mut v: Vec<&str> = rows[1].split('\t').collect();
            v[col] = text;
            rows[1] = v.join("\t");
            std::fs::write(&file, rows.join("\n") + "\n").unwrap();
        }
        spec.push(format!("p{ph}={}", p.display()));
    }
    TwoSetArgs {
        runs: parse_runs(&spec.join(",")).unwrap(),
        out: d.join("out"),
        from: None,
        d0: 10_000.0,
        draws: 200,
        block: 2,
        seed: 1,
    }
}

fn run(tag: &str, gate_off: bool) -> (bool, PathBuf) {
    let a = passes(tag, gate_off, None);
    (cmd_two_set_tables(&a).unwrap(), a.out)
}

#[test]
fn the_command_reads_the_passes_and_prints_the_labels() {
    let (ok, out) = run("ok", false);
    assert!(ok);
    let md = std::fs::read_to_string(out.join("two-set.md")).unwrap();
    assert!(md.contains("Main block (6/52/21, 0.25 s): supports; two settings matter; the wider second set matters"), "{md}");
    assert!(
        md.contains("| main 9/78/32 | 10.12 [10.12 .. 10.12]"),
        "{md}"
    );
    // per month: 6 lots, the first of the repeats 120 s+ after the exit
    assert!(
        md.contains("| 0 | 2026-10 | 6 | 6 | 0 | 2 | 2 | 2 | 2 |"),
        "{md}"
    );
    let cmp = std::fs::read_to_string(out.join("two-set-cmp.tsv")).unwrap();
    let got: Vec<(String, String, String)> = cmp
        .lines()
        .skip(1)
        .map(|l| {
            let v: Vec<&str> = l.split('\t').collect();
            (v[0].to_string(), v[2].to_string(), v[3].to_string())
        })
        .collect();
    let want = expected();
    assert_eq!(got.len(), want.len());
    for w in &want {
        assert!(got.contains(w), "{w:?} not in {cmp}");
    }
    let cells = std::fs::read_to_string(out.join("two-set-cells.tsv")).unwrap();
    let z = cells.lines().find(|l| l.starts_with("4001\t")).unwrap();
    // 24 lots, all rule P, one empty label a phase, every known one a new high; 1 of 6 entries in the favourable colour; the exit 100 ms after the signal, 4 bars of 250 ms after the middle;
    // one lot a phase half filled; two repeats a phase
    assert!(
        z.ends_with("\t24\t16.67\t100.00\t16.67\t24\t1.10\t1.10\t1.10\t4\t1000.00\t0\t8\t8"),
        "{z}"
    );
    let second = cells.lines().find(|l| l.starts_with("4101\t")).unwrap();
    assert!(second.contains("\t24\t0.50\t0.50\t0.50\t"), "{second}");
    assert!(std::fs::read_to_string(out.join("gate.txt"))
        .unwrap()
        .contains("PASS"));
    assert!(out.join("two-set-live.tsv").exists());
}

/// Every comparison of `two-set-cmp.tsv` on the synthetic passes: (name, reference, mean).
fn expected() -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let mut add = |name: String, refs: String, mean: f64| {
        out.push((name, refs, format!("{mean:.2}")));
    };
    let mix = |a: u32, b: u32, w: f64| (1.0 - w) * net_of(a) + w * net_of(b);
    for (block, base, sets, zero_base) in [
        (
            "main",
            4000u32,
            ["9/78/32", "12/104/42", "15/130/53"],
            4020u32,
        ),
        ("second", 4100, ["3/58/22", "4/78/30", "5/98/38"], 4100),
    ] {
        for (j, set) in (1u32..).zip(sets) {
            for (label, arm, first, base_word) in [
                ("Z", base + j, base, "plain P"),
                ("Z0", base + 20 + j, zero_base, "base"),
            ] {
                let n = |what: &str| format!("{block} {label} {set} - {what}");
                let m = net_of(arm);
                add(n(base_word), first.to_string(), m - net_of(first));
                add(
                    n("the set alone"),
                    (base + 3 + j).to_string(),
                    m - net_of(base + 3 + j),
                );
                // the timer at the arm's hold: 3.5 s (Z) is between the 3 s and 4 s timers, 2.5 s between the 2 s and 3 s ones
                let (lo, hi) = if label == "Z" {
                    (base + 12, base + 13)
                } else {
                    (base + 11, base + 12)
                };
                add(
                    n("timer at its hold"),
                    format!("{lo}+{hi} w=0.500"),
                    m - mix(lo, hi, 0.5),
                );
                if block == "main" {
                    let (lo, hi, w) = if label == "Z" {
                        (4041, 4042, 0.5)
                    } else {
                        // 2.5 s is the hold of plain P itself
                        (4000, 4041, 0.0)
                    };
                    add(
                        n("delayed P at its hold"),
                        format!("{lo}+{hi} w={w:.3}"),
                        m - mix(lo, hi, w),
                    );
                }
            }
        }
    }
    for (j, set) in (1u32..).zip(["9/78/32", "12/104/42", "15/130/53"]) {
        add(
            format!("main Z {set} - T"),
            "4050".into(),
            net_of(4000 + j) - net_of(4050),
        );
    }
    add(
        "main T - plain P".into(),
        "4000".into(),
        net_of(4050) - net_of(4000),
    );
    add(
        "main T - timer at its hold".into(),
        "4011+4012 w=0.500".into(),
        net_of(4050) - mix(4011, 4012, 0.5),
    );
    add(
        "2/39/15 then 6/52/21 - main plain P".into(),
        "4000".into(),
        net_of(4052) - net_of(4000),
    );
    out
}

#[test]
fn an_excluded_coin_or_a_money_that_is_not_a_number_stops_the_command() {
    // columns of fills.tsv: 4 = coin, 18 = net_bps
    let a = passes("lyn", false, Some((4, "LYNUSDT")));
    let e = cmd_two_set_tables(&a).unwrap_err().to_string();
    assert!(e.contains("LYNUSDT is excluded"), "{e}");
    let a = passes("nan", false, Some((18, "NaN")));
    let e = cmd_two_set_tables(&a).unwrap_err().to_string();
    assert!(
        e.contains("not a number") && e.contains("coin C0") && e.contains("cell 4000"),
        "{e}"
    );
}

#[test]
fn a_gate_difference_writes_no_labels() {
    let (ok, out) = run("gate", true);
    assert!(!ok);
    assert!(std::fs::read_to_string(out.join("gate.txt"))
        .unwrap()
        .contains("FAIL"));
    assert!(!out.join("two-set.md").exists());
}

#[test]
fn the_runs_must_name_the_four_phases() {
    assert!(parse_runs("p0=a,p250=b,p500=c").is_err());
    assert!(parse_runs("p0=a,p250=b,p500=c,x=d").is_err());
    assert_eq!(
        parse_runs("p750=d,p0=a,p250=b,p500=c").unwrap()[0].1,
        PathBuf::from("a")
    );
}
