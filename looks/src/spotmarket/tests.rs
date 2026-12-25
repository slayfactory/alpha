use super::blows::{measure, trigger};
use super::classes::{Blow, Fut};
use super::sieve::{pair_days, Candle, Joined};
use super::{pairs, prove, read, DAY_MS, FIRST_DAY, SIEVE, WIN_1S, X_LIVE};
use alpha::wickentry::blowlist::Detector;
use std::collections::BTreeSet;

fn candle(minute: i64, lo: f64, hi: f64, close: f64, n: u64) -> Candle {
    Candle {
        t: FIRST_DAY * DAY_MS + minute * 60_000,
        o: close,
        h: hi,
        l: lo,
        c: close,
        qv: 10.0,
        n,
    }
}

/// The reference of a print can be the last print before the two minutes: a fall right after silence must reach the sieve.
#[test]
fn sieve_keeps_the_reference_before_the_two_minutes() {
    let mut j = Joined::default();
    j.push(&candle(0, 100.0, 100.0, 100.0, 1));
    j.push(&candle(1, 97.0, 97.0, 97.0, 1));
    // minute 2 alone against minute 1: 2 %; against the close of minute 0 too: over 5 %
    assert!(j.push(&candle(2, 95.0, 97.0, 96.0, 3)) >= SIEVE);
    let p = pair_days(&[
        candle(0, 100.0, 100.0, 100.0, 1),
        candle(1, 94.0, 100.0, 95.0, 2),
        candle(2, 95.0, 95.0, 95.0, 0),
    ]);
    let d = &p.days[0];
    assert!(d.range > 0.06 && d.n == 3);
    assert_eq!((d.last_t, d.close), (FIRST_DAY * DAY_MS + 119_999, 95.0));
}

fn prints() -> read::Prints {
    let base = FIRST_DAY * DAY_MS;
    let mut x = read::Prints::default();
    let mut id = 0;
    // (ms, price, qty, sell)
    for (i, (t, p, q, bm)) in [
        (0, 100.0, 1.0, "False"),
        (2_000, 99.0, 2.0, "True"),
        (2_000, 94.0, 3.0, "True"),
        (2_100, 93.0, 4.0, "True"),
        (2_200, 95.0, 1.0, "False"),
        (3_000, 93.0, 6.0, "True"),
        (4_000, 92.0, 7.0, "True"),
        (70_000, 90.0, 9.0, "True"),
    ]
    .into_iter()
    .enumerate()
    {
        let us = (base + t) * 1000;
        x.push(
            &format!("{},{p},{q},0,0,{us},{bm},True", i + 1),
            FIRST_DAY,
            &mut id,
        )
        .expect("line");
    }
    x
}

#[test]
fn a_blow_and_what_is_said_of_it() {
    let x = prints();
    assert_eq!((x.back, x.id_back, x.not_us, x.out_of_day), (0, 0, 0, 0));
    let mut d = Detector::new(X_LIVE, &WIN_1S);
    let (mut rows, mut moved) = (Vec::new(), Vec::new());
    let start = FIRST_DAY * DAY_MS;
    d.day(&x.t, &x.p, start + DAY_MS, start, &mut rows, &mut moved);
    // one blow: the later falls are inside the quiet minute, the last one has a reference of 92 only
    assert_eq!(rows.len(), 1);
    let i = trigger(&x, &rows[0]).expect("trigger");
    assert_eq!(x.p[i], 94.0);
    let m = measure(&x, i, 1.0, X_LIVE, rows[0].ref_p);
    assert_eq!(m.ext, 93.0);
    assert_eq!(m.t_bounce, start + 2_200);
    // 99 -> 94 and 99 are one microsecond and side: from 100 before them the price moves 6 %
    assert!(m.one_order);
    assert_eq!(m.inside, 99.0 * 2.0 + 94.0 * 3.0 + 93.0 * 4.0);
    assert_eq!(m.at, 93.0 * 6.0 + 92.0 * 7.0);
    assert_eq!(m.beyond, 92.0 * 7.0);
}

#[test]
fn the_detector_here_is_the_engines() {
    let x = prints();
    assert_eq!(
        prove::detector(&x.t, &x.p, FIRST_DAY),
        prove::engine(&x.t, &x.p)
    );
}

#[test]
fn units_dates_and_files() {
    assert_eq!(read::micros(1_797_552_002_889), 1_797_552_002_889_000);
    assert_eq!(read::micros(1_797_552_002_889_521), 1_797_552_002_889_521);
    assert_eq!(read::day_of("2026-10-01").expect("day"), FIRST_DAY);
    assert_eq!(read::date(super::LAST_DAY), "2026-12-18");
    let keys = [
        "data/spot/monthly/klines/AUSDT/1m/AUSDT-1m-2026-10.zip",
        "data/spot/monthly/klines/AUSDT/1m/AUSDT-1m-2026-12.zip",
        "data/spot/daily/klines/AUSDT/1m/AUSDT-1m-2026-10-05.zip",
        "data/spot/daily/klines/AUSDT/1m/AUSDT-1m-2026-12-18.zip",
        "data/spot/daily/klines/AUSDT/1m/AUSDT-1m-2026-12-19.zip",
    ];
    // December's month holds days after the window, 19 December is closed
    assert_eq!(pairs::pick(&keys).expect("pick"), vec![keys[0], keys[3]]);
}

#[test]
fn classes_of_pairs() {
    let bases: BTreeSet<String> = ["BTC", "JUP", "SYRUP"].map(str::to_string).into();
    assert_eq!(pairs::class("JUPUSDT", "JUP", "USDT", &bases), "in");
    assert_eq!(pairs::class("SYRUPUSDT", "SYRUP", "USDT", &bases), "in");
    assert_eq!(
        pairs::class("BTCUPUSDT", "BTCUP", "USDT", &bases),
        "leveraged"
    );
    assert_eq!(pairs::class("USDCUSDT", "USDC", "USDT", &bases), "stable");
    assert_eq!(pairs::class("LYNUSDT", "LYN", "USDT", &bases), "lyn");
    assert_eq!(pairs::class("BTCTRY", "BTC", "TRY", &bases), "other-quote");
}

#[test]
fn one_event_a_coin_and_minute() {
    let b = |coin: &str, t: i64| Blow {
        level: 5,
        sym: format!("{coin}USDT"),
        coin: coin.into(),
        quote: "USDT".into(),
        day: FIRST_DAY,
        sd: 1,
        t,
        move_pct: -6.0,
        step: Some(0.00001),
        tick: None,
        usd: None,
        listing: false,
        stale: false,
        bounced: false,
        inside: 0.0,
        one_order: false,
        at: 0.0,
        beyond: 0.0,
        fut: Fut::Own,
        shadow3: false,
    };
    let v = [b("A", 0), b("A", 30_000), b("A", 90_000), b("B", 1)];
    assert_eq!(super::gate::events(&v.iter().collect::<Vec<_>>()), 3);
}

/// A spot squeeze leaves its own contract far behind for part of the time; another coin of the ticker never trades at its price.
#[test]
fn a_dislocated_contract_is_the_same_coin() {
    assert!(!super::classes::another_coin(&[
        0.41, 0.55, 0.77, 0.99, 1.0
    ]));
    assert!(super::classes::another_coin(&[0.01, 0.012, 3.0]));
}

#[test]
fn a_quote_without_a_dollar_pair_goes_through_btc() {
    let closes = [
        (("BTCUSDT".to_string(), FIRST_DAY), 100_000.0),
        (("BTCJPY".to_string(), FIRST_DAY), 15_000_000.0),
    ]
    .into();
    let r = super::sieve::fill_rates(
        std::collections::BTreeMap::new(),
        &closes,
        &["JPY".to_string(), "USD1".to_string()],
    );
    assert!((r[&("JPY".to_string(), FIRST_DAY)] - 1.0 / 150.0).abs() < 1e-12);
    assert_eq!(
        r[&("USD1".to_string(), FIRST_DAY)].to_bits(),
        1.0f64.to_bits()
    );
}
