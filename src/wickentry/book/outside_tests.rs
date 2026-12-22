use super::*;

fn order(t_order: i64, t_gone: i64, filled: bool, coin: &str) -> Order {
    Order {
        cell: 12,
        phase: "0".into(),
        job: "j".into(),
        coin: coin.into(),
        sd: 1,
        stamp: Stamp {
            t_blow: t_order - 60,
            t_bounce: t_order - 50,
            t_order,
            ref_p: 100.0,
        },
        t_gone,
        filled,
        wave: false,
        price: 95.0,
        max1s: 6.0,
    }
}

/// The first order sent holds the deposit until it is cancelled or its lot is closed; a later one that fills first is refused.
#[test]
fn the_first_order_sent_takes_the_deposit_until_it_is_gone_or_its_lot_closed() {
    // A sent at 100, filled at 300, closed at 900; B sent at 200, filled at 250 (first fill, refused); C sent at 600 while A's lot is open
    // (refused); D sent at 900, cancelled at 950; E sent at 960
    let all = [
        order(100, 300, true, "A"),
        order(200, 250, true, "B"),
        order(600, 700, false, "C"),
        order(900, 950, false, "D"),
        order(960, 990, true, "E"),
    ];
    let of: Vec<&Order> = all.iter().collect();
    let closed: HashMap<_, _> = [("A", 300, 900), ("B", 250, 400), ("E", 990, 1200)]
        .into_iter()
        .map(|(c, t_in, t_out)| {
            (
                (
                    12_u32,
                    "0".to_string(),
                    "j".to_string(),
                    c.to_string(),
                    t_in,
                ),
                t_out,
            )
        })
        .collect();
    let (taken, count) = by_order(&of, &closed);
    let mut coins: Vec<&str> = taken.iter().map(|x| x.2.as_str()).collect();
    coins.sort_unstable();
    assert_eq!(coins, vec!["A", "E"]);
    assert_eq!(
        count,
        Standing {
            sent: 5,
            taken: 3,
            most: 2,
            together: 1
        }
    );
}

/// The entry before any $: what traded after the fill at our price and beyond against what stood before us plus our lot.
#[test]
fn a_fill_with_less_traded_than_stood_before_us_and_our_lot_is_thin() {
    let t = [0, 1_000, 1_200, 1_500, 2_000, 2_001];
    let p = [96.0, 95.0, 94.0, 96.0, 95.0, 94.0];
    let usd = [10.0, 100.0, 200.0, 400.0, 800.0, 1_600.0];
    // from 1 000 to 2 000 inclusive, at 95 and under
    assert!((traded(&t, &p, &usd, 1_000, 95.0, 1.0) - 1_100.0).abs() < 1e-9);
    assert!((traded(&t, &p, &usd, 1_000, 95.0, -1.0) - 1_300.0).abs() < 1e-9);
    let e = |rest, traded| Entry {
        rest: Some(rest),
        traded: Some(traded),
        near: Some(1_000.0),
        lot: 500.0,
        step: Some(0.001),
    };
    assert_eq!(e(700.0, 1_100.0).thin(), Some(true));
    assert_eq!(e(600.0, 1_100.0).thin(), Some(false));
    let line = entry_line(&[e(700.0, 1_100.0), e(600.0, 1_100.0)]);
    let value = |name: &str| {
        line.iter()
            .find(|c| c.0 == name)
            .map(|c| c.1.clone())
            .unwrap_or_default()
    };
    assert_eq!(value("c_thin_pct"), "50.0000");
    assert_eq!(value("d_lot_over_near_median"), "0.5000");
    assert_eq!(value("e_step_over_price_pct_median"), "0.1000");
}

/// A buy: the price passed while the order for an earlier bounce was in flight.
#[test]
fn a_price_passed_in_flight_is_counted() {
    // ref, blow, bounce of 2 %, the extreme broken 20 ms later, a new bounce
    let t = [0, 500, 600, 620, 700];
    let p = [100.0, 95.0, 97.0, 94.0, 96.0];
    assert!(passed(&t, &p, 0, 1, 750, 1.0));
    // broken 60 ms after the bounce: the order had arrived, that is a fill, not a pass in flight
    let late = [0, 500, 600, 660, 700];
    assert!(!passed(&late, &p, 0, 1, 750, 1.0));
}

/// MAIN 2: the difference is after the exit less at the exit, and the pairs that read one book row are counted and also left out.
#[test]
fn the_sale_after_the_exit_counts_the_pairs_of_one_row() {
    let ctx = Ctx {
        grids: 2.0,
        first: 0,
        blocks: 1,
        draws: 10,
        seed: 1,
    };
    let pair = |at, after, same_row| Pair {
        t_in: 0,
        at,
        after,
        same_row,
    };
    let line = main2_line(&ctx, 4, &[pair(-5.0, -4.0, false), pair(-6.0, -6.0, true)]);
    let value = |name: &str| {
        line.iter()
            .find(|c| c.0 == name)
            .map(|c| c.1.clone())
            .unwrap_or_default()
    };
    assert_eq!(value("lots"), "2.0000");
    assert_eq!(value("known_pct"), "50.0000");
    assert_eq!(value("same_row"), "0.5000");
    assert_eq!(value("diff_usd"), "0.5000");
    assert_eq!(value("diff_usd_without_same_row"), "0.5000");
    assert_eq!(value("mean_at_exit"), "-5.5000");
    assert_eq!(value("worst_after"), "-6.0000");
}

/// A day of the store by hand: the prints at `secs` of the day, all at one price.
fn store_day(dir: &Path, sym: &str, d: i64, secs: &[u32]) {
    let ticks: Vec<crate::breakout::tick::Tick> = secs
        .iter()
        .map(|&s| crate::breakout::tick::Tick::new(100_000_000, s * 1_000, false))
        .collect();
    let raw = crate::breakout::store::encode(&ticks).unwrap();
    // one quantity a print
    let qraw = vec![1_u8; secs.len()];
    let a = zstd::bulk::compress(&raw, 3).unwrap();
    let q = zstd::bulk::compress(&qraw, 3).unwrap();
    let mut file = vec![0_u8; 96];
    let size = |v: &[u8]| u32::try_from(v.len()).unwrap().to_le_bytes();
    let n = u32::try_from(secs.len()).unwrap().to_le_bytes();
    for (at, x) in [
        (0, b"TK42".to_vec()),
        (
            4,
            crate::breakout::store::STORE_VERSION.to_le_bytes().to_vec(),
        ),
        (28, n.to_vec()),
        (64, size(&raw).to_vec()),
        (68, size(&a).to_vec()),
        (76, 3_u32.to_le_bytes().to_vec()),
        (80, 10_u64.to_le_bytes().to_vec()),
        (88, size(&qraw).to_vec()),
        (92, size(&q).to_vec()),
    ] {
        for (slot, byte) in file.iter_mut().skip(at).zip(x) {
            *slot = byte;
        }
    }
    file.extend(a);
    file.extend(q);
    let coin = dir.join(sym);
    std::fs::create_dir_all(&coin).unwrap();
    let date = crate::breakout::xgrid::xcols::date_of_day(d);
    std::fs::write(coin.join(format!("{sym}-{date}.tk")), file).unwrap();
}

/// The last day of a tape keeps its marks: a next day that is not in the store takes nothing from the day.
#[test]
fn a_missing_next_day_leaves_the_day_readable() {
    let dir = tempfile::tempdir().unwrap();
    let d = 20_727;
    store_day(dir.path(), "AAA", d, &[10, 20]);
    let mut tape = CoinTape::with_last_day(dir.path(), "AAA", d + 5);
    let (t, p, usd, ok) = day_tape(&mut tape, d);
    assert!(ok);
    assert_eq!(t, vec![d * DAY_MS + 10_000, d * DAY_MS + 20_000]);
    assert_eq!((p.len(), usd.len()), (2, 2));
    // the next day, where there is one, adds its first ten minutes
    store_day(dir.path(), "AAA", d + 1, &[5, 3_600]);
    let mut tape = CoinTape::with_last_day(dir.path(), "AAA", d + 5);
    assert_eq!(day_tape(&mut tape, d).0.len(), 3);
    // a day that is not there is not whole
    assert!(!day_tape(&mut tape, d + 3).3);
}
