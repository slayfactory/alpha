//! The shut sample, made ready blind (`alpha-look fund-sec-files`): which coin-stamps it holds (rates and the premium index only, no
//! trade price), how many files and bytes, and the cuts of those files. Only sizes and counts are printed here.

use super::files;
use super::pred::{period_hours, Premium, HOUR_MS, MIN_MS};
use super::{cut, open_day, D0, DAY_MS, LAST};
use alpha::breakout::xgrid::xcols::date_of_day;
use alpha::wickwalk::num::{f64_from_u64, f64_from_usize};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

/// the order is laid at rates of this size and more
const BORDER: f64 = 0.003;
/// connections at once
const THREADS: usize = 16;
/// 1 January 2025 and 1 January 2026, days since 1970
const Y25: i64 = 20_089;
const Y26: i64 = 20_454;
/// a paid rate that is a whole number of these is read as the cap in force
const CAP_GRID: f64 = 0.0025;

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Stage {
    /// the coin-stamps of the shut sample and what their files weigh
    List,
    /// the cuts of those files (`--limit` for a first measure)
    Cut,
}

#[derive(clap::Args)]
pub struct FileArgs {
    #[arg(long)]
    stage: Stage,
    /// `list.tsv`, `need.tsv` and the manifests
    #[arg(long)]
    out: PathBuf,
    /// the stamps since 1 October 2026 (for the shut half)
    #[arg(long)]
    rates: Vec<PathBuf>,
    /// the premium zips of October - 18 December 2026
    #[arg(long)]
    premium: Option<PathBuf>,
    #[arg(long)]
    caps: Option<PathBuf>,
    #[arg(long)]
    cuts: Option<PathBuf>,
    /// stop when the cuts weigh more than this
    #[arg(long, default_value_t = 6.0)]
    max_gb: f64,
    /// only so many files, drawn by the seed 1: to measure the size before the pass
    #[arg(long)]
    limit: Option<usize>,
}

/// Run `f` over `jobs` on `THREADS` threads; the answers in the order of the jobs. The first error stops the rest.
fn pool<J: Sync, R: Send>(jobs: &[J], f: impl Fn(&J) -> Result<R> + Sync) -> Result<Vec<R>> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..THREADS {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(job) = jobs.get(i) else {
                    break;
                };
                let r = f(job);
                if r.is_err() {
                    next.store(jobs.len(), Ordering::Relaxed);
                }
                if let Ok(mut d) = done.lock() {
                    d.push((i, r));
                }
            });
        }
    });
    let mut parts = done
        .into_inner()
        .map_err(|_| anyhow::anyhow!("a thread died"))?;
    parts.sort_by_key(|p| p.0);
    parts.into_iter().map(|p| p.1).collect()
}

struct Row {
    coin: String,
    t: i64,
    pred: f64,
    paid: f64,
    hours: i64,
    capped: bool,
}

/// What one coin gave: its rows, the stamps it has, those paid past the border with no premium, those paid past it but predicted
/// under it.
#[derive(Default)]
struct Found {
    rows: Vec<Row>,
    stamps: usize,
    unread: Vec<(String, i64)>,
    missed: usize,
}

/// The cap is public before T and shows in the paid rate: a paid rate on the cap grid with a prediction beyond it is the cap.
pub fn capped(pred: f64, paid: f64) -> (f64, bool) {
    let steps = paid.abs() / CAP_GRID;
    let on_grid = steps >= 0.5 && (steps - steps.round()).abs() < 1e-6;
    if on_grid && pred * paid > 0.0 && pred.abs() > paid.abs() * 1.02 {
        return (paid, true);
    }
    (pred, false)
}

fn judge(found: &mut Found, coin: &str, t: i64, paid: f64, pred: Option<(f64, bool)>, hours: i64) {
    let Some((pred, was_capped)) = pred else {
        if paid.abs() >= BORDER {
            found.unread.push((coin.to_string(), t));
        }
        return;
    };
    if pred.abs() >= BORDER {
        found.rows.push(Row {
            coin: coin.to_string(),
            t,
            pred,
            paid,
            hours,
            capped: was_capped,
        });
    } else if paid.abs() >= BORDER {
        found.missed += 1;
    }
}

fn months_2025() -> impl Iterator<Item = String> {
    (1..=12).map(|m| format!("2025-{m:02}"))
}

/// The paid rates of `coin`, December 2024 - December 2025: ms (to the second) -> rate.
fn paid_2025(coin: &str) -> Result<BTreeMap<i64, f64>> {
    let mut out = BTreeMap::new();
    for month in std::iter::once("2024-12".to_string()).chain(months_2025()) {
        let path = format!(
            "{}/monthly/fundingRate/{coin}/{coin}-fundingRate-{month}.zip",
            files::UM
        );
        let mut rows: Vec<(i64, f64)> = Vec::new();
        files::lines_retried(&path, &mut rows, Vec::clear, |rows, line| {
            let mut col = line.split(',');
            if let (Some(t), Some(rate)) = (col.next(), col.nth(1)) {
                if let (Ok(t), Ok(rate)) = (t.parse::<i64>(), rate.parse::<f64>()) {
                    rows.push(((t + 500) / 1000 * 1000, rate));
                }
            }
            Ok(())
        })?;
        out.extend(rows);
    }
    Ok(out)
}

/// Every stamp of 2025 of one coin.
fn year(coin: &str) -> Result<Found> {
    let mut found = Found::default();
    if coin == "LYNUSDT" {
        return Ok(found);
    }
    let paid = paid_2025(coin)?;
    let times: Vec<i64> = paid.keys().copied().collect();
    let of_year: Vec<(i64, f64)> = paid
        .iter()
        .filter(|(&t, _)| (Y25 * DAY_MS..Y26 * DAY_MS).contains(&t))
        .map(|(&t, &r)| (t, r))
        .collect();
    if of_year.is_empty() {
        return Ok(found);
    }
    found.stamps = of_year.len();
    let want: Vec<(i64, i64)> = of_year
        .iter()
        .map(|&(t, _)| (t - period_hours(&times, t) * HOUR_MS, t - MIN_MS))
        .collect();
    let mut prem = Premium::default();
    let read = |prem: &mut Premium, path: String, want: &[(i64, i64)]| -> Result<()> {
        let mut rows: Vec<(i64, f64)> = Vec::new();
        files::lines_retried(&path, &mut rows, Vec::clear, |rows, line| {
            if let Some((t, close)) = Premium::parse(line) {
                if want.iter().any(|&(a, b)| t >= a && t < b) {
                    rows.push((t, close));
                }
            }
            Ok(())
        })?;
        for (t, close) in rows {
            prem.insert(t, close);
        }
        Ok(())
    };
    let base = format!(
        "{}/monthly/premiumIndexKlines/{coin}/1m/{coin}-1m",
        files::UM
    );
    if of_year
        .first()
        .is_some_and(|&(t, _)| t < Y25 * DAY_MS + 8 * HOUR_MS)
    {
        let eve = format!(
            "{}/daily/premiumIndexKlines/{coin}/1m/{coin}-1m-2024-12-31.zip",
            files::UM
        );
        read(&mut prem, eve, &want)?;
    }
    for month in months_2025() {
        read(&mut prem, format!("{base}-{month}.zip"), &want)?;
    }
    for (t, paid) in of_year {
        let hours = period_hours(&times, t);
        let pred = prem.rate(t, hours).map(|p| capped(p, paid));
        judge(&mut found, coin, t, paid, pred, hours);
    }
    Ok(found)
}

/// The stamps of the shut half of 2026, by the open half's own rule (the caps of `fundingInfo`).
fn half(
    coin: &str,
    paid: &BTreeMap<i64, f64>,
    premium: &Path,
    cap: Option<(f64, f64)>,
) -> Result<Found> {
    let mut found = Found::default();
    if coin == "LYNUSDT" {
        return Ok(found);
    }
    let times: Vec<i64> = paid.keys().copied().collect();
    let shut: Vec<(i64, f64)> = paid
        .iter()
        .filter(|(&t, _)| {
            let day = t.div_euclid(DAY_MS);
            (D0..=LAST).contains(&day) && !open_day(day)
        })
        .map(|(&t, &r)| (t, r))
        .collect();
    if shut.is_empty() {
        return Ok(found);
    }
    found.stamps = shut.len();
    let want: Vec<(i64, i64)> = shut
        .iter()
        .map(|&(t, _)| (t - period_hours(&times, t) * HOUR_MS, t - MIN_MS))
        .collect();
    let prem = super::run::premium(premium, coin, &want)?;
    for (t, paid) in shut {
        let hours = period_hours(&times, t);
        let pred = prem.rate(t, hours).map(|p| match cap {
            Some((floor, top)) => (p.clamp(floor, top), p < floor || p > top),
            None => (p, false),
        });
        judge(&mut found, coin, t, paid, pred, hours);
    }
    Ok(found)
}

/// coin -> stamp -> (predicted, paid, hours of the period)
pub type List = BTreeMap<String, BTreeMap<i64, (f64, f64, i64)>>;

/// coin -> the stamps of the list
pub fn read_list(path: &Path) -> Result<List> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut out = List::new();
    for line in text.lines().skip(1) {
        let mut c = line.split('\t').skip(1);
        let (Some(coin), Some(t), Some(pred), Some(paid), Some(hours)) =
            (c.next(), c.next(), c.next(), c.next(), c.next())
        else {
            anyhow::bail!("a short row in {}", path.display());
        };
        out.entry(coin.to_string())
            .or_default()
            .insert(t.parse()?, (pred.parse()?, paid.parse()?, hours.parse()?));
    }
    Ok(out)
}

fn sample(day: i64) -> &'static str {
    if day < D0 {
        "2025"
    } else {
        "shut2026"
    }
}

fn gigabytes(bytes: u64) -> f64 {
    f64_from_u64(bytes) / 1e9
}

fn list(a: &FileArgs) -> Result<String> {
    let premium = a.premium.as_deref().context("--premium")?;
    let caps = super::run::caps(a.caps.as_deref().context("--caps")?)?;
    let paid = super::run::rates(&a.rates)?;
    let coins = files::coins("daily/aggTrades")?;
    let of_2025 = pool(&coins, |c| year(c))?;
    let shut: Vec<(&String, &BTreeMap<i64, f64>)> = paid.iter().collect();
    let of_2026 = pool(&shut, |&(c, stamps)| {
        half(c, stamps, premium, caps.get(c).copied())
    })?;
    std::fs::create_dir_all(&a.out)?;
    let mut text = String::from("sample\tcoin\tstamp_ms\tpredicted\tpaid\thours\tcapped\n");
    let mut report = format!("coins with a public aggTrades folder: {}\n", coins.len());
    let mut stamps_of: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for (name, found) in [("2025", &of_2025), ("shut2026", &of_2026)] {
        let rows: Vec<&Row> = found.iter().flat_map(|f| &f.rows).collect();
        for r in &rows {
            text += &format!(
                "{name}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                r.coin,
                r.t,
                r.pred,
                r.paid,
                r.hours,
                u8::from(r.capped)
            );
            stamps_of.entry(r.coin.clone()).or_default().push(r.t);
        }
        for (side, keep) in [("buys", -1.0), ("positive", 1.0)] {
            let of: Vec<&&Row> = rows.iter().filter(|r| r.pred * keep > 0.0).collect();
            let coins: BTreeSet<&str> = of.iter().map(|r| r.coin.as_str()).collect();
            let days: BTreeSet<i64> = of.iter().map(|r| r.t.div_euclid(DAY_MS)).collect();
            let times: BTreeSet<i64> = of.iter().map(|r| r.t).collect();
            report += &format!(
                "{name} {side}: coin-stamps {} coins {} days {} stamps {} capped {}\n",
                of.len(),
                coins.len(),
                days.len(),
                times.len(),
                of.iter().filter(|r| r.capped).count()
            );
        }
        report += &format!(
            "{name}: all stamps read {} paid past the border with no premium {} paid past it but predicted under {}\n",
            found.iter().map(|f| f.stamps).sum::<usize>(),
            found.iter().map(|f| f.unread.len()).sum::<usize>(),
            found.iter().map(|f| f.missed).sum::<usize>(),
        );
    }
    std::fs::write(a.out.join("list.tsv"), text)?;
    let mut unread = String::from("sample\tcoin\tstamp_ms\n");
    for (name, found) in [("2025", &of_2025), ("shut2026", &of_2026)] {
        for (coin, t) in found.iter().flat_map(|f| &f.unread) {
            unread += &format!("{name}\t{coin}\t{t}\n");
        }
    }
    std::fs::write(a.out.join("no-premium.tsv"), unread)?;

    // what the files weigh, by the listing's own sizes
    let want = cut::wanted(&stamps_of);
    let names: Vec<&String> = stamps_of.keys().collect();
    let listed = pool(&names, |c| files::sizes("daily/aggTrades", c))?;
    let listed: BTreeMap<&String, BTreeMap<String, u64>> =
        names.iter().copied().zip(listed).collect();
    let mut need = String::from("sample\tcoin\tdate\tbytes\n");
    let mut sums: BTreeMap<&str, (usize, u64, usize)> = BTreeMap::new();
    for (coin, day) in want.keys() {
        let date = date_of_day(*day);
        let file = format!("{coin}-aggTrades-{date}.zip");
        let size = listed.get(coin).and_then(|m| m.get(&file)).copied();
        let e = sums.entry(sample(*day)).or_default();
        match size {
            Some(s) => {
                e.0 += 1;
                e.1 += s;
            }
            None => e.2 += 1,
        }
        need += &format!(
            "{}\t{coin}\t{date}\t{}\n",
            sample(*day),
            size.map_or_else(String::new, |s| s.to_string())
        );
    }
    for (name, (files, bytes, missing)) in &sums {
        report += &format!(
            "{name}: files {files} to stream {:.1} GB, coin-days without a file {missing}\n",
            gigabytes(*bytes)
        );
    }
    std::fs::write(a.out.join("need.tsv"), need)?;
    std::fs::write(a.out.join("list-counts.txt"), &report)?;
    Ok(report)
}

fn sha256(path: &Path) -> Result<String> {
    let out = Command::new("sha256sum")
        .arg(path)
        .output()
        .context("sha256sum")?;
    Ok(String::from_utf8(out.stdout)?
        .split_whitespace()
        .next()
        .context("sha256")?
        .to_string())
}

/// One coin-day's file cut: a manifest row, or a drop row.
fn one(
    dir: &Path,
    coin: &str,
    day: i64,
    want: &cut::Want,
    written: &AtomicU64,
) -> Result<(String, String)> {
    let date = date_of_day(day);
    let name = sample(day);
    let Some((cut, total)) = cut::stream(coin, day, want)? else {
        return Ok((
            String::new(),
            format!(
                "{name}\t{coin}\t{date}\t{}\tno public file\n",
                want.stamps.len()
            ),
        ));
    };
    let path = cut::path(dir, coin, day);
    let bytes = cut::save(&path, &cut)?;
    written.fetch_add(bytes, Ordering::Relaxed);
    Ok((
        format!(
            "{name}\t{coin}\t{date}\t{}\t{total}\t{}\t{bytes}\t{}\n",
            want.stamps.len(),
            cut.tape.t.len(),
            sha256(&path)?
        ),
        String::new(),
    ))
}

fn cuts(a: &FileArgs) -> Result<String> {
    let dir = a.cuts.as_deref().context("--cuts")?;
    let list = read_list(&a.out.join("list.tsv"))?;
    let stamps: BTreeMap<String, Vec<i64>> = list
        .iter()
        .map(|(c, m)| (c.clone(), m.keys().copied().collect()))
        .collect();
    let want = cut::wanted(&stamps);
    let mut jobs: Vec<(&(String, i64), &cut::Want)> = want.iter().collect();
    let all = jobs.len();
    if let Some(limit) = a.limit {
        let mut rng = super::cells::Rng(1);
        for i in 0..jobs.len() {
            let j = i + rng.below(jobs.len() - i);
            jobs.swap(i, j);
        }
        jobs.truncate(limit);
    }
    let written = AtomicU64::new(0);
    let done = pool(&jobs, |&((coin, day), w)| {
        anyhow::ensure!(
            gigabytes(written.load(Ordering::Relaxed)) <= a.max_gb,
            "the cuts are over {} GB, stopped",
            a.max_gb
        );
        one(dir, coin, *day, w, &written)
    })?;
    let mut manifest = String::from(
        "sample\tcoin\tdate\tstamps\tprints_in_file\tprints_kept\tcut_bytes\tsha256\n",
    );
    let mut drops = String::from("sample\tcoin\tdate\tstamps\twhy\n");
    for (row, drop) in &done {
        manifest += row;
        drops += drop;
    }
    std::fs::write(a.out.join("cuts.tsv"), manifest)?;
    std::fs::write(a.out.join("drops-2025.tsv"), drops.as_bytes())?;
    let bytes = written.load(Ordering::Relaxed);
    let missing = done.iter().filter(|d| !d.1.is_empty()).count();
    Ok(format!(
        "files cut {} of {all}, without a public file {missing}, cuts {:.2} GB (all of them at this size: {:.2} GB)",
        jobs.len() - missing,
        gigabytes(bytes),
        gigabytes(bytes) * f64_from_usize(all) / f64_from_usize(jobs.len().max(1))
    ))
}

pub fn run(a: &FileArgs) -> Result<String> {
    match a.stage {
        Stage::List => list(a),
        Stage::Cut => cuts(a),
    }
}
