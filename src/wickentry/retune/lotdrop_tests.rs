//! Tests of the S-part lot filter (`lotdrop.rs`).

use super::lotdrop::{LotDrop, HEAD};
use crate::wickentry::engine::Fill;
use crate::wickentry::macd::Shape;
use std::collections::HashMap;

fn fill(sd: f64, rung: usize, t_in: i64, net: f64) -> Fill {
    Fill {
        rung,
        sd,
        ie: 0,
        t_in,
        p_in: 1.0,
        level: 1.0,
        centre: 1.0,
        sigma: 0.0,
        unit: 0.0,
        target: 0.0,
        sec: 0,
        kx: 0,
        t_out: t_in + 1_000,
        p_out: 1.0,
        how: 0,
        net,
        mfe: 0.0,
        mae: 0.0,
        nth: 0,
        share: 0.0,
        nsame: 0,
        shape: Shape::NONE,
        w: 1.0,
        m_in: f64::NAN,
        parts: 0,
        r: 0.0,
    }
}

fn ids() -> HashMap<String, u16> {
    [("AAAUSDT", 0u16), ("BBBUSDT", 1)]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect()
}

fn usd(f: &Fill) -> f64 {
    f.net * 0.05
}

#[test]
fn a_file_with_a_header_only_takes_nothing_out() {
    let d = LotDrop::parse(&format!("{HEAD}\n"), &ids()).unwrap();
    assert!(d.is_empty());
    let mut v = vec![fill(1.0, 0, 10, 5.0), fill(-1.0, 1, 20, -3.0)];
    let before = v.len();
    assert_eq!(d.take_out(0, &mut v, 1_000, usd), (0, 0.0));
    assert_eq!(v.len(), before);
}

#[test]
fn a_bad_file_is_refused_loudly() {
    let i = ids();
    assert!(LotDrop::parse("", &i).is_err());
    assert!(LotDrop::parse("coin\tside\n", &i).is_err());
    let h = format!("{HEAD}\n");
    assert!(LotDrop::parse(&format!("{h}CCCUSDT\t1\t0\t10\n"), &i).is_err());
    assert!(LotDrop::parse(&format!("{h}AAAUSDT\t2\t0\t10\n"), &i).is_err());
    assert!(LotDrop::parse(&format!("{h}AAAUSDT\t1\tx\t10\n"), &i).is_err());
    assert!(LotDrop::parse(&format!("{h}AAAUSDT\t1\t0\n"), &i).is_err());
    assert!(LotDrop::parse(&format!("{h}AAAUSDT\t1\t0\t10\textra\n"), &i).is_err());
    let twice = format!("{h}AAAUSDT\t1\t0\t10\nAAAUSDT\t1\t0\t10\n");
    assert!(LotDrop::parse(&twice, &i).is_err());
}

/// The key is the whole lot: the coin, the side, the rung and the entry time; the others stay in their order, only the lots that entered before `ms1` are counted, with their net by `usd`.
#[test]
fn a_lot_is_out_by_its_whole_key_and_the_rest_keeps_its_order() {
    let text = format!("{HEAD}\nAAAUSDT\t1\t2\t100\nAAAUSDT\t-1\t0\t200\nBBBUSDT\t1\t2\t100\nAAAUSDT\t1\t0\t5000\n");
    let d = LotDrop::parse(&text, &ids()).unwrap();
    assert_eq!(d.len(), 4);
    let mut v = vec![
        fill(1.0, 2, 100, 40.0),   // out: coin 0, long, rung 2, t 100
        fill(1.0, 1, 100, 10.0),   // stays: another rung
        fill(-1.0, 2, 100, 11.0),  // stays: another side
        fill(1.0, 2, 101, 12.0),   // stays: another time
        fill(-1.0, 0, 200, -20.0), // out: coin 0, short, rung 0, t 200
        fill(1.0, 0, 5_000, 99.0), // out, but it entered at or after ms1: taken out of the walk, not counted
    ];
    let (n, net) = d.take_out(0, &mut v, 5_000, usd);
    assert_eq!(n, 2);
    assert!((net - (40.0 * 0.05 + -20.0 * 0.05)).abs() < 1e-12);
    let left: Vec<(usize, i64)> = v.iter().map(|f| (f.rung, f.t_in)).collect();
    assert_eq!(left, vec![(1, 100), (2, 100), (2, 101)]);
    // the same key of the other coin is a different lot
    let mut w = vec![fill(1.0, 2, 100, 7.0), fill(-1.0, 0, 200, 8.0)];
    let (n, net) = d.take_out(1, &mut w, 5_000, usd);
    assert_eq!(n, 1);
    assert!((net - 7.0 * 0.05).abs() < 1e-12);
    assert_eq!(w.len(), 1);
    // a coin with no key in the file loses nothing
    let mut z = vec![fill(1.0, 2, 100, 7.0)];
    assert_eq!(d.take_out(5, &mut z, 5_000, usd), (0, 0.0));
    assert_eq!(z.len(), 1);
}
