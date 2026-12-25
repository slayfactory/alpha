// TK-1125 critic of H-555, 25.12.2026: the page's two signs and what stands beside them for every row of rule 1 on the fine step, OPEN HALF ONLY.
// Blind: no price after the send (+ 346 ms) is used, no $ is read. Tape decoder as in mark-anatomy/critic/src/ext.rs. No engine.
// in: fine.tsv = coin day (fine coin-days, open half). out: sign.tsv, one line a row.
use std::{collections::{BTreeMap, HashSet}, fs, io::Write, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
const DAY: i64 = 86_400_000; const OPEN: [i64; 14] = [1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27]; const D0: i64 = 20_727;
fn open(d: i64) -> bool { (D0..=20_805).contains(&d) && OPEN.contains(&((d - D0) / 3 + 1)) }
fn get(b: &[u8], i: &mut usize) -> u64 { let (mut v, mut s) = (0u64, 0); loop { let x = b[*i]; *i += 1; v |= u64::from(x & 0x7f) << s; if x < 0x80 { return v } s += 7; } }
fn date(d: i64) -> String { let z = d + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097); let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let y = yoe + era * 400; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", if m <= 2 { y + 1 } else { y }) }
struct T { t: Vec<i64>, p: Vec<f64> }
fn day(sym: &str, d: i64) -> Option<T> {
    let b = fs::read(format!("/data/p42-tk599/tick-store/{sym}/{sym}-{}.tk", date(d))).ok()?; if b.len() < 96 || &b[0..4] != b"TK42" { return None }
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let (n, raw, comp) = (u(28), u(64), u(68)); if n == 0 { return None }
    let r = zstd::bulk::decompress(&b[96..96 + comp], raw).ok()?; let mut px = i64::from_le_bytes(r[0..8].try_into().ok()?); let g = u64::from_le_bytes(r[8..16].try_into().ok()?) as i64;
    let (mut off, mut i) = (0u64, 16); let (mut t, mut p) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for _ in 0..n { let z = get(&r, &mut i); px += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; let w = get(&r, &mut i); off += w >> 1; t.push(d * DAY + off as i64); p.push(px as f64 / 1e8); }
    Some(T { t, p })
}
impl T { fn last(&self, x: i64) -> f64 { let i = self.t.partition_point(|&y| y <= x); if i == 0 { f64::NAN } else { self.p[i - 1] } } }
fn marks(s: &str) -> Vec<(i64, f64, f64)> {
    let mut v: Vec<(i64, f64, f64)> = vec![]; for d in ["/dev/shm/tk1125-mark", "/dev/shm/tk1125-mev-mark"] { for r in fs::read(format!("{d}/{s}.mk")).unwrap_or_default().chunks_exact(24) { let g = |a: usize| i64::from_le_bytes(r[a..a + 8].try_into().unwrap()); v.push((g(0), g(8) as f64, g(16) as f64)) } }
    v.sort_by_key(|x| x.0); v.dedup_by_key(|x| x.0); v
}
fn main() {
    let mut by: BTreeMap<String, HashSet<i64>> = BTreeMap::new(); for l in fs::read_to_string("fine.tsv").unwrap().lines() { let f: Vec<&str> = l.split('\t').collect(); by.entry(f[0].into()).or_default().insert(f[1].parse().unwrap()); }
    let coins: Vec<(String, HashSet<i64>)> = by.into_iter().collect(); let next = AtomicUsize::new(0); let out: Mutex<Vec<String>> = Mutex::new(vec![]);
    std::thread::scope(|sc| for _ in 0..3 { sc.spawn(|| loop {
        let ci = next.fetch_add(1, Ordering::Relaxed); if ci >= coins.len() { break } let (sym, ds) = &coins[ci]; let v = marks(sym); let n = v.len(); if n < 3 { continue }
        let near = |x: i64| { let k = v.partition_point(|r| r.0 <= x + 500); if k > 0 && (v[k - 1].0 - x).abs() <= 1500 { Some(k - 1) } else { None } };
        let mut dl: Vec<i64> = ds.iter().copied().collect(); dl.sort(); let mut o = String::new();
        for d in dl { if !open(d) { continue } let (a, b) = (v.partition_point(|r| r.0 < d * DAY), v.partition_point(|r| r.0 < (d + 1) * DAY)); let mut tp: Option<T> = None;
            // hours of the day before with rows, and the |way| of the index over each
            let mut hw: Vec<f64> = vec![]; for h in 0..24 { let z = (d - 1) * DAY + h * 3_600_000; let (x, y) = (v.partition_point(|r| r.0 < z), v.partition_point(|r| r.0 < z + 3_600_000)); if y > x + 3000 { hw.push((v[y - 1].2 / v[x].2 - 1.0).abs() * 100.0); } } let hours = hw.len(); hw.sort_by(|p, q| p.partial_cmp(q).unwrap()); let hmed = if hw.is_empty() { f64::NAN } else { hw[hw.len() / 2] };
            for j in a.max(1)..b { let (p, x) = (v[j - 1], v[j]); let m = (x.1 / p.1 - 1.0) * 100.0; if m.abs() < 1.0 { continue } let cap = (m.abs() - 3.0).abs() < 0.005; if x.0 - p.0 > 1500 || ((x.1 / x.2 - 1.0).abs() > 0.15 && !cap) { continue }
                if tp.is_none() { tp = day(sym, d) } let Some(t) = &tp else { continue }; let s = x.0; if s < d * DAY + 11_000 { continue } let w = m.signum(); let r = t.last(s - 1); if !(r.is_finite()) || t.t.partition_point(|&y| y < s) == t.t.partition_point(|&y| y < s - 1000) { continue }
                let pc = |y: f64, z: f64| w * (y / z - 1.0) * 100.0; let m10 = pc(r, t.last(s - 10_001)); let push = pc(t.last(s + 200), r); if !(m10 >= 1.0 && push >= 0.3) { continue }
                let send = t.last(s + 342); let ix = |ms: i64| near(s - ms).map_or(f64::NAN, |k| v[k].2); let mk = |ms: i64| near(s - ms).map_or(f64::NAN, |k| v[k].1); let f = |ms: i64| t.last(s - ms);
                let c = [m, pc(x.2, p.2), f64::from(u8::from(cap)), m10, push, pc(send, f(60_000)), pc(x.2, ix(60_000)), pc(x.2, ix(10_000)), pc(x.2, ix(2_000)), pc(send, f(10_000)), pc(send, f(2_000)), pc(send, f(600_000)), pc(x.2, ix(600_000)),
                    pc(send * 1e8, x.2), pc(f(60_000) * 1e8, ix(60_000)), pc(x.1, x.2), pc(mk(60_000), ix(60_000)), pc(f(1_750), f(61_750)), pc(send, f(1_750)), pc(ix(10_000), ix(3_610_000)), hmed, hours as f64];
                o += &format!("{sym}\t{s}\t{w}"); for y in c { o += &format!("\t{y:.4}"); } o.push('\n');
            } }
        out.lock().unwrap().push(o);
    }); });
    let mut f = fs::File::create("sign.tsv").unwrap(); writeln!(f, "coin\ts\tw\trow\tirow\tcap\tf10s\tpush\tf60\ti60\ti10\ti2\tf10\tf2\tf600\ti600\tprem\tprem60\toff\toff60\tf60lag\tf175\thr\thmed\thours").unwrap(); for s in out.into_inner().unwrap() { f.write_all(s.as_bytes()).unwrap(); }
}
