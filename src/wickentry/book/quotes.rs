//! `book quotes`: the listed (coin, moment) pairs answered from the vendor's hour files, which are held in memory only.

use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::fetch::{Client, Fetched};
use super::replay::Replay;
use super::{hour, tsv, Answer, BANDS_PCT, HOUR_MS};

pub const TRIES: u32 = 3;

/// What one (coin, hour) gave.
pub struct HourResult {
    /// `ok` | `no snapshot` | `missing` | `error: ...`
    pub status: String,
    pub breaks: u32,
    pub bytes: usize,
    pub answers: Vec<Answer>,
}

impl HourResult {
    pub fn failed(&self) -> bool {
        self.status.starts_with("error")
    }
}

/// One hour: up to `TRIES` of download + decode + replay; a 404 is `missing`, any other failure ends as `error: ...`.
pub fn one_hour(
    queries: &[i64],
    pause: Duration,
    mut fetch: impl FnMut() -> Result<Fetched>,
) -> HourResult {
    let mut last = String::new();
    for k in 0..TRIES {
        if k > 0 {
            std::thread::sleep(pause);
        }
        let got = fetch().and_then(|f| {
            let Fetched::File(raw) = f else {
                return Ok(HourResult {
                    status: "missing".into(),
                    breaks: 0,
                    bytes: 0,
                    answers: Vec::new(),
                });
            };
            let bytes = raw.len();
            let mut replay = Replay::new(queries);
            hour::feed(raw, &mut replay)?;
            let r = replay.finish();
            Ok(HourResult {
                status: if r.snapshot { "ok" } else { "no snapshot" }.into(),
                breaks: r.breaks,
                bytes,
                answers: r.answers,
            })
        });
        match got {
            Ok(r) => return r,
            Err(e) => last = format!("{e:#}").replace(['\t', '\n'], " "),
        }
    }
    HourResult {
        status: format!("error: {last}"),
        breaks: 0,
        bytes: 0,
        answers: Vec::new(),
    }
}

/// The list: distinct moments by (coin, hour), ascending.
pub fn read_list(path: &Path) -> Result<Vec<((String, i64), Vec<i64>)>> {
    let f = std::fs::File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut by: BTreeMap<(String, i64), BTreeSet<i64>> = BTreeMap::new();
    for (n, line) in BufReader::new(f).lines().enumerate() {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let parsed = line
            .split_once('\t')
            .and_then(|(c, t)| t.trim().parse::<i64>().ok().map(|t| (c, t)));
        let Some((coin, t)) = parsed else {
            if n == 0 {
                continue;
            }
            bail!("{}: line {}: «{line}»", path.display(), n + 1);
        };
        by.entry((coin.to_string(), t.div_euclid(HOUR_MS)))
            .or_default()
            .insert(t);
    }
    Ok(by
        .into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect())
}

pub fn run(list: &Path, out: &Path, info: Option<&Path>, threads: usize) -> Result<()> {
    let jobs = read_list(list)?;
    let client = Client::from_env()?;
    let info = info.map_or_else(
        || {
            let mut s = out.as_os_str().to_owned();
            s.push(".info");
            PathBuf::from(s)
        },
        Path::to_path_buf,
    );
    eprintln!(
        "book quotes: {} moments, {} coin-hours, {threads} threads",
        jobs.iter().map(|j| j.1.len()).sum::<usize>(),
        jobs.len()
    );
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, HourResult)>> = Mutex::new(Vec::with_capacity(jobs.len()));
    let start = Instant::now();
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(((coin, h), queries)) = jobs.get(i) else {
                    break;
                };
                let r = one_hour(queries, Duration::from_secs(2), || client.hour(coin, *h));
                if r.failed() {
                    eprintln!("book quotes: {coin} hour {h}: {}", r.status);
                }
                if let Ok(mut d) = done.lock() {
                    d.push((i, r));
                    if d.len() % 100 == 0 {
                        eprintln!("{} hours, {} s", d.len(), start.elapsed().as_secs());
                    }
                }
            });
        }
    });
    let mut done = match done.into_inner() {
        Ok(d) => d,
        Err(_) => bail!("a worker thread panicked"),
    };
    done.sort_by_key(|d| d.0);
    write(&jobs, &done, out, &info)?;
    let count = |s: &str| done.iter().filter(|d| d.1.status == s).count();
    let failed = done.iter().filter(|d| d.1.failed()).count();
    eprintln!(
        "book quotes: ok {}, no snapshot {}, missing {}, errors {failed}, with chain breaks {}, {:.1} GB read, {} s",
        count("ok"),
        count("no snapshot"),
        count("missing"),
        done.iter().filter(|d| d.1.breaks > 0).count(),
        gigabytes(done.iter().map(|d| d.1.bytes).sum()),
        start.elapsed().as_secs()
    );
    if failed > 0 || done.len() != jobs.len() {
        bail!("{failed} hours failed, see {}", info.display());
    }
    Ok(())
}

fn gigabytes(bytes: usize) -> f64 {
    // 10 MB steps fit u32 up to 40 PB
    f64::from(u32::try_from(bytes / 10_000_000).unwrap_or(u32::MAX)) / 100.0
}

/// The header of an answer file.
pub fn head() -> String {
    let mut h = String::from("T\tbid\task\tage\tsgap");
    for side in ["b", "a"] {
        for x in BANDS_PCT {
            h.push_str(&format!("\t{side}{x}"));
        }
    }
    h.push_str("\tcoin");
    h
}

pub fn line(a: &Answer, coin: &str) -> String {
    let mut s = a.t.to_string();
    match &a.book {
        Some(k) => {
            s.push_str(&format!("\t{}\t{}\t{}\t{}", k.bid, k.ask, k.age, k.sgap));
            for v in k.b.iter().chain(&k.a) {
                s.push_str(&format!("\t{v}"));
            }
        }
        None => s.push_str(&"\tNaN".repeat(4 + 2 * BANDS_PCT.len())),
    }
    s.push('\t');
    s.push_str(coin);
    s
}

fn write(
    jobs: &[((String, i64), Vec<i64>)],
    done: &[(usize, HourResult)],
    out: &Path,
    info: &Path,
) -> Result<()> {
    let create = |p: &Path| {
        std::fs::File::create(p)
            .map(BufWriter::new)
            .with_context(|| format!("create {}", p.display()))
    };
    let mut o = create(out)?;
    let mut n = create(info)?;
    writeln!(o, "{}", head())?;
    writeln!(n, "coin\th\tst\tgaps\tbytes")?;
    for (i, r) in done {
        let Some(((coin, h), _)) = jobs.get(*i) else {
            continue;
        };
        writeln!(n, "{coin}\t{h}\t{}\t{}\t{}", r.status, r.breaks, r.bytes)?;
        for a in &r.answers {
            writeln!(o, "{}", line(a, coin))?;
        }
    }
    o.flush()?;
    n.flush()?;
    Ok(())
}
