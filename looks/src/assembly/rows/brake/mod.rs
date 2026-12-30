//! H-635 (`kb/task/TK-1125/brake.md`): the brake on version 4's size after losses - the deal (`sim`) and a lot's way into it.
//! Owner: «13% просадка мне не нравится» · «меня интересует всегда просадка и риск ревард».

pub(in crate::assembly) mod gas;
pub(in crate::assembly) mod sim;
pub(in crate::assembly) mod tail;

use anyhow::Result;

use self::sim::Lot1;
use super::{Prep, CAP};
use crate::riskset::money::{taking, Trade};

/// The lot sent at `size x factor`.
pub(in crate::assembly) fn traded(p: &Prep, factor: f64) -> Trade<'_> {
    let size = p.size.min(CAP) * factor;
    match &p.take {
        Some((price, share, quals)) => taking(&p.lot, size, *price, *share, quals.iter().copied()),
        None => taking(&p.lot, size, p.lot.p_in, 0.0, std::iter::empty()),
    }
}

pub(in crate::assembly) fn lot1(p: &Prep, factors: &[f64]) -> Lot1 {
    Lot1 {
        send: p.lot.send(),
        t_in: p.lot.t_in,
        long: p.lot.sd > 0,
        key: 0,
        coin: 0,
        stick: false,
        big: None,
        size: p.size.min(CAP),
        at: factors
            .iter()
            .map(|&f| {
                let t = traded(p, f);
                (f, t.pieces.iter().map(|x| (x.t, x.freed, x.pnl)).collect())
            })
            .collect(),
    }
}

pub(in crate::assembly) fn on_threads<T: Send>(
    threads: usize,
    n: usize,
    f: impl Fn(usize) -> T + Sync,
) -> Result<Vec<T>> {
    let threads = threads.max(1);
    let f = &f;
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                scope.spawn(move || {
                    (w..n)
                        .step_by(threads)
                        .map(|k| (k, f(k)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow::anyhow!("a replay failed")))
            .collect::<Result<Vec<_>>>()
    })?;
    let mut all: Vec<(usize, T)> = parts.into_iter().flatten().collect();
    all.sort_by_key(|x| x.0);
    Ok(all.into_iter().map(|x| x.1).collect())
}
