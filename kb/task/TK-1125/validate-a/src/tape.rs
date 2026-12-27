//! Reader of the tick store (`TK42` v2, the format text of `src/breakout/store.rs`) and the calendar.
use std::fs;

pub const DAY: i64 = 86_400_000;

#[derive(Clone, Copy, Debug)]
pub struct Tk {
    /// Price x 1e8.
    pub px: i64,
    /// Milliseconds since 1970 (UTC).
    pub t: i64,
    /// The buyer rested, so the taker sold.
    pub sold: bool,
}

pub struct Day {
    pub tk: Vec<Tk>,
    /// Coins of each print; empty when read without quantities.
    pub q: Vec<f64>,
    /// Common divisor of the day's price moves = the price step as far as prints say it.
    pub step: i64,
}

fn var(b: &[u8], i: &mut usize) -> u64 {
    let (mut r, mut s) = (0u64, 0u32);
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

fn u32_at(b: &[u8], o: usize) -> usize {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize
}

pub fn read(root: &str, coin: &str, date: &str, day0: i64, qty: bool) -> Option<Day> {
    let b = fs::read(format!("{root}/{coin}/{coin}-{date}.tk")).ok()?;
    if b.len() < 96 || &b[..4] != b"TK42" || u32_at(&b, 4) != 2 {
        panic!("{coin} {date}: not a v2 file");
    }
    let (n, raw_a, comp_a) = (u32_at(&b, 28), u32_at(&b, 64), u32_at(&b, 68));
    let (dec, raw_q, comp_q) = (u32_at(&b, 76), u32_at(&b, 88), u32_at(&b, 92));
    let qstep = u64::from_le_bytes(b[80..88].try_into().unwrap());
    let a = zstd::bulk::decompress(&b[96..96 + comp_a], raw_a).unwrap();
    let mut px = i64::from_le_bytes(a[0..8].try_into().unwrap());
    let step = u64::from_le_bytes(a[8..16].try_into().unwrap()) as i64;
    let (mut i, mut off) = (16usize, 0i64);
    let mut tk = Vec::with_capacity(n);
    for _ in 0..n {
        let z = var(&a, &mut i);
        px += ((z >> 1) as i64 ^ -((z & 1) as i64)) * step;
        let w = var(&a, &mut i);
        off += (w >> 1) as i64;
        tk.push(Tk { px, t: day0 + off, sold: w & 1 == 1 });
    }
    assert_eq!(i, a.len());
    let mut q = Vec::new();
    if qty {
        let r = zstd::bulk::decompress(&b[96 + comp_a..96 + comp_a + comp_q], raw_q).unwrap();
        let k = 10f64.powi(dec as i32);
        let mut i = 0;
        q.reserve(n);
        for _ in 0..n {
            q.push((var(&r, &mut i) * qstep) as f64 / k);
        }
    }
    Some(Day { tk, q, step })
}

/// The coarsest 1-2-5 step that holds 85 % of the day's prints: single prints off the grid do not make it finer.
pub fn grid(d: &Day) -> i64 {
    let mut best = d.step;
    let mut dec = 1i64;
    while dec <= 100_000_000_000 {
        for k in [1, 2, 5] {
            let g = dec * k;
            // Every n-th print, 20 000 of them at least: the share asked for is far from the border on all but a few days.
            let some = d.tk.iter().step_by((d.tk.len() / 20_000).max(1));
            let n = some.clone().count();
            if g > best && some.filter(|x| x.px % g != 0).count() * 100 <= n * 15 {
                best = g;
            }
        }
        dec *= 10;
    }
    best
}

/// Days since 1970 -> `YYYY-MM-DD`.
pub fn date(d: i64) -> String {
    let z = d + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (dd, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{dd:02}")
}

/// `YYYY-MM-DD` -> days since 1970.
pub fn day_no(s: &str) -> i64 {
    let v: Vec<i64> = s.split('-').map(|x| x.parse().unwrap()).collect();
    let (y, m, d) = (if v[1] <= 2 { v[0] - 1 } else { v[0] }, v[1], v[2]);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}
