//! The stored prints of one day (tick store v2, `src/breakout/store.rs`) turned into raw `@trade` frames.

use std::fmt::Write as _;
use std::path::PathBuf;

const HEAD: usize = 96;
const HOUR: u32 = 3_600_000;
/// 2026-12-04 00:00 UTC, ms.
pub const DAY0: i64 = 1_796_342_400_000;

struct Print {
    off: u32,
    coin: u16,
    buyer_maker: bool,
    px: i64,
    qty: u64,
}

fn varint(b: &[u8], i: &mut usize) -> u64 {
    let (mut r, mut s) = (0u64, 0);
    loop {
        let c = b[*i];
        *i += 1;
        r |= u64::from(c & 0x7f) << s;
        if c < 0x80 {
            return r;
        }
        s += 7;
    }
}

struct File {
    raw: Vec<u8>,
    qraw: Vec<u8>,
    n: usize,
    qty_dec: u32,
    qty_step: u64,
}

fn open(p: &PathBuf) -> File {
    let b = std::fs::read(p).expect("store file");
    let u32_at = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize;
    let (n, raw_a, comp_a) = (u32_at(28), u32_at(64), u32_at(68));
    let (raw_q, comp_q) = (u32_at(88), u32_at(92));
    assert_eq!(b.len(), HEAD + comp_a + comp_q, "{}", p.display());
    File {
        raw: zstd::bulk::decompress(&b[HEAD..HEAD + comp_a], raw_a).unwrap(),
        qraw: zstd::bulk::decompress(&b[HEAD + comp_a..], raw_q).unwrap(),
        n,
        qty_dec: u32_at(76) as u32,
        qty_step: u64::from_le_bytes(b[80..88].try_into().unwrap()),
    }
}

impl File {
    fn each(&self, mut f: impl FnMut(u32, i64, bool, u64)) {
        let mut px = i64::from_le_bytes(self.raw[0..8].try_into().unwrap());
        let g = i64::from_le_bytes(self.raw[8..16].try_into().unwrap());
        let (mut off, mut i, mut j) = (0u64, 16, 0);
        for _ in 0..self.n {
            let z = varint(&self.raw, &mut i);
            px += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g;
            let w = varint(&self.raw, &mut i);
            off += w >> 1;
            let q = varint(&self.qraw, &mut j) * self.qty_step;
            f(off as u32, px, w & 1 == 1, q);
        }
    }
}

/// Fixed point with `dec` places as the exchange writes it (trailing zeros kept to `dec`).
fn dec(out: &mut String, v: u64, dec: u32) {
    let k = 10u64.pow(dec);
    let _ = write!(out, "{}", v / k);
    if dec > 0 {
        let _ = write!(out, ".{:0w$}", v % k, w = dec as usize);
    }
}

pub struct Hour {
    pub coins: Vec<String>,
    /// All frames back to back; `at[i]..at[i + 1]` is frame `i`.
    pub bytes: Vec<u8>,
    pub at: Vec<usize>,
    pub hour: u32,
    /// The busiest second of the hour: first frame and count.
    pub sec: (usize, usize),
}

impl Hour {
    pub fn len(&self) -> usize {
        self.at.len() - 1
    }
    pub fn frame(&self, i: usize) -> &[u8] {
        &self.bytes[self.at[i]..self.at[i + 1]]
    }
}

pub fn load(store: &str, date: &str) -> Hour {
    let mut coins: Vec<String> = std::fs::read_dir(store)
        .expect("store")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|c| c.is_ascii() && path(store, c, date).exists())
        .collect();
    coins.sort();
    let mut per_hour = [0usize; 24];
    for c in &coins {
        open(&path(store, c, date)).each(|off, _, _, _| per_hour[(off / HOUR) as usize] += 1);
    }
    let hour = (0..24).max_by_key(|&h| per_hour[h]).unwrap() as u32;
    let mut v = Vec::with_capacity(per_hour[hour as usize]);
    let mut decs = Vec::with_capacity(coins.len());
    for (k, c) in coins.iter().enumerate() {
        let f = open(&path(store, c, date));
        decs.push(f.qty_dec);
        f.each(|off, px, buyer_maker, qty| {
            if off / HOUR == hour {
                v.push(Print {
                    off,
                    coin: k as u16,
                    buyer_maker,
                    px,
                    qty,
                });
            }
        });
    }
    // Stable: one coin's prints of one ms keep the tape's order.
    v.sort_by_key(|p| p.off);

    let mut secs = vec![0usize; 3600];
    v.iter()
        .for_each(|p| secs[((p.off % HOUR) / 1000) as usize] += 1);
    let best = (0..3600).max_by_key(|&s| secs[s]).unwrap();
    let sec = (secs[..best].iter().sum(), secs[best]);

    let lower: Vec<String> = coins.iter().map(|c| c.to_lowercase()).collect();
    let mut bytes = Vec::with_capacity(v.len() * 180);
    let mut at = Vec::with_capacity(v.len() + 1);
    let mut s = String::new();
    at.push(0);
    for (i, p) in v.iter().enumerate() {
        let c = p.coin as usize;
        let t = DAY0 + i64::from(p.off);
        s.clear();
        let _ = write!(
            s,
            r#"{{"stream":"{}@trade","data":{{"e":"trade","E":{},"T":{t},"s":"{}","t":{},"p":""#,
            lower[c],
            t + 2,
            coins[c],
            100_000_000 + i
        );
        let mut px = p.px as u64;
        let mut places = 8;
        while places > 2 && px % 10 == 0 {
            px /= 10;
            places -= 1;
        }
        dec(&mut s, px, places);
        s.push_str(r#"","q":""#);
        dec(&mut s, p.qty, decs[c]);
        let _ = write!(s, r#"","X":"MARKET","m":{}}}}}"#, p.buyer_maker);
        bytes.extend_from_slice(s.as_bytes());
        at.push(bytes.len());
    }
    Hour {
        coins,
        bytes,
        at,
        hour,
        sec,
    }
}

fn path(store: &str, coin: &str, date: &str) -> PathBuf {
    PathBuf::from(format!("{store}/{coin}/{coin}-{date}.tk"))
}
