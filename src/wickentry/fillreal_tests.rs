//! Tests of the fill realism (TK-1125): which prints can fill which order, the half-open windows, ours by Hall's rule, the ratio, the minute bins, the events of a lot and the fills reader.

use super::fillreal::*;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn ev(t: i64, pe8: i64, buy: bool, maker: bool, usd: f64) -> Ev {
    Ev {
        lot: 0,
        exit: false,
        t,
        pe8,
        buy,
        maker,
        usd,
    }
}

#[test]
fn the_aggressor_and_the_price_of_each_role() {
    // our maker buy at 100: a sell (bm) at 100 or lower fills it; a buy print never does
    let mb = ev(0, 100, true, true, 1.0);
    assert!(matches(&mb, 100, true));
    assert!(matches(&mb, 99, true));
    assert!(!matches(&mb, 101, true));
    assert!(!matches(&mb, 99, false));
    // our maker sell at 100: a buy (not bm) at 100 or higher
    let ms = ev(0, 100, false, true, 1.0);
    assert!(matches(&ms, 101, false));
    assert!(!matches(&ms, 99, false));
    assert!(!matches(&ms, 101, true));
    // our taker buy at 100: the other buyers' prints (not bm) at 100 or lower
    let tb = ev(0, 100, true, false, 1.0);
    assert!(matches(&tb, 100, false));
    assert!(!matches(&tb, 100, true));
    assert!(!matches(&tb, 101, false));
    // our taker sell at 100: the other sellers' prints (bm) at 100 or higher
    let ts = ev(0, 100, false, false, 1.0);
    assert!(matches(&ts, 100, true));
    assert!(!matches(&ts, 99, true));
    assert!(!matches(&ts, 100, false));
}

#[test]
fn the_windows_are_half_open_around_the_fill() {
    let e = ev(1_000_000, 100, true, true, 500.0);
    // prints: before the 5m window, at its start, 31 s before, at the fill ms, 999 ms after, 1 s after, 29.999 s after, at the 5m end
    let t = [
        849_999, 850_000, 969_000, 1_000_000, 1_000_999, 1_001_000, 1_029_999, 1_150_000,
    ];
    let pe8 = [100; 8];
    let usd = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0];
    let bm = [true; 8];
    let (pob, all) = market(&e, &t, &pe8, &usd, &bm);
    assert!(close(pob[0], 8.0), "ms {}", pob[0]);
    assert!(close(pob[1], 24.0), "fill {}", pob[1]);
    assert!(close(pob[2], 8.0 + 16.0 + 32.0 + 64.0), "1m {}", pob[2]);
    assert!(
        close(pob[3], 2.0 + 4.0 + 8.0 + 16.0 + 32.0 + 64.0),
        "5m {}",
        pob[3]
    );
    assert!(close(all[3], pob[3]));
    // the same prints of the wrong aggressor count in `all` only
    let (pob, all) = market(&e, &t, &pe8, &usd, &[false; 8]);
    assert!(close(pob[3], 0.0));
    assert!(close(all[1], 24.0));
}

#[test]
fn ours_counts_the_same_group_at_our_price_or_deeper() {
    // a buy ladder: lots at 100, 99, 98 on one print; another buy at 100 two seconds later
    let evs = vec![
        ev(10_000, 100, true, true, 500.0),
        ev(10_000, 99, true, true, 500.0),
        ev(10_000, 98, true, true, 500.0),
        ev(12_000, 100, true, true, 500.0),
    ];
    let o = ours(&evs, &[vec![0, 1, 2, 3]]);
    // the shallowest lot (100) must share its prints with the deeper two: 1 500 $ in its ms, 2 000 $ in 1 min
    assert!(close(o[0][0], 1_500.0));
    assert!(close(o[0][1], 1_500.0));
    assert!(close(o[0][2], 2_000.0));
    // the deepest (98) only with itself
    assert!(close(o[2][0], 500.0));
    assert!(close(o[2][2], 500.0));
    // the later 100: the earlier ones are outside its fill window, inside its 1 min
    assert!(close(o[3][1], 500.0));
    assert!(close(o[3][2], 2_000.0));
    // a sell group mirrors: deeper = higher
    let s = vec![
        ev(0, 100, false, true, 500.0),
        ev(0, 101, false, true, 500.0),
    ];
    let o = ours(&s, &[vec![0, 1]]);
    assert!(close(o[0][0], 1_000.0));
    assert!(close(o[1][0], 500.0));
    // groups never mix
    let o = ours(&s, &[vec![0], vec![1]]);
    assert!(close(o[0][0], 500.0));
}

#[test]
fn the_ratio() {
    assert!(close(ratio(500.0, 1_000.0), 0.5));
    assert!(ratio(500.0, 0.0).is_infinite());
    assert!(ratio(500.0, f64::NAN).is_nan());
    assert!(close(ratio(0.0, 0.0), 0.0));
}

#[test]
fn minute_bins_of_a_day() {
    let d = 20_000 * 86_400_000;
    let b = minute_bins(
        &[d, d + 59_999, d + 60_000, d + 86_399_999],
        &[1.0, 2.0, 4.0, 8.0],
        d,
    );
    assert_eq!(b.len(), 1_440);
    assert!(close(b[0], 3.0));
    assert!(close(b[1], 4.0));
    assert!(close(b[1_439], 8.0));
    assert!(close(b.iter().sum::<f64>(), 15.0));
}

#[test]
fn the_events_of_a_lot() {
    let mk = |sd: i64, how: u8| Lot {
        book: "stop".into(),
        cell: "1001".into(),
        job: "2026-10".into(),
        coin: "LYNUSDT".into(),
        pos: "1".into(),
        lot: "1".into(),
        sd,
        how,
        t_in: 1_000,
        p_in: 2.0,
        t_out: 5_000,
        p_out: 2.2,
        net_usd: 1.0,
        net_bps: 20.0,
    };
    let e = events(&[mk(1, 0), mk(-1, 4), mk(1, 21)], 500.0);
    assert_eq!(e.len(), 5, "the netted exit has no event");
    // a long: the entry buys as a maker, the centre exit sells as a maker, its notional at the exit price
    assert!(e[0].buy && e[0].maker && !e[0].exit && e[0].pe8 == 200_000_000);
    assert!(!e[1].buy && e[1].maker && e[1].exit && close(e[1].usd, 550.0));
    // a short stopped: the entry sells, the stop buys as a taker
    assert!(!e[2].buy && e[2].maker);
    assert!(e[3].buy && !e[3].maker && e[3].exit);
    assert!(e[4].buy && !e[4].exit && e[4].lot == 2);
    assert_eq!(exit_role(30), Some(false));
    assert_eq!(exit_role(0), Some(true));
    assert_eq!(exit_role(21), None);
}

#[test]
fn the_fills_reader_keeps_the_books_only() {
    let dir = std::env::temp_dir().join(format!("fillreal-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("fills.tsv");
    std::fs::write(
        &p,
        "cell\tphase\tjob\tep\tcoin\tpos\tlot\tsd\trung\tie\twin_d_ms\tt_in_ms\tp_in\tlevel\tcentre\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps\n\
0\t0\t2026-10\t1\tAGTUSDT\t1\t1\t-1\t0\t41340\t0\t1790815648301\t0.025858\t0.025858\t0.0252\t1790816535443\t0.025384\t0\t180.5\t9.025\t195.6\t-156.2\n\
7\t0\t2026-10\t1\tAGTUSDT\t1\t1\t-1\t0\t41340\t0\t1\t1\t1\t1\t2\t1\t0\t1\t1\t1\t1\n",
    )
    .unwrap();
    let books = parse_books("0:off,1001:stop").unwrap();
    let l = read_fills(&p, &books).unwrap();
    assert_eq!(l.len(), 1);
    assert_eq!(l[0].book, "off");
    assert_eq!(l[0].sd, -1);
    assert_eq!(l[0].how, 0);
    assert_eq!(l[0].t_out, 1_790_816_535_443);
    assert!(close(l[0].p_out, 0.025384));
    assert_eq!(pe8_of(l[0].p_in), 2_585_800);
    std::fs::remove_dir_all(&dir).ok();
}
