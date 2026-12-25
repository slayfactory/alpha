//! The files of the vendor, eight at once, around the blows only. A liquidation file is kept as it came; a trades file is cut to the windows of the blows of its coin-hour. 404 leaves an
//! empty `.no` beside the name; a 403 / 429 stops the pass (`bybit::vendor`). A rerun asks only what is not there.

use super::{blows, may_trade, names, venue_name, Args, Blow, DAY, HOUR, OTHER, VENUES};
use alpha::wickentry::book::fetch::push_name;
use alpha::wickentry::bybit::vendor::Vendor;
use anyhow::{Context, Result};
use bytes::Bytes;
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::record::RowAccessor;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const AT_ONCE: usize = 8;
const HOST: &str = "https://api.cryptohftdata.com/v1/download?file=";

/// One print of another exchange.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trade {
    pub t: i64,
    pub p: f64,
    pub q: f64,
    /// the buyer was the maker: a sell
    pub sell: bool,
}

/// One liquidation row of a vendor's file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Liq {
    /// the exchange's own time
    pub t: i64,
    /// the vendor's receipt
    pub recv: i64,
    pub e: i64,
    /// the file's `side` says BUY
    pub buy: bool,
    pub q: f64,
    pub p: f64,
}

pub fn path(raw: &Path, venue: usize, coin: &str, hour: i64, trades: bool) -> PathBuf {
    raw.join(venue_name(venue)).join(format!(
        "{coin}_{hour}.{}",
        if trades { "tr" } else { "liq" }
    ))
}

pub fn url(venue: usize, inst: &str, hour: i64, trades: bool) -> Result<String> {
    let at = chrono::DateTime::from_timestamp_millis(hour * HOUR).context("hour")?;
    let mut s = format!("{HOST}{}/{}/", venue_name(venue), at.format("%Y-%m-%d/%H"));
    push_name(&mut s, inst)?;
    s.push_str(if trades {
        "_trades.parquet"
    } else {
        "_liquidations.parquet"
    });
    Ok(s)
}

fn open_parquet(body: Vec<u8>) -> Result<SerializedFileReader<Bytes>> {
    let body = if body.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) {
        zstd::stream::decode_all(&body[..])?
    } else {
        body
    };
    Ok(SerializedFileReader::new(Bytes::from(body))?)
}

fn column(r: &SerializedFileReader<Bytes>, name: &str) -> Result<usize> {
    r.metadata()
        .file_metadata()
        .schema_descr()
        .columns()
        .iter()
        .position(|c| c.name() == name)
        .with_context(|| format!("no column {name}"))
}

pub fn trades_of(body: Vec<u8>) -> Result<Vec<Trade>> {
    let r = open_parquet(body)?;
    let (t, p, q, m) = (
        column(&r, "trade_time")?,
        column(&r, "price")?,
        column(&r, "quantity")?,
        column(&r, "is_buyer_maker")?,
    );
    let mut out = Vec::new();
    for row in r.get_row_iter(None)? {
        let row = row?;
        out.push(Trade {
            t: row.get_long(t)?,
            p: row.get_string(p)?.parse()?,
            q: row.get_string(q)?.parse()?,
            sell: row.get_bool(m)?,
        });
    }
    Ok(out)
}

pub fn liqs_of(body: Vec<u8>) -> Result<Vec<Liq>> {
    let r = open_parquet(body)?;
    let (t, recv, e, side, q, p, avg) = (
        column(&r, "trade_time")?,
        column(&r, "received_time")?,
        column(&r, "event_time")?,
        column(&r, "side")?,
        column(&r, "quantity")?,
        column(&r, "price")?,
        column(&r, "average_price")?,
    );
    let mut out = Vec::new();
    for row in r.get_row_iter(None)? {
        let row = row?;
        let price: f64 = row.get_string(avg)?.parse().unwrap_or(0.0);
        let price = if price > 0.0 {
            price
        } else {
            row.get_string(p)?.parse()?
        };
        out.push(Liq {
            t: row.get_long(t)?,
            recv: row.get_long(recv)? / 1_000_000,
            e: row.get_long(e)?,
            buy: row.get_string(side)?.eq_ignore_ascii_case("buy"),
            q: row.get_string(q)?.parse()?,
            p: price,
        });
    }
    Ok(out)
}

const REC: usize = 25;

pub fn pack(v: &[Trade]) -> Vec<u8> {
    let mut b = Vec::with_capacity(v.len() * REC);
    for x in v {
        b.extend_from_slice(&x.t.to_le_bytes());
        b.extend_from_slice(&x.p.to_le_bytes());
        b.extend_from_slice(&x.q.to_le_bytes());
        b.push(u8::from(x.sell));
    }
    b
}

pub fn unpack(b: &[u8]) -> Vec<Trade> {
    b.chunks_exact(REC)
        .map(|c| {
            let eight = |i: usize| {
                c.get(i..i + 8)
                    .and_then(|x| <[u8; 8]>::try_from(x).ok())
                    .unwrap_or_default()
            };
            Trade {
                t: i64::from_le_bytes(eight(0)),
                p: f64::from_le_bytes(eight(8)),
                q: f64::from_le_bytes(eight(16)),
                sell: c.get(24) == Some(&1),
            }
        })
        .collect()
}

struct Req {
    path: PathBuf,
    url: String,
    /// windows the trades are cut to
    keep: Vec<(i64, i64)>,
    trades: bool,
}

/// (venue, coin, hour, trades) -> the exchange's name of the coin and the windows
type Wanted = BTreeMap<(usize, String, i64, bool), (String, Vec<(i64, i64)>)>;

fn hours(b: &Blow) -> std::ops::RangeInclusive<i64> {
    let (a, z) = b.window();
    a.div_euclid(HOUR)..=z.div_euclid(HOUR)
}

pub fn run(a: &Args) -> Result<()> {
    let list = blows(&a.blows)?.list;
    let names = names(&a.out)?;
    for v in VENUES {
        std::fs::create_dir_all(a.raw.join(v))?;
    }
    let mut want: Wanted = BTreeMap::new();
    let mut used = std::collections::BTreeSet::new();
    for b in &list {
        for h in hours(b) {
            used.insert(h);
            want.entry((0, b.coin.clone(), h, false))
                .or_insert_with(|| (b.coin.clone(), Vec::new()));
            for v in OTHER {
                let n = names
                    .get(&(v, b.coin.clone()))
                    .context("a coin without a name")?;
                if !may_trade(n, (h * HOUR).div_euclid(DAY).max(b.day())) && !may_trade(n, b.day())
                {
                    continue;
                }
                want.entry((v, b.coin.clone(), h, false))
                    .or_insert_with(|| (n.inst.clone(), Vec::new()));
                if b.open {
                    want.entry((v, b.coin.clone(), h, true))
                        .or_insert_with(|| (n.inst.clone(), Vec::new()))
                        .1
                        .push(b.window());
                }
            }
        }
    }
    // the heartbeat of each exchange's stream: BTC and ETH in every hour used
    for &h in &used {
        for coin in ["BTCUSDT", "ETHUSDT"] {
            for v in 0..VENUES.len() {
                let inst = if v == 1 {
                    coin.replace("USDT", "-USDT-SWAP")
                } else {
                    coin.to_string()
                };
                want.entry((v, coin.to_string(), h, false))
                    .or_insert((inst, Vec::new()));
            }
        }
    }
    let mut reqs = Vec::new();
    for ((v, coin, h, trades), (inst, keep)) in want {
        let p = path(&a.raw, v, &coin, h, trades);
        if p.exists()
            || p.with_extension(if trades { "trno" } else { "liqno" })
                .exists()
        {
            continue;
        }
        reqs.push(Req {
            url: url(v, &inst, h, trades)?,
            path: p,
            keep,
            trades,
        });
    }
    println!("hours {}; files to ask {}", used.len(), reqs.len());
    let vendor = Vendor::from_env(None)?;
    for (n, chunk) in reqs.chunks(AT_ONCE).enumerate() {
        let asked: Vec<(i64, String)> = chunk
            .iter()
            .enumerate()
            .map(|(i, r)| (i as i64, r.url.clone()))
            .collect();
        let got = vendor.files_at(&asked)?;
        let done = crate::markwho::parallel(chunk.len(), a.threads, |i| -> Result<()> {
            let r = chunk.get(i).context("request")?;
            let Some(Some(body)) = got.get(&(i as i64)) else {
                std::fs::write(
                    r.path
                        .with_extension(if r.trades { "trno" } else { "liqno" }),
                    [],
                )?;
                return Ok(());
            };
            let bytes = if r.trades {
                let mut v = trades_of(body.clone())?;
                v.retain(|x| r.keep.iter().any(|&(a, z)| x.t >= a && x.t < z));
                v.sort_by_key(|x| x.t);
                pack(&v)
            } else {
                body.clone()
            };
            let part = r.path.with_extension("part");
            std::fs::write(&part, bytes)?;
            std::fs::rename(part, &r.path)?;
            Ok(())
        })?;
        done.into_iter().collect::<Result<Vec<_>>>()?;
        if n % 100 == 99 {
            let t = vendor.totals();
            println!(
                "asked {} missing {} MB {} retried {}",
                t.asked,
                t.missing,
                t.bytes >> 20,
                t.retried
            );
        }
    }
    let t = vendor.totals();
    println!(
        "done: asked {} missing {} MB {} retried {}",
        t.asked,
        t.missing,
        t.bytes >> 20,
        t.retried
    );
    Ok(())
}
