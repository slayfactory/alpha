//! The vendor's liquidation list and what it says of one second (`event-data-fitness-2026-12-11.md` 1.3): a window opens with an order, about
//! 1 007 ms later (event time E) the last order of it is shown with its trade time T. E - T under 900: two orders and more, the first at
//! E - 1 007, the rest hidden; 900 - 1 100: one order; over 1 100: a late row.

use anyhow::{Context, Result};
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::record::RowAccessor;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// One shown order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order {
    pub e: i64,
    pub t: i64,
    /// the forced side buys
    pub buy: bool,
    pub usd: f64,
}

pub struct List {
    /// by coin, ordered by the event time
    pub orders: BTreeMap<String, Vec<Order>>,
    /// hours (since 1970) that have a file
    pub hours: HashSet<i64>,
    /// every trade time of every coin, sorted: is the list alive
    pub any: Vec<i64>,
    /// minutes (since 1970) that hold an event time of any coin
    pub minutes: HashSet<i64>,
    pub files: usize,
    pub doubles: usize,
}

const HOUR: i64 = 3_600_000;

pub fn load(dir: &Path, threads: usize) -> Result<List> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .context("liquidations dir")?
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n >= "2026-10-01")
        })
        .collect();
    files.sort();
    let parts = super::parallel(files.len(), threads, |i| one(&files[i]))?;
    let mut orders: BTreeMap<String, Vec<Order>> = BTreeMap::new();
    let mut hours = HashSet::new();
    for (path, part) in files.iter().zip(parts) {
        let name = path.file_name().and_then(|n| n.to_str()).context("name")?;
        let day = chrono::NaiveDate::parse_from_str(name.get(..10).context("date")?, "%Y-%m-%d")?
            .and_hms_opt(0, 0, 0)
            .context("midnight")?
            .and_utc()
            .timestamp_millis();
        let hour: i64 = name.get(11..13).context("hour")?.parse()?;
        hours.insert(day / HOUR + hour);
        for (sym, o) in part.with_context(|| name.to_string())? {
            orders.entry(sym).or_default().push(o);
        }
    }
    let mut doubles = 0;
    for v in orders.values_mut() {
        v.sort_by(|a, b| {
            (a.e, a.t, a.buy, a.usd.to_bits()).cmp(&(b.e, b.t, b.buy, b.usd.to_bits()))
        });
        let before = v.len();
        v.dedup();
        doubles += before - v.len();
    }
    let mut any: Vec<i64> = orders.values().flatten().map(|o| o.t).collect();
    any.sort_unstable();
    let minutes = orders.values().flatten().map(|o| o.e / 60_000).collect();
    Ok(List {
        minutes,
        orders,
        hours,
        any,
        files: files.len(),
        doubles,
    })
}

fn one(path: &Path) -> Result<Vec<(String, Order)>> {
    let r = SerializedFileReader::new(std::fs::File::open(path)?)?;
    let schema = r.metadata().file_metadata().schema_descr();
    let col = |n: &str| {
        schema
            .columns()
            .iter()
            .position(|c| c.name() == n)
            .with_context(|| format!("no column {n}"))
    };
    let (sym, side, t, e) = (
        col("sym")?,
        col("side")?,
        col("trade_time")?,
        col("event_time")?,
    );
    let (qty, px) = (col("qty")?, col("avg_px")?);
    let mut out = Vec::new();
    for row in r.get_row_iter(None)? {
        let row = row?;
        let price = row.get_double(px)?;
        out.push((
            row.get_string(sym)?.clone(),
            Order {
                e: row.get_long(e)?,
                t: row.get_long(t)?,
                buy: row.get_string(side)? != "SELL",
                usd: row.get_double(qty)? * price,
            },
        ));
    }
    Ok(out)
}

/// What the list says of the second `[s, s + 1000)` for a row forced to `buy`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    None,
    One,
    More,
    /// an order did stand there and was not shown
    Hidden,
    OtherSide,
    Late,
    NoFile,
    Silent,
}

pub const KINDS: [Kind; 8] = [
    Kind::None,
    Kind::One,
    Kind::More,
    Kind::Hidden,
    Kind::OtherSide,
    Kind::Late,
    Kind::NoFile,
    Kind::Silent,
];

impl Kind {
    pub fn id(self) -> usize {
        KINDS.iter().position(|k| *k == self).unwrap_or(0)
    }
    pub fn name(self) -> &'static str {
        match self {
            Kind::None => "none",
            Kind::One => "one",
            Kind::More => "more",
            Kind::Hidden => "hidden, none shown",
            Kind::OtherSide => "the other side only",
            Kind::Late => "a late row",
            Kind::NoFile => "an hour without a file",
            Kind::Silent => "the list silent 60 s",
        }
    }
}

/// The orders of the coin whose event time lies in `[s, s + 25 s)`.
pub fn near(v: &[Order], s: i64) -> &[Order] {
    let a = v.partition_point(|o| o.e < s);
    let b = v.partition_point(|o| o.e < s + 25_000);
    &v[a..b]
}

/// The kind of the second; `file` = the hour has a file, `alive` = some coin had a liquidation in the minute before.
pub fn kind(near: &[Order], s: i64, buy: bool, file: bool, alive: bool) -> Kind {
    let second = s..s + 1000;
    let gap = |o: &Order| o.e - o.t;
    let first_in = near
        .iter()
        .any(|o| gap(o) < 900 && second.contains(&(o.e - 1007)));
    let open_over = near
        .iter()
        .any(|o| gap(o) < 900 && o.e - 1007 < s + 1000 && o.t > s);
    let late = near
        .iter()
        .any(|o| gap(o) > 1100 && o.t < s + 1000 && o.e > s);
    let shown = near.iter().any(|o| o.buy == buy && second.contains(&o.t));
    if shown {
        return match (late, open_over || first_in) {
            (true, _) => Kind::Late,
            (false, true) => Kind::More,
            (false, false) => Kind::One,
        };
    }
    let other = near.iter().any(|o| o.buy != buy && second.contains(&o.t));
    match () {
        () if !file => Kind::NoFile,
        () if !alive => Kind::Silent,
        () if first_in => Kind::Hidden,
        () if late => Kind::Late,
        () if open_over => Kind::Hidden,
        () if other => Kind::OtherSide,
        () => Kind::None,
    }
}

impl List {
    /// Is the second one of the critic's kinds none / one / more (`mark-who-critic/who2.rs`).
    pub fn critics(&self, coin: &[Order], s: i64, buy: bool) -> bool {
        let near = near(coin, s);
        let late = near.iter().any(|o| o.e - o.t > 1100 && o.t < s + 1000);
        let shown = near
            .iter()
            .any(|o| o.buy == buy && (s..s + 1000).contains(&o.t));
        let hidden = near
            .iter()
            .any(|o| o.e - o.t < 900 && o.e - 1007 < s + 1000 && o.t > s);
        let alive = (0..=1).any(|k| self.minutes.contains(&((s + 1000) / 60_000 - k)));
        !late && (shown || (alive && !hidden))
    }

    pub fn kind_at(&self, coin: &[Order], s: i64, buy: bool) -> Kind {
        let file = self.hours.contains(&((s + 1100).div_euclid(HOUR)));
        let q = self.any.partition_point(|&t| t < s);
        let alive = q > 0 && self.any[q - 1] >= s - 60_000;
        kind(near(coin, s), s, buy, file, alive)
    }
}
