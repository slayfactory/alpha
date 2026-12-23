//! `other late` (H-513): which exchange is the latest in Binance's burst. For every blow after Bybit moved (12 November 08:20 UTC, PS-1517's 1 070)
//! the trades of another exchange: when it made half of the blow, and who still took a price 1 % and more behind Binance's last print after
//! Binance's half. Counts only: no money of ours. Every set is chosen with hindsight (the blow is known only after it was made).
//! Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте».
//! The vendor's trade files of all these exchanges have the columns of Binance's; the time is `trade_time` (the exchange's).

use super::marks::{differences, median, Series};
use super::names::{to_bybit, Names};
use super::quotes::{fetch, MOVED};
use super::table::{get, text, write, Table};
use crate::wickentry::book::fetch::push_name;
use crate::wickentry::book::hour;
use crate::wickentry::book::HOUR_MS;
use crate::wickentry::bybit::reader::vendor_rows;
use crate::wickentry::tape::{CoinTape, ROOT};
use crate::wickwalk::num::f64_from_i64;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

const BASE: &str = "https://api.cryptohftdata.com/v1/download?file=";
const EXCHANGES: [&str; 6] = [
    "bybit",
    "okx_futures",
    "bitget_futures",
    "aster_futures",
    "hyperliquid_futures",
    "lighter",
];
const LAST_DAY: i64 = 20_805;
/// ms after Binance's half from which the prints are counted; the exchange's own distance + `OURS_MS` is added.
const OFFSETS: [i64; 7] = [0, 4, 5, 8, 20, 40, 60];
const OURS_MS: i64 = 4;
/// The added rows beside the decision's: ms after the exchange's distance.
const AFTER_MS: [i64; 3] = [OURS_MS, 8, 12];
/// Exchanges whose trade time is too coarse to be their engine's (`clock.tsv`: Aster's alt coins step by 50 ms, Hyperliquid's by a block): no
/// distance is stated for them.
const NO_DISTANCE: [&str; 2] = ["aster_futures", "hyperliquid_futures"];
/// The calm minutes of the receive times: from this long before `ref` to `CALM_TO_MS` before it, every `CALM_EVERY`th row.
const CALM_FROM_MS: i64 = 600_000;
const CALM_TO_MS: i64 = 60_000;
const CALM_EVERY: usize = 10;
/// The rush: this long from Binance's half.
const RUSH_MS: i64 = 100;
const TAKE_USD: f64 = 500.0;
const BEHIND_PCT: f64 = 1.0;
/// The second window ends at the other's half or this long after Binance's, whichever comes first.
const CAP_MS: i64 = 1_000;
/// A price further than this from Binance's (after the power of ten) before the blow is another asset.
const OFF_PCT: f64 = 5.0;
const WORD_BLOWS: usize = 24;
/// Trades before `ref` asked for: the 10 minutes of the standing difference and a lead for a quiet contract.
const LEAD_MS: i64 = 900_000;

#[derive(clap::Args, Debug)]
pub struct Args {
    /// `events.tsv` of `other events`
    #[arg(long)]
    pub events: PathBuf,
    /// `marks.tsv` of `other mark`
    #[arg(long)]
    pub marks: PathBuf,
    /// `bybit \t binance` names
    #[arg(long)]
    pub names: PathBuf,
    /// `<exchange>.json` of the vendor's symbol lists and `okx-instruments.json` (OKX's public contract sizes)
    #[arg(long)]
    pub symbols: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value = ROOT)]
    pub tick_root: PathBuf,
}

/// One blow of the set.
#[derive(Clone, Debug)]
pub struct Blow {
    pub event: usize,
    pub coin: String,
    /// +1 rise, -1 fall
    pub dir: f64,
    pub t_ref: i64,
    pub t_send: i64,
    /// Binance's half print
    pub half: i64,
    pub ref_price: f64,
    pub extreme: f64,
    /// Bybit's half of the marks less Binance's, ms
    pub bybit_lag: i64,
}

/// One print of the other exchange, in its own units.
#[derive(Clone, Copy, Debug)]
pub struct Tick {
    pub t: i64,
    /// the taker sold
    pub sell: bool,
    pub px: f64,
    pub qty: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Ok,
    NotListed,
    NoFile,
    /// a price with more than 8 decimals: the reader would cut it
    TooFine,
    /// no print at or before `ref`
    NoBase,
    /// its price is not Binance's by any power of ten
    OtherAsset,
}

impl Status {
    const ALL: [(Status, &'static str); 6] = [
        (Status::Ok, "covered"),
        (Status::NotListed, "not_listed"),
        (Status::NoFile, "file_missing"),
        (Status::TooFine, "price_too_fine"),
        (Status::NoBase, "no_print_before_ref"),
        (Status::OtherAsset, "other_asset"),
    ];
}

/// What one blow says of one exchange.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct One {
    pub status: Status,
    /// its half less Binance's, ms; `None` = it never made half up to T + 1 s
    pub lag: Option<i64>,
    /// its price unit to Binance's (a power of ten) and the standing difference, %
    pub factor: f64,
    pub standing: f64,
    /// prints of the blow's taker side from Binance's half on, up to the longer of its half and 1 s
    pub takers: usize,
    /// those of them 1 % and more behind Binance's last: (ms after Binance's half, $)
    pub behind: Vec<(i64, f64)>,
}

fn failed(status: Status) -> One {
    One {
        status,
        ..One::default()
    }
}

/// `x` sorted by time, in the exchange's units; `mult` = coins of one unit of its quantity (a contract size).
#[must_use]
pub fn evaluate(x: &[Tick], b: &Blow, bn: &Series, mult: f64) -> One {
    let raw = Series::new(x.iter().map(|k| (k.t, k.px)));
    let (Some((_, x0)), Some((_, b0))) = (raw.last_at(b.t_ref), bn.last_at(b.t_ref)) else {
        return failed(Status::NoBase);
    };
    let factor = 10f64.powi((b0 / x0).log10().round() as i32);
    let scaled = Series::new(x.iter().map(|k| (k.t, k.px * factor)));
    let base = x0 * factor;
    let off = |a: f64| a.abs() > OFF_PCT;
    let Some(standing) = median(differences(bn, &scaled, b.t_ref, 40)) else {
        return failed(Status::NoBase);
    };
    if off((b0 / base - 1.0) * 100.0) || off(standing) {
        return failed(Status::OtherAsset);
    }
    let blow = (b.extreme / b.ref_price - 1.0).abs();
    let half = scaled.first_move(base, b.dir, b.t_ref, b.t_send + CAP_MS, blow / 2.0);
    let lag = half.map(|h| h - b.half);
    let end = (b.half + CAP_MS).max(half.unwrap_or(b.half));
    let price = factor * (1.0 + standing / 100.0);
    let mut one = One {
        status: Status::Ok,
        lag,
        factor,
        standing,
        ..One::default()
    };
    // a taker of a rise buys, of a fall sells
    for k in x
        .iter()
        .filter(|k| k.t >= b.half && k.t < end && k.sell == (b.dir < 0.0))
    {
        one.takers += 1;
        let behind = bn.last_at(k.t).is_some_and(|(_, last)| {
            b.dir * (last / (k.px * price) - 1.0) * 100.0 >= BEHIND_PCT - 1e-9
        });
        if behind {
            one.behind.push((k.t - b.half, k.px * k.qty * mult));
        }
    }
    one
}

/// The $ behind from `k` ms after Binance's half up to the other's half (`capped`: or 1 s, so a half never made counts too).
#[must_use]
pub fn behind_from(o: &One, k: i64, capped: bool) -> f64 {
    let end = if capped {
        o.lag.unwrap_or(CAP_MS).min(CAP_MS)
    } else {
        o.lag.unwrap_or(i64::MIN)
    };
    o.behind
        .iter()
        .filter(|&&(dt, _)| dt >= k && dt < end)
        .fold(0.0, |s, &(_, usd)| s + usd)
}

/// The most frequent lag in the first 100 ms, the smaller of equals.
#[must_use]
pub fn distance(lags: &[i64]) -> Option<i64> {
    let mut hist = [0_usize; 100];
    for &l in lags {
        if let Some(n) = usize::try_from(l).ok().and_then(|l| hist.get_mut(l)) {
            *n += 1;
        }
    }
    let top = hist.iter().copied().max().filter(|&n| n > 0)?;
    hist.iter()
        .position(|&n| n == top)
        .and_then(|p| i64::try_from(p).ok())
}

/// The names a Binance contract may have on an exchange, the first listed wins.
#[must_use]
pub fn candidates(exchange: &str, coin: &str) -> Vec<String> {
    let base = coin.strip_suffix("USDT").unwrap_or(coin);
    let plain = ["1000000", "10000", "1000"]
        .iter()
        .find_map(|p| base.strip_prefix(p).filter(|r| !r.is_empty()))
        .unwrap_or(base);
    match exchange {
        "okx_futures" => vec![format!("{plain}-USDT-SWAP"), format!("{base}-USDT-SWAP")],
        "hyperliquid_futures" => vec![base.into(), format!("k{plain}"), plain.into()],
        "lighter" => vec![
            base.into(),
            format!("1000{plain}"),
            format!("k{plain}"),
            plain.into(),
        ],
        _ => vec![coin.into(), format!("{plain}USDT")],
    }
}

/// The symbol of each coin on the exchange, with the coins of one quantity unit.
fn names(
    a: &Args,
    exchange: &str,
    coins: &BTreeSet<&str>,
) -> Result<BTreeMap<String, (String, f64)>> {
    let mut out = BTreeMap::new();
    if exchange == "bybit" {
        let table = Names::read(&a.names)?;
        for &c in coins {
            if let Some(s) = to_bybit(&table, c) {
                out.insert(c.to_string(), (s, 1.0));
            }
        }
        return Ok(out);
    }
    let json = |p: PathBuf| -> Result<serde_json::Value> {
        let text = std::fs::read_to_string(&p).with_context(|| format!("read {}", p.display()))?;
        serde_json::from_str(&text).with_context(|| format!("{}: json", p.display()))
    };
    let list = json(a.symbols.join(format!("{exchange}.json")))?;
    let listed: BTreeSet<&str> = list
        .get("symbols")
        .and_then(serde_json::Value::as_array)
        .context("no symbols")?
        .iter()
        .filter_map(serde_json::Value::as_str)
        .collect();
    let mut sizes: HashMap<String, f64> = HashMap::new();
    if exchange == "okx_futures" {
        for i in json(a.symbols.join("okx-instruments.json"))?
            .get("data")
            .and_then(serde_json::Value::as_array)
            .context("no instruments")?
        {
            let word = |k: &str| i.get(k).and_then(serde_json::Value::as_str);
            let number = |k: &str| word(k).and_then(|s| s.parse::<f64>().ok());
            if let (Some(id), Some(v), Some(m)) =
                (word("instId"), number("ctVal"), number("ctMult"))
            {
                sizes.insert(id.to_string(), v * m);
            }
        }
    }
    for &c in coins {
        let Some(sym) = candidates(exchange, c)
            .into_iter()
            .find(|s| listed.contains(s.as_str()))
        else {
            continue;
        };
        let mult = if exchange == "okx_futures" {
            // a contract without a stated size cannot be turned into $
            match sizes.get(&sym) {
                Some(&v) => v,
                None => continue,
            }
        } else {
            1.0
        };
        out.insert(c.to_string(), (sym, mult));
    }
    Ok(out)
}

/// The recorder's time less the exchange's, ms, of one blow's calm minutes and of its rush.
#[derive(Clone, Default)]
struct Feed {
    calm: Vec<f64>,
    rush: Vec<f64>,
}

/// How fine a file's trade time is: rows, rows on a whole 10 and 100 ms; steps between its distinct times, those under 20 and 50 ms.
#[derive(Clone, Copy, Default)]
struct Grain {
    rows: u64,
    by_10: u64,
    by_100: u64,
    steps: u64,
    under_20: u64,
    under_50: u64,
}

impl Grain {
    fn add(&mut self, o: Grain) {
        self.rows += o.rows;
        self.by_10 += o.by_10;
        self.by_100 += o.by_100;
        self.steps += o.steps;
        self.under_20 += o.under_20;
        self.under_50 += o.under_50;
    }

    /// `times` sorted.
    fn of(times: impl Iterator<Item = i64>) -> Grain {
        let mut g = Grain::default();
        let mut last = None;
        for t in times {
            g.rows += 1;
            g.by_10 += u64::from(t % 10 == 0);
            g.by_100 += u64::from(t % 100 == 0);
            if let Some(l) = last.filter(|&l| l != t) {
                g.steps += 1;
                g.under_20 += u64::from(t - l < 20);
                g.under_50 += u64::from(t - l < 50);
            }
            last = Some(t);
        }
        g
    }
}

/// What one hour's file is asked for: (blow, from, to), and whether its whole-hour totals are wanted (the unit's check).
#[derive(Default)]
struct Job {
    spans: Vec<(usize, i64, i64)>,
    /// (blow, `ref`, Binance's half) of the same blows
    at: Vec<(i64, i64)>,
    total: Option<(String, i64)>,
}

struct Got {
    ticks: Vec<(usize, Vec<Tick>)>,
    missing: Vec<usize>,
    fine: Vec<usize>,
    feeds: Vec<(usize, Feed)>,
    grain: Grain,
    /// (symbol, hour, prints, quantity, price x quantity) of the whole file
    total: Option<(String, i64, usize, f64, f64)>,
    bytes: usize,
}

fn answer(body: Option<Vec<u8>>, job: &Job) -> Result<Got> {
    let mut got = Got {
        ticks: Vec::new(),
        missing: Vec::new(),
        fine: Vec::new(),
        feeds: Vec::new(),
        grain: Grain::default(),
        total: None,
        bytes: body.as_ref().map_or(0, Vec::len),
    };
    let Some(body) = body else {
        got.missing = job.spans.iter().map(|x| x.0).collect();
        return Ok(got);
    };
    let rows = vendor_rows(hour::trades(&body)?).0;
    let mut clocks = hour::clocks(&body)?;
    clocks.sort_by_key(|c| c.1);
    got.grain = Grain::of(clocks.iter().map(|c| c.1));
    let within = |from: i64, to: i64| {
        let a = clocks.partition_point(|c| c.1 < from);
        let z = clocks.partition_point(|c| c.1 < to);
        clocks.get(a..z.max(a)).unwrap_or_default().iter()
    };
    let late = |c: &(i64, i64)| (c.0 - c.1 * 1_000_000) as f64 / 1e6;
    for (&(blow, _, _), &(t_ref, half)) in job.spans.iter().zip(&job.at) {
        let calm = within(t_ref - CALM_FROM_MS, t_ref - CALM_TO_MS);
        let feed = Feed {
            calm: calm.step_by(CALM_EVERY).map(late).collect(),
            rush: within(half, half + RUSH_MS).map(late).collect(),
        };
        got.feeds.push((blow, feed));
    }
    let tick = |r: &hour::TradeRow| Tick {
        t: r.t,
        sell: r.sell,
        px: f64_from_i64(r.px) / 1e8,
        qty: r.qty as f64 / 10_f64.powi(i32::from(r.dec)),
    };
    for &(blow, from, to) in &job.spans {
        let a = rows.partition_point(|r| r.t < from);
        let inside: Vec<&hour::TradeRow> = rows.iter().skip(a).take_while(|r| r.t < to).collect();
        if inside.iter().any(|r| r.px_inexact) {
            got.fine.push(blow);
        }
        got.ticks
            .push((blow, inside.into_iter().map(tick).collect()));
    }
    got.total = job.total.as_ref().map(|(sym, h)| {
        let (mut qty, mut usd) = (0.0, 0.0);
        for k in rows.iter().map(tick) {
            qty += k.qty;
            usd += k.px * k.qty;
        }
        (sym.clone(), *h, rows.len(), qty, usd)
    });
    Ok(got)
}

fn url(exchange: &str, sym: &str, hour: i64) -> Result<String> {
    let at =
        chrono::DateTime::from_timestamp_millis(hour * HOUR_MS).context("hour out of range")?;
    let mut s = format!("{BASE}{exchange}/{}/", at.format("%Y-%m-%d/%H"));
    push_name(&mut s, sym)?;
    s.push_str("_trades.parquet");
    Ok(s)
}

/// The blows after the move, from the marks: the set of amendment 1 of H-509.
fn set(events: &Path, marks: &Path) -> Result<Vec<Blow>> {
    let t = Table::read(events)?;
    let [ev, ref_price, extreme] = t.places(["event", "ref_price", "extreme"])?;
    let mut prices: HashMap<usize, (f64, f64)> = HashMap::new();
    for r in &t.rows {
        prices.insert(get(r, ev)?, (get(r, ref_price)?, get(r, extreme)?));
    }
    let t = Table::read(marks)?;
    let [ev, coin, sd, listed, no_file, t_ref, send, hb, hy] = t.places([
        "event",
        "coin",
        "sd",
        "listed",
        "no_file",
        "t_ref_ms",
        "t_send_ms",
        "half_bn_ms",
        "half_by_ms",
    ])?;
    let mut out = Vec::new();
    for r in &t.rows {
        if text(r, listed)? != "1"
            || text(r, no_file)? != "0"
            || text(r, hb)? == "-"
            || text(r, hy)? == "-"
        {
            continue;
        }
        let half: i64 = get(r, hb)?;
        if half < MOVED {
            continue;
        }
        let event: usize = get(r, ev)?;
        let &(ref_price, extreme) = prices.get(&event).context("an event without its row")?;
        out.push(Blow {
            event,
            coin: text(r, coin)?.to_string(),
            // `sd` of the events: +1 = our order buys a fall
            dir: -f64::from(get::<i8>(r, sd)?),
            t_ref: get(r, t_ref)?,
            t_send: get(r, send)?,
            half,
            ref_price,
            extreme,
            bybit_lag: get::<i64>(r, hy)? - half,
        });
    }
    out.sort_by_key(|b| b.event);
    Ok(out)
}

/// What the exchange's prints are asked for around a blow.
fn window(b: &Blow) -> (i64, i64) {
    (
        b.t_ref - LEAD_MS,
        (b.t_send + CAP_MS).max(b.half + CAP_MS) + 1,
    )
}

/// Binance's prints of each blow over the same window.
fn binance(a: &Args, blows: &[Blow]) -> Vec<Series> {
    let mut by_coin: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, b) in blows.iter().enumerate() {
        by_coin.entry(&b.coin).or_default().push(i);
    }
    let mut out: Vec<Series> = blows.iter().map(|_| Series::default()).collect();
    for (coin, of) in by_coin {
        let mut tape = CoinTape::with_last_day(&a.tick_root, coin, LAST_DAY);
        for i in of {
            let Some(b) = blows.get(i) else { continue };
            let (from, to) = window(b);
            let s = tape.slice(from, to + CAP_MS, b.t_ref);
            if let Some(slot) = out.get_mut(i) {
                *slot = Series::new(
                    s.t.iter()
                        .zip(&s.pe8)
                        .map(|(&t, &p)| (t, f64_from_i64(p) / 1e8)),
                );
            }
        }
    }
    out
}

/// The blows of one exchange and the whole-hour totals of its sample files.
struct Exchange {
    name: &'static str,
    of: Vec<One>,
    listed: usize,
    feeds: Vec<Feed>,
    grain: Grain,
    totals: Vec<(String, i64, usize, f64, f64, f64)>,
    bytes: usize,
}

fn exchange(a: &Args, name: &'static str, blows: &[Blow], bn: &[Series]) -> Result<Exchange> {
    let coins: BTreeSet<&str> = blows.iter().map(|b| b.coin.as_str()).collect();
    let names = names(a, name, &coins)?;
    let mut jobs: BTreeMap<(String, i64), Job> = BTreeMap::new();
    for (i, b) in blows.iter().enumerate() {
        let Some((sym, _)) = names.get(&b.coin) else {
            continue;
        };
        let (from, to) = window(b);
        for h in from.div_euclid(HOUR_MS)..=(to - 1).div_euclid(HOUR_MS) {
            let job = jobs.entry((sym.clone(), h)).or_default();
            job.spans.push((i, from, to));
            job.at.push((b.t_ref, b.half));
        }
    }
    // the unit's check: the busiest three coins and every coin priced by another unit, their first blow's hour
    let mut per_coin: BTreeMap<&str, (usize, i64)> = BTreeMap::new();
    for b in blows.iter().filter(|b| names.contains_key(&b.coin)) {
        let e = per_coin.entry(&b.coin).or_insert((0, b.half));
        e.0 += 1;
    }
    let mut top: Vec<(&str, usize, i64)> = per_coin.iter().map(|(&c, &(n, t))| (c, n, t)).collect();
    top.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0));
    for (i, &(coin, _, t)) in top.iter().enumerate() {
        let Some((sym, _)) = names.get(coin) else {
            continue;
        };
        if i < 3 || coin.starts_with("1000") {
            let h = t.div_euclid(HOUR_MS);
            if let Some(job) = jobs.get_mut(&(sym.clone(), h)) {
                job.total = Some((sym.clone(), h));
            }
        }
    }
    let files = jobs.len();
    let jobs = jobs
        .into_iter()
        .map(|((sym, h), job)| Ok((url(name, &sym, h)?, job)))
        .collect::<Result<Vec<_>>>()?;
    let mut ticks: Vec<Vec<Tick>> = vec![Vec::new(); blows.len()];
    let (mut missing, mut fine) = (BTreeSet::new(), BTreeSet::new());
    let (mut totals, mut bytes) = (Vec::new(), 0);
    let mut feeds = vec![Feed::default(); blows.len()];
    let mut grain = Grain::default();
    for g in fetch(jobs, answer)? {
        bytes += g.bytes;
        missing.extend(g.missing);
        fine.extend(g.fine);
        grain.add(g.grain);
        for (i, f) in g.feeds {
            if let Some(slot) = feeds.get_mut(i) {
                slot.calm.extend(f.calm);
                slot.rush.extend(f.rush);
            }
        }
        if let Some((sym, h, n, qty, usd)) = g.total {
            let mult = names.values().find(|x| x.0 == sym).map_or(1.0, |x| x.1);
            totals.push((sym, h, n, qty * mult, usd * mult, mult));
        }
        for (i, of) in g.ticks {
            if let Some(slot) = ticks.get_mut(i) {
                slot.extend(of);
            }
        }
    }
    let of = blows
        .iter()
        .zip(ticks)
        .zip(bn)
        .enumerate()
        .map(|(i, ((b, mut x), bn))| {
            let Some(&(_, mult)) = names.get(&b.coin) else {
                return failed(Status::NotListed);
            };
            if missing.contains(&i) {
                return failed(Status::NoFile);
            }
            if fine.contains(&i) {
                return failed(Status::TooFine);
            }
            x.sort_by_key(|k| k.t);
            evaluate(&x, b, bn, mult)
        })
        .collect();
    println!(
        "{name}: {} coins listed of {}, {files} hour files, {:.1} MB",
        names.len(),
        coins.len(),
        bytes as f64 / 1e6
    );
    Ok(Exchange {
        name,
        of,
        listed: names.len(),
        feeds,
        grain,
        totals,
        bytes,
    })
}

fn quantile(mut v: Vec<f64>, q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get((q * v.len().saturating_sub(1) as f64).round() as usize)
        .copied()
        .unwrap_or(f64::NAN)
}

const MONTHS: [(&str, Option<u32>); 3] = [
    ("all", None),
    ("november", Some(11)),
    ("december", Some(12)),
];

fn summary_line(x: &Exchange, blows: &[Blow], month: (&str, Option<u32>)) -> String {
    let of: Vec<&One> = blows
        .iter()
        .zip(&x.of)
        .filter(|(b, _)| month.1.is_none_or(|m| super::data::month(b.half) == m))
        .map(|p| p.1)
        .collect();
    let n = |s: Status| of.iter().filter(|o| o.status == s).count();
    let lags: Vec<i64> = of
        .iter()
        .filter(|o| o.status == Status::Ok)
        .filter_map(|o| o.lag)
        .collect();
    let covered = n(Status::Ok);
    let never = covered - lags.len();
    let as_f: Vec<f64> = lags.iter().map(|&l| l as f64).collect();
    let classes = Status::ALL.map(|(s, _)| n(s).to_string()).join("\t");
    format!(
        "{}\t{}\t{}\t{}\t{classes}\t{never}\t{:.3}\t{}\t{:.0}\t{:.0}\t{}",
        x.name,
        month.0,
        x.listed,
        of.len(),
        never as f64 / covered.max(1) as f64,
        distance(&lags).map_or_else(|| "-".into(), |d| d.to_string()),
        quantile(as_f.clone(), 0.5),
        quantile(as_f, 0.9),
        lags.iter().filter(|&&l| l < 0).count()
    )
}

/// The count at one offset of one window: the blows with 500 $ and more behind, with and without the largest coin.
struct Behind {
    blows_500: usize,
    blows_any: usize,
    usd: f64,
    usd_median: f64,
    coins: usize,
    top: String,
    top_n: usize,
}

fn count(x: &Exchange, blows: &[Blow], month: Option<u32>, k: i64, capped: bool) -> Behind {
    let usd: Vec<(&Blow, f64)> = blows
        .iter()
        .zip(&x.of)
        .filter(|(b, o)| {
            o.status == Status::Ok && month.is_none_or(|m| super::data::month(b.half) == m)
        })
        .map(|(b, o)| (b, behind_from(o, k, capped)))
        .filter(|p| p.1 > 0.0)
        .collect();
    let mut per: BTreeMap<&str, usize> = BTreeMap::new();
    for (b, _) in usd.iter().filter(|p| p.1 >= TAKE_USD) {
        *per.entry(&b.coin).or_default() += 1;
    }
    let top = per.iter().max_by_key(|c| (*c.1, std::cmp::Reverse(*c.0)));
    Behind {
        blows_500: per.values().sum(),
        blows_any: usd.len(),
        usd: usd.iter().fold(0.0, |s, p| s + p.1),
        usd_median: quantile(usd.iter().map(|p| p.1).collect(), 0.5),
        coins: per.len(),
        top: top.map_or_else(|| "-".into(), |c| (*c.0).to_string()),
        top_n: top.map_or(0, |c| *c.1),
    }
}

/// Recorder less exchange time over the covered blows: medians and 90 % of the calm and rush rows pooled, and the median over blows
/// of a blow's own rush less calm; then how fine the exchange's time is.
fn clock_line(x: &Exchange) -> String {
    let (mut calm, mut rush, mut own) = (Vec::new(), Vec::new(), Vec::new());
    for (f, o) in x.feeds.iter().zip(&x.of) {
        if o.status != Status::Ok {
            continue;
        }
        calm.extend_from_slice(&f.calm);
        rush.extend_from_slice(&f.rush);
        if !f.calm.is_empty() && !f.rush.is_empty() {
            own.push(quantile(f.rush.clone(), 0.5) - quantile(f.calm.clone(), 0.5));
        }
    }
    let (n_calm, n_rush, n_own) = (calm.len(), rush.len(), own.len());
    let (c50, r50) = (quantile(calm.clone(), 0.5), quantile(rush.clone(), 0.5));
    let (c90, r90) = (quantile(calm, 0.9), quantile(rush, 0.9));
    let g = x.grain;
    let share = |n: u64, of: u64| n as f64 / of.max(1) as f64;
    format!(
        "{}\t{n_calm}\t{n_rush}\t{c50:.1}\t{r50:.1}\t{:.1}\t{c90:.1}\t{r90:.1}\t{:.1}\t{n_own}\t{:.3}\t{:.3}\t{:.3}\t{:.3}",
        x.name,
        r50 - c50,
        quantile(own, 0.5),
        share(g.by_10, g.rows),
        share(g.by_100, g.rows),
        share(g.under_20, g.steps),
        share(g.under_50, g.steps)
    )
}

fn tables(a: &Args, blows: &[Blow], all: &[Exchange]) -> Result<()> {
    let mut clocks = Vec::new();
    let (mut summary, mut behind, mut lags, mut words, mut units, mut per_blow) = (
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    for x in all {
        for month in MONTHS {
            summary.push(summary_line(x, blows, month));
        }
        let made: Vec<i64> =
            x.of.iter()
                .filter(|o| o.status == Status::Ok)
                .filter_map(|o| o.lag)
                .collect();
        for l in 0..100 {
            lags.push(format!(
                "{}\t{l}\t{}",
                x.name,
                made.iter().filter(|&&v| v == l).count()
            ));
        }
        clocks.push(clock_line(x));
        let far = distance(&made).filter(|_| !NO_DISTANCE.contains(&x.name));
        let mut offsets: Vec<(String, i64)> = OFFSETS.iter().map(|&k| (k.to_string(), k)).collect();
        if let Some(d) = far {
            offsets.extend(AFTER_MS.map(|k| (format!("distance+{k}"), d + k)));
        }
        for (capped, window) in [(false, "to_its_half"), (true, "to_its_half_or_1s")] {
            for (label, k) in &offsets {
                for (name, month) in MONTHS {
                    let c = count(x, blows, month, *k, capped);
                    behind.push(format!(
                        "{}\t{name}\t{window}\t{label}\t{k}\t{}\t{}\t{:.0}\t{:.0}\t{}\t{}\t{}\t{}",
                        x.name,
                        c.blows_500,
                        c.blows_any,
                        c.usd,
                        c.usd_median,
                        c.coins,
                        c.top,
                        c.top_n,
                        c.blows_500 - c.top_n
                    ));
                }
            }
        }
        let at_mode = distance(&made).map_or(0, |d| made.iter().filter(|&&v| v == d).count());
        let in_100 = made.iter().filter(|&&v| (0..100).contains(&v)).count();
        let head = format!("{}\t{at_mode}\t{in_100}", x.name);
        words.push(match far {
            None => format!("{head}\tnot_known\t-\t-\tnot decided\t-\t-\t-\t-\t-"),
            Some(d) => {
                let word = |n: usize| {
                    if n >= WORD_BLOWS {
                        "goes on into H-512"
                    } else {
                        "dropped"
                    }
                };
                let [one, at_8, at_12] = AFTER_MS.map(|k| count(x, blows, None, d + k, false));
                let [two, two_8, two_12] = AFTER_MS.map(|k| count(x, blows, None, d + k, true));
                format!(
                    "{head}\t{d}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    one.blows_500,
                    one.blows_500 - one.top_n,
                    word(one.blows_500),
                    at_8.blows_500,
                    at_12.blows_500,
                    two.blows_500,
                    two.blows_500 - two.top_n,
                    two_8.blows_500,
                    two_12.blows_500
                )
            }
        });
        for (sym, h, n, qty, usd, mult) in &x.totals {
            units.push(format!(
                "{}\t{sym}\t{h}\t{n}\t{qty}\t{usd:.0}\t{mult}",
                x.name
            ));
        }
        for (b, o) in blows.iter().zip(&x.of) {
            let status = Status::ALL
                .iter()
                .find(|s| s.0 == o.status)
                .map_or("?", |s| s.1);
            per_blow.push(format!(
                "{}\t{}\t{}\t{}\t{status}\t{}\t{}\t{}\t{:.4}\t{}\t{:.2}\t{:.2}\t{:.2}\t{}",
                x.name,
                b.event,
                b.coin,
                super::data::month(b.half),
                o.lag.map_or_else(|| "-".into(), |l| l.to_string()),
                b.bybit_lag,
                o.factor,
                o.standing,
                o.takers,
                behind_from(o, 4, false),
                behind_from(o, 5, false),
                behind_from(o, 8, false),
                far.map_or_else(
                    || "-".into(),
                    |d| format!("{:.2}", behind_from(o, d + OURS_MS, false))
                )
            ));
        }
    }
    let classes = Status::ALL.map(|s| s.1).join("\t");
    write(
        &a.out.join("summary.tsv"),
        &format!("exchange\tmonth\tcoins_listed\tblows\t{classes}\tnever_made_half\tnever_share\tdistance_ms\tlag_median_ms\tlag_p90_ms\tits_half_first"),
        &summary,
    )?;
    write(
        &a.out.join("behind.tsv"),
        "exchange\tmonth\twindow\tfrom\tfrom_ms\tblows_500\tblows_any\tusd\tusd_median_a_blow\tcoins\tlargest_coin\tits_blows\twithout_it",
        &behind,
    )?;
    write(&a.out.join("lags.tsv"), "exchange\tlag_ms\tblows", &lags)?;
    write(
        &a.out.join("words.tsv"),
        "exchange\tblows_at_mode\tblows_lag_0_to_99\tdistance_ms\tblows_500_d4\twithout_largest\tword\tblows_500_d8\tblows_500_d12\tcapped_d4\tcapped_without_largest\tcapped_d8\tcapped_d12",
        &words,
    )?;
    write(
        &a.out.join("clock.tsv"),
        "exchange\tcalm_rows\trush_rows\tcalm_median_ms\trush_median_ms\trush_less_calm_ms\tcalm_p90_ms\trush_p90_ms\tmedian_of_blows_rush_less_calm_ms\tblows_with_both\ttime_on_10ms\ttime_on_100ms\tsteps_under_20ms\tsteps_under_50ms",
        &clocks,
    )?;
    write(
        &a.out.join("units.tsv"),
        "exchange\tsymbol\thour\tprints\tcoins_or_units\tusd\tcontract_size",
        &units,
    )?;
    write(
        &a.out.join("per-blow.tsv"),
        "exchange\tevent\tcoin\tmonth\tstatus\tlag_ms\tbybit_lag_of_marks_ms\tprice_factor\tstanding_pct\ttaker_prints\tusd_from_4\tusd_from_5\tusd_from_8\tusd_from_distance_4",
        &per_blow,
    )
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let started = std::time::Instant::now();
    let blows = set(&a.events, &a.marks)?;
    println!("blows after the move {}", blows.len());
    let bn = binance(a, &blows);
    let mut all = Vec::new();
    for name in EXCHANGES {
        all.push(exchange(a, name, &blows, &bn)?);
        tables(a, &blows, &all)?;
    }
    println!(
        "== words\n{}",
        std::fs::read_to_string(a.out.join("words.tsv"))?
    );
    println!(
        "late wall {:.0} s, {:.1} MB from the vendor",
        started.elapsed().as_secs_f64(),
        all.iter().map(|x| x.bytes).sum::<usize>() as f64 / 1e6
    );
    Ok(())
}

#[cfg(test)]
#[path = "late_tests.rs"]
mod tests;
