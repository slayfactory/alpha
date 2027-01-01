//! Where a chart's prints come from: the tick store for a day it holds, else the exchange's public `aggTrades`, asked by
//! `curl` with no key, one page of weight 20 in [`GAP`] (200 a minute, a twelfth of
//! the address's 2 400), and let be for ten minutes after a refusal.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use alpha::wickwalk::tape::{CoinTape, DAY_MS};
use serde_json::Value;

use crate::run::fixed;

const GAP: Duration = Duration::from_secs(6);
const REFUSED: Duration = Duration::from_secs(600);
const PAGE: usize = 1_000;
/// Pages of one call: what came is then kept, and a newer trade's chart may go first.
const BATCH: usize = 20;
const URL: &str = "https://fapi.binance.com/fapi/v1/aggTrades";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Print {
    pub ms: i64,
    /// Price and coins, 1e-8.
    pub px: i64,
    pub qty: i64,
    /// The aggressor sold.
    pub sell: bool,
}

/// Prints in time order and the spans between two of them where some are not known.
pub type Taped = (Vec<Print>, Vec<(i64, i64)>);

/// The tick store that holds every day of `[from, to]` of a coin.
pub fn holding<'a>(stores: &'a [PathBuf], coin: &str, from: i64, to: i64) -> Option<&'a Path> {
    let holds = |root: &Path| {
        (from.div_euclid(DAY_MS)..=to.div_euclid(DAY_MS)).all(|d| {
            let date = chrono::DateTime::from_timestamp(d * 86_400, 0)
                .map(|t| t.format("%Y-%m-%d").to_string())
                .unwrap_or_default();
            root.join(coin).join(format!("{coin}-{date}.tk")).is_file()
        })
    };
    stores.iter().map(PathBuf::as_path).find(|r| holds(r))
}

/// The prints of `[from, to]` from a tick store that holds every day of it; `None` = no store does.
pub fn stored(stores: &[PathBuf], coin: &str, from: i64, to: i64) -> Option<Vec<Print>> {
    let last = to.div_euclid(DAY_MS);
    let root = holding(stores, coin, from, to)?;
    let mut tape = CoinTape::with_last_day(root, coin, last);
    let (s, usd, sell) = tape.slice_usd_bm(from, to + 1, from);
    Some(
        s.t.iter()
            .zip(&s.pe8)
            .zip(usd.iter().zip(&sell))
            .map(|((&ms, &px), (&usd, &sell))| Print {
                ms,
                px,
                qty: coins(usd, px),
                sell,
            })
            .collect(),
    )
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "coins of a print in 1e-8, for a dot's size"
)]
fn coins(usd: f64, px: i64) -> i64 {
    (usd / px.max(1) as f64 * 1e16).round() as i64
}

/// How a call for prints ended; what came is given in every case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    Done,
    /// [`BATCH`] pages came and there are more.
    More,
    /// A page did not come.
    Failed,
}

/// The exchange's pages, one at a time, with its own pause between them.
#[derive(Default)]
pub struct Exchange {
    next: Option<Instant>,
}

/// One page as read: `(id, print)`.
pub fn page(body: &str) -> Option<Vec<(u64, Print)>> {
    let rows: Value = serde_json::from_str(body).ok()?;
    rows.as_array()?
        .iter()
        .map(|r| {
            let print = Print {
                ms: r.get("T")?.as_i64()?,
                px: fixed(r.get("p")?.as_str()?)?,
                qty: fixed(r.get("q")?.as_str()?)?,
                sell: r.get("m")?.as_bool()?,
            };
            Some((r.get("a")?.as_u64()?, print))
        })
        .collect()
}

/// The prints and the spans between two of them whose ids are not next to each other.
pub fn joined(rows: &[(u64, Print)]) -> Taped {
    let mut gaps = Vec::new();
    for w in rows.windows(2) {
        if let [a, b] = w {
            if b.0 > a.0 + 1 {
                gaps.push((a.1.ms, b.1.ms));
            }
        }
    }
    (rows.iter().map(|r| r.1).collect(), gaps)
}

impl Exchange {
    fn ask(&mut self, query: &str) -> Option<String> {
        if let Some(at) = self.next {
            std::thread::sleep(at.saturating_duration_since(Instant::now()));
        }
        let out = Command::new("curl")
            .args(["-sS", "--max-time", "10", "-w", "\n%{http_code}"])
            .arg(format!("{URL}?{query}"))
            .output()
            .ok();
        let answer = out.and_then(|o| String::from_utf8(o.stdout).ok());
        let (body, code) = answer.as_deref().and_then(|a| a.rsplit_once('\n'))?;
        // 429 and 418 are the exchange's «stay away»
        let pause = if matches!(code, "429" | "418") {
            REFUSED
        } else {
            GAP
        };
        self.next = Some(Instant::now() + pause);
        (code == "200").then(|| body.to_string())
    }

    /// The aggregates of a coin up to `to` as `(id, print)`: after the one held (`after`), else from `from`, [`BATCH`] pages
    /// at most. What came is not asked for again.
    pub fn span(
        &mut self,
        coin: &str,
        after: Option<u64>,
        from: i64,
        to: i64,
    ) -> (Vec<(u64, Print)>, Span) {
        let mut rows: Vec<(u64, Print)> = Vec::new();
        if !coin.chars().all(char::is_alphanumeric) {
            return (rows, Span::Failed);
        }
        let symbol: String = coin
            .bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() {
                    char::from(b).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect();
        let mut query = match after {
            Some(id) => format!("symbol={symbol}&fromId={}&limit={PAGE}", id + 1),
            None => format!("symbol={symbol}&startTime={from}&limit={PAGE}"),
        };
        for _ in 0..BATCH {
            let Some(next) = self.ask(&query).and_then(|body| page(&body)) else {
                return (rows, Span::Failed);
            };
            let full = next.len() == PAGE;
            let past = next.iter().any(|r| r.1.ms > to);
            rows.extend(next.iter().filter(|r| r.1.ms <= to));
            // a page short of a full one has reached the exchange's present
            let Some(last) = next.last().filter(|_| full && !past) else {
                return (rows, Span::Done);
            };
            query = format!("symbol={symbol}&fromId={}&limit={PAGE}", last.0 + 1);
        }
        (rows, Span::More)
    }
}
