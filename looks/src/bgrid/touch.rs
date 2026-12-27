//! The touch test (`bounce-grid.md`): live's orders the strict rule left unfilled although the price stood exactly at them after their
//! arrival; the takers' $ at that price, the $ resting there ahead of us in the stored book, and live's row under three rules.
//! A touch fill takes its exit from the near limit's lot on the same blow (no engine runs): the entry moves to live's price.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::store::{self, LevelAsk, Stored};
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{anyhow, Context, Result};

use super::load::{self, day_of, fine, ticks, Book, Cell, Part, DAY_MS};
use super::near::{month, orders, Order};
use super::rows::{band, coin_days, deal, lot_of, stats, Dealt};
use super::Args;
use crate::riskset::lots::Lot;

const HOUR_MS: i64 = 3_600_000;
#[cfg(test)]
mod tests;

/// Our size where no near lot gives it (the counts before the lots are there), $.
const SIZE: f64 = 300.0;

/// An unfilled order whose price a print after its arrival reached.
struct Touch {
    o: Order,
    step: f64,
    fine: bool,
    /// the other side's takers at exactly the price: (ms, $)
    prints: Vec<(i64, f64)>,
    /// the same before our arrival, its own ms included, up to `BACK` ms back
    prior: Vec<(i64, f64)>,
    /// the first print at the price after the arrival
    first: i64,
    /// the first print a step beyond the price after the arrival (on a touched order: the strict rule missed it)
    pass: Option<i64>,
    /// ($ resting at the price on our side, $ there on the other side, the picture's age ms)
    queue: Option<(f64, f64, i64)>,
}

impl Touch {
    fn traded(&self) -> f64 {
        self.prints.iter().map(|p| p.1).sum()
    }

    /// The $ ahead of us at the arrival: the picture's, less what traded there since it.
    fn ahead(&self) -> Option<f64> {
        let (usd, _, age) = self.queue?;
        let since = self.o.t_order - age;
        let gone: f64 = self.prior.iter().filter(|p| p.0 > since).map(|p| p.1).sum();
        Some((usd - gone).max(0.0))
    }

    /// The print at which the takers have eaten the queue and our size: the queue rule's fill. `planned` = the picture's $ as they are.
    fn eaten(&self, size: f64, planned: bool) -> Option<i64> {
        let ahead = if planned {
            self.queue?.0
        } else {
            self.ahead()?
        };
        let need = ahead + size;
        let mut sum = 0.0;
        self.prints.iter().find_map(|&(t, usd)| {
            sum += usd;
            (sum > need).then_some(t)
        })
    }

    fn key(&self) -> (u32, &str, i8, i64) {
        (self.o.grid, self.o.coin.as_str(), self.o.sd, self.o.t_blow)
    }
}

/// What the prints after the arrival did at the order's price.
pub(super) struct Reached {
    /// the first print at the price
    pub first: Option<i64>,
    /// the first print a step beyond the price
    pub pass: Option<i64>,
    /// the other side's takers at exactly the price, before the first print beyond it: (ms, $)
    pub takers: Vec<(i64, f64)>,
}

pub(super) fn at_price(prints: &[(i64, f64, f64, bool)], sd: i8, price: f64, step: f64) -> Reached {
    let mut out = Reached {
        first: None,
        pass: None,
        takers: Vec::new(),
    };
    for &(t, p, usd, buyer_maker) in prints {
        let past = f64::from(sd) * (price - p);
        if past > 0.5 * step {
            out.pass.get_or_insert(t);
        } else if past >= -0.5 * step {
            out.first.get_or_insert(t);
            // our long's bid is hit by sellers (the buyer was the maker), our short's ask is lifted by buyers
            if out.pass.is_none() && buyer_maker == (sd > 0) {
                out.takers.push((t, usd));
            }
        }
    }
    out
}

/// How far before the arrival the takers at the price are kept, ms.
const BACK: i64 = 5_000;

/// The orders the touch test reads.
struct Read {
    orders: usize,
    /// unfilled, the price stood at them after the arrival
    touched: Vec<Touch>,
    /// filled, the price passed beyond them (grid 0, fine step): the queue rule's own check
    sure: Vec<Touch>,
}

fn read(a: &Args, cell: u32, steps: &HashMap<(String, i64), f64>) -> Result<Read> {
    let all = orders(a, &[cell])?;
    let mut out = Read {
        orders: all.len(),
        touched: Vec::new(),
        sure: Vec::new(),
    };
    let mut by: BTreeMap<String, Vec<Order>> = BTreeMap::new();
    for o in all {
        if o.gone != "not sent" && (o.gone != "filled" || o.grid == 0) {
            by.entry(o.coin.clone()).or_default().push(o);
        }
    }
    let last = day_of(a.to) + 1;
    // orders whose coin has no price step for the day or the one before: a millionth of the price stands for it
    let mut stepless = 0usize;
    for (coin, mut list) in by {
        list.sort_by_key(|o| o.t_order);
        let mut tape = CoinTape::with_last_day(&a.tape, &coin, last);
        for o in list {
            let day = o.t_blow.div_euclid(DAY_MS);
            let step = steps
                .get(&(coin.clone(), day))
                .or_else(|| steps.get(&(coin.clone(), day - 1)))
                .copied()
                .unwrap_or_else(|| {
                    stepless += 1;
                    o.price * 1e-6
                });
            let fine = fine(steps, &coin, o.t_blow, o.price);
            let filled = o.gone == "filled";
            if filled && !fine {
                continue;
            }
            // a print of the arrival's own ms is before the arrival
            let (s, usd, bm) =
                tape.slice_usd_bm(o.t_order - BACK, o.t_gone + 1, o.t_order - BACK - 1_000);
            let mut prints: Vec<(i64, f64, f64, bool)> =
                s.t.iter()
                    .zip(&s.pe8)
                    .zip(usd.iter().zip(&bm))
                    .map(|((&t, &pe8), (&usd, &bm))| (t, f64_from_i64(pe8) / 1e8, usd, bm))
                    .collect();
            let after = prints.partition_point(|p| p.0 <= o.t_order);
            let before: Vec<_> = prints.drain(..after).collect();
            let prior = at_price(&before, o.sd, o.price, step).takers;
            let r = at_price(&prints, o.sd, o.price, step);
            let first = r.first.unwrap_or(o.t_gone);
            let touch = Touch {
                step,
                fine,
                prints: r.takers,
                prior,
                first,
                pass: r.pass,
                queue: None,
                o,
            };
            if filled && r.pass.is_some() {
                out.sure.push(touch);
            } else if !filled && r.first.is_some() {
                out.touched.push(touch);
            }
        }
    }
    println!("touch test, cell {cell}: orders without a price step {stepless}");
    Ok(out)
}

/// Time from the arrival: up to 50 ms, up to 1 s, later.
const AGES: [&str; 3] = ["to 50 ms", "to 1 s", "later"];

fn age(ms: i64) -> usize {
    match ms {
        i64::MIN..=50 => 0,
        51..=1000 => 1,
        _ => 2,
    }
}

/// On the sure fills: the share of the $ ahead at the arrival that traded before the price passed (at most 1: the rest left without a
/// trade), by the age of the order at the pass. An upper bound on the share that had to trade before us.
fn survived(sure: &[Touch]) -> [Vec<f64>; 3] {
    let mut out: [Vec<f64>; 3] = Default::default();
    for t in sure {
        if let (Some(q), Some(pass)) = (t.ahead().filter(|&q| q > 0.0), t.pass) {
            if let Some(v) = out.get_mut(age(pass - t.o.t_order)) {
                v.push((t.traded() / q).min(1.0));
            }
        }
    }
    out
}

/// The share of the sure fills' queues that, scaled to this order's queue, its takers would have eaten: `None` = no book picture.
fn chance(t: &Touch, shares: &[Vec<f64>; 3], size: f64) -> Option<f64> {
    let q = t.ahead()?;
    let traded = t.traded();
    if q <= 0.0 {
        return Some(if traded > size { 1.0 } else { 0.0 });
    }
    let v = shares.get(age(t.first - t.o.t_order))?;
    let n = v.iter().filter(|&&r| traded > r * q + size).count();
    Some(count(n) / count(v.len().max(1)))
}

/// The queue rule on fills that are sure (the price passed beyond the order): how much of the $ standing ahead at the arrival had
/// traded at the price before it passed; the rest left without a trade.
fn sure_table(sure: &[Touch]) -> String {
    let mut out = String::from(
        "side\torders\tjudged\tempty_level\tqueue_rule_fills\tmedian_traded\tmedian_queue\tmedian_traded_of_queue\n",
    );
    for (sd, side) in SIDES {
        let t: Vec<&Touch> = sure.iter().filter(|t| sd == 0 || t.o.sd == sd).collect();
        let judged: Vec<&&Touch> = t.iter().filter(|t| t.queue.is_some()).collect();
        let of_queue = judged
            .iter()
            .filter_map(|t| t.ahead().filter(|&q| q > 0.0).map(|q| t.traded() / q))
            .collect();
        let _ = writeln!(
            out,
            "{side}\t{}\t{}\t{}\t{}\t{:.0}\t{:.0}\t{:.3}",
            t.len(),
            judged.len(),
            judged
                .iter()
                .filter(|t| t.queue.is_some_and(|q| q.0 <= 0.0))
                .count(),
            judged
                .iter()
                .filter(|t| t.eaten(SIZE, false).is_some())
                .count(),
            median(judged.iter().map(|t| t.traded()).collect()),
            median(judged.iter().filter_map(|t| t.ahead()).collect()),
            median(of_queue),
        );
    }
    out
}

/// The book just before our arrival: the $ at our price on our side and on the other one, and the picture's age.
fn queue(books: &Path, t: &Touch) -> Result<Option<(f64, f64, i64)>> {
    let at = t.o.t_order;
    let path = store::path(books, &t.o.coin, at.div_euclid(HOUR_MS))?;
    if !path.exists() {
        return Ok(None);
    }
    let file = Stored::open(&path)?;
    if !store::covered(&file.cover, at) {
        return Ok(None);
    }
    let ask = |bid: bool| LevelAsk {
        t: at,
        price: t.o.price,
        bid,
    };
    let ours = file.level_usd(&[ask(t.o.sd > 0)])?;
    let theirs = file.level_usd(&[ask(t.o.sd < 0)])?;
    let age = file
        .answer(&[at])?
        .first()
        .and_then(|x| x.book.as_ref().map(|b| b.age));
    Ok(match (ours.first(), theirs.first(), age) {
        (Some(&Some(a)), Some(&Some(b)), Some(age)) => Some((a, b, age)),
        _ => None,
    })
}

fn list(touches: &[Touch]) -> String {
    let mut out = String::from(
        "grid\tcoin\tsd\tmonth\tfine\tt_blow_ms\tt_order_ms\tt_gone_ms\tprice\tstep\trefused\tpassed\tfirst_ms\ttraded_usd\tqueue_usd\tother_usd\tage_ms\n",
    );
    for t in touches {
        let _ = write!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.1}",
            t.o.grid,
            t.o.coin,
            t.o.sd,
            month(t.o.t_blow),
            u8::from(t.fine),
            t.o.t_blow,
            t.o.t_order,
            t.o.t_gone,
            t.o.price,
            t.step,
            t.o.rejected,
            u8::from(t.pass.is_some()),
            t.first - t.o.t_order,
            t.traded()
        );
        let _ = match t.queue {
            Some((a, b, age)) => writeln!(out, "\t{a:.1}\t{b:.1}\t{age}"),
            None => writeln!(out, "\t\t\t"),
        };
    }
    out
}

pub(super) fn count(x: usize) -> f64 {
    f64::from(u32::try_from(x).unwrap_or(u32::MAX))
}

pub(super) fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

pub(super) const SIDES: [(i8, &str); 3] = [(0, "both"), (1, "long"), (-1, "short")];

/// Counts a grid (the four grids / 4), by set and side.
fn counts(
    orders: usize,
    touches: &[Touch],
    shares: &[Vec<f64>; 3],
    size: &dyn Fn(&Touch) -> f64,
) -> String {
    let mut out = format!(
        "# orders {orders}\nset\tside\ttouched\tpassed\tjudged\tempty_level\tother_side\teaten\teaten_as_planned\tmodel_eaten\tmedian_traded\tmedian_queue\tmedian_age_ms\n"
    );
    for (set, only_fine) in [("fine", true), ("every", false)] {
        for (sd, side) in SIDES {
            let t: Vec<&Touch> = touches
                .iter()
                .filter(|t| (!only_fine || t.fine) && (sd == 0 || t.o.sd == sd))
                .collect();
            let judged: Vec<&&Touch> = t.iter().filter(|t| t.queue.is_some()).collect();
            let _ = writeln!(
                out,
                "{set}\t{side}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.0}\t{:.0}\t{:.0}",
                count(t.len()) / 4.0,
                count(t.iter().filter(|t| t.pass.is_some()).count()) / 4.0,
                count(judged.len()) / 4.0,
                count(
                    judged
                        .iter()
                        .filter(|t| t.queue.is_some_and(|q| q.0 <= 0.0))
                        .count()
                ) / 4.0,
                count(
                    judged
                        .iter()
                        .filter(|t| t.queue.is_some_and(|q| q.1 > 0.0))
                        .count()
                ) / 4.0,
                count(judged.iter().filter(|t| t.eaten(size(t), false).is_some()).count()) / 4.0,
                count(judged.iter().filter(|t| t.eaten(size(t), true).is_some()).count()) / 4.0,
                judged.iter().filter_map(|t| chance(t, shares, size(t))).sum::<f64>() / 4.0,
                median(t.iter().map(|t| t.traded()).collect()),
                median(judged.iter().filter_map(|t| t.ahead()).collect()),
                median(
                    judged
                        .iter()
                        .filter_map(|t| t.queue.map(|q| count(usize::try_from(q.2).unwrap_or(0))))
                        .collect()
                ),
            );
        }
    }
    out
}

pub(super) type Lots<'a> = HashMap<(u32, &'a str, i8, i64), &'a Part>;

pub(super) fn by_blow(parts: &[Part]) -> Lots<'_> {
    parts
        .iter()
        .map(|p| ((p.grid, p.coin.as_str(), p.sd, p.t_blow), p))
        .collect()
}

/// Live's price on the near lot's exit: the result differs by the price only.
pub(super) fn moved(net: f64, sd: i8, from: f64, to: f64) -> f64 {
    net - f64::from(sd) * (to / from - 1.0)
}

/// A touch fill: the near lot's exit, stop and size, live's price, the fill's own ms. `None` = not judged.
fn fill(t: &Touch, near: &Lots<'_>, at: i64) -> Option<Part> {
    let n = near.get(&t.key())?;
    (n.t_out > at).then(|| Part {
        t_order: t.o.t_order,
        t_in: at,
        p_in: t.o.price,
        net: moved(n.net, n.sd, n.p_in, t.o.price),
        ..(*n).clone()
    })
}

/// How well the shortcut holds: the blows both limits fill.
fn check(live: &[Part], near: &Lots<'_>) -> String {
    let (mut n, mut same, mut real, mut by_near, mut off) = (0, 0, 0.0, 0.0, 0.0);
    for p in live {
        let Some(q) = near.get(&(p.grid, p.coin.as_str(), p.sd, p.t_blow)) else {
            continue;
        };
        let usd = p.size * moved(q.net, q.sd, q.p_in, p.p_in);
        n += 1;
        same += usize::from((p.t_out - q.t_out).abs() <= 1);
        real += p.size * p.net / 4.0;
        by_near += usd / 4.0;
        off += (p.size * p.net - usd).abs();
    }
    format!(
        "shared blows {n} (four grids): the two lots end within 1 ms {:.1} %, live's own $ {real:.1} against {by_near:.1} by the near lot's exit, mean |difference| a lot {:.3} $\n",
        100.0 * count(same) / count(n.max(1)),
        off / count(n.max(1))
    )
}

fn pick(parts: &[Part], sd: i8, only_fine: bool) -> Vec<(Lot, bool)> {
    parts
        .iter()
        .filter(|p| (sd == 0 || p.sd == sd) && (!only_fine || p.fine))
        .map(|p| (lot_of(p, 1.0), false))
        .collect()
}

/// Live under the three rules and the near limit: $, the largest fall, won %, and the near limit less each live row by coin-days.
fn three(
    a: &Args,
    b: &Book,
    near_id: u32,
    touches: &[Touch],
    shares: &[Vec<f64>; 3],
) -> Result<String> {
    let live = b.lots.get(&a.order_cell).context("live's lots")?;
    let near_parts = b.lots.get(&near_id).context("the near limit's lots")?;
    let near = by_blow(near_parts);
    let mut queued = live.clone();
    let mut planned = live.clone();
    let mut every = live.clone();
    let mut model = live.clone();
    let (mut judged_no, mut no_lot, mut late) = (0, 0, 0);
    for t in touches {
        let Some(n) = near.get(&t.key()) else {
            no_lot += 1;
            continue;
        };
        match fill(t, &near, t.first) {
            Some(p) => {
                if let Some(w) = chance(t, shares, n.size).filter(|&w| w > 0.0) {
                    model.push(Part {
                        size: p.size * w,
                        ..p.clone()
                    });
                }
                every.push(p);
            }
            None => late += 1,
        }
        if t.queue.is_none() {
            judged_no += 1;
        } else {
            if let Some(p) = t.eaten(n.size, false).and_then(|at| fill(t, &near, at)) {
                queued.push(p);
            }
            if let Some(p) = t.eaten(n.size, true).and_then(|at| fill(t, &near, at)) {
                planned.push(p);
            }
        }
    }
    let mut out = format!(
        "# touches {} (four grids): no near lot {no_lot}, the near lot ends before the touch {late}, no book picture {judged_no}\n# {}set\tside\trow\tusd\tfall\twon\ttrades\tnear_less_row\tlo\thi\n",
        touches.len(),
        check(live, &near)
    );
    for (set, only_fine) in [("fine", true), ("every", false)] {
        for (sd, side) in SIDES {
            let n: Dealt = deal(&pick(near_parts, sd, only_fine));
            for (name, parts) in [
                ("live strict", live),
                ("live queue as planned", &planned),
                ("live queue", &queued),
                ("live model", &model),
                ("live every touch", &every),
                ("near strict", near_parts),
            ] {
                let d = deal(&pick(parts, sd, only_fine));
                let s = stats(b, &d);
                let diffs = coin_days(&n, &d);
                let (lo, hi) = band(&diffs, a.draws);
                let _ = writeln!(
                    out,
                    "{set}\t{side}\t{name}\t{:.3}\t{:.3}\t{:.2}\t{:.2}\t{:.3}\t{lo:.3}\t{hi:.3}",
                    s.usd,
                    s.fall,
                    s.won,
                    s.trades,
                    diffs.iter().sum::<f64>()
                );
            }
        }
    }
    let old: std::collections::HashSet<_> = live
        .iter()
        .map(|p| (p.grid, p.coin.as_str(), p.sd, p.t_blow))
        .collect();
    let new: Vec<f64> = near_parts
        .iter()
        .filter(|p| p.fine && !old.contains(&(p.grid, p.coin.as_str(), p.sd, p.t_blow)))
        .map(|p| p.size * p.net)
        .collect();
    let _ = writeln!(
        out,
        "# near lots on blows live does not fill, fine step: {:.2} a grid, mean {:.3} $",
        count(new.len()) / 4.0,
        new.iter().sum::<f64>() / count(new.len().max(1))
    );
    Ok(out)
}

/// The lots the queue rule's touch fills add to live's, as this stage deals them.
pub(super) fn queued(
    a: &Args,
    books: &Path,
    steps: &HashMap<(String, i64), f64>,
    near: &Lots<'_>,
) -> Result<Vec<Part>> {
    let mut r = read(a, a.order_cell, steps)?;
    for t in &mut r.touched {
        t.queue = queue(books, t)?;
    }
    Ok(r.touched
        .iter()
        .filter_map(|t| {
            let size = near.get(&t.key())?.size;
            t.eaten(size, false).and_then(|at| fill(t, near, at))
        })
        .collect())
}

pub fn run(a: &Args, cells: &[Cell]) -> Result<()> {
    let save = |name: &str, text: &str| {
        std::fs::write(a.out.join(name), text).with_context(|| format!("write {name}"))
    };
    let steps = ticks(&a.dir)?;
    let Read {
        orders: n,
        touched: mut touches,
        mut sure,
    } = read(a, a.order_cell, &steps)?;
    let mut moments = String::from("coin\tms\n");
    for t in touches.iter().chain(&sure) {
        let _ = writeln!(moments, "{}\t{}", t.o.coin, t.o.t_order);
    }
    save("moments.tsv", &moments)?;
    if let Some(books) = &a.books {
        for t in touches.iter_mut().chain(&mut sure) {
            t.queue = queue(books, t)?;
        }
        let text = sure_table(&sure);
        print!("{text}");
        save("through.tsv", &text)?;
    }
    save("touches.tsv", &list(&touches))?;
    let shares = survived(&sure);
    for (v, name) in shares.iter().zip(AGES) {
        println!(
            "survived {name}: sure fills {}, median share {:.3}",
            v.len(),
            median(v.clone())
        );
    }
    let Some(near_id) = a.near else {
        let text = counts(n, &touches, &shares, &|_| SIZE);
        print!("{text}");
        return save("counts.tsv", &text);
    };
    let book = load::read(a, cells)?;
    let near = by_blow(
        book.lots
            .get(&near_id)
            .ok_or_else(|| anyhow!("no cell {near_id}"))?,
    );
    let text = counts(n, &touches, &shares, &|t| {
        near.get(&t.key()).map_or(SIZE, |p| p.size)
    });
    print!("{text}");
    save("counts.tsv", &text)?;
    save("three.tsv", &three(a, &book, near_id, &touches, &shares)?)
}
