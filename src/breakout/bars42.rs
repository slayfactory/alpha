//! TK-899 (B2, В-258): one merged minute-bar store for all historical windows instead of overlapping 80-day `.b42` grids.
//!
//! `<store>/<SYM>.m42` — every UTC day of the coin once: `M42\x01`, `n_days` u32, `n_fund` u32, the day index `n_days × (abs_day i32, offset u32, len u32)`
//! (ascending days, offset from the file start), funding rows `n_fund × (abs_min i64, rate_e8 i64, mark i64)` (ascending minute), then the day chunks.
//! A day chunk = zstd of 5 × 8 × 1440 bytes: per column, the zigzag of `o − prev c`, `h − max(o, c)`, `min(o, c) − l`, `c − o`, `qv − prev qv`
//! (prev = the previous minute of the same day, 0 for minute 0), byte-shuffled (column k, byte b, minute i).
//!
//! A window cache keeps `<SYM>.b42` names, each a reference (`B42\x02`): `n_min` u32, `t0_ms` i64 (must equal the grid start `P42_T0`), `end_ms` i64
//! (bars at minutes ≥ end are zero — the window's data end), `fund_last_min` i64 (absolute minute of the window's last funding row, −1 none),
//! path length u32 + the `.m42` path. Reading it gives exactly the columns and funding rows of the old full `.b42` (`B42\x01`); a binary older
//! than this module stops on such a file («не .b42») instead of running without data.
use super::data::{t0_ms, Cols, Fund, MIN_MS};
use anyhow::{bail, ensure, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub const MAGIC_FULL: [u8; 4] = *b"B42\x01";
pub const MAGIC_REF: [u8; 4] = *b"B42\x02";
pub const MAGIC_STORE: [u8; 4] = *b"M42\x01";
const DAY_MIN: usize = 1440;
const DAY_MS: i64 = 86_400_000;

fn u32_at(b: &[u8], p: usize) -> Result<u32> {
    let s = b.get(p..p + 4).context("truncated")?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn i64_at(b: &[u8], p: usize) -> Result<i64> {
    let s = b.get(p..p + 8).context("truncated")?;
    Ok(i64::from_le_bytes([
        s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
    ]))
}

/// A `.b42` file of either kind → (`n_min`, columns, funding rows), the reference resolved through its `.m42`.
pub fn read_b42(path: &Path) -> Result<(usize, Cols, Vec<Fund>)> {
    let buf = fs::read(path).with_context(|| path.display().to_string())?;
    if buf.len() < 8 {
        bail!("{}: не .b42", path.display());
    }
    let n = u32_at(&buf, 4)? as usize;
    match [buf[0], buf[1], buf[2], buf[3]] {
        MAGIC_FULL => read_full(&buf, n).with_context(|| path.display().to_string()),
        MAGIC_REF => read_ref(&buf, n).with_context(|| path.display().to_string()),
        _ => bail!("{}: не .b42", path.display()),
    }
}

fn read_full(buf: &[u8], n: usize) -> Result<(usize, Cols, Vec<Fund>)> {
    ensure!(buf.len() >= 8 + 5 * n * 8 + 4, "short .b42");
    let col = |k: usize| -> Vec<i64> {
        buf[8 + k * n * 8..8 + (k + 1) * n * 8]
            .chunks_exact(8)
            .map(|c| i64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]))
            .collect()
    };
    let cols = Cols {
        o: col(0),
        h: col(1),
        l: col(2),
        c: col(3),
        qv: col(4),
    };
    let mut pos = 8 + 5 * n * 8;
    let nf = u32_at(buf, pos)? as usize;
    pos += 4;
    let mut fund = Vec::with_capacity(nf);
    for _ in 0..nf {
        fund.push(Fund {
            min: i64_at(buf, pos)? as u32,
            rate_e8: i64_at(buf, pos + 8)?,
            mark: i64_at(buf, pos + 16)?,
        });
        pos += 24;
    }
    Ok((n, cols, fund))
}

/// The reference header: (t0_ms, end_ms, fund_last_min, store path).
pub struct RefHead {
    pub t0_ms: i64,
    pub end_ms: i64,
    pub fund_last_min: i64,
    pub store: PathBuf,
}

fn parse_ref(buf: &[u8]) -> Result<RefHead> {
    let len = u32_at(buf, 32)? as usize;
    let p = buf.get(36..36 + len).context("truncated path")?;
    Ok(RefHead {
        t0_ms: i64_at(buf, 8)?,
        end_ms: i64_at(buf, 16)?,
        fund_last_min: i64_at(buf, 24)?,
        store: PathBuf::from(std::str::from_utf8(p).context("path utf-8")?),
    })
}

/// Reference file bytes (as the Python builder `tools/p42/bars42.py` writes them).
pub fn ref_bytes(n_min: usize, h: &RefHead) -> Vec<u8> {
    let p = h.store.to_string_lossy();
    let mut v = Vec::with_capacity(36 + p.len());
    v.extend_from_slice(&MAGIC_REF);
    v.extend_from_slice(&(n_min as u32).to_le_bytes());
    v.extend_from_slice(&h.t0_ms.to_le_bytes());
    v.extend_from_slice(&h.end_ms.to_le_bytes());
    v.extend_from_slice(&h.fund_last_min.to_le_bytes());
    v.extend_from_slice(&(p.len() as u32).to_le_bytes());
    v.extend_from_slice(p.as_bytes());
    v
}

fn read_ref(buf: &[u8], n: usize) -> Result<(usize, Cols, Vec<Fund>)> {
    let h = parse_ref(buf)?;
    ensure!(
        h.t0_ms == t0_ms(),
        "grid start {} ≠ P42_T0 {} (the window's T0 must be set)",
        h.t0_ms,
        t0_ms()
    );
    ensure!(h.t0_ms % DAY_MS == 0, "t0 not a UTC midnight");
    let st = fs::read(&h.store).with_context(|| h.store.display().to_string())?;
    ensure!(
        st.get(..4) == Some(&MAGIC_STORE[..]),
        "{}: не .m42",
        h.store.display()
    );
    let nd = u32_at(&st, 4)? as usize;
    let nf = u32_at(&st, 8)? as usize;
    let mut cols = Cols {
        o: vec![0; n],
        h: vec![0; n],
        l: vec![0; n],
        c: vec![0; n],
        qv: vec![0; n],
    };
    let t0_min = h.t0_ms / MIN_MS;
    let end_min = (h.end_ms / MIN_MS).min(t0_min + n as i64);
    let mut day = [0i64; 5 * DAY_MIN];
    for k in 0..nd {
        let e = 12 + k * 12;
        let d = i64::from(u32_at(&st, e)? as i32);
        let (off, len) = (u32_at(&st, e + 4)? as usize, u32_at(&st, e + 8)? as usize);
        let (m0, m1) = (d * DAY_MIN as i64, (d + 1) * DAY_MIN as i64);
        let (a, b) = (m0.max(t0_min), m1.min(end_min));
        if a >= b {
            continue;
        }
        let z = st.get(off..off + len).context("chunk out of file")?;
        decode_day(z, &mut day).with_context(|| format!("{} day {d}", h.store.display()))?;
        for m in a..b {
            let (i, j) = ((m - t0_min) as usize, (m - m0) as usize);
            cols.o[i] = day[j];
            cols.h[i] = day[DAY_MIN + j];
            cols.l[i] = day[2 * DAY_MIN + j];
            cols.c[i] = day[3 * DAY_MIN + j];
            cols.qv[i] = day[4 * DAY_MIN + j];
        }
    }
    let fpos = 12 + nd * 12;
    let mut fund = Vec::new();
    for k in 0..nf {
        let p = fpos + k * 24;
        let m = i64_at(&st, p)?;
        if m >= t0_min && m <= h.fund_last_min && m - t0_min < n as i64 {
            fund.push(Fund {
                min: (m - t0_min) as u32,
                rate_e8: i64_at(&st, p + 8)?,
                mark: i64_at(&st, p + 16)?,
            });
        }
    }
    Ok((n, cols, fund))
}

fn zz(x: i64) -> u64 {
    ((x << 1) ^ (x >> 63)) as u64
}

fn unzz(u: u64) -> i64 {
    ((u >> 1) as i64) ^ -((u & 1) as i64)
}

/// One day chunk → `out` = o, h, l, c, qv (1440 each).
pub fn decode_day(z: &[u8], out: &mut [i64; 5 * DAY_MIN]) -> Result<()> {
    let raw = zstd::bulk::decompress(z, 5 * 8 * DAY_MIN).context("zstd")?;
    ensure!(raw.len() == 5 * 8 * DAY_MIN, "chunk length {}", raw.len());
    let mut d = [0i64; 5 * DAY_MIN];
    for k in 0..5 {
        for i in 0..DAY_MIN {
            let mut u = 0u64;
            for b in 0..8 {
                u |= u64::from(raw[k * 8 * DAY_MIN + b * DAY_MIN + i]) << (8 * b);
            }
            d[k * DAY_MIN + i] = unzz(u);
        }
    }
    let (mut pc, mut pq) = (0i64, 0i64);
    for i in 0..DAY_MIN {
        let o = d[i] + pc;
        let c = d[3 * DAY_MIN + i] + o;
        out[i] = o;
        out[DAY_MIN + i] = d[DAY_MIN + i] + o.max(c);
        out[2 * DAY_MIN + i] = o.min(c) - d[2 * DAY_MIN + i];
        out[3 * DAY_MIN + i] = c;
        let q = d[4 * DAY_MIN + i] + pq;
        out[4 * DAY_MIN + i] = q;
        (pc, pq) = (c, q);
    }
    Ok(())
}

/// The inverse of `decode_day` (the Python builder writes the same bytes; used by tests and `b42-expand` checks).
pub fn encode_day(day: &[i64; 5 * DAY_MIN], level: i32) -> Result<Vec<u8>> {
    let mut raw = vec![0u8; 5 * 8 * DAY_MIN];
    let (mut pc, mut pq) = (0i64, 0i64);
    for i in 0..DAY_MIN {
        let (o, h, l, c, q) = (
            day[i],
            day[DAY_MIN + i],
            day[2 * DAY_MIN + i],
            day[3 * DAY_MIN + i],
            day[4 * DAY_MIN + i],
        );
        let dv = [o - pc, h - o.max(c), o.min(c) - l, c - o, q - pq];
        for (k, v) in dv.iter().enumerate() {
            let u = zz(*v);
            for b in 0..8 {
                raw[k * 8 * DAY_MIN + b * DAY_MIN + i] = (u >> (8 * b)) as u8;
            }
        }
        (pc, pq) = (c, q);
    }
    zstd::bulk::compress(&raw, level).context("zstd")
}

/// `.m42` bytes from day chunks `(abs_day, chunk)` (ascending) and funding rows `(abs_min, rate_e8, mark)` (ascending).
pub fn store_bytes(days: &[(i32, Vec<u8>)], fund: &[(i64, i64, i64)]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(&MAGIC_STORE);
    v.extend_from_slice(&(days.len() as u32).to_le_bytes());
    v.extend_from_slice(&(fund.len() as u32).to_le_bytes());
    let mut off = 12 + days.len() * 12 + fund.len() * 24;
    for (d, z) in days {
        v.extend_from_slice(&d.to_le_bytes());
        v.extend_from_slice(&(off as u32).to_le_bytes());
        v.extend_from_slice(&(z.len() as u32).to_le_bytes());
        off += z.len();
    }
    for (m, r, k) in fund {
        v.extend_from_slice(&m.to_le_bytes());
        v.extend_from_slice(&r.to_le_bytes());
        v.extend_from_slice(&k.to_le_bytes());
    }
    for (_, z) in days {
        v.extend_from_slice(z);
    }
    v
}

/// `breakout b42-expand`: every `.b42` of `cache` (either kind) → a full `B42\x01` file in `out` (the gate against the old files; a rollback).
pub fn expand(cache: &Path, out: &Path) -> Result<usize> {
    fs::create_dir_all(out)?;
    let mut n = 0;
    for (name, p) in super::data::cache_files(cache, None)? {
        let (nm, cols, fund) = read_b42(&p)?;
        fs::write(
            out.join(format!("{name}.b42")),
            full_bytes(nm, &cols, &fund),
        )?;
        n += 1;
    }
    Ok(n)
}

/// Full `B42\x01` bytes (= `data::write_cache`).
pub fn full_bytes(n: usize, cols: &Cols, fund: &[Fund]) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + 5 * 8 * n + 4 + fund.len() * 24);
    out.extend_from_slice(&MAGIC_FULL);
    out.extend_from_slice(&(n as u32).to_le_bytes());
    for col in [&cols.o, &cols.h, &cols.l, &cols.c, &cols.qv] {
        for v in col.iter() {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
    out.extend_from_slice(&(fund.len() as u32).to_le_bytes());
    for f in fund {
        out.extend_from_slice(&i64::from(f.min).to_le_bytes());
        out.extend_from_slice(&f.rate_e8.to_le_bytes());
        out.extend_from_slice(&f.mark.to_le_bytes());
    }
    out
}

/// Existing `.m42` → (days `(abs_day, chunk)`, funding rows); a missing file — empty.
/// Day chunks `(abs_day, chunk)` and funding rows `(abs_min, rate_e8, mark)` of a store file.
type StoreParts = (Vec<(i32, Vec<u8>)>, Vec<(i64, i64, i64)>);

fn read_store(p: &Path) -> Result<StoreParts> {
    let Ok(st) = fs::read(p) else {
        return Ok((Vec::new(), Vec::new()));
    };
    ensure!(
        st.get(..4) == Some(&MAGIC_STORE[..]),
        "{}: не .m42",
        p.display()
    );
    let nd = u32_at(&st, 4)? as usize;
    let nf = u32_at(&st, 8)? as usize;
    let mut days = Vec::with_capacity(nd);
    for k in 0..nd {
        let e = 12 + k * 12;
        let (d, off, len) = (
            u32_at(&st, e)? as i32,
            u32_at(&st, e + 4)? as usize,
            u32_at(&st, e + 8)? as usize,
        );
        days.push((
            d,
            st.get(off..off + len)
                .context("chunk out of file")?
                .to_vec(),
        ));
    }
    let fp = 12 + nd * 12;
    let mut fund = Vec::with_capacity(nf);
    for k in 0..nf {
        let q = fp + k * 24;
        fund.push((i64_at(&st, q)?, i64_at(&st, q + 8)?, i64_at(&st, q + 16)?));
    }
    Ok((days, fund))
}

/// What `add_klines` did for one coin.
#[derive(Debug, Default, Clone)]
pub struct AddStat {
    pub name: String,
    pub files: usize,
    pub added: usize,
    pub same: usize,
    /// TK-913: lines skipped by `parse_day` (bad + out of the grid).
    pub skipped: usize,
}

/// TK-899 / TK-901: daily klines zips `<src>/<SYM>/<SYM>-1m-<day>.zip` of the grid days (`P42_T0` + 80 days) → day chunks of `<store>/<SYM>.m42`
/// (parsed exactly as `convert` parses `<day>.csv`: `data::parse_day`). A day already in the store must decode to the same minute bars (else: stop);
/// funding rows of the store are kept. One process = one grid; a year = several runs with consecutive `P42_T0`.
pub fn add_klines(src: &Path, store: &Path, threads: usize) -> Result<Vec<AddStat>> {
    fs::create_dir_all(store)?;
    let mut names: Vec<String> = fs::read_dir(src)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    names.sort();
    let res = super::par_map(&names, threads, |n| add_one(src, store, n));
    res.into_iter().collect()
}

fn add_one(src: &Path, store: &Path, name: &str) -> Result<AddStat> {
    use super::data::{day_string, parse_day, DAYS_TOTAL, N_MIN};
    let mut cols = Cols::new();
    let mut st = AddStat {
        name: name.to_string(),
        ..Default::default()
    };
    let mut dec = libdeflater::Decompressor::new();
    for d in 0..DAYS_TOTAL {
        let z = src
            .join(name)
            .join(format!("{name}-1m-{}.zip", day_string(d)));
        if !z.exists() {
            continue;
        }
        let csv = super::store_fill::unzip_one(&z, &mut dec)
            .map_err(|e| anyhow::anyhow!("{}: {e}", z.display()))?;
        let ds = parse_day(&csv, &mut cols).with_context(|| z.display().to_string())?;
        ds.warn(&z.display().to_string());
        st.skipped += ds.skipped();
        st.files += 1;
    }
    if st.files == 0 {
        return Ok(st);
    }
    let p = store.join(format!("{name}.m42"));
    let (old, fund) = read_store(&p)?;
    let mut days: std::collections::BTreeMap<i32, Vec<u8>> = old.into_iter().collect();
    let t0_day = (t0_ms() / DAY_MS) as i32;
    let mut blk = [0i64; 5 * DAY_MIN];
    let mut have = [0i64; 5 * DAY_MIN];
    for gd in 0..N_MIN / DAY_MIN {
        let r = gd * DAY_MIN..(gd + 1) * DAY_MIN;
        if cols.o[r.clone()].iter().all(|&x| x == 0) {
            continue;
        }
        for (k, col) in [&cols.o, &cols.h, &cols.l, &cols.c, &cols.qv]
            .iter()
            .enumerate()
        {
            blk[k * DAY_MIN..(k + 1) * DAY_MIN].copy_from_slice(&col[r.clone()]);
        }
        let d = t0_day + gd as i32;
        if let Some(z) = days.get(&d) {
            decode_day(z, &mut have)?;
            ensure!(
                have == blk,
                "{name} day {}: the store differs from the klines",
                day_string(gd)
            );
            st.same += 1;
        } else {
            days.insert(d, encode_day(&blk, 19)?);
            st.added += 1;
        }
    }
    if st.added > 0 {
        let v: Vec<(i32, Vec<u8>)> = days.into_iter().collect();
        let tmp = store.join(format!(".{name}.m42.tmp"));
        fs::write(&tmp, store_bytes(&v, &fund))?;
        fs::rename(&tmp, &p)?;
    }
    Ok(st)
}

/// What `add_funding` did for one coin.
#[derive(Debug, Default, Clone)]
pub struct FundStat {
    pub name: String,
    /// The coin has no `.m42` in the store: nothing written.
    pub no_store: bool,
    pub appended: usize,
    /// Rows of the csv at or before the store's last row that the store already holds (and that are equal).
    pub same: usize,
    /// Rows of the csv before the store's last row that the store does not hold (not inserted: the old block stays byte-identical).
    pub inside_missing: usize,
}

/// Funding rows of an endpoint-format csv (`funding_time,funding_rate,mark_price,rate_type`, ms / 8-digit decimals) → `(abs_min, rate_e8, mark_e8)`,
/// ascending, one row per minute (the first of equal minutes wins); header and blank lines skipped, no grid filter.
fn parse_funding_abs(buf: &[u8]) -> Result<Vec<(i64, i64, i64)>> {
    use super::data::parse_dec;
    let mut v: Vec<(i64, i64, i64)> = Vec::new();
    for line in buf.split(|&c| c == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.first().is_none_or(|c| !c.is_ascii_digit()) {
            continue;
        }
        let mut f = line.split(|&c| c == b',');
        let (Some(t), Some(r), Some(m)) = (f.next(), f.next(), f.next()) else {
            bail!("funding: too few fields");
        };
        v.push((
            parse_dec(t, 0).context("funding_time")? / MIN_MS,
            parse_dec(r, 8).context("funding_rate")?,
            parse_dec(m, 8).context("mark_price")?,
        ));
    }
    v.sort_by_key(|x| x.0);
    v.dedup_by_key(|x| x.0);
    Ok(v)
}

/// TK-1125: extend the funding block of `<store>/<SYM>.m42` with the rows of `<funding>/<SYM>.csv` that come after the store's last row. A row of the csv at or before
/// the store's last row must equal the store's row (else stop: the source and the store disagree); one the store does not hold is counted, not inserted. The day chunks
/// and the old funding rows are copied as they are; the file is rewritten (tmp + rename) only when a row was appended. A coin without an `.m42` is skipped.
pub fn add_funding(funding: &Path, store: &Path, threads: usize) -> Result<Vec<FundStat>> {
    let mut names: Vec<String> = fs::read_dir(funding)?
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            e.file_name()
                .to_str()
                .and_then(|n| n.strip_suffix(".csv"))
                .map(str::to_string)
        })
        .collect();
    names.sort();
    let res = super::par_map(&names, threads, |n| fund_one(funding, store, n));
    res.into_iter().collect()
}

fn fund_one(funding: &Path, store: &Path, name: &str) -> Result<FundStat> {
    let mut st = FundStat {
        name: name.to_string(),
        ..Default::default()
    };
    let p = store.join(format!("{name}.m42"));
    if !p.exists() {
        st.no_store = true;
        return Ok(st);
    }
    let csv = parse_funding_abs(&fs::read(funding.join(format!("{name}.csv")))?)
        .with_context(|| format!("{name}.csv"))?;
    let (days, mut fund) = read_store(&p)?;
    let last = fund.last().map_or(i64::MIN, |f| f.0);
    let mut new = Vec::new();
    for row in csv {
        if row.0 > last {
            new.push(row);
            continue;
        }
        match fund.binary_search_by_key(&row.0, |f| f.0) {
            Ok(i) => {
                let have = fund.get(i).context("funding row index")?;
                ensure!(
                    *have == row,
                    "{name} funding at minute {}: the store has ({}, {}), the csv ({}, {})",
                    row.0,
                    have.1,
                    have.2,
                    row.1,
                    row.2
                );
                st.same += 1;
            }
            Err(_) => st.inside_missing += 1,
        }
    }
    st.appended = new.len();
    if new.is_empty() {
        return Ok(st);
    }
    fund.extend(new);
    let tmp = store.join(format!(".{name}.m42.tmp"));
    fs::write(&tmp, store_bytes(&days, &fund))?;
    fs::rename(&tmp, &p)?;
    Ok(st)
}

/// `bars-ref`: a window cache of references for the grid `P42_T0` + 80 days: every `.m42` of `store` with a day inside [T0, end) (or the `only` coins)
/// → `<out>/<SYM>.b42`; bars cut at `end_day` (exclusive), funding — all store rows of the grid.
pub fn write_refs(
    store: &Path,
    out: &Path,
    end_day: &str,
    only: Option<&[String]>,
) -> Result<usize> {
    use super::data::N_MIN;
    let end = chrono::NaiveDate::parse_from_str(end_day, "%Y-%m-%d")
        .context("end day")?
        .and_hms_opt(0, 0, 0)
        .context("end")?
        .and_utc()
        .timestamp_millis();
    let t0 = t0_ms();
    ensure!(end > t0, "end ≤ T0");
    fs::create_dir_all(out)?;
    let mut n = 0;
    let mut files: Vec<PathBuf> = fs::read_dir(store)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("m42"))
        .collect();
    files.sort();
    for p in files {
        let Some(name) = p.file_stem().and_then(|x| x.to_str()) else {
            continue;
        };
        if only.is_some_and(|o| !o.iter().any(|x| x == name)) {
            continue;
        }
        let (days, _) = read_store(&p)?;
        let (a, b) = (
            (t0 / DAY_MS) as i32,
            (end.min(t0 + N_MIN as i64 * MIN_MS) / DAY_MS) as i32,
        );
        if !days.iter().any(|(d, _)| (a..b).contains(d)) {
            continue;
        }
        let h = RefHead {
            t0_ms: t0,
            end_ms: end,
            fund_last_min: t0 / MIN_MS + N_MIN as i64 - 1,
            store: fs::canonicalize(&p)?,
        };
        fs::write(out.join(format!("{name}.b42")), ref_bytes(N_MIN, &h))?;
        n += 1;
    }
    Ok(n)
}
