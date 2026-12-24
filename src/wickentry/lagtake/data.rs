//! The two tapes of one coin's day. Binance: the tick store, and the vendor's trade files only for when each print was received.
//! Bybit: the vendor's trade files. Nothing raw is written to disk; a file is decoded and dropped.

use super::sim::{Prints, HOUR_MS};
use crate::wickentry::book::fetch::{get_url, push_name, Client, Fetched, Http};
use crate::wickentry::book::hour::{self, TradeRow};
use anyhow::{anyhow, bail, ensure, Context, Result};
use bytes::Bytes;
use parquet::column::reader::ColumnReader;
use parquet::file::reader::{FileReader, SerializedFileReader};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;

pub const BYBIT: &str = "bybit";
pub const BINANCE: &str = "binance_futures";
const BASE: &str = "https://api.cryptohftdata.com/v1/download?file=";
const STREAMS: usize = 16;
const RETRIES: u64 = 2;

/// `.../<venue>/<day>/<HH>/<SYM>_trades.parquet` of hour number `hour`.
pub fn url(venue: &str, sym: &str, hour: i64) -> Result<String> {
    let at =
        chrono::DateTime::from_timestamp_millis(hour * HOUR_MS).context("hour out of range")?;
    let mut s = format!("{BASE}{venue}/{}/", at.format("%Y-%m-%d/%H"));
    push_name(&mut s, sym)?;
    s.push_str("_trades.parquet");
    Ok(s)
}

#[derive(Default)]
pub struct Counters {
    pub asked: AtomicU64,
    pub missing: AtomicU64,
    pub bytes: AtomicU64,
    refused: AtomicBool,
}

pub struct Vendor {
    client: Client,
    sem: Arc<Semaphore>,
    pub bybit: Arc<Counters>,
    pub binance: Arc<Counters>,
    refused: Arc<Counters>,
}

async fn one(
    http: Http,
    url: String,
    n: Arc<Counters>,
    stop: Arc<Counters>,
) -> Result<Option<Vec<u8>>> {
    let mut tries = 0;
    loop {
        if stop.refused.load(Ordering::Relaxed) {
            bail!("stopped: the vendor refused (403 / 429)");
        }
        match get_url(&http, &url).await {
            Ok(Fetched::File(f)) => {
                n.asked.fetch_add(1, Ordering::Relaxed);
                n.bytes.fetch_add(f.len() as u64, Ordering::Relaxed);
                return Ok(Some(f));
            }
            Ok(Fetched::Missing) => {
                n.asked.fetch_add(1, Ordering::Relaxed);
                n.missing.fetch_add(1, Ordering::Relaxed);
                return Ok(None);
            }
            Err(e) => {
                let why = format!("{e:#}");
                if why == "HTTP 403" || why == "HTTP 429" {
                    stop.refused.store(true, Ordering::Relaxed);
                    bail!("{url}: {why} - refused, the pass stops");
                }
                ensure!(tries < RETRIES, "{url}: {why} after {} tries", tries + 1);
                tries += 1;
                tokio::time::sleep(Duration::from_secs(tries * 3)).await;
            }
        }
    }
}

impl Vendor {
    pub fn from_env() -> Result<Vendor> {
        Ok(Vendor {
            client: Client::from_env()?,
            sem: Arc::new(Semaphore::new(STREAMS)),
            bybit: Arc::default(),
            binance: Arc::default(),
            refused: Arc::default(),
        })
    }

    /// The trade files of `sym` on `venue` at `hours`, many at once; `None` = no such hour.
    pub fn files(&self, venue: &str, sym: &str, hours: &[i64]) -> Result<Vec<Option<Vec<u8>>>> {
        let urls = hours
            .iter()
            .map(|&h| url(venue, sym, h))
            .collect::<Result<Vec<_>>>()?;
        self.get(venue, urls)
    }

    /// The order book files of the same hours.
    pub fn books(&self, venue: &str, sym: &str, hours: &[i64]) -> Result<Vec<Option<Vec<u8>>>> {
        let urls = hours
            .iter()
            .map(|&h| Ok(url(venue, sym, h)?.replace("_trades.parquet", "_orderbook.parquet")))
            .collect::<Result<Vec<_>>>()?;
        self.get(venue, urls)
    }

    #[must_use]
    pub fn asked(&self) -> u64 {
        self.bybit.asked.load(Ordering::Relaxed) + self.binance.asked.load(Ordering::Relaxed)
    }

    #[must_use]
    pub fn missing(&self) -> u64 {
        self.bybit.missing.load(Ordering::Relaxed) + self.binance.missing.load(Ordering::Relaxed)
    }

    pub fn get(&self, venue: &str, urls: Vec<String>) -> Result<Vec<Option<Vec<u8>>>> {
        let n = if venue == BYBIT {
            &self.bybit
        } else {
            &self.binance
        };
        let handle = self.client.handle();
        let mut jobs = Vec::new();
        for url in urls {
            let (http, url, n, stop, sem) = (
                self.client.http(),
                url,
                n.clone(),
                self.refused.clone(),
                self.sem.clone(),
            );
            jobs.push(handle.spawn(async move {
                let _permit = sem
                    .acquire_owned()
                    .await
                    .map_err(|_| anyhow!("no permit"))?;
                one(http, url, n, stop).await
            }));
        }
        jobs.into_iter()
            .map(|j| {
                handle
                    .block_on(j)
                    .map_err(|_| anyhow!("a download task died"))?
            })
            .collect()
    }
}

/// The receive time (ns) of every row of a trade file, in file order.
fn received(raw: &[u8]) -> Result<Vec<i64>> {
    let plain = if raw.starts_with(b"PAR1") {
        Bytes::copy_from_slice(raw)
    } else {
        Bytes::from(zstd::stream::decode_all(raw).context("zstd")?)
    };
    let file = SerializedFileReader::new(plain).context("parquet")?;
    let col = file
        .metadata()
        .file_metadata()
        .schema_descr()
        .columns()
        .iter()
        .position(|c| c.name() == "received_time")
        .context("no column received_time")?;
    let mut out = Vec::new();
    for g in 0..file.num_row_groups() {
        let rg = file.get_row_group(g)?;
        let n = usize::try_from(rg.metadata().num_rows())?;
        let ColumnReader::Int64ColumnReader(mut r) = rg.get_column_reader(col)? else {
            bail!("received_time is not an int64");
        };
        let start = out.len();
        while out.len() - start < n {
            let (rows, _, _) = r.read_records(n - (out.len() - start), None, None, &mut out)?;
            ensure!(rows > 0, "received_time ends early");
        }
    }
    Ok(out)
}

/// The prints of some hour files (in hour order), stably sorted by the exchange's ms; a row given twice (same ms, same id) once.
pub fn prints(files: &[Option<Vec<u8>>]) -> Result<Prints> {
    let mut rows: Vec<(TradeRow, i64)> = Vec::new();
    for raw in files.iter().flatten() {
        let trades = hour::trades(raw)?;
        let recv = received(raw)?;
        ensure!(trades.len() == recv.len(), "the columns differ in length");
        rows.extend(trades.into_iter().zip(recv));
    }
    Ok(assemble(rows))
}

/// Rows with their receive time (ns) as prints; `lag` = receive less trade time, ms.
#[must_use]
pub fn assemble(mut rows: Vec<(TradeRow, i64)>) -> Prints {
    rows.sort_by_key(|r| r.0.t);
    let mut out = Prints::default();
    let mut at = i64::MIN;
    let mut ids: HashSet<i64> = HashSet::new();
    for (r, recv) in rows {
        if r.t != at {
            at = r.t;
            ids.clear();
        }
        if !ids.insert(r.id) {
            continue;
        }
        let p = r.px as f64 / 1e8;
        let size = r.qty as f64 / 10_f64.powi(i32::from(r.dec));
        let lag = (recv - r.t * 1_000_000) as f64 / 1e6;
        out.push(r.t, p, r.sell, p * size, lag);
    }
    out
}

/// The receive lag of one stored print: the first received vendor row of its ms, price and side; else of its price; else of its ms.
#[must_use]
pub fn lag_of(v: &Prints, t: i64, p: f64, sell: bool) -> f64 {
    let a = v.t.partition_point(|&x| x < t);
    let z = v.upto(t);
    let least = |keep: &dyn Fn(usize) -> bool| {
        (a..z)
            .filter(|&k| keep(k))
            .map(|k| v.lag[k])
            .min_by(f64::total_cmp)
    };
    let same = |k: usize| (v.p[k] - p).abs() < 5e-9;
    least(&|k| same(k) && v.sell[k] == sell)
        .or_else(|| least(&same))
        .or_else(|| least(&|_| true))
        .unwrap_or(f64::NAN)
}
