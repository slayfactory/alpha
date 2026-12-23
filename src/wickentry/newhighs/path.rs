//! The compact path of one coin: the prints around its blows, so that the entries never open the tick store again. Of a run of prints with one price and one aggressor side only the first and the last are kept:
//! the price standing at any time and the close of any bar read as on the whole tape. "The first print at or after a time" does not inside a run: the run's last print is met instead, later, and "the worst print of
//! a millisecond" is then read of that later millisecond (1 of 749 E3 lots differed from the raw prints; the mean moved by 0.001 R).

use super::event::Tape;
use anyhow::{Context, Result};
use std::path::Path;

/// The prints kept so far, fed in time order.
#[derive(Default)]
pub struct Writer {
    out: Vec<u8>,
    last_kept: (i64, i64),
    /// the last print of the run being read, not yet written
    pending: Option<(i64, i64, bool)>,
    run: Option<(i64, bool)>,
    /// prints at or before this time are in already
    pub upto: i64,
}

fn varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push(u8::try_from(v & 0x7F).unwrap_or(0) | 0x80);
        v >>= 7;
    }
    out.push(u8::try_from(v).unwrap_or(0));
}

fn zigzag(v: i64) -> u64 {
    u64::from_ne_bytes(((v << 1) ^ (v >> 63)).to_ne_bytes())
}

fn unzigzag(v: u64) -> i64 {
    i64::from_ne_bytes((v >> 1).to_ne_bytes()) ^ -i64::from_ne_bytes((v & 1).to_ne_bytes())
}

impl Writer {
    fn put(&mut self, t: i64, p: i64, bm: bool) {
        let dt = u64::try_from(t - self.last_kept.0).unwrap_or(0);
        varint(&mut self.out, (dt << 1) | u64::from(bm));
        varint(&mut self.out, zigzag(p - self.last_kept.1));
        self.last_kept = (t, p);
    }

    fn push(&mut self, t: i64, p: i64, bm: bool) {
        if self.run == Some((p, bm)) {
            self.pending = Some((t, p, bm));
            return;
        }
        if let Some((t1, p1, b1)) = self.pending.take() {
            self.put(t1, p1, b1);
        }
        self.run = Some((p, bm));
        self.put(t, p, bm);
    }

    /// The prints of `tape` with `from <= t <= to` not written yet.
    pub fn take(&mut self, tape: &Tape, from: i64, to: i64) {
        let start = tape.at_or_after(from.max(self.upto.saturating_add(1)));
        for k in start..tape.len() {
            let t = tape.time(k);
            if t > to {
                break;
            }
            self.push(t, tape.price(k), tape.bm.get(k).copied().unwrap_or(false));
        }
        self.upto = self.upto.max(to);
    }

    /// The file, zstd level 3.
    pub fn write(mut self, path: &Path) -> Result<u64> {
        if let Some((t, p, bm)) = self.pending.take() {
            self.put(t, p, bm);
        }
        let z = zstd::stream::encode_all(self.out.as_slice(), 3)?;
        std::fs::write(path, &z).with_context(|| format!("write {}", path.display()))?;
        Ok(u64::try_from(z.len()).unwrap_or(0))
    }
}

fn read_varint(it: &mut std::slice::Iter<u8>) -> Option<u64> {
    let (mut v, mut shift) = (0u64, 0u32);
    for &b in it {
        v |= u64::from(b & 0x7F) << shift;
        if b < 0x80 {
            return Some(v);
        }
        shift += 7;
    }
    None
}

/// The kept prints of a path file as a tape (`v` is left empty: no rule of the entries reads it).
pub fn read(path: &Path) -> Result<Tape> {
    let z = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    Ok(decode(&zstd::stream::decode_all(z.as_slice())?))
}

fn decode(raw: &[u8]) -> Tape {
    let mut tape = Tape::default();
    let (mut t, mut p) = (0i64, 0i64);
    let mut it = raw.iter();
    while let (Some(a), Some(b)) = (read_varint(&mut it), read_varint(&mut it)) {
        t += i64::try_from(a >> 1).unwrap_or(0);
        p += unzigzag(b);
        tape.t.push(t);
        tape.p.push(p);
        tape.pf.push(crate::wickwalk::num::f64_from_i64(p) / 1e8);
        tape.bm.push(a & 1 == 1);
    }
    tape.v = vec![0.0; tape.t.len()];
    tape
}
