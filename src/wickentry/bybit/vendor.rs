//! The vendor's (CryptoHFTData) hour files of Bybit's public trade stream: `bybit/<day>/<HH>/<SYM>_trades.parquet`. The client, the key and the redirects are the ones of the book reader
//! (`book::fetch`). At most `STREAMS` requests at once over the whole process. 404 = the vendor has no such hour (counted by the caller, never a quiet hour). The first 403 or 429 stops every
//! stream; a dropped connection is tried twice more. No raw file is kept on disk (`cache` holds the few files of the size sample, so that they are not asked twice).

use crate::wickentry::book::fetch::{get_url, push_name, Client, Fetched, Http};
use crate::wickentry::book::HOUR_MS;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;

pub const STREAMS: usize = 16;
const RETRIES: u32 = 2;
const BASE: &str = "https://api.cryptohftdata.com/v1/download?file=bybit";

/// `.../bybit/<day>/<HH>/<SYM>_trades.parquet` of hour number `hour` (ms / 3 600 000, UTC).
pub fn url(sym: &str, hour: i64) -> Result<String> {
    let at =
        chrono::DateTime::from_timestamp_millis(hour * HOUR_MS).context("hour out of range")?;
    let mut s = format!("{BASE}/{}/", at.format("%Y-%m-%d/%H"));
    push_name(&mut s, sym)?;
    s.push_str("_trades.parquet");
    Ok(s)
}

/// `.../bybit/<day>/<HH>/<SYM>_orderbook.parquet`.
pub fn book_url(sym: &str, hour: i64) -> Result<String> {
    Ok(url(sym, hour)?.replace("_trades.parquet", "_orderbook.parquet"))
}

#[must_use]
pub fn cache_name(sym: &str, hour: i64) -> String {
    format!("{sym}_{hour}.parquet")
}

#[derive(Default)]
struct Counters {
    asked: AtomicU64,
    missing: AtomicU64,
    bytes: AtomicU64,
    retried: AtomicU64,
    refused: AtomicBool,
}

/// What was asked of the vendor so far.
#[derive(Clone, Copy, Debug)]
pub struct Totals {
    pub asked: u64,
    pub missing: u64,
    pub bytes: u64,
    pub retried: u64,
}

pub struct Vendor {
    client: Client,
    sem: Arc<Semaphore>,
    n: Arc<Counters>,
    cache: Option<PathBuf>,
}

async fn one(http: Http, url: String, n: Arc<Counters>) -> Result<Option<Vec<u8>>> {
    let mut tries = 0;
    loop {
        if n.refused.load(Ordering::Relaxed) {
            bail!("stopped: the vendor refused (403 / 429)");
        }
        n.asked.fetch_add(1, Ordering::Relaxed);
        match get_url(&http, &url).await {
            Ok(Fetched::File(f)) => {
                n.bytes
                    .fetch_add(u64::try_from(f.len())?, Ordering::Relaxed);
                return Ok(Some(f));
            }
            Ok(Fetched::Missing) => {
                n.missing.fetch_add(1, Ordering::Relaxed);
                return Ok(None);
            }
            Err(e) => {
                let text = format!("{e:#}");
                if text == "HTTP 403" || text == "HTTP 429" {
                    n.refused.store(true, Ordering::Relaxed);
                    bail!("{url}: {text} - refused, the pass stops");
                }
                if tries == RETRIES {
                    bail!("{url}: {text} after {} tries", tries + 1);
                }
                tries += 1;
                n.retried.fetch_add(1, Ordering::Relaxed);
                tokio::time::sleep(Duration::from_secs(u64::from(tries) * 3)).await;
            }
        }
    }
}

impl Vendor {
    pub fn from_env(cache: Option<PathBuf>) -> Result<Vendor> {
        Ok(Vendor {
            client: Client::from_env()?,
            sem: Arc::new(Semaphore::new(STREAMS)),
            n: Arc::new(Counters::default()),
            cache,
        })
    }

    pub fn totals(&self) -> Totals {
        Totals {
            asked: self.n.asked.load(Ordering::Relaxed),
            missing: self.n.missing.load(Ordering::Relaxed),
            bytes: self.n.bytes.load(Ordering::Relaxed),
            retried: self.n.retried.load(Ordering::Relaxed),
        }
    }

    /// The files at these URLs, many at once, by the hour each one is of; `None` = no such hour.
    pub fn files_at(&self, asked: &[(i64, String)]) -> Result<BTreeMap<i64, Option<Vec<u8>>>> {
        let mut jobs = Vec::new();
        for (h, url) in asked {
            let (http, url, n, sem) = (
                self.client.http(),
                url.clone(),
                self.n.clone(),
                self.sem.clone(),
            );
            let job = self.client.handle().spawn(async move {
                let _permit = sem
                    .acquire_owned()
                    .await
                    .map_err(|_| anyhow!("no permit"))?;
                one(http, url, n).await
            });
            jobs.push((*h, job));
        }
        let handle = self.client.handle();
        let mut out = BTreeMap::new();
        for (h, job) in jobs {
            let got = handle
                .block_on(job)
                .map_err(|_| anyhow!("a download task died"))??;
            out.insert(h, got);
        }
        Ok(out)
    }

    /// The files of `sym` at `hours`, many at once; `None` = no such hour.
    pub fn files(&self, sym: &str, hours: &[i64]) -> Result<BTreeMap<i64, Option<Vec<u8>>>> {
        let mut out = BTreeMap::new();
        let mut jobs = Vec::new();
        for &h in hours {
            let held = self.cache.as_ref().map(|d| d.join(cache_name(sym, h)));
            if let Some(body) = held.and_then(|p| fs::read(p).ok()) {
                out.insert(h, Some(body));
                continue;
            }
            let (http, url, n, sem) = (
                self.client.http(),
                url(sym, h)?,
                self.n.clone(),
                self.sem.clone(),
            );
            let job = self.client.handle().spawn(async move {
                let _permit = sem
                    .acquire_owned()
                    .await
                    .map_err(|_| anyhow!("no permit"))?;
                one(http, url, n).await
            });
            jobs.push((h, job));
        }
        let handle = self.client.handle();
        for (h, job) in jobs {
            let got = handle
                .block_on(job)
                .map_err(|_| anyhow!("a download task died"))??;
            out.insert(h, got);
        }
        Ok(out)
    }
}
