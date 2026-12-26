//! H-587, `return-speed.md`: the return of the print as of 4 ms before the send, prints alone, over live's stored orders of every day.
//! `blind` counts the sides and reads no print after the send; `read` adds the fill, the stop and the money.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::tape::ROOT;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use alpha::wickwalk::tape::{extend_last_day_to_month, CoinTape};
use anyhow::{Context, Result};

use super::data::{self, Print};
use super::flight::{self, RULE_BOTH};
use super::live::{self, Order};
use super::stats::{self, Cell};
use alpha::wickentry::book::tsv;

/// 1 October 2026 .. 18 December 2026: the days of the stored orders. The store is never read past the last.
const FIRST: i64 = 20_727;
const LAST: i64 = 20_805;
/// The clocks, ms before the send; the first is the rule's, the rest its neighbours.
const OLDER: [i64; 5] = [4, 2, 6, 8, 16];
/// The second border named beforehand (the return 4 ms earlier is nothing at all), and the neighbours of the two.
const NOTHING: f64 = 0.01;
const BORDERS: [f64; 2] = [0.1, 0.366];

pub fn test_day(day: i64) -> bool {
    (FIRST..=LAST).contains(&day) && !(data::DISCOVERY.contains(&day) || day == data::CHECK_DAY)
}

fn five(day: i64) -> bool {
    data::DISCOVERY.contains(&day) || day == data::CHECK_DAY
}

struct Lot {
    order: Order,
    mark: [Option<f64>; 5],
    age: Option<i64>,
    /// the last print at the order's arrival (send + 4) was already beyond its price: a post-only order is refused
    refused: bool,
    dead100: bool,
    dead1s: bool,
    fill: Option<i64>,
    held: Held,
}

/// The order's own blow, of the run that sent it.
#[derive(Clone, Copy)]
pub struct Blow {
    pub t0: i64,
    pub ref_p: i64,
}

/// What a held send does (item 3b). `Sent` carries the ms and the price of the later send.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Held {
    /// the mark is not low: nothing is held
    No,
    Sent {
        ts: i64,
        price: i64,
    },
    Never,
}

/// A send with a low mark is held until, at some later ms, the price stands 2 % back from the running extreme (live's own rule) and the
/// mark there is 0.244 or more; a new extreme asks for a new 2 % first. Given up 60 s after the last new extreme.
pub fn held(prints: &[Print], d: i64, t0: i64, t_send: i64, ext0: i64) -> Held {
    let start = prints.partition_point(|x| x.t < t0 - 1_000);
    let (mut now, mut older) = (start, start);
    // the farthest print and the last print, as of the ms and as of 4 ms before it
    let (mut far, mut t_far, mut last) = (d * ext0, t_send, d * ext0);
    let (mut far4, mut last4) = (i64::MIN, 0);
    let mut ts = t_send;
    while ts <= t_far + data::WING {
        while let Some(x) = prints.get(now).filter(|x| x.t <= ts) {
            last = d * x.p;
            if last > far {
                (far, t_far) = (last, x.t);
            }
            now += 1;
        }
        while let Some(x) = prints.get(older).filter(|x| x.t <= ts - 4) {
            far4 = far4.max(d * x.p);
            last4 = d * x.p;
            older += 1;
        }
        let back = far - last;
        let bounced = f64_from_i64(back) >= 0.02 * f64_from_i64(far.abs());
        if ts > t_send
            && bounced
            && far4 > i64::MIN
            && f64_from_i64(far4 - last4) / f64_from_i64(back) >= RULE_BOTH
        {
            return Held::Sent { ts, price: d * far };
        }
        ts += 1;
    }
    Held::Never
}

/// The marks of one order at its send, and after it (`read`) the stop and what holding the send would do.
fn one(order: Order, blow: Option<Blow>, prints: &[Print], read: bool) -> Lot {
    let called = prints.iter().take_while(|x| x.t <= order.t_send).last();
    let mut mark = [None; 5];
    if let (Some(b), Some(p)) = (blow, called) {
        let (ret, way) = (
            order.d * (order.price - p.p),
            order.d * (order.price - b.ref_p),
        );
        if ret > 0 && way > 0 {
            for (slot, older) in mark.iter_mut().zip(OLDER) {
                *slot = flight::print_back(prints, order.d, b.t0, order.t_send, ret, older);
            }
        }
    }
    let age = flight::age(prints, order.d, order.price, order.t_send);
    let refused = prints
        .iter()
        .take_while(|x| x.t <= order.t_send + 4)
        .last()
        .is_some_and(|x| order.d * (x.p - order.price) > 0);
    let (mut dead100, mut dead1s, mut fill, mut hold) = (false, false, None, Held::No);
    if read {
        // the run's own fill ms: a print of the arrival's ms is before the order in the engine
        fill = order.filled.then_some(order.t_gone);
        if let Some(tf) = fill {
            (dead100, dead1s) = live::dead_after(&order, prints, tf);
        }
        if let (Some(b), Some(m)) = (blow, mark[0]) {
            if m < RULE_BOTH && !refused {
                hold = held(prints, order.d, b.t0, order.t_send, order.price);
            }
        }
    }
    Lot {
        order,
        mark,
        age,
        refused,
        dead100,
        dead1s,
        fill,
        held: hold,
    }
}

/// (grid, coin, the stick's direction, send) -> the blow the run sent that order for.
pub fn blows(runs: &Path) -> Result<Sends> {
    let mut out = HashMap::new();
    for grid in ["0", "250", "500", "750"] {
        let (head, lines) = tsv::open(&runs.join(format!("p{grid}/blow-orders.tsv")))?;
        let at = tsv::places(
            &head,
            [
                "coin",
                "sd",
                "t_blow_ms",
                "t_bounce_ms",
                "gone",
                "ref_price",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [coin, sd, t0, ts, gone, ref_p] = tsv::fields(&line, &at)?;
            if gone == "not sent" {
                continue;
            }
            out.insert(
                (
                    grid.to_string(),
                    coin.to_string(),
                    -sd.parse::<i64>()?,
                    ts.parse()?,
                ),
                Blow {
                    t0: t0.parse()?,
                    ref_p: data::e8(ref_p).context("ref_price")?,
                },
            );
        }
    }
    Ok(out)
}

/// One coin's orders of one day, taken by one thread.
type Job = ((String, i64), std::sync::Mutex<Vec<Order>>);

/// (grid, coin, the stick's direction, send)
pub type Sends = HashMap<(String, String, i64, i64), Blow>;

fn lots(
    runs: &Path,
    orders_tsv: &Path,
    ticks: Option<&Path>,
    threads: usize,
    days: fn(i64) -> bool,
    read: bool,
) -> Result<Vec<Lot>> {
    // the store's last day: 18 December, whatever the window of a send says
    extend_last_day_to_month((LAST + 1) * data::DAY_MS);
    let ticks = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let own = blows(runs)?;
    let mut jobs: BTreeMap<(String, i64), Vec<Order>> = BTreeMap::new();
    for o in live::orders(orders_tsv, days)? {
        jobs.entry((o.coin.clone(), data::day_of(o.t_send)))
            .or_default()
            .push(o);
    }
    let jobs: Vec<Job> = jobs
        .into_iter()
        .map(|(k, v)| (k, std::sync::Mutex::new(v)))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(((coin, _), orders)) = jobs.get(i) else {
                    break;
                };
                let orders = orders
                    .lock()
                    .map(|mut v| std::mem::take(&mut *v))
                    .unwrap_or_default();
                let mut tape = CoinTape::new(&ticks, coin);
                let mut got: Vec<Lot> = orders
                    .into_iter()
                    .map(|o| {
                        // blind: nothing past the order's arrival is read
                        let to = if read {
                            (o.t_send + 130_000).min((LAST + 1) * data::DAY_MS)
                        } else {
                            o.t_send + 5
                        };
                        let prints = data::tape(&mut tape, o.t_send - 62_000, to);
                        let blow = own
                            .get(&(o.grid.clone(), coin.clone(), o.d, o.t_send))
                            .copied();
                        one(o, blow, &prints, read)
                    })
                    .collect();
                if let Ok(mut done) = done.lock() {
                    done.append(&mut got);
                }
            });
        }
    });
    let mut out: Vec<Lot> = done.into_inner().ok().context("a thread died")?;
    out.sort_by(|a, b| {
        (a.order.t_send, &a.order.coin, &a.order.grid).cmp(&(
            b.order.t_send,
            &b.order.coin,
            &b.order.grid,
        ))
    });
    Ok(out)
}

fn coin_day(o: &Order) -> String {
    format!("{}|{}", o.coin, data::day_of(o.t_send))
}

/// The named strata: all, side (our side), price step, month.
fn strata(o: &Order) -> [String; 4] {
    [
        "all".to_string(),
        if o.d < 0 { "long" } else { "short" }.to_string(),
        if o.fine { "fine step" } else { "coarse step" }.to_string(),
        o.month.clone(),
    ]
}

const STRATA: [&str; 8] = [
    "all",
    "long",
    "short",
    "fine step",
    "coarse step",
    "2026-10",
    "2026-11",
    "2026-12",
];

fn part(l: &Lot, idx: usize, border: f64) -> &'static str {
    if l.refused {
        return "refused";
    }
    match l.mark.get(idx).copied().flatten() {
        Some(v) if v < border => "left out",
        Some(_) => "kept",
        None => "no mark",
    }
}

/// `Some(true)` = left out, `Some(false)` = kept; refused and unmarked orders take no side.
fn side(l: &Lot, idx: usize, border: f64) -> Option<bool> {
    match part(l, idx, border) {
        "left out" => Some(true),
        "kept" => Some(false),
        _ => None,
    }
}

/// How many different sends (the four grids repeat them).
fn distinct<'a>(lots: impl Iterator<Item = &'a Lot>) -> usize {
    let mut v: Vec<(&str, i64, i64)> = lots
        .map(|l| (l.order.coin.as_str(), l.order.d, l.order.t_send))
        .collect();
    v.sort_unstable();
    v.dedup();
    v.len()
}

#[derive(Default, Clone, Copy)]
struct Sum {
    orders: f64,
    filled: f64,
    dead100: f64,
    dead1s: f64,
    money: f64,
}

impl Sum {
    /// A grid = a quarter of the four.
    fn add(&mut self, l: &Lot) {
        self.orders += 0.25;
        if l.order.filled {
            self.filled += 0.25;
            self.money += 0.25 * l.order.usd * l.order.net;
        }
        self.dead100 += 0.25 * f64::from(u8::from(l.dead100));
        self.dead1s += 0.25 * f64::from(u8::from(l.dead1s));
    }
}

fn cells<'a>(
    lots: impl Iterator<Item = &'a Lot>,
    left: impl Fn(&Lot) -> Option<bool>,
) -> BTreeMap<String, Cell> {
    let mut cells: BTreeMap<String, Cell> = BTreeMap::new();
    for l in lots.filter(|l| l.order.filled) {
        let Some(out) = left(l) else { continue };
        if let Some(c) = cells
            .entry(coin_day(&l.order))
            .or_default()
            .get_mut(usize::from(!out))
        {
            c.0 += 1.0;
            c.1 += f64::from(u8::from(l.dead1s));
        }
    }
    cells
}

/// `left out` against `kept`, the share of filled stopped within 1 s, with the band by coin-days.
fn ratio<'a>(lots: impl Iterator<Item = &'a Lot>, left: impl Fn(&Lot) -> Option<bool>) -> String {
    let t = stats::thirds(&cells(lots, left), Some(0));
    format!(
        "{:.2} [{:.2} .. {:.2}]",
        t.ratio, t.ratio_band.0, t.ratio_band.1
    )
}

/// The two days (coin-days) with the most money in the filled lots.
fn best_two(lots: &[Lot]) -> Vec<String> {
    let mut m: BTreeMap<String, f64> = BTreeMap::new();
    for l in lots.iter().filter(|l| l.order.filled) {
        *m.entry(coin_day(&l.order)).or_default() += l.order.usd * l.order.net;
    }
    let mut v: Vec<(String, f64)> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.into_iter().take(2).map(|x| x.0).collect()
}

fn table(
    out: &mut String,
    lots: &[Lot],
    idx: usize,
    border: f64,
    strata_names: &[&str],
) -> Result<()> {
    out.push_str("| stratum | part | orders | filled | stopped <= 0.1 s | stopped <= 1 s | of 100 filled | money, $ (R) | % of the 500 $ deposit | different sends filled / stopped | left out / kept, stopped <= 1 s [95 %] |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    let best = best_two(lots);
    for name in strata_names {
        let of: Vec<&Lot> = lots
            .iter()
            .filter(|l| {
                if *name == "without the two best coin-days" {
                    !best.contains(&coin_day(&l.order))
                } else {
                    strata(&l.order).iter().any(|s| s == name)
                }
            })
            .collect();
        let mut parts: BTreeMap<&str, Sum> = BTreeMap::new();
        for l in &of {
            parts.entry(part(l, idx, border)).or_default().add(l);
            parts.entry("all").or_default().add(l);
        }
        let r = ratio(of.iter().copied(), |l| side(l, idx, border));
        for (p, s) in &parts {
            let mine: Vec<&Lot> = of
                .iter()
                .copied()
                .filter(|l| *p == "all" || part(l, idx, border) == *p)
                .collect();
            let sends = distinct(mine.iter().copied().filter(|l| l.order.filled));
            let stopped = distinct(mine.iter().copied().filter(|l| l.dead1s));
            writeln!(
                out,
                "| {name} | {p} | {:.1} | {:.1} | {:.1} | {:.1} | {:.0} | {:+.0} ({:+.1}) | {:+.0} | {sends} / {stopped} | {} |",
                s.orders,
                s.filled,
                s.dead100,
                s.dead1s,
                100.0 * s.dead1s / s.filled,
                s.money,
                s.money / 5.0,
                s.money / 5.0,
                if *p == "left out" { r.as_str() } else { "" }
            )?;
        }
    }
    Ok(())
}

/// The smallest ratio of the two shares that 80 % of draws would show at 5 %, the kept share `p0`, variance times `deff`.
pub fn detectable(left: f64, kept: f64, p0: f64, deff: f64) -> f64 {
    let mut k = 1.0;
    while k * p0 < 1.0 {
        let p1 = k * p0;
        let se = (deff * (p0 * (1.0 - p0) / kept + p1 * (1.0 - p1) / left)).sqrt();
        if p1 - p0 >= 2.8 * se {
            return k;
        }
        k += 0.01;
    }
    f64::NAN
}

fn blind(lots: &[Lot], out: &Path) -> Result<()> {
    let mut t = "# H-587 blind counts (a grid = sum of four / 4; no print after a send was read)\n\n| stratum | orders left out | orders kept | orders no mark | orders refused | lots left out | lots kept | lots no mark | lots refused | different sends filled, left out / kept | lots at the border 0.01, left out / kept | extreme <= 4 ms old, of 100 lots | detectable ratio, 80 % power (model: kept share 0.2; clustering x 1 / x 1.5) |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n".to_string();
    for name in STRATA {
        let of: Vec<&Lot> = lots
            .iter()
            .filter(|l| strata(&l.order).iter().any(|s| s == name))
            .collect();
        let n = |p: &str, lot: bool| {
            of.iter()
                .filter(|l| part(l, 0, RULE_BOTH) == p && (!lot || l.order.filled))
                .count()
        };
        let under = |p: bool| {
            of.iter()
                .filter(|l| l.order.filled && side(l, 0, NOTHING) == Some(p))
                .count()
        };
        let sends = |p: bool| {
            distinct(
                of.iter()
                    .copied()
                    .filter(|l| l.order.filled && side(l, 0, RULE_BOTH) == Some(p)),
            )
        };
        let q = |x: usize| f64_from_usize(x) / 4.0;
        let filled: Vec<&&Lot> = of.iter().filter(|l| l.order.filled).collect();
        let young = filled
            .iter()
            .filter(|l| l.age.is_some_and(|a| a <= 4))
            .count();
        let (a, b) = (q(n("left out", true)), q(n("kept", true)));
        writeln!(
            t,
            "| {name} | {:.1} | {:.1} | {:.1} | {:.1} | {a:.1} | {b:.1} | {:.1} | {:.1} | {} / {} | {:.1} / {:.1} | {:.0} | {:.2} / {:.2} |",
            q(n("left out", false)),
            q(n("kept", false)),
            q(n("no mark", false)),
            q(n("refused", false)),
            q(n("no mark", true)),
            q(n("refused", true)),
            sends(true),
            sends(false),
            q(under(true)),
            q(under(false)),
            100.0 * f64_from_usize(young) / f64_from_usize(filled.len()),
            detectable(a, b, 0.2, 1.0),
            detectable(a, b, 0.2, 1.5)
        )?;
    }
    let v = stats::finite_sorted(
        lots.iter()
            .filter_map(|l| l.mark.first().copied().flatten()),
    );
    writeln!(
        t,
        "\nThe mark over the orders: third borders {:.3} / {:.3}, share under 0.244: {:.0} of 100.",
        stats::quantile(&v, 1.0 / 3.0),
        stats::quantile(&v, 2.0 / 3.0),
        100.0 * f64_from_usize(v.partition_point(|x| *x < RULE_BOTH)) / f64_from_usize(v.len())
    )?;
    std::fs::write(out.join("speed-blind.md"), t)?;
    Ok(())
}

/// The bar, printed by the code, for one named border.
fn bar(out: &mut String, lots: &[Lot], border: f64) -> Result<()> {
    let th = stats::thirds(&cells(lots.iter(), |l| side(l, 0, border)), Some(0));
    let money: f64 = lots
        .iter()
        .filter(|l| l.order.filled && side(l, 0, border) == Some(true))
        .map(|l| 0.25 * l.order.usd * l.order.net)
        .sum();
    let ratio_ok = th.ratio >= 1.5 && th.ratio_band.0 > 1.0;
    let money_ok = money <= 0.0;
    writeln!(
        out,
        "\n**Bar at border {border}** (ratio >= 1.5, band above 1.0, left-out money <= 0 $): ratio {:.2} [{:.2} .. {:.2}] - {}; left-out money {money:+.0} $ - {}; **the bar is {}**.",
        th.ratio,
        th.ratio_band.0,
        th.ratio_band.1,
        if ratio_ok { "met" } else { "not met" },
        if money_ok { "met" } else { "not met" },
        if ratio_ok && money_ok { "MET" } else { "NOT met" }
    )?;
    Ok(())
}

/// Item 3b: what holding the low sends would do, counts from prints; no new exit is computed.
fn waiting(out: &mut String, lots: &[Lot]) -> Result<()> {
    out.push_str("\n## Item 3b: hold the low send instead of dropping it (counts; border 0.244; refused orders not held)\n\n| stratum | held orders (a grid) | sent later at the same extreme | sent at a further one | further by, % (median / 90 %) | never sent | wait, ms (median / 90 %) | stored fills before the held order stands (a grid) | their money, $ | of them stopped <= 1 s |\n|---|---|---|---|---|---|---|---|---|---|\n");
    for name in ["all", "long", "short", "fine step", "coarse step"] {
        let of: Vec<&Lot> = lots
            .iter()
            .filter(|l| l.held != Held::No && strata(&l.order).iter().any(|s| s == name))
            .collect();
        let (mut same, mut further, mut never) = (0usize, Vec::new(), 0usize);
        let mut waits = Vec::new();
        let mut lost = Sum::default();
        for l in &of {
            let stands = match l.held {
                Held::Sent { ts, price } => {
                    waits.push(f64_from_i64(ts - l.order.t_send));
                    let by = f64_from_i64(l.order.d * (price - l.order.price))
                        / f64_from_i64(l.order.price);
                    if by > 0.0 {
                        further.push(100.0 * by);
                    } else {
                        same += 1;
                    }
                    Some(ts + 4)
                }
                _ => {
                    never += 1;
                    None
                }
            };
            // a fill in the ms the held order arrives is before it
            if l.fill.is_some_and(|f| stands.is_none_or(|s| f <= s)) {
                lost.add(l);
            }
        }
        let f = stats::finite_sorted(further.iter().copied());
        let w = stats::finite_sorted(waits.iter().copied());
        let q = |x: usize| f64_from_usize(x) / 4.0;
        writeln!(
            out,
            "| {name} | {:.1} | {:.1} | {:.1} | {:.2} / {:.2} | {:.1} | {:.0} / {:.0} | {:.1} | {:+.0} | {:.1} |",
            q(of.len()),
            q(same),
            q(f.len()),
            stats::quantile(&f, 0.5),
            stats::quantile(&f, 0.9),
            q(never),
            stats::quantile(&w, 0.5),
            stats::quantile(&w, 0.9),
            lost.filled,
            lost.money,
            lost.dead1s
        )?;
    }
    Ok(())
}

fn reading(lots: &[Lot], out: &Path) -> Result<()> {
    let mut t = "# H-587 reading (a grid = sum of four / 4)\n\n## The rule: the print's return as of 4 ms before the send under 0.244 = left out\n\n".to_string();
    let mut names = STRATA.to_vec();
    names.push("without the two best coin-days");
    table(&mut t, lots, 0, RULE_BOTH, &names)?;
    bar(&mut t, lots, RULE_BOTH)?;
    t.push_str("\n## The second named border: under 0.01 (nothing of the return stood 4 ms earlier) = left out\n\n");
    table(&mut t, lots, 0, NOTHING, &names)?;
    bar(&mut t, lots, NOTHING)?;
    let left = |l: &Lot| side(l, 0, RULE_BOTH);
    waiting(&mut t, lots)?;
    // what the rule loses
    t.push_str("\n## What the rule leaves out (filled lots of the left-out part, a grid)\n\n| lots | n | money, $ | of them stopped <= 1 s | their money, $ |\n|---|---|---|---|---|\n");
    for (name, good) in [("won money", true), ("lost money", false)] {
        let of: Vec<&Lot> = lots
            .iter()
            .filter(|l| {
                l.order.filled && left(l) == Some(true) && (l.order.usd * l.order.net > 0.0) == good
            })
            .collect();
        let sum = |x: &[&&Lot]| {
            x.iter()
                .map(|l| 0.25 * l.order.usd * l.order.net)
                .sum::<f64>()
        };
        let all: Vec<&&Lot> = of.iter().collect();
        let dead: Vec<&&Lot> = of.iter().filter(|l| l.dead1s).collect();
        writeln!(
            t,
            "| {name} | {:.1} | {:+.0} | {:.1} | {:+.0} |",
            f64_from_usize(all.len()) / 4.0,
            sum(&all),
            f64_from_usize(dead.len()) / 4.0,
            sum(&dead)
        )?;
    }
    // beside: thirds, other clocks, the age of the extreme
    let v = stats::finite_sorted(
        lots.iter()
            .filter_map(|l| l.mark.first().copied().flatten()),
    );
    let (lo, hi) = (
        stats::quantile(&v, 1.0 / 3.0),
        stats::quantile(&v, 2.0 / 3.0),
    );
    writeln!(t, "\n## Beside (description only)\n\n### The mark in thirds (borders {lo:.3} / {hi:.3})\n\n| third | orders | filled | stopped <= 1 s | of 100 filled | money, $ |\n|---|---|---|---|---|---|")?;
    let mut thirds: [Sum; 3] = [Sum::default(); 3];
    for l in lots {
        let Some(x) = l.mark.first().copied().flatten() else {
            continue;
        };
        if let Some(s) = thirds.get_mut(usize::from(x > lo) + usize::from(x > hi)) {
            s.add(l);
        }
    }
    for (name, s) in ["low", "middle", "high"].iter().zip(thirds) {
        writeln!(
            t,
            "| {name} | {:.1} | {:.1} | {:.1} | {:.0} | {:+.0} |",
            s.orders,
            s.filled,
            s.dead1s,
            100.0 * s.dead1s / s.filled,
            s.money
        )?;
    }
    let few = ["all", "long", "short", "fine step", "coarse step"];
    for (idx, older) in OLDER.iter().enumerate().skip(1) {
        writeln!(t, "\n### {older} ms older instead of 4, same border\n")?;
        table(&mut t, lots, idx, RULE_BOTH, &few)?;
    }
    for border in BORDERS {
        writeln!(t, "\n### 4 ms older, border {border}\n")?;
        table(&mut t, lots, 0, border, &few)?;
    }
    t.push_str("\n### The age of the extreme as a control: the mark inside each age (filled lots, a grid)\n\n| extreme | mark | filled | stopped <= 1 s | of 100 | money, $ |\n|---|---|---|---|---|---|\n");
    for (age_name, young) in [("<= 4 ms old", true), ("older", false)] {
        for (p, low) in [("left out", true), ("kept", false)] {
            let mut s = Sum::default();
            for l in lots
                .iter()
                .filter(|l| left(l) == Some(low) && l.age.is_some_and(|a| (a <= 4) == young))
            {
                s.add(l);
            }
            writeln!(
                t,
                "| {age_name} | {p} | {:.1} | {:.1} | {:.0} | {:+.0} |",
                s.filled,
                s.dead1s,
                100.0 * s.dead1s / s.filled,
                s.money
            )?;
        }
    }
    t.push_str("\n### The age alone (extreme <= 4 ms old = left out), share stopped <= 1 s\n\n| stratum | young / older [95 %] |\n|---|---|\n");
    for name in ["all", "long", "short", "fine step", "coarse step"] {
        let r = ratio(
            lots.iter()
                .filter(|l| strata(&l.order).iter().any(|s| s == name)),
            |l| l.age.map(|a| a <= 4),
        );
        writeln!(t, "| {name} | {r} |")?;
    }
    std::fs::write(out.join("speed-read.md"), t)?;
    let mut rows = "grid\tcoin\td\tt_send\tfine\tfilled\tmark4\tmark2\tmark6\tmark8\tmark16\tage_ms\trefused\tdead100\tdead1s\tmoney\theld\n".to_string();
    for l in lots {
        let m = l.mark.map(|x| x.unwrap_or(f64::NAN));
        let held = match l.held {
            Held::No => "no".to_string(),
            Held::Never => "never".to_string(),
            Held::Sent { ts, price } => format!("{}@{price}", ts - l.order.t_send),
        };
        writeln!(
            rows,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{held}",
            l.order.grid,
            l.order.coin,
            l.order.d,
            l.order.t_send,
            u8::from(l.order.fine),
            u8::from(l.order.filled),
            m[0],
            m[1],
            m[2],
            m[3],
            m[4],
            l.age.unwrap_or(-1),
            u8::from(l.refused),
            u8::from(l.dead100),
            u8::from(l.dead1s),
            f64_from_i64(i64::from(l.order.filled)) * l.order.usd * l.order.net
        )?;
    }
    std::fs::write(out.join("speed-lots.tsv"), rows)?;
    Ok(())
}

/// `seen`: the five days the mark was found on (a check that this code gives those counts back).
pub fn run(
    runs: &Path,
    orders_tsv: &Path,
    ticks: Option<&Path>,
    out: &Path,
    threads: usize,
    read: bool,
    seen: bool,
) -> Result<()> {
    let days: fn(i64) -> bool = if seen { five } else { test_day };
    let got = lots(runs, orders_tsv, ticks, threads, days, read)?;
    if read {
        reading(&got, out)
    } else {
        blind(&got, out)
    }
}
