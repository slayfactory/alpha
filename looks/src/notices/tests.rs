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
