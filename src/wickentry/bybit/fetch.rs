//! The pass over every contract (`coin`): candles first, then the vendor's hours, the day files and contexts of the engine, and the tables the blind stage reads. `estimate` prints what a pass will ask before it
//! asks it. Nothing of money is written.

use super::candles::{self, Candles};
use super::coin::{self, Coin, Job, STEP_PRINTS};
use super::hours::{minute_pages, pair_hours, runs, HourStat};
use super::vendor::{cache_name, Vendor, STREAMS};
use crate::breakout::store::{StoreOpts, TickStore};
use crate::breakout::xgrid::xcols::date_of_day;
use crate::wickentry::blowlist::{grid_step, windows};
use crate::wickentry::book::hour::trades;
use crate::wickentry::retune::book::Block;
use crate::wickentry::retune::driver::parse_blocks;
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::{last_day_for, DAY_MS};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// The tail `blowlist::windows` cuts a window by when a day is missing, the one of the Binance list.
const LIST_TAIL_MS: i64 = 660_000;

/// What the candles are asked for: the first and the last UTC day.
#[derive(clap::Args, Debug)]
pub struct CandleArgs {
    /// the cache of the candles
    #[arg(long)]
    pub candles: PathBuf,
    #[arg(long, default_value = "2026-09-30:2026-12-19")]
    pub candle_days: String,
}

impl CandleArgs {
    /// Hour numbers `[from, to)`.
    pub fn hours(&self) -> Result<(i64, i64)> {
        hours_of(&self.candle_days)
    }
}

/// Hour numbers `[from, to)` of `first:last` (UTC days, both inclusive).
fn hours_of(days: &str) -> Result<(i64, i64)> {
    let (first, last) = days
        .split_once(':')
        .with_context(|| format!("`first:last`: {days}"))?;
    let day = |s: &str| -> Result<i64> {
        let d = chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
            .with_context(|| format!("not a day: {s}"))?;
        Ok(d.and_time(chrono::NaiveTime::MIN).and_utc().timestamp() / 86_400)
    };
    Ok((day(first)? * 24, (day(last)? + 1) * 24))
}

#[derive(clap::Args, Debug)]
pub struct FetchArgs {
    /// `symbols.tsv` of `bybit universe` (`bybit name`, `binance name`)
    #[arg(long)]
    pub symbols: PathBuf,
    /// `key:first-day:last-day,...` (UTC days, both inclusive)
    #[arg(long)]
    pub blocks: String,
    #[arg(long)]
    pub out: PathBuf,
    /// the written store (shared by the passes of different blocks); `<out>/store` without it
    #[arg(long)]
    pub store: Option<PathBuf>,
    #[command(flatten)]
    pub candle: CandleArgs,
    /// files the size sample of `estimate` kept: read from there, not asked twice
    #[arg(long)]
    pub cache: Option<PathBuf>,
    /// contracts read at once (the vendor is asked at most `STREAMS` files at once by all of them)
    #[arg(long, default_value_t = 8)]
    pub threads: usize,
    /// cap of the written store, GB, and the free space below which nothing more is written
    #[arg(long, default_value_t = 12)]
    pub cap_gb: u64,
    #[arg(long, default_value_t = 4)]
    pub min_free_gb: u64,
    /// `first:last` UTC days: no hour of the vendor outside them is read (a day before the first gives no step)
    #[arg(long)]
    pub read_days: Option<String>,
    /// no one-minute pass of its own: each contract asks its pages while others still load (the same limiter)
    #[arg(long)]
    pub minutes_with_coins: bool,
}

#[derive(clap::Args, Debug)]
pub struct EstimateArgs {
    #[arg(long)]
    pub symbols: PathBuf,
    #[arg(long)]
    pub blocks: String,
    #[command(flatten)]
    pub candle: CandleArgs,
    /// files fetched and decoded to measure size and speed, kept in this directory for the pass
    #[arg(long)]
    pub cache: PathBuf,
    #[arg(long, default_value_t = 320)]
    pub sample: usize,
}

/// `bybit name -> binance name` of `symbols.tsv`.
pub(super) fn symbols_of(path: &Path) -> Result<BTreeMap<String, String>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    text.lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            l.split_once('\t')
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .ok_or_else(|| anyhow!("{}: not a pair: {l}", path.display()))
        })
        .collect()
}

fn range_of(blocks: &[Block]) -> Result<(i64, i64)> {
    let (Some(first), Some(last)) = (blocks.first(), blocks.last()) else {
        bail!("no blocks");
    };
    Ok((first.lo, last.hi - 1))
}

fn in_blocks(blocks: &[Block], day: i64) -> bool {
    blocks.iter().any(|b| (b.lo..b.hi).contains(&day))
}

/// Runs `f` over `0..n` in `threads` workers; the first error stops the rest.
pub(super) fn pool<T: Send>(
    n: usize,
    threads: usize,
    f: impl Fn(usize, usize) -> Result<T> + Sync,
) -> Result<Vec<T>> {
    let next = AtomicUsize::new(0);
    let done: Mutex<BTreeMap<usize, Result<T>>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|s| {
        for w in 0..threads.max(1) {
            let (next, done, f) = (&next, &done, &f);
            s.spawn(move || loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                if k >= n {
                    break;
                }
                let r = f(k, w);
                let failed = r.is_err();
                if let Ok(mut m) = done.lock() {
                    m.insert(k, r);
                    if m.len() % 25 == 0 {
                        eprintln!("done {} of {n}", m.len());
                    }
                }
                if failed {
                    next.store(n, Ordering::Relaxed);
                }
            });
        }
    });
    let mut done = done
        .into_inner()
        .map_err(|_| anyhow!("a worker panicked"))?;
    if let Some(k) = done.iter().find(|(_, r)| r.is_err()).map(|(&k, _)| k) {
        if let Some(Err(e)) = done.remove(&k) {
            return Err(e);
        }
    }
    if done.len() != n {
        bail!("{} jobs of {n} came back", done.len());
    }
    done.into_values().collect()
}

/// The hourly candles of every contract; `None` = the venue does not know it.
fn all_candles(syms: &[String], a: &CandleArgs, tmp: &Path) -> Result<Vec<Option<Candles>>> {
    fs::create_dir_all(&a.candles)?;
    fs::create_dir_all(tmp)?;
    let (from, to) = a.hours()?;
    pool(syms.len(), 4, |k, w| {
        let sym = syms.get(k).ok_or_else(|| anyhow!("no symbol {k}"))?;
        candles::hourly(sym, &a.candles, from, to, &tmp.join(format!("c{w}")))
    })
}

fn read_of(
    candles: Option<&Candles>,
    blocks: &[Block],
    (lo, hi): (i64, i64),
    hours: (i64, i64),
) -> BTreeSet<i64> {
    let counted = |d: i64| in_blocks(blocks, d);
    coin::read_set(candles, &counted, (lo, hi), hours)
}

/// `alpha-wickentry bybit estimate`.
pub fn estimate(a: &EstimateArgs) -> Result<()> {
    let blocks = parse_blocks(&a.blocks)?;
    let span = range_of(&blocks)?;
    let hours = a.candle.hours()?;
    let syms: Vec<String> = symbols_of(&a.symbols)?.into_keys().collect();
    fs::create_dir_all(&a.cache)?;
    let t = Instant::now();
    let all = all_candles(&syms, &a.candle, &a.cache.join("tmp"))?;
    println!(
        "candles of {} contracts in {:.0} s",
        syms.len(),
        t.elapsed().as_secs_f64()
    );
    // (turnover of the hour, contract, hour)
    let mut files: Vec<(f64, usize, i64)> = Vec::new();
    let (mut read, mut unknown, mut silent, mut unknown_hours, mut pages) =
        (0usize, 0, 0, 0usize, 0usize);
    for (k, c) in all.iter().enumerate() {
        let set = read_of(c.as_ref(), &blocks, span, hours);
        read += set.len();
        let mut ask = set.clone();
        ask.extend(runs(&set).iter().map(|r| r.1 + 1));
        match c {
            None => {
                unknown += 1;
                unknown_hours += ask.len();
                println!(
                    "no candles (asked whole): {}",
                    syms.get(k).map_or("", String::as_str)
                );
            }
            Some(x) => {
                silent += usize::from(x.is_empty());
                let counted = |d: i64| in_blocks(&blocks, d);
                pages += minute_pages(&pair_hours(x, counted)).len();
            }
        }
        for h in ask {
            let turnover = c
                .as_ref()
                .and_then(|c| c.get(&h))
                .map_or(0.0, |x| x.turnover);
            files.push((turnover, k, h));
        }
    }
    println!("hours read {read}, files {} (of them {unknown_hours} of {unknown} contracts the venue gives no candle for), contracts with no trading in the range {silent}, one-minute requests {pages}", files.len());
    files.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let step = (files.len() / a.sample.max(1)).max(1);
    let pick: Vec<(usize, i64)> = files
        .iter()
        .skip(step / 2)
        .step_by(step)
        .map(|x| (x.1, x.2))
        .collect();
    let vendor = Vendor::from_env(None)?;
    let t = Instant::now();
    let prints = pool(pick.len(), STREAMS, |i, _| {
        let &(k, h) = pick.get(i).ok_or_else(|| anyhow!("no file {i}"))?;
        let sym = syms.get(k).ok_or_else(|| anyhow!("no symbol {k}"))?;
        let Some(Some(body)) = vendor.files(sym, &[h])?.remove(&h) else {
            return Ok(0);
        };
        let rows = trades(&body)?.len();
        fs::write(a.cache.join(cache_name(sym, h)), body)?;
        Ok(rows)
    })?;
    let wall = t.elapsed().as_secs_f64();
    let got = vendor.totals();
    let n = f64_from_i64(i64::try_from(pick.len().max(1))?);
    let total = f64_from_i64(i64::try_from(files.len())?);
    let bytes = f64_from_i64(i64::try_from(got.bytes)?);
    println!(
        "sample {} files (every {step}th by turnover): missing {}, {:.1} MB, {} rows, {wall:.1} s at {STREAMS} streams",
        pick.len(),
        got.missing,
        bytes / 1e6,
        prints.iter().sum::<usize>()
    );
    println!(
        "estimate for the tape: {:.1} GB, {:.0} min (the days before a blow and the one-minute candles not in it; the candles at 3 a second: {:.0} min)",
        bytes / n * total / 1e9,
        wall / n * total / 60.0,
        f64_from_i64(i64::try_from(pages)?) / 2.9 / 60.0
    );
    Ok(())
}

/// `alpha-wickentry bybit fetch`.
pub fn run(a: &FetchArgs) -> Result<()> {
    let blocks = parse_blocks(&a.blocks)?;
    let (lo, hi) = range_of(&blocks)?;
    let mut hours = a.candle.hours()?;
    if let Some(days) = &a.read_days {
        let (from, to) = hours_of(days)?;
        hours = (hours.0.max(from), hours.1.min(to));
    }
    let syms: Vec<String> = symbols_of(&a.symbols)?.into_keys().collect();
    let tmp = a.out.join("tmp");
    fs::create_dir_all(&tmp)?;
    let store = TickStore::open(&StoreOpts {
        dir: a.store.clone().unwrap_or_else(|| a.out.join("store")),
        cap_gb: a.cap_gb,
        min_free_gb: a.min_free_gb,
    })?;
    let t = Instant::now();
    let all = all_candles(&syms, &a.candle, &tmp)?;
    let counted = |d: i64| in_blocks(&blocks, d);
    // the one-minute candles first: a refusal there then costs no file of the vendor
    let pages: Vec<(&String, i64)> = syms
        .iter()
        .zip(&all)
        .filter(|_| !a.minutes_with_coins)
        .filter_map(|(sym, c)| c.as_ref().map(|c| (sym, c)))
        .flat_map(|(sym, c)| {
            coin::pages_of(c, &blocks)
                .into_iter()
                .map(move |start| (sym, start))
        })
        .collect();
    for (k, &(sym, start)) in pages.iter().enumerate() {
        candles::minutes(sym, &a.candle.candles, start, &tmp.join("minutes"))
            .with_context(|| sym.clone())?;
        if k % 500 == 499 {
            eprintln!("one-minute requests {} of {}", k + 1, pages.len());
        }
    }
    println!(
        "one-minute requests {}; candles in {:.0} s; throttle answers (10006) waited out {}",
        pages.len(),
        t.elapsed().as_secs_f64(),
        candles::THROTTLED.load(Ordering::Relaxed)
    );
    let vendor = Vendor::from_env(a.cache.clone())?;
    let coins = pool(syms.len(), a.threads, |k, w| {
        let sym = syms.get(k).ok_or_else(|| anyhow!("no symbol {k}"))?;
        coin::read(&Job {
            sym,
            candles: all.get(k).and_then(Option::as_ref),
            vendor: &vendor,
            store: &store,
            counted: &counted,
            blocks: &blocks,
            lo,
            hi,
            hours,
            candle_dir: &a.candle.candles,
            tmp: &tmp.join(format!("w{w}")),
        })
        .with_context(|| sym.clone())
    })?;
    let kept: u64 = coins.iter().map(|c| c.kept).sum();
    let got = store.counters();
    if got.written != kept || got.write_err > 0 || got.skipped > 0 {
        bail!(
            "the store took {} days of {kept} (skipped {}, errors {}): the cap or the free-space floor was hit",
            got.written,
            got.skipped,
            got.write_err
        );
    }
    let v = vendor.totals();
    println!(
        "vendor: files asked {}, missing {}, bytes {}, retried {}; wall {:.0} s",
        v.asked,
        v.missing,
        v.bytes,
        v.retried,
        t.elapsed().as_secs_f64()
    );
    write_out(a, &blocks, &syms, &all, &coins)
}

pub(super) const LEVELS_HEAD: &str = "level\trpi\tsym\tsd\tt_ms\tprice\tref_price\thalf_ms\n";

/// The price step of the joined prints of the hours of a day.
fn step_of<'a>(hours: impl Iterator<Item = &'a HourStat>) -> i64 {
    let mut first = 0;
    let mut at: BTreeMap<i64, u32> = BTreeMap::new();
    for h in hours {
        if first == 0 {
            first = h.first_px;
        }
        for (&px, &n) in &h.at_price {
            *at.entry(px).or_default() += n;
        }
    }
    let Some(n) = at.get_mut(&first) else {
        return 0;
    };
    *n -= 1;
    let mut px = vec![first];
    for (p, n) in at {
        px.extend(std::iter::repeat_n(p, usize::try_from(n).unwrap_or(0)));
    }
    grid_step(&px)
}

struct DayLine {
    usd: f64,
    step: i64,
    /// of the whole day, 0 when not every hour is read (the day is then no source of a step for a later one)
    prints: u64,
}

/// Every day of a contract with a candle or an hour read: turnover from the candles (from the prints without them), step and prints.
fn day_lines(candles: Option<&Candles>, c: &Coin) -> BTreeMap<i64, DayLine> {
    let mut days: BTreeSet<i64> = c.stats.keys().map(|h| h.div_euclid(24)).collect();
    days.extend(
        candles
            .into_iter()
            .flat_map(|x| x.keys().map(|h| h.div_euclid(24))),
    );
    days.into_iter()
        .map(|d| {
            let range = d * 24..(d + 1) * 24;
            let stats: Vec<&HourStat> = c.stats.range(range.clone()).map(|x| x.1).collect();
            let usd = match candles {
                Some(x) => x.range(range).map(|x| x.1.turnover).sum(),
                None => stats.iter().map(|s| s.usd).sum(),
            };
            let whole = stats.len() == 24;
            let prints: u64 = stats.iter().map(|s| s.prints).sum();
            (
                d,
                DayLine {
                    usd,
                    step: step_of(stats.into_iter()),
                    prints: if whole { prints } else { 0 },
                },
            )
        })
        .collect()
}

/// The step of the last day before `day` with 1 000 prints or more.
fn step_before(days: &BTreeMap<i64, DayLine>, day: i64) -> Option<i64> {
    days.range(day - 14..day)
        .rev()
        .find(|(_, d)| d.prints >= STEP_PRINTS && d.step > 0)
        .map(|(_, d)| d.step)
}

fn month(day: i64) -> String {
    date_of_day(day).get(..7).unwrap_or_default().to_string()
}

fn pct(part: u64, of: u64) -> String {
    if of == 0 {
        return "-".into();
    }
    let bp = part * 10_000 / of;
    format!("{}.{:02} %", bp / 100, bp % 100)
}

/// Hours read against the hourly candle (printed, decides nothing) and minutes against the one-minute candle, by month.
fn holes_text(syms: &[String], all: &[Option<Candles>], coins: &[Coin]) -> (String, bool) {
    #[derive(Default)]
    struct M {
        hours: u64,
        size_differs: u64,
        under_99: u64,
        no_candle: u64,
        held: coin::Held,
    }
    let mut by: BTreeMap<String, M> = BTreeMap::new();
    for (c, candles) in coins.iter().zip(all) {
        for (&h, s) in &c.stats {
            let m = by.entry(month(h.div_euclid(24))).or_default();
            m.hours += 1;
            let Some(k) = candles.as_ref().and_then(|x| x.get(&h)) else {
                m.no_candle += 1;
                continue;
            };
            m.size_differs += u64::from(s.size != k.size);
            m.under_99 += u64::from(s.size.saturating_mul(100) < k.size.saturating_mul(99));
        }
        for (&d, x) in &c.held {
            let h = &mut by.entry(month(d)).or_default().held;
            h.named += x.named;
            h.named_holed += x.named_holed;
            h.named_no_blow += x.named_no_blow;
            h.other += x.other;
            h.other_holed += x.other_holed;
        }
    }
    let _ = syms;
    let mut s = String::from("month\thours_read\thour_size_differs\thour_under_99pct\thours_without_candle\tblow_minutes\tblow_minutes_holed\tblow_minutes_without_a_blow_on_tape\tother_minutes\tother_minutes_holed\n");
    let (mut named, mut holed) = (0u64, 0u64);
    for (month, m) in &by {
        let h = &m.held;
        named += h.named;
        holed += h.named_holed;
        let _ = writeln!(
            s,
            "{month}\t{}\t{} ({})\t{}\t{}\t{}\t{} ({})\t{}\t{}\t{} ({})",
            m.hours,
            m.size_differs,
            pct(m.size_differs, m.hours),
            m.under_99,
            m.no_candle,
            h.named,
            h.named_holed,
            pct(h.named_holed, h.named),
            h.named_no_blow,
            h.other,
            h.other_holed,
            pct(h.other_holed, h.other)
        );
    }
    let over = holed * 20 > named;
    let _ = writeln!(
        s,
        "minutes of the blows holed: {holed} of {named} ({}); the bar is 5 %: {}",
        pct(holed, named),
        if over { "OVER - STOP" } else { "at or under" }
    );
    (s, over)
}

fn write_out(
    a: &FetchArgs,
    blocks: &[Block],
    syms: &[String],
    all: &[Option<Candles>],
    coins: &[Coin],
) -> Result<()> {
    let mut blows =
        String::from("coin\tsym\tsd\tt_blow_ms\tmove_pct\twindow_ms\tprice\tref_price\n");
    let mut levels = String::from(LEVELS_HEAD);
    let mut days = String::from("sym\tday\tusd\tstep_e8\tprints\n");
    let mut files = String::from(
        "coin\tsym\thours\tasked\tmissing\tbytes\tkept\tno_candles\trows_twice\tfar_rows\tprices_past_8dp\tresumed_near_move\n",
    );
    let mut minutes = String::from("sym\tminute\tnamed\tholed\tblow\n");
    let mut lines = Vec::with_capacity(coins.len());
    let mut unknown = String::new();
    let (mut kept, mut twice, mut far, mut inexact, mut after_gap, mut hours) =
        (0u64, 0u64, 0u64, 0u64, 0u64, 0usize);
    for (k, ((sym, c), candles)) in syms.iter().zip(coins).zip(all).enumerate() {
        let coin = k + 1;
        if candles.is_none() {
            writeln!(unknown, "{sym}")?;
        }
        for r in &c.rows {
            writeln!(
                blows,
                "{coin}\t{sym}\t{}\t{}\t{:.4}\t{}\t{}\t{}",
                r.sd, r.t, r.move_pct, r.win_ms, r.price, r.ref_p
            )?;
        }
        for r in &c.levels {
            writeln!(
                levels,
                "{}\t0\t{sym}\t{}\t{}\t{}\t{}\t{}",
                r.level, r.sd, r.t, r.price, r.ref_p, r.half
            )?;
        }
        let d = day_lines(candles.as_ref(), c);
        for (day, x) in &d {
            writeln!(days, "{sym}\t{day}\t{:.0}\t{}\t{}", x.usd, x.step, x.prints)?;
        }
        lines.push(d);
        writeln!(
            files,
            "{coin}\t{sym}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            c.stats.len(),
            c.asked,
            c.missing,
            c.bytes,
            c.kept,
            u8::from(candles.is_none()),
            c.twice,
            c.far_rows,
            c.px_inexact,
            c.after_gap
        )?;
        for m in &c.minutes {
            writeln!(
                minutes,
                "{sym}\t{}\t{}\t{}\t{}",
                m.minute,
                u8::from(m.named),
                u8::from(m.holed),
                u8::from(m.blow)
            )?;
        }
        kept += c.kept;
        twice += c.twice;
        far += c.far_rows;
        inexact += c.px_inexact;
        after_gap += c.after_gap;
        hours += c.stats.len();
    }
    let (holes, _) = holes_text(syms, all, coins);
    for (name, text) in [
        ("blows.tsv", &blows),
        ("levels.tsv", &levels),
        ("days.tsv", &days),
        ("files.tsv", &files),
        ("minutes.tsv", &minutes),
        ("no-candles.txt", &unknown),
        ("holes.tsv", &holes),
    ] {
        fs::write(a.out.join(name), text)?;
    }
    println!(
        "contracts {} (without candles {}), hours held {hours}, days kept in the store {kept}; rows given twice {twice}, rows over an hour off their file {far}, prices past 8 decimals {inexact}, moving prints within 10 s of a resumed tape {after_gap}",
        syms.len(),
        unknown.lines().count()
    );
    println!("{holes}");
    for b in blocks {
        write_ctx(a, b, syms, coins, &lines)?;
    }
    Ok(())
}

fn write_ctx(
    a: &FetchArgs,
    b: &Block,
    syms: &[String],
    coins: &[Coin],
    lines: &[BTreeMap<i64, DayLine>],
) -> Result<()> {
    let (t_lo, t_hi) = (b.t_lo(), b.t_hi());
    let dir = a.out.join("ctx").join(&b.key);
    fs::create_dir_all(&dir)?;
    let mut text = String::from("coin\tsym\tD\twend\tsrc\tdfl\n");
    let mut ticks = String::new();
    let (mut n, mut n_coins, mut lost, mut all) = (0u64, 0u64, 0u64, 0u64);
    let (mut own_day, mut other_step) = (0u64, 0u64);
    for (k, ((sym, c), days)) in syms.iter().zip(coins).zip(lines).enumerate() {
        let w = windows(
            &c.moved,
            (t_lo, t_hi),
            LIST_TAIL_MS,
            last_day_for(t_hi),
            &|d| c.have.contains(&d),
        );
        n_coins += u64::from(!w.is_empty());
        for &(d, wend) in &w {
            writeln!(text, "{}\t{sym}\t{d}\t{wend}\t1\t0", k + 1)?;
            n += 1;
        }
        for (&day, line) in days.range(b.lo..b.hi).filter(|x| x.1.step > 0) {
            let before = step_before(days, day);
            own_day += u64::from(before.is_none() && c.have.contains(&day));
            other_step +=
                u64::from(before.is_some_and(|s| s != line.step) && c.have.contains(&day));
            writeln!(
                ticks,
                "{sym}\t{day}\t{}",
                f64_from_i64(before.unwrap_or(line.step)) / 1e8
            )?;
        }
        for r in c.rows.iter().filter(|r| r.t >= t_lo && r.t < t_hi) {
            all += 1;
            let i = w.partition_point(|&(d, _)| d <= r.t);
            let inside = i
                .checked_sub(1)
                .and_then(|i| w.get(i))
                .is_some_and(|&(_, wend)| r.t <= wend);
            lost += u64::from(!inside);
        }
    }
    let _ = DAY_MS;
    fs::write(dir.join("windows.tsv"), text)?;
    fs::write(dir.join("tk.tsv"), "")?;
    fs::write(dir.join("rank.tsv"), "")?;
    fs::write(dir.join("ticks.tsv"), ticks)?;
    println!("block {}: windows {n} of {n_coins} coins, list blows {all} (outside the windows {lost}), days written with no full day before (own step) {own_day}, step of the last full day differs {other_step}", b.key);
    Ok(())
}
