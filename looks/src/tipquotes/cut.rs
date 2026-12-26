//! Keep the quotes of the stick windows: from a Tardis `book_ticker` CSV on stdin, or from a day of our own recording (`book*.tsv.zst`, delta-coded).
//! Our rows: `b dns lag ET sym du bid bsz ask asz`; receive time = the running sum of `dns`, E = receive ms - lag, T (the matching engine's time) = E - ET.

use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::data::{self, Quote, Stick};

/// A silence of a shard longer than this is a hole, ms.
const HOLE_MS: i64 = 1_000;

pub fn csv(sticks: &[Stick], coin: &str, day: i64, out: &Path, input: impl BufRead) -> Result<()> {
    let mine: Vec<Stick> = sticks
        .iter()
        .filter(|s| s.coin == coin && data::day_of(s.t0) == day)
        .cloned()
        .collect();
    let windows = data::windows(&mine);
    let mut lines = input.lines();
    let head: Vec<String> = lines
        .next()
        .context("no header")??
        .split(',')
        .map(str::to_string)
        .collect();
    let at = |name: &str| -> Result<usize> {
        head.iter()
            .position(|h| h == name)
            .with_context(|| format!("no column {name}"))
    };
    let il = at("local_timestamp")?;
    let (it, ia, iap, ib, ibp) = (
        at("timestamp")?,
        at("ask_amount")?,
        at("ask_price")?,
        at("bid_amount")?,
        at("bid_price")?,
    );
    let mut kept = Vec::new();
    for line in lines {
        let line = line?;
        let f: Vec<&str> = line.split(',').collect();
        let get = |i: usize| f.get(i).copied().context("short row");
        let t: i64 = get(it)?.parse()?;
        if !data::inside(&windows, t / 1_000) {
            continue;
        }
        let (Some(bid), Some(ask)) = (data::e8(get(ibp)?), data::e8(get(iap)?)) else {
            continue;
        };
        kept.push(Quote {
            t,
            loc: get(il)?.parse()?,
            bid,
            ask,
            bsz: get(ib)?.parse()?,
            asz: get(ia)?.parse()?,
        });
    }
    data::write_quotes(
        &out.join(format!("{coin}-{}.q", data::date_of(day)?)),
        &kept,
    )
}

/// The arrival times of the window's prints (Tardis `trades`, columns `timestamp, local_timestamp, side, price`).
pub fn trades(
    sticks: &[Stick],
    coin: &str,
    day: i64,
    out: &Path,
    input: impl BufRead,
) -> Result<()> {
    let mine: Vec<Stick> = sticks
        .iter()
        .filter(|s| s.coin == coin && data::day_of(s.t0) == day)
        .cloned()
        .collect();
    let windows = data::windows(&mine);
    let mut lines = input.lines();
    let head: Vec<String> = lines
        .next()
        .context("no header")??
        .split(',')
        .map(str::to_string)
        .collect();
    let at = |name: &str| -> Result<usize> {
        head.iter()
            .position(|h| h == name)
            .with_context(|| format!("no column {name}"))
    };
    let (it, il, is, ip) = (
        at("timestamp")?,
        at("local_timestamp")?,
        at("side")?,
        at("price")?,
    );
    let mut w = File::create(out.join(format!("{coin}-{}.tr", data::date_of(day)?)))?;
    writeln!(w, "t_ms\tloc_us\tprice_e8\tsell")?;
    for line in lines {
        let line = line?;
        let f: Vec<&str> = line.split(',').collect();
        let get = |i: usize| f.get(i).copied().context("short row");
        let t = get(it)?.parse::<i64>()? / 1_000;
        if !data::inside(&windows, t) {
            continue;
        }
        let Some(p) = data::e8(get(ip)?) else {
            continue;
        };
        let sell = u8::from(get(is)? == "sell");
        writeln!(w, "{t}\t{}\t{p}\t{sell}", get(il)?)?;
    }
    Ok(())
}

/// What one shard gave.
#[derive(Default)]
struct Shard {
    name: String,
    quotes: HashMap<String, Vec<Quote>>,
    holes: Vec<(i64, i64)>,
    first: i64,
    last: i64,
    rows: u64,
}

fn shard(path: &Path, windows: &HashMap<String, Vec<(i64, i64)>>) -> Result<Shard> {
    let mut s = Shard {
        name: path
            .file_name()
            .context("no name")?
            .to_string_lossy()
            .split('-')
            .next()
            .unwrap_or_default()
            .to_string(),
        ..Shard::default()
    };
    let dec = zstd::stream::read::Decoder::new(File::open(path)?)?;
    let mut r = BufReader::with_capacity(1 << 20, dec);
    let (mut rx_ns, mut prev_rx, mut prev_e) = (0_i64, 0_i64, 0_i64);
    let mut line = String::new();
    loop {
        line.clear();
        if r.read_line(&mut line)? == 0 {
            break;
        }
        let mut f = line.trim_end_matches('\n').split('\t');
        let kind = f.next().unwrap_or_default();
        let Some(dns) = f.next().and_then(|x| x.parse::<i64>().ok()) else {
            continue;
        };
        rx_ns += dns;
        if kind != "b" {
            continue;
        }
        let (Some(lag), Some(et), Some(sym), Some(_du)) = (f.next(), f.next(), f.next(), f.next())
        else {
            continue;
        };
        let rx = rx_ns / 1_000_000;
        let e = rx - lag.parse::<i64>()?;
        if prev_rx == 0 {
            s.first = e;
        } else if rx - prev_rx > HOLE_MS {
            s.holes.push((prev_e, e));
        }
        (prev_rx, prev_e) = (rx, e);
        s.last = s.last.max(e);
        s.rows += 1;
        let Some(w) = windows.get(sym) else {
            continue;
        };
        let t = e - et.parse::<i64>()?;
        if !data::inside(w, t) {
            continue;
        }
        let (Some(bid), Some(bsz), Some(ask), Some(asz)) = (f.next(), f.next(), f.next(), f.next())
        else {
            continue;
        };
        let (Some(bid), Some(ask)) = (data::e8(bid), data::e8(ask)) else {
            continue;
        };
        s.quotes.entry(sym.to_string()).or_default().push(Quote {
            t: t * 1_000,
            loc: 0,
            bid,
            ask,
            bsz: bsz.parse()?,
            asz: asz.parse()?,
        });
    }
    Ok(s)
}

/// One pass over the day's book files, `threads` at once: the quote files, `holes-<date>.tsv` (a shard's silences and its span) and `coins-<date>.tsv` (which shard holds which coin).
pub fn rec(sticks: &[Stick], day: i64, dir: &Path, out: &Path, threads: usize) -> Result<()> {
    let date = data::date_of(day)?;
    let windows: HashMap<String, Vec<(i64, i64)>> = data::by_coin_day(sticks)
        .into_iter()
        .filter(|((d, _), _)| *d == day)
        .map(|((_, coin), s)| (coin, data::windows(&s)))
        .collect();
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name().is_some_and(|n| {
                let n = n.to_string_lossy();
                n.starts_with("book") && n.ends_with(".tsv.zst")
            })
        })
        .collect();
    files.sort();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(path) = files.get(i) else { break };
                let got = shard(path, &windows).with_context(|| path.display().to_string());
                if let Ok(mut done) = done.lock() {
                    done.push(got);
                }
            });
        }
    });
    let shards: Vec<Shard> = done
        .into_inner()
        .ok()
        .context("a shard thread died")?
        .into_iter()
        .collect::<Result<_>>()?;
    let mut all: BTreeMap<String, Vec<Quote>> = BTreeMap::new();
    let mut holes = File::create(out.join(format!("holes-{date}.tsv")))?;
    let mut coins = File::create(out.join(format!("coins-{date}.tsv")))?;
    writeln!(holes, "shard\tfrom_ms\tto_ms")?;
    writeln!(coins, "coin\tshard")?;
    for s in &shards {
        eprintln!(
            "{date} {}: {} quotes read, {} silences, span {} .. {}",
            s.name,
            s.rows,
            s.holes.len(),
            s.first,
            s.last
        );
        writeln!(holes, "{}\t0\t{}", s.name, s.first)?;
        for (a, b) in &s.holes {
            writeln!(holes, "{}\t{a}\t{b}", s.name)?;
        }
        writeln!(holes, "{}\t{}\t{}", s.name, s.last, i64::MAX)?;
        for (coin, q) in &s.quotes {
            writeln!(coins, "{coin}\t{}", s.name)?;
            all.entry(coin.clone()).or_default().extend_from_slice(q);
        }
    }
    for (coin, mut q) in all {
        q.sort_by_key(|x| x.t);
        data::write_quotes(&out.join(format!("{coin}-{date}.q")), &q)?;
    }
    Ok(())
}
