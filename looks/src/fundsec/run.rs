//! Loading the rates, working out the predicted rate, reading each coin-day that holds a stamp once and running every variant on it.

use super::pred::{period_hours, Premium, HOUR_MS};
use super::sim::{exit, limit_price, place, Closed, Order, Placed, Position, Tape, EXITS};
use super::{cells, open_day, ordinary, side, Args, DAY_MS, LAST};
use alpha::breakout::xgrid::xcols::{date_of_day, read_day_file};
use alpha::wickentry::tape::tick_of;
use alpha::wickwalk::num::{f64_from_i64, i64_from_f64};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Rates from this size up are traded.
pub const MIN_RATE: f64 = 0.001;
const MIN_MS: i64 = 60_000;
pub const KS: [f64; 6] = [0.75, 1.0, 1.25, 1.5, 2.0, 3.0];
/// the decision is taken on the last print by T - 10 ms
const DECIDE_MS: i64 = 10;
/// fewer prints than this before the stamp and the step comes from the exchange's table
const STEP_PRINTS: usize = 2_000;

#[derive(Clone, Copy)]
pub struct Variant {
    pub name: &'static str,
    /// the stamp read is `T + shift` (a control)
    pub shift: i64,
    pub flight: i64,
    pub cancel: i64,
}

const fn v(name: &'static str, shift: i64, flight: i64, cancel: i64) -> Variant {
    Variant {
        name,
        shift,
        flight,
        cancel,
    }
}

pub const VARIANTS: [Variant; 11] = [
    v("main", 0, 4, 5_000),
    v("m30", -1_800_000, 4, 5_000),
    v("p30", 1_800_000, 4, 5_000),
    v("f20", 0, 20, 5_000),
    v("f50", 0, 50, 5_000),
    v("c0.5", 0, 4, 500),
    v("c1", 0, 4, 1_000),
    v("c2", 0, 4, 2_000),
    v("c10", 0, 4, 10_000),
    v("c30", 0, 4, 30_000),
    v("c60", 0, 4, 60_000),
];

/// One filled order.
pub struct Fill {
    pub variant: usize,
    pub k: usize,
    pub coin: usize,
    pub t: i64,
    /// the predicted rate, a fraction, signed
    pub rate: f64,
    pub side: i64,
    /// ms from the stamp to the fill
    pub at: i64,
    /// the step over the price before the stamp, %
    pub step_pct: f64,
    /// dollars traded in the second after the stamp and at prices beyond ours while the order rested
    pub usd1s: f64,
    pub beyond: f64,
    pub exits: [Option<Closed>; 16],
}

#[derive(Default)]
pub struct Out {
    pub fills: Vec<Fill>,
    /// (variant, k) -> orders sent, refused at the book
    pub orders: BTreeMap<(usize, usize), (usize, usize)>,
    pub moments: Vec<side::Jump>,
    pub sales: Vec<side::Sale>,
    /// (coin, t, reason)
    pub drops: Vec<(String, i64, &'static str)>,
    /// (coin, t, hours, predicted, paid)
    pub preds: Vec<(String, i64, i64, f64, f64)>,
    pub stamps: Vec<(i64, f64)>,
    pub ordinary: Vec<ordinary::Row>,
}

impl Out {
    fn absorb(&mut self, o: Out) {
        self.fills.extend(o.fills);
        for (k, (n, r)) in o.orders {
            let e = self.orders.entry(k).or_default();
            e.0 += n;
            e.1 += r;
        }
        self.moments.extend(o.moments);
        self.sales.extend(o.sales);
        self.drops.extend(o.drops);
        self.preds.extend(o.preds);
        self.stamps.extend(o.stamps);
        self.ordinary.extend(o.ordinary);
    }
}

/// coin -> its stamps: ms (to the second) -> rate paid
type Rates = BTreeMap<String, BTreeMap<i64, f64>>;

fn rates(paths: &[std::path::PathBuf]) -> Result<Rates> {
    let mut all = Rates::new();
    for path in paths {
        let text = fs::read_to_string(path).with_context(|| path.display().to_string())?;
        for line in text.lines() {
            let mut c = line.split('\t');
            let (Some(coin), Some(t), Some(r)) = (c.next(), c.next(), c.next()) else {
                continue;
            };
            let t: i64 = t.parse().context("stamp ms")?;
            let r: f64 = r.parse().context("rate")?;
            all.entry(coin.to_string())
                .or_default()
                .insert((t + 500) / 1000 * 1000, r);
        }
    }
    Ok(all)
}

/// coin -> (floor, cap) of its funding rate
fn caps(path: &Path) -> Result<BTreeMap<String, (f64, f64)>> {
    let j: serde_json::Value = serde_json::from_slice(&fs::read(path)?)?;
    let num = |v: &serde_json::Value| v.as_str().and_then(|s| s.parse::<f64>().ok());
    Ok(j.as_array()
        .context("fundingInfo is a list")?
        .iter()
        .filter_map(|x| {
            Some((
                x.get("symbol")?.as_str()?.to_string(),
                (
                    num(x.get("adjustedFundingRateFloor")?)?,
                    num(x.get("adjustedFundingRateCap")?)?,
                ),
            ))
        })
        .collect())
}

/// coin -> price step, 1e-8
fn steps(path: &Path) -> Result<BTreeMap<String, i64>> {
    let j: serde_json::Value = serde_json::from_slice(&fs::read(path)?)?;
    let list = j
        .get("symbols")
        .and_then(|s| s.as_array())
        .context("exchangeInfo symbols")?;
    let mut out = BTreeMap::new();
    for s in list {
        let Some(name) = s.get("symbol").and_then(|x| x.as_str()) else {
            continue;
        };
        let tick = s
            .get("filters")
            .and_then(|f| f.as_array())
            .into_iter()
            .flatten()
            .find(|f| f.get("filterType").and_then(|x| x.as_str()) == Some("PRICE_FILTER"))
            .and_then(|f| f.get("tickSize"))
            .and_then(|x| x.as_str())
            .and_then(|s| crate::upbitpast::fetch::e8(s).ok());
        if let Some(t) = tick {
            out.insert(name.to_string(), t);
        }
    }
    Ok(out)
}

/// The premium of one coin for the periods of its open stamps.
fn premium(dir: &Path, coin: &str, want: &[(i64, i64)]) -> Result<Premium> {
    let mut p = Premium::default();
    if want.is_empty() {
        return Ok(p);
    }
    let months = ["2026-10", "2026-11"].iter().map(|m| (*m).to_string());
    let days = (1..=18).map(|d| format!("2026-12-{d:02}"));
    for tag in months.chain(days) {
        let zip = dir.join(format!("{coin}-1m-{tag}.zip"));
        if zip.exists() {
            p.read(&zip, want)?;
        }
    }
    Ok(p)
}

fn day_tape(store: &Path, coin: &str, day: i64, from: i64, tape: &mut Tape) -> bool {
    let path = store
        .join(coin)
        .join(format!("{coin}-{}.tk", date_of_day(day)));
    let Some(d) = read_day_file(&path, day) else {
        return false;
    };
    let skip = d.t.partition_point(|&t| t < from);
    for ((&t, &p), &v) in d.t.iter().zip(&d.p).zip(&d.v).skip(skip) {
        tape.push(t, p, v);
    }
    true
}

/// The prints of `day`, and the end of the day before it when a stamp is near midnight: an hour of an open day, two minutes (only the
/// price the order is measured from) of a shut one.
pub fn tape_of(store: &Path, coin: &str, day: i64, early: bool) -> Option<Tape> {
    let mut tape = Tape::default();
    if early {
        let tail = if open_day(day - 1) {
            HOUR_MS
        } else {
            2 * MIN_MS
        };
        day_tape(store, coin, day - 1, day * DAY_MS - tail, &mut tape);
    }
    day_tape(store, coin, day, 0, &mut tape).then_some(tape)
}

/// The step: the engine's own reading of the day's prints before the stamp, else the exchange's table.
fn step_at(tape: &Tape, t: i64, table: Option<i64>) -> i64 {
    let i = tape.at_or_after(t);
    let day_from = tape.at_or_after(t - t.rem_euclid(DAY_MS));
    let before = tape.p.get(day_from..i).unwrap_or(&[]);
    if before.len() < STEP_PRINTS {
        if let Some(s) = table {
            return s;
        }
    }
    i64_from_f64((tick_of(before) * 1e8).round()).max(1)
}

/// The price the order is measured from: the last print by `t - 10 ms`, not older than 60 s.
pub fn reference(tape: &Tape, t: i64) -> Option<i64> {
    let (at, price) = tape.last_le(t - DECIDE_MS)?;
    (at >= t - MIN_MS).then_some(price)
}

struct Stamp {
    coin: usize,
    t: i64,
    rate: f64,
    paid: f64,
    step: Option<i64>,
}

/// Every variant and every k on one stamp.
fn orders(tape: &Tape, s: &Stamp, out: &mut Out) {
    for (vi, var) in VARIANTS.iter().enumerate() {
        let t = s.t + var.shift;
        // a control before midnight needs the day before, which the tape holds only for an open day
        let day_start = s.t - s.t.rem_euclid(DAY_MS);
        if t < day_start && !open_day(s.t.div_euclid(DAY_MS) - 1) {
            continue;
        }
        let Some(reference) = reference(tape, t) else {
            continue;
        };
        let step = step_at(tape, s.t, s.step);
        // a negative rate: the price falls after the stamp, the order buys
        let buy_side = if s.rate < 0.0 { 1 } else { -1 };
        let sent = t - DECIDE_MS;
        for (ki, &k) in KS.iter().enumerate() {
            let price = limit_price(reference, s.rate.abs(), k, buy_side, step);
            let order = Order {
                side: buy_side,
                price,
                arrive: sent + var.flight,
                dead: t + var.cancel + var.flight,
            };
            let count = out.orders.entry((vi, ki)).or_default();
            count.0 += 1;
            let at = match place(tape, &order) {
                Placed::Refused => {
                    count.1 += 1;
                    continue;
                }
                Placed::NotFilled => continue,
                Placed::Filled(at) => at,
            };
            let x = Position {
                side: buy_side,
                entry: price,
                filled: at,
                flight: var.flight,
                reference,
                rate: s.rate.abs(),
                k,
                step,
            };
            let mut exits = [None; 16];
            for (slot, (_, how)) in exits.iter_mut().zip(EXITS) {
                *slot = exit(tape, &x, how);
            }
            let mut usd1s = 0.0;
            for (p_t, _, v) in tape.from(tape.at_or_after(t)) {
                if p_t > t + 1_000 {
                    break;
                }
                usd1s += v;
            }
            let mut beyond = 0.0;
            for (p_t, p, v) in tape.from(tape.at_or_after(order.arrive + 1)) {
                if p_t > order.dead {
                    break;
                }
                if buy_side * (p - price) < 0 {
                    beyond += v;
                }
            }
            out.fills.push(Fill {
                variant: vi,
                k: ki,
                coin: s.coin,
                t: s.t,
                rate: s.rate,
                side: buy_side,
                at: at - t,
                step_pct: f64_from_i64(step) / f64_from_i64(reference) * 100.0,
                usd1s,
                beyond,
                exits,
            });
        }
    }
}

struct Ctx<'a> {
    a: &'a Args,
    coins: Vec<(&'a String, &'a BTreeMap<i64, f64>)>,
    caps: BTreeMap<String, (f64, f64)>,
    steps: BTreeMap<String, i64>,
    ordinary: Option<ordinary::Ask>,
}

fn coin(ctx: &Ctx, index: usize, out: &mut Out) -> Result<()> {
    let Some(&(name, stamps)) = ctx.coins.get(index) else {
        return Ok(());
    };
    let times: Vec<i64> = stamps.keys().copied().collect();
    let open: Vec<(i64, f64)> = stamps
        .iter()
        .filter(|&(&t, _)| open_day(t.div_euclid(DAY_MS)))
        .map(|(&t, &r)| (t, r))
        .collect();
    if name == "LYNUSDT" {
        for &(t, paid) in &open {
            if paid.abs() >= MIN_RATE {
                out.drops.push((name.clone(), t, "LYNUSDT"));
            }
        }
        return Ok(());
    }
    let want: Vec<(i64, i64)> = open
        .iter()
        .map(|&(t, _)| (t - period_hours(&times, t) * HOUR_MS, t - MIN_MS))
        .collect();
    let prem = premium(&ctx.a.premium, name, &want)?;
    let cap = ctx.caps.get(name);
    let mut days: BTreeMap<i64, Vec<Stamp>> = BTreeMap::new();
    for &(t, paid) in &open {
        let hours = period_hours(&times, t);
        let Some(mut rate) = prem.rate(t, hours) else {
            if paid.abs() >= MIN_RATE {
                out.drops.push((name.clone(), t, "no premium index"));
            }
            continue;
        };
        if let Some(&(floor, top)) = cap {
            rate = rate.clamp(floor, top);
        }
        if rate.abs() >= MIN_RATE || paid.abs() >= MIN_RATE {
            out.preds.push((name.clone(), t, hours, rate, paid));
        }
        if rate.abs() >= MIN_RATE {
            days.entry(t.div_euclid(DAY_MS)).or_default().push(Stamp {
                coin: index,
                t,
                rate,
                paid,
                step: ctx.steps.get(name).copied(),
            });
        }
    }
    for (day, list) in days {
        if day > LAST {
            continue;
        }
        // the control half an hour back and the price before the stamp
        let early = list.iter().any(|s| s.t.rem_euclid(DAY_MS) < HOUR_MS);
        let Some(tape) = tape_of(&ctx.a.store, name, day, early) else {
            for s in &list {
                out.drops.push((name.clone(), s.t, "coin-day missing"));
            }
            continue;
        };
        let mut seen = BTreeSet::new();
        for s in &list {
            let Some(reference) = reference(&tape, s.t) else {
                out.drops
                    .push((name.clone(), s.t, "no print in the 60 s before"));
                continue;
            };
            seen.insert(s.t);
            out.stamps.push((s.t, s.rate));
            if ctx.ordinary.is_none() {
                orders(&tape, s, out);
                side::jump(&tape, s.coin, s.t, s.rate, reference, out);
                side::sale(&tape, s.t, s.rate, s.paid, out);
            }
        }
        if let Some(ask) = &ctx.ordinary {
            for s in &list {
                if seen.contains(&s.t) {
                    ordinary::day(
                        &tape,
                        ask,
                        s.t,
                        s.rate,
                        &times,
                        step_at(&tape, s.t, s.step),
                        &mut out.ordinary,
                    );
                }
            }
        }
    }
    Ok(())
}

fn write(path: &Path, text: &str) -> Result<()> {
    fs::File::create(path)?.write_all(text.as_bytes())?;
    Ok(())
}

pub fn run(a: &Args) -> Result<String> {
    let all = rates(&a.rates)?;
    let ctx = Ctx {
        a,
        coins: all.iter().collect(),
        caps: caps(&a.caps)?,
        steps: steps(&a.info)?,
        ordinary: a
            .ordinary
            .as_deref()
            .map(ordinary::Ask::parse)
            .transpose()?,
    };
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..a.threads {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= ctx.coins.len() {
                    break;
                }
                let mut out = Out::default();
                let r = coin(&ctx, i, &mut out);
                if let Ok(mut d) = done.lock() {
                    d.push((i, r.map(|()| out)));
                }
            });
        }
    });
    let mut parts = done
        .into_inner()
        .map_err(|_| anyhow::anyhow!("a thread died"))?;
    parts.sort_by_key(|p| p.0);
    let mut out = Out::default();
    for (_, r) in parts {
        out.absorb(r?);
    }
    fs::create_dir_all(&a.out)?;
    if ctx.ordinary.is_some() {
        let text = ordinary::table(&out.ordinary);
        write(&a.out.join("ordinary.tsv"), &text)?;
        return Ok(text);
    }
    out.fills.sort_by_key(|f| (f.variant, f.k, f.t, f.coin));
    let names: Vec<&str> = ctx.coins.iter().map(|c| c.0.as_str()).collect();
    cells::write(a, &out, &names)?;
    side::write(a, &out, &names)?;
    let mut drops = String::from("coin\tstamp_ms\treason\n");
    for (c, t, why) in &out.drops {
        drops += &format!("{c}\t{t}\t{why}\n");
    }
    write(&a.out.join("drops.tsv"), &drops)?;
    let mut preds = String::from("coin\tstamp_ms\thours\tpredicted\tpaid\n");
    for (c, t, h, p, r) in &out.preds {
        preds += &format!("{c}\t{t}\t{h}\t{p:.6}\t{r:.6}\n");
    }
    write(&a.out.join("rates-predicted.tsv"), &preds)?;
    Ok(format!(
        "stamps {} fills (main) {} drops {}",
        out.stamps.len(),
        out.fills.iter().filter(|f| f.variant == 0).count(),
        out.drops.len()
    ))
}
