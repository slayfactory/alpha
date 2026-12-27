//! What the walk of the later sales and the tape say of each lot: the crossing of the stop and of half of it, the prints that may
//! fill a limit at the stop, the marks known at the send.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::CoinTape;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, Context, Result};

use super::Ask;
use crate::fastturn::load::{Cases, Meta};
use crate::fastturn::saw::turns::{quals, turns_at, Prints, MAIN};
use crate::riskset::books;
use crate::riskset::lots::{Lot, DAY_MS};

/// The sales of the walk, ms after the trigger: a resting stop (the print, the next), the stored one, the market order after a
/// limit of 20 / 100 / 500 / 2 000 ms.
pub const SALES: [i64; 7] = [0, 1, 4, 28, 108, 508, 2008];
/// The limit's place from the stop: a share of the price, positive = a better price for us.
pub const OFFSETS: [f64; 7] = [0.0, 0.0025, 0.005, 0.01, -0.0025, -0.005, -0.01];
/// The waits of the limit, ms.
pub const WAITS: [i64; 4] = [20, 100, 500, 2000];
/// The flight of an order, ms.
const FLIGHT: i64 = 4;
/// The marks known at the send; the first is the named one.
pub const MARKS: [&str; 8] = [
    "G_gap",
    "R_step",
    "BS_book",
    "BB_behind",
    "turns",
    "stick",
    "stop",
    "minutes",
];

#[derive(Clone, Copy, Default)]
pub struct Sale {
    pub t: i64,
    /// the walk's book net, the model's where the book is not known (fractions)
    pub net: f64,
}

#[derive(Default)]
pub struct Read {
    /// the trigger: the first print at or beyond the stop, not before the news of the fill
    pub trigger: Option<i64>,
    /// the price of the first print at or beyond the stop
    pub cross: Option<f64>,
    pub cross_t: i64,
    /// the stored sale's price, and the later sales
    pub p_out: f64,
    pub sales: [Option<Sale>; 7],
    pub walk_match: Option<f64>,
    /// the prints that may fill the limit, by offset, up to the longest wait
    pub quals: Vec<Vec<(i64, f64)>>,
    /// half of the stop crossed: (ms, the jump of that print, %)
    pub half: Option<(i64, f64)>,
    /// the first print of our side 4 ms after it: (ms, price)
    pub half_exit: Option<(i64, f64)>,
    /// the largest move against us after the fill as it grew: (ms, share)
    pub against: Vec<(i64, f64)>,
    pub marks: [Option<f64>; 8],
    pub spread: Option<f64>,
}

impl Read {
    /// The largest move against us from the fill to `t`, a share of the entry.
    pub fn against_to(&self, t: i64) -> f64 {
        self.against
            .iter()
            .take_while(|x| x.0 <= t)
            .last()
            .map_or(0.0, |x| x.1)
    }
}

type Key = (u32, String, i8, i64);

struct Walked {
    p_out: f64,
    sales: [Option<Sale>; 7],
    /// the walk's book net of the stored sale's moment, less the sale at 4 ms
    diff: Option<f64>,
}

fn walk_rows(path: &Path) -> Result<HashMap<Key, Walked>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "coin",
            "sd",
            "t_in_ms",
            "how",
            "p_out",
            "real_net_bps",
        ],
    )?;
    let names: Vec<[usize; 3]> = SALES
        .iter()
        .map(|n| {
            tsv::places(
                &head,
                [
                    format!("s{n}_t_ms").as_str(),
                    format!("s{n}_model_bps").as_str(),
                    format!("s{n}_real_bps").as_str(),
                ],
            )
        })
        .collect::<Result<_>>()?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [cell, phase, coin, sd, t_in, how, p_out, real] = tsv::fields(&line, &at)?;
        if tsv::parse::<u32>(cell)? != crate::fastturn::load::CELL || how != "4" {
            continue;
        }
        let mut sales = [None; 7];
        for (slot, places) in sales.iter_mut().zip(&names) {
            let [t, model, book] = tsv::fields(&line, places)?;
            let net = book.parse::<f64>().or_else(|_| model.parse::<f64>());
            if let (Ok(t), Ok(net)) = (t.parse::<i64>(), net) {
                *slot = Some(Sale { t, net: net * 1e-4 });
            }
        }
        let diff = match (real.parse::<f64>(), sales[2]) {
            (Ok(r), Some(s)) => Some(s.net - r * 1e-4),
            _ => None,
        };
        out.insert(
            (
                tsv::parse(phase)?,
                coin.to_string(),
                tsv::parse::<i8>(sd)?.signum(),
                tsv::parse(t_in)?,
            ),
            Walked {
                p_out: tsv::parse(p_out)?,
                sales,
                diff,
            },
        );
    }
    Ok(out)
}

/// The widest step between neighbouring prints and the widest step back inside one ms, %.
fn gaps_of(x: &Prints, sd: i8, from: i64, to: i64) -> (f64, f64) {
    // the blow's way is -sd
    let way = -f64::from(sd);
    let (a, b) = x.span(from, to);
    let (mut gap, mut back) = (0.0_f64, 0.0_f64);
    for i in a + 1..b {
        let (Some(&p0), Some(&p1)) = (x.p.get(i - 1), x.p.get(i)) else {
            break;
        };
        let step = (p1 / p0 - 1.0) * 100.0;
        gap = gap.max(step.abs());
        if x.t.get(i) == x.t.get(i - 1) {
            back = back.max(-way * step);
        }
    }
    (gap, back)
}

fn one(x: &Prints, l: &Lot, m: &Meta, w: Option<&Walked>) -> Read {
    let sd = f64::from(l.sd);
    let bounce = m.t_blow + m.delay;
    let stop_share = l.stop_share();
    let (gap, back) = gaps_of(x, l.sd, m.t_blow - 1_000, bounce);
    let mut out = Read {
        p_out: w.map_or(f64::NAN, |w| w.p_out),
        sales: w.map_or([None; 7], |w| w.sales),
        walk_match: w.and_then(|w| w.diff),
        ..Read::default()
    };
    out.marks = [
        Some(gap),
        Some(back),
        l.behind,
        None,
        turns_at(x, l.sd, m.t_blow, bounce)
            .get(MAIN.0)
            .and_then(|v| v.get(MAIN.1)?.get(MAIN.2))
            .map(|&n| f64::from(n)),
        Some(m.blow_pct),
        Some(stop_share * 100.0),
        None,
    ];
    let after = x.t.partition_point(|&t| t < l.t_in);
    let half_px = l.p_in * (1.0 - sd * stop_share / 2.0);
    let mut worst = 0.0_f64;
    for i in after..x.t.len() {
        let (Some(&t), Some(&p)) = (x.t.get(i), x.p.get(i)) else {
            break;
        };
        let adverse = -sd * (p / l.p_in - 1.0);
        if adverse > worst {
            worst = adverse;
            out.against.push((t, adverse));
        }
        if out.half.is_none() && t <= l.t_out && sd * (p - half_px) <= l.p_in * 1e-9 {
            let before = x.p.get(i.saturating_sub(1)).copied().unwrap_or(p);
            out.half = Some((t, (p / before - 1.0).abs() * 100.0));
        }
        if out.cross.is_none() && t <= l.t_out && sd * (p - l.stop_px) <= l.stop_px * 1e-9 {
            out.cross = Some(p);
            out.cross_t = t;
        }
    }
    out.half_exit = out.half.and_then(|(t, _)| {
        let from = x.t.partition_point(|&at| at < t + FLIGHT);
        (from..x.t.len())
            .find(|&i| x.bm.get(i) == Some(&(l.sd > 0)))
            .and_then(|i| Some((*x.t.get(i)?, *x.p.get(i)?)))
    });
    if m.how == 4 {
        out.trigger = out.cross.map(|_| out.cross_t.max(l.t_in + FLIGHT));
    }
    if let Some(trigger) = out.trigger {
        let from = trigger + FLIGHT;
        let longest = WAITS.iter().copied().max().unwrap_or(0);
        out.quals = OFFSETS
            .iter()
            .map(|off| {
                let limit = l.stop_px * (1.0 + sd * off);
                quals(x, l.sd, limit, l.step, from, from + longest, 500.0 / l.p_in)
            })
            .collect();
    }
    out
}

/// Every lot read: the walk's rows, the tape around it, the minutes since the coin's last blow and the book behind the stop.
pub fn read(c: &Cases, ask: &Ask<'_>) -> Result<Vec<Read>> {
    let walk = walk_rows(ask.walk)?;
    let found = |l: &Lot| walk.get(&(l.grid, l.coin.clone(), l.sd, l.t_in));
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in c.lots.iter().enumerate() {
        by.entry(l.coin.as_str()).or_default().push(i);
    }
    let blow = |i: usize| c.meta.get(i).map_or(0, |m| m.t_blow);
    for list in by.values_mut() {
        list.sort_by_key(|&i| blow(i));
    }
    let coins: Vec<_> = by.into_iter().collect();
    let threads = ask.threads.max(1);
    let end = (ask.last + 1) * DAY_MS;
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let (coins, found) = (&coins, &found);
                scope.spawn(move || {
                    let mut got = Vec::new();
                    let mut x = Prints::default();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(ask.tape, coin, ask.last);
                        let mut before: Option<i64> = None;
                        let mut last_blow: Option<i64> = None;
                        for &i in list {
                            let (Some(l), Some(m)) = (c.lots.get(i), c.meta.get(i)) else {
                                continue;
                            };
                            if last_blow != Some(m.t_blow) {
                                before = last_blow;
                                last_blow = Some(m.t_blow);
                            }
                            let walked = found(l);
                            let longest = walked
                                .and_then(|w| w.sales[6])
                                .map_or(l.t_out, |s| s.t.max(l.t_out));
                            let from = m.t_blow - 1_000;
                            let to = (longest + 2_100).min(end);
                            let (s, usd, bm) = tape.slice_usd_bm(from, to, from);
                            x.t.clear();
                            x.t.extend_from_slice(&s.t);
                            x.p.clear();
                            x.p.extend(s.pe8.iter().map(|&p| f64_from_i64(p) / 1e8));
                            x.usd.clear();
                            x.usd.extend_from_slice(&usd);
                            x.bm.clear();
                            x.bm.extend_from_slice(&bm);
                            let mut read = one(&x, l, m, walked);
                            read.marks[7] = before.map(|b| f64_from_i64(m.t_blow - b) / 60_000.0);
                            got.push((i, read));
                        }
                    }
                    got
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed")))
            .collect::<Result<Vec<_>>>()
    })?;
    let mut out: Vec<Read> = (0..c.lots.len()).map(|_| Read::default()).collect();
    for (i, r) in parts.into_iter().flatten() {
        if let Some(x) = out.get_mut(i) {
            *x = r;
        }
    }
    // the $ in the next stop's width behind the stop: the same question of the book, one width further
    let mut shifted: Vec<Lot> = c
        .lots
        .iter()
        .map(|l| {
            let mut x = l.clone();
            x.path.clear();
            x.quals.clear();
            x.extreme = l.stop_px;
            x.stop_px = l.stop_px * 2.0 - l.p_in;
            x
        })
        .collect();
    books::mark(&mut shifted, ask.store, ask.threads, true).context("the book behind the stop")?;
    for (r, l) in out.iter_mut().zip(&shifted) {
        r.marks[3] = l.behind;
    }
    Ok(out)
}

/// The book's spread at each stopped lot's trigger.
pub fn spreads(c: &Cases, store: &Path, read: &mut [Read]) -> Result<()> {
    let asks: Vec<(String, i64)> = c
        .lots
        .iter()
        .zip(read.iter())
        .map(|(l, r)| (l.coin.clone(), r.trigger.unwrap_or(l.t_in)))
        .collect();
    for (r, s) in read.iter_mut().zip(books::spreads(store, &asks)?) {
        r.spread = r.trigger.and(s);
    }
    Ok(())
}
