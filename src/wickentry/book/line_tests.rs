use super::*;

fn trade(coin: &str, sd: i8, t_in: i64, t_out: i64, how: u8, usd: f64) -> Trade {
    Trade {
        phase: "0".into(),
        job: "j".into(),
        coin: coin.into(),
        pos: "1".into(),
        lot: "1".into(),
        sd,
        t_in,
        t_out,
        how,
        p_in: 100.0,
        p_out: 101.0,
        filled: 100.0,
        mfe: 0.02,
        mae: -0.01,
        size: 100.0,
        planned: 5.0,
        partial: false,
        net: usd / 100.0,
        real: usd / 100.0,
        deep: usd / 100.0,
        unknown: false,
        taken: true,
    }
}

fn lot(t: Trade) -> Lot2 {
    Lot2 {
        real: t.net,
        trade: t,
        known: true,
        step: None,
    }
}

#[test]
fn a_band_holds_its_volume_and_nothing_is_no_file() {
    assert_eq!(band_of(Some(4.9e6)), "under 5M");
    assert_eq!(band_of(Some(5e6)), "5-20M");
    assert_eq!(band_of(Some(1e9)), "over 850M");
    assert_eq!(band_of(None), NO_FILE);
}

#[test]
fn the_gap_of_a_band_is_the_mean_of_its_worst_quarter() {
    let walked = [
        ("a", 0.001),
        ("a", 0.002),
        ("a", 0.003),
        ("a", 0.004),
        ("a", 0.009),
        ("b", 0.001),
        ("b", -0.001),
    ];
    let (by, all) = band_gaps(&walked);
    // two of five, one of two
    assert!((by["a"] - 0.0065).abs() < 1e-12);
    assert!((by["b"] - 0.001).abs() < 1e-12);
    // two of seven
    assert!((all - 0.0065).abs() < 1e-12);
}

#[test]
fn the_word_of_a_constant_by_the_band_of_its_difference() {
    assert_eq!(word(-30.0, -1.0, 100.0), "стоит на ней");
    assert_eq!(word(-50.0, 50.0, 100.0), "не стоит");
    assert_eq!(word(-50.1, 10.0, 100.0), "не видно");
    assert_eq!(word(1.0, 60.0, 100.0), "не видно");
}

#[test]
fn a_chain_is_one_coin_and_side_inside_ten_minutes() {
    let v = [
        trade("A", 1, 0, 1, 4, -3.0),
        trade("A", 1, 600_000, 600_001, 4, -4.0),
        trade("A", 1, 600_001, 600_002, 4, -5.0),
        trade("A", -1, 1, 2, 4, -8.0),
        trade("B", 1, 1, 2, 4, -1.0),
    ];
    let t: Vec<&Trade> = v.iter().collect();
    let (usd, lots) = worst_chain(&t);
    // the second window: -4 - 5 = -9; the first: -3 - 4 = -7
    assert!((usd + 9.0).abs() < 1e-9);
    assert_eq!(lots, 2);
}

#[test]
fn what_stood_before_an_added_fill() {
    let all = vec![
        lot(trade("A", 1, 1_000, 2_000, HOW_STOP, -5.0)),
        lot(trade("B", 1, 1_000, 2_000, 36, 1.0)),
        lot(trade("C", 1, 1_000, 90_000, 36, 1.0)),
    ];
    let at =
        |coin: &str, sd: i8, t_in: i64| before(&all, &trade(coin, sd, t_in, t_in + 1, 36, 1.0));
    assert_eq!(at("A", 1, 30_000), "added: after our own stop");
    assert_eq!(at("B", 1, 30_000), "added: after another exit");
    assert_eq!(at("C", 1, 30_000), "added: earlier lot still open");
    assert_eq!(at("A", -1, 30_000), "added: no fill before");
    assert_eq!(at("A", 1, 61_001), "added: no fill before");
}

#[test]
fn the_delay_gate_reads_entries_direction_and_the_stop() {
    let base = [
        trade("A", 1, 1, 1_000, 36, 1.0),
        trade("B", 1, 1, 2_000, HOW_STOP, -5.0),
    ];
    let mut cell = base.clone();
    cell[0].t_out = 900;
    cell[1].t_out = 2_100;
    let prints: HashMap<Key, i64> = [(key(&cell[1]), 1_900)].into();
    let d = delay_gate(&cell, &base, 250, &prints);
    assert_eq!(d.entries_differ, 0);
    assert_eq!(d.wrong_way, 1);
    assert_eq!(d.stops_checked, 1);
    // 2 100 < 1 900 + 250
    assert_eq!(d.early, 1);
    assert_eq!(d.unmoved, 0);
    let d = delay_gate(&base[..1], &base, 50, &prints);
    assert_eq!(d.entries_differ, 1);
    assert_eq!(d.unmoved, 1);
    assert_eq!(d.wrong_way, 0);
}

#[test]
fn the_stop_print_is_the_first_at_the_level_from_the_fill() {
    let t = [10, 20, 30, 40];
    let p = [99.5, 99.5, 99.0, 98.0];
    assert_eq!(stop_print(&t, &p, 10, 100.0, 1.0, 1.0), Some(30));
    // a print of the fill's own millisecond counts
    assert_eq!(stop_print(&t, &[99.0; 4], 10, 100.0, 1.0, 1.0), Some(10));
    assert_eq!(stop_print(&t, &p, 10, 100.0, -1.0, 1.0), None);
}

#[test]
fn the_bounce_mark_is_read_up_to_the_bounce_print() {
    // the reference is a second before the blow; the deepest print after the bounce is not read
    let t = [0, 1_000, 1_100, 1_200, 1_300];
    let p = [100.0, 95.0, 94.0, 96.0, 90.0];
    let s = Sent4 {
        t_blow: 1_000,
        t_bounce: 1_200,
    };
    let got = bounce_mark(&t, &p, &s, 1.0);
    assert!((got.unwrap_or(0.0) - 6.0).abs() < 1e-9);
    let missing = Sent4 { t_blow: 999, ..s };
    assert!(bounce_mark(&t, &p, &missing, 1.0).is_none());
}

#[test]
fn a_day_without_a_trade_is_a_return_of_nothing() {
    let day = DAY_MS;
    let booked = [(day, 5.0), (day + 1, 5.0)];
    assert_eq!(daily_returns(&booked, (0, 2)), vec![0.0, 0.02, 0.0]);
    assert!(sharpe(&[0.0, 0.0]).is_nan());
}

#[test]
fn a_dollar_column_has_its_percent_beside() {
    let mut l = Line::new();
    put(&mut l, "cell", "M0");
    num(&mut l, "usd", 25.0);
    num(&mut l, "diff_usd", f64::NAN);
    let mut lines = vec![l];
    percent(&mut lines);
    let names: Vec<&str> = lines[0].iter().map(|c| c.0.as_str()).collect();
    assert_eq!(
        names,
        ["cell", "usd", "usd_pct", "diff_usd", "diff_usd_pct"]
    );
    assert_eq!(lines[0][4].1, "-");
    assert_eq!(lines[0][2].1, "5.0000");
}

#[test]
fn a_settlement_print_off_the_grid_does_not_make_the_step_finer() {
    // a day on a step of 0.00001, one settlement print off it
    let mut day: Vec<i64> = (0..100).map(|k| 2_000_000 + 1_000 * k).collect();
    day.push(2_000_100);
    let step = day_step(&day).unwrap_or(0.0);
    assert!((step - 1e-5).abs() < 1e-12);
    assert!((crate::wickwalk::tape::tick_of(&day) - 1e-6).abs() < 1e-12);
    // 0.05 % of the entry price exactly is not coarse
    assert!(step_over(step, 0.02) <= COARSE_STEP);
    assert!(step_over(step, 0.019) > COARSE_STEP);
    assert_eq!(day_step(&[]), None);
}
