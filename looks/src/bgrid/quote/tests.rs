//! The stored sends of an order, the print that fills one and the flights of a crossed list, on made-up rows: our short sells at 100.

use super::*;

fn order(dropped: Option<&str>) -> Order {
    Order {
        coin: "AAAUSDT".to_string(),
        sd: -1,
        t_blow: 900,
        t_order: 1_000,
        t_gone: 5_000,
        gone: "filled".to_string(),
        price: 100.0,
        dropped: dropped.map(str::to_string),
    }
}

#[test]
fn the_sends_are_the_dropped_pieces_and_the_one_that_stayed() {
    let o = order(Some("2;r,900,904,908,99.0,99.0;r,920,924,928,99.5,99.5"));
    let got: Vec<(i64, f64)> = sends(&o)
        .unwrap()
        .iter()
        .map(|s| (s.arrive, s.price))
        .collect();
    assert_eq!(got, [(904, 99.0), (924, 99.5), (1_000, 100.0)]);
    assert!(sends(&order(Some("1;r,900,x,908,99.0,99.0"))).is_err());
    let none = sends(&order(None)).err().unwrap().to_string();
    assert!(none.contains("`dropped`"), "{none}");
}

#[test]
fn a_print_fills_a_send_by_going_beyond_it_inside_the_window() {
    let c = Case {
        o: order(None),
        sends: Vec::new(),
        step: 0.01,
        from: 0,
        to: 5_000,
    };
    // beyond at the arrival itself, then at our price, then beyond
    let pr = Prints {
        p: vec![(1_000, 101.0), (1_010, 100.0), (1_020, 100.5)],
        hit: vec![false; 3],
    };
    assert_eq!(filled(&c, &pr, 100.0, 1_000, 1_030), Some(1_020));
    assert_eq!(filled(&c, &pr, 100.0, 1_000, 1_020), None);
}

#[test]
fn the_list_takes_its_flights_from_the_cells_that_sent_so_live_s_copy_need_not_be_in_the_run() {
    let dir = std::env::temp_dir().join(format!("tk1125-flights-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("cells.tsv"),
        "cell\tbase\n2504\ta;bf=4;bx=4\n9108\ta;bo=-0.05;bf=8;bx=4\n",
    )
    .unwrap();
    // `--cell` puts live's 3404 first: no sends, and no row in the run
    let got = flights_of(&dir, &[(3404, false), (2504, true), (9108, true)]);
    assert_eq!(got.unwrap().into_iter().collect::<Vec<_>>(), [4, 8]);
    assert!(flights_of(&dir, &[(3404, true)]).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}
