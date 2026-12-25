use super::grid::{self, Item, Read, What};
use super::list::{kind, Kind, Order};
use super::rows::{self, on_grid, on_level, step, way_end, y};

/// A price x 1e8.
fn e8(x: i64, hundredths: i64) -> i64 {
    x * 100_000_000 + hundredths * 1_000_000
}

#[test]
fn the_step_is_two_figures_of_the_price() {
    // 2.35 -> 0.1; 99 999 -> 1 000; 0.000 012 34 -> 0.000 001
    assert_eq!(step(e8(2, 35)), e8(0, 10));
    assert_eq!(step(e8(99_999, 0)), e8(1_000, 0));
    assert_eq!(step(1_234), 100);
    assert_eq!(step(e8(10, 0)), e8(1, 0));
}

#[test]
fn crossed_only_where_the_last_price_has_passed_the_level() {
    let (p0, p1, level) = (e8(2, 28), e8(2, 33), e8(2, 30));
    // the last price has stood above 2.30 the whole second: only a stop by the mark is set off there anew
    let end = way_end(true, p0, p1, e8(2, 40)).unwrap();
    assert_eq!(end, p1);
    assert!(on_grid(true, end, end - p0, e8(0, 10), 0));
    assert!(on_level(true, end, end - p0, level));
    // the last price was under the level in that second: the way ends at it and the level is not in the way
    let end = way_end(true, p0, p1, e8(2, 29)).unwrap();
    assert_eq!(end, e8(2, 29));
    assert!(!on_grid(true, end, end - p0, e8(0, 10), 0));
    // standing exactly on the level counts as passed; the row before standing on it does not
    let end = way_end(true, p0, p1, level).unwrap();
    assert!(on_grid(true, end, end - p0, e8(0, 10), 0));
    assert!(!on_grid(true, p1, p1 - level, e8(0, 10), 0));
    // no way: the last price is not beyond the row before, or there is none
    assert_eq!(way_end(true, p0, p1, p0), None);
    assert_eq!(way_end(true, p0, p1, 0), None);
    // the same downwards
    let end = way_end(false, e8(2, 32), e8(2, 27), e8(2, 20)).unwrap();
    assert!(on_grid(false, end, e8(2, 32) - end, e8(0, 10), 0));
    assert!(on_level(false, end, e8(2, 32) - end, level));
    let end = way_end(false, e8(2, 32), e8(2, 27), e8(2, 31)).unwrap();
    assert!(!on_grid(false, end, e8(2, 32) - end, e8(0, 10), 0));
}

#[test]
fn a_dealt_shift_keeps_the_step() {
    let (end, way, s) = (e8(2, 33), e8(0, 5), e8(0, 10));
    let mut hits = 0;
    for shift in (0..s).step_by(100_000) {
        let a = on_grid(true, end, way, s, shift);
        assert_eq!(a, on_grid(true, end, way, s, shift + s));
        assert_eq!(a, on_grid(true, end + s, way, s, shift));
        hits += i64::from(a);
    }
    // a way half a step long holds a price of half of all the grids
    assert_eq!(hits, s / 100_000 / 2);
    let item = Item {
        group: 0,
        cluster: 1,
        coin: 1,
        up: true,
        end,
        way,
        what: What::Grid(s),
        y: [0.0; 2],
    };
    assert!(item.crossed(None));
    // the dealt bits give a shift inside one step: 0 is the true grid, the top is one unit short of it
    assert!(item.crossed(Some(0)));
    assert!(item.crossed(Some(u64::MAX)));
    assert!(!item.crossed(Some(u64::MAX / 2)));
}

#[test]
fn the_statistic_is_the_difference_inside_the_group() {
    let item = |group, end, y| Item {
        group,
        cluster: 0,
        coin: 0,
        up: true,
        end,
        way: 5,
        what: What::Grid(100),
        y: [y, 0.0],
    };
    // group 0: crossed 3, not 1; group 1 has no crossed row and says nothing
    let items = [item(0, 102, 3.0), item(0, 150, 1.0), item(1, 150, 9.0)];
    assert!((grid::statistic(&items, 2, |_| None)[0] - 2.0).abs() < 1e-12);
}

#[test]
fn the_kinds_of_a_second() {
    let s = 1_000_000;
    let order = |t: i64, gap: i64, buy: bool| Order {
        t: s + t,
        e: s + t + gap,
        buy,
        usd: 100.0,
    };
    let of = |v: &[Order]| kind(v, s, true, true, true);
    assert_eq!(of(&[]), Kind::None);
    assert_eq!(of(&[order(200, 1007, true)]), Kind::One);
    // shown 300 ms after its trade: two orders and more, the first 1 007 ms before the event
    assert_eq!(of(&[order(900, 300, true)]), Kind::More);
    // a window that opened in this second and showed an order of the next one: hidden
    assert_eq!(of(&[order(1_100, 200, true)]), Kind::Hidden);
    assert_eq!(of(&[order(200, 1007, false)]), Kind::OtherSide);
    assert_eq!(of(&[order(200, 1500, true)]), Kind::Late);
    assert_eq!(of(&[order(2_500, 1007, true)]), Kind::None);
    assert_eq!(kind(&[], s, true, false, true), Kind::NoFile);
    assert_eq!(kind(&[], s, true, true, false), Kind::Silent);
}

#[test]
fn y_of_an_empty_window() {
    assert!((y(0.0, 0.0, 10.0)).abs() < 1e-12);
    assert!((y(0.0, 90.0, 10.0) - (0.1f64).ln()).abs() < 1e-12);
    assert!((y(990.0, 0.0, 10.0) - (100.0f64).ln()).abs() < 1e-12);
    assert_eq!(rows::size_bin(-0.3), 0);
    assert_eq!(rows::size_bin(2.9999), 4);
}

#[test]
fn the_borders_of_the_word() {
    let read = |size: f64, under: usize, hi: f64| Read {
        raw: size,
        size,
        lo: size - 0.01,
        hi,
        under,
        by_coin: false,
    };
    let stops = "stops by the mark stand at round prices";
    assert_eq!(
        grid::word(&read(0.1, 976, 0.2), &read(0.049, 0, 0.0), 0.01),
        stops
    );
    // 975 of 1 000 is not above 975
    assert_eq!(
        grid::word(&read(0.1, 975, 0.2), &read(0.0, 0, 0.0), 0.01),
        "not decidable"
    );
    // half in the later window is not under half
    assert_eq!(
        grid::word(&read(0.1, 1000, 0.2), &read(0.05, 0, 0.0), 0.01),
        "flow at round prices, not the mark's"
    );
    assert_eq!(
        grid::word(&read(0.1, 1000, 0.2), &read(0.0, 0, 0.0), -0.01),
        "flow at round prices"
    );
    assert_eq!(
        grid::word(&read(0.0, 500, 0.049), &read(0.0, 0, 0.0), 0.0),
        "not at round prices"
    );
}

#[test]
fn the_tree_finds_what_a_plain_search_finds() {
    let pts: Vec<[f64; 5]> = (0..500u64)
        .map(|i| {
            std::array::from_fn(|k| {
                let h = super::hash(&[i, u64::try_from(k).unwrap()]) % 1000;
                f64::from(u32::try_from(h).unwrap())
            })
        })
        .collect();
    let tree = super::q1::Tree::new(pts.clone());
    let q = [500.0, 100.0, 900.0, 300.0, 700.0];
    let mut plain: Vec<f64> = pts
        .iter()
        .map(|p| p.iter().zip(&q).map(|(a, b)| (a - b) * (a - b)).sum())
        .collect();
    plain.sort_by(f64::total_cmp);
    let got: Vec<f64> = tree.nearest(&q).iter().map(|x| x.0).collect();
    assert_eq!(got, plain[..5].to_vec());
}
