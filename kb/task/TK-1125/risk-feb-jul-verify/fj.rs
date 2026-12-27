// TK-1125 H-601 on February - July, the verifier's own reader: every lot of live (cell 3404) and of the 1 s life (3405) from the stored fills, orders, stops
// and walks, the charge by cell 1504's walked lots (§ 2a), the $ behind the extreme from the stored books, the take from the raw prints. No crate of the project;
// grown from `risk-row-verify/rk.rs`, the book decoder from `look-feb-jul-verify/ex.rs`.
// rustc --edition 2021 -O fj.rs -C link-arg=-l:libzstd.so.1
// usage: fj lots <look> <live runs> <walk of live and of the pool> <life runs> <life walk> <store> <first day> <last day> <LYN out: 1|0> > lots.tsv
//        fj read <lots.tsv> <first day> <days>
//        fj ext <lots.tsv>   (was the extreme of every fine lot already printed when its order left?)
use std::collections::{BTreeMap, BTreeSet, HashMap}; use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};
extern "C" { fn ZSTD_decompress(d: *mut u8, dc: usize, s: *const u8, sc: usize) -> usize; }
const MK: f64 = 1.4e-4; const D: i64 = 86_400_000;
#[derive(Clone, Copy)] struct P { t: i64, p: f64, q: f64, bm: bool }
fn unz(s: &[u8], n: usize) -> Vec<u8> { let mut o = vec![0u8; n]; let r = unsafe { ZSTD_decompress(o.as_mut_ptr(), n, s.as_ptr(), s.len()) }; assert_eq!(r, n, "zstd"); o }
fn vi(b: &[u8], i: &mut usize) -> u64 { let (mut r, mut s) = (0u64, 0); loop { let c = b[*i]; *i += 1; r |= u64::from(c & 0x7f) << s; if c < 0x80 { return r } s += 7; } }
fn date(d: i64) -> String { let z = d + 719_468; let e = z.div_euclid(146_097); let o = z.rem_euclid(146_097); let y = (o - o / 1460 + o / 36_524 - o / 146_096) / 365; let doy = o - (365 * y + y / 4 - y / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", y + e * 400 + i64::from(m <= 2)) }
/// 1 Feb - 31 Jul and 1 Oct - 25 Dec 2026 only
fn may(d: i64) -> bool { (20_485..=20_665).contains(&d) || (20_727..=20_812).contains(&d) }
fn tape(coin: &str, d: i64) -> Option<Vec<P>> {
    if !may(d) { return None }
    let b = std::fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))).ok()?;
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let step = u64::from_le_bytes(b[80..88].try_into().unwrap());
    let (n, ra, ca, qd, rq) = (u(28), u(64), u(68), u(76), u(88)); let a = unz(&b[96..96 + ca], ra); let q = unz(&b[96 + ca..], rq);
    let mut px = i64::from_le_bytes(a[0..8].try_into().unwrap()); let g = i64::from_le_bytes(a[8..16].try_into().unwrap());
    let (mut i, mut j, mut off) = (16, 0, 0u64); let ten = 10f64.powi(qd as i32); let mut o = Vec::with_capacity(n);
    for _ in 0..n { let z = vi(&a, &mut i); px += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; let w = vi(&a, &mut i); off += w >> 1; let k = vi(&q, &mut j) * step; o.push(P { t: d * D + off as i64, p: px as f64 / 1e8, q: k as f64 / ten, bm: w & 1 == 1 }); }
    Some(o)
}
struct T { h: HashMap<String, usize>, r: Vec<Vec<String>> }
impl T { fn rd(f: &str) -> T { let s = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{f} {e}")); let mut l = s.lines(); let h = l.next().unwrap().split('\t').enumerate().map(|(i, x)| (x.to_string(), i)).collect(); T { h, r: l.map(|x| x.split('\t').map(String::from).collect()).collect() } }
  fn g<'a>(&self, r: &'a [String], c: &str) -> &'a str { &r[*self.h.get(c).unwrap_or_else(|| panic!("no column {c}"))] } fn f(&self, r: &[String], c: &str) -> f64 { self.g(r, c).parse().unwrap_or(f64::NAN) } fn i(&self, r: &[String], c: &str) -> i64 { self.f(r, c) as i64 } }
#[derive(Clone, Debug, Default)] struct L { g: usize, coin: String, sd: i64, ti: i64, to: i64, arr: i64, ext: f64, pin: f64, stop: f64, usd: f64, net: f64, raw: f64, walked: bool, jobs: String, step: f64, fine: bool, lim: f64, q: Vec<(i64, f64)>, b: [f64; 5], best: f64, age: i64, prints: usize, hole: bool }
fn band(v: f64) -> usize { if v.is_nan() { 9 } else { [5e6, 20e6, 70e6, 850e6].iter().filter(|x| v >= **x).count() } }
fn wq(mut v: Vec<f64>) -> f64 { v.sort_by(f64::total_cmp); let n = v.len().div_ceil(4).max(1); v[v.len() - n..].iter().sum::<f64>() / n as f64 }
struct Bk { b: Vec<u8>, tick: u64, lot: u64, pu: f64, qu: f64, cover: Vec<(i64, i64)>, idx: Vec<(i64, i64, usize, usize, usize, usize, usize)>, snap: bool }
fn bk(f: &str) -> Option<Bk> { let b = std::fs::read(f).ok()?; if b.len() < 80 { return None } let u4 = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let u8_ = |o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap()); assert!(&b[..4] == b"TKBK");
    let (nb, ns, nw) = (u4(40), u4(44), u8_(72) as usize); let mut o = 80 + nb * 8; let cover = (0..nw).map(|k| (u8_(o + 16 * k) as i64, u8_(o + 16 * k + 8) as i64)).collect(); o += nw * 16;
    let idx = (0..ns).map(|k| { let q = o + 48 * k; (u8_(q) as i64, u8_(q + 8) as i64, u8_(q + 16) as usize, u4(q + 24), u4(q + 28), u4(q + 32), u4(q + 36)) }).collect();
    Some(Bk { tick: u8_(8), lot: u8_(16), pu: 10f64.powi(b[6].into()), qu: 10f64.powi(b[7].into()), snap: u8_(48) != 0, cover, idx, b }) }
type Side = BTreeMap<u64, u64>;
/// the messages of [a, b] one after another: `f(time, bids, asks)` after each; the first call is the state at `a`
fn run(k: &Bk, a: i64, b: i64, mut f: impl FnMut(i64, &Side, &Side)) { if !k.snap { return }
    let from = k.idx.iter().rposition(|e| e.0 <= a).unwrap_or(0); let mut side = [Side::new(), Side::new()]; let mut told = false; let mut seen: Option<i64> = None;
    for (n, s) in k.idx.iter().enumerate().skip(from) { if s.0 > b { break }
        let ck = unz(&k.b[s.2..s.2 + s.3], s.4); let de = unz(&k.b[s.2 + s.3..s.2 + s.3 + s.5], s.6); if n == from { let mut i = 0; for m in &mut side { let c = vi(&ck, &mut i); let mut p = 0; for _ in 0..c { p += vi(&ck, &mut i); let q = vi(&ck, &mut i); m.insert(p, q); } } seen = Some(s.1); }
        let (mut j, mut c, mut last) = (0, 0u64, s.1);
        while j < de.len() { let mut i = j; let t = last + vi(&de, &mut i) as i64; if t > b { break } if t > a && !told { told = true; f(seen.unwrap_or(a), &side[0], &side[1]); }
            let h = vi(&de, &mut i); if h & 1 == 1 { side[0].clear(); side[1].clear(); } for _ in 0..h >> 1 { let x = vi(&de, &mut i); let z = x >> 1; c = if z & 1 == 0 { c + (z >> 1) } else { c - (z >> 1) - 1 }; let q = vi(&de, &mut i); let m = &mut side[usize::from(x & 1 == 0)]; if q == 0 { m.remove(&c); } else { m.insert(c, q); } }
            last = t; j = i; seen = Some(t); if t > a { f(t, &side[0], &side[1]); } } }
    if !told { if let Some(t) = seen { f(t, &side[0], &side[1]); } } }
fn hour(t: i64) -> String { let h = t.div_euclid(3_600_000); format!("{}-{:02}", date(h.div_euclid(24)), h.rem_euclid(24)) }
fn walked(t: &T, r: &[String]) -> Option<f64> { match t.g(r, "status") { "walked" => Some(t.f(r, "real_net_bps")), "maker" | "zero_leg" => Some(t.f(r, "net_bps")), _ => None } }
type Vol = HashMap<(String, i64), f64>;
type Ord_ = HashMap<(usize, String, i64, i64), (i64, i64, f64)>;
fn orders(runs: &str, cell: &str) -> Ord_ { let mut o = HashMap::new(); for g in 0..4usize { let t = T::rd(&format!("{runs}/p{}/blow-orders.tsv", g * 250)); for r in t.r.iter().filter(|r| t.g(r, "cell") == cell && t.g(r, "gone") == "filled") { o.insert((g, t.g(r, "coin").to_string(), t.i(r, "sd").signum(), t.i(r, "t_gone_ms")), (t.i(r, "t_blow_ms"), t.i(r, "t_order_ms"), t.f(r, "extreme"))); } } o }
/// the charge by bands: the mean model - walked gap of the worst quarter of the walked lots of cell 1504, over all of its lots without the band rule for an empty band
fn charge(vol: &Vol, runs: &str, walk: &str, no: &str) -> Vec<f64> { let o = orders(runs, "1504"); let t = T::rd(walk); let mut v: Vec<(usize, f64)> = vec![];
    for r in t.r.iter().filter(|r| t.g(r, "cell") == "1504" && t.g(r, "coin") != no) { let Some(w) = walked(&t, r) else { continue }; let k = ((t.i(r, "phase") / 250) as usize, t.g(r, "coin").to_string(), t.i(r, "sd").signum(), t.i(r, "t_in_ms")); let d = o[&k].0.div_euclid(D); v.push((band(vol.get(&(k.1, d - 1)).copied().unwrap_or(f64::NAN)), t.f(r, "net_bps") - w)) }
    let all = wq(v.iter().map(|x| x.1).collect()); let c: Vec<f64> = (0..10).map(|b| { let x: Vec<f64> = v.iter().filter(|x| x.0 == b).map(|x| x.1).collect(); if x.is_empty() { all } else { wq(x) } }).collect(); eprintln!("charge of cell 1504, bps by band {:?}, {} walked lots by band {:?}", c.iter().map(|x| x.round()).collect::<Vec<_>>(), v.len(), (0..10).map(|b| v.iter().filter(|x| x.0 == b).count()).collect::<Vec<_>>()); c }
fn lots(look: &str, vol: &Vol, runs: &str, walk: &str, cell: &str, ch: &[f64], d0: i64, d1: i64, no: &str) -> Vec<L> {
    let mut step = HashMap::new(); for m in std::fs::read_dir(format!("{look}/list/ctx")).unwrap() { for l in std::fs::read_to_string(m.unwrap().path().join("ticks.tsv")).unwrap().lines() { let c: Vec<&str> = l.split('\t').collect(); step.insert((c[0].to_string(), c[1].parse::<i64>().unwrap()), c[2].parse::<f64>().unwrap()); } }
    let ord = orders(runs, cell); let mut stop = HashMap::new(); for g in 0..4usize { let t = T::rd(&format!("{runs}/p{}/rr-lots.tsv", g * 250)); for r in t.r.iter().filter(|r| t.g(r, "cell") == cell) { stop.insert((g, t.g(r, "coin").to_string(), t.i(r, "sd").signum(), t.i(r, "t_in_ms")), t.f(r, "r_pct")); } }
    let t = T::rd(walk); let mut by: BTreeMap<(usize, i64, String, i64), L> = BTreeMap::new(); let mut nostep = 0;
    for r in t.r.iter().filter(|r| t.g(r, "cell") == cell && t.g(r, "coin") != no) {
        let (g, c, sd, ti, pin) = ((t.i(r, "phase") / 250) as usize, t.g(r, "coin").to_string(), t.i(r, "sd").signum(), t.i(r, "t_in_ms"), t.f(r, "p_in")); let k = (g, c.clone(), sd, ti);
        let (tb, arr, ext) = ord[&k]; let day = tb.div_euclid(D); let st = step.get(&(c.clone(), day - 1)).copied().unwrap_or_else(|| { nostep += 1; step.get(&(c.clone(), day)).copied().unwrap_or(f64::NAN) });
        let w = walked(&t, r); let m = t.f(r, "net_bps"); let s = if w.is_some() { let (o, u) = (t.f(r, "own_px"), t.f(r, "real_px")); if o.is_nan() || u.is_nan() { 0.0 } else { sd as f64 * (o - u) / pin * 1e4 } } else { 0.0 };
        let b = band(vol.get(&(c.clone(), day - 1)).copied().unwrap_or(f64::NAN));
        let l = L { g, coin: c.clone(), sd, ti, to: t.i(r, "t_out_ms"), arr, ext, pin, stop: pin * (1.0 - sd as f64 * stop[&k] / 100.0), usd: t.f(r, "notional_usd"), net: (w.unwrap_or(m - ch[b]) + s) * 1e-4, raw: (w.unwrap_or(m) + s) * 1e-4, walked: w.is_some(), jobs: t.g(r, "job").into(), step: st, fine: st / pin < 1e-4, b: [f64::NAN; 5], best: f64::NAN, age: -1, ..L::default() };
        match by.entry((g, ti, c, sd)) { std::collections::btree_map::Entry::Vacant(e) => { e.insert(l); } std::collections::btree_map::Entry::Occupied(mut e) => { let a = e.get_mut(); let z = a.usd + l.usd; a.net = (a.net * a.usd + l.net * l.usd) / z; a.raw = (a.raw * a.usd + l.raw * l.usd) / z; a.usd = z; a.to = a.to.max(l.to); a.walked &= l.walked; if a.jobs != l.jobs { eprintln!("TWO JOBS {k:?}") } } } }
    let n = by.len(); let o: Vec<L> = by.into_values().filter(|l| (d0..=d1).contains(&l.ti.div_euclid(D))).collect(); eprintln!("cell {cell}: lots {n}, in the days {}, step of the day before absent {nostep}", o.len()); o }
fn par<K: Sync, V: Send>(k: &[K], f: impl Fn(&K) -> V + Sync) -> Vec<V> { let n = AtomicUsize::new(0); let o = Mutex::new(vec![]); std::thread::scope(|s| { for _ in 0..2 { s.spawn(|| loop { let i = n.fetch_add(1, Ordering::Relaxed); if i >= k.len() { break } let v = f(&k[i]); o.lock().unwrap().push(v) }); } }); o.into_inner().unwrap() }
/// moments: the last ms before the send, 30 / 90 ms older, the arrival, 100 ms after it
const AT: [i64; 5] = [-5, -35, -95, 0, 100];
fn sizes(v: &mut [L], store: &str) { let mut h: BTreeMap<(String, i64), Vec<usize>> = BTreeMap::new(); for (i, l) in v.iter().enumerate() { h.entry((l.coin.clone(), (l.arr - 5).div_euclid(3_600_000))).or_default().push(i) } let h: Vec<_> = h.into_iter().collect(); let v0 = &*v;
    let got = par(&h, |((c, _), ix)| { let mut o = vec![]; let Some(k) = bk(&format!("{store}/{c}/{}.bk", hour(v0[ix[0]].arr - 5))) else { return ix.iter().map(|&i| (i, [f64::NAN; 5], f64::NAN, -1i64)).collect() }; for &i in ix { let l = &v0[i]; let (mut b, mut best, mut age) = ([f64::NAN; 5], f64::NAN, -2); for (n, d) in AT.iter().enumerate() { let t = l.arr + d; if !k.cover.iter().any(|c| c.0 <= t && t <= c.1) { continue } run(&k, t, t, |at, bids, asks| { let px = |x: &u64| (x * k.tick) as f64 / k.pu; let us = |x: &u64, q: &u64| px(x) * (q * k.lot) as f64 / k.qu; if bids.is_empty() || asks.is_empty() { if n == 0 { age = -3 } return } b[n] = if l.sd > 0 { bids.iter().filter(|x| px(x.0) <= l.ext * (1.0 + 1e-10) && px(x.0) >= l.stop * (1.0 - 1e-10)).map(|x| us(x.0, x.1)).sum() } else { asks.iter().filter(|x| px(x.0) >= l.ext * (1.0 - 1e-10) && px(x.0) <= l.stop * (1.0 + 1e-10)).map(|x| us(x.0, x.1)).sum() }; if n == 0 { best = if l.sd > 0 { px(bids.keys().next_back().unwrap()) } else { px(asks.keys().next().unwrap()) }; age = t - at; } }) } o.push((i, b, best, age)) } o });
    for (i, b, best, age) in got.into_iter().flatten() { v[i].b = b; v[i].best = best; v[i].age = age; } }
/// the seen days: my own answers from the vendor's raw hours (`risk-row-verify/behind.tsv`) in place of a store
fn told(v: &mut [L], f: &str) { let mut m = HashMap::new(); for l in std::fs::read_to_string(f).unwrap().lines() { let c: Vec<&str> = l.split('\t').collect(); m.insert(c[..5].join("\t"), (c[5].to_string(), c[6].parse::<f64>().unwrap_or(f64::NAN), c[7].parse::<f64>().unwrap_or(f64::NAN))); } for l in v.iter_mut().filter(|l| l.fine) { let (w, best, usd) = &m[&format!("{}\t{}\t{}\t{}\t{}", l.coin, l.arr - 5, l.sd, l.ext, l.stop)]; match w.as_str() { "nofile" => l.age = -1, "oneside" => l.age = -3, _ => { l.age = 0; l.best = *best; l.b = [*usd; 5]; } } } }
fn takes(v: &mut [L]) { let mut by: BTreeMap<(String, i64), Vec<usize>> = BTreeMap::new(); for (i, l) in v.iter_mut().enumerate() { let n = l.pin * (1.0 + 0.025 * l.sd as f64) / l.step; l.lim = l.step * if l.sd > 0 { (n - 1e-6).ceil() } else { (n + 1e-6).floor() }; for d in l.ti.div_euclid(D)..=l.to.div_euclid(D) { by.entry((l.coin.clone(), d)).or_default().push(i) } }
    let by: Vec<_> = by.into_iter().collect(); let v0 = &*v; let got = par(&by, |((c, d), ix)| { let p = tape(c, *d); ix.iter().map(|&i| { let l = &v0[i]; let (mut q, mut n) = (vec![], 0); if let Some(p) = &p { for x in &p[p.partition_point(|x| x.t <= l.ti)..] { if x.t > l.to { break } n += 1; if x.t >= l.ti + 8 && x.t < l.to && x.bm == (l.sd < 0) && l.sd as f64 * (x.p - l.lim) / l.step > 1.0 - 1e-6 { q.push((x.t, x.q)) } } } (i, *d, p.is_none(), n, q) }).collect::<Vec<_>>() });
    let mut g: Vec<_> = got.into_iter().flatten().collect(); g.sort_by_key(|x| (x.0, x.1)); for (i, _, hole, n, q) in g { let l = &mut v[i]; l.hole |= hole; l.prints += n; let full = l.usd / 2.0 / l.pin; let mut have: f64 = l.q.iter().filter(|x| x.0 >= l.ti + 100).map(|x| x.1).sum(); for x in q { if have >= full { break } if x.0 >= l.ti + 100 { have += x.1 } l.q.push(x) } } }
include!("read.rs");
fn main() { let a: Vec<String> = std::env::args().collect(); if a[1] == "ext" { return ext(&a[2]) } if a[1] == "read" { return read(&a[2], a[3].parse().unwrap(), a[4].parse().unwrap()) }
    let (look, d0, d1, no) = (&a[2], a[8].parse().unwrap(), a[9].parse().unwrap(), if a[10] == "1" { "LYNUSDT" } else { "-" }); let mut vol: Vol = HashMap::new(); let t = T::rd(&format!("{look}/list/days.tsv")); for r in &t.r { vol.insert((t.g(r, "sym").to_string(), t.i(r, "day")), t.f(r, "usd")); }
    let ch = charge(&vol, &a[3], &a[4], no); let mut live = lots(look, &vol, &a[3], &a[4], "3404", &ch, d0, d1, no); let mut life = lots(look, &vol, &a[5], &a[6], "3405", &ch, d0, d1, no); if a[7].ends_with(".tsv") { told(&mut life, &a[7]) } else { sizes(&mut life, &a[7]) } takes(&mut live); takes(&mut life);
    for (w, v) in [("live", &live), ("life", &life)] { for l in v { println!("{w}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", l.g, l.coin, l.sd, l.ti, l.to, l.arr, l.ext, l.pin, l.stop, l.usd, l.net, l.raw, u8::from(l.walked), l.step, u8::from(l.fine), l.lim, l.b.map(|x| x.to_string()).join(","), l.best, l.age, l.prints, u8::from(l.hole), l.q.iter().map(|q| format!("{}:{}", q.0, q.1)).collect::<Vec<_>>().join(",")) } } }
