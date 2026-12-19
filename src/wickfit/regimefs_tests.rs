//! Tests of the lot-level reading of «flat with spikes» (`regimefs.rs`): the exact z of a subset sum against full enumeration, the bars, the Monte-Carlo p against the exact tail, the join of the base fills to the stored lots (stops on a
//! duplicate or a missing key), the numbers of a month part on a hand-counted 12-lot example (shares, first-order size-up, the KEEP lines, the nested halves, the coins, the one-fill losers, the twins), and the reading rule.

use super::regimefs::*;
use std::fs;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

#[test]
fn the_z_of_a_subset_sum_is_the_exact_finite_population_one() {
    // all C(8,3) = 56 three-subsets of 8 values: the mean and the variance of the sums are the formula's
    let u = [3.0, -1.0, 4.0, 1.5, -5.0, 9.0, 2.0, 6.0];
    let p = pool(&u);
    let mut sums = Vec::new();
    for a in 0..u.len() {
        for b in (a + 1)..u.len() {
            for c in (b + 1)..u.len() {
                sums.push(u[a] + u[b] + u[c]);
            }
        }
    }
    assert_eq!(sums.len(), 56);
    let m = sums.iter().sum::<f64>() / 56.0;
    let v = sums.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / 56.0;
    // z of the largest subset sum (9 + 6 + 4 = 19)
    let z = z_sum(19.0, 3, &p);
    assert!(near(z, (19.0 - m) / v.sqrt(), 1e-12), "{z}");
    assert!(near(3.0 * p.mean, m, 1e-12));
    // no subset (n = 0), all of it (n = N) and a constant pool have no z
    assert!(z_sum(0.0, 0, &p).is_nan());
    assert!(z_sum(9.0, 8, &p).is_nan());
    assert!(z_sum(2.0, 2, &pool(&[1.0, 1.0, 1.0])).is_nan());
}

#[test]
fn the_normal_cdf_and_the_best_of_n_bars() {
    assert!(near(norm_cdf(0.0), 0.5, 1e-7));
    assert!(near(norm_cdf(1.959_963_985), 0.975, 1e-6));
    assert!(near(norm_inv(0.975), 1.959_963_985, 1e-5));
    // one test at 5 %; the best of 3, 8 and 16 independent tests (the critic's ~2.73 for 16)
    assert!(near(bar(1), 1.644_854, 1e-5));
    assert!((bar(3) - 2.12).abs() < 0.01, "{}", bar(3));
    assert!((bar(8) - 2.49).abs() < 0.01, "{}", bar(8));
    assert!((bar(16) - 2.73).abs() < 0.01, "{}", bar(16));
}

#[test]
fn the_monte_carlo_p_matches_the_exact_tail() {
    // values 1 ..= 10, three-subsets: only {8, 9, 10} reaches 27, so P(S >= 27) = 1 / 120; P(S >= 6) = 1 (every sum is at least 1 + 2 + 3)
    let u: Vec<f64> = (1..=10).map(f64::from).collect();
    let p = mc_p(&u, 3, 27.0, 300_000, 0x1234_5678_9abc_def1);
    assert!((p - 1.0 / 120.0).abs() < 0.002, "{p}");
    assert!(near(mc_p(&u, 3, 6.0, 1_000, 7), 1.0, 1e-12));
    // the same seed, the same p; no draw for an empty set
    assert!(near(
        mc_p(&u, 3, 20.0, 5_000, 99),
        mc_p(&u, 3, 20.0, 5_000, 99),
        0.0
    ));
    assert!(mc_p(&u, 0, 1.0, 100, 1).is_nan());
}

fn key(sym: &str, t: i64, level: f64) -> Key {
    key_of(sym, &format!("{t}.0"), &format!("{level}")).unwrap()
}

#[test]
fn the_join_maps_base_rows_to_lots_and_stops_on_a_duplicate_or_a_missing_key() {
    // the number formats of the two files differ (`1000.0` against `1000`), the key does not
    assert_eq!(
        key_of("AUSDT", "1791933538286.0", "0.016110000000000003").unwrap(),
        key_of("AUSDT", "1791933538286", "0.01611").unwrap()
    );
    // two rungs at one print: the level tells them apart
    assert_ne!(key("AUSDT", 5, 1.0), key("AUSDT", 5, 2.0));
    let keys: Vec<Key> = (0..4).map(|i| key("AUSDT", 10 + i, 1.0)).collect();
    let lots = Lots {
        keys: keys.clone(),
        ep: vec![0, 0, 1, 2],
        usd: vec![1.0, 2.0, 3.0, 4.0],
    };
    // the base lists the same fills in the reverse order
    let base: Vec<Key> = keys.iter().rev().cloned().collect();
    let order = join(&base, &lots).unwrap();
    assert_eq!(order, vec![3, 2, 1, 0]);
    // the verdict of base row r lands on lot order[r]
    let v = lot_verdicts(&order, "KRUK\n").unwrap();
    assert_eq!(v, b"KURK".to_vec());
    assert!(lot_verdicts(&order, "KRU\n").is_err());
    assert!(lot_verdicts(&order, "KRUX\n").is_err());
    // a base fill the lots do not hold, a duplicate in the base, a duplicate in the lots
    let mut bad = base.clone();
    bad[0] = key("BUSDT", 13, 1.0);
    assert!(join(&bad, &lots).is_err());
    let mut dup = base.clone();
    dup[1] = dup[0].clone();
    assert!(join(&dup, &lots).is_err());
    let lots_dup = Lots {
        keys: vec![
            keys[0].clone(),
            keys[0].clone(),
            keys[2].clone(),
            keys[3].clone(),
        ],
        ep: vec![0, 0, 1, 2],
        usd: vec![1.0, 2.0, 3.0, 4.0],
    };
    assert!(join(&base, &lots_dup).is_err());
    assert!(join(&base[..3], &lots).is_err());
}

/// the 12 lots of the hand-counted example: net `$`, the position of each lot (lots 0 and 1 are one position), the coin by `i % 3`
const USD: [f64; 12] = [
    10.0, -2.0, 3.0, -1.0, 4.0, 2.0, -3.0, 1.0, 5.0, -4.0, 7.0, 0.5,
];
const EP: [i64; 12] = [0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
const SYM: [&str; 3] = ["XUSDT", "YUSDT", "ZUSDT"];

/// the verdicts per lot (lot order): the flag cell, its two halves and a twin of the flag cell
const FS1: &str = "KRRRKRRRKRKU";
const K1: &str = "KRKRKRKRKRKU";
const SPX: &str = "KKRRKRRRKKKU";

fn write_month(
    dir: &std::path::Path,
    label: &str,
    fs1: &str,
    k1: &str,
) -> super::regimefs::MonthIn {
    let part = format!("{label}-r3-ph0");
    let rev = |s: &str| s.chars().rev().collect::<String>();
    // lots file (stored order) and base file (reverse order)
    let mut lots = String::from("sym\tD\tt_in\tlevel\tep\tusd\n");
    let mut base = String::from("#meta phase=0 ms0=1 ms1=2 base=r3\ncoin\tsym\tt_in\tlevel\n");
    let mut rows = Vec::new();
    for i in 0..12usize {
        let sym = SYM[i % 3];
        let t = 1_000 + i64::try_from(i).unwrap();
        let level = 1.0 + f64::from(u32::try_from(i).unwrap()) / 10.0;
        lots.push_str(&format!("{sym}\t0\t{t}\t{level}\t{}\t{}\n", EP[i], USD[i]));
        rows.push(format!("1\t{sym}\t{t}.0\t{level}\n"));
    }
    for r in rows.iter().rev() {
        base.push_str(r);
    }
    let mut eps = String::from("ep\tsym\tn_fills\tusd\n");
    for e in 0..=10i64 {
        let idx: Vec<usize> = (0..12).filter(|&i| EP[i] == e).collect();
        eps.push_str(&format!(
            "{e}\tX\t{}\t{}\n",
            idx.len(),
            idx.iter().map(|&i| USD[i]).sum::<f64>()
        ));
    }
    let gate = dir.join(format!("gate-{label}"));
    fs::create_dir_all(gate.join(&part)).unwrap();
    fs::write(
        gate.join("cells.tsv"),
        "#name\tkind\tw\tq1\tq2\ts\nfs1-w15-q50-s1\tfs1\t15\t50\t0\t1\nk1-w15-q50\tk1\t15\t50\t0\t0\nspx-w15-s1\tspx\t15\t0\t0\t1\nc8-w15-q50-s1\tc8\t15\t50\t0\t1\n",
    )
    .unwrap();
    for (cell, v) in [
        ("fs1-w15-q50-s1", fs1),
        ("k1-w15-q50", k1),
        ("spx-w15-s1", SPX),
        ("c8-w15-q50-s1", FS1),
    ] {
        fs::write(
            gate.join(&part).join(format!("verdict-{cell}.txt")),
            format!("{}\n", rev(v)),
        )
        .unwrap();
    }
    fs::write(dir.join(format!("{label}-base.tsv")), base).unwrap();
    // the gate writes the sha256 of the fills file it read (critic N2)
    let sha = super::regime_run::file_sha256(&dir.join(format!("{label}-base.tsv"))).unwrap();
    fs::write(gate.join(&part).join("fills.sha256"), format!("{sha}\n")).unwrap();
    fs::write(dir.join(format!("{label}-lots.tsv")), lots).unwrap();
    fs::write(dir.join(format!("{label}-eps.tsv")), eps).unwrap();
    MonthIn {
        label: label.to_string(),
        part,
        base: dir.join(format!("{label}-base.tsv")),
        lots: dir.join(format!("{label}-lots.tsv")),
        episodes: Some(dir.join(format!("{label}-eps.tsv"))),
        gate,
    }
}

fn opts(dir: &std::path::Path, months: Vec<MonthIn>) -> Opts {
    Opts {
        months,
        out: dir.join("out"),
        m: 2.0,
        draws: 20_000,
        source_fail: ["YUSDT".to_string()].into_iter().collect(),
    }
}

#[test]
fn a_month_part_on_the_hand_counted_twelve_lots() {
    let dir = tempfile::tempdir().unwrap();
    let mi = write_month(dir.path(), "A", FS1, K1);
    let o = opts(dir.path(), vec![]);
    let (rows, tot) = month_rows(&o, &mi).unwrap();
    assert_eq!(rows.len(), 4);
    assert_eq!((tot.lots, tot.positions), (12, 11));
    assert!(near(tot.usd, 22.5, 1e-12));
    // the one-fill losers: the single-lot positions of the lots 3, 6, 9 (-1, -3, -4)
    assert_eq!(tot.losers_n, 3);
    assert!(near(tot.losers_usd, -8.0, 1e-12));
    let r = rows.iter().find(|r| r.cell == "fs1-w15-q50-s1").unwrap();
    assert_eq!(r.role, "flag");
    // flagged lots 0, 4, 8, 10 (10 + 4 + 5 + 7 = 26 $); unknown lot 11 (0.5 $); the seven refused lots sum to -4 $
    assert_eq!((r.n_lots, r.n_f, r.n_u, r.n_r), (12, 4, 1, 7));
    assert!(near(r.usd_f, 26.0, 1e-12) && near(r.usd_u, 0.5, 1e-12) && near(r.usd_r, -4.0, 1e-12));
    // lot share 4 / 12, $ share 26 / 22.5: the flagged lots hold more than all the money
    assert!(near(r.pct_lots, 100.0 / 3.0, 1e-12));
    assert!(near(r.pct_usd, 100.0 * 26.0 / 22.5, 1e-12));
    assert!(near(r.ratio, (26.0 / 22.5) / (4.0 / 12.0), 1e-12));
    // the first-order size-up (m = 2): + 26 $ = 115.56 % of the part's $; KEEP: as walked (unknown kept) + 4 $, flagged only + 3.5 $
    assert!(near(r.size_up_usd, 26.0, 1e-12) && near(r.size_up_pct, 100.0 * 26.0 / 22.5, 1e-12));
    assert!(near(r.keep_walked_usd, 4.0, 1e-12) && near(r.keep_flagged_usd, 3.5, 1e-12));
    assert!(near(r.keep_flagged_pct, 100.0 * 3.5 / 22.5, 1e-12));
    // the z against all 12 lots, and against each half (the lots the half cell keeps: 6 and 6)
    assert!(near(r.z, z_sum(26.0, 4, &pool(&USD)), 1e-12));
    assert_eq!((r.h1.name.as_str(), r.h1.n), ("k1-w15-q50", 6));
    assert_eq!((r.h2.name.as_str(), r.h2.n), ("spx-w15-s1", 6));
    let h1: Vec<f64> = [0, 2, 4, 6, 8, 10].iter().map(|&i| USD[i]).collect();
    let h2: Vec<f64> = [0, 1, 4, 8, 9, 10].iter().map(|&i| USD[i]).collect();
    assert!(near(r.h1.usd, h1.iter().sum::<f64>(), 1e-12));
    assert!(near(r.h1.z, z_sum(26.0, 4, &pool(&h1)), 1e-12));
    assert!(near(r.h2.z, z_sum(26.0, 4, &pool(&h2)), 1e-12));
    // the coins of the flagged lots: X 10 $ (lot 0), Y 4 + 7 = 11 $ (lots 4, 10), Z 5 $ (lot 8); the top coin removed leaves 15 $, the top three 0 $
    assert_eq!((r.coins_f, r.coins_pos, r.coins_neg), (3, 3, 0));
    assert_eq!(r.top_coin, "YUSDT");
    assert!(near(r.top_usd, 11.0, 1e-12) && near(r.loo1, 15.0, 1e-12) && near(r.loo3, 0.0, 1e-12));
    assert_eq!(r.src_fail_f, 2);
    // none of the flagged lots is a one-fill loser
    assert_eq!(r.losers_f_n, 0);
    // the twins: the flagged set equals the C8 cell's (J = 1); its halves hold it plus two more lots (J = 4 / 6)
    assert_eq!(r.twins, "c8-w15-q50-s1");
    assert!(near(r.max_j, 1.0, 1e-12));
    // a half is a reference row with the same z against all lots
    let h = rows.iter().find(|r| r.cell == "k1-w15-q50").unwrap();
    assert_eq!((h.role, h.n_f), ("half", 6));
    assert!(near(h.z, z_sum(h.usd_f, 6, &pool(&USD)), 1e-12));
}

#[test]
fn the_nested_control_stops_when_a_flagged_lot_is_not_kept_by_its_half() {
    let dir = tempfile::tempdir().unwrap();
    // the half `k1` refuses lot 4, which the flag cell flags
    let mi = write_month(dir.path(), "A", FS1, "KRKRRRKRKRKU");
    let e = month_rows(&opts(dir.path(), vec![]), &mi).unwrap_err();
    assert!(format!("{e:#}").contains("STOP"), "{e:#}");
}

#[test]
fn the_episodes_must_sum_to_the_lots() {
    let dir = tempfile::tempdir().unwrap();
    let mi = write_month(dir.path(), "A", FS1, K1);
    let p = dir.path().join("A-eps.tsv");
    let t = fs::read_to_string(&p)
        .unwrap()
        .replacen("\t2\t8\n", "\t2\t9\n", 1);
    fs::write(&p, t).unwrap();
    let e = month_rows(&opts(dir.path(), vec![]), &mi).unwrap_err();
    assert!(format!("{e:#}").contains("STOP"), "{e:#}");
}

fn row(
    cell: &str,
    n_f: usize,
    usd_f: f64,
    ratio: f64,
    z: f64,
    halves: (f64, f64),
    loo1: f64,
) -> Row {
    Row {
        cell: cell.to_string(),
        role: "flag",
        n_f,
        usd_f,
        ratio,
        z,
        loo1,
        h1: Half {
            z: halves.0,
            ..Half::default()
        },
        h2: Half {
            z: halves.1,
            ..Half::default()
        },
        ..Row::default()
    }
}

#[test]
fn the_reading_rule_gives_a_direction_and_never_a_closure() {
    let b = bar(8);
    // above: positive money, z at the bar against all lots AND against both halves
    assert_eq!(
        read_cell(
            &row("c", 40, 50.0, 2.0, b + 0.1, (b + 0.1, b + 0.1), 20.0),
            b
        ),
        ("above", false)
    );
    // the same with one half under the bar is only a direction up
    assert_eq!(
        read_cell(&row("c", 40, 50.0, 2.0, b + 0.1, (b + 0.1, 1.0), 20.0), b),
        ("sign-up", false)
    );
    // the normal z at the bar is not enough: the Monte-Carlo p of the all-lots test or of a half must be at the tail of the bar too (critic R3)
    let mut slow = row("c", 40, 50.0, 2.0, b + 0.1, (b + 0.1, b + 0.1), 20.0);
    slow.p = 0.5;
    assert_eq!(read_cell(&slow, b).0, "sign-up");
    slow.p = 0.0;
    slow.h2.p = 0.5;
    assert_eq!(read_cell(&slow, b).0, "sign-up");
    slow.h2.p = 0.0;
    assert_eq!(read_cell(&slow, b).0, "above");
    // $ share beats the lot share, z under the bar: a sign only; without the top coin the money is gone: flagged one-coin
    assert_eq!(
        read_cell(&row("c", 40, 50.0, 1.2, 1.0, (0.5, 0.5), -1.0), b),
        ("sign-up", true)
    );
    // no lift: the $ share is not above the lot share, or the money is not positive
    assert_eq!(
        read_cell(&row("c", 40, 50.0, 0.9, 1.0, (0.5, 0.5), 5.0), b).0,
        "down"
    );
    assert_eq!(
        read_cell(&row("c", 40, -5.0, 2.0, 3.0, (3.0, 3.0), 5.0), b).0,
        "down"
    );
    // fewer than the minimum number of flagged lots: no reading at all
    assert_eq!(
        read_cell(&row("c", MIN_LOTS - 1, 50.0, 3.0, 9.0, (9.0, 9.0), 5.0), b).0,
        "unreadable"
    );
    // an unknown z (NaN) is never «above»
    assert_eq!(
        read_cell(&row("c", 40, 50.0, 2.0, f64::NAN, (3.0, 3.0), 5.0), b).0,
        "sign-up"
    );
}

#[test]
fn the_labels_pick_each_concept_on_month_b_and_read_it_on_month_a() {
    let b = bar(8);
    let flag = |cell: &str, z: f64| row(cell, 40, 50.0, 1.5, z, (b + 1.0, b + 1.0), 10.0);
    let a_rows = vec![
        flag("fs1-w15-q30-s1", 2.0),
        flag("fs1-w15-q50-s1", 0.5),
        flag("fs2-w15-q50-s1", 0.1),
    ];
    let b_rows = vec![
        flag("fs1-w15-q30-s1", 0.2),
        flag("fs1-w15-q50-s1", 1.7),
        flag("fs2-w15-q50-s1", 0.3),
    ];
    let csv = labels_csv(&a_rows, &b_rows);
    // two header comments, one line per flag cell, the picks: FS1 = the cell with the larger z on B, FS3 has none
    assert!(csv.contains("best-of-3 bar 2.1"), "{csv}");
    assert!(
        csv.contains(
            "fs1,fs1-w15-q50-s1,1.700,sign-up,0.500,1.500,seen-subset-of-count-FC,EK4/EK2-open"
        ),
        "{csv}"
    );
    assert!(
        csv.contains("fs2,fs2-w15-q50-s1,0.300,sign-up,0.100,1.500,seen-count-FC,EK4/EK2-open"),
        "{csv}"
    );
    assert!(csv.contains("fs3,none"), "{csv}");
    // a sign in both months is descriptive only, the per-cell line carries the one-coin flag as `-` when it does not apply, the seen and EK columns, and the null count (critic R1, R2)
    assert!(
        csv.contains("fs1-w15-q30-s1,sign-up,-,sign-up,-,sign-up in both months (descriptive),seen-subset-of-count-FC,EK4/EK2-open"),
        "{csv}"
    );
    assert!(csv.contains("# cells with a sign-up (not one-coin) in both months: 3 of 3; under the null about 0.8 of 3"), "{csv}");
}

#[test]
fn a_one_coin_sign_does_not_count_for_the_thesis_but_stays_printed() {
    let b = bar(8);
    // month A: a sign that rests on one coin (loo1 <= 0); month B: a sign with money on several coins
    let one = row("fs1-w15-q50-s1", 40, 50.0, 1.4, 1.0, (0.5, 0.5), -3.0);
    let many = row("fs1-w15-q50-s1", 40, 50.0, 1.4, 1.0, (0.5, 0.5), 20.0);
    let csv = labels_csv(std::slice::from_ref(&one), std::slice::from_ref(&many));
    assert!(
        csv.contains("fs1-w15-q50-s1,sign-up,one-coin,sign-up,-,split,"),
        "{csv}"
    );
    // `above` is never lowered by the one-coin flag in the thesis column; it stays printed
    let mut top = row(
        "fs1-w15-q50-s1",
        40,
        50.0,
        2.0,
        b + 1.0,
        (b + 1.0, b + 1.0),
        -3.0,
    );
    top.p = 0.0;
    let csv = labels_csv(std::slice::from_ref(&top), std::slice::from_ref(&top));
    assert!(
        csv.contains("above,one-coin,above,one-coin,above in both months,"),
        "{csv}"
    );
}

#[test]
fn the_nested_pool_leaves_out_the_lots_whose_other_conjunct_is_unknown() {
    let dir = tempfile::tempdir().unwrap();
    // the half `k1` keeps lot 11 too, but its spikes half `spx` has it unknown: lot 11 can never be flagged, so it is no draw of the conditional null
    let mi = write_month(dir.path(), "A", FS1, "KRKRKRKRKRKK");
    let (rows, _) = month_rows(&opts(dir.path(), vec![]), &mi).unwrap();
    let r = rows.iter().find(|r| r.cell == "fs1-w15-q50-s1").unwrap();
    assert_eq!((r.h1.k, r.h1.n), (7, 6));
    // the spikes half keeps six lots, all with the centre known (K or R): its pool is the whole half
    assert_eq!((r.h2.k, r.h2.n), (6, 6));
    let h1: Vec<f64> = [0, 2, 4, 6, 8, 10].iter().map(|&i| USD[i]).collect();
    assert!(near(r.h1.usd, h1.iter().sum::<f64>(), 1e-12));
    assert!(near(r.h1.z, z_sum(26.0, 4, &pool(&h1)), 1e-12));
}

#[test]
fn a_base_file_other_than_the_one_the_gate_read_stops_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let mi = write_month(dir.path(), "A", FS1, K1);
    // the same keys in another order: the join would pass, the verdicts would shift
    let t = fs::read_to_string(&mi.base).unwrap();
    let mut lines: Vec<&str> = t.lines().collect();
    let n = lines.len();
    lines.swap(n - 1, n - 2);
    fs::write(&mi.base, lines.join("\n") + "\n").unwrap();
    let e = month_rows(&opts(dir.path(), vec![]), &mi).unwrap_err();
    assert!(format!("{e:#}").contains("sha256"), "{e:#}");
    // no sha file: the gate has to be run again
    let dir2 = tempfile::tempdir().unwrap();
    let mi2 = write_month(dir2.path(), "A", FS1, K1);
    fs::remove_file(mi2.gate.join(&mi2.part).join("fills.sha256")).unwrap();
    assert!(month_rows(&opts(dir2.path(), vec![]), &mi2).is_err());
}
