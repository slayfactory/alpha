//! TK-1129 `kb/task/TK-1129/exit-gap.md` item 3: the colour exit's market sale in equal parts, `gap` ms apart; the stop on the
//! exchange stands all the time. Registered: `P-42` PS-1582. The arms are the money pass's scenarios `parts` and `partshalf`.
//! A part's price is this reader's: the next taker prints for its $. The walk of a book by size is not here (`xdoor gap`).

use super::late::{Left, Plan};
use super::{Sale, TAKER};

#[cfg(test)]
#[path = "parts_tests.rs"]
mod tests;

/// The last ms of prints whose $ sizes a part, and a print stamped this long before the decision is known at it.
const WINDOW_MS: i64 = 1_000;
const KNOWN_MS: i64 = 2;
/// The most parts of a lot cut by the prints.
const MOST: u32 = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Parts {
    /// equal parts; 0: as many as keep each under the $ of the last second's prints on the side we sell into
    pub n: u32,
    /// ms between two sends
    pub gap: i64,
}

/// How many parts the prints before the decision give the lot.
fn by_prints(sale: &Sale) -> u32 {
    let (tape, sold) = (sale.tape, sale.e.sd > 0);
    let from = tape.at(sale.decide - WINDOW_MS);
    let usd: f64 = (from..tape.at(sale.decide - KNOWN_MS + 1))
        .filter(|&j| tape.maker(j) == sold)
        .map(|j| tape.usd(j))
        .sum();
    let mut n = 1;
    while n < MOST && sale.e.size > usd * f64::from(n) {
        n += 1;
    }
    n
}

/// The colour exit in parts: the exit's ms is the last part's, its result the parts' mean.
pub(super) fn exit(plan: &Plan, sale: &Sale, p: Parts) -> Left {
    let (tape, level, decide) = (sale.tape, sale.level(), sale.decide);
    let n = if p.n == 0 { by_prints(sale) } else { p.n };
    let share = 1.0 / f64::from(n);
    let (mut net, mut last) = (0.0, decide);
    for i in 0..n {
        let send = decide + i64::from(i) * p.gap;
        if i > 0 {
            if let Some(at) = sale.touch(tape.at(decide + 1), level, send) {
                let (x, unfilled) = plan.stop_exit(sale, tape.ms(at) + 1);
                let rest = f64::from(n - i) * share;
                return Left::at(x.t, net + rest * x.net, true, unfilled);
            }
        }
        let (t, price) = sale.market(send + plan.door.wait(tape, send), share);
        net += share * sale.net(price, TAKER);
        last = t;
    }
    Left::at(last, net, false, false)
}
