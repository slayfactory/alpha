//! H-613 / H-612 (`kb/task/TK-1125/ms-saw.md`): the saw of the prints inside a stick. The turns known at the send split the live
//! lots (`tables.rs`), size on the clean stick and the take at the saw's other edge (`books.rs`), the attack (`attack.rs`). Stored
//! lots; the tick store read only around our sends.
//!
//! Owner: «причем здесь час? вот внутри наших сделок как будто напил какой-то» · «где купить в конце палки так чтобы ебало себе не
//! сломать если что»

pub(super) mod attack;
mod books;
mod parts;
mod tables;
#[cfg(test)]
mod tests;
pub(super) mod turns;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::tape::CoinTape;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, Context, Result};

use self::turns::{edge, level, quals, turns_at, Prints, Turns};
use super::load::{Cases, Meta};
use crate::riskset::lots::{Lot, DAY_MS};

/// The stands of a take after its fill, ms. The page's is + 8 (4 ms for the news of the fill, 4 ms for the order, as live's own
/// exit on a 4 ms line); + 4 is a faster line, the rest a slower one.
pub const STANDS: [i64; 5] = [4, 8, 9, 10, 16];
/// The page's stand, its place in `STANDS`.
pub const PAGE: usize = 1;
/// The coins of the take are printed up to the most a lot may be, $.
const WANT_USD: f64 = 500.0;
/// A level of the take and the prints that may fill it, by stand.
pub struct Level {
    pub price: f64,
    pub quals: [Vec<(i64, f64)>; 5],
}

/// What the tape says of one lot.
#[derive(Default)]
pub struct Read {
    pub turns: Turns,
    /// the edge and half way to it
    pub levels: [Option<Level>; 2],
    /// the other side's takers in our profit from the page's stand to the stored exit, (ms, price, coins): what may fill a part at
    /// a price drawn from another lot (`parts.rs`)
    pub prints: Vec<(i64, f64, f64)>,
    pub cross: Option<Cross>,
}

/// A stopped lot's crossing of its stop against its stored exit, all ms after the fill.
#[derive(Clone, Copy)]
pub struct Cross {
    /// the first print at or beyond the stop, and its price
    at: i64,
    px: f64,
    /// the first print at or after the news of the fill (4 ms), and its price
    next: i64,
    next_px: f64,
}

/// The news of a fill reaches us this long after it, ms (one clock).
const NEWS: i64 = 4;

fn cross_of(x: &Prints, l: &Lot) -> Option<Cross> {
    let after = x.t.partition_point(|&t| t < l.t_in);
    let i = (after..x.t.len()).find(|&i| {
        x.p.get(i)
            .is_some_and(|&p| l.sign() * (p - l.stop_px) <= l.stop_px * 1e-9)
    })?;
    let next = x.t.partition_point(|&t| t < l.t_in + NEWS).max(i);
    Some(Cross {
        at: x.t.get(i)? - l.t_in,
        px: *x.p.get(i)?,
        next: x.t.get(next)? - l.t_in,
        next_px: *x.p.get(next)?,
    })
}

/// The stopped lots whose stored exit comes this long after the stop could first be sent, ms.
const LATE: i64 = 100;

fn late_exits(c: &Cases, read: &[Read]) -> String {
    let mut out = String::from(
        "grid\tcoin\tsd\tt_in\tcross_ms\tcross_px\tnext_print_ms\tnext_px\texit_ms\tstop_px\tp_out\tnet_usd\n",
    );
    for ((l, m), r) in c.lots.iter().zip(&c.meta).zip(read) {
        let Some(x) = r.cross.filter(|_| m.how == 4) else {
            continue;
        };
        if l.t_out - l.t_in - x.at.max(NEWS) <= LATE {
            continue;
        }
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}",
            l.grid,
            l.coin,
            l.sd,
            l.t_in,
            x.at,
            x.px,
            x.next,
            x.next_px,
            l.t_out - l.t_in,
            l.stop_px,
            l.p_out,
            l.size * l.net
        );
    }
    out
}

fn read_lot(x: &Prints, l: &Lot, m: &Meta) -> Read {
    let bounce = m.t_blow + m.delay;
    let back = edge(x, l.sd, m.t_blow, bounce);
    let mut out = Read {
        turns: turns_at(x, l.sd, m.t_blow, bounce),
        ..Read::default()
    };
    for (half, slot) in out.levels.iter_mut().enumerate() {
        *slot = back
            .and_then(|e| level(l.p_in, e, half == 1, l.sd, l.step))
            .map(|price| Level {
                price,
                quals: STANDS.map(|stand| {
                    quals(
                        x,
                        l.sd,
                        price,
                        l.step,
                        l.t_in + stand,
                        l.t_out,
                        WANT_USD / l.p_in,
                    )
                }),
            });
    }
    let from = l.t_in + STANDS.get(PAGE).copied().unwrap_or(0);
    out.prints = parts::favorable(x, l, from, WANT_USD / l.p_in);
    out.cross = cross_of(x, l);
    out
}

fn read_tape(c: &Cases, root: &Path, last: i64, threads: usize) -> Result<Vec<Read>> {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in c.lots.iter().enumerate() {
        by.entry(l.coin.as_str()).or_default().push(i);
    }
    let blow = |i: usize| c.meta.get(i).map_or(0, |m| m.t_blow);
    // forward in time: the tape drops the days behind the one it reads
    for list in by.values_mut() {
        list.sort_by_key(|&i| blow(i));
    }
    let coins: Vec<_> = by.into_iter().collect();
    let threads = threads.max(1);
    let end = (last + 1) * DAY_MS;
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let coins = &coins;
                scope.spawn(move || {
                    let mut got = Vec::new();
                    let mut x = Prints::default();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(root, coin, last);
                        for &i in list {
                            let (Some(l), Some(m)) = (c.lots.get(i), c.meta.get(i)) else {
                                continue;
                            };
                            let bounce = m.t_blow + m.delay;
                            let from = (m.t_blow - 1_000).min(bounce - 200);
                            let to = (l.t_out.max(bounce) + 1).min(end);
                            let (s, usd, bm) = tape.slice_usd_bm(from, to, from);
                            x.t.clear();
                            x.t.extend_from_slice(&s.t);
                            x.p.clear();
                            x.p.extend(s.pe8.iter().map(|&p| f64_from_i64(p) / 1e8));
                            x.usd.clear();
                            x.usd.extend_from_slice(&usd);
                            x.bm.clear();
                            x.bm.extend_from_slice(&bm);
                            got.push((i, read_lot(&x, l, m)));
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
    Ok(out)
}

/// One row a lot: what the tables are made of.
fn lot_rows(c: &Cases, read: &[Read]) -> String {
    let mut out = String::from(
        "grid\tcoin\tsd\tt_in\tfine\tbroken\tdelay_ms\twait_ms\tusd\thow\tturns\tturns_shift4\tp_in\tedge\thalf_way\tedge_first_fill_ms\n",
    );
    for ((l, m), r) in c.lots.iter().zip(&c.meta).zip(read) {
        let price = |k: usize| {
            r.levels
                .get(k)
                .and_then(|x| x.as_ref())
                .map_or(String::new(), |x| x.price.to_string())
        };
        let first = r.levels[0]
            .as_ref()
            .and_then(|x| x.quals.get(PAGE)?.first())
            .map_or(String::new(), |q| (q.0 - l.t_in).to_string());
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{}\t{}\t{}\t{}\t{}\t{}\t{first}",
            l.grid,
            l.coin,
            l.sd,
            l.t_in,
            u8::from(l.fine),
            u8::from(m.broken),
            m.delay,
            m.wait,
            l.size * l.net,
            m.how,
            r.turns[0][1][1],
            r.turns[1][1][1],
            l.p_in,
            price(0),
            price(1),
        );
    }
    out
}

pub struct Ask<'a> {
    pub tape: &'a Path,
    pub last: i64,
    pub threads: usize,
    /// the seen days' cells, to join with this run's
    pub seen: Option<&'a Path>,
    /// the walk of the later sales and its store: the near parts over the risk set with the limit at the stop
    pub late: Option<super::slip::Ask<'a>>,
}

pub fn run(c: &Cases, ask: &Ask<'_>) -> Result<Vec<(&'static str, String)>> {
    let read = read_tape(c, ask.tape, ask.last, ask.threads)?;
    let cells = tables::cells(c, &read);
    let mut out = vec![
        ("lots.tsv", lot_rows(c, &read)),
        ("groups.tsv", tables::turn_groups(c, &read)),
        ("broken.tsv", tables::broken(c, &read)),
        (
            "levers.tsv",
            tables::rows(c, &read, &tables::levers(c, &read, turns::MAIN)),
        ),
        ("lever-marks.tsv", tables::lever_marks(c, &read)),
        (
            "takes.tsv",
            tables::rows(c, &read, &tables::takes(c, &read)),
        ),
        ("reach.tsv", tables::reach(c, &read)),
        ("cells.tsv", tables::cells_text(&cells)),
        ("marks.tsv", attack::marks(c, &read)),
        ("attack.tsv", attack::table(c, &read)),
        ("late-exits.tsv", late_exits(c, &read)),
    ];
    if let Some(walk) = &ask.late {
        let late = super::slip::late(c, walk)?;
        let (rows, control) = parts::tables(c, &read, &late, ask.threads)?;
        out.push(("parts.tsv", rows));
        out.push(("parts-control.tsv", control));
    }
    if let Some(path) = ask.seen {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        out.push(("won.tsv", tables::won(&tables::cells_read(&text)?, &cells)));
    }
    let mut count = String::new();
    for (name, text) in &out {
        let _ = writeln!(count, "{name}\t{}", text.lines().count().saturating_sub(1));
    }
    out.push(("count.txt", count));
    Ok(out)
}
