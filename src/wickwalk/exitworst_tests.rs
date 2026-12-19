//! Tests of `exitworst.rs` (TK-1125 exit T1, the worst-mark split): the position and coin cuts, the QUSDT cut, the list of the positions beyond their notional, the sd model.

use super::exitworst::run_exitworst;
use std::fs;

#[test]
fn the_split_cuts_the_positions_beyond_their_notional_their_coins_and_qusdt() {
    let d = std::env::temp_dir().join(format!("exitworst-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    assert!(fs::create_dir_all(d.join("f4c")).is_ok());
    let head = "part\tm\tsym\tside\tt_close\tavg_in\tn_open\tgroups\tfloor\tkind\treal_t_end\treal_mae_usd\tdelta_usd\tcorrected_usd\twalker_usd\n";
    // r1: a short of 2 lots (notional 1 000 `$`) with a worst mark of −1 500: beyond; r2: inside its notional; r3: a control row of QUSDT
    let rows = format!(
        "{head}A-c1\t0\tXUSDT\t-1\t1000\t1.0\t2\tcentre\t1.1\texit\t61000\t-1500.0\t-10.0\t5.0\t-95.0\n\
         A-c1\t0\tYUSDT\t1\t2000\t2.0\t1\tgap\t2.1\texit\t62000\t-100.0\t-2.0\t1.0\t-4.0\n\
         A-c1\t0\tQUSDT\t1\t3000\t3.0\t1\tctrl\t3.1\texit\t63000\t0.0\t0.0\t3.0\t1.0\n"
    );
    let t1 = "part,m,change_usd,r1p_mean,r1p_p5,r1p_p95\nA-c1,0,+200.00,-10.0,-100.0,80.0\n";
    let coins = "part\tm\tcoin\tchange_usd\nA-c1\t0\tXUSDT\t+120.0\nA-c1\t0\tYUSDT\t+30.0\nA-c1\t0\tQUSDT\t+50.0\n";
    assert!(fs::write(d.join("rows.tsv"), rows).is_ok());
    assert!(fs::write(d.join("t1.csv"), t1).is_ok());
    assert!(fs::write(d.join("coins.tsv"), coins).is_ok());
    assert!(fs::write(d.join("mae.tsv"), "month\tsym\tlots\n").is_ok());
    for f in ["z", "parts", "carried"] {
        assert!(fs::write(d.join("f4c").join(format!("exitr1p-{f}.tsv")), "a\tb\n").is_ok());
    }
    let r = run_exitworst(
        &d.join("rows.tsv"),
        &d.join("t1.csv"),
        &d.join("coins.tsv"),
        &d.join("f4c"),
        &d.join("mae.tsv"),
        &d,
        &d,
    );
    assert!(r.is_ok(), "{r:?}");
    // the tape gain 200 − 10 − 2 = 188; without the position of S (contrib 5 + 95 = 100) 88; without its coin (120 − 10 = 110) 78; without QUSDT (50 + 0) 138
    let tsv = fs::read_to_string(d.join("worst-split.tsv")).unwrap_or_default();
    assert!(
        tsv.contains(
            "A-c1\t0\t+200.00\t+188.00\t+88.00\t+88.00\t+78.00\t+138.00\t1\t-10.00\t54.7\n"
        ),
        "{tsv}"
    );
    let pos = fs::read_to_string(d.join("worst-positions.tsv")).unwrap_or_default();
    assert_eq!(pos.lines().count(), 2, "{pos}");
    assert!(
        pos.contains("A\tXUSDT\tshort\t2\t1000\t1.0\t1000\tcentre\t1\t0\texit\t61000\t1.0\t-1500.00\t-150\t1.1"),
        "{pos}"
    );
    let md = fs::read_to_string(d.join("worst-split.md")).unwrap_or_default();
    assert!(
        md.contains(
            "| A | 0 | +200 | +188 | +88 | +78 | +138 | -10 | +198 | 55 | 1 / 1 / 1 / 1 of 1 |"
        ),
        "{md}"
    );
    assert!(
        md.contains("| A | 0 | +188 | +88 | +78 | +138 | 1, 0 | +105 -> +100 -> +5 |"),
        "{md}"
    );
    let _ = fs::remove_dir_all(&d);
}
