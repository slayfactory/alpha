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

use super::load::{self, day_of, fine, ticks, Book, Cell, Part, DAY_MS, LIVE};
use super::near::{month, orders, Order};
use super::rows::{band, coin_days, deal, lot_of, stats, Dealt};
use super::Args;
use crate::riskset::lots::Lot;

const HOUR_MS: i64 = 3_600_000;
/// Our size where no near lot gives it (the counts before the lots are there), $.
const SIZE: f64 = 300.0;

/// An unfilled order whose price a print after its arrival reached.
struct Touch {
    o: Order,
    step: f64,
    fine: bool,
    /// the other side's takers at exactly the price: (ms, $)
    prints: Vec<(i64, f64)>,
    /// the first print at the price after the arrival
    first: i64,
    /// a print a step beyond the price after the arrival (the strict rule should have filled it)
    passed: bool,
    /// ($ resting at the price on our side, $ there on the other side, the picture's age ms)
    queue: Option<(f64, f64, i64)>,
}

impl Touch {
    fn traded(&self) -> f64 {
        self.prints.iter().map(|p| p.1).sum()
    }

    /// The print at which the takers have eaten the queue and our size: the queue rule's fill.
    fn eaten(&self, size: f64) -> Option<i64> {
        let need = self.queue?.0 + size;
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

/// What the prints after the arrival did at the order's price: `None` = never there.
pub(super) fn at_price(
    prints: &[(i64, f64, f64, bool)],
    sd: i8,
    price: f64,
    step: f64,
) -> Option<(i64, bool, Vec<(i64, f64)>)> {
    let (mut first, mut passed, mut takers) = (None, false, Vec::new());
    for &(t, p, usd, buyer_maker) in prints {
        let past = f64::from(sd) * (price - p);
        if past > 0.5 * step {
            passed = true;
        } else if past >= -0.5 * step {
            first.get_or_insert(t);
            // our long's bid is hit by sellers (the buyer was the maker), our short's ask is lifted by buyers
            if buyer_maker == (sd > 0) {
                takers.push((t, usd));
            }
        }
    }
    first.map(|f| (f, passed, takers))
}

/// The unfilled orders of `cell` that were touched, a coin after a coin.
fn touched(
    a: &Args,
    cell: u32,
    steps: &HashMap<(String, i64), f64>,
) -> Result<(usize, Vec<Touch>)> {
    let all = orders(a, &[cell])?;
    let n = all.len();
    let mut by: BTreeMap<String, Vec<Order>> = BTreeMap::new();
    for o in all {
        if o.gone != "filled" && o.gone != "not sent" {
            by.entry(o.coin.clone()).or_default().push(o);
        }
    }
    let last = day_of(a.to) + 1;
    let mut out = Vec::new();
    for (coin, mut list) in by {
        list.sort_by_key(|o| o.t_order);
        let mut tape = CoinTape::with_last_day(&a.tape, &coin, last);
        for o in list {
            let day = o.t_blow.div_euclid(DAY_MS);
            let step = steps
                .get(&(coin.clone(), day))
                .or_else(|| steps.get(&(coin.clone(), day - 1)))
                .copied()
                .unwrap_or(o.price * 1e-6);
            // a print of the arrival's own ms is before the arrival
            let (s, usd, bm) = tape.slice_usd_bm(o.t_order + 1, o.t_gone + 1, o.t_order - 1_000);
            let prints: Vec<(i64, f64, f64, bool)> =
                s.t.iter()
                    .zip(&s.pe8)
                    .zip(usd.iter().zip(&bm))
                    .map(|((&t, &pe8), (&usd, &bm))| (t, f64_from_i64(pe8) / 1e8, usd, bm))
                    .collect();
            if let Some((first, passed, takers)) = at_price(&prints, o.sd, o.price, step) {
                out.push(Touch {
                    fine: fine(steps, &coin, o.t_blow, o.price),
                    step,
                    prints: takers,
                    first,
                    passed,
                    queue: None,
                    o,
                });
            }
        }
    }
    Ok((n, out))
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
            u8::from(t.passed),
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

fn count(x: usize) -> f64 {
    f64::from(u32::try_from(x).unwrap_or(u32::MAX))
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

const SIDES: [(i8, &str); 3] = [(0, "both"), (1, "long"), (-1, "short")];

/// Counts a grid (the four grids / 4), by set and side.
fn counts(orders: usize, touches: &[Touch], size: &dyn Fn(&Touch) -> f64) -> String {
    let mut out = format!(
        "# orders {orders}\nset\tside\ttouched\tpassed\tjudged\tempty_level\tother_side\teaten\tmedian_traded\tmedian_queue\tmedian_age_ms\n"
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
                "{set}\t{side}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.0}\t{:.0}\t{:.0}",
                count(t.len()) / 4.0,
                count(t.iter().filter(|t| t.passed).count()) / 4.0,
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
                count(judged.iter().filter(|t| t.eaten(size(t)).is_some()).count()) / 4.0,
                median(t.iter().map(|t| t.traded()).collect()),
                median(judged.iter().filter_map(|t| t.queue.map(|q| q.0)).collect()),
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

type Lots<'a> = HashMap<(u32, &'a str, i8, i64), &'a Part>;

fn by_blow(parts: &[Part]) -> Lots<'_> {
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
fn three(a: &Args, b: &Book, near_id: u32, touches: &[Touch]) -> Result<String> {
    let live = b.lots.get(&LIVE).context("live's lots")?;
    let near_parts = b.lots.get(&near_id).context("the near limit's lots")?;
    let near = by_blow(near_parts);
    let mut queued = live.clone();
    let mut every = live.clone();
    let (mut judged_no, mut no_lot, mut late) = (0, 0, 0);
    for t in touches {
        let Some(n) = near.get(&t.key()) else {
            no_lot += 1;
            continue;
        };
        match fill(t, &near, t.first) {
            Some(p) => every.push(p),
            None => late += 1,
        }
        if t.queue.is_none() {
            judged_no += 1;
        } else if let Some(p) = t.eaten(n.size).and_then(|at| fill(t, &near, at)) {
            queued.push(p);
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
                ("live queue", &queued),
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
    Ok(out)
}

pub fn run(a: &Args, cells: &[Cell]) -> Result<()> {
    let save = |name: &str, text: &str| {
        std::fs::write(a.out.join(name), text).with_context(|| format!("write {name}"))
    };
    let steps = ticks(&a.dir)?;
    let (n, mut touches) = touched(a, a.order_cell, &steps)?;
    let mut moments = String::from("coin\tms\n");
    for t in &touches {
        let _ = writeln!(moments, "{}\t{}", t.o.coin, t.o.t_order);
    }
    save("moments.tsv", &moments)?;
    if let Some(books) = &a.books {
        for t in &mut touches {
            t.queue = queue(books, t)?;
        }
    }
    save("touches.tsv", &list(&touches))?;
    let Some(near_id) = a.near else {
        let text = counts(n, &touches, &|_| SIZE);
        print!("{text}");
        return save("counts.tsv", &text);
    };
    let book = load::read(a, cells)?;
    let near = by_blow(
        book.lots
            .get(&near_id)
            .ok_or_else(|| anyhow!("no cell {near_id}"))?,
    );
    let text = counts(n, &touches, &|t| {
        near.get(&t.key()).map_or(SIZE, |p| p.size)
    });
    print!("{text}");
    save("counts.tsv", &text)?;
    save("three.tsv", &three(a, &book, near_id, &touches)?)
}
