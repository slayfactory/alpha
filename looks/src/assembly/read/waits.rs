//! H-643 (`kb/task/TK-1125/stick-wait.md`): a stopped lot under the limit at the stop with each wait asked, by the page's own
//! rule of that limit (`limit_sale`), and the ms by which the limit's prints gave the lot's size.

use super::{limit_sale, quals, Lot, Prints, Walked};

/// A stopped lot under each wait.
pub struct Waits {
    /// the limit took at its arrival: no row's wait changes the lot
    pub at_once: bool,
    /// ms from the limit's arrival by which its prints gave the lot's size; `None` = not within the longest wait
    pub filled_ms: Option<i64>,
    /// one to each wait asked: the exit's (ms, net), `None` = the stored one (a wait of 0 = the market at the send)
    pub exits: Vec<Option<(i64, f64)>>,
    /// a resting limit of some wait whose later market sale the walk had not: that row keeps the stored exit
    pub unwalked: bool,
}

/// `None` = no print at or past the stop (the lot keeps its stored exit, as the page's).
pub(super) fn read(x: &Prints, l: &Lot, flight: i64, w: &Walked, waits: &[i64]) -> Option<Waits> {
    let sd = f64::from(l.sd);
    let after = x.t.partition_point(|&t| t < l.t_in);
    let crossed = (after..x.t.len()).find(|&i| {
        x.p.get(i)
            .is_some_and(|&p| sd * (p - l.stop_px) <= l.stop_px * 1e-9)
    })?;
    let trigger = (*x.t.get(crossed)?).max(l.t_in + flight);
    let longest = waits.iter().copied().max().unwrap_or(0);
    let mut unwalked = false;
    let exits = waits
        .iter()
        .map(|&wait| {
            if wait == 0 {
                return None;
            }
            let sale = limit_sale(x, l, flight, trigger, w, (0.0, wait));
            unwalked |= sale.unwalked;
            sale.stop
        })
        .collect();
    let at_once = limit_sale(x, l, flight, trigger, w, (0.0, longest))
        .may
        .is_none();
    let from = trigger + flight;
    let filled_ms = (!at_once)
        .then(|| {
            let need = l.size / l.p_in;
            let mut got = 0.0;
            quals(
                x,
                l.sd,
                l.stop_px,
                l.step,
                from,
                from + longest,
                f64::INFINITY,
            )
            .into_iter()
            .find(|&(_, coins)| {
                got += coins;
                got >= need
            })
            .map(|(t, _)| t - from)
        })
        .flatten();
    Some(Waits {
        at_once,
        filled_ms,
        exits,
        unwalked,
    })
}
