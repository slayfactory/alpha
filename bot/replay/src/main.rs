//! `alpha-bot-replay engine | run | diff`.
//!
//! - `engine --day D.. --grid N --store S --sends F --lots F --orders F.. [--refused F..] --out T`
//! - `run    --day D --grid N --store S [--books B] [--refused F..] [--threads N] --out T` (the core is the stub until the main loop exists)
//! - `diff   --engine T.. --bot T..`

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use alpha::wickwalk::tape::DAY_MS;
use alpha_bot::sim::{Road, Sim};
use alpha_bot::types::{Coin, Side};
use alpha_bot_replay::drive::{run_coin, Meta};
use alpha_bot_replay::rows::{self, Row};
use alpha_bot_replay::tape::{self, StoreBook};
use alpha_bot_replay::{engine, Stub};
use anyhow::{anyhow, bail, ensure, Context, Result};

type Flags = HashMap<String, Vec<String>>;

fn flags(args: impl Iterator<Item = String>) -> Result<Flags> {
    let mut out = Flags::new();
    let mut name = None;
    for a in args {
        if let Some(n) = a.strip_prefix("--") {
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
    many(f, "day").iter().map(|d| tape::day_of(d)).collect()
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
        "refusals of coins the sends do not hold: {}",
        t.refused_outside
    );
    write(f, &t.rows)
}

struct Job<'a> {
    store: &'a Path,
    books: Option<&'a PathBuf>,
    day: i64,
    grid: u32,
}

/// (rows, prints, market exits priced by the print, book hours that failed)
type Out = (Vec<Row>, usize, usize, usize);

fn coin(job: &Job<'_>, id: usize, sym: &str, refused: &[(bool, i64)]) -> Result<Option<Out>> {
    let id = Coin(u16::try_from(id)?);
    let Some(d) = tape::load(job.store, sym, id, job.day) else {
        return Ok(None);
    };
    let list = refused
        .iter()
        .map(|&(long, ms)| (id, if long { Side::Long } else { Side::Short }, ms))
        .collect();
    let book = StoreBook::new(job.books.cloned(), sym);
    let mut sim = Sim::new(Road::default(), book, list);
    let meta = Meta {
        grid: job.grid,
        coin: sym,
        id,
        step: d.step,
        lot: d.lot,
    };
    let start = job.day * DAY_MS;
    let rows = run_coin(&mut Stub, &mut sim, meta, &d.prints, start..start + DAY_MS)?;
    Ok(Some((
        rows,
        d.prints.len(),
        sim.stood_in().len(),
        sim.book.failed,
    )))
}

fn run(f: &Flags) -> Result<()> {
    let [day] = days(f)?[..] else {
        bail!("--day: one day a run");
    };
    let store = PathBuf::from(one(f, "store")?);
    let books = many(f, "books").first().map(PathBuf::from);
    let job = Job {
        store: &store,
        books: books.as_ref(),
        day,
        grid: one(f, "grid")?.parse()?,
    };
    let mut refused: HashMap<String, Vec<(bool, i64)>> = HashMap::new();
    for (coin, long, ms) in engine::refused(&texts(many(f, "refused"))?)?.into_keys() {
        refused.entry(coin).or_default().push((long, ms));
    }
    let coins = tape::coins(&store)?;
    let threads = many(f, "threads")
        .first()
        .map_or(Ok(4), |t| t.parse::<usize>())?;
    let next = AtomicUsize::new(0);
    let done: Vec<Result<Vec<Out>>> = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads.max(1))
            .map(|_| {
                scope.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(sym) = coins.get(i) else {
                            return Ok(out);
                        };
                        let list = refused.get(sym).map_or(&[][..], Vec::as_slice);
                        out.extend(coin(&job, i, sym, list)?);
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
    let mut all = Vec::new();
    let (mut n, mut prints, mut stood, mut failed) = (0, 0, 0, 0);
    for part in done {
        for (rows, p, s, b) in part? {
            all.extend(rows);
            n += 1;
            prints += p;
            stood += s;
            failed += b;
        }
    }
    ensure!(n > 0, "no coin has a print of that day");
    all.sort_by(|a, b| (&a.coin, a.ms).cmp(&(&b.coin, b.ms)));
    println!(
        "coins: {n}, prints: {prints}, exits without a book: {stood}, book reads failed: {failed}"
    );
    write(f, &all)
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().context("engine | run | diff")?;
    let f = flags(args)?;
    match cmd.as_str() {
        "engine" => engine_side(&f),
        "run" => run(&f),
        "diff" => {
            let report = rows::diff(&table(many(&f, "engine"))?, &table(many(&f, "bot"))?)?;
            print!("{}", report.text());
            Ok(())
        }
        other => bail!("{other}: engine | run | diff"),
    }
}
