//! `book hold --pair a:b` (H-536, «What is read»): cell `a` against cell `b` lot by lot (`matched`), and the orders refused twice and
//! more. `news-moves.tsv` holds counts only and is written without a $ column (the blind part).

use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::super::delay::Order;
use super::super::{
    blocks_of, float, matched, minus, num, Lot, Table, BLOCKS, GRIDS, LAST_DAY, R_USD,
};
use super::dd::{cut, path};
use super::{a_grid, band, coin_days, drawdown, on_side, FAST_STOP_MS, SIDES};
use crate::wickentry::retune::natr::Rng;
use crate::wickentry::tape::CoinTape;
use crate::wickwalk::num::f64_from_i64;

/// The lots the engine closed by the stop: (cell, grid, coin, side, fill ms).
pub(super) type Stops = BTreeSet<(u32, u32, String, i8, i64)>;

pub(super) struct Tables {
    moves: Table,
    parts: Table,
    diff: Table,
    twice: Table,
    equal: Table,
}

impl Tables {
    pub(super) fn new() -> Tables {
        Tables {
            moves: Table::new(
                "news-moves.tsv",
                "set side cell against lots lots_against stay moved gone new coins_new days_new",
            ),
            parts: Table::new(
                "news-parts.tsv",
                "set side cell against part lots r r_a_lot won stops stops_1s",
            ),
            diff: Table::new(
                "news-diff.tsv",
                "set side cell against left_out name usd r lo hi lo_r hi_r by",
            ),
            equal: Table::new(
                "news-equal.tsv",
                "set cell against usd dd usd_at_dd_of_against usd_against dd_against share_beats_at_equal_dd share_more_usd",
            ),
            twice: Table::new(
                "news-twice.tsv",
                "cell refused_twice_orders filled rejected_max coins days orders_refused_once",
            ),
        }
    }

    /// The orders of one cell the exchange refused twice and more (all grids together).
    pub(super) fn orders(&mut self, cell: u32, orders: &[Order]) {
        let of: Vec<&Order> = orders
            .iter()
            .filter(|o| o.cell == cell && o.rejected >= 2)
            .collect();
        let coins: BTreeSet<&str> = of.iter().map(|o| o.coin.as_str()).collect();
        let days: BTreeSet<i64> = of.iter().map(|o| o.t_blow.div_euclid(86_400_000)).collect();
        self.twice.push(&[
            cell.to_string(),
            of.len().to_string(),
            of.iter().filter(|o| o.filled).count().to_string(),
            of.iter().map(|o| o.rejected).max().unwrap_or(0).to_string(),
            coins.len().to_string(),
            days.len().to_string(),
            orders
                .iter()
                .filter(|o| o.cell == cell && o.rejected == 1)
                .count()
                .to_string(),
        ]);
    }

    /// `v` = the lots of `cell`, `was` = those of `against`, both of one set, all sides.
    pub(super) fn add(
        &mut self,
        set: &str,
        (cell, against): (u32, u32),
        (v, was): (&[&Lot], &[&Lot]),
        stops: &Stops,
        (draws, seed): (usize, u64),
    ) {
        for (side, sd) in SIDES {
            let v: Vec<&Lot> = v.iter().copied().filter(|l| on_side(l, sd)).collect();
            let was: Vec<&Lot> = was.iter().copied().filter(|l| on_side(l, sd)).collect();
            let head = [
                set.to_string(),
                side.to_string(),
                cell.to_string(),
                against.to_string(),
            ];
            let pairs = matched(&was, &v);
            let in_was: BTreeSet<usize> = pairs.iter().map(|p| p.0).collect();
            let in_v: BTreeSet<usize> = pairs.iter().map(|p| p.1).collect();
            let stay = pairs
                .iter()
                .filter(|&&(i, j)| was.get(i).map(|l| l.t_in) == v.get(j).map(|l| l.t_in))
                .count();
            let part = |from: &[&'_ Lot], of: &BTreeSet<usize>, yes: bool| -> Vec<Lot> {
                from.iter()
                    .enumerate()
                    .filter(|(i, _)| of.contains(i) == yes)
                    .map(|(_, l)| (*l).clone())
                    .collect()
            };
            let new = part(&v, &in_v, false);
            let mut row = head.to_vec();
            row.extend([
                a_grid(v.len()),
                a_grid(was.len()),
                a_grid(stay),
                a_grid(pairs.len() - stay),
                a_grid(was.len() - pairs.len()),
                a_grid(new.len()),
                new.iter()
                    .map(|l| l.coin.as_str())
                    .collect::<BTreeSet<_>>()
                    .len()
                    .to_string(),
                new.iter()
                    .map(Lot::day)
                    .collect::<BTreeSet<_>>()
                    .len()
                    .to_string(),
            ]);
            self.moves.push(&row);
            for (name, lots) in [
                ("new", &new),
                ("lost", &part(&was, &in_was, false)),
                ("kept", &part(&v, &in_v, true)),
                ("kept_before", &part(&was, &in_was, true)),
            ] {
                let r: f64 = lots.iter().map(Lot::r).sum::<f64>() / GRIDS;
                let stopped: Vec<&Lot> = lots
                    .iter()
                    .filter(|l| stops.contains(&(l.cell, l.phase, l.coin.clone(), l.sd, l.t_in)))
                    .collect();
                let mut row = head.to_vec();
                row.extend([
                    name.to_string(),
                    a_grid(lots.len()),
                    num(r),
                    num(r * GRIDS / float(lots.len())),
                    num(float(lots.iter().filter(|l| l.usd() > 0.0).count()) / float(lots.len())),
                    a_grid(stopped.len()),
                    a_grid(
                        stopped
                            .iter()
                            .filter(|l| l.t_out - l.t_in <= FAST_STOP_MS)
                            .count(),
                    ),
                ]);
                self.parts.push(&row);
            }
            self.diffs(&head, &v, &was, (draws, seed));
        }
        self.equal(set, (cell, against), (v, was), (draws, seed));
    }

    /// `v` at the drawdown of `was`: on 3-day blocks drawn together, each draw on each of the four grids (`hold_dd.rs`).
    fn equal(
        &mut self,
        set: &str,
        (cell, against): (u32, u32),
        (v, was): (&[&Lot], &[&Lot]),
        (draws, seed): (usize, u64),
    ) {
        let usd = |x: &[&Lot]| x.iter().map(|l| l.usd()).sum::<f64>() / GRIDS;
        let (a, b) = (cut(v), cut(was));
        let mut rng = Rng(seed);
        let (mut equal, mut more) = (0_usize, 0_usize);
        for _ in 0..draws {
            let draw: Vec<usize> = (0..BLOCKS).map(|_| rng.below(BLOCKS)).collect();
            let (x, y) = (path(&a, &draw), path(&b, &draw));
            equal += usize::from(x.0 * y.1 > y.0 * x.1);
            more += usize::from(x.0 > y.0);
        }
        let (dd, dd_was) = (drawdown(v), drawdown(was));
        self.equal.push(&[
            set.into(),
            cell.to_string(),
            against.to_string(),
            num(usd(v)),
            num(dd),
            num(usd(v) * dd_was / dd),
            num(usd(was)),
            num(dd_was),
            num(float(equal) / float(draws)),
            num(float(more) / float(draws)),
        ]);
    }

    /// The paired difference, whole, without its largest coin and without its largest day; the wider of the two bands.
    fn diffs(&mut self, head: &[String], v: &[&Lot], was: &[&Lot], (draws, seed): (usize, u64)) {
        let mut coins: BTreeMap<&str, f64> = BTreeMap::new();
        let mut days: BTreeMap<usize, f64> = BTreeMap::new();
        for (lots, sign) in [(v, 1.0), (was, -1.0)] {
            for l in lots {
                *coins.entry(l.coin.as_str()).or_insert(0.0) += sign * l.usd() / GRIDS;
                *days.entry(l.day()).or_insert(0.0) += sign * l.usd() / GRIDS;
            }
        }
        let coin = coins
            .iter()
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            .map_or("", |x| *x.0);
        let day = days
            .iter()
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            .map_or(0, |x| *x.0);
        type Keep<'a> = Box<dyn Fn(&Lot) -> bool + 'a>;
        let cuts: [(&str, String, Keep<'_>); 3] = [
            ("none", "-".to_string(), Box::new(|_| true)),
            ("coin", coin.to_string(), Box::new(move |l| l.coin != coin)),
            ("day", day.to_string(), Box::new(move |l| l.day() != day)),
        ];
        for (left, name, keep) in cuts {
            let a: Vec<&Lot> = v.iter().copied().filter(|l| keep(l)).collect();
            let b: Vec<&Lot> = was.iter().copied().filter(|l| keep(l)).collect();
            let blocks = minus(
                &blocks_of(a.iter().copied(), Lot::usd),
                &blocks_of(b.iter().copied(), Lot::usd),
            );
            let usd: f64 = blocks.iter().sum();
            let three = band(&blocks, draws, seed);
            let coin_day = band(&coin_days(&a, &b), draws, seed);
            let (lo, hi, by) = if three.1 - three.0 >= coin_day.1 - coin_day.0 {
                (three.0, three.1, "3days")
            } else {
                (coin_day.0, coin_day.1, "coindays")
            };
            let mut row = head.to_vec();
            row.extend([
                left.to_string(),
                name,
                num(usd),
                num(usd / R_USD),
                num(lo),
                num(hi),
                num(lo / R_USD),
                num(hi / R_USD),
                by.to_string(),
            ]);
            self.diff.push(&row);
        }
    }

    pub(super) fn write(self, out: &Path) -> Result<()> {
        for t in [self.moves, self.parts, self.diff, self.twice, self.equal] {
            t.write(out)?;
        }
        Ok(())
    }
}

/// 14 December 2026 18:32:06 GMT+4, the order the page names (FIGHTUSDT).
const NAMED_MS: i64 = 1_797_258_726_000;
const NAMED_COIN: &str = "FIGHTUSDT";
/// orders beside the named one
const BESIDE: usize = 4;

/// Five orders beside the tape: the named one and four filled orders of `cell` sent again after a refusal, spread over grid 0 in time,
/// one a coin. Each with the order of `against` of the same blow and every print from 20 ms before its send to its fill.
pub(super) fn hand(root: &Path, orders: &[Order], (cell, against): (u32, u32)) -> Table {
    let mut t = Table::new(
        "news-hand.tsv",
        "coin side blow_ms cell send_ms arrival_ms rejected fill_ms price gone prints_from_send_less_20",
    );
    let mut of: Vec<&Order> = orders
        .iter()
        .filter(|o| o.cell == cell && o.phase == 0 && o.filled && o.rejected > 0)
        .collect();
    of.sort_by(|a, b| (a.t_blow, &a.coin, a.sd).cmp(&(b.t_blow, &b.coin, b.sd)));
    let named = of
        .iter()
        .filter(|o| o.coin == NAMED_COIN)
        .min_by_key(|o| (o.t_blow - NAMED_MS).abs())
        .copied();
    let mut picked: Vec<&Order> = named.into_iter().collect();
    let step = (of.len() / BESIDE).max(1);
    for chunk in of.chunks(step) {
        if picked.len() > BESIDE {
            break;
        }
        if let Some(o) = chunk
            .iter()
            .find(|o| picked.iter().all(|x| x.coin != o.coin))
        {
            picked.push(o);
        }
    }
    for o in picked {
        let other = orders.iter().find(|x| {
            x.cell == against
                && (x.phase, x.sd, x.t_blow) == (o.phase, o.sd, o.t_blow)
                && x.coin == o.coin
        });
        let mut tape = CoinTape::with_last_day(root, &o.coin, LAST_DAY);
        for x in [Some(o), other].into_iter().flatten() {
            let from = x.t_send - 20;
            let s = tape.slice(x.t_blow, x.t_gone.max(x.t_order) + 1, x.t_blow);
            let prints: Vec<String> =
                s.t.iter()
                    .zip(&s.pe8)
                    .filter(|(&at, _)| at >= from)
                    .map(|(&at, &p)| format!("{}:{}", at - x.t_blow, f64_from_i64(p) / 1e8))
                    .collect();
            t.push(&[
                x.coin.clone(),
                x.sd.to_string(),
                x.t_blow.to_string(),
                x.cell.to_string(),
                x.t_send.to_string(),
                x.t_order.to_string(),
                x.rejected.to_string(),
                x.t_gone.to_string(),
                x.price.to_string(),
                x.gone.clone(),
                prints.join(" "),
            ]);
        }
    }
    t
}
