//! One hour file of the vendor (zstd-compressed or plain parquet), read by columns into integer rows: the decimal strings are parsed once,
//! straight into mantissa and number of decimals.

use crate::breakout::tick::{dec_parts, parse_px};
use anyhow::{bail, ensure, Context, Result};
use bytes::Bytes;
use parquet::basic::{Encoding, Type};
use parquet::column::page::{Page, PageReader};
use parquet::column::reader::{get_typed_column_reader, ColumnReaderImpl};
use parquet::data_type::{BoolType, ByteArrayType, DataType, Int64Type};
use parquet::file::reader::{FileReader, RowGroupReader, SerializedFileReader};

/// A non-negative decimal: `m / 10^dp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Dec {
    pub m: u64,
    pub dp: u8,
}

/// A level of a message: price and quantity as decimals.
#[derive(Clone, Copy, Debug)]
pub struct Level {
    pub price: u64,
    pub qty: u64,
    pub price_dp: u8,
    pub qty_dp: u8,
    pub bid: bool,
}

/// A message: consecutive rows of one update id and one kind.
#[derive(Clone, Copy, Debug)]
pub struct Message {
    /// time of its first row, ms
    pub tx: i64,
    pub u: i64,
    pub pu: i64,
    pub snap: bool,
    /// one past its last level
    pub end: usize,
}

/// The rows of one hour, in file order.
#[derive(Default)]
pub struct Table {
    pub levels: Vec<Level>,
    pub messages: Vec<Message>,
}

impl Table {
    pub fn push(&mut self, r: &Raw) {
        self.levels.push(Level {
            price: r.price.m,
            qty: r.qty.m,
            price_dp: r.price.dp,
            qty_dp: r.qty.dp,
            bid: r.bid,
        });
        let end = self.levels.len();
        match self.messages.last_mut() {
            Some(m) if m.u == r.u && m.snap == r.snap => m.end = end,
            _ => self.messages.push(Message {
                tx: r.tx,
                u: r.u,
                pu: r.pu,
                snap: r.snap,
                end,
            }),
        }
    }
}

/// One row of an hour file.
#[derive(Clone, Copy, Debug)]
pub struct Raw {
    /// transaction time (event time where it is missing), ms
    pub tx: i64,
    /// final update id (last update id of a snapshot), 0 = none
    pub u: i64,
    /// previous final update id, -1 = none
    pub pu: i64,
    pub snap: bool,
    pub bid: bool,
    pub price: Dec,
    pub qty: Dec,
}

/// `12.3400` -> 1234, 2. No sign, no exponent: anything else is an error.
pub fn decimal(s: &[u8]) -> Result<Dec> {
    let mut m: u64 = 0;
    let mut dp: u8 = 0;
    let mut dot = false;
    let mut digits = 0u32;
    // zeros after the point are taken only when a later digit follows
    let mut zeros = 0u8;
    for &c in s {
        match c {
            b'0'..=b'9' => {
                digits += 1;
                if dot && c == b'0' {
                    zeros = zeros.saturating_add(1);
                    continue;
                }
                for _ in 0..zeros {
                    m = m.checked_mul(10).context("number too long")?;
                    dp = dp.saturating_add(1);
                }
                zeros = 0;
                m = m
                    .checked_mul(10)
                    .and_then(|m| m.checked_add(u64::from(c - b'0')))
                    .context("number too long")?;
                if dot {
                    dp = dp.saturating_add(1);
                }
            }
            b'.' if !dot => dot = true,
            _ => bail!("not a decimal: {}", String::from_utf8_lossy(s)),
        }
    }
    if digits == 0 {
        bail!("not a decimal: {}", String::from_utf8_lossy(s));
    }
    Ok(Dec { m, dp })
}

/// Rows decoded at a time: the buffers stay in the cache.
const BATCH: usize = 4096;

/// The rows of the file.
pub fn rows(raw: &[u8]) -> Result<Table> {
    let plain = if raw.starts_with(b"PAR1") {
        Bytes::copy_from_slice(raw)
    } else {
        Bytes::from(zstd::stream::decode_all(raw).context("zstd")?)
    };
    let file = SerializedFileReader::new(plain).context("parquet")?;
    let schema = file.metadata().file_metadata().schema_descr();
    let col = |name: &str| {
        schema
            .columns()
            .iter()
            .position(|c| c.name() == name)
            .with_context(|| format!("no column {name}"))
    };
    let [event, trans, kind, fin, prev, last, side, price, qty] = [
        col("event_time")?,
        col("transaction_time")?,
        col("event_type")?,
        col("final_update_id")?,
        col("prev_final_update_id")?,
        col("last_update_id")?,
        col("side")?,
        col("price")?,
        col("quantity")?,
    ];
    let total = usize::try_from(file.metadata().file_metadata().num_rows())?;
    let mut out = Table {
        levels: Vec::with_capacity(total),
        messages: Vec::new(),
    };
    for g in 0..file.num_row_groups() {
        let rg = file.get_row_group(g)?;
        let rg = rg.as_ref();
        let mut left = usize::try_from(rg.metadata().num_rows())?;
        // the fallback columns are read only where their main column has holes
        let holes = |c: usize| {
            rg.metadata()
                .column(c)
                .statistics()
                .and_then(parquet::file::statistics::Statistics::null_count_opt)
                != Some(0)
        };
        let int = |c| Stream::<Int64Type>::open(rg, c, Type::INT64);
        let mut event = holes(trans).then(|| int(event)).transpose()?;
        let mut last = holes(fin).then(|| int(last)).transpose()?;
        let (mut trans, mut fin, mut prev) = (int(trans)?, int(fin)?, int(prev)?);
        let mut kind = Words::open(rg, kind, |v| Ok(v == b"snapshot"))?;
        let mut side = Words::open(rg, side, |v| Ok(v == b"bid"))?;
        let mut price = Words::open(rg, price, |v| decimal(v).context("price"))?;
        let mut qty = Words::open(rg, qty, |v| decimal(v).context("quantity"))?;
        while left > 0 {
            let n = left.min(BATCH);
            left -= n;
            for s in [&mut trans, &mut fin, &mut prev] {
                s.read(n)?;
            }
            for s in [&mut event, &mut last].into_iter().flatten() {
                s.read(n)?;
            }
            let (mut trans, mut fin, mut prev) = (trans.cells(), fin.cells(), prev.cells());
            let mut event = event.as_ref().map(Stream::cells);
            let mut last = last.as_ref().map(Stream::cells);
            for _ in 0..n {
                let cell =
                    |c: &mut Option<Cells<'_>>| c.as_mut().and_then(Iterator::next).flatten();
                let tx = trans.next().flatten().or(cell(&mut event));
                let u = fin.next().flatten().or(cell(&mut last));
                out.push(&Raw {
                    tx: tx.context("a row without a time")?,
                    u: u.unwrap_or(0),
                    pu: prev.next().flatten().unwrap_or(-1),
                    snap: kind.next()?,
                    bid: side.next()?,
                    price: price.next()?,
                    qty: qty.next()?,
                });
            }
        }
    }
    Ok(out)
}

/// One row of a TRADE hour file (`<coin>_trades.parquet`): a fill of one resting order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TradeRow {
    /// the exchange's trade time, ms
    pub t: i64,
    /// the vendor's number of the trade (Bybit's id, hashed)
    pub id: i64,
    /// the taker sold (the buyer was the maker)
    pub sell: bool,
    /// price x 1e8
    pub px: i64,
    /// the price has more than 8 decimals
    pub px_inexact: bool,
    /// size = `qty / 10^dec`
    pub qty: u64,
    pub dec: u8,
}

/// The rows of a trade file, in file order (the order the vendor received them in).
pub fn trades(raw: &[u8]) -> Result<Vec<TradeRow>> {
    let plain_file = if raw.starts_with(b"PAR1") {
        Bytes::copy_from_slice(raw)
    } else {
        Bytes::from(zstd::stream::decode_all(raw).context("zstd")?)
    };
    let file = SerializedFileReader::new(plain_file).context("parquet")?;
    let schema = file.metadata().file_metadata().schema_descr();
    let col = |name: &str| {
        schema
            .columns()
            .iter()
            .position(|c| c.name() == name)
            .with_context(|| format!("no column {name}"))
    };
    let [time, id, maker, price, qty] = [
        col("trade_time")?,
        col("trade_id")?,
        col("is_buyer_maker")?,
        col("price")?,
        col("quantity")?,
    ];
    let mut out = Vec::with_capacity(usize::try_from(file.metadata().file_metadata().num_rows())?);
    for g in 0..file.num_row_groups() {
        let rg = file.get_row_group(g)?;
        let rg = rg.as_ref();
        let mut left = usize::try_from(rg.metadata().num_rows())?;
        let mut time = Stream::<Int64Type>::open(rg, time, Type::INT64)?;
        let mut id = Stream::<Int64Type>::open(rg, id, Type::INT64)?;
        let mut maker = Stream::<BoolType>::open(rg, maker, Type::BOOLEAN)?;
        let mut price = Words::open(rg, price, |v| {
            let px = parse_px(v).context("price")?;
            Ok((px, dec_parts(v).is_none_or(|(_, d)| d > 8)))
        })?;
        let mut qty = Words::open(rg, qty, |v| dec_parts(v).context("quantity"))?;
        while left > 0 {
            let n = left.min(BATCH);
            left -= n;
            time.read(n)?;
            id.read(n)?;
            maker.read(n)?;
            ensure!(
                time.values.len() == n && id.values.len() == n && maker.values.len() == n,
                "a trade row without a time, an id or a side"
            );
            for ((&t, &id), &sell) in time.values.iter().zip(&id.values).zip(&maker.values) {
                let (px, px_inexact) = price.next()?;
                let (qty, dec) = qty.next()?;
                out.push(TradeRow {
                    t,
                    id,
                    sell,
                    px,
                    px_inexact,
                    qty,
                    dec,
                });
            }
        }
    }
    Ok(out)
}

/// The vendor's two clocks of each row of a trade file: (`received_time`, ns, the recorder's; `trade_time`, ms, the exchange's).
pub fn clocks(raw: &[u8]) -> Result<Vec<(i64, i64)>> {
    let plain_file = if raw.starts_with(b"PAR1") {
        Bytes::copy_from_slice(raw)
    } else {
        Bytes::from(zstd::stream::decode_all(raw).context("zstd")?)
    };
    let file = SerializedFileReader::new(plain_file).context("parquet")?;
    let schema = file.metadata().file_metadata().schema_descr();
    let col = |name: &str| {
        schema
            .columns()
            .iter()
            .position(|c| c.name() == name)
            .with_context(|| format!("no column {name}"))
    };
    let [received, time] = [col("received_time")?, col("trade_time")?];
    let mut out = Vec::new();
    for g in 0..file.num_row_groups() {
        let rg = file.get_row_group(g)?;
        let rg = rg.as_ref();
        let mut left = usize::try_from(rg.metadata().num_rows())?;
        let mut received = Stream::<Int64Type>::open(rg, received, Type::INT64)?;
        let mut time = Stream::<Int64Type>::open(rg, time, Type::INT64)?;
        while left > 0 {
            let n = left.min(BATCH);
            left -= n;
            received.read(n)?;
            time.read(n)?;
            out.extend(
                received
                    .cells()
                    .zip(time.cells())
                    .filter_map(|(r, t)| Some((r?, t?))),
            );
        }
    }
    Ok(out)
}

/// A string column of a row group, read from its pages: each distinct string of the dictionary is parsed once, a row is then a look-up.
struct Words<T: Copy> {
    pages: Box<dyn PageReader>,
    parse: fn(&[u8]) -> Result<T>,
    dict: Vec<T>,
    /// the parsed values of the page in hand
    page: Vec<T>,
    at: usize,
}

impl<T: Copy> Words<T> {
    fn open(rg: &dyn RowGroupReader, col: usize, parse: fn(&[u8]) -> Result<T>) -> Result<Self> {
        let meta = rg.metadata().column(col);
        ensure!(
            meta.column_type() == Type::BYTE_ARRAY && meta.column_descr().max_def_level() == 0,
            "column {} is not a required string",
            meta.column_path()
        );
        Ok(Self {
            pages: rg.get_column_page_reader(col)?,
            parse,
            dict: Vec::new(),
            page: Vec::new(),
            at: 0,
        })
    }

    #[inline]
    fn next(&mut self) -> Result<T> {
        loop {
            if let Some(&v) = self.page.get(self.at) {
                self.at += 1;
                return Ok(v);
            }
            self.turn()?;
        }
    }

    /// The next page.
    fn turn(&mut self) -> Result<()> {
        let page = self.pages.get_next_page()?.context("a column ends early")?;
        self.page.clear();
        self.at = 0;
        let (buf, values, encoding) = match page {
            Page::DictionaryPage {
                buf, num_values, ..
            } => {
                self.dict.clear();
                return plain(&buf, num_values, self.parse, &mut self.dict);
            }
            Page::DataPage {
                buf,
                num_values,
                encoding,
                ..
            } => (buf, num_values, encoding),
            Page::DataPageV2 {
                buf,
                num_values,
                encoding,
                def_levels_byte_len,
                rep_levels_byte_len,
                ..
            } => {
                let skip = usize::try_from(def_levels_byte_len + rep_levels_byte_len)?;
                ensure!(skip <= buf.len(), "a short page");
                (buf.slice(skip..), num_values, encoding)
            }
        };
        match encoding {
            Encoding::PLAIN => plain(&buf, values, self.parse, &mut self.page),
            Encoding::RLE_DICTIONARY | Encoding::PLAIN_DICTIONARY => {
                indices(&buf, usize::try_from(values)?, &self.dict, &mut self.page)
            }
            other => bail!("a page encoded {other}"),
        }
    }
}

/// `n` length-prefixed strings.
fn plain<T>(mut b: &[u8], n: u32, parse: fn(&[u8]) -> Result<T>, out: &mut Vec<T>) -> Result<()> {
    for _ in 0..n {
        let (len, rest) = b.split_first_chunk::<4>().context("a short page")?;
        let len = usize::try_from(u32::from_le_bytes(*len))?;
        ensure!(len <= rest.len(), "a short page");
        let (word, rest) = rest.split_at(len);
        out.push(parse(word)?);
        b = rest;
    }
    Ok(())
}

/// `n` dictionary indices (bit width, then runs of repeats and bit-packed groups), looked up in `dict`.
fn indices<T: Copy>(b: &[u8], n: usize, dict: &[T], out: &mut Vec<T>) -> Result<()> {
    let mut b = b.iter().copied();
    let width = u32::from(b.next().context("a short page")?);
    ensure!(width <= 32, "an index of {width} bits");
    let mask = (1u64 << width) - 1;
    let look = |i: u64| -> Result<T> {
        dict.get(usize::try_from(i)?)
            .copied()
            .context("an index outside the dictionary")
    };
    out.reserve(n);
    while out.len() < n {
        let mut head = 0u64;
        let mut shift = 0;
        loop {
            let x = b.next().context("a short page")?;
            head |= u64::from(x & 0x7F) << shift;
            if x < 0x80 {
                break;
            }
            shift += 7;
            ensure!(shift < 64, "bad varint");
        }
        let count = usize::try_from(head >> 1)?;
        if head & 1 == 0 {
            let mut v = 0u64;
            for k in 0..width.div_ceil(8) {
                v |= u64::from(b.next().context("a short page")?) << (8 * k);
            }
            let v = look(v)?;
            out.resize(out.len() + count.min(n - out.len()), v);
        } else {
            let (mut held, mut bits) = (0u64, 0);
            for _ in 0..count * 8 {
                while bits < width {
                    held |= u64::from(b.next().context("a short page")?) << bits;
                    bits += 8;
                }
                if out.len() < n {
                    out.push(look(held & mask)?);
                }
                held >>= width;
                bits -= width;
            }
        }
    }
    Ok(())
}

/// One column of a row group, read a batch at a time into the same buffers.
struct Stream<T: DataType> {
    reader: ColumnReaderImpl<T>,
    max_def: i16,
    defs: Vec<i16>,
    values: Vec<T::T>,
}

/// The integers of a batch, `None` where the file holds a null.
struct Cells<'a> {
    defs: std::slice::Iter<'a, i16>,
    values: std::slice::Iter<'a, i64>,
    max_def: i16,
}

impl Iterator for Cells<'_> {
    type Item = Option<i64>;

    fn next(&mut self) -> Option<Option<i64>> {
        if self.max_def == 0 {
            return self.values.next().map(|&v| Some(v));
        }
        let d = *self.defs.next()?;
        Some(if d == self.max_def {
            self.values.next().copied()
        } else {
            None
        })
    }
}

impl Stream<Int64Type> {
    fn cells(&self) -> Cells<'_> {
        Cells {
            defs: self.defs.iter(),
            values: self.values.iter(),
            max_def: self.max_def,
        }
    }
}

impl<T: DataType> Stream<T> {
    fn open(rg: &dyn RowGroupReader, col: usize, want: Type) -> Result<Self> {
        let meta = rg.metadata().column(col);
        ensure!(
            meta.column_type() == want,
            "column {} is {:?}, expected {want:?}",
            meta.column_path(),
            meta.column_type()
        );
        Ok(Self {
            reader: get_typed_column_reader::<T>(rg.get_column_reader(col)?),
            max_def: meta.column_descr().max_def_level(),
            defs: Vec::with_capacity(BATCH),
            values: Vec::with_capacity(BATCH),
        })
    }

    fn read(&mut self, n: usize) -> Result<()> {
        self.defs.clear();
        self.values.clear();
        let mut read = 0;
        while read < n {
            let (records, _, _) =
                self.reader
                    .read_records(n - read, Some(&mut self.defs), None, &mut self.values)?;
            ensure!(records > 0, "a column ends {} rows early", n - read);
            read += records;
        }
        Ok(())
    }
}

/// One row of a MARK hour file (`<coin>_mark_price.parquet`): the exchange's stamp, the recorder's receipt, the mark and the index price x 1e8 (0 = no value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkRow {
    pub t: i64,
    pub received_ns: i64,
    pub mark: i64,
    pub index: i64,
}

/// A decimal string as price x 1e8.
pub fn e8_of(v: &[u8]) -> Result<i64> {
    let (m, d) = dec_parts(v).context("price")?;
    let m = u128::from(m);
    let x = if d <= 8 {
        m * 10u128.pow(u32::from(8 - d))
    } else {
        m / 10u128.pow(u32::from(d - 8))
    };
    i64::try_from(x).context("price over i64")
}

/// The prices of a batch, one for each row, 0 where the file holds a null.
fn prices(s: &Stream<ByteArrayType>) -> Result<Vec<i64>> {
    let mut values = s.values.iter();
    if s.max_def == 0 {
        return values.map(|v| e8_of(v.data())).collect();
    }
    s.defs
        .iter()
        .map(
            |&d| match (d == s.max_def).then(|| values.next()).flatten() {
                Some(v) => e8_of(v.data()),
                None => Ok(0),
            },
        )
        .collect()
}

/// The rows of a mark file, in file order.
pub fn marks(raw: &[u8]) -> Result<Vec<MarkRow>> {
    let plain_file = if raw.starts_with(b"PAR1") {
        Bytes::copy_from_slice(raw)
    } else {
        Bytes::from(zstd::stream::decode_all(raw).context("zstd")?)
    };
    let file = SerializedFileReader::new(plain_file).context("parquet")?;
    let schema = file.metadata().file_metadata().schema_descr();
    let col = |name: &str| {
        schema
            .columns()
            .iter()
            .position(|c| c.name() == name)
            .with_context(|| format!("no column {name}"))
    };
    let [time, received, mark, index] = [
        col("event_time")?,
        col("received_time")?,
        col("mark_price")?,
        col("index_price")?,
    ];
    let mut out = Vec::new();
    for g in 0..file.num_row_groups() {
        let rg = file.get_row_group(g)?;
        let rg = rg.as_ref();
        let mut left = usize::try_from(rg.metadata().num_rows())?;
        let mut time = Stream::<Int64Type>::open(rg, time, Type::INT64)?;
        let mut received = Stream::<Int64Type>::open(rg, received, Type::INT64)?;
        let mut mark = Stream::<ByteArrayType>::open(rg, mark, Type::BYTE_ARRAY)?;
        let mut index = Stream::<ByteArrayType>::open(rg, index, Type::BYTE_ARRAY)?;
        while left > 0 {
            let n = left.min(BATCH);
            left -= n;
            time.read(n)?;
            received.read(n)?;
            mark.read(n)?;
            index.read(n)?;
            let both = prices(&mark)?.into_iter().zip(prices(&index)?);
            for ((t, r), (mark, index)) in time.cells().zip(received.cells()).zip(both) {
                out.push(MarkRow {
                    t: t.context("a mark row without a time")?,
                    received_ns: r.unwrap_or(0),
                    mark,
                    index,
                });
            }
        }
    }
    Ok(out)
}
