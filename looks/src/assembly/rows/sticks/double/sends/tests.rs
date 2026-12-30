//! A sent order whose wave outlived 1 s is still a sent order: the lots' life judges none of them.

use alpha_rows::table::Stream;

use super::{case, rules, third, Coins, Count, Line, Row};
use crate::assembly::rows::member;
use crate::longline::still::FOUR;
use crate::longline::Info;
use crate::riskset::lots::DAY_MS;

#[test]
fn an_unfilled_list_order_with_a_long_wave_is_in_the_set() {
    let t = 20_600 * DAY_MS;
    let order = Line {
        grid: 0,
        coin: "AAA",
        sd: 1,
        t_blow: t,
        t_bounce: t + 2,
        arrive: t + 8,
        gone: t + 5_008,
        price: 100.0,
        blow_pct: 3.0,
    };
    let (lot, meta) = case(&order, true, 4);
    let mut still = [None; 5];
    still[FOUR] = Some(0.5);
    let info = Info {
        k: [false; 4],
        broken: false,
        range: None,
        delay: meta.delay,
        wait: meta.wait,
        still,
        ticked: false,
        minutes: 0,
    };
    let own = third();
    for row in [
        own,
        Row {
            still: false,
            ..own
        },
    ] {
        let (rule, list) = rules(&row);
        assert!(member(&row, &rule, &list, &lot, &meta, &info).is_some());
    }
}

#[test]
fn an_order_neither_in_the_table_nor_left_out_by_name_stops_the_count() {
    let mut count = Count {
        sent: 3,
        ..Count::default()
    };
    count.before("the dropped coin");
    count.order(Some(Stream::V4), Coins::List, None);
    count.order(Some(Stream::V4), Coins::List, Some("1 February"));
    let held = [(Stream::V4, false)];
    let text = count.check("r", 1, held.into_iter()).unwrap();
    assert!(text.contains("count\tr\t1\tV4\tlist\t2\t1\t1\t1 February: 1"));
    // the reader lost the order of the list and named no reason
    assert!(count.check("r", 1, std::iter::empty()).is_err());
}
