use super::*;

fn lot(t_in: i64, t_out: i64, p_out: f64, how: u8) -> Lot {
    Lot {
        file: 0,
        cell: 12,
        phase: "0".into(),
        job: "j".into(),
        coin: "AAA".into(),
        pos: "1".into(),
        lot: "1".into(),
        sd: 1,
        rung: "100".into(),
        t_in,
        p_in: 100.0,
        t_out,
        p_out,
        how,
        net_bps: -200.0,
        net_usd: -10.0,
        mfe_bps: 0.0,
        mae_bps: 0.0,
        size_usd: None,
        taker_netted: false,
        planned: None,
    }
}

const KEYS: &str = "mx=1;mr=P;mi=0;mo=125;mw=250;ml=100;mt=2;mf=12;ms=104;mg=42";

/// A long stopped at the print of 10 000: each later sale fills at the first print of the SELLERS' side (`bm` true) at or after trigger + N,
/// keeps the run's slippage, and at N = `ml` is the stored exit.
#[test]
fn a_later_sale_fills_at_the_first_sellers_print_from_trigger_plus_n() {
    let t = [0, 10_000, 10_050, 10_100, 10_120, 10_250, 10_300, 11_000];
    let p = [100.0, 98.0, 97.0, 96.5, 96.0, 99.0, 95.0, 95.0];
    let bm = [false, true, true, false, true, false, true, true];
    let tape = Prints {
        t: &t,
        p: &p,
        bm: &bm,
    };
    // stored: the first seller from 10 100 is the print of 10 120, 0.02 worse than it
    let l = lot(0, 10_120, 95.98, HOW_STOP);
    let cfg = signal_cfg(KEYS).unwrap();
    let (touch, at, same, _) = later(&tape, &l, 120, &[100, 150, 1000], &cfg).unwrap();
    assert!(same);
    assert_eq!(touch, 10_000);
    let got: Vec<(i64, i64)> = at
        .iter()
        .map(|m| (m.t, (m.p * 100.0).round() as i64))
        .collect();
    assert_eq!(got, vec![(10_120, 9598), (10_300, 9498), (11_000, 9498)]);
    // a gap that names no print is refused: the trigger is never guessed
    assert!(later(&tape, &l, 119, &[100], &cfg).is_err());
    let m = moved(&l, &at[1]);
    assert_eq!(m.t_out, 10_300);
    assert!((m.net_bps - (-300.0)).abs() < 1e-6);
    assert!((m.notional() - l.notional()).abs() < 1e-9);
    assert!((m.net_usd - l.notional() * -300.0 * 1e-4).abs() < 1e-9);
}

/// A MACD break between the run's delay and a later moment is marked; one after it is not, and the lot keeps the stop either way.
#[test]
fn a_signal_that_fills_before_the_later_sale_is_marked() {
    // a fall that speeds up for 400 s, 60 s of rise after the fill (the histogram crosses up), then a fall: rule P breaks after the cross
    let mut t = Vec::new();
    let mut p = Vec::new();
    for i in 0..1600_i32 {
        t.push(i64::from(i) * 250);
        p.push(120.0 - f64::from(i * i) * 8e-6);
    }
    let low = *p.last().unwrap();
    for i in 1..=240_i32 {
        t.push(399_750 + i64::from(i) * 250);
        p.push(low + f64::from(i) * 0.05);
    }
    for i in 1..400_i32 {
        t.push(459_750 + i64::from(i) * 250);
        p.push(low + 12.0 - f64::from(i) * 0.05);
    }
    let bm = vec![true; t.len()];
    let tape = Prints {
        t: &t,
        p: &p,
        bm: &bm,
    };
    let cfg = signal_cfg(KEYS).unwrap();
    let l = lot(400_000, 0, 0.0, HOW_STOP);
    let first = signal_fill(&tape, &l, i64::MAX / 2, &cfg).expect("a break");
    let at_signal = t[first];
    // the stop triggered 1 000 ms before the signal's own fill
    let k = t.partition_point(|&v| v < at_signal - 1000);
    let stopped = lot(400_000, t[k + 1], p[k + 1], HOW_STOP);
    let gap = t[k + 1] - t[k];
    let (_, at, same, early) = later(&tape, &stopped, gap, &[100, 2000], &cfg).unwrap();
    assert!(same && !early);
    assert_eq!(
        at.iter().map(|m| m.signal_first).collect::<Vec<_>>(),
        vec![false, true]
    );
}

/// Every grid has its own bar offset; a grid the list lacks is no default.
#[test]
fn the_grid_offsets_are_read_as_written() {
    let by = offsets("0:125,250:187,500:0,750:62").unwrap();
    let got: Vec<(&str, i64)> = by.iter().map(|(g, m)| (g.as_str(), *m)).collect();
    assert_eq!(got, vec![("0", 125), ("250", 187), ("500", 0), ("750", 62)]);
    assert!(offsets("0").is_err());
}
