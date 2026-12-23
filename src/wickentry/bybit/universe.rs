//! Which contracts (PS-1513): the Bybit USDT perpetuals Binance lists too, by the same name or by the critic's table of names (`bybit-map.json`: `same`, `odd`), crypto only (В-175), LYNUSDT out (В-356), and the
//! vendor holds (its own list of names; those it does not are printed). The venue's own
//! `symbolType` (`instruments-info`, listed and closed) and the `tradfi` column of the Binance contracts table say what is not crypto; every dropped name is printed. Contracts only Bybit has are counted, not fetched.

use super::http;
use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const INFO: &str = "https://api.bybit.com/v5/market/instruments-info?category=linear&limit=1000";
const NOT_CRYPTO: [&str; 4] = ["stock", "ETF", "commodity", "forex"];
const OUT_BY_NAME: [&str; 1] = ["LYNUSDT"];

#[derive(clap::Args, Debug)]
pub struct UniverseArgs {
    /// `contracts.csv` of the Binance universe (`symbol`, `tradfi`)
    #[arg(long)]
    pub contracts: PathBuf,
    /// `bybit-map.json`: `same` = names both list, `odd` = `[bybit, [binance]]`
    #[arg(long)]
    pub map: PathBuf,
    /// the vendor's list: the answer of `/v1/symbols?exchange=bybit&data_type=trades`
    #[arg(long)]
    pub names: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
}

/// The base coin of a USDT contract's name, without the multiplier either exchange writes (`1000PEPE`, `SHIB1000`, `1MBABYDOGE`).
#[must_use]
pub fn base(sym: &str) -> &str {
    let mut s = sym.strip_suffix("USDT").unwrap_or(sym);
    for p in ["1000000", "100000", "10000", "1000", "1M"] {
        if let Some(rest) = s
            .strip_prefix(p)
            .filter(|r| r.starts_with(|c: char| c.is_ascii_alphabetic()) && r.len() > 1)
        {
            s = rest;
            break;
        }
    }
    s.strip_suffix("1000")
        .filter(|r| !r.is_empty())
        .unwrap_or(s)
}

/// The names of the vendor's list.
fn vendor_names(path: &Path) -> Result<BTreeSet<String>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let v: serde_json::Value = serde_json::from_str(&text)?;
    v.get("symbols")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| anyhow!("{}: no `symbols`", path.display()))?
        .iter()
        .map(|x| {
            x.as_str()
                .map(str::to_string)
                .ok_or_else(|| anyhow!("`symbols`: not a name"))
        })
        .collect()
}

/// `symbol -> symbolType` of the venue's perpetuals, listed and closed.
fn venue_types(tmp: &Path) -> Result<BTreeMap<String, String>> {
    let mut m = BTreeMap::new();
    for status in ["", "&status=Closed"] {
        let mut cursor = String::new();
        loop {
            let url = format!("{INFO}{status}&cursor={cursor}");
            let body = http::get(&url, tmp)?.ok_or_else(|| anyhow!("{url}: 404"))?;
            let v: serde_json::Value = serde_json::from_slice(&body)?;
            let list = v
                .pointer("/result/list")
                .and_then(serde_json::Value::as_array)
                .ok_or_else(|| anyhow!("{url}: no list"))?;
            for x in list {
                let text = |k: &str| x.get(k).and_then(serde_json::Value::as_str);
                if let Some(s) = text("symbol") {
                    let kind = text("symbolType").unwrap_or("").to_string();
                    m.entry(s.to_string()).or_insert(kind);
                }
            }
            cursor = v
                .pointer("/result/nextPageCursor")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .to_string();
            if cursor.is_empty() || list.is_empty() {
                break;
            }
        }
    }
    Ok(m)
}

/// The contracts the Binance table marks as not crypto.
fn tradfi_names(path: &Path) -> Result<BTreeSet<String>> {
    let mut rd =
        csv::Reader::from_path(path).with_context(|| format!("read {}", path.display()))?;
    let h = rd.headers()?.clone();
    let col = |name: &str| {
        h.iter()
            .position(|x| x == name)
            .ok_or_else(|| anyhow!("{}: no column {name}", path.display()))
    };
    let (is, it) = (col("symbol")?, col("tradfi")?);
    let mut out = BTreeSet::new();
    for r in rd.records() {
        let r = r?;
        if let (Some(sym), Some("1")) = (r.get(is), r.get(it)) {
            out.insert(sym.to_string());
        }
    }
    Ok(out)
}

/// `bybit name -> Binance name` of the critic's table.
fn name_map(path: &Path) -> Result<BTreeMap<String, String>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let v: serde_json::Value = serde_json::from_str(&text)?;
    let mut m = BTreeMap::new();
    let list = |k: &str| {
        v.get(k)
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| anyhow!("no `{k}`"))
    };
    for s in list("same")? {
        let s = s.as_str().ok_or_else(|| anyhow!("`same`: not a name"))?;
        m.insert(s.to_string(), s.to_string());
    }
    for pair in list("odd")? {
        let text = |p: &str| pair.pointer(p).and_then(serde_json::Value::as_str);
        let (Some(a), Some(b)) = (text("/0"), text("/1/0")) else {
            return Err(anyhow!("`odd`: not a pair: {pair}"));
        };
        m.insert(a.to_string(), b.to_string());
        println!("by the table: Bybit {a} = Binance {b}");
    }
    Ok(m)
}

/// `alpha-wickentry bybit universe`.
pub fn run(a: &UniverseArgs) -> Result<()> {
    fs::create_dir_all(&a.out)?;
    let tmp = a.out.join(".universe.tmp");
    let held = vendor_names(&a.names)?;
    let types = venue_types(&tmp)?;
    let tradfi = tradfi_names(&a.contracts)?;
    let map = name_map(&a.map)?;
    // the candidates: what the vendor holds and what the table pairs
    let all: BTreeSet<String> = held.iter().chain(map.keys()).cloned().collect();
    let (mut kept, mut dropped, mut only) = (String::new(), String::new(), String::new());
    let (mut other, mut n_kept, mut n_drop, mut n_only) = (0usize, 0usize, 0usize, 0usize);
    for s in &all {
        if !s.ends_with("USDT") {
            other += 1;
            continue;
        }
        let kind = types.get(s).map(String::as_str);
        let why = if OUT_BY_NAME.contains(&s.as_str()) {
            Some("by name (В-356)".to_string())
        } else if let Some(k) = kind.filter(|k| NOT_CRYPTO.contains(k)) {
            Some(format!("symbolType {k}"))
        } else if map.get(s).is_some_and(|b| tradfi.contains(b)) {
            Some("tradfi in the Binance table".to_string())
        } else {
            None
        };
        if let Some(why) = why {
            dropped.push_str(&format!("{s}\t{why}\n"));
            n_drop += 1;
        } else if let Some(b) = map.get(s).filter(|_| !held.contains(s)) {
            println!("missing at the vendor: {s} (Binance {b})");
            continue;
        } else if let Some(b) = map.get(s) {
            kept.push_str(&format!("{s}\t{b}\n"));
            n_kept += 1;
        } else {
            only.push_str(&format!("{s}\n"));
            n_only += 1;
        }
    }
    let absent = map.keys().filter(|s| !held.contains(*s)).count();
    fs::write(a.out.join("symbols.tsv"), kept)?;
    fs::write(a.out.join("dropped.tsv"), dropped)?;
    fs::write(a.out.join("bybit-only.txt"), only)?;
    println!(
        "names {}, not USDT {other}, dropped {n_drop}, kept {n_kept}, only Bybit has (not fetched) {n_only}, names of the table the vendor does not hold {absent}",
        all.len()
    );
    Ok(())
}
