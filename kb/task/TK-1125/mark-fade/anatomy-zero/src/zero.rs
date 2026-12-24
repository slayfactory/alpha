// TK-1125 H-548 item 9: the critic's push of the row recounted with every quiet second. The reader of tape and mark is his `ext.rs`, to the letter.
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

const M1: usize = 4; const A250: usize = 13; const W: usize = 28 + 5 * 27 + 18; const NF: usize = 5;
const HS: [usize; 13] = [2, 3, 7, 9, 11, 13, 16, 18, 21, 23, 24, 25, 26]; const BACK: [usize; 7] = [16, 18, 21, 23, 24, 25, 26];
type P = [f64; 27];
/// a quiet second of the pool: what it is matched on (at side + 1) and where it stands
#[derive(Clone, Copy)] struct Q { f: [f32; NF], coin: u32, s: i64 }
struct R<'a>(&'a [f64]);
impl R<'_> { fn way(&self) -> f64 { if self.0[2] < 0.0 { -1.0 } else { 1.0 } } fn any(&self, h: usize) -> f64 { self.0[28 + 5 * h] } fn mid(&self, h: usize) -> f64 { (self.0[29 + 5 * h] + self.0[30 + 5 * h]) / 2.0 }
    fn cd(&self) -> i64 { self.0[0] as i64 * 100_000 + self.0[1] as i64 / DAY } fn bk(&self) -> i64 { (self.0[1] as i64 / DAY - D0) / 3 }
    fn path(&self, side: f64) -> P { std::array::from_fn(|h| side * (self.mid(h) - self.mid(M1))) }
    /// speed over 1 s, 250 ms, 100 ms, the gap to the index, $ of the last second: the five of `ana.rs` `feat` that every second has
    fn feat(&self, side: f64) -> [f64; NF] { [side * -self.any(0), side * -self.any(2), side * -self.any(3), side * self.0[14], (self.0[16] + self.0[17] + 100.0).ln()] } }
fn mean(v: impl Iterator<Item = f64>) -> f64 { let (mut s, mut n) = (0.0, 0.0); for x in v { if x.is_finite() { s += x; n += 1.0 } } s / n }
struct Rng(u64); impl Rng { fn below(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 % n as u64) as usize } }
/// `ana.rs`, to the letter: the wider 95 % band of coin-days and 3-day blocks
fn band(v: &[(f64, i64, i64)]) -> (f64, f64, f64) {
    let m = mean(v.iter().map(|x| x.0)); let (mut lo, mut hi) = (m, m); for c in 0..2 { let mut g: BTreeMap<i64, (f64, f64)> = BTreeMap::new(); for x in v { if x.0.is_finite() { let e = g.entry(if c == 0 { x.1 } else { x.2 }).or_default(); e.0 += x.0; e.1 += 1.0 } } let g: Vec<_> = g.into_values().collect(); if g.len() < 3 { continue }
        let mut r = Rng(0x9E37_79B9_7F4A_7C15); let mut b: Vec<f64> = (0..1000).map(|_| { let (mut s, mut n) = (0.0, 0.0); for _ in 0..g.len() { let k = r.below(g.len()); s += g[k].0; n += g[k].1 } s / n }).collect(); b.sort_by(f64::total_cmp); if b[974] - b[25] > hi - lo { lo = b[25]; hi = b[974] } } (m, lo, hi) }
fn show(name: &str, n: usize, v: &dyn Fn(usize) -> Vec<(f64, i64, i64)>, hs: &[usize]) { print!("{name} | {n}"); for &h in hs { let b = band(&v(h)); print!(" | {:+.3} [{:+.3}; {:+.3}]", b.0, b.1, b.2) } println!() }

/// every quiet second of one coin's open half that has a print in the second before it (`ext.rs`, the same eligibility)
fn quiet_of(ci: usize, sym: &str) -> Vec<Q> {
    let v = marks(sym); let n = v.len(); let mut out = vec![]; if n < 3 { return out }
    let mut days: Vec<String> = fs::read_dir(format!("/data/p42-tk599/tick-store/{sym}")).map(|r| r.filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".tk").map(|x| x[x.len() - 10..].to_string())).collect()).unwrap_or_default(); days.sort(); let mut gone = i64::MAX;
    if let Some(l) = days.last() { if *l <= date(D1) { let d = (D0 - 400..=D1).find(|&d| date(d) == *l).unwrap_or(0); if d >= D0 { if let Some(t) = day(sym, d) { let e = d * DAY + 9 * 3_600_000; if (t.t[t.t.len() - 1] - e).abs() < 300_000 { gone = e } } } } }
    let mut want: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for j in 1..n { let (p, x) = (v[j - 1], v[j]); let m = (x.1 / p.1 - 1.0) * 100.0; let cap = (m.abs() - 3.0).abs() < 0.005; let reset = x.0 - p.0 > 1500 || (x.1 / x.2 - 1.0).abs() > 0.15 && !cap;
        let d = x.0.div_euclid(DAY); if !open(d) || reset || x.0 >= gone - 1_800_000 || !(m.abs() < 0.05) { continue } want.entry(d).or_default().push(j); }
    for (d, js) in &want { let Some(t) = day(sym, *d) else { continue };
        for &j in js { let s = v[j].0; if t.at(s) == t.at(s - 1000) { continue } let r = t.last(s - 1); if !r.is_finite() || s < d * DAY + 11_000 { continue } let pc = |x: f64| (x / r - 1.0) * 100.0; let l1 = t.sum(s - 1000, s);
            let f = [-pc(t.last(s - 1000)), -pc(t.last(s - 250)), -pc(t.last(s - 100)), -pc(v[j].2 / 1e8), (l1[0] + l1[1] + 100.0).ln()];
            out.push(Q { f: f.map(|x| x as f32), coin: ci as u32, s }); } }
    out
}

/// the five nearest of the pool (a quiet second at either side) to `t`; the pool is sorted by the gap, so the search stops where the gap alone is farther
fn five(t: &[f64; NF], sd: &[f64; NF], pool: &[Q]) -> Vec<(usize, f64)> {
    let mut best: Vec<(f64, usize, f64)> = vec![(f64::MAX, usize::MAX, 0.0); 5];
    for side in [1.0f64, -1.0] {
        // features 0 - 3 turn with the side, the $ do not
        let want: [f64; NF] = [side * t[0], side * t[1], side * t[2], side * t[3], t[4]];
        let mid = pool.partition_point(|q| f64::from(q.f[3]) < want[3]);
        for up in [true, false] {
            let mut k = if up { mid } else { mid.wrapping_sub(1) };
            while k < pool.len() {
                let q = &pool[k];
                let g = (f64::from(q.f[3]) - want[3]) / sd[3];
                if g * g >= best[4].0 { break }
                let mut d = g * g;
                for z in [0, 1, 2, 4] { let e = (f64::from(q.f[z]) - want[z]) / sd[z]; d += if e.is_finite() { e * e } else { 9.0 }; if d >= best[4].0 { break } }
                if d < best[4].0 { best[4] = (d, k, side); best.sort_by(|a, b| a.0.total_cmp(&b.0)) }
                k = if up { k + 1 } else { k.wrapping_sub(1) };
            }
        }
    }
    best.into_iter().filter(|b| b.1 != usize::MAX).map(|b| (b.1, b.2)).collect()
}

/// the paths of the chosen seconds from the tape: the middle of the last prints of both sides from the middle 1 ms before the stamp
fn paths(coins: &[String], pool: &[Q], chosen: &BTreeSet<usize>) -> HashMap<usize, P> {
    let mut by: BTreeMap<(u32, i64), Vec<usize>> = BTreeMap::new();
    for &k in chosen { by.entry((pool[k].coin, pool[k].s.div_euclid(DAY))).or_default().push(k) }
    let by: Vec<_> = by.into_iter().collect(); let next = AtomicUsize::new(0); let out = Mutex::new(HashMap::new());
    std::thread::scope(|sc| for _ in 0..7 { sc.spawn(|| loop { let i = next.fetch_add(1, Ordering::Relaxed); let Some(((ci, d), ks)) = by.get(i) else { break };
        let Some(t) = day(&coins[*ci as usize], *d) else { continue }; let end = (d + 1) * DAY;
        for &k in ks { let s = pool[k].s; let r = t.last(s - 1); let pc = |x: f64| (x / r - 1.0) * 100.0; let mid: P = std::array::from_fn(|h| if s + H[h] >= end { f64::NAN } else { (pc(t.lside(s + H[h], true)) + pc(t.lside(s + H[h], false))) / 2.0 });
            out.lock().unwrap().insert(k, std::array::from_fn(|h| mid[h] - mid[M1])); } }); });
    out.into_inner().unwrap()
}

fn recount(name: &str, t: &[R], coins: &[String], pool: &[Q]) {
    let f: Vec<[f64; NF]> = t.iter().map(|r| r.feat(r.way())).collect();
    let sd: [f64; NF] = std::array::from_fn(|k| { let m = mean(f.iter().map(|x| x[k])); mean(f.iter().map(|x| (x[k] - m).powi(2))).sqrt().max(1e-9) });
    let ch = t.len().div_ceil(7).max(1);
    let near: Vec<Vec<(usize, f64)>> = std::thread::scope(|sc| { let sd = &sd; let hs: Vec<_> = f.chunks(ch).map(|c| sc.spawn(move || c.iter().map(|x| five(x, sd, pool)).collect::<Vec<_>>())).collect(); hs.into_iter().flat_map(|h| h.join().unwrap()).collect() });
    let chosen: BTreeSet<usize> = near.iter().flatten().map(|x| x.0).collect();
    let path = paths(coins, pool, &chosen);
    let twin: Vec<Option<P>> = near.iter().map(|v| if v.is_empty() { None } else { Some(std::array::from_fn(|h| mean(v.iter().filter_map(|&(k, side)| path.get(&k).map(|p| side * p[h]))))) }).collect();
    let bal = |z: usize| format!("{} {:+.2} / {:+.2}", ["1 s", "250 ms", "100 ms", "gap", "ln $"][z], mean(f.iter().map(|x| x[z])), mean(near.iter().flat_map(|v| v.iter().map(|&(k, side)| if z < 4 { side * f64::from(pool[k].f[z]) } else { f64::from(pool[k].f[z]) }))));
    println!("\n- {name}: rows {}, pool {} quiet seconds; balance row / quiet: {}", t.len(), pool.len(), (0..NF).map(bal).collect::<Vec<_>>().join(", "));
    println!("rows, ms | n | {}", HS.iter().map(|&h| H[h].to_string()).collect::<Vec<_>>().join(" | "));
    let raw = |h: usize| t.iter().map(|r| (r.path(r.way())[h], r.cd(), r.bk())).collect::<Vec<_>>();
    let less = |h: usize| t.iter().zip(&twin).filter_map(|(r, m)| Some((r.path(r.way())[h] - m.as_ref()?[h], r.cd(), r.bk()))).collect::<Vec<_>>();
    let quiet = |h: usize| t.iter().zip(&twin).filter_map(|(r, m)| Some((m.as_ref()?[h], r.cd(), r.bk()))).collect::<Vec<_>>();
    show("raw", t.len(), &raw, &HS); show("the quiet twins", t.len(), &quiet, &HS); show("less quiet", t.len(), &less, &HS);
    let back = |h: usize| t.iter().zip(&twin).filter_map(|(r, m)| { let (p, q) = (r.path(r.way()), m.as_ref()?); Some((p[h] - p[A250] - q[h] + q[A250], r.cd(), r.bk())) }).collect::<Vec<_>>();
    println!("step from + 250 | n | {}", BACK.iter().map(|&h| H[h].to_string()).collect::<Vec<_>>().join(" | ")); show("less quiet", t.len(), &back, &BACK);
}

fn main() {
    let raw = fs::read("ext.bin").unwrap(); let x: Vec<f64> = raw.chunks_exact(8).map(|b| f64::from_le_bytes(b.try_into().unwrap())).collect();
    let coins: Vec<String> = fs::read_to_string("coins.txt").unwrap().lines().map(String::from).collect();
    let all: Vec<R> = x.chunks_exact(W).map(R).collect();
    let pick = |f: &dyn Fn(&R) -> bool| -> Vec<R> { all.iter().filter(|r| r.0[26] == 0.0 && f(r)).map(|r| R(r.0)).collect() };
    let next = AtomicUsize::new(0); let got: Mutex<BTreeMap<usize, Vec<Q>>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|sc| for _ in 0..7 { sc.spawn(|| loop { let i = next.fetch_add(1, Ordering::Relaxed); let Some(sym) = coins.get(i) else { break }; let q = quiet_of(i, sym); got.lock().unwrap().insert(i, q); }); });
    let mut every: Vec<Q> = got.into_inner().unwrap().into_values().flatten().collect();
    every.retain(|q| q.f[3].is_finite());
    every.sort_by(|a, b| a.f[3].total_cmp(&b.f[3]));
    // the critic's own pool in blows: the quiet seconds inside a blow's window, matched here on the five things only
    let mut inside: Vec<Q> = pick(&|r| r.0[9] == 0.0 && r.0[2].abs() < 0.05).iter().map(|r| Q { f: r.feat(1.0).map(|x| x as f32), coin: r.0[0] as u32, s: r.0[1] as i64 }).filter(|q| q.f[3].is_finite()).collect();
    inside.sort_by(|a, b| a.f[3].total_cmp(&b.f[3]));
    println!("# the push of the row, open half; quiet = a mark row under 0.05 % with a print in the second before it\nevery quiet second: {}; of them the critic's own inside blows: {}", every.len(), inside.len());
    let blow = pick(&|r| r.0[9] == 0.0 && r.0[2].abs() >= 1.0);
    recount("1 % and more in a blow, his pool (quiet seconds inside blows), the five things", &blow, &coins, &inside);
    recount("1 % and more in a blow, every quiet second", &blow, &coins, &every);
    recount("outside blows, 1 - 2.9 %, every quiet second", &pick(&|r| r.0[9] == 1.0 && r.0[2].abs() >= 1.0 && r.0[4] == 0.0), &coins, &every);
    recount("outside blows, the cap, every quiet second", &pick(&|r| r.0[9] == 1.0 && r.0[4] == 1.0), &coins, &every);
}
