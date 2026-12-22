//! `book elsewhere`, the critic's edits of the protocol: the orders and their tape reading (the rule's mark, the order passed in flight, the $
//! traded after the fill), the main account (the first order sent takes the deposit), the answers beside the band, the entry before any $,
//! and MAIN 2 by the book 150 ms after the engine's stop exit.

use super::*;

/// the flight of an order and the bounce it waits for in every cell of the run (`bf=50`, `bb=2`)
const FLIGHT_MS: i64 = 50;
const BOUNCE: f64 = 0.02;
/// the $ traded at our price and beyond are counted this long after the fill, ms
const AFTER_FILL_MS: i64 = 1_000;
/// the tape read before a day, ms
const DAY_LEAD_MS: i64 = 7_200_000;
/// the sale of MAIN 2: this long after the engine's stop exit, ms
pub(super) const LATER_MS: i64 = 150;

/// One sent order of the blow, as `blow-orders.tsv` has it.
#[derive(Clone)]
pub(super) struct Order {
    pub cell: u32,
    pub phase: String,
    pub job: String,
    pub coin: String,
    pub sd: i8,
    pub stamp: Stamp,
    pub t_gone: i64,
    pub filled: bool,
    pub price: f64,
    pub max1s: f64,
}

/// (coin, the cell's window, blow, bounce, order, side, gone)
pub(super) type ReadKey = (String, i64, i64, i64, i64, i8, i64);

/// What the tape says of an order.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct TapeRead {
    pub mark: Option<Mark>,
    /// an earlier bounce of the blow whose price was passed while the order was in flight
    pub passed: bool,
    /// $ traded at our price and beyond in the second after the fill
    pub traded: Option<f64>,
}

impl Order {
    pub(super) fn key(&self, win: i64) -> ReadKey {
        (
            self.coin.clone(),
            win,
            self.stamp.t_blow,
            self.stamp.t_bounce,
            self.stamp.t_order,
            self.sd,
            self.t_gone,
        )
    }
}

/// The sent orders (`t_order_ms` > 0) of the given cells.
pub(super) fn read_orders(runs: &[PathBuf], cells: &HashSet<u32>) -> Result<Vec<Order>> {
    let mut out = Vec::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "phase",
                "job",
                "coin",
                "sd",
                "t_blow_ms",
                "t_bounce_ms",
                "t_order_ms",
                "t_gone_ms",
                "gone",
                "price",
                "ref_price",
                "max1s_pct",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, sd, t_blow, t_bounce, t_order, t_gone, gone, price, ref_p, max1s] =
                tsv::fields(&line, &at)?;
            let cell: u32 = tsv::parse(cell)?;
            let t_order: i64 = tsv::parse(t_order)?;
            if t_order <= 0 || !cells.contains(&cell) {
                continue;
            }
            out.push(Order {
                cell,
                phase: phase.into(),
                job: job.into(),
                coin: coin.into(),
                sd: tsv::parse(sd)?,
                stamp: Stamp {
                    t_blow: tsv::parse(t_blow)?,
                    t_bounce: tsv::parse(t_bounce)?,
                    t_order,
                    ref_p: tsv::parse(ref_p)?,
                },
                t_gone: tsv::parse(t_gone)?,
                filled: gone == "filled",
                price: tsv::parse(price)?,
                max1s: max1s.parse().unwrap_or(f64::NAN),
            });
        }
    }
    Ok(out)
}

/// Whether a price of the blow was passed while an order for it was in flight: a print beyond the extreme within `FLIGHT_MS` of a bounce.
pub(super) fn passed(
    t: &[i64],
    p: &[f64],
    from: usize,
    blow: usize,
    t_order: i64,
    sd: f64,
) -> bool {
    let Some(&first) = p.get(from) else {
        return false;
    };
    let (mut ext, mut bounce) = (first, None::<i64>);
    for (k, (&tk, &pk)) in t.iter().zip(p).enumerate().skip(from) {
        if tk >= t_order {
            break;
        }
        if sd * (ext - pk) > ext.abs() * 1e-12 {
            if bounce.is_some_and(|b| tk < b + FLIGHT_MS) {
                return true;
            }
            (ext, bounce) = (pk, None);
        } else if k >= blow && bounce.is_none() && sd * (pk / ext - 1.0) >= BOUNCE {
            bounce = Some(tk);
        }
    }
    false
}

/// $ of the prints at `price` and beyond it (a buy: at or under) from `from_ms` for `AFTER_FILL_MS`.
pub(super) fn traded(t: &[i64], p: &[f64], usd: &[f64], from_ms: i64, price: f64, sd: f64) -> f64 {
    let from = t.partition_point(|&x| x < from_ms);
    t.iter()
        .zip(p)
        .zip(usd)
        .skip(from)
        .take_while(|((&tk, _), _)| tk <= from_ms + AFTER_FILL_MS)
        .filter(|((_, &pk), _)| sd * (price - pk) >= -price.abs() * 1e-12)
        .map(|(_, &v)| v)
        .sum()
}

/// The orders of one coin asked for, with the cell's window.
type Asked<'a> = BTreeMap<ReadKey, (&'a Order, i64)>;

/// Every order read on its coin's tape, a coin-day loaded once. `asks` = (the order, the cell's window).
pub(super) fn tape_reads(
    asks: &[(&Order, i64)],
    ticks: &Path,
    last_day: i64,
    threads: usize,
) -> HashMap<ReadKey, TapeRead> {
    let mut by_coin: BTreeMap<&str, Asked<'_>> = BTreeMap::new();
    for &(o, win) in asks {
        by_coin
            .entry(o.coin.as_str())
            .or_default()
            .insert(o.key(win), (o, win));
    }
    let coins: Vec<(&str, Asked<'_>)> = by_coin.into_iter().collect();
    let done = par_map(&coins, threads, |(coin, of)| {
        let mut list: Vec<(&ReadKey, &(&Order, i64))> = of.iter().collect();
        list.sort_by_key(|x| x.1 .0.stamp.t_blow);
        let mut tape = CoinTape::with_last_day(ticks, coin, last_day);
        let mut day: Option<i64> = None;
        let (mut t, mut p, mut usd, mut ok) = (Vec::new(), Vec::new(), Vec::new(), false);
        let mut out = Vec::with_capacity(list.len());
        for (key, &(o, win)) in list {
            let s = &o.stamp;
            let d = s.t_blow.div_euclid(DAY_MS);
            if day != Some(d) {
                day = Some(d);
                let a = d * DAY_MS - DAY_LEAD_MS;
                let (slice, v) = tape.slice_usd(a, (d + 1) * DAY_MS + DAY_LEAD_MS / 12, d * DAY_MS);
                ok = slice.ok;
                t = slice.t;
                p = slice
                    .pe8
                    .iter()
                    .map(|&x| crate::wickwalk::num::f64_from_i64(x) / 1e8)
                    .collect();
                usd = v;
            }
            let mut r = TapeRead::default();
            if ok {
                let sd = f64::from(o.sd);
                r.mark = mark(&t, &p, win, s, sd);
                let i = t.partition_point(|&x| x < s.t_blow);
                if let Some(jr) = ref_print(&t, i, win, &mut 0) {
                    r.passed = passed(&t, &p, jr, i, s.t_order, sd);
                }
                if o.filled {
                    r.traded = Some(traded(&t, &p, &usd, o.t_gone, o.price, sd));
                }
            }
            out.push((key.clone(), r));
        }
        out
    });
    done.into_iter().flatten().collect()
}

/// The fill of a taken order: (phase, job, coin, the fill's time).
pub(super) type Taken = HashSet<(String, String, String, i64)>;

/// How many orders stood together, and what the account took.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Standing {
    pub sent: usize,
    pub taken: usize,
    pub most: usize,
    /// sendings that found another order standing
    pub together: usize,
}

/// The main account of the protocol: one deposit a grid, the first order SENT holds it until it is cancelled or its lot is closed.
/// `closed` = (cell, phase, job, coin, fill time) -> the lot's exit time.
pub(super) fn by_order(
    orders: &[&Order],
    closed: &HashMap<(u32, String, String, String, i64), i64>,
) -> (Taken, Standing) {
    let mut sorted: Vec<&Order> = orders.to_vec();
    sorted.sort_by(|a, b| {
        (&a.phase, a.stamp.t_order, &a.coin, &a.job).cmp(&(
            &b.phase,
            b.stamp.t_order,
            &b.coin,
            &b.job,
        ))
    });
    let mut taken = Taken::new();
    let mut count = Standing::default();
    let (mut grid, mut free_at) = (None::<&str>, i64::MIN);
    let mut standing: Vec<i64> = Vec::new();
    for o in sorted {
        if grid != Some(o.phase.as_str()) {
            grid = Some(&o.phase);
            free_at = i64::MIN;
            standing.clear();
        }
        let at = o.stamp.t_order;
        standing.retain(|&gone| gone > at);
        standing.push(o.t_gone);
        count.sent += 1;
        count.most = count.most.max(standing.len());
        count.together += usize::from(standing.len() > 1);
        if at < free_at {
            continue;
        }
        count.taken += 1;
        free_at = o.t_gone;
        if o.filled {
            let key = (
                o.cell,
                o.phase.clone(),
                o.job.clone(),
                o.coin.clone(),
                o.t_gone,
            );
            free_at = closed.get(&key).copied().unwrap_or(o.t_gone);
            taken.insert((key.1, key.2, key.3, key.4));
        }
    }
    (taken, count)
}

/// One trade of a row of the answers.
#[derive(Clone, Copy, Debug)]
pub(super) struct One {
    pub t_in: i64,
    pub usd: f64,
    pub r: f64,
}

/// Mean $ a trade of every draw of 3-day blocks: the same seed draws the same blocks for every set.
fn means(ctx: &Ctx, trades: &[One]) -> Vec<f64> {
    let usd = ctx.by_block(trades.iter().map(|x| (x.t_in, x.usd)));
    let n = ctx.by_block(trades.iter().map(|x| (x.t_in, 1.0)));
    let usd = crate::wickentry::book::read::resample(&usd, ctx.draws, ctx.seed);
    let n = crate::wickentry::book::read::resample(&n, ctx.draws, ctx.seed);
    usd.into_iter().zip(n).map(|(u, n)| u / n).collect()
}

fn band_of_draws(mut draws: Vec<f64>) -> (f64, f64) {
    draws.retain(|v| v.is_finite());
    draws.sort_by(f64::total_cmp);
    (
        crate::wickentry::book::read::quantile(&draws, 25),
        crate::wickentry::book::read::quantile(&draws, 975),
    )
}

/// A row of the answers: the sum ($ a grid), $ and R a trade, the band of $ a trade.
pub(super) fn answer(ctx: &Ctx, name: &str, trades: &[One]) -> Line {
    let mut l = Line::new();
    put(&mut l, "row", name);
    num(&mut l, "trades", ctx.per_grid(trades.len()));
    let sum: f64 = trades.iter().map(|x| x.usd).sum();
    num(&mut l, "usd", sum / ctx.grids);
    num(&mut l, "usd_a_trade", sum / float(trades.len()));
    let (lo, hi) = band_of_draws(means(ctx, trades));
    num(&mut l, "lo", lo);
    num(&mut l, "hi", hi);
    num(
        &mut l,
        "r",
        trades.iter().map(|x| x.r).sum::<f64>() / float(trades.len()),
    );
    l
}

/// `a` less `b`, $ a trade, with its band.
pub(super) fn difference(ctx: &Ctx, name: &str, a: &[One], b: &[One]) -> Line {
    let mut l = Line::new();
    put(&mut l, "row", name);
    num(&mut l, "trades", ctx.per_grid(a.len()));
    num(&mut l, "usd", f64::NAN);
    let each = |v: &[One]| v.iter().map(|x| x.usd).sum::<f64>() / float(v.len());
    num(&mut l, "usd_a_trade", each(a) - each(b));
    let draws = means(ctx, a)
        .into_iter()
        .zip(means(ctx, b))
        .map(|(x, y)| x - y)
        .collect();
    let (lo, hi) = band_of_draws(draws);
    num(&mut l, "lo", lo);
    num(&mut l, "hi", hi);
    num(&mut l, "r", f64::NAN);
    l
}

/// A rule fill of the main cell before any $.
#[derive(Clone, Copy, Debug)]
pub(super) struct Entry {
    pub rest: Option<f64>,
    pub traded: Option<f64>,
    pub near: Option<f64>,
    pub lot: f64,
    /// price step over price
    pub step: Option<f64>,
}

impl Entry {
    /// Nobody can count on the fill: less traded after it than stood before us plus our lot.
    pub(super) fn thin(&self) -> Option<bool> {
        Some(self.traded? < self.rest? + self.lot)
    }
}

/// (a) - (e) of § 3.1 over one set of fills.
pub(super) fn entry_line(of: &[Entry]) -> Line {
    let median = |v: Vec<f64>| quantile(&sorted(v), 500);
    let mut l = Line::new();
    put(&mut l, "fills", of.len());
    let known: Vec<bool> = of.iter().filter_map(Entry::thin).collect();
    num(
        &mut l,
        "known_pct",
        100.0 * float(known.len()) / float(of.len()),
    );
    num(
        &mut l,
        "a_rest_usd_median",
        median(of.iter().filter_map(|e| e.rest).collect()),
    );
    num(
        &mut l,
        "b_traded_usd_median",
        median(of.iter().filter_map(|e| e.traded).collect()),
    );
    num(
        &mut l,
        "c_thin_pct",
        100.0 * float(known.iter().filter(|&&x| x).count()) / float(known.len()),
    );
    num(
        &mut l,
        "d_lot_over_near_median",
        median(of.iter().filter_map(|e| Some(e.lot / e.near?)).collect()),
    );
    num(
        &mut l,
        "e_step_over_price_pct_median",
        100.0 * median(of.iter().filter_map(|e| e.step).collect()),
    );
    l
}

/// `(symbol, UTC day) -> price step` of the `ticks.tsv` of every block; empty without the directory.
pub(super) fn read_steps(
    dir: Option<&Path>,
    blocks: &[String],
) -> Result<HashMap<(String, i64), f64>> {
    let mut out = HashMap::new();
    let Some(dir) = dir else {
        return Ok(out);
    };
    for block in blocks {
        let path = dir.join(block).join("ticks.tsv");
        let text =
            std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        for line in text.lines() {
            let mut f = line.split('\t');
            if let (Some(sym), Some(day), Some(step)) = (f.next(), f.next(), f.next()) {
                if let (Ok(day), Ok(step)) = (day.parse(), step.parse()) {
                    out.insert((sym.to_string(), day), step);
                }
            }
        }
    }
    Ok(out)
}

/// A stopped lot of MAIN 2: its $ at the engine's exit and `LATER_MS` after it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pair {
    pub t_in: i64,
    pub at: f64,
    pub after: f64,
    /// both moments read one book row: the difference is zero by construction
    pub same_row: bool,
}

/// One row of MAIN 2: `lots` stopped, `pairs` of them with both books.
pub(super) fn main2_line(ctx: &Ctx, lots: usize, pairs: &[Pair]) -> Line {
    let mut l = Line::new();
    num(&mut l, "lots", ctx.per_grid(lots));
    num(
        &mut l,
        "known_pct",
        100.0 * float(pairs.len()) / float(lots),
    );
    num(
        &mut l,
        "same_row",
        ctx.per_grid(pairs.iter().filter(|x| x.same_row).count()),
    );
    let stats = |l: &mut Line, name: &str, v: Vec<f64>| {
        let v = sorted(v);
        num(l, format!("mean_{name}"), mean(&v));
        let p95 = v.get(v.len() / 20).copied().unwrap_or(f64::NAN);
        num(l, format!("p95_loss_{name}"), p95);
        num(
            l,
            format!("worst_{name}"),
            v.first().copied().unwrap_or(f64::NAN),
        );
    };
    stats(&mut l, "at_exit", pairs.iter().map(|x| x.at).collect());
    stats(&mut l, "after", pairs.iter().map(|x| x.after).collect());
    let band = |l: &mut Line, name: &str, keep: &dyn Fn(&Pair) -> bool| {
        let of: Vec<&Pair> = pairs.iter().filter(|x| keep(x)).collect();
        let sum: f64 = of.iter().map(|x| x.after - x.at).sum();
        num(l, format!("diff_usd{name}"), sum / ctx.grids);
        let blocks = ctx.by_block(of.iter().map(|x| (x.t_in, x.after - x.at)));
        let (lo, hi, _) = ctx.band(&blocks);
        num(l, format!("lo{name}"), lo);
        num(l, format!("hi{name}"), hi);
    };
    band(&mut l, "", &|_| true);
    band(&mut l, "_without_same_row", &|x| !x.same_row);
    l
}

#[cfg(test)]
#[path = "outside_tests.rs"]
mod tests;
