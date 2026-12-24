// TK-1125 critic of the anatomy (PS-1554): own reader of tape and mark, OPEN HALF ONLY. One record a mark row; no code shared with looks/src/markevent.
use std::{collections::{BTreeMap, BTreeSet, HashMap}, fs, io::Write, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
const DAY: i64 = 86_400_000; const D0: i64 = 20_727; const D1: i64 = 20_805;
const OPEN: [i64; 14] = [1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27];
pub const H: [i64; 27] = [-1000, -500, -250, -100, -1, 0, 25, 50, 75, 99, 125, 150, 200, 250, 300, 400, 500, 750, 1000, 1250, 1500, 2000, 3000, 5000, 10_000, 30_000, 60_000];
fn open(d: i64) -> bool { OPEN.contains(&((d - D0) / 3 + 1)) && (D0..=D1).contains(&d) }
fn get(b: &[u8], i: &mut usize) -> u64 { let (mut v, mut s) = (0u64, 0); loop { let x = b[*i]; *i += 1; v |= u64::from(x & 0x7f) << s; if x < 0x80 { return v } s += 7; } }
fn date(d: i64) -> String { let z = d + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097); let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let y = yoe + era * 400; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", if m <= 2 { y + 1 } else { y }) }
struct T { t: Vec<i64>, p: Vec<f64>, sell: Vec<bool>, usd: Vec<f64>, lb: Vec<u32>, ls: Vec<u32>, nb: Vec<u32>, ns: Vec<u32> }
const NO: u32 = u32::MAX;
fn day(sym: &str, d: i64) -> Option<T> {
    let b = fs::read(format!("/data/p42-tk599/tick-store/{sym}/{sym}-{}.tk", date(d))).ok()?; if b.len() < 96 || &b[0..4] != b"TK42" { return None }
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let (n, raw, comp) = (u(28), u(64), u(68)); if n == 0 { return None }
    let r = zstd::bulk::decompress(&b[96..96 + comp], raw).ok()?; let mut px = i64::from_le_bytes(r[0..8].try_into().ok()?); let g = u64::from_le_bytes(r[8..16].try_into().ok()?) as i64;
    let (mut off, mut i) = (0u64, 16); let (mut t, mut p, mut sell) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
    for _ in 0..n { let z = get(&r, &mut i); px += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; let w = get(&r, &mut i); off += w >> 1; sell.push(w & 1 == 1); t.push(d * DAY + off as i64); p.push(px as f64 / 1e8); }
    let step = u64::from_le_bytes(b[80..88].try_into().ok()?); let dec = 10f64.powi(u(76) as i32); let r = zstd::bulk::decompress(&b[96 + comp..96 + comp + u(92)], u(88)).ok()?; let mut i = 0; let usd = p.iter().map(|&x| x * ((get(&r, &mut i) * step) as f64 / dec)).collect();
    let (mut lb, mut ls, mut nb, mut ns) = (vec![NO; n], vec![NO; n], vec![NO; n + 1], vec![NO; n + 1]); let (mut a, mut c) = (NO, NO);
    for i in 0..n { if sell[i] { c = i as u32 } else { a = i as u32 } lb[i] = a; ls[i] = c; } for i in (0..n).rev() { nb[i] = if sell[i] { nb[i + 1] } else { i as u32 }; ns[i] = if sell[i] { i as u32 } else { ns[i + 1] }; }
    Some(T { t, p, sell, usd, lb, ls, nb, ns })
}
impl T {
    fn at(&self, x: i64) -> usize { self.t.partition_point(|&y| y < x) } // first place at or after x
    fn last(&self, x: i64) -> f64 { let i = self.at(x + 1); if i == 0 { f64::NAN } else { self.p[i - 1] } }
    fn lside(&self, x: i64, buy: bool) -> f64 { let i = self.at(x + 1); if i == 0 { return f64::NAN } let k = if buy { self.lb[i - 1] } else { self.ls[i - 1] }; if k == NO || self.t[k as usize] < x - 60_000 { f64::NAN } else { self.p[k as usize] } }
    fn fside(&self, x: i64, buy: bool) -> f64 { let i = self.at(x); let k = if buy { self.nb[i] } else { self.ns[i] }; if k == NO || self.t[k as usize] > x + 60_000 { f64::NAN } else { self.p[k as usize] } }
    /// mean price of the first 500 $ of one side's prints from x on, given up after 10 s
    fn v500(&self, x: i64, buy: bool) -> f64 { let (mut u, mut q) = (0.0, 0.0); for i in self.at(x)..self.at(x + 10_000) { if self.sell[i] != buy { let k = self.usd[i].min(500.0 - u); u += k; q += k / self.p[i]; if u >= 499.99 { return u / q } } } f64::NAN }
    fn sum(&self, a: i64, b: i64) -> [f64; 2] { let mut o = [0.0; 2]; for i in self.at(a)..self.at(b) { o[usize::from(self.sell[i])] += self.usd[i] } o }
    fn range(&self, a: i64, b: i64) -> [f64; 2] { let s = &self.p[self.at(a)..self.at(b)]; if s.is_empty() { [f64::NAN; 2] } else { [s.iter().copied().fold(f64::MAX, f64::min), s.iter().copied().fold(0.0, f64::max)] } }
}
fn marks(s: &str) -> Vec<(i64, f64, f64)> {
    let mut v: Vec<(i64, f64, f64)> = vec![]; for d in ["/dev/shm/tk1125-mark", "/dev/shm/tk1125-mev-mark"] { v.extend(fs::read(format!("{d}/{s}.mk")).unwrap_or_default().chunks_exact(24).map(|r| { let g = |a: usize| i64::from_le_bytes(r[a..a + 8].try_into().unwrap()); (g(0), g(8) as f64, g(16) as f64) })) }
    v.sort_by_key(|x| x.0); v.dedup_by_key(|x| x.0); v
}
struct B { way: f64, t0: i64, te: i64, r: f64 }
fn main() {
    let mut by: HashMap<String, Vec<B>> = HashMap::new();
    for l in fs::read_to_string("/data/tk1125/who-blow/marks25.tsv").unwrap().lines().skip(1) { let f: Vec<&str> = l.split('\t').collect(); if f[5] != "ok" { continue } let (r, e): (f64, f64) = (f[3].parse().unwrap(), f[4].parse().unwrap()); if (e / r - 1.0).abs() < 0.05 { continue } by.entry(f[0].into()).or_default().push(B { way: -f[1].parse::<f64>().unwrap(), t0: f[2].parse().unwrap(), te: f[6].parse().unwrap(), r }); }
    for v in by.values_mut() { v.sort_by_key(|b| b.t0) }
    let mut coins: BTreeSet<String> = BTreeSet::new(); for d in ["/dev/shm/tk1125-mark", "/dev/shm/tk1125-mev-mark"] { if let Ok(r) = fs::read_dir(d) { for e in r { if let Some(s) = e.unwrap().file_name().to_str().unwrap().strip_suffix(".mk") { if s != "LYNUSDT" { coins.insert(s.into()); } } } } }
    let coins: Vec<String> = coins.into_iter().collect(); let next = AtomicUsize::new(0); let out: Mutex<BTreeMap<usize, Vec<f64>>> = Mutex::new(BTreeMap::new()); let none = vec![];
    std::thread::scope(|sc| for _ in 0..7 { sc.spawn(|| loop { let ci = next.fetch_add(1, Ordering::Relaxed); if ci >= coins.len() { break } let sym = &coins[ci]; let v = marks(sym); let n = v.len(); if n < 3 { continue }
        // the last half hour before a delisting: a contract whose tape ends at 09:00 within the days
        let mut days: Vec<String> = fs::read_dir(format!("/data/p42-tk599/tick-store/{sym}")).map(|r| r.filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".tk").map(|x| x[x.len() - 10..].to_string())).collect()).unwrap_or_default(); days.sort(); let mut gone = i64::MAX;
        if let Some(l) = days.last() { if *l <= date(D1) { let d = (D0 - 400..=D1).find(|&d| date(d) == *l).unwrap_or(0); if d >= D0 { if let Some(t) = day(sym, d) { let e = d * DAY + 9 * 3_600_000; if (t.t[t.t.len() - 1] - e).abs() < 300_000 { gone = e } } } } }
        // moved, foretold from this row on, cap, reset, debt
        let mut a: Vec<[f64; 5]> = vec![[f64::NAN, 0.0, 0.0, 1.0, f64::NAN]; n]; let mut ratio = 0.0;
        for j in 1..n { let (p, x) = (v[j - 1], v[j]); let m = (x.1 / p.1 - 1.0) * 100.0; let cap = (m.abs() - 3.0).abs() < 0.005; let reset = x.0 - p.0 > 1500 || (x.1 / x.2 - 1.0).abs() > 0.15 && !cap; if reset || !cap { ratio = x.1 / x.2 } let debt = (x.2 * ratio / x.1 - 1.0) * 100.0; a[j] = [m, debt.clamp(-3.0, 3.0), f64::from(u8::from(cap)), f64::from(u8::from(reset)), debt]; }
        let bl = by.get(sym).unwrap_or(&none); let mut want: BTreeMap<i64, BTreeMap<usize, u8>> = BTreeMap::new();
        for j in 1..n { let d = v[j].0.div_euclid(DAY); if !open(d) || a[j][3] > 0.0 || v[j].0 >= gone - 1_800_000 { continue } let near = bl.iter().any(|b| (b.t0 - 8000..=b.te + 60_000).contains(&v[j].0)); let w = want.entry(d).or_default();
            if near { w.entry(j).or_insert(0); } else if a[j][0].abs() >= 1.0 || a[j][1].abs() >= 0.3 { w.insert(j, 1); for k in 1..=4 { if j + k < n && v[j + k].0 - v[j].0 <= 1100 * k as i64 && a[j + k][3] == 0.0 { w.entry(j + k).or_insert(2); } }
                let mut q = 0; for k in 3..40usize { for i in [j.wrapping_sub(k), j + k] { if i > 0 && i < n && q < 4 && a[i][3] == 0.0 && a[i][0].abs() < 0.05 && (v[i].0 - v[j].0).abs() < 45_000 && v[i].0.div_euclid(DAY) == d { w.entry(i).or_insert(2); q += 1; } } } } }
        let mut o: Vec<f64> = vec![];
        for (d, js) in &want { let Some(t) = day(sym, *d) else { continue };
            let win: Vec<(usize, i64, i64, f64, f64)> = bl.iter().enumerate().filter(|(_, b)| b.t0 > d * DAY - 3_600_000 && b.t0 < (d + 1) * DAY).filter_map(|(k, b)| { let i0 = t.at(b.t0 - 8000); for i in i0..t.at(b.t0 + 60_001) { let r = t.last(t.t[i] - 1000); if (t.p[i] / r - 1.0) * 100.0 * b.way >= 1.0 { return Some((k, t.t[i], b.te + 60_000, b.way, b.r)) } } None }).collect();
            for (&j, &kind) in js { let s = v[j].0; let w = win.iter().find(|w| (w.1..=w.2).contains(&s)); if w.is_none() && kind == 0 && a[j][0].abs() < 1.0 && a[j][1].abs() < 0.3 { continue } if t.at(s) == t.at(s - 1000) { continue } let r = t.last(s - 1); if !r.is_finite() || s < d * DAY + 11_000 { continue } let pc = |x: f64| (x / r - 1.0) * 100.0;
                let mut run = 1.0; let mut k = j; while a[j][0].abs() >= 0.3 && k > 1 && a[k - 1][3] == 0.0 && a[k - 1][0].abs() >= 0.3 && a[k - 1][0] * a[j][0] > 0.0 && v[k].0 - v[k - 1].0 <= 1500 { k -= 1; run += 1.0; }
                let end = (d + 1) * DAY; let (l1, w0, w1) = (t.sum(s - 1000, s), t.sum(s, s + 50), t.sum(s + 50, s + 251)); let (r1, r2) = (t.range(s, s + 50), t.range(s + 50, s + 251));
                o.extend([ci as f64, s as f64, a[j][0], a[j][1], a[j][2], a[j][4], if a[j - 1][3] == 0.0 { a[j - 1][1] } else { 0.0 }, run, if j + 1 < n { (v[j + 1].0 - s) as f64 } else { 1e9 }, if w.is_some() { 0.0 } else if kind == 0 { 1.0 } else { f64::from(kind) }, w.map_or(-1.0, |w| w.0 as f64), w.map_or(0.0, |w| w.3), w.map_or(0.0, |w| (s - w.1) as f64), w.map_or(f64::NAN, |w| (r / w.4 - 1.0) * 100.0 * w.3), pc(v[j].2 / 1e8) * -1.0, (r / t.last(s - 10_001) - 1.0) * 100.0, l1[0], l1[1], w0[0], w0[1], w1[0], w1[1], pc(r1[0]), pc(r1[1]), pc(r2[0]), pc(r2[1]), if a[j][3] > 0.0 { 1.0 } else { 0.0 }, j as f64]);
                for h in H { if s + h >= end { o.extend([f64::NAN; 5]) } else { o.extend([pc(t.last(s + h)), pc(t.lside(s + h, true)), pc(t.lside(s + h, false)), if s + h + 60_000 < end || h < 60_000 { pc(t.fside(s + h, true)) } else { f64::NAN }, if s + h + 60_000 < end || h < 60_000 { pc(t.fside(s + h, false)) } else { f64::NAN }]) } }
                for h in [103, 254, 304, 1004, 2004, 5004, 10_004, 30_004, 60_004] { if s + h + 10_000 < end { o.extend([pc(t.v500(s + h, true)), pc(t.v500(s + h, false))]) } else { o.extend([f64::NAN; 2]) } } } }
        out.lock().unwrap().insert(ci, o); }); });
    let g = out.into_inner().unwrap(); let mut f = std::io::BufWriter::new(fs::File::create("ext.bin").unwrap()); let mut n = 0; let w = 28 + 5 * H.len() + 18; for o in g.values() { n += o.len() / w; for x in o { f.write_all(&x.to_le_bytes()).unwrap() } } fs::write("coins.txt", coins.join("\n")).unwrap(); println!("{n} records of {w} numbers, {} coins", g.len());
}
