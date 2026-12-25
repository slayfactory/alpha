use super::data::{dedup, forced_buys};
use super::fetch::{pack, unpack, url, Liq, Trade};
use super::read::goes_on;
use super::stats::{dealt, diff, part, Item};
use super::{banned, known_at, push, Blow, Print, D0, DAY};

fn p(t: i64, px: f64, usd: f64, sell: bool) -> Print {
    Print {
        t,
        p: px,
        usd,
        sell,
    }
}

fn blow(dir: i64) -> Blow {
    Blow {
        coin: "AUSDT".into(),
        dir,
        t0: 10_000,
        t_e: 30_000,
        ref_px: 100.0,
        size: 0.06,
        step_pct: 0.001,
        open: true,
    }
}

#[test]
fn known_at_is_the_first_print_five_away_in_the_sticks_way() {
    let tape = [
        p(9_000, 106.0, 1.0, false),
        p(10_000, 104.9, 1.0, false),
        p(10_500, 105.0, 1.0, false),
        p(11_000, 107.0, 1.0, false),
    ];
    assert_eq!(known_at(&tape, &blow(1)), Some(10_500));
    assert_eq!(known_at(&tape, &blow(-1)), None);
}

#[test]
fn push_takes_the_sticks_side_of_the_last_second_against_the_hour() {
    let tape = [
        p(1_000_000 - 2000, 1.0, 3600.0, true),
        p(1_000_000 - 100, 1.0, 50.0, false),
        p(1_000_000, 1.0, 9.0, true),
    ];
    assert!((push(&tape, 1_000_000, 1) - 50.0).abs() < 1e-9);
}

#[test]
fn goes_on_needs_the_one_before_the_two_back() {
    let up = [
        p(10_000, 100.0, 1.0, false),
        p(11_000, 105.0, 1.0, false),
        p(12_000, 106.1, 1.0, false),
    ];
    assert!(goes_on(&up, 10_000, 11_000, 1));
    let back = [
        p(10_000, 100.0, 1.0, false),
        p(11_000, 105.0, 1.0, false),
        p(12_000, 102.8, 1.0, true),
        p(13_000, 107.0, 1.0, false),
    ];
    assert!(!goes_on(&back, 10_000, 11_000, 1));
    let late = [
        p(10_000, 100.0, 1.0, false),
        p(11_000, 105.0, 1.0, false),
        p(72_000, 108.0, 1.0, false),
    ];
    assert!(!goes_on(&late, 10_000, 11_000, 1));
}

#[test]
fn a_ban_holds_to_the_minute_of_its_end() {
    let at = |d: i64, h: i64, m: i64| (D0 + d) * DAY + (h * 60 + m) * 60_000;
    assert!(banned("PTBUSDT", at(21, 0, 0)));
    assert!(banned("PTBUSDT", at(22, 9, 0) + 59_999));
    assert!(!banned("PTBUSDT", at(22, 9, 1)));
    assert!(!banned("BTCUSDT", at(21, 0, 0)));
}

#[test]
fn doubles_are_dropped_and_flip_turns_the_side() {
    let r = Liq {
        t: 5,
        recv: 6,
        e: 5,
        buy: true,
        q: 1.0,
        p: 2.0,
    };
    let mut v = vec![r, Liq { recv: 9, ..r }, Liq { q: 3.0, ..r }];
    assert_eq!(dedup(&mut v), 1);
    assert!(forced_buys(&r, 2, &[]));
    assert!(!forced_buys(&r, 2, &[2]));
}

#[test]
fn trades_are_packed_without_loss_and_the_url_is_the_vendors() {
    let v = vec![
        Trade {
            t: 1,
            p: 0.000_012_3,
            q: 4.5,
            sell: true,
        },
        Trade {
            t: 2,
            p: 3.0,
            q: 1.0,
            sell: false,
        },
    ];
    assert_eq!(unpack(&pack(&v)), v);
    assert_eq!(url(1, "A-USDT-SWAP", 0, false).unwrap(), "https://api.cryptohftdata.com/v1/download?file=okx_futures/1970-01-01/00/A-USDT-SWAP_liquidations.parquet");
}

#[test]
fn the_difference_is_at_equal_cells() {
    let i = |x: f64, with: bool, cell: u32| Item {
        x,
        n: 1.0,
        with,
        cell,
        coin_day: 0,
        block: 0,
    };
    // inside each cell the row changes nothing; raw shares differ only by the mix of cells
    let v = [
        i(1.0, true, 1),
        i(1.0, true, 1),
        i(1.0, false, 1),
        i(0.0, true, 2),
        i(0.0, false, 2),
        i(0.0, false, 2),
    ];
    assert!(diff(v.iter()).abs() < 1e-12);
    let d = dealt(&v);
    assert_eq!(d.iter().filter(|x| x.with && x.cell == 1).count(), 2);
    assert_eq!(part(&[1.0, 2.0, 3.0], 3.0, 3), 2);
    assert_eq!(part(&[1.0, 2.0, 3.0], 1.0, 3), 0);
}
