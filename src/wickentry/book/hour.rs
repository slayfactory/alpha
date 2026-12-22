//! One hour file of the vendor: zstd-compressed parquet (or plain parquet), read by columns into the replay.

use anyhow::{bail, Context, Result};
use bytes::Bytes;
use parquet::basic::Type;
use parquet::column::reader::get_typed_column_reader;
use parquet::data_type::{ByteArray, ByteArrayType, DataType, Int64Type};
use parquet::file::reader::{FileReader, RowGroupReader, SerializedFileReader};

use super::replay::{Replay, Row};

/// Feeds every row of the file to the replay.
pub fn feed(raw: Vec<u8>, replay: &mut Replay<'_>) -> Result<()> {
    let plain = if raw.starts_with(b"PAR1") {
        raw
    } else {
        zstd::stream::decode_all(raw.as_slice()).context("zstd")?
    };
    let file = SerializedFileReader::new(Bytes::from(plain)).context("parquet")?;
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
    for g in 0..file.num_row_groups() {
        let rg = file.get_row_group(g)?;
        let n = usize::try_from(rg.metadata().num_rows())?;
        let event = ints(rg.as_ref(), event, n)?;
        let trans = ints(rg.as_ref(), trans, n)?;
        let kind = texts(rg.as_ref(), kind, n)?;
        let fin = ints(rg.as_ref(), fin, n)?;
        let prev = ints(rg.as_ref(), prev, n)?;
        let last = ints(rg.as_ref(), last, n)?;
        let side = texts(rg.as_ref(), side, n)?;
        let price = texts(rg.as_ref(), price, n)?;
        let qty = texts(rg.as_ref(), qty, n)?;
        let mut rows = event
            .iter()
            .zip(&trans)
            .zip(&kind)
            .zip(&fin)
            .zip(&prev)
            .zip(&last)
            .zip(&side)
            .zip(&price)
            .zip(&qty);
        rows.try_for_each(
            |((((((((event, trans), kind), fin), prev), last), side), price), qty)| {
                let row = Row {
                    tx: trans.or(*event).context("a row without a time")?,
                    u: fin.or(*last).unwrap_or(0),
                    pu: prev.unwrap_or(-1),
                    snap: bytes_of(kind)? == b"snapshot",
                    bid: bytes_of(side)? == b"bid",
                    price: number(price).context("price")?,
                    qty: number(qty).context("quantity")?,
                };
                if row.price <= 0.0 || !row.price.is_finite() {
                    bail!("price {}", row.price);
                }
                replay.push(&row);
                Ok(())
            },
        )?;
    }
    Ok(())
}

fn bytes_of(v: &Option<ByteArray>) -> Result<&[u8]> {
    Ok(v.as_ref().context("a missing string")?.data())
}

fn number(v: &Option<ByteArray>) -> Result<f64> {
    Ok(std::str::from_utf8(bytes_of(v)?)?.parse()?)
}

fn ints(rg: &dyn RowGroupReader, col: usize, n: usize) -> Result<Vec<Option<i64>>> {
    column::<Int64Type>(rg, col, n, Type::INT64)
}

fn texts(rg: &dyn RowGroupReader, col: usize, n: usize) -> Result<Vec<Option<ByteArray>>> {
    column::<ByteArrayType>(rg, col, n, Type::BYTE_ARRAY)
}

/// The `n` values of one column of a row group, `None` where the file holds a null.
fn column<T: DataType>(
    rg: &dyn RowGroupReader,
    col: usize,
    n: usize,
    want: Type,
) -> Result<Vec<Option<T::T>>> {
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
    if max_def == 0 {
        return Ok(values.into_iter().map(Some).collect());
    }
    let mut values = values.into_iter();
    Ok(defs
        .into_iter()
        .map(|d| if d == max_def { values.next() } else { None })
        .collect())
}
