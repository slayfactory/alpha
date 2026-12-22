//! The download of one hour file from the vendor. The key comes from the environment only and is never printed: the header is marked
//! sensitive and the request errors are stripped of their URL.

use anyhow::{anyhow, bail, Context, Result};
use reqwest::header::{HeaderMap, HeaderValue};
use std::fmt::Write as _;
use std::time::Duration;

use super::HOUR_MS;

pub const KEY_ENV: &str = "CRYPTOHFTDATA_API_KEY";
const BASE: &str = "https://api.cryptohftdata.com/v1/download?file=binance_futures";

pub enum Fetched {
    File(Vec<u8>),
    /// HTTP 404: the vendor has no such hour
    Missing,
}

pub struct Client {
    http: reqwest::Client,
    rt: tokio::runtime::Runtime,
}

impl Client {
    pub fn from_env() -> Result<Self> {
        let key = std::env::var(KEY_ENV).with_context(|| format!("{KEY_ENV} is not set"))?;
        let mut value = HeaderValue::from_str(key.trim())
            .map_err(|_| anyhow!("{KEY_ENV} is not a header value"))?;
        value.set_sensitive(true);
        let mut headers = HeaderMap::new();
        headers.insert("X-API-Key", value);
        Ok(Self {
            http: reqwest::Client::builder()
                .default_headers(headers)
                .timeout(Duration::from_secs(600))
                .build()
                .map_err(reqwest::Error::without_url)?,
            rt: tokio::runtime::Builder::new_multi_thread()
                .worker_threads(4)
                .enable_all()
                .build()?,
        })
    }

    /// One try for the file of `coin` at hour number `hour` (ms / 3 600 000).
    pub fn hour(&self, coin: &str, hour: i64) -> Result<Fetched> {
        self.rt.block_on(get(&self.http, coin, hour))
    }

    pub fn http(&self) -> reqwest::Client {
        self.http.clone()
    }

    pub fn handle(&self) -> tokio::runtime::Handle {
        self.rt.handle().clone()
    }
}

/// One request.
pub async fn get(http: &reqwest::Client, coin: &str, hour: i64) -> Result<Fetched> {
    let resp = http
        .get(url(coin, hour)?)
        .send()
        .await
        .map_err(reqwest::Error::without_url)?;
    match resp.status().as_u16() {
        200 => Ok(Fetched::File(
            resp.bytes()
                .await
                .map_err(reqwest::Error::without_url)?
                .into(),
        )),
        404 => Ok(Fetched::Missing),
        code => bail!("HTTP {code}"),
    }
}

/// `.../binance_futures/<day>/<HH>/<coin>_orderbook.parquet`, the coin percent-encoded.
pub fn url(coin: &str, hour: i64) -> Result<String> {
    let at =
        chrono::DateTime::from_timestamp_millis(hour * HOUR_MS).context("hour out of range")?;
    let mut s = format!("{BASE}/{}/", at.format("%Y-%m-%d/%H"));
    for b in coin.bytes() {
        if b.is_ascii_alphanumeric() || b"_.-~".contains(&b) {
            s.push(char::from(b));
        } else {
            write!(s, "%{b:02X}")?;
        }
    }
    s.push_str("_orderbook.parquet");
    Ok(s)
}
