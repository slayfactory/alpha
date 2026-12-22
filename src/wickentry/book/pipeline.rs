//! Coin-hours answered from the store; the ones not in it are fetched (many streams at once), encoded and written while others download.

use anyhow::{bail, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::fetch::{self, Client, Fetched};
use super::{hour, store, Answer};

pub const TRIES: u32 = 3;
const PAUSE: Duration = Duration::from_secs(2);

#[derive(Clone, Debug)]
pub struct Opts {
    pub store: PathBuf,
    pub threads: usize,
    pub streams: usize,
    /// keep only this much on each side of an asked moment, ms; 0 = the whole hour
    pub half_ms: i64,
    /// false = fill the store, answer nothing
    pub answer: bool,
    /// nothing is downloaded and nothing written: what the store lacks stays unanswered
    pub stored_only: bool,
    /// an hour the store lacks is fetched, answered from memory and never written (nor marked missing)
    pub discard: bool,
}

impl Opts {
    /// `window_min`: the minutes kept around each asked moment (half before, half after), 0 = whole hours.
    pub fn new(store: PathBuf, threads: usize, streams: usize, window_min: u32) -> Self {
        Self {
            store,
            threads: threads.max(1),
            streams: streams.max(1),
            half_ms: i64::from(window_min) * 30_000,
            answer: true,
            stored_only: false,
            discard: false,
        }
    }

    /// What a file written for `job` must cover, on top of what it `had`.
    fn cover(&self, job: &Job, had: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
        if self.half_ms == 0 {
            return store::ALL.to_vec();
        }
        let mut spans = had;
        spans.extend(
            job.queries
                .iter()
                .map(|&q| (q - self.half_ms, q + self.half_ms)),
        );
        store::join(spans)
    }
}

/// One coin-hour and its moments (ascending, distinct).
#[derive(Clone, Debug)]
pub struct Job {
    pub coin: String,
    pub hour: i64,
    pub queries: Vec<i64>,
    /// prices whose resting $ is asked, ascending by time; their moments must be among `queries`
    pub levels: Vec<store::LevelAsk>,
}

/// (coin, hour, moment) triples as jobs, ordered.
pub fn jobs(moments: impl Iterator<Item = (String, i64, i64)>) -> Vec<Job> {
    let mut by: BTreeMap<(String, i64), BTreeSet<i64>> = BTreeMap::new();
    for (coin, hour, t) in moments {
        by.entry((coin, hour)).or_default().insert(t);
    }
    by.into_iter()
        .map(|((coin, hour), q)| Job {
            coin,
            hour,
            queries: q.into_iter().collect(),
            levels: Vec::new(),
        })
        .collect()
}

/// What one coin-hour gave.
#[derive(Clone, Debug, Default)]
pub struct Hour {
    /// `ok` | `no snapshot` | `missing` | `error: ...`
    pub status: String,
    pub breaks: u32,
    /// bytes of the vendor's file
    pub bytes: u64,
    /// bytes of the store file
    pub stored: u64,
    pub answers: Vec<Answer>,
    /// the $ at the asked prices
    pub levels: Vec<(store::LevelAsk, Option<f64>)>,
}

impl Hour {
    pub fn failed(&self) -> bool {
        self.status.starts_with("error")
    }

    fn error(e: &anyhow::Error) -> Self {
        Self {
            status: format!("error: {}", format!("{e:#}").replace(['\t', '\n'], " ")),
            ..Self::default()
        }
    }
}

/// Totals of one pass.
#[derive(Default)]
pub struct Pass {
    pub hours: Vec<Hour>,
    pub fetched: usize,
    pub seconds: f64,
    /// time the threads spent unpacking and encoding fetched files
    pub encode_seconds: f64,
    /// time from the request to the last byte, summed over the fetched files
    pub download_seconds: f64,
    pub throttled: usize,
    pub server_errors: usize,
}

impl Pass {
    /// Loud on any failed hour.
    pub fn check(&self) -> Result<()> {
        let failed: Vec<&Hour> = self.hours.iter().filter(|h| h.failed()).collect();
        match failed.first() {
            Some(h) => bail!("{} hours failed, the first: {}", failed.len(), h.status),
            None => Ok(()),
        }
    }
}

/// Answers a job whose hour is in the store (or is marked missing there).
fn from_store(job: &Job, path: &std::path::Path, answer: bool) -> Result<Hour> {
    if !path.exists() {
        return Ok(Hour {
            status: "missing".into(),
            ..Hour::default()
        });
    }
    let s = store::Stored::open(path)?;
    hour_of(job, &s, std::fs::metadata(path)?.len(), answer)
}

fn hour_of(job: &Job, s: &store::Stored, stored: u64, answer: bool) -> Result<Hour> {
    Ok(Hour {
        status: if s.snapshot { "ok" } else { "no snapshot" }.into(),
        breaks: s.breaks(),
        bytes: s.vendor_bytes,
        stored,
        levels: if answer {
            let usd = s.level_usd(&job.levels)?;
            job.levels.iter().copied().zip(usd).collect()
        } else {
            Vec::new()
        },
        answers: if answer {
            s.answer(&job.queries)?
        } else {
            Vec::new()
        },
    })
}

/// `--stored-only`: the moments the stored file covers are answered; an hour with no file is `missing`.
fn from_store_covered(job: &Job, path: &std::path::Path, answer: bool) -> Result<Hour> {
    if !path.exists() {
        return from_store(job, path, answer);
    }
    let cover = store::Stored::open(path)?.cover;
    let queries = job
        .queries
        .iter()
        .copied()
        .filter(|&q| store::covered(&cover, q))
        .collect();
    let job = Job {
        coin: job.coin.clone(),
        hour: job.hour,
        queries,
        levels: job
            .levels
            .iter()
            .copied()
            .filter(|a| store::covered(&cover, a.t))
            .collect(),
    };
    from_store(&job, path, answer)
}

/// Whether the store holds the job: the hour is marked missing, or its file covers every moment. A broken file is loud.
pub(super) fn missing(jobs: &[Job], opts: &Opts) -> Result<usize> {
    let mut n = 0;
    for j in jobs {
        n += usize::from(!held(j, &store::path(&opts.store, &j.coin, j.hour)?)?);
    }
    Ok(n)
}

fn held(job: &Job, path: &std::path::Path) -> Result<bool> {
    if !path.exists() {
        return Ok(store::missing_path(path).exists());
    }
    let s = store::Stored::open(path)?;
    Ok(job.queries.iter().all(|&q| store::covered(&s.cover, q)))
}

/// A fetched file written to the store and answered from it; under `discard` answered from memory alone.
pub(super) fn ingest(job: &Job, path: &std::path::Path, got: Fetched, opts: &Opts) -> Result<Hour> {
    if opts.discard {
        let Fetched::File(raw) = got else {
            return Ok(Hour {
                status: "missing".into(),
                ..Hour::default()
            });
        };
        let cover = opts.cover(job, Vec::new());
        let bytes = store::encode(&hour::rows(&raw)?, raw.len(), &cover)?;
        drop(raw);
        let len = u64::try_from(bytes.len())?;
        return hour_of(job, &store::Stored::from_bytes(bytes)?, len, opts.answer);
    }
    match got {
        Fetched::Missing => {
            store::write(&store::missing_path(path), b"")?;
        }
        Fetched::File(raw) => {
            // a file that covered other windows keeps them
            let had = if path.exists() {
                store::Stored::open(path)?.cover
            } else {
                Vec::new()
            };
            let cover = opts.cover(job, had);
            let bytes = store::encode(&hour::rows(&raw)?, raw.len(), &cover)?;
            drop(raw);
            store::write(path, &bytes)?;
        }
    }
    from_store(job, path, opts.answer)
}

fn each<T: Send>(threads: usize, n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<(usize, T)> {
    let next = AtomicUsize::new(0);
    let out = Mutex::new(Vec::with_capacity(n));
    std::thread::scope(|s| {
        for _ in 0..threads.min(n) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                let r = f(i);
                if let Ok(mut out) = out.lock() {
                    out.push((i, r));
                }
            });
        }
    });
    out.into_inner().unwrap_or_default()
}

/// The jobs' answers, in the jobs' order.
pub fn pass(jobs: &[Job], opts: &Opts) -> Result<Pass> {
    let start = Instant::now();
    let paths: Vec<PathBuf> = jobs
        .iter()
        .map(|j| store::path(&opts.store, &j.coin, j.hour))
        .collect::<Result<_>>()?;
    let mut here = Vec::new();
    let mut away = Vec::new();
    let mut broken = Vec::new();
    for (i, (j, p)) in jobs.iter().zip(&paths).enumerate() {
        let held = if opts.stored_only {
            Ok(true)
        } else {
            held(j, p)
        };
        match held {
            Ok(true) => here.push(i),
            Ok(false) => away.push(i),
            Err(e) => broken.push((i, Hour::error(&e))),
        }
    }
    let mut pass = Pass {
        fetched: away.len(),
        ..Pass::default()
    };
    let mut hours: Vec<(usize, Hour)> = each(opts.threads, here.len(), |k| {
        let i = here.get(k).copied().unwrap_or_default();
        match jobs.get(i).zip(paths.get(i)) {
            Some((j, p)) => {
                let read = if opts.stored_only {
                    from_store_covered
                } else {
                    from_store
                };
                (
                    i,
                    read(j, p, opts.answer).unwrap_or_else(|e| Hour::error(&e)),
                )
            }
            None => (i, Hour::default()),
        }
    })
    .into_iter()
    .map(|(_, h)| h)
    .collect();
    hours.extend(broken);
    if !away.is_empty() {
        fetch_all(jobs, &paths, &away, opts, &mut pass, &mut hours)?;
    }
    hours.sort_by_key(|h| h.0);
    if hours.len() != jobs.len() {
        bail!("{} of {} hours came back", hours.len(), jobs.len());
    }
    pass.hours = hours.into_iter().map(|h| h.1).collect();
    pass.seconds = start.elapsed().as_secs_f64();
    Ok(pass)
}

/// One downloaded (or failed) file on its way to a thread.
struct Arrival {
    job: usize,
    got: Result<Fetched>,
}

#[derive(Default)]
struct Net {
    millis: AtomicUsize,
    throttled: AtomicUsize,
    server_errors: AtomicUsize,
}

impl Net {
    fn count(&self, e: &anyhow::Error) {
        let s = e.to_string();
        if s == "HTTP 429" {
            self.throttled.fetch_add(1, Ordering::Relaxed);
        } else if s.starts_with("HTTP 5") {
            self.server_errors.fetch_add(1, Ordering::Relaxed);
        }
    }
}

fn fetch_all(
    jobs: &[Job],
    paths: &[PathBuf],
    away: &[usize],
    opts: &Opts,
    pass: &mut Pass,
    hours: &mut Vec<(usize, Hour)>,
) -> Result<()> {
    let client = Client::from_env()?;
    let net = Arc::new(Net::default());
    let list: Arc<Vec<(usize, String, i64)>> = Arc::new(
        away.iter()
            .filter_map(|&i| jobs.get(i).map(|j| (i, j.coin.clone(), j.hour)))
            .collect(),
    );
    let next = Arc::new(AtomicUsize::new(0));
    // files waiting for a thread are held in memory: a short queue
    let (tx, rx) = tokio::sync::mpsc::channel::<Arrival>(opts.threads);
    for _ in 0..opts.streams {
        let (http, list, next, tx, net) = (
            client.http(),
            list.clone(),
            next.clone(),
            tx.clone(),
            net.clone(),
        );
        client.handle().spawn(async move {
            while let Some((job, coin, hour)) = list.get(next.fetch_add(1, Ordering::Relaxed)) {
                let start = Instant::now();
                let mut got = fetch::get(&http, coin, *hour).await;
                for k in 1..TRIES {
                    let Err(e) = &got else { break };
                    net.count(e);
                    tokio::time::sleep(PAUSE * k).await;
                    got = fetch::get(&http, coin, *hour).await;
                }
                if let Err(e) = &got {
                    net.count(e);
                }
                let ms = usize::try_from(start.elapsed().as_millis()).unwrap_or(0);
                net.millis.fetch_add(ms, Ordering::Relaxed);
                if tx.send(Arrival { job: *job, got }).await.is_err() {
                    break;
                }
            }
        });
    }
    drop(tx);
    let rx = Mutex::new(rx);
    let done = Mutex::new(Vec::with_capacity(list.len()));
    let spent = AtomicUsize::new(0);
    let start = Instant::now();
    std::thread::scope(|s| {
        for _ in 0..opts.threads {
            s.spawn(|| loop {
                let Some(a) = rx.lock().ok().and_then(|mut r| r.blocking_recv()) else {
                    break;
                };
                let Some((job, path)) = jobs.get(a.job).zip(paths.get(a.job)) else {
                    break;
                };
                let work = Instant::now();
                let mut r = a.got.and_then(|g| ingest(job, path, g, opts));
                // a file that does not decode is fetched again
                for k in 1..TRIES {
                    if r.is_ok() {
                        break;
                    }
                    std::thread::sleep(PAUSE * k);
                    r = client
                        .hour(&job.coin, job.hour)
                        .and_then(|g| ingest(job, path, g, opts));
                }
                let ms = usize::try_from(work.elapsed().as_millis()).unwrap_or(0);
                spent.fetch_add(ms, Ordering::Relaxed);
                let r = r.unwrap_or_else(|e| {
                    eprintln!("book: {} hour {}: {e:#}", job.coin, job.hour);
                    Hour::error(&e)
                });
                if let Ok(mut d) = done.lock() {
                    d.push((a.job, r));
                    if d.len() % 100 == 0 {
                        eprintln!("{} hours fetched, {} s", d.len(), start.elapsed().as_secs());
                    }
                }
            });
        }
    });
    hours.extend(done.into_inner().unwrap_or_default());
    let secs = |v: &AtomicUsize| {
        f64::from(u32::try_from(v.load(Ordering::Relaxed)).unwrap_or(u32::MAX)) / 1000.0
    };
    pass.encode_seconds = secs(&spent);
    pass.download_seconds = secs(&net.millis);
    pass.throttled = net.throttled.load(Ordering::Relaxed);
    pass.server_errors = net.server_errors.load(Ordering::Relaxed);
    Ok(())
}
