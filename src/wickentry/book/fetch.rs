//! The download of one hour file from the vendor. The key comes from the environment only and is never printed: the header is marked
//! sensitive and the request errors are stripped of their URL.

use anyhow::{anyhow, bail, Context, Result};
use reqwest::header::{HeaderValue, LOCATION};
use reqwest::redirect::Policy;
use reqwest::Url;
use std::ffi::OsString;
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

/// The connection and the key; the key goes to the vendor's own host only.
#[derive(Clone)]
pub struct Http {
    client: reqwest::Client,
    key: HeaderValue,
}

pub struct Client {
    http: Http,
    rt: tokio::runtime::Runtime,
}

/// The key as a header value. An error never shows the value.
pub fn key_from(value: Option<OsString>) -> Result<HeaderValue> {
    let key = value
        .and_then(|v| v.into_string().ok())
        .with_context(|| format!("{KEY_ENV} is not set or not text"))?;
    let mut value = HeaderValue::from_str(key.trim())
        .map_err(|_| anyhow!("{KEY_ENV} is not a header value"))?;
    value.set_sensitive(true);
    Ok(value)
}

/// Whether a redirect from `from` to `to` may carry the key: the same scheme, host and port only.
pub fn carries_key(from: &Url, to: &Url) -> bool {
    from.scheme() == to.scheme()
        && from.host_str() == to.host_str()
        && from.port_or_known_default() == to.port_or_known_default()
}

impl Client {
    pub fn from_env() -> Result<Self> {
        let key = key_from(std::env::var_os(KEY_ENV))?;
        Ok(Self {
            http: Http {
                // redirects are followed by hand: a header of ours is not dropped on the way to another host
                client: reqwest::Client::builder()
                    .redirect(Policy::none())
                    .timeout(Duration::from_secs(600))
                    .build()
                    .map_err(reqwest::Error::without_url)?,
                key,
            },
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

    pub fn http(&self) -> Http {
        self.http.clone()
    }

    pub fn handle(&self) -> tokio::runtime::Handle {
        self.rt.handle().clone()
    }
}

/// Redirects followed of one request.
const HOPS: usize = 5;

/// One request, with its redirects.
pub async fn get(http: &Http, coin: &str, hour: i64) -> Result<Fetched> {
    get_url(http, &url(coin, hour)?).await
}

/// One request of any file of the vendor's download host (the key goes to that host only).
pub async fn get_url(http: &Http, url: &str) -> Result<Fetched> {
    let origin = Url::parse(url).context("url")?;
    let mut at = origin.clone();
    for _ in 0..=HOPS {
        let mut req = http.client.get(at.clone());
        if carries_key(&origin, &at) {
            req = req.header("X-API-Key", http.key.clone());
        }
        let resp = req.send().await.map_err(reqwest::Error::without_url)?;
        let status = resp.status();
        if status.is_redirection() {
            let next = resp
                .headers()
                .get(LOCATION)
                .and_then(|v| v.to_str().ok())
                .with_context(|| format!("HTTP {} without a location", status.as_u16()))?;
            at = at.join(next).map_err(|_| anyhow!("a bad redirect"))?;
            continue;
        }
        return match status.as_u16() {
            200 => Ok(Fetched::File(
                resp.bytes()
                    .await
                    .map_err(reqwest::Error::without_url)?
                    .into(),
            )),
            404 => Ok(Fetched::Missing),
            code => bail!("HTTP {code}"),
        };
    }
    bail!("more than {HOPS} redirects")
}

/// `.../binance_futures/<day>/<HH>/<coin>_orderbook.parquet`, the coin percent-encoded.
pub fn url(coin: &str, hour: i64) -> Result<String> {
    let at =
        chrono::DateTime::from_timestamp_millis(hour * HOUR_MS).context("hour out of range")?;
    let mut s = format!("{BASE}/{}/", at.format("%Y-%m-%d/%H"));
    push_name(&mut s, coin)?;
    s.push_str("_orderbook.parquet");
    Ok(s)
}

/// A coin's name in a path, percent-encoded.
pub fn push_name(s: &mut String, coin: &str) -> Result<()> {
    for b in coin.bytes() {
        if b.is_ascii_alphanumeric() || b"_.-~".contains(&b) {
            s.push(char::from(b));
        } else {
            write!(s, "%{b:02X}")?;
        }
    }
    Ok(())
}
