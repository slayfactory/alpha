//! `book warm` (TK-1125, `kb/task/TK-1125/new-days-ready.md`): store files built from the vendor's changes alone, for the books of days
//! whose hour files hold no snapshot (before 15 September 2026, TK-930). The book of a window is what the changes since `--warm-min`
//! before the window's start say: a level not changed since is not in it, and the vendor's snapshot rows are left out. The files are the
//! store's own (`store::encode`), so `book walk --stored-only` and `book quotes` read them unchanged. A window starts at
//! `--before-ms` before an asked moment and ends `--after-ms` after it; only the windows are kept. A raw hour lives in memory only.
//!
//! `--tardis` builds the same windows from Tardis `incremental_book_L2` day files (a full book, from each file's own snapshot): the
//! independent book both are held against.

use anyhow::{bail, ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use super::fetch::{Client, Fetched};
use super::hour::{self, decimal, Dec, Level, Message, Table};
use super::{quotes, store, tsv, HOUR_MS};

/// Windows closer than this are one window.
const JOIN_MS: i64 = 5_000;
const TRIES: u32 = 3;
const PAUSE: Duration = Duration::from_secs(2);

#[derive(clap::Args, Debug)]
pub struct Args {
    /// `coin <tab> ms`: the moments the books are asked at (several files are read as one)
    #[arg(long, num_args = 1.., required = true)]
    pub list: Vec<PathBuf>,
    #[arg(long)]
    pub store: PathBuf,
    /// a level not changed in this many minutes before a window's start is not in its book
    #[arg(long, default_value_t = 90)]
    pub warm_min: u32,
    #[arg(long, default_value_t = 100)]
    pub before_ms: i64,
    #[arg(long, default_value_t = 2_000)]
    pub after_ms: i64,
    #[arg(long, default_value_t = 16)]
    pub threads: usize,
    /// Tardis `incremental_book_L2-<COIN>-<day>.csv.gz` files in place of the vendor's hours
    #[arg(long, num_args = 1..)]
    pub tardis: Vec<PathBuf>,
    /// write `list <tab> coin <tab> ms` of the asked moments whose window stands on a warm-up with a break
    #[arg(long)]
    pub broken: Option<PathBuf>,
}

/// The windows of one coin's moments, hour by hour.
pub fn windows(moments: &BTreeSet<i64>, before: i64, after: i64) -> BTreeMap<i64, Vec<(i64, i64)>> {
    let mut spans: Vec<(i64, i64)> = Vec::new();
    for &m in moments {
        let (lo, hi) = (m - before, m + after);
        match spans.last_mut() {
            Some(last) if lo <= last.1 + JOIN_MS => last.1 = last.1.max(hi),
            _ => spans.push((lo, hi)),
        }
    }
    let mut out: BTreeMap<i64, Vec<(i64, i64)>> = BTreeMap::new();
    for (lo, hi) in spans {
        for h in lo.div_euclid(HOUR_MS)..=hi.div_euclid(HOUR_MS) {
            let start = h * HOUR_MS;
            out.entry(h)
                .or_default()
                .push((lo.max(start), hi.min(start + HOUR_MS - 1)));
        }
    }
    out
}

/// A level at rest: price, size, the time of its last change.
type Resting = (Dec, Dec, i64);

/// The book as the messages so far leave it: per side and price the size and the time of the last change.
#[derive(Default)]
pub struct State {
    levels: HashMap<(bool, Dec), (Dec, i64)>,
    /// time of the last message (the running maximum of the messages' own)
    t: i64,
    /// its final update id
    u: i64,
    /// time of the last break of the chain of updates
    broke: Option<i64>,
    /// a message has been seen
    any: bool,
}

/// One message of the diff stream.
pub struct Msg<'a> {
    pub tx: i64,
    pub u: i64,
    pub pu: i64,
    /// a snapshot that replaces the book (Tardis only: the vendor's are left out)
    pub clear: bool,
    pub rows: &'a [Level],
}

impl State {
    fn apply(&mut self, m: &Msg<'_>) {
        let t = if self.any { self.t.max(m.tx) } else { m.tx };
        if self.any && !m.clear && m.pu >= 0 && m.pu != self.u {
            self.broke = Some(t);
        }
        if m.clear {
            self.levels.clear();
        }
        for r in m.rows {
            let key = (
                r.bid,
                Dec {
                    m: r.price,
                    dp: r.price_dp,
                },
            );
            if r.qty == 0 {
                self.levels.remove(&key);
            } else {
                let q = Dec {
                    m: r.qty,
                    dp: r.qty_dp,
                };
                self.levels.insert(key, (q, t));
            }
        }
        (self.t, self.u, self.any) = (t, m.u, true);
    }

    /// Drops what no later window can see.
    fn prune(&mut self, since: i64) {
        self.levels.retain(|_, v| v.1 >= since);
    }

    /// The levels changed at `since` or later, in price order, and how many of them were dropped as crossed. A change the vendor did not
    /// hear (a break of the update numbers) leaves a level that is gone: the book is then crossed. While the best bid stands at or over
    /// the best ask, the one of the two changed longer ago is dropped (both when changed at one time). Only a warm book is mended so: a
    /// book from a snapshot (`since` = `i64::MIN`) is left as it is.
    fn book(&self, since: i64) -> (Vec<Level>, usize) {
        let mut bids: Vec<Resting> = Vec::new();
        let mut asks: Vec<Resting> = Vec::new();
        for (&(bid, p), &(q, t)) in &self.levels {
            if t >= since {
                if bid { &mut bids } else { &mut asks }.push((p, q, t));
            }
        }
        asks.sort_by(|a, b| price_cmp(a.0, b.0));
        bids.sort_by(|a, b| price_cmp(b.0, a.0));
        let (mut i, mut k) = (0, 0);
        let warm = since > i64::MIN;
        while let (true, Some(b), Some(a)) = (warm, bids.get(i), asks.get(k)) {
            if price_cmp(b.0, a.0).is_lt() {
                break;
            }
            i += usize::from(b.2 <= a.2);
            k += usize::from(a.2 <= b.2);
        }
        let level = |bid: bool| {
            move |&(p, q, _): &Resting| Level {
                price: p.m,
                price_dp: p.dp,
                qty: q.m,
                qty_dp: q.dp,
                bid,
            }
        };
        let mut out: Vec<Level> = asks.iter().skip(k).map(level(false)).collect();
        out.extend(bids.iter().skip(i).map(level(true)));
        out.sort_by_key(|l| (l.bid, l.price_dp, l.price));
        (out, i + k)
    }
}

fn price_cmp(a: Dec, b: Dec) -> std::cmp::Ordering {
    let dp = a.dp.max(b.dp);
    let at = |x: Dec| u128::from(x.m) * 10u128.pow(u32::from(dp - x.dp));
    at(a).cmp(&at(b))
}

/// What a window stands on: a break of the update numbers inside its warm-up, and the levels dropped as crossed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub lo: i64,
    pub hi: i64,
    pub broke: bool,
    pub dropped: usize,
}

/// The marks of a store file, beside it: `lo <tab> hi <tab> broke <tab> dropped`.
fn marks_path(file: &Path) -> PathBuf {
    file.with_extension("warm")
}

fn marks_text(marks: &[Mark]) -> String {
    let mut out = String::new();
    for m in marks {
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}",
            m.lo,
            m.hi,
            u8::from(m.broke),
            m.dropped
        );
    }
    out
}

fn read_marks(path: &Path) -> Result<Vec<Mark>> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    text.lines()
        .map(|l| {
            let mut f = l.split('\t');
            let mut next = || f.next().context("a mark of four columns");
            Ok(Mark {
                lo: next()?.parse()?,
                hi: next()?.parse()?,
                broke: next()? == "1",
                dropped: next()?.parse()?,
            })
        })
        .collect()
}

/// One hour's file in the making: each window starts from a snapshot of the warm book, then holds the window's messages.
pub struct Hour {
    cover: Vec<(i64, i64)>,
    next: usize,
    open: bool,
    table: Table,
    /// time and update id of the last message in the table
    last: Option<(i64, i64)>,
    /// `None` = the whole book (Tardis)
    warm_ms: Option<i64>,
    /// the windows started so far
    marks: Vec<Mark>,
}

impl Hour {
    pub fn new(cover: Vec<(i64, i64)>, warm_ms: Option<i64>) -> Self {
        Self {
            cover,
            next: 0,
            open: false,
            table: Table::default(),
            last: None,
            warm_ms,
            marks: Vec::new(),
        }
    }

    fn message(&mut self, tx: i64, u: i64, pu: i64, snap: bool) {
        self.table.messages.push(Message {
            tx,
            u,
            pu,
            snap,
            end: self.table.levels.len(),
        });
        self.last = Some((tx, u));
    }

    /// The warm book at the start of the window in hand, as one snapshot message.
    fn snapshot(&mut self, state: &State, lo: i64, hi: i64) {
        // an empty update between two snapshots: the second one clears the book again
        if let Some((tx, u)) = self.last {
            self.message(tx, u, u, false);
        }
        let since = self.warm_ms.map_or(i64::MIN, |w| lo - w);
        let (book, dropped) = state.book(since);
        self.marks.push(Mark {
            lo,
            hi,
            broke: self.warm_ms.is_some() && state.broke.is_some_and(|b| b >= since),
            dropped,
        });
        self.table.levels.extend(book);
        let floor = self.last.map_or(i64::MIN, |l| l.0 + 1);
        let at = if state.any { state.t } else { lo };
        self.message(at.max(floor).min(lo), state.u, -1, true);
        self.open = true;
    }

    /// The windows that end before `t`.
    fn pass(&mut self, state: &State, t: i64) {
        while let Some(&(lo, hi)) = self.cover.get(self.next) {
            if hi >= t {
                break;
            }
            if !self.open {
                self.snapshot(state, lo, hi);
            }
            self.next += 1;
            self.open = false;
        }
    }

    /// One message of this hour: into the window it falls in, then onto the book.
    pub fn feed(&mut self, state: &mut State, m: &Msg<'_>) {
        let t = if state.any { state.t.max(m.tx) } else { m.tx };
        self.pass(state, t);
        if let Some(&(lo, hi)) = self.cover.get(self.next) {
            if t > lo {
                if !self.open {
                    self.snapshot(state, lo, hi);
                }
                self.table.levels.extend_from_slice(m.rows);
                self.message(t, m.u, m.pu, false);
            }
        }
        state.apply(m);
    }

    /// The store file's bytes: the windows left start from the book as it stands.
    pub fn finish(mut self, state: &State, vendor_bytes: usize) -> Result<(Vec<u8>, Vec<Mark>)> {
        self.pass(state, i64::MAX);
        if let Some(&(lo, hi)) = self.cover.get(self.next) {
            if !self.open {
                self.snapshot(state, lo, hi);
            }
        }
        let bytes = store::encode(&self.table, vendor_bytes, &self.cover)?;
        Ok((bytes, self.marks))
    }
}

/// The vendor's messages of one raw hour, its snapshots left out.
fn feed_raw(table: &Table, state: &mut State, mut into: Option<&mut Hour>) -> Result<()> {
    let mut start = 0;
    for m in &table.messages {
        let rows = table.levels.get(start..m.end).context("a message's rows")?;
        start = m.end;
        if m.snap {
            continue;
        }
        let msg = Msg {
            tx: m.tx,
            u: m.u,
            pu: m.pu,
            clear: false,
            rows,
        };
        match into.as_deref_mut() {
            Some(h) => h.feed(state, &msg),
            None => state.apply(&msg),
        }
    }
    Ok(())
}

#[derive(Default)]
struct Totals {
    built: AtomicUsize,
    kept: AtomicUsize,
    fetched: AtomicUsize,
    down: AtomicU64,
    stored: AtomicU64,
    windows: AtomicUsize,
    missing: AtomicUsize,
    warm_missing: AtomicUsize,
}

fn add(a: &AtomicUsize, n: usize) {
    a.fetch_add(n, Ordering::Relaxed);
}

fn bytes(a: &AtomicU64, n: usize) {
    a.fetch_add(u64::try_from(n).unwrap_or(0), Ordering::Relaxed);
}

/// The raw hour from the vendor, `None` when it has no file.
fn raw_hour(
    client: &Client,
    coin: &str,
    hour: i64,
    sum: &Totals,
) -> Result<Option<(Table, usize)>> {
    let mut last = None;
    for k in 0..TRIES {
        if k > 0 {
            std::thread::sleep(PAUSE * k);
        }
        match client.hour(coin, hour).and_then(|got| match got {
            Fetched::Missing => Ok(None),
            Fetched::File(raw) => Ok(Some((hour::rows(&raw)?, raw.len()))),
        }) {
            Ok(got) => {
                if let Some((_, n)) = &got {
                    add(&sum.fetched, 1);
                    bytes(&sum.down, *n);
                }
                return Ok(got);
            }
            Err(e) => last = Some(e),
        }
    }
    match last {
        Some(e) => Err(e.context(format!("{coin} hour {hour}"))),
        None => bail!("{coin} hour {hour}: not tried"),
    }
}

/// One coin's windows from the vendor's changes, hour by hour; the state runs on while the hours follow each other.
fn coin_warm(
    client: &Client,
    a: &Args,
    coin: &str,
    wanted: &BTreeMap<i64, Vec<(i64, i64)>>,
    sum: &Totals,
) -> Result<()> {
    let warm_ms = i64::from(a.warm_min) * 60_000;
    let mut state = State::default();
    // the last raw hour the state has taken in
    let mut done: Option<i64> = None;
    for (&h, spans) in wanted {
        let path = store::path(&a.store, coin, h)?;
        let mut cover = spans.clone();
        if path.exists() && marks_path(&path).exists() {
            let had = store::Stored::open(&path)?.cover;
            if cover
                .iter()
                .all(|&(lo, hi)| had.iter().any(|&(a, b)| a <= lo && hi <= b))
            {
                add(&sum.kept, 1);
                continue;
            }
            cover.extend(had);
            cover = store::join(cover);
        }
        let first_lo = cover.first().context("an hour without a window")?.0;
        let start = (first_lo - warm_ms).div_euclid(HOUR_MS);
        if done.is_none_or(|d| d + 1 < start) {
            state = State::default();
            done = Some(start - 1);
        }
        for r in done.map_or(start, |d| d + 1)..h {
            match raw_hour(client, coin, r, sum)? {
                Some((table, _)) => feed_raw(&table, &mut state, None)?,
                None => add(&sum.warm_missing, 1),
            }
        }
        state.prune(first_lo - warm_ms);
        done = Some(h);
        let Some((table, vendor)) = raw_hour(client, coin, h, sum)? else {
            store::write(&store::missing_path(&path), b"")?;
            add(&sum.missing, 1);
            continue;
        };
        add(&sum.windows, cover.len());
        let mut out = Hour::new(cover, Some(warm_ms));
        feed_raw(&table, &mut state, Some(&mut out))?;
        let (file, marks) = out.finish(&state, vendor)?;
        store::write(&path, &file)?;
        store::write(&marks_path(&path), marks_text(&marks).as_bytes())?;
        add(&sum.built, 1);
        bytes(&sum.stored, file.len());
    }
    Ok(())
}

/// `<kind>-<COIN>-<day>.csv.gz` -> (coin, day since 1970).
fn tardis_name(path: &Path) -> Result<(String, i64)> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .context("a file name")?;
    let stem = name.strip_suffix(".csv.gz").context("not a .csv.gz")?;
    let mut parts = stem.rsplitn(3, '-');
    let day = parts.next().context("no day")?.parse()?;
    let coin = parts.next().context("no coin")?;
    Ok((coin.to_string(), day))
}

/// One Tardis day file into the windows of its coin's hours.
fn tardis_day(
    a: &Args,
    path: &Path,
    wanted: &BTreeMap<i64, Vec<(i64, i64)>>,
    coin: &str,
    day: i64,
    sum: &Totals,
) -> Result<()> {
    let mut hours: Vec<(i64, Option<Hour>)> = wanted
        .range(day * 24..(day + 1) * 24)
        .map(|(&h, spans)| (h, Some(Hour::new(spans.clone(), None))))
        .collect();
    if hours.is_empty() {
        return Ok(());
    }
    let file = std::fs::File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut lines = BufReader::new(flate2::read::MultiGzDecoder::new(file)).lines();
    let head = lines.next().context("an empty file")??;
    let names: Vec<&str> = head.trim_end().split(',').collect();
    let at = |want: &str| {
        names
            .iter()
            .position(|n| *n == want)
            .with_context(|| format!("no column {want}"))
    };
    let (it, is, id, ip, iq) = (
        at("timestamp")?,
        at("is_snapshot")?,
        at("side")?,
        at("price")?,
        at("amount")?,
    );
    let mut state = State::default();
    let mut k = 0usize;
    let mut rows: Vec<Level> = Vec::new();
    // time, snapshot and number of the message in hand
    let mut cur: Option<(i64, bool)> = None;
    let mut was_snap = false;
    let mut u = 0i64;
    let mut flush =
        |t: i64, snap: bool, rows: &[Level], state: &mut State, k: &mut usize| -> Result<()> {
            let msg = Msg {
                tx: t,
                u: u + 1,
                pu: u,
                clear: snap && !was_snap,
                rows,
            };
            (u, was_snap) = (u + 1, snap);
            let h = t.div_euclid(HOUR_MS);
            while let Some((hh, out)) = hours.get_mut(*k) {
                if *hh >= h {
                    break;
                }
                if let Some(out) = out.take() {
                    write_tardis(a, coin, *hh, out, state, sum)?;
                }
                *k += 1;
            }
            match hours.get_mut(*k) {
                Some((hh, Some(out))) if *hh == h => out.feed(state, &msg),
                _ => state.apply(&msg),
            }
            Ok(())
        };
    for line in lines {
        let line = line?;
        let f: Vec<&str> = line.trim_end().split(',').collect();
        let get = |i: usize| f.get(i).copied().context("a short line");
        let t = get(it)?.parse::<i64>()?.div_euclid(1_000);
        let snap = get(is)? == "true";
        if cur.is_some_and(|c| c != (t, snap)) {
            let (ct, cs) = cur.context("no message")?;
            flush(ct, cs, &rows, &mut state, &mut k)?;
            rows.clear();
        }
        cur = Some((t, snap));
        let (p, q) = (decimal(get(ip)?.as_bytes())?, decimal(get(iq)?.as_bytes())?);
        rows.push(Level {
            price: p.m,
            price_dp: p.dp,
            qty: q.m,
            qty_dp: q.dp,
            bid: get(id)? == "bid",
        });
    }
    if let Some((t, snap)) = cur {
        flush(t, snap, &rows, &mut state, &mut k)?;
    }
    for (h, out) in hours.iter_mut().skip(k) {
        if let Some(out) = out.take() {
            write_tardis(a, coin, *h, out, &state, sum)?;
        }
    }
    Ok(())
}

fn write_tardis(
    a: &Args,
    coin: &str,
    h: i64,
    out: Hour,
    state: &State,
    sum: &Totals,
) -> Result<()> {
    add(&sum.windows, out.cover.len());
    let (file, marks) = out.finish(state, 0)?;
    let path = store::path(&a.store, coin, h)?;
    store::write(&path, &file)?;
    store::write(&marks_path(&path), marks_text(&marks).as_bytes())?;
    add(&sum.built, 1);
    bytes(&sum.stored, file.len());
    Ok(())
}

/// `f` over `n` items on `threads` threads; the first error wins.
fn each(threads: usize, n: usize, f: impl Fn(usize) -> Result<()> + Sync) -> Result<()> {
    let next = AtomicUsize::new(0);
    let failed: Mutex<Vec<anyhow::Error>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads.clamp(1, n.max(1)) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                if let Err(e) = f(i) {
                    eprintln!("book warm: {e:#}");
                    if let Ok(mut v) = failed.lock() {
                        v.push(e);
                    }
                }
            });
        }
    });
    let failed = failed.into_inner().unwrap_or_default();
    let count = failed.len();
    match failed.into_iter().next() {
        Some(e) => Err(e.context(format!("{count} jobs failed"))),
        None => Ok(()),
    }
}

/// Per coin, per hour: the spans of it that are asked.
type Wanted = BTreeMap<String, BTreeMap<i64, Vec<(i64, i64)>>>;

/// A book's hour is prices: an hour of a day nobody has opened is refused, as the tape's is (`--tape-from`, `--owner-word`).
fn closed(wanted: &Wanted, first: i64) -> Result<()> {
    let early = wanted
        .values()
        .filter_map(|hours| hours.keys().next())
        .any(|&h| h.div_euclid(24) < first);
    ensure!(
        !early,
        "books of days before the first readable one: the owner's word opens them"
    );
    Ok(())
}

pub fn run(a: &Args) -> Result<()> {
    ensure!(a.before_ms >= 0 && a.after_ms >= 0, "a window of no length");
    let start = std::time::Instant::now();
    let mut moments: BTreeMap<String, BTreeSet<i64>> = BTreeMap::new();
    for list in &a.list {
        for job in quotes::read_list(list)? {
            moments.entry(job.coin).or_default().extend(job.queries);
        }
    }
    let wanted: BTreeMap<String, BTreeMap<i64, Vec<(i64, i64)>>> = moments
        .iter()
        .map(|(c, m)| (c.clone(), windows(m, a.before_ms, a.after_ms)))
        .collect();
    closed(&wanted, crate::wickentry::tape::first_readable_day())?;
    let sum = Totals::default();
    if a.tardis.is_empty() {
        let client = Client::from_env()?;
        // the coins with the most hours first
        let mut coins: Vec<_> = wanted.iter().collect();
        coins.sort_by_key(|c| std::cmp::Reverse(c.1.len()));
        each(a.threads, coins.len(), |i| {
            coins
                .get(i)
                .map_or(Ok(()), |(coin, w)| coin_warm(&client, a, coin, w, &sum))
        })?;
    } else {
        each(a.threads, a.tardis.len(), |i| {
            let path = a.tardis.get(i).context("a file")?;
            let (coin, day) = tardis_name(path)?;
            match wanted.get(&coin) {
                Some(w) => tardis_day(a, path, w, &coin, day, &sum),
                None => Ok(()),
            }
        })?;
    }
    let n = |v: &AtomicUsize| v.load(Ordering::Relaxed);
    let mb = |v: &AtomicU64| v.load(Ordering::Relaxed) / 1_000_000;
    let asked: usize = wanted.values().map(BTreeMap::len).sum();
    let mut all: HashMap<(String, i64), Vec<Mark>> = HashMap::new();
    for (coin, hours) in &wanted {
        for &h in hours.keys() {
            let path = marks_path(&store::path(&a.store, coin, h)?);
            if path.exists() {
                all.insert((coin.clone(), h), read_marks(&path)?);
            }
        }
    }
    let broken = all.values().flatten().filter(|m| m.broke).count();
    let uncrossed = all.values().flatten().filter(|m| m.dropped > 0).count();
    let dropped: usize = all.values().flatten().map(|m| m.dropped).sum();
    println!(
        "coin_hours_asked\t{asked}\nbuilt\t{}\nalready_there\t{}\nwithout_a_vendor_file\t{}\nraw_hours_fetched\t{}\nwarm_up_hours_without_a_file\t{}\nwindows\t{}\nwindows_with_a_chain_break_in_the_warm_up\t{broken}\nwindows_uncrossed\t{uncrossed}\nlevels_dropped_as_crossed\t{dropped}\ndown_mb\t{}\nkept_mb\t{}\nwall_s\t{}",
        n(&sum.built),
        n(&sum.kept),
        n(&sum.missing),
        n(&sum.fetched),
        n(&sum.warm_missing),
        n(&sum.windows),
        mb(&sum.down),
        mb(&sum.stored),
        start.elapsed().as_secs()
    );
    let mut broke_at = String::from("list\tcoin\tms\n");
    for list in &a.list {
        let name = list.file_stem().and_then(|x| x.to_str()).unwrap_or("list");
        let (mut moments, mut on_break, mut on_mended) = (0, 0, 0);
        for job in quotes::read_list(list)? {
            for ms in job.queries {
                let mark = all
                    .get(&(job.coin.clone(), ms.div_euclid(HOUR_MS)))
                    .and_then(|v| v.iter().find(|m| m.lo <= ms && ms <= m.hi));
                moments += 1;
                if mark.is_some_and(|m| m.broke) {
                    on_break += 1;
                    let _ = writeln!(broke_at, "{name}\t{}\t{ms}", job.coin);
                }
                on_mended += usize::from(mark.is_some_and(|m| m.dropped > 0));
            }
        }
        println!("{name}\t{moments}\n{name}_on_a_broken_warm_up\t{on_break}\n{name}_on_an_uncrossed_book\t{on_mended}");
    }
    if let Some(path) = &a.broken {
        std::fs::write(path, broke_at).with_context(|| path.display().to_string())?;
    }
    Ok(())
}

#[derive(clap::Args, Debug)]
pub struct DiffArgs {
    /// `lots.tsv` of `book new-days --dump-lots`: the usual reading (the command left; a stored file)
    #[arg(long)]
    pub a: PathBuf,
    /// the same lots read the other way
    #[arg(long)]
    pub b: PathBuf,
    /// a third reading both are held against (the full book)
    #[arg(long)]
    pub refer: Option<PathBuf>,
    #[arg(long)]
    pub out: PathBuf,
}

/// cell, phase, coin, side, fill and blow
type LotKey = (u32, u32, String, i8, i64, i64);

#[derive(Clone, Copy)]
struct Row {
    fine: bool,
    walked: bool,
    usd: f64,
    bps: f64,
    near: f64,
}

/// The line between a deep book and a thin one (§ 3, word 2), $.
const DEEP_USD: f64 = 100_000.0;
const GRIDS: f64 = 4.0;

fn dump(path: &Path) -> Result<BTreeMap<LotKey, Row>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell", "phase", "coin", "sd", "t_in", "t_blow", "fine", "unknown", "usd", "bps",
            "near",
        ],
    )?;
    let mut out = BTreeMap::new();
    for line in lines {
        let line = line?;
        let [cell, phase, coin, sd, t_in, t_blow, fine, unknown, usd, bps, near] =
            tsv::fields(&line, &at)?;
        let key = (
            tsv::parse(cell)?,
            tsv::parse(phase)?,
            coin.to_string(),
            tsv::parse(sd)?,
            tsv::parse(t_in)?,
            tsv::parse(t_blow)?,
        );
        let row = Row {
            fine: fine == "1",
            walked: unknown == "0",
            usd: tsv::parse(usd)?,
            bps: tsv::parse(bps)?,
            near: tsv::parse(near)?,
        };
        ensure!(
            out.insert(key, row).is_none(),
            "a lot twice in {}",
            path.display()
        );
    }
    Ok(out)
}

/// The value `q` of 100 of the sorted values stand under or at.
fn at(sorted: &[f64], q: usize) -> f64 {
    let i = (sorted.len() * q).div_ceil(100).saturating_sub(1);
    sorted.get(i).copied().unwrap_or(f64::NAN)
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn spread(out: &mut String, set: &str, name: &str, mut v: Vec<f64>) {
    v.sort_by(f64::total_cmp);
    for (word, q) in [
        ("half", 50),
        ("90 of 100", 90),
        ("99 of 100", 99),
        ("worst", 100),
    ] {
        let _ = writeln!(out, "{set}\t{name}, {word}\t{}", at(&v, q));
    }
}

fn put(out: &mut String, set: &str, name: &str, value: f64) {
    let _ = writeln!(out, "{set}\t{name}\t{value}");
}

fn side(out: &mut String, set: &str, a: &[(&LotKey, Row)], b: &BTreeMap<LotKey, Row>) {
    let pairs: Vec<(Row, Row)> = a
        .iter()
        .filter_map(|(k, x)| b.get(*k).map(|y| (*x, *y)))
        .collect();
    put(out, set, "lots a grid, usual", count(a.len()) / GRIDS);
    put(out, set, "lots a grid in both", count(pairs.len()) / GRIDS);
    let walked: Vec<&(Row, Row)> = pairs.iter().filter(|p| p.0.walked && p.1.walked).collect();
    put(
        out,
        set,
        "walked in both, share",
        count(walked.len()) / count(pairs.len()),
    );
    put(
        out,
        set,
        "walked in the usual alone",
        count(pairs.iter().filter(|p| p.0.walked && !p.1.walked).count()),
    );
    put(
        out,
        set,
        "walked in the other alone",
        count(pairs.iter().filter(|p| !p.0.walked && p.1.walked).count()),
    );
    spread(
        out,
        set,
        "exit price apart, bps",
        walked.iter().map(|p| (p.1.bps - p.0.bps).abs()).collect(),
    );
    put(
        out,
        set,
        "$ a grid, usual",
        pairs.iter().map(|p| p.0.usd).sum::<f64>() / GRIDS,
    );
    put(
        out,
        set,
        "$ a grid, other",
        pairs.iter().map(|p| p.1.usd).sum::<f64>() / GRIDS,
    );
    let near: Vec<&(Row, Row)> = pairs
        .iter()
        .filter(|p| p.0.near.is_finite() && p.1.near.is_finite())
        .collect();
    put(out, set, "with a book in both", count(near.len()));
    put(
        out,
        set,
        "without a book in the other alone",
        count(
            pairs
                .iter()
                .filter(|p| p.0.near.is_finite() && !p.1.near.is_finite())
                .count(),
        ),
    );
    spread(
        out,
        set,
        "$ within 2 % apart, share of the usual",
        near.iter()
            .map(|p| (p.1.near - p.0.near).abs() / p.0.near.max(1.0))
            .collect(),
    );
    let cross = near
        .iter()
        .filter(|p| (p.0.near >= DEEP_USD) != (p.1.near >= DEEP_USD))
        .count();
    put(
        out,
        set,
        "change the side of 100 000 $, share",
        count(cross) / count(near.len()),
    );
}

fn against(
    out: &mut String,
    set: &str,
    a: &[(&LotKey, Row)],
    b: &BTreeMap<LotKey, Row>,
    r: &BTreeMap<LotKey, Row>,
) {
    let three: Vec<(Row, Row, Row)> = a
        .iter()
        .filter_map(|(k, x)| Some((*x, *b.get(*k)?, *r.get(*k)?)))
        .collect();
    let walked: Vec<&(Row, Row, Row)> = three
        .iter()
        .filter(|t| t.0.walked && t.1.walked && t.2.walked)
        .collect();
    put(
        out,
        set,
        "against the full book: lots walked in all three",
        count(walked.len()),
    );
    for (name, of) in [("usual", 0usize), ("other", 1)] {
        let pick = |t: &(Row, Row, Row)| if of == 0 { t.0 } else { t.1 };
        spread(
            out,
            set,
            &format!("{name} exit apart from the full book, bps"),
            walked
                .iter()
                .map(|t| (pick(t).bps - t.2.bps).abs())
                .collect(),
        );
        let near: Vec<(f64, f64)> = three
            .iter()
            .filter(|t| t.0.near.is_finite() && t.1.near.is_finite() && t.2.near.is_finite())
            .map(|t| (pick(t).near, t.2.near))
            .collect();
        spread(
            out,
            set,
            &format!("{name} $ within 2 % apart from the full book, share"),
            near.iter()
                .map(|(x, y)| (x - y).abs() / y.max(1.0))
                .collect(),
        );
        put(
            out,
            set,
            &format!("{name} side of 100 000 $ as the full book, share"),
            count(
                near.iter()
                    .filter(|(x, y)| (*x >= DEEP_USD) == (*y >= DEEP_USD))
                    .count(),
            ) / count(near.len()),
        );
        put(
            out,
            set,
            &format!("{name} $ a grid on the lots of all three"),
            three.iter().map(|t| pick(t).usd).sum::<f64>() / GRIDS,
        );
    }
    put(
        out,
        set,
        "full book $ a grid on the lots of all three",
        three.iter().map(|t| t.2.usd).sum::<f64>() / GRIDS,
    );
}

/// `book warm-diff`: lot by lot, every contract and the fine step.
pub fn diff(a: &DiffArgs) -> Result<()> {
    let (usual, other) = (dump(&a.a)?, dump(&a.b)?);
    let refer = a.refer.as_deref().map(dump).transpose()?;
    let mut out = String::from("set\tmeasure\tvalue\n");
    for (set, fine) in [("every", false), ("fine", true)] {
        let lots: Vec<(&LotKey, Row)> = usual
            .iter()
            .filter(|(_, r)| r.fine || !fine)
            .map(|(k, r)| (k, *r))
            .collect();
        side(&mut out, set, &lots, &other);
        if let Some(r) = &refer {
            against(&mut out, set, &lots, &other, r);
        }
    }
    std::fs::write(&a.out, &out).with_context(|| a.out.display().to_string())?;
    print!("{out}");
    Ok(())
}

#[cfg(test)]
#[path = "warm_tests.rs"]
mod tests;
