//! The book store: one file a coin-hour, written once from the vendor's file and read by mapping it (`<store>/<COIN>/<day>-<hh>.bk`).
//!
//! Nothing that `quotes` answers is lost: every price level, prices as integer ticks and quantities as integer lots (exact decimals), message
//! times, the snapshot clears and the chain breaks. The messages from the first snapshot on are cut into segments; a segment holds the full book
//! before its first message (the checkpoint) and the changes of its messages, each block zstd-compressed, so a moment is answered from the
//! segment that holds it. A file covers the whole hour or only windows of time (`cover`): messages outside them are not kept, the checkpoint
//! at a window's start carries their effect, and a moment outside them is not answered (the hour is then fetched again).
//!
//! Layout (little endian). Head: `TKBK`, version u16, price decimals u8, quantity decimals u8, tick u64, lot u64, file length u64, head crc u32,
//! head length u32, breaks u32, segments u32, has-snapshot u64, rows u64, vendor bytes u64, windows u64; then the break times (i64), the index (per segment:
//! first message time i64, offset u64, checkpoint bytes u32 / raw u32, delta bytes u32 / raw u32, crc u32, zero u32), the blocks.
//! Checkpoint: per side (bids, asks) `n`, then `n` × (tick - previous tick, lots), varints, ticks ascending. Delta: per message `ms after the
//! previous one`, `rows << 1 | clear`, then per row `zigzag(tick - previous) << 1 | bid`, `lots` (0 = the level is removed).

use anyhow::{bail, ensure, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasherDefault, Hasher};
use std::io::Write;
use std::iter::Peekable;
use std::path::{Path, PathBuf};

use super::hour::{Dec, Level, Table};
use super::{within, Answer, Book};

const MAGIC: &[u8; 4] = b"TKBK";
pub const VERSION: u16 = 2;
const HEAD: usize = 80;
const INDEX: usize = 48;
/// A segment closes at the next message once it holds this many rows and 4 rows for every level of its checkpoint.
const SEG_ROWS: usize = 8192;
const ZSTD_LEVEL: i32 = 1;
/// Every mantissa must be an exact `f64`.
const EXACT: u64 = 1 << 53;

/// The file of a coin-hour in the store.
pub fn path(store: &Path, coin: &str, hour: i64) -> Result<PathBuf> {
    let at = chrono::DateTime::from_timestamp_millis(hour * super::HOUR_MS)
        .context("hour out of range")?;
    ensure!(
        !coin.is_empty() && !coin.contains(['/', '\\']) && !coin.starts_with('.'),
        "not a coin name: {coin}"
    );
    Ok(store
        .join(coin)
        .join(format!("{}.bk", at.format("%Y-%m-%d-%H"))))
}

/// The whole hour.
pub const ALL: [(i64, i64); 1] = [(i64::MIN, i64::MAX)];

/// `spans` sorted and joined where they touch.
pub fn join(mut spans: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    spans.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::new();
    for (lo, hi) in spans {
        match out.last_mut() {
            Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
            _ => out.push((lo, hi)),
        }
    }
    out
}

pub fn covered(spans: &[(i64, i64)], t: i64) -> bool {
    let i = spans.partition_point(|s| s.0 <= t);
    i.checked_sub(1)
        .and_then(|i| spans.get(i))
        .is_some_and(|s| t <= s.1)
}

/// The marker of an hour the vendor does not have.
pub fn missing_path(file: &Path) -> PathBuf {
    file.with_extension("missing")
}

// ------------------------------------------------------------------------------------------------ encoding

#[derive(Default)]
struct Mul(u64);

impl Hasher for Mul {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(u64::from(b));
        }
    }
    fn write_u64(&mut self, i: u64) {
        self.0 = (self.0 ^ i)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .rotate_left(32);
    }
}

type Side = HashMap<u64, u64, BuildHasherDefault<Mul>>;

fn put(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push(u8::try_from(v & 0x7F).unwrap_or(0) | 0x80);
        v >>= 7;
    }
    out.push(u8::try_from(v).unwrap_or(0));
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// The mantissa of `d` at `dp` decimals.
fn scaled(d: Dec, dp: u8) -> Result<u64> {
    let m = 10u64
        .checked_pow(u32::from(dp - d.dp))
        .and_then(|k| d.m.checked_mul(k))
        .filter(|&m| m < EXACT)
        .context("a number too long to hold exactly")?;
    Ok(m)
}

fn checkpoint(out: &mut Vec<u8>, sides: &[Side; 2]) {
    for side in sides {
        let mut levels: Vec<(u64, u64)> = side.iter().map(|(&t, &q)| (t, q)).collect();
        levels.sort_unstable();
        put(out, u64::try_from(levels.len()).unwrap_or(0));
        let mut prev = 0;
        for (t, q) in levels {
            put(out, t - prev);
            put(out, q);
            prev = t;
        }
    }
}

struct Segment {
    /// the first moment it answers
    from: i64,
    /// time of the last message before it
    t_ck: i64,
    ck: Vec<u8>,
    delta: Vec<u8>,
    rows: usize,
    room: usize,
    t_last: i64,
    tick: u64,
}

struct Encoder<'a> {
    sides: [Side; 2],
    have: bool,
    cover: &'a [(i64, i64)],
    /// the window in hand
    window: usize,
    seg: Option<Segment>,
    done: Vec<Segment>,
    breaks: Vec<i64>,
}

impl Encoder<'_> {
    /// A segment that starts from the book as it stands.
    fn open(&self, from: i64, t_ck: i64) -> Segment {
        let mut ck = Vec::new();
        checkpoint(&mut ck, &self.sides);
        let levels: usize = self.sides.iter().map(HashMap::len).sum();
        Segment {
            from,
            t_ck,
            ck,
            delta: Vec::new(),
            rows: 0,
            room: SEG_ROWS.max(4 * levels),
            t_last: t_ck,
            tick: 0,
        }
    }

    /// Closes the windows that end before `t`; one that got no message keeps the book it starts with.
    fn pass_windows(&mut self, t: i64, last: i64) {
        while let Some(&(lo, hi)) = self.cover.get(self.window) {
            if hi >= t {
                break;
            }
            match self.seg.take() {
                Some(s) => self.done.push(s),
                None if self.have => self.done.push(self.open(lo.max(last), last)),
                None => {}
            }
            self.window += 1;
        }
    }

    /// One message at time `t` (`last` = the time of the message before it): into the segment of its window, then onto the book.
    fn message(&mut self, t: i64, last: Option<i64>, clear: bool, rows: &[(u64, u64, bool)]) {
        self.pass_windows(t, last.unwrap_or(t));
        let first = clear && !self.have;
        if clear {
            for s in &mut self.sides {
                s.clear();
            }
            self.have = true;
        }
        let window = self
            .cover
            .get(self.window)
            .filter(|w| t > w.0 || (first && t >= w.0));
        if let (true, Some(&(lo, _))) = (self.have, window) {
            if self.seg.as_ref().is_some_and(|s| s.rows >= s.room) {
                self.done.extend(self.seg.take());
                self.seg = Some(self.open(t, last.unwrap_or(t)));
            }
            let mut seg = self.seg.take().unwrap_or_else(|| {
                // the first segment of a window answers from the window's start, the first of the hour from the snapshot
                let before = last.filter(|_| !first).unwrap_or(t);
                self.open(lo.max(before), before)
            });
            put(&mut seg.delta, u64::try_from(t - seg.t_last).unwrap_or(0));
            put(
                &mut seg.delta,
                u64::try_from(rows.len()).unwrap_or(0) << 1 | u64::from(clear),
            );
            seg.t_last = t;
            seg.rows += rows.len();
            for &(tick, lots, bid) in rows {
                let zig = if tick >= seg.tick {
                    (tick - seg.tick) << 1
                } else {
                    ((seg.tick - tick) << 1) - 1
                };
                put(&mut seg.delta, zig << 1 | u64::from(bid));
                put(&mut seg.delta, lots);
                seg.tick = tick;
            }
            self.seg = Some(seg);
        }
        for &(tick, lots, bid) in rows {
            let [bids, asks] = &mut self.sides;
            let side = if bid { bids } else { asks };
            if lots > 0 {
                side.insert(tick, lots);
            } else {
                side.remove(&tick);
            }
        }
    }

    /// The windows left after the last message.
    fn finish(&mut self, last: i64) {
        self.pass_windows(i64::MAX, last);
        // a window that reaches the end of time is never passed
        match self.seg.take() {
            Some(s) => self.done.push(s),
            None => {
                let open_end = self.cover.get(self.window).filter(|_| self.have);
                if let Some(&(lo, _)) = open_end {
                    let s = self.open(lo.max(last), last);
                    self.done.push(s);
                }
            }
        }
    }
}

/// The store file of one hour's rows, keeping what answers the moments of `cover` (sorted, disjoint spans).
pub fn encode(table: &Table, vendor_bytes: usize, cover: &[(i64, i64)]) -> Result<Vec<u8>> {
    let (mut pdp, mut qdp) = (0, 0);
    for r in &table.levels {
        pdp = pdp.max(r.price_dp);
        qdp = qdp.max(r.qty_dp);
        ensure!(r.price > 0, "a price of 0");
    }
    ensure!(pdp <= 18 && qdp <= 18, "too many decimals");
    let price = |r: &Level| {
        scaled(
            Dec {
                m: r.price,
                dp: r.price_dp,
            },
            pdp,
        )
    };
    let qty = |r: &Level| {
        scaled(
            Dec {
                m: r.qty,
                dp: r.qty_dp,
            },
            qdp,
        )
    };
    let (mut tick, mut lot) = (0, 0);
    for r in &table.levels {
        let (p, q) = (price(r)?, qty(r)?);
        if tick == 0 || p % tick != 0 {
            tick = gcd(p, tick);
        }
        if q != 0 && (lot == 0 || q % lot != 0) {
            lot = gcd(q, lot);
        }
    }
    let (tick, lot) = (tick.max(1), lot.max(1));
    let mut e = Encoder {
        sides: [Side::default(), Side::default()],
        have: false,
        cover,
        window: 0,
        seg: None,
        done: Vec::new(),
        breaks: Vec::new(),
    };
    let mut buf = Vec::new();
    let mut start = 0;
    // time, update id, snapshot of the message before
    let mut last: Option<(i64, i64, bool)> = None;
    for m in &table.messages {
        let t = last.map_or(m.tx, |l| l.0.max(m.tx));
        if let Some((_, u, snap)) = last {
            let chained = m.pu == u || (snap && m.u >= u && m.pu <= u);
            if !m.snap && m.pu >= 0 && !chained {
                e.breaks.push(t);
            }
        }
        let clear = m.snap && !last.is_some_and(|l| l.2);
        buf.clear();
        for r in table.levels.get(start..m.end).context("a message's rows")? {
            buf.push((price(r)? / tick, qty(r)? / lot, r.bid));
        }
        e.message(t, last.map(|l| l.0), clear, &buf);
        start = m.end;
        last = Some((t, m.u, m.snap));
    }
    e.finish(last.map_or(0, |l| l.0));
    assemble(
        &e,
        [pdp, qdp],
        [tick, lot],
        table.levels.len(),
        vendor_bytes,
    )
}

fn assemble(
    e: &Encoder<'_>,
    dp: [u8; 2],
    units: [u64; 2],
    rows: usize,
    vendor_bytes: usize,
) -> Result<Vec<u8>> {
    let head_len = HEAD + 8 * e.breaks.len() + 16 * e.cover.len() + INDEX * e.done.len();
    let mut index = Vec::with_capacity(INDEX * e.done.len());
    let mut blocks = Vec::new();
    let mut zip = zstd::bulk::Compressor::new(ZSTD_LEVEL)?;
    for s in &e.done {
        let offset = head_len + blocks.len();
        let ck = zip.compress(&s.ck)?;
        let delta = zip.compress(&s.delta)?;
        let mut crc = crc32fast::Hasher::new();
        crc.update(&ck);
        crc.update(&delta);
        index.extend(s.from.to_le_bytes());
        index.extend(s.t_ck.to_le_bytes());
        index.extend(u64::try_from(offset)?.to_le_bytes());
        for n in [ck.len(), s.ck.len(), delta.len(), s.delta.len()] {
            index.extend(u32::try_from(n)?.to_le_bytes());
        }
        index.extend(crc.finalize().to_le_bytes());
        index.extend(0u32.to_le_bytes());
        blocks.extend(ck);
        blocks.extend(delta);
    }
    let mut out = Vec::with_capacity(head_len + blocks.len());
    out.extend(MAGIC);
    out.extend(VERSION.to_le_bytes());
    out.extend(dp);
    for u in units {
        out.extend(u.to_le_bytes());
    }
    out.extend(u64::try_from(head_len + blocks.len())?.to_le_bytes());
    out.extend(0u32.to_le_bytes());
    for n in [head_len, e.breaks.len(), e.done.len()] {
        out.extend(u32::try_from(n)?.to_le_bytes());
    }
    for n in [usize::from(e.have), rows, vendor_bytes, e.cover.len()] {
        out.extend(u64::try_from(n)?.to_le_bytes());
    }
    for t in &e.breaks {
        out.extend(t.to_le_bytes());
    }
    for (lo, hi) in e.cover {
        out.extend(lo.to_le_bytes());
        out.extend(hi.to_le_bytes());
    }
    out.extend(index);
    ensure!(out.len() == head_len, "head length");
    let crc = crc32fast::hash(&out).to_le_bytes();
    for (slot, b) in out.iter_mut().skip(32).zip(crc) {
        *slot = b;
    }
    out.extend(blocks);
    Ok(out)
}

/// Writes under a temporary name, then renames: a reader never sees a half-written file.
pub fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    let mut f = std::fs::File::create(&tmp).with_context(|| format!("create {}", tmp.display()))?;
    // no fsync: a file cut by a power loss fails the length and checksum tests, loudly
    f.write_all(bytes)?;
    drop(f);
    std::fs::rename(&tmp, path).with_context(|| format!("rename to {}", path.display()))?;
    Ok(())
}

// ------------------------------------------------------------------------------------------------ reading

/// The first `N` bytes of `b`, which moves past them.
fn take<const N: usize>(b: &mut &[u8]) -> Result<[u8; N]> {
    let (head, tail) = b.split_first_chunk::<N>().context("store file too short")?;
    *b = tail;
    Ok(*head)
}

#[inline]
fn get(b: &mut &[u8]) -> Result<u64> {
    // most numbers are one byte
    if let Some((&x, rest)) = b.split_first() {
        if x < 0x80 {
            *b = rest;
            return Ok(u64::from(x));
        }
    }
    get_long(b)
}

fn get_long(b: &mut &[u8]) -> Result<u64> {
    let mut v = 0u64;
    let mut shift = 0;
    loop {
        let [x] = take::<1>(b)?;
        v |= u64::from(x & 0x7F) << shift;
        if x < 0x80 {
            return Ok(v);
        }
        shift += 7;
        ensure!(shift < 64, "bad varint");
    }
}

fn usize_of(b: &mut &[u8]) -> Result<usize> {
    Ok(usize::try_from(u32::from_le_bytes(take(b)?))?)
}

fn float(v: u64) -> f64 {
    let hi = u32::try_from(v >> 32).unwrap_or(u32::MAX);
    let lo = u32::try_from(v & 0xFFFF_FFFF).unwrap_or(u32::MAX);
    f64::from(hi) * 4_294_967_296.0 + f64::from(lo)
}

struct Entry {
    from: i64,
    t_ck: i64,
    offset: usize,
    ck: usize,
    ck_raw: usize,
    delta: usize,
    delta_raw: usize,
    crc: u32,
}

/// Where the bytes of a store file are.
enum Bytes {
    Map(memmap2::Mmap),
    Memory(Vec<u8>),
}

impl std::ops::Deref for Bytes {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            Bytes::Map(m) => m,
            Bytes::Memory(v) => v,
        }
    }
}

/// An opened store file.
pub struct Stored {
    map: Bytes,
    tick: u64,
    lot: u64,
    price_unit: f64,
    qty_unit: f64,
    breaks: Vec<i64>,
    /// the spans of time whose moments the file answers
    pub cover: Vec<(i64, i64)>,
    index: Vec<Entry>,
    pub snapshot: bool,
    pub vendor_bytes: u64,
}

/// One price of one side asked at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelAsk {
    pub t: i64,
    pub price: f64,
    /// among the bids (where a buy rests)
    pub bid: bool,
}

/// One state of a side of the book, seen between two prices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// the stamp of its last message
    pub t: i64,
    /// $ resting at prices within the band, both ends
    pub usd: f64,
    /// the best price of that side; NaN when the side is empty
    pub best: f64,
}

/// The whole number of ticks of a price that is on the grid.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn whole_tick(ticks: f64) -> u64 {
    ticks.round().max(0.0) as u64
}

/// One side of the book at a segment: the checkpoint and the levels changed since (0 lots = removed).
#[derive(Default)]
struct Levels {
    base: Vec<(u64, u64)>,
    over: BTreeMap<u64, u64>,
}

/// Two sorted runs as one, the second one winning a tie; removed levels are left out.
struct Merged<A: Iterator<Item = (u64, u64)>, B: Iterator<Item = (u64, u64)>> {
    base: Peekable<A>,
    over: Peekable<B>,
    descending: bool,
}

impl<A: Iterator<Item = (u64, u64)>, B: Iterator<Item = (u64, u64)>> Iterator for Merged<A, B> {
    type Item = (u64, u64);

    fn next(&mut self) -> Option<(u64, u64)> {
        loop {
            let level = match (self.base.peek(), self.over.peek()) {
                (Some(&(a, _)), Some(&(b, _))) if a == b => {
                    self.base.next();
                    self.over.next()
                }
                (Some(&(a, _)), Some(&(b, _))) => {
                    if (a > b) == self.descending {
                        self.base.next()
                    } else {
                        self.over.next()
                    }
                }
                (Some(_), None) => self.base.next(),
                (None, _) => self.over.next(),
            }?;
            if level.1 > 0 {
                return Some(level);
            }
        }
    }
}

/// The replay inside one segment.
struct Cursor {
    segment: usize,
    bids: Levels,
    asks: Levels,
    delta: Vec<u8>,
    at: usize,
    tick: u64,
    /// time of the last applied message
    t: i64,
}

impl Stored {
    pub fn open(path: &Path) -> Result<Self> {
        Self::map(path).with_context(|| format!("store file {}", path.display()))
    }

    fn map(path: &Path) -> Result<Self> {
        let file = std::fs::File::open(path)?;
        // SAFETY: a store file is written under another name and renamed, it is never changed in place
        let map = unsafe { memmap2::Mmap::map(&file)? };
        Self::parse(Bytes::Map(map))
    }

    /// The bytes of a store file that never went to the disk (`book walk --discard`).
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        Self::parse(Bytes::Memory(bytes))
    }

    fn parse(map: Bytes) -> Result<Self> {
        let all: &[u8] = &map;
        let mut b = all;
        ensure!(&take::<4>(&mut b)? == MAGIC, "not a store file");
        let version = u16::from_le_bytes(take(&mut b)?);
        ensure!(
            version == VERSION,
            "version {version}, this binary reads {VERSION}"
        );
        let [pdp] = take::<1>(&mut b)?;
        let [qdp] = take::<1>(&mut b)?;
        let tick = u64::from_le_bytes(take(&mut b)?);
        let lot = u64::from_le_bytes(take(&mut b)?);
        let len = u64::from_le_bytes(take(&mut b)?);
        ensure!(
            len == u64::try_from(all.len())?,
            "{} bytes, the head says {len}: half written",
            all.len()
        );
        let crc = u32::from_le_bytes(take(&mut b)?);
        let head_len = usize_of(&mut b)?;
        let breaks = usize_of(&mut b)?;
        let segments = usize_of(&mut b)?;
        let snapshot = u64::from_le_bytes(take(&mut b)?) != 0;
        let _rows = u64::from_le_bytes(take(&mut b)?);
        let vendor_bytes = u64::from_le_bytes(take(&mut b)?);
        let windows = u64::from_le_bytes(take(&mut b)?);
        let head = all.get(..head_len).context("store file too short")?;
        let mut sum = crc32fast::Hasher::new();
        sum.update(head.get(..32).context("head")?);
        sum.update(&[0; 4]);
        sum.update(head.get(36..).context("head")?);
        ensure!(sum.finalize() == crc, "head checksum");
        let breaks = (0..breaks)
            .map(|_| Ok(i64::from_le_bytes(take(&mut b)?)))
            .collect::<Result<_>>()?;
        let cover = (0..windows)
            .map(|_| {
                let lo = i64::from_le_bytes(take(&mut b)?);
                Ok((lo, i64::from_le_bytes(take(&mut b)?)))
            })
            .collect::<Result<_>>()?;
        let index = (0..segments)
            .map(|_| {
                let from = i64::from_le_bytes(take(&mut b)?);
                let t_ck = i64::from_le_bytes(take(&mut b)?);
                let offset = usize::try_from(u64::from_le_bytes(take(&mut b)?))?;
                let entry = Entry {
                    from,
                    t_ck,
                    offset,
                    ck: usize_of(&mut b)?,
                    ck_raw: usize_of(&mut b)?,
                    delta: usize_of(&mut b)?,
                    delta_raw: usize_of(&mut b)?,
                    crc: u32::from_le_bytes(take(&mut b)?),
                };
                take::<4>(&mut b)?;
                Ok(entry)
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            map,
            tick,
            lot,
            price_unit: float(10u64.pow(u32::from(pdp.min(18)))),
            qty_unit: float(10u64.pow(u32::from(qdp.min(18)))),
            breaks,
            cover,
            index,
            snapshot,
            vendor_bytes,
        })
    }

    pub fn breaks(&self) -> u32 {
        u32::try_from(self.breaks.len()).unwrap_or(u32::MAX)
    }

    fn load(&self, segment: usize, zip: &mut zstd::bulk::Decompressor<'_>) -> Result<Cursor> {
        let e = self.index.get(segment).context("segment")?;
        let ck = self
            .map
            .get(e.offset..e.offset + e.ck)
            .context("segment out of the file")?;
        let delta = self
            .map
            .get(e.offset + e.ck..e.offset + e.ck + e.delta)
            .context("segment out of the file")?;
        let mut crc = crc32fast::Hasher::new();
        crc.update(ck);
        crc.update(delta);
        ensure!(crc.finalize() == e.crc, "segment {segment}: checksum");
        let ck = zip.decompress(ck, e.ck_raw)?;
        let mut b = ck.as_slice();
        let mut side = || -> Result<Levels> {
            let n = usize::try_from(get(&mut b)?)?;
            let mut base = Vec::with_capacity(n);
            let mut tick = 0;
            for _ in 0..n {
                tick += get(&mut b)?;
                base.push((tick, get(&mut b)?));
            }
            Ok(Levels {
                base,
                over: BTreeMap::new(),
            })
        };
        Ok(Cursor {
            segment,
            bids: side()?,
            asks: side()?,
            delta: zip.decompress(delta, e.delta_raw)?,
            at: 0,
            tick: 0,
            t: e.t_ck,
        })
    }

    /// Applies the messages of the segment up to time `q`.
    fn advance(c: &mut Cursor, q: i64) -> Result<()> {
        let mut b = c.delta.get(c.at..).context("delta")?;
        while !b.is_empty() {
            let mut next = b;
            let t = c.t + i64::try_from(get(&mut next)?)?;
            if t > q {
                break;
            }
            let head = get(&mut next)?;
            if head & 1 == 1 {
                c.bids = Levels::default();
                c.asks = Levels::default();
            }
            for _ in 0..head >> 1 {
                let key = get(&mut next)?;
                let zig = key >> 1;
                c.tick = if zig & 1 == 0 {
                    c.tick + (zig >> 1)
                } else {
                    c.tick - (zig >> 1) - 1
                };
                let lots = get(&mut next)?;
                let side = if key & 1 == 1 {
                    &mut c.bids
                } else {
                    &mut c.asks
                };
                side.over.insert(c.tick, lots);
            }
            c.t = t;
            b = next;
        }
        c.at = c.delta.len() - b.len();
        Ok(())
    }

    fn book(&self, c: &Cursor, q: i64) -> Option<Book> {
        let price = |tick: u64| float(tick * self.tick) / self.price_unit;
        let real = |(tick, lots): (u64, u64)| (price(tick), float(lots * self.lot) / self.qty_unit);
        let bids = || Merged {
            base: c.bids.base.iter().rev().copied().peekable(),
            over: c.bids.over.iter().rev().map(|(&t, &q)| (t, q)).peekable(),
            descending: true,
        };
        let asks = || Merged {
            base: c.asks.base.iter().copied().peekable(),
            over: c.asks.over.iter().map(|(&t, &q)| (t, q)).peekable(),
            descending: false,
        };
        let bid = price(bids().next()?.0);
        let ask = price(asks().next()?.0);
        let b = within(bids().map(real), |p, x| {
            p >= bid * (1.0 - x) * (1.0 - 1e-12)
        });
        let a = within(asks().map(real), |p, x| {
            p <= ask * (1.0 + x) * (1.0 + 1e-12)
        });
        let breaks = self.breaks.partition_point(|&t| t <= q);
        let last = breaks.checked_sub(1).and_then(|i| self.breaks.get(i));
        Some(Book {
            bid,
            ask,
            age: q - c.t,
            sgap: last.map_or(-1, |t| q - t),
            b,
            a,
        })
    }

    /// The $ resting at exactly the asked price, one answer an ask: `None` before the first snapshot. The asks ascending by time.
    pub fn level_usd(&self, asks: &[LevelAsk]) -> Result<Vec<Option<f64>>> {
        let mut zip = zstd::bulk::Decompressor::new()?;
        let mut cur: Option<Cursor> = None;
        let mut out = Vec::with_capacity(asks.len());
        for a in asks {
            let Some(segment) = self.index.partition_point(|e| e.from <= a.t).checked_sub(1) else {
                out.push(None);
                continue;
            };
            let mut c = match cur.take() {
                Some(c) if c.segment == segment && c.t <= a.t => c,
                _ => self.load(segment, &mut zip)?,
            };
            Self::advance(&mut c, a.t)?;
            out.push(self.snapshot.then(|| self.at_price(&c, a)));
            cur = Some(c);
        }
        Ok(out)
    }

    /// The $ resting on one side from its best price to `price` inclusive (bids at or above it, asks at or below it), one answer an ask:
    /// `None` before the first snapshot. The asks ascending by time.
    pub fn bound_usd(&self, asks: &[LevelAsk]) -> Result<Vec<Option<f64>>> {
        let mut zip = zstd::bulk::Decompressor::new()?;
        let mut cur: Option<Cursor> = None;
        let mut out = Vec::with_capacity(asks.len());
        for a in asks {
            let Some(segment) = self.index.partition_point(|e| e.from <= a.t).checked_sub(1) else {
                out.push(None);
                continue;
            };
            let mut c = match cur.take() {
                Some(c) if c.segment == segment && c.t <= a.t => c,
                _ => self.load(segment, &mut zip)?,
            };
            Self::advance(&mut c, a.t)?;
            out.push(self.snapshot.then(|| self.up_to(&c, a)));
            cur = Some(c);
        }
        Ok(out)
    }

    fn up_to(&self, c: &Cursor, a: &LevelAsk) -> f64 {
        let price = |tick: u64| float(tick * self.tick) / self.price_unit;
        let usd = |(tick, lots): (u64, u64)| price(tick) * float(lots * self.lot) / self.qty_unit;
        let slack = a.price.abs() * 1e-12;
        if a.bid {
            Merged {
                base: c.bids.base.iter().rev().copied().peekable(),
                over: c.bids.over.iter().rev().map(|(&t, &q)| (t, q)).peekable(),
                descending: true,
            }
            .take_while(|&(t, _)| price(t) >= a.price - slack)
            .map(usd)
            .sum()
        } else {
            Merged {
                base: c.asks.base.iter().copied().peekable(),
                over: c.asks.over.iter().map(|(&t, &q)| (t, q)).peekable(),
                descending: false,
            }
            .take_while(|&(t, _)| price(t) <= a.price + slack)
            .map(usd)
            .sum()
        }
    }

    /// The first book stamped at or after each moment (`queries` ascending): the book after the first message of that time or later, its
    /// `age` = that message's time less the moment. `None` before the first snapshot or when the file holds no such message.
    pub fn first_from(&self, queries: &[i64]) -> Result<Vec<Answer>> {
        let mut zip = zstd::bulk::Decompressor::new()?;
        let mut out = Vec::with_capacity(queries.len());
        for &q in queries {
            ensure!(
                covered(&self.cover, q),
                "moment {q} is outside the stored windows"
            );
            let mut segment = self
                .index
                .partition_point(|e| e.from <= q)
                .saturating_sub(1);
            let mut book = None;
            while self.snapshot && segment < self.index.len() {
                let mut c = self.load(segment, &mut zip)?;
                Self::advance(&mut c, q.saturating_sub(1))?;
                let mut next = c.delta.get(c.at..).context("delta")?;
                if next.is_empty() {
                    segment += 1;
                    continue;
                }
                let stamp = c.t + i64::try_from(get(&mut next)?)?;
                Self::advance(&mut c, stamp)?;
                book = self.book(&c, stamp).map(|b| Book {
                    age: stamp - q,
                    ..b
                });
                break;
            }
            out.push(Answer { t: q, book });
        }
        Ok(out)
    }

    /// The states of one side between the prices `lo` and `hi`: the last one stamped at or before `from`, then one for every stamp in
    /// (`from`, `to`], ascending. Empty before the first snapshot.
    pub fn band_states(
        &self,
        from: i64,
        to: i64,
        bid: bool,
        lo: f64,
        hi: f64,
    ) -> Result<Vec<Look>> {
        let mut out = Vec::new();
        if !self.snapshot || self.index.is_empty() {
            return Ok(out);
        }
        let mut zip = zstd::bulk::Decompressor::new()?;
        let mut segment = self
            .index
            .partition_point(|e| e.from <= from)
            .saturating_sub(1);
        let mut c = self.load(segment, &mut zip)?;
        Self::advance(&mut c, from)?;
        if c.t <= from {
            out.push(self.look(&c, bid, lo, hi));
        }
        loop {
            let mut next = c.delta.get(c.at..).context("delta")?;
            if next.is_empty() {
                segment += 1;
                if self.index.get(segment).is_none_or(|e| e.from > to) {
                    break;
                }
                c = self.load(segment, &mut zip)?;
                continue;
            }
            let stamp = c.t + i64::try_from(get(&mut next)?)?;
            if stamp > to {
                break;
            }
            Self::advance(&mut c, stamp)?;
            if stamp > from {
                out.push(self.look(&c, bid, lo, hi));
            }
        }
        Ok(out)
    }

    fn look(&self, c: &Cursor, bid: bool, lo: f64, hi: f64) -> Look {
        let price = |tick: u64| float(tick * self.tick) / self.price_unit;
        let (low, high) = (lo - lo.abs() * 1e-9, hi + hi.abs() * 1e-9);
        let real = |(tick, lots): (u64, u64)| (price(tick), float(lots * self.lot) / self.qty_unit);
        let (best, usd) = if bid {
            let levels = || Merged {
                base: c.bids.base.iter().rev().copied().peekable(),
                over: c.bids.over.iter().rev().map(|(&t, &q)| (t, q)).peekable(),
                descending: true,
            };
            let usd = levels()
                .map(real)
                .skip_while(|&(p, _)| p > high)
                .take_while(|&(p, _)| p >= low)
                .map(|(p, q)| p * q)
                .sum();
            (levels().next(), usd)
        } else {
            let levels = || Merged {
                base: c.asks.base.iter().copied().peekable(),
                over: c.asks.over.iter().map(|(&t, &q)| (t, q)).peekable(),
                descending: false,
            };
            let usd = levels()
                .map(real)
                .skip_while(|&(p, _)| p < low)
                .take_while(|&(p, _)| p <= high)
                .map(|(p, q)| p * q)
                .sum();
            (levels().next(), usd)
        };
        Look {
            t: c.t,
            usd,
            best: best.map_or(f64::NAN, |l| price(l.0)),
        }
    }

    fn at_price(&self, c: &Cursor, a: &LevelAsk) -> f64 {
        let ticks = a.price * self.price_unit / float(self.tick);
        // a price off the grid of the hour is no level of it
        if (ticks - ticks.round()).abs() > 1e-6 {
            return 0.0;
        }
        let tick = whole_tick(ticks);
        let side = if a.bid { &c.bids } else { &c.asks };
        let lots = side.over.get(&tick).copied().or_else(|| {
            let i = side.base.binary_search_by_key(&tick, |l| l.0).ok()?;
            side.base.get(i).map(|l| l.1)
        });
        lots.map_or(0.0, |n| a.price * float(n * self.lot) / self.qty_unit)
    }

    /// One answer a moment; `queries` ascending.
    pub fn answer(&self, queries: &[i64]) -> Result<Vec<Answer>> {
        let mut zip = zstd::bulk::Decompressor::new()?;
        let mut cur: Option<Cursor> = None;
        let mut out = Vec::with_capacity(queries.len());
        for &q in queries {
            ensure!(
                covered(&self.cover, q),
                "moment {q} is outside the stored windows"
            );
            let Some(segment) = self.index.partition_point(|e| e.from <= q).checked_sub(1) else {
                out.push(Answer { t: q, book: None });
                continue;
            };
            let mut c = match cur.take() {
                Some(c) if c.segment == segment && c.t <= q => c,
                _ => self.load(segment, &mut zip)?,
            };
            Self::advance(&mut c, q)?;
            out.push(Answer {
                t: q,
                book: self.book(&c, q),
            });
            cur = Some(c);
        }
        if !self.snapshot && !out.iter().all(|a| a.book.is_none()) {
            bail!("an answer without a snapshot");
        }
        Ok(out)
    }
}
