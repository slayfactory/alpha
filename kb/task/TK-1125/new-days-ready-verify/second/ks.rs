// TK-1125 verifier: the STRUCTURE of the vendor's order-book hour files, no price and no size: the columns `price` and `quantity` are never
// opened. usage: ks <label> <file of hour h-1 | -> <file of hour h | -> ...  one line a pair:
// rows / messages by kind, breaks of the update chain (prev_final_update_id is not the id before it), longest silence between messages.
use anyhow::{Context, Result};
use bytes::Bytes;
use parquet::basic::Type;
use parquet::column::reader::ColumnReader;
use parquet::data_type::ByteArray;
use parquet::file::reader::{FileReader, SerializedFileReader};

fn ints(r: &dyn parquet::file::reader::RowGroupReader, c: usize, n: usize) -> Result<Vec<Option<i64>>> {
    let (mut v, mut d) = (Vec::with_capacity(n), Vec::with_capacity(n));
    let max = r.metadata().column(c).column_descr().max_def_level();
    match r.get_column_reader(c)? {
        ColumnReader::Int64ColumnReader(mut x) => while d.len().max(if max == 0 { v.len() } else { 0 }) < n { if x.read_records(n, Some(&mut d), None, &mut v)?.0 == 0 { break; } },
        _ => anyhow::bail!("not an int64 column"),
    }
    if max == 0 { return Ok(v.into_iter().map(Some).collect()); }
    let mut it = v.into_iter();
    Ok(d.into_iter().map(|l| if l == max { it.next() } else { None }).collect())
}
fn words(r: &dyn parquet::file::reader::RowGroupReader, c: usize, n: usize) -> Result<Vec<u8>> {
    let (mut v, mut d): (Vec<ByteArray>, Vec<i16>) = (Vec::with_capacity(n), Vec::with_capacity(n));
    match r.get_column_reader(c)? {
        ColumnReader::ByteArrayColumnReader(mut x) => while v.len() < n { if x.read_records(n, Some(&mut d), None, &mut v)?.0 == 0 { break; } },
        _ => anyhow::bail!("not a text column"),
    }
    // the first letter of the kind: s(napshot), u(pdate), anything else as it is
    Ok(v.iter().map(|b| b.data().first().copied().unwrap_or(b'?')).collect())
}

#[derive(Default, Debug)]
struct Hour { rows: u64, snap_rows: u64, other_rows: u64, msgs: u64, breaks: u64, gap_ms: i64, first: i64, last: i64, null_tx: u64, null_pu: u64, back: u64, first_pu: i64, last_u: i64, cols: String }

fn hour(path: &str) -> Result<Option<Hour>> {
    if path == "-" { return Ok(None); }
    let raw = std::fs::read(path)?;
    let plain = if raw.starts_with(b"PAR1") { Bytes::from(raw) } else { Bytes::from(zstd::stream::decode_all(&raw[..]).context("zstd")?) };
    let f = SerializedFileReader::new(plain)?;
    let s = f.metadata().file_metadata().schema_descr();
    let col = |n: &str| s.columns().iter().position(|c| c.name() == n).with_context(|| format!("no column {n}"));
    let (ev, tx, kind, u, pu) = (col("event_time")?, col("transaction_time")?, col("event_type")?, col("final_update_id")?, col("prev_final_update_id")?);
    let mut h = Hour { first: i64::MAX, first_pu: -2, last_u: -2, ..Hour::default() };
    h.cols = s.columns().iter().map(|c| format!("{}:{}", c.name(), match c.physical_type() { Type::INT64 => "i", Type::BYTE_ARRAY => "t", Type::DOUBLE => "d", _ => "o" })).collect::<Vec<_>>().join(",");
    let (mut lu, mut lt): (Option<i64>, i64) = (None, i64::MIN);
    for g in 0..f.num_row_groups() {
        let r = f.get_row_group(g)?; let r = r.as_ref();
        let n = usize::try_from(r.metadata().num_rows())?;
        let (ev, tx, k, u, pu) = (ints(r, ev, n)?, ints(r, tx, n)?, words(r, kind, n)?, ints(r, u, n)?, ints(r, pu, n)?);
        anyhow::ensure!([ev.len(), tx.len(), k.len(), u.len(), pu.len()].iter().all(|&x| x == n), "columns of unequal length");
        for i in 0..n {
            h.rows += 1;
            match k[i] { b's' => { h.snap_rows += 1; continue } b'u' => {} _ => h.other_rows += 1 }
            if tx[i].is_none() { h.null_tx += 1; }
            if pu[i].is_none() { h.null_pu += 1; }
            let t = tx[i].or(ev[i]).unwrap_or(0);
            if lu == u[i] && lu.is_some() { continue; }
            h.msgs += 1;
            if let Some(l) = lu { if pu[i] != Some(l) { h.breaks += 1; } } else { h.first_pu = pu[i].unwrap_or(-1); h.first = t; }
            if lt != i64::MIN { h.gap_ms = h.gap_ms.max(t - lt); if t < lt { h.back += 1; } }
            lt = lt.max(t); lu = u[i];
        }
    }
    h.last = lt; h.last_u = lu.unwrap_or(-2);
    Ok(Some(h))
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (p, q) = (hour(&a[1])?, hour(&a[2])?);
    let w = |h: &Option<Hour>| h.as_ref().map_or("none".to_string(), |h| format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", h.rows, h.snap_rows, h.other_rows, h.msgs, h.breaks, h.gap_ms, h.first.rem_euclid(3_600_000), 3_600_000 - h.last.rem_euclid(3_600_000), h.null_tx, h.null_pu, h.back));
    let seam = match (&p, &q) { (Some(p), Some(q)) => if p.last_u == q.first_pu { "joined" } else { "broken" }, _ => "-" };
    let cols = q.as_ref().or(p.as_ref()).map_or("-", |h| h.cols.as_str());
    println!("{}\t{seam}\t{}\t{}\t{cols}", a[0], w(&p), w(&q));
    Ok(())
}
