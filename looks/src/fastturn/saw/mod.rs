//! H-613 / H-612 (`kb/task/TK-1125/ms-saw.md`): the saw of the prints inside a stick. The turns known at the send split the live
//! lots (`tables.rs`), size on the clean stick and the take at the saw's other edge (`books.rs`), the saw's anatomy
//! (`anatomy.rs`), the attack (`attack.rs`). Stored lots; the tick store read only around our sends.
//!
//! Owner: «причем здесь час? вот внутри наших сделок как будто напил какой-то» · «где купить в конце палки так чтобы ебало себе не
//! сломать если что»

mod anatomy;
mod attack;
mod books;
mod tables;
#[cfg(test)]
mod tests;
mod turns;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::tape::CoinTape;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, Context, Result};

use self::turns::{edge, level, quals, turns_at, Prints, Turns};
use super::load::{Cases, Meta};
use crate::riskset::lots::{Lot, DAY_MS};

/// The stands of a take after its fill, ms: the page's 4, and the news of the fill and the flight.
const STANDS: [i64; 2] = [4, 8];
/// The coins of the take are printed up to the most a lot may be, $.
const WANT_USD: f64 = 500.0;
/// The owner's trade: SIRENUSDT, 22 March 22:13:13.751 GMT+4, as UTC ms.
const OWNERS: (&str, i64) = ("SIRENUSDT", 1_774_203_193_751);
const NEAR: i64 = 2_000;

/// A level of the take and the prints that may fill it, by stand.
pub struct Level {
    pub price: f64,
    pub quals: [Vec<(i64, f64)>; 2],
}

/// What the tape says of one lot.
#[derive(Default)]
pub struct Read {
    pub turns: Turns,
    /// the edge and half way to it
    pub levels: [Option<Level>; 2],
    pub anat: Option<anatomy::Anat>,
}

fn read_lot(x: &Prints, l: &Lot, m: &Meta) -> Read {
    let bounce = m.t_blow + m.delay;
    let back = edge(x, l.sd, m.t_blow, bounce);
    let mut out = Read {
        turns: turns_at(x, l.sd, m.t_blow, bounce),
        anat: anatomy::of(x, l.sd, m.t_blow, l.send()),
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
    out
}

/// The owner's trade: its moments and the prints around it.
fn owners_trade(x: &Prints, l: &Lot, m: &Meta) -> Option<(String, String)> {
    let (coin, at) = OWNERS;
    (l.coin == coin && l.sd < 0 && (l.t_in - at).abs() < NEAR).then(|| {
        let note = format!(
            "grid {} first5 {} bounce {} send {} fill {} exit {} (ms from 22:13:13.751) p_in {}\n",
            l.grid,
            m.t_blow - at,
            m.t_blow + m.delay - at,
            l.send() - at,
            l.t_in - at,
            l.t_out - at,
            l.p_in
        );
        (note, anatomy::csv(x, at))
    })
}

type Found = (Vec<(usize, Read)>, BTreeMap<u32, (String, String)>);

fn read_tape(
    c: &Cases,
    root: &Path,
    last: i64,
    threads: usize,
) -> Result<(Vec<Read>, String, String)> {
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
                    let mut got: Found = (Vec::new(), BTreeMap::new());
                    let mut x = Prints::default();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(root, coin, last);
                        for &i in list {
                            let (Some(l), Some(m)) = (c.lots.get(i), c.meta.get(i)) else {
                                continue;
                            };
                            let from = (m.t_blow - 1_000).min(m.t_blow + m.delay - 200);
                            let to = (l.t_out.max(l.send() + anatomy::AFTER) + 1).min(end);
                            let (s, usd, bm) = tape.slice_usd_bm(from, to, from);
                            x.t.clear();
                            x.t.extend_from_slice(&s.t);
                            x.p.clear();
                            x.p.extend(s.pe8.iter().map(|&p| f64_from_i64(p) / 1e8));
                            x.usd.clear();
                            x.usd.extend_from_slice(&usd);
                            x.bm.clear();
                            x.bm.extend_from_slice(&bm);
                            if let Some(found) = owners_trade(&x, l, m) {
                                got.1.insert(l.grid, found);
                            }
                            got.0.push((i, read_lot(&x, l, m)));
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
    let mut owners = BTreeMap::new();
    for (reads, found) in parts {
        owners.extend(found);
        for (i, r) in reads {
            if let Some(x) = out.get_mut(i) {
                *x = r;
            }
        }
    }
    let note: String = owners.values().map(|x| x.0.as_str()).collect();
    let csv = owners
        .into_values()
        .next()
        .map_or_else(String::new, |x| x.1);
    Ok((out, note, csv))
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
            .and_then(|x| x.quals[0].first())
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
}

pub fn run(c: &Cases, ask: &Ask<'_>) -> Result<Vec<(&'static str, String)>> {
    let (read, note, csv) = read_tape(c, ask.tape, ask.last, ask.threads)?;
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
        ("anatomy.tsv", anatomy::table(c, &read)),
        ("marks.tsv", attack::marks(c, &read)),
        ("attack.tsv", attack::table(c, &read)),
    ];
    if let Some(path) = ask.seen {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        out.push(("won.tsv", tables::won(&tables::cells_read(&text)?, &cells)));
    }
    if !csv.is_empty() {
        out.push(("owner-trade.csv", csv));
        out.push(("owner-trade.txt", note));
    }
    let mut count = String::new();
    for (name, text) in &out {
        let _ = writeln!(count, "{name}\t{}", text.lines().count().saturating_sub(1));
    }
    out.push(("count.txt", count));
    Ok(out)
}
