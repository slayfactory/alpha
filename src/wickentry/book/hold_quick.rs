//! `book hold --quick main:five` (TK-1125, H-539: quick fills at a smaller blow): what the page prints beside the owner's set. `main` =
//! the cell with the border at 3 %, `five` = the same life at 5 %. Blows are classed by `blow_pct` at the send. `quick-blind.tsv` and
//! `quick-crowd.tsv` hold counts only.

use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::super::delay::{Held, Order};
use super::super::short::over_tape;
use super::super::{float, num, quantile, Lot, Table, GRIDS, LAST_DAY, R_USD};
use super::{a_grid, on_side, FAST_STOP_MS, SETS, SIDES};
use crate::wickentry::book::walk::{MAKER_BPS, TAKER_BPS};
use crate::wickentry::tape::CoinTape;
use crate::wickwalk::num::f64_from_i64;

/// Two lots of one coin and side this close by their blows stand beside each other (ms).
const BESIDE_MS: i64 = 60_000;
/// Half of the 24 ms around the send in which the prints are counted.
const AROUND_MS: i64 = 12;
/// A burst of this many prints and more is the crowded class.
const CROWDED: usize = 1000;
/// The worst lots named.
const WORST: usize = 10;
/// Fills of small blows laid beside the tape.
const HAND: usize = 5;

const CLASSES: [(&str, f64, f64); 5] = [
    ("3-4", 0.0, 4.0),
    ("4-5", 4.0, 5.0),
    ("under 5", 0.0, 5.0),
    ("5 and more", 5.0, f64::INFINITY),
    ("all blows", 0.0, f64::INFINITY),
];

fn in_class(l: &Lot, (_, lo, hi): (&str, f64, f64)) -> bool {
    let b = l.blow_pct.abs();
    b >= lo && b < hi
}

fn near(a: &Lot, b: &Lot) -> bool {
    a.phase == b.phase
        && a.coin == b.coin
        && a.sd == b.sd
        && (a.t_blow - b.t_blow).abs() <= BESIDE_MS
}

fn same_fill(a: &Lot, b: &Lot) -> bool {
    a.phase == b.phase && a.coin == b.coin && a.sd == b.sd && a.t_in == b.t_in
}

fn key(l: &Lot) -> (u32, u32, &str, i8, i64) {
    (l.cell, l.phase, l.coin.as_str(), l.sd, l.t_in)
}

fn coins(v: &[&Lot]) -> usize {
    v.iter()
        .map(|l| l.coin.as_str())
        .collect::<BTreeSet<_>>()
        .len()
}

fn days(v: &[&Lot]) -> usize {
    v.iter().map(|l| l.day()).collect::<BTreeSet<_>>().len()
}

fn pct(mut v: Vec<f64>, at: [usize; 3]) -> [String; 3] {
    v.sort_by(f64::total_cmp);
    at.map(|p| num(quantile(&v, p)))
}

fn usd(v: &[&Lot]) -> f64 {
    v.iter().map(|l| l.usd()).sum::<f64>() / GRIDS
}

fn after_usd(v: &[&Lot]) -> f64 {
    v.iter().map(|l| l.after_bps * l.size * 1e-4).sum::<f64>() / GRIDS
}

fn utc(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms).map_or_else(String::new, |d| {
        d.format("%Y-%m-%d %H:%M:%S%.3f").to_string()
    })
}

/// What the module reads beside the books of one set.
pub(super) struct Src<'a> {
    pub(super) held: &'a [Held],
    pub(super) orders: &'a [Order],
}

pub(super) struct Tables {
    blind: Table,
    classes: Table,
    books: Table,
    size: Table,
    worst: Table,
    beside: Table,
}

impl Tables {
    pub(super) fn new() -> Tables {
        Tables {
            blind: Table::new("quick-blind.tsv", "set side what lots coins days"),
            classes: Table::new(
                "quick-classes.tsv",
                "set side cell blow lots r r_a_lot won usd usd_first_book_after filled_ms_1 filled_ms_4 sent_again stops stops_1s",
            ),
            books: Table::new(
                "quick-books.tsv",
                "set side cell usd usd_first_book_after",
            ),
            size: Table::new(
                "quick-size.tsv",
                "set cell blow lots size_p25 size_p50 size_p75 at_500 cut_by_prints stopped_loss_r_p50 stopped_loss_r_p90 stopped_loss_r_worst",
            ),
            worst: Table::new(
                "quick-worst.tsv",
                "set cell coin fill_utc side blow_pct size usd r held_ms",
            ),
            beside: Table::new(
                "quick-beside.tsv",
                "set side what lots r r_a_lot won usd usd_first_book_after worst_usd",
            ),
        }
    }

    /// One book (all sides) of one set.
    pub(super) fn book(&mut self, set: &str, cell: u32, v: &[&Lot], src: &Src<'_>) {
        let held: BTreeMap<_, &Held> = src.held.iter().map(|h| (key(&h.lot), h)).collect();
        let orders: BTreeMap<_, &Order> = src
            .orders
            .iter()
            .filter(|o| o.filled)
            .map(|o| ((o.cell, o.phase, o.coin.as_str(), o.sd, o.t_gone), o))
            .collect();
        let stopped = |l: &Lot| held.get(&key(l)).is_some_and(|h| h.end == "stop");
        for (side, sd) in SIDES {
            let own: Vec<&Lot> = v.iter().copied().filter(|l| on_side(l, sd)).collect();
            self.books.push(&[
                set.into(),
                side.into(),
                cell.to_string(),
                num(usd(&own)),
                num(after_usd(&own)),
            ]);
            for class in CLASSES {
                let c: Vec<&Lot> = own.iter().copied().filter(|l| in_class(l, class)).collect();
                let n = float(c.len());
                let count = |f: &dyn Fn(&Lot) -> bool| c.iter().filter(|l| f(l)).count();
                let r: f64 = c.iter().map(|l| l.r()).sum();
                self.classes.push(&[
                    set.into(),
                    side.into(),
                    cell.to_string(),
                    class.0.into(),
                    a_grid(c.len()),
                    num(r / GRIDS),
                    num(r / n),
                    num(float(count(&|l| l.usd() > 0.0)) / n),
                    num(usd(&c)),
                    num(after_usd(&c)),
                    a_grid(count(&|l| l.t_in - l.t_order <= 1)),
                    a_grid(count(&|l| l.t_in - l.t_order <= 4)),
                    a_grid(count(&|l| {
                        orders.get(&key(l)).is_some_and(|o| o.rejected > 0)
                    })),
                    a_grid(count(&stopped)),
                    a_grid(count(&|l| stopped(l) && l.t_out - l.t_in <= FAST_STOP_MS)),
                ]);
            }
        }
        for class in CLASSES {
            let c: Vec<&Lot> = v.iter().copied().filter(|l| in_class(l, class)).collect();
            let sizes = pct(c.iter().map(|l| l.size).collect(), [250, 500, 750]);
            let fees = (MAKER_BPS + TAKER_BPS) * 1e-4;
            let planned = |l: &Lot| {
                held.get(&key(l))
                    .map_or(f64::NAN, |h| R_USD / (h.r_pct / 100.0 + fees))
            };
            let at_500 = c
                .iter()
                .filter(|l| l.size >= 499.0 && planned(l) >= 500.0)
                .count();
            let cut = c
                .iter()
                .filter(|l| l.size < planned(l).min(500.0) - 0.5)
                .count();
            let mut loss: Vec<f64> = c.iter().filter(|l| stopped(l)).map(|l| -l.r()).collect();
            loss.sort_by(f64::total_cmp);
            let mut row = vec![
                set.to_string(),
                cell.to_string(),
                class.0.to_string(),
                a_grid(c.len()),
            ];
            row.extend(sizes);
            row.push(a_grid(at_500));
            row.push(a_grid(cut));
            row.push(num(quantile(&loss, 500)));
            row.push(num(quantile(&loss, 900)));
            row.push(num(loss.last().copied().unwrap_or(f64::NAN)));
            self.size.push(&row);
        }
        let mut by = v.to_vec();
        by.sort_by(|a, b| a.usd().total_cmp(&b.usd()).then(a.t_in.cmp(&b.t_in)));
        let mut seen = BTreeSet::new();
        for l in by {
            if seen.insert((l.coin.as_str(), l.t_in)) {
                self.worst.push(&[
                    set.into(),
                    cell.to_string(),
                    l.coin.clone(),
                    utc(l.t_in),
                    l.sd.to_string(),
                    num(l.blow_pct),
                    num(l.size),
                    num(l.usd()),
                    num(l.usd() / R_USD),
                    (l.t_out - l.t_in).to_string(),
                ]);
                if seen.len() == WORST {
                    break;
                }
            }
        }
    }

    /// The counts that hold no $: by blow, what the main loses of `five`, the small lots beside and on their own.
    pub(super) fn blind(&mut self, set: &str, main: &[&Lot], five: &[&Lot]) {
        for (side, sd) in SIDES {
            let main: Vec<&Lot> = main.iter().copied().filter(|l| on_side(l, sd)).collect();
            let five: Vec<&Lot> = five.iter().copied().filter(|l| on_side(l, sd)).collect();
            let small: Vec<&Lot> = main
                .iter()
                .copied()
                .filter(|l| l.blow_pct.abs() < 5.0)
                .collect();
            let lost: Vec<&Lot> = five
                .iter()
                .copied()
                .filter(|x| !main.iter().any(|y| same_fill(x, y)))
                .collect();
            let mut rows: Vec<(String, Vec<&Lot>)> = CLASSES
                .iter()
                .map(|&c| {
                    (
                        format!("main, blow {}", c.0),
                        main.iter().copied().filter(|l| in_class(l, c)).collect(),
                    )
                })
                .collect();
            rows.push(("five".into(), five.clone()));
            rows.push(("five not the same fill in main".into(), lost.clone()));
            rows.push((
                "of these, a main lot of the side within 60 s".into(),
                lost.iter()
                    .copied()
                    .filter(|x| main.iter().any(|y| near(x, y)))
                    .collect(),
            ));
            rows.push((
                "small lots beside a five lot within 60 s".into(),
                small
                    .iter()
                    .copied()
                    .filter(|x| five.iter().any(|y| near(x, y)))
                    .collect(),
            ));
            rows.push((
                "small lots on a blow of their own".into(),
                small
                    .iter()
                    .copied()
                    .filter(|x| !five.iter().any(|y| near(x, y)))
                    .collect(),
            ));
            for (what, v) in rows {
                if what.starts_with("small lots") {
                    self.money(set, side, &what, &v);
                }
                self.blind.push(&[
                    set.into(),
                    side.into(),
                    what,
                    a_grid(v.len()),
                    coins(&v).to_string(),
                    days(&v).to_string(),
                ]);
            }
        }
    }

    /// The money of one row of the small lots (`quick-beside.tsv`).
    fn money(&mut self, set: &str, side: &str, what: &str, v: &[&Lot]) {
        let n = float(v.len());
        let r: f64 = v.iter().map(|l| l.r()).sum();
        let won = float(v.iter().filter(|l| l.usd() > 0.0).count());
        self.beside.push(&[
            set.into(),
            side.into(),
            what.into(),
            a_grid(v.len()),
            num(r / GRIDS),
            num(r / n),
            num(won / n),
            num(usd(v)),
            num(after_usd(v)),
            num(v.iter().map(|l| l.usd()).fold(f64::NAN, f64::min)),
        ]);
    }

    pub(super) fn write(self, out: &Path) -> Result<()> {
        for t in [
            self.blind,
            self.classes,
            self.books,
            self.size,
            self.worst,
            self.beside,
        ] {
            t.write(out)?;
        }
        Ok(())
    }
}

/// The filled order of a lot.
fn order_of<'a>(orders: &'a [Order], l: &Lot) -> Option<&'a Order> {
    orders.iter().find(|o| {
        o.filled
            && (o.cell, o.phase, o.sd, o.t_gone) == (l.cell, l.phase, l.sd, l.t_in)
            && o.coin == l.coin
    })
}

/// Prints of the coin in the 24 ms around the send of every filled lot of the book, by blow: how crowded the bursts are.
pub(super) fn crowd(tape: &PathBuf, threads: usize, main: &[&Lot], orders: &[Order]) -> Table {
    let mut t = Table::new(
        "quick-crowd.tsv",
        "set blow lots prints_p25 prints_p50 prints_p75 share_1000_and_more",
    );
    for (set, s) in SETS {
        let sent: Vec<(&Lot, i64)> = main
            .iter()
            .copied()
            .filter(|l| l.in_set(s))
            .filter_map(|l| Some((l, order_of(orders, l)?.t_send)))
            .collect();
        let prints: Vec<usize> = over_tape(
            tape,
            &sent,
            |x| x.0.coin.as_str(),
            threads,
            |tape: &mut CoinTape, x| {
                let (from, to) = (x.1 - AROUND_MS, x.1 + AROUND_MS);
                tape.slice(from, to, from).t.len()
            },
        );
        for class in CLASSES {
            let of: Vec<usize> = sent
                .iter()
                .zip(&prints)
                .filter(|(x, _)| in_class(x.0, class))
                .map(|(_, &n)| n)
                .collect();
            let q = pct(of.iter().map(|&n| float(n)).collect(), [250, 500, 750]);
            let mut row = vec![set.to_string(), class.0.to_string(), a_grid(of.len())];
            row.extend(q);
            row.push(num(
                float(of.iter().filter(|&&n| n >= CROWDED).count()) / float(of.len())
            ));
            t.push(&row);
        }
    }
    t
}

/// Five filled lots of small blows of grid 0, spread in time, one a coin: the order and every print from 20 ms before its send to its
/// fill, with the exit.
pub(super) fn hand(tape: &Path, main: &[&Lot], orders: &[Order]) -> Table {
    let mut t = Table::new(
        "quick-hand.tsv",
        "coin side blow_ms blow_pct send_ms arrival_ms rejected fill_ms price exit_ms usd prints_from_send_less_20",
    );
    let mut small: Vec<&Lot> = main
        .iter()
        .copied()
        .filter(|l| l.phase == 0 && l.blow_pct.abs() < 5.0)
        .collect();
    small.sort_by(|a, b| (a.t_in, &a.coin).cmp(&(b.t_in, &b.coin)));
    let mut picked: Vec<&Lot> = Vec::new();
    for chunk in small.chunks((small.len() / HAND).max(1)) {
        if picked.len() == HAND {
            break;
        }
        if let Some(l) = chunk
            .iter()
            .find(|l| picked.iter().all(|x| x.coin != l.coin))
        {
            picked.push(l);
        }
    }
    for l in picked {
        let Some(o) = order_of(orders, l) else {
            continue;
        };
        let mut prints = CoinTape::with_last_day(tape, &o.coin, LAST_DAY);
        let from = o.t_send - 20;
        let s = prints.slice(o.t_blow, o.t_gone + 1, o.t_blow);
        let px: Vec<String> =
            s.t.iter()
                .zip(&s.pe8)
                .filter(|(&at, _)| at >= from)
                .map(|(&at, &p)| format!("{}:{}", at - o.t_blow, f64_from_i64(p) / 1e8))
                .collect();
        t.push(&[
            o.coin.clone(),
            o.sd.to_string(),
            o.t_blow.to_string(),
            num(l.blow_pct),
            o.t_send.to_string(),
            o.t_order.to_string(),
            o.rejected.to_string(),
            o.t_gone.to_string(),
            o.price.to_string(),
            l.t_out.to_string(),
            num(l.usd()),
            px.join(" "),
        ]);
    }
    t
}
