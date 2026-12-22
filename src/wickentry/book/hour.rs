//! One hour file of the vendor (zstd-compressed or plain parquet), read by columns into integer rows: the decimal strings are parsed once,
//! straight into mantissa and number of decimals.

use anyhow::{bail, ensure, Context, Result};
use bytes::Bytes;
use parquet::basic::Type;
use parquet::column::reader::{get_typed_column_reader, ColumnReaderImpl};
use parquet::data_type::{ByteArrayType, DataType, Int64Type};
use parquet::file::reader::{FileReader, RowGroupReader, SerializedFileReader};

/// A non-negative decimal: `m / 10^dp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
        let text = |c| Stream::<ByteArrayType>::open(rg, c, Type::BYTE_ARRAY);
        let mut event = holes(trans).then(|| int(event)).transpose()?;
        let mut last = holes(fin).then(|| int(last)).transpose()?;
        let (mut trans, mut fin, mut prev) = (int(trans)?, int(fin)?, int(prev)?);
        let (mut kind, mut side) = (text(kind)?, text(side)?);
        let (mut price, mut qty) = (text(price)?, text(qty)?);
        while left > 0 {
            let n = left.min(BATCH);
            left -= n;
            for s in [&mut trans, &mut fin, &mut prev] {
                s.read(n)?;
            }
            for s in [&mut event, &mut last].into_iter().flatten() {
                s.read(n)?;
            }
            for s in [&mut kind, &mut side, &mut price, &mut qty] {
                s.read(n)?;
                ensure!(s.values.len() == n, "a missing string");
            }
            let (mut trans, mut fin, mut prev) = (trans.cells(), fin.cells(), prev.cells());
            let mut event = event.as_ref().map(Stream::cells);
            let mut last = last.as_ref().map(Stream::cells);
            let texts = kind
                .values
                .iter()
                .zip(&side.values)
                .zip(&price.values)
                .zip(&qty.values);
            for (((kind, side), price), qty) in texts {
                let cell =
                    |c: &mut Option<Cells<'_>>| c.as_mut().and_then(Iterator::next).flatten();
                let tx = trans.next().flatten().or(cell(&mut event));
                let u = fin.next().flatten().or(cell(&mut last));
                out.push(&Raw {
                    tx: tx.context("a row without a time")?,
                    u: u.unwrap_or(0),
                    pu: prev.next().flatten().unwrap_or(-1),
                    snap: kind.data() == b"snapshot",
                    bid: side.data() == b"bid",
                    price: decimal(price.data()).context("price")?,
                    qty: decimal(qty.data()).context("quantity")?,
                });
            }
        }
    }
    Ok(out)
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
