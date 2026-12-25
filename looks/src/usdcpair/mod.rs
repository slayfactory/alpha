//! TK-1125 H-564, `alpha-look usdcpair`: two contracts of one coin, a blind count of the gaps of the thin USDC contract from the deep USDT one. No $ result, no lot, no exit.
//! Definitions and the gate, written before the count: `kb/task/TK-1125/usdc-pair.md`.

mod attack;
mod books;
mod clock;
mod engine;
mod episodes;
mod feed;
mod pierce;
mod report;
mod rows;
#[cfg(test)]
mod tests;
mod word;
mod wordtables;

use anyhow::{bail, Context, Result};
use engine::{Engine, Gap, Left};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// 1 October and 18 December 2026 as epoch days.
pub const DAY_FIRST: i64 = 20_727;
pub const DAY_LAST: i64 = 20_805;

#[derive(clap::Args)]
pub struct Args {
    /// the USDC zips, a directory a contract (`tools/p42/tk1125/usdc_dl.py`)
    #[arg(long)]
    tape: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    store: PathBuf,
    /// `contracts.tsv` of the download
    #[arg(long)]
    contracts: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 5)]
    threads: usize,
    /// the public USDT zip of the coin-day of the clock proof: `<USDCSYM>:<epoch day>:<path>`
    #[arg(long)]
    clock: Option<String>,
    /// the pierced-order count: `blind` (episodes and books, no quote compared) or `word`
    #[arg(long)]
    pierce: Option<String>,
    /// the vendor's hour files of the pierced-order count
    #[arg(long, default_value = "/dev/shm/tk1125-usdc-books")]
    books: PathBuf,
}

#[derive(Clone, Debug)]
pub struct Contract {
    pub usdc: String,
    pub usdt: String,
    pub tick: f64,
    pub onboard_ms: i64,
    pub cause: String,
}

impl Contract {
    pub fn major(&self) -> bool {
        matches!(self.usdc.as_str(), "BTCUSDC" | "ETHUSDC")
    }
}

/// One coin-day: what was read and what came out of it.
pub struct DayRow {
    pub day: i64,
    pub cause: &'static str,
    pub prints: usize,
    pub usd: f64,
    /// prints whose price is no multiple of the contract's `tickSize` of today
    pub off_tick: usize,
}

pub struct Coin {
    pub c: Contract,
    pub gaps: Vec<Gap>,
    /// the gaps with the carried standing difference
    pub carried: Vec<Gap>,
    pub left: Left,
    pub days: Vec<DayRow>,
}

fn contracts(path: &Path) -> Result<Vec<Contract>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut head = text.lines().next().context("empty")?.split('\t');
    let want = ["usdc", "usdt", "kind", "tick", "usdc_onboard_ms"];
    if !want.iter().all(|w| head.next() == Some(*w)) {
        bail!("contracts.tsv: other columns");
    }
    text.lines()
        .skip(1)
        .map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            let get = |i: usize| c.get(i).copied().context("contracts.tsv: short row");
            Ok(Contract {
                usdc: get(0)?.into(),
                usdt: get(1)?.into(),
                tick: get(3)?.parse()?,
                onboard_ms: get(4)?.parse()?,
                cause: get(9)?.into(),
            })
        })
        .collect()
}

fn coin(args: &Args, c: &Contract) -> Result<Coin> {
    let mut engines = [Engine::new(false), Engine::new(true)];
    let mut deep = feed::Deep::default();
    let mut days = Vec::new();
    for day in DAY_FIRST..=DAY_LAST {
        let zip = feed::thin_path(&args.tape, &c.usdc, day);
        let mut row = DayRow {
            day,
            cause: "read",
            prints: 0,
            usd: 0.0,
            off_tick: 0,
        };
        if !zip.exists() {
            row.cause = "no USDC file";
        } else {
            let thin = feed::thin_day(&zip)?;
            row.prints = thin.len();
            row.usd = thin.iter().map(|x| x.usd).sum();
            if c.tick > 0.0 {
                let off = |p: f64| ((p / c.tick) - (p / c.tick).round()).abs() > 1e-4;
                row.off_tick = thin.iter().filter(|x| off(x.p)).count();
            }
            if deep.read(&feed::deep_path(&args.store, &c.usdt, day), day) {
                feed::feed(&mut engines, &deep.day, &thin);
            } else {
                row.cause = "no USDT day in the tick store";
            }
        }
        if row.cause != "read" {
            engines.iter_mut().for_each(Engine::stop);
        }
        days.push(row);
    }
    engines.iter_mut().for_each(Engine::stop);
    let [fresh, carried] = engines;
    Ok(Coin {
        c: c.clone(),
        gaps: fresh.gaps,
        carried: carried.gaps,
        left: fresh.left,
        days,
    })
}

pub fn run(args: &Args) -> Result<()> {
    let all = contracts(&args.contracts)?;
    std::fs::create_dir_all(&args.out)?;
    if let Some(spec) = &args.clock {
        let mut s = spec.splitn(3, ':');
        let (Some(sym), Some(day), Some(zip)) = (s.next(), s.next(), s.next()) else {
            bail!("--clock <USDCSYM>:<epoch day>:<path>");
        };
        let c = all.iter().find(|c| c.usdc == sym).context("unknown coin")?;
        let text = clock::run(
            &args.tape,
            &args.store,
            (&c.usdc, &c.usdt),
            day.parse()?,
            Path::new(zip),
        )?;
        std::fs::write(args.out.join("clock.md"), &text)?;
        print!("{text}");
        return Ok(());
    }
    if let Some(stage) = &args.pierce {
        print!(
            "{}",
            word::run(stage, &args.tape, &args.store, &all, &args.books, &args.out)?
        );
        return Ok(());
    }
    let kept: Vec<&Contract> = all.iter().filter(|c| c.cause == "ok").collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Result<Coin>)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..args.threads.clamp(1, 5) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(c) = kept.get(i) else { break };
                let got = coin(args, c);
                eprintln!("{} done", c.usdc);
                if let Ok(mut d) = done.lock() {
                    d.push((i, got));
                }
            });
        }
    });
    let mut done = done
        .into_inner()
        .map_err(|_| anyhow::anyhow!("a thread failed"))?;
    done.sort_by_key(|x| x.0);
    let coins = done.into_iter().map(|x| x.1).collect::<Result<Vec<_>>>()?;
    if coins.len() != kept.len() {
        bail!("{} of {} coins came back", coins.len(), kept.len());
    }
    rows::write(&args.out, &coins)?;
    let text = report::report(&all, &coins);
    std::fs::write(args.out.join("report.md"), &text)?;
    print!("{text}");
    Ok(())
}
