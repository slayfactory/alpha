//! The reference values below were produced by the Python pass itself (numpy 2.2.4 on srv: `np.random.default_rng(7)`, `wick_p1r2_agg.Ref` / `null_draws` with `P1_NDRAW=40`, `wick_e1_metrics.coin_metrics`) on the synthetic list of `fixture()`.

use super::io::{read_nullin, Run};
use super::metrics::{book_dd, coin_metrics, max_concurrent, Fill};
use super::nullstat::{
    null_draws, null_draws_queue, par_map, summarise, CoinTable, DrawTask, Mode, Ref, J_MONEY,
};
use super::rng::{seed_sequence_state, Pcg64};
use super::run::strip_phase;
use super::run::{run_jobs, run_metrics};
use super::stats::{np_sum, percentile};
use super::{Month, MS0};

fn close(a: f64, b: f64, what: &str) {
    let tol = 1e-12 * a.abs().max(b.abs()).max(1.0);
    assert!(
        (a == b) || (a - b).abs() <= tol || (a.is_nan() && b.is_nan()),
        "{what}: rust {a:?} vs python {b:?}"
    );
}

fn close_all(a: &[f64], b: &[f64], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}: length");
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        close(*x, *y, &format!("{what}[{i}]"));
    }
}

/// Three coins x 60 fills: entries every 20 minutes (+ a few seconds), holds 1 - 40 minutes (so episodes overlap), net -150 .. +300 bps; coin 2 is the excluded one.
fn fixture() -> (Vec<Fill>, CoinTable) {
    let coins = CoinTable {
        sym: vec!["AAAUSDT".into(), "BBBUSDT".into(), "UAIUSDT".into()],
        cap: vec![1500.0, 2000.0, 1000.0],
    };
    let mut v = Vec::new();
    for c in 0..3i64 {
        for i in 0..60i64 {
            let t_in =
                MS0 + 600_000.0 * (i * 2 + c) as f64 + 1000.0 * ((i * 7 + c * 3) % 11) as f64;
            let t_out = t_in + 60_000.0 * (1 + (i * 13 + c * 5) % 40) as f64;
            let net = (((i * 37 + c * 101) % 61) as f64 - 30.0) * 7.5
                + if i % 9 == 0 { -150.0 } else { 0.0 };
            v.push(Fill {
                coin: c as u32,
                t_in,
                t_out,
                net,
                mfe: net.abs() + 10.0,
                mae: -(net.abs() / 2.0 + 5.0),
                sd: 1.0,
                how: 0.0,
                d: 0.0,
                cut: 0.0,
            });
        }
    }
    (v, coins)
}

#[test]
fn rng_is_numpys_default_rng() {
    let mut r = Pcg64::new(7);
    let raw: Vec<u64> = (0..4).map(|_| r.next_u64()).collect();
    assert_eq!(
        raw,
        [
            11530976094092348043,
            16550673365885938325,
            14308875409591826786,
            4154339397315733314
        ]
    );
    let mut r = Pcg64::new(7);
    let f: Vec<f64> = (0..3).map(|_| r.next_f64()).collect();
    assert_eq!(
        f,
        [0.625095466604667, 0.8972138009695755, 0.7756856902451935]
    );
    assert_eq!(
        seed_sequence_state(&[7]),
        [
            16920295385781661272,
            610735763742393210,
            7078124019849193311,
            12917519645081627820
        ]
    );
}

#[test]
fn rng_advance_skips_outputs() {
    let mut r = Pcg64::new(7);
    r.advance(1000);
    assert_eq!(r.next_u64(), 16031138457787209104);
    assert_eq!(r.next_u64(), 16193910887773587785);
    // advance(a) then advance(b) = advance(a + b); one by one = the same
    let mut a = Pcg64::new(7);
    a.advance(300);
    a.advance(700);
    let mut b = Pcg64::new(7);
    for _ in 0..1000 {
        b.next_u64();
    }
    assert_eq!(a.next_u64(), b.next_u64());
}

#[test]
fn numpy_sum_and_percentile() {
    let mut r = Pcg64::new(7);
    let x: Vec<f64> = (0..1000).map(|_| r.next_f64()).collect();
    assert_eq!(np_sum(&x), 494.2062510181436);
    assert_eq!(percentile(&x, 5.0), 0.04661388260829025);
    assert_eq!(percentile(&x, 95.0), 0.9458463899352082);
    let a: Vec<f64> = (0..10).map(|i| i as f64 * 0.1 + (i as f64).sin()).collect();
    assert_eq!(np_sum(&a), 6.455209482107381);
}

#[test]
fn coin_metrics_equal_python() {
    let (v, _) = fixture();
    let g: Vec<Fill> = v.iter().copied().filter(|f| f.coin == 0).collect();
    let m = coin_metrics(&g, true, Month::DEFAULT);
    assert_eq!(m.trades, 60);
    close(m.net_pct, -5.025, "net_pct");
    close(m.gross_profit_pct, 15.3375, "gross_profit_pct");
    close(m.gross_loss_pct, -20.3625, "gross_loss_pct");
    close(m.max_dd_pct, 6.675000000000001, "max_dd_pct");
    close(m.sharpe, -0.1796053020267749, "sharpe");
    close(m.sharpe_ann, -3.4313544772271922, "sharpe_ann");
    close(m.best_pct, 2.25, "best_pct");
    close(m.worst_pct, -3.75, "worst_pct");
    close(m.max_losses_row, 3.0, "max_losses_row");
    close(m.win_pct, 48.333333333333336, "win_pct");
    close(m.mfe_med_pct, 1.2625000000000002, "mfe_med_pct");
    close(m.mfe_min_pct, 0.1, "mfe_min_pct");
    close(m.mae_med_pct, -0.6312500000000001, "mae_med_pct");
    close(m.mae_worst_pct, -1.925, "mae_worst_pct");
    close(m.capital, 1000.0, "capital");
    close(m.net_usd, -50.25, "net_usd");
    let none = coin_metrics(&[], true, Month::DEFAULT);
    assert_eq!(none.trades, 0);
    assert!(none.net_pct.is_nan());
}

#[test]
fn book_and_concurrency_equal_python() {
    let (v, _) = fixture();
    let all: Vec<&Fill> = v.iter().collect();
    let (cap, dd) = book_dd(&all);
    close(cap, 2500.0, "book capital");
    close(dd, 156.375, "book dd");
    let t_in = [0.0, 1.0, 2.0];
    let t_out = [2.0, 2.0, 3.0];
    // the exit at instant 2 is closed before the entry at instant 2 opens
    assert_eq!(max_concurrent(&t_in, &t_out), 2);
}

#[test]
fn reference_stat_equals_python() {
    let (v, coins) = fixture();
    let mut r = Ref::new(&v, &coins).unwrap();
    assert_eq!((r.n, r.n_epi), (180, 86));
    let ones = vec![1.0; r.n];
    let mut sc = Default::default();
    r.set_excl(Some("UAIUSDT"));
    close_all(
        &r.stat(&ones, &mut sc),
        &[
            6.45,
            4.45,
            1.0,
            0.0,
            12.387500000000001,
            7.581250000000001,
            -92.625,
            6.254999999999999,
        ],
        "stat ex-UAI",
    );
    // no coin left out: every coin is in the `ex-` statistics (the repo's `Ref.stat`: `iuai < 0` keeps them all; the older srv copy `code-p5b` hard-codes UAI there)
    r.set_excl(None);
    close_all(
        &r.stat(&ones, &mut sc),
        &[
            6.45,
            6.45,
            1.0,
            1.0,
            12.387500000000001,
            12.387500000000001,
            -150.0,
            6.254999999999999,
        ],
        "stat no exclusion",
    );
}

#[test]
fn sorted_set_share_and_percentiles_equal_the_naive_count() {
    // ties, a NaN column, an observed NaN, the money column counted from above
    let mut draws: Vec<[f64; 8]> = Vec::new();
    for i in 0..37 {
        let x = f64::from(i % 9) - 3.0;
        let mut d = [x, x * 0.5, 3.0, -x, x + 0.25, 1.0, x * 2.0 - 5.0, x];
        if i == 11 {
            d[3] = f64::NAN;
        }
        draws.push(d);
    }
    for obs0 in [-3.0, -2.5, 0.0, 1.0, 5.0, 100.0, f64::NAN] {
        let obs = [obs0; 8];
        let ns = summarise(&draws, &obs);
        for (j, n) in ns.iter().enumerate() {
            let cnt = draws
                .iter()
                .filter(|d| {
                    if j == J_MONEY {
                        d[j] >= obs[j]
                    } else {
                        d[j] <= obs[j]
                    }
                })
                .count();
            assert_eq!(
                n.share,
                cnt as f64 / draws.len() as f64,
                "share col {j} obs {obs0}"
            );
            if j == 3 {
                assert!(n.p5.is_nan() && n.p50.is_nan() && n.p95.is_nan());
            }
        }
    }
    assert_eq!(
        par_map(10, 3, |i| i * i),
        (0..10).map(|i| i * i).collect::<Vec<_>>()
    );
    assert!(par_map(0, 4, |i| i).is_empty());
}

#[test]
fn phase_prefix_is_stripped_for_the_k_of_n_key() {
    assert_eq!(strip_phase("ph250|live-gate0.33"), "live-gate0.33");
    assert_eq!(strip_phase("ph0|W10s10|stack|x"), "W10s10|stack|x");
    assert_eq!(strip_phase("phase|x"), "phase|x");
    assert_eq!(strip_phase("ph|x"), "ph|x");
    assert_eq!(strip_phase("cell"), "cell");
}

#[test]
fn flat_queue_draws_do_not_depend_on_chunk_threads_or_task_mix() {
    let (v, coins) = fixture();
    let mut r = Ref::new(&v, &coins).unwrap();
    r.set_excl(Some("UAIUSDT"));
    let one = null_draws(&r, 0.3, Mode::Episode, 40, 7, 1);
    let one_fill = null_draws(&r, 0.45, Mode::Fill, 40, 7, 1);
    let tasks = [
        DrawTask {
            r: &r,
            q: 0.3,
            mode: Mode::Episode,
        },
        DrawTask {
            r: &r,
            q: 0.45,
            mode: Mode::Fill,
        },
        DrawTask {
            r: &r,
            q: 0.3,
            mode: Mode::Episode,
        },
    ];
    for (threads, chunk) in [(1, 125), (1, 3), (4, 7), (8, 1), (3, 40), (5, 13)] {
        let o = null_draws_queue(&tasks, 40, 7, threads, chunk);
        assert_eq!(o.len(), 3);
        assert_eq!(o[0], one, "episode set, {threads} threads, chunk {chunk}");
        assert_eq!(o[1], one_fill, "fill set, {threads} threads, chunk {chunk}");
        assert_eq!(o[2], one, "repeated set, {threads} threads, chunk {chunk}");
    }
    assert!(null_draws_queue(&[], 40, 7, 4, 7).is_empty());
}

#[test]
fn null_draws_equal_python_and_do_not_depend_on_threads() {
    let (v, coins) = fixture();
    let mut r = Ref::new(&v, &coins).unwrap();
    r.set_excl(Some("UAIUSDT"));
    let ep1 = null_draws(&r, 0.3, Mode::Episode, 40, 7, 1);
    let ep4 = null_draws(&r, 0.3, Mode::Episode, 40, 7, 4);
    let ep7 = null_draws(&r, 0.3, Mode::Episode, 40, 7, 7);
    assert_eq!(ep1, ep4);
    assert_eq!(ep1, ep7);
    close_all(
        &ep1[0],
        &[
            7.3125,
            3.4000000000000004,
            1.0,
            0.0,
            12.174999999999999,
            6.637500000000001,
            -67.125,
            5.58,
        ],
        "episode draw 0",
    );
    close_all(
        &ep1[39],
        &[
            5.775,
            3.3000000000000003,
            1.0,
            0.0,
            11.04375,
            6.231250000000001,
            -38.25,
            4.0649999999999995,
        ],
        "episode draw 39",
    );
    let obs = [
        6.45,
        4.45,
        1.0,
        0.0,
        12.387500000000001,
        7.581250000000001,
        -92.625,
        6.254999999999999,
    ];
    let ns = summarise(&ep1, &obs);
    let p5: Vec<f64> = ns.iter().map(|s| s.p5).collect();
    let p50: Vec<f64> = ns.iter().map(|s| s.p50).collect();
    let p95: Vec<f64> = ns.iter().map(|s| s.p95).collect();
    close_all(
        &p5,
        &[
            3.2709375000000005,
            2.4225000000000003,
            0.0,
            0.0,
            9.54875,
            5.811562500000001,
            -95.2875,
            3.4065000000000003,
        ],
        "episode p5",
    );
    close_all(
        &p50,
        &[
            5.7375,
            3.5874999999999995,
            1.0,
            0.0,
            11.25,
            6.621875000000001,
            -69.1875,
            4.987500000000001,
        ],
        "episode p50",
    );
    close_all(
        &p95,
        &[
            8.834999999999999,
            4.425,
            1.0,
            0.0,
            12.250000000000002,
            7.28375,
            -30.22500000000001,
            6.51675,
        ],
        "episode p95",
    );
    // the share of draws at least as good: `<=` for every statistic but the money (`>=`)
    close(ns[0].share, 0.7, "episode share dd");
    close(
        ns[6].share,
        1.0 - 0.1 + share_eq(&ep1, 6, obs[6]),
        "episode share money",
    );

    let fl = null_draws(&r, 0.3, Mode::Fill, 40, 7, 3);
    close_all(
        &fl[0],
        &[
            5.425,
            5.425,
            1.0,
            0.0,
            11.631250000000001,
            7.800000000000001,
            -70.875,
            5.325,
        ],
        "fill draw 0",
    );
    close_all(
        &fl[39],
        &[
            4.75,
            4.75,
            0.0,
            0.0,
            10.450000000000001,
            7.3375,
            -91.5,
            4.545,
        ],
        "fill draw 39",
    );
    let ns = summarise(&fl, &obs);
    close_all(
        &ns.iter().map(|s| s.p5).collect::<Vec<_>>(),
        &[
            3.9,
            2.265,
            0.0,
            0.0,
            10.387187500000001,
            5.6121875,
            -108.58125,
            2.4862499999999996,
        ],
        "fill p5",
    );
    close_all(
        &ns.iter().map(|s| s.p95).collect::<Vec<_>>(),
        &[
            9.4875,
            6.132499999999999,
            1.0,
            0.0,
            12.761249999999999,
            8.147499999999999,
            -6.300000000000026,
            7.012499999999999,
        ],
        "fill p95",
    );
}

/// the share of draws with `col == v` (only to turn Python's `<=` share into the money's `>=` share in the test above)
fn share_eq(d: &[[f64; 8]], j: usize, v: f64) -> f64 {
    d.iter().filter(|x| x[j] == v).count() as f64 / d.len() as f64
}

#[test]
fn money_matched_q_and_verdict_flags() {
    // a three-cell run: the base (every fill), a cell with the losing half of the fills left out, the same cell as a different list for the guard
    let (v, _coins) = fixture();
    let dir = std::env::temp_dir().join(format!("wicknull-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut fills: Vec<f64> = Vec::new();
    let mut put = |cell: f64, f: &Fill| {
        fills.extend([
            cell,
            f64::from(f.coin),
            f.t_in,
            f.t_out,
            f.net,
            f.mfe,
            f.mae,
            f.sd,
            f.how,
            f.d,
            f.cut,
        ]);
    };
    for f in &v {
        put(0.0, f);
    }
    for f in v.iter().filter(|f| f.net >= 0.0) {
        put(1.0, f);
    }
    for f in &v {
        put(2.0, f);
    }
    let bytes: Vec<u8> = fills.iter().flat_map(|x| x.to_le_bytes()).collect();
    std::fs::write(dir.join("fills.f64"), bytes).unwrap();
    std::fs::write(dir.join("m.f64"), Vec::<u8>::new()).unwrap();
    std::fs::write(dir.join("cells.txt"), "base\nwinners\nsame\n").unwrap();
    std::fs::write(
        dir.join("coins.tsv"),
        "coin\tsym\tcapital\tcap_src\n0\tAAAUSDT\t1500\tbase\n1\tBBBUSDT\t2000\tbase\n2\tUAIUSDT\t1000\tbase\n",
    )
    .unwrap();
    let run = read_nullin(&dir, Month::DEFAULT).unwrap();
    assert_eq!(run.fills[0].len(), 180);
    let jobs = vec![
        job("0", "winners", "base", "UAIUSDT", "share", "episode,fill"),
        job("0", "winners", "base", "UAIUSDT", "money", "episode"),
        job("0", "same", "base", "@worst", "share-guard", "episode"),
        job("250", "winners", "base", "-", "share-guard", "episode"),
    ];
    let o = run_jobs(&run, &jobs, 40, 7, 3).unwrap();
    // 4 jobs: 2 + 1 + 1 + 1 modes with 8 statistics each, the guarded job writes one «no null» line
    assert_eq!(o.null_rows.len(), 8 * 2 + 8 + 1 + 8);
    let q_share: f64 = o.null_rows[0][6].parse().unwrap();
    close(q_share, 1.0 - run.fills[1].len() as f64 / 180.0, "q share");
    // the money-matched q keeps the cell's money: clip(1 - money(cell) / money(ref))
    // the base's money without the excluded coin is negative here: P5b's rule `qm = nan if money <= 0` gives no money-matched null
    let q_money: f64 = o.null_rows[16][6].parse().unwrap();
    assert!(q_money.is_nan());
    let none_row = &o.null_rows[24];
    assert_eq!(none_row[5], "none");
    // the verdict-k table counts the phases of one (cell, ref, excl, qkind, mode)
    let k = o
        .k_rows
        .iter()
        .find(|r| r[0] == "winners" && r[3] == "share-guard")
        .unwrap();
    assert_eq!(k[5], "1");
    let out = dir.join("out");
    super::run::write_null_out(&o, &out).unwrap();
    assert!(out.join("null.tsv").exists() && out.join("verdict.tsv").exists());
    run_metrics(&run, "UAIUSDT", &out).unwrap();
    let s = std::fs::read_to_string(out.join("summary.tsv")).unwrap();
    assert!(s.lines().count() == 4 && s.lines().next().unwrap().starts_with("cell\tfills"));
    std::fs::remove_dir_all(&dir).unwrap();
}

fn job(
    phase: &str,
    cell: &str,
    reference: &str,
    excl: &str,
    qkind: &str,
    modes: &str,
) -> super::io::JobSpec {
    super::io::JobSpec {
        phase: phase.into(),
        cell: cell.into(),
        reference: reference.into(),
        excl: excl.into(),
        qkind: qkind.into(),
        qcell: "-".into(),
        modes: modes
            .split(',')
            .map(|m| {
                if m == "fill" {
                    Mode::Fill
                } else {
                    Mode::Episode
                }
            })
            .collect(),
    }
}

/// `Run::absorb` (the `--walks` / `--extra` input): cells enter under `prefix + name`, coins are matched by symbol (a new symbol is appended, a known one keeps its id), a capital that differs is refused.
#[test]
fn absorb_matches_coins_by_symbol() {
    let (fills, coins) = fixture();
    let mk = |names: &[&str], coins: CoinTable, ids: &[u32]| {
        let mut run = Run {
            cells: names.iter().map(|s| (*s).to_string()).collect(),
            fills: Vec::new(),
            mtm: Vec::new(),
            coins,
            month: Month::DEFAULT,
        };
        for _ in names {
            let mut f = fills.clone();
            for x in &mut f {
                x.coin = ids[x.coin as usize];
            }
            run.fills.push(f);
            run.mtm
                .push(std::collections::HashMap::from([(ids[1], [1.0, 2.0, 3.0])]));
        }
        run
    };
    let copy = |c: &CoinTable| CoinTable {
        sym: c.sym.clone(),
        cap: c.cap.clone(),
    };
    let mut a = mk(&["x"], copy(&coins), &[0, 1, 2]);
    // the run to add knows the same three symbols in another order, plus one new symbol
    let other_coins = CoinTable {
        sym: vec![
            "UAIUSDT".into(),
            "NEWUSDT".into(),
            "BBBUSDT".into(),
            "AAAUSDT".into(),
        ],
        cap: vec![1000.0, 500.0, 2000.0, 1500.0],
    };
    let b = mk(&["x", "y"], copy(&other_coins), &[3, 2, 0]);
    a.absorb(&b, &[1], "p|").unwrap();
    assert_eq!(a.cells, ["x", "p|y"]);
    assert_eq!(a.coins.sym, ["AAAUSDT", "BBBUSDT", "UAIUSDT", "NEWUSDT"]);
    assert_eq!(a.coins.cap[3], 500.0);
    // coin 0 of the added fills is AAAUSDT (id 3 -> 0), coin 1 BBBUSDT (id 2 -> 1), coin 2 UAIUSDT (id 0 -> 2): the fills equal the fixture's
    for (x, y) in a.fills[1].iter().zip(&fills) {
        assert_eq!((x.coin, x.t_in, x.net), (y.coin, y.t_in, y.net));
    }
    assert_eq!(a.mtm[1].len(), 1);
    assert!(a.mtm[1].contains_key(&1));
    // a duplicate name and a capital that differs are refused
    assert!(a.absorb(&b, &[1], "p|").is_err());
    let mut bad = other_coins;
    bad.cap[2] = 2500.0;
    let c = mk(&["z"], bad, &[3, 2, 0]);
    assert!(a.absorb(&c, &[0], "q|").is_err());
}
