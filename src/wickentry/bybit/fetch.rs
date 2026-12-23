//! The pass over Bybit's files: every day of every contract fetched, decoded once, scanned for blows, and only the days the engine's contexts read are written as `.tk`. A window around a moving print `t` is
//! `[t - 10 s, t + 300 s]` (`blowlist::windows`); the run reads `[D - 2 h, wend + timeout + 60 s]`, so the days of `t - 10 s - 2 h` to `t + 300 s + 1 860 s` are kept (timeout 1 800 s, as the Binance pass). The price
//! step of a day is the one of the day BEFORE (`ticks.tsv`, the own day where there is none), so the day before the first block is read too.

use super::reader::{day_trades, parse_day, Day, Prints};
use super::scan::{LevelRow, LevelScan, LEVELS};
use super::{candles, http};
use crate::breakout::store::{SrcMeta, StoreOpts, TickStore};
use crate::breakout::xgrid::xcols::{date_of_day, read_day_file};
use crate::wickentry::blowlist::{grid_step, windows, Detector, Row, AFTER_MS, PRE_MS};
use crate::wickentry::retune::book::Block;
use crate::wickentry::retune::driver::parse_blocks;
use crate::wickentry::run::WARM;
use crate::wickwalk::month::Month;
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::{last_day_for, DAY_MS};
use anyhow::{anyhow, bail, Context, Result};
use flate2::read::MultiGzDecoder;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const FILES: &str = "https://public.bybit.com/trading/";
/// The tape the run reads past a window's end: `--timeout-s 1800` + 60.
const RUN_TAIL_MS: i64 = 1_860_000;
/// The tail `blowlist::windows` cuts a window by when a day is missing, the one of the Binance list.
const LIST_TAIL_MS: i64 = 660_000;
/// PS-1513: the step is the one of the last day before with this many prints or more; how far back it is looked for.
pub const STEP_PRINTS: usize = 1_000;
const STEP_BACK: i64 = 14;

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
    #[arg(long, default_value_t = 6)]
    pub threads: usize,
    /// cap of the written store, GB, and the free space below which nothing more is written
    #[arg(long, default_value_t = 16)]
    pub cap_gb: u64,
    #[arg(long, default_value_t = 4)]
    pub min_free_gb: u64,
}

#[derive(clap::Args, Debug)]
pub struct GateArgs {
    #[arg(long)]
    pub sym: String,
    /// `YYYY-MM-DD`
    #[arg(long)]
    pub day: String,
    #[arg(long)]
    pub out: PathBuf,
}

fn day_of(date: &str) -> Result<i64> {
    Ok(Month::parse(&format!("{date}:{date}"))?
        .ms0
        .div_euclid(DAY_MS))
}

fn f64s(px: &[i64]) -> Vec<f64> {
    px.iter().map(|&x| f64_from_i64(x) / 1e8).collect()
}

/// Traded $ of a day (a reported number only).
fn usd_of(p: &Prints) -> f64 {
    let unit = 10f64.powi(-i32::from(p.dec)) / 1e8;
    p.px.iter()
        .zip(&p.qty)
        .map(|(&px, &q)| {
            f64_from_i64(px) * f64_from_i64(i64::try_from(q).unwrap_or(i64::MAX)) * unit
        })
        .sum()
}

struct DayLine {
    day: i64,
    usd: f64,
    step: i64,
    rows: u64,
    rpi: u64,
    prints: usize,
    bytes: usize,
    rpi_col: bool,
}

#[derive(Default)]
struct Coin {
    rows: Vec<Row>,
    moved: Vec<i64>,
    /// the days a file was read for
    have: BTreeSet<i64>,
    days: BTreeMap<i64, DayLine>,
    /// (with the RPI rows, row)
    levels: Vec<(bool, LevelRow)>,
    asked: usize,
    missing: usize,
    no_candles: bool,
    kept: u64,
    unsorted: u64,
    outside: u64,
    px_inexact: u64,
}

struct Fetch<'a> {
    a: &'a FetchArgs,
    store: &'a TickStore,
    /// the first day of the blocks and the last one
    lo: i64,
    hi: i64,
    blocks: &'a [Block],
}

impl Fetch<'_> {
    fn in_blocks(&self, day: i64) -> bool {
        self.blocks.iter().any(|b| (b.lo..b.hi).contains(&day))
    }

    /// The file of `d` fetched and read, its line of the day written down; `None` = no file.
    fn read(&self, c: &mut Coin, sym: &str, d: i64, tmp: &Path) -> Result<Option<(Day, u64)>> {
        let date = date_of_day(d);
        c.asked += 1;
        let Some(gz) = http::get(&format!("{FILES}{sym}/{sym}{date}.csv.gz"), tmp)? else {
            c.missing += 1;
            return Ok(None);
        };
        let day = parse_day(BufReader::new(MultiGzDecoder::new(gz.as_slice())), d)
            .with_context(|| format!("{sym} {date}"))?;
        c.unsorted += u64::from(day.unsorted);
        c.outside += day.outside;
        c.px_inexact += day.px_inexact;
        c.days.insert(
            d,
            DayLine {
                day: d,
                usd: usd_of(&day.prints),
                step: grid_step(&day.prints.px),
                rows: day.rows,
                rpi: day.rpi_rows,
                prints: day.prints.t.len(),
                bytes: gz.len(),
                rpi_col: day.rpi_col,
            },
        );
        Ok(Some((day, u64::try_from(gz.len())?)))
    }

    fn coin(&self, sym: &str, tmp: &Path) -> Result<Coin> {
        let mut c = Coin::default();
        // the day before the first block is read for the step and the warm-up
        let (first, last) = (self.lo - 1, self.hi);
        let candles = candles::hourly(sym, first, last, tmp)?;
        c.no_candles = candles.is_empty();
        let asked: BTreeSet<i64> = candles::days_asked(&candles, first, last)
            .into_iter()
            .filter(|&d| self.in_blocks(d) || self.in_blocks(d + 1))
            .collect();
        let mut list = Detector::default();
        let mut levels: Vec<(bool, LevelScan)> = LEVELS
            .iter()
            .map(|&l| (false, LevelScan::new(l)))
            .chain(std::iter::once((true, LevelScan::new(LEVELS[0]))))
            .collect();
        // the day before, kept in memory until the next day says whether a window reaches back into it
        let mut prev: Option<(i64, crate::breakout::store::DayTrades, u64, bool)> = None;
        let mut want_next = false;
        for d in first..=last {
            let got = if asked.contains(&d) || want_next {
                self.read(&mut c, sym, d, tmp)?
            } else {
                None
            };
            let Some((day, bytes)) = got else {
                list.gap();
                levels.iter_mut().for_each(|(_, l)| l.gap());
                prev = None;
                want_next = false;
                continue;
            };
            c.have.insert(d);
            let p = &day.prints;
            let prices = f64s(&p.px);
            let all_prices = f64s(&day.with_rpi.px);
            let (day_end, from) = ((d + 1) * DAY_MS, self.lo * DAY_MS);
            let (mut rows, mut moved) = (Vec::new(), Vec::new());
            list.day(&p.t, &prices, day_end, from, &mut rows, &mut moved);
            // a day outside the blocks is warm-up: its blows and moves are not counted
            let counted = self.in_blocks(d);
            for (with_rpi, scan) in &mut levels {
                let (t, px) = if *with_rpi {
                    (&day.with_rpi.t, &all_prices)
                } else {
                    (&p.t, &prices)
                };
                let mut out = Vec::new();
                scan.day(t, px, day_end, from, &mut out);
                if counted {
                    c.levels.extend(out.into_iter().map(|r| (*with_rpi, r)));
                }
            }
            if !counted {
                rows.clear();
                moved.clear();
            }
            let back = moved
                .iter()
                .any(|&t| (t - PRE_MS - WARM).div_euclid(DAY_MS) < d);
            let cur = !moved.is_empty() || want_next;
            want_next = moved
                .iter()
                .any(|&t| (t + AFTER_MS + RUN_TAIL_MS).div_euclid(DAY_MS) > d);
            c.rows.append(&mut rows);
            c.moved.append(&mut moved);
            let trades = day_trades(p, d, day.px_inexact > 0)
                .with_context(|| format!("{sym} {}", date_of_day(d)))?;
            if back {
                if let Some((pd, t, b, false)) = &prev {
                    self.write(sym, *pd, *b, t);
                    c.kept += 1;
                }
            }
            if cur {
                self.write(sym, d, bytes, &trades);
                c.kept += 1;
            }
            prev = Some((d, trades, bytes, cur));
        }
        // the step of a day with a blow: the last day before with 1 000 prints or more, read if it was not
        let blow_days: BTreeSet<i64> = c.moved.iter().map(|t| t.div_euclid(DAY_MS)).collect();
        for d in blow_days {
            for k in (d - STEP_BACK..d).rev() {
                let prints = match c.days.get(&k) {
                    Some(x) => x.prints,
                    None => self
                        .read(&mut c, sym, k, tmp)?
                        .map_or(0, |(day, _)| day.prints.t.len()),
                };
                if prints >= STEP_PRINTS {
                    break;
                }
            }
        }
        Ok(c)
    }

    fn write(&self, sym: &str, day: i64, bytes: u64, t: &crate::breakout::store::DayTrades) {
        let meta = SrcMeta {
            size: bytes,
            mtime_s: 0,
            mtime_ns: 0,
        };
        self.store.write(sym, &date_of_day(day), &meta, t);
    }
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

/// Runs `f` over `0..n` in `threads` workers; the first error stops the rest.
fn pool<T: Send>(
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

pub(super) const LEVELS_HEAD: &str = "level\trpi\tsym\tsd\tt_ms\tprice\tref_price\thalf_ms\n";

fn level_line(out: &mut String, with_rpi: bool, sym: &str, r: &LevelRow) -> Result<()> {
    writeln!(
        out,
        "{}\t{}\t{sym}\t{}\t{}\t{}\t{}\t{}",
        r.level,
        u8::from(with_rpi),
        r.sd,
        r.t,
        r.price,
        r.ref_p,
        r.half
    )?;
    Ok(())
}

/// `alpha-wickentry bybit fetch`.
pub fn run(a: &FetchArgs) -> Result<()> {
    let blocks = parse_blocks(&a.blocks)?;
    let (lo, hi) = range_of(&blocks)?;
    let syms: Vec<String> = symbols_of(&a.symbols)?.into_keys().collect();
    let tmp = a.out.join("tmp");
    fs::create_dir_all(&tmp)?;
    let store = TickStore::open(&StoreOpts {
        dir: a.store.clone().unwrap_or_else(|| a.out.join("store")),
        cap_gb: a.cap_gb,
        min_free_gb: a.min_free_gb,
    })?;
    let f = Fetch {
        a,
        store: &store,
        lo,
        hi,
        blocks: &blocks,
    };
    let coins = pool(syms.len(), f.a.threads, |k, w| {
        let sym = syms.get(k).ok_or_else(|| anyhow!("no symbol {k}"))?;
        f.coin(sym, &tmp.join(format!("w{w}")))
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
    write_out(a, &blocks, &syms, &coins)
}

fn write_out(a: &FetchArgs, blocks: &[Block], syms: &[String], coins: &[Coin]) -> Result<()> {
    let mut blows =
        String::from("coin\tsym\tsd\tt_blow_ms\tmove_pct\twindow_ms\tprice\tref_price\n");
    let mut levels = String::from(LEVELS_HEAD);
    let mut days =
        String::from("sym\tday\tusd\tstep_e8\trows\trpi_rows\tprints\tgz_bytes\trpi_col\n");
    let mut files = String::from("coin\tsym\tasked\tgot\tmissing\tkept\tno_candles\n");
    let (mut asked, mut got, mut missing, mut bytes, mut kept) =
        (0usize, 0usize, 0usize, 0u64, 0u64);
    let (mut unsorted, mut outside, mut inexact, mut bare) = (0u64, 0u64, 0u64, 0u64);
    for (k, (sym, c)) in syms.iter().zip(coins).enumerate() {
        let coin = k + 1;
        for r in &c.rows {
            writeln!(
                blows,
                "{coin}\t{sym}\t{}\t{}\t{:.4}\t{}\t{}\t{}",
                r.sd, r.t, r.move_pct, r.win_ms, r.price, r.ref_p
            )?;
        }
        for (with_rpi, r) in &c.levels {
            level_line(&mut levels, *with_rpi, sym, r)?;
        }
        for d in c.days.values() {
            writeln!(
                days,
                "{sym}\t{}\t{:.0}\t{}\t{}\t{}\t{}\t{}\t{}",
                d.day,
                d.usd,
                d.step,
                d.rows,
                d.rpi,
                d.prints,
                d.bytes,
                u8::from(d.rpi_col)
            )?;
            bytes += u64::try_from(d.bytes)?;
        }
        writeln!(
            files,
            "{coin}\t{sym}\t{}\t{}\t{}\t{}\t{}",
            c.asked,
            c.days.len(),
            c.missing,
            c.kept,
            u8::from(c.no_candles)
        )?;
        asked += c.asked;
        got += c.days.len();
        missing += c.missing;
        kept += c.kept;
        bare += u64::from(c.no_candles);
        unsorted += c.unsorted;
        outside += c.outside;
        inexact += c.px_inexact;
    }
    fs::write(a.out.join("blows.tsv"), blows)?;
    fs::write(a.out.join("levels.tsv"), levels)?;
    fs::write(a.out.join("days.tsv"), days)?;
    fs::write(a.out.join("files.tsv"), files)?;
    println!(
        "contracts {}, without candles (asked whole) {bare}; files asked {asked}, got {got}, missing {missing}, gz bytes {bytes}; days kept in the store {kept}",
        syms.len()
    );
    println!("files out of time order {unsorted}, rows outside their day {outside}, prices past 8 decimals {inexact}");
    for b in blocks {
        write_ctx(a, b, syms, coins)?;
    }
    Ok(())
}

/// The step of the last day before `day` with 1 000 prints or more.
fn step_before(days: &BTreeMap<i64, DayLine>, day: i64) -> Option<i64> {
    days.range(day - STEP_BACK..day)
        .rev()
        .find(|(_, d)| d.prints >= STEP_PRINTS && d.step > 0)
        .map(|(_, d)| d.step)
}

fn write_ctx(a: &FetchArgs, b: &Block, syms: &[String], coins: &[Coin]) -> Result<()> {
    let (t_lo, t_hi) = (b.t_lo(), b.t_hi());
    let dir = a.out.join("ctx").join(&b.key);
    fs::create_dir_all(&dir)?;
    let mut text = String::from("coin\tsym\tD\twend\tsrc\tdfl\n");
    let mut ticks = String::new();
    let (mut n, mut n_coins, mut lost, mut all) = (0u64, 0u64, 0u64, 0u64);
    let (mut own_day, mut other_step) = (0u64, 0u64);
    for (k, (sym, c)) in syms.iter().zip(coins).enumerate() {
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
        for (&day, line) in c.days.range(b.lo..b.hi).filter(|x| x.1.step > 0) {
            let before = step_before(&c.days, day);
            own_day += u64::from(before.is_none());
            other_step += u64::from(before.is_some_and(|s| s != line.step));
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
    fs::write(dir.join("windows.tsv"), text)?;
    fs::write(dir.join("tk.tsv"), "")?;
    fs::write(dir.join("rank.tsv"), "")?;
    fs::write(dir.join("ticks.tsv"), ticks)?;
    println!("block {}: windows {n} of {n_coins} coins, list blows {all} (outside the windows {lost}), coin-days with no full day before (own step) {own_day}, step of the last full day differs {other_step}", b.key);
    Ok(())
}

/// `alpha-wickentry bybit gate`: one coin-day written as the store writes it, read back through the engine's decoder; counts and extremes in the store's integers.
pub fn gate(a: &GateArgs) -> Result<()> {
    fs::create_dir_all(&a.out)?;
    let d = day_of(&a.day)?;
    let url = format!("{FILES}{}/{}{}.csv.gz", a.sym, a.sym, a.day);
    let gz = http::get(&url, &a.out.join("gate.tmp"))?.ok_or_else(|| anyhow!("{url}: 404"))?;
    let day = parse_day(BufReader::new(MultiGzDecoder::new(gz.as_slice())), d)?;
    let store = TickStore::open(&StoreOpts {
        dir: a.out.join("store"),
        cap_gb: 1,
        min_free_gb: 1,
    })?;
    let meta = SrcMeta {
        size: u64::try_from(gz.len())?,
        mtime_s: 0,
        mtime_ns: 0,
    };
    store.write(
        &a.sym,
        &a.day,
        &meta,
        &day_trades(&day.prints, d, day.px_inexact > 0)?,
    );
    let back = store
        .read_day(&a.sym, &a.day, &meta)
        .ok_or_else(|| anyhow!("the written day does not read back"))?;
    let path = store.path(&a.sym, &a.day);
    let engine = read_day_file(&path, d).ok_or_else(|| anyhow!("the engine refuses the day"))?;
    let px: Vec<i64> = back.ticks.iter().map(|t| t.px).collect();
    let size: u128 = back.qty.iter().map(|&q| u128::from(q)).sum();
    println!(
        "{} {} rows {} rpi {} prints {} engine_prints {} first {} last {} high {} low {} size_units {size} dec {}",
        a.sym,
        a.day,
        day.rows,
        day.rpi_rows,
        px.len(),
        engine.t.len(),
        px.first().copied().unwrap_or(0),
        px.last().copied().unwrap_or(0),
        px.iter().copied().max().unwrap_or(0),
        px.iter().copied().min().unwrap_or(0),
        back.qty_dec
    );
    Ok(())
}
