use super::*;

const BASE: u32 = 1700;

fn lot(coin: &str, t_in: i64, t_out: i64, size: f64) -> Lot {
    Lot {
        cell: BASE,
        coin: coin.into(),
        sd: -1,
        t_in,
        t_out,
        size,
        p_in: 1.0,
        ..Lot::default()
    }
}

#[test]
fn a_deposit_takes_the_lots_that_find_room_grid_by_grid() {
    let a = lot("A", 10, 100, 400.0);
    let b = lot("B", 20, 30, 200.0);
    let c = lot("C", 30, 40, 100.0);
    let d = lot("D", 100, 110, 500.0);
    let mut e = lot("E", 15, 20, 500.0);
    e.phase = 250;
    let got: Vec<&str> = grant(&[&d, &c, &b, &a, &e])
        .iter()
        .map(|l| l.coin.as_str())
        .collect();
    assert_eq!(got, ["A", "C", "D", "E"]);
}

/// The charge of an exit without a book comes from the pool's walked lots, not from the run's own: cell 1504's gap is 10 bps, the
/// run's own walked lot (cell 3404) lost 1 000 bps by the book against the model.
#[test]
fn an_exit_without_a_book_is_charged_from_the_pool_and_not_from_the_runs_own_lots() {
    let dir = tempfile::tempdir().unwrap();
    let say = |name: &str, head: &str, rows: &[&str]| {
        let text: String = std::iter::once(head)
            .chain(rows.iter().copied())
            .map(|r| r.replace(' ', "\t") + "\n")
            .collect();
        std::fs::write(dir.path().join(name), text).unwrap();
    };
    // AAA of cell 1504 walked (gap 10); AAA and BBB of 3404, the first walked (gap 1 000), the second without a book
    say(
        "walk.tsv",
        "cell phase job coin sd t_in_ms p_in t_out_ms notional_usd status pos real_px real_net_bps net_bps own_px after_px",
        &[
            "1504 0 j AAA 1 86400500 1.0 86401000 100 walked 1 1.0 90 100 - -",
            "3404 0 j AAA 1 86400500 1.0 86401000 100 walked 1 1.0 -900 100 - -",
            "3404 0 j BBB 1 86400600 1.0 86401000 100 no_book 1 - - 100 - -",
        ],
    );
    say(
        "blow-orders.tsv",
        "cell phase job coin sd t_gone_ms gone t_blow_ms t_order_ms blow_pct ref_price extreme",
        &[
            "1504 0 j AAA 1 86400500 filled 86400400 86400450 5 1.0 0.95",
            "3404 0 j AAA 1 86400500 filled 86400400 86400450 5 1.0 0.95",
            "3404 0 j BBB 1 86400600 filled 86400400 86400450 5 1.0 0.95",
        ],
    );
    say(
        "rr-lots.tsv",
        "cell phase job coin sd t_in_ms mfe_r mae_r pos",
        &[
            "1504 0 j AAA 1 86400500 1 1 1",
            "3404 0 j AAA 1 86400500 1 1 1",
            "3404 0 j BBB 1 86400600 1 1 1",
        ],
    );
    say("cells.tsv", "cell name", &["1504 a", "3404 b"]);
    say(
        "days.tsv",
        "sym day usd step_e8",
        &["AAA 0 1000000 1", "BBB 0 1000000 1"],
    );
    let runs = [dir.path().to_path_buf()];
    let (walk, days) = (dir.path().join("walk.tsv"), dir.path().join("days.tsv"));
    let pool = Pool {
        runs: runs.to_vec(),
        walk: walk.clone(),
        cell: 1504,
    };
    let bbb = |pool: Option<&Pool>| {
        load_charged(&runs, &walk, &days, pool)
            .unwrap()
            .into_iter()
            .find(|l| l.cell == 3404 && l.coin == "BBB")
            .unwrap()
    };
    assert!((bbb(Some(&pool)).own_bps - 90.0).abs() < 1e-9);
    assert!((bbb(None).own_bps - 100.0).abs() < 1e-9);
}

/// R5: a lot without a book takes the charge of all bands together where its coin has no volume for the day before, or where its
/// band holds fewer than 20 walked lots; a band of 20 keeps its own.
#[test]
fn an_unknown_volume_or_a_thin_band_takes_the_charge_of_all_bands() {
    let dir = tempfile::tempdir().unwrap();
    let say = |name: &str, head: &str, rows: &[String]| {
        let text: String = std::iter::once(head.to_string())
            .chain(rows.iter().cloned())
            .map(|r| r.replace(' ', "\t") + "\n")
            .collect();
        std::fs::write(dir.path().join(name), text).unwrap();
    };
    // (coin, t_in, walked net; the model's net is 100): FAT has 20 walked lots of gap 10, THIN one of gap 4, NEW (no volume)
    // one of gap 0, BIG eight of gap 1 000; the three `no_book` lots are one of each of the first three coins
    let mut lots: Vec<(&str, i64, Option<i64>)> = Vec::new();
    lots.extend((0..20).map(|i| ("FAT", 86_400_500 + i, Some(90))));
    lots.extend((0..8).map(|i| ("BIG", 86_400_600 + i, Some(-900))));
    lots.push(("THIN", 86_400_700, Some(96)));
    lots.push(("NEW", 86_400_800, Some(100)));
    lots.extend([
        ("FAT", 86_400_900, None),
        ("THIN", 86_400_901, None),
        ("NEW", 86_400_902, None),
    ]);
    let walk: Vec<String> = lots
        .iter()
        .map(|(c, t, w)| match w {
            Some(w) => format!("1504 0 j {c} 1 {t} 1.0 86401000 100 walked 1 1.0 {w} 100 - -"),
            None => format!("1504 0 j {c} 1 {t} 1.0 86401000 100 no_book 1 - - 100 - -"),
        })
        .collect();
    say(
        "walk.tsv",
        "cell phase job coin sd t_in_ms p_in t_out_ms notional_usd status pos real_px real_net_bps net_bps own_px after_px",
        &walk,
    );
    let orders: Vec<String> = lots
        .iter()
        .map(|(c, t, _)| format!("1504 0 j {c} 1 {t} filled 86400400 86400450 5 1.0 0.95"))
        .collect();
    say(
        "blow-orders.tsv",
        "cell phase job coin sd t_gone_ms gone t_blow_ms t_order_ms blow_pct ref_price extreme",
        &orders,
    );
    let risks: Vec<String> = lots
        .iter()
        .map(|(c, t, _)| format!("1504 0 j {c} 1 {t} 1 1 1"))
        .collect();
    say(
        "rr-lots.tsv",
        "cell phase job coin sd t_in_ms mfe_r mae_r pos",
        &risks,
    );
    say("cells.tsv", "cell name", &["1504 a".to_string()]);
    // day 0 $: FAT and THIN in two bands, BIG in a third, NEW has none
    say(
        "days.tsv",
        "sym day usd step_e8",
        &[
            "FAT 0 1000000 1".to_string(),
            "THIN 0 10000000 1".to_string(),
            "BIG 0 30000000 1".to_string(),
        ],
    );
    let runs = [dir.path().to_path_buf()];
    let (walk, days) = (dir.path().join("walk.tsv"), dir.path().join("days.tsv"));
    let lots = load_on_base(&runs, &walk, &days, 1504, None).unwrap();
    let charged = |coin: &str| {
        lots.iter()
            .find(|l| l.coin == coin && l.unknown)
            .unwrap()
            .own_bps
    };
    // all bands: 30 gaps, the worst quarter is 8 of them, all 1 000
    assert!((charged("FAT") - 90.0).abs() < 1e-9);
    assert!((charged("THIN") - -900.0).abs() < 1e-9);
    assert!((charged("NEW") - -900.0).abs() < 1e-9);
}

#[test]
fn the_parts_of_a_position_are_one_lot() {
    let mut a = lot("A", 10, 20, 100.0);
    let mut b = lot("A", 10, 30, 300.0);
    (a.own_bps, b.own_bps) = (40.0, -20.0);
    let got = merged([(1, a), (1, b)]);
    assert_eq!(got.len(), 1);
    assert!((got[0].own_bps * got[0].size * 1e-4 + 0.2).abs() < 1e-12);
    assert_eq!(
        (got[0].t_out, got[0].size.to_bits()),
        (30, 400.0f64.to_bits())
    );
}
