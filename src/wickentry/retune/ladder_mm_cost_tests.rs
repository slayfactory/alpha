//! Tests of the cost-pass table (PS-1446 (f)): the model break-even line, and an end-to-end read of a small synthetic root (one main pass, one cost pass, one phase).

use super::*;

#[test]
fn the_line_zero_is_the_least_squares_crossing() {
    // 10 - 2.5 x: crosses 0 at 4
    let xs = [0.0, 1.0, 2.0, 4.0];
    let ys: Vec<f64> = xs.iter().map(|x| 10.0 - 2.5 * x).collect();
    assert!((line_zero(&xs, &ys) - 4.0).abs() < 1e-9);
    // a line that does not fall, or starts at or below 0, has no crossing
    assert!(line_zero(&xs, &[1.0, 1.0, 1.0, 1.0]).is_nan());
    assert!(line_zero(&xs, &[-1.0, -2.0, -3.0, -5.0]).is_nan());
    assert!(line_zero(&xs, &[1.0, 2.0, 3.0, 5.0]).is_nan());
    // a NaN point is left out; fewer than two points: unknown
    let ys2 = [10.0, f64::NAN, 5.0, 0.0];
    assert!((line_zero(&xs, &ys2) - 4.0).abs() < 0.2);
    assert!(line_zero(&[0.0], &[1.0]).is_nan());
    assert!(line_zero(&[1.0, 1.0], &[1.0, 0.5]).is_nan());
}

fn risk_text(rows: &[(u32, f64, f64, f64)]) -> String {
    let mut s = String::from("cell\tphase\tret_pct\tdd_pct\tcalmar\n");
    for (id, ret, dd, cal) in rows {
        let _ = writeln!(s, "{id}\t0\t{ret}\t{dd}\t{cal}");
    }
    s
}

fn fillstat_text(rows: &[(u32, f64, f64)]) -> String {
    let mut s = String::from(
        "cell\tlots\tnet\tstop_n\tstop_net\th10\th30\th60\tbad_n\tbad_usd\tworst\thash\tlot_frac\tpos_frac\tpos_loss\tsl_med\tsl_p90\tsl_max\tpre_arm\n",
    );
    for (id, lots, net) in rows {
        let _ = writeln!(
            s,
            "{id}\t{lots}\t{net}\t0\t0\t0\t0\t0\t0\t0\t0\t7\t0\t0\t0\t0\t0\t0\t0"
        );
    }
    s
}

#[test]
fn the_cost_table_reads_the_main_row_and_the_cost_rows_and_flags_the_negative_one() {
    let root = std::env::temp_dir().join(format!("mm-cost-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let w = |rel: &str, body: String| {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    };
    // main pass M2-p0: cell 7 = the top cell of C1 (return 20 %, 10 bps / lot over 100 lots at 500 $)
    w("M2-p0/out/risk.tsv", risk_text(&[(7, 20.0, 4.0, 5.0)]));
    w("M2-p0/out/fillstat.tsv", fillstat_text(&[(7, 100.0, 50.0)]));
    // cost pass C-p0: cells 0 / 1 / 2 = mt 1 / 2 / 4 of that cell: the return falls 6 points a tick
    w(
        "C-p0/out/risk.tsv",
        risk_text(&[
            (0, 14.0, 4.0, 3.5),
            (1, 8.0, 4.0, 2.0),
            (2, -4.0, 5.0, -0.8),
        ]),
    );
    w(
        "C-p0/out/fillstat.tsv",
        fillstat_text(&[(0, 100.0, 40.0), (1, 100.0, 30.0), (2, 100.0, 10.0)]),
    );
    let cm = "id\tsrc_chunk\tsrc_id\thost\tcombo\tX\ttag\tmt\n0\t2\t7\t33\tC1\t0.5\ttop\t1\n1\t2\t7\t33\tC1\t0.5\ttop\t2\n2\t2\t7\t33\tC1\t0.5\ttop\t4\n";
    w("C-p0/cellmap.tsv", cm.to_string());
    w(
        "pick.tsv",
        "combo\tX\ttag\thost\tchunk\tid\nC1\t0.5\ttop\t33\t2\t7\n".to_string(),
    );
    let a = CostArgs {
        dir: root.clone(),
        pick: root.join("pick.tsv"),
        phases: vec![0],
        out: root.join("out"),
    };
    let rows = read_cost(&a).unwrap();
    assert_eq!(rows.len(), 1);
    let r = &rows[0];
    let rets: Vec<f64> = r.pts.iter().map(|p| p.ret).collect();
    assert_eq!(rets, vec![20.0, 14.0, 8.0, -4.0]);
    // net per lot in bps: 1e4 x net / (500 x lots)
    assert!((r.pts[0].bps - 10.0).abs() < 1e-9 && (r.pts[3].bps - 2.0).abs() < 1e-9);
    // the model line through (0, 20) (1, 14) (2, 8) (4, -4) is exactly 20 - 6 x: zero at 3.333
    assert!((r.be_ret - 20.0 / 6.0).abs() < 1e-9, "{}", r.be_ret);
    let msg = cmd_cost(&a).unwrap();
    assert!(
        msg.contains("1 rows") && msg.contains("0 cost-negative"),
        "{msg}"
    );
    let md = std::fs::read_to_string(root.join("out/mm-cost.md")).unwrap();
    assert!(md.contains("none: every row has a return above 0 at `mt` 2"));
    // a row whose return is below 0 at 2 ticks is printed with the fact
    let mut neg = rows.clone();
    neg[0].pts[2].ret = -1.0;
    assert!(cost_md(&neg).contains("cost-negative at 2 ticks"));
    let tsv = cost_tsv(&rows);
    assert_eq!(tsv.lines().count(), 5);
    let _ = std::fs::remove_dir_all(&root);
}
