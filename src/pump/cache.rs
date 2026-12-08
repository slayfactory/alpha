//! Pass cache (TK-965): the whole market pass result in one binary file, loaded in seconds instead of a 15-minute pass.
//!
//! Layout (little-endian): `PSC1`, u64 key length, key bytes, u64 n_sections, u64 count[n_sections], then the sections back
//! to back (raw element bytes). Derived arrays (cumulative sums, second indexes, sparse tables) are recomputed on load with
//! the same sequential code as in the pass, so the loaded `Pass` is bit-identical (the dense book arrays are not cached;
//! only its counters).

use super::evc;
use super::pass::{Cfg, Pass, N_ETYPES};
use anyhow::Result;
use std::io::Write;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 4] = b"PSC1";
const N_META: usize = 19;
const N_SEC: usize = 20;
/// Element sizes of the sections (file order).
const SIZES: [usize; N_SEC] = [8, 8, 1, 8, 8, 4, 4, 2, 8, 8, 8, 4, 8, 8, 8, 1, 4, 4, 8, 8];

/// Plain-old-data element: no padding, any bit pattern valid (little-endian host).
trait Pod: Copy + Default + Send + Sync + 'static {}
impl Pod for u8 {}
impl Pod for u16 {}
impl Pod for u32 {}
impl Pod for u64 {}
impl Pod for i64 {}
impl Pod for f32 {}
impl Pod for f64 {}
impl Pod for [f32; 2] {}

fn as_bytes<T: Pod>(v: &[T]) -> &[u8] {
    // SAFETY: T is plain old data without padding; the byte view covers exactly the slice.
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), std::mem::size_of_val(v)) }
}

fn as_bytes_mut<T: Pod>(v: &mut [T]) -> &mut [u8] {
    // SAFETY: as above; every bit pattern is a valid T.
    unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr().cast::<u8>(), std::mem::size_of_val(v)) }
}

/// FNV-1a 64.
fn fnv(h: &mut u64, b: &[u8]) {
    for &x in b {
        *h ^= x as u64;
        *h = h.wrapping_mul(0x100_0000_01b3);
    }
}

/// Cache key: format version, ladder depth (a cache of another LADDER_USD must never load), stream dir, W, step, levels and a hash of the file list (names + sizes).
pub fn cache_key(stream: &Path, cfg: &Cfg) -> Result<String> {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let files = evc::list_hours(stream)?;
    for p in &files {
        fnv(
            &mut h,
            p.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .as_bytes(),
        );
        fnv(&mut h, &std::fs::metadata(p)?.len().to_le_bytes());
    }
    let dir = std::fs::canonicalize(stream).unwrap_or_else(|_| stream.to_path_buf());
    Ok(format!(
        "psc2|ladder{}|{}|{}|{}|{}|{}|{}|{:016x}",
        super::pass::LADDER_USD,
        dir.display(),
        cfg.w0_ns,
        cfg.w1_ns,
        cfg.step_e8,
        cfg.n_levels,
        files.len(),
        h
    ))
}

/// Default cache file next to the stream: `<stream>/pass-<hash of key>.bin` (several W / step settings do not collide).
pub fn cache_path(stream: &Path, key: &str) -> PathBuf {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    fnv(&mut h, key.as_bytes());
    stream.join(format!("pass-{h:016x}.bin"))
}

pub fn save(path: &Path, key: &str, p: &Pass) -> Result<()> {
    let m = &p.mk;
    let mut meta = vec![0u64; N_META];
    meta[0] = m.g0 as u64;
    meta[1] = p.late;
    meta[2..5].copy_from_slice(&p.top_check);
    for (k, r) in p.fill_bias.iter().enumerate() {
        for (j, x) in r.iter().enumerate() {
            meta[5 + 3 * k + j] = x.to_bits();
        }
    }
    meta[14] = p.fill_bias_skip;
    meta[15] = p.bad_trades;
    meta[16] = p.book.breaks;
    meta[17] = p.book.snaps;
    meta[18] = p.book.crossed;
    let tr_buy: Vec<u8> = m.tr_buy.iter().map(|&b| b as u8).collect();
    let ft: Vec<i64> = m.funding.iter().map(|x| x.0).collect();
    let fr: Vec<f64> = m.funding.iter().map(|x| x.1).collect();
    let secs: [&[u8]; N_SEC] = [
        as_bytes(&m.tr_ts),
        as_bytes(&m.tr_px),
        as_bytes(&tr_buy),
        as_bytes(&m.tr_usd),
        as_bytes(&m.b_ts),
        as_bytes(&m.b_lad),
        as_bytes(&m.lad_start),
        as_bytes(&m.lad_na),
        as_bytes(&m.lad),
        as_bytes(&m.mk_ts),
        as_bytes(&m.mk_px),
        as_bytes(&m.g_depth1),
        as_bytes(&ft),
        as_bytes(&fr),
        as_bytes(&p.dec.t),
        as_bytes(&p.dec.etype),
        as_bytes(&p.dec.feat),
        as_bytes(&p.dec.sigma5),
        as_bytes(&meta),
        as_bytes(&p.dec.event_counts),
    ];
    let tmp = path.with_extension("tmp");
    let mut w = std::io::BufWriter::with_capacity(1 << 22, std::fs::File::create(&tmp)?);
    w.write_all(MAGIC)?;
    w.write_all(&(key.len() as u64).to_le_bytes())?;
    w.write_all(key.as_bytes())?;
    w.write_all(&(N_SEC as u64).to_le_bytes())?;
    for (b, es) in secs.iter().zip(SIZES) {
        w.write_all(&((b.len() / es) as u64).to_le_bytes())?;
    }
    for b in secs {
        w.write_all(b)?;
    }
    w.flush()?;
    drop(w);
    std::fs::rename(&tmp, path)?;
    Ok(())
}

fn rd<T: Pod>(f: &std::fs::File, at: u64, n: usize) -> Result<Vec<T>> {
    let mut v = vec![T::default(); n];
    let b = as_bytes_mut(&mut v);
    let mut done = 0usize;
    while done < b.len() {
        // 64 MiB pieces: one pread moves below 2 GiB
        let e = (done + (64 << 20)).min(b.len());
        f.read_exact_at(&mut b[done..e], at + done as u64)?;
        done = e;
    }
    Ok(v)
}

/// Loads the cache when the file exists and its key matches; `Ok(None)` otherwise (the caller recomputes).
pub fn load(path: &Path, key: &str, cfg: Cfg) -> Result<Option<Pass>> {
    let Ok(f) = std::fs::File::open(path) else {
        return Ok(None);
    };
    let mut head = [0u8; 12];
    if f.read_exact_at(&mut head, 0).is_err() || &head[..4] != MAGIC {
        return Ok(None);
    }
    let kl = u64::from_le_bytes(head[4..12].try_into()?) as usize;
    if kl != key.len() {
        return Ok(None);
    }
    let mut kb = vec![0u8; kl];
    f.read_exact_at(&mut kb, 12)?;
    if kb != key.as_bytes() {
        return Ok(None);
    }
    let mut off = 12 + kl as u64;
    let mut cb = vec![0u8; 8 * (N_SEC + 1)];
    f.read_exact_at(&mut cb, off)?;
    let all: Vec<usize> = cb
        .chunks_exact(8)
        .map(|c| u64::from_le_bytes(c.try_into().expect("8 bytes")) as usize)
        .collect();
    if all[0] != N_SEC {
        return Ok(None);
    }
    let c = &all[1..];
    off += 8 * (N_SEC as u64 + 1);
    let mut st = [0u64; N_SEC];
    for k in 0..N_SEC {
        st[k] = off;
        off += (c[k] * SIZES[k]) as u64;
    }
    if f.metadata()?.len() != off {
        return Ok(None); // truncated / foreign file
    }
    let f = &f;
    let (st, c) = (&st, c);
    // three readers in parallel: the big per-trade / per-book arrays are the bulk
    let (a, b, d) = std::thread::scope(|sc| {
        let a = sc.spawn(|| -> Result<_> {
            Ok((
                rd::<i64>(f, st[0], c[0])?,
                rd::<i64>(f, st[1], c[1])?,
                rd::<u8>(f, st[2], c[2])?,
                rd::<f64>(f, st[3], c[3])?,
            ))
        });
        let b = sc.spawn(|| -> Result<_> {
            Ok((
                rd::<i64>(f, st[4], c[4])?,
                rd::<u32>(f, st[5], c[5])?,
                rd::<u32>(f, st[6], c[6])?,
                rd::<u16>(f, st[7], c[7])?,
                rd::<[f32; 2]>(f, st[8], c[8])?,
            ))
        });
        let d = sc.spawn(|| -> Result<_> {
            Ok((
                rd::<i64>(f, st[9], c[9])?,
                rd::<i64>(f, st[10], c[10])?,
                rd::<f32>(f, st[11], c[11])?,
                rd::<i64>(f, st[12], c[12])?,
                rd::<f64>(f, st[13], c[13])?,
                rd::<i64>(f, st[14], c[14])?,
                rd::<u8>(f, st[15], c[15])?,
                rd::<f32>(f, st[16], c[16])?,
                rd::<f32>(f, st[17], c[17])?,
                rd::<u64>(f, st[18], c[18])?,
                rd::<u64>(f, st[19], c[19])?,
            ))
        });
        let j = |e: Box<dyn std::any::Any + Send>| anyhow::anyhow!("cache reader panicked: {e:?}");
        (
            a.join().map_err(j).and_then(|r| r),
            b.join().map_err(j).and_then(|r| r),
            d.join().map_err(j).and_then(|r| r),
        )
    });
    let (tr_ts, tr_px, tr_buy, tr_usd) = a?;
    let (b_ts, b_lad, lad_start, lad_na, lad) = b?;
    let (mk_ts, mk_px, g_depth1, ft, fr, d_t, d_etype, d_feat, d_sigma5, meta, ec) = d?;
    if meta.len() != N_META || ec.len() != N_ETYPES {
        return Ok(None);
    }
    let mut p = Pass::new(cfg);
    let m = &mut p.mk;
    m.tr_ts = tr_ts;
    m.tr_px = tr_px;
    m.tr_buy = tr_buy.iter().map(|&b| b != 0).collect();
    m.tr_usd = tr_usd;
    m.b_ts = b_ts;
    m.b_lad = b_lad;
    m.lad_start = lad_start;
    m.lad_na = lad_na;
    m.lad = lad;
    m.mk_ts = mk_ts;
    m.mk_px = mk_px;
    m.g_depth1 = g_depth1;
    m.funding = ft.into_iter().zip(fr).collect();
    m.g0 = meta[0] as i64;
    m.rebuild_cums();
    m.build_sec_index();
    p.dec.t = d_t;
    p.dec.etype = d_etype;
    p.dec.feat = d_feat;
    p.dec.sigma5 = d_sigma5;
    p.dec.event_counts.copy_from_slice(&ec);
    p.late = meta[1];
    p.top_check.copy_from_slice(&meta[2..5]);
    for k in 0..3 {
        for j in 0..3 {
            p.fill_bias[k][j] = f64::from_bits(meta[5 + 3 * k + j]);
        }
    }
    p.fill_bias_skip = meta[14];
    p.bad_trades = meta[15];
    p.book.breaks = meta[16];
    p.book.snaps = meta[17];
    p.book.crossed = meta[18];
    Ok(Some(p))
}
