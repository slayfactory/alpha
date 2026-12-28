use super::{deal, Blocks, Clock, Order, Run};
use crate::riskset::lots::{Lot, DAY_MS};
use crate::riskset::money::taking;

fn lot(coin: &str, sd: i8, t_in: i64, t_out: i64, net: f64) -> Lot {
    Lot {
        grid: 0,
        coin: coin.to_owned(),
        sd,
        t_in,
        t_out,
        t_arrive: t_in - 1,
        flight: 4,
        p_in: 1.0,
        p_out: 1.0,
        how: String::new(),
        stop_px: 0.99,
        size: 100.0,
        net,
        extreme: 1.0,
        step: 0.001,
        fine: true,
        behind: None,
        book: true,
        quals: Vec::new(),
        lim: 1.0,
        path: Vec::new(),
        mfe_r: 0.0,
        mae_r: 0.0,
    }
}

fn order(l: &Lot, stick: bool, size: f64) -> Order<'_> {
    Order {
        stick,
        trade: taking(l, size, 1.0, 0.0, std::iter::empty()),
    }
}

#[test]
fn between_the_streams_one_lot_a_coin_and_side_and_five_hundred_dollars() {
    let v4 = [lot("A", 1, 100, 200, 0.01), lot("B", 1, 300, 400, 0.01)];
    let s = [
        lot("A", 1, 150, 160, 0.01),
        lot("A", -1, 150, 160, 0.01),
        lot("B", 1, 250, 350, 0.01),
        lot("C", 1, 260, 270, 0.01),
    ];
    let got = deal(
        v4.iter().map(|l| order(l, false, 100.0)).collect(),
        s.iter().map(|l| order(l, true, 100.0)).collect(),
    );
    let names: Vec<(&str, i8, bool)> = got
        .iter()
        .map(|o| (o.trade.l.coin.as_str(), o.trade.l.sd, o.stick))
        .collect();
    // S on A long waits out version 4; version 4 on B is pushed out by the open S lot
    assert_eq!(
        names,
        [
            ("A", 1, false),
            ("A", -1, true),
            ("B", 1, true),
            ("C", 1, true)
        ]
    );
    let over = deal(
        vec![order(&v4[0], false, 450.0)],
        vec![order(&s[3], true, 100.0)],
    );
    assert_eq!(over.len(), 2, "the first lot has left at 200");
    let held = deal(
        vec![order(&v4[0], false, 450.0)],
        vec![order(&s[1], true, 100.0)],
    );
    assert_eq!(held.len(), 1);
}

#[test]
fn a_fall_spans_blocks_and_a_block_wraps_the_range() {
    let mut a = Run::default();
    a.push(5.0);
    a.push(-2.0);
    let mut b = Run::default();
    b.push(-4.0);
    b.push(10.0);
    a.then(b);
    assert_eq!((a.sum, a.high, a.fall), (9.0, 9.0, 6.0));
    let l = [
        lot("A", 1, 0, 10, -0.02),
        lot("A", 1, 3 * DAY_MS, 3 * DAY_MS + 10, 0.01),
    ];
    let v: Vec<_> = l
        .iter()
        .map(|l| taking(l, 100.0, 1.0, 0.0, std::iter::empty()))
        .collect();
    let blocks = Blocks::new(&v, 0, 4);
    // the block that starts on the last day holds it and the first two
    assert!((blocks.by[0][3].sum - (1.0 - 2.0)).abs() < 1e-12);
    assert!((blocks.usd(&[0, 3]) - (-2.0 - 1.0) / 4.0).abs() < 1e-12);
}

#[test]
fn the_clock_of_three_words() {
    assert_eq!(
        Clock::parse("4:8504:8704").unwrap(),
        Clock {
            flight: 4,
            v4: 8504,
            s: 8704
        }
    );
    assert!(Clock::parse("4:8504").is_err());
}
