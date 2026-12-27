use super::read::Read;
use super::tables::{planned, MAKER, TAKER};
use crate::riskset::lots::Lot;

fn lot() -> Lot {
    Lot {
        grid: 0,
        coin: "X".to_string(),
        sd: -1,
        t_in: 0,
        t_out: 100,
        t_arrive: 0,
        flight: 4,
        p_in: 100.0,
        p_out: f64::NAN,
        how: String::new(),
        stop_px: 102.0,
        size: 100.0,
        net: -0.03,
        extreme: 100.0,
        step: 0.1,
        fine: true,
        behind: None,
        book: false,
        quals: Vec::new(),
        lim: f64::NAN,
        path: Vec::new(),
        mfe_r: 0.0,
        mae_r: 0.0,
    }
}

#[test]
fn a_short_stopped_loses_the_stop_and_the_fees_at_its_price() {
    let want = -0.02 - MAKER - TAKER * 1.02;
    assert!((planned(&lot()) - want).abs() < 1e-12);
}

#[test]
fn the_adverse_excursion_grows_with_time() {
    let r = Read {
        against: vec![(5, 0.01), (20, 0.03)],
        ..Read::default()
    };
    assert_eq!(r.against_to(4), 0.0);
    assert_eq!(r.against_to(10), 0.01);
    assert_eq!(r.against_to(30), 0.03);
}
