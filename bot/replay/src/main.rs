//! `alpha-bot-replay engine | run | market | diff | prints | live | made`. `--live` opens the dry run's own days.
//!
//! - `engine --day D.. --grid N --store S --sends F --lots F --orders F.. [--refused F..] --out T`
//! - `run    --day D --grid N --store S [--books B..] [--refused F..] [--threads N] [--core stub] [--walk whole] --out T`: a `Bot` a coin, over the tape
//! - `market --day D --grid N --store S [--threads N]`: one `Bot` for all coins on one core, its speed
//! - `diff   --engine T.. --bot T.. [--lots only]`: `--lots` keeps the sends that filled
//! - `prints --day D --store S --coin C --from MS --to MS`
//! - `live   --day D --sends F --events F.. --replay T [--engine T] [--count F]`: the dry run's sends beside a backtest's
//! - `made   --day D --replay T --drop N --spoil N --hour H --out DIR`: a record made from a table, spoiled in three places

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use alpha::wickwalk::tape::DAY_MS;
use alpha_bot::coin::Rules;
use alpha_bot::main_loop::{Bot, Settings};
use alpha_bot::sim::{NoBook, Road, Sim};
use alpha_bot::types::{Coin, Print, Side, E8};
use alpha_bot_replay::drive::{run as run_loop, Meta, Watch};
use alpha_bot_replay::rows::{self, Row, RowKind};
use alpha_bot_replay::tape::{self, Books, CoinDay, StoreDepth};
use alpha_bot_replay::{engine, live, Core, Stub};
use anyhow::{anyhow, bail, ensure, Context, Result};

type Flags = HashMap<String, Vec<String>>;

fn flags(args: impl Iterator<Item = String>) -> Result<Flags> {
    let mut out = Flags::new();
    let mut name = None;
    for a in args {
        if let Some(n) = a.strip_prefix("--") {
            out.entry(n.to_string()).or_default();
            name = Some(n.to_string());
        } else {
            let n = name.clone().with_context(|| format!("stray {a}"))?;
            out.entry(n).or_default().push(a);
        }
    }
    Ok(out)
}

fn many<'a>(f: &'a Flags, name: &str) -> &'a [String] {
    f.get(name).map_or(&[], Vec::as_slice)
}

fn one<'a>(f: &'a Flags, name: &str) -> Result<&'a str> {
    match many(f, name) {
        [v] => Ok(v),
        v => bail!("--{name}: one value, got {}", v.len()),
    }
}

fn texts(paths: &[String]) -> Result<Vec<String>> {
    paths
        .iter()
        .map(|p| std::fs::read_to_string(p).with_context(|| p.clone()))
        .collect()
}

fn table(paths: &[String]) -> Result<Vec<Row>> {
    let mut all = Vec::new();
    for t in texts(paths)? {
        all.extend(rows::read(&t)?);
    }
    Ok(all)
}

fn write(f: &Flags, rows: &[Row]) -> Result<()> {
    std::fs::write(one(f, "out")?, rows::write(rows))?;
    println!("rows: {}", rows.len());
    Ok(())
}

fn days(f: &Flags) -> Result<Vec<i64>> {
    let live = f.contains_key("live");
    many(f, "day")
        .iter()
        .map(|d| tape::day_of(d, live))
        .collect()
}

fn engine_side(f: &Flags) -> Result<()> {
    let t = engine::build(&engine::Args {
        days: days(f)?,
        grid: one(f, "grid")?.parse()?,
        store: one(f, "store")?.into(),
        sends: std::fs::read_to_string(one(f, "sends")?)?,
        lots: std::fs::read_to_string(one(f, "lots")?)?,
        orders: texts(many(f, "orders"))?,
        refused: texts(many(f, "refused"))?,
    })?;
    println!(
        "refusals of coins the store does not hold: {}",
        t.refused_outside
    );
    write(f, &t.rows)
}

struct Job<'a> {
    store: &'a Path,
    books: &'a [PathBuf],
    day: i64,
    grid: u32,
    stub: bool,
    as_engine: bool,
}

/// The grid's bar start past the quarter second (spec 0.4).
fn bar_off(grid: u32) -> Result<i64> {
    Ok(match grid {
        0 => 125,
        250 => 187,
        500 => 0,
        750 => 62,
        g => bail!("no grid {g}"),
    })
}

/// Version 4 as the comparison reads it: the full size rule, x1, no brake (a deposit no fall reaches), no silence.
fn settings(grid: u32) -> Result<Settings> {
    let mut set = Settings {
        bar_off_ms: bar_off(grid)?,
        silence_ms: None,
        sticks: false,
        ..Settings::default()
    };
    set.size.deposit = i64::MAX / 4;
    Ok(set)
}

/// The exchange's file is not held for past days: the price tick is the 80 % step, as the engine rounds (16A.2 is so not tried), the
/// quantity step is read from the prints, the smallest order 5 $.
fn rules(d: &CoinDay) -> Rules {
    let step80 = d.whole.then_some(d.step);
    Rules::new(d.step, d.lot, 5 * E8, true, false, step80)
}

/// (rows, prints, market exits priced by the print, book moments not held, book reads failed)
type Done = (Vec<Row>, [usize; 4]);

fn coin(job: &Job<'_>, sym: &str, refused: &[(bool, i64)]) -> Result<Option<Done>> {
    let id = Coin(0);
    let Some(d) = tape::load(job.store, sym, id, job.day) else {
        return Ok(None);
    };
    let list = refused
        .iter()
        .map(|&(long, ms)| (id, if long { Side::Long } else { Side::Short }, ms))
        .collect();
    let mut book = Books::new(job.books.to_vec(), sym);
    book.as_engine = job.as_engine;
    let mut sim = Sim::new(Road::default(), book, list);
    let meta = [Meta {
        coin: sym.to_string(),
        step: d.step,
        lot: d.lot,
    }];
    let start = job.day * DAY_MS;
    let day = start..start + DAY_MS;
    let mut depth_counts = (0, 0);
    let rows = if job.stub {
        run_loop(&mut Stub, &mut sim, job.grid, &meta, &d.prints, day, None)?
    } else {
        let depth = StoreDepth(Books::new(job.books.to_vec(), sym));
        let mut bot = Bot::with_depth(settings(job.grid)?, &[rules(&d)], depth);
        let rows = run_loop(&mut bot, &mut sim, job.grid, &meta, &d.prints, day, None)?;
        depth_counts = (bot.depth().0.absent, bot.depth().0.failed);
        rows
    };
    Ok(Some((
        rows,
        [
            d.prints.len(),
            sim.stood_in().len(),
            sim.book.absent + depth_counts.0,
            sim.book.failed + depth_counts.1,
        ],
    )))
}

fn refusals(f: &Flags) -> Result<HashMap<String, Vec<(bool, i64)>>> {
    let mut refused: HashMap<String, Vec<(bool, i64)>> = HashMap::new();
    for (coin, long, ms) in engine::refused(&texts(many(f, "refused"))?)?.into_keys() {
        refused.entry(coin).or_default().push((long, ms));
    }
    Ok(refused)
}

fn threads(f: &Flags) -> Result<usize> {
    Ok(many(f, "threads")
        .first()
        .map_or(Ok(4), |t| t.parse::<usize>())?
        .max(1))
}

/// `work` over the items on a few threads, the results in the order of the items.
fn spread<T: Send>(
    n: usize,
    threads: usize,
    work: impl Fn(usize) -> Result<T> + Sync,
) -> Result<Vec<T>> {
    let next = AtomicUsize::new(0);
    let parts: Vec<Result<Vec<(usize, T)>>> = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= n {
                            return Ok(out);
                        }
                        out.push((i, work(i)?));
                    }
                })
            })
            .collect();
        running
            .into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or_else(|_| Err(anyhow!("a coin's thread died")))
            })
            .collect()
    });
    let mut all = Vec::with_capacity(n);
    for part in parts {
        all.extend(part?);
    }
    all.sort_by_key(|x| x.0);
    Ok(all.into_iter().map(|x| x.1).collect())
}

fn run(f: &Flags) -> Result<()> {
    let [day] = days(f)?[..] else {
        bail!("--day: one day a run");
    };
    let store = PathBuf::from(one(f, "store")?);
    let books: Vec<PathBuf> = many(f, "books").iter().map(PathBuf::from).collect();
    let job = Job {
        store: &store,
        books: &books,
        day,
        grid: one(f, "grid")?.parse()?,
        stub: many(f, "core").first().is_some_and(|c| c == "stub"),
        as_engine: many(f, "walk").first().is_some_and(|c| c == "whole"),
    };
    let refused = refusals(f)?;
    let coins = tape::coins(&store)?;
    let done = spread(coins.len(), threads(f)?, |i| {
        let Some(sym) = coins.get(i) else {
            bail!("no coin {i}");
        };
        let list = refused.get(sym).map_or(&[][..], Vec::as_slice);
        coin(&job, sym, list)
    })?;
    let mut all = Vec::new();
    let (mut n, mut sum) = (0, [0usize; 4]);
    for (rows, counts) in done.into_iter().flatten() {
        all.extend(rows);
        n += 1;
        sum.iter_mut().zip(counts).for_each(|(a, b)| *a += b);
    }
    ensure!(n > 0, "no coin has a print of that day");
    all.sort_by(|a, b| (&a.coin, a.ms).cmp(&(&b.coin, b.ms)));
    let [prints, stood, absent, failed] = sum;
    println!(
        "coins: {n}, prints: {prints}, exits without a book: {stood}, book moments not held: {absent}, book reads failed: {failed}"
    );
    write(f, &all)
}

/// The whole market of a day through one loop on one core, in the order of time: how fast it goes, and the hardest second.
fn market(f: &Flags) -> Result<()> {
    let [day] = days(f)?[..] else {
        bail!("--day: one day a run");
    };
    let store = PathBuf::from(one(f, "store")?);
    let grid: u32 = one(f, "grid")?.parse()?;
    let coins = tape::coins(&store)?;
    let loaded = spread(coins.len(), threads(f)?, |i| {
        let id = Coin(u16::try_from(i)?);
        Ok(coins
            .get(i)
            .and_then(|sym| tape::load(&store, sym, id, day)))
    })?;
    let mut metas = Vec::new();
    let mut rule = Vec::new();
    let mut prints = Vec::new();
    for (sym, d) in coins.iter().zip(loaded).filter_map(|(s, d)| Some((s, d?))) {
        let id = Coin(u16::try_from(metas.len())?);
        metas.push(Meta {
            coin: sym.clone(),
            step: d.step,
            lot: d.lot,
        });
        rule.push(rules(&d));
        prints.extend(d.prints.into_iter().map(|p| Print { coin: id, ..p }));
    }
    prints.sort_by_key(|p| p.t_ms);
    let start = day * DAY_MS;
    let (warm, main) = prints.split_at(prints.partition_point(|p| p.t_ms < start));
    let mut walls = Vec::new();
    for stub in [true, false] {
        let mut sim = Sim::new(Road::default(), NoBook, Vec::new());
        let mut watch = Watch::default();
        let mut bot = Bot::new(settings(grid)?, &rule);
        let core: &mut dyn Core = if stub { &mut Stub } else { &mut bot };
        // The warm-up is part of the run and outside the figures: the watch is read from midnight.
        let begun = Instant::now();
        let rows = run_loop(
            core,
            &mut sim,
            grid,
            &metas,
            &prints,
            start..start + DAY_MS,
            Some(&mut watch),
        )?;
        let whole = begun.elapsed();
        let day_seconds: Vec<_> = watch
            .seconds
            .iter()
            .filter(|s| s.0 >= start / 1_000)
            .collect();
        let events: u64 = day_seconds.iter().map(|s| s.1).sum();
        let wall: Duration = day_seconds.iter().map(|s| s.2).sum();
        let busiest = day_seconds
            .iter()
            .max_by_key(|s| s.2)
            .context("no second")?;
        let most = day_seconds
            .iter()
            .max_by_key(|s| s.1)
            .context("no second")?;
        println!(
            "{}: coins {}, prints {} ({} warm-up), events of the day {events}, wall of the day {:.2} s ({:.0} events/s), whole run {:.2} s",
            if stub { "tape and exchange only" } else { "the loop" },
            metas.len(),
            main.len(),
            warm.len(),
            wall.as_secs_f64(),
            rate(events, wall),
            whole.as_secs_f64(),
        );
        println!(
            "  busiest second by work {}: {} events in {:.2} ms of 1000; by events {}: {} in {:.2} ms; sends of the day {}",
            busiest.0,
            busiest.1,
            busiest.2.as_secs_f64() * 1e3,
            most.0,
            most.1,
            most.2.as_secs_f64() * 1e3,
            rows.iter().filter(|r| r.kind == RowKind::Send).count(),
        );
        walls.push(wall);
    }
    if let [tape_only, with_bot] = walls[..] {
        println!(
            "the bot alone, by difference: {:.2} s of the day",
            with_bot.saturating_sub(tape_only).as_secs_f64()
        );
    }
    Ok(())
}

#[allow(clippy::cast_precision_loss, reason = "a count of events")]
fn rate(events: u64, wall: Duration) -> f64 {
    events as f64 / wall.as_secs_f64().max(1e-9)
}

/// The tape of one coin between two ms: how a difference is read to the print.
fn prints(f: &Flags) -> Result<()> {
    let [day] = days(f)?[..] else {
        bail!("--day: one day a run");
    };
    let store = PathBuf::from(one(f, "store")?);
    let coin = one(f, "coin")?;
    let (from, to): (i64, i64) = (one(f, "from")?.parse()?, one(f, "to")?.parse()?);
    let found = tape::load(&store, coin, Coin(0), day).context("no such coin or day")?;
    println!(
        "step {} lot {}",
        rows::fixed(found.step),
        rows::fixed(found.lot)
    );
    for p in found
        .prints
        .iter()
        .filter(|p| (from..=to).contains(&p.t_ms))
    {
        let taker = if p.taker_buy { "buy" } else { "sell" };
        println!(
            "{} {} {} {taker}",
            p.t_ms,
            rows::fixed(p.px),
            rows::fixed(p.qty)
        );
    }
    Ok(())
}

/// The dry run's sends of a day beside our replay's and the engine's; the day's lines of the running total.
fn live_day(f: &Flags) -> Result<()> {
    let date = one(f, "day")?;
    let day = tape::day_of(date, true)?;
    let mut record = live::Record::read(&texts(many(f, "sends"))?, &texts(many(f, "events"))?)?;
    record.sends.retain(|s| s.ms.div_euclid(DAY_MS) == day);
    let (minutes, starts) = record.ran(day);
    println!("record of {date}: the program ran {minutes} of 1440 minutes, {starts} starts");
    let ours = table(many(f, "replay"))?;
    let mut counts = Vec::new();
    let mut say = |name: &str, out: live::Outcome| {
        print!("{}", out.text(name));
        counts.push(out.count(date, name));
    };
    say("replay", live::compare(&ours, None, &record));
    if f.contains_key("engine") {
        let engine = table(many(f, "engine"))?;
        say("engine", live::compare(&engine, Some(&ours), &record));
    }
    let Some(path) = many(f, "count").first() else {
        return Ok(());
    };
    // A day counted again replaces its lines.
    let old = std::fs::read_to_string(path).unwrap_or_default();
    let mut kept: Vec<String> = old
        .lines()
        .skip(1)
        .filter(|l| l.split('\t').next() != Some(date))
        .map(str::to_string)
        .collect();
    kept.extend(counts);
    kept.sort();
    let text = format!("{}\n{}\n", live::COUNT_HEAD, kept.join("\n"));
    std::fs::write(path, text).with_context(|| path.clone())
}

fn made(f: &Flags) -> Result<()> {
    let date = one(f, "day")?;
    let harm = live::Harm {
        drop: one(f, "drop")?.parse()?,
        spoil: one(f, "spoil")?.parse()?,
        hour: one(f, "hour")?.parse()?,
    };
    let (sends, events) = live::made(&table(many(f, "replay"))?, tape::day_of(date, true)?, harm);
    let dir = Path::new(one(f, "out")?);
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join(format!("sends-{date}.tsv")), sends)?;
    std::fs::write(dir.join(format!("events-{date}.log")), events)?;
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let cmd = args
        .next()
        .context("engine | run | market | diff | prints | live | made")?;
    let f = flags(args)?;
    match cmd.as_str() {
        "engine" => engine_side(&f),
        "run" => run(&f),
        "market" => market(&f),
        "prints" => prints(&f),
        "diff" => {
            let (mut engine, mut bot) = (table(many(&f, "engine"))?, table(many(&f, "bot"))?);
            if f.contains_key("lots") {
                (engine, bot) = rows::filled_only(&engine, &bot);
            }
            let report = rows::diff(&engine, &bot)?;
            print!("{}", report.text());
            Ok(())
        }
        "live" => live_day(&f),
        "made" => made(&f),
        other => bail!("{other}: engine | run | market | diff | prints | live | made"),
    }
}
