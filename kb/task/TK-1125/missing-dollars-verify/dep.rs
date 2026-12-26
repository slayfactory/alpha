//! H-595 verifier: live's entry orders and the depth variants played again on the tick store. No crate of the project.
//! usage: dep <depth-sends.tsv> <threads>
use std::{collections::{BTreeMap, HashMap}, fs, io::{Read, Write}, process::{Command, Stdio}, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
const D: i64 = 86_400_000;
fn date(d: i64) -> String { let z = d + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097); let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", yoe + era * 400 + i64::from(m <= 2)) }
fn pipe(b: &[u8]) -> Vec<u8> { let mut c = Command::new("zstd").args(["-dcq"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap(); let mut i = c.stdin.take().unwrap(); let mut o = vec![]; std::thread::scope(|s| { s.spawn(move || { let _ = i.write_all(b); }); c.stdout.take().unwrap().read_to_end(&mut o).unwrap(); }); c.wait().unwrap(); o }
#[derive(Clone, Copy)] struct P { t: i64, p: i64, sell: bool }
fn day(coin: &str, d: i64) -> Vec<P> {
    let Ok(b) = fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))) else { return vec![] }; assert_eq!(&b[0..4], b"TK42");
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let (n, ca) = (u(28), u(68)); let a = pipe(&b[96..96 + ca]);
    let mut i = 16; let get = |i: &mut usize| { let (mut v, mut s) = (0u64, 0); loop { let c = a[*i]; *i += 1; v |= u64::from(c & 127) << s; if c < 128 { return v } s += 7 } };
    let mut p = i64::from_le_bytes(a[0..8].try_into().unwrap()); let g = i64::from_le_bytes(a[8..16].try_into().unwrap()); let mut t = d * D; let mut o = Vec::with_capacity(n);
    for _ in 0..n { let z = get(&mut i); let w = get(&mut i); p += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; t += (w >> 1) as i64; o.push(P { t, p, sell: w & 1 == 1 }) } o
}
const FEE: f64 = 0.000_49; const EVE: (i64, i64) = (20_749 * D + 71_700_000, 20_750 * D + 5_400_000);
#[derive(Clone)] struct O { g: usize, mon: String, coin: String, sd: f64, ts: i64, e: f64, step: f64, d: f64, fine: bool, filled: bool, x: f64, n: usize, dep: f64, thin: bool, m: usize }
/// The prints one moment needs, as (t, price, a sale).
type Q = Vec<(i64, f64, bool)>;
fn cut(v: &[P], ts: i64) -> Q { let a = v.partition_point(|x| x.t < ts - 62_000); let lo = v.partition_point(|x| x.t <= ts).saturating_sub(1).max(a); let base = ts + 75_100; let mut o = vec![]; let (mut s, mut b) = (0, 0); for x in &v[lo..] { if x.t > ts + 120_000 { break } if x.t > base && s > 0 && b > 0 && x.t > s && x.t > b { break } if x.t > base { if x.sell { if s == 0 { s = x.t } } else if b == 0 { b = x.t } } o.push((x.t, x.p as f64 / 1e8, x.sell)); } o }
#[derive(Clone, Copy, Default)] struct Lot { pnl: f64, usd: f64, tf: i64, to: i64, stop: bool, px: f64, st: f64, n: usize }
/// parts = (price, weight); stop = Some(one price) or None (live's distance from each part)
fn play(q: &Q, o: &O, fl: i64, parts: &[(f64, f64)], stop: Option<f64>, risk: f64) -> Option<Lot> {
    let at = o.ts + fl; let buy = o.sd > 0.0; let s_of = |p: f64| stop.unwrap_or(p * (1.0 - o.sd * o.d));
    let tot: f64 = parts.iter().map(|&(p, w)| w * (o.sd * (p - s_of(p)) / p + FEE)).sum(); let ws: f64 = parts.iter().map(|p| p.1).sum(); let unit = (risk / tot).min(500.0 / ws);
    let k0 = q.partition_point(|x| x.0 <= at); let mut f: Vec<(usize, f64, f64)> = vec![];
    for &(p, w) in parts { if k0 > 0 && q[k0 - 1].0 >= o.ts - 62_000 && o.sd * (q[k0 - 1].1 - p) < -1e-12 { continue } if let Some(k) = (k0..q.len()).take_while(|&k| q[k].0 <= at + 5_000).find(|&k| q[k].2 == buy && o.sd * (q[k].1 - p) < -1e-12) { f.push((k, p, w * unit)) } }
    let i0 = f.iter().map(|x| x.0).min()?; let tf = q[i0].0;
    let out = |from: usize, filled: i64, st: f64| -> (bool, i64) { match (from..q.len()).take_while(|&k| q[k].0 <= tf + 10_000).find(|&k| o.sd * (q[k].1 - st) <= 0.0) { Some(k) => (true, q[k].0.max(filled + fl) + fl), None => (false, tf + 10_000 + fl) } };
    let price = |go: i64| -> Option<f64> { let a = q.partition_point(|x| x.0 < go); let k = (a..q.len()).find(|&k| q[k].2 == buy)?; let t = q[k].0; let mut w = q[k].1; for x in q[k..].iter().take_while(|x| x.0 == t).filter(|x| x.2 == buy) { if o.sd * (x.1 - w) < 0.0 { w = x.1 } } Some(w) };
    let common = stop.map(|s| out(i0, tf, s)); let mut l = Lot { tf, to: tf, ..Lot::default() };
    for (k, p, usd) in f { let (hit, go) = common.unwrap_or_else(|| out(k, q[k].0, s_of(p))); if common.is_some() && q[k].0 >= go { continue } let px = price(go)?; l.pnl += usd * (o.sd * (px / p - 1.0) - FEE); l.usd += usd; l.to = l.to.max(go); l.stop |= hit; l.px = px; l.st = s_of(p); l.n += 1 } Some(l)
}
fn deeper(o: &O, d: f64) -> f64 { o.e - o.sd * (o.e * d / o.step - 0.5 - 1e-9).ceil().max(0.0) * o.step }
#[derive(Clone, Copy, PartialEq)] enum V { Live, One, Parts(usize), Skip, Half, Far, Mult(f64) }
fn far(o: &O, d: f64) -> f64 { (d + o.step / o.e).max(o.d).min(0.05) }
fn way(q: &Q, o: &O, v: V, d: f64, fl: i64) -> Option<Lot> {
    let ladder = |c: &[(f64, f64)]| { let last = deeper(o, d); let mut p: Vec<(f64, f64)> = vec![]; for &(s, w) in c { let x = deeper(o, d * s); if let Some(l) = p.last_mut() { if (l.0 - x).abs() < o.step * 0.5 { l.1 += w; continue } } p.push((x, w)) } play(q, o, fl, &p, Some(last * (1.0 - o.sd * o.d)), 5.0) };
    match v { V::Live => play(q, o, fl, &[(o.e, 1.0)], Some(o.e * (1.0 - o.sd * o.d)), 5.0), V::Skip => None, V::One => play(q, o, fl, &[(deeper(o, d), 1.0)], None, 5.0), V::Parts(n) => ladder(&(0..n).map(|k| (k as f64 / (n - 1) as f64, 1.0)).collect::<Vec<_>>()), V::Half => ladder(&[(0.0, 2.0), (0.5, 1.0), (1.0, 1.0)]), V::Far => play(q, o, fl, &[(o.e, 1.0)], Some(o.e * (1.0 - o.sd * far(o, d))), 5.0), V::Mult(k) => play(q, o, fl, &[(o.e, 1.0)], Some(o.e * (1.0 - o.sd * (o.d * k).min(0.05))), 5.0) }
}
struct X(u64); impl X { fn below(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; ((self.0 >> 16) % n as u64) as usize } }
/// one 500 $ deposit a grid: the indexes taken
fn fit(os: &[O], g: &[Option<Lot>], keep: &dyn Fn(&O) -> bool, dep: f64) -> Vec<usize> { let mut out = vec![]; for k in 0..4 { let mut v: Vec<usize> = (0..os.len()).filter(|&i| os[i].g == k && g[i].is_some() && keep(&os[i])).collect(); v.sort_by_key(|&i| (g[i].unwrap().tf, i)); let mut open: Vec<(i64, f64)> = vec![]; for i in v { let l = g[i].unwrap(); open.retain(|x| x.0 > l.tf); if open.iter().map(|x| x.1).sum::<f64>() + l.usd <= dep + 1e-9 { open.push((l.to, l.usd)); out.push(i) } } } out }
fn fall(g: &[Option<Lot>], os: &[O], t: &[usize]) -> f64 { let mut f = 0.0; for k in 0..4 { let mut v: Vec<usize> = t.iter().copied().filter(|&i| os[i].g == k).collect(); v.sort_by_key(|&i| (g[i].unwrap().to, i)); let (mut s, mut p, mut m) = (0.0f64, 0.0f64, 0.0f64); for i in v { s += g[i].unwrap().pnl; p = p.max(s); m = m.max(p - s) } f += m / 4.0 } f }
fn days(g: &[Option<Lot>], os: &[O], t: &[usize]) -> BTreeMap<i64, f64> { let mut m = BTreeMap::new(); for &i in t { *m.entry(os[i].ts.div_euclid(D)).or_insert(0.0) += g[i].unwrap().pnl / 4.0 } m }
fn sum(g: &[Option<Lot>], t: &[usize]) -> f64 { t.iter().map(|&i| g[i].unwrap().pnl).sum::<f64>() / 4.0 }
fn q(v: &mut [f64], p: f64) -> f64 { if v.is_empty() { return f64::NAN } v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * p).round() as usize] }
fn band(a: &BTreeMap<i64, f64>, b: &BTreeMap<i64, f64>) -> (f64, f64, f64, f64) { let v: Vec<f64> = (20_727..=20_805).map(|d| a.get(&d).unwrap_or(&0.0) - b.get(&d).unwrap_or(&0.0)).collect(); let mut z = X(88_172_645_463_325_252); let mut s: Vec<f64> = (0..8000).map(|_| (0..v.len()).map(|_| v[z.below(v.len())]).sum()).collect(); let m = v.iter().sum::<f64>(); let n = v.len() as f64; let sd = (v.iter().map(|x| (x - m / n).powi(2)).sum::<f64>() / (n - 1.0)).sqrt() * n.sqrt(); (m, q(&mut s, 0.025), q(&mut s, 0.975), sd) }
fn rank(v: &[f64]) -> Vec<f64> { let mut i: Vec<usize> = (0..v.len()).collect(); i.sort_by(|&a, &b| v[a].total_cmp(&v[b])); let mut r = vec![0.0; v.len()]; let mut a = 0; while a < i.len() { let mut b = a; while b + 1 < i.len() && v[i[b + 1]] == v[i[a]] { b += 1 } for k in a..=b { r[i[k]] = (a + b) as f64 / 2.0 } a = b + 1 } r }
fn corr(a: &[f64], b: &[f64]) -> f64 { let (a, b) = (rank(a), rank(b)); let n = a.len() as f64; let (x, y) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n); let (mut c, mut u, mut w) = (0.0, 0.0, 0.0); for (p, r) in a.iter().zip(&b) { c += (p - x) * (r - y); u += (p - x).powi(2); w += (r - y).powi(2) } c / (u * w).sqrt() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let s = fs::read_to_string(&a[1]).unwrap(); let mut os: Vec<O> = s.lines().skip(1).map(|l| { let c: Vec<&str> = l.split('\t').collect(); let f = |i: usize| c[i].parse::<f64>().unwrap(); O { g: c[0].parse().unwrap(), mon: c[1].into(), coin: c[2].into(), sd: f(3), ts: c[4].parse().unwrap(), e: f(5), step: f(6), d: f(7), fine: c[8] == "1", filled: c[9] == "1", x: f(11), n: c[12].parse().unwrap(), dep: f(14), thin: c[15] == "1", m: 0 } }).collect();
    os.sort_by(|a, b| (a.ts, &a.coin, a.g).cmp(&(b.ts, &b.coin, b.g)));
    let mut id: HashMap<(String, i64), usize> = HashMap::new(); for o in &mut os { let n = id.len(); o.m = *id.entry((o.coin.clone(), o.ts)).or_insert(n) }
    let mut by: BTreeMap<(String, i64), Vec<(i64, usize)>> = BTreeMap::new(); for ((c, t), i) in &id { by.entry((c.clone(), t.div_euclid(D))).or_default().push((*t, *i)) } let jobs: Vec<_> = by.into_iter().collect();
    let at = AtomicUsize::new(0); let got: Mutex<Vec<Q>> = Mutex::new(vec![vec![]; id.len()]);
    std::thread::scope(|s| for _ in 0..a[2].parse::<usize>().unwrap() { s.spawn(|| loop { let k = at.fetch_add(1, Ordering::Relaxed); let Some(((c, d), l)) = jobs.get(k) else { break }; let v = day(c, *d); let r: Vec<(usize, Q)> = l.iter().map(|&(t, i)| (i, cut(&v, t))).collect(); let mut g = got.lock().unwrap(); for (i, x) in r { g[i] = x } }); });
    let qs = got.into_inner().unwrap(); println!("orders {} | moments {} | moments without prints {}", os.len(), qs.len(), qs.iter().filter(|x| x.is_empty()).count());
    let all = |v: V, who: &dyn Fn(&O) -> bool, dep: &dyn Fn(usize) -> f64, fl: i64| -> Vec<Option<Lot>> { (0..os.len()).map(|i| { let o = &os[i]; way(&qs[o.m], o, if who(o) { v } else { V::Live }, if dep(i).is_finite() { dep(i) } else { 0.0 }, fl) }).collect() };
    let thin = |o: &O| o.thin; let own = |i: usize| os[i].dep; let live = all(V::Live, &thin, &own, 4);
    include!("body.rs");
}
