// TK-1125 verifier, H-605: the share of $ against us in the last 20 / 100 / 300 ms before a cancel could leave, from the raw prints of the tick store,
// on the stored lots of cell 3404 with my own charge (no deposit); thirds of the seen late lots, high less low, band by 3-day blocks. No crate of the project.
// pa <dir> <walk> <runs dir> <cell> <pool: - | runs,walk,cell> <first day> <days> <borders: - | file> <theirs: lots.tsv> <out borders>
// rustc --edition 2021 -O pa.rs -C link-arg=-l:libzstd.so.1
use std::collections::{BTreeMap, HashMap};
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};
extern "C" { fn ZSTD_decompress(d: *mut u8, dc: usize, s: *const u8, sc: usize) -> usize; }
const DAY: i64 = 86_400_000; const H4: i64 = 4 * 3_600_000; const GR: [i64; 4] = [0, 250, 500, 750]; const FEB1: i64 = 20_485; const JUL31: i64 = 20_665;
fn study(d: i64) -> bool { (FEB1..=JUL31).contains(&d) || (20_727..=20_805).contains(&d) }
fn unz(s: &[u8], n: usize) -> Vec<u8> { let mut o = vec![0u8; n]; let r = unsafe { ZSTD_decompress(o.as_mut_ptr(), n, s.as_ptr(), s.len()) }; assert_eq!(r, n, "zstd"); o }
fn vi(b: &[u8], i: &mut usize) -> u64 { let (mut r, mut s) = (0u64, 0); loop { let c = b[*i]; *i += 1; r |= u64::from(c & 0x7f) << s; if c < 0x80 { return r } s += 7; } }
fn date(d: i64) -> String { let z = d + 719_468; let e = z.div_euclid(146_097); let o = z.rem_euclid(146_097); let y = (o - o / 1460 + o / 36_524 - o / 146_096) / 365; let doy = o - (365 * y + y / 4 - y / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", y + e * 400 + i64::from(m <= 2)) }
#[derive(Clone, Copy)] struct P { t: i64, p: i64, q: f64, bm: bool }
fn tape(coin: &str, d: i64) -> Vec<P> {
    if !study(d) { return vec![] }
    let Ok(b) = std::fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))) else { return vec![] };
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let step = u64::from_le_bytes(b[80..88].try_into().unwrap());
    let (n, ra, ca, qd, rq) = (u(28), u(64), u(68), u(76), u(88)); let a = unz(&b[96..96 + ca], ra); let q = unz(&b[96 + ca..], rq);
    let mut px = i64::from_le_bytes(a[0..8].try_into().unwrap()); let g = i64::from_le_bytes(a[8..16].try_into().unwrap());
    let (mut i, mut j, mut off) = (16, 0, 0u64); let ten = 10f64.powi(qd as i32); let mut o = Vec::with_capacity(n);
    for _ in 0..n { let z = vi(&a, &mut i); px += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; let w = vi(&a, &mut i); off += w >> 1; let k = vi(&q, &mut j) * step; o.push(P { t: d * DAY + off as i64, p: px, q: k as f64 / ten, bm: w & 1 == 1 }); }
    o
}
fn par<X: Send, Y: Send>(v: Vec<X>, n: usize, f: impl Fn(X) -> Y + Sync) -> Vec<Y> { let it: Vec<Mutex<Option<X>>> = v.into_iter().map(|x| Mutex::new(Some(x))).collect(); let at = AtomicUsize::new(0); let out: Vec<Mutex<Option<Y>>> = it.iter().map(|_| Mutex::new(None)).collect(); std::thread::scope(|s| { for _ in 0..n { s.spawn(|| loop { let i = at.fetch_add(1, Relaxed); if i >= it.len() { break } let x = it[i].lock().unwrap().take().unwrap(); *out[i].lock().unwrap() = Some(f(x)); }); } }); out.into_iter().map(|x| x.into_inner().unwrap().unwrap()).collect() }
struct T { h: HashMap<String, usize>, r: Vec<Vec<String>> }
impl T {
    fn rd(f: &str) -> T { let s = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{f} {e}")); let mut l = s.lines(); let h = l.next().unwrap().split('\t').enumerate().map(|(i, x)| (x.to_string(), i)).collect(); T { h, r: l.map(|x| x.split('\t').map(String::from).collect()).collect() } }
    fn g<'a>(&self, r: &'a [String], c: &str) -> &'a str { &r[*self.h.get(c).unwrap_or_else(|| panic!("no column {c}"))] }
    fn f(&self, r: &[String], c: &str) -> f64 { self.g(r, c).parse().unwrap_or(f64::NAN) } fn i(&self, r: &[String], c: &str) -> i64 { self.f(r, c) as i64 }
}
type Key = (i64, i64, String, i64, i64);
fn band(v: f64) -> usize { if v.is_nan() { 9 } else { [5e6, 20e6, 70e6, 850e6].iter().take_while(|&&h| v >= h).count() } }
fn wq(v: &[f64]) -> f64 { let mut v = v.to_vec(); v.sort_by(f64::total_cmp); let n = v.len().div_ceil(4); if n == 0 { 0.0 } else { v[v.len() - n..].iter().sum::<f64>() / n as f64 } }
fn orders(dir: &str) -> HashMap<Key, (i64, i64, i64, f64)> { let mut m = HashMap::new(); for g in GR { let t = T::rd(&format!("{dir}/p{g}/blow-orders.tsv")); for r in &t.r { if t.g(r, "gone") == "filled" { m.insert((t.i(r, "cell"), g, t.g(r, "coin").into(), t.i(r, "sd").signum(), t.i(r, "t_gone_ms")), (t.i(r, "t_blow_ms"), t.i(r, "t_bounce_ms"), t.i(r, "t_order_ms"), t.f(r, "ref_price"))); } } } m }
struct R(u64); impl R { fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); z ^ (z >> 31) } fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize } }
struct L { g: i64, coin: String, sd: i64, blow: i64, tin: i64, r: f64, fine: bool, baby: bool, at: [[Option<f64>; 3]; 4] }
const AHEAD: [(i64, &str); 4] = [(4, "fill-4"), (10, "fill-10"), (0, "fill"), (3, "leak: the prints of ms fill-4 read too")]; const WIN: [i64; 3] = [100, 20, 300];
/// (share of $ against, by the prints stamped in [at - w, at))
fn share(x: &[&P], sd: i64, w: i64, at: i64) -> Option<f64> { let (mut a, mut b) = (0.0, 0.0); for p in x { if p.t >= at - w && p.t < at { let u = p.p as f64 * p.q; b += u; if p.bm == (sd > 0) { a += u; } } } (b > 0.0).then(|| a / b) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let dir = a[1].as_str(); let cell: i64 = a[4].parse().unwrap(); let (f0, days): (i64, i64) = (a[6].parse().unwrap(), a[7].parse().unwrap());
    let mut vol: HashMap<(String, i64), f64> = HashMap::new(); let t = T::rd(&format!("{dir}/list/days.tsv")); for r in &t.r { vol.insert((t.g(r, "sym").into(), t.i(r, "day")), t.f(r, "usd")); }
    let mut step: HashMap<(String, i64), f64> = HashMap::new(); for m in std::fs::read_dir(format!("{dir}/ctx-db")).unwrap() { if let Ok(s) = std::fs::read_to_string(m.unwrap().path().join("ticks.tsv")) { for l in s.lines() { let v: Vec<&str> = l.split('\t').collect(); step.insert((v[0].into(), v[1].parse().unwrap()), v[2].parse().unwrap()); } } }
    let ord = orders(&a[3]); let mut gaps: BTreeMap<usize, Vec<f64>> = BTreeMap::new(); let vb = |vol: &HashMap<(String, i64), f64>, c: &str, blow: i64| band(vol.get(&(c.to_string(), blow.div_euclid(DAY) - 1)).copied().unwrap_or(f64::NAN));
    if a[5] != "-" { let p: Vec<&str> = a[5].split(',').collect(); let o = orders(p[0]); let t = T::rd(p[1]); for r in &t.r { if t.g(r, "cell") != p[2] || t.g(r, "coin") == "LYNUSDT" || t.g(r, "status") != "walked" { continue } let k = (t.i(r, "cell"), t.i(r, "phase"), t.g(r, "coin").to_string(), t.i(r, "sd").signum(), t.i(r, "t_in_ms")); let Some(b) = o.get(&k) else { continue }; gaps.entry(vb(&vol, &k.2, b.0)).or_default().push(t.f(r, "net_bps") - t.f(r, "real_net_bps")); } }
    let t = T::rd(&a[2]); let mut raw = vec![];
    for r in &t.r { let c = t.i(r, "cell"); if (c != cell && c != 1504) || t.g(r, "coin") == "LYNUSDT" { continue }
        let k: Key = (c, t.i(r, "phase"), t.g(r, "coin").to_string(), t.i(r, "sd").signum(), t.i(r, "t_in_ms")); let (blow, _, _, _) = ord[&k]; let din = k.4.div_euclid(DAY); if din < f0 || din >= f0 + days { continue }
        let b = vb(&vol, &k.2, blow); let model = t.f(r, "net_bps"); let walked = (t.g(r, "status") == "walked").then(|| t.f(r, "real_net_bps")); if c == 1504 { if let Some(w) = walked { gaps.entry(b).or_default().push(model - w); } } if c != cell { continue }
        let pin = t.f(r, "p_in"); let own = { let (x, u) = (t.f(r, "own_px"), t.f(r, "real_px")); if walked.is_some() && x.is_finite() { k.3 as f64 * (x - u) / pin * 1e4 } else { 0.0 } };
        let l = L { g: k.1, sd: k.3, blow, tin: k.4, r: 0.0, fine: step.get(&(k.2.clone(), blow.div_euclid(DAY))).is_some_and(|s| s / pin < 1e-4), baby: k.2 == "BABYUSDT" && k.3 < 0 && (k.4 - 1_780_651_800_842).abs() < 1500, at: [[None; 3]; 4], coin: k.2.clone() }; raw.push((l, model, walked, own, b, t.f(r, "notional_usd")));
    }
    let any = wq(&gaps.values().flatten().copied().collect::<Vec<_>>()); let mut by: BTreeMap<(String, i64), Vec<L>> = BTreeMap::new();
    for (mut l, model, w, own, b, size) in raw { l.r = (w.unwrap_or(model - gaps.get(&b).map_or(any, |v| wq(v))) + own) * size * 1e-4 / 5.0; by.entry((l.coin.clone(), l.tin.div_euclid(DAY))).or_default().push(l); }
    let lots: Vec<L> = par(by.into_iter().collect(), 2, |((coin, d), mut v): ((String, i64), Vec<L>)| {
        let x = tape(&coin, d); let y = if v.iter().any(|l| (l.tin - 400).div_euclid(DAY) != d) { tape(&coin, d - 1) } else { vec![] };
        for l in &mut v { let near: Vec<&P> = y.iter().chain(x.iter()).filter(|p| p.t >= l.tin - 400 && p.t <= l.tin).collect(); for (i, (h, _)) in AHEAD.iter().enumerate() { for (j, w) in WIN.iter().enumerate() { l.at[i][j] = share(&near, l.sd, *w, l.tin - h); } } } v }).into_iter().flatten().collect();
    // held against their marks, lot by lot
    let t = T::rd(&a[9]); let mut th: HashMap<(i64, String, i64, i64), (Vec<f64>, f64)> = HashMap::new(); for r in &t.r { th.insert((t.i(r, "grid"), t.g(r, "coin").into(), t.i(r, "sd"), t.i(r, "t_in")), (["A100@fill-4", "A20@fill-4", "A300@fill-4", "A100@fill-10", "A100@fill"].iter().map(|c| t.f(r, c)).collect(), t.f(r, "usd"))); }
    let (mut n, mut miss, mut worst, mut wusd, mut empty) = (0, 0, [0f64; 5], 0f64, 0); for l in &lots { let Some(x) = th.get(&(l.g, l.coin.clone(), l.sd, l.tin)) else { miss += 1; continue }; n += 1; wusd = wusd.max((x.1 - l.r * 5.0).abs()); for (k, m) in [l.at[0][0], l.at[0][1], l.at[0][2], l.at[1][0], l.at[2][0]].iter().enumerate() { match m { Some(v) if x.0[k].is_finite() => worst[k] = worst[k].max((v - x.0[k]).abs()), None if x.0[k].is_nan() => {} _ => empty += 1 } } }
    println!("lots {} ; theirs {} ; matched {n}, missing {miss}; largest gap of a mark A100 {:.5} A20 {:.5} A300 {:.5} A100@-10 {:.5} A100@0 {:.5}; print / no print differ {empty}; largest gap of $ {wusd:.4}", lots.len(), t.r.len(), worst[0], worst[1], worst[2], worst[3], worst[4]);
    let mut edge: HashMap<String, (f64, f64)> = HashMap::new(); if a[8] != "-" { for l in std::fs::read_to_string(&a[8]).unwrap().lines() { let v: Vec<&str> = l.split('\t').collect(); edge.insert(v[0].into(), (v[1].parse().unwrap(), v[2].parse().unwrap())); } } let mut keep = String::new();
    let blk = |l: &L| (((l.tin + H4).div_euclid(DAY) - f0).clamp(0, days - 1) / 3) as usize; let nb = (days as usize).div_ceil(3);
    let sets: [(&str, fn(&L) -> bool); 3] = [("fine", |l| l.fine), ("every", |_| true), ("coarse", |l| !l.fine)];
    for (s, pick) in sets { let v: Vec<&L> = lots.iter().filter(|l| pick(l) && !l.baby).collect(); let late: Vec<&L> = v.iter().copied().filter(|l| l.tin - l.blow >= 50).collect(); let soon: Vec<&L> = v.iter().copied().filter(|l| l.tin - l.blow < 50).collect();
        let sum = |x: &[&L]| (x.len() as f64 / 4.0, x.iter().map(|l| l.r).sum::<f64>() / x.len() as f64, x.iter().map(|l| l.r * 1.25).sum::<f64>(), x.iter().map(|l| l.r.min(0.0) * 1.25).sum::<f64>());
        let (p, q) = (sum(&soon), sum(&late)); println!("== {s}: sooner {:.2} lots R {:.3} $ {:.1} minuses {:.1}; late {:.2} R {:.3} $ {:.1} minuses {:.1}", p.0, p.1, p.2, p.3, q.0, q.1, q.2, q.3);
        for (i, (_, an)) in AHEAD.iter().enumerate() { for (j, w) in WIN.iter().enumerate() { if i > 0 && j > 0 { continue }
            let key = format!("{s} {an} A{w}"); let (b1, b2) = *edge.entry(key.clone()).or_insert_with(|| { let mut x: Vec<f64> = late.iter().filter_map(|l| l.at[i][j]).collect(); x.sort_by(f64::total_cmp); (x[x.len() / 3], x[x.len() * 2 / 3]) }); keep += &format!("{key}\t{b1}\t{b2}\n");
            let grp = |l: &L| match l.at[i][j] { None => 3, Some(x) if x >= b2 => 2, Some(x) if x <= b1 => 0, _ => 1 };
            for (name, set) in [("late", &late), ("sooner", &soon)] { let mut d = vec![[0f64; 4]; nb]; let mut g: [Vec<&L>; 4] = Default::default(); for l in set.iter() { let k = grp(l); g[k].push(l); let b = &mut d[blk(l)]; if k == 2 { b[0] += l.r; b[1] += 1.0 } if k == 0 { b[2] += l.r; b[3] += 1.0 } }
                let f = |s: [f64; 4]| s[0] / s[1] - s[2] / s[3]; let add = |o: &mut [f64; 4], b: &[f64; 4]| for (x, y) in o.iter_mut().zip(b) { *x += y }; let mut all = [0f64; 4]; for b in &d { add(&mut all, b) } let mut rng = R(605); let mut o: Vec<f64> = (0..10_000).map(|_| { let mut s = [0f64; 4]; for _ in 0..nb { add(&mut s, &d[rng.below(nb)]) } f(s) }).filter(|x| x.is_finite()).collect(); o.sort_by(f64::total_cmp);
                println!("{key} {name}: borders {b1:.3} {b2:.3}; high less low {:+.3} [{:+.2} .. {:+.2}] | low / mid / high / none lots {} | R {} | minuses {}", f(all), o[o.len() / 40], o[o.len() * 39 / 40], g.iter().map(|x| format!("{:.2}", sum(x).0)).collect::<Vec<_>>().join(" "), g.iter().map(|x| format!("{:+.3}", sum(x).1)).collect::<Vec<_>>().join(" "), g.iter().map(|x| format!("{:.0}", sum(x).3)).collect::<Vec<_>>().join(" "));
                if i == 0 && j == 0 { for win in [true, false] { let mut m: Vec<f64> = set.iter().filter(|l| (l.r > 0.0) == win).filter_map(|l| l.at[0][0]).collect(); m.sort_by(f64::total_cmp); print!("   {} median share {:.3};", if win { "pluses" } else { "minuses" }, m[m.len() / 2]); } println!(); } } } } }
    std::fs::write(&a[10], keep).unwrap();
}
