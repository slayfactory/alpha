//! Binance's public files as streams: the folder listing (names and sizes), one zip decoded line by line while it downloads and
//! checked against its `.CHECKSUM`. Nothing of a zip is written to disk. A refusal of the server stops every thread.

use anyhow::{bail, Context, Result};
use flate2::read::DeflateDecoder;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

const BUCKET: &str = "https://s3-ap-northeast-1.amazonaws.com/data.binance.vision";
pub const UM: &str = "data/futures/um";
const HOST: &str = "https://data.binance.vision";

/// set by the first answer that refuses us; no request is sent after it
static REFUSED: AtomicBool = AtomicBool::new(false);

fn open_gate() -> Result<()> {
    if REFUSED.load(Ordering::Relaxed) {
        bail!("stopped: the server refused a request");
    }
    Ok(())
}

/// the url with everything outside the plain characters percent-encoded (some coins are named in Chinese)
fn encode(url: &str) -> String {
    let mut out = String::with_capacity(url.len());
    for b in url.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~:/?=&".contains(&b) {
            out.push(char::from(b));
        } else {
            out += &format!("%{b:02X}");
        }
    }
    out
}

/// The body of a small file, `None` when there is no such file.
pub fn get(url: &str) -> Result<Option<String>> {
    let url = encode(url);
    for attempt in 0..5 {
        open_gate()?;
        let out = Command::new("curl")
            .args(["-s", "-m", "120", "-w", "\n%{http_code}"])
            .arg(&url)
            .output()
            .context("curl")?;
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let (body, code) = text.rsplit_once('\n').unwrap_or(("", ""));
        match code {
            "200" => return Ok(Some(body.to_string())),
            "404" => return Ok(None),
            "403" | "418" | "429" | "451" => {
                REFUSED.store(true, Ordering::Relaxed);
                bail!("{url}: the server answered {code}");
            }
            _ => std::thread::sleep(std::time::Duration::from_secs(1 << attempt)),
        }
    }
    bail!("{url}: no answer in five tries")
}

/// Everything between `<tag>` and `</tag>`.
fn tags<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    xml.split(open.as_str())
        .skip(1)
        .filter_map(|p| p.split(close.as_str()).next())
        .collect()
}

/// The folder `prefix`: its sub-folders (`folders`) or its files with their sizes.
fn pages(prefix: &str, folders: bool) -> Result<Vec<(String, u64)>> {
    let mut out = Vec::new();
    let mut marker = String::new();
    loop {
        let url = format!("{BUCKET}?delimiter=/&prefix={prefix}&marker={marker}");
        let xml = get(&url)?.context("the listing is gone")?;
        let found: Vec<(String, u64)> = if folders {
            tags(&xml, "CommonPrefixes")
                .iter()
                .filter_map(|c| tags(c, "Prefix").first().map(|p| ((*p).to_string(), 0)))
                .collect()
        } else {
            tags(&xml, "Contents")
                .iter()
                .filter_map(|c| {
                    let key = tags(c, "Key").first().copied()?;
                    let size = tags(c, "Size").first()?.parse().ok()?;
                    Some((key.to_string(), size))
                })
                .collect()
        };
        let last = found.last().map(|f| f.0.clone());
        out.extend(found);
        if !xml.contains("<IsTruncated>true</IsTruncated>") {
            return Ok(out);
        }
        marker = tags(&xml, "NextMarker")
            .first()
            .map(|m| (*m).to_string())
            .or(last)
            .context("a truncated listing without a marker")?;
    }
}

/// The coins that have a folder under `kind` (`daily/aggTrades`), the dollar-settled perpetuals only.
pub fn coins(kind: &str) -> Result<Vec<String>> {
    let prefix = format!("{UM}/{kind}/");
    Ok(pages(&prefix, true)?
        .iter()
        .filter_map(|(p, _)| p.strip_prefix(prefix.as_str())?.strip_suffix('/'))
        .filter(|c| c.ends_with("USDT") && !c.contains('_'))
        .map(str::to_string)
        .collect())
}

/// The sizes of the zips of one folder, by their file name.
pub fn sizes(kind: &str, coin: &str) -> Result<std::collections::BTreeMap<String, u64>> {
    let prefix = format!("{UM}/{kind}/{coin}/");
    let encoded = encode(&prefix);
    Ok(pages(&encoded, false)?
        .into_iter()
        .filter(|(k, _)| k.ends_with(".zip"))
        .filter_map(|(k, s)| Some((k.rsplit('/').next()?.to_string(), s)))
        .collect())
}

/// Everything read is also written to the sum's own process.
struct Tee<R: Read, W: Write> {
    from: R,
    to: W,
}

impl<R: Read, W: Write> Read for Tee<R, W> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.from.read(buf)?;
        self.to.write_all(buf.get(..n).unwrap_or(&[]))?;
        Ok(n)
    }
}

/// The header of a zip's first entry, read past; only deflate is met in these files.
fn entry(r: &mut impl Read) -> Result<()> {
    let mut head = [0_u8; 30];
    r.read_exact(&mut head).context("zip header")?;
    let two = |at: usize| {
        u16::from_le_bytes([
            head.get(at).copied().unwrap_or(0),
            head.get(at + 1).copied().unwrap_or(0),
        ])
    };
    if !head.starts_with(b"PK\x03\x04") || two(8) != 8 {
        bail!("not a deflated zip");
    }
    let mut skip = vec![0; usize::from(two(26)) + usize::from(two(28))];
    r.read_exact(&mut skip).context("zip names")?;
    Ok(())
}

/// Every line of the one file inside the zip at `path` (under `data.binance.vision`), as it downloads; `false` when there is no
/// such file. The whole zip is held against its `.CHECKSUM` at the end.
pub fn lines(path: &str, mut f: impl FnMut(&str) -> Result<()>) -> Result<bool> {
    let url = format!("{HOST}/{path}");
    let Some(sum) = get(&format!("{url}.CHECKSUM"))? else {
        return Ok(false);
    };
    let want = sum.split_whitespace().next().context("an empty checksum")?;
    open_gate()?;
    let mut curl = Command::new("curl")
        .args(["-sf", "-m", "1800"])
        .arg(encode(&url))
        .stdout(Stdio::piped())
        .spawn()
        .context("curl")?;
    let mut sha = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("sha256sum")?;
    {
        let tee = Tee {
            from: curl.stdout.take().context("curl stdout")?,
            to: sha.stdin.take().context("sha stdin")?,
        };
        let mut raw = BufReader::with_capacity(1 << 16, tee);
        entry(&mut raw)?;
        let mut text = BufReader::with_capacity(1 << 16, DeflateDecoder::new(&mut raw));
        let mut line = String::new();
        loop {
            line.clear();
            if text.read_line(&mut line)? == 0 {
                break;
            }
            f(line.trim_end())?;
        }
        drop(text);
        std::io::copy(&mut raw, &mut std::io::sink())?;
    }
    if !curl.wait()?.success() {
        bail!("{url}: the download broke");
    }
    let got = sha.wait_with_output()?;
    let got = String::from_utf8_lossy(&got.stdout);
    if got.split_whitespace().next() != Some(want) {
        bail!("{url}: checksum differs");
    }
    Ok(true)
}

/// `lines`, tried again when a download breaks (never after a refusal). `reset` empties what a broken try has gathered.
pub fn lines_retried<S>(
    path: &str,
    state: &mut S,
    reset: impl Fn(&mut S),
    f: impl Fn(&mut S, &str) -> Result<()>,
) -> Result<bool> {
    let mut last = None;
    for attempt in 0..4 {
        reset(state);
        match lines(path, |l| f(state, l)) {
            Ok(found) => return Ok(found),
            Err(e) => {
                open_gate().with_context(|| format!("{e:#}"))?;
                last = Some(e);
                std::thread::sleep(std::time::Duration::from_secs(2 << attempt));
            }
        }
    }
    Err(last.context("no try was made")?)
}
