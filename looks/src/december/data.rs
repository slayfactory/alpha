//! What `december` reads: the minute store on the allowed days only, the engine's day table and ticks, the stored orders and lots.

use alpha::wickwalk::num::f64_from_i64;
use anyhow::{bail, ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

pub const DAY_MS: i64 = 86_400_000;
/// The price step of the day before over the price under this: the fine step.
pub const FINE: f64 = 0.0001;
const OUT: &str = "LYNUSDT";

/// Days since 1970-01-01 of a UTC date of 2026.
pub fn day_of(month: u32, day: u32) -> i64 {
    // a literal date: a wrong one must stop the run
    #[allow(clippy::expect_used)]
    let d = chrono::NaiveDate::from_ymd_opt(2026, month, day).expect("a date of 2026");
    d.signed_duration_since(chrono::NaiveDate::default())
        .num_days()
}

/// The two stretches of days that may be read: 1 February - 31 July and 1 October - 25 December 2026.
pub fn stretches() -> [(i64, i64); 2] {
    [
        (day_of(2, 1), day_of(7, 31)),
        (day_of(10, 1), day_of(12, 25)),
    ]
}

pub fn allowed(day: i64) -> bool {
    stretches().iter().any(|&(a, b)| (a..=b).contains(&day))
}

/// One coin's day of bars.
#[derive(Clone)]
pub struct Day {
    pub open: f64,
    pub close: f64,
    pub high: f64,
    pub low: f64,
    /// the close of every hour, NaN where the hour has no bar
    pub hours: [f64; 24],
}

pub struct Coin {
    pub days: BTreeMap<i64, Day>,
    /// the first and last day of the coin's bar index, whatever the days (no bar of a closed day is decoded)
    pub first: i64,
    pub last: i64,
    /// day -> sum of the funding rates of the day
    pub funding: BTreeMap<i64, f64>,
}

fn u32_at(b: &[u8], p: usize) -> Result<u32> {
    let s = b.get(p..p + 4).context("truncated")?;
    Ok(u32::from_le_bytes(s.try_into()?))
}

fn i64_at(b: &[u8], p: usize) -> Result<i64> {
    let s = b.get(p..p + 8).context("truncated")?;
    Ok(i64::from_le_bytes(s.try_into()?))
}

/// A day chunk's columns -> the day; `None` where no minute has a price.
pub fn day_of_columns(c: &[i64; 5 * 1440]) -> Option<Day> {
    let (mut open, mut close) = (0, 0);
    let (mut high, mut low) = (0i64, i64::MAX);
    let mut hours = [f64::NAN; 24];
    for i in 0..1440 {
        let (o, h, l, cl) = (c[i], c[1440 + i], c[2880 + i], c[4320 + i]);
        if cl <= 0 || l <= 0 {
            continue;
        }
        if open == 0 {
            open = o;
        }
        close = cl;
        high = high.max(h);
        low = low.min(l);
        hours[i / 60] = f64_from_i64(cl);
    }
    (close > 0).then_some(Day {
        open: f64_from_i64(open),
        close: f64_from_i64(close),
        high: f64_from_i64(high),
        low: f64_from_i64(low),
        hours,
    })
}

/// `<store>/<sym>.m42` on the allowed days; `None` = no file.
pub fn read_coin(store: &Path, sym: &str, funding_to: i64) -> Result<Option<Coin>> {
    let path = store.join(format!("{sym}.m42"));
    if !path.exists() {
        return Ok(None);
    }
    let b = std::fs::read(&path).with_context(|| path.display().to_string())?;
    ensure!(
        b.get(..4) == Some(&alpha::breakout::bars42::MAGIC_STORE[..]),
        "{}: not an .m42",
        path.display()
    );
    let (nd, nf) = (u32_at(&b, 4)? as usize, u32_at(&b, 8)? as usize);
    let mut coin = Coin {
        days: BTreeMap::new(),
        first: i64::MAX,
        last: i64::MIN,
        funding: BTreeMap::new(),
    };
    let mut chunk = Box::new([0i64; 5 * 1440]);
    for k in 0..nd {
        let at = 12 + k * 12;
        let day = i64::from(u32_at(&b, at)? as i32);
        coin.first = coin.first.min(day);
        coin.last = coin.last.max(day);
        if !allowed(day) {
            continue;
        }
        let (off, len) = (u32_at(&b, at + 4)? as usize, u32_at(&b, at + 8)? as usize);
        let z = b.get(off..off + len).context("truncated chunk")?;
        alpha::breakout::bars42::decode_day(z, &mut chunk)?;
        if let Some(d) = day_of_columns(&chunk) {
            coin.days.insert(day, d);
        }
    }
    let base = 12 + nd * 12;
    for k in 0..nf {
        let at = base + k * 24;
        let day = i64_at(&b, at)?.div_euclid(1440);
        if allowed(day) && day <= funding_to {
            *coin.funding.entry(day).or_insert(0.0) += f64_from_i64(i64_at(&b, at + 8)?) / 1e8;
        }
    }
    Ok(Some(coin))
}

/// A tab table with a head: the lines' fields of the named columns.
pub fn table<const N: usize>(path: &Path, names: [&str; N]) -> Result<Vec<[String; N]>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("no head")?.split('\t').collect();
    let mut at = [0usize; N];
    for (a, n) in at.iter_mut().zip(names) {
        *a = head
            .iter()
            .position(|h| *h == n)
            .with_context(|| format!("{}: no column {n}", path.display()))?;
    }
    let mut out = Vec::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let mut row: [String; N] = std::array::from_fn(|_| String::new());
        for (r, &a) in row.iter_mut().zip(&at) {
            *r = f
                .get(a)
                .with_context(|| format!("{}: short line", path.display()))?
                .to_string();
        }
        out.push(row);
    }
    Ok(out)
}

/// `days.tsv` of `blow-list`: (coin, day) -> turnover $, on the allowed days.
pub fn read_days(paths: &[PathBuf]) -> Result<HashMap<(String, i64), f64>> {
    let mut out = HashMap::new();
    for p in paths {
        for [sym, day, usd] in table(p, ["sym", "day", "usd"])? {
            let day: i64 = day.parse()?;
            if allowed(day) && sym != OUT {
                out.insert((sym, day), usd.parse()?);
            }
        }
    }
    Ok(out)
}

/// `ticks.tsv` of `ctx-db` (no head): (coin, day) -> the price step of the day before.
pub fn read_steps(paths: &[PathBuf]) -> Result<HashMap<(String, i64), f64>> {
    let mut out = HashMap::new();
    for p in paths {
        let text = std::fs::read_to_string(p).with_context(|| p.display().to_string())?;
        for line in text.lines() {
            let mut f = line.split('\t');
            let (Some(sym), Some(day), Some(step)) = (f.next(), f.next(), f.next()) else {
                bail!("{}: short line", p.display());
            };
            out.insert((sym.to_string(), day.parse()?), step.parse()?);
        }
    }
    Ok(out)
}

/// One stick of one grid: what became of its order.
#[derive(Clone)]
pub struct Stick {
    pub grid: usize,
    pub coin: String,
    pub long: bool,
    pub day: i64,
    pub fine: bool,
    pub sent: bool,
    pub filled: bool,
    pub t: i64,
}

/// `blow-orders.tsv` of the cell, one row a (coin, side, print) of a grid.
pub fn read_sticks(
    runs: &[PathBuf],
    cell: u32,
    steps: &HashMap<(String, i64), f64>,
) -> Result<Vec<Stick>> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (i, dir) in runs.iter().enumerate() {
        // the four grids of each of the two ranges come in the same order
        let grid = i % 4;
        let path = dir.join("blow-orders.tsv");
        for [c, coin, sd, t, gone, ext] in table(
            &path,
            ["cell", "coin", "sd", "t_blow_ms", "gone", "extreme"],
        )? {
            let t: i64 = t.parse()?;
            let day = t.div_euclid(DAY_MS);
            if c.parse::<u32>()? != cell || coin == OUT || !allowed(day) {
                continue;
            }
            if !seen.insert((grid, coin.clone(), sd.clone(), t)) {
                continue;
            }
            let ext: f64 = ext.parse()?;
            let fine = steps
                .get(&(coin.clone(), day))
                .is_some_and(|&s| s / ext < FINE);
            ensure!(
                matches!(gone.as_str(), "filled" | "wave" | "clock" | "not sent"),
                "{}: gone = {gone}",
                path.display()
            );
            out.push(Stick {
                grid,
                coin,
                long: sd == "1",
                day,
                fine,
                sent: gone != "not sent",
                filled: gone == "filled",
                t,
            });
        }
    }
    Ok(out)
}

#[derive(Clone)]
pub struct Lot {
    pub grid: usize,
    pub long: bool,
    pub day: i64,
    pub usd: f64,
    pub notional: f64,
}

/// `lots.tsv` of the site readers: the lots one 500 $ deposit a grid takes.
pub fn read_lots(paths: &[PathBuf]) -> Result<Vec<Lot>> {
    let mut out = Vec::new();
    for p in paths {
        for [phase, sd, t, usd, size] in
            table(p, ["phase", "sd", "t_in_ms", "usd_real", "size_usd"])?
        {
            let day = t.parse::<i64>()?.div_euclid(DAY_MS);
            if !allowed(day) {
                continue;
            }
            let grid = ["0", "250", "500", "750"]
                .iter()
                .position(|g| *g == phase)
                .with_context(|| format!("phase {phase}"))?;
            out.push(Lot {
                grid,
                long: sd == "1",
                day,
                usd: usd.parse()?,
                notional: size.parse()?,
            });
        }
    }
    Ok(out)
}
