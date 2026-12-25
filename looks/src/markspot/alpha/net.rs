//! The two public sources. Binance Alpha's aggregated trades (no key): a window of a coin in pages, the trade before the window with it. An answer
//! stops at 1 000 trades: a full page is followed by `fromId` until the window's end, and the window is told as one that met the limit. Tardis: the
//! vendor's free index-part rows of the 1st of a month, one request a minute. At most 4.5 requests a second; 429 waits; 403 / 418 stops the run.

use super::{lot_hours, lots, parts, plan, Part, ALPHA, LAST_MS, OCT1_MS, RAW};
use crate::markspot::{Args, DAY_MS, HOUR_MS};
use anyhow::{anyhow, bail, ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const TRADES: &str = "https://www.binance.com/bapi/defi/v1/public/alpha-trade/agg-trades";
const TOKENS: &str =
    "https://www.binance.com/bapi/defi/v1/public/wallet-direct/buw/wallet/cex/alpha/all/token/list";
const PAIRS: &str = "https://www.binance.com/bapi/defi/v1/public/alpha-trade/get-exchange-info";
const TARDIS: &str = "https://api.tardis.dev/v1/data-feeds/binance-futures";
const AGENT: &str = "research-client";
pub const PAGE: usize = 1000;
/// The first bytes of a zstd frame.
const ZSTD: [u8; 4] = [0x28, 0xb5, 0x2f, 0xfd];
const SPACING: Duration = Duration::from_millis(222);
/// A window of an hour reaches this far before the hour and after it.
/// Every this many minutes of a free day is read.
const EVERY_MIN: usize = 2;
const BEFORE_MS: i64 = 120_000;
const AFTER_MS: i64 = 15_000;
/// The days whose index-part rows are free.
pub const FREE_DAYS: [i64; 3] = [OCT1_MS, OCT1_MS + 31 * DAY_MS, OCT1_MS + 61 * DAY_MS];

/// One aggregated trade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trade {
    pub id: i64,
    pub t: i64,
    pub p: f64,
    pub q: f64,
}

/// What a request asks of the trades.
#[derive(Clone, Copy, Debug)]
pub enum Query {
    /// `[from, to]`, the first of them
    Window(i64, i64),
    /// from this trade id on
    From(i64),
    /// the last trades at or before this moment
    Last(i64),
}

/// The trades of `[from, to]` and the number of pages; more than one page = the window met the limit of an answer.
pub fn window(
    mut get: impl FnMut(Query) -> Result<Vec<Trade>>,
    from: i64,
    to: i64,
) -> Result<(Vec<Trade>, usize)> {
    let mut page = get(Query::Window(from, to))?;
    let mut pages = 1;
    let mut out = Vec::new();
    loop {
        let full = page.len() >= PAGE;
        let last = page.last().map(|x| (x.id, x.t));
        out.extend(page.into_iter().filter(|x| x.t <= to));
        match last {
            Some((id, t)) if full && t <= to => {
                page = get(Query::From(id + 1))?;
                pages += 1;
                ensure!(
                    page.first().is_none_or(|x| x.id > id),
                    "a page did not move past trade {id}"
                );
            }
            _ => return Ok((out, pages)),
        }
    }
}

/// Trade ids given twice and trades whose time is under the one before, in the order of the answer.
pub fn order(rows: &[Trade]) -> (usize, usize) {
    let mut ids = BTreeSet::new();
    let twice = rows.iter().filter(|x| !ids.insert(x.id)).count();
    (twice, rows.windows(2).filter(|w| w[1].t < w[0].t).count())
}

struct Net {
    rt: tokio::runtime::Runtime,
    http: reqwest::Client,
    next: Mutex<Instant>,
    asked: AtomicUsize,
    waited: AtomicUsize,
    refused: AtomicBool,
}

impl Net {
    fn new() -> Result<Net> {
        Ok(Net {
            rt: tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()?,
            http: reqwest::Client::builder()
                .user_agent(AGENT)
                .timeout(Duration::from_secs(90))
                .build()?,
            next: Mutex::new(Instant::now()),
            asked: AtomicUsize::new(0),
            waited: AtomicUsize::new(0),
            refused: AtomicBool::new(false),
        })
    }

    fn turn(&self) -> Result<()> {
        let at = {
            let mut next = self.next.lock().map_err(|_| anyhow!("lock"))?;
            let at = (*next).max(Instant::now());
            *next = at + SPACING;
            at
        };
        std::thread::sleep(at.saturating_duration_since(Instant::now()));
        Ok(())
    }

    fn get(&self, url: &str) -> Result<Vec<u8>> {
        let mut tries = 0u32;
        loop {
            ensure!(
                !self.refused.load(Ordering::Relaxed),
                "refused before: the run stops"
            );
            self.turn()?;
            self.asked.fetch_add(1, Ordering::Relaxed);
            let answer: Result<(u16, Option<u64>, Vec<u8>), reqwest::Error> =
                self.rt.block_on(async {
                    // the vendor answers 406 to a request that names no encoding; the exchange's answers are asked plain
                    let mut ask = self.http.get(url);
                    if url.starts_with(TARDIS) {
                        ask = ask.header("accept-encoding", "zstd");
                    }
                    let r = ask.send().await?;
                    let code = r.status().as_u16();
                    let retry = r
                        .headers()
                        .get("retry-after")
                        .and_then(|v| v.to_str().ok()?.parse().ok());
                    Ok((code, retry, r.bytes().await?.to_vec()))
                });
            let why = match answer {
                Ok((200, _, body)) if body.starts_with(&ZSTD) => {
                    return zstd::stream::decode_all(body.as_slice()).context("zstd");
                }
                Ok((200, _, body)) => return Ok(body),
                Ok((code @ (403 | 418), _, _)) => {
                    self.refused.store(true, Ordering::Relaxed);
                    bail!("HTTP {code} - refused, the run stops: {url}");
                }
                Ok((429, retry, _)) => {
                    self.waited.fetch_add(1, Ordering::Relaxed);
                    std::thread::sleep(Duration::from_secs(retry.unwrap_or(30 << tries.min(3))));
                    "HTTP 429".to_string()
                }
                Ok((code @ (400 | 404 | 406), _, body)) => bail!(
                    "HTTP {code}: {url}: {}",
                    String::from_utf8_lossy(&body[..body.len().min(200)])
                ),
                Ok((code, _, _)) => format!("HTTP {code}"),
                Err(e) => format!("{e}"),
            };
            tries += 1;
            ensure!(tries < 6, "{why} after {tries} tries: {url}");
            std::thread::sleep(Duration::from_secs(u64::from(tries) * 2));
        }
    }

    fn json(&self, url: &str) -> Result<serde_json::Value> {
        let j: serde_json::Value = serde_json::from_slice(&self.get(url)?).context("json")?;
        ensure!(
            j["code"] == "000000",
            "code {} {}: {url}",
            j["code"],
            j["message"]
        );
        Ok(j)
    }

    fn trades(&self, pair: &str, q: Query) -> Result<Vec<Trade>> {
        let tail = match q {
            Query::Window(a, b) => format!("&startTime={a}&endTime={b}&limit={PAGE}"),
            Query::From(id) => format!("&fromId={id}&limit={PAGE}"),
            Query::Last(t) => format!("&endTime={t}&limit=1"),
        };
        let j = self.json(&format!("{TRADES}?symbol={pair}{tail}"))?;
        let list = j["data"].as_array().context("no data")?;
        list.iter()
            .map(|x| {
                Ok(Trade {
                    id: x["a"].as_i64().context("a")?,
                    t: x["T"].as_i64().context("T")?,
                    p: x["p"].as_str().context("p")?.parse()?,
                    q: x["q"].as_str().context("q")?.parse()?,
                })
            })
            .collect()
    }
}

/// A coin's pair at Alpha.
#[derive(Clone, Debug)]
struct Pair {
    part: Part,
    id: String,
    pair: String,
    /// tokens of this ticker, and the chosen one's price over the part's
    tickers: usize,
    ratio: f64,
}

/// The token of a part: the ticker, and among several the one whose price is nearest to the part's.
fn pairs(net: &Net, a: &Args, coins: &BTreeMap<String, Part>) -> Result<Vec<Pair>> {
    let tokens = net.json(TOKENS)?;
    let listed = net.json(PAIRS)?;
    std::fs::write(a.work.join("tokens.json"), serde_json::to_vec(&tokens)?)?;
    std::fs::write(a.work.join("exinfo.json"), serde_json::to_vec(&listed)?)?;
    let tokens = tokens["data"].as_array().context("tokens")?;
    let mut out = Vec::new();
    for part in coins.values() {
        let mine: Vec<(&str, f64)> = tokens
            .iter()
            .filter(|t| {
                t["symbol"]
                    .as_str()
                    .is_some_and(|s| s.eq_ignore_ascii_case(&part.base))
            })
            .filter_map(|t| {
                let p: f64 = t["price"].as_str()?.parse().ok()?;
                Some((t["alphaId"].as_str()?, p * part.mult / part.price))
            })
            .collect();
        let best = mine
            .iter()
            .filter(|x| x.1 > 0.0)
            .min_by(|x, y| x.1.ln().abs().total_cmp(&y.1.ln().abs()));
        let (id, ratio) = best.map_or(("", f64::NAN), |x| (x.0, x.1));
        // the pair the part names, while it trades; else the token's other pair that does (a part named `XUSDT` whose token trades in USDC only)
        let trades = |q: &str| {
            listed["data"]["symbols"].as_array().is_some_and(|l| {
                l.iter()
                    .any(|s| s["symbol"] == format!("{id}{q}") && s["status"] == "TRADING")
            })
        };
        let quote = [part.quote, "USDC", "USDT"]
            .into_iter()
            .find(|q| trades(q))
            .unwrap_or(part.quote);
        out.push(Pair {
            pair: format!("{id}{quote}"),
            id: id.to_string(),
            tickers: mine.len(),
            ratio,
            part: part.clone(),
        });
    }
    Ok(out)
}

#[derive(Clone, Debug)]
struct Window {
    pair: usize,
    from: i64,
    to: i64,
    /// blow | lot | day
    kind: &'static str,
    at: i64,
}

fn put(rows: &mut BTreeMap<i64, Trade>, list: &[Trade]) {
    for x in list {
        rows.insert(x.id, *x);
    }
}

/// Trades by time (then id) into the reader's compact tape and the raw one.
fn keep(a: &Args, vsym: &str, rows: &BTreeMap<i64, Trade>, hours: &BTreeSet<i64>) -> Result<()> {
    let mut list: Vec<Trade> = rows.values().copied().collect();
    list.sort_by_key(|x| (x.t, x.id));
    let mut raw = Vec::with_capacity(list.len() * 32);
    for x in &list {
        for part in [
            x.id.to_le_bytes(),
            x.t.to_le_bytes(),
            x.p.to_le_bytes(),
            x.q.to_le_bytes(),
        ] {
            raw.extend_from_slice(&part);
        }
    }
    let mut bin = Vec::new();
    crate::markspot::fetch::compact(list.iter().map(|x| (x.t, x.p)).collect(), &mut bin);
    for (dir, bytes) in [(ALPHA, &bin), (RAW, &raw)] {
        let d = a.tape.join(dir);
        std::fs::create_dir_all(&d)?;
        std::fs::write(d.join(format!("{vsym}.bin")), bytes)?;
    }
    let text: String = hours.iter().map(|h| format!("{h}\n")).collect();
    std::fs::write(a.tape.join(ALPHA).join(format!("{vsym}.hours")), text)?;
    Ok(())
}

pub fn fetch(a: &Args) -> Result<()> {
    let start = Instant::now();
    std::fs::create_dir_all(&a.work)?;
    let net = Net::new()?;
    let coins = parts(a)?;
    let mut pairs = pairs(&net, a, &coins)?;
    if !a.only.is_empty() {
        pairs.retain(|p| a.only.contains(&p.part.coin));
    }
    let plan = plan(a)?;
    let lot = lot_hours(&lots(a)?, &coins);
    let mut windows = Vec::new();
    for (k, p) in pairs.iter().enumerate() {
        if p.id.is_empty() {
            continue;
        }
        let coin = &p.part.coin;
        let blow: BTreeSet<i64> = plan
            .hours
            .get(coin)
            .into_iter()
            .flatten()
            .copied()
            .collect();
        let extra = lot
            .iter()
            .filter(|x| &x.0 == coin && !blow.contains(&x.1))
            .map(|x| (x.1, "lot"));
        for (h, kind) in blow.iter().map(|&h| (h, "blow")).chain(extra) {
            ensure!(
                h * HOUR_MS < LAST_MS,
                "{coin}: hour {h} is after 18 December"
            );
            windows.push(Window {
                pair: k,
                from: h * HOUR_MS - BEFORE_MS,
                to: (h + 1) * HOUR_MS + AFTER_MS - 1,
                kind,
                at: h,
            });
        }
        // the free days: the coins of `mark-spot` and the others with a part alike
        for day in FREE_DAYS {
            windows.push(Window {
                pair: k,
                from: day - 3_600_000,
                to: day + DAY_MS - 1,
                kind: "day",
                at: day / HOUR_MS,
            });
        }
    }
    let next = AtomicUsize::new(0);
    type Done = (usize, String, Vec<Trade>, usize);
    let done: Mutex<Vec<(usize, Done)>> = Default::default();
    std::thread::scope(|sc| -> Result<()> {
        let hs: Vec<_> = (0..a.threads)
            .map(|_| {
                sc.spawn(|| -> Result<()> {
                    loop {
                        let k = next.fetch_add(1, Ordering::Relaxed);
                        let Some(w) = windows.get(k) else {
                            return Ok(());
                        };
                        let pair = &pairs[w.pair].pair;
                        let got = window(|q| net.trades(pair, q), w.from, w.to).and_then(|x| {
                            let before = net.trades(pair, Query::Last(w.from - 1))?;
                            Ok((x, before))
                        });
                        ensure!(
                            !net.refused.load(Ordering::Relaxed),
                            "{}",
                            got.as_ref()
                                .err()
                                .map_or_else(String::new, |e| format!("{e:#}"))
                        );
                        let one = match got {
                            Ok(((mut rows, pages), before)) => {
                                let n = rows.len();
                                rows.extend(before);
                                let state = if n == 0 { "empty" } else { "ok" };
                                (n, state.to_string(), rows, pages)
                            }
                            Err(e) => (
                                0,
                                format!("error: {e:#}").replace(['\t', '\n'], " "),
                                Vec::new(),
                                0,
                            ),
                        };
                        done.lock().map_err(|_| anyhow!("lock"))?.push((k, one));
                    }
                })
            })
            .collect();
        for h in hs {
            h.join().map_err(|_| anyhow!("a thread died"))??;
        }
        Ok(())
    })?;
    let mut done = done.into_inner().map_err(|_| anyhow!("lock"))?;
    done.sort_by_key(|x| x.0);
    let mut table =
        String::from("coin\tkind\thour\tstate\ttrades\tpages\tids twice\ttime goes back\n");
    let mut per: Vec<(BTreeMap<i64, Trade>, BTreeSet<i64>)> =
        pairs.iter().map(|_| Default::default()).collect();
    for (k, (n, state, rows, pages)) in done {
        let w = &windows[k];
        let coin = &pairs[w.pair].part.coin;
        // the answer in its own order (the trade before the window, at the end, left out)
        let (twice, back) = order(&rows[..n]);
        table.push_str(&format!(
            "{coin}\t{}\t{}\t{state}\t{n}\t{pages}\t{twice}\t{back}\n",
            w.kind, w.at
        ));
        let (all, hours) = &mut per[w.pair];
        put(all, &rows);
        if !state.starts_with("error") {
            if w.kind == "day" {
                hours.extend(w.at..w.at + 24);
            } else {
                hours.insert(w.at);
            }
        }
    }
    keep_table(a, "windows.tsv", &table)?;
    let mut table = String::from("coin\tvsym\talphaId\tpair\ttickers\tprice over part\tweight today\tmult\tfirst trade ms\ttrades kept\n");
    for (p, (rows, hours)) in pairs.iter().zip(&per) {
        let first = if p.id.is_empty() {
            None
        } else {
            net.trades(&p.pair, Query::From(1))
                .ok()
                .and_then(|x| x.first().map(|x| x.t))
        };
        if !p.id.is_empty() {
            keep(a, &p.part.vsym, rows, hours)?;
        }
        table.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{}\t{}\t{}\n",
            p.part.coin,
            p.part.vsym,
            p.id,
            p.pair,
            p.tickers,
            p.ratio,
            p.part.weight,
            p.part.mult,
            first.unwrap_or(0),
            rows.len()
        ));
    }
    keep_table(a, "pairs.tsv", &table)?;
    super::write(
        a,
        "fetch.txt",
        &format!(
            "fetch: {} s, requests {}, 429 waits {}, windows {}, coins {}\n",
            start.elapsed().as_secs(),
            net.asked.load(Ordering::Relaxed),
            net.waited.load(Ordering::Relaxed),
            windows.len(),
            pairs.len()
        ),
    )
}

/// A table by coin (first column); a run of `--only` coins replaces their lines and keeps the others'.
fn keep_table(a: &Args, name: &str, table: &str) -> Result<()> {
    let path = a.work.join(name);
    let mut out = table.to_string();
    if !a.only.is_empty() {
        let old = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
        for line in old.lines().skip(1) {
            let coin = line.split('\t').next().unwrap_or_default();
            if !a.only.iter().any(|c| c == coin) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    std::fs::write(path, out)?;
    Ok(())
}

/// The free index-part rows of the three days: one request a minute, the coins of `parts` only; the data lines as they came, one file a day (zstd).
pub fn tardis(a: &Args) -> Result<()> {
    let start = Instant::now();
    std::fs::create_dir_all(&a.work)?;
    let net = Net::new()?;
    let symbols: Vec<String> = parts(a)?.keys().map(|c| c.to_lowercase()).collect();
    // the vendor takes under 50 symbols a request
    let filters: Vec<String> = symbols
        .chunks(45)
        .map(|c| serde_json::json!([{"channel": "indexConstituents", "symbols": c}]).to_string())
        .collect();
    let asks = 1440 / EVERY_MIN * filters.len();
    let mut told = String::new();
    for day in FREE_DAYS {
        let date = chrono::DateTime::from_timestamp_millis(day)
            .context("day")?
            .format("%Y-%m-%d")
            .to_string();
        let next = AtomicUsize::new(0);
        let got: Mutex<BTreeMap<usize, Vec<u8>>> = Default::default();
        let failed: Mutex<Vec<String>> = Default::default();
        std::thread::scope(|sc| -> Result<()> {
            let hs: Vec<_> = (0..a.threads)
                .map(|_| {
                    sc.spawn(|| -> Result<()> {
                        loop {
                            let k = next.fetch_add(1, Ordering::Relaxed);
                            if k >= asks {
                                return Ok(());
                            }
                            let url = reqwest::Url::parse_with_params(
                                TARDIS,
                                [
                                    ("from", date.clone()),
                                    ("offset", (k / filters.len() * EVERY_MIN).to_string()),
                                    ("filters", filters[k % filters.len()].clone()),
                                ],
                            )?;
                            match net.get(url.as_str()) {
                                Ok(body) => {
                                    got.lock().map_err(|_| anyhow!("lock"))?.insert(k, body);
                                }
                                Err(e) => {
                                    ensure!(!net.refused.load(Ordering::Relaxed), "{e:#}");
                                    failed
                                        .lock()
                                        .map_err(|_| anyhow!("lock"))?
                                        .push(format!("{date} request {k}: {e:#}"));
                                }
                            }
                        }
                    })
                })
                .collect();
            for h in hs {
                h.join().map_err(|_| anyhow!("a thread died"))??;
            }
            Ok(())
        })?;
        let got = got.into_inner().map_err(|_| anyhow!("lock"))?;
        let mut text = Vec::new();
        for body in got.values() {
            text.extend(
                body.split(|&b| b == b'\n')
                    .filter(|l| l.len() > 2)
                    .flat_map(|l| l.iter().copied().chain([b'\n'])),
            );
        }
        let packed = zstd::stream::encode_all(text.as_slice(), 9)?;
        std::fs::write(a.work.join(format!("tardis-{date}.zst")), &packed)?;
        let failed = failed.into_inner().map_err(|_| anyhow!("lock"))?;
        told.push_str(&format!(
            "{date}: requests answered {} of {asks} (every {EVERY_MIN}nd minute, {} symbol sets), failed {} (first: {:?}), {} KB packed\n",
            got.len(),
            filters.len(),
            failed.len(),
            failed.first(),
            packed.len() / 1024
        ));
    }
    told.push_str(&format!(
        "tardis: {} s, requests {}, 429 waits {}\n",
        start.elapsed().as_secs(),
        net.asked.load(Ordering::Relaxed),
        net.waited.load(Ordering::Relaxed)
    ));
    super::write(a, "tardis.txt", &told)
}
