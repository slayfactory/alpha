use super::*;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
}

fn lot(coin: &str, t_in: i64, t_out: i64, net: f64) -> Trade {
    Trade {
        phase: "0".into(),
        job: "j".into(),
        coin: coin.into(),
        pos: "1".into(),
        lot: "1".into(),
        sd: 1,
        t_in,
        t_out,
        how: 4,
        p_in: 1.0,
        p_out: 1.0,
        filled: 0.0,
        mfe: 0.02,
        mae: -0.01,
        size: 0.0,
        planned: 0.0,
        partial: false,
        net,
        real: net,
        deep: net,
        unknown: false,
        taken: false,
    }
}

const FEES: f64 = (MAKER_BPS + TAKER_BPS) * 1e-4;

#[test]
fn an_order_risks_lev_percent_of_the_deposit_and_is_at_most_lev_of_it() {
    // a 1 % stop: 10 $ at the stop with both fees at leverage 2 on 500 $
    close(planned(500.0, 2.0, 1.0), 10.0 / (0.01 + FEES));
    close(planned(500.0, 1.0, 1.0), 5.0 / (0.01 + FEES));
    // a stop near the price: the order is cut at 1 000 $
    close(planned(500.0, 2.0, 0.1), 1000.0);
    close(planned(500.0, 1.0, 0.1), 500.0);
}

#[test]
fn a_lot_is_capped_by_the_prints_or_by_the_deposit_and_the_closed_lots_move_it() {
    let rule = Rule {
        lev: 2.0,
        frozen: false,
        free: false,
        ceil: f64::INFINITY,
    };
    let mut t = [
        // +10 % on the 1 000 $ the prints leave of a 1 000 $ order: capped at 300 $
        lot("A", 0, 10, 0.1),
        // the next second the deposit is 530 $: the order of the near stop is 1 060 $
        lot("B", 5_000, 5_100, 0.0),
        // the same coin within a second shares the prints: 1 200 - 1 060 are left
        lot("B", 5_200, 5_300, 0.0),
    ];
    let plans = [
        Plan {
            r_pct: 0.1,
            m_usd: 300.0,
            model_net: 0.0,
        },
        Plan {
            r_pct: 0.1,
            m_usd: 5_000.0,
            model_net: 0.0,
        },
        Plan {
            r_pct: 0.1,
            m_usd: 1_200.0,
            model_net: 0.0,
        },
    ];
    let s = size(&mut t, &plans, rule);
    close(t[0].size, 300.0);
    close(s[0].planned, 1000.0);
    close(s[1].dep, 530.0);
    close(t[1].size, 1060.0);
    close(t[2].size, 140.0);
    assert!(t.iter().all(|x| x.taken));
    // without the market's cap the same lots are whole
    let mut free = t.clone();
    size(&mut free, &plans, Rule { free: true, ..rule });
    close(free[0].size, 1000.0);
    // a ceiling of one order cuts it before the prints and the deposit do
    let mut low = t.clone();
    size(
        &mut low,
        &plans,
        Rule {
            ceil: 200.0,
            ..rule
        },
    );
    close(low[1].size, 200.0);
}

#[test]
fn a_lot_that_does_not_fit_beside_the_open_ones_is_left_out() {
    let rule = Rule {
        lev: 1.0,
        frozen: true,
        free: false,
        ceil: f64::INFINITY,
    };
    let mut t = [lot("A", 0, 100, 0.5), lot("B", 10, 20, 0.0)];
    let plans = [
        Plan {
            r_pct: 0.1,
            m_usd: 400.0,
            model_net: 0.0,
        },
        Plan {
            r_pct: 0.1,
            m_usd: 900.0,
            model_net: 0.0,
        },
    ];
    size(&mut t, &plans, rule);
    assert!(t[0].taken && !t[1].taken);
    close(t[1].size, 500.0);
}

#[test]
fn a_band_with_no_charge_takes_the_charge_of_all_lots() {
    use super::super::Charges;
    let of = || Charges {
        bands: std::collections::BTreeMap::from([(0, 0.0092), (2, -3.5e-7)]),
        any: 0.0107,
        booked: true,
    };
    // the band of 2 has walked lots, their charge is nothing; the band of 1 has none
    close(of().of_band(2), 0.0);
    close(of().without_zero_bands().of_band(2), 0.0107);
    close(of().without_zero_bands().of_band(1), 0.0107);
    close(of().without_zero_bands().of_band(0), 0.0092);
}
