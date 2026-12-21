//! Tests of the realized row without given coins: the curve (booking per second, drawdown in $ and %, new-high days), the split by coin, and an end-to-end read of a small synthetic root.

use super::*;

fn pos(t_s: i64, coin: &str, lots: u32, usd: f64) -> Pos {
    Pos {
        t_ms: t_s * 1000 + 300,
        coin: coin.to_string(),
        lots,
        usd,
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn the_curve_books_per_second_and_counts_new_high_days() {
    let d = DAY_S;
    // day 0: +100 (new high), a loss and a win in the SAME second (-300 then +250: booked together, -50); day 1: -200, then +500 (new high)
    let ps = [
        pos(10, "A", 1, 100.0),
        pos(20, "B", 2, -300.0),
        pos(20, "A", 1, 250.0),
        pos(d + 5, "A", 3, -200.0),
        pos(d + 9, "B", 1, 500.0),
    ];
    let refs: Vec<&Pos> = ps.iter().rev().collect();
    let c = curve(&refs, 1000.0);
    assert!(close(c.net, 350.0));
    assert!(close(c.ret_pct, 35.0));
    // peak 1100 after second 10; 1050 after second 20 (one booking, not 800); 850 on day 1: the drawdown is 250 $ = 250 / 1100 of the peak
    assert!(close(c.dd_usd, 250.0));
    assert!(close(c.dd_pct, 100.0 * 250.0 / 1100.0));
    assert_eq!(c.hi_days, 2);
    assert_eq!(c.n, 5);
    assert!(close(c.ratio(), 350.0 / 250.0));
    // no position: the account at D0, no drawdown, no new high
    let e = curve(&[], 1000.0);
    assert!(close(e.net, 0.0) && close(e.dd_usd, 0.0) && e.hi_days == 0 && e.ratio().is_nan());
}

#[test]
fn the_split_drops_the_given_coins_only() {
    let ps = vec![
        pos(1, "LYN", 8, 400.0),
        pos(2, "X", 1, -100.0),
        pos(3, "AKE", 5, -150.0),
        pos(4, "AKE", 9, -50.0),
        pos(5, "X", 2, 60.0),
    ];
    let coins = vec!["LYN".to_string(), "AKE".to_string()];
    let (all, ex, cs) = split(&ps, &coins, 1000.0);
    assert!(close(all.net, 160.0) && all.n == 5);
    assert!(close(ex.net, -40.0) && ex.n == 2);
    assert!(close(ex.dd_usd, 100.0));
    assert!(close(cs.first().map_or(f64::NAN, |c| c.net), 400.0));
    let ake = cs.get(1).copied().unwrap_or_default();
    assert!(close(ake.net, -200.0) && ake.n == 2 && ake.max_lots == 9);
}

#[test]
fn the_command_reads_a_root_and_matches_risk() {
    let root = std::env::temp_dir().join(format!("tk1125-excl-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let pick = "combo\tX\ttag\thost\tchunk\tid\nC1\t1\ttop\t5\t0\t7\nC1\t1\tR2\t0\t0\t3\n";
    for ph in [0i64, 250] {
        let out = root.join(format!("M0-p{ph}/out"));
        std::fs::create_dir_all(&out).ok();
        let k = if ph == 0 { 1.0 } else { 2.0 };
        let mut p = String::from(
            "cell\tphase\tblock\tcoin\tt_close_ms\tlots\tusd\tmae_mean_bps\tmae_worst_bps\n",
        );
        // cell 7: +300 X, -100 LYN, +200 X; cell 3: +50 X, +100 LYN; cell 9: not picked
        for (cell, t, coin, usd) in [
            (7, 1000, "X", 300.0),
            (7, 2000, "LYN", -100.0),
            (7, 3000, "X", 200.0),
            (3, 1500, "X", 50.0),
            (3, 2500, "LYN", 100.0),
            (9, 1000, "X", 9.0),
        ] {
            let _ = writeln!(
                p,
                "{cell}\t{ph}\t2026-10\t{coin}\t{}\t2\t{:.4}\t0\t0",
                t * 1000,
                usd * k
            );
        }
        std::fs::write(out.join("positions.tsv"), p).ok();
        // the pass's own realized numbers for cell 7 (all coins): 400 k $ on 10 000 $; DD 100 k $ under the peak 10 000 + 300 k
        let dd7 = 100.0 * 100.0 * k / (10_000.0 + 300.0 * k);
        let risk = format!(
            "cell\tphase\tret_real_pct\tdd_real_pct\n7\t{ph}\t{}\t{dd7}\n3\t{ph}\t{}\t0\n",
            4.0 * k,
            1.5 * k
        );
        std::fs::write(out.join("risk.tsv"), risk).ok();
    }
    std::fs::write(root.join("pick.tsv"), pick).ok();
    let a = ExclArgs {
        dir: root.clone(),
        pick: root.join("pick.tsv"),
        coins: vec!["LYN".to_string()],
        phases: vec![0, 250],
        d0: D0_USD,
        out: root.join("t"),
    };
    let rows = read_excl(&a).unwrap_or_default();
    assert_eq!(rows.len(), 2);
    let (dr, dd, n, eq) = equality(&rows);
    assert_eq!((n, eq), (4, 4));
    assert!(dr < 1e-9 && dd < 1e-9);
    let top = rows
        .first()
        .map(|r| row_medians(r, |p| p.ex))
        .unwrap_or([f64::NAN; 6]);
    // without LYN: 500 k $, median over k = 1, 2 -> 750 $
    assert!(close(top[0], 750.0));
    let md = excl_md(&rows, &a.coins, &a.phases);
    // gap to R2 all: (400 - 150) k -> 375 $; without LYN: (500 - 50) k -> 675 $; LYN carries (375 - 675) / 375 = -80 %
    assert!(md.contains("| C1 | top 5 | 375 / 675 | -80.0 % | 375 / 675 | -80.0 % |"));
    assert!(cmd_excl(&a).is_ok());
    assert!(a.out.join("mm-excl.tsv").exists());
    let _ = std::fs::remove_dir_all(&root);
}

fn row(nets: &[(i64, f64)]) -> ExclRow {
    ExclRow {
        combo: "C1".to_string(),
        x: "1".to_string(),
        tag: "top".to_string(),
        host: "1".to_string(),
        chunk: "0".to_string(),
        id: 1,
        phases: nets
            .iter()
            .map(|&(phase, net)| {
                let c = Curve {
                    net,
                    ..Curve::default()
                };
                PhaseRow {
                    phase,
                    all: c,
                    ex: c,
                    coins: Vec::new(),
                    risk_ret_real: f64::NAN,
                    risk_dd_real: f64::NAN,
                }
            })
            .collect(),
    }
}

#[test]
fn the_paired_gap_is_the_median_of_the_per_phase_gaps() {
    // per phase: 100 - 0, 300 - 250, 900 - 100 -> gaps 100, 50, 800: median 100; the difference of the medians is 300 - 100 = 200
    let (r, q) = (
        row(&[(0, 100.0), (250, 300.0), (500, 900.0)]),
        row(&[(0, 0.0), (250, 250.0), (500, 100.0)]),
    );
    assert!(close(paired_gap(&r, &q, |p| p.all), 100.0));
    assert!(close(
        row_medians(&r, |p| p.all)[0] - row_medians(&q, |p| p.all)[0],
        200.0
    ));
    // a phase the reference lacks is left out
    let q2 = row(&[(0, 0.0), (250, 250.0)]);
    assert!(close(paired_gap(&r, &q2, |p| p.all), 75.0));
}
