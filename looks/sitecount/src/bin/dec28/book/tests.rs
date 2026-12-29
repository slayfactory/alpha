//! TK-1125: the period reader's order under the version's size rule.

use sitecount::count::{Body, Lot};
use sitecount::feed::Feed;

use super::{deal, sides};
use crate::{DAY_MS, DEC1};

const AT: i64 = DEC1 * DAY_MS;

fn book() -> Feed {
    Feed {
        coins: vec!["AAAUSDT".to_string()],
        lots: vec![Lot {
            grid: 0,
            coin: 0,
            sd: 1,
            t_in: AT,
            t_out: AT + 1_000,
            p_in: 1.0,
            stop_px: 0.99,
            net: 0.02,
            size: 100.0,
            usd: 1e9,
            past: 1e9,
            body: Some(Box::new(Body {
                month: 12,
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
            })),
        }],
    }
}

/// $ of the lot's order as dealt under the side table's factor.
fn size(factor: &str) -> f64 {
    let book = book();
    let text = format!(
        "coin\tt_in\tt_send\tbehind\tscale\tsizes\tvol24\tunreturned\nAAAUSDT\t{AT}\t{}\t\t{factor}\t1\t\t0\n",
        AT - 4
    );
    let side = sides("stick-0.tsv", &text, &book).unwrap();
    let (c, _) = deal(&book, &side, 0, 0.5, false);
    c.taken.first().unwrap().size
}

#[test]
fn a_lot_with_a_factor_under_one_is_counted_at_that_factor() {
    let whole = size("1");
    assert!(whole > 0.0);
    assert!((size("0.25") - 0.25 * whole).abs() < 1e-9);
}
