//! `book flight --joint` (PS-1489 with the edits of PS-1490): the cells of the source of 4 % without the 5 % filter, set against the
//! robot with the border at 5 % (the cells of the source of 5 %) and against the plain post-only order, at the three prices of the
//! repaired walk; the eight rows of choosing; the critic's replay of a later cancel (`--replay`); the lots of a coarse price step.
//! Tables and the registered word. Owner: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально
//! охуевше приносят» · «проверь еще с ебаным шагом цены монеты».
//!
//! A cell is found by its label. A class of the blow is by the size at the send of the order that filled, one deposit of 500 $ a
//! grid within the row.
//!
//! A child of `flight`.

use super::border::Read;
use super::*;
use crate::wickentry::blowlist::grid_step;
use crate::wickentry::book::risktables::follow::rings::elsewhere::newlist::reinvest;

/// the row of the word, the plain post-only order of the same source and the robot with the border at 5 %
const MAIN: &str = "L4-4-bx3-first";
const PLAIN: &str = "L4-4-bx2-first";
const FIVE: &str = "M4-4-bx3-first";
/// the labels of the source of 4 %, beside `MAIN`
const BESIDE: [&str; 7] = [
    PLAIN,
    "L4-4-bx2-whole",
    MAIN,
    "L4-4-bx3-whole",
    "L2-2-bx2-first",
    "L2-2-bx2-whole",
    "L4-4-bx0",
];
/// the robots with the border at 5 %
const SOURCE5: [&str; 4] = ["M4-4-bx2-first", FIVE, "M4-4-bx2-whole", "M4-4-bx3-whole"];
/// `(border %, label)`: the eight rows of choosing
const CHOICE: [(u8, &str); 8] = [
    (4, PLAIN),
    (4, MAIN),
    (4, "L4-4-bx2-whole"),
    (4, "L4-4-bx3-whole"),
    (5, "M4-4-bx2-first"),
    (5, FIVE),
    (5, "M4-4-bx2-whole"),
    (5, "M4-4-bx3-whole"),
];
const AT_4: [(&str, f64, f64); 3] = [
    ("4+", 4.0, f64::INFINITY),
    ("4-5", 4.0, 5.0),
    ("5+", 5.0, f64::INFINITY),
];
const MONTHS: [u32; 3] = [202_610, 202_611, 202_612];
/// a price step above this share of the price is coarse
const COARSE: f64 = 0.000_5;
/// the lots of one coin and side this close together are one chain
const CHAIN_MS: i64 = 600_000;

/// The price step of every `(coin, day)` with a fill, from the day's prints.
pub(super) struct Steps(HashMap<(String, i64), f64>);

impl Steps {
    pub(super) fn read(tape: &Path, lots: &[Lot], threads: usize) -> Self {
        let mut days: BTreeMap<String, BTreeSet<i64>> = BTreeMap::new();
        for l in lots {
            days.entry(l.trade.coin.clone())
                .or_default()
                .insert(l.trade.t_in.div_euclid(DAY_MS));
        }
        let coins: Vec<(String, BTreeSet<i64>)> = days.into_iter().collect();
        let read = par_map(&coins, threads, |(coin, days)| {
            let mut t = CoinTape::with_last_day(tape, coin, LAST_DAY);
            days.iter()
                .filter_map(|&d| {
                    let (day, _) = t.slice_usd(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS);
                    let step = grid_step(&day.pe8);
                    (step > 0).then(|| ((coin.clone(), d), f64_from_i64(step) / 1e8))
                })
                .collect::<Vec<_>>()
        });
        Self(read.into_iter().flatten().collect())
    }

    /// Is the step of the fill's day coarse for its price? A day without a step is not.
    fn coarse(&self, t: &Trade) -> bool {
        self.0
            .get(&(t.coin.clone(), t.t_in.div_euclid(DAY_MS)))
            .is_some_and(|&s| coarse_step(s, t.p_in))
    }

    /// The columns of the coarse lots among the trades the deposit took.
    pub(super) fn columns(&self, ctx: &Ctx, trades: &[Trade]) -> Line {
        let t = taken(trades, 0);
        let of: Vec<&&Trade> = t.iter().filter(|x| self.coarse(x)).collect();
        let mut l = Line::new();
        num(&mut l, "trades", ctx.per_grid(t.len()));
        num(
            &mut l,
            "usd",
            t.iter().map(|x| usd_of(x)).sum::<f64>() / ctx.grids,
        );
        num(&mut l, "coarse_trades", ctx.per_grid(of.len()));
        num(
            &mut l,
            "coarse_usd",
            of.iter().map(|x| usd_of(x)).sum::<f64>() / ctx.grids,
        );
        l
    }
}

/// A step over a price that stands on the edge is that edge, not a float beside it.
fn coarse_step(step: f64, price: f64) -> bool {
    (step / price * 1e9).round() / 1e9 > COARSE
}

/// The lots of the cell with a label and a blow in `[from, below)`.
fn lots_at<'a>(read: &Read<'a>, label: &str, from: f64, below: f64) -> Vec<&'a Lot> {
    let Some(c) = read.cells.iter().find(|c| c.label == label) else {
        return Vec::new();
    };
    read.lots
        .iter()
        .filter(|l| l.cell == c.id && l.order.max1s >= from && l.order.max1s < below)
        .collect()
}

/// The worst sum of one coin and side inside `CHAIN_MS` of one grid, $.
fn worst_chain(t: &[&Trade]) -> f64 {
    let mut by: BTreeMap<(&str, &str, i8), Vec<(i64, f64)>> = BTreeMap::new();
    for x in t {
        by.entry((&x.phase, &x.coin, x.sd))
            .or_default()
            .push((x.t_in, usd_of(x)));
    }
    let mut worst = 0.0_f64;
    for mut v in by.into_values() {
        v.sort_by_key(|x| x.0);
        for (i, first) in v.iter().enumerate() {
            let sum: f64 = v
                .iter()
                .skip(i)
                .take_while(|x| x.0 - first.0 <= CHAIN_MS)
                .map(|x| x.1)
                .sum();
            worst = worst.min(sum);
        }
    }
    worst
}

/// The sum without the two coins that earned the most, $ a grid.
fn without_two(ctx: &Ctx, t: &[&Trade]) -> f64 {
    let mut by: BTreeMap<&str, f64> = BTreeMap::new();
    for x in t {
        *by.entry(x.coin.as_str()).or_default() += usd_of(x) / ctx.grids;
    }
    let mut v: Vec<f64> = by.into_values().collect();
    v.sort_by(|a, b| b.total_cmp(a));
    v.iter().skip(2).sum()
}

/// What `row` of `flight` lacks of the full set: the medians and ends of the excursions, the worst chain, two coins out and every
/// money column as % of the deposit.
fn more(ctx: &Ctx, trades: &[Trade], sd: i8) -> Line {
    let t = taken(trades, sd);
    let mfe: Vec<f64> = t.iter().map(|x| x.mfe * 1e4).collect();
    let mae: Vec<f64> = t.iter().map(|x| x.mae * 1e4).collect();
    let mut l = Line::new();
    num(
        &mut l,
        "mfe_worst_bps",
        mfe.iter().copied().fold(f64::NAN, f64::min),
    );
    num(
        &mut l,
        "mae_worst_bps",
        mae.iter().copied().fold(f64::NAN, f64::min),
    );
    num(&mut l, "mfe_median_bps", median(mfe));
    num(&mut l, "mae_median_bps", median(mae));
    let chain = worst_chain(&t);
    num(&mut l, "worst_chain_usd", chain);
    num(&mut l, "worst_chain_pct", chain / DEPOSIT * 100.0);
    num(&mut l, "usd_without_two_coins", without_two(ctx, &t));
    l
}

/// The deposit of 500 $ put back into itself, by month: the mean of the grids.
fn reinvested(ctx: &Ctx, trades: &[Trade]) -> Line {
    let mut grids: BTreeMap<&str, Vec<(i64, i64, f64)>> = BTreeMap::new();
    for x in taken(trades, 0) {
        grids
            .entry(x.phase.as_str())
            .or_default()
            .push((x.t_in, x.t_out, usd_of(x)));
    }
    let all: Vec<_> = grids.values().map(|v| reinvest(v, &MONTHS)).collect();
    let mut l = Line::new();
    for (i, m) in MONTHS.into_iter().enumerate() {
        let at = all.iter().filter_map(|r| r.at_month.get(i)).sum::<f64>() / ctx.grids;
        num(&mut l, month_name(m), at);
    }
    let dd: Vec<f64> = all.iter().map(|r| r.drawdown_pct).collect();
    num(&mut l, "dd_pct_mean", mean(&dd));
    num(
        &mut l,
        "dd_pct_worst",
        dd.iter().copied().fold(f64::NAN, f64::max),
    );
    l
}

/// The $ a grid of the trades taken, by 3-day block.
fn blocks(ctx: &Ctx, trades: &[Trade]) -> Vec<f64> {
    blocks_of(ctx, &taken(trades, 0))
}

/// The columns of a gain of `main` over `base`: 2.8 SE, the difference and its band.
fn gain(ctx: &Ctx, main: &[f64], base: &[f64], name: &str, line: &mut Line) -> (f64, f64) {
    let d: Vec<f64> = main.iter().zip(base).map(|(a, b)| a - b).collect();
    let (lo, hi, se) = ctx.band(&d);
    num(line, format!("{name}_2.8se"), 2.8 * se);
    num(line, format!("{name}_gain"), d.iter().sum::<f64>());
    num(line, format!("{name}_lo"), lo);
    num(line, format!("{name}_hi"), hi);
    (lo, hi)
}

/// The word of PS-1490 and its rank (0 = the weakest) from the bands of MAIN and of its two gains.
fn word(main_lo: f64, border: (f64, f64), cancel: (f64, f64)) -> (u8, String) {
    if main_lo.is_nan() || main_lo <= 0.0 {
        return (0, "not seen".into());
    }
    if border.0 > 0.0 && cancel.0 > 0.0 {
        return (2, "both stand together".into());
    }
    let mut what = Vec::new();
    for (name, (lo, hi)) in [("border", border), ("cancel", cancel)] {
        if hi < 0.0 {
            what.push(format!("{name} costs"));
        } else if lo <= 0.0 {
            what.push(format!("{name} not seen apart"));
        }
    }
    (
        1,
        format!(
            "the line earns, the gains are not seen apart: {}",
            what.join(", ")
        ),
    )
}

/// One row of the word: MAIN, what the border and what the cancel add.
fn word_line(ctx: &Ctx, what: &str, main: &[Trade], five: &[Trade], plain: &[Trade]) -> (u8, Line) {
    let m = blocks(ctx, main);
    let (lo, hi, _) = ctx.band(&m);
    let mut l = Line::new();
    put(&mut l, "row", what);
    num(&mut l, "usd", m.iter().sum::<f64>());
    num(
        &mut l,
        "pct_of_500",
        m.iter().sum::<f64>() / DEPOSIT * 100.0,
    );
    num(&mut l, "lo", lo);
    num(&mut l, "hi", hi);
    num(&mut l, "trades", ctx.per_grid(taken(main, 0).len()));
    let border = gain(ctx, &m, &blocks(ctx, five), "border", &mut l);
    let cancel = gain(ctx, &m, &blocks(ctx, plain), "cancel", &mut l);
    let (rank, text) = word(lo, border, cancel);
    put(&mut l, "word", text);
    (rank, l)
}

/// The row best on the two other months read on the third; `by[row][month]` $.
fn choose(by: &[[f64; 3]], month: usize) -> Option<usize> {
    let two = |r: &[f64; 3]| -> f64 {
        r.iter()
            .enumerate()
            .filter(|(i, _)| *i != month)
            .map(|x| x.1)
            .sum()
    };
    (0..by.len()).max_by(|&a, &b| {
        let of = |i: usize| by.get(i).map_or(f64::NAN, two);
        of(a).total_cmp(&of(b)).then(b.cmp(&a))
    })
}

fn choice_lines(read: &Read, prices: &[Price]) -> Vec<Line> {
    let mut out = Vec::new();
    for &price in prices {
        let mut by = Vec::new();
        for (border, label) in CHOICE {
            let from = if border == 4 { 4.0 } else { f64::NEG_INFINITY };
            let trades = priced(
                &lots_at(read, label, from, f64::INFINITY),
                price,
                read.gaps,
                read.any,
            );
            let t = taken(&trades, 0);
            let mut months = [0.0; 3];
            for x in &t {
                if let Some(v) = MONTHS
                    .iter()
                    .position(|&m| m == month_of(x.t_out))
                    .and_then(|i| months.get_mut(i))
                {
                    *v += usd_of(x) / read.ctx.grids;
                }
            }
            by.push(months);
        }
        let row = |what: String, months: [f64; 3]| {
            let mut l = Line::new();
            put(&mut l, "price", price.word());
            put(&mut l, "row", what);
            for (m, v) in MONTHS.into_iter().zip(months) {
                num(&mut l, month_name(m), v);
            }
            num(&mut l, "total", months.iter().sum::<f64>());
            l
        };
        for ((border, label), months) in CHOICE.into_iter().zip(&by) {
            out.push(row(format!("border {border} {label}"), *months));
        }
        let mut read_on = [0.0; 3];
        let mut picks = Vec::new();
        for (month, v) in read_on.iter_mut().enumerate() {
            if let Some(best) = choose(&by, month) {
                *v = by
                    .get(best)
                    .and_then(|r| r.get(month))
                    .copied()
                    .unwrap_or(0.0);
                picks.push(CHOICE.get(best).map_or("-", |c| c.1));
            }
        }
        out.push(row(
            format!("best on two, read on the third ({})", picks.join(" / ")),
            read_on,
        ));
        let mut all = [0.0; 3];
        for (i, v) in all.iter_mut().enumerate() {
            *v = mean(
                &by.iter()
                    .filter_map(|r| r.get(i))
                    .copied()
                    .collect::<Vec<_>>(),
            );
        }
        out.push(row("mean of the eight".into(), all));
    }
    out
}

/// The blows of MAIN that were first sent under 5 % (the plain order of the same blow) and filled at 5 % and more.
fn first_sent(read: &Read, prices: &[Price]) -> Vec<Line> {
    let Some(plain) = read.cells.iter().find(|c| c.label == PLAIN) else {
        return Vec::new();
    };
    let small: BTreeSet<(&str, &str, i8, i64)> = read
        .orders
        .iter()
        .filter(|o| o.key.0 == plain.id && o.max1s < 5.0)
        .map(|o| (o.key.1.as_str(), o.key.3.as_str(), o.key.4, o.t_blow))
        .collect();
    let lots: Vec<&Lot> = lots_at(read, MAIN, 5.0, f64::INFINITY)
        .into_iter()
        .filter(|l| {
            small.contains(&(
                l.trade.phase.as_str(),
                l.trade.coin.as_str(),
                l.trade.sd,
                l.order.t_blow,
            ))
        })
        .collect();
    let all = lots_at(read, MAIN, 4.0, f64::INFINITY);
    let keys: BTreeSet<(&str, &str, i8, i64, i64)> = lots
        .iter()
        .map(|l| {
            (
                l.trade.phase.as_str(),
                l.trade.coin.as_str(),
                l.trade.sd,
                l.trade.t_in,
                l.order.t_blow,
            )
        })
        .collect();
    prices
        .iter()
        .map(|&price| {
            // the deposit of MAIN, then the blows asked for among what it took
            let trades = priced(&all, price, read.gaps, read.any);
            let of: Vec<&Trade> = taken(&trades, 0)
                .into_iter()
                .filter(|t| {
                    keys.iter()
                        .any(|k| k.0 == t.phase && k.1 == t.coin && k.2 == t.sd && k.3 == t.t_in)
                })
                .collect();
            let mut l = Line::new();
            put(&mut l, "price", price.word());
            num(&mut l, "trades", read.ctx.per_grid(of.len()));
            num(
                &mut l,
                "usd",
                of.iter().map(|x| usd_of(x)).sum::<f64>() / read.ctx.grids,
            );
            l
        })
        .collect()
}

/// A replayed fill: `set rule phase coin sd tf to usd real model m1`.
struct Replayed {
    set: String,
    rule: String,
    m1: f64,
    trade: Trade,
}

fn read_replay(path: &Path) -> Result<Vec<Replayed>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "set", "rule", "phase", "coin", "sd", "tf", "to", "usd", "real", "model", "m1",
        ],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [set, rule, phase, coin, sd, tf, to, usd, real, _, m1] = tsv::fields(&line, &at)?;
        let size: f64 = tsv::parse(usd)?;
        out.push(Replayed {
            set: set.into(),
            rule: rule.into(),
            m1: tsv::parse(m1)?,
            trade: Trade {
                phase: phase.into(),
                coin: coin.into(),
                sd: tsv::parse(sd)?,
                t_in: tsv::parse(tf)?,
                t_out: tsv::parse(to)?,
                how: HOW_MACD,
                size,
                net: tsv::parse::<f64>(real)? / size,
                ..Trade::default()
            },
        });
    }
    Ok(out)
}

/// The replayed rules of the cancel, each as MAIN: the border against the replay's source of 5 %, the cancel against its plain order.
fn replay_lines(ctx: &Ctx, path: &Path) -> Result<Vec<Line>> {
    let all = read_replay(path)?;
    let of = |set: &str, rule: &str, from: f64| -> Vec<Trade> {
        let mut v: Vec<Trade> = all
            .iter()
            .filter(|r| r.set == set && r.rule == rule && r.m1 >= from)
            .map(|r| r.trade.clone())
            .collect();
        grant(&mut v);
        v
    };
    let (five, plain) = (of("M", "c4", 0.0), of("L", "p", 4.0));
    Ok([
        ("c4", "replay: cancel as in the engine"),
        ("c4x1", "replay: ties against us"),
        ("c6", "replay: cancel 2 ms later"),
        ("c8", "replay: cancel 4 ms later"),
        ("c10", "replay: cancel 6 ms later"),
    ]
    .into_iter()
    .map(|(rule, what)| word_line(ctx, what, &of("L", rule, 4.0), &five, &plain).1)
    .collect())
}

fn cell_lines(read: &Read, prices: &[Price], steps: &Steps) -> (Vec<Line>, Vec<Line>, Vec<Line>) {
    let (mut table_lines, mut month_lines, mut coarse_lines) = (Vec::new(), Vec::new(), Vec::new());
    let rows = BESIDE
        .into_iter()
        .flat_map(|label| AT_4.into_iter().map(move |c| (label, c)))
        .chain(
            SOURCE5
                .into_iter()
                .map(|label| (label, ("source 5", f64::NEG_INFINITY, f64::INFINITY))),
        );
    for (label, (name, from, below)) in rows {
        let lots = lots_at(read, label, from, below);
        if lots.is_empty() {
            continue;
        }
        for &price in prices {
            let trades = priced(&lots, price, read.gaps, read.any);
            let head = |side: &str| {
                let mut l = Line::new();
                put(&mut l, "label", label);
                put(&mut l, "price", price.word());
                put(&mut l, "blow", name);
                put(&mut l, "side", side);
                l
            };
            for (side, sd) in [("all", 0i8), ("long", 1), ("short", -1)] {
                let mut line = head(side);
                line.extend(row(read.ctx, &trades, None, None, sd));
                line.extend(more(read.ctx, &trades, sd));
                table_lines.push(line);
            }
            let mut line = head("all");
            line.extend(reinvested(read.ctx, &trades));
            month_lines.push(line);
            let mut line = head("all");
            line.extend(steps.columns(read.ctx, &trades));
            coarse_lines.push(line);
        }
    }
    (table_lines, month_lines, coarse_lines)
}

/// The tables `both*.tsv`.
pub(super) fn write(read: &Read, steps: &Steps, replay: Option<&Path>, out: &Path) -> Result<()> {
    ensure!(read.booked, "--joint reads the real price: give --walk");
    let prices = [Price::Model, Price::Real, Price::Own, Price::After];
    let at = |label: &str, from: f64, price: Price| {
        priced(
            &lots_at(read, label, from, f64::INFINITY),
            price,
            read.gaps,
            read.any,
        )
    };
    let mut word_lines = Vec::new();
    let mut worst: Option<(u8, String)> = None;
    for &price in &prices {
        let (rank, line) = word_line(
            read.ctx,
            price.word(),
            &at(MAIN, 4.0, price),
            &at(FIVE, f64::NEG_INFINITY, price),
            &at(PLAIN, 4.0, price),
        );
        // the model price decides no word
        if price != Price::Model && worst.as_ref().is_none_or(|w| rank < w.0) {
            worst = Some((rank, price.word().into()));
        }
        word_lines.push(line);
    }
    if let Some(path) = replay {
        word_lines.extend(replay_lines(read.ctx, path)?);
    }
    if let Some((_, price)) = &worst {
        println!("the word is the one of the price {price}");
    }
    let (table_lines, month_lines, coarse_lines) = cell_lines(read, &prices, steps);
    std::fs::create_dir_all(out).with_context(|| format!("create {}", out.display()))?;
    for (name, lines) in [
        ("both.tsv", &table_lines),
        ("both-word.tsv", &word_lines),
        ("both-choice.tsv", &choice_lines(read, &prices)),
        ("both-first-sent.tsv", &first_sent(read, &prices)),
        ("both-reinvest.tsv", &month_lines),
        ("both-coarse.tsv", &coarse_lines),
    ] {
        let p = out.join(name);
        std::fs::write(&p, table(lines)).with_context(|| format!("write {}", p.display()))?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "joint_tests.rs"]
mod tests;
