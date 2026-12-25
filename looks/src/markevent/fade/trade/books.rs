//! The books at asked moments, two of them for each: the last one at or before it (what we know then) and the first one at or after it
//! (what an order that arrives then meets). The stored files are read in place; the coin-hours they lack are fetched whole into a scratch
//! store in memory, once, and read from there.

use alpha::wickentry::book::pipeline::{jobs, pass, Opts};
use alpha::wickentry::book::store::{self, Stored};
use alpha::wickentry::book::Book;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const HOUR: i64 = 3_600_000;
const STREAMS: usize = 8;
/// A book this long after an order's arrival is no price for it.
pub const AFTER_MS: i64 = 1_000;

/// `(coin, moment)`.
type Key = (String, i64);
/// The first book at or after a moment and how long after it.
type After = Option<(Book, i64)>;

pub struct Books {
    pub store: PathBuf,
    pub scratch: PathBuf,
    pub threads: usize,
    before: HashMap<Key, Option<Book>>,
    after: HashMap<Key, After>,
    /// coin-hours fetched into the scratch store, and those the vendor lacks
    pub fetched: BTreeSet<Key>,
    pub lacking: BTreeSet<Key>,
    pub bytes: u64,
}

/// What one file is asked.
struct Read {
    coin: String,
    path: PathBuf,
    times: Vec<i64>,
}

fn read(file: &Read) -> Result<Vec<(Key, Option<Book>, After)>> {
    let stored = Stored::open(&file.path)?;
    let before = stored.answer(&file.times)?;
    let after = stored.first_from(&file.times)?;
    Ok(before
        .into_iter()
        .zip(after)
        .map(|(b, a)| {
            // `first_from`: a book's age is its time after the moment asked
            let next = a.book.map(|k| (k, k.age));
            ((file.coin.clone(), b.t), b.book, next)
        })
        .collect())
}

impl Books {
    pub fn new(store: PathBuf, scratch: PathBuf, threads: usize) -> Books {
        Books {
            store,
            scratch,
            threads,
            before: HashMap::new(),
            after: HashMap::new(),
            fetched: BTreeSet::new(),
            lacking: BTreeSet::new(),
            bytes: 0,
        }
    }

    /// The last book at or before `t`.
    pub fn at(&self, coin: &str, t: i64) -> Option<&Book> {
        self.before.get(&(coin.to_string(), t))?.as_ref()
    }

    /// The first book at or after `t`, when it comes within `AFTER_MS`.
    pub fn after(&self, coin: &str, t: i64) -> Option<&Book> {
        let (book, lag) = self.after.get(&(coin.to_string(), t))?.as_ref()?;
        (*lag <= AFTER_MS).then_some(book)
    }

    #[cfg(test)]
    pub fn put(&mut self, coin: &str, t: i64, before: Option<Book>, after: After) {
        self.before.insert((coin.to_string(), t), before);
        self.after.insert((coin.to_string(), t), after);
    }

    /// Answer these moments. `fetch` = a coin-hour the store lacks may be fetched (the fine step's); else its moments stay without one.
    /// A moment whose hour holds no later message within `AFTER_MS` of its end takes the next hour's first book.
    pub fn need(&mut self, moments: impl Iterator<Item = Key>, fetch: bool) -> Result<()> {
        let want: BTreeSet<Key> = moments.filter(|k| !self.before.contains_key(k)).collect();
        self.ask(&want, fetch)?;
        let edge = |t: i64| (t.div_euclid(HOUR) + 1) * HOUR;
        let over: Vec<Key> = want
            .into_iter()
            .filter(|k| {
                self.after.get(k).is_some_and(Option::is_none) && edge(k.1) - k.1 <= AFTER_MS
            })
            .collect();
        let edges: BTreeSet<Key> = over
            .iter()
            .map(|(c, t)| (c.clone(), edge(*t)))
            .filter(|k| !self.before.contains_key(k))
            .collect();
        self.ask(&edges, fetch)?;
        for (coin, t) in over {
            let next = self
                .after
                .get(&(coin.clone(), edge(t)))
                .and_then(Option::as_ref)
                .map(|&(b, lag)| (b, lag + edge(t) - t));
            self.after.insert((coin, t), next);
        }
        Ok(())
    }

    fn ask(&mut self, want: &BTreeSet<Key>, fetch: bool) -> Result<()> {
        let mut hours: BTreeMap<Key, Vec<i64>> = BTreeMap::new();
        for (coin, t) in want {
            hours
                .entry((coin.clone(), t.div_euclid(HOUR)))
                .or_default()
                .push(*t);
        }
        let mut reads = Vec::new();
        let mut away = Vec::new();
        for ((coin, hour), mut times) in hours {
            for dir in [&self.store, &self.scratch] {
                let path = store::path(dir, &coin, hour)?;
                if times.is_empty() || !path.is_file() {
                    continue;
                }
                let cover = Stored::open(&path)?.cover;
                let (here, rest): (Vec<i64>, Vec<i64>) =
                    times.iter().partition(|&&t| store::covered(&cover, t));
                if !here.is_empty() {
                    reads.push(Read {
                        coin: coin.clone(),
                        path,
                        times: here,
                    });
                }
                times = rest;
            }
            away.extend(times.into_iter().map(|t| (coin.clone(), hour, t)));
        }
        if fetch && !away.is_empty() {
            let list = jobs(away.iter().cloned());
            let mut opts = Opts::new(self.scratch.clone(), self.threads, STREAMS, 0);
            opts.half_ms = 0;
            opts.answer = false;
            let got = pass(&list, &opts)?;
            got.check()?;
            for (job, hour) in list.iter().zip(&got.hours) {
                let key = (job.coin.clone(), job.hour);
                self.bytes += hour.bytes;
                if hour.status == "missing" {
                    self.lacking.insert(key);
                    continue;
                }
                self.fetched.insert(key);
                let path = store::path(&self.scratch, &job.coin, job.hour)?;
                if path.is_file() {
                    reads.push(Read {
                        coin: job.coin.clone(),
                        path,
                        times: job.queries.clone(),
                    });
                }
            }
        }
        let next = AtomicUsize::new(0);
        let done = Mutex::new(Vec::new());
        std::thread::scope(|scope| -> Result<()> {
            let handles: Vec<_> = (0..self.threads.max(1))
                .map(|_| {
                    scope.spawn(|| -> Result<()> {
                        while let Some(file) = reads.get(next.fetch_add(1, Ordering::Relaxed)) {
                            let got =
                                read(file).with_context(|| file.path.display().to_string())?;
                            done.lock()
                                .map_err(|_| anyhow::anyhow!("the books' lock fell"))?
                                .extend(got);
                        }
                        Ok(())
                    })
                })
                .collect();
            for h in handles {
                h.join()
                    .map_err(|_| anyhow::anyhow!("a book's thread fell"))??;
            }
            Ok(())
        })?;
        for (key, before, after) in done
            .into_inner()
            .map_err(|_| anyhow::anyhow!("the books' lock fell"))?
        {
            self.before.insert(key.clone(), before);
            self.after.insert(key, after);
        }
        // a moment nothing answers is answered: there is no book
        for key in want {
            self.before.entry(key.clone()).or_insert(None);
            self.after.entry(key.clone()).or_insert(None);
        }
        Ok(())
    }
}
