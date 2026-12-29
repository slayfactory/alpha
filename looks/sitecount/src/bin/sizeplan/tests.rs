//! What the size plan's rule changes of one order: the ceiling, the weight and the hold of a lot without a book.

use sitecount::count::{Body, Lot, Rule};
use sitecount::{MAKER, TAKER};

use crate::data::{Grid, Stick};
use crate::measure::Side;
use crate::p1_stays;
use crate::rule::{Plan, Run, Weight, PAGE, START};

/// The long's border of the engine's size rule, $.
const BORDER: f64 = 35_425.0;

fn body() -> Body {
    Body {
        month: 2,
        ruled: true,
        listed: true,
        how4: false,
        scale: 1.0,
        others: 0.0,
        mfe: 0.0,
        mae: 0.0,
        tape: 0.0,
        exit: None,
        early: None,
        late: None,
        stop: None,
        take: None,
    }
}

/// One long with its stop 1 % under it and so much $ behind its stick.
fn grid(behind: Option<f64>) -> Grid {
    Grid {
        lots: vec![Lot {
            grid: 0,
            coin: 0,
            sd: 1,
            t_in: 0,
            t_out: 10,
            p_in: 1.0,
            stop_px: 0.99,
            net: 0.0,
            size: 100.0,
            usd: 1e9,
            past: 1e9,
            body: Some(Box::new(body())),
        }],
        sticks: vec![Stick {
            ahead: 0,
            behind,
            scale: 1.0,
            sizes: true,
        }],
    }
}

/// The page's order of that lot: 1 % of 500 $ at the stop.
fn page_order() -> f64 {
    START * 0.01 / (0.01 + MAKER + TAKER)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn an_order_is_at_most_the_ceilings_share_of_the_book() {
    let g = grid(Some(1_000.0));
    let plan = Plan {
        weight: Weight::Listed,
        ceil: Some(0.005),
        ..PAGE
    };
    assert!(near(Run::new(plan, &g, false).order(0, 0, 400.0), 5.0));
}

#[test]
fn the_weight_of_every_lot_takes_the_border_so_many_times() {
    let g = grid(Some(BORDER));
    let plan = Plan {
        weight: Weight::Every(2.0),
        ..PAGE
    };
    let mut run = Run::new(plan, &g, false);
    let order = run.order(0, 0, page_order());
    assert!(near(run.size(0, &body(), order), order / 2.0));
}

#[test]
fn a_lot_without_a_book_is_at_most_the_pages_order() {
    let g = grid(None);
    let plan = Plan {
        weight: Weight::Listed,
        ..PAGE
    };
    let order = Run::new(plan, &g, false).order(0, 0, 10_000.0);
    assert!(near(order, page_order()));
}

#[test]
fn p1_stays_on_more_money_at_a_bad_case_within_a_point() {
    let side = |usd: f64, bad: f64| Side {
        usd,
        bad,
        ..Side::default()
    };
    let p0 = side(100.0, 6.0);
    assert!(p1_stays(&p0, &side(100.1, 7.0)));
    assert!(!p1_stays(&p0, &side(100.0, 5.0)));
    assert!(!p1_stays(&p0, &side(200.0, 7.01)));
}
