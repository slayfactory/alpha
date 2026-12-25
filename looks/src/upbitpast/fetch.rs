//! Binance's public daily futures aggTrades: one zip at a time into `dir`, checked against its `.CHECKSUM`, cut to the window a pair
//! needs and removed. A day without a public file is named, not guessed.

use super::trade::Tape;
use alpha::wickentry::tape::tick_of;
use anyhow::{bail, Context, Result};
use chrono::DateTime;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

const URL: &str = "https://data.binance.vision/data/futures/um/daily/aggTrades";
pub const DAY_MS: i64 = 86_400_000;

pub(crate) fn date(day: i64) -> Result<String> {
    Ok(DateTime::from_timestamp_millis(day.saturating_mul(DAY_MS))
        .context("day")?
        .format("%Y-%m-%d")
        .to_string())
}

/// A decimal of the archive as an integer of 1e-8; small prices are written with an exponent (`2.878E-4`).
pub fn e8(s: &str) -> Result<i64> {
    let (num, exp) = s.split_once(['E', 'e']).unwrap_or((s, "0"));
    let (whole, frac) = num.split_once('.').unwrap_or((num, ""));
    // the power of ten left to apply to the digits read as one integer
    let mut shift = 8 + exp.parse::<i64>().context("exponent")? - i64::try_from(frac.len())?;
    let mut v = 0_i64;
    for d in whole.bytes().chain(frac.bytes()) {
        if !d.is_ascii_digit() {
            bail!("price {s}");
        }
        v = v.saturating_mul(10).saturating_add(i64::from(d - b'0'));
    }
    while shift > 0 {
        v = v.saturating_mul(10);
        shift -= 1;
    }
    while shift < 0 {
        v /= 10;
        shift += 1;
    }
    Ok(v)
}

/// Bytes outside ASCII as `%XX`: some contracts are named in Chinese.
pub(crate) fn encoded(url: &str) -> String {
    let mut out = String::with_capacity(url.len());
    for b in url.bytes() {
        if b.is_ascii() {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn curl(url: &str, to: &Path) -> Result<bool> {
    let url = &encoded(url);
    let st = Command::new("curl")
        .args([
            "-sf",
            "--retry",
            "4",
            "--retry-all-errors",
            "-m",
            "300",
            "-o",
        ])
        .arg(to)
        .arg(url)
        .status()
        .context("curl")?;
    if st.success() {
        return Ok(true);
    }
    // 22 = an http error: ask once for the code, a 404 is a day without a file
    let out = Command::new("curl")
        .args(["-s", "-o", "/dev/null", "-w", "%{http_code}", "-I", url])
        .output()
        .context("curl -I")?;
    if out.stdout.as_slice() == b"404" {
        return Ok(false);
    }
    bail!("{url}: curl {st}")
}

fn sha256(path: &Path) -> Result<String> {
    let out = Command::new("sha256sum")
        .arg(path)
        .output()
        .context("sha256sum")?;
    Ok(String::from_utf8(out.stdout)?
        .split_whitespace()
        .next()
        .context("sha256")?
        .to_string())
}

/// One zip of the public archive as text, checked against its `.CHECKSUM` and removed; `None`: no such file.
pub(crate) fn archive(dir: &Path, url: &str, name: &str) -> Result<Option<String>> {
    let zip = dir.join(name);
    let sum = dir.join(format!("{name}.CHECKSUM"));
    std::fs::create_dir_all(dir)?;
    if !curl(&format!("{url}/{name}"), &zip)? {
        return Ok(None);
    }
    if !curl(&format!("{url}/{name}.CHECKSUM"), &sum)? {
        bail!("{name}: no checksum file");
    }
    let want = std::fs::read_to_string(&sum)?;
    if want.split_whitespace().next() != Some(sha256(&zip)?.as_str()) {
        bail!("{name}: checksum differs");
    }
    let out = Command::new("unzip")
        .arg("-p")
        .arg(&zip)
        .output()
        .context("unzip")?;
    if !out.status.success() {
        bail!("{name}: unzip failed");
    }
    std::fs::remove_file(&zip)?;
    std::fs::remove_file(&sum)?;
    Ok(Some(String::from_utf8(out.stdout)?))
}

/// Every print of one day's zip: (time ms, price 1e-8, price x quantity in dollars, the buyer was the maker).
fn prints(zip: &Path, mut f: impl FnMut(i64, i64, f64, bool)) -> Result<()> {
    let mut child = Command::new("unzip")
        .arg("-p")
        .arg(zip)
        .stdout(Stdio::piped())
        .spawn()
        .context("unzip")?;
    let mut r = BufReader::with_capacity(1 << 16, child.stdout.take().context("stdout")?);
    let mut line = String::new();
    loop {
        line.clear();
        if r.read_line(&mut line)? == 0 {
            break;
        }
        if !line.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let mut col = line.trim_end().split(',').skip(1);
        let mut next = || col.next().context("short aggTrades line");
        let price = next()?;
        let qty: f64 = next()?.parse()?;
        let value: f64 = price.parse::<f64>()? * qty;
        next()?;
        next()?;
        let t: i64 = next()?.parse()?;
        let maker_buy = next()?.eq_ignore_ascii_case("true");
        f(t, e8(price)?, value, maker_buy);
    }
    if !child.wait()?.success() {
        bail!("{}: unzip failed", zip.display());
    }
    Ok(())
}

/// The prints of `[from, to)` of `sym`, and — when `before` is set — dollars and the price step of the 24 h before it.
/// `missing` gets every day of the range without a public file.
pub fn cut(
    dir: &Path,
    sym: &str,
    from: i64,
    to: i64,
    before: Option<i64>,
    missing: &mut Vec<String>,
) -> Result<Tape> {
    let mut tape = Tape::default();
    let mut day_prices = Vec::new();
    let low = before.map_or(from, |b| from.min(b - DAY_MS));
    std::fs::create_dir_all(dir)?;
    for day in low.div_euclid(DAY_MS)..=(to - 1).div_euclid(DAY_MS) {
        let name = format!("{sym}-aggTrades-{}.zip", date(day)?);
        let zip = dir.join(&name);
        let sum = dir.join(format!("{name}.CHECKSUM"));
        if !curl(&format!("{URL}/{sym}/{name}"), &zip)? {
            missing.push(format!("{sym} {}", date(day)?));
            continue;
        }
        if !curl(&format!("{URL}/{sym}/{name}.CHECKSUM"), &sum)? {
            bail!("{name}: no checksum file");
        }
        let want = std::fs::read_to_string(&sum)?;
        if want.split_whitespace().next() != Some(sha256(&zip)?.as_str()) {
            bail!("{name}: checksum differs");
        }
        prints(&zip, |t, p, usd, bm| {
            if let Some(b) = before {
                if t >= b - DAY_MS && t < b {
                    tape.usd24 += usd;
                    day_prices.push(p);
                }
            }
            if t >= from && t < to {
                tape.push(t, p, usd, bm);
            }
        })?;
        std::fs::remove_file(&zip)?;
        std::fs::remove_file(&sum)?;
    }
    if tape.t.windows(2).any(|w| w.first() > w.get(1)) {
        bail!("{sym}: prints out of time order");
    }
    tape.step = tick_of(&day_prices);
    Ok(tape)
}
