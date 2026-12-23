//! The one 500 $ deposit of a grid where orders rest side by side: the rule of `book::flight`'s resting deposit (`all_deposit.rs::rest`), on orders that
//! can also end early. An order holds nothing until it fills; a fill that leaves no room for another resting order takes that one back `delay` ms later.

use std::collections::BTreeMap;

pub const DEPOSIT: f64 = 500.0;
const RISK: f64 = 5.0;
/// Both sides as takers, the fraction the engine's planned size counts in.
const FEES: f64 = 0.0007;

#[derive(Clone, Debug, Default)]
pub struct Sent {
    /// the ms the order arrived and the ms it ended
    pub at: i64,
    pub gone: i64,
    /// the $ it would fill
    pub usd: f64,
    /// (the lot's index, exit ms, $)
    pub lots: Vec<(usize, i64, f64)>,
}

/// The size of an order that never filled: the stop is a quarter of the blow, 5 % at most.
#[must_use]
pub fn planned_usd(blow_pct: f64) -> f64 {
    let stop = (blow_pct / 4.0).min(5.0) / 100.0;
    (RISK / (stop + FEES)).min(DEPOSIT)
}

/// The lots one grid's deposit takes. `orders` in the file's order: it breaks ties of the same ms.
#[must_use]
pub fn taken(orders: &[Sent], delay: i64) -> Vec<usize> {
    let mut events: Vec<(i64, u8, usize)> = orders
        .iter()
        .enumerate()
        .flat_map(|(i, o)| [(o.at, 1, i), (o.gone, 2, i)])
        .collect();
    events.sort_unstable();
    let mut held: Vec<(i64, f64)> = Vec::new();
    // the resting orders: the time each stops to rest after a take-back
    let mut live: BTreeMap<usize, Option<i64>> = BTreeMap::new();
    let mut out = Vec::new();
    for (t, kind, i) in events {
        let Some(o) = orders.get(i) else { continue };
        held.retain(|h| h.0 > t);
        let mut used: f64 = held.iter().map(|h| h.1).sum();
        if kind == 1 {
            if used + o.usd <= DEPOSIT + 1e-9 {
                live.insert(i, None);
            }
            continue;
        }
        let Some(dead) = live.remove(&i) else {
            continue;
        };
        if dead.is_some_and(|d| d <= t) || o.lots.is_empty() {
            continue;
        }
        for &(lot, exit, usd) in &o.lots {
            out.push(lot);
            held.push((exit, usd));
            used += usd;
        }
        for (other, dead) in &mut live {
            if dead.is_none()
                && orders
                    .get(*other)
                    .is_some_and(|y| used + y.usd > DEPOSIT + 1e-9)
            {
                *dead = Some(t + delay);
            }
        }
    }
    out
}
