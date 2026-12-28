//! H-620 (`kb/task/TK-1125/exits-v4.md`): what the exits of one lot need beside the assembly's reading - the stick's size, the
//! prints of every first part's level, the post-only sale at the best price so far. The prints of a lot are read once.

use std::collections::BTreeMap;
use std::path::PathBuf;

use alpha::wickentry::macd::{bar_end, bar_of, each_bar, MacdState};
use alpha::wickentry::tape::{CoinTape, DAY_MS};
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, Context, Result};

use super::Args;
use crate::fastturn::saw::turns::{quals, Prints};
use crate::longline::{still, Study};
use crate::riskset::lots::Lot;
use crate::riskset::split;

/// The histogram's bar, ms, and its periods, bars (the engine's on 100 ms bars).
const BAR: i64 = 100;
const PERIODS: (u32, u32, u32) = (12, 104, 42);
/// The engine's warm-up: 40 times the longest period.
const WARM_BARS: i64 = 40 * 104;
/// The sign is heard only after the price was this share our way.
const ARM: f64 = 0.02;

/// The levels a first part may wait at, in this order.
pub const LEVELS: [&str; 8] = [
    "1.5%", "2%", "2.5%", "1R", "1.5R", "2R", "stick/3", "stick/2",
];
/// The level the second limit of the rest waits at.
pub const HALF_STICK: usize = 7;

/// A price and the prints that may fill an order standing there: (ms, coins).
pub type Level = (f64, Vec<(i64, f64)>);

#[derive(Default)]
pub struct Extra {
    /// the stick's largest 1 s move, %
    pub stick: f64,
    pub levels: Vec<Level>,
    /// the post-only sale at the best price so far, set at the sign
    pub post: Option<Level>,
}

/// A limit on the price step, never nearer than asked.
fn on_step(l: &Lot, share: f64) -> f64 {
    let steps = l.p_in * (1.0 + l.sign() * share) / l.step;
    let whole = if l.sd > 0 {
        (steps - 1e-6).ceil()
    } else {
        (steps + 1e-6).floor()
    };
    whole * l.step
}

/// When the sign stands: the first 100 ms bar weaker against us after one that grew our way, known once the price was `ARM`
/// ours and while the lot is open.
fn turn(x: &Prints, l: &Lot, off: i64) -> Option<i64> {
    let sd = l.sign();
    let after = x.t.partition_point(|&t| t <= l.t_in);
    let armed = (after..x.t.len())
        .find(|&i| x.p.get(i).is_some_and(|&p| sd * (p / l.p_in - 1.0) >= ARM))?;
    let arm = *x.t.get(armed)?;
    let first_bar = bar_of(l.t_in, off, BAR);
    let k0 =
        x.t.partition_point(|&t| t < (first_bar - WARM_BARS) * BAR + off);
    let mut st = MacdState::new(PERIODS.0, PERIODS.1, PERIODS.2);
    let (mut prev, mut grown, mut found) = (0.0, false, None);
    each_bar(
        &x.t,
        &x.p,
        off,
        BAR,
        k0,
        x.t.len().saturating_sub(1),
        |gb, close, _, _| {
            let at = bar_end(gb, off, BAR);
            if at >= l.t_out {
                return true;
            }
            let h = sd * st.push(close);
            if gb >= first_bar {
                if grown && h < prev && at >= arm {
                    found = Some(at);
                    return true;
                }
                grown |= h > prev;
            }
            prev = h;
            false
        },
    );
    found
}

fn extra(x: &Prints, l: &Lot, stick: f64, off: i64) -> Extra {
    let shares = [
        0.015,
        0.02,
        0.025,
        l.stop_share(),
        1.5 * l.stop_share(),
        2.0 * l.stop_share(),
        stick / 100.0 / 3.0,
        stick / 100.0 / 2.0,
    ];
    let want = 500.0 / l.p_in;
    let at = |price: f64, from: i64| (price, quals(x, l.sd, price, l.step, from, l.t_out, want));
    let levels = shares
        .iter()
        .map(|&s| at(on_step(l, s), l.t_in + 2 * l.flight))
        .collect();
    let post = turn(x, l, off).map(|sign| {
        let sd = l.sign();
        let (a, b) = (
            x.t.partition_point(|&t| t <= l.t_in),
            x.t.partition_point(|&t| t <= sign),
        );
        let best =
            (a..b)
                .filter_map(|i| x.p.get(i))
                .fold(l.p_in, |m, &p| if sd * (p - m) > 0.0 { p } else { m });
        at(best, sign + l.flight)
    });
    Extra {
        stick,
        levels,
        post,
    }
}

/// Every lot's, in the lots' order; a lot of 1 February is left out as the rows leave it out (its warm-up is a closed day).
pub fn read(study: &Study, runs: &[PathBuf], cell: u32, a: &Args, last: i64) -> Result<Vec<Extra>> {
    let moves = split::moves(runs, cell)?;
    let c = &study.cases;
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in c.lots.iter().enumerate() {
        by.entry(l.coin.as_str()).or_default().push(i);
    }
    let coins: Vec<_> = by.into_iter().collect();
    let threads = a.threads.max(1);
    let end = (last + 1) * DAY_MS;
    let moves = &moves;
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let coins = &coins;
                scope.spawn(move || -> Result<Vec<(usize, Extra)>> {
                    let mut got = Vec::new();
                    let mut x = Prints::default();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(&a.tape, coin, last);
                        let mut list = list.clone();
                        list.sort_by_key(|&i| c.lots.get(i).map_or(0, |l| l.t_in));
                        for i in list {
                            let Some(l) = c.lots.get(i) else {
                                continue;
                            };
                            if l.t_in.div_euclid(DAY_MS) <= still::floor() {
                                continue;
                            }
                            let stick = *moves
                                .get(&(l.grid, l.coin.clone(), l.sd, l.t_arrive))
                                .with_context(|| format!("{coin} {}: no blow order", l.t_in))?;
                            let off = split::offset(l.grid)?.rem_euclid(BAR);
                            let from = l.t_in - (WARM_BARS + 2) * BAR;
                            let (s, usd, bm) =
                                tape.slice_usd_bm(from, (l.t_out + 1_000).min(end), from);
                            x.t.clear();
                            x.t.extend_from_slice(&s.t);
                            x.p.clear();
                            x.p.extend(s.pe8.iter().map(|&p| f64_from_i64(p) / 1e8));
                            x.usd.clear();
                            x.usd.extend_from_slice(&usd);
                            x.bm.clear();
                            x.bm.extend_from_slice(&bm);
                            got.push((i, extra(&x, l, stick, off)));
                        }
                    }
                    Ok(got)
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed"))?)
            .collect::<Result<Vec<_>>>()
    })?;
    let mut out: Vec<Extra> = (0..c.lots.len()).map(|_| Extra::default()).collect();
    for (i, e) in parts.into_iter().flatten() {
        if let Some(x) = out.get_mut(i) {
            *x = e;
        }
    }
    Ok(out)
}
