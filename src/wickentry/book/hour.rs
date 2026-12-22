//! One hour file of the vendor (zstd-compressed or plain parquet), read by columns into integer rows: the decimal strings are parsed once,
//! straight into mantissa and number of decimals.

use anyhow::{bail, Context, Result};
use bytes::Bytes;
use parquet::basic::Type;
use parquet::column::reader::get_typed_column_reader;
use parquet::data_type::{ByteArray, ByteArrayType, DataType, Int64Type};
use parquet::file::reader::{FileReader, RowGroupReader, SerializedFileReader};

/// A non-negative decimal: `m / 10^dp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dec {
    pub m: u64,
    pub dp: u8,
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

/// Every row of the file, in file order.
pub fn rows(raw: &[u8]) -> Result<Vec<Raw>> {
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
    let mut out = Vec::with_capacity(total);
    for g in 0..file.num_row_groups() {
        let rg = file.get_row_group(g)?;
        let n = usize::try_from(rg.metadata().num_rows())?;
        let trans = ints(rg.as_ref(), trans, n)?;
        // the fallback columns are read only where their main column has holes
        let event = fallback(&trans, || ints(rg.as_ref(), event, n))?;
        let fin = ints(rg.as_ref(), fin, n)?;
        let last = fallback(&fin, || ints(rg.as_ref(), last, n))?;
        let prev = ints(rg.as_ref(), prev, n)?;
        let kind = texts(rg.as_ref(), kind, n)?;
        let side = texts(rg.as_ref(), side, n)?;
        let price = texts(rg.as_ref(), price, n)?;
        let qty = texts(rg.as_ref(), qty, n)?;
        let mut rows = trans
            .iter()
            .zip(&event)
            .zip(&fin)
            .zip(&last)
            .zip(&prev)
            .zip(&kind)
            .zip(&side)
            .zip(&price)
            .zip(&qty);
        rows.try_for_each(
            |((((((((trans, event), fin), last), prev), kind), side), price), qty)| {
                out.push(Raw {
                    tx: trans.or(*event).context("a row without a time")?,
                    u: fin.or(*last).unwrap_or(0),
                    pu: prev.unwrap_or(-1),
                    snap: kind.data() == b"snapshot",
                    bid: side.data() == b"bid",
                    price: decimal(price.data()).context("price")?,
                    qty: decimal(qty.data()).context("quantity")?,
                });
                anyhow::Ok(())
            },
        )?;
    }
    Ok(out)
}

fn fallback(
    main: &[Option<i64>],
    read: impl FnOnce() -> Result<Vec<Option<i64>>>,
) -> Result<Vec<Option<i64>>> {
    if main.iter().all(Option::is_some) {
        Ok(vec![None; main.len()])
    } else {
        read()
    }
}

fn ints(rg: &dyn RowGroupReader, col: usize, n: usize) -> Result<Vec<Option<i64>>> {
    let (defs, values, max_def) = column::<Int64Type>(rg, col, n, Type::INT64)?;
    if values.len() == n {
        return Ok(values.into_iter().map(Some).collect());
    }
    let mut values = values.into_iter();
    Ok(defs
        .into_iter()
        .map(|d| if d == max_def { values.next() } else { None })
        .collect())
}

/// A string column that holds no null.
fn texts(rg: &dyn RowGroupReader, col: usize, n: usize) -> Result<Vec<ByteArray>> {
    let (_, values, _) = column::<ByteArrayType>(rg, col, n, Type::BYTE_ARRAY)?;
    if values.len() != n {
        bail!("{} missing strings", n - values.len());
    }
    Ok(values)
}

/// The definition levels, the present values and the level of a present value of one column of a row group.
type Column<T> = (Vec<i16>, Vec<T>, i16);

fn column<T: DataType>(
    rg: &dyn RowGroupReader,
    col: usize,
    n: usize,
    want: Type,
) -> Result<Column<T::T>> {
    let meta = rg.metadata().column(col);
    if meta.column_type() != want {
        bail!(
            "column {} is {:?}, expected {want:?}",
            meta.column_path(),
            meta.column_type()
        );
    }
    let max_def = meta.column_descr().max_def_level();
    let mut reader = get_typed_column_reader::<T>(rg.get_column_reader(col)?);
    let mut defs: Vec<i16> = Vec::with_capacity(n);
    let mut values: Vec<T::T> = Vec::with_capacity(n);
    let mut read = 0;
    while read < n {
        let (records, _, _) = reader.read_records(n - read, Some(&mut defs), None, &mut values)?;
        if records == 0 {
            bail!(
                "column {} ends after {read} of {n} rows",
                meta.column_path()
            );
        }
        read += records;
    }
    Ok((defs, values, max_def))
}
