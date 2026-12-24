//! The books at asked moments: the stored files read in place; the coin-hours they lack fetched whole into a scratch store in memory
//! and read from there, once.

use alpha::wickentry::book::pipeline::{jobs, pass, Opts};
use alpha::wickentry::book::store::{self, Stored};
use alpha::wickentry::book::Book;
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;

const HOUR: i64 = 3_600_000;
const STREAMS: usize = 8;

pub struct Books {
    pub store: PathBuf,
    pub scratch: PathBuf,
    pub threads: usize,
    got: HashMap<(String, i64), Option<Book>>,
    /// coin-hours fetched into the scratch store, and those the vendor lacks
    pub fetched: BTreeSet<(String, i64)>,
    pub lacking: BTreeSet<(String, i64)>,
    pub bytes: u64,
}

impl Books {
    pub fn new(store: PathBuf, scratch: PathBuf, threads: usize) -> Books {
        Books {
            store,
            scratch,
            threads,
            got: HashMap::new(),
            fetched: BTreeSet::new(),
            lacking: BTreeSet::new(),
            bytes: 0,
        }
    }

    pub fn at(&self, coin: &str, t: i64) -> Option<&Book> {
        self.got.get(&(coin.to_string(), t))?.as_ref()
    }

    /// Answer these moments. `fetch` = a coin-hour the store lacks may be fetched (the fine step's); else its moments stay without one.
    pub fn need(
        &mut self,
        moments: impl Iterator<Item = (String, i64)>,
        fetch: bool,
    ) -> Result<()> {
        let mut want: BTreeMap<(String, i64), BTreeSet<i64>> = BTreeMap::new();
        for (coin, t) in moments {
            if !self.got.contains_key(&(coin.clone(), t)) {
                want.entry((coin, t.div_euclid(HOUR)))
                    .or_default()
                    .insert(t);
            }
        }
        let mut away = Vec::new();
        for ((coin, hour), times) in &want {
            let path = store::path(&self.store, coin, *hour)?;
            let mut left: Vec<i64> = times.iter().copied().collect();
            if path.is_file() {
                let file = Stored::open(&path)?;
                let (here, rest): (Vec<i64>, Vec<i64>) =
                    left.iter().partition(|&&t| store::covered(&file.cover, t));
                for x in file.answer(&here)? {
                    self.got.insert((coin.clone(), x.t), x.book);
                }
                left = rest;
            }
            away.extend(left.into_iter().map(|t| (coin.clone(), *hour, t)));
        }
        if !fetch || away.is_empty() {
            return Ok(());
        }
        let list = jobs(away.into_iter());
        let mut opts = Opts::new(self.scratch.clone(), self.threads, STREAMS, 0);
        opts.half_ms = 0;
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
            for x in &hour.answers {
                self.got.insert((job.coin.clone(), x.t), x.book);
            }
        }
        Ok(())
    }
}
