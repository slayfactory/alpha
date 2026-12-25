//! TK-1125 next-wall, the verifier's own reader. No crate of the project. Modes: e (touch and rows after it), c (every capped row of the store), i (index rows of 5.000 %).
use std::{collections::{BTreeMap, HashMap}, env, fs, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
const D: i64 = 86_400_000;
const LAST: i64 = 20_805;
fn varints(raw: &[u8]) -> Vec<u64> { let (mut out, mut v, mut s) = (Vec::new(), 0u64, 0); for &b in raw { v |= u64::from(b & 127) << s; if b < 128 { out.push(v); v = 0; s = 0 } else { s += 7 } } out }
fn date(day: i64) -> String {
    let z = day + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), m, d)
}
#[derive(Clone, Copy)] struct P { t: i64, p: f64, bm: bool }
fn day(coin: &str, d: i64) -> Vec<P> {
    if d > LAST { return Vec::new() }
    let Ok(b) = fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))) else { return Vec::new() };
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let (n, ca) = (u(28), u(68));
    let a = zstd::decode_all(&b[96..96 + ca]).unwrap(); let mut p = i64::from_le_bytes(a[0..8].try_into().unwrap()); let g = i64::from_le_bytes(a[8..16].try_into().unwrap());
    let w = varints(&a[16..]); let mut t = d * D; let mut x = Vec::with_capacity(n);
    for k in 0..n { let (z, o) = (w[2 * k], w[2 * k + 1]); p += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; t += (o >> 1) as i64; x.push(P { t, p: p as f64 / 1e8, bm: o & 1 == 1 }) }
    x
}
#[derive(Clone, Copy)] struct R { t: i64, m: f64, i: f64 }
fn rows(coin: &str) -> Vec<R> {
    let mut v: Vec<R> = Vec::new();
    for d in ["/dev/shm/tk1125-mark", "/dev/shm/tk1125-mev-mark"] { v.extend(fs::read(format!("{d}/{coin}.mk")).unwrap_or_default().chunks_exact(24).map(|r| { let g = |k: usize| i64::from_le_bytes(r[k..k + 8].try_into().unwrap()); R { t: g(0), m: g(8) as f64 / 1e8, i: g(16) as f64 / 1e8 } })) }
    v.sort_by_key(|r| r.t); v.dedup_by_key(|r| r.t); v
}
fn at(r: &[R], t: i64) -> Option<usize> { r.partition_point(|x| x.t <= t).checked_sub(1) }
struct T(Vec<String>, Vec<Vec<String>>);
impl T { fn read(p: &str) -> T { let s = fs::read_to_string(p).expect(p); let mut l = s.lines(); T(l.next().unwrap().split('\t').map(String::from).collect(), l.map(|x| x.split('\t').map(String::from).collect()).collect()) } fn c(&self, n: &str) -> usize { self.0.iter().position(|x| x == n).expect(n) } }
struct Rng(u64);
impl Rng { fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9); z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb); z ^ (z >> 31) } fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize } }
fn q(v: &[f64], p: f64) -> f64 { let mut v: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect(); if v.is_empty() { return f64::NAN } v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * p).round() as usize] }
fn all<A: Sync, F: Fn(&A) + Sync>(v: &[A], f: F) { let n = AtomicUsize::new(0); std::thread::scope(|s| { for _ in 0..3 { s.spawn(|| loop { let k = n.fetch_add(1, Ordering::Relaxed); let Some(x) = v.get(k) else { break }; f(x) }); } }) }
/// the wider of coin-day and 3-day-block bands of `stat` over items (cluster names, sums)
fn band(items: &[(String, i64, Vec<f64>)], stat: &dyn Fn(&[f64]) -> f64, draws: usize) -> (f64, f64, f64) {
    let w = items[0].2.len(); let mut best = (0.0, 0.0, 0.0);
    for by in 0..2 {
        let mut g: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        for (d, b, s) in items { let e = g.entry(if by == 0 { d.clone() } else { b.to_string() }).or_insert_with(|| vec![0.0; w]); for k in 0..w { e[k] += s[k] } }
        let g: Vec<Vec<f64>> = g.into_values().collect(); let mut r = Rng(3); let mut o = Vec::new();
        for _ in 0..draws { let mut z = vec![0.0; w]; for _ in 0..g.len() { let x = &g[r.below(g.len())]; for k in 0..w { z[k] += x[k] } } let x = stat(&z); if x.is_finite() { o.push(x) } }
        let m = o.iter().sum::<f64>() / o.len() as f64; let se = (o.iter().map(|x| (x - m).powi(2)).sum::<f64>() / o.len() as f64).sqrt();
        let (lo, hi) = (q(&o, 0.025), q(&o, 0.975)); if by == 0 || hi - lo > best.1 - best.0 { best = (lo, hi, se) }
    }
    best
}
const TAPE_MS: i64 = 10_000;
struct Bl { sd: i64, t0: i64, until: i64, from: f64 }
/// the escaped letters of the file as letters
fn plain(a: &str) -> String { let mut o = String::new(); let mut p = a.split("\\u"); o.push_str(p.next().unwrap_or("")); for x in p { o.push(u32::from_str_radix(&x[..4], 16).ok().and_then(char::from_u32).unwrap_or('?')); o.push_str(&x[4..]) } o }
fn bounds() -> HashMap<String, f64> { let s = fs::read_to_string("/data/tk1125/exinfo-20261222.json").unwrap(); s.split("\"], \"").filter_map(|x| { let x = x.trim_start_matches('{').trim_start_matches('"'); let (a, b) = x.split_once("\": [\"")?; Some((plain(a), b.split('"').next()?.parse().ok()?)) }).collect() }
fn blows() -> BTreeMap<String, Vec<Bl>> {
    let m = T::read("/data/tk1125/who-blow/marks25.tsv"); let k = ["coin", "sd", "t0", "ref", "ext", "status", "t_e"].map(|x| m.c(x)); let mut o: BTreeMap<String, Vec<Bl>> = BTreeMap::new();
    for r in &m.1 { if r[k[5]] != "ok" || r[k[0]] == "LYNUSDT" { continue } let (a, b): (f64, f64) = (r[k[3]].parse().unwrap(), r[k[4]].parse().unwrap()); let t0: i64 = r[k[2]].parse().unwrap(); if (b / a - 1.0).abs() < 0.05 || t0 / D > LAST { continue }
        let e: i64 = r[k[6]].parse().unwrap_or(t0); o.entry(r[k[0]].clone()).or_default().push(Bl { sd: r[k[1]].parse().unwrap(), t0, until: e.max(t0 + 1000), from: a }) }
    o
}
struct Tape { coin: String, days: BTreeMap<i64, Vec<P>> }
impl Tape {
    fn get(&mut self, from: i64, to: i64) -> Vec<P> { let mut v = Vec::new(); while self.days.len() > 3 { let k = *self.days.keys().next().unwrap(); self.days.remove(&k); } for d in from / D..=to / D { if !self.days.contains_key(&d) { let x = day(&self.coin, d); self.days.insert(d, x); } let x = &self.days[&d]; let (a, b) = (x.partition_point(|p| p.t < from), x.partition_point(|p| p.t <= to)); v.extend_from_slice(&x[a..b]) } v }
    /// the settlement of a delisting: the last print of the coin within 5 minutes of 09:00
    fn gone(&mut self) -> Option<i64> { let d = (20_727..=LAST).rev().find(|d| fs::metadata(format!("/data/p42-tk599/tick-store/{0}/{0}-{1}.tk", self.coin, date(*d))).is_ok())?; let t = day(&self.coin, d).last()?.t; let g = d * D + 9 * 3_600_000; ((t - g).abs() <= 300_000).then_some(g) }
}
fn st(a: f64, b: f64) -> f64 { (b / a - 1.0) * 100.0 }
/// the size of the next step the cap tells after row k, `None` = says nothing
fn told(r: &[R], k: usize, up: f64) -> Option<f64> { if k == 0 || r[k].t - r[k - 1].t > 1500 { return None } let g = up * st(r[k].m, r[k].i); ((up * st(r[k - 1].m, r[k].m) - 3.0).abs() <= 0.001 && g > 0.0).then(|| g.min(3.0)) }
fn fresh(r: &[R], t: i64) -> Option<usize> { at(r, t).filter(|k| t - r[*k].t <= 1500 && *k > 0 && r[*k].t - r[*k - 1].t <= 1500) }
fn nx(r: &[R], k: usize) -> Option<R> { r.get(k + 1).filter(|x| x.t - r[k].t <= 1500).copied() }
fn px(v: &[P], t: i64) -> Option<f64> { v.partition_point(|p| p.t <= t).checked_sub(1).map(|k| v[k].p) }
fn far(v: &[P], a: i64, b: i64, line: f64, up: f64) -> f64 { v[v.partition_point(|p| p.t < a)..].iter().take_while(|p| p.t <= b).map(|p| up * st(line, p.p)).fold(-99.0, f64::max) }
// ---- spot of the other venues
type Px = Vec<(i64, f64)>;
fn live(p: &Px, t: i64) -> Option<f64> { let k = p.partition_point(|x| x.0 <= t).checked_sub(1)?; (t - p[k].0 <= 10_000).then_some(p[k].1) }
fn spot(venue: &str, s: &str) -> Px { fs::read(format!("/dev/shm/tk1125-spot-tape/{venue}/{s}.bin")).unwrap_or_default().chunks_exact(16).map(|r| (i64::from_le_bytes(r[..8].try_into().unwrap()), f64::from_le_bytes(r[8..].try_into().unwrap()))).collect() }
fn sources(coin: &str, tab: &T) -> Vec<(f64, bool, Px)> {
    let mut o = Vec::new();
    for r in tab.1.iter().filter(|r| r[0] == coin && r[1] != "-") { let w: f64 = r[4].parse().unwrap(); if r[1] == "binance_future" { o.push((w, true, Vec::new())); continue } let mut p = spot(&r[1], &r[3]); if r[6] != "-" { let l = spot(&r[1], &r[7]); let mul = r[6] == "*"; p = p.iter().filter_map(|x| { let k = l.partition_point(|y| y.0 <= x.0).checked_sub(1)?; Some((x.0, if mul { x.1 * l[k].1 } else { x.1 / l[k].1 })) }).collect(); } if !p.is_empty() { o.push((w, false, p)) } }
    o
}
fn fmt(v: &[f64]) -> String { format!("{:.2}/{:.2}/{:.2}", q(v, 0.1), q(v, 0.5), q(v, 0.9)) }
fn cd(coin: &str, t: i64) -> String { format!("{coin}/{}", t / D) }
fn blk(t: i64) -> i64 { (t / D - 20_727).div_euclid(3) }
type Yes = (String, i64, bool);
fn sh(v: &[Yes]) -> String { if v.is_empty() { return "- (0)".into() } let n = v.iter().filter(|x| x.2).count(); let days: std::collections::BTreeSet<&String> = v.iter().map(|x| &x.0).collect(); let it: Vec<(String, i64, Vec<f64>)> = v.iter().map(|x| (x.0.clone(), x.1, vec![1.0, f64::from(u8::from(x.2))])).collect(); let b = band(&it, &|s| 100.0 * s[1] / s[0], 2000); format!("{:.0} [{:.0}; {:.0}] ({n} of {}, {} cd)", 100.0 * n as f64 / v.len() as f64, b.0, b.1, v.len(), days.len()) }

#[derive(Clone, Default)] struct Ev { coin: String, sd: i64, t0: i64, t: i64, left: i64, a: Option<f64>, b5: bool, fly: Option<f64>, flyany: bool, ix: [f64; 3], mk: f64, p2: f64, spot: Option<f64>, all: Option<f64>, one: f64, two: f64, past: f64, reach2: bool, left2: i64, before: i64, stand2: f64, half2: bool }
/// one row received while the price stood somewhere near the wall
#[derive(Clone, Default)] struct Mo { coin: String, t: i64, ev: bool, near: bool, src: usize, capped: bool, a: Option<f64>, any: f64, own: f64, one: f64, left: i64, known: f64, next: f64, pres: f64, alive: bool, sd: i64, five: bool, kn10: f64, id: usize, st10: f64, ms: i64 }
fn moment(coin: &str, r: &[R], k: usize, v: &[P], own: &[P], up: f64, bound: f64) -> Option<Mo> {
    let t = r[k].t + 99; if k == 0 || r[k].t - r[k - 1].t > 1500 { return None } let n = nx(r, k)?; let w = r[k].m * (1.0 + up * bound); let a = told(r, k, up); let ka = w * (1.0 + up * a.unwrap_or(3.0) / 100.0);
    Some(Mo { coin: coin.into(), t, capped: (up * st(r[k - 1].m, r[k].m) - 3.0).abs() <= 0.001, a, any: up * st(w, px(v, t)?), own: up * st(w, px(own, t).unwrap_or(f64::NAN)), one: up * st(r[k].m, n.m), left: n.t - t, known: far(own, n.t, n.t + 1000, ka, up), kn10: far(own, n.t, n.t + 10_000, ka, up), next: far(own, n.t, n.t + 1000, n.m * (1.0 + up * bound), up), pres: far(own, n.t, n.t + 1000, w, up), sd: -(up as i64), st10: px(own, n.t + 10_000).map_or(f64::NAN, |p| up * st(ka, p)), ms: own.iter().find(|p| p.t >= n.t && up * st(ka, p.p) >= 0.0).map_or(-1, |p| p.t - n.t), ..Default::default() })
}
fn table(name: &str, m: &[Mo]) {
    // one vote a stick (id) by its first moment that fits
    for (dn, lo) in [("any", -99.0), ("within 2 %", -2.0), ("within 1 %", -1.0), ("within 0.5 %", -0.5)] { for own in [false, true] { if own && lo < -90.0 { continue }
        let first = |cap: bool| { let mut seen = std::collections::BTreeSet::new(); let mut o: Vec<&Mo> = m.iter().filter(|x| (if own { x.own } else { x.any }) >= lo && if cap { x.a.is_some_and(|a| a >= 0.5) } else { !x.capped }).collect(); o.sort_by_key(|x| x.t); o.retain(|x| seen.insert((x.coin.clone(), x.id))); o };
        let y = |v: &[&Mo], f: &dyn Fn(&Mo) -> bool| sh(&v.iter().map(|x| (cd(&x.coin, x.t), blk(x.t), f(x))).collect::<Vec<_>>());
        let (c, n) = (first(true), first(false)); let g = |v: &[&Mo], f: &dyn Fn(&Mo) -> f64| fmt(&v.iter().map(|x| f(x)).collect::<Vec<_>>());
        println!("{name} | {dn}, {} print | KNOWN {} | next row 0.5+ {} | price vs wall {} | known size {} | known wall in 1 s {} | in 10 s {} | +0.5 past it 1 s {} | own next wall 1 s {} | past the present wall 0.5+ in 1 s {} | ms left {}", if own { "own side's" } else { "last" }, c.len(), y(&c, &|x| x.one >= 0.5), g(&c, &|x| if own { x.own } else { x.any }), g(&c, &|x| x.a.unwrap()), y(&c, &|x| x.known >= 0.0), y(&c, &|x| x.kn10 >= 0.0), y(&c, &|x| x.known >= 0.5), y(&c, &|x| x.next >= 0.0), y(&c, &|x| x.pres >= 0.5), g(&c, &|x| x.left as f64));
        println!("{name} | {dn}, {} print | TWIN {} | next row 0.5+ {} | step {} | price vs wall {} | 3 % past the present wall in 1 s {} | in 10 s {} | own next wall 1 s {} | +0.5 past it {} | past the present wall 0.5+ in 1 s {}", if own { "own side's" } else { "last" }, n.len(), y(&n, &|x| x.one >= 0.5), g(&n, &|x| x.one), g(&n, &|x| if own { x.own } else { x.any }), y(&n, &|x| x.known >= 0.0), y(&n, &|x| x.kn10 >= 0.0), y(&n, &|x| x.next >= 0.0), y(&n, &|x| x.next >= 0.5), y(&n, &|x| x.pres >= 0.5));
        println!("{name} | {dn}, {} print | furthest past the known wall in 10 s: known {} , twin (3 % line) {} | stands from it at 10 s: known {} , twin {}", if own { "own side's" } else { "last" }, g(&c, &|x| x.kn10), g(&n, &|x| x.kn10), g(&c, &|x| x.st10), g(&n, &|x| x.st10));
        if lo == -2.0 && !own { for x in &c { println!("      {} {} up {} | price vs wall {:.2} | told {:.2} came {:.2} | known wall come to {} ms after the row, furthest in 10 s {:.2}, stands {:.2}", x.coin, x.t, -x.sd, x.any, x.a.unwrap(), x.one, x.ms, x.kn10, x.st10) } }
        let s: Vec<&Mo> = n.iter().copied().filter(|x| x.one >= 0.5).collect(); println!("{name} | {dn} | TWIN whose next row moved 0.5+ (seen after) {} | its own next wall 1 s {} | past the present wall 0.5+ {}", s.len(), y(&s, &|x| x.next >= 0.0), y(&s, &|x| x.pres >= 0.5));
    } }
}
fn e() {
    let bd = bounds(); let src = T::read("/data/tk1125/mark-spot/sources.tsv"); let jobs: Vec<(String, Vec<Bl>)> = blows().into_iter().collect(); println!("blows {}", jobs.iter().map(|x| x.1.len()).sum::<usize>());
    let res: Mutex<(Vec<Ev>, Vec<Mo>, [usize; 4])> = Mutex::default();
    all(&jobs, |(coin, list)| {
        let r = rows(coin); if r.is_empty() { return } let Some(&bound) = bd.get(coin) else { res.lock().unwrap().2[0] += list.len(); return }; let mut tp = Tape { coin: coin.clone(), days: BTreeMap::new() }; let gone = tp.gone(); let mut sp: Option<Vec<(f64, bool, Px)>> = None; let (mut ev, mut mo) = (Vec::new(), Vec::new()); let mut c = [0usize; 4]; let mut seen = std::collections::BTreeSet::new();
        for b in list {
            let up = -b.sd as f64; let v = tp.get(b.t0 - 60_000, b.until.max(b.t0 + 62_000) + 14_000); let own: Vec<P> = v.iter().copied().filter(|p| p.bm == (b.sd > 0)).collect();
            let wall = |k: usize| r[k].m * (1.0 + up * bound); let dead = |t: i64| gone.is_some_and(|g| t >= g - 1_800_000 && t < g + 300_000);
            let id = b.t0 as usize;
            // every row in the minute after the blow, touched or not
            let mut rowsof = |ev: bool, from: i64, to: i64, alive_to: i64, mo: &mut Vec<Mo>| { let mut k = r.partition_point(|x| x.t + 99 <= from); while k < r.len() && r[k].t + 99 <= to { if let Some(mut m) = moment(coin, &r, k, &v, &own, up, bound) { m.ev = ev; m.id = id; m.alive = m.t <= alive_to; m.five = own.iter().any(|p| p.t >= b.t0 && p.t <= m.t && up * st(b.from, p.p) >= 5.0); if (ev || m.any >= -2.0 || m.own >= -2.0) && !dead(m.t) { mo.push(m) } } k += 1 } };
            rowsof(false, b.t0, b.t0 + 60_000, 0, &mut mo);
            let hit = own.iter().find(|p| p.t >= b.t0 && p.t <= b.until && at(&r, p.t).is_some_and(|k| p.t - r[k].t <= 1500 && up * st(wall(k), p.p) > -2.0));
            let Some(h) = hit else { c[1] += 1; continue }; if dead(h.t + 4) { c[2] += 1; continue } if !seen.insert((b.sd, h.t)) { c[3] += 1; continue }
            let t = h.t + 4; let mut f = own[own.partition_point(|p| p.t < h.t)..].iter().scan(None::<f64>, |s, p| { let x = s.map_or(p.p, |x| if up * (p.p - x) > 0.0 { p.p } else { x }); *s = Some(x); Some((p.t, -up * st(x, p.p) >= 2.0)) }); let end = f.find(|x| x.1 || x.0 > h.t + TAPE_MS).map_or(h.t + TAPE_MS, |x| (x.0 - 1).min(h.t + TAPE_MS));
            rowsof(true, t, h.t + TAPE_MS, end, &mut mo);
            let Some(k) = fresh(&r, t - 95) else { continue }; let mut x = Ev { coin: coin.clone(), sd: b.sd, t0: b.t0, t, before: h.t - b.t0, ..Default::default() };
            x.a = told(&r, k, up); x.b5 = (up * st(r[k - 1].i, r[k].i) - 5.0).abs() <= 0.001; x.mk = up * st(r[k - 1].m, r[k].m); for (j, s) in x.ix.iter_mut().enumerate() { *s = if k > j { up * st(r[k - j - 1].i, r[k - j].i) } else { f64::NAN } }
            let n = nx(&r, k); x.left = n.map_or(-1, |n| n.t - t); x.one = n.map_or(f64::NAN, |n| up * st(r[k].m, n.m)); let n2 = n.and_then(|_| nx(&r, k + 1)); x.two = n2.map_or(f64::NAN, |n| up * st(r[k].m, n.m)); x.left2 = n2.map_or(-1, |n| n.t - t);
            // the row stamped but not received yet
            if let Some(j) = fresh(&r, t).filter(|j| *j > k) { x.flyany = true; x.fly = told(&r, j, up) }
            x.past = far(&own, t, t + 10_000, wall(k), up); if let Some(n) = n2 { let w2 = n.m * (1.0 + up * bound); let f = far(&own, n.t, n.t + 1000, w2, up); x.reach2 = f >= 0.0; x.half2 = f >= 0.5; x.stand2 = px(&own, n.t).map_or(f64::NAN, |p| up * st(w2, p)) }
            // the median of three with the index held: the mean of (futures - index) over 30 s goes on by itself
            let rule = |s: i64| -> Option<f64> { let mut z = 0.0; for j in 0..30 { let u = s - j * 1000; let a = at(&r[..=k], u)?; z += px(&v, u.min(t))? - r[a].i } let i = r[at(&r[..=k], s)?].i; let mut m = [i, i + z / 30.0, px(&v, s.min(t))?]; m.sort_by(f64::total_cmp); Some(m[1]) };
            x.p2 = match (rule(r[k].t), rule(r[k].t + 1000)) { (Some(a), Some(b)) => (up * st(a, b)).min(3.0), _ => f64::NAN };
            // the other venues' trades and our own, all that was printed by the touch
            let s = sp.get_or_insert_with(|| sources(coin, &src)); let (u0, u1) = (r[k].t - 1750, h.t); let mut sum = [0.0; 2]; let mut heard = [false; 2];
            for (w, fut, p) in s.iter() { let g = if *fut { px(&v, u0).zip(px(&v, u1)) } else { live(p, u0).zip(live(p, u1)) }; let Some((a, b)) = g else { continue }; let z = w * (b / a - 1.0); sum[1] += z; heard[1] = true; if !fut { sum[0] += z; heard[0] = true } }
            x.spot = heard[0].then_some(up * sum[0] * 100.0); x.all = heard[1].then_some(up * sum[1] * 100.0); ev.push(x);
        }
        let mut l = res.lock().unwrap(); l.0.extend(ev); l.1.extend(mo); for j in 0..4 { l.2[j] += c[j] }
    });
    let (ev, mo, c) = res.into_inner().unwrap(); println!("events {} (no bound {}, not near {}, delisting {}, same moment {}); coin-days {}", ev.len(), c[0], c[1], c[2], c[3], ev.iter().map(|x| cd(&x.coin, x.t)).collect::<std::collections::BTreeSet<_>>().len());
    let g = |f: &dyn Fn(&Ev) -> f64| fmt(&ev.iter().map(f).collect::<Vec<_>>()); let n = |f: &dyn Fn(&Ev) -> bool| ev.iter().filter(|x| f(x)).count();
    println!("ms from the blow {} ; ms to the next stamp {} ; next row {} two {}", g(&|x| x.before as f64), g(&|x| x.left as f64), g(&|x| x.one), g(&|x| x.two));
    println!("received rows: capped and more to come {} ; index 5.000 {} ; index step of the last row {} ; 0.5+ {} ; of the last three any 0.5+ {} ; mark step 0.5+ {}", n(&|x| x.a.is_some()), n(&|x| x.b5), g(&|x| x.ix[0]), n(&|x| x.ix[0] >= 0.5), n(&|x| x.ix.iter().any(|y| *y >= 0.5)), n(&|x| x.mk >= 0.5));
    println!("a row stamped, not received: {} ; it is capped with more to come: {}", n(&|x| x.flyany), n(&|x| x.fly.is_some())); for x in ev.iter().filter(|x| x.fly.is_some()) { println!("   {} {} told {:.2}", x.coin, x.t, x.fly.unwrap()) }
    let y = |v: &[&Ev], f: &dyn Fn(&Ev) -> bool| sh(&v.iter().map(|x| (cd(&x.coin, x.t), blk(x.t), f(x))).collect::<Vec<_>>());
    let all_e: Vec<&Ev> = ev.iter().collect(); println!("every event: next row 0.5+ {} ; row after it 0.5+ {} 1+ {} 2+ {} ; came to the wall of the row after next in 1 s {} ; 0.5 past it {} ; stands {} ; 0.5 past the present wall in 10 s {}", y(&all_e, &|x| x.one >= 0.5), y(&all_e, &|x| x.two >= 0.5), y(&all_e, &|x| x.two >= 1.0), y(&all_e, &|x| x.two >= 2.0), y(&all_e, &|x| x.reach2), y(&all_e, &|x| x.half2), g(&|x| x.stand2), y(&all_e, &|x| x.past >= 0.5));
    type S = (&'static str, fn(&Ev) -> f64); let sg: [S; 3] = [("30 s mean of the gap goes on, index held", |x| x.p2), ("spot sum at the touch", |x| x.spot.unwrap_or(f64::NAN)), ("spot and our futures at the touch", |x| x.all.unwrap_or(f64::NAN))];
    for (nm, f) in sg { println!("{nm}: speaks {} , size {}", n(&|x| f(x).is_finite()), fmt(&ev.iter().map(f).collect::<Vec<_>>())); for m in [0.3, 0.5, 1.0, 2.0, 3.0] { let v: Vec<&Ev> = ev.iter().filter(|x| f(x) >= m).collect(); println!("   {m}+ : {} | next row 0.5+ {} | row after next 0.5+ {} , 1+ {} , at least the told size (3 at most) {} | ms to it {} | came to that wall in 1 s {} , 0.5 past it {} | stands {}", v.len(), y(&v, &|x| x.one >= 0.5), y(&v, &|x| x.two >= 0.5), y(&v, &|x| x.two >= 1.0), y(&v, &|x| x.two >= f(x).min(3.0)), fmt(&v.iter().map(|x| x.left2 as f64).collect::<Vec<_>>()), y(&v, &|x| x.reach2), y(&v, &|x| x.half2), fmt(&v.iter().map(|x| x.stand2).collect::<Vec<_>>())) } }
    println!("\nROWS AFTER THE TOUCH (160 events, 10 s): {} moments, alive {}", mo.iter().filter(|x| x.ev).count(), mo.iter().filter(|x| x.ev && x.alive).count());
    let a: Vec<Mo> = mo.iter().filter(|x| x.ev && x.alive).cloned().collect(); table("alive (his rule)", &a); let a: Vec<Mo> = mo.iter().filter(|x| x.ev).cloned().collect(); table("10 s after the touch", &a);
    let a: Vec<Mo> = mo.iter().filter(|x| !x.ev).cloned().collect(); println!("\nEVERY ROW OF THE MINUTE AFTER ANY BLOW OF 5 %, PRICE WITHIN 2 % OF THE WALL: {}", a.len()); table("a minute after any blow", &a);
}
/// every capped row with 0.5 % and more to come, in every coin and every stored second
fn c() {
    let bd = bounds(); let mut names: Vec<String> = ["/dev/shm/tk1125-mark", "/dev/shm/tk1125-mev-mark"].iter().flat_map(|d| fs::read_dir(d).unwrap()).filter_map(|x| x.unwrap().file_name().to_string_lossy().strip_suffix(".mk").map(String::from)).filter(|x| x != "LYNUSDT").collect(); names.sort(); names.dedup();
    let bl = blows(); #[derive(Default)] struct O { mo: Vec<Mo>, ix: Vec<(String, i64, bool, bool, bool, f64, f64, f64, f64)>, rows: usize, capped: usize }
    let res: Mutex<O> = Mutex::default();
    all(&names, |coin| { let r: Vec<R> = rows(coin).into_iter().filter(|x| (20_727..=LAST).contains(&(x.t / D))).collect(); let Some(&bound) = bd.get(coin) else { println!("no bound {coin} rows {}", r.len()); return }; let mut tp = Tape { coin: coin.clone(), days: BTreeMap::new() }; let mut o = O::default(); o.rows = r.len(); let mut gone: Option<Option<i64>> = None; let mut last: i64 = 0; let mut id = 0usize; let none = Vec::new(); let b = bl.get(coin).unwrap_or(&none);
        for k in 1..r.len() { if r[k].t - r[k - 1].t > 1500 { continue }
            for up in [-1.0, 1.0] {
                let five = (up * st(r[k - 1].i, r[k].i) - 5.0).abs() <= 0.001; let a = told(&r, k, up); if a.is_none() && !five { continue }
                let g = *gone.get_or_insert_with(|| tp.gone()); if g.is_some_and(|g| r[k].t >= g - 1_800_000 && r[k].t < g + 300_000) { continue }
                let v = tp.get(r[k].t - 30_000, r[k].t + 13_000); let own: Vec<P> = v.iter().copied().filter(|p| p.bm == (up < 0.0)).collect(); let m = moment(coin, &r, k, &v, &own, up, bound);
                if five { let nr = b.iter().any(|b| r[k].t >= b.t0 && r[k].t <= b.t0 + 60_000); let same = b.iter().any(|b| r[k].t >= b.t0 && r[k].t <= b.t0 + 60_000 && -b.sd as f64 == up); let n = nx(&r, k); o.ix.push((coin.clone(), r[k].t, a.is_some(), nr, same, n.map_or(f64::NAN, |n| up * st(r[k].i, n.i)), n.map_or(f64::NAN, |n| up * st(r[k].m, n.m)), m.as_ref().map_or(f64::NAN, |m| m.any), m.as_ref().map_or(f64::NAN, |m| m.next))) }
                if a.is_some_and(|a| a >= 0.5) { o.capped += 1; if let Some(mut m) = m { if r[k].t - last > 60_000 { id += 1 } last = r[k].t; m.id = id; m.near = b.iter().any(|b| r[k].t >= b.t0 && r[k].t <= b.t0 + 60_000); o.mo.push(m) } }
            } }
        let mut l = res.lock().unwrap(); l.mo.extend(o.mo); l.ix.extend(o.ix); l.rows += o.rows; l.capped += o.capped; });
    let o = res.into_inner().unwrap(); println!("coins {}, rows {}, capped rows with 0.5+ to come {} (with a next row and a price {}), of them within a minute of a blow of 5 % {}; stood within 2 % of the wall {}, 1 % {}", names.len(), o.rows, o.capped, o.mo.len(), o.mo.iter().filter(|x| x.near).count(), o.mo.iter().filter(|x| x.any >= -2.0).count(), o.mo.iter().filter(|x| x.any >= -1.0).count());
    table("every capped row stored", &o.mo);
    let y = |v: &[&(String, i64, bool, bool, bool, f64, f64, f64, f64)], f: &dyn Fn(&(String, i64, bool, bool, bool, f64, f64, f64, f64)) -> bool| sh(&v.iter().map(|x| (cd(&x.0, x.1), blk(x.1), f(x))).collect::<Vec<_>>());
    println!("\nINDEX ROWS OF 5.000 %"); let big = ["PUMPBTCUSDT", "GUAUSDT"];
    for (n, f) in [("all", (|_| true) as fn(&(String, i64, bool, bool, bool, f64, f64, f64, f64)) -> bool), ("not told by the cap", |x| !x.2), ("not told, without the two coins", |x| !x.2 && !["PUMPBTCUSDT", "GUAUSDT"].contains(&x.0.as_str())), ("within a minute of a blow", |x| x.3), ("not told, within a minute of a blow", |x| !x.2 && x.3), ("not told, the same way as the blow", |x| !x.2 && x.4), ("not told, the same way, without the two coins", |x| !x.2 && x.4 && !["PUMPBTCUSDT", "GUAUSDT"].contains(&x.0.as_str())), ("not told, price within 2 % of the wall", |x| !x.2 && x.7 >= -2.0), ("not told, price within 5 % of the wall", |x| !x.2 && x.7 >= -5.0), ("any, price within 2 % of the wall", |x| x.7 >= -2.0)] {
        let v: Vec<&_> = o.ix.iter().filter(|x| f(x)).collect(); let coins: std::collections::BTreeSet<&String> = v.iter().map(|x| &x.0).collect(); println!("{n}: rows {} coins {} | next index step the same way {} , median {} | next mark 0.5+ {} | price vs wall {} | came to its next wall {}", v.len(), coins.len(), y(&v, &|x| x.5 > 0.0), fmt(&v.iter().map(|x| x.5).collect::<Vec<_>>()), y(&v, &|x| x.6 >= 0.5), fmt(&v.iter().map(|x| x.7).collect::<Vec<_>>()), y(&v, &|x| x.8 >= 0.0)) }
    let mut by: BTreeMap<&str, usize> = BTreeMap::new(); for x in o.ix.iter().filter(|x| !x.2 && x.3) { *by.entry(&x.0).or_default() += 1 } println!("not told near a blow, by coin {by:?}; {big:?}");
}
fn main() { match env::args().nth(1).as_deref() { Some("e") => e(), Some("c") => c(), _ => panic!("e | c") } }
