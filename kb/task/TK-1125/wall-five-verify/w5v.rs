//! TK-1125 wall-five, the verifier's own reader: A = sticks at the wall against lines that are no wall and twins; B = ends and R by the gap. No crate of the project.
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
// ------------------------------------------------------------------------------------------------ A
struct Blow { coin: String, sd: i64, t0: i64, until: i64, bound: f64, wall: bool }
const HOLD: [i64; 5] = [0, 100, 250, 500, 1000];
const X: [i64; 3] = [1000, 3000, 10_000];
#[derive(Clone)] struct Hit { coin: String, sd: i64, t0: i64, kind: usize, bound: f64, touch: i64, dist: f64, s10: f64, s1: f64, s60: f64, kinds: [u8; 5], past: [f64; 3], end: [f64; 3], past_r: [f64; 3], end_r: [f64; 3], wait: i64, moved: f64, pinned: bool, over_before: f64, trade: [f64; 3], any5: bool, after60: f64 }
/// everything about one line of one blow; `inside` as a part of the price
fn walk(b: &Blow, own: &[P], any: &[P], r: &[R], inside: f64, kind: usize) -> Option<Hit> {
    let up = -b.sd as f64; let l = |k: usize| r[k].m * (1.0 + up * (b.bound - inside)); let past = |p: f64, w: f64| up * (p / w - 1.0) * 100.0;
    let (i, k) = own.iter().enumerate().filter(|x| x.1.t >= b.t0 && x.1.t <= b.until).find_map(|(i, p)| { let k = at(r, p.t)?; (p.t - r[k].t <= 1500 && past(p.p, l(k)) > -0.1).then_some((i, k)) })?;
    let (t, old) = (own[i].t, l(k)); let win: Vec<P> = own[i..].iter().copied().take_while(|p| p.t <= t + 10_000).collect();
    let before = |ms: i64| { let n = any.partition_point(|p| p.t < t - ms); if n == 0 { f64::NAN } else { up * (own[i].p / any[n - 1].p - 1.0) * 100.0 } };
    // the race with a turn that has to last
    let mut kinds = [3u8; 5];
    for (h, hold) in HOLD.iter().enumerate() {
        let mut far = win[0].p; let mut since: Option<i64> = None;
        for p in &win {
            if let Some(s) = since { if p.t - s >= *hold { kinds[h] = 2; break } }
            if up * (p.p - far) > 0.0 { far = p.p; }
            if past(p.p, old) >= 0.5 { kinds[h] = 1; break }
            if -up * (p.p / far - 1.0) >= 0.02 { if since.is_none() { since = Some(p.t); if *hold == 0 { kinds[h] = 2; break } } } else { since = None }
        }
        if kinds[h] == 3 && since.is_some_and(|s| t + 10_000 - s >= *hold) { kinds[h] = 2 }
    }
    let max = |from: i64, ms: i64| own[i..].iter().filter(|p| p.t >= from && p.t <= from + ms).map(|p| past(p.p, old)).fold(f64::NEG_INFINITY, f64::max);
    let last = |to: i64| { let n = own.partition_point(|p| p.t <= to); past(own[n - 1].p, old) };
    // the first row after the touch that moves the line on by 0.1 % and more
    let row = (k + 1..r.len()).take_while(|j| r[*j].t <= t + 10_000).find(|j| past(l(*j), old) >= 0.1); let tr = row.map_or(i64::MAX / 4, |j| r[j].t);
    let next = r.get(k + 1).map_or(t + 1000, |x| x.t);
    let mut o = Hit { coin: b.coin.clone(), sd: b.sd, t0: b.t0, kind, bound: b.bound, touch: t, dist: b.bound - inside, s10: before(10_000), s1: before(1_000), s60: before(60_000), kinds, past: [0.0; 3], end: [0.0; 3], past_r: [f64::NAN; 3], end_r: [f64::NAN; 3], wait: if row.is_some() { tr - t } else { -1 }, moved: (k + 1..r.len()).take_while(|j| r[*j].t <= t + 10_000).map(|j| past(l(j), old)).fold(0.0, f64::max), pinned: max(t, (next - t - 1).max(0)).abs() <= 0.1, over_before: max(t, (next - t - 1).max(0)), trade: [0.0; 3], any5: max(t, 10_000) >= 0.5, after60: if own.last().is_some_and(|p| p.t >= t + 50_000) { last(t + 60_000) } else { f64::NAN } };
    for (x, ms) in X.iter().enumerate() { o.past[x] = max(t, *ms); o.end[x] = last(t + ms); if row.is_some() { o.past_r[x] = max(tr, *ms).max(-99.0); o.end_r[x] = last(tr + ms); } }
    Some(o)
}
fn blows() -> BTreeMap<String, Vec<Blow>> {
    let m = T::read("/data/tk1125/who-blow/marks25.tsv"); let (c, s, z, e) = (m.c("coin"), m.c("sd"), m.c("t0"), m.c("t_e"));
    let ext: HashMap<(&str, &str, &str), i64> = m.1.iter().filter_map(|r| Some(((r[c].as_str(), r[s].as_str(), r[z].as_str()), r[e].parse().ok()?))).collect();
    let w = T::read("/data/tk1125/wall/tables/wall-beyond.tsv"); let k = ["sym", "sd", "t_blow", "bound", "max_d_0"].map(|n| w.c(n)); let mut o: BTreeMap<String, Vec<Blow>> = BTreeMap::new();
    for r in &w.1 { if r[k[0]] == "LYNUSDT" { continue } let t0: i64 = r[k[2]].parse().unwrap(); let e = ext[&(r[k[0]].as_str(), r[k[1]].as_str(), r[k[2]].as_str())];
        o.entry(r[k[0]].clone()).or_default().push(Blow { coin: r[k[0]].clone(), sd: r[k[1]].parse().unwrap(), t0, until: e.max(t0 + std::env::var("WIN").ok().and_then(|x| x.parse().ok()).unwrap_or(1000)), bound: r[k[3]].parse().unwrap(), wall: r[k[4]].parse::<f64>().is_ok_and(|x| x > -0.1) }) }
    o
}
fn a() {
    let jobs: Vec<(String, Vec<Blow>)> = blows().into_iter().collect(); let res: Mutex<Vec<Hit>> = Mutex::default();
    all(&jobs, |(coin, list)| {
        let r = rows(coin); let mut out = Vec::new(); let mut cache: BTreeMap<i64, Vec<P>> = BTreeMap::new();
        for b in list {
            let (from, to) = (b.t0 - 120_000, b.until + 75_000); cache.retain(|d, _| *d >= from / D);
            let mut any: Vec<P> = Vec::new(); for d in from / D..=to / D { any.extend(cache.entry(d).or_insert_with(|| day(coin, d)).iter().copied().filter(|p| p.t >= from && p.t <= to)) }
            let own: Vec<P> = any.iter().copied().filter(|p| p.bm == (b.sd > 0)).collect();
            if b.wall { out.extend(walk(b, &own, &any, &r, 0.0, 0)) }
            out.extend(walk(b, &own, &any, &r, 0.02, 1)); out.extend(walk(b, &own, &any, &r, 0.03, 2));
            // pool of twins: the distance of another coin's wall, 3 points and more short of its own
            for (n, w) in [0.10, 0.15, 0.20, 0.25].iter().enumerate() { if b.bound >= w + 0.0299 { out.extend(walk(b, &own, &any, &r, b.bound - w, 10 + n)) } }
        }
        res.lock().unwrap().extend(out);
    });
    let mut h = res.into_inner().unwrap(); h.sort_by(|a, b| (a.kind, &a.coin, a.t0).cmp(&(b.kind, &b.coin, b.t0)));
    let mut s = String::from("kind\tcoin\tsd\tt0\tbound\ttouch\tdist\ts1\ts10\ts60\tkinds\tpast1\tpast3\tpast10\tend1\tend3\tend10\tend60\twait\trpast1\trpast3\trpast10\trend1\trend3\trend10\tmoved\tpinned\tover_before\n");
    for x in &h { s += &format!("{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.2}\t{:.2}\t{:.2}\t{:?}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{}\t{:.3}\n", x.kind, x.coin, x.sd, x.t0, x.bound, x.touch, x.dist, x.s1, x.s10, x.s60, x.kinds, x.past[0], x.past[1], x.past[2], x.end[0], x.end[1], x.end[2], x.after60, x.wait, x.past_r[0], x.past_r[1], x.past_r[2], x.end_r[0], x.end_r[1], x.end_r[2], x.moved, x.pinned, x.over_before) }
    fs::write("hits.tsv", s).unwrap();
    let wall: Vec<&Hit> = h.iter().filter(|x| x.kind == 0).collect();
    let cl = |x: &Hit| (format!("{}/{}", x.coin, x.t0 / D), (x.t0 / D - 20_727).div_euclid(3));
    // twins: same distance from the mark, same side, 3 nearest by log of the last second and of the last 10 s, other coins
    let ln = |x: f64| x.max(0.3).ln();
    let tw: Vec<Vec<&Hit>> = wall.iter().map(|w| { let mut p: Vec<(f64, &Hit)> = h.iter().filter(|x| x.kind >= 10 && (x.dist - w.dist).abs() < 1e-6 && x.coin != w.coin && x.s1.is_finite() && x.s10.is_finite()).map(|x| (((ln(x.s1) - ln(w.s1)).powi(2) + (ln(x.s10) - ln(w.s10)).powi(2)).sqrt(), x)).collect(); p.sort_by(|a, b| a.0.total_cmp(&b.0)); p.into_iter().filter(|x| x.0 < 0.7).take(3).map(|x| x.1).collect() }).collect();
    println!("walls {} of them pinned under the next row (within 0.1 %, nothing past) {}, prints over 0.1 % past before the next row {}", wall.len(), wall.iter().filter(|x| x.pinned).count(), wall.iter().filter(|x| x.over_before > 0.1).count());
    println!("walls by bound {:?}; with a twin {} of {}, twins used {}, distinct {}", { let mut m = BTreeMap::new(); for x in &wall { *m.entry((x.bound * 100.0) as i64).or_insert(0) += 1 } m }, tw.iter().filter(|t| !t.is_empty()).count(), wall.len(), tw.iter().map(Vec::len).sum::<usize>(), { let mut v: Vec<_> = tw.iter().flatten().map(|x| (&x.coin, x.t0)).collect(); v.sort(); v.dedup(); v.len() });
    let g = |k: usize| -> Vec<&Hit> { h.iter().filter(|x| if k < 3 { x.kind == k } else { x.kind == 11 }).collect() };
    for (n, v) in [("wall", g(0)), ("less 2", g(1)), ("less 3", g(2)), ("15 % from the mark, bound 20 % +", g(3)), ("twins", { let mut v: Vec<&Hit> = tw.iter().flatten().copied().collect(); v.sort_by_key(|x| (x.coin.clone(), x.t0)); v.dedup_by_key(|x| (x.coin.clone(), x.t0)); v })] {
        let f = |c: &dyn Fn(&Hit) -> f64| [0.1, 0.5, 0.9].map(|p| format!("{:.2}", q(&v.iter().map(|x| c(x)).collect::<Vec<_>>(), p))).join("/");
        println!("{n}: {} blows; s1 {} s10 {} s60 {}; wait ms {}; past 10 s {}; end 10 s {}; end 60 s {}; from the row: past 10 s {}, end 10 s {}", v.len(), f(&|x| x.s1), f(&|x| x.s10), f(&|x| x.s60), f(&|x| if x.wait < 0 { f64::NAN } else { x.wait as f64 }), f(&|x| x.past[2]), f(&|x| x.end[2]), f(&|x| x.after60), f(&|x| x.past_r[2]), f(&|x| x.end_r[2]));
    }
    // measures: name, value of an event (NaN = out)
    type F = Box<dyn Fn(&Hit) -> f64>; let mut m: Vec<(String, F, F)> = Vec::new(); let b = |x: bool| if x { 100.0 } else { 0.0 };
    for (k, hold) in HOLD.iter().enumerate() { m.push((format!("race, turn lasts {hold} ms: 0.5 % on first"), Box::new(move |x| b(x.kinds[k] == 1)), Box::new(move |x| b(x.kinds[k] == 1)))) }
    for (k, ms) in X.iter().enumerate() { for lim in [0.5, 2.0] { m.push((format!("{lim} % past within {ms} ms: wall from its row, line from its touch"), Box::new(move |x| b(x.past_r[k] >= lim)), Box::new(move |x| b(x.past[k] >= lim)))); m.push((format!("{lim} % past within {ms} ms: both from the first row that moved the line"), Box::new(move |x| b(x.past_r[k] >= lim)), Box::new(move |x| if x.wait < 0 { b(x.past[2] >= lim) } else { b(x.past_r[k] >= lim) }))) } }
    for (k, ms) in X.iter().enumerate() { m.push((format!("stands past the line at {ms} ms: wall from its row, line from its touch"), Box::new(move |x| b(x.end_r[k] > 0.0)), Box::new(move |x| b(x.end[k] > 0.0)))); m.push((format!("where it stands at {ms} ms, % past the line: wall from its row, line from its touch"), Box::new(move |x| x.end_r[k].clamp(-15.0, 15.0)), Box::new(move |x| x.end[k].clamp(-15.0, 15.0)))); m.push((format!("the same from the touch, both"), Box::new(move |x| x.end[k].clamp(-15.0, 15.0)), Box::new(move |x| x.end[k].clamp(-15.0, 15.0)))) }
    m.push(("where it stands at 60 s from the touch, %".into(), Box::new(|x| x.after60.clamp(-15.0, 15.0)), Box::new(|x| x.after60.clamp(-15.0, 15.0))));
    for (k, n) in [(0, "wall"), (1, "less 2"), (2, "less 3"), (10, "10 % on wider coins"), (11, "15 % on wider coins"), (12, "20 % on wider coins")] { let v: Vec<&Hit> = h.iter().filter(|x| x.kind == k).collect(); let pin: Vec<&&Hit> = v.iter().filter(|x| x.over_before <= 0.1).collect(); println!("{n}: nothing over 0.1 % past before the next row in {} of {}; {:?}", pin.len(), v.len(), if k == 0 { v.iter().filter(|x| x.over_before > 0.1).map(|x| format!("{} {} {:.2}", x.coin, x.t0, x.over_before)).collect::<Vec<_>>() } else { pin.iter().take(12).map(|x| format!("{} {:.2}", x.coin, x.over_before)).collect() }) }
    let two = |fw: &F, fl: &F| -> (f64, f64, f64) { let mut best = (0.0, 0.0, 0.0); for by in 0..2 { let key = |x: &Hit| { let c = cl(x); if by == 0 { c.0 } else { c.1.to_string() } }; let mut names: Vec<String> = wall.iter().map(|x| key(x)).chain(tw.iter().flatten().map(|x| key(x))).collect(); names.sort(); names.dedup(); let id = |x: &Hit| names.binary_search(&key(x)).unwrap();
        let pairs: Vec<(usize, f64, Vec<(usize, f64)>)> = wall.iter().zip(&tw).filter(|x| fw(x.0).is_finite()).map(|(x, t)| (id(x), fw(x), t.iter().map(|y| (id(y), fl(y))).filter(|y| y.1.is_finite()).collect())).collect(); let mut rg = Rng(17); let mut o = Vec::new();
        let st = |c: &[f64]| { let (mut n, mut a) = (0.0, 0.0); for (i, v, t) in &pairs { let w: f64 = t.iter().map(|y| c[y.0]).sum(); if w > 0.0 { let u = t.iter().map(|y| c[y.0] * y.1).sum::<f64>() / w; n += c[*i]; a += c[*i] * (v - u) } } a / n };
        let p = st(&vec![1.0; names.len()]); for _ in 0..2000 { let mut c = vec![0.0; names.len()]; for _ in 0..names.len() { c[rg.below(names.len())] += 1.0 } let y = st(&c); if y.is_finite() { o.push(y) } } let (lo, hi) = (q(&o, 0.025), q(&o, 0.975)); if by == 0 || hi - lo > best.2 - best.1 { best = (p, lo, hi) } } best };
    for (name, fw, fl) in &m {
        let mut line = format!("{name}\twall {:.1}", { let v: Vec<f64> = wall.iter().map(|x| fw(x)).filter(|x| x.is_finite()).collect(); v.iter().sum::<f64>() / v.len() as f64 });
        for k in 1..5 {
            let mut it: Vec<(String, i64, Vec<f64>)> = Vec::new();
            if k < 4 { for x in &wall { let v = fw(x); if v.is_finite() { let c = cl(x); it.push((c.0, c.1, vec![1.0, v, 0.0, 0.0])) } } for x in g(k) { let v = fl(x); if v.is_finite() { let c = cl(x); it.push((c.0, c.1, vec![0.0, 0.0, 1.0, v])) } } }
            else { for (x, t) in wall.iter().zip(&tw) { let v = fw(x); let u: Vec<f64> = t.iter().map(|y| fl(y)).filter(|y| y.is_finite()).collect(); if v.is_finite() && !u.is_empty() { let c = cl(x); it.push((c.0, c.1, vec![1.0, v, 1.0, u.iter().sum::<f64>() / u.len() as f64])) } } }
            if it.len() < 5 { continue } let st = |s: &[f64]| s[1] / s[0] - s[3] / s[2]; let mut z = [0.0; 4]; for i in &it { for j in 0..4 { z[j] += i.2[j] } } let bd = band(&it, &st, 2000);
            line += &format!("\t{} {:.1}, less {:+.1} [{:+.1}; {:+.1}]", ["", "less2", "less3", "15of20+", "twins"][k], z[3] / z[2], st(&z), bd.0, bd.1);
        }
        let t = two(fw, fl); println!("{line}\ttwins drawn too {:+.1} [{:+.1}; {:+.1}]", t.0, t.1, t.2);
    }
}
// ------------------------------------------------------------------------------------------------ B
#[derive(Clone)] struct Ev { coin: String, send: i64, blow: f64, gap: f64, before: f64, w: usize, r: f64 }
fn weights() -> HashMap<String, usize> { let t = T::read("/data/tk1125/vq-mm/coins.tsv"); let (a, b) = (t.c("sym"), t.c("weight")); t.1.iter().map(|r| (r[a].clone(), r[b].parse::<f64>().map_or(3, |w| if w <= 0.0 { 0 } else if w < 0.25 { 1 } else { 2 }))).collect() }
fn events(cell: &str, w: &HashMap<String, usize>, marks: &HashMap<String, Vec<R>>) -> Vec<Ev> {
    let mut m: BTreeMap<(String, i64, i64), (usize, [f64; 5], [Option<f64>; 4])> = BTreeMap::new(); // -> grid, [send, price, ref, blow, -]
    for (g, d) in ["0", "250", "500", "750"].iter().enumerate() {
        let o = T::read(&format!("/data/tk1125/recheck/run/p{d}/blow-orders.tsv")); let k = ["cell", "coin", "sd", "t_blow_ms", "t_bounce_ms", "t_order_ms", "price", "ref_price", "blow_pct"].map(|n| o.c(n)); let mut by: HashMap<(String, i64), Vec<(i64, i64, [f64; 5])>> = HashMap::new();
        for r in o.1.iter().filter(|r| r[k[0]] == cell && r[k[1]] != "LYNUSDT") { let f = |i: usize| r[k[i]].parse::<f64>().unwrap(); by.entry((r[k[1]].clone(), r[k[2]].parse().unwrap())).or_default().push((r[k[5]].parse().unwrap(), r[k[3]].parse().unwrap(), [f(4), f(6), f(7), f(8), 0.0])) }
        let l = T::read(&format!("/data/tk1125/recheck/run/p{d}/fills.tsv")); let k = ["cell", "coin", "sd", "t_in_ms", "level", "net_usd"].map(|n| l.c(n));
        for r in l.1.iter().filter(|r| r[k[0]] == cell && r[k[1]] != "LYNUSDT") {
            let (sd, t, lv, usd): (i64, i64, f64, f64) = (r[k[2]].parse().unwrap(), r[k[3]].parse().unwrap(), r[k[4]].parse().unwrap(), r[k[5]].parse().unwrap());
            let Some(o) = by.get(&(r[k[1]].clone(), sd)).and_then(|v| v.iter().filter(|o| o.0 <= t && (o.2[1] / lv - 1.0).abs() < 1e-6).max_by_key(|o| o.0)) else { println!("a fill without its order"); continue };
            let e = m.entry((r[k[1]].clone(), sd, o.1)).or_insert((g, o.2, [None; 4])); e.2[g] = Some(e.2[g].unwrap_or(0.0) + usd);
        }
    }
    m.into_iter().map(|((coin, sd, t0), (_, o, u))| { let r = &marks[&coin]; let ix = |t: i64| at(r, t).filter(|k| t - r[*k].t < 2000).map_or(f64::NAN, |k| r[k].i); let g = |p: f64, i: f64| -(sd as f64) * (p / i - 1.0) * 100.0; let u: Vec<f64> = u.iter().flatten().copied().collect();
        Ev { w: w.get(&coin).copied().unwrap_or(3), send: o[0] as i64, blow: o[3], gap: g(o[1], ix(o[0] as i64)), before: g(o[2], ix(t0)), r: u.iter().sum::<f64>() / u.len() as f64 / 5.0, coin } }).collect()
}
fn solve(xs: &[(Vec<f64>, f64)]) -> Vec<f64> {
    let k = xs[0].0.len(); let mut a = vec![vec![0.0; k + 1]; k]; for (x, y) in xs { for i in 0..k { for j in 0..k { a[i][j] += x[i] * x[j] } a[i][k] += x[i] * y } }
    solve_n(a)
}
fn solve_n(mut a: Vec<Vec<f64>>) -> Vec<f64> { let k = a.len(); let d0: Vec<f64> = (0..k).map(|i| a[i][i]).collect(); let mut dead = vec![false; k]; for i in 0..k { let d = a[i][i]; if d.abs() < 1e-9 * d0[i].max(1.0) { dead[i] = true; if i + 1 == k { return vec![f64::NAN; k] } for j in 0..=k { a[i][j] = 0.0 } for r in 0..k { a[r][i] = 0.0 } continue } for j in 0..=k { a[i][j] /= d } for r in 0..k { if r != i { let m = a[r][i]; if m != 0.0 { for j in 0..=k { a[r][j] -= m * a[i][j] } } } } } a.iter().map(|r| r[k]).collect() }
fn x(e: &Ev, b: f64, form: u8) -> Vec<f64> { let mut v = vec![1.0, e.blow, f64::from(u8::from(e.blow >= 5.0)), e.gap]; if form == 1 { v.push(e.gap * e.gap) } if form == 2 { v.push(if e.before.is_finite() { e.before.clamp(-15.0, 15.0) } else { 0.0 }) } if form == 4 { v.push(f64::from(u8::from(e.blow >= 8.0))) } if form == 3 { v.push((e.gap - b).max(0.0)) } v.push(f64::from(u8::from(e.gap >= b))); v }
fn fit(v: &[&Ev], b: f64, form: u8) -> f64 { if v.len() < 20 { return f64::NAN } *solve(&v.iter().map(|e| (x(e, b, form), e.r)).collect::<Vec<_>>()).last().unwrap() }
/// point, band and error of the step by the wider clustering; `v2` = second group taken off
fn step(v: &[&Ev], v2: &[&Ev], b: f64, form: u8, draws: usize) -> (f64, f64, f64, f64) {
    let p = fit(v, b, form) - if v2.is_empty() { 0.0 } else { fit(v2, b, form) }; let mut best = (p, 0.0, 0.0, 0.0);
    for by in 0..2 { let key = |e: &Ev| if by == 0 { format!("{}/{}", e.coin, e.send / D) } else { ((e.send / D - 20_727).div_euclid(3)).to_string() };
        let k = x(v[0], b, form).len(); let cell = k * (k + 1); let mut g: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        for (o, s) in [v, v2].iter().enumerate() { for e in s.iter() { let z = g.entry(key(e)).or_insert_with(|| vec![0.0; 2 * cell]); let c = x(e, b, form); for i in 0..k { for j in 0..k { z[o * cell + i * (k + 1) + j] += c[i] * c[j] } z[o * cell + i * (k + 1) + k] += c[i] * e.r } } }
        let g: Vec<Vec<f64>> = g.into_values().collect(); let mut r = Rng(9); let mut d = Vec::new();
        for _ in 0..draws { let mut z = vec![0.0; 2 * cell]; for _ in 0..g.len() { for (a, b) in z.iter_mut().zip(&g[r.below(g.len())]) { *a += b } } let c = |o: usize| *solve_n((0..k).map(|i| z[o * cell + i * (k + 1)..o * cell + (i + 1) * (k + 1)].to_vec()).collect()).last().unwrap(); let y = c(0) - if v2.is_empty() { 0.0 } else { c(1) }; if y.is_finite() { d.push(y) } }
        let (lo, hi) = (q(&d, 0.025), q(&d, 0.975)); let m = d.iter().sum::<f64>() / d.len() as f64; let se = (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / d.len() as f64).sqrt(); if by == 0 || hi - lo > best.2 - best.1 { best = (p, lo, hi, se) } }
    best
}
fn b() {
    let w = weights(); let names: Vec<String> = { let m = T::read("/data/tk1125/who-blow/marks25.tsv"); let c = m.c("coin"); let mut v: Vec<String> = m.1.iter().map(|r| r[c].clone()).collect(); for d in ["0", "250", "500", "750"] { let o = T::read(&format!("/data/tk1125/recheck/run/p{d}/blow-orders.tsv")); let c = o.c("coin"); v.extend(o.1.iter().map(|r| r[c].clone())) } v.sort(); v.dedup(); v };
    let mk: Mutex<HashMap<String, Vec<R>>> = Mutex::default(); let ends: Mutex<Vec<(String, i64, f64, usize)>> = Mutex::default();
    let need: HashMap<String, Vec<(i64, i64, f64)>> = { let m = T::read("/data/tk1125/who-blow/marks25.tsv"); let k = ["coin", "sd", "ext", "status", "t_e"].map(|n| m.c(n)); let mut o: HashMap<String, Vec<(i64, i64, f64)>> = HashMap::new(); for r in &m.1 { if r[k[0]] != "LYNUSDT" && r[k[3]] == "ok" { o.entry(r[k[0]].clone()).or_default().push((r[k[1]].parse().unwrap(), r[k[4]].parse().unwrap(), r[k[2]].parse().unwrap())) } } o };
    all(&names, |c| { let r = rows(c); if let Some(v) = need.get(c) { let o: Vec<_> = v.iter().filter_map(|(sd, t, p)| { let k = at(&r, *t)?; (*t - r[k].t < 2000).then(|| (c.clone(), *t, -(*sd as f64) * (p / r[k].i - 1.0) * 100.0, w.get(c).copied().unwrap_or(3))) }).collect(); ends.lock().unwrap().extend(o) } mk.lock().unwrap().insert(c.clone(), r); });
    let mk = mk.into_inner().unwrap(); let ends = ends.into_inner().unwrap(); println!("ends with a row {}", ends.len());
    let crowd = |mid: f64, wd: f64, skip: i64| { let it: Vec<(String, i64, Vec<f64>)> = ends.iter().filter(|e| (e.3 == 0 || e.3 == 2) && e.1 / D != skip).map(|e| { let o = if e.3 == 0 { 0 } else { 3 }; let mut s = vec![0.0; 6]; let z = (e.2 - (mid - wd / 2.0)) / wd; if (-1.0..2.0).contains(&z) { s[o + (z.floor() + 1.0) as usize] = 1.0 } (format!("{}/{}", e.0, e.1 / D), (e.1 / D - 20_727).div_euclid(3), s) }).collect(); let one = |s: &[f64], o: usize| 2.0 * s[o + 1] / (s[o] + s[o + 2]); let mut t = vec![0.0; 6]; for i in &it { for j in 0..6 { t[j] += i.2[j] } } let b0 = band(&it, &|s| one(s, 0), 2000); let b2 = band(&it, &|s| one(s, 3), 2000); let br = band(&it, &|s| one(s, 3) / one(s, 0), 2000); println!("ends at {mid} +- {}: weight 0 {:?} {:.2} [{:.2}; {:.2}]; 0.25+ {:?} {:.2} [{:.2}; {:.2}]; over {:.2} [{:.2}; {:.2}]", wd / 2.0, &t[..3], one(&t, 0), b0.0, b0.1, &t[3..], one(&t, 3), b2.0, b2.1, one(&t, 3) / one(&t, 0), br.0, br.1) };
    crowd(5.0, 0.5, 0); crowd(5.0, 0.5, 20_791); crowd(5.0, 1.0, 0); crowd(3.0, 0.5, 0); crowd(4.0, 0.5, 0); crowd(6.0, 0.5, 0);
    let borders: Vec<f64> = (12..=17).chain([20]).chain(23..=32).map(|k| f64::from(k) / 4.0).collect();
    for cell in ["1700", "1701"] {
        let ev = events(cell, &w, &mk); println!("== cell {cell}: {} events, no gap {}", ev.len(), ev.iter().filter(|e| !e.gap.is_finite()).count());
        let ok = |e: &&Ev, g: usize| e.w == g && e.gap > 0.0 && e.gap < 10.0 && e.blow < 10.0; let gr = |g: usize| -> Vec<&Ev> { ev.iter().filter(|e| ok(e, g)).collect() };
        let (z, u, h) = (gr(0), gr(1), gr(2)); println!("in the fit {} {} {}", z.len(), u.len(), h.len());
        let show = |n: &str, r: (f64, f64, f64, f64)| println!("{n}: {:+.3} [{:+.3}; {:+.3}] se {:.3} ratio {:.2}", r.0, r.1, r.2, r.3, r.0 / r.3);
        for b in [5.0, 8.0] { show(&format!("step at {b}, 0.25+"), step(&h, &[], b, 0, 2000)); show(&format!("step at {b}, weight 0"), step(&z, &[], b, 0, 2000)); show(&format!("step at {b}, under 0.25"), step(&u, &[], b, 0, 2000)); show(&format!("step at {b}, 0.25+ less weight 0"), step(&h, &z, b, 0, 2000)); for (f, n) in [(1u8, "gap squared beside"), (2, "gap before the blow beside"), (3, "another slope past the border"), (4, "a step at a blow of 8 beside")] { show(&format!("step at {b}, 0.25+, {n}"), step(&h, &[], b, f, 1000)) } }
        let nd: Vec<&Ev> = h.iter().copied().filter(|e| e.send / D != 20_791).collect(); show("step at 5, 0.25+, without 4 December", step(&nd, &[], 5.0, 0, 2000)); show("step at 8, 0.25+, without 4 December", step(&nd, &[], 8.0, 0, 2000));
        let near: Vec<&Ev> = h.iter().copied().filter(|e| !e.before.is_finite() || e.before.abs() < 2.0).collect(); for (n, c, d) in [("EVAAUSDT 05.12", "EVAAUSDT", 20_792i64)] { let v: Vec<&Ev> = h.iter().copied().filter(|e| !(e.coin == c && e.send / D == d)).collect(); show(&format!("step at 8, 0.25+, without {n}"), step(&v, &[], 8.0, 0, 2000)) }
        { let mut lo: Vec<(f64, String)> = h.iter().map(|e| e.coin.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().map(|c| { let v: Vec<&Ev> = h.iter().copied().filter(|e| e.coin != c).collect(); (fit(&v, 8.0, 0), c) }).collect(); lo.sort_by(|a, b| b.0.total_cmp(&a.0)); println!("step at 8 without one coin, the weakest: {:?}", &lo[..3]) }
        println!("coins near their index before the blow (under 2 %): {}", near.len()); show("step at 5, 0.25+, those", step(&near, &[], 5.0, 0, 2000)); show("step at 8, 0.25+, those", step(&near, &[], 8.0, 0, 2000));
        // dealt: no step at any border; residuals of the fit without a step, whole coin-days (or blocks) turned by a coin
        for (gn, g) in [("0.25+", &h), ("weight 0", &z), ("under 0.25", &u)] {
            let real: Vec<f64> = borders.iter().map(|b| fit(g, *b, 0)).collect(); let se: Vec<f64> = borders.iter().map(|b| step(g, &[], *b, 0, 400).3).collect();
            let base: Vec<(Vec<f64>, f64)> = g.iter().map(|e| { let mut c = x(e, 5.0, 0); c.pop(); (c, e.r) }).collect(); let co = solve(&base); let fitd: Vec<f64> = base.iter().map(|(c, _)| c.iter().zip(&co).map(|(a, b)| a * b).sum()).collect(); let res: Vec<f64> = base.iter().zip(&fitd).map(|(a, f)| a.1 - f).collect();
            let top = |v: &[f64], by: bool| v.iter().zip(&se).map(|(s, e)| if by { (s / e).abs() } else { s.abs() }).fold(0.0, f64::max); let (rm, rr) = (top(&real, false), top(&real, true)); let at8 = real[borders.iter().position(|b| *b == 8.0).unwrap()]; let at5 = real[borders.iter().position(|b| *b == 5.0).unwrap()];
            for by in 0..2 { let keys: Vec<String> = g.iter().map(|e| if by == 0 { format!("{}/{}", e.coin, e.send / D) } else { ((e.send / D - 20_727).div_euclid(3)).to_string() }).collect(); let mut r = Rng(21); let (mut c1, mut c2, mut c8, mut c5) = (0, 0, 0, 0); let n = 1000;
                for _ in 0..n { let mut sg: HashMap<&str, f64> = HashMap::new(); let v: Vec<Ev> = g.iter().enumerate().map(|(i, e)| { let s = *sg.entry(keys[i].as_str()).or_insert_with(|| if r.next() & 1 == 0 { 1.0 } else { -1.0 }); Ev { r: fitd[i] + s * res[i], ..(*e).clone() } }).collect(); let v: Vec<&Ev> = v.iter().collect(); let f: Vec<f64> = borders.iter().map(|b| fit(&v, *b, 0)).collect(); c1 += usize::from(top(&f, false) >= rm); c2 += usize::from(top(&f, true) >= rr); c8 += usize::from(f[borders.len() - 1].abs() >= at8.abs()); c5 += usize::from(f[borders.iter().position(|b| *b == 5.0).unwrap()].abs() >= at5.abs()) }
                println!("dealt, {gn}, by {}: largest step {rm:.2} in {c1} of {n}, largest ratio {rr:.2} in {c2}; at 8 alone {at8:+.2} in {c8}; at 5 alone {at5:+.2} in {c5}", ["coin-days", "3-day blocks"][by]) }
        }
        println!("gap 8 - 10 with weight: {}", { let v: Vec<&&Ev> = h.iter().filter(|e| e.gap >= 8.0).collect(); let mut m: BTreeMap<String, (usize, f64)> = BTreeMap::new(); for e in &v { let k = m.entry(format!("{} {}", e.coin, date(e.send / D))).or_default(); k.0 += 1; k.1 += e.r } let mut t: Vec<_> = m.into_iter().collect(); t.sort_by(|a, b| b.1 .0.cmp(&a.1 .0)); format!("{} events, {} coin-days, mean {:+.2}, most {:?}", v.len(), t.len(), v.iter().map(|e| e.r).sum::<f64>() / v.len() as f64, &t[..t.len().min(4)]) });
    }
}
fn main() { match env::args().nth(1).as_deref() { Some("a") => a(), Some("b") => b(), _ => panic!("a | b") } }
