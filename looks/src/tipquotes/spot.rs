//! H-592, `tip-spot.md`: did Binance spot or the OKX swap go along with the stick, at the send. **along** = the way of the other
//! market's mid from its last quote known by `t0` - 1 s to the last known at the send, over the futures' way from its last print by
//! then to the extreme. Spot is known at its arrival in Tokyo, OKX at its own `ts` plus a lag. `marks` sees nothing after the send;
//! `read` adds the outcomes of H-591's moments.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::io::BufRead;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::ROOT;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use alpha::wickwalk::tape::{extend_last_day_to_month, CoinTape};
use anyhow::{Context, Result};

use super::data::{self, Print, Stick};
use super::flight;
use super::fresh::{self, FIRST, LAST};
use super::live::{self, Order};
use super::speed;
use super::stats::{self, Cell};

const MINUTE_US: i64 = 60_000_000;
/// The lags of an OKX message after its `ts`, ms: the last is the one the mark uses (В-373).
pub const OKX_LAGS: [i64; 3] = [0, 30, 60];
/// The marks: the main row (spot where it has one, else OKX), each market alone, and OKX at the two lags that only show what lateness costs.
const MARKS: [&str; 6] = [
    "both",
    "spot",
    "okx",
    "okx at 30 ms",
    "okx at 0 ms",
    "okx at its arrival",
];
/// A pair is the same asset when the other market's price at the base is within this of the futures' one, after the multipliers
/// in the names (added after the first reading: `ON` and `QNT` on OKX are shares).
const SAME: f64 = 0.2;

/// The multiplier a symbol carries in its name.
fn multiplier(symbol: &str) -> f64 {
    if symbol.starts_with("1000000") {
        1e6
    } else if symbol.starts_with("1000") {
        1e3
    } else {
        1.0
    }
}

/// Is `mid` of a market quoting `symbol` the price of the futures `coin` at `fut` $.
pub fn same_asset(coin: &str, symbol: &str, fut: f64, mid: f64) -> bool {
    (mid / fut * multiplier(coin) / multiplier(&symbol.to_uppercase()) - 1.0).abs() <= SAME
}
const KINDS: [(u8, &str); 2] = [(3, "third of the way"), (2, "live's moments")];

/// One best quote of the other market: when it could be known and its mid.
#[derive(Clone, Copy, Debug)]
pub struct Quote {
    /// µs
    pub k: i64,
    pub mid: f64,
}

/// The arrival of a line as µs, given the file's unix minute: `YYYY-MM-DDTHH:MM:SS.fffffffZ`.
pub fn line_us(line: &str, minute: i64) -> Option<i64> {
    let mm: i64 = line.get(14..16)?.parse().ok()?;
    let ss: i64 = line.get(17..19)?.parse().ok()?;
    let us: i64 = line.get(20..26)?.parse().ok()?;
    // a line a little past its file's minute belongs to the next one
    let over = (mm - minute.rem_euclid(60)).rem_euclid(60);
    Some((minute + over) * MINUTE_US + ss * 1_000_000 + us)
}

/// The text after `key` up to the next quote sign.
fn after_key<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let at = line.find(key)? + key.len();
    line.get(at..)?.split('"').next()
}

fn mid(bid: &str, ask: &str) -> Option<f64> {
    let (b, a): (f64, f64) = (bid.parse().ok()?, ask.parse().ok()?);
    (b > 0.0 && a > 0.0).then_some(0.5 * (a + b))
}

/// A spot best quote of one line (`bookTicker`), known at its arrival.
pub fn spot_quote(line: &str, minute: i64) -> Option<Quote> {
    if !line.contains("@bookTicker\"") {
        return None;
    }
    Some(Quote {
        k: line_us(line, minute)?,
        mid: mid(after_key(line, "\"b\":\"")?, after_key(line, "\"a\":\"")?)?,
    })
}

/// An OKX best quote of one line (`bbo-tbt`): its mid and its `ts`, ms.
pub fn okx_quote(line: &str) -> Option<(i64, f64)> {
    if !line.contains("\"bbo-tbt\"") {
        return None;
    }
    let ts = after_key(line, "\"ts\":\"")?.parse().ok()?;
    Some((
        ts,
        mid(
            after_key(line, "\"bids\":[[\"")?,
            after_key(line, "\"asks\":[[\"")?,
        )?,
    ))
}

/// The arrival less the trade time of one spot trade line, ms. `T` is in µs there (16 digits) or in ms.
fn spot_late(line: &str, minute: i64) -> Option<f64> {
    if !line.contains("@trade\"") {
        return None;
    }
    let at = line.find("\"T\":")? + 4;
    let t: i64 = line
        .get(at..)?
        .split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()?;
    let t = if t > 100_000_000_000_000 {
        t
    } else {
        t * 1_000
    };
    Some(f64_from_i64(line_us(line, minute)? - t) / 1_000.0)
}

/// The quotes of one market of one coin in the minutes asked, and the minutes that have a file.
#[derive(Default)]
struct Stream {
    q: Vec<Quote>,
    have: BTreeSet<i64>,
    late: Vec<f64>,
}

impl Stream {
    fn load(
        dir: &Path,
        market: &str,
        symbol: &str,
        minutes: &BTreeSet<i64>,
        lag_ms: Option<i64>,
    ) -> Result<Self> {
        let mut s = Self::default();
        for &m in minutes {
            let path = dir.join(format!("{market}-{symbol}-{m}.gz"));
            let Ok(file) = std::fs::File::open(&path) else {
                continue;
            };
            let read = std::io::BufReader::new(flate2::read::MultiGzDecoder::new(file));
            for line in read.lines() {
                let line = line.with_context(|| path.display().to_string())?;
                if market == "binance" {
                    if let Some(q) = spot_quote(&line, m) {
                        s.q.push(q);
                    } else if let Some(l) = spot_late(&line, m) {
                        s.late.push(l);
                    }
                } else if let Some((ts, mid)) = okx_quote(&line) {
                    let k = lag_ms.map_or_else(|| line_us(&line, m), |l| Some((ts + l) * 1_000));
                    if let Some(k) = k {
                        s.q.push(Quote { k, mid });
                    }
                }
            }
            s.have.insert(m);
        }
        s.q.sort_by_key(|q| q.k);
        Ok(s)
    }

    /// The last quote known at or before `at`, µs.
    fn last(&self, at: i64) -> Option<Quote> {
        self.q
            .get(self.q.partition_point(|q| q.k <= at).checked_sub(1)?)
            .copied()
    }

    /// The base and the last quote of a send, when every minute from the base to the send has its file.
    fn pair(&self, base_at: i64, send: i64) -> Option<(Quote, Quote)> {
        let base = self.last(base_at)?;
        let now = self.last(send)?;
        (base.k.div_euclid(MINUTE_US)..=send.div_euclid(MINUTE_US))
            .all(|m| self.have.contains(&m))
            .then_some((base, now))
    }
}

/// The other market's way over the futures' way, both in the stick's direction.
pub fn along(d: i64, p0: i64, ext: i64, base: f64, now: f64) -> f64 {
    let fut = f64_from_i64(d * (ext - p0)) / f64_from_i64(p0);
    let other = f64_from_i64(d) * (now / base - 1.0);
    if fut > 0.0 {
        other / fut
    } else {
        f64::NAN
    }
}

/// The pairs of one coin: `(spot symbol, OKX instrument)`.
type Pairs = HashMap<String, (Option<String>, Option<String>)>;

fn pairs(path: &Path) -> Result<Pairs> {
    let mut out = Pairs::new();
    for line in std::fs::read_to_string(path)?.lines() {
        let mut f = line.split('\t');
        let (Some(coin), Some(market), Some(symbol)) = (f.next(), f.next(), f.next()) else {
            continue;
        };
        let at = out.entry(coin.to_string()).or_default();
        if market == "binance" {
            at.0 = Some(symbol.to_string());
        } else {
            at.1 = Some(symbol.to_string());
        }
    }
    Ok(out)
}

/// One send to mark.
#[derive(Clone, Copy)]
struct Send {
    d: i64,
    t0: i64,
    ext: i64,
    /// arrival of the calling print in Tokyo, µs
    at: Option<i64>,
}

/// What the other markets say at one send: `along` of the five marks, the age of the last quote used, ms, and whether the coin has each.
#[derive(Clone, Copy, Debug)]
pub struct Marked {
    pub along: [f64; 6],
    /// age at the send of the spot and of the OKX quote (60 ms lag), ms
    pub age: [f64; 2],
}

const NONE: Marked = Marked {
    along: [f64::NAN; 6],
    age: [f64::NAN; 2],
};

struct Markets {
    spot: Stream,
    /// by `OKX_LAGS`
    okx: Vec<Stream>,
    /// OKX at the arrival of its lines
    arrived: Stream,
}

fn markets(
    dir: &Path,
    pair: &(Option<String>, Option<String>),
    minutes: &BTreeSet<i64>,
) -> Result<Markets> {
    let spot = match &pair.0 {
        Some(s) => Stream::load(dir, "binance", s, minutes, Some(0))?,
        None => Stream::default(),
    };
    let okx = OKX_LAGS
        .iter()
        .map(|&lag| match &pair.1 {
            Some(s) => Stream::load(dir, "okex-swap", s, minutes, Some(lag)),
            None => Ok(Stream::default()),
        })
        .collect::<Result<Vec<_>>>()?;
    let arrived = match &pair.1 {
        Some(s) => Stream::load(dir, "okex-swap", s, minutes, None)?,
        None => Stream::default(),
    };
    Ok(Markets { spot, okx, arrived })
}

fn mark(
    m: &Markets,
    (coin, pair): (&str, &(Option<String>, Option<String>)),
    tape: &mut CoinTape,
    s: &Send,
) -> Marked {
    let Some(send) = s.at else { return NONE };
    let before = data::tape(tape, s.t0 - 61_000, s.t0 - 999);
    let Some(p0) = before.last().map(|p| p.p) else {
        return NONE;
    };
    let base_at = (s.t0 - 1_000) * 1_000;
    let fut = f64_from_i64(p0) * 1e-8;
    let one = |x: &Stream, symbol: &Option<String>| {
        x.pair(base_at, send)
            .filter(|(b, _)| {
                symbol
                    .as_ref()
                    .is_some_and(|s| same_asset(coin, s, fut, b.mid))
            })
            .map_or((f64::NAN, f64::NAN), |(b, n)| {
                (
                    along(s.d, p0, s.ext, b.mid, n.mid),
                    f64_from_i64(send - n.k) / 1_000.0,
                )
            })
    };
    let spot = one(&m.spot, &pair.0);
    let [okx0, okx30, okx60] = [0, 1, 2].map(|i| {
        m.okx
            .get(i)
            .map_or((f64::NAN, f64::NAN), |x| one(x, &pair.1))
    });
    let arrived = one(&m.arrived, &pair.1);
    let both = if spot.0.is_nan() { okx60.0 } else { spot.0 };
    Marked {
        along: [both, spot.0, okx60.0, okx30.0, okx0.0, arrived.0],
        age: [spot.1, okx60.1],
    }
}

/// The minutes a send needs: from a minute before its base to its own.
fn minutes_of(sends: &[Send]) -> BTreeSet<i64> {
    let mut out = BTreeSet::new();
    for s in sends {
        let Some(at) = s.at else { continue };
        let from = ((s.t0 - 1_000) * 1_000).div_euclid(MINUTE_US) - 1;
        out.extend(from..=at.div_euclid(MINUTE_US));
    }
    out
}

/// One row of `spot.tsv`.
#[derive(Clone, Debug)]
pub struct Row {
    pub day: i64,
    pub coin: String,
    pub d: i64,
    pub kind: u8,
    pub t0: i64,
    pub ts: i64,
    pub ref_p: i64,
    pub ext: i64,
    pub way: f64,
    pub step: f64,
    pub dayvol: f64,
    /// has a spot pair, has an OKX pair
    pub has: [bool; 2],
    pub m: Marked,
}

const COLS: [&str; 21] = [
    "day", "coin", "d", "kind", "t0", "ts", "ref", "ext", "way", "step", "dayvol", "has_spot",
    "has_okx", "both", "spot", "okx", "okx30", "okx0", "okxa", "age_spot", "age_okx",
];

fn row_line(r: &Row) -> String {
    let [both, spot, okx, okx30, okx0, okxa] = r.m.along;
    let [age_spot, age_okx] = r.m.age;
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{both}\t{spot}\t{okx}\t{okx30}\t{okx0}\t{okxa}\t{age_spot}\t{age_okx}",
        r.day,
        r.coin,
        r.d,
        r.kind,
        r.t0,
        r.ts,
        r.ref_p,
        r.ext,
        r.way,
        r.step,
        r.dayvol,
        u8::from(r.has[0]),
        u8::from(r.has[1]),
    )
}

fn read_rows(path: &Path) -> Result<Vec<Row>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, COLS)?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let f: [&str; 21] = tsv::fields(&line, &at)?;
        let [day, coin, d, kind, t0, ts, ref_p, ext, way, step, dayvol, has_spot, has_okx, both, spot, okx, okx30, okx0, okxa, age_spot, age_okx] =
            f;
        out.push(Row {
            day: day.parse()?,
            coin: coin.to_string(),
            d: d.parse()?,
            kind: kind.parse()?,
            t0: t0.parse()?,
            ts: ts.parse()?,
            ref_p: ref_p.parse()?,
            ext: ext.parse()?,
            way: way.parse()?,
            step: step.parse()?,
            dayvol: dayvol.parse()?,
            has: [has_spot == "1", has_okx == "1"],
            m: Marked {
                along: [
                    both.parse()?,
                    spot.parse()?,
                    okx.parse()?,
                    okx30.parse()?,
                    okx0.parse()?,
                    okxa.parse()?,
                ],
                age: [age_spot.parse()?, age_okx.parse()?],
            },
        });
    }
    Ok(out)
}

/// Where the files are.
pub struct Inputs<'a> {
    /// the other markets' minutes
    pub dir: &'a Path,
    pub pairs: &'a Path,
    /// the kept futures prints with their arrivals (`.tr`)
    pub trades: &'a Path,
    pub ticks: Option<&'a Path>,
    pub orders: &'a Path,
    pub runs: &'a Path,
}

struct Got {
    rows: Vec<Row>,
    lots: Vec<String>,
    late: Vec<f64>,
}

fn coin_day(
    input: &Inputs,
    pairs: &Pairs,
    coin: &str,
    day: i64,
    sticks: &[Stick],
    orders: &[(Order, speed::Blow)],
) -> Result<Got> {
    let ticks = input.ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let mut tape = CoinTape::new(&ticks, coin);
    let date = data::date_of(day)?;
    let arrivals = data::read_arrivals(&input.trades.join(format!("{coin}-{date}.tr")))?;
    let of = fresh::moments_of(&mut tape, sticks);
    let day_start = day * data::DAY_MS;
    let (_, usd, _) = tape.slice_usd_bm(day_start, day_start + data::DAY_MS, day_start);
    let dayvol: f64 = usd.iter().sum();
    let none = (None, None);
    let pair = pairs.get(coin).unwrap_or(&none);
    let mut meta = Vec::new();
    let mut sends = Vec::new();
    for (s, ms) in &of {
        for m in ms {
            meta.push((s, *m));
            sends.push(Send {
                d: s.d,
                t0: s.t0,
                ext: m.ext,
                at: fresh::arrival(&arrivals, s.d, m.ts, Some(m.p)),
            });
        }
    }
    let lot_sends: Vec<Send> = orders
        .iter()
        .map(|(o, b)| Send {
            d: o.d,
            t0: b.t0,
            ext: o.price,
            at: fresh::arrival(&arrivals, o.d, o.t_send, None),
        })
        .collect();
    let mut minutes = minutes_of(&sends);
    minutes.extend(minutes_of(&lot_sends));
    let markets = markets(input.dir, pair, &minutes)?;
    let rows = meta
        .iter()
        .zip(&sends)
        .map(|((s, m), send)| Row {
            day,
            coin: coin.to_string(),
            d: s.d,
            kind: m.kind,
            t0: s.t0,
            ts: m.ts,
            ref_p: s.ref_p,
            ext: m.ext,
            way: f64_from_i64(s.d * (m.ext - s.ref_p)) / f64_from_i64(s.ref_p),
            step: s.step_pct,
            dayvol,
            has: [pair.0.is_some(), pair.1.is_some()],
            m: mark(&markets, (coin, pair), &mut tape, send),
        })
        .collect();
    let lots = orders
        .iter()
        .zip(&lot_sends)
        .map(|((o, _), send)| {
            let m = mark(&markets, (coin, pair), &mut tape, send);
            let dead1s = o.filled && {
                let prints = data::tape(&mut tape, o.t_send - 1_000, o.t_gone + 1_001);
                live::dead_after(o, &prints, o.t_gone).1
            };
            let [both, spot, okx, ..] = m.along;
            format!(
                "{}\t{coin}\t{}\t{}\t{}\t{}\t{}\t{}\t{both}\t{spot}\t{okx}",
                o.grid,
                o.d,
                o.t_send,
                u8::from(o.fine),
                u8::from(o.filled),
                if o.filled { o.usd * o.net / 5.0 } else { 0.0 },
                u8::from(dead1s),
            )
        })
        .collect();
    Ok(Got {
        rows,
        lots,
        late: markets.spot.late,
    })
}

/// Blind: the marks of every moment and of live's orders of 1 .. 10 November.
pub fn run_marks(sticks: &[Stick], input: &Inputs, out: &Path, threads: usize) -> Result<()> {
    extend_last_day_to_month((LAST + 1) * data::DAY_MS);
    let pairs = pairs(input.pairs)?;
    let own = speed::blows(input.runs)?;
    let mut orders: BTreeMap<(i64, String), Vec<(Order, speed::Blow)>> = BTreeMap::new();
    let mut unmatched = 0;
    for o in live::orders(input.orders, fresh::day_in)? {
        let key = (o.grid.clone(), o.coin.clone(), o.d, o.t_send);
        match own.get(&key) {
            Some(b) => orders
                .entry((data::day_of(o.t_send), o.coin.clone()))
                .or_default()
                .push((o, *b)),
            None => unmatched += 1,
        }
    }
    let jobs: Vec<((i64, String), Vec<Stick>)> = data::by_coin_day(sticks).into_iter().collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new((Vec::new(), Vec::new(), Vec::new(), Vec::new()));
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(((day, coin), mine)) = jobs.get(i) else {
                    break;
                };
                let none = Vec::new();
                let orders = orders.get(&(*day, coin.clone())).unwrap_or(&none);
                let got = coin_day(input, &pairs, coin, *day, mine, orders);
                if let Ok(mut done) = done.lock() {
                    match got {
                        Ok(g) => {
                            done.0.extend(g.rows);
                            done.1.extend(g.lots);
                            done.2.extend(g.late);
                        }
                        Err(e) => done.3.push(format!("{coin} {day}: {e:#}")),
                    }
                }
            });
        }
    });
    let (mut rows, mut lots, late, failed) = done.into_inner().ok().context("a thread died")?;
    rows.sort_by(|a, b| (a.ts, &a.coin, a.kind).cmp(&(b.ts, &b.coin, b.kind)));
    lots.sort();
    let mut t = COLS.join("\t") + "\n";
    for r in &rows {
        writeln!(t, "{}", row_line(r))?;
    }
    std::fs::write(out.join("spot.tsv"), t)?;
    let head = "grid\tcoin\td\tt_send\tfine\tfilled\tr\tdead1s\tboth\tspot\tokx\n";
    std::fs::write(
        out.join("spot-lots.tsv"),
        format!("{head}{}\n", lots.join("\n")),
    )?;
    std::fs::write(
        out.join("spot-failed.txt"),
        format!(
            "coin-days {}, failed {}; live's orders with no own blow {unmatched}\n{}\n",
            jobs.len(),
            failed.len(),
            failed.join("\n")
        ),
    )?;
    std::fs::write(out.join("spot-blind.md"), blind(&rows, &late)?)?;
    Ok(())
}

fn fine(r: &Row) -> bool {
    r.step < 0.01
}

fn value(r: &Row, mark: usize) -> f64 {
    r.m.along.get(mark).copied().unwrap_or(f64::NAN)
}

type Borders = HashMap<(u8, bool, usize), (f64, f64)>;

/// The borders of the thirds by (kind, fine step, mark), from the marks of every row.
fn borders(rows: &[Row]) -> Borders {
    let mut out = HashMap::new();
    for (kind, _) in KINDS {
        for class in [true, false] {
            for mark in 0..MARKS.len() {
                let mut v: Vec<f64> = rows
                    .iter()
                    .filter(|r| r.kind == kind && fine(r) == class)
                    .map(|r| value(r, mark))
                    .filter(|x| !x.is_nan())
                    .collect();
                v.sort_by(f64::total_cmp);
                out.insert(
                    (kind, class, mark),
                    (
                        stats::quantile(&v, 1.0 / 3.0),
                        stats::quantile(&v, 2.0 / 3.0),
                    ),
                );
            }
        }
    }
    out
}

/// 0 = went along (the high third), 2 = stayed (the low third): `stats::thirds` reads the first over the rest.
pub fn third(v: f64, (lo, hi): (f64, f64)) -> Option<usize> {
    (!v.is_nan()).then(|| usize::from(v <= hi) + usize::from(v <= lo))
}

fn quantiles(v: impl Iterator<Item = f64>, q: [f64; 3]) -> String {
    let v = stats::finite_sorted(v);
    q.map(|q| format!("{:.2}", stats::quantile(&v, q)))
        .join(" / ")
}

fn blind(rows: &[Row], late: &[f64]) -> Result<String> {
    let b = borders(rows);
    let mut t = String::from("# H-592 blind: along at the send, no outcome read\n\n");
    writeln!(
        t,
        "Spot recorder: arrival less trade time over {} spot trades read, ms (1 % / 10 % / half / 90 % / 99 %): {} ; {}.\n",
        late.len(),
        quantiles(late.iter().copied(), [0.01, 0.1, 0.5]),
        quantiles(late.iter().copied(), [0.9, 0.99, 1.0]),
    )?;
    t.push_str("## Moments with a mark\n\n| moments | step | moments | coin has spot | coin has OKX | both | spot | okx | okx at 0 ms | both: third borders | spot: third borders | okx: third borders |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for (kind, name) in KINDS {
        for (class, step) in [(true, "fine"), (false, "coarse")] {
            let of: Vec<&Row> = rows
                .iter()
                .filter(|r| r.kind == kind && fine(r) == class)
                .collect();
            let count = |f: &dyn Fn(&Row) -> bool| of.iter().filter(|r| f(r)).count();
            let show = |mark| {
                b.get(&(kind, class, mark))
                    .map_or_else(String::new, |(lo, hi)| format!("{lo:.3} / {hi:.3}"))
            };
            writeln!(
                t,
                "| {name} | {step} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                of.len(),
                count(&|r| r.has[0]),
                count(&|r| r.has[1]),
                count(&|r| !value(r, 0).is_nan()),
                count(&|r| !value(r, 1).is_nan()),
                count(&|r| !value(r, 2).is_nan()),
                count(&|r| !value(r, 4).is_nan()),
                show(0),
                show(1),
                show(2),
            )?;
        }
    }
    t.push_str("\n## along, and what it moves with\n\n| moments | mark | along: 10 % / half / 90 % | of 100 at 0 or against | rank correlation with way | step | day $ | age of the last quote at the send, ms: half / 90 % / 99 % |\n|---|---|---|---|---|---|---|---|\n");
    for (kind, name) in KINDS {
        for (mark, label) in MARKS.iter().enumerate().take(3) {
            let of: Vec<&Row> = rows
                .iter()
                .filter(|r| r.kind == kind && !value(r, mark).is_nan())
                .collect();
            let col = |f: &dyn Fn(&Row) -> f64| of.iter().map(|r| f(r)).collect::<Vec<f64>>();
            let m = col(&|r| value(r, mark));
            let age = col(&|r| {
                let [spot, okx] = r.m.age;
                match mark {
                    1 => spot,
                    2 => okx,
                    _ if spot.is_nan() => okx,
                    _ => spot,
                }
            });
            writeln!(
                t,
                "| {name} | {label} | {} | {:.0} | {:.2} | {:.2} | {:.2} | {} |",
                quantiles(m.iter().copied(), [0.1, 0.5, 0.9]),
                100.0 * f64_from_usize(m.iter().filter(|x| **x <= 0.0).count())
                    / f64_from_usize(m.len()),
                stats::spearman(&m, &col(&|r| r.way)),
                stats::spearman(&m, &col(&|r| r.step)),
                stats::spearman(&m, &col(&|r| r.dayvol)),
                quantiles(age.iter().copied(), [0.5, 0.9, 0.99]),
            )?;
        }
    }
    let both: Vec<&Row> = rows
        .iter()
        .filter(|r| !value(r, 1).is_nan() && !value(r, 2).is_nan())
        .collect();
    writeln!(
        t,
        "\nSpot against OKX where both have a mark ({} moments): rank correlation {:.2}.",
        both.len(),
        stats::spearman(
            &both.iter().map(|r| value(r, 1)).collect::<Vec<_>>(),
            &both.iter().map(|r| value(r, 2)).collect::<Vec<_>>()
        )
    )?;
    t.push_str("\n## Power (model)\n\nThe smallest high / rest that 80 % of draws would show at 5 %; the rest's share 0.45 on A (would fill taken as half the moments with a mark) and 0.16 on B; clustering x 1 / x 1.5.\n\n| moments | mark | with a mark | A: detectable | B: detectable |\n|---|---|---|---|---|\n");
    for (kind, name) in KINDS {
        for (mark, label) in MARKS.iter().enumerate().take(3) {
            let n = f64_from_usize(
                rows.iter()
                    .filter(|r| r.kind == kind && !value(r, mark).is_nan())
                    .count(),
            );
            let power = |high: f64, rest: f64, p: f64| {
                format!(
                    "{:.2} / {:.2}",
                    speed::detectable(high, rest, p, 1.0),
                    speed::detectable(high, rest, p, 1.5)
                )
            };
            writeln!(
                t,
                "| {name} | {label} | {n:.0} | {} | {} |",
                power(n / 6.0, n / 3.0, 0.45),
                power(n / 3.0, 2.0 * n / 3.0, 0.16)
            )?;
        }
    }
    Ok(t)
}

/// What followed a moment.
#[derive(Clone, Copy, Debug)]
struct After {
    a_in: bool,
    a: bool,
    b: bool,
}

fn after(prints: &[Print], r: &Row) -> After {
    let o = flight::outcome(prints, r.d, r.ref_p, r.ext, r.ts);
    After {
        a_in: o.filled && !flight::refused(prints, r.d, r.ext, r.ts),
        a: o.fly,
        b: flight::beyond(prints, r.d, r.ref_p, r.ext, r.ts, 1_000),
    }
}

struct Read<'a> {
    rows: &'a [Row],
    outs: &'a [After],
    b: &'a Borders,
    vol: (f64, f64),
    way: (f64, f64),
    /// thirds of the stick's age at the send, ms
    age: (f64, f64),
    top: (String, i64),
}

/// ms from the stick's start to the send.
fn stick_age(r: &Row) -> f64 {
    f64_from_i64(r.ts - r.t0)
}

fn pick(x: f64, (lo, hi): (f64, f64)) -> usize {
    1 + usize::from(x > lo) + usize::from(x > hi)
}

impl Read<'_> {
    fn strata(&self, r: &Row, mark: usize) -> Vec<String> {
        let [spot, okx] = r.m.age;
        let age = match mark {
            1 => spot,
            0 if !spot.is_nan() => spot,
            _ => okx,
        };
        let mut v = vec![
            "all".to_string(),
            if fine(r) { "fine step" } else { "coarse step" }.to_string(),
            if r.d < 0 { "long" } else { "short" }.to_string(),
            if r.way >= 0.05 {
                "way 5 % +"
            } else {
                "way under 5 %"
            }
            .to_string(),
            if r.day < FIRST + 5 {
                "days 1-5"
            } else {
                "days 6-10"
            }
            .to_string(),
            format!("day $ third {}", pick(r.dayvol, self.vol)),
            format!("way third {}", pick(r.way, self.way)),
            format!("stick age third {}", pick(stick_age(r), self.age)),
            if age <= 100.0 {
                "last quote 100 ms old or less"
            } else {
                "last quote older than 100 ms"
            }
            .to_string(),
        ];
        if mark == 0 {
            v.push(
                if value(r, 1).is_nan() {
                    "from OKX"
                } else {
                    "from spot"
                }
                .to_string(),
            );
        }
        if r.coin != self.top.0 {
            v.push("without the top coin".to_string());
        }
        if r.ts.div_euclid(3_600_000) != self.top.1 {
            v.push("without the top hour".to_string());
        }
        v
    }

    /// Attack: how old the stick was at the send and how far it went, in each third of `both`.
    fn ages(&self) -> String {
        let mut t = format!(
            "\n## Attack: the stick's age and way in each third of `both` (stick age thirds cut at {:.0} and {:.0} ms)\n\n| moments | third | n | age at the send, ms: half | way, %: half |\n|---|---|---|---|---|\n",
            self.age.0, self.age.1
        );
        for (kind, name) in KINDS {
            for (i, label) in ["went along", "middle", "stayed"].iter().enumerate() {
                let of: Vec<&Row> = self
                    .rows
                    .iter()
                    .filter(|r| {
                        r.kind == kind
                            && self
                                .b
                                .get(&(kind, fine(r), 0))
                                .and_then(|&b| third(value(r, 0), b))
                                == Some(i)
                    })
                    .collect();
                let half = |f: &dyn Fn(&Row) -> f64| {
                    stats::quantile(&stats::finite_sorted(of.iter().map(|r| f(r))), 0.5)
                };
                // writing to a String cannot fail
                let _ = writeln!(
                    t,
                    "| {name} | {label} | {} | {:.0} | {:.2} |",
                    of.len(),
                    half(&stick_age),
                    100.0 * half(&|r| r.way)
                );
            }
        }
        t
    }

    /// stratum -> coin-day -> its thirds of `mark`
    fn clusters(
        &self,
        kind: u8,
        outcome: &str,
        mark: usize,
    ) -> BTreeMap<String, BTreeMap<String, Cell>> {
        let mut out: BTreeMap<String, BTreeMap<String, Cell>> = BTreeMap::new();
        for (r, o) in self.rows.iter().zip(self.outs) {
            if r.kind != kind || (outcome == "A" && !o.a_in) {
                continue;
            }
            let Some(i) = self
                .b
                .get(&(kind, fine(r), mark))
                .and_then(|&b| third(value(r, mark), b))
            else {
                continue;
            };
            let went = if outcome == "A" { o.a } else { o.b };
            for s in self.strata(r, mark) {
                let c = out
                    .entry(s)
                    .or_default()
                    .entry(format!("{}|{}", r.coin, r.day))
                    .or_default();
                if let Some(c) = c.get_mut(i) {
                    c.0 += 1.0;
                    c.1 += f64::from(u8::from(went));
                }
            }
        }
        out
    }
}

fn cells(th: &stats::Thirds) -> String {
    let at = |i: usize| {
        format!(
            "{:.0}, {:.1}",
            th.n.get(i).copied().unwrap_or(0.0),
            100.0 * th.share.get(i).copied().unwrap_or(f64::NAN)
        )
    };
    format!(
        "{} | {} | {} | {:.2} [{:.2} .. {:.2}] | {:.3} |",
        at(0),
        at(1),
        at(2),
        th.ratio,
        th.ratio_band.0,
        th.ratio_band.1,
        th.p
    )
}

fn most<K: Ord>(keys: impl Iterator<Item = K>) -> Option<K> {
    let mut n: BTreeMap<K, usize> = BTreeMap::new();
    for k in keys {
        *n.entry(k).or_default() += 1;
    }
    n.into_iter().max_by_key(|x| x.1).map(|x| x.0)
}

fn halves3(v: impl Iterator<Item = f64>) -> (f64, f64) {
    let v = stats::finite_sorted(v);
    (
        stats::quantile(&v, 1.0 / 3.0),
        stats::quantile(&v, 2.0 / 3.0),
    )
}

/// The reading: outcomes A and B by thirds of `along`.
pub fn run_read(rows_tsv: &Path, lots_tsv: &Path, ticks: Option<&Path>, out: &Path) -> Result<()> {
    extend_last_day_to_month((LAST + 1) * data::DAY_MS);
    let ticks = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let rows = read_rows(rows_tsv)?;
    let mut tapes: HashMap<String, CoinTape> = HashMap::new();
    let outs: Vec<After> = rows
        .iter()
        .map(|r| {
            let tape = tapes
                .entry(r.coin.clone())
                .or_insert_with(|| CoinTape::new(&ticks, &r.coin));
            after(
                &data::tape(tape, r.ts - data::WING, r.ts + data::WING + 1),
                r,
            )
        })
        .collect();
    let b = borders(&rows);
    let read = Read {
        rows: &rows,
        outs: &outs,
        b: &b,
        vol: halves3(rows.iter().map(|r| r.dayvol)),
        way: halves3(rows.iter().map(|r| r.way)),
        age: halves3(rows.iter().map(stick_age)),
        top: (
            most(rows.iter().map(|r| r.coin.clone())).context("no rows")?,
            most(rows.iter().map(|r| r.ts.div_euclid(3_600_000))).context("no rows")?,
        ),
    };
    let mut t = format!(
        "# H-592 reading\n\nTop coin {}, top hour {}. A third = `n, share that goes on of 100`.\n\n| moments | outcome | mark | stratum | went along | middle | stayed | went along / rest [95 %] | p |\n|---|---|---|---|---|---|---|---|---|\n",
        read.top.0, read.top.1
    );
    let mut bar = String::new();
    for (kind, name) in KINDS {
        for outcome in ["A", "B"] {
            for (mark, label) in MARKS.iter().enumerate() {
                for (stratum, clusters) in &read.clusters(kind, outcome, mark) {
                    // the strata are of the three first marks; the lags only as a whole
                    if mark > 2 && stratum != "all" {
                        continue;
                    }
                    let th = stats::thirds(clusters, Some(0));
                    if kind == 3 && outcome == "A" && mark == 0 && stratum == "all" {
                        let met = th.ratio >= 1.3 && th.ratio_band.0 > 1.0;
                        bar = format!(
                            "\n## The bar (third of the way, A, `both`): went along / rest >= 1.3, the band above 1.0\n\n{:.2} [{:.2} .. {:.2}], p {:.3}: {}.\n",
                            th.ratio,
                            th.ratio_band.0,
                            th.ratio_band.1,
                            th.p,
                            if met { "met" } else { "not met" }
                        );
                    }
                    writeln!(
                        t,
                        "| {name} | {outcome} | {label} | {stratum} | {}",
                        cells(&th)
                    )?;
                }
            }
        }
    }
    t.push_str(&bar);
    t.push_str(&read.ages());
    t.push_str(&on_lots(lots_tsv, &b)?);
    std::fs::write(out.join("spot-read.md"), t)?;
    Ok(())
}

/// Live's own filled lots by the borders of live's moments: a row in $ of R.
fn on_lots(lots_tsv: &Path, b: &Borders) -> Result<String> {
    let (head, lines) = tsv::open(lots_tsv)?;
    let at = tsv::places(
        &head,
        ["fine", "filled", "r", "dead1s", "both", "spot", "okx"],
    )?;
    // (mark, third) -> filled, stopped, R, in lots of the four grids
    let mut sum: BTreeMap<(usize, usize), (f64, f64, f64)> = BTreeMap::new();
    for line in lines {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let [class, filled, r, dead, both, spot, okx] = tsv::fields(&line, &at)?;
        if filled != "1" {
            continue;
        }
        for (mark, v) in [both, spot, okx].into_iter().enumerate() {
            let t = b
                .get(&(2, class == "1", mark))
                .and_then(|&b| v.parse().ok().and_then(|v| third(v, b)));
            // no mark is its own row
            let s = sum.entry((mark, t.unwrap_or(3))).or_default();
            s.0 += 0.25;
            s.1 += 0.25 * f64::from(u8::from(dead == "1"));
            s.2 += 0.25 * r.parse::<f64>()?;
        }
    }
    let mut t = String::from("\n## Live's own filled lots of these days by the mark (borders of live's moments; a grid; a description)\n\n| mark | third | lots | stopped <= 1 s | of 100 | R |\n|---|---|---|---|---|---|\n");
    for ((mark, i), (n, dead, r)) in &sum {
        let name = ["went along", "middle", "stayed", "no mark"]
            .get(*i)
            .copied()
            .unwrap_or("?");
        writeln!(
            t,
            "| {} | {name} | {n:.1} | {dead:.1} | {:.0} | {r:+.1} |",
            MARKS.get(*mark).copied().unwrap_or("?"),
            100.0 * dead / n
        )?;
    }
    Ok(t)
}
