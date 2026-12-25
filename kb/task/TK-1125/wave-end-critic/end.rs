// TK-1125 critic of H-560, 25.12.2026: what a row of rule 1 owes, by the registered rule (markevent/rows.rs `told`), by the spot tapes and by our own futures. OPEN HALF ONLY.
// Blind: no price after + 200 ms (what a send at + 346 ms knows) and no $ is read; of what comes later only the NEXT ROW OF THE MARK (does «owes» tell it).
// in: rows1.tsv = coin s side (rule 1, fine step, open half; cut from rows.tsv without its $), fine.tsv, marks, tick store, spot tapes. out: end.tsv, funnel on screen.
use std::{collections::{BTreeMap, HashMap, HashSet}, fs, io::Write, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
const DAY: i64 = 86_400_000; const OPEN: [i64; 14] = [1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27]; const D0: i64 = 20_727; const LAG: i64 = 1_250; const SEND: i64 = 200;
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
#[derive(Clone, Copy)] struct M { t: i64, m: f64, i: f64 }
#[derive(Clone, Copy)] struct A { moved: f64, cap: bool, reset: bool, next: f64 } // next = what is owed: the move of the next row foretold at this one, %
fn marks(s: &str) -> Vec<M> { let mut v: Vec<M> = vec![]; for d in ["/dev/shm/tk1125-mark", "/dev/shm/tk1125-mev-mark"] { for r in fs::read(format!("{d}/{s}.mk")).unwrap_or_default().chunks_exact(24) { let g = |a: usize| i64::from_le_bytes(r[a..a + 8].try_into().unwrap()); v.push(M { t: g(0), m: g(8) as f64, i: g(16) as f64 }) } } v.sort_by_key(|x| x.t); v.dedup_by_key(|x| x.t); v }
fn told(v: &[M]) -> Vec<A> {
    let mut ratio = 0.0; let mut out = Vec::with_capacity(v.len());
    for j in 0..v.len() { let x = v[j]; let (mut moved, mut cap, mut reset) = (f64::NAN, false, true);
        if j > 0 { let p = v[j - 1]; moved = (x.m / p.m - 1.0) * 100.0; cap = (moved.abs() - 3.0).abs() < 0.005; reset = x.t - p.t > 1_500 || ((x.m / x.i - 1.0).abs() > 0.15 && !cap); if reset || !cap { ratio = x.m / x.i } }
        let next = if ratio > 0.0 { ((x.i * ratio).max(x.m * 0.97).min(x.m * 1.03) / x.m - 1.0) * 100.0 } else { 0.0 }; out.push(A { moved, cap, reset, next }); }
    out
}
struct V { w: f64, hs: HashSet<i64>, v: Vec<(i64, f64)> }
impl V { fn last(&self, x: i64) -> f64 { let i = self.v.partition_point(|r| r.0 <= x); if i == 0 || x - self.v[i - 1].0 > 60_000 { f64::NAN } else { self.v[i - 1].1 } } }
fn main() {
    let mut rows: BTreeMap<String, Vec<i64>> = BTreeMap::new(); for l in fs::read_to_string("rows1.tsv").unwrap().lines() { let f: Vec<&str> = l.split('\t').collect(); rows.entry(f[0].into()).or_default().push(f[1].parse().unwrap()); }
    let mut fine: HashMap<String, HashSet<i64>> = HashMap::new(); for l in fs::read_to_string("fine.tsv").unwrap().lines() { let f: Vec<&str> = l.split('\t').collect(); fine.entry(f[0].into()).or_default().insert(f[1].parse().unwrap()); }
    let mut src: HashMap<String, Vec<(String, String, f64)>> = HashMap::new(); for l in fs::read_to_string("/data/tk1125/mark-spot/sources.tsv").unwrap().lines().skip(1) { let c: Vec<&str> = l.split('\t').collect(); if c[1] == "-" || c[1].contains("fut") { continue } let e = src.entry(c[0].into()).or_default(); let w: f64 = c[4].parse().unwrap_or(0.0); if let Some(x) = e.iter_mut().find(|x| x.0 == c[1]) { x.2 += w } else { e.push((c[1].into(), c[3].into(), w)) } }
    let coins: Vec<(String, Vec<i64>)> = rows.into_iter().collect(); let next = AtomicUsize::new(0); let out: Mutex<(Vec<String>, [usize; 16])> = Mutex::new((vec![], [0; 16]));
    std::thread::scope(|sc| for _ in 0..2 { sc.spawn(|| loop {
        let ci = next.fetch_add(1, Ordering::Relaxed); if ci >= coins.len() { break } let (sym, rs) = &coins[ci]; let v = marks(sym); let a = told(&v); let mut n = [0usize; 16]; let mut o = String::new();
        let sp: Vec<V> = src.get(sym).map_or(vec![], |s| s.iter().filter_map(|(ven, vs, w)| { let p = format!("/dev/shm/tk1125-spot-tape/{ven}/{vs}"); let h = fs::read_to_string(format!("{p}.hours")).ok()?; let mut q: Vec<(i64, f64)> = fs::read(format!("{p}.bin")).ok()?.chunks_exact(16).map(|r| (i64::from_le_bytes(r[0..8].try_into().unwrap()), f64::from_le_bytes(r[8..16].try_into().unwrap()))).collect(); q.sort_by_key(|x| x.0); Some(V { w: *w, hs: h.split_whitespace().filter_map(|x| x.parse().ok()).collect(), v: q }) }).collect());
        let spot = |s: i64, w: f64| { let (mut z, mut k) = (0.0, 0.0); for x in &sp { if !x.hs.contains(&(s / 3_600_000)) || !x.hs.contains(&((s - 62_000) / 3_600_000)) { continue } let r = w * (x.last(s + SEND) / x.last(s - LAG) - 1.0) * 100.0; if r.is_finite() { z += r * x.w; k += x.w; } } if k > 0.0 { (z / k, k) } else { (f64::NAN, 0.0) } };
        let mut days: BTreeMap<i64, Option<T>> = BTreeMap::new(); let mut put = |d: i64| { days.entry(d).or_insert_with(|| day(sym, d)); }; for s in rs { put(s / DAY) } let fd = fine.get(sym).cloned().unwrap_or_default(); for &d in &fd { if open(d) { put(d) } }
        let pc = |w: f64, x: f64, y: f64| w * (x / y - 1.0) * 100.0;
        // funnel: every stored row of the fine coin-days; is anything owed at a row that is not held, and what becomes of the rows after a held one that owed 0.3 % and more
        for j in 1..v.len() { let d = v[j].t / DAY; if !open(d) || !fd.contains(&d) { continue } n[0] += 1; if a[j].reset { continue } if a[j].cap { n[1] += 1; if a[j].next.abs() >= 0.3 { n[2] += 1 } if a[j].next.abs() < 0.05 { n[3] += 1 } } else { n[4] += 1; if a[j].next.abs() > 1e-6 { n[5] += 1 } }
            let p = a[j - 1]; if p.reset || p.next.abs() < 0.3 { continue } if !p.cap { n[6] += 1 } let w = p.next.signum(); n[7] += 1; if a[j].cap { n[8] += 1; continue } n[9] += 1; let m = w * a[j].moved; if m < 0.05 { n[10] += 1; continue } if m < 1.0 { n[11] += 1; continue } n[12] += 1;
            if let Some(Some(t)) = days.get(&d) { let s = v[j].t; let r = t.last(s - 1); if !(pc(w, r, t.last(s - 10_001)) >= 1.0) { n[13] += 1 } else if !(pc(w, t.last(s + 200), r) >= 0.3) { n[14] += 1 } else { n[15] += 1 } } }
        for &s in rs { let j = v.partition_point(|x| x.t < s); if j == 0 || j >= v.len() || v[j].t != s { println!("no mark row {sym} {s}"); continue } let w = a[j].moved.signum(); let Some(Some(t)) = days.get(&(s / DAY)) else { println!("no day {sym} {s}"); continue };
            let near = |k: usize| v[k].t - v[k - 1].t <= 1_500; let ok = near(j) && j > 1; let p = a[j - 1]; let pj = v[j - 1].t; let mut big = 0; let mut k = j; while k > 0 && !a[k].reset && w * a[k].moved >= 1.0 { big += 1; k -= 1; } let mut some = 0; k = j; while k > 0 && !a[k].reset && w * a[k].moved >= 0.3 { some += 1; k -= 1; }
            let mut hb = -1; for q in 0..60 { if q > j { break } if a[j - q].cap && w * a[j - q].moved > 0.0 { hb = q as i32; break } if q + 1 > j || !near(j - q) { break } }
            let r = t.last(s - 1); let send = t.last(s + SEND); let (lo, hi) = (t.t.partition_point(|&x| x < s - 60_000), t.t.partition_point(|&x| x <= s + SEND)); let mut b = (f64::INFINITY, 0i64); let mut far = f64::NEG_INFINITY; for q in lo..hi { let y = w * t.p[q]; if y <= b.0 { b = (y, t.t[q]); } far = far.max(y); }
            let nx = if j + 1 < v.len() && v[j + 1].t - s <= 1_500 && !a[j + 1].reset { w * a[j + 1].moved } else { f64::NAN }; let (s1, k1) = spot(s, w); let (s0, _) = if ok { spot(pj, w) } else { (f64::NAN, 0.0) };
            let c = [w * a[j].moved, f64::from(u8::from(a[j].cap)), w * a[j].next, f64::from(u8::from(ok && !p.reset)), f64::from(u8::from(p.cap)), if ok { w * p.next } else { f64::NAN }, if ok { w * p.moved } else { f64::NAN }, big as f64, some as f64, hb as f64, nx, (s - b.1) as f64 / 1000.0, pc(w, send, t.last(s - 60_000)), pc(w, t.last(s + 200), r), pc(w, send, v[j].m / 1e8), pc(w, v[j].i, v[j - 1].i), s1, s0, k1, pc(w, send, t.last(s - LAG)), if ok { pc(w, t.last(pj + SEND), t.last(pj - LAG)) } else { f64::NAN }, (far - w * send).abs() / send * 100.0, pc(w, send, t.last(s + SEND - 1_000))];
            o += &format!("{sym}\t{s}"); for y in c { o += &format!("\t{y:.4}"); } o.push('\n'); }
        let mut g = out.lock().unwrap(); g.0.push(o); for q in 0..16 { g.1[q] += n[q] }
    }); });
    let g = out.into_inner().unwrap(); let mut f = fs::File::create("end.tsv").unwrap(); writeln!(f, "coin\ts\tstep\theld\towes\tprev_ok\tprev_held\tprev_owes\tprev_step\tbig\tsome\tsince_held\tnext\trun_s\tf60\tpush\tgap\tistep\tsp\tsp_prev\tspw\tfu\tfu_prev\tback\tf1").unwrap(); for s in &g.0 { f.write_all(s.as_bytes()).unwrap(); }
    let nm = ["rows of the fine coin-days", "held", "held and owe 0.3+", "held and owe under 0.05", "not held", "NOT HELD AND OWE ANYTHING (over 1e-6)", "former row owes 0.3+ and is not held", "rows whose former row owed 0.3+", "of them held again", "not held", "step against or under 0.05", "step 0.05 - 1", "step 1+", "of them: futures' 10 s under 1", "push under 0.3", "ALL OF RULE 1"]; for q in 0..16 { println!("{}\t{}", nm[q], g.1[q]) }
}
