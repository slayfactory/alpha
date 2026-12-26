//! Sticks, quotes and prints of the five days. A quote file is one coin-day: `t_us, loc_us, bid, ask` (i64, price x1e8), `bid size, ask size` (f64), little endian.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickwalk::num::i64_from_f64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{ensure, Context, Result};

pub const DAY_MS: i64 = 86_400_000;
/// 1 Oct, 1 Nov, 1 Dec, 8 Dec 2026: the days the marks are read on.
pub const DISCOVERY: [i64; 4] = [20_727, 20_758, 20_788, 20_795];
/// 9 Dec 2026: read once, after the rule is committed.
pub const CHECK_DAY: i64 = 20_796;
/// A window kept around a stick, ms each side.
pub const WING: i64 = 60_000;

#[derive(Clone, Debug)]
pub struct Stick {
    pub coin: String,
    /// the stick's direction: +1 a rise, -1 a fall (our side is the other one)
    pub d: i64,
    pub t0: i64,
    pub ref_p: i64,
    pub step_pct: f64,
}

pub fn day_of(ms: i64) -> i64 {
    ms.div_euclid(DAY_MS)
}

pub fn date_of(day: i64) -> Result<String> {
    Ok(chrono::DateTime::from_timestamp(day * 86_400, 0)
        .context("no such day")?
        .format("%Y-%m-%d")
        .to_string())
}

/// A decimal string as price x1e8, exactly. Tardis writes the smallest prices as `2e-7`.
pub fn e8(s: &str) -> Option<i64> {
    if s.contains('e') {
        return s
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())
            .map(|x| i64_from_f64((x * 1e8).round()));
    }
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    let mut v = int.parse::<i64>().ok()?.checked_mul(100_000_000)?;
    let mut scale = 10_000_000_i64;
    for c in frac.chars() {
        let digit = i64::from(c.to_digit(10)?);
        v += digit * scale;
        scale /= 10;
    }
    Some(v)
}

/// The sticks of the five days (status ok, LYNUSDT out).
pub fn sticks(path: &Path) -> Result<Vec<Stick>> {
    sticks_in(path, |day| DISCOVERY.contains(&day) || day == CHECK_DAY)
}

/// The sticks of the days `keep` takes.
pub fn sticks_in(path: &Path, keep: impl Fn(i64) -> bool) -> Result<Vec<Stick>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["coin", "sd", "t0", "ref", "status", "step_pct"])?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [coin, sd, t0, ref_p, status, step] = tsv::fields(&line, &at)?;
        let t0: i64 = t0.parse()?;
        let day = day_of(t0);
        if status != "ok" || coin == "LYNUSDT" || !keep(day) {
            continue;
        }
        out.push(Stick {
            coin: coin.to_string(),
            d: -sd.parse::<i64>()?,
            t0,
            ref_p: e8(ref_p).with_context(|| format!("ref {ref_p}"))?,
            step_pct: step.parse()?,
        });
    }
    Ok(out)
}

/// The sticks of each coin-day.
pub fn by_coin_day(sticks: &[Stick]) -> BTreeMap<(i64, String), Vec<Stick>> {
    let mut out: BTreeMap<(i64, String), Vec<Stick>> = BTreeMap::new();
    for s in sticks {
        out.entry((day_of(s.t0), s.coin.clone()))
            .or_default()
            .push(s.clone());
    }
    out
}

/// The merged `[t0 - WING, t0 + WING]` of the sticks, ms.
pub fn windows(sticks: &[Stick]) -> Vec<(i64, i64)> {
    let mut w: Vec<(i64, i64)> = sticks.iter().map(|s| (s.t0 - WING, s.t0 + WING)).collect();
    w.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::new();
    for (a, b) in w {
        match out.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

pub fn inside(windows: &[(i64, i64)], t: i64) -> bool {
    let i = windows.partition_point(|w| w.0 <= t);
    i.checked_sub(1)
        .and_then(|i| windows.get(i))
        .is_some_and(|w| t <= w.1)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quote {
    /// exchange time, microseconds
    pub t: i64,
    /// arrival in Tokyo, microseconds (Tardis days; 0 in our recording)
    pub loc: i64,
    pub bid: i64,
    pub ask: i64,
    pub bsz: f64,
    pub asz: f64,
}

pub fn write_quotes(path: &Path, quotes: &[Quote]) -> Result<()> {
    let mut w = BufWriter::new(File::create(path)?);
    for q in quotes {
        for x in [q.t, q.loc, q.bid, q.ask] {
            w.write_all(&x.to_le_bytes())?;
        }
        for x in [q.bsz, q.asz] {
            w.write_all(&x.to_le_bytes())?;
        }
    }
    w.flush()?;
    Ok(())
}

/// The quotes of a coin-day, sorted by exchange time (stable: the file's order inside one time).
pub fn read_quotes(path: &Path) -> Result<Vec<Quote>> {
    let mut raw = Vec::new();
    File::open(path)
        .with_context(|| format!("open {}", path.display()))?
        .read_to_end(&mut raw)?;
    ensure!(raw.len() % 48 == 0, "torn quote file {}", path.display());
    let mut out = Vec::with_capacity(raw.len() / 48);
    for row in raw.chunks_exact(48) {
        let mut cell = row.chunks_exact(8).map(<[u8; 8]>::try_from);
        let mut next = || -> Result<[u8; 8]> { Ok(cell.next().context("short row")??) };
        out.push(Quote {
            t: i64::from_le_bytes(next()?),
            loc: i64::from_le_bytes(next()?),
            bid: i64::from_le_bytes(next()?),
            ask: i64::from_le_bytes(next()?),
            bsz: f64::from_le_bytes(next()?),
            asz: f64::from_le_bytes(next()?),
        });
    }
    out.sort_by_key(|q| q.t);
    Ok(out)
}

#[derive(Clone, Copy, Debug)]
pub struct Print {
    pub t: i64,
    pub p: i64,
    /// the buyer is the maker: a sale hit the bid
    pub bm: bool,
}

/// The prints of `[a, b)`, ms.
pub fn tape(tape: &mut CoinTape, a: i64, b: i64) -> Vec<Print> {
    let (s, _, bm) = tape.slice_usd_bm(a, b, a);
    s.t.iter()
        .zip(&s.pe8)
        .zip(&bm)
        .map(|((&t, &p), &bm)| Print { t, p, bm })
        .collect()
}

/// One print of the Tardis `trades` file, kept for its arrival time.
#[derive(Clone, Copy, Debug)]
pub struct Arrival {
    /// exchange time, ms
    pub t: i64,
    pub loc: i64,
    pub p: i64,
    /// a sale (the buyer is the maker)
    pub bm: bool,
}

pub fn read_arrivals(path: &Path) -> Result<Vec<Arrival>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["t_ms", "loc_us", "price_e8", "sell"])?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [t, loc, p, sell] = tsv::fields(&line, &at)?;
        out.push(Arrival {
            t: t.parse()?,
            loc: loc.parse()?,
            p: p.parse()?,
            bm: sell == "1",
        });
    }
    Ok(out)
}
