//! `new-highs wall-fetch`: TK-1125, H-534. The vendor's one-second mark stream of Binance USD-M, only the hours that hold a blow (the hour before too when the blow stands in its first 2 minutes, the hour
//! after when in its last 2), kept once: `<out>/<SYM>.mk` = rows of 24 bytes (stamp ms, mark x 1e8, index x 1e8; little-endian, sorted by stamp) and `<out>/<SYM>.hours` = the hours asked, each
//! `ok` or `missing` (404). An hour already there is not asked again. The client, the key and the redirects are the ones of the book reader.

use super::tsv;
use crate::wickentry::book::fetch::push_name;
use crate::wickentry::book::hour::{self, MarkRow};
use crate::wickentry::book::HOUR_MS;
use crate::wickentry::otherex::quotes::fetch;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

const BASE: &str = "https://api.cryptohftdata.com/v1/download?file=binance_futures";
/// A blow this close to the hour's edge needs the hour beside it.
const EDGE_MS: i64 = 120_000;
/// Files asked before the coins' files are written.
const CHUNK: usize = 400;
/// The histogram of the recorder's delay ends here, ms.
const DELAY_TOP: usize = 5_000;

#[derive(clap::Args, Debug)]
pub struct FetchArgs {
    /// lists with the columns `sym`, `t_blow` (and `size_pct` when `--min-size-pct` is above 0)
    #[arg(long, num_args = 1..)]
    pub list: Vec<PathBuf>,
    /// only the rows of this size and more, %
    #[arg(long, default_value_t = 0.0)]
    pub min_size_pct: f64,
    /// whole days of this many coin-days of `--candles`, for the gate
    #[arg(long, requires = "candles")]
    pub gate_days: Option<usize>,
    /// the public one-minute mark-price candles
    #[arg(long)]
    pub candles: Option<PathBuf>,
    #[arg(long)]
    pub out: PathBuf,
}

/// The hours of a blow at `t`.
pub fn hours_of(t: i64) -> Vec<i64> {
    let (h, r) = (t.div_euclid(HOUR_MS), t.rem_euclid(HOUR_MS));
    let mut out = vec![h];
    if r < EDGE_MS {
        out.push(h - 1);
    }
    if r >= HOUR_MS - EDGE_MS {
        out.push(h + 1);
    }
    out
}

/// (coin, days since 1970) of `<SYM>-1m-<YYYY-MM-DD>.csv`.
pub fn coin_day(name: &str) -> Option<(String, i64)> {
    let (sym, date) = name.strip_suffix(".csv")?.split_once("-1m-")?;
    let day = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    let epoch = chrono::NaiveDate::from_ymd_opt(1970, 1, 1)?;
    Some((sym.to_string(), day.signed_duration_since(epoch).num_days()))
}

/// Every `len / n`-th coin-day of the candle files, by name.
pub fn gate_days(dir: &Path, n: usize) -> Result<Vec<(String, i64)>> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .with_context(|| format!("candles {}", dir.display()))?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|x| coin_day(x).is_some())
        .collect();
    names.sort();
    let step = (names.len() / n.max(1)).max(1);
    Ok(names
        .iter()
        .step_by(step)
        .take(n)
        .filter_map(|x| coin_day(x))
        .collect())
}

/// `.../binance_futures/<day>/<HH>/<coin>_mark_price.parquet`.
pub fn url(coin: &str, hour: i64) -> Result<String> {
    let at =
        chrono::DateTime::from_timestamp_millis(hour * HOUR_MS).context("hour out of range")?;
    let mut s = format!("{BASE}/{}/", at.format("%Y-%m-%d/%H"));
    push_name(&mut s, coin)?;
    s.push_str("_mark_price.parquet");
    Ok(s)
}

/// One coin's rows and the hours they come from.
#[derive(Default, Debug, PartialEq)]
pub struct Marks {
    pub t: Vec<i64>,
    pub mark: Vec<i64>,
    pub index: Vec<i64>,
    /// hour -> the vendor had it
    pub hours: BTreeMap<i64, bool>,
}

impl Marks {
    /// What is kept of `sym`; empty when nothing is.
    pub fn load(dir: &Path, sym: &str) -> Result<Marks> {
        let mut m = Marks::default();
        if let Ok(text) = fs::read_to_string(dir.join(format!("{sym}.hours"))) {
            for line in text.lines() {
                let (h, state) = line.split_once('\t').context("hours line")?;
                m.hours.insert(h.parse()?, state == "ok");
            }
        }
        if let Ok(raw) = fs::read(dir.join(format!("{sym}.mk"))) {
            for rec in raw.chunks_exact(24) {
                let mut x = rec.chunks_exact(8).map(|c| {
                    let mut b = [0u8; 8];
                    b.copy_from_slice(c);
                    i64::from_le_bytes(b)
                });
                if let (Some(t), Some(mark), Some(index)) = (x.next(), x.next(), x.next()) {
                    m.t.push(t);
                    m.mark.push(mark);
                    m.index.push(index);
                }
            }
        }
        Ok(m)
    }

    pub fn save(&self, dir: &Path, sym: &str) -> Result<()> {
        let mut raw = Vec::with_capacity(self.t.len() * 24);
        for ((t, mark), index) in self.t.iter().zip(&self.mark).zip(&self.index) {
            for x in [t, mark, index] {
                raw.extend_from_slice(&x.to_le_bytes());
            }
        }
        fs::write(dir.join(format!("{sym}.mk")), raw)?;
        let mut hours = String::new();
        for (h, ok) in &self.hours {
            let _ = writeln!(hours, "{h}\t{}", if *ok { "ok" } else { "missing" });
        }
        fs::write(dir.join(format!("{sym}.hours")), hours)?;
        Ok(())
    }

    /// Adds the rows with a mark price; the stamps stay sorted and single.
    pub fn add(&mut self, rows: &[MarkRow]) {
        let mut all: BTreeMap<i64, (i64, i64)> = self
            .t
            .iter()
            .zip(&self.mark)
            .zip(&self.index)
            .map(|((&t, &m), &i)| (t, (m, i)))
            .collect();
        for r in rows.iter().filter(|r| r.mark > 0) {
            all.insert(r.t, (r.mark, r.index));
        }
        self.t = all.keys().copied().collect();
        self.mark = all.values().map(|v| v.0).collect();
        self.index = all.values().map(|v| v.1).collect();
    }

    /// The last row with a stamp at or before `t`.
    pub fn last(&self, t: i64) -> Option<usize> {
        self.t.partition_point(|&x| x <= t).checked_sub(1)
    }
}

type Got = (String, i64, Option<Vec<MarkRow>>, usize);
/// The hours of one coin with their rows.
type Hours = Vec<(i64, Option<Vec<MarkRow>>)>;

fn decode(body: Option<Vec<u8>>, job: &(String, i64)) -> Result<Got> {
    let bytes = body.as_ref().map_or(0, Vec::len);
    let rows = body.map(|b| hour::marks(&b)).transpose()?;
    Ok((job.0.clone(), job.1, rows, bytes))
}

/// The (coin, hour) asked for by the arguments.
fn wanted(a: &FetchArgs) -> Result<BTreeSet<(String, i64)>> {
    let mut out = BTreeSet::new();
    for path in &a.list {
        let table = tsv::read(path)?;
        table.require(&["sym", "t_blow"])?;
        for r in table.rows() {
            if r.str("sym") == "LYNUSDT"
                || (a.min_size_pct > 0.0 && r.f("size_pct").unwrap_or(0.0) < a.min_size_pct)
            {
                continue;
            }
            for h in hours_of(r.i("t_blow")) {
                out.insert((r.str("sym").to_string(), h));
            }
        }
    }
    if let (Some(n), Some(dir)) = (a.gate_days, &a.candles) {
        for (sym, day) in gate_days(dir, n)? {
            for h in 0..24 {
                out.insert((sym.clone(), day * 24 + h));
            }
        }
    }
    Ok(out)
}

/// The delay at this share of the histogram, ms.
fn quantile(hist: &[u64], q: f64) -> usize {
    let total: u64 = hist.iter().sum();
    let want = crate::wickwalk::num::f64_from_usize(usize::try_from(total).unwrap_or(0)) * q;
    let mut seen = 0.0;
    for (ms, &n) in hist.iter().enumerate() {
        seen += crate::wickwalk::num::f64_from_usize(usize::try_from(n).unwrap_or(0));
        if seen >= want {
            return ms;
        }
    }
    DELAY_TOP
}

pub fn run(a: &FetchArgs) -> Result<()> {
    let started = Instant::now();
    fs::create_dir_all(&a.out)?;
    let mut held: BTreeMap<String, BTreeSet<i64>> = BTreeMap::new();
    let mut todo = Vec::new();
    let all = wanted(a)?;
    for (sym, h) in &all {
        if !held.contains_key(sym) {
            let m = Marks::load(&a.out, sym)?;
            held.insert(sym.clone(), m.hours.keys().copied().collect());
        }
        if held.get(sym).is_none_or(|x| !x.contains(h)) {
            todo.push((sym.clone(), *h));
        }
    }
    eprintln!(
        "wall-fetch: hours wanted {}, to ask {}",
        all.len(),
        todo.len()
    );
    // month -> (asked, missing, bytes)
    let mut by_month: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
    let mut delay = vec![0u64; DELAY_TOP + 1];
    let mut done = 0;
    for chunk in todo.chunks(CHUNK) {
        let jobs = chunk
            .iter()
            .map(|(sym, h)| Ok((url(sym, *h)?, (sym.clone(), *h))))
            .collect::<Result<Vec<_>>>()?;
        let got: Vec<Got> = fetch(jobs, decode)?;
        let mut by_sym: BTreeMap<String, Hours> = BTreeMap::new();
        for (sym, h, rows, bytes) in got {
            let at = chrono::DateTime::from_timestamp_millis(h * HOUR_MS).context("hour")?;
            let m = by_month.entry(at.format("%Y-%m").to_string()).or_default();
            m.0 += 1;
            m.1 += usize::from(rows.is_none());
            m.2 += bytes;
            by_sym.entry(sym).or_default().push((h, rows));
        }
        for (sym, hours) in by_sym {
            let mut marks = Marks::load(&a.out, &sym)?;
            let mut rows = Vec::new();
            for (h, got) in hours {
                marks.hours.insert(h, got.is_some());
                rows.extend(got.unwrap_or_default());
            }
            for r in &rows {
                if r.received_ns > 0 {
                    let ms = usize::try_from((r.received_ns / 1_000_000 - r.t).max(0))?;
                    if let Some(slot) = delay.get_mut(ms.min(DELAY_TOP)) {
                        *slot += 1;
                    }
                }
            }
            marks.add(&rows);
            marks.save(&a.out, &sym)?;
        }
        done += chunk.len();
        eprintln!("wall-fetch: {done} of {}", todo.len());
    }
    println!("month\tasked\tmissing\tmb");
    for (month, (asked, missing, bytes)) in &by_month {
        println!("{month}\t{asked}\t{missing}\t{}", bytes / 1_000_000);
    }
    println!(
        "recorder_delay_ms\tp50 {}\tp90 {}\tp99 {}",
        quantile(&delay, 0.5),
        quantile(&delay, 0.9),
        quantile(&delay, 0.99)
    );
    println!("wall_s\t{}", started.elapsed().as_secs());
    Ok(())
}
