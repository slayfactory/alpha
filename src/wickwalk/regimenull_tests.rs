//! TK-1125 trend filter: tests of `regimenull` (the R1 / R2 draws and the observed side over the walker fixture) and `regimelabels` (the tiers, the labels, the bars, the chance reading, a synthetic run).

use super::regimelabels::{
    base_label, best_of_bar, chance_reading, month_tier, neighbours, perm, sign_p, Bars, Tier,
};
use super::regimenull::{part_in, ranks_of, Params, Pattern};
use super::tests::sel_fixture;
use crate::wickfit::regime::grid;
use std::fs;
use std::path::Path;

fn wf64(path: &Path, v: &[f64]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut b = Vec::new();
    for x in v {
        b.extend_from_slice(&x.to_le_bytes());
    }
    fs::write(path, b).unwrap();
}

fn rf64(path: &Path) -> Vec<f64> {
    fs::read(path)
        .unwrap()
        .chunks_exact(8)
        .map(|c| f64::from_le_bytes(c.try_into().unwrap()))
        .collect()
}

#[test]
fn the_exact_sign_p_and_the_too_few_coins_rule() {
    assert!((sign_p(8, 0) - 2.0 / 256.0).abs() < 1e-15);
    assert!((sign_p(6, 2) - 2.0 * 37.0 / 256.0).abs() < 1e-15);
    assert_eq!(sign_p(4, 4), 1.0);
    assert!(sign_p(5, 2).is_nan(), "7 coins: too few");
}

#[test]
fn the_ranks_are_a_seeded_permutation_and_the_refused_sets_nest() {
    let a = ranks_of(12, 99);
    let mut s = a.clone();
    s.sort_unstable();
    assert_eq!(s, (0..12).collect::<Vec<_>>());
    assert_eq!(a, ranks_of(12, 99));
    assert_ne!(a, ranks_of(12, 100));
    // the refused set of n = 3 contains the set of n = 2: a cell that refuses more refuses the same ones first
    let set = |n: usize| -> Vec<usize> { (0..12).filter(|&i| a[i] < n).collect() };
    assert!(set(2).iter().all(|i| set(3).contains(i)));
    assert_eq!((set(2).len(), set(3).len()), (2, 3));
}

fn bars8(bar: f64, dd_lo: f64, c_lo: f64) -> Bars {
    Bars {
        bar: vec![bar; 8],
        dd_lo: vec![dd_lo; 8],
        c_lo: vec![c_lo; 8],
    }
}

#[test]
fn the_tier_of_a_month_by_the_registered_counts() {
    let ok = vec![true; 8];
    let bars = bars8(1.0, 1.5, -1.0);
    let good = vec![5.0; 8];
    let low_dd = vec![1.0; 8];
    let base_dd = vec![2.0; 8];
    // 8 of 8 parts above the bar and below the drawdowns, 10 coins rise and none falls: H2
    let t = month_tier(&good, &low_dd, &base_dd, &ok, &bars, 10, 0);
    assert_eq!((t.tier, t.a, t.b), (Tier::H2, 8, 8));
    assert!(t.p <= 0.05);
    // 4 rising coins: sign p is «too few coins» (NaN), H2 is out, H1 stays (r > f)
    let t = month_tier(&good, &low_dd, &base_dd, &ok, &bars, 4, 0);
    assert_eq!(t.tier, Tier::H1);
    // r = f: no H1 either
    let t = month_tier(&good, &low_dd, &base_dd, &ok, &bars, 4, 4);
    assert_eq!(t.tier, Tier::H0);
    // three size-unmatched parts count toward neither a nor b: 5 of 8, so H0
    let mut ok3 = ok.clone();
    for x in ok3.iter_mut().take(3) {
        *x = false;
    }
    let t = month_tier(&good, &low_dd, &base_dd, &ok3, &bars, 10, 0);
    assert_eq!((t.a, t.b, t.tier), (5, 5, Tier::H0));
    // money below the R2 p5 in 6 parts: C
    let mut bad = vec![-5.0; 6];
    bad.extend([0.0, 0.0]);
    let t = month_tier(&bad, &vec![9.0; 8], &base_dd, &ok, &bars, 0, 10);
    assert_eq!((t.tier, t.c), (Tier::C, 6));
}

#[test]
fn the_cell_label_of_two_months() {
    use Tier::*;
    for (x, y, want) in [
        (H2, H2, "T3"),
        (H2, H1, "T2"),
        (H0, H2, "T2"),
        (H1, H0, "T1"),
        (H1, H1, "T1"),
        (H0, H0, "T0"),
        (H2, C, "TX"),
        (C, H1, "TX"),
        (C, H0, "TC"),
        (C, C, "TC"),
    ] {
        assert_eq!(base_label(x, y), want, "{x:?} {y:?}");
    }
    assert_eq!(chance_reading(3.0, 3.0, 5.0), "what chance gives");
    assert_eq!(chance_reading(4.0, 3.0, 5.0), "not decided");
    assert_eq!(chance_reading(6.0, 3.0, 5.0), "more than chance");
}

#[test]
fn the_grid_neighbours_are_one_step_in_one_coordinate() {
    let g = grid();
    let ix = |n: &str| g.iter().position(|c| c.name == n).unwrap();
    let names = |i: usize| -> Vec<String> {
        let mut v: Vec<String> = neighbours(&g, i)
            .into_iter()
            .map(|j| g[j].name.clone())
            .collect();
        v.sort();
        v
    };
    assert_eq!(
        names(ix("c1-w60-q95")),
        ["c1-w120-q95", "c1-w30-q95", "c1-w60-q90", "c1-w60-q98"]
    );
    assert_eq!(names(ix("c1-w30-q90")), ["c1-w30-q95", "c1-w60-q90"]);
    // C2: the (lo, hi) pairs differ in two coordinates, so only the window moves
    assert_eq!(names(ix("c2-w60-lo70-hi90")), ["c2-w120-lo70-hi90"]);
    // C4: the window, the drift quantile or the efficiency quantile
    assert_eq!(
        names(ix("c4-w60-y80-e50")),
        ["c4-w120-y80-e50", "c4-w60-y80-e25", "c4-w60-y90-e50"]
    );
}

#[test]
fn the_best_of_bar_uses_an_independent_permutation_per_cell() {
    let p = perm(50, 3);
    let mut s = p.clone();
    s.sort_unstable();
    assert_eq!(s, (0..50).collect::<Vec<_>>());
    assert_eq!(p, perm(50, 3));
    // two cells with the SAME draws: aligned draws would give the single-cell bar, independent permutations give a larger one
    let z: Vec<f64> = (0..200).map(f64::from).collect();
    let one = best_of_bar(&[&z], 0);
    let two = best_of_bar(&[&z, &z], 0);
    assert!(one > 188.0 && one < 190.0, "{one}");
    assert!(two > one, "{two} vs {one}");
    assert_eq!(two, best_of_bar(&[&z, &z], 0), "deterministic");
}

/// The walker fixture as a part: three coins, coin 1 (AAAUSDT) has two fills, the cell `cx` refused one of them; `cy` refused nothing.
#[test]
fn regimenull_draws_the_two_controls_into_the_right_files() {
    let (ff, cw, cells) = sel_fixture();
    let dir = tempfile::tempdir().unwrap();
    let (regime, walk, out) = (
        dir.path().join("regime"),
        dir.path().join("walk"),
        dir.path().join("out"),
    );
    let ms0 = 1_790_000_000_000.0f64;
    for (name, refused) in [("cx", 1), ("cx-r3", 1), ("cy", 0)] {
        let rd = regime.join("P");
        fs::create_dir_all(&rd).unwrap();
        fs::write(rd.join(format!("fills-{name}.tsv")), "x\n").unwrap();
        fs::write(
            rd.join(format!("gate-{name}.csv")),
            format!("coin,sym,fills,refused,unknown,with_trend,against_trend,no_dir,edge_ref,edge_all,flips\n1,AAAUSDT,2,{refused},0,0,0,0,0,0,0\n2,UAIUSDT,2,0,0,0,0,0,0,0,0\n3,CCCUSDT,1,0,0,0,0,0,0,0,0\n"),
        )
        .unwrap();
        let wd = walk.join("P").join(format!("fills-{name}"));
        fs::create_dir_all(&wd).unwrap();
        fs::write(wd.join("cells.txt"), "base\ntest\n").unwrap();
        wf64(
            &wd.join("m.f64"),
            &[
                0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.0,
                3.0, 0.0, 0.0, 0.0, 0.0,
            ],
        );
        wf64(
            &wd.join("rows.f64"),
            &[
                0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 100.0, 0.0, 0.0, 0.0,
            ],
        );
    }
    // the blocks of `cx`: one kind-4 run of half the tape on coin 1
    wf64(
        &regime.join("P").join("blocks-cx.f64"),
        &[0.0, 1.0, 4.0, ms0 + 5000.0, 20_000.0],
    );
    let p = Params {
        base: "base".to_string(),
        seeds: 40,
        seed0: 7,
        threads: 1,
        pattern: Pattern::Both,
        only: Vec::new(),
    };
    part_in("P", &ff, &cw, &cells, &regime, &walk, &out, &p).unwrap();
    let syms: Vec<String> = fs::read_to_string(out.join("P/syms.txt"))
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    assert_eq!(syms.len(), 3);
    let a = syms.iter().position(|s| s == "AAAUSDT").unwrap();
    let obs = fs::read_to_string(out.join("P/obs.csv")).unwrap();
    assert_eq!(obs.lines().filter(|l| l.starts_with("base,")).count(), 3);
    assert!(
        obs.lines().any(|l| l.starts_with("cx,AAAUSDT,1000,2,1,")),
        "{obs}"
    );
    assert!(
        obs.lines().any(|l| l.starts_with("cx-r3,AAAUSDT,")),
        "the comparator is an observed variant"
    );
    assert!(
        !out.join("P/draws-cx-r3-r1.f64").exists(),
        "a comparator gets no draws of its own"
    );
    let width = 2 + 3;
    let rows = |name: &str| -> Vec<Vec<f64>> {
        rf64(&out.join(format!("P/draws-{name}.f64")))
            .chunks(width)
            .map(<[f64]>::to_vec)
            .collect()
    };
    // R1 of cx: exactly one fill refused per draw, on coin 1 only, and both fills get their turn
    let r1 = rows("cx-r1");
    assert_eq!(r1.len(), 40);
    assert!(r1.iter().all(|r| r[0] == 1.0));
    assert!(
        r1.iter()
            .all(|r| r[2 + (a + 1) % 3] == 0.0 && r[2 + (a + 2) % 3] == 0.0),
        "the other coins lose nothing"
    );
    let mut seen: Vec<u64> = r1.iter().map(|r| r[2 + a].to_bits()).collect();
    seen.sort_unstable();
    seen.dedup();
    assert!(
        seen.len() <= 2 && !seen.is_empty(),
        "the delta is minus the money of the refused fill: {seen:?}"
    );
    // R1 of cy: nothing refused, nothing changes (the cell slots do not mix)
    assert!(rows("cy-r1")
        .iter()
        .all(|r| r[0] == 0.0 && r[2..].iter().all(|&x| x == 0.0)));
    assert!(rows("cy-r2")
        .iter()
        .all(|r| r[0] == 0.0 && r[2..].iter().all(|&x| x == 0.0)));
    // R2 of cx: the re-placed run hits a fill in some draws and none in others, only on coin 1
    let r2 = rows("cx-r2");
    assert_eq!(r2.len(), 40);
    assert!(
        r2.iter().any(|r| r[0] > 0.0) && r2.iter().any(|r| r[0] == 0.0),
        "{:?}",
        r2.iter().map(|r| r[0]).collect::<Vec<_>>()
    );
    assert!(r2
        .iter()
        .all(|r| r[0] <= 2.0 && r[2 + (a + 1) % 3] == 0.0 && r[2 + (a + 2) % 3] == 0.0));
    // a draw is a function of the seed: the same call writes the same bytes
    let before = fs::read(out.join("P/draws-cx-r2.f64")).unwrap();
    part_in("P", &ff, &cw, &cells, &regime, &walk, &out, &p).unwrap();
    assert_eq!(before, fs::read(out.join("P/draws-cx-r2.f64")).unwrap());
    // only R2 requested: no R1 file is rewritten, the R2 rows are the same as with both
    let out2 = dir.path().join("out2");
    let p2 = Params {
        pattern: Pattern::Block,
        ..p.clone()
    };
    part_in("P", &ff, &cw, &cells, &regime, &walk, &out2, &p2).unwrap();
    assert!(!out2.join("P/draws-cx-r1.f64").exists());
    assert_eq!(before, fs::read(out2.join("P/draws-cx-r2.f64")).unwrap());
}

/// A synthetic run of `regimelabels`: 8 parts of each month, 10 coins, one cell with a real effect (every coin +10 $, the drawdown 1 % against 5 %), the draws pure noise.
#[test]
fn regimelabels_reads_a_planted_effect_as_t3_and_the_chance_count_as_zero() {
    let dir = tempfile::tempdir().unwrap();
    let (null, out) = (dir.path().join("null"), dir.path().join("lab"));
    let nd = 60usize;
    let ncoin = 10usize;
    let mut parts = String::new();
    for (mi, m) in ["A", "B"].into_iter().enumerate() {
        for k in 0..8 {
            let label = format!("{m}-p{k}");
            parts.push_str(&format!("{label}\tf\tc\n"));
            let pd = null.join(&label);
            fs::create_dir_all(&pd).unwrap();
            let syms: Vec<String> = (0..ncoin).map(|i| format!("C{i}USDT")).collect();
            fs::write(
                pd.join("syms.txt"),
                syms.iter().map(|s| format!("{s}\n")).collect::<String>(),
            )
            .unwrap();
            let mut obs = String::from("variant,sym,cap,fills,n_ref,net,dd\n");
            for s in &syms {
                obs.push_str(&format!("base,{s},500,20,0,0,25\n"));
            }
            for s in &syms {
                obs.push_str(&format!("c1-w30-q90,{s},500,20,3,10,5\n"));
            }
            fs::write(pd.join("obs.csv"), obs).unwrap();
            for tag in ["r1", "r2"] {
                let mut v: Vec<f64> = Vec::new();
                for d in 0..nd {
                    v.push(30.0);
                    let noise = |j: usize| -> f64 {
                        (f64::from(
                            u32::try_from(
                                (d * 31 + j * 17 + k * 7 + mi * 3 + usize::from(tag == "r2") * 11)
                                    % 200,
                            )
                            .unwrap(),
                        ) - 100.0)
                            / 100.0
                    };
                    v.push(5.0 + noise(99) * 0.5);
                    for j in 0..ncoin {
                        v.push(noise(j));
                    }
                }
                wf64(&pd.join(format!("draws-c1-w30-q90-{tag}.f64")), &v);
            }
        }
    }
    let pp = dir.path().join("parts.tsv");
    fs::write(&pp, parts).unwrap();
    super::regimelabels::run(&pp, &null, &out).unwrap();
    let labels = fs::read_to_string(out.join("labels.csv")).unwrap();
    let row = labels
        .lines()
        .find(|l| l.starts_with("c1-w30-q90,"))
        .unwrap();
    assert!(row.contains(",H2,H2,8,8,10,0,"), "{row}");
    assert!(row.ends_with(",T3 isolated grid-wide"), "{row}");
    // a cell that has no files is «empty», never read
    let other = labels
        .lines()
        .find(|l| l.starts_with("c1-w60-q90,"))
        .unwrap();
    assert!(other.ends_with(",empty"), "{other}");
    let chance = fs::read_to_string(out.join("chance.csv")).unwrap();
    assert!(chance.contains("observed,1,1,"), "{chance}");
    assert!(chance.contains("reading,,more than chance,"), "{chance}");
    let bp = fs::read_to_string(out.join("by-part.csv")).unwrap();
    assert_eq!(bp.lines().count(), 1 + 16);
}
