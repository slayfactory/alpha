//! H-589 (`kb/task/TK-1125/wait-return.md`): a send with a low mark is held until its return has stood (item 3b of H-587), the order
//! replayed where and when it then goes; the controls (random sends held for the same waits, a plain 4 ms) and the tables.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::Result;

use super::sim::{self, Got, Print, Stops};
use super::tables::{self, Pick};
use super::{Lot, BORDER};

/// Held longer than this after the last new extreme: given up.
const GIVE_UP: i64 = 60_000;
/// Flight of an order and of the news of its refusal, and the life of an order from its arrival.
const FLIGHT: i64 = 4;
const LIFE: i64 = 5_000;
/// The rows of `Lot::rows`: W, W-all, L4, all sends 4 ms later, and (after the reading) W sent only in a ms with a print.
pub const W: usize = 0;
const W_ALL: usize = 1;
const L4: usize = 2;
const ALL4: usize = 3;
const W_PRINT: usize = 4;
pub const ROWS: usize = 5;
const DRAWS: usize = 200;
/// 1 October, 1 November, 1 December, 8 and 9 December: the days H-587 did not read.
const FIVE: [i64; 5] = [20_727, 20_758, 20_788, 20_795, 20_796];

/// The engine's `max_1s` (a share): from the reference print of the blow to the last print at or before `upto`, each print against
/// the last one at or before its time - 1 s. `sd` is the side of our order.
pub fn max_1s(x: &[Print], t0: i64, upto: i64, sd: f64) -> Option<f64> {
    let from = x.partition_point(|p| p.t <= t0 - 1_000).checked_sub(1)?;
    let first = x.get(from)?.t;
    let mut q = x
        .partition_point(|p| p.t <= first - 1_000)
        .saturating_sub(1);
    let to = x.partition_point(|p| p.t <= upto);
    let mut top = 0.0_f64;
    for k in x.iter().take(to).skip(from) {
        let edge = k.t - 1_000;
        while x.get(q + 1).is_some_and(|p| p.t <= edge) {
            q += 1;
        }
        if let Some(before) = x.get(q).filter(|p| p.t <= edge) {
            top = top.max(-sd * (k.p / before.p - 1.0));
        }
    }
    Some(top)
}

/// The send of an order that leaves at `at` for the extreme `e`: live's stop by the move known then (`fallback` if the tape has no
/// reference print).
fn later(x: &[Print], t0: Option<i64>, base: &sim::Send, at: i64, e: f64) -> sim::Send {
    let d = t0
        .and_then(|t0| max_1s(x, t0, at, base.sd))
        .map_or(base.d, |m| (m / 4.0).clamp(0.003, 0.05));
    sim::Send {
        ts: at,
        e,
        d,
        ..*base
    }
}

/// One limit at the send's extreme, 5 $ at its stop.
fn single(x: &[Print], s: &sim::Send) -> Got {
    let (mut parts, _, _) = sim::places(s, 1);
    sim::size(s, Stops::Common, &mut parts, false);
    sim::play(x, s, Stops::Common, &parts)
}

#[derive(Clone, Copy, Debug)]
pub struct Held {
    /// the send that stood: (ms, price x1e8); None = given up
    pub sent: Option<(i64, i64)>,
    /// the first ms the rule held, refused or not: (ms after the send, price x1e8) (item 3b's count)
    pub first: Option<(i64, i64)>,
    pub refusals: u32,
    /// until when the stick is ours: the order's life, or the give-up
    pub end: i64,
}

/// Item 3b: at every later ms the order goes if the price stands 2 % or more back from the running extreme and the return as of 4 ms
/// earlier over the return now is at the border or more. `d` is the stick's direction, `ext` the send's price (x1e8). A send refused
/// on arrival is held on once the news is back. `at_print`: it goes only in a ms that has a print (a silence is not told from a
/// late line).
pub fn hold(x: &[Print], d: i64, t0: i64, t_send: i64, ext: i64, at_print: bool) -> Held {
    let start = x.partition_point(|p| p.t < t0 - 1_000);
    let (mut now, mut older) = (start, start);
    let (mut far, mut t_far, mut last) = (d * ext, t_send, d * ext);
    let (mut far4, mut last4) = (i64::MIN, 0);
    let (mut ms, mut free) = (t_send, i64::MIN);
    let mut out = Held {
        sent: None,
        first: None,
        refusals: 0,
        end: 0,
    };
    while ms <= t_far + GIVE_UP {
        while let Some(p) = x.get(now).filter(|p| p.t <= ms) {
            last = d * p.p8;
            if last > far {
                (far, t_far) = (last, p.t);
            }
            now += 1;
        }
        while let Some(p) = x.get(older).filter(|p| p.t <= ms - 4) {
            far4 = far4.max(d * p.p8);
            last4 = d * p.p8;
            older += 1;
        }
        let back = far - last;
        let heard = !at_print
            || now
                .checked_sub(1)
                .and_then(|i| x.get(i))
                .is_some_and(|p| p.t == ms);
        if ms > t_send
            && heard
            && ms >= free
            && f64_from_i64(back) >= 0.02 * f64_from_i64(far.abs())
            && far4 > i64::MIN
            && f64_from_i64(far4 - last4) / f64_from_i64(back) >= BORDER
        {
            let price = d * far;
            out.first.get_or_insert((ms - t_send, price));
            // the exchange refuses a post-only order whose price the last print at its arrival has passed
            let at_arrival = x.iter().take_while(|p| p.t <= ms + FLIGHT).last();
            if at_arrival.is_some_and(|p| d * (p.p8 - price) > 0) {
                out.refusals += 1;
                free = ms + 2 * FLIGHT;
            } else {
                out.sent = Some((ms, price));
                out.end = ms + FLIGHT + LIFE;
                return out;
            }
        }
        ms += 1;
    }
    out.end = t_far + GIVE_UP;
    out
}

/// What a lot knows of its waiting.
pub struct Info {
    /// the stored send's blow start
    pub t0: Option<i64>,
    /// the price of the stored send, x1e8
    pub ext: i64,
    pub held: Option<Held>,
    pub held_print: Option<Held>,
    /// by row: the later send fell while the held one of the same stick was waiting or in the book
    pub dropped: [bool; ROWS],
    /// the print that fills live's own order, ms
    pub live_fill: Option<i64>,
    /// for R: what this send does held for each of the coin-day's waits
    pub delayed: Vec<(Option<i64>, Got)>,
    /// the recomputed move at the stored send is the stored one
    pub move_same: Option<bool>,
}

/// The rows of one send but the draws. A send with a mark at or above the border is live's in W and W-all.
pub fn one(
    x: &[Print],
    send: &sim::Send,
    live: Got,
    mark: Option<f64>,
    t0: Option<i64>,
    ext: i64,
    max1s_pct: f64,
) -> ([Got; ROWS], Info) {
    let low = mark.is_some_and(|m| m < BORDER);
    let hold_it = low || mark.is_none();
    let d = if send.sd > 0.0 { -1 } else { 1 };
    let held_by = |at_print: bool| {
        t0.filter(|_| hold_it)
            .map(|t0| hold(x, d, t0, send.ts, ext, at_print))
    };
    let (held, held_print) = (held_by(false), held_by(true));
    let played = |held: Option<Held>| {
        held.map_or(live, |h| {
            h.sent.map_or(Got::NoFill, |(at, price)| {
                single(x, &later(x, t0, send, at, f64_from_i64(price) / 1e8))
            })
        })
    };
    let waited = played(held);
    let delayed_4 = single(
        x,
        &sim::Send {
            ts: send.ts + FLIGHT,
            ..*send
        },
    );
    let rows = [
        if low { waited } else { live },
        waited,
        if low { delayed_4 } else { live },
        delayed_4,
        if low { played(held_print) } else { live },
    ];
    let move_same = t0
        .and_then(|t0| max_1s(x, t0, send.ts, send.sd))
        .map(|m| (100.0 * m - max1s_pct).abs() < 0.000_6);
    let info = Info {
        t0,
        ext,
        held,
        held_print,
        dropped: [false; ROWS],
        live_fill: sim::fill(x, send, send.e)
            .and_then(|i| x.get(i))
            .map(|p| p.t),
        delayed: Vec::new(),
        move_same,
    };
    (rows, info)
}

/// The waits W makes at the low-mark sends of one coin-day and grid, played at every send of it: the order leaves that long after the
/// send for the extreme the stick has reached by then, no other condition, not sent again if refused.
pub fn draws_of(group: &mut [(&[Print], &mut Lot)]) {
    let mut waits: Vec<Option<i64>> = group
        .iter()
        .filter(|(_, l)| l.low())
        .map(|(_, l)| l.wait.held.and_then(|h| h.sent.map(|(at, _)| at - l.ts)))
        .collect();
    waits.sort_unstable();
    waits.dedup();
    for (x, l) in group.iter_mut() {
        let d = if l.sd > 0.0 { -1 } else { 1 };
        l.wait.delayed = waits
            .iter()
            .map(|&w| {
                let Some(w) = w else {
                    return (None, Got::NoFill);
                };
                let at = l.ts + w;
                let far = x
                    .iter()
                    .skip_while(|p| p.t <= l.ts)
                    .take_while(|p| p.t <= at)
                    .fold(d * l.wait.ext, |far, p| far.max(d * p.p8));
                let e = f64_from_i64(d * far) / 1e8;
                (Some(w), single(x, &later(x, l.wait.t0, &l.send, at, e)))
            })
            .collect();
    }
}

/// The waiting a row puts on this send.
fn held_of(l: &Lot, row: usize) -> Option<Held> {
    match row {
        W_PRINT => l.wait.held_print.filter(|_| l.low()),
        W_ALL => l.wait.held,
        _ => l.wait.held.filter(|_| l.low()),
    }
}

/// One order a stick: a later send of the same coin, side and grid inside the time a held one is ours is dropped.
pub fn once_a_stick(lots: &mut [Lot]) {
    for row in [W, W_ALL, W_PRINT] {
        let mut busy: HashMap<(u8, String, bool), i64> = HashMap::new();
        for l in lots.iter_mut() {
            let key = (l.grid, l.coin.clone(), l.sd > 0.0);
            if busy.get(&key).is_some_and(|&end| l.ts <= end) {
                if let Some(g) = l.rows.get_mut(row) {
                    *g = Got::NoFill;
                }
                if let Some(d) = l.wait.dropped.get_mut(row) {
                    *d = true;
                }
                continue;
            }
            if let Some(h) = held_of(l, row) {
                busy.insert(key, h.end);
            }
        }
    }
}

/// name, size, pick
const LINES: [(&str, &str, Pick); 6] = [
    ("live", "live", Pick::All(0)),
    ("W (named)", "5 $", Pick::Wait(W)),
    ("W-all", "5 $", Pick::Wait(W_ALL)),
    ("L4: low sends 4 ms later", "5 $", Pick::Wait(L4)),
    ("all 4 ms later", "5 $", Pick::Wait(ALL4)),
    (
        "W at a print only (after the reading)",
        "5 $",
        Pick::Wait(W_PRINT),
    ),
];

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
    }
}

/// R: as many random sends of the coin-day (per grid) as W holds, for W's waits there.
fn random(lots: &[Lot], fine: bool) -> (f64, Vec<f64>, usize) {
    let by_w: f64 = lots
        .iter()
        .filter(|l| l.fine == fine)
        .filter_map(|l| Pick::Wait(W).of(l))
        .map(|r| r.pnl)
        .sum::<f64>()
        / 4.0;
    // the lots are sorted by the time of the send
    let mut groups: BTreeMap<(u8, &str, i64), Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate().filter(|(_, l)| l.fine == fine) {
        groups
            .entry((l.grid, l.coin.as_str(), l.day()))
            .or_default()
            .push(i);
    }
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut mixed = 0;
    let draws: Vec<f64> = (0..DRAWS)
        .map(|draw| {
            let mut usd = 0.0;
            for g in groups.values() {
                let mut waits: Vec<Option<i64>> = g
                    .iter()
                    .filter_map(|&i| lots.get(i))
                    .filter(|l| l.low())
                    .map(|l| l.wait.held.and_then(|h| h.sent.map(|(at, _)| at - l.ts)))
                    .collect();
                if draw == 0 && !waits.is_empty() && waits.len() < g.len() {
                    mixed += 1;
                }
                // a random one to one assignment of the waits to sends of the group
                let mut order: Vec<usize> = (0..g.len()).collect();
                for k in 0..order.len() {
                    let j = k + rng.below(order.len() - k);
                    order.swap(k, j);
                }
                let mut taken: Vec<Option<Option<i64>>> = vec![None; g.len()];
                for &k in &order {
                    let Some(w) = waits.pop() else { break };
                    if let Some(t) = taken.get_mut(k) {
                        *t = Some(w);
                    }
                }
                let mut busy: [i64; 2] = [i64::MIN; 2];
                for (l, wait) in g.iter().filter_map(|&i| lots.get(i)).zip(taken) {
                    let side = usize::from(l.sd > 0.0);
                    if busy.get(side).is_some_and(|&end| l.ts <= end) {
                        continue;
                    }
                    let got = match wait {
                        None => l.got.first().copied().unwrap_or(Got::NoFill),
                        Some(w) => {
                            if let (Some(end), Some(w)) = (busy.get_mut(side), w) {
                                *end = l.ts + w + FLIGHT + LIFE;
                            }
                            l.wait
                                .delayed
                                .iter()
                                .find(|(x, _)| *x == w)
                                .map_or(Got::NoFill, |(_, g)| *g)
                        }
                    };
                    usd += got.res().map_or(0.0, |r| r.pnl);
                }
            }
            usd / 4.0
        })
        .collect();
    (by_w, draws, mixed)
}

fn draws(lots: &[Lot]) -> Result<String> {
    let mut t = format!("# R: as many random sends of the coin-day held for W's waits ({DRAWS} draws)\n\n| step | W, $ a grid | R mean | 2.5 % | 97.5 % | draws at or above W | coin-days (per grid) with held and unheld sends |\n|---|---|---|---|---|---|---|\n");
    for (name, fine) in [("fine", true), ("coarse", false)] {
        let (by_w, mut got, mixed) = random(lots, fine);
        got.sort_by(f64::total_cmp);
        let at = |k: usize| got.get(k).copied().unwrap_or(f64::NAN);
        writeln!(
            t,
            "| {name} | {by_w:.0} | {:.0} | {:.0} | {:.0} | {} | {mixed} |",
            got.iter().sum::<f64>() / f64_from_usize(DRAWS),
            at(DRAWS / 40),
            at(DRAWS - DRAWS / 40 - 1),
            got.iter().filter(|&&x| x >= by_w).count()
        )?;
    }
    Ok(t)
}

/// What a held send became.
fn kind(l: &Lot, row: usize) -> &'static str {
    if l.wait.dropped.get(row).copied().unwrap_or(false) {
        return "0 same stick: dropped";
    }
    let Some(h) = held_of(l, row) else {
        return "7 not held";
    };
    let further = h.sent.is_some_and(|(_, p)| p != l.wait.ext);
    match (Pick::All(0).of(l), Pick::Wait(row).of(l)) {
        (Some(_), None) if further => "1 fill lost (sent further, not filled)",
        (Some(_), None) => "2 fill lost (same extreme later, or never sent)",
        (Some(_), Some(_)) if further => "4 both fill, further extreme",
        (Some(_), Some(_)) => "3 both fill, same extreme",
        (None, Some(_)) => "5 new fill",
        (None, None) => "6 neither",
    }
}

fn split(lots: &[Lot]) -> Result<String> {
    let mut t = "# Where the difference to live comes from (a grid)\n".to_string();
    for (row, name) in [(W, "W"), (W_ALL, "W-all"), (W_PRINT, "W at a print only")] {
        for (step, fine) in [("fine", true), ("coarse", false)] {
            writeln!(t, "\n## {name}, {step} step\n\n| what the send became | sends | live lots | live $ | {name} lots | {name} $ | {name} less live [95 % by coin-days] | live $ a lot | {name} $ a lot | live $ per $ of planned loss | {name} $ per $ |\n|---|---|---|---|---|---|---|---|---|---|---|")?;
            let mut parts: BTreeMap<&str, Vec<&Lot>> = BTreeMap::new();
            for l in lots.iter().filter(|l| l.fine == fine) {
                parts.entry(kind(l, row)).or_default().push(l);
            }
            for (part, set) in &parts {
                let a = tables::figures(set, Pick::All(0), tables::any_day);
                let b = tables::figures(set, Pick::Wait(row), tables::any_day);
                let (diff, lo, hi) = tables::band(set.iter().copied(), Pick::Wait(row));
                writeln!(t, "| {} | {:.1} | {:.1} | {:.0} | {:.1} | {:.0} | {diff:+.0} [{lo:.0} .. {hi:.0}] | {:.2} | {:.2} | {:.3} | {:.3} |", part.get(2..).unwrap_or(part), a.sends, a.lots, a.usd, b.lots, b.usd, a.usd / a.lots, b.usd / b.lots, a.per_risk, b.per_risk)?;
            }
        }
    }
    Ok(t)
}

/// Item 3b again (H-587's days, all steps) for both forms of the wait, the live fills that come before the held order stands, the
/// recomputed move, the refusals and the dropped sends.
fn check(lots: &[Lot]) -> Result<String> {
    let mut t = "# Checks\n\n## Item 3b again (the low-mark sends of H-587's days, all price steps; wanted 1614.8 held, 994.8 at the same extreme, 620.0 further by 0.51 / 2.83 %, none never, wait 4 / 106 ms; at a print only the verifier counts, with the wave's close, 919 / 677 / 19, 4 / 441 ms)\n\n| the wait | held, a grid | same extreme | further | further by, % (median / 90 %) | never | wait, ms (median / 90 %) |\n|---|---|---|---|---|---|---|\n".to_string();
    for (name, row) in [("by the rule", W), ("at a print only", W_PRINT)] {
        let held: Vec<(&Lot, Held)> = lots
            .iter()
            .filter(|l| l.low() && !FIVE.contains(&l.day()))
            .filter_map(|l| held_of(l, row).map(|h| (l, h)))
            .collect();
        let (mut same, mut further, mut never) = (0.0, 0.0, 0.0);
        let (mut by, mut wait) = (Vec::new(), Vec::new());
        for (l, h) in &held {
            match h.first {
                None => never += 0.25,
                Some((w, price)) => {
                    wait.push(f64_from_i64(w));
                    if price == l.wait.ext {
                        same += 0.25;
                    } else {
                        further += 0.25;
                        let ratio = f64_from_i64(price) / f64_from_i64(l.wait.ext);
                        by.push(100.0 * (ratio - 1.0).abs());
                    }
                }
            }
        }
        let q = |v: &mut Vec<f64>, share: usize| {
            v.sort_by(f64::total_cmp);
            v.get(v.len() * share / 100).copied().unwrap_or(f64::NAN)
        };
        writeln!(
            t,
            "| {name} | {:.1} | {same:.1} | {further:.1} | {:.2} / {:.2} | {never:.1} | {:.0} / {:.0} |",
            f64_from_usize(held.len()) / 4.0,
            q(&mut by, 50),
            q(&mut by, 90),
            q(&mut wait, 50),
            q(&mut wait, 90)
        )?;
    }
    t.push_str("\n## Live's fills that come before the held order stands (its arrival, 4 ms after it goes), a grid\n\n| the wait | step | days | lots | live's $ on them | of them filled by the held order all the same |\n|---|---|---|---|---|---|\n");
    for (name, row) in [("by the rule", W), ("at a print only", W_PRINT)] {
        for (step, fine) in [("fine", true), ("coarse", false)] {
            for (days, every) in [("all", true), ("H-587's", false)] {
                let lost: Vec<&Lot> = lots
                    .iter()
                    .filter(|l| l.fine == fine && l.low() && (every || !FIVE.contains(&l.day())))
                    .filter(|l| {
                        let stands =
                            held_of(l, row).map(|h| h.sent.map_or(i64::MAX, |(at, _)| at + FLIGHT));
                        stands.zip(l.wait.live_fill).is_some_and(|(s, f)| f <= s)
                    })
                    .filter(|l| Pick::All(0).of(l).is_some())
                    .collect();
                let usd: f64 = lost
                    .iter()
                    .filter_map(|l| Pick::All(0).of(l))
                    .map(|r| r.pnl)
                    .sum();
                let again = lost
                    .iter()
                    .filter(|l| Pick::Wait(row).of(l).is_some())
                    .count();
                writeln!(
                    t,
                    "| {name} | {step} | {days} | {:.1} | {:.0} | {:.1} |",
                    f64_from_usize(lost.len()) / 4.0,
                    usd / 4.0,
                    f64_from_usize(again) / 4.0
                )?;
            }
        }
    }
    let count =
        |f: &dyn Fn(&Lot) -> bool| f64_from_usize(lots.iter().filter(|l| f(l)).count()) / 4.0;
    writeln!(t, "\n| step | stored sends: the recomputed move is the stored one | differs | no reference print | W: held sends refused at least once | W: later sends dropped as the same stick | W-all: dropped |\n|---|---|---|---|---|---|---|")?;
    for (name, fine) in [("fine", true), ("coarse", false)] {
        writeln!(
            t,
            "| {name} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} |",
            count(&|l| l.fine == fine && l.wait.move_same == Some(true)),
            count(&|l| l.fine == fine && l.wait.move_same == Some(false)),
            count(&|l| l.fine == fine && l.wait.move_same.is_none()),
            count(&|l| l.fine == fine && l.low() && l.wait.held.is_some_and(|h| h.refusals > 0)),
            count(&|l| l.fine == fine && l.wait.dropped.first() == Some(&true)),
            count(&|l| l.fine == fine && l.wait.dropped.get(W_ALL) == Some(&true)),
        )?;
    }
    Ok(t)
}

fn attack(lots: &[Lot]) -> Result<String> {
    let mut t = String::new();
    for (step, fine) in [("fine", true), ("coarse", false)] {
        let mut cd: BTreeMap<(&str, i64), f64> = BTreeMap::new();
        let mut coin: BTreeMap<&str, f64> = BTreeMap::new();
        for l in lots.iter().filter(|l| l.fine == fine) {
            let diff = Pick::Wait(W).of(l).map_or(0.0, |r| r.pnl)
                - Pick::All(0).of(l).map_or(0.0, |r| r.pnl);
            *cd.entry((l.coin.as_str(), l.day())).or_default() += diff / 4.0;
            *coin.entry(l.coin.as_str()).or_default() += diff / 4.0;
        }
        let total: f64 = cd.values().sum();
        let mut days: Vec<((&str, i64), f64)> = cd.into_iter().collect();
        days.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        let mut coins: Vec<(&str, f64)> = coin.into_iter().collect();
        coins.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        writeln!(
            t,
            "## W less live, {step} step: {total:+.0} $; its largest coin-days and coins\n"
        )?;
        for ((c, d), v) in days.iter().take(6) {
            writeln!(t, "- coin-day {c} {d}: {v:+.0} $")?;
        }
        for (c, v) in coins.iter().take(4) {
            writeln!(t, "- coin {c}: {v:+.0} $")?;
        }
        t.push('\n');
    }
    t.push_str("## W against live by parts of the days (added after the reading, to attack the coarse step)\n\n| step | part | live lots | live $ | W lots | W $ | W less live [95 % by coin-days] |\n|---|---|---|---|---|---|---|\n");
    for (step, fine) in [("fine", true), ("coarse", false)] {
        for (name, keep) in PARTS {
            let set: Vec<&Lot> = lots.iter().filter(|l| l.fine == fine && keep(l)).collect();
            let a = tables::figures(&set, Pick::All(0), tables::any_day);
            let b = tables::figures(&set, Pick::Wait(W), tables::any_day);
            let (diff, lo, hi) = tables::band(set.iter().copied(), Pick::Wait(W));
            writeln!(t, "| {step} | {name} | {:.1} | {:.0} | {:.1} | {:.0} | {diff:+.0} [{lo:.0} .. {hi:.0}] |", a.lots, a.usd, b.lots, b.usd)?;
        }
    }
    Ok(t)
}

type Keep = fn(&Lot) -> bool;

const PARTS: [(&str, Keep); 9] = [
    ("long", |l| l.sd > 0.0),
    ("short", |l| l.sd < 0.0),
    ("Oct", |l| l.month == "2026-10"),
    ("Nov", |l| l.month == "2026-11"),
    ("Dec", |l| l.month == "2026-12"),
    ("five days of the mark", |l| FIVE.contains(&l.day())),
    ("without them", |l| !FIVE.contains(&l.day())),
    ("first half of the days", |l| l.day() < 20_766),
    ("second half", |l| l.day() >= 20_766),
];

pub fn write(lots: &[Lot], out: &Path) -> Result<()> {
    std::fs::write(out.join("wait-rows.tsv"), tables::rows(lots, &LINES)?)?;
    std::fs::write(out.join("wait-split.md"), split(lots)?)?;
    std::fs::write(out.join("wait-check.md"), check(lots)?)?;
    std::fs::write(out.join("wait-draws.md"), draws(lots)?)?;
    std::fs::write(out.join("wait-attack.md"), attack(lots)?)?;
    Ok(())
}
