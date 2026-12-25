//! TK-1127 alpha-tape, the verifier's own reader. No crate of the project. Modes: ix (the parts of the index against tapes), fc (the forecast), tn (who turns first).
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

type Px = Vec<(i64, f64)>;
const H: i64 = 3_600_000;
const O: i64 = 1_790_812_800_000;
const OPEN: [i64; 14] = [1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27];
fn block(t: i64) -> i64 { (t - O).div_euclid(D).div_euclid(3) + 1 }
fn open(t: i64) -> bool { t >= O && OPEN.contains(&block(t)) }
fn k_at(p: &Px, t: i64) -> Option<usize> { p.partition_point(|x| x.0 <= t).checked_sub(1) }
fn live(p: &Px, t: i64) -> Option<f64> { let k = k_at(p, t)?; (t - p[k].0 <= 10_000).then_some(p[k].1) }
fn lst(p: &Px, t: i64) -> Option<f64> { k_at(p, t).map(|k| p[k].1) }
const TP: &str = "/dev/shm/tk1125-spot-tape";
fn spot(v: &str, s: &str) -> (Px, std::collections::BTreeSet<i64>) { let had = fs::read_to_string(format!("{TP}/{v}/{s}.hours")).unwrap_or_default().lines().filter_map(|l| l.parse().ok()).collect(); (fs::read(format!("{TP}/{v}/{s}.bin")).unwrap_or_default().chunks_exact(16).map(|r| (i64::from_le_bytes(r[..8].try_into().unwrap()), f64::from_le_bytes(r[8..].try_into().unwrap()))).collect(), had) }
fn araw(s: &str) -> Px { fs::read(format!("{TP}/binance_alpha_raw/{s}.bin")).unwrap_or_default().chunks_exact(32).map(|r| (i64::from_le_bytes(r[8..16].try_into().unwrap()), f64::from_le_bytes(r[16..24].try_into().unwrap()))).collect() }
fn cross(a: &Px, b: &Px, mul: bool) -> Px { let mut e: Vec<(i64, u8, f64)> = a.iter().map(|x| (x.0, 0, x.1)).chain(b.iter().map(|x| (x.0, 1, x.1))).collect(); e.sort_by_key(|x| (x.0, x.1)); let (mut u, mut v, mut o) = (None::<(i64, f64)>, None::<(i64, f64)>, Px::new()); for (t, k, p) in e { if k == 0 { u = Some((t, p)) } else { v = Some((t, p)) } if let (Some(x), Some(y)) = (u, v) { if t - x.0 <= 10_000 && t - y.0 <= H { o.push((t, if mul { x.1 * y.1 } else { x.1 / y.1 })) } } } o }
fn fm(v: &[f64]) -> String { format!("{:.3}/{:.3}/{:.3}", q(v, 0.1), q(v, 0.5), q(v, 0.9)) }
fn corr(v: &[(f64, f64)]) -> (f64, f64) { let v: Vec<(f64, f64)> = v.iter().copied().filter(|x| x.0.abs() <= 20.0 && x.1.abs() <= 20.0).collect(); let n = v.len() as f64; let (mx, my) = (v.iter().map(|x| x.0).sum::<f64>() / n, v.iter().map(|x| x.1).sum::<f64>() / n); let (mut a, mut b, mut c) = (0.0, 0.0, 0.0); for x in &v { a += (x.0 - mx) * (x.1 - my); b += (x.0 - mx).powi(2); c += (x.1 - my).powi(2) } (a / (b * c).sqrt(), a / b) }
// ------------------------------------------------------------------ the index's parts, three free days
struct Part { ex: String, sym: String, p: f64, w: f64 }
struct Row { coin: String, t: i64, parts: Vec<Part> }
fn tardis() -> Vec<Row> {
    let mut o = Vec::new();
    for d in ["2026-10-01", "2026-11-01", "2026-12-01"] { let s = String::from_utf8(zstd::decode_all(fs::File::open(format!("/data/tk1127/alpha/work/tardis-{d}.zst")).unwrap()).unwrap()).unwrap();
        for l in s.lines() { let f = |s: &str, k: &str| -> Option<String> { let i = s.find(k)? + k.len(); Some(s[i..].split(['"', ',', '}']).next()?.to_string()) }; let Some(coin) = f(l, "\"data\":{\"symbol\":\"") else { continue }; let Some(t) = f(l, "\"time\":").and_then(|x| x.parse().ok()) else { continue };
            let parts = l.split("{\"exchange\":\"").skip(1).filter_map(|x| Some(Part { ex: x.split('"').next()?.into(), sym: f(x, "\"symbol\":\"")?, p: f(x, "\"price\":\"")?.parse().ok()?, w: f(x, "\"weight\":\"")?.parse().ok()? })).collect(); o.push(Row { coin, t, parts }) } }
    o
}
fn unit(sym: &str) -> (String, f64) { match sym.split_once('*') { Some((a, b)) => (a.into(), b.parse().unwrap_or(1.0)), None => (sym.into(), 1.0) } }
const LG: [i64; 24] = [-10_000, -5_000, -2_000, -1_000, 0, 250, 500, 1_000, 1_500, 2_000, 3_000, 5_000, 7_500, 10_000, 15_000, 20_000, 25_000, 30_000, 35_000, 40_000, 45_000, 50_000, 60_000, 90_000];
#[derive(Default, Clone)] struct Eq { n: usize, e: [usize; 3], err: Vec<f64> }
impl Eq { fn add(&mut self, a: f64, b: f64) { if !a.is_finite() || a <= 0.0 { return } let e = (a / b - 1.0).abs(); self.n += 1; for (k, x) in [1e-7, 1e-4, 1e-3].iter().enumerate() { self.e[k] += usize::from(e < *x) } self.err.push(e * 100.0) } fn s(&self) -> String { let p = |k: usize| 100.0 * self.e[k] as f64 / self.n.max(1) as f64; format!("n {} equal {:.1} in 0.01 % {:.1} in 0.1 % {:.1} median {:.4} p90 {:.3}", self.n, p(0), p(1), p(2), q(&self.err, 0.5), q(&self.err, 0.9)) } }
fn ix() {
    let all_rows = tardis(); let mut by: BTreeMap<String, Vec<&Row>> = BTreeMap::new(); for r in &all_rows { by.entry(r.coin.clone()).or_default().push(r) } let jobs: Vec<(String, Vec<&Row>)> = by.into_iter().collect(); println!("rows {} coins {}", all_rows.len(), jobs.len());
    type Cells = BTreeMap<(String, usize), Eq>; #[derive(Default)] struct Out { lag: Cells, form: BTreeMap<String, Eq>, step: BTreeMap<String, Vec<(f64, f64)>>, un: BTreeMap<String, (usize, usize)>, any: [usize; 3], fac: BTreeMap<i64, Vec<f64>>, lagc: BTreeMap<(String, i64), Vec<(f64, f64)>>, back: Vec<f64>, coins: BTreeMap<String, (usize, usize)>, un1: BTreeMap<String, Vec<f64>> }
    let res: Mutex<Out> = Mutex::default(); let bnb: Vec<Px> = [20_727i64, 20_758, 20_788].iter().map(|d| day("BNBUSDT", d - 1).into_iter().chain(day("BNBUSDT", *d)).map(|p| (p.t, p.p)).collect()).collect(); let bnb: Px = bnb.into_iter().flatten().collect();
    all(&jobs, |(coin, rs)| {
        let mut o = Out::default(); let fut: Px = [20_727i64, 20_758, 20_788].iter().flat_map(|d| day(coin, d - 1).into_iter().filter(|p| p.t % D > 82_800_000).chain(day(coin, *d))).map(|p| (p.t, p.p)).collect();
        let mut tapes: HashMap<String, (Px, std::collections::BTreeSet<i64>, f64)> = HashMap::new(); let mut prev: Option<&Row> = None;
        for r in rs {
            for p in &r.parts { let (s, m) = unit(&p.sym); let v = match p.ex.as_str() { "gateio" => "gate", "kucoin" => "kucoin", "bitget" => "bitget_spot", "bybit" => "bybit_spot", "okex" => "okx_spot", "binance" => "binance_spot", "binance_future" => "fut", "binance_alpha" => "alpha", _ => continue };
                let tp = tapes.entry(p.ex.clone() + &s).or_insert_with(|| match v { "fut" => (Px::new(), Default::default(), m), "alpha" => (araw(&s), Default::default(), m), _ => { let x = spot(v, &s); (x.0, x.1, m) } });
                let px = if v == "fut" { &fut } else { &tp.0 }; if v != "fut" && v != "alpha" && !(tp.1.contains(&(r.t / H)) && tp.1.contains(&((r.t - 90_000) / H)) && r.t % H > 100_000 && r.t % H < H - 12_000) { continue }
                for (k, l) in LG.iter().enumerate() { if let Some(x) = lst(px, r.t - l) { o.lag.entry((p.ex.clone(), k)).or_default().add(x * m, p.p) } } }
            let Some(a) = r.parts.iter().find(|p| p.ex == "binance_alpha") else { prev = None; continue }; let (s, m) = unit(&a.sym); let px = &tapes[&(a.ex.clone() + &s)].0; let ap = a.p / m;
            if let Some(k) = k_at(px, r.t) { let (lt, lp) = px[k]; let age = r.t - lt; o.un1.entry(coin.clone()).or_default().push(ap / lp); let c = o.coins.entry(coin.clone()).or_default(); c.0 += 1; let grp = if age <= 60_000 { "traded in the last 60 s" } else { "older" };
                // any trade of the last two minutes, ten minutes, hour at that very price
                for (j, w) in [120_000i64, 600_000, H].iter().enumerate() { let i0 = px.partition_point(|x| x.0 < r.t - w); if px[i0..=k.max(i0).min(px.len() - 1)].iter().any(|x| (x.1 / ap - 1.0).abs() < 1e-7) { o.any[j] += 1 } }
                let mut f = |n: &str, x: f64| { o.form.entry(format!("{n} | {grp}")).or_default().add(x, ap); };
                f("last trade", lp); if let (Some(u), Some(v)) = (lst(&fut, r.t), lst(&fut, lt)) { if (r.t - lt) < 20 * H { f("last trade carried on by our futures since", lp * u / v) } f("our futures at the stamp", u / m) } if let (Some(u), Some(v)) = (lst(&bnb, r.t), lst(&bnb, lt)) { f("last trade carried on by BNB since", lp * u / v) }
                for (n, w) in [("time mean 2 min", 120_000i64), ("time mean 5 min", 300_000), ("time mean 15 min", 900_000), ("time mean 60 min", H)] { let from = r.t - w; let mut j = px.partition_point(|x| x.0 <= from); let mut c = if j > 0 { px[j - 1].1 } else { px[0].1 }; let (mut at, mut z) = (from, 0.0); while j <= k { z += c * (px[j].0 - at) as f64; at = px[j].0; c = px[j].1; j += 1 } f(n, (z + c * (r.t - at) as f64) / w as f64) }
                let mut oth: Vec<f64> = r.parts.iter().filter(|p| p.ex != "binance_alpha").map(|p| p.p / m).collect(); if !oth.is_empty() { oth.sort_by(f64::total_cmp); f("median of the other parts of the same answer", oth[oth.len() / 2]) } for e in ["pancakeswapV3", "mexc", "gateio", "binance_future"] { if let Some(p) = r.parts.iter().find(|p| p.ex == e) { f(&format!("the part of {e} in the same answer"), p.p / m) } }
                if age <= 60_000 { o.fac.entry(r.t / 60_000).or_default().push(ap / lp) }
                if let Some(pr) = prev.filter(|p| r.t - p.t < 150_000) { if let Some(b) = pr.parts.iter().find(|p| p.ex == "binance_alpha") { let mv = (a.p / b.p - 1.0) * 100.0; let quiet = lt < pr.t - 120_000; let key = if quiet { "no Alpha trade from 2 min before the row before" } else { "Alpha traded" }; let u = o.un.entry(key.into()).or_default(); u.0 += 1; u.1 += usize::from(a.p != b.p); if quiet { o.coins.get_mut(coin).unwrap().1 += usize::from(a.p != b.p) }
                    if let (Some(u), Some(v)) = (lst(&fut, r.t), lst(&fut, pr.t)) { o.step.entry(format!("part against our futures, {key}")).or_default().push(((u / v - 1.0) * 100.0, mv)) } if let (Some(u), Some(v)) = (lst(px, r.t), lst(px, pr.t)) { if !quiet { o.step.entry("part against Alpha's last trade, Alpha traded".into()).or_default().push(((u / v - 1.0) * 100.0, mv)) } } if let (Some(u), Some(v)) = (lst(&bnb, r.t), lst(&bnb, pr.t)) { o.step.entry(format!("part against BNB, {key}")).or_default().push(((u / v - 1.0) * 100.0, mv)) }
                    for l in LG { if let (Some(u), Some(v)) = (lst(&fut, r.t - l), lst(&fut, pr.t - l)) { o.lagc.entry(("part of Alpha against our futures".into(), l)).or_default().push(((u / v - 1.0) * 100.0, mv)) } if !quiet { if let (Some(u), Some(v)) = (lst(px, r.t - l), lst(px, pr.t - l)) { o.lagc.entry(("part of Alpha against Alpha's trades".into(), l)).or_default().push(((u / v - 1.0) * 100.0, mv)) } } }
                    for e in ["mexc", "pancakeswapV3", "gateio"] { if let (Some(x), Some(y)) = (r.parts.iter().find(|p| p.ex == e), pr.parts.iter().find(|p| p.ex == e)) { let mv = (x.p / y.p - 1.0) * 100.0; for l in LG { if let (Some(u), Some(v)) = (lst(&fut, r.t - l), lst(&fut, pr.t - l)) { o.lagc.entry((format!("part of {e} against our futures"), l)).or_default().push(((u / v - 1.0) * 100.0, mv)) } } } } } }
            }
            prev = Some(r);
        }
        let mut l = res.lock().unwrap(); for (k, v) in o.lag { let e = l.lag.entry(k).or_default(); e.n += v.n; for j in 0..3 { e.e[j] += v.e[j] } e.err.extend(v.err) } for (k, v) in o.form { let e = l.form.entry(k).or_default(); e.n += v.n; for j in 0..3 { e.e[j] += v.e[j] } e.err.extend(v.err) } for (k, v) in o.step { l.step.entry(k).or_default().extend(v) } for (k, v) in o.lagc { l.lagc.entry(k).or_default().extend(v) } for (k, v) in o.un { let e = l.un.entry(k).or_default(); e.0 += v.0; e.1 += v.1 } for j in 0..3 { l.any[j] += o.any[j] } for (k, v) in o.fac { l.fac.entry(k).or_default().extend(v) } l.coins.extend(o.coins); l.un1.extend(o.un1);
    });
    let o = res.into_inner().unwrap(); println!("\n1. A PART AGAINST ITS OWN TAPE, last trade at the stamp less L"); let mut ex: Vec<String> = o.lag.keys().map(|k| k.0.clone()).collect(); ex.dedup();
    for e in ex { let best = (0..LG.len()).filter(|k| o.lag.contains_key(&(e.clone(), *k))).max_by_key(|k| { let c = &o.lag[&(e.clone(), *k)]; (c.e[0] * 1_000_000 / c.n.max(1), c.e[2] * 1_000_000 / c.n.max(1)) }).unwrap(); println!("{e}: best L {} ms: {}", LG[best], o.lag[&(e.clone(), best)].s()); let l: Vec<String> = (0..LG.len()).filter_map(|k| { let c = o.lag.get(&(e.clone(), k))?; Some(format!("{}:{:.0}/{:.3}", LG[k], 100.0 * c.e[0] as f64 / c.n.max(1) as f64, q(&c.err, 0.5))) }).collect(); println!("    L: equal of 100 / median error %: {}", l.join("  ")) }
    let n: usize = o.coins.values().map(|x| x.0).sum(); println!("\n2. ALPHA'S PART, {n} rows of {} coins. The very price printed by any Alpha trade of the last 2 min / 10 min / 60 min: {:.2} / {:.2} / {:.2} of 100", o.coins.len(), 100.0 * o.any[0] as f64 / n as f64, 100.0 * o.any[1] as f64 / n as f64, 100.0 * o.any[2] as f64 / n as f64);
    for (k, v) in &o.un { println!("   steps of 2 minutes, {k}: {} ; the part changed in {:.1} of 100", v.0, 100.0 * v.1 as f64 / v.0 as f64) } println!("   coins with such a change while Alpha was silent: {}", o.coins.values().filter(|x| x.1 > 0).count());
    for (k, v) in &o.step { let c = corr(v); let b: Vec<(f64, f64)> = v.iter().copied().filter(|x| x.0.abs() >= 0.3).collect(); let c2 = corr(&b); println!("   {k}: steps {} correlation {:.3} slope {:.3} ; where that moved 0.3 %+: {} correlation {:.3} slope {:.3}", v.len(), c.0, c.1, b.len(), c2.0, c2.1) }
    let m: Vec<(f64, &String)> = o.un1.iter().map(|x| (q(x.1, 0.5), x.0)).collect(); let mut z: Vec<f64> = m.iter().map(|x| x.0).collect(); z.sort_by(f64::total_cmp); println!("   the unit: median of part over last trade by coin, least {:.4} / median {:.4} / most {:.4}; out of 0.98 - 1.02: {:?}", z[0], z[z.len() / 2], z[z.len() - 1], m.iter().filter(|x| !(0.98..=1.02).contains(&x.0)).collect::<Vec<_>>());
    println!("\n3. FORMS"); for (k, v) in &o.form { println!("   {k}: {}", v.s()) }
    let f: Vec<f64> = o.fac.values().filter(|v| v.len() >= 8).map(|v| (q(v, 0.5) - 1.0) * 100.0).collect(); println!("\n4. A FACTOR COMMON TO THE COINS OF A MINUTE (part over last trade, trades under 60 s old): minutes {} , median of the minute in % {}", f.len(), fm(&f)); let mut e = Eq::default(); let mut e0 = Eq::default(); for v in o.fac.values().filter(|v| v.len() >= 8) { let m = q(v, 0.5); for x in v { e.add(x / m, 1.0); e0.add(*x, 1.0) } } println!("   without taking it off {}\n   with it taken off   {}", e0.s(), e.s());
    println!("\n5. WHOSE CLOCK: correlation of the 2-minute steps by L"); let mut names: Vec<String> = o.lagc.keys().map(|k| k.0.clone()).collect(); names.dedup(); for n in names { println!("   {n}: {}", LG.iter().filter_map(|l| o.lagc.get(&(n.clone(), *l)).map(|v| format!("{l}:{:.2}", corr(v).0))).collect::<Vec<_>>().join(" ")) }
}
// ------------------------------------------------------------------ the forecast
struct Src { v: String, w: f64, px: Px, had: std::collections::BTreeSet<i64> }
struct Mr { t: i64, i: f64, pt: i64, pi: f64 }
fn mrows(a: &[R], h: i64) -> Vec<Mr> { let (x, y) = (a.partition_point(|x| x.t < h * H), a.partition_point(|x| x.t < (h + 1) * H)); let mut o = Vec::new(); for j in x.max(2)..y { let (pp, p, r) = (a[j - 2], a[j - 1], a[j]); let full = ((r.m / p.m - 1.0).abs() * 100.0 - 3.0).abs() < 0.005; if r.t - p.t > 1500 || ((r.m / r.i - 1.0).abs() > 0.15 && !full) { continue } if r.t >= h * H + 60_000 && r.t - p.t >= 500 && p.t - pp.t <= 1500 { o.push(Mr { t: r.t, i: r.i, pt: p.t, pi: p.i }) } } o }
const SH: [i64; 15] = [0, -3000, -2000, -1000, -500, -250, -100, 100, 250, 500, 750, 1000, 1500, 2000, 3000];
const LA: [i64; 10] = [0, 250, 500, 750, 1000, 1250, 1500, 1750, 2000, 2500];
const NS: usize = 5 + SH.len() + 3 + 3 * LA.len() + 3;
const SZ: usize = 80;
#[derive(Clone)] struct Acc { err: Vec<f64>, mv: Vec<f64>, n: Vec<usize>, sz: Vec<f64> }
impl Acc { fn new() -> Acc { Acc { err: vec![0.0; NS], mv: vec![0.0; NS], n: vec![0; NS], sz: vec![0.0; NS * SZ] } } fn add(&mut self, s: usize, g: f64, a: f64) { self.err[s] += (g - a).abs(); self.mv[s] += a.abs(); self.n[s] += 1; for k in 0..SZ { self.sz[s * SZ + k] += ((k + 1) as f64 * 0.05 * g - a).abs() } } }
fn fc() {
    let tab = T::read("/data/tk1125/mark-spot/sources.tsv"); let hrs = T::read("/data/tk1125/mark-spot/hours.tsv"); let mut hours: BTreeMap<String, Vec<i64>> = BTreeMap::new(); for r in &hrs.1 { hours.entry(r[0].clone()).or_default().push(r[1].parse().unwrap()) } let jobs: Vec<(String, Vec<i64>)> = hours.into_iter().collect();
    type Loo = BTreeMap<(String, String), [f64; 5]>; #[derive(Default)] struct Out { d: BTreeMap<(String, i64), Acc>, base: [f64; 6], loo: Loo, lsz: BTreeMap<String, Vec<f64>>, alone: BTreeMap<(String, i64), (f64, Vec<f64>, usize)>, own: BTreeMap<(String, i64), (f64, Vec<f64>, f64)>, wsum: f64, wn: f64, nosp: usize, hrs: usize, coins: std::collections::BTreeSet<String> }
    let res: Mutex<Out> = Mutex::default();
    all(&jobs, |(coin, hs)| {
        let a = rows(coin); let mut src: Vec<Src> = Vec::new(); let mut al: Option<(f64, Px, std::collections::BTreeSet<i64>)> = None;
        let fit = |px: &mut Px, mult: f64, alpha: bool| -> bool { let mut v: Vec<f64> = a.iter().step_by(97).filter_map(|r| if alpha { let k = k_at(px, r.t - 300)?; (r.t - 300 - px[k].0 <= 600_000).then(|| px[k].1 * mult / r.i) } else { live(px, r.t - 300).map(|p| p * mult / r.i) }).collect(); if v.is_empty() || (!alpha && v.len() < 3) { return false } v.sort_by(f64::total_cmp); let m = if alpha { v[v.len() / 2] } else if v.len() % 2 == 1 { v[v.len() / 2] } else { (v[v.len() / 2 - 1] + v[v.len() / 2]) / 2.0 }; let ten = 10f64.powf(m.log10().round()); (m - 1.0).abs() < 0.2 || (!alpha && (m / ten - 1.0).abs() < 0.05) };
        for r in tab.1.iter().filter(|r| r[0] == *coin) { let w: f64 = r[4].parse().unwrap(); let mult: f64 = r[5].parse().unwrap_or(1.0);
            if r[2] == "binance_alpha" { let (s, m) = unit(&r[3]); let (mut px, had) = spot("binance_alpha", &s); if fit(&mut px, if m != 1.0 { m } else { mult }, true) { al = Some((w, px, had)) } continue }
            if r[1] == "-" { continue }
            let (mut px, had) = if r[1] == "binance_future" { let mut px = Px::new(); let mut had = std::collections::BTreeSet::new(); let mut dd: (i64, Vec<P>) = (-1, Vec::new()); for h in hs { if dd.0 != h / 24 { dd = (h / 24, day(coin, h / 24)) } let v = &dd.1; let (x, y) = (v.partition_point(|p| p.t < h * H - 60_000), v.partition_point(|p| p.t < (h + 1) * H)); if y > x { had.insert(*h); px.extend(v[x..y].iter().filter(|p| px.last().is_none_or(|l| p.t >= l.0)).map(|p| (p.t, p.p)).collect::<Vec<_>>()) } } (px, had) } else { let (mut px, mut had) = spot(&r[1], &r[3]); if r[6] != "-" { let l = spot(&r[1], &r[7]); px = cross(&px, &l.0, r[6] == "*"); had = had.intersection(&l.1).copied().collect() } (px, had) };
            if fit(&mut px, mult, false) { src.push(Src { v: r[1].clone(), w, px, had }) } }
        let mut o = Out::default();
        for &h in hs { let mr = mrows(&a, h); let here: Vec<&Src> = src.iter().filter(|s| s.had.contains(&h)).collect(); let on = open(h * H) && al.as_ref().is_some_and(|x| x.2.contains(&h)); if on { o.hrs += 1; o.coins.insert(coin.clone()); }
            for r in mr { let am = r.i / r.pi - 1.0; if am.abs() < 0.003 { continue } let base = r.pt - 1750; let kn = (r.t - 950).max(base); let mv = |px: &Px, s: i64| -> Option<f64> { let a = live(px, base + s)?; Some(live(px, kn + s).unwrap_or(a) / a - 1.0) };
                let (mut sp, mut fu, mut hd) = (0.0, None, false); let mut each: Vec<(&str, f64, f64)> = Vec::new(); for s in &here { let Some(m) = mv(&s.px, 0) else { continue }; if s.v == "binance_future" { fu = Some((s.w, m)) } else { sp += s.w * m; hd = true; each.push((&s.v, s.w, s.w * m)) } }
                if hd { o.base[0] += 1.0; o.base[1] += (sp - am).abs(); o.base[2] += am.abs() } if hd && open(h * H) { o.base[3] += 1.0; o.base[4] += (sp - am).abs(); o.base[5] += am.abs() }
                if !on { continue } let (w, px, _) = al.as_ref().unwrap(); o.wsum += w * am.abs(); o.wn += am.abs(); o.nosp += usize::from(!hd); let c = o.d.entry((coin.clone(), r.t / D)).or_insert_with(Acc::new); let z = |s: i64| w * mv(px, s).unwrap_or(0.0); let e0 = 5 + SH.len() + 3;
                c.add(0, sp, am); if let Some((fw, f)) = fu { c.add(1, fw * f, am); c.add(2, fw * f + z(0), am); c.add(3, sp + fw * f, am); c.add(4, sp + fw * f + z(0), am) }
                for (k, s) in SH.iter().enumerate() { c.add(5 + k, sp + z(*s), am) } let e = 5 + SH.len();
                let mo = |px: &Px, l: i64, late: i64, ahead: i64| -> Option<f64> { let b = r.pt - l; let k = (r.t - ahead - late).max(b); let x = live(px, b)?; Some(live(px, k).unwrap_or(x) / x - 1.0) };
                for (k, l) in LA.iter().enumerate() { c.add(e0 + k, sp + w * mo(px, *l, 0, 950).unwrap_or(0.0), am); c.add(e0 + LA.len() + k, sp + w * mo(px, *l, 200, 950).unwrap_or(0.0), am); c.add(e0 + 2 * LA.len() + k, sp + w * mo(px, *l, 0, 500).unwrap_or(0.0), am) }
                // every source alone by the moment of the row it matches, and every venue given a moment of its own in the sum
                for (v, w, px) in here.iter().map(|s| (s.v.as_str(), s.w, &s.px)).chain([("binance_alpha", *w, px)]) { for l in LA { let (Some(x), Some(y)) = (live(px, r.pt - l), live(px, r.t - l)) else { continue }; let g = w * (y / x - 1.0); let q = o.alone.entry((v.into(), l)).or_insert_with(|| (0.0, vec![0.0; SZ], 0)); q.0 += am.abs(); q.2 += 1; for k in 0..SZ { q.1[k] += ((k + 1) as f64 * 0.25 * g - am).abs() }
                    if v != "binance_alpha" && v != "binance_future" { let Some(m) = mv(px, 0) else { continue }; let z = sp - w * m + w * mo(px, l, 0, 950).unwrap_or(0.0); let q = o.own.entry((v.into(), l)).or_insert_with(|| (0.0, vec![0.0; SZ], 0.0)); q.0 += am.abs(); q.2 += (z - am).abs(); for k in 0..SZ { q.1[k] += ((k + 1) as f64 * 0.05 * z - am).abs() } } } }
                // a part that is known without an error: it goes the index's own way; the futures' way; the futures' way on the rows where they are heard, beside the sum there
                c.add(e, sp + w * am, am); if let Some(f) = lst_move(&src, base, kn) { c.add(e + 1, sp, am); c.add(e + 2, sp + w * f, am) } let e1 = e0 + 3 * LA.len(); if let Some((fw, f)) = fu { c.add(e1, sp + (fw + w) * f, am); c.add(e1 + 1, sp + fw * f, am); let have: f64 = each.iter().map(|x| x.1).sum::<f64>() + fw; if have > 0.0 { c.add(e1 + 2, (sp + fw * f) * (have + w) / have, am) } }
                // what a venue known to be right adds, on the rows where it is heard
                let mut vs: BTreeMap<&str, (f64, f64)> = BTreeMap::new(); for x in &each { let q = vs.entry(x.0).or_default(); q.0 += x.1; q.1 += x.2 } for (v, (vw, vm)) in vs { let q = o.loo.entry((v.into(), format!("{coin}/{}", r.t / D))).or_default(); q[0] += 1.0; q[1] += (sp - am).abs(); q[2] += (sp - vm - am).abs(); q[3] += am.abs(); q[4] += vw * am.abs(); let z = o.lsz.entry(v.into()).or_insert_with(|| vec![0.0; 2 * SZ]); for k in 0..SZ { let s = (k + 1) as f64 * 0.05; z[k] += (s * sp - am).abs(); z[SZ + k] += (s * (sp - vm) - am).abs() } }
            } }
        let mut l = res.lock().unwrap(); l.d.extend(o.d); for k in 0..6 { l.base[k] += o.base[k] } l.loo.extend(o.loo); for (k, v) in o.lsz { let e = l.lsz.entry(k).or_insert_with(|| vec![0.0; 2 * SZ]); for j in 0..2 * SZ { e[j] += v[j] } } for (k, v) in o.alone { let e = l.alone.entry(k).or_insert_with(|| (0.0, vec![0.0; SZ], 0)); e.0 += v.0; e.2 += v.2; for j in 0..SZ { e.1[j] += v.1[j] } } for (k, v) in o.own { let e = l.own.entry(k).or_insert_with(|| (0.0, vec![0.0; SZ], 0.0)); e.0 += v.0; e.2 += v.2; for j in 0..SZ { e.1[j] += v.1[j] } } l.wsum += o.wsum; l.wn += o.wn; l.nosp += o.nosp; l.hrs += o.hrs; l.coins.extend(o.coins);
    });
    let o = res.into_inner().unwrap(); println!("ALL OF mark-spot (every coin, every chosen hour, a spot heard): rows {} skill {:.4} ; its open half: rows {} skill {:.4}", o.base[0], 1.0 - o.base[1] / o.base[2], o.base[3], 1.0 - o.base[4] / o.base[5]);
    let sum = |s: usize| { let (mut e, mut m, mut n) = (0.0, 0.0, 0); for d in o.d.values() { e += d.err[s]; m += d.mv[s]; n += d.n[s] } (1.0 - e / m, n) }; let bs = |s: usize| { let mut m = 0.0; let mut z = vec![0.0; SZ]; for d in o.d.values() { m += d.mv[s]; for k in 0..SZ { z[k] += d.sz[s * SZ + k] } } let k = (0..SZ).min_by(|a, b| z[*a].total_cmp(&z[*b])).unwrap(); (1.0 - z[k] / m, k) };
    println!("ALPHA'S ROWS: coins {} coin-hours {} coin-days {} rows {} (no other spot heard {}), Alpha's share by the moves {:.3}", o.coins.len(), o.hrs, o.d.len(), sum(0).1, o.nosp, o.wsum / o.wn);
    let df = |x: usize, y: usize| { let it: Vec<(String, i64, Vec<f64>)> = o.d.iter().filter(|d| d.1.mv[x] > 0.0).map(|(k, d)| (format!("{}/{}", k.0, k.1), block(k.1 * D), vec![d.err[y] - d.err[x], d.mv[x]])).collect(); let b = band(&it, &|s| s[0] / s[1], 2000); let (kx, ky) = (bs(x).1, bs(y).1); let it2: Vec<(String, i64, Vec<f64>)> = o.d.iter().filter(|d| d.1.mv[x] > 0.0).map(|(k, d)| (format!("{}/{}", k.0, k.1), block(k.1 * D), vec![d.sz[y * SZ + ky] - d.sz[x * SZ + kx], d.mv[x]])).collect(); let c = band(&it2, &|s| s[0] / s[1], 2000); format!("{:+.4} [{:+.3}; {:+.3}] | best size {:.4} (x {:.2}) {:+.4} [{:+.3}; {:+.3}]", sum(x).0 - sum(y).0, b.0, b.1, bs(x).0, (kx + 1) as f64 * 0.05, bs(x).0 - bs(y).0, c.0, c.1) };
    println!("spot sum {:.4} (rows {}), best size {:.4} at x {:.2}", sum(0).0, sum(0).1, bs(0).0, (bs(0).1 + 1) as f64 * 0.05); println!("spot with Alpha {:.4}: {}", sum(5).0, df(5, 0)); println!("futures {:.4} -> with Alpha {:.4}: {}", sum(1).0, sum(2).0, df(2, 1)); println!("spot and futures {:.4} -> with Alpha {:.4}: {}", sum(3).0, sum(4).0, df(4, 3));
    println!("\nTHE STAMP MOVED (s = Alpha's trades read s ms later than known, as if its stamp were late by s)"); for (k, s) in SH.iter().enumerate() { println!("  s {s:>5}: skill {:.4} , {}", sum(5 + k).0, df(5 + k, 0)) }
    let e = 5 + SH.len(); println!("\nWHAT A PART COULD ADD: it goes the index's own way: skill {:.4}, {}", sum(e).0, df(e, 0)); println!("  it goes our futures' way in the same window (rows {}): {:.4} -> {:.4}, {}", sum(e + 1).1, sum(e + 1).0, sum(e + 2).0, df(e + 2, e + 1));
    let e0 = e + 3; println!("\nALPHA GIVEN A MOMENT OF ITS OWN (row's moment = stamp - L for Alpha alone; the others stay at 1750), less the sum without Alpha"); for (n, off) in [("known 950 ms before the stamp", 0), ("the same, heard 200 ms late", LA.len()), ("known 500 ms before", 2 * LA.len())] { println!("  {n}"); for (k, l) in LA.iter().enumerate() { println!("    L {l:>5}: {:.4} {}", sum(e0 + off + k).0, df(e0 + off + k, 0)) } }
    let e1 = e0 + 3 * LA.len(); println!("\nTHE UNSEEN PART FILLED BY WHAT IS HEARD, less spot and futures (rows {})\n  by our futures' move {:.4}: {}\n  by the mean of all that is heard {:.4}: {}\n  by Alpha's trades {:.4}: {}\n  futures' move less Alpha's trades: {}", sum(e1).1, sum(e1).0, df(e1, e1 + 1), sum(e1 + 2).0, df(e1 + 2, e1 + 1), sum(4).0, df(4, 3), df(e1, 4));
    let mn = |a: &[f64]| a.iter().copied().fold(f64::MAX, f64::min); println!("\nEVERY SOURCE ALONE, the row's step by its own prices at stamp - L, best size"); let mut vs: Vec<String> = o.alone.keys().map(|k| k.0.clone()).collect(); vs.dedup(); for v in &vs { println!("  {v}: {}", LA.iter().filter_map(|l| o.alone.get(&(v.clone(), *l)).map(|x| format!("{l}:{:.3}", 1.0 - mn(&x.1) / x.0))).collect::<Vec<_>>().join(" ")) }
    println!("\nTHE SAME GIFT TO EVERY OTHER VENUE (its own L, known 950): skill of the sum at full size / best size"); for v in &vs { let t: Vec<String> = LA.iter().filter_map(|l| o.own.get(&(v.clone(), *l)).map(|x| format!("{l}:{:.3}/{:.3}", 1.0 - x.2 / x.0, 1.0 - mn(&x.1) / x.0))).collect(); if !t.is_empty() { println!("  {v}: {}", t.join(" ")) } }
    println!("\nWHAT A VENUE THAT IS A PART ADDS (the sum with it less without it, rows where it is heard)"); let mut vs: Vec<String> = o.loo.keys().map(|k| k.0.clone()).collect(); vs.dedup(); for v in vs { let it: Vec<(String, i64, Vec<f64>)> = o.loo.iter().filter(|x| x.0 .0 == v).map(|(k, x)| (k.1.clone(), block(k.1.rsplit('/').next().unwrap().parse::<i64>().unwrap() * D), vec![x[2] - x[1], x[3]])).collect(); let mut z = [0.0; 5]; for x in o.loo.iter().filter(|x| x.0 .0 == v) { for k in 0..5 { z[k] += x.1[k] } } let b = band(&it, &|s| s[0] / s[1], 2000); let l = &o.lsz[&v]; let m = |a: &[f64]| a.iter().copied().fold(f64::MAX, f64::min); println!("  {v}: rows {} weight {:.3} : {:.4} -> {:.4} {:+.4} [{:+.3}; {:+.3}] | best size {:+.4}", z[0], z[4] / z[3], 1.0 - z[2] / z[3], 1.0 - z[1] / z[3], (z[2] - z[1]) / z[3], b.0, b.1, (m(&l[SZ..]) - m(&l[..SZ])) / z[3]) }
}
fn lst_move(src: &[Src], a: i64, b: i64) -> Option<f64> { let s = src.iter().find(|s| s.v == "binance_future")?; let x = live(&s.px, a)?; Some(live(&s.px, b).unwrap_or(x) / x - 1.0) }
// ------------------------------------------------------------------ who turns first, by the lag of each venue
fn tn() {
    let tab = T::read("/data/tk1125/mark-spot/sources.tsv"); let m = T::read("/data/tk1125/who-blow/marks25.tsv"); let k = ["coin", "sd", "t0", "ref", "ext", "status"].map(|x| m.c(x)); let mut bl: BTreeMap<String, Vec<(f64, i64, f64)>> = BTreeMap::new();
    for r in &m.1 { if r[k[5]] != "ok" { continue } let (a, b): (f64, f64) = (r[k[3]].parse().unwrap(), r[k[4]].parse().unwrap()); let t: i64 = r[k[2]].parse().unwrap(); if (b / a - 1.0).abs() < 0.05 || !open(t) || t / D > LAST { continue } if tab.1.iter().any(|x| x[0] == r[k[0]] && x[2] == "binance_alpha") { bl.entry(r[k[0]].clone()).or_default().push((-r[k[1]].parse::<f64>().unwrap(), t, a)) } }
    let jobs: Vec<(String, Vec<(f64, i64, f64)>)> = bl.into_iter().collect(); type V = BTreeMap<String, Vec<[f64; 6]>>; let res: Mutex<V> = Mutex::default();
    all(&jobs, |(coin, list)| { let mut tp: Vec<(String, Px, std::collections::BTreeSet<i64>)> = Vec::new(); for r in tab.1.iter().filter(|r| r[0] == *coin && r[6] == "-") { let (v, s) = if r[2] == "binance_alpha" { ("binance_alpha", unit(&r[3]).0) } else if r[1] == "-" || r[1] == "binance_future" { continue } else { (r[1].as_str(), r[3].clone()) }; let x = spot(v, &s); tp.push((v.into(), x.0, x.1)) } let mut o = V::new(); let mut dd: (i64, Px) = (-1, Px::new());
        for (up, t0, from) in list { if dd.0 != t0 / D { dd = (t0 / D, day(coin, t0 / D).into_iter().map(|p| (p.t, p.p)).collect()) } let f = &dd.1; let i = f.partition_point(|x| x.0 < *t0); let hit = |lim: f64| f[i..].iter().take_while(|x| x.0 <= t0 + 120_000).find(|x| up * (x.1 / from - 1.0) >= lim - 1e-9).map(|x| x.0); let (Some(t5), Some(t2)) = (hit(0.05), hit(0.02)) else { continue };
            for (v, px, had) in &tp { if !had.contains(&(t5 / H)) || !had.contains(&(t0 / H)) { continue } let Some(k0) = k_at(px, t0 - 1) else { continue }; let p0 = px[k0].1; let first = px.get(k0 + 1).map_or(f64::INFINITY, |x| (x.0 - t0) as f64); let two = px[k0 + 1..].iter().take_while(|x| x.0 <= t0 + 60_000).find(|x| up * (x.1 / p0 - 1.0) >= 0.02).map_or(f64::INFINITY, |x| (x.0 - t2) as f64); let gap = (t0 - px[k0].0) as f64; o.entry(v.clone()).or_default().push([first, (t5 - t0) as f64, two, gap, (t2 - t0) as f64, 0.0]) } }
        let mut l = res.lock().unwrap(); for (k, v) in o { l.entry(k).or_default().extend(v) } });
    let o = res.into_inner().unwrap(); println!("BLOWS of 5 %+, open half, coins with an Alpha part. Per venue: blows; its last trade before the blow s old 10/50/90; nobody traded by the futures' 5 % when its stamp is moved EARLIER by 0/50/100/150/200/250/300/400 ms, of 100; ms from the futures' first print 2 % away to its own, at 1/5/10/25/50 of 100");
    for (v, x) in &o { let sil: Vec<String> = [0.0, 50.0, 100.0, 150.0, 200.0, 250.0, 300.0, 400.0].iter().map(|c| format!("{:.0}", 100.0 * x.iter().filter(|e| e[0] - c > e[1]).count() as f64 / x.len() as f64)).collect(); let w: Vec<f64> = x.iter().map(|e| e[2]).map(|x| if x.is_finite() { x } else { 1e9 }).collect(); let g: Vec<f64> = x.iter().map(|e| e[3] / 1000.0).collect(); println!("  {v}: {} | {} | {} | {}", x.len(), fm(&g), sil.join("/"), [0.01, 0.05, 0.1, 0.25, 0.5].iter().map(|p| format!("{:.0}", q(&w, *p))).collect::<Vec<_>>().join("/"));
        let slow: Vec<&[f64; 6]> = x.iter().filter(|e| e[1] >= 1000.0).collect(); let w: Vec<f64> = slow.iter().map(|e| if e[2].is_finite() { e[2] } else { 1e9 }).collect(); println!("      blows whose 5 % took a second and more: {} | nobody traded {:.0} | {}", slow.len(), 100.0 * slow.iter().filter(|e| e[0] > e[1]).count() as f64 / slow.len().max(1) as f64, [0.01, 0.05, 0.1, 0.25, 0.5].iter().map(|p| format!("{:.0}", q(&w, *p))).collect::<Vec<_>>().join("/"))
    }
}
fn main() { match env::args().nth(1).as_deref() { Some("ix") => ix(), Some("fc") => fc(), Some("tn") => tn(), _ => panic!("ix | fc | tn") } }
