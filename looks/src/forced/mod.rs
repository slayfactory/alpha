//! TK-1125 H-566 (`kb/task/TK-1125/forced-elsewhere.md`): forced closing on OKX, Bybit and Bitget beside the stick. Three stages: `fetch` (the vendor's liquidation files and its
//! trades around the blows), `blind` (coverage, holes, sides, clock: no label), `read` (label, word, rows, the end). Prices only: no $ of ours, no lot, no exit.

mod blind;
mod data;
mod fetch;
mod read;
mod stats;
#[cfg(test)]
mod tests;

use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::{extend_last_day_to_month, CoinTape};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

pub const HOUR: i64 = 3_600_000;
pub const DAY: i64 = 86_400_000;
/// 1 October 2026 and 18 December 2026 as epoch days
pub const D0: i64 = 20_727;
pub const D1: i64 = 20_805;
const OPEN_BLOCKS: [i64; 14] = [1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27];

/// The venues; 0 = Binance (the vendor's files; its tape is our tick store).
pub const VENUES: [&str; 4] = ["binance_futures", "okx_futures", "bybit", "bitget_futures"];
pub const OTHER: std::ops::Range<usize> = 1..4;

pub fn venue_name(v: usize) -> &'static str {
    VENUES.get(v).copied().unwrap_or("?")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Stage {
    Fetch,
    Blind,
    Read,
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    stage: Stage,
    #[arg(long, default_value = "/data/tk1125/who-blow/marks25.tsv")]
    blows: PathBuf,
    #[arg(long, default_value = "/data/tk1125/forced-elsewhere")]
    out: PathBuf,
    /// the vendor's files and the extracts of its trades
    #[arg(long, default_value = "/dev/shm/tk1125-forced/raw")]
    raw: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    tape: PathBuf,
    /// venues (0 … 3) whose `side` is the side of the closed position, not of the forced order (proved by `blind`)
    #[arg(long, value_delimiter = ',')]
    flip: Vec<usize>,
    #[arg(long, default_value_t = 4)]
    threads: usize,
}

#[derive(Clone, Debug)]
pub struct Blow {
    pub coin: String,
    /// +1 the stick rises, -1 it falls
    pub dir: i64,
    pub t0: i64,
    pub t_e: i64,
    pub ref_px: f64,
    /// |ext / ref - 1|, known only after the stick's end
    pub size: f64,
    pub step_pct: f64,
    pub open: bool,
}

impl Blow {
    /// The span the other exchanges' trades are kept for.
    pub fn window(&self) -> (i64, i64) {
        (self.t0 - 70_000, self.t_e.max(self.t0) + 90_000)
    }
    pub fn day(&self) -> i64 {
        self.t0.div_euclid(DAY)
    }
}

pub fn block(day: i64) -> i64 {
    (day - D0).div_euclid(3) + 1
}

pub fn is_open(day: i64) -> bool {
    OPEN_BLOCKS.contains(&block(day))
}

/// The exchange's own notices that forbid new positions (`TK-1127/notice-trade-critic/ban.rs`): coin, from and to as (days after 1 October, hour, minute).
pub fn banned(coin: &str, t: i64) -> bool {
    let ms = |d: i64, h: i64, m: i64| ((D0 + d) * 1440 + h * 60 + m) * 60_000;
    [
        ("1000000BOB", ms(4, 8, 30), ms(4, 9, 0)),
        ("PROMPT", ms(4, 8, 30), ms(4, 9, 0)),
        ("PUMPBTC", ms(4, 8, 30), ms(4, 9, 0)),
        ("EPIC", ms(19, 8, 30), ms(19, 9, 0)),
        ("PTB", ms(20, 9, 30), ms(22, 9, 0)),
        ("MITO", ms(20, 9, 30), ms(22, 9, 0)),
        ("VELODROME", ms(27, 8, 30), ms(27, 9, 0)),
        ("HEI", ms(74, 8, 30), ms(74, 9, 0)),
        ("MOVR", ms(74, 8, 30), ms(74, 9, 0)),
        ("PNUT", ms(75, 11, 15), ms(76, 11, 30)),
        ("GUA", ms(75, 11, 15), ms(77, 9, 0)),
    ]
    .iter()
    .any(|&(c, a, z)| coin.strip_suffix("USDT") == Some(c) && t >= a && t < z + 60_000)
}

pub struct Blows {
    pub list: Vec<Blow>,
    pub all: usize,
    pub banned: usize,
    pub lyn: usize,
}

pub fn blows(path: &Path) -> Result<Blows> {
    let text = std::fs::read_to_string(path).context("blows")?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("head")?.split('\t').collect();
    let at = |n: &str| head.iter().position(|x| *x == n).context(n.to_string());
    let (c, sd, t0, rf, ext, te, step) = (
        at("coin")?,
        at("sd")?,
        at("t0")?,
        at("ref")?,
        at("ext")?,
        at("t_e")?,
        at("step_pct")?,
    );
    let mut out = Blows {
        list: Vec::new(),
        all: 0,
        banned: 0,
        lyn: 0,
    };
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let get = |i: usize| f.get(i).copied().context("short line");
        let t: i64 = get(t0)?.parse()?;
        let (r, e): (f64, f64) = (get(rf)?.parse()?, get(ext)?.parse()?);
        let day = t.div_euclid(DAY);
        let size = (e / r - 1.0).abs();
        if !(D0..=D1).contains(&day) || size < 0.05 {
            continue;
        }
        let coin = get(c)?.to_string();
        if coin == "LYNUSDT" {
            out.lyn += 1;
            continue;
        }
        out.all += 1;
        if banned(&coin, t) {
            out.banned += 1;
            continue;
        }
        out.list.push(Blow {
            coin,
            // sd is our side: we buy after a fall
            dir: -get(sd)?.parse::<i64>()?,
            t0: t,
            t_e: get(te)?.parse().unwrap_or(0),
            ref_px: r,
            size,
            step_pct: get(step)?.parse().unwrap_or(f64::NAN),
            open: is_open(day),
        });
    }
    out.list
        .sort_by(|a, b| (&a.coin, a.t0).cmp(&(&b.coin, b.t0)));
    Ok(out)
}

#[derive(Clone, Debug)]
pub struct Name {
    pub inst: String,
    pub ctval: f64,
    pub listed: bool,
    pub days: HashSet<i64>,
}

/// (venue, coin) -> the exchange's name; Binance's is the coin.
pub fn names(out: &Path) -> Result<HashMap<(usize, String), Name>> {
    let text = std::fs::read_to_string(out.join("names.tsv")).context("names.tsv")?;
    let mut map = HashMap::new();
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let [coin, venue, inst, ctval, listed, days] = f[..] else {
            anyhow::bail!("names line: {line}");
        };
        let v = VENUES.iter().position(|x| *x == venue).context("venue")?;
        map.insert(
            (v, coin.to_string()),
            Name {
                inst: inst.to_string(),
                ctval: ctval.parse().unwrap_or(f64::NAN),
                listed: listed == "1",
                days: days.split(',').filter_map(|d| d.parse().ok()).collect(),
            },
        );
    }
    Ok(map)
}

/// Whether the exchange may trade the coin that day: a candle says so, or nothing is known of it (the vendor's file then decides).
pub fn may_trade(n: &Name, day: i64) -> bool {
    n.days.contains(&day) || (n.days.is_empty() && !n.listed)
}

/// One print of Binance.
#[derive(Clone, Copy, Debug)]
pub struct Print {
    pub t: i64,
    pub p: f64,
    pub usd: f64,
    /// the buyer was the maker: a sell
    pub sell: bool,
}

/// What Binance's tape says of one blow.
pub struct Seen {
    /// the first print 5 % away from the reference
    pub t: i64,
    /// taker $ of the stick's way in the last second against the mean $ a second of the hour before
    pub push: f64,
    /// prints from `t0 - 70 s` to 200 s after the stick's end
    pub tape: Vec<Print>,
}

/// The first print 5 % away, from `t0` on.
pub fn known_at(tape: &[Print], b: &Blow) -> Option<i64> {
    let dir = if b.dir > 0 { 1.0 } else { -1.0 };
    tape.iter()
        .find(|x| x.t >= b.t0 && dir * (x.p - b.ref_px) >= 0.05 * b.ref_px - 1e-12 * b.ref_px)
        .map(|x| x.t)
}

pub fn push(tape: &[Print], t: i64, dir: i64) -> f64 {
    let (mut last, mut hour) = (0.0, 0.0);
    for x in tape {
        if x.t > t - 1000 && x.t <= t && x.sell == (dir < 0) {
            last += x.usd;
        }
        if x.t > t - 1000 - HOUR && x.t <= t - 1000 {
            hour += x.usd;
        }
    }
    last / (hour / 3600.0).max(1.0)
}

/// Binance's side of the blows: one entry a blow, `None` where the tape has no print 5 % away.
pub fn binance(tape: &Path, list: &[Blow], threads: usize) -> Result<Vec<Option<Seen>>> {
    extend_last_day_to_month((D1 + 1) * DAY);
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, b) in list.iter().enumerate() {
        by.entry(&b.coin).or_default().push(i);
    }
    let coins: Vec<_> = by.into_iter().collect();
    let parts = crate::markwho::parallel(coins.len(), threads, |k| {
        let Some((coin, at)) = coins.get(k) else {
            return Vec::new();
        };
        let mut t = CoinTape::new(tape, coin);
        at.iter()
            .filter_map(|&i| list.get(i).map(|b| (i, b)))
            .map(|(i, b)| {
                let (from, to) = (b.t0 - HOUR - 2000, b.t_e.max(b.t0) + 200_000);
                let (s, v, m) = t.slice_usd_bm(from, to, b.t0 - 2000);
                let all: Vec<Print> =
                    s.t.iter()
                        .zip(&s.pe8)
                        .zip(v.iter().zip(&m))
                        .map(|((&t, &p), (&usd, &sell))| Print {
                            t,
                            p: f64_from_i64(p) / 1e8,
                            usd,
                            sell,
                        })
                        .collect();
                let seen = known_at(&all, b).map(|at| Seen {
                    t: at,
                    push: push(&all, at, b.dir),
                    tape: all
                        .iter()
                        .copied()
                        .filter(|x| x.t >= b.t0 - 70_000)
                        .collect(),
                });
                (i, seen)
            })
            .collect::<Vec<_>>()
    })?;
    let mut out: Vec<Option<Seen>> = (0..list.len()).map(|_| None).collect();
    for (i, s) in parts.into_iter().flatten() {
        if let Some(x) = out.get_mut(i) {
            *x = s;
        }
    }
    Ok(out)
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    match a.stage {
        Stage::Fetch => fetch::run(a),
        Stage::Blind => blind::run(a),
        Stage::Read => read::run(a),
    }
}
