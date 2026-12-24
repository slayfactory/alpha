//! The coins: mark rows, the futures' last price up to each stamp (kept beside the rows), today's weights; the random draw.

use super::stats::{item, slot, val};
use super::{f2, gap, m1, m2, Args};
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::{CoinTape, DAY_MS};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// 1 October 2026 and 18 December 2026, days since 1970.
pub const FIRST_DAY: i64 = 20_727;
pub const LAST_DAY: i64 = 20_805;
pub const HOUR_MS: i64 = 3_600_000;
/// The futures' last price is taken up to the stamp less these, ms.
pub const OFF: [i64; 5] = [0, 100, 500, 950, 1950];

/// The contracts of a list file, LYNUSDT out (В-356).
pub fn symbols(path: &Path) -> Result<Vec<String>> {
    let text = fs::read_to_string(path).with_context(|| format!("symbols {}", path.display()))?;
    Ok(text
        .split([',', '\n', '\r'])
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "LYNUSDT")
        .map(str::to_string)
        .collect())
}

/// Today's weight of our own futures in the index; `None` = no answer with constituents.
pub fn weight(dir: &Path, sym: &str) -> Option<f64> {
    let text = fs::read_to_string(dir.join(format!("{sym}.json"))).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let list = v.get("constituents")?.as_array()?;
    if list.is_empty() {
        return None;
    }
    let mut w = 0.0;
    for c in list {
        if c.get("exchange")?.as_str()? == "binance_future" {
            w += c.get("weight")?.as_str()?.parse::<f64>().ok()?;
        }
    }
    Some(w)
}

/// symbol -> listed before 1 June 2026.
fn old_listing(path: &Path) -> Result<HashMap<String, bool>> {
    let text = fs::read_to_string(path).with_context(|| format!("contracts {}", path.display()))?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("contracts head")?.split(',').collect();
    let col = |n: &str| {
        head.iter()
            .position(|x| *x == n)
            .context("contracts column")
    };
    let (s, d) = (col("symbol")?, col("onboard_date")?);
    Ok(lines
        .filter_map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            Some(((*f.get(s)?).to_string(), *f.get(d)? < "2026-06-01"))
        })
        .collect())
}

/// One coin of one set.
pub struct Coin {
    pub id: usize,
    pub name: String,
    pub t: Vec<i64>,
    /// mark, index x 1e8
    pub m: Vec<i64>,
    pub i: Vec<i64>,
    /// the futures' last price x 1e8 up to `t - OFF[k]`, 0 = no print in the hour before the day or the day
    pub f: [Vec<i64>; 5],
    /// the rows before this one that follow one another a second apart
    pub run: Vec<u32>,
    pub w: Option<f64>,
    pub old: bool,
    /// mean traded $ a day, over the days read
    pub usd_day: f64,
}

impl Coin {
    pub fn mark(&self, j: usize) -> f64 {
        f64_from_i64(val(&self.m, j)) / 1e8
    }
    pub fn index(&self, j: usize) -> f64 {
        f64_from_i64(val(&self.i, j)) / 1e8
    }
    pub fn fut(&self, k: usize, j: usize) -> f64 {
        f64_from_i64(val(item(&self.f, k).as_slice(), j)) / 1e8
    }
    /// `today's weight` as a group.
    pub fn group(&self) -> &'static str {
        match self.w {
            None => "no weights",
            Some(w) if w <= 0.0 => "own 0",
            Some(w) if w < 0.25 => "own under 0.25",
            Some(_) => "own 0.25+",
        }
    }
}

fn rows(dir: &Path, sym: &str) -> (Vec<i64>, Vec<i64>, Vec<i64>) {
    let raw = fs::read(dir.join(format!("{sym}.mk"))).unwrap_or_default();
    let (mut t, mut m, mut i) = (Vec::new(), Vec::new(), Vec::new());
    for r in raw.chunks_exact(24) {
        let g = |a: usize| {
            let mut b = [0u8; 8];
            b.copy_from_slice(r.get(a..a + 8).unwrap_or(&[0; 8]));
            i64::from_le_bytes(b)
        };
        let at = g(0);
        if (FIRST_DAY * DAY_MS..(LAST_DAY + 1) * DAY_MS).contains(&at) && g(8) > 0 && g(16) > 0 {
            t.push(at);
            m.push(g(8));
            i.push(g(16));
        }
    }
    (t, m, i)
}

/// The futures' prices of a coin's rows from the tape; the mean traded $ a day beside them.
fn from_tape(root: &Path, sym: &str, t: &[i64]) -> ([Vec<i64>; 5], f64) {
    let mut out: [Vec<i64>; 5] = std::array::from_fn(|_| vec![0; t.len()]);
    let mut tape = CoinTape::with_last_day(root, sym, LAST_DAY);
    let (mut usd, mut days, mut a) = (0.0, 0.0, 0);
    while a < t.len() {
        let day = val(&t, a).div_euclid(DAY_MS);
        let b = a + t
            .get(a..)
            .unwrap_or(&[])
            .partition_point(|&x| x.div_euclid(DAY_MS) == day);
        let lo = day * DAY_MS - HOUR_MS;
        let (sl, v) = tape.slice_usd(lo, (day + 1) * DAY_MS, day * DAY_MS);
        if !sl.t.is_empty() {
            let from = sl.t.partition_point(|&x| x < day * DAY_MS);
            usd += v.get(from..).map_or(0.0, |s| s.iter().sum());
            days += 1.0;
        }
        for (k, off) in OFF.iter().enumerate() {
            for j in a..b {
                let n = sl.t.partition_point(|&x| x <= val(&t, j) - off);
                *slot(slot(&mut out, k).as_mut_slice(), j) =
                    n.checked_sub(1).map_or(0, |p| val(&sl.pe8, p));
            }
        }
        a = b;
    }
    (out, if days > 0.0 { usd / days } else { 0.0 })
}

/// The kept file: the mean $ a day (f64), then five i64 a row.
fn cached(path: &Path, n: usize) -> Option<([Vec<i64>; 5], f64)> {
    let raw = fs::read(path).ok()?;
    if raw.len() != 8 + n * 40 {
        return None;
    }
    let mut it = raw.chunks_exact(8).map(|c| {
        let mut b = [0u8; 8];
        b.copy_from_slice(c);
        b
    });
    let usd = f64::from_le_bytes(it.next()?);
    let mut out: [Vec<i64>; 5] = std::array::from_fn(|_| Vec::with_capacity(n));
    for col in &mut out {
        col.extend(it.by_ref().take(n).map(i64::from_le_bytes));
    }
    Some((out, usd))
}

fn load(
    a: &Args,
    dir: &Path,
    cache: &Path,
    sym: &str,
    id: usize,
    old: bool,
) -> Result<Option<Coin>> {
    let (t, m, i) = rows(dir, sym);
    if t.len() < 2 {
        return Ok(None);
    }
    let path = cache.join(format!("{sym}.fp"));
    let (f, usd_day) = if let Some(x) = cached(&path, t.len()) {
        x
    } else {
        let (f, usd) = from_tape(&a.tape, sym, &t);
        let mut raw = Vec::with_capacity(8 + t.len() * 40);
        raw.extend_from_slice(&usd.to_le_bytes());
        for x in f.iter().flatten() {
            raw.extend_from_slice(&x.to_le_bytes());
        }
        fs::write(&path, raw).with_context(|| format!("cache {}", path.display()))?;
        (f, usd)
    };
    let mut run = vec![0u32; t.len()];
    for j in 1..t.len() {
        if (500..=1500).contains(&(val(&t, j) - val(&t, j - 1))) {
            *slot(&mut run, j) = val(&run, j - 1) + 1;
        }
    }
    Ok(Some(Coin {
        id,
        name: sym.to_string(),
        t,
        m,
        i,
        f,
        run,
        w: weight(&a.weights, sym),
        old,
        usd_day,
    }))
}

/// What one thread gathers.
#[derive(Default)]
struct Got {
    m1: m1::Acc,
    m2: m2::Acc,
    f2: f2::Acc,
    gap: gap::Acc,
    coins: Vec<(usize, String)>,
}

/// The pass: every set, one coin a time on each thread, all tables.
pub fn read(a: &Args) -> Result<()> {
    let syms = symbols(&a.symbols)?;
    let old = old_listing(&a.contracts)?;
    for spec in &a.set {
        let (set, dir) = spec.split_once('=').context("--set name=dir")?;
        let cache = a.cache.join(set);
        fs::create_dir_all(&cache)?;
        let next = AtomicUsize::new(0);
        let total: Mutex<Got> = Mutex::new(Got::default());
        std::thread::scope(|s| -> Result<()> {
            let workers: Vec<_> = (0..a.threads)
                .map(|_| {
                    s.spawn(|| -> Result<()> {
                        let mut got = Got::default();
                        loop {
                            let n = next.fetch_add(1, Ordering::Relaxed);
                            let Some(sym) = syms.get(n) else { break };
                            let is_old = old.get(sym).copied().unwrap_or(false);
                            let Some(c) = load(a, Path::new(dir), &cache, sym, n, is_old)? else {
                                continue;
                            };
                            got.coins.push((
                                n,
                                format!(
                                    "{}\t{}\t{}\t{:.0}\t{}\t{}",
                                    c.name,
                                    c.w.map_or("-".to_string(), |w| w.to_string()),
                                    c.group(),
                                    c.usd_day,
                                    c.old,
                                    c.t.len()
                                ),
                            ));
                            got.m1.coin(&c);
                            got.m2.coin(&c);
                            got.f2.coin(&c);
                            got.gap.coin(&c);
                        }
                        let mut all = total.lock().map_err(|_| anyhow::anyhow!("lock"))?;
                        all.m1.merge(got.m1);
                        all.m2.merge(got.m2);
                        all.f2.merge(got.f2);
                        all.gap.merge(got.gap);
                        all.coins.extend(got.coins);
                        Ok(())
                    })
                })
                .collect();
            for w in workers {
                w.join()
                    .map_err(|_| anyhow::anyhow!("a reader thread fell"))??;
            }
            Ok(())
        })?;
        let mut all = total.into_inner().map_err(|_| anyhow::anyhow!("lock"))?;
        all.coins.sort();
        let out = a.out.join(set);
        fs::create_dir_all(&out)?;
        let mut coins = String::from("sym\tweight\tgroup\tusd_day\told\trows\n");
        for (_, line) in &all.coins {
            let _ = writeln!(coins, "{line}");
        }
        fs::write(out.join("coins.tsv"), coins)?;
        all.m1.write(&out)?;
        all.m2.write(&out)?;
        all.f2.write(&out)?;
        all.gap.write(&out)?;
        eprintln!("mark-mech {set}: {} coins", all.coins.len());
    }
    Ok(())
}

fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Coin-hours drawn evenly, without repeats, from the coin-days on which the tick store holds the contract.
pub fn draw(a: &Args) -> Result<()> {
    let syms = symbols(&a.symbols)?;
    let mut days: Vec<(usize, i64)> = Vec::new();
    for (n, sym) in syms.iter().enumerate() {
        for day in FIRST_DAY..=LAST_DAY {
            let date = chrono::DateTime::from_timestamp_millis(day * DAY_MS).context("date")?;
            let file = a
                .tape
                .join(sym)
                .join(format!("{sym}-{}.tk", date.format("%Y-%m-%d")));
            if file.exists() {
                days.push((n, day));
            }
        }
    }
    let space = u64::try_from(days.len())? * 24;
    anyhow::ensure!(space >= u64::try_from(a.n)?, "too few coin-hours");
    let mut state = a.seed;
    let mut got = std::collections::BTreeSet::new();
    while got.len() < a.n {
        let x = splitmix(&mut state) % space;
        got.insert((usize::try_from(x / 24)?, i64::try_from(x % 24)?));
    }
    let mut out = String::from("sym\tt_blow\n");
    let mut months: BTreeMap<String, usize> = BTreeMap::new();
    for (d, hour) in got {
        let (n, day) = val(&days, d);
        let t = day * DAY_MS + hour * HOUR_MS + HOUR_MS / 2;
        let _ = writeln!(out, "{}\t{t}", item(&syms, n));
        let date = chrono::DateTime::from_timestamp_millis(t).context("date")?;
        *months.entry(date.format("%Y-%m").to_string()).or_default() += 1;
    }
    fs::write(a.out.join("need-random.tsv"), out)?;
    println!(
        "contracts {} coin-days {} coin-hours {space} drawn {} seed {} by month {months:?}",
        syms.len(),
        days.len(),
        a.n,
        a.seed
    );
    Ok(())
}
