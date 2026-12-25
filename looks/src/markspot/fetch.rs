//! The trade files into compact tapes: `<tape>/<venue>/<vsym>.bin` = (i64 ms of the venue's trade, f64 price) at every change of the price and at least
//! every 100 ms of trading, `.hours` = the hours whose file was had. Vendor files are asked over the network; Gate's monthly and KuCoin's daily
//! public archive files lie in `<tape>/raw/` (put there by the glue script).

use super::{Args, GATE, HOUR_MS, KUCOIN, VENDOR};
use alpha::wickentry::lagtake::data::Vendor;
use anyhow::{bail, ensure, Context, Result};
use parquet::column::reader::ColumnReader;
use parquet::data_type::ByteArray;
use parquet::file::reader::{FileReader, SerializedFileReader};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Every this many rows of a vendor file gives one sample of receive time less trade time.
const LAG_EVERY: usize = 97;

/// (trade ms, price) of one vendor hour file, in file order, and some (received - trade) ms.
fn vendor_rows(raw: &[u8], lags: &mut Vec<f32>) -> Result<Vec<(i64, f64)>> {
    let plain = if raw.starts_with(b"PAR1") {
        bytes::Bytes::copy_from_slice(raw)
    } else {
        bytes::Bytes::from(zstd::stream::decode_all(raw).context("zstd")?)
    };
    let file = SerializedFileReader::new(plain).context("parquet")?;
    let schema = file.metadata().file_metadata().schema_descr();
    let col = |name: &str| {
        schema
            .columns()
            .iter()
            .position(|c| c.name() == name)
            .with_context(|| format!("no column {name}"))
    };
    let (ct, cp, cr) = (col("trade_time")?, col("price")?, col("received_time")?);
    let mut out = Vec::new();
    for g in 0..file.num_row_groups() {
        let rg = file.get_row_group(g)?;
        let n = usize::try_from(rg.metadata().num_rows())?;
        let int = |c: usize| -> Result<Vec<i64>> {
            let ColumnReader::Int64ColumnReader(mut r) = rg.get_column_reader(c)? else {
                bail!("not an int64 column");
            };
            let mut v = Vec::with_capacity(n);
            while v.len() < n {
                let (rows, _, _) = r.read_records(n - v.len(), None, None, &mut v)?;
                ensure!(rows > 0, "column ends early");
            }
            Ok(v)
        };
        let (t, recv) = (int(ct)?, int(cr)?);
        let ColumnReader::ByteArrayColumnReader(mut r) = rg.get_column_reader(cp)? else {
            bail!("price is not text");
        };
        let mut px: Vec<ByteArray> = Vec::with_capacity(n);
        let mut def = Vec::with_capacity(n);
        while px.len() < n {
            let (rows, _, _) = r.read_records(n - px.len(), Some(&mut def), None, &mut px)?;
            ensure!(rows > 0, "price ends early");
        }
        for k in 0..n {
            let p: f64 = std::str::from_utf8(px[k].data())?.parse()?;
            out.push((t[k], p));
            if k % LAG_EVERY == 0 {
                lags.push((recv[k] as f64 / 1e6 - t[k] as f64) as f32);
            }
        }
    }
    Ok(out)
}

/// The price at every change, and at least every 100 ms of trading; rows sorted by ms (the file's order inside one ms).
pub(crate) fn compact(mut rows: Vec<(i64, f64)>, out: &mut Vec<u8>) {
    rows.sort_by_key(|r| r.0);
    let mut last: Option<(i64, f64)> = None;
    let mut k = 0;
    while k < rows.len() {
        let mut z = k;
        while z + 1 < rows.len() && rows[z + 1].0 == rows[k].0 {
            z += 1;
        }
        let (t, p) = rows[z];
        if last.is_none_or(|(lt, lp)| lp.to_bits() != p.to_bits() || t - lt >= 100) {
            out.extend_from_slice(&t.to_le_bytes());
            out.extend_from_slice(&p.to_le_bytes());
            last = Some((t, p));
        }
        k = z + 1;
    }
}

fn keep(a: &Args, venue: &str, vsym: &str, bin: &[u8], hours: &[i64]) -> Result<()> {
    let dir = a.tape.join(venue);
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join(format!("{vsym}.bin")), bin)?;
    let text: String = hours.iter().map(|h| format!("{h}\n")).collect();
    std::fs::write(dir.join(format!("{vsym}.hours")), text)?;
    Ok(())
}

/// Gate's monthly `spot/deals` file: `seconds.micro,id,price,amount,side`.
fn gate_month(
    path: &std::path::Path,
    want: &BTreeSet<i64>,
    rows: &mut BTreeMap<i64, Vec<(i64, f64)>>,
) -> Result<bool> {
    let Ok(f) = std::fs::File::open(path) else {
        return Ok(false);
    };
    let mut text = String::new();
    flate2::read::MultiGzDecoder::new(f)
        .read_to_string(&mut text)
        .with_context(|| path.display().to_string())?;
    for line in text.lines() {
        let mut f = line.split(',');
        let (Some(t), Some(_), Some(p)) = (f.next(), f.next(), f.next()) else {
            bail!("gate row {line}")
        };
        let t = (t.parse::<f64>()? * 1000.0).floor() as i64;
        let h = t.div_euclid(HOUR_MS);
        if want.contains(&h) {
            rows.entry(h).or_default().push((t, p.parse()?));
        }
    }
    Ok(true)
}

/// KuCoin's daily zip of one csv: `trade_id,trade_time,price,size,side`.
fn kucoin_day(
    path: &std::path::Path,
    want: &BTreeSet<i64>,
    rows: &mut BTreeMap<i64, Vec<(i64, f64)>>,
) -> Result<bool> {
    let Ok(raw) = std::fs::read(path) else {
        return Ok(false);
    };
    ensure!(
        raw.len() > 30 && raw.starts_with(b"PK\x03\x04"),
        "{}: not a zip",
        path.display()
    );
    let u = |o: usize| usize::from(u16::from_le_bytes([raw[o], raw[o + 1]]));
    ensure!(u(8) == 8, "{}: not deflated", path.display());
    let from = 30 + u(26) + u(28);
    let mut text = String::new();
    flate2::read::DeflateDecoder::new(&raw[from..]).read_to_string(&mut text)?;
    let mut lines = text.lines();
    ensure!(
        lines
            .next()
            .is_some_and(|h| h.starts_with("trade_id,trade_time,price")),
        "{}: other columns",
        path.display()
    );
    for line in lines {
        let mut f = line.split(',');
        let (Some(_), Some(t), Some(p)) = (f.next(), f.next(), f.next()) else {
            bail!("kucoin row {line}")
        };
        let t: i64 = t.parse()?;
        let h = t.div_euclid(HOUR_MS);
        if want.contains(&h) {
            rows.entry(h).or_default().push((t, p.parse()?));
        }
    }
    Ok(true)
}

pub fn run(a: &Args) -> Result<()> {
    let sources = super::sources(a)?;
    let hours = super::hours(a)?;
    let mut want: BTreeMap<(String, String), BTreeSet<i64>> = Default::default();
    for (coin, list) in &sources {
        let Some(h) = hours.get(coin) else { continue };
        for s in list {
            if s.venue == "-" || s.venue == super::FUT {
                continue;
            }
            want.entry((s.venue.clone(), s.vsym.clone()))
                .or_default()
                .extend(h.iter().copied());
            if let Some((_, leg)) = &s.leg {
                want.entry((s.venue.clone(), leg.clone()))
                    .or_default()
                    .extend(h.iter().copied());
            }
        }
    }
    let jobs: Vec<_> = want.into_iter().collect();
    let next = AtomicUsize::new(0);
    let lags: Mutex<BTreeMap<String, Vec<f32>>> = Default::default();
    let tally: Mutex<BTreeMap<String, (usize, usize, u64, u64)>> = Default::default();
    let start = std::time::Instant::now();
    let failed: Mutex<Vec<String>> = Default::default();
    std::thread::scope(|sc| -> Result<()> {
        let mut handles = Vec::new();
        for _ in 0..a.threads {
            handles.push(sc.spawn(|| -> Result<()> {
                let vendor = Vendor::from_env()?;
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some(((venue, vsym), want)) = jobs.get(k) else {
                        return Ok(());
                    };
                    let mut bin = Vec::new();
                    let mut had = Vec::new();
                    let mut mine = Vec::new();
                    let mut read = 0u64;
                    if VENDOR.contains(&venue.as_str()) {
                        let asked: Vec<i64> = want.iter().copied().collect();
                        let files = match vendor.files(venue, vsym, &asked) {
                            Ok(f) => f,
                            Err(e) => {
                                let why = format!("{e:#}");
                                ensure!(!why.contains("refused"), "{why}");
                                failed
                                    .lock()
                                    .map_err(|_| anyhow::anyhow!("lock"))?
                                    .push(format!("{venue} {vsym}: {why}"));
                                continue;
                            }
                        };
                        for (h, raw) in asked.iter().zip(files) {
                            let Some(raw) = raw else { continue };
                            read += raw.len() as u64;
                            compact(
                                vendor_rows(&raw, &mut mine)
                                    .with_context(|| format!("{venue} {vsym} {h}"))?,
                                &mut bin,
                            );
                            had.push(*h);
                        }
                    } else {
                        let mut rows: BTreeMap<i64, Vec<(i64, f64)>> = Default::default();
                        let mut periods: BTreeMap<String, Vec<i64>> = Default::default();
                        let fmt = if venue == GATE { "%Y%m" } else { "%Y-%m-%d" };
                        for &h in want {
                            let d = chrono::DateTime::from_timestamp_millis(h * HOUR_MS)
                                .context("hour")?;
                            periods
                                .entry(d.format(fmt).to_string())
                                .or_default()
                                .push(h);
                        }
                        for (p, hs) in periods {
                            let ok = if venue == GATE {
                                gate_month(
                                    &a.tape.join(format!("raw/gate/{vsym}-{p}.csv.gz")),
                                    want,
                                    &mut rows,
                                )?
                            } else if venue == KUCOIN {
                                kucoin_day(
                                    &a.tape.join(format!("raw/kucoin/{vsym}-{p}.zip")),
                                    want,
                                    &mut rows,
                                )?
                            } else {
                                bail!("unknown venue {venue}")
                            };
                            if ok {
                                had.extend(hs);
                            }
                        }
                        for (_, r) in rows {
                            compact(r, &mut bin);
                        }
                    }
                    keep(a, venue, vsym, &bin, &had)?;
                    let mut t = tally.lock().map_err(|_| anyhow::anyhow!("lock"))?;
                    let e = t.entry(venue.clone()).or_default();
                    e.0 += want.len();
                    e.1 += had.len();
                    e.2 += read;
                    e.3 += bin.len() as u64;
                    drop(t);
                    lags.lock()
                        .map_err(|_| anyhow::anyhow!("lock"))?
                        .entry(venue.clone())
                        .or_default()
                        .append(&mut mine);
                }
            }));
        }
        for h in handles {
            h.join().map_err(|_| anyhow::anyhow!("a thread died"))??;
        }
        Ok(())
    })?;
    let mut s = format!("fetch: {} s\nvenue\thours asked\thours had\tMB downloaded (vendor)\tMB kept\treceived - trade ms p10 / p50 / p90 (the vendor's recorder, not our server)\n", start.elapsed().as_secs());
    let tally = tally.into_inner().map_err(|_| anyhow::anyhow!("lock"))?;
    let mut lags = lags.into_inner().map_err(|_| anyhow::anyhow!("lock"))?;
    for (v, (asked, had, read, kept)) in tally {
        let l = lags.entry(v.clone()).or_default();
        l.sort_by(f32::total_cmp);
        let q = |p: f64| {
            l.get(((l.len().max(1) - 1) as f64 * p) as usize)
                .copied()
                .unwrap_or(f32::NAN)
        };
        s.push_str(&format!(
            "{v}\t{asked}\t{had}\t{:.0}\t{:.0}\t{:.0} / {:.0} / {:.0}\n",
            read as f64 / 1e6,
            kept as f64 / 1e6,
            q(0.1),
            q(0.5),
            q(0.9)
        ));
    }
    s.push_str(&format!(
        "failed: {:?}\n",
        failed.into_inner().map_err(|_| anyhow::anyhow!("lock"))?
    ));
    std::fs::write(a.work.join("fetch.tsv"), &s)?;
    print!("{s}");
    Ok(())
}
