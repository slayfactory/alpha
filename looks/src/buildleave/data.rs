//! What the study reads: the blow list, the ticks, a coin's minute bars with its funding rows, the metrics files, the constituents.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use alpha::breakout::bars42::{decode_day, MAGIC_STORE};
use alpha::breakout::feat::pdcompat::{date_str, parse_f64};
use alpha::breakout::feat::trades::Csv;
use alpha::wickentry::book::tsv;
use alpha::wickentry::openint;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{ensure, Context, Result};

pub const MIN_MS: i64 = 60_000;
pub const DAY_MIN: i64 = 1440;
const DAY: usize = 1440;

#[derive(Clone)]
pub struct Blow {
    pub sym: String,
    /// +1 a fall (our buy), -1 a rise
    pub sd: i8,
    pub t: i64,
    pub ref_price: f64,
}

/// The rows of `<list>/blows.tsv` with `from <= t < to`.
pub fn blows(list: &Path, from: i64, to: i64) -> Result<Vec<Blow>> {
    let (head, lines) = tsv::open(&list.join("blows.tsv"))?;
    let at = tsv::places(&head, ["sym", "sd", "t_blow_ms", "ref_price"])?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [sym, sd, t, ref_price] = tsv::fields(&line, &at)?;
        let t: i64 = tsv::parse(t)?;
        if t >= from && t < to {
            out.push(Blow {
                sym: sym.to_string(),
                sd: tsv::parse::<i8>(sd)?.signum(),
                t,
                ref_price: tsv::parse(ref_price)?,
            });
        }
    }
    Ok(out)
}

/// (coin, day) -> the price step, of `<dir>/<month>/ticks.tsv`.
pub fn ticks(dir: &Path) -> Result<HashMap<(String, i64), f64>> {
    let mut out = HashMap::new();
    for month in std::fs::read_dir(dir).with_context(|| dir.display().to_string())? {
        let path = month?.path().join("ticks.tsv");
        if !path.exists() {
            continue;
        }
        let text = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
        for line in text.lines() {
            let mut f = line.split('\t');
            if let (Some(coin), Some(day), Some(step)) = (f.next(), f.next(), f.next()) {
                out.insert((coin.to_string(), tsv::parse(day)?), tsv::parse(step)?);
            }
        }
    }
    ensure!(!out.is_empty(), "{}: no ticks", dir.display());
    Ok(out)
}

fn word(b: &[u8], at: usize) -> Result<usize> {
    let s = b.get(at..at + 4).context("short bars")?;
    Ok(usize::try_from(u32::from_le_bytes(s.try_into()?))?)
}

fn long(b: &[u8], at: usize) -> Result<i64> {
    let s = b.get(at..at + 8).context("short bars")?;
    Ok(i64::from_le_bytes(s.try_into()?))
}

fn price(e8: i64) -> f64 {
    f64_from_i64(e8) / 1e8
}

/// A coin's minutes of the days read; minutes are numbers since 1970.
#[derive(Default)]
pub struct Bars {
    first: i64,
    high: Vec<i64>,
    low: Vec<i64>,
    close: Vec<i64>,
    /// (minute, rate), ascending
    pub fund: Vec<(i64, f64)>,
}

impl Bars {
    fn at(v: &[i64], first: i64, m: i64) -> Option<f64> {
        let i = usize::try_from(m - first).ok()?;
        v.get(i).copied().filter(|&x| x > 0).map(price)
    }
    pub fn high(&self, m: i64) -> Option<f64> {
        Self::at(&self.high, self.first, m)
    }
    pub fn low(&self, m: i64) -> Option<f64> {
        Self::at(&self.low, self.first, m)
    }
    pub fn close(&self, m: i64) -> Option<f64> {
        Self::at(&self.close, self.first, m)
    }
    /// The last close of the hour up to minute `m`.
    pub fn last_close(&self, m: i64) -> Option<f64> {
        (m - 59..=m).rev().find_map(|x| self.close(x))
    }
    pub fn empty(&self) -> bool {
        self.close.iter().all(|&x| x == 0)
    }
}

/// The monthly public funding files of a coin inside `first ..= last` (January is not opened): (minute, rate).
fn monthly_funds(
    dirs: &[PathBuf],
    sym: &str,
    first: i64,
    last: i64,
    out: &mut Vec<(i64, f64)>,
) -> Result<()> {
    let months: BTreeSet<String> = (first..=last)
        .map(|d| date_str(d).chars().take(7).collect())
        .collect();
    for month in months.iter().filter(|m| !m.ends_with("-01")) {
        let name = format!("{sym}-fundingRate-{month}");
        let Some(path) = dirs
            .iter()
            .map(|d| d.join(format!("{name}.zip")))
            .find(|p| p.is_file())
        else {
            continue;
        };
        let csv = Csv::from_zip(&path, &format!("{name}.csv"))?;
        let c = csv.columns(&["calc_time", "last_funding_rate"])?;
        let [t, r] = c.as_slice() else {
            anyhow::bail!("two columns");
        };
        for (t, r) in t.iter().zip(r) {
            let m = alpha::breakout::feat::pdcompat::parse_i64(t)?.div_euclid(MIN_MS);
            if m >= first * DAY_MIN && m < (last + 1) * DAY_MIN {
                out.push((m, parse_f64(r).with_context(|| path.display().to_string())?));
            }
        }
    }
    Ok(())
}

/// The minutes of `<root>/<SYM>.m42` over the days `first ..= last` and the funding rows of the store and of the monthly files; a
/// coin without a store file has no minutes.
pub fn bars(root: &Path, funds_in: &[PathBuf], sym: &str, first: i64, last: i64) -> Result<Bars> {
    let n = usize::try_from(last - first + 1)? * DAY;
    let mut out = Bars {
        first: first * DAY_MIN,
        high: vec![0; n],
        low: vec![0; n],
        close: vec![0; n],
        fund: Vec::new(),
    };
    monthly_funds(funds_in, sym, first, last, &mut out.fund)?;
    let path = root.join(format!("{sym}.m42"));
    if !path.exists() {
        return Ok(out);
    }
    let b = std::fs::read(&path).with_context(|| path.display().to_string())?;
    ensure!(
        b.get(..4) == Some(&MAGIC_STORE[..]),
        "{}: not m42",
        path.display()
    );
    let (days, funds) = (word(&b, 4)?, word(&b, 8)?);
    let mut cols = Box::new([0i64; 5 * DAY]);
    for i in 0..days {
        let at = 12 + 12 * i;
        let d = i64::from(i32::from_le_bytes(
            b.get(at..at + 4).context("short index")?.try_into()?,
        ));
        if d < first || d > last {
            continue;
        }
        let (off, len) = (word(&b, at + 4)?, word(&b, at + 8)?);
        decode_day(b.get(off..off + len).context("short chunk")?, &mut cols)?;
        let from = usize::try_from(d - first)? * DAY;
        for (k, column) in [(1, &mut out.high), (2, &mut out.low), (3, &mut out.close)] {
            let slot = column.get_mut(from..from + DAY).context("a day outside")?;
            slot.copy_from_slice(cols.get(k * DAY..(k + 1) * DAY).context("a column")?);
        }
    }
    let base = 12 + 12 * days;
    for k in 0..funds {
        let at = base + 24 * k;
        let m = long(&b, at)?;
        if m >= first * DAY_MIN && m < (last + 1) * DAY_MIN {
            out.fund.push((m, f64_from_i64(long(&b, at + 8)?) / 1e8));
        }
    }
    out.fund.sort_by_key(|r| r.0);
    out.fund.dedup_by_key(|r| r.0);
    Ok(out)
}

/// The daily metrics file of a coin in the stores' two layouts.
pub fn metrics_file(dirs: &[PathBuf], sym: &str, day: i64) -> Option<PathBuf> {
    let date = date_str(day);
    dirs.iter()
        .flat_map(|d| {
            [
                d.join(format!("{sym}-{date}.zip")),
                d.join(sym).join(format!("{sym}-metrics-{date}.zip")),
            ]
        })
        .find(|p| p.is_file())
}

/// What the files said about their own stamp.
#[derive(Default, Clone)]
pub struct Stamps {
    /// month -> (files read, files whose own rows say early, rows voting at the stamp, rows voting 5 minutes on)
    pub months: BTreeMap<String, [usize; 4]>,
    pub files: usize,
    pub early: usize,
    pub untold: usize,
    pub dropped: usize,
}

impl Stamps {
    pub fn add(&mut self, o: Self) {
        for (m, v) in o.months {
            let slot = self.months.entry(m).or_default();
            for (a, b) in slot.iter_mut().zip(v) {
                *a += b;
            }
        }
        self.files += o.files;
        self.early += o.early;
        self.untold += o.untold;
        self.dropped += o.dropped;
    }
}

/// Snapshot moment -> open interest over `days`. A file that tells its stamp is moved to the snapshot's moment; one that does not
/// keeps the stamp, except inside `early` (the days the early files stand in), where it is dropped.
pub fn series(
    dirs: &[PathBuf],
    sym: &str,
    days: &[i64],
    bars: &Bars,
    early: (i64, i64),
    stamps: &mut Stamps,
) -> Result<BTreeMap<i64, f64>> {
    let mut out = BTreeMap::new();
    for &day in days {
        let Some(path) = metrics_file(dirs, sym, day) else {
            continue;
        };
        let csv = Csv::from_zip(&path, &format!("{sym}-metrics-{}.csv", date_str(day)))?;
        let rows = openint::rows_of(&csv).with_context(|| path.display().to_string())?;
        // the price at the start of a minute is the close before it
        let marks: openint::Marks = rows
            .iter()
            .flat_map(|r| {
                let m = r.0.div_euclid(MIN_MS);
                [m, m + openint::STEP / MIN_MS]
            })
            .filter_map(|m| Some((m, bars.close(m - 1)?)))
            .collect();
        let (lag, at_stamp, later) = openint::lag_of(&rows, &marks);
        stamps.files += 1;
        let slot = stamps
            .months
            .entry(date_str(day).chars().take(7).collect())
            .or_default();
        for (a, b) in
            slot.iter_mut()
                .zip([1, usize::from(lag.is_some_and(|l| l != 0)), at_stamp, later])
        {
            *a += b;
        }
        let lag = match lag {
            Some(l) => {
                stamps.early += usize::from(l != 0);
                l
            }
            None => {
                stamps.untold += 1;
                if (early.0..=early.1).contains(&day) {
                    stamps.dropped += 1;
                    continue;
                }
                0
            }
        };
        for (t, oi, _) in rows {
            if oi > 0.0 {
                out.insert(t + lag, oi);
            }
        }
    }
    Ok(out)
}

/// Coin -> (cap, floor) of today's `fundingInfo.json`.
pub fn caps(path: &Path) -> Result<HashMap<String, (f64, f64)>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let json: serde_json::Value = serde_json::from_str(&text)?;
    let num = |e: &serde_json::Value, k: &str| -> Option<f64> { e.get(k)?.as_str()?.parse().ok() };
    let out: HashMap<_, _> = json
        .as_array()
        .context("not a list")?
        .iter()
        .filter_map(|e| {
            let sym = e.get("symbol")?.as_str()?.to_string();
            let cap = num(e, "adjustedFundingRateCap")?;
            let floor = num(e, "adjustedFundingRateFloor")?;
            Some((sym, (cap, floor)))
        })
        .collect();
    ensure!(!out.is_empty(), "{}: no caps", path.display());
    Ok(out)
}

pub const SPOT: [&str; 4] = ["binance", "elsewhere", "none", "unknown"];

/// Coin -> its place in `SPOT`, of today's index constituents.
pub fn spot(dir: &Path) -> Result<HashMap<String, usize>> {
    let mut out = HashMap::new();
    for entry in std::fs::read_dir(dir).with_context(|| dir.display().to_string())? {
        let path = entry?.path();
        // the fetch's own log sits beside the answers
        if path.extension().and_then(|x| x.to_str()) != Some("json") {
            continue;
        }
        let Some(sym) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let text = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
        let json: serde_json::Value = serde_json::from_str(&text)?;
        let names: Vec<&str> = json
            .get("constituents")
            .and_then(|c| c.as_array())
            .map(|c| {
                c.iter()
                    .filter_map(|e| e.get("exchange").and_then(|x| x.as_str()))
                    .collect()
            })
            .unwrap_or_default();
        let class = if names
            .iter()
            .any(|&n| n == "binance" || n.starts_with("binance_cross"))
        {
            0
        } else if names.iter().any(|&n| {
            !matches!(n, "binance_future" | "binance_alpha" | "aster")
                && !n.starts_with("pancake")
                && !n.starts_with("uniswap")
        }) {
            1
        } else if names.is_empty() {
            3
        } else {
            2
        };
        out.insert(sym.to_string(), class);
    }
    ensure!(!out.is_empty(), "{}: no constituents", dir.display());
    Ok(out)
}
