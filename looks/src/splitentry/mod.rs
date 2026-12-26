//! TK-1125 / H-588 (`kb/task/TK-1125/split-entry.md`): the entry at the tip of the stick as three or five limits, the print-only mark
//! of H-587 saying when. Seen days only (1.10 - 18.12.2026). `alpha-look split-entry --out <dir>`: the gate (one limit = live), then
//! every row from one pass over live's stored orders, then the counts of resting levels in the raw minutes of 2 - 10 November.

mod book;
mod engine;
pub(crate) mod sim;
mod tables;
#[cfg(test)]
mod tests;
mod wait;

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use alpha::wickentry::book::tsv;
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{ensure, Context, Result};

use sim::{Got, Print, Stops};

pub const DAY_MS: i64 = 86_400_000;
/// 18.12.2026, the last seen day: nothing after it is read.
const LAST_DAY: i64 = 20_805;
/// The mark's border (H-587): under it the price is not done.
pub const BORDER: f64 = 0.244;
/// The rows of one send, in this order: live; the ladders with a common stop (N = 3, 5); with own stops; each at 5 $ of risk and at
/// live's total size.
pub const ROWS: usize = 9;

#[derive(clap::Args)]
pub struct Args {
    /// every entry order of the live cell (`exit-ahead --stage orders`)
    #[arg(long, default_value = "/data/tk1125/exit-ahead/out/orders.tsv")]
    orders: PathBuf,
    /// `p0` .. `p750` with `blow-orders.tsv`
    #[arg(long, default_value = "/data/tk1125/exit-ahead/in/x1")]
    runs: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    tape: PathBuf,
    /// the raw minutes of 2 - 10 November
    #[arg(long, default_value = "/dev/shm/tk1125-tardis")]
    minutes: PathBuf,
    #[arg(long)]
    out: PathBuf,
    /// H-590: the engine run's `p0` .. `p750` (cells 1504 and 6001); the gate of its held sends is written beside the rest
    #[arg(long)]
    engine: Option<PathBuf>,
    #[arg(long, default_value_t = 8)]
    threads: usize,
}

/// A send and what every row made of it.
pub struct Lot {
    pub grid: u8,
    pub month: String,
    pub coin: String,
    pub sd: f64,
    pub ts: i64,
    pub fine: bool,
    pub mark: Option<f64>,
    pub got: [Got; ROWS],
    /// an order 1 % beyond the extreme would fill: the blow went on
    pub went_on: bool,
    /// two parts on one price step, for N = 3 and N = 5
    pub merged: [bool; 2],
    /// places at or beyond the stop, not sent
    pub beyond: u8,
    /// the smallest order sent over all ladders, $
    pub least_usd: f64,
    /// for the book counts: the extreme, the stop distance, the step
    pub send: sim::Send,
    /// H-589: W, W-all, L4, every send 4 ms later, W at a print only
    pub rows: [Got; wait::ROWS],
    pub wait: wait::Info,
}

impl Lot {
    pub fn low(&self) -> bool {
        self.mark.is_some_and(|m| m < BORDER)
    }

    pub fn day(&self) -> i64 {
        self.ts.div_euclid(DAY_MS)
    }
}

struct Order {
    grid: u8,
    month: String,
    coin: String,
    sd: i8,
    ts: i64,
    price: String,
    step: f64,
    max1s: f64,
    fine: bool,
}

/// The order's own blow: its start and the price before it (x1e8).
#[derive(Clone, Copy)]
struct Blow {
    t0: i64,
    ref_p: i64,
}

type Blows = HashMap<(u8, String, i8, i64), Blow>;

pub fn e8(s: &str) -> Option<i64> {
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    let mut v = int.parse::<i64>().ok()?.checked_mul(100_000_000)?;
    let mut scale = 10_000_000_i64;
    for c in frac.chars() {
        v += i64::from(c.to_digit(10)?) * scale;
        scale /= 10;
    }
    Some(v)
}

fn orders(path: &Path) -> Result<Vec<Order>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "grid", "month", "coin", "sd", "t_send", "price", "step", "max1s", "fine",
        ],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [grid, month, coin, sd, ts, price, step, max1s, fine] = tsv::fields(&line, &at)?;
        let ts: i64 = tsv::parse(ts)?;
        if coin == "LYNUSDT" || ts.div_euclid(DAY_MS) > LAST_DAY {
            continue;
        }
        out.push(Order {
            grid: u8::try_from(tsv::parse::<u32>(grid)? / 250)?,
            month: month.to_string(),
            coin: coin.to_string(),
            sd: tsv::parse(sd)?,
            ts,
            price: price.to_string(),
            step: tsv::parse(step)?,
            max1s: tsv::parse(max1s)?,
            fine: fine == "1",
        });
    }
    Ok(out)
}

fn blows(runs: &Path) -> Result<Blows> {
    let mut out = HashMap::new();
    for grid in 0..4_u8 {
        let file = runs
            .join(format!("p{}", u32::from(grid) * 250))
            .join("blow-orders.tsv");
        let (head, lines) = tsv::open(&file)?;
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
                    grid,
                    coin.to_string(),
                    tsv::parse::<i8>(sd)?.signum(),
                    tsv::parse(ts)?,
                ),
                Blow {
                    t0: tsv::parse(t0)?,
                    ref_p: e8(ref_p).context("ref_price")?,
                },
            );
        }
    }
    Ok(out)
}

/// H-587: the return of the print known 4 ms before the send, from the farthest print the stick had reached by then, over the return
/// of the send's print. `d` is the stick's direction. None: the last print is at or beyond our price, or no print 4 ms before.
pub fn mark(prints: &[Print], d: i64, t0: i64, ref_p: i64, ext: i64, ts: i64) -> Option<f64> {
    let called = prints.iter().take_while(|x| x.t <= ts).last()?;
    let (ret, way) = (d * (ext - called.p8), d * (ext - ref_p));
    if ret <= 0 || way <= 0 {
        return None;
    }
    let mut seen = prints
        .iter()
        .skip_while(|x| x.t < t0 - 1_000)
        .take_while(|x| x.t <= ts - 4)
        .map(|x| d * x.p8)
        .peekable();
    seen.peek()?;
    let (far, last) = seen.fold((i64::MIN, 0), |(far, _), v| (far.max(v), v));
    Some(f64_from_i64(far - last) / f64_from_i64(ret))
}

fn one(o: &Order, blow: Option<&Blow>, x: &[Print]) -> Result<Lot> {
    let e8_price = e8(&o.price).context("price")?;
    let send = sim::Send {
        sd: f64::from(o.sd),
        ts: o.ts,
        e: tsv::parse(&o.price)?,
        d: (o.max1s / 4.0).clamp(0.3, 5.0) / 100.0,
        step: o.step,
        flight: 4,
    };
    // the mark is read over the same prints as H-587: from 62 s before the send
    let near = x
        .get(x.partition_point(|p| p.t < o.ts - 62_000)..)
        .unwrap_or(x);
    let mark = blow.and_then(|b| mark(near, -i64::from(o.sd), b.t0, b.ref_p, e8_price, o.ts));
    let mut got = [Got::NoFill; ROWS];
    let mut merged = [false; 2];
    let (mut beyond, mut least_usd) = (0, f64::MAX);
    let ladders = [
        (1_u8, Stops::Common),
        (3, Stops::Common),
        (5, Stops::Common),
        (3, Stops::Own),
        (5, Stops::Own),
    ];
    let mut slot = got.iter_mut();
    for (n, stops) in ladders {
        let (mut parts, two_in_one, not_sent) = sim::places(&send, n);
        if stops == Stops::Common && n > 1 {
            if let Some(m) = merged.get_mut(usize::from(n == 5)) {
                *m = two_in_one;
            }
            beyond += not_sent;
        }
        // one limit is live's own: its two sizes are one
        for live_total in [false, true] {
            if n == 1 && live_total {
                continue;
            }
            sim::size(&send, stops, &mut parts, live_total);
            if n > 1 {
                least_usd = parts.iter().map(|p| p.usd).fold(least_usd, f64::min);
            }
            if let Some(g) = slot.next() {
                *g = sim::play(x, &send, stops, &parts);
            }
        }
    }
    let (rows, info) = wait::one(
        x,
        &send,
        got.first().copied().unwrap_or(Got::NoFill),
        mark,
        blow.map(|b| b.t0),
        e8_price,
        o.max1s,
    );
    Ok(Lot {
        rows,
        wait: info,
        grid: o.grid,
        month: o.month.clone(),
        coin: o.coin.clone(),
        sd: send.sd,
        ts: o.ts,
        fine: o.fine,
        mark,
        got,
        went_on: sim::fill(x, &send, send.e * (1.0 - send.sd * 0.01)).is_some(),
        merged,
        beyond,
        least_usd,
        send,
    })
}

/// The prints around a send; `t0` (its blow) moves the start back for the move and the mark of a long wave.
fn prints(tape: &mut CoinTape, ts: i64, t0: Option<i64>) -> Vec<Print> {
    let end = (ts.div_euclid(DAY_MS) + 1) * DAY_MS;
    let from = t0.map_or(ts - 62_000, |t0| (t0 - 30_000).min(ts - 62_000));
    let (s, _, bm) = tape.slice_usd_bm(from, (ts + 600_000).min(end), ts);
    s.t.iter()
        .zip(&s.pe8)
        .zip(&bm)
        .map(|((&t, &p8), &bm)| Print {
            t,
            p: f64_from_i64(p8) / 1e8,
            p8,
            bm,
        })
        .collect()
}

fn lots(a: &Args) -> Result<Vec<Lot>> {
    let blows = blows(&a.runs)?;
    let mut jobs: BTreeMap<(String, i64), Vec<Order>> = BTreeMap::new();
    for o in orders(&a.orders)? {
        jobs.entry((o.coin.clone(), o.ts.div_euclid(DAY_MS)))
            .or_default()
            .push(o);
    }
    let jobs: Vec<((String, i64), Vec<Order>)> = jobs.into_iter().collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Result<Lot>>> = Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..a.threads.max(1) {
            sc.spawn(|| loop {
                let Some(((coin, _), orders)) = jobs.get(next.fetch_add(1, Ordering::Relaxed))
                else {
                    break;
                };
                let mut tape = CoinTape::with_last_day(&a.tape, coin, LAST_DAY);
                let mut tapes: Vec<Vec<Print>> = Vec::with_capacity(orders.len());
                let mut got: Vec<Result<Lot>> = orders
                    .iter()
                    .map(|o| {
                        let key = (o.grid, o.coin.clone(), o.sd, o.ts);
                        let blow = blows.get(&key);
                        let x = prints(&mut tape, o.ts, blow.map(|b| b.t0));
                        let lot = one(o, blow, &x);
                        tapes.push(x);
                        lot
                    })
                    .collect();
                for grid in 0..4_u8 {
                    let mut group: Vec<(&[Print], &mut Lot)> = tapes
                        .iter()
                        .zip(got.iter_mut())
                        .filter_map(|(x, l)| l.as_mut().ok().map(|l| (x.as_slice(), l)))
                        .filter(|(_, l)| l.grid == grid)
                        .collect();
                    group.sort_by_key(|(_, l)| l.ts);
                    wait::draws_of(&mut group);
                }
                if let Ok(mut done) = done.lock() {
                    done.extend(got);
                }
            });
        }
    });
    let done = done.into_inner().ok().context("a thread died")?;
    let mut out = done.into_iter().collect::<Result<Vec<_>>>()?;
    out.sort_by(|a, b| (a.ts, &a.coin, a.grid).cmp(&(b.ts, &b.coin, b.grid)));
    wait::once_a_stick(&mut out);
    Ok(out)
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let lots = lots(a)?;
    let (n, usd) = tables::live(&lots);
    let gate = format!(
        "gate: one limit = live, fine step: {n:.2} lots and {usd:.2} $ a grid (wanted 405 and 911); sends {}\n",
        lots.len()
    );
    std::fs::write(a.out.join("gate.txt"), &gate)?;
    print!("{gate}");
    ensure!(
        (n - 405.0).abs() < 0.5 && (usd - 911.0).abs() < 0.5,
        "the gate is red: no other row is printed"
    );
    tables::write(&lots, &a.out)?;
    book::write(&lots, &a.minutes, &a.out, a.threads)?;
    wait::write(&lots, &a.out)?;
    if let Some(runs) = &a.engine {
        std::fs::write(
            a.out.join("wait-engine-gate.md"),
            engine::gate(&lots, runs)?,
        )?;
    }
    Ok(())
}
