//! Tests of the liquidity labels (В-352): the half-open sums, the raggedness of a hand-built window, the quantile, the curve and the realism on synthetic lots, the fills reader.

use super::liquidity::*;
use crate::wickwalk::tape::sum_usd;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn lot(job: &str, coin: &str, pos: &str, net: f64) -> Lot {
    Lot {
        cell: "32".into(),
        phase: "0".into(),
        job: job.into(),
        ep: "1".into(),
        coin: coin.into(),
        pos: pos.into(),
        lot: "1".into(),
        rung: "0".into(),
        how: "0".into(),
        t_in: 1_000,
        t_out: 2_000,
        p_in: 1.0,
        net_usd: net,
        net_bps: 100.0,
    }
}

fn col_of(name: &str) -> usize {
    columns().iter().position(|c| c.name == name).unwrap()
}

/// The sum takes `a <= t < b` only: the print at `a` is in, the print at `b` is out.
#[test]
fn sum_usd_is_half_open() {
    let t = [10, 20, 30, 40];
    let v = [1.0, 2.0, 4.0, 8.0];
    assert!(close(sum_usd(&t, &v, 20, 40), 6.0));
    assert!(close(sum_usd(&t, &v, 0, 10), 0.0));
    assert!(close(sum_usd(&t, &v, 0, 100), 15.0));
    assert!(close(sum_usd(&t, &v, 41, 100), 0.0));
}

#[test]
fn quantile_is_linear_and_handles_edges() {
    let s = [1.0, 2.0, 3.0, 4.0];
    assert!(close(quantile(&s, 0.5), 2.5));
    assert!(close(quantile(&s, 0.0), 1.0));
    assert!(close(quantile(&s, 1.0), 4.0));
    assert!(close(quantile(&s, 0.1), 1.3));
    assert!(quantile(&[], 0.5).is_nan());
    assert!(quantile(&[f64::INFINITY, f64::INFINITY], 0.5).is_infinite());
}

/// A 3-minute window `[0, 180 s)` with prices x 1e8: minute 0 has prints in two seconds (flat, one price), minute 1 has none, minute 2 has prints at 3 distinct prices in two seconds.
/// Hand count: 1-s bins with a print = seconds 1, 125, 130, 131 = 4 of 180; 1-min bins empty 1 of 3; bins with prints 2, flat 1 of 2; distinct per bin [1, 0, 3] -> median 1;
/// consecutive distinct prices 100 -> 102 (2), 102 -> 101 (1): jumps [2, 1] x 1e-8 price = ticks of 1 -> median 1.5, p90 1.9; % of the previous price 2 / 100 and 1 / 102.
#[test]
fn ragged_counts_a_hand_built_window() {
    let t = [1_000, 1_500, 125_000, 130_000, 131_000, 131_500];
    let p = [100, 100, 100, 102, 101, 101];
    let r = ragged(&t, &p, 0, 3, 1.0);
    assert!(close(r.empty_1s, 1.0 - 4.0 / 180.0));
    assert!(close(r.empty_1m, 1.0 / 3.0));
    assert!(close(r.flat_1m, 0.5));
    assert!(close(r.dist_pm, 1.0));
    assert!(close(r.jmed_tk, 1.5));
    assert!(close(r.jp90_tk, 1.9));
    let (a, b) = (2.0 / 100.0 * 100.0, 1.0 / 102.0 * 100.0);
    assert!(close(r.jmed_pct, (a + b) / 2.0));
    assert!(close(r.jp90_pct, b + (a - b) * 0.9));
}

/// No print at all: every bin empty, the flat share and the jumps are undefined, the distinct count is 0.
#[test]
fn ragged_of_an_empty_window() {
    let r = ragged(&[], &[], 0, 5, 1.0);
    assert!(close(r.empty_1s, 1.0));
    assert!(close(r.empty_1m, 1.0));
    assert!(r.flat_1m.is_nan());
    assert!(r.jmed_pct.is_nan() && r.jp90_tk.is_nan());
    assert!(close(r.dist_pm, 0.0));
}

/// A tick of NaN leaves the jumps in ticks undefined and the % ones defined.
#[test]
fn ragged_without_a_tick_keeps_the_percent_jumps() {
    let r = ragged(&[10, 20], &[100, 110], 0, 1, f64::NAN);
    assert!(r.jmed_tk.is_nan());
    assert!(close(r.jmed_pct, 10.0));
}

/// The curve: month Oct has two coins (A: 2 lots, LYN: 2 lots), Nov one (A: 1). Turnover 5m below 1 000 labels LYN's two Oct lots and A's first Oct lot;
/// `coins_all` counts the coin whose every lot of the month is labelled; the $ are the labelled lots' own; the focus counts are LYN's.
#[test]
fn curve_counts_lots_coins_and_money_per_month() {
    let lots = vec![
        lot("2026-10", "AUSDT", "1", 10.0),
        lot("2026-10", "AUSDT", "2", 20.0),
        lot("2026-10", "LYNUSDT", "1", -5.0),
        lot("2026-10", "LYNUSDT", "2", 7.0),
        lot("2026-11", "AUSDT", "3", 40.0),
    ];
    let ci = col_of("to_5m");
    let ncol = columns().len();
    let mut vals = vec![vec![f64::NAN; ncol]; lots.len()];
    for (i, x) in [900.0, 5_000.0, 10.0, 0.0, 800.0].iter().enumerate() {
        vals[i][ci] = *x;
    }
    let bars: Vec<Vec<f64>> = MEAS
        .iter()
        .map(|m| if m.key == "to" { vec![1000.0] } else { vec![] })
        .collect();
    let months = vec!["2026-10".to_string(), "2026-11".to_string()];
    let cv = curve(&lots, &vals, &months, &bars, "LYNUSDT");
    let get = |month: &str| cv.iter().find(|r| r.month == month && r.col == ci).unwrap();
    let o = get("2026-10");
    assert_eq!(
        (o.lots, o.removed, o.coins, o.coins_hit, o.coins_all),
        (4, 3, 2, 2, 1)
    );
    assert!(close(o.net_removed, 10.0 - 5.0 + 7.0) && close(o.net, 32.0));
    assert_eq!((o.focus_lots, o.focus_removed), (2, 2));
    assert!(close(o.focus_net_removed, 2.0));
    let n = get("2026-11");
    assert_eq!((n.lots, n.removed, n.coins_all, n.focus_lots), (1, 1, 1, 0));
    let all = get("all");
    assert_eq!(
        (
            all.lots,
            all.removed,
            all.coins,
            all.coins_hit,
            all.coins_all
        ),
        (5, 4, 2, 2, 1)
    );
    assert_eq!(all.undef, 0);
}

/// An undefined value (NaN) is not labelled on either side of a bar; the bar itself is on the label side of `AtLeast` and off it for `Below`.
#[test]
fn nan_is_never_caught() {
    assert!(!caught(Dir::Below, f64::NAN, 1e9));
    assert!(!caught(Dir::AtLeast, f64::NAN, -1e9));
    assert!(caught(Dir::Below, 999.0, 1000.0) && !caught(Dir::Below, 1000.0, 1000.0));
    assert!(caught(Dir::AtLeast, 1000.0, 1000.0) && !caught(Dir::AtLeast, 999.0, 1000.0));
}

/// The realism: our 500 $ against a 5 000 $ window is 10 %; against 0 $ it is inf and counts above 100 %; the position row multiplies by the lots of the position.
#[test]
fn realism_shares() {
    let lots = vec![
        lot("2026-10", "A", "1", 0.0),
        lot("2026-10", "A", "1", 0.0),
        lot("2026-10", "B", "1", 0.0),
    ];
    let (to_hold, to_5m) = (col_of("to_hold"), col_of("to_5m"));
    let mut vals = vec![vec![f64::NAN; columns().len()]; 3];
    vals[0][to_5m] = 5_000.0;
    vals[1][to_5m] = 500.0;
    vals[2][to_5m] = 0.0;
    vals[0][to_hold] = 2_000.0;
    vals[1][to_hold] = 2_000.0;
    vals[2][to_hold] = 1_000.0;
    let re = realism(&lots, &vals, 500.0);
    let five = re.iter().find(|r| r.win.starts_with("5m")).unwrap();
    // shares 0.1, 1.0, inf: above 1 % 3, above 10 % 2 (0.1 is not above 0.1), above 50 % 2, above 100 % 1
    assert_eq!(five.lots, 3);
    assert_eq!(five.above, [3, 2, 2, 1]);
    assert!(close(five.med, 1.0));
    let hold = re
        .iter()
        .find(|r| r.win.starts_with("hold (the position"))
        .unwrap();
    // position A has 2 lots: 1 000 / 2 000 = 0.5 twice; B: 500 / 1 000 = 0.5
    assert!(close(hold.med, 0.5));
    assert_eq!(hold.above, [3, 3, 0, 0]);
}

/// The fills reader finds the columns by name, whatever their order, and refuses a missing one.
#[test]
fn read_fills_is_by_header_name() {
    let dir = std::env::temp_dir().join(format!("liq-fills-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("fills.tsv");
    std::fs::write(
        &f,
        "net_bps\tcoin\tcell\tphase\tjob\tep\tpos\tlot\trung\thow\tt_in_ms\tt_out_ms\tp_in\tnet_usd\textra\n12.5\tXUSDT\t32\t0\t2026-10\t3\t4\t1\t0\t0\t100\t200\t0.5\t6.25\tz\n",
    )
    .unwrap();
    let lots = read_fills(&f).unwrap();
    assert_eq!(lots.len(), 1);
    let l = &lots[0];
    assert_eq!(
        (l.coin.as_str(), l.job.as_str(), l.t_in, l.t_out),
        ("XUSDT", "2026-10", 100, 200)
    );
    assert!(close(l.p_in, 0.5) && close(l.net_usd, 6.25) && close(l.net_bps, 12.5));
    std::fs::write(&f, "coin\tcell\n").unwrap();
    assert!(read_fills(&f).is_err());
    std::fs::remove_dir_all(&dir).ok();
}

/// The shown coins: the focus first, then the lowest, then the highest by the rank column, each once; a coin under the lot floor is never ranked.
#[test]
fn shown_coins_ranks_by_the_median() {
    let ncol = columns().len();
    let mk = |coin: &str, lots: usize, med: f64| CoinRow {
        coin: coin.into(),
        lots,
        net: 0.0,
        stats: vec![[med, med, med]; ncol],
    };
    let rows = vec![
        mk("A", 9, 5.0),
        mk("B", 9, 1.0),
        mk("C", 9, 3.0),
        mk("LYN", 9, 2.0),
        mk("TINY", 1, 0.0),
        mk("D", 9, 4.0),
    ];
    let s = shown_coins(&rows, 0, 5, "LYN", 2);
    let names: Vec<&str> = s.iter().map(|x| x.0.as_str()).collect();
    // ascending by the median: B 1, LYN 2, C 3, D 4, A 5; the two lowest are B and LYN (already shown as the focus), the two highest A and D
    assert_eq!(names, ["LYN", "B", "A", "D"]);
    assert_eq!(s[0].1, "focus");
    assert_eq!(s[1].1, "lowest");
    assert_eq!(s[2].1, "highest");
}
