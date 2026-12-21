//! Tests of the fill realism (TK-1125): which prints can fill which order, the half-open windows, ours by Hall's rule, the ratio, the minute bins, the events of a lot and the fills reader;
//! and the critic's fixes: the class of the print that filled an order (a taker exit priced at the other side's print, a resting order filled by a print that could not trade against it), the fillable share, the per-kind counts, the month.

use super::fillreal::*;
use crate::wickwalk::calmonth::days_from_civil;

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

/// The prints of a test tape: `t, pe8, usd, bm`.
fn tape(p: &[(i64, i64, f64, bool)]) -> (Vec<i64>, Vec<i64>, Vec<f64>, Vec<bool>) {
    (
        p.iter().map(|x| x.0).collect(),
        p.iter().map(|x| x.1).collect(),
        p.iter().map(|x| x.2).collect(),
        p.iter().map(|x| x.3).collect(),
    )
}

#[test]
fn a_taker_exit_priced_at_the_other_sides_print_is_classed_other_and_finds_no_depth_at_that_price()
{
    // our taker sell at 101 (the MACD exit; the engine filled it on a BUYER's print at the ask 101): it consumes the bids, so the
    // depth it can use is the prints of sellers (bm) at 101 or better; the sellers printed at the bid 100 only
    let e = ev(10_000, 101, false, false, 500.0);
    let (t, pe8, usd, bm) = tape(&[
        (10_000, 101, 40.0, false),
        (10_400, 100, 900.0, true),
        (10_500, 100, 900.0, true),
    ]);
    assert_eq!(fill_print(&e, &t, &pe8, &bm), FillPrint::Other);
    let (pob, all) = market(&e, &t, &pe8, &usd, &bm);
    assert!(
        close(pob[0], 0.0),
        "the fill ms holds no seller at 101 or better: {}",
        pob[0]
    );
    assert!(
        close(pob[1], 0.0),
        "the bid prints are below our price: the price is better than the book's: {}",
        pob[1]
    );
    assert!(close(all[1], 1_840.0));
    // the same exit filled on a seller's print at 101: valid, and that print is its depth
    let (t, pe8, usd, bm) = tape(&[(10_000, 101, 40.0, true), (10_400, 102, 60.0, true)]);
    assert_eq!(fill_print(&e, &t, &pe8, &bm), FillPrint::Valid);
    let (pob, _) = market(&e, &t, &pe8, &usd, &bm);
    assert!(close(pob[0], 40.0) && close(pob[1], 100.0), "{pob:?}");
    // a taker buy mirrors: the sellers' print at our price is the other side's
    let b = ev(10_000, 100, true, false, 500.0);
    let (t, pe8, _, bm) = tape(&[(10_000, 100, 1.0, true)]);
    assert_eq!(fill_print(&b, &t, &pe8, &bm), FillPrint::Other);
}

#[test]
fn a_resting_order_filled_by_a_print_that_could_not_trade_against_it_counts_no_depth() {
    // our maker sell at 100 rests on the ask: only a BUYER (not bm) at 100 or higher trades against it. The engine filled it on a seller's print at 100.
    let e = ev(20_000, 100, false, true, 500.0);
    let (t, pe8, usd, bm) = tape(&[
        (20_000, 100, 26.0, true),
        (20_000, 99, 5.0, false),
        (20_300, 101, 70.0, false),
        (20_900, 99, 80.0, false),
    ]);
    assert_eq!(
        fill_print(&e, &t, &pe8, &bm),
        FillPrint::Other,
        "a seller at 100 cannot hit our ask"
    );
    let (pob, all) = market(&e, &t, &pe8, &usd, &bm);
    assert!(close(pob[0], 0.0), "0 matching $ in its own ms: {}", pob[0]);
    assert!(
        close(pob[1], 70.0),
        "only the buyer at 101 can fill it: {}",
        pob[1]
    );
    assert!(close(all[1], 181.0));
    // the same order with a buyer at exactly 100 in its ms: valid
    let (t, pe8, _, bm) = tape(&[(20_000, 100, 26.0, true), (20_000, 100, 3.0, false)]);
    assert_eq!(fill_print(&e, &t, &pe8, &bm), FillPrint::Valid);
    // a resting order is filled at its level by the first print at or THROUGH it: a buyer at 101 in that ms is valid, a seller at 101 is other
    let (t, pe8, _, bm) = tape(&[(20_000, 101, 3.0, false)]);
    assert_eq!(fill_print(&e, &t, &pe8, &bm), FillPrint::Valid);
    let (t, pe8, _, bm) = tape(&[(20_000, 101, 3.0, true)]);
    assert_eq!(fill_print(&e, &t, &pe8, &bm), FillPrint::Other);
    // a maker buy at 100: a seller (bm) at 100 or lower fills it, a buyer at 100 does not
    let b = ev(20_000, 100, true, true, 500.0);
    let (t, pe8, _, bm) = tape(&[(20_000, 100, 1.0, false)]);
    assert_eq!(fill_print(&b, &t, &pe8, &bm), FillPrint::Other);
    let (t, pe8, _, bm) = tape(&[(20_000, 100, 1.0, true)]);
    assert_eq!(fill_print(&b, &t, &pe8, &bm), FillPrint::Valid);
}

#[test]
fn no_print_at_the_fills_millisecond_and_price_is_none() {
    // a maker buy at 100: the same price a millisecond early / late, a worse price (101) in its ms, an empty tape
    let e = ev(30_000, 100, true, true, 500.0);
    let (t, pe8, _, bm) = tape(&[
        (29_999, 100, 1.0, true),
        (30_000, 101, 1.0, true),
        (30_001, 100, 1.0, true),
    ]);
    assert_eq!(fill_print(&e, &t, &pe8, &bm), FillPrint::Missing);
    assert_eq!(fill_print(&e, &[], &[], &[]), FillPrint::Missing);
    // a taker sell at 100 takes the print's own price: a seller at 101 in its ms is not its print
    let k = ev(30_000, 100, false, false, 500.0);
    let (t, pe8, _, bm) = tape(&[(30_000, 101, 1.0, true)]);
    assert_eq!(fill_print(&k, &t, &pe8, &bm), FillPrint::Missing);
    // whether an exit's depth is counted: a maker exit, a taker exit with a valid print; not an `other` one, not a netted one
    assert!(exit_counts(Some(true), None));
    assert!(exit_counts(Some(false), Some(FillPrint::Valid)));
    assert!(!exit_counts(Some(false), Some(FillPrint::Other)));
    assert!(!exit_counts(Some(false), None));
    assert!(!exit_counts(None, Some(FillPrint::Valid)));
    assert_eq!(FillPrint::Valid.name(), "valid");
    assert_eq!(FillPrint::Other.name(), "other");
    assert_eq!(FillPrint::Missing.name(), "none");
}

#[test]
fn the_fillable_share_is_one_over_the_participation_at_most_one() {
    assert!(close(fill_share(0.0), 1.0));
    assert!(close(fill_share(0.5), 1.0));
    assert!(close(fill_share(1.0), 1.0));
    assert!(close(fill_share(1.17), 1.0 / 1.17));
    assert!(close(fill_share(4.0), 0.25));
    assert!(close(fill_share(f64::INFINITY), 0.0));
    assert!(
        close(fill_share(f64::NAN), 1.0),
        "an unread window is not scaled"
    );
}

fn lot(book: &str, coin: &str, how: u8, net: f64) -> Lot {
    Lot {
        book: book.into(),
        cell: "0".into(),
        job: "2026-10".into(),
        coin: coin.into(),
        pos: "1".into(),
        lot: "1".into(),
        sd: 1,
        how,
        t_in: 1_000,
        p_in: 2.0,
        t_out: 5_000,
        p_out: 2.2,
        net_usd: net,
        net_bps: net / 500.0 * 1e4,
    }
}

/// A row with the participation `part` = (maker fills, fills with a valid print, all fills) in every window, the classes of its prints and the matching $ in the fill's ms.
fn row(
    part: (f64, f64, f64),
    fp: (Option<FillPrint>, Option<FillPrint>),
    exit_maker: Option<bool>,
    ms0: (f64, f64),
) -> Row {
    let nan = [f64::NAN; NW];
    Row {
        usd_in: 500.0,
        usd_out: 500.0,
        exit_maker,
        ours_in: nan,
        mkt_in: [ms0.0; NW],
        all_in: nan,
        ours_out: nan,
        mkt_out: [ms0.1; NW],
        all_out: nan,
        part_in: nan,
        part_out: nan,
        part: [part.2; NW],
        part_mk: [part.0; NW],
        part_ok: [part.1; NW],
        fp_in: fp.0,
        fp_out: fp.1,
        share_ok: [fill_share(part.1); NW],
        share_mk: [fill_share(part.0); NW],
        read: true,
    }
}

#[test]
fn the_fill_print_counts_per_book_coin_and_kind() {
    use FillPrint::{Missing, Other, Valid};
    let lots = vec![
        lot("off", "X", 30, 10.0),
        lot("off", "X", 0, 20.0),
        lot("off", "Y", 21, 30.0),
        lot("stop", "X", 4, 40.0),
    ];
    let rows = vec![
        row(
            (0.5, 0.5, 5.0),
            (Some(Valid), Some(Other)),
            Some(false),
            (9.0, 0.0),
        ),
        row(
            (0.5, 0.5, 0.5),
            (Some(Valid), Some(Valid)),
            Some(true),
            (9.0, 9.0),
        ),
        row((0.5, 0.5, 0.5), (Some(Other), None), None, (0.0, f64::NAN)),
        row(
            (0.5, 0.5, 0.5),
            (None, Some(Missing)),
            Some(false),
            (f64::NAN, 9.0),
        ),
    ];
    let fr = fp_rows(&lots, &rows);
    let get = |b: &str, c: &str, k: &str| {
        fr.iter()
            .find(|x| x.book == b && x.coin == c && x.kind == k)
            .map(|x| (x.n, x.valid, x.other, x.missing, x.unread, x.ms0))
    };
    assert_eq!(get("off", "all", "entry"), Some((3, 2, 1, 0, 0, 1)));
    assert_eq!(get("off", "X", "entry"), Some((2, 2, 0, 0, 0, 0)));
    assert_eq!(get("off", "Y", "entry"), Some((1, 0, 1, 0, 0, 1)));
    assert_eq!(
        get("off", "all", "exit how 30 taker"),
        Some((1, 0, 1, 0, 0, 1))
    );
    assert_eq!(
        get("off", "all", "exit how 0 maker"),
        Some((1, 1, 0, 0, 0, 0))
    );
    assert_eq!(
        get("off", "all", "exit how 21 netted"),
        None,
        "a netted exit has no fill of its own"
    );
    assert_eq!(
        get("stop", "all", "entry"),
        Some((1, 0, 0, 0, 1, 0)),
        "an unread window is counted apart"
    );
    assert_eq!(
        get("stop", "X", "exit how 4 taker"),
        Some((1, 0, 0, 1, 0, 0))
    );
}

#[test]
fn the_scaled_net_and_the_end_of_tape_mark_per_book_and_coin() {
    use FillPrint::Valid;
    let lots = vec![
        lot("off", "X", 0, 100.0),
        lot("off", "X", 0, -40.0),
        lot("off", "X", 3, -103.0),
        lot("off", "Y", 0, 7.0),
    ];
    let v = (Some(Valid), Some(Valid));
    let rows = vec![
        row((2.0, 2.0, 2.0), v, Some(true), (1.0, 1.0)),
        row((0.5, 0.5, 0.5), v, Some(true), (1.0, 1.0)),
        // the end-of-tape mark: its entry is over the market, its (taker) exit is a mark
        row(
            (f64::INFINITY, f64::INFINITY, f64::INFINITY),
            v,
            Some(false),
            (1.0, 1.0),
        ),
        // a taker exit with a valid print 8 x the market: it limits the lot in `valid`, not in `maker`
        row((1.0, 8.0, 8.0), v, Some(false), (1.0, 1.0)),
    ];
    let c = coin_row("off", "X", &[0, 1, 2], &lots, &rows);
    assert!(close(c.net, -43.0));
    // by the maker fills: 100 x 0.5 + (-40) x 1 + (-103) x 0
    assert!(close(c.net_scaled_mk[1], 10.0), "{}", c.net_scaled_mk[1]);
    assert!(close(c.net_scaled_mk[2], 10.0));
    assert!(close(c.net_scaled[1], 10.0));
    assert_eq!(c.n_mark, 1);
    assert!(close(c.net_mark, -103.0));
    // by the fills with a valid print a taker exit also limits the lot: Y's 8 x the market there is 1 / 8 of the lot
    let y = coin_row("off", "Y", &[3], &lots, &rows);
    assert!(close(y.net_scaled_mk[1], 7.0));
    assert!(close(y.net_scaled[1], 7.0 / 8.0));
    assert_eq!(y.n_mark, 0);
    // the lots over 100 % and their net: by all fills 2 (100 and -103), by the maker fills the same two
    assert_eq!(c.n_over100[1], 2);
    assert!(close(c.net_over100[1], -3.0));
    assert_eq!(c.n_over100_mk[1], 2);
}

#[test]
fn the_month_of_an_entry_is_the_utc_calendar_month() {
    let day = 86_400_000;
    let nov1 = days_from_civil(2026, 11, 1) * day;
    assert_eq!(month_of(nov1 - 1), "2026-10");
    assert_eq!(month_of(nov1), "2026-11");
    assert_eq!(month_of(days_from_civil(2026, 12, 18) * day + 5), "2026-12");
    assert_eq!(month_of(days_from_civil(2026, 10, 1) * day), "2026-10");
}
