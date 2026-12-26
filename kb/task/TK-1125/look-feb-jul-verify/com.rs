use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};
extern "C" { fn ZSTD_decompress(d: *mut u8, dc: usize, s: *const u8, sc: usize) -> usize; }
const DAY: i64 = 86_400_000; const FEB1: i64 = 20_485; const JUL31: i64 = 20_665;
const O: &str = "/data/tk1125/newdays/2026-02-01_2026-07-31";
const GRID: [(i64, i64); 4] = [(0, 125), (250, 187), (500, 0), (750, 62)];
fn unz(s: &[u8], n: usize) -> Vec<u8> { let mut o = vec![0u8; n]; let r = unsafe { ZSTD_decompress(o.as_mut_ptr(), n, s.as_ptr(), s.len()) }; assert_eq!(r, n, "zstd"); o }
fn vi(b: &[u8], i: &mut usize) -> u64 { let (mut r, mut s) = (0u64, 0); loop { let c = b[*i]; *i += 1; r |= u64::from(c & 0x7f) << s; if c < 0x80 { return r } s += 7; } }
fn date(d: i64) -> String { let z = d + 719_468; let e = z.div_euclid(146_097); let o = z.rem_euclid(146_097); let y = (o - o / 1460 + o / 36_524 - o / 146_096) / 365; let doy = o - (365 * y + y / 4 - y / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", y + e * 400 + i64::from(m <= 2)) }
#[derive(Clone, Copy)] struct P { t: i64, p: i64, q: f64, bm: bool }
fn tape(coin: &str, d: i64) -> Vec<P> {
    if !((FEB1..=JUL31).contains(&d) || (20_727..=20_805).contains(&d)) { return vec![] }
    let Ok(b) = std::fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))) else { return vec![] };
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let step = u64::from_le_bytes(b[80..88].try_into().unwrap());
    let (n, ra, ca, qd, rq) = (u(28), u(64), u(68), u(76), u(88)); let a = unz(&b[96..96 + ca], ra); let q = unz(&b[96 + ca..], rq);
    let mut px = i64::from_le_bytes(a[0..8].try_into().unwrap()); let g = i64::from_le_bytes(a[8..16].try_into().unwrap());
    let (mut i, mut j, mut off) = (16, 0, 0u64); let ten = 10f64.powi(qd as i32); let mut o = Vec::with_capacity(n);
    for _ in 0..n { let z = vi(&a, &mut i); px += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; let w = vi(&a, &mut i); off += w >> 1; let k = vi(&q, &mut j) * step; o.push(P { t: d * DAY + off as i64, p: px, q: k as f64 / ten, bm: w & 1 == 1 }); }
    o
}
struct T { h: HashMap<String, usize>, r: Vec<Vec<String>> }
impl T {
    fn rd(f: &str) -> T { let s = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{f} {e}")); let mut l = s.lines(); let h = l.next().unwrap().split('\t').enumerate().map(|(i, x)| (x.to_string(), i)).collect(); T { h, r: l.map(|x| x.split('\t').map(String::from).collect()).collect() } }
    fn g<'a>(&self, r: &'a [String], c: &str) -> &'a str { &r[*self.h.get(c).unwrap_or_else(|| panic!("no column {c}"))] }
    fn f(&self, r: &[String], c: &str) -> f64 { self.g(r, c).parse().unwrap_or(f64::NAN) } fn i(&self, r: &[String], c: &str) -> i64 { self.f(r, c) as i64 }
}
fn e8(x: f64) -> i64 { (x * 1e8).round() as i64 }
fn par<X: Send, Y: Send>(v: Vec<X>, n: usize, f: impl Fn(X) -> Y + Sync) -> Vec<Y> { let it: Vec<Mutex<Option<X>>> = v.into_iter().map(|x| Mutex::new(Some(x))).collect(); let at = AtomicUsize::new(0); let out: Vec<Mutex<Option<Y>>> = it.iter().map(|_| Mutex::new(None)).collect(); std::thread::scope(|s| { for _ in 0..n { s.spawn(|| loop { let i = at.fetch_add(1, Relaxed); if i >= it.len() { break } let x = it[i].lock().unwrap().take().unwrap(); *out[i].lock().unwrap() = Some(f(x)); }); } }); out.into_iter().map(|x| x.into_inner().unwrap().unwrap()).collect() }

