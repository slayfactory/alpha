use super::join::{disjoint, other_days, CoinWindows, Window};
use super::parse::{body_coins, effect_times, kind, title_coins, Universe};
use super::rises::{run_up, Rise};
use super::speed::first_away;
use super::{windows, Notice, DAY_MS, FIRST_DAY};
use std::collections::{BTreeMap, BTreeSet};

fn universe() -> Universe {
    Universe::new([
        "POWERUSDT",
        "EPICUSDT",
        "QUICKUSDT",
        "1000PEPEUSDT",
        "BNBUSDT",
        "USDCUSDT",
        "CTUSDT",
    ])
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn a_title_names_bare_bracketed_and_multiplied_tickers() {
    let u = universe();
    assert_eq!(
        title_coins(&u, "Binance Will Delist EPIC, QUICK on 2026-10-28"),
        set(&["EPICUSDT", "QUICKUSDT"])
    );
    assert_eq!(
        title_coins(&u, "Trade Concrete (CT) and Share PEPE Rewards"),
        set(&["CTUSDT", "1000PEPEUSDT"])
    );
    // a word of the title is not a coin, and a quote asset is never one
    assert!(title_coins(&u, "Power Up With USDC: New Rewards").is_empty());
}

#[test]
fn a_body_names_symbols_pairs_and_table_cells_only() {
    let u = universe();
    let body = "Trade with BNB and power.\nPOWERUSDT | 1-25x\nRemoving EPIC/BTC\nQUICK | 80% | 70%";
    assert_eq!(
        body_coins(&u, body),
        set(&["POWERUSDT", "EPICUSDT", "QUICKUSDT"])
    );
}

#[test]
fn a_cell_on_its_own_line_names_its_coins() {
    let u = universe();
    let body = "Assets\n| Before\nEPIC,QUICK\n| 30%\nPOWER\nsome words";
    assert_eq!(body_coins(&u, body), set(&["EPICUSDT", "QUICKUSDT"]));
}

#[test]
fn the_time_of_effect_of_a_coin_is_of_its_own_line() {
    let u = universe();
    let text = "Launch\n2026-10-06 13:30 (UTC): EPICUSDT\n2026-10-06 13:45 (UTC): QUICKUSDT";
    let release = 1_791_266_400_000; // 2026-10-06 06:00 UTC
    assert_eq!(
        effect_times(&u, text, release, "QUICKUSDT"),
        vec![release + 27_900_000]
    );
    assert_eq!(
        effect_times(&u, text, release, "POWERUSDT"),
        vec![release + 27_000_000]
    );
    assert!(effect_times(&u, "on 2026-10-06 13:30", release, "EPICUSDT").is_empty());
}

#[test]
fn kinds_by_title() {
    assert_eq!(
        kind(161, "Binance Futures Will Delist PTBUSDT Perpetual"),
        "delist_futures"
    );
    assert_eq!(kind(161, "Binance Alpha Will Remove SUP"), "alpha_remove");
    assert_eq!(
        kind(48, "Binance Will List Monad (MON) with Seed Tag Applied"),
        "list_spot"
    );
    assert_eq!(
        kind(49, "Update on the Margin Tiers of USDⓈ-M Perpetual"),
        "tiers_leverage"
    );
}

fn notice(release: i64, coin: &str, effects: Vec<i64>) -> Notice {
    Notice {
        release,
        publish: None,
        catalog: String::new(),
        kind: "other",
        title: String::new(),
        body_read: true,
        in_title: set(&[coin]),
        named: set(&[coin]),
        effects: BTreeMap::from([(coin.to_string(), effects)]),
    }
}

/// A lot never sees a notice stamped after it: no window after a release or around its time of effect starts before the stamp.
#[test]
fn a_lot_never_sees_a_notice_stamped_after_it() {
    let release = (FIRST_DAY + 5) * DAY_MS + 3_600_000;
    let days = BTreeMap::from([(
        "EPICUSDT".to_string(),
        (FIRST_DAY..FIRST_DAY + 10).collect::<BTreeSet<_>>(),
    )]);
    // the effect one minute after the stamp: the ten minutes before it reach back before the notice
    let notices = [notice(release, "EPICUSDT", vec![release + 60_000])];
    for (from, to, around) in [(0, 60_000, false), (-600_000, 600_000, true)] {
        let w = windows(&notices, &days, false, None, (from, to), around);
        let coin = w.get("EPICUSDT").expect("coin");
        assert!(coin.windows.iter().all(|w| w.from >= release));
        let lots = [release - 1];
        let seen: usize = coin
            .windows
            .iter()
            .map(|w| super::join::count(&lots, w.from, w.to))
            .sum();
        assert_eq!(seen, 0);
    }
}

#[test]
fn an_event_is_counted_once_and_other_days_skip_notice_minutes() {
    let w = |notice, from, to| Window { notice, from, to };
    assert_eq!(
        disjoint(vec![w(1, 30, 90), w(0, 0, 60), w(2, 10, 20)]),
        vec![w(0, 0, 60), w(1, 60, 90)]
    );
    let base = FIRST_DAY * DAY_MS;
    let c = CoinWindows {
        windows: Vec::new(),
        busy: vec![(base, base + 60), (base + DAY_MS, base + DAY_MS + 60)],
        days: (FIRST_DAY..FIRST_DAY + 3).collect(),
    };
    let events = [base + 2 * DAY_MS + 5];
    assert_eq!(other_days(&c, &w(0, base, base + 60), &events), vec![1]);
}

#[test]
fn the_first_print_away_is_read_from_the_price_before_the_stamp() {
    let t = [990, 1_004, 1_100, 1_500];
    let p = [10_000, 10_050, 10_100, 10_400];
    assert_eq!(first_away(&t, &p, 1_000, 2_000, 1), Some(1_100));
    assert_eq!(first_away(&t, &p, 1_000, 2_000, 3), Some(1_500));
    assert_eq!(first_away(&t, &p, 1_000, 1_050, 1), None);
    assert_eq!(first_away(&t, &p, 900, 2_000, 1), None);
}

#[test]
fn a_rise_is_from_a_low_to_a_later_high() {
    // the high before the low does not count
    let t = [1, 2, 3, 4];
    let p = [200, 100, 130, 120];
    let r = run_up(&t, &p);
    assert_eq!((r.low, r.high), (2, 3));
    assert!((r.pct - 30.0).abs() < 1e-9);
    assert_eq!(run_up(&[1, 2], &[200, 100]), Rise::default());
}

mod hour {
    use crate::notices::parse::Universe;
    use crate::notices::past::{
        coins, past_kind, seen_share, tag_parts, time_of, written_way, z_of,
    };
    use crate::notices::trade::{enter, trade, Outcome, Prints};

    /// (ms, price in per mille of 1.0, buyer was the maker)
    fn hand(v: &[(i64, i64, bool)]) -> Prints {
        Prints {
            t: v.iter().map(|x| x.0).collect(),
            p: v.iter().map(|x| 100_000 * x.1).collect(),
            bm: v.iter().map(|x| x.2).collect(),
        }
    }

    #[test]
    fn our_price_is_the_worst_of_our_side_and_the_stop_leaves_later() {
        let x = hand(&[
            (100, 990, true),
            (200, 1000, false),
            (700, 1010, false),
            (900, 1030, true),
            (2_000, 1005, false),
            (5_000, 990, true),
            (5_050, 989, true),
            (5_100, 980, true),
        ]);
        // long: the first buyer's print is at 1000, the worst of the next second at 1010 (1030 is a seller's)
        let e = enter(&x, 0, true, true).unwrap();
        assert_eq!((e.t, e.p), (700, 101_000_000));
        assert_eq!(enter(&x, 0, true, false).unwrap().t, 200);
        // - 1.5 % of 1.01 is crossed at 5 000 ms; the order hits the first seller's print from 5 100 ms on, at 0.98
        let (o, pct) = trade(&x, e, true, (30, 15));
        assert_eq!(o, Outcome::Against);
        assert!((pct - ((0.98 / 1.01 - 1.0) * 100.0 - 0.1)).abs() < 1e-9);
        // short: the worst seller's price of the second is the lowest, and 1030 is against by less than 5 %
        let s = enter(&x, 0, false, true).unwrap();
        assert_eq!((s.t, s.p), (100, 99_000_000));
        assert_eq!(trade(&x, s, false, (50, 50)).0, Outcome::Neither);
    }

    #[test]
    fn kinds_and_ways_of_titles() {
        let k = |c, t| past_kind(c, t);
        assert_eq!(
            k(161, "Binance Will Delist ABC, DEF on 2024-05-01"),
            Some("spot")
        );
        assert_eq!(
            k(
                161,
                "Binance Futures Will Delist USDⓈ-M ABCUSDT Perpetual Contract"
            ),
            Some("fut")
        );
        assert_eq!(
            k(161, "Notice of Removal of Spot Trading Pairs - 2024-05-01"),
            None
        );
        assert_eq!(
            k(48, "Binance Will List Peanut (PNUT) with Seed Tag Applied"),
            Some("list")
        );
        assert_eq!(
            k(
                49,
                "Binance Will Extend the Monitoring Tag to Include ABC on 2024-05-01"
            ),
            Some("tag")
        );
        assert_eq!(
            k(49, "Binance Will Support the ABC (ABC) Token Swap"),
            Some("swap")
        );
        assert_eq!(k(49, "Binance Has Completed the ABC Token Swap"), None);
        assert_eq!(written_way("spot"), -1);
        let (on, off) = tag_parts(
            "Include ABC & DEF, Remove the Monitoring Tag for GHI, and Remove the Seed Tag for JKL",
        );
        assert_eq!(on, "Include ABC & DEF, ");
        assert_eq!(off, "Monitoring Tag for GHI, and Remove the ");
        assert_eq!(
            tag_parts("Include ABC and Remove the Seed Tag for JKL").1,
            ""
        );
    }

    #[test]
    fn contracts_and_dated_lines_under_a_header() {
        let u = Universe::new(["ABCUSDT", "DEFUSDT", "COINUSDT", "BTCUSDT"]);
        assert!(
            coins(&u, "Delist COIN-M ABCUSD and USDⓈ-M DEFUSDT", "BTCUSDT")
                .0
                .contains("DEFUSDT")
        );
        assert_eq!(
            coins(&u, "Delist COIN-M ABCUSD and USDⓈ-M DEFUSDT", "")
                .0
                .len(),
            1
        );
        // a title that names no coin of ours and does not say «Multiple» takes nothing from the body
        assert!(coins(&u, "Binance Margin Will Delist TUSD", "BTC/TUSD")
            .0
            .is_empty());
        let body = "Users are not allowed to open new positions as below:\n\
                    2024-01-02 08:30 (UTC): ABCUSDT\n2024-01-03 08:30 (UTC): DEFUSDT\nThe end";
        let release = 1_704_067_200_000;
        assert_eq!(
            time_of(&u, body, release, "DEFUSDT", "new position"),
            Some(release + 203_400_000)
        );
        assert_eq!(
            time_of(&u, body, release, "ABCUSDT", "new position"),
            Some(release + 117_000_000)
        );
    }

    #[test]
    fn what_a_count_of_posts_sees() {
        assert_eq!(seen_share(4), None);
        // 20 bets: 15 winners needed (P = 0.021), a true share of 0.8 gets them 80 times of 100
        let (k, p) = seen_share(20).unwrap();
        assert_eq!(k, 15);
        assert!((0.79..0.82).contains(&p));
        assert!((z_of(0.975) - 1.96).abs() < 1e-3);
    }
}

#[test]
fn a_ticker_is_not_a_product() {
    // the three posts H-570's past count missed (verifier's record, section 3)
    for (title, catalog, want) in [
        (
            "Binance Will Delist ALPHA, BSW, KMD, LEVER, LTO on 2025-07-04",
            161,
            "spot",
        ),
        (
            "Binance Futures Will Delist USDⓈ-M ALPHAUSDT Perpetual Contract (2025-09-23)",
            161,
            "fut",
        ),
        (
            "Binance Will List Giggle Fund (GIGGLE) and SynFutures (F) with Seed Tag Applied",
            48,
            "list",
        ),
    ] {
        assert_eq!(
            crate::notices::past::past_kind(catalog, title),
            Some(want),
            "{title}"
        );
    }
    assert_eq!(
        crate::notices::past::past_kind(48, "Binance Futures Will List XYZ Options"),
        None
    );
}

mod delisting {
    use crate::notices::delist::{t_bar, word};
    use crate::notices::trade::{enter, trade_until, Outcome, Prints};
    use crate::upbitpast::fetch::e8;

    #[test]
    fn prices_and_the_word() {
        assert_eq!(e8("0.0123").unwrap(), 1_230_000);
        assert_eq!(e8("12").unwrap(), 1_200_000_000);
        // small prices of the archive carry an exponent
        assert_eq!(e8("9.99E-4").unwrap(), 99_900);
        assert!(e8("price").is_err());
        assert!(e8("1.2.3").is_err());
        assert!(e8("9.99E-4x").is_err());
        assert_eq!(t_bar(14), None);
        assert_eq!(t_bar(21), Some(1.725));
        assert!(word(&[1.0; 14]).starts_with("no word"));
        let mut v = vec![2.0; 15];
        v.extend([1.0; 3]);
        assert!(word(&v).starts_with("goes on"));
        // one post carries the whole sum: not shown
        let mut one = vec![-0.1; 17];
        one.push(30.0);
        assert!(word(&one).starts_with("not shown"));
    }

    /// A short ends at the given time at the last print before it, and takes a print 100 ms after its stop from the buyers.
    #[test]
    fn a_short_that_ends_early() {
        let x = Prints {
            t: vec![0, 1_000, 2_000, 2_050, 2_100, 9_000],
            p: [100, 97, 106, 107, 108, 80]
                .iter()
                .map(|p| p * 100_000_000)
                .collect(),
            bm: vec![true, false, false, true, false, true],
        };
        let e = enter(&x, 0, false, true).unwrap();
        assert_eq!(e.p, 100 * 100_000_000);
        let (o, pct, t) = trade_until(&x, e, false, (100, 50), 60_000);
        assert_eq!((o, t), (Outcome::Against, 2_100));
        assert!((pct - (-8.0 - 0.1)).abs() < 1e-9);
        let (o, pct, t) = trade_until(&x, e, false, (100, 50), 1_500);
        assert_eq!((o, t), (Outcome::Neither, 1_000));
        assert!((pct - (3.0 - 0.1)).abs() < 1e-9);
    }
}
