//! Loading the rates, working out the predicted rate, reading each coin-day that holds a stamp once and running every variant on it.

use super::pred::{period_hours, Premium, HOUR_MS};
use super::sim::{exit, limit_price, place, Closed, Order, Placed, Position, Tape, EXITS};
use super::{cells, cut, open_day, ordinary, shut, side, trade, Args, D0, DAY_MS, LAST, OPEN_DAYS};
use alpha::breakout::xgrid::xcols::{date_of_day, read_day_file};
use alpha::wickentry::tape::tick_of;
use alpha::wickwalk::num::{f64_from_i64, i64_from_f64};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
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

pub const VARIANTS: [Variant; 15] = [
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
    // beside the page's trade (cancel T + 0.5 s)
    v("t-m30", -1_800_000, 4, 500),
    v("t-p30", 1_800_000, 4, 500),
    v("t-f20", 0, 20, 500),
    v("t-f50", 0, 50, 500),
];

/// One filled order.
pub struct Fill {
    pub variant: usize,
    pub k: usize,
    pub coin: usize,
    pub t: i64,
    /// the predicted rate, a fraction, signed
    pub rate: f64,
    /// the rate paid and the hours of the period
    pub paid: f64,
    pub hours: i64,
    pub side: i64,
    /// our price, 1e-8
    pub price: i64,
    /// ms from the stamp to the fill
    pub at: i64,
    /// the step over the price before the stamp, %
    pub step_pct: f64,
    /// dollars traded in the second after the stamp and at prices beyond ours while the order rested
    pub usd1s: f64,
    pub beyond: f64,
    pub exits: [Option<Closed>; 18],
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
    /// (coin, t, predicted, paid) of every stamp with a price before it
    pub stamps: Vec<(usize, i64, f64, f64)>,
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
pub(super) type Rates = BTreeMap<String, BTreeMap<i64, f64>>;

pub(super) fn rates(paths: &[std::path::PathBuf]) -> Result<Rates> {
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
pub(super) fn caps(path: &Path) -> Result<BTreeMap<String, (f64, f64)>> {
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

/// The premium of one coin for the periods of its stamps, from the zips of October - 18 December.
pub(super) fn premium(dir: &Path, coin: &str, want: &[(i64, i64)]) -> Result<Premium> {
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
    for (((&t, &p), &v), &bm) in d.t.iter().zip(&d.p).zip(&d.v).zip(&d.bm).skip(skip) {
        tape.push(t, p, v, bm);
    }
    true
}

/// The prints of `day`, and the end of the day before it when a stamp is near midnight: an hour of an open day, two minutes (only the
/// price the order is measured from) of a shut one until the registration is named (`shut`).
pub fn tape_of(store: &Path, coin: &str, day: i64, early: bool, shut: bool) -> Option<Tape> {
    let mut tape = Tape::default();
    if early {
        let tail = if shut || open_day(day - 1) {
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
    hours: i64,
    step: i64,
}

/// Every variant and every k on one stamp.
/// `all`: the day before may be read whatever half it is in (the shut run)
fn orders(tape: &Tape, s: &Stamp, all: bool, out: &mut Out) {
    for (vi, var) in VARIANTS.iter().enumerate() {
        let t = s.t + var.shift;
        // a control before midnight needs the day before, which the tape holds only if it may be read
        let day_start = s.t - s.t.rem_euclid(DAY_MS);
        if t < day_start && !all && !open_day(s.t.div_euclid(DAY_MS) - 1) {
            continue;
        }
        let Some(reference) = reference(tape, t) else {
            continue;
        };
        let step = s.step;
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
            let mut exits = [None; 18];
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
                price,
                variant: vi,
                k: ki,
                coin: s.coin,
                t: s.t,
                rate: s.rate,
                paid: s.paid,
                hours: s.hours,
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

/// Where the prints come from.
#[derive(Clone)]
enum Source {
    /// the tick store (the open half)
    Store(PathBuf),
    /// the cuts of the public files (`fund-sec-files`)
    Cuts(PathBuf),
}

/// The prints of a coin-day and, from a cut, what the step rule needs per stamp.
struct Loaded {
    tape: Tape,
    steps: BTreeMap<i64, (u64, i64)>,
}

struct Ctx<'a> {
    a: &'a Args,
    coins: Vec<(&'a String, &'a BTreeMap<i64, f64>)>,
    caps: BTreeMap<String, (f64, f64)>,
    steps: BTreeMap<String, i64>,
    ordinary: Option<ordinary::Ask>,
    source: Source,
    /// coin -> stamp -> (predicted, paid), in place of the premium files and the open half
    list: Option<&'a shut::List>,
    /// only these (coin, day)
    only: Option<BTreeSet<(usize, i64)>>,
    /// the registration is named: days outside the open half may be read, and without a list the stamps are its shut half
    shut: bool,
}

impl Ctx<'_> {
    fn load(&self, coin: &str, day: i64, early: bool) -> Option<Loaded> {
        let dir = match &self.source {
            Source::Store(store) => {
                let tape = tape_of(store, coin, day, early, self.shut)?;
                return Some(Loaded {
                    tape,
                    steps: BTreeMap::new(),
                });
            }
            Source::Cuts(dir) => dir,
        };
        // nothing of a day outside the open half without the registration
        if !self.shut && !open_day(day) {
            return None;
        }
        let own = cut::load(&cut::path(dir, coin, day)).ok()?;
        let mut tape = Tape::default();
        if early {
            let tail = if self.shut || open_day(day - 1) {
                HOUR_MS
            } else {
                2 * MIN_MS
            };
            if let Ok(before) = cut::load(&cut::path(dir, coin, day - 1)) {
                let from = before.tape.at_or_after(day * DAY_MS - tail);
                for (j, (t, p, v)) in (from..).zip(before.tape.from(from)) {
                    tape.push(t, p, v, before.tape.seller.get(j) == Some(&true));
                }
            }
        }
        for ((t, p, v), &seller) in own.tape.from(0).zip(&own.tape.seller) {
            tape.push(t, p, v, seller);
        }
        Some(Loaded {
            tape,
            steps: own.steps,
        })
    }

    /// The step at the stamp `t`: the same rule whether the day is whole or cut.
    fn step(&self, loaded: &Loaded, coin: &str, t: i64) -> i64 {
        let table = self.steps.get(coin).copied();
        match loaded.steps.get(&t) {
            Some(&(before, tick)) => match table {
                Some(s) if usize::try_from(before).is_ok_and(|n| n < STEP_PRINTS) => s,
                _ => tick,
            },
            None => step_at(&loaded.tape, t, table),
        }
    }
}

fn coin(ctx: &Ctx, index: usize, out: &mut Out) -> Result<()> {
    let Some(&(name, stamps)) = ctx.coins.get(index) else {
        return Ok(());
    };
    let times: Vec<i64> = stamps.keys().copied().collect();
    let mut days: BTreeMap<i64, Vec<Stamp>> = BTreeMap::new();
    let mut add = |t: i64, rate: f64, paid: f64, hours: i64| {
        days.entry(t.div_euclid(DAY_MS)).or_default().push(Stamp {
            coin: index,
            t,
            rate,
            paid,
            hours,
            step: 0,
        });
    };
    if let Some(list) = ctx.list {
        for (&t, &(rate, paid, hours)) in list.get(name).into_iter().flatten() {
            if !open_day(t.div_euclid(DAY_MS)) && !ctx.shut {
                anyhow::bail!("the list holds stamps of the shut sample: name the page's registration, --prereg PS-<number>");
            }
            add(t, rate, paid, hours);
        }
    } else {
        // the open half, or with the registration the shut half of the same weeks; never a day outside them
        let open: Vec<(i64, f64)> = stamps
            .iter()
            .filter(|&(&t, _)| {
                let day = t.div_euclid(DAY_MS);
                (D0..=LAST).contains(&day) && open_day(day) != ctx.shut
            })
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
                add(t, rate, paid, hours);
            }
        }
    }
    for (day, mut list) in days {
        let skipped = ctx
            .only
            .as_ref()
            .is_some_and(|o| !o.contains(&(index, day)));
        if day > LAST || skipped {
            continue;
        }
        // the control half an hour back and the price before the stamp
        let early = list.iter().any(|s| s.t.rem_euclid(DAY_MS) < HOUR_MS);
        let Some(loaded) = ctx.load(name, day, early) else {
            for s in &list {
                out.drops.push((name.clone(), s.t, "coin-day missing"));
            }
            continue;
        };
        let tape = &loaded.tape;
        let mut seen = BTreeSet::new();
        for s in &mut list {
            let Some(reference) = reference(tape, s.t) else {
                out.drops
                    .push((name.clone(), s.t, "no print in the 60 s before"));
                continue;
            };
            seen.insert(s.t);
            s.step = ctx.step(&loaded, name, s.t);
            out.stamps.push((index, s.t, s.rate, s.paid));
            if ctx.ordinary.is_none() {
                orders(tape, s, ctx.shut, out);
                side::jump(tape, s.coin, s.t, s.rate, reference, out);
                side::sale(tape, s.coin, s.t, s.rate, s.paid, out);
            }
        }
        if let Some(ask) = &ctx.ordinary {
            for s in &list {
                if seen.contains(&s.t) {
                    ordinary::day(tape, ask, s.t, s.rate, &times, s.step, &mut out.ordinary);
                }
            }
        }
    }
    Ok(())
}

/// Every coin on the threads.
fn pass(ctx: &Ctx) -> Result<Out> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..ctx.a.threads {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= ctx.coins.len() {
                    break;
                }
                let mut out = Out::default();
                let r = coin(ctx, i, &mut out);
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
    out.fills.sort_by_key(|f| (f.variant, f.k, f.t, f.coin));
    Ok(out)
}

fn write(path: &Path, text: &str) -> Result<()> {
    fs::File::create(path)?.write_all(text.as_bytes())?;
    Ok(())
}

/// Every number of a fill, to the bit.
fn bits(f: &Fill) -> Vec<u64> {
    let int = |x: i64| u64::from_le_bytes(x.to_le_bytes());
    let mut v = vec![
        int(f.price),
        int(f.side),
        int(f.at),
        f.rate.to_bits(),
        f.step_pct.to_bits(),
        f.usd1s.to_bits(),
        f.beyond.to_bits(),
    ];
    for c in f.exits {
        match c {
            Some(c) => v.extend([
                1,
                c.net.to_bits(),
                c.up.to_bits(),
                c.down.to_bits(),
                c.stop.to_bits(),
                u64::from(c.hit),
            ]),
            None => v.push(0),
        }
    }
    v
}

/// The differences of two maps, by key: (in both, equal, the unequal and one-sided ones).
fn differ<K: Ord + Clone + std::fmt::Debug>(
    what: &str,
    store: &BTreeMap<K, Vec<u64>>,
    cuts: &BTreeMap<K, Vec<u64>>,
    list: &mut String,
) -> String {
    let keys: BTreeSet<&K> = store.keys().chain(cuts.keys()).collect();
    let mut equal = 0_usize;
    for key in &keys {
        match (store.get(key), cuts.get(key)) {
            (Some(a), Some(b)) if a == b => equal += 1,
            (a, b) => {
                let at: Vec<usize> = match (a, b) {
                    (Some(a), Some(b)) => (0..a.len().max(b.len()))
                        .filter(|&i| a.get(i) != b.get(i))
                        .collect(),
                    _ => Vec::new(),
                };
                *list += &format!(
                    "{what}\t{key:?}\t{}\t{}\t{at:?}\n",
                    a.is_some(),
                    b.is_some()
                );
            }
        }
    }
    format!(
        "{what}: store {} cuts {} equal to the bit {equal} differing {}",
        store.len(),
        cuts.len(),
        keys.len() - equal
    )
}

/// The gate: `n` coin-days with fills of the open half, drawn by `seed`, cut from the public files and run beside the store.
fn gate(mut ctx: Ctx, n: usize, seed: u64, dir: &Path) -> Result<String> {
    let store = pass(&ctx)?;
    let with_fills: BTreeSet<(usize, i64)> = store
        .fills
        .iter()
        .filter(|f| f.variant == 0)
        .map(|f| (f.coin, f.t.div_euclid(DAY_MS)))
        .collect();
    let mut drawn: Vec<(usize, i64)> = with_fills.iter().copied().collect();
    let mut rng = cells::Rng(seed.max(1));
    for i in 0..drawn.len() {
        let j = i + rng.below(drawn.len() - i);
        drawn.swap(i, j);
    }
    drawn.truncate(n);
    let chosen: BTreeSet<(usize, i64)> = drawn.into_iter().collect();
    let name = |i: usize| ctx.coins.get(i).map(|c| c.0.clone()).unwrap_or_default();
    let mut stamps: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for &(c, t, ..) in &store.stamps {
        if chosen.contains(&(c, t.div_euclid(DAY_MS))) {
            stamps.entry(name(c)).or_default().push(t);
        }
    }
    let mut report = format!(
        "coin-days with fills {}, drawn {} by seed {seed}\n",
        with_fills.len(),
        chosen.len()
    );
    let mut bytes = 0;
    for ((coin, day), mut want) in cut::wanted(&stamps) {
        // of a shut day before an open one only the price the order is measured from
        if !open_day(day) {
            let tail = (day + 1) * DAY_MS - 2 * MIN_MS;
            want.spans.retain(|s| s.0 >= tail);
        }
        match cut::stream(&coin, day, &want)? {
            Some((c, _)) => bytes += cut::save(&cut::path(dir, &coin, day), &c)?,
            None => report += &format!("no public file: {coin} day {day}\n"),
        }
    }
    report += &format!("cuts written {bytes} bytes\n");
    ctx.source = Source::Cuts(dir.to_path_buf());
    ctx.only = Some(chosen.clone());
    let cuts = pass(&ctx)?;
    let of = |o: &Out| {
        let fills: BTreeMap<(usize, usize, usize, i64), Vec<u64>> = o
            .fills
            .iter()
            .filter(|f| chosen.contains(&(f.coin, f.t.div_euclid(DAY_MS))))
            .map(|f| ((f.variant, f.k, f.coin, f.t), bits(f)))
            .collect();
        let sales: BTreeMap<(usize, i64), Vec<u64>> = o
            .sales
            .iter()
            .filter(|s| chosen.contains(&(s.coin, s.t.div_euclid(DAY_MS))))
            .map(|s| ((s.coin, s.t), s.never.iter().map(|x| x.to_bits()).collect()))
            .collect();
        let jumps: BTreeMap<(usize, i64), Vec<u64>> = o
            .moments
            .iter()
            .filter(|j| chosen.contains(&(j.coin, j.t.div_euclid(DAY_MS))))
            .map(|j| {
                let at =
                    j.at.map_or(u64::MAX, |x| u64::from_le_bytes(x.to_le_bytes()));
                ((j.coin, j.t), vec![at])
            })
            .collect();
        (fills, sales, jumps)
    };
    let (a, b) = (of(&store), of(&cuts));
    let mut list = String::from("what\tkey\tin_store\tin_cuts\tfields\n");
    for line in [
        differ("fills (variant, k, coin, stamp)", &a.0, &b.0, &mut list),
        differ("sales (coin, stamp)", &a.1, &b.1, &mut list),
        differ("jumps (coin, stamp)", &a.2, &b.2, &mut list),
    ] {
        report += &line;
        report.push('\n');
    }
    for (i, (coin, _)) in ctx.coins.iter().enumerate() {
        list +=
            &format!("coin\t{i}\t{coin}\n").repeat(usize::from(chosen.iter().any(|c| c.0 == i)));
    }
    write(&ctx.a.out.join("gate.tsv"), &list)?;
    write(&ctx.a.out.join("gate.txt"), &report)?;
    Ok(report)
}

/// The days the sample spans, for the account by month.
fn span(list: &shut::List) -> f64 {
    let days: Vec<i64> = list
        .values()
        .flat_map(|m| m.keys())
        .map(|t| t.div_euclid(DAY_MS))
        .collect();
    let mut span = 0.0;
    if days.iter().any(|&d| d < super::D0) {
        span += 365.0;
    }
    if days.iter().any(|&d| d >= super::D0 && !open_day(d)) {
        span += 39.0;
    }
    if days.iter().any(|&d| open_day(d)) {
        span += OPEN_DAYS;
    }
    span
}

fn registration(s: Option<&str>) -> Result<bool> {
    let Some(s) = s else {
        return Ok(false);
    };
    let number = s.strip_prefix("PS-").unwrap_or("");
    anyhow::ensure!(
        !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()),
        "--prereg takes the page's registration, PS-<number>"
    );
    Ok(true)
}

pub fn run(a: &Args) -> Result<String> {
    let list = a.list.as_deref().map(shut::read_list).transpose()?;
    let all: Rates = match &list {
        Some(list) => list
            .iter()
            .map(|(c, m)| {
                (
                    c.clone(),
                    m.iter().map(|(&t, &(_, paid, _))| (t, paid)).collect(),
                )
            })
            .collect(),
        None => rates(&a.rates)?,
    };
    let source = match (&a.cuts, a.gate) {
        (Some(dir), None) => Source::Cuts(dir.clone()),
        _ => Source::Store(a.store.clone()),
    };
    anyhow::ensure!(
        !(a.cuts.is_some() && a.ordinary.is_some()),
        "the ordinary overshoot needs whole days, the cuts hold minutes"
    );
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
        source,
        list: list.as_ref(),
        only: None,
        shut: registration(a.prereg.as_deref())?,
    };
    fs::create_dir_all(&a.out)?;
    if let Some(n) = a.gate {
        let dir = a.cuts.as_deref().context("--gate needs --cuts")?;
        return gate(ctx, n, a.seed, dir);
    }
    let out = pass(&ctx)?;
    if ctx.ordinary.is_some() {
        let text = ordinary::table(&out.ordinary);
        write(&a.out.join("ordinary.tsv"), &text)?;
        return Ok(text);
    }
    let names: Vec<&str> = ctx.coins.iter().map(|c| c.0.as_str()).collect();
    // the days of the weeks of October - 18 December are 79: 40 open, 39 shut
    let own = if ctx.shut { 39.0 } else { OPEN_DAYS };
    cells::write(a, &out, &names, list.as_ref().map_or(own, span))?;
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
    if a.trade {
        let text = trade::write(&a.out, &out, &names)?;
        return Ok(format!("{text}drops {}\n", out.drops.len()));
    }
    Ok(format!(
        "stamps {} fills (main) {} drops {}",
        out.stamps.len(),
        out.fills.iter().filter(|f| f.variant == 0).count(),
        out.drops.len()
    ))
}
