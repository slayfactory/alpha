//! Item 3 (`kb/task/TK-1125/double-add.md`): the rows of one road, each beside the plain larger version 4 at its bad case.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use alpha::wickentry::tape::DAY_MS;
use anyhow::{Context, Result};

use super::super::super::levers::Rng;
use super::super::super::read::{self, Cell, Range};
use super::super::super::{Args, Span};
use super::super::brake::on_threads;
use super::super::versions::third;
use super::super::{dealt, prepare, Prep, CAP};
use super::count::{self, gap_of, Got};
use super::deal::{deal, Dealt, Item, Taken, With};
use super::plan::{self, Pieces, Plans, Var, FACTORS};
use crate::fastturn::load;
use crate::fastturn::money::month;
use crate::riskset::lots::HOUR_MS;
use crate::riskset::money::{taking, GRIDS};

const DEPOSIT: f64 = 500.0;
/// All open parts together with an added one.
const WITH_ADDS: f64 = 1_000.0;
const DRAWS: usize = 4_000;
const BLOCK: i64 = 3;
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;
const SIDES: [&str; 4] = ["all", "long", "short", "still long"];
/// The sizes of the plain larger version 4: `LOW + k * STEP`, `k < SIZES`.
const LOW: f64 = 0.6;
const STEP: f64 = 0.05;
const SIZES: usize = 41;

fn count_f(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// One grid's items and, to each, the lot's place in the range and its 3-day block.
struct Grid {
    of: Vec<usize>,
    items: Vec<Item>,
    blocks: Vec<Vec<usize>>,
}

struct Book {
    grids: Vec<Grid>,
    plans: Vec<Plans>,
}

fn item(p: &Prep, k: f64, coin: u32) -> Item {
    let at = FACTORS.map(|f| {
        let size = (p.size * k).min(CAP) * f;
        let trade = match &p.take {
            Some((price, share, quals)) => {
                taking(&p.lot, size, *price, *share, quals.iter().copied())
            }
            None => taking(&p.lot, size, p.lot.p_in, 0.0, std::iter::empty()),
        };
        let pieces: Pieces = trade.pieces.iter().map(|x| (x.t, x.freed, x.pnl)).collect();
        (size, pieces)
    });
    Item {
        send: p.lot.send(),
        t_in: p.lot.t_in,
        long: p.lot.sd > 0,
        still: p.line && p.lot.sd > 0,
        coin,
        at,
    }
}

/// The grids of a range with every first order `k` times its size.
fn grids(preps: &[Prep], k: f64, first: i64, blocks: usize) -> Vec<Grid> {
    let mut coins: HashMap<&str, u32> = HashMap::new();
    let named: Vec<u32> = preps
        .iter()
        .map(|p| {
            let n = u32::try_from(coins.len()).unwrap_or(u32::MAX);
            *coins.entry(p.lot.coin.as_str()).or_insert(n)
        })
        .collect();
    GRIDS
        .iter()
        .map(|&g| {
            let mut of: Vec<usize> = (0..preps.len())
                .filter(|&i| preps.get(i).is_some_and(|p| p.lot.grid == g))
                .collect();
            of.sort_by(|&a, &b| {
                let key = |i: usize| preps.get(i).map(|p| (p.lot.t_in, p.lot.coin.as_str()));
                key(a).cmp(&key(b))
            });
            let items: Vec<Item> = of
                .iter()
                .filter_map(|&i| {
                    let coin = named.get(i).copied()?;
                    preps.get(i).map(|p| item(p, k, coin))
                })
                .collect();
            let mut by = vec![Vec::new(); blocks];
            for (n, x) in items.iter().enumerate() {
                let day = (x.send + 4 * HOUR_MS).div_euclid(DAY_MS) - first;
                let b = usize::try_from(day.max(0) / BLOCK)
                    .unwrap_or(0)
                    .min(blocks - 1);
                if let Some(v) = by.get_mut(b) {
                    v.push(n);
                }
            }
            Grid {
                of,
                items,
                blocks: by,
            }
        })
        .collect()
}

fn with<'a>(plans: &'a [Plans], g: &'a Grid, v: Option<usize>) -> With<'a> {
    v.map(|v| (plans, g.of.as_slice(), v))
}

/// The real path of every grid.
fn real(
    grids: &[Grid],
    plans: &[Plans],
    v: Option<usize>,
    brake: bool,
    caps: (f64, f64),
) -> Vec<Dealt> {
    grids
        .iter()
        .map(|g| {
            let path = (0..g.items.len()).map(|n| (n, 0));
            deal(&g.items, path, with(plans, g, v), brake, caps.0, caps.1)
        })
        .collect()
}

/// `(usd, fall)` of all sides, the mean of the grids, under each redraw of the 3-day blocks.
fn redraws(
    a: &Args,
    grids: &[Grid],
    blocks: usize,
    plans: &[Plans],
    v: Option<usize>,
    caps: (f64, f64),
) -> Result<Vec<(f64, f64)>> {
    on_threads(a.threads, DRAWS, |d| {
        let mut r = Rng(u64::try_from(d + 1).unwrap_or(1).wrapping_mul(SEED) | 1);
        let seq: Vec<usize> = (0..blocks).map(|_| r.below(blocks)).collect();
        let (mut usd, mut fall) = (0.0, 0.0);
        for g in grids {
            let order = seq.iter().enumerate().flat_map(|(place, &b)| {
                let moved = (i64::try_from(place).unwrap_or(0) - i64::try_from(b).unwrap_or(0))
                    * BLOCK
                    * DAY_MS;
                g.blocks
                    .get(b)
                    .into_iter()
                    .flatten()
                    .map(move |&n| (n, moved))
            });
            let dealt = deal(&g.items, order, with(plans, g, v), true, caps.0, caps.1);
            usd += dealt.sides[0].usd / count_f(grids.len());
            fall += dealt.sides[0].fall / count_f(grids.len());
        }
        (usd, fall)
    })
}

/// The largest fall that one in twenty of the redraws exceeds.
fn bad(draws: &[(f64, f64)]) -> f64 {
    let mut v: Vec<f64> = draws.iter().map(|d| d.1).collect();
    v.sort_by(f64::total_cmp);
    v.get(v.len() * 95 / 100).copied().unwrap_or(f64::NAN)
}

/// What a row's side is read by; $ and counts are the mean of the grids.
#[derive(Clone, Copy, Default)]
struct M {
    usd: f64,
    fall: f64,
    rr: f64,
    won: f64,
    worst: f64,
    run: f64,
    trades: f64,
    adds: f64,
    add_usd: f64,
    first_change: f64,
    most_out: f64,
    no_top: f64,
    no_coin: f64,
    /// the gap to version 4 that the same lots at another brake share make, and that of the lots no longer or newly taken
    size_change: f64,
    lots_change: f64,
    lost: f64,
    new: f64,
}

fn stored(i: &Item, share: usize) -> f64 {
    i.at.get(share)
        .map_or(0.0, |(_, p)| p.iter().map(|x| x.2).sum())
}

/// `base`: version 4 dealt on the same grids.
fn measure(grids: &[Grid], dealt: &[Dealt], base: &[Dealt], side: usize) -> M {
    let n = count_f(grids.len());
    let mut m = M {
        worst: 0.0,
        ..M::default()
    };
    for ((g, d), b) in grids.iter().zip(dealt).zip(base) {
        let mine: Vec<(&Item, &Taken)> = d
            .taken
            .iter()
            .filter_map(|t| g.items.get(t.item).map(|i| (i, t)))
            .filter(|(i, _)| match side {
                1 => i.long,
                2 => !i.long,
                3 => i.still,
                _ => true,
            })
            .collect();
        let path = d.sides.get(side).copied().unwrap_or_default();
        m.usd += path.usd / n;
        m.fall += 100.0 * path.fall / DEPOSIT / n;
        let mean = |wins: bool| {
            let v: Vec<f64> = mine
                .iter()
                .map(|x| x.1.pnl)
                .filter(|&p| (p > 0.0) == wins)
                .collect();
            v.iter().sum::<f64>() / count_f(v.len().max(1))
        };
        m.rr += (mean(true) / -mean(false).min(-1e-9)) / n;
        let won = mine.iter().filter(|x| x.1.pnl > 0.0).count();
        m.won += 100.0 * count_f(won) / count_f(mine.len().max(1)) / n;
        m.worst = mine.iter().map(|x| x.1.pnl).fold(m.worst, f64::min);
        let mut at: Vec<(i64, f64)> = mine.iter().map(|x| (x.1.end, x.1.pnl)).collect();
        at.sort_by_key(|x| x.0);
        let (mut run, mut longest) = (0_u32, 0_u32);
        for (_, pnl) in at {
            run = if pnl > 0.0 { 0 } else { run + 1 };
            longest = longest.max(run);
        }
        m.run = m.run.max(f64::from(longest));
        m.trades += count_f(mine.len()) / n;
        for (item, t) in mine.iter().filter(|x| x.1.add_usd > 0.0) {
            m.adds += 1.0 / n;
            m.add_usd += t.add_pnl / n;
            m.first_change += (t.pnl - t.add_pnl - stored(item, t.share)) / n;
        }
        let mut theirs: HashMap<usize, f64> = b
            .taken
            .iter()
            .filter(|t| {
                g.items.get(t.item).is_some_and(|i| match side {
                    1 => i.long,
                    2 => !i.long,
                    3 => i.still,
                    _ => true,
                })
            })
            .map(|t| (t.item, t.pnl))
            .collect();
        for (item, t) in &mine {
            match theirs.remove(&t.item) {
                Some(pnl) => m.size_change += (stored(item, t.share) - pnl) / n,
                None => {
                    m.lots_change += stored(item, t.share) / n;
                    m.new += 1.0 / n;
                }
            }
        }
        // summed in the items' order, so that one run gives one number
        let mut gone: Vec<(usize, f64)> = theirs.into_iter().collect();
        gone.sort_by_key(|x| x.0);
        for (_, pnl) in gone {
            m.lots_change -= pnl / n;
            m.lost += 1.0 / n;
        }
        m.most_out = m.most_out.max(d.most_out);
        let mut pnls: Vec<f64> = mine.iter().map(|x| x.1.pnl).collect();
        pnls.sort_by(|a, b| b.total_cmp(a));
        m.no_top += (path.usd - pnls.iter().take(10).sum::<f64>()) / n;
        let mut by: BTreeMap<u32, f64> = BTreeMap::new();
        for (i, t) in &mine {
            *by.entry(i.coin).or_default() += t.pnl;
        }
        m.no_coin += (path.usd - by.values().copied().fold(0.0, f64::max)) / n;
    }
    m
}

fn cells(m: &M) -> String {
    format!(
        "{:.0}\t{:.2}\t{:.3}\t{:.1}\t{:.2}\t{:.0}\t{:.1}\t{:.1}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.1}\t{:.1}",
        m.usd,
        m.fall,
        m.rr,
        m.won,
        m.worst,
        m.run,
        m.trades,
        m.adds,
        m.add_usd,
        m.first_change,
        m.most_out,
        m.no_top,
        m.no_coin,
        m.size_change,
        m.lots_change,
        m.lost,
        m.new,
    )
}

const MEASURES: &str = "usd\tfall_pct\trr\twon\tworst\tlosing_run\ttrades\tadds\tadd_usd\tfirst_change_usd\tmost_out\tno_top10_usd\tno_best_coin_usd\tsize_change_usd\tlots_change_usd\tlots_lost\tlots_new";

/// The plain larger version 4 at one size: its real numbers, its redraws and their bad case.
struct Ruler {
    m: M,
    draws: Vec<(f64, f64)>,
    bad: f64,
}

struct Rulers<'a> {
    a: &'a Args,
    preps: &'a [Prep],
    first: i64,
    blocks: usize,
    made: HashMap<(usize, bool), Ruler>,
}

impl Rulers<'_> {
    fn size(n: usize) -> f64 {
        LOW + STEP * count_f(n)
    }

    fn make(&mut self, n: usize, wide: bool) -> Result<f64> {
        if let Some(r) = self.made.get(&(n, wide)) {
            return Ok(r.bad);
        }
        let caps = if wide {
            (WITH_ADDS, WITH_ADDS)
        } else {
            (DEPOSIT, DEPOSIT)
        };
        let g = grids(self.preps, Self::size(n), self.first, self.blocks);
        let dealt = real(&g, &[], None, true, caps);
        let draws = redraws(self.a, &g, self.blocks, &[], None, caps)?;
        let made = Ruler {
            m: measure(&g, &dealt, &dealt, 0),
            bad: bad(&draws),
            draws,
        };
        let out = made.bad;
        self.made.insert((n, wide), made);
        Ok(out)
    }

    /// The size whose bad case is nearest `want`: the bad case grows with the size.
    fn at(&mut self, want: f64, wide: bool) -> Result<usize> {
        let (mut lo, mut hi) = (0_usize, SIZES - 1);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if self.make(mid, wide)? < want {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let (low, high) = (self.make(lo, wide)?, self.make(hi, wide)?);
        Ok(if (want - low).abs() <= (high - want).abs() {
            lo
        } else {
            hi
        })
    }

    /// `k \t usd \t fall \t rr \t paired` of the larger version 4 at `want`, `paired` = the share of redraws the row beats it in.
    fn beside(&mut self, want: f64, row: &[(f64, f64)], wide: bool) -> Result<String> {
        let n = self.at(want, wide)?;
        let r = self.made.get(&(n, wide)).context("ruler")?;
        let won = row.iter().zip(&r.draws).filter(|(a, b)| a.0 > b.0).count();
        Ok(format!(
            "{:.2}\t{:.0}\t{:.2}\t{:.3}\t{:.1}",
            Self::size(n),
            r.m.usd,
            r.m.fall,
            r.m.rr,
            100.0 * count_f(won) / count_f(row.len().max(1))
        ))
    }
}

fn months(out: &mut String, head: &str, grids: &[Grid], dealt: &[Dealt]) {
    let mut by: BTreeMap<(u32, &str), f64> = BTreeMap::new();
    for (g, d) in grids.iter().zip(dealt) {
        for t in &d.taken {
            let Some(i) = g.items.get(t.item) else {
                continue;
            };
            let m = month(i.send) % 100;
            *by.entry((m, "all")).or_default() += t.pnl / count_f(grids.len());
            let side = if i.long { "long" } else { "short" };
            *by.entry((m, side)).or_default() += t.pnl / count_f(grids.len());
        }
    }
    for ((m, side), usd) in by {
        let _ = writeln!(out, "{head}\t{side}\t{m}\t{usd:.0}");
    }
}

struct Out {
    rows: String,
    months: String,
}

fn range_rows(
    a: &Args,
    span: &Span,
    r: &Range,
    flight: i64,
    left: bool,
    out: &mut Out,
) -> Result<()> {
    let row = third();
    let cell: &Cell = r.cell(flight, row.near, false).context("cell")?;
    let preps = prepare(cell, &row, false);
    let gap = {
        let got = count::read(a, r, cell, &preps)?;
        let taken: std::collections::HashSet<usize> = dealt(&preps, 1.0)
            .iter()
            .map(|t| std::ptr::from_ref(t.l).addr())
            .collect();
        let mine: Vec<(&Prep, &[Option<Got>; 4])> = preps
            .iter()
            .zip(&got)
            .filter(|(p, _)| taken.contains(&std::ptr::from_ref(&p.lot).addr()))
            .collect();
        gap_of(&mine)
    };
    println!(
        "{}: gaps slip {:.1} bps, engine {:.1}, exit {:.1}",
        r.name,
        gap.slip * 1e4,
        gap.engine * 1e4,
        gap.exit * 1e4
    );
    let vars = if left {
        plan::left_variants()
    } else {
        plan::variants()
    };
    let first = load::day_of(span.from);
    let days = usize::try_from(load::day_of(span.to) - first + 1)?;
    let blocks = days.div_ceil(3).max(1);
    let book = Book {
        grids: grids(&preps, 1.0, first, blocks),
        plans: plan::read(a, r, cell, &preps, gap, &vars)?,
    };
    let caps = (DEPOSIT, WITH_ADDS);
    let mut rulers = Rulers {
        a,
        preps: &preps,
        first,
        blocks,
        made: HashMap::new(),
    };
    // version 4 itself, without and with the brake: the gate of the deal
    for brake in [false, true] {
        let v4 = real(&book.grids, &[], None, brake, (DEPOSIT, DEPOSIT));
        let m = measure(&book.grids, &v4, &v4, 0);
        println!(
            "{}: version 4 {} brake: {:.0} $ / fall {:.2} % / rr {:.3}",
            r.name,
            if brake { "with" } else { "without" },
            m.usd,
            m.fall,
            m.rr
        );
    }
    let v4 = real(&book.grids, &[], None, true, (DEPOSIT, DEPOSIT));
    let v4_draws = redraws(a, &book.grids, blocks, &[], None, (DEPOSIT, DEPOSIT))?;
    let want = bad(&v4_draws);
    for (s, side) in SIDES.iter().enumerate() {
        let _ = writeln!(
            out.rows,
            "{}\t{flight}\tversion 4\t{side}\t{}\t{:.2}",
            r.name,
            cells(&measure(&book.grids, &v4, &v4, s)),
            100.0 * want / DEPOSIT
        );
    }
    months(
        &mut out.months,
        &format!("{}\t{flight}\tversion 4", r.name),
        &book.grids,
        &v4,
    );
    let mut controls: BTreeMap<String, ([M; 4], f64)> = BTreeMap::new();
    for (n, v) in vars.iter().enumerate() {
        let dealt = real(&book.grids, &book.plans, Some(n), true, caps);
        let ms: Vec<M> = (0..SIDES.len())
            .map(|s| measure(&book.grids, &dealt, &v4, s))
            .collect();
        if v.drawn.is_some() {
            let name = Var {
                drawn: Some(0),
                ..*v
            }
            .name();
            let sum = controls.entry(name).or_default();
            for (to, m) in sum.0.iter_mut().zip(&ms) {
                add_up(to, m);
            }
            sum.1 += 1.0;
            continue;
        }
        let draws = redraws(a, &book.grids, blocks, &book.plans, Some(n), caps)?;
        let want = bad(&draws);
        let narrow = rulers.beside(want, &draws, false)?;
        let wide = rulers.beside(want, &draws, true)?;
        for (s, (side, m)) in SIDES.iter().zip(&ms).enumerate() {
            let tail = if s == 0 {
                format!("\t{narrow}\t{wide}")
            } else {
                String::new()
            };
            let _ = writeln!(
                out.rows,
                "{}\t{flight}\t{}\t{side}\t{}\t{:.2}{tail}",
                r.name,
                v.name(),
                cells(m),
                if s == 0 { 100.0 * want / DEPOSIT } else { 0.0 },
            );
        }
        months(
            &mut out.months,
            &format!("{}\t{flight}\t{}", r.name, v.name()),
            &book.grids,
            &dealt,
        );
        println!("{}: {} read", r.name, v.name());
    }
    for (name, (sums, n)) in controls {
        for (side, m) in SIDES.iter().zip(sums) {
            let _ = writeln!(
                out.rows,
                "{}\t{flight}\t{name}\t{side}\t{}",
                r.name,
                cells(&over(m, n))
            );
        }
    }
    Ok(())
}

fn add_up(to: &mut M, m: &M) {
    to.usd += m.usd;
    to.fall += m.fall;
    to.rr += m.rr;
    to.won += m.won;
    to.worst += m.worst;
    to.run += m.run;
    to.trades += m.trades;
    to.adds += m.adds;
    to.add_usd += m.add_usd;
    to.first_change += m.first_change;
    to.most_out += m.most_out;
    to.no_top += m.no_top;
    to.no_coin += m.no_coin;
    to.size_change += m.size_change;
    to.lots_change += m.lots_change;
    to.lost += m.lost;
    to.new += m.new;
}

fn over(m: M, n: f64) -> M {
    M {
        usd: m.usd / n,
        fall: m.fall / n,
        rr: m.rr / n,
        won: m.won / n,
        worst: m.worst / n,
        run: m.run / n,
        trades: m.trades / n,
        adds: m.adds / n,
        add_usd: m.add_usd / n,
        first_change: m.first_change / n,
        most_out: m.most_out / n,
        no_top: m.no_top / n,
        no_coin: m.no_coin / n,
        size_change: m.size_change / n,
        lots_change: m.lots_change / n,
        lost: m.lost / n,
        new: m.new / n,
    }
}

/// `--add [left:]flight:cell`: the ranges read one at a time, `rows.tsv` and `months.tsv`; `left:` reads item 6's cells.
pub(in super::super::super) fn write(a: &Args, spans: &[Span], word: &str) -> Result<()> {
    let rest = word.strip_prefix("left:");
    let left = rest.is_some();
    let (flight, id) = super::super::brake::cell::parse(rest.unwrap_or(word))?;
    let mut out = Out {
        rows: format!(
            "range\tflight\trow\tside\t{MEASURES}\tbad_pct\tk500\tk500_usd\tk500_fall\tk500_rr\tpaired500\tk1000\tk1000_usd\tk1000_fall\tk1000_rr\tpaired1000\n"
        ),
        months: String::from("range\tflight\trow\tside\tmonth\tusd\n"),
    };
    for (i, span) in spans.iter().enumerate() {
        let carry = i.checked_sub(1).and_then(|k| spans.get(k));
        let r = read::range(a, span, carry, Some(&[(flight, id)]))?;
        range_rows(a, span, &r, flight, left, &mut out)?;
        std::fs::write(a.out.join("rows.tsv"), &out.rows).context("rows.tsv")?;
        std::fs::write(a.out.join("months.tsv"), &out.months).context("months.tsv")?;
    }
    Ok(())
}
