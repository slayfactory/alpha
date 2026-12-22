//! What `book touch` reads: tapes, the book store, the liquidation feed and the day's coin lists, behind one trait (the tests stand in hand
//! made ones). Nothing is downloaded: an hour or a moment the store lacks is `Miss`, an hour without a liquidation file is unknown.

use anyhow::{Context, Result};
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::record::RowAccessor;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::super::{store, tsv, Book, HOUR_MS};
use crate::wickentry::tape::{CoinTape, DAY_MS};
use crate::wickwalk::num::f64_from_i64;

/// Prints in time order: time ms, price, notional $, the buyer was the maker.
#[derive(Default, Clone, Debug)]
pub struct Tape {
    pub t: Vec<i64>,
    pub p: Vec<f64>,
    pub usd: Vec<f64>,
    pub bm: Vec<bool>,
}

/// One coin's tape.
pub trait TapeSrc {
    /// the prints with `a <= t < b`
    fn slice(&mut self, a: i64, b: i64) -> Tape;
}

/// The book at an asked moment as the store has it.
#[derive(Clone, Copy, Debug, PartialEq)]
// copied out of the hour's answers once a moment: a box would cost an allocation each
#[allow(clippy::large_enum_variant)]
pub enum Asked {
    /// the hour or the moment is not in the store (not fetched)
    Miss,
    /// stored, but no book at the moment
    NoBook,
    Book(Book),
}

/// A liquidation of one coin: when it was received, «a long was liquidated» (the forced order sells), notional $.
pub type Liq = (i64, bool, f64);

/// A row is received about a second after its trade: the file of the hour before is read this much into the next one.
const LATE_MS: i64 = 10_000;

pub trait World: Sync {
    fn tape(&self, coin: &str) -> Box<dyn TapeSrc + '_>;
    /// the states at the ascending `moments` of one coin-hour, one each
    fn books(&self, coin: &str, hour: i64, moments: &[i64]) -> Result<Vec<Asked>>;
    /// the liquidations of `coin` received in `(a, b]`; `None` when an hour of the span has no file
    fn liqs(&self, coin: &str, a: i64, b: i64) -> Result<Option<Vec<Liq>>>;
    /// the coins with a window that started in the 24 h up to `t`
    fn day_list(&self, t: i64) -> BTreeSet<String>;
}

/// The files of the research on srv.
pub struct Files {
    pub tape_root: PathBuf,
    pub store: PathBuf,
    /// the vendor's liquidation hour files `<day>_<hh>.parquet`
    pub liq: PathBuf,
    /// (window start, coin), sorted
    windows: Vec<(i64, String)>,
    hours: Mutex<HashMap<i64, Arc<HourLiqs>>>,
}

/// One hour file by coin; `None` = no file.
type HourLiqs = Option<HashMap<String, Vec<Liq>>>;

impl Files {
    /// `windows`: the `windows.tsv` files of the run's contexts (columns `sym` and `D`); `without`: coins left out of every day list.
    pub fn new(
        tape_root: PathBuf,
        store: PathBuf,
        liq: PathBuf,
        windows: &[PathBuf],
        without: &[String],
    ) -> Result<Self> {
        let mut all = Vec::new();
        for path in windows {
            let (head, lines) = tsv::open(path)?;
            let at = tsv::places(&head, ["sym", "D"])?;
            for line in lines {
                let line = line?;
                let [sym, d] = tsv::fields(&line, &at)?;
                if !without.iter().any(|w| w == sym) {
                    all.push((tsv::parse::<i64>(d)?, sym.to_string()));
                }
            }
        }
        all.sort();
        Ok(Self {
            tape_root,
            store,
            liq,
            windows: all,
            hours: Mutex::default(),
        })
    }

    fn hour(&self, hour: i64) -> Result<Arc<HourLiqs>> {
        if let Some(h) = self.hours.lock().ok().and_then(|m| m.get(&hour).cloned()) {
            return Ok(h);
        }
        // read outside the lock: two threads may read one hour once each
        let at = chrono::DateTime::from_timestamp_millis(hour * HOUR_MS).context("hour")?;
        let path = self
            .liq
            .join(format!("{}.parquet", at.format("%Y-%m-%d_%H")));
        let read = Arc::new(if path.exists() {
            Some(read_liqs(&path).with_context(|| format!("{}", path.display()))?)
        } else {
            None
        });
        if let Ok(mut m) = self.hours.lock() {
            m.insert(hour, read.clone());
        }
        Ok(read)
    }
}

/// The columns `sym`, `side`, `recv_ms`, `notional` of one hour file, by coin.
fn read_liqs(path: &Path) -> Result<HashMap<String, Vec<Liq>>> {
    let file = SerializedFileReader::new(std::fs::File::open(path)?)?;
    let schema = file.metadata().file_metadata().schema_descr();
    let col = |name: &str| {
        schema
            .columns()
            .iter()
            .position(|c| c.name() == name)
            .with_context(|| format!("no column {name}"))
    };
    let (sym, side, recv, usd) = (col("sym")?, col("side")?, col("recv_ms")?, col("notional")?);
    let mut out: HashMap<String, Vec<Liq>> = HashMap::new();
    for row in file.get_row_iter(None)? {
        let row = row?;
        let liq = (
            row.get_long(recv)?,
            row.get_string(side)? == "SELL",
            row.get_double(usd)?,
        );
        out.entry(row.get_string(sym)?.clone())
            .or_default()
            .push(liq);
    }
    Ok(out)
}

struct FromStore {
    tape: CoinTape,
}

impl TapeSrc for FromStore {
    fn slice(&mut self, a: i64, b: i64) -> Tape {
        let (s, usd, bm) = self.tape.slice_usd_bm(a, b, a);
        Tape {
            p: s.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect(),
            t: s.t,
            usd,
            bm,
        }
    }
}

impl World for Files {
    fn tape(&self, coin: &str) -> Box<dyn TapeSrc + '_> {
        Box::new(FromStore {
            tape: CoinTape::new(&self.tape_root, coin),
        })
    }

    fn books(&self, coin: &str, hour: i64, moments: &[i64]) -> Result<Vec<Asked>> {
        let path = store::path(&self.store, coin, hour)?;
        let mut out = vec![Asked::Miss; moments.len()];
        if !path.exists() {
            return Ok(out);
        }
        let stored = store::Stored::open(&path)?;
        let held: Vec<i64> = moments
            .iter()
            .copied()
            .filter(|&q| store::covered(&stored.cover, q))
            .collect();
        let mut answers = stored.answer(&held)?.into_iter().peekable();
        for (slot, &q) in out.iter_mut().zip(moments) {
            if let Some(a) = answers.next_if(|a| a.t == q) {
                *slot = a.book.map_or(Asked::NoBook, Asked::Book);
            }
        }
        Ok(out)
    }

    fn liqs(&self, coin: &str, a: i64, b: i64) -> Result<Option<Vec<Liq>>> {
        let mut out = Vec::new();
        let first = (a - LATE_MS).div_euclid(HOUR_MS);
        for hour in first..=b.div_euclid(HOUR_MS) {
            let h = self.hour(hour)?;
            let Some(by) = h.as_ref() else {
                // the hour read only for late rows is not part of the span
                if hour < a.div_euclid(HOUR_MS) {
                    continue;
                }
                return Ok(None);
            };
            if let Some(v) = by.get(coin) {
                out.extend(v.iter().filter(|l| l.0 > a && l.0 <= b));
            }
        }
        Ok(Some(out))
    }

    fn day_list(&self, t: i64) -> BTreeSet<String> {
        let lo = self.windows.partition_point(|w| w.0 <= t - DAY_MS);
        let hi = self.windows.partition_point(|w| w.0 <= t);
        self.windows
            .get(lo..hi)
            .into_iter()
            .flatten()
            .map(|w| w.1.clone())
            .collect()
    }
}
