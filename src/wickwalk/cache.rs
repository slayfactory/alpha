//! The per-window cache of the walker: for every window (one coin, one burst window of the engine run) the prints of the tape slice from the first fill on (`k0` = the index of that print in the whole slice), the tick,
//! the grid origin `w0` and the three 1-s arrays of `grid_filter` (`y`, centre `c`, sigma `sg`, from second 0 of the grid: the centre with memory is a recursion from the start of the grid).
//! The prints before the first fill are the filter's warm-up: they are read once, when the cache is built, and never again. A walk reads the exit only at and after the first entry, so the tail is all it needs.
//!
//! File (little endian): `b"WKC1"`, `u32` windows; per window: `u32` coin, `u32` k0, `u32` nt, `u32` ns1, `f64` D, `f64` wend, `f64` src, `i64` w0, `f64` tick, then `t[nt]` `i64`, `p[nt]` `f64`, `y[ns1]`, `c[ns1]`, `sg[ns1]` `f64`.

use anyhow::{anyhow, bail, Result};
use std::io::{Read, Write};

pub const MAGIC: &[u8; 4] = b"WKC1";

pub struct WinCache {
    pub coin: u32,
    pub d: f64,
    pub wend: f64,
    pub src: f64,
    pub w0: i64,
    pub tick: f64,
    /// Index of `t[0]` in the whole tape slice (the absolute exit index = the walker's index + `k0`).
    pub k0: usize,
    pub t: Vec<i64>,
    pub p: Vec<f64>,
    pub y: Vec<f64>,
    pub c: Vec<f64>,
    pub sg: Vec<f64>,
}

fn put_f64s(b: &mut Vec<u8>, v: &[f64]) {
    for x in v {
        b.extend_from_slice(&x.to_le_bytes());
    }
}

impl WinCache {
    pub fn encode(&self, b: &mut Vec<u8>) -> Result<()> {
        let n32 = |n: usize| {
            u32::try_from(n).map_err(|_| anyhow!("cache window too large: {n} does not fit a u32"))
        };
        b.extend_from_slice(&self.coin.to_le_bytes());
        b.extend_from_slice(&n32(self.k0)?.to_le_bytes());
        b.extend_from_slice(&n32(self.t.len())?.to_le_bytes());
        b.extend_from_slice(&n32(self.y.len())?.to_le_bytes());
        b.extend_from_slice(&self.d.to_le_bytes());
        b.extend_from_slice(&self.wend.to_le_bytes());
        b.extend_from_slice(&self.src.to_le_bytes());
        b.extend_from_slice(&self.w0.to_le_bytes());
        b.extend_from_slice(&self.tick.to_le_bytes());
        for x in &self.t {
            b.extend_from_slice(&x.to_le_bytes());
        }
        put_f64s(b, &self.p);
        put_f64s(b, &self.y);
        put_f64s(b, &self.c);
        put_f64s(b, &self.sg);
        Ok(())
    }
}

pub fn write_header(w: &mut impl Write, n_windows: u32) -> Result<()> {
    w.write_all(MAGIC)?;
    w.write_all(&n_windows.to_le_bytes())?;
    Ok(())
}

struct Cur<'a> {
    b: &'a [u8],
    i: usize,
}

impl Cur<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8]> {
        let b = self.b;
        let Some(s) = self.i.checked_add(n).and_then(|e| b.get(self.i..e)) else {
            bail!("cache file truncated at byte {}", self.i);
        };
        self.i += n;
        Ok(s)
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?))
    }
    fn f64(&mut self) -> Result<f64> {
        Ok(f64::from_le_bytes(self.take(8)?.try_into()?))
    }
    fn i64(&mut self) -> Result<i64> {
        Ok(i64::from_le_bytes(self.take(8)?.try_into()?))
    }
    fn f64s(&mut self, n: usize) -> Result<Vec<f64>> {
        Ok(self
            .take(
                n.checked_mul(8)
                    .ok_or_else(|| anyhow!("cache count overflow"))?,
            )?
            .chunks_exact(8)
            .map(|c| f64::from_le_bytes(c.try_into().unwrap_or([0; 8])))
            .collect())
    }
    fn i64s(&mut self, n: usize) -> Result<Vec<i64>> {
        Ok(self
            .take(
                n.checked_mul(8)
                    .ok_or_else(|| anyhow!("cache count overflow"))?,
            )?
            .chunks_exact(8)
            .map(|c| i64::from_le_bytes(c.try_into().unwrap_or([0; 8])))
            .collect())
    }
}

/// Read a whole cache file.
pub fn read_all(r: &mut impl Read) -> Result<Vec<WinCache>> {
    let mut buf = Vec::new();
    r.read_to_end(&mut buf)?;
    if buf.len() < 8 || !buf.starts_with(MAGIC) {
        bail!("not a walker cache file (magic)");
    }
    let mut c = Cur { b: &buf, i: 4 };
    let nw = c.u32()? as usize;
    let mut out = Vec::with_capacity(nw);
    for _ in 0..nw {
        let coin = c.u32()?;
        let k0 = c.u32()? as usize;
        let nt = c.u32()? as usize;
        let ns1 = c.u32()? as usize;
        let d = c.f64()?;
        let wend = c.f64()?;
        let src = c.f64()?;
        let w0 = c.i64()?;
        let tick = c.f64()?;
        let t = c.i64s(nt)?;
        let p = c.f64s(nt)?;
        let y = c.f64s(ns1)?;
        let cc = c.f64s(ns1)?;
        let sg = c.f64s(ns1)?;
        out.push(WinCache {
            coin,
            d,
            wend,
            src,
            w0,
            tick,
            k0,
            t,
            p,
            y,
            c: cc,
            sg,
        });
    }
    if c.i != buf.len() {
        bail!("cache file has {} trailing bytes", buf.len() - c.i);
    }
    Ok(out)
}
