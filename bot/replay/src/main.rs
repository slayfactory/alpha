//! `alpha-bot-replay engine | run | market | diff | prints | live | start | total | made | spoil | sticks | road | dummies`. A day from 31 December on is closed: `run`
//! and `engine` take one only with `--live` and the date in `TK1129_DRY_DAY` (`day.sh` sets it for its own call), grid 0, no $.
//!
//! - `engine --day D.. --grid N --store S --sends F --lots F --orders F.. [--refused F..] --out T`
//! - `run    --day D --grid N --store S [--books B..] [--refused F..] [--threads N] [--core stub] [--walk whole] --out T`: a `Bot` a coin, over the tape
//! - `market --day D --grid N --store S [--threads N]`: one `Bot` for all coins on one core, its speed
//! - `diff   --engine T.. --bot T.. [--lots only] [--store S [--books B..]] [--money no]`: `--lots` keeps the sends that filled; without a store
//!   the names that are held to the tape are not given; with the replay's book stores a market exit is priced again, exactly
//! - `prints --day D --store S --coin C --from MS --to MS`
//! - `live   --day D --sends F.. --events F.. --store S [--books B..] --replay T [--engine T] [--rows F..] [--archive F..] [--money [--order-usd N]]
//!   [--count F --builds F]`: the dry run's record beside our replay and the engine
//! - `start  --count F --at MS --build SHA --why ..`: the count begins anew; the old lines stay, closed by the reason
//! - `total  --count F --builds F`: the sends that count toward the 100 of step (a)
//! - `made   --day D --replay T --drop N --spoil N --hour H --out DIR`: a record made from a table, spoiled in three places
//! - `sticks --events F.. --way-ms X --offset-ms Y [--not-c N|N:Long|N:Short ..] [--busy N]`: the share of the noted 3 - 5 % sticks an order
//!   would have reached at 5 ms or later; Y is what is LEFT of the clock's error (the log's stamps already carry the measured offset)
//! - `dummies --live DIR --day D [--orders F..] [--rtt-ms X]`: the exchange's wait by the day's dummies and real orders
//!   ([`alpha_bot_replay::dummies`])
//! - `road   --live DIR --day D --orders F..`: each live order's road and the exchange's queue ([`alpha_bot_replay::road`])
//! - `spoil  --day D --engine T --bot T --store S [--books B..]`: both comparisons over spoiled copies of the tables, what each kind finds
//! - `quiet  --day D --store S.. --symbols F --blows F --lots F [--why F] --out T`: the living list of coins left out (В-409)

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use alpha::wickwalk::tape::DAY_MS;
use alpha_bot::coin::Rules;
use alpha_bot::main_loop::{Bot, Settings};
use alpha_bot::sim::{NoBook, Road, Sim};
use alpha_bot::types::{Coin, Print, Side, E8};
use alpha_bot_replay::drive::{run as run_loop, Meta, Watch};
use alpha_bot_replay::rows::{self, NoTape, Row, RowKind, Tape};
use alpha_bot_replay::tape::{self, Books, CoinDay, StoreDepth, StoreTape};
use alpha_bot_replay::{
    beside, dummies, engine, live, quiet, road, spoil, sticks, troubles, Core, Stub,
};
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

/// The one closed day the caller has named for this call.
fn opened() -> Option<String> {
    std::env::var("TK1129_DRY_DAY").ok()
}

/// The days of `--day`, and whether one of them is a closed day opened for step (a): then grid 0 alone, no other core, no $.
fn days(f: &Flags) -> Result<(Vec<i64>, bool)> {
    let named = f.contains_key("live").then(opened).flatten();
    let mut dry = false;
    let mut days = Vec::new();
    for d in many(f, "day") {
        days.push(tape::day_of(d, named.as_deref())?);
        dry |= d.as_str() >= tape::CLOSED_FROM;
    }
    ensure!(
        !dry || (one(f, "grid")? == "0" && many(f, "core").is_empty()),
        "a closed day: grid 0 and the bot's core alone"
    );
    Ok((days, dry))
}

fn engine_side(f: &Flags) -> Result<()> {
    let (days, dry) = days(f)?;
    let mut t = engine::build(&engine::Args {
        days,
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
    if dry {
        t.rows.iter_mut().for_each(|r| r.usd = 0);
    }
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

/// The days of `--day`, seen ones alone.
fn seen(f: &Flags) -> Result<Vec<i64>> {
    many(f, "day")
        .iter()
        .map(|d| tape::day_of(d, None))
        .collect()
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
    let (days, dry) = days(f)?;
    let [day] = days[..] else {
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
    if dry {
        all.iter_mut().for_each(|r| r.usd = 0);
    }
    let [prints, stood, absent, failed] = sum;
    println!(
        "coins: {n}, prints: {prints}, exits without a book: {stood}, book moments not held: {absent}, book reads failed: {failed}"
    );
    write(f, &all)
}

/// The whole market of a day through one loop on one core, in the order of time: how fast it goes, and the hardest second.
fn market(f: &Flags) -> Result<()> {
    let [day] = seen(f)?[..] else {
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
    let [day] = seen(f)?[..] else {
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

fn tape_of(f: &Flags) -> Result<Box<dyn Tape>> {
    tape_deaf_to(f, BTreeSet::new())
}

/// The store's tape for a record of a program that did not hear `deaf` that day.
fn tape_deaf_to(f: &Flags, deaf: BTreeSet<String>) -> Result<Box<dyn Tape>> {
    Ok(if f.contains_key("store") {
        let books = many(f, "books").iter().map(PathBuf::from).collect();
        Box::new(StoreTape::new(Path::new(one(f, "store")?), books).deaf_to(deaf))
    } else {
        Box::new(NoTape)
    })
}

/// The dry run's record of a day beside our replay and the engine; the day's lines of the running total.
fn live_day(f: &Flags) -> Result<()> {
    let date = one(f, "day")?;
    let day = tape::day_of(date, opened().as_deref())?;
    let mut record = live::Record::read(
        &texts(many(f, "sends"))?,
        &texts(many(f, "events"))?,
        &texts(many(f, "rows"))?,
    )?;
    for text in texts(many(f, "ticks"))? {
        record.ticks(&text)?;
    }
    for path in many(f, "archive") {
        // `<SYM>-trades-<DATE>.csv` or `<SYM>-aggTrades-<DATE>.csv`
        let name = Path::new(path).file_name().and_then(|n| n.to_str());
        let coin = name
            .and_then(|n| {
                n.split_once("-trades-")
                    .or_else(|| n.split_once("-aggTrades-"))
            })
            .with_context(|| format!("{path}: not <SYM>-trades- or -aggTrades-<DATE>.csv"))?
            .0;
        record.archive(coin, &std::fs::read_to_string(path)?)?;
    }
    record.of_day(day);
    println!(
        "lines of the sends and the events read {}, used {}",
        record.read,
        record.read - record.unused.len()
    );
    let (minutes, starts) = record.ran(day);
    println!("record of {date}: the program ran {minutes} of 1440 minutes, {starts} starts");
    println!(
        "the latest send of the day would have been late by {} ms",
        record.latest(day)
    );
    let money = money(f)?;
    let mut tape = tape_deaf_to(f, record.out_all_day(day))?;
    let ours = table(many(f, "replay"))?;
    let replay = live::compare_replay(&ours, &record, day, tape.as_mut(), money);
    print!("{}", replay.text("replay"));
    print!("{}", record.held_text(day));
    if !record.rows.is_empty() {
        // Step (a) asks of the sends alone: the fills and exits are shown, not counted.
        let report = rows::diff(&ours, &record.rows, tape.as_mut());
        match report {
            Ok(r) => print!(
                "== the live lots' rows beside our replay's, not counted\n{}",
                r.text(false)
            ),
            Err(e) => println!("== the live lots' rows: {e}"),
        }
    }
    if !f.contains_key("engine") {
        return Ok(());
    }
    let rows = table(many(f, "engine"))?;
    let engine = live::compare_engine(&rows, &ours, &record, tape.as_mut(), money);
    print!("{}", engine.text("engine"));
    if !record.rows.is_empty() {
        let today = day * DAY_MS..(day + 1) * DAY_MS;
        let why = beside::reasons(&engine);
        print!("{}", beside::text(&record.rows, &rows, &ours, today, &why));
    }
    let Some(path) = many(f, "count").first() else {
        return Ok(());
    };
    let old = std::fs::read_to_string(path).unwrap_or_default();
    let (from, ..) = live::since(&old).with_context(|| {
        format!("{path}: no start of the count (alpha-bot-replay start --count .. --at MS --build SHA --why ..)")
    })?;
    let lines = live::count_lines(date, from, &record, &engine, &replay);
    let text = live::with_day(&old, date, from, lines);
    std::fs::write(path, &text).with_context(|| path.clone())?;
    print!("{}", live::total(&text, &builds(f)?)?);
    Ok(())
}

/// `troubles --rec DIR [--log FILE]`: the coins that misbehaved in the record.
fn troubles_of(f: &Flags) -> Result<()> {
    let dir = one(f, "rec")?;
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).with_context(|| dir.to_string())? {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let read = [
            "events-",
            "rows-",
            "dummies-",
            "trigger-dummies-",
            "own-stops-",
            "ticks-",
        ];
        if read.iter().any(|p| name.starts_with(p)) {
            let text = std::fs::read_to_string(&path).with_context(|| name.to_string())?;
            files.push((name.to_string(), text));
        }
    }
    files.sort();
    let log = texts(many(f, "log"))?.concat();
    print!("{}", troubles::table(&files, &log)?);
    Ok(())
}

/// `--money` judges the size too; `--order-usd N` = every order is this flat one.
fn money(f: &Flags) -> Result<Option<live::Money>> {
    if !f.contains_key("money") {
        return Ok(None);
    }
    let order_usd = many(f, "order-usd")
        .first()
        .map(|v| v.parse::<i64>().map(|usd| usd * E8))
        .transpose()?;
    Ok(Some(live::Money { order_usd }))
}

fn builds(f: &Flags) -> Result<BTreeSet<String>> {
    let path = one(f, "builds")?;
    let text = std::fs::read_to_string(path).with_context(|| path.to_string())?;
    Ok(live::named_builds(&text))
}

fn start(f: &Flags) -> Result<()> {
    let path = one(f, "count")?;
    let old = std::fs::read_to_string(path).unwrap_or_default();
    let why = many(f, "why").join(" ");
    let text = live::with_start(&old, one(f, "at")?.parse()?, one(f, "build")?, &why)?;
    std::fs::write(path, text).with_context(|| path.to_string())
}

fn total(f: &Flags) -> Result<()> {
    let path = one(f, "count")?;
    let text = std::fs::read_to_string(path).with_context(|| path.to_string())?;
    print!("{}", live::total(&text, &builds(f)?)?);
    Ok(())
}

fn made(f: &Flags) -> Result<()> {
    let date = one(f, "day")?;
    let harm = live::Harm {
        drop: one(f, "drop")?.parse()?,
        spoil: one(f, "spoil")?.parse()?,
        hour: one(f, "hour")?.parse()?,
    };
    let day = tape::day_of(date, opened().as_deref())?;
    let (sends, events, rows) = live::made(&table(many(f, "replay"))?, day, harm);
    let dir = Path::new(one(f, "out")?);
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join(format!("sends-{date}.tsv")), sends)?;
    std::fs::write(dir.join(format!("events-{date}.log")), events)?;
    std::fs::write(dir.join(format!("rows-{date}.tsv")), rows)?;
    Ok(())
}

/// The list is counted on days the study has seen or on any day past: it reads no price and no result of one.
fn quiet_day(f: &Flags) -> Result<()> {
    let symbols = std::fs::read_to_string(one(f, "symbols")?)?;
    let (text, seen) = quiet::count(&quiet::Args {
        day: one(f, "day")?.to_string(),
        stores: many(f, "store").iter().map(PathBuf::from).collect(),
        coins: symbols
            .split([',', '\n', '\r'])
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect(),
        blows: std::fs::read_to_string(one(f, "blows")?)?,
        lots: std::fs::read_to_string(one(f, "lots")?)?,
    })?;
    if f.contains_key("why") {
        std::fs::write(one(f, "why")?, quiet::why(&seen))?;
    }
    // whole or not at all: the bot's machine may read the file while it is written
    let out = PathBuf::from(one(f, "out")?);
    let part = out.with_extension("part");
    std::fs::write(&part, &text)?;
    std::fs::rename(&part, &out)?;
    println!("{}", text.lines().next().unwrap_or_default());
    Ok(())
}

/// The record is the live bot's own, no tape is read: the closed days' rule is not asked.
fn road_day(f: &Flags) -> Result<()> {
    let dir = Path::new(one(f, "live")?);
    let date = one(f, "day")?;
    let read = |p: PathBuf| std::fs::read_to_string(&p).with_context(|| p.display().to_string());
    let sends = read(dir.join(format!("sends-{date}.tsv")))?;
    let events = read(dir.join(format!("events-{date}.log")))?;
    let orders = texts(many(f, "orders"))?.concat();
    let own = read(dir.join(format!("own-stops-{date}.tsv"))).unwrap_or_default();
    print!("{}", road::table(&sends, &events, &orders, &own)?);
    Ok(())
}

/// The day's dummies, and the real orders if given: the record is the live bot's own, as in [`road_day`].
fn dummies_day(f: &Flags) -> Result<()> {
    let dir = Path::new(one(f, "live")?);
    let date = one(f, "day")?;
    let read = |name: String| {
        let p = dir.join(name);
        std::fs::read_to_string(&p).with_context(|| p.display().to_string())
    };
    let triggers = read(format!("trigger-dummies-{date}.tsv")).ok();
    let shots = read(format!("dummies-{date}.tsv"));
    // trigger dummies alone are a day too
    let shots = match shots {
        Err(_) if triggers.is_some() => String::new(),
        shots => shots?,
    };
    // no dummy sent: no prints kept
    let mut prints = read(format!("dummy-prints-{date}.tsv")).unwrap_or_default();
    prints += &read(format!("trigger-prints-{date}.tsv")).unwrap_or_default();
    let orders = texts(many(f, "orders"))?.concat();
    // a real entry's prints lie in sends-: without them its delay would read 0. The page's copy has no such file.
    let sends = read(format!("sends-{date}.tsv"));
    prints += &if orders.is_empty() {
        sends.unwrap_or_default()
    } else {
        sends?
    };
    let rtt = match many(f, "rtt-ms") {
        [] => None,
        _ => Some(sticks::ns_of_ms(one(f, "rtt-ms")?)? / 1_000),
    };
    print!("{}", dummies::table(&shots, &prints, &orders, rtt)?);
    if let Some(triggers) = triggers {
        print!("{}", dummies::triggers(&triggers, &shots, &prints, rtt)?);
    }
    Ok(())
}

fn late_sticks(f: &Flags) -> Result<()> {
    let ask = sticks::Ask {
        way_ns: sticks::ns_of_ms(one(f, "way-ms")?)?,
        offset_ns: sticks::ns_of_ms(one(f, "offset-ms")?)?,
        busy: match many(f, "busy") {
            [] => 3,
            _ => one(f, "busy")?.parse()?,
        },
        skip: sticks::skip_of(many(f, "not-c"))?,
    };
    let count = sticks::count(&texts(many(f, "events"))?, &ask)?;
    print!("{}", count.text(&ask));
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().context(
        "engine | run | market | diff | prints | live | start | total | made | spoil | sticks | road | quiet | dummies",
    )?;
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
            let report = rows::diff(&engine, &bot, tape_of(&f)?.as_mut())?;
            print!("{}", report.text(!f.contains_key("money")));
            Ok(())
        }
        "quiet" => quiet_day(&f),
        "live" => live_day(&f),
        "total" => total(&f),
        "road" => road_day(&f),
        "dummies" => dummies_day(&f),
        "troubles" => troubles_of(&f),
        "start" => start(&f),
        "made" => made(&f),
        "sticks" => late_sticks(&f),
        "spoil" => spoil::run(
            tape::day_of(one(&f, "day")?, None)?,
            &table(many(&f, "engine"))?,
            &table(many(&f, "bot"))?,
            tape_of(&f)?.as_mut(),
        ),
        other => {
            bail!("{other}: engine | run | market | diff | prints | live | start | total | made | spoil | sticks | road | quiet | dummies")
        }
    }
}
