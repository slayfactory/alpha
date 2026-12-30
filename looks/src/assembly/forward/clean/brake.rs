//! G of `clean-2025.md`: set 2 under the launch brake (H-635, `sitecount::brake::LAUNCH`) on one fixed 500 $ deposit a grid - its
//! trades, its falls in redraws with the brake replayed inside each, the switch-off line read on it, and the seen days' widths of
//! its mark. A second dealing of set 2's lots: no other pass.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use alpha::wickentry::tape::DAY_MS;
use anyhow::Result;
use sitecount::brake::LAUNCH;

use super::{judge, Mark, Num, Verdict, BAD, BARS_7, DEPOSIT_USD};
use crate::assembly::levers::Rng;
use crate::assembly::rows::brake::sim::{deal, Dealt, Lot1, Rule, FULL};
use crate::assembly::rows::brake::{lot1, on_threads, traded};
use crate::assembly::rows::Prep;
use crate::riskset::lots::HOUR_MS;
use crate::riskset::money::{Trade, GRIDS};

/// The shares of the full size the brake sends at, in the replay's order of sizes: full, half, a quarter.
const SIZES: [f64; 3] = [1.0, 0.5, 0.25];
const BLOCK: i64 = 3;
/// The switch-off line of `brake.md`: looked at after every lot from this one on, begun again at every [`AGAIN`].
const FROM_LOT: usize = 20;
const AGAIN: usize = 300;
/// The widths: histories of 2025's length, and the redraws of each for its bad case.
const DAYS_2025: i64 = 166;
const HISTORIES: usize = 200;
const HISTORY_DRAWS: usize = 200;
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

fn rule(braked: bool) -> Rule<'static> {
    if braked {
        Rule::At(LAUNCH)
    } else {
        Rule::Flat(FULL)
    }
}

/// The 3-day block of a fill, as the other sets' draws have it.
fn key(t_in: i64) -> i64 {
    (t_in + 4 * HOUR_MS).div_euclid(DAY_MS).div_euclid(BLOCK)
}

/// One grid's lots in the order the deposit takes them, and the lots of each 3-day block.
struct Grid {
    lots: Vec<Lot1>,
    blocks: BTreeMap<i64, Vec<usize>>,
}

impl Grid {
    fn new(lots: Vec<Lot1>) -> Grid {
        let mut blocks: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
        for (k, l) in lots.iter().enumerate() {
            blocks.entry(key(l.t_in)).or_default().push(k);
        }
        Grid { lots, blocks }
    }

    /// The deposit over the blocks of `pick` one after another from the block `first`.
    fn drawn(&self, braked: bool, first: i64, pick: &[i64]) -> Dealt {
        let order = pick.iter().enumerate().flat_map(|(place, k)| {
            let moved = (first + i64::try_from(place).unwrap_or(0) - k) * BLOCK * DAY_MS;
            self.blocks
                .get(k)
                .into_iter()
                .flatten()
                .map(move |&i| (i, moved))
        });
        deal(&self.lots, order, &rule(braked), &[], false)
    }

    fn whole(&self, braked: bool) -> Dealt {
        let order = (0..self.lots.len()).map(|k| (k, 0));
        deal(&self.lots, order, &rule(braked), &[], true)
    }
}

/// A set's lots as one deposit a grid takes them, with the brake or without.
pub(super) struct Deposits<'a> {
    prep: &'a [Prep],
    /// places in `prep`, a grid
    at: Vec<Vec<usize>>,
    grids: Vec<Grid>,
}

impl<'a> Deposits<'a> {
    pub(super) fn new(prep: &'a [Prep]) -> Deposits<'a> {
        let at: Vec<Vec<usize>> = GRIDS
            .iter()
            .map(|&g| {
                let mut at: Vec<usize> = (0..prep.len())
                    .filter(|&i| prep.get(i).is_some_and(|p| p.lot.grid == g))
                    .collect();
                at.sort_by(|&a, &b| {
                    let of = |i: usize| prep.get(i).map(|p| (p.lot.t_in, p.lot.coin.as_str()));
                    of(a).cmp(&of(b))
                });
                at
            })
            .collect();
        // H-633: only a deposit with the sticks' lots in it holds a coin and side apart
        let mixed = prep.iter().any(|p| p.stick);
        let mut keys: BTreeMap<(&str, i8), u32> = BTreeMap::new();
        let grids = at
            .iter()
            .map(|v| {
                Grid::new(
                    v.iter()
                        .filter_map(|&i| prep.get(i))
                        .map(|p| {
                            let mut lot = lot1(p, &SIZES);
                            if mixed {
                                let next = u32::try_from(keys.len() + 1).unwrap_or(u32::MAX);
                                let coin = (p.lot.coin.as_str(), p.lot.sd);
                                lot.key = *keys.entry(coin).or_insert(next);
                                lot.stick = p.stick;
                            }
                            lot
                        })
                        .collect(),
                )
            })
            .collect();
        Deposits { prep, at, grids }
    }

    /// The trades of the lots taken, at their sizes, and how many of them were sent smaller than full.
    pub(super) fn trades(&self, braked: bool) -> (Vec<Trade<'a>>, usize) {
        let prep: &'a [Prep] = self.prep;
        let (mut out, mut cut) = (Vec::new(), 0);
        for (at, g) in self.at.iter().zip(&self.grids) {
            for (k, size) in g.whole(braked).took {
                if let (Some(p), Some(&factor)) =
                    (at.get(k).and_then(|&i| prep.get(i)), SIZES.get(size))
                {
                    cut += usize::from(factor < 1.0);
                    out.push(traded(p, factor));
                }
            }
        }
        (out, cut)
    }

    /// The largest fall, % of 500 $ (the mean of the grids), that one draw in twenty of `picks` exceeds.
    pub(super) fn bad(
        &self,
        braked: bool,
        first_day: i64,
        picks: &[Vec<i64>],
        threads: usize,
    ) -> Result<f64> {
        bad_of(
            &self.grids,
            braked,
            first_day.div_euclid(BLOCK),
            picks,
            threads,
        )
    }
}

fn bad_of(
    grids: &[Grid],
    braked: bool,
    first: i64,
    picks: &[Vec<i64>],
    threads: usize,
) -> Result<f64> {
    let mut falls = on_threads(threads, picks.len(), |d| {
        let pick = picks.get(d).map_or(&[][..], Vec::as_slice);
        mean(grids, |g| g.drawn(braked, first, pick).sides[0].fall)
    })?;
    falls.sort_by(f64::total_cmp);
    let at = (falls.len() * BAD / 1_000).min(falls.len().saturating_sub(1));
    Ok(100.0 * falls.get(at).copied().unwrap_or(f64::NAN) / DEPOSIT_USD)
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn mean(grids: &[Grid], of: impl Fn(&Grid) -> f64) -> f64 {
    grids.iter().map(of).sum::<f64>() / count(grids.len().max(1))
}

/// One run of [`AGAIN`] lots under the switch-off line.
struct Watched {
    /// (lot from the first, which line) of the first call
    call: Option<(usize, &'static str)>,
    lots: usize,
    won: usize,
    /// largest fall, % of 500 $
    fall: f64,
}

/// The switch-off line over one grid's lots by their closes, a run of [`AGAIN`] lots at a time.
fn called(closes: &[f64]) -> Vec<Watched> {
    closes
        .chunks(AGAIN)
        .enumerate()
        .map(|(run, lots)| {
            let (mut won, mut sum, mut top, mut deepest) = (0_usize, 0.0_f64, 0.0_f64, 0.0_f64);
            let mut call = None;
            for (k, &pnl) in lots.iter().enumerate() {
                let n = k + 1;
                won += usize::from(pnl > 0.0);
                sum += pnl;
                top = top.max(sum);
                let fall = (top - sum) / DEPOSIT_USD;
                deepest = deepest.max(fall);
                if n < FROM_LOT || call.is_some() {
                    continue;
                }
                let at = run * AGAIN + n;
                if count(won) < 0.575 * count(n) - 13.6 {
                    call = Some((at, "won"));
                } else if fall > 0.075 + 1e-9 {
                    call = Some((at, "fall"));
                }
            }
            Watched {
                call,
                lots: lots.len(),
                won,
                fall: 100.0 * deepest,
            }
        })
        .collect()
}

/// The switch-off line over G's lots: a table of every run of 300 lots, and one line a grid with the first call. No mark.
pub(super) fn switch_off(v: &[Trade<'_>]) -> (String, String) {
    let mut table = String::from("grid\trun\tlots\twon\tlargest_fall_pct\tcalled_at_lot\tline\n");
    let mut said = String::new();
    for grid in GRIDS {
        let mut closes: Vec<(i64, f64)> = v
            .iter()
            .filter(|t| t.l.grid == grid)
            .map(|t| {
                let end = t.pieces.iter().map(|p| p.t).max().unwrap_or(t.l.t_out);
                (end, t.pnl)
            })
            .collect();
        closes.sort_by_key(|x| x.0);
        let runs = called(&closes.iter().map(|x| x.1).collect::<Vec<_>>());
        for (run, w) in runs.iter().enumerate() {
            let (at, line) = w
                .call
                .map_or((String::new(), ""), |(n, l)| (n.to_string(), l));
            let Watched {
                lots, won, fall, ..
            } = w;
            let _ = writeln!(
                table,
                "{grid}\t{}\t{lots}\t{won}\t{fall:.2}\t{at}\t{line}",
                run + 1
            );
        }
        let first = runs.iter().find_map(|r| r.call);
        let _ = writeln!(
            said,
            "switch-off\tG\tgrid {grid}\tlots {}\t{}",
            closes.len(),
            first.map_or("not called".to_string(), |(n, l)| format!(
                "called at lot {n} by the {l} line"
            ))
        );
    }
    (table, said)
}

fn rng(k: usize) -> Rng {
    Rng(u64::try_from(k + 1).unwrap_or(1).wrapping_mul(SEED) | 1)
}

/// `lot` sent `by` ms later.
fn moved(lot: &Lot1, by: i64) -> Lot1 {
    Lot1 {
        send: lot.send + by,
        t_in: lot.t_in + by,
        long: lot.long,
        key: lot.key,
        coin: lot.coin,
        big: lot.big.clone(),
        stick: lot.stick,
        size: lot.size,
        at: lot
            .at
            .iter()
            .map(|(f, pieces)| (*f, pieces.iter().map(|x| (x.0 + by, x.1, x.2)).collect()))
            .collect(),
    }
}

/// A history of [`DAYS_2025`] days with no memory in it: the range's own send times (begun again past its end), each with a lot
/// drawn alone from the grid's, the same draw for the four grids.
fn no_memory(grid: &Grid, range_days: i64, h: usize) -> Grid {
    let mut pool: Vec<&Lot1> = grid.lots.iter().collect();
    pool.sort_by_key(|l| l.send);
    let n = pool.len();
    let slots =
        usize::try_from(i64::try_from(n).unwrap_or(0) * DAYS_2025 / range_days.max(1)).unwrap_or(0);
    let mut r = rng(h);
    let mut lots: Vec<Lot1> = (0..slots)
        .filter_map(|j| {
            let u = r.below(1 << 30);
            let lot = pool.get(u * n / (1 << 30))?;
            let at = pool.get(j % n.max(1))?;
            let turns = i64::try_from(j / n.max(1)).unwrap_or(0);
            let send = at.send + turns * range_days * DAY_MS;
            Some(moved(lot, send - lot.send))
        })
        .collect();
    lots.sort_by_key(|l| l.t_in);
    Grid::new(lots)
}

/// A history of 3-day blocks of the range drawn until it is [`DAYS_2025`] days long: the lots' memory inside a block kept.
fn by_blocks(grid: &Grid, keys: &[i64], h: usize) -> Grid {
    let mut r = rng(h);
    let first = keys.first().copied().unwrap_or(0);
    let mut lots = Vec::new();
    for place in 0..(DAYS_2025 + BLOCK - 1) / BLOCK {
        let Some(&k) = keys.get(r.below(keys.len().max(1))) else {
            continue;
        };
        let by = (first + place - k) * BLOCK * DAY_MS;
        for &i in grid.blocks.get(&k).into_iter().flatten() {
            if let Some(l) = grid.lots.get(i) {
                lots.push(moved(l, by));
            }
        }
    }
    Grid::new(lots)
}

/// What a mark compares, of one history: the mean of the grids' $ and largest falls, risk / reward over their lots, the bad case
/// of its own blocks drawn again, and how many lots were sent smaller.
fn read(grids: &[Grid], braked: bool, picks: &[Vec<i64>]) -> Result<Num> {
    let (mut usd, mut fall, mut cut) = (0.0, 0.0, 0);
    let (mut plus, mut minus, mut won, mut lost) = (0.0, 0.0, 0_usize, 0_usize);
    for g in grids {
        let d = g.whole(braked);
        usd += d.sides[0].usd;
        fall += d.sides[0].fall;
        cut += d.halved + d.quartered;
        for (k, size) in d.took {
            let pnl: f64 = g
                .lots
                .get(k)
                .and_then(|l| l.at.get(size))
                .map_or(0.0, |x| x.1.iter().map(|p| p.2).sum());
            if pnl > 0.0 {
                (plus, won) = (plus + pnl, won + 1);
            } else {
                (minus, lost) = (minus + pnl, lost + 1);
            }
        }
    }
    let n = count(grids.len().max(1));
    let first = grids
        .iter()
        .filter_map(|g| g.blocks.keys().next().copied())
        .min()
        .unwrap_or(0);
    Ok(Num {
        usd: usd / n,
        fall: 100.0 * fall / n / DEPOSIT_USD,
        rr: (plus / count(won)) / (-minus / count(lost)),
        bad: bad_of(grids, braked, first, picks, 1)?,
        cut,
    })
}

/// (set 2, G) of one history.
fn pair(grids: &[Grid], h: usize) -> Result<(Num, Num)> {
    let keys: Vec<i64> = grids
        .iter()
        .flat_map(|g| g.blocks.keys().copied())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut r = rng(h + HISTORIES);
    let picks: Vec<Vec<i64>> = (0..HISTORY_DRAWS)
        .map(|_| {
            (0..keys.len())
                .filter_map(|_| keys.get(r.below(keys.len().max(1))).copied())
                .collect()
        })
        .collect();
    Ok((read(grids, false, &picks)?, read(grids, true, &picks)?))
}

fn quantiles(mut v: Vec<f64>) -> String {
    v.sort_by(f64::total_cmp);
    [50, 100, 200, 500, 800, 900, 950]
        .map(|p| {
            let at = (v.len() * p / 1_000).min(v.len().saturating_sub(1));
            format!("{:.3}", v.get(at).copied().unwrap_or(f64::NAN))
        })
        .join("\t")
}

/// H-633's deposits of a paired history: the name, the lots, with the brake.
pub(super) type Beside<'a> = (&'static str, &'a [Prep], bool);

/// The rows against each other in [`set_widths`]: (the set asked about, the one it is against).
const AGAINST: [(&str, &str); 3] = [("SET", "2"), ("SET", "G"), ("H", "G")];

/// H-633: the paired redraws of a seen range - histories of 2025's length made of its 3-day blocks, the same blocks for every
/// row, each history's bad case by drawing its own blocks again. The ratios of $, the largest fall, the bad case and $ per $ of
/// bad case (`set-widths.tsv`), and every history's numbers.
pub(super) fn set_widths(
    name: &str,
    rows: &[Beside<'_>],
    (first_day, last_day): (i64, i64),
    threads: usize,
) -> Result<(String, String)> {
    let seen: Vec<Deposits<'_>> = rows.iter().map(|r| Deposits::new(r.1)).collect();
    let keys: Vec<i64> = (first_day.div_euclid(BLOCK)..=last_day.div_euclid(BLOCK)).collect();
    let first = keys.first().copied().unwrap_or(0);
    let places = (DAYS_2025 + BLOCK - 1) / BLOCK;
    let n = usize::try_from(places).unwrap_or(0);
    let histories = on_threads(threads, HISTORIES, |h| {
        let mut r = rng(h + HISTORIES);
        let picks: Vec<Vec<i64>> = (0..HISTORY_DRAWS)
            .map(|_| {
                (0..n)
                    .map(|_| first + i64::try_from(r.below(n.max(1))).unwrap_or(0))
                    .collect()
            })
            .collect();
        seen.iter()
            .zip(rows)
            .map(|(d, row)| {
                let grids: Vec<Grid> = d.grids.iter().map(|g| by_blocks(g, &keys, h)).collect();
                read(&grids, row.2, &picks)
            })
            .collect::<Result<Vec<Num>>>()
    })?
    .into_iter()
    .collect::<Result<Vec<_>>>()?;
    let (mut out, mut each) = (String::new(), String::new());
    for (h, sets) in histories.iter().enumerate() {
        for (row, x) in rows.iter().zip(sets) {
            let _ = writeln!(
                each,
                "{name}\t{h}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}",
                row.0, x.usd, x.fall, x.rr, x.bad
            );
        }
    }
    let place = |what: &str| rows.iter().position(|r| r.0 == what);
    for (set, base) in AGAINST {
        let (Some(i), Some(j)) = (place(set), place(base)) else {
            continue;
        };
        let of = |f: fn(Num) -> f64| -> Vec<f64> {
            histories
                .iter()
                .filter_map(|h| Some(f(*h.get(i)?) / f(*h.get(j)?)))
                .collect()
        };
        for (what, v) in [
            ("$", of(|x| x.usd)),
            ("largest fall", of(|x| x.fall)),
            ("bad case", of(|x| x.bad)),
            ("$ per $ of bad case", of(|x| x.usd / x.bad.max(1e-9))),
        ] {
            let above =
                100.0 * count(v.iter().filter(|&&x| x > 1.0).count()) / count(v.len().max(1));
            let _ = writeln!(
                out,
                "{name}\t{set} / {base}\t{what}\t{}\t{above:.1}",
                quantiles(v)
            );
        }
    }
    Ok((out, each))
}

/// G's mark over histories of 2025's length made of a seen range's set 2: the ratios G / set 2 and the verdicts they give, and
/// every history's numbers (a threshold other than the written one is counted from them).
pub(super) fn widths(
    name: &str,
    prep: &[Prep],
    (first_day, last_day): (i64, i64),
    threads: usize,
) -> Result<(String, String)> {
    let seen = Deposits::new(prep);
    let keys: Vec<i64> = (first_day.div_euclid(BLOCK)..=last_day.div_euclid(BLOCK)).collect();
    let (mut out, mut each) = (String::new(), String::new());
    for memory in [false, true] {
        let pairs = on_threads(threads, HISTORIES, |h| {
            let grids: Vec<Grid> = seen
                .grids
                .iter()
                .map(|g| {
                    if memory {
                        by_blocks(g, &keys, h)
                    } else {
                        no_memory(g, last_day - first_day + 1, h)
                    }
                })
                .collect();
            pair(&grids, h)
        })?
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
        let kind = if memory { "3-day blocks" } else { "no memory" };
        for (h, (two, g)) in pairs.iter().enumerate() {
            for (what, x) in [("2", two), ("G", g)] {
                let _ = writeln!(
                    each,
                    "{name}\t{kind}\t{h}\t{what}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{}",
                    x.usd, x.fall, x.rr, x.bad, x.cut
                );
            }
        }
        let of = |f: fn(&(Num, Num)) -> f64| quantiles(pairs.iter().map(f).collect());
        for (what, row) in [
            ("fall G / set 2", of(|(two, g)| g.fall / two.fall)),
            ("bad case G / set 2", of(|(two, g)| g.bad / two.bad)),
            ("$ G / set 2", of(|(two, g)| g.usd / two.usd)),
            (
                "$ per $ of bad case G / set 2",
                of(|(two, g)| (g.usd / g.bad.max(1e-9)) / (two.usd / two.bad.max(1e-9))),
            ),
            ("rr G - set 2", of(|(two, g)| g.rr - two.rr)),
            ("set 2's fall %", of(|(two, _)| two.fall)),
        ] {
            let _ = writeln!(out, "{name}\t{kind}\t{what}\t{row}");
        }
        let share = |v: Verdict| {
            let n = pairs
                .iter()
                .filter(|(two, g)| judge(Mark::G, *g, *two, &BARS_7) == v)
                .count();
            100.0 * count(n) / count(pairs.len().max(1))
        };
        let _ = writeln!(
            out,
            "{name}\t{kind}\tmark %\tkeep {:.1}\tdrop {:.1}\ttoo few {:.1}",
            share(Verdict::Keep),
            share(Verdict::Drop),
            share(Verdict::Few)
        );
    }
    Ok((out, each))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_calls_by_won_and_by_fall_and_begins_again() {
        // 20 lots lost: won 0 < 0.575 x 20 - 13.6 is false (-2.1), the 24th: 0 < 0.2 calls it
        let lost = vec![-0.1; 30];
        assert_eq!(called(&lost)[0].call, Some((24, "won")));
        // a fall of 8 % of 500 $ inside the first 20 lots is read at the 20th
        let mut fall = vec![1.0; 19];
        fall.push(-40.0);
        assert_eq!(called(&fall)[0].call, Some((20, "fall")));
        // a second run of 300 counts its own lots and its own fall
        let mut two = vec![1.0; 300];
        two.extend(vec![-2.0; 25]);
        let runs = called(&two);
        assert_eq!((runs[0].call, runs[1].call), (None, Some((320, "fall"))));
    }

    fn lot(t: i64, pnl: f64) -> Lot1 {
        let at = SIZES
            .iter()
            .map(|&f| (f, vec![(t + 10, 100.0 * f, pnl * f)]))
            .collect();
        Lot1 {
            send: t,
            t_in: t + 1,
            long: true,
            key: 0,
            coin: 0,
            stick: false,
            big: None,
            size: 100.0,
            at,
        }
    }

    /// H-633: between version 4 and the sticks one lot a coin and side at a time; version 4 against itself as before.
    #[test]
    fn a_coin_and_side_hold_one_stream_at_a_time() {
        let of = |t: i64, key: u32, stick: bool| Lot1 {
            big: None,
            key,
            coin: 0,
            stick,
            ..lot(t, 1.0)
        };
        let taken = |lots: Vec<Lot1>| {
            let g = Grid::new(lots);
            let d = g.whole(false);
            d.took.iter().map(|x| x.0).collect::<Vec<_>>()
        };
        // every lot is open from t + 1 to t + 10
        assert_eq!(taken(vec![of(0, 1, false), of(2, 1, true)]), [0]);
        assert_eq!(taken(vec![of(0, 1, true), of(2, 1, false)]), [0]);
        assert_eq!(taken(vec![of(0, 1, true), of(2, 1, true)]), [0]);
        assert_eq!(taken(vec![of(0, 1, false), of(2, 1, false)]), [0, 1]);
        assert_eq!(taken(vec![of(0, 1, false), of(2, 2, true)]), [0, 1]);
        // the first is closed
        assert_eq!(taken(vec![of(0, 1, false), of(20, 1, true)]), [0, 1]);
    }

    #[test]
    fn a_redraw_replays_the_brake_in_the_drawn_order() {
        // two blocks: a loss of 8 % then a loss again. Drawn as they are the second lot goes at a quarter
        let day = BLOCK * DAY_MS;
        let g = Grid::new(vec![lot(0, -40.0), lot(day, -40.0)]);
        let as_is = g.drawn(true, 0, &[0, 1]);
        assert!((as_is.sides[0].usd + 50.0).abs() < 1e-9);
        // the other order: the same two lots, the second again a quarter
        let turned = g.drawn(true, 0, &[1, 0]);
        assert!((turned.sides[0].usd + 50.0).abs() < 1e-9);
        assert!((g.drawn(false, 0, &[1, 0]).sides[0].usd + 80.0).abs() < 1e-9);
    }
}
