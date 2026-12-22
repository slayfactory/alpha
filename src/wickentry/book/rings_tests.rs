//! `book rings` on hand fills, one rule each; every number is worked out by hand. One grid, one 3-day block: a band is the sum itself.
//! Every lot is 500 $, so 100 bps of net are 5 $.

use super::super::super::super::read::ORIGIN_MS;
use super::*;

const T0: i64 = ORIGIN_MS;
const NAMES: [(u32, &str); 6] = [
    (11, "q-be4-w500"),
    (12, "q-be4-w1000"),
    (13, "q-be4-w2000"),
    (14, "q-be4-w5000"),
    (58, "q-be3-w1000-bb2"),
    (56, "q-be2.5-w1000-bb2"),
];

/// (cell, coin, sd, t_in from `T0` ms, net bps, how, blow %, the largest move in 1 s %)
type Lot1 = (u32, &'static str, i8, i64, f64, u8, f64, f64);

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// `no_order` names a coin whose fills have no order.
fn tape(name: &str, lots: &[Lot1], no_order: &str) -> Dir {
    let dir = std::env::temp_dir().join(format!("rings-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut fills = String::from(
        "cell\tphase\tjob\tcoin\tpos\tlot\tsd\trung\tt_in_ms\tp_in\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps\n",
    );
    let mut orders =
        String::from("cell\tphase\tjob\tcoin\tsd\tt_gone_ms\tgone\tprice\tblow_pct\tmax1s_pct\n");
    for (pos, &(cell, coin, sd, t_in, bps, how, blow, max1s)) in lots.iter().enumerate() {
        let t = T0 + t_in;
        // a netting leg leaves at the moment of its fill
        let out = if how == 21 && bps == 0.0 { t } else { t + 1000 };
        let usd = bps * 500.0 * 1e-4;
        fills += &format!("{cell}\t0\tj\t{coin}\t{pos}\t1\t{sd}\t100\t{t}\t2.0\t{out}\t2.0\t{how}\t{bps}\t{usd}\t300\t-100\n");
        if coin != no_order {
            orders += &format!("{cell}\t0\tj\t{coin}\t{sd}\t{t}\tfilled\t2.0\t{blow}\t{max1s}\n");
        }
    }
    let mut names = String::from("cell\tname\tbase\ttwin\n");
    for (id, n) in NAMES {
        names += &format!("{id}\t{n}\t12\t-\n");
    }
    std::fs::write(dir.join("fills.tsv"), fills).unwrap();
    std::fs::write(dir.join("blow-orders.tsv"), orders).unwrap();
    std::fs::write(dir.join("names"), names).unwrap();
    Dir(dir)
}

fn run_on(dir: &Dir, walk: Vec<PathBuf>) {
    run(&Args {
        runs: vec![dir.0.clone()],
        names: dir.0.join("names"),
        walk,
        gap: 0.17,
        gap_slow: 0.30,
        out: dir.0.join("out"),
        draws: 50,
        seed: 1,
        threads: 2,
    })
    .unwrap();
}

fn read(dir: &Dir, file: &str) -> Vec<HashMap<String, String>> {
    let text = std::fs::read_to_string(dir.0.join("out").join(file)).unwrap();
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    lines
        .map(|l| {
            head.iter()
                .zip(l.split('\t'))
                .map(|(k, v)| ((*k).to_string(), v.to_string()))
                .collect()
        })
        .collect()
}

fn row<'a>(
    rows: &'a [HashMap<String, String>],
    want: &[(&str, &str)],
) -> &'a HashMap<String, String> {
    rows.iter()
        .find(|r| {
            want.iter()
                .all(|(k, v)| r.get(*k).map(String::as_str) == Some(*v))
        })
        .unwrap_or_else(|| panic!("no row {want:?}"))
}

fn at(r: &HashMap<String, String>, column: &str) -> f64 {
    r[column].parse().unwrap()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-3, "{a} != {b}");
}

/// The centre filled AAA short at 0. The neighbour's AAA short 60 s later is the centre's trade, 60.001 s later its own; the long at 0 is
/// own (the other side).
#[test]
fn own_is_no_centre_fill_on_coin_side_and_grid_within_a_minute() {
    let dir = tape(
        "own",
        &[
            (12, "AAA", -1, 0, 100.0, 30, 5.0, 5.0),
            (11, "AAA", -1, 60_000, 100.0, 30, 4.0, 4.0),
            (11, "AAA", -1, 160_000, 100.0, 30, 4.0, 4.0),
            (11, "AAA", 1, 0, 100.0, 30, 4.0, 4.0),
            (12, "BBB", -1, 200_000, 100.0, 30, 4.0, 4.0),
            (11, "BBB", -1, 260_001, 100.0, 30, 4.0, 4.0),
        ],
        "-",
    );
    run_on(&dir, Vec::new());
    let own = read(&dir, "own.tsv");
    let of = |side: &str| {
        at(
            row(
                &own,
                &[("table", "main1_own"), ("price", "model"), ("side", side)],
            ),
            "trades",
        )
    };
    close(of("short"), 2.0);
    close(of("long"), 1.0);
}

/// One trade seen by two neighbours counts once, in the cell nearer to the centre (the smaller window at the same distance: w500).
#[test]
fn the_same_trade_of_two_neighbours_counts_once_in_the_nearer_cell() {
    let dir = tape(
        "dedup",
        &[
            (58, "CCC", -1, 100_000, 100.0, 30, 3.0, 3.0),
            (11, "CCC", -1, 130_000, 200.0, 30, 4.0, 4.0),
        ],
        "-",
    );
    run_on(&dir, Vec::new());
    let hand = read(&dir, "hand.tsv");
    assert_eq!(hand.len(), 1);
    assert_eq!(hand[0]["cell"], "11");
    let own = read(&dir, "own.tsv");
    let union = row(
        &own,
        &[("table", "main1_own"), ("price", "model"), ("side", "all")],
    );
    close(at(union, "usd"), 10.0);
    // before dedup each neighbour keeps its own
    let before = row(
        &own,
        &[
            ("row", "q-be3-w1000-bb2"),
            ("price", "model"),
            ("side", "all"),
        ],
    );
    close(at(before, "trades"), 1.0);
}

/// Slow is under 4 % within a second (4.0 is not); lost is a centre fill the longer window has nothing near.
#[test]
fn slow_fills_and_the_centres_lost_trades() {
    let dir = tape(
        "slow",
        &[
            (12, "DDD", -1, 0, 100.0, 30, 5.0, 5.0),
            (12, "EEE", -1, 5_000, 200.0, 30, 5.0, 5.0),
            (13, "EEE", -1, 10_000, 100.0, 30, 4.0, 4.0),
            (13, "FFF", -1, 500_000, -100.0, 30, 4.0, 3.99),
        ],
        "-",
    );
    run_on(&dir, Vec::new());
    let slow = read(&dir, "slow.tsv");
    let want = |table: &str| {
        row(
            &slow,
            &[
                ("table", table),
                ("row", "q-be4-w2000"),
                ("price", "model"),
                ("side", "short"),
            ],
        )
    };
    close(at(want("main2_slow"), "trades"), 1.0);
    close(at(want("main2_slow"), "usd"), -5.0);
    close(at(want("main2_centre_lost"), "trades"), 1.0);
    close(at(want("main2_centre_lost"), "usd"), 5.0);
}

#[test]
fn a_ring_holds_its_lower_edge() {
    let got: Vec<Option<&str>> = [2.4999, 2.5, 2.9999, 3.0, 4.0, 5.0, 6.0, 7.9999, 8.0, 50.0]
        .into_iter()
        .map(ring)
        .collect();
    assert_eq!(
        got,
        [
            None,
            Some("[2.5,3)"),
            Some("[2.5,3)"),
            Some("[3,4)"),
            Some("[4,5)"),
            Some("[5,6)"),
            Some("[6,8)"),
            Some("[6,8)"),
            Some("[8,..)"),
            Some("[8,..)")
        ]
    );
}

/// A trade of the 5 s cell belongs to the shortest 4 % window that has it.
#[test]
fn a_time_ring_is_the_shortest_window_with_the_trade() {
    let dir = tape(
        "time",
        &[
            (14, "GGG", -1, 0, 100.0, 30, 4.0, 4.0),
            (13, "GGG", -1, 30_000, 100.0, 30, 4.0, 4.0),
            (12, "GGG", -1, 61_000, 100.0, 30, 4.0, 4.0),
            (14, "HHH", -1, 10_000, 100.0, 30, 4.0, 1.0),
        ],
        "-",
    );
    run_on(&dir, Vec::new());
    let rings = read(&dir, "rings.tsv");
    let of = |w: &str| {
        at(
            row(
                &rings,
                &[
                    ("table", "ring_time_4pct"),
                    ("row", w),
                    ("price", "model"),
                    ("side", "all"),
                ],
            ),
            "trades",
        )
    };
    close(of("w1000"), 0.0);
    close(of("w2000"), 1.0);
    close(of("w5000"), 1.0);
}

/// A fill without an order and an order with two fills are listed; a netting leg without money is in no table.
#[test]
fn join_misses_are_counted_and_listed() {
    let dir = tape(
        "join",
        &[
            (12, "III", -1, 0, 100.0, 30, 4.0, 4.0),
            (12, "III", -1, 0, 100.0, 30, 4.0, 4.0),
            (12, "JJJ", -1, 5_000, 100.0, 30, 4.0, 4.0),
            (12, "KKK", -1, 9_000, 0.0, 21, 4.0, 4.0),
            (12, "LLL", -1, 9_000, 100.0, 30, 3.0, 3.0),
        ],
        "JJJ",
    );
    run_on(&dir, Vec::new());
    let gates = read(&dir, "gates.tsv");
    let g = row(&gates, &[("name", "q-be4-w1000")]);
    assert_eq!(
        [
            &g["lots"],
            &g["phantom_legs"],
            &g["no_order"],
            &g["orders_two_fills"],
            &g["d_blow_below_cell"]
        ],
        ["4", "1", "1", "1", "1"]
    );
    let bad: Vec<String> = read(&dir, "join.tsv")
        .iter()
        .map(|r| format!("{}:{}", r["what"], r["coin"]))
        .collect();
    assert_eq!(bad, ["order with two fills:III", "no order:JJJ"]);
}

/// Model minus the gap: 0.17 $ a fast trade, 0.30 $ a slow one; the walk's price where it has one.
#[test]
fn the_gap_by_the_speed_of_the_blow_and_the_walk_where_it_is_known() {
    let dir = tape(
        "gap",
        &[
            (12, "MMM", -1, 0, 100.0, 30, 5.0, 5.0),
            (12, "NNN", -1, 5_000, 100.0, 30, 4.0, 3.5),
        ],
        "-",
    );
    let walk = dir.0.join("walk.tsv");
    std::fs::write(
        &walk,
        "cell\tphase\tjob\tcoin\tpos\tlot\tstatus\treal_net_bps\n12\t0\tj\tMMM\t0\t1\twalked\t60\n12\t0\tj\tNNN\t1\t1\tno_answer\t\n",
    )
    .unwrap();
    run_on(&dir, vec![walk]);
    let five = read(&dir, "five.tsv");
    let of = |price: &str| {
        row(
            &five,
            &[("table", "centre_all"), ("price", price), ("side", "all")],
        )
    };
    close(at(of("model"), "usd"), 10.0);
    close(at(of("gap"), "usd"), 10.0 - 0.17 - 0.30);
    close(at(of("real"), "usd"), 3.0 + 5.0 - 0.30);
    close(at(of("real"), "known_pct"), 50.0);
}

/// The direct neighbours of a 2 % row look at 2 % rows, the 4 % row standing for the scaled bounce too.
#[test]
fn neighbours_are_one_step_under_the_same_bounce() {
    let spots: Vec<Spot> = [
        "q-be3-w1000-bb2",
        "q-be3-w1000",
        "q-be3-w500-bb2",
        "q-be4-w1000",
        "q-be2.5-w1000-bb2",
        "q-be2.5-w1000",
    ]
    .iter()
    .enumerate()
    .map(|(i, n)| spot(u32::try_from(i).unwrap(), n).unwrap())
    .collect();
    let of = |name: &str| {
        let me = spots.iter().find(|s| s.name == name).unwrap();
        neighbours_of(&spots, me)
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        of("q-be3-w1000-bb2"),
        ["q-be2.5-w1000-bb2", "q-be4-w1000", "q-be3-w500-bb2"]
    );
    assert_eq!(of("q-be3-w1000"), ["q-be2.5-w1000", "q-be4-w1000"]);
    assert_eq!(of("q-be4-w1000"), ["q-be3-w1000-bb2"]);
}
