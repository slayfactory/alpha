// TK-1125 verifier, H-606: K (a coin the exchange coarsened keeps its old step) recounted from the stored lots of cell 3404, my own charge, deposit and fall,
// the engine's day steps, and the moment of each change from the raw prints: the split with the fewest prints on the wrong side. No crate of the project.
// kk <dir of February - July> <dir of October - December>      rustc --edition 2021 -O kk.rs -C link-arg=-l:libzstd.so.1
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};
extern "C" { fn ZSTD_decompress(d: *mut u8, dc: usize, s: *const u8, sc: usize) -> usize; }
const DAY: i64 = 86_400_000; const H4: i64 = 4 * 3_600_000; const GR: [i64; 4] = [0, 250, 500, 750]; const FEB1: i64 = 20_485; const JUL31: i64 = 20_665;
fn study(d: i64) -> bool { (FEB1..=JUL31).contains(&d) || (20_727..=20_805).contains(&d) }
fn unz(s: &[u8], n: usize) -> Vec<u8> { let mut o = vec![0u8; n]; let r = unsafe { ZSTD_decompress(o.as_mut_ptr(), n, s.as_ptr(), s.len()) }; assert_eq!(r, n, "zstd"); o }
fn vi(b: &[u8], i: &mut usize) -> u64 { let (mut r, mut s) = (0u64, 0); loop { let c = b[*i]; *i += 1; r |= u64::from(c & 0x7f) << s; if c < 0x80 { return r } s += 7; } }
fn date(d: i64) -> String { let z = d + 719_468; let e = z.div_euclid(146_097); let o = z.rem_euclid(146_097); let y = (o - o / 1460 + o / 36_524 - o / 146_096) / 365; let doy = o - (365 * y + y / 4 - y / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", y + e * 400 + i64::from(m <= 2)) }
#[derive(Clone, Copy)] struct P { t: i64, p: i64, q: f64 }
fn tape(coin: &str, d: i64) -> Vec<P> {
    if !study(d) { return vec![] }
    let Ok(b) = std::fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))) else { return vec![] };
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let step = u64::from_le_bytes(b[80..88].try_into().unwrap());
    let (n, ra, ca, qd, rq) = (u(28), u(64), u(68), u(76), u(88)); let a = unz(&b[96..96 + ca], ra); let q = unz(&b[96 + ca..], rq);
    let mut px = i64::from_le_bytes(a[0..8].try_into().unwrap()); let g = i64::from_le_bytes(a[8..16].try_into().unwrap());
    let (mut i, mut j, mut off) = (16, 0, 0u64); let ten = 10f64.powi(qd as i32); let mut o = Vec::with_capacity(n);
    for _ in 0..n { let z = vi(&a, &mut i); px += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; let w = vi(&a, &mut i); off += w >> 1; let k = vi(&q, &mut j) * step; o.push(P { t: d * DAY + off as i64, p: px, q: k as f64 / ten }); }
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
struct L { g: i64, coin: String, sd: i64, blow: i64, tin: i64, tout: i64, size: f64, usd: f64, pin: f64, stored: bool }
#[derive(Clone)] struct C { old: i64, new: i64, day: i64, at: i64, px: f64, real: bool }
type Steps = HashMap<String, (BTreeMap<i64, i64>, Vec<C>)>;
fn fine(s: i64, p: f64) -> bool { s > 0 && s as f64 / 1e8 / p < 1e-4 }
fn ten(mut s: i64) -> bool { if s <= 0 { return false } while s % 10 == 0 { s /= 10 } s == 1 }
/// the split of the two days' prints with the fewest on the wrong side: off the coarser grid belongs to the finer step's side
fn moment(coin: &str, a: i64, b: i64, old: i64, new: i64) -> (i64, f64) {
    let x: Vec<P> = (a..=b).flat_map(|d| tape(coin, d)).collect(); if x.is_empty() { return (0, 0.0) } let big = old.max(new); let fine_first = new > old;
    let off: Vec<bool> = x.iter().map(|p| p.p % big != 0).collect(); let total = off.iter().filter(|&&o| o).count() as i64; let n = x.len() as i64; let (mut seen, mut best) = (0i64, (i64::MAX, 0usize));
    for i in 0..=x.len() { let k = i as i64; let wrong = if fine_first { (k - seen) + (total - seen) } else { seen + (n - k) - (total - seen) }; if wrong < best.0 { best = (wrong, i) } if i < x.len() { seen += i64::from(off[i]); } }
    let i = best.1.min(x.len() - 1); (x[i].t, x[i].p as f64 / 1e8)
}
fn steps(dir: &str, last: i64) -> Steps {
    let mut m: BTreeMap<String, BTreeMap<i64, i64>> = BTreeMap::new(); let t = T::rd(&format!("{dir}/list/days.tsv")); for r in &t.r { m.entry(t.g(r, "sym").into()).or_default().insert(t.i(r, "day"), t.i(r, "step_e8")); }
    par(m.into_iter().collect(), 2, |(coin, days): (String, BTreeMap<i64, i64>)| { let known: Vec<(i64, i64)> = days.iter().filter(|x| ten(*x.1)).map(|(&d, &s)| (d, s)).collect(); let end = *days.keys().next_back().unwrap(); let mut c = vec![];
        for w in known.windows(2) { let ((a, old), (b, new)) = (w[0], w[1]); if old != new { let (at, px) = moment(&coin, a, b, old, new); c.push(C { old, new, day: b, at, px, real: !(b == end && end < last) }); } } (coin, (days, c)) }).into_iter().collect()
}
/// (step in force, the step K judges by) after the changes given; the memory lasts `keep` days from the first of the coarsenings in a row
fn judge<'a>(first: i64, c: impl Iterator<Item = &'a C>, t: i64, keep: i64) -> (i64, i64, i64) { let (mut now, mut mem) = (first, None::<(i64, i64)>); for x in c { mem = if x.new > x.old { mem.or(Some((x.old, x.at))) } else { None }; now = x.new; } match mem { Some((s, at)) if t - at < keep => (now, s, at), _ => (now, now, 0) } }
fn lots(dir: &str, f0: i64, days: i64) -> Vec<L> {
    let mut vol: HashMap<(String, i64), f64> = HashMap::new(); let t = T::rd(&format!("{dir}/list/days.tsv")); for r in &t.r { vol.insert((t.g(r, "sym").into(), t.i(r, "day")), t.f(r, "usd")); }
    let mut step: HashMap<(String, i64), f64> = HashMap::new(); for m in std::fs::read_dir(format!("{dir}/ctx-db")).unwrap() { if let Ok(s) = std::fs::read_to_string(m.unwrap().path().join("ticks.tsv")) { for l in s.lines() { let v: Vec<&str> = l.split('\t').collect(); step.insert((v[0].into(), v[1].parse().unwrap()), v[2].parse().unwrap()); } } }
    let ord = orders(&format!("{dir}/sn")); let mut gaps: BTreeMap<usize, Vec<f64>> = BTreeMap::new(); let t = T::rd(&format!("{dir}/walk-news.tsv")); let mut raw = vec![];
    for r in &t.r { let c = t.i(r, "cell"); if (c != 3404 && c != 1504) || t.g(r, "coin") == "LYNUSDT" { continue }
        let k: Key = (c, t.i(r, "phase"), t.g(r, "coin").to_string(), t.i(r, "sd").signum(), t.i(r, "t_in_ms")); let blow = ord[&k].0; let din = k.4.div_euclid(DAY); if din < f0 || din >= f0 + days { continue } let d = blow.div_euclid(DAY);
        let b = band(vol.get(&(k.2.clone(), d - 1)).copied().unwrap_or(f64::NAN)); let model = t.f(r, "net_bps"); let walked = (t.g(r, "status") == "walked").then(|| t.f(r, "real_net_bps")); if c == 1504 { if let Some(w) = walked { gaps.entry(b).or_default().push(model - w); } continue }
        let pin = t.f(r, "p_in"); let own = { let (x, u) = (t.f(r, "own_px"), t.f(r, "real_px")); if walked.is_some() && x.is_finite() { k.3 as f64 * (x - u) / pin * 1e4 } else { 0.0 } }; if k.2 == "BABYUSDT" && k.3 < 0 && (k.4 - 1_780_651_800_842).abs() < 1500 { continue }
        raw.push((L { g: k.1, sd: k.3, blow, tin: k.4, tout: t.i(r, "t_out_ms"), size: t.f(r, "notional_usd"), usd: 0.0, pin, stored: step.get(&(k.2.clone(), d)).is_some_and(|s| *s > 0.0 && s / pin < 1e-4), coin: k.2.clone() }, model, walked, own, b)); }
    let any = wq(&gaps.values().flatten().copied().collect::<Vec<_>>()); raw.into_iter().map(|(mut l, model, w, own, b)| { l.usd = (w.unwrap_or(model - gaps.get(&b).map_or(any, |v| wq(v))) + own) * l.size * 1e-4; l }).collect()
}
fn deposit<'a>(v: impl Iterator<Item = &'a L>) -> Vec<&'a L> { let mut v: Vec<&L> = v.collect(); v.sort_by(|a, b| (a.g, a.tin, &a.coin, a.sd).cmp(&(b.g, b.tin, &b.coin, b.sd))); let mut o = vec![]; let mut held: Vec<(i64, f64)> = vec![]; let mut g = -1; for l in v { if l.g != g { held.clear(); g = l.g; } held.retain(|h| h.0 > l.tin); if held.iter().map(|h| h.1).sum::<f64>() + l.size <= 500.0 + 1e-9 { held.push((l.tout, l.size)); o.push(l); } } o }
fn sum(t: &[&L]) -> (f64, f64, f64) { let mut fall = 0.0; for g in GR { let mut e: Vec<(i64, f64)> = t.iter().filter(|l| l.g == g).map(|l| (l.tout, l.usd)).collect(); e.sort_by_key(|x| x.0); let (mut c, mut top, mut d) = (0f64, 0f64, 0f64); for x in e { c += x.1; top = top.max(c); d = d.max(top - c); } fall += d / 4.0; } (t.iter().map(|l| l.usd).sum::<f64>() / 4.0, fall, t.len() as f64 / 4.0) }
fn boot(v: &[f64]) -> String { let mut r = R(606); let mut o: Vec<f64> = (0..10_000).map(|_| (0..v.len()).map(|_| v[r.below(v.len())]).sum()).collect(); o.sort_by(f64::total_cmp); format!("[{:+.0} .. {:+.0}]", o[250], o[9750]) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let ranges = [("February - July", a[1].as_str(), FEB1, 181i64), ("October - December", a[2].as_str(), 20_727, 79)]; let mut past: Steps = HashMap::new();
    for (name, dir, f0, days) in ranges { let last = f0 + days - 1; let st = steps(dir, last); let v = lots(dir, f0, days); println!("== {name}");
        let all: Vec<(&String, &C)> = { let mut x: Vec<_> = st.iter().flat_map(|(k, s)| s.1.iter().map(move |c| (k, c))).collect(); x.sort_by_key(|x| (x.1.day, x.0.clone())); x }; let real: Vec<_> = all.iter().filter(|x| x.1.real).collect();
        let out: Vec<_> = real.iter().filter(|x| fine(x.1.old, x.1.px) && !fine(x.1.new, x.1.px)).collect();
        println!("coins {}, changed {}, changes {}: finer {}, coarser {}; out of the list {} (coins {}), into it {}; not counted, on a coin's last day: {:?}; a change dated on or before a day outside the range: {}", st.len(), real.iter().map(|x| x.0).collect::<BTreeSet<_>>().len(), real.len(), real.iter().filter(|x| x.1.new < x.1.old).count(), real.iter().filter(|x| x.1.new > x.1.old).count(), out.len(), out.iter().map(|x| x.0).collect::<BTreeSet<_>>().len(), real.iter().filter(|x| !fine(x.1.old, x.1.px) && fine(x.1.new, x.1.px)).count(), all.iter().filter(|x| !x.1.real).map(|x| x.0.as_str()).collect::<Vec<_>>(), all.iter().filter(|x| x.1.day <= f0).count());
        println!("out: {}", out.iter().map(|x| format!("{} {} {:02}:{:02}:{:02}", x.0, date(x.1.at.div_euclid(DAY)), x.1.at.rem_euclid(DAY) / 3_600_000, x.1.at.rem_euclid(3_600_000) / 60_000, x.1.at.rem_euclid(60_000) / 1000)).collect::<Vec<_>>().join(", "));
        // carried over: coarsened in the first range, the memory alive at its end, and the coarse step still there on the first known day of the second
        let mut carry: HashMap<&str, (i64, i64, i64)> = HashMap::new(); for (k, s) in &past { let Some(n) = st.get(k) else { continue }; let Some(f) = n.0.values().find(|x| ten(**x)) else { continue }; let j = judge(0, s.1.iter().filter(|c| c.real), 0, i64::MAX); if j.1 != j.0 && j.0 == *f { carry.insert(k, (j.0, j.1, j.2)); } } if !past.is_empty() { let mut c: Vec<_> = carry.keys().collect(); c.sort(); println!("carried over: {} coins {c:?}", c.len()); }
        let first = |l: &L| st[&l.coin].0.values().copied().find(|s| ten(*s)).unwrap_or(0); let f = |l: &L, keep: i64| judge(first(l), st[&l.coin].1.iter().filter(|c| c.real && c.at <= l.blow), l.blow, keep);
        let eve = |l: &L| { let d = l.blow.div_euclid(DAY); let Some(s0) = st[&l.coin].0.iter().find(|x| ten(*x.1)).filter(|x| *x.0 < d).map(|x| *x.1) else { return (0, 0, 0) }; judge(s0, st[&l.coin].1.iter().filter(|c| c.day < d), l.blow, i64::MAX) };
        let carried = |l: &L| { let mut c: Vec<C> = vec![]; let mut s = first(l); if let Some(&(now, old, at)) = carry.get(l.coin.as_str()) { s = old; c.push(C { old, new: now, day: 0, at, px: 0.0, real: true }); } c.extend(st[&l.coin].1.iter().filter(|c| c.real && c.at <= l.blow).cloned()); judge(s, c.iter(), l.blow, i64::MAX) };
        let book = |p: &dyn Fn(&L) -> bool| -> Vec<&L> { deposit(v.iter().filter(|l| p(l))) }; let live = book(&|l| l.stored); let now = book(&|l| fine(f(l, 0).0, l.pin)); let k = book(&|l| fine(f(l, i64::MAX).1, l.pin));
        let blk = |l: &L| ((l.tin.div_euclid(DAY) - f0) / 3) as usize; let nb = (days as usize).div_ceil(3);
        let diff = |x: &[&L], y: &[&L]| { let mut b = vec![0f64; nb]; let mut c: BTreeMap<String, f64> = v.iter().map(|l| (l.coin.clone(), 0.0)).collect(); for (t, s) in [(x, 0.25), (y, -0.25)] { for l in t { b[blk(l)] += s * l.usd; *c.get_mut(&l.coin).unwrap() += s * l.usd; } } (boot(&b), boot(&c.values().copied().collect::<Vec<_>>())) };
        let l0 = sum(&live); let n0 = sum(&now); let say = |n: &str, x: &[&L]| { let s = sum(x); let d = diff(x, &live); println!("{n}: {:.1} $ / fall {:.1} / {:.2} trades; less live {:+.1} {} by coins {}; over live at that fall {:+.1}; less the step in force {:+.1} {}, over it at that fall {:+.1}", s.0, s.1, s.2, s.0 - l0.0, d.0, d.1, s.0 - l0.0 * s.1 / l0.1, s.0 - n0.0, diff(x, &now).0, s.0 - n0.0 * s.1 / n0.1); };
        say("live as stored", &live); say("live, step in force", &now); say("K", &k); say("K, all known the evening before", &book(&|l| fine(eve(l).1, l.pin))); say("live as stored + the memory known the evening before", &book(&|l| l.stored || { let e = eve(l); e.0 != e.1 && fine(e.1, l.pin) }));
        if !past.is_empty() { say("K, the first range's coarsenings carried over", &book(&|l| fine(carried(l).1, l.pin))); let c: Vec<&L> = v.iter().filter(|l| fine(carried(l).1, l.pin) && !fine(f(l, i64::MAX).1, l.pin)).collect(); println!("  lots it adds before the deposit {:.2}, R {:.2}, $ {:.0}", c.len() as f64 / 4.0, c.iter().map(|l| l.usd).sum::<f64>() / 5.0 / c.len() as f64, c.iter().map(|l| l.usd).sum::<f64>() / 4.0); }
        let inlive: BTreeSet<(i64, &str, i64, i64)> = now.iter().map(|l| (l.g, l.coin.as_str(), l.sd, l.tin)).collect(); let add: Vec<&&L> = k.iter().filter(|l| !inlive.contains(&(l.g, l.coin.as_str(), l.sd, l.tin))).collect(); let mut by: BTreeMap<&str, (f64, f64)> = BTreeMap::new(); for l in &add { let e = by.entry(&l.coin).or_default(); e.0 += 0.25; e.1 += l.usd / 4.0; } let mut o: Vec<_> = by.iter().collect(); o.sort_by(|x, y| y.1 .1.total_cmp(&x.1 .1));
        println!("K adds {:.2} lots, R {:.3}; live's R {:.3}; {} coins: {}", add.len() as f64 / 4.0, add.iter().map(|l| l.usd).sum::<f64>() / 5.0 / add.len() as f64, l0.0 / l0.2 / 5.0, o.len(), o.iter().map(|(c, x)| format!("{c} {:.1} lots {:+.0} $", x.0, x.1)).collect::<Vec<_>>().join(", "));
        let top: Vec<String> = ["ARIAUSDT", "GUAUSDT", "VELVETUSDT", "SIRENUSDT"].iter().map(|x| x.to_string()).collect(); let two: Vec<String> = ["AGTUSDT", "QUSDT"].iter().map(|x| x.to_string()).collect(); let drop: Vec<&[String]> = if past.is_empty() { (1..=4).map(|n| &top[..n]).collect() } else { vec![&two[..1], &two[..]] };
        for d in drop { say(&format!("K without the memory of {}", d.join(", ")), &book(&|l| { let j = f(l, i64::MAX); fine(if d.contains(&l.coin) { j.0 } else { j.1 }, l.pin) })); }
        for n in [7, 30, 60, 90] { say(&format!("K, the memory ends after {n} days"), &book(&|l| fine(f(l, n * DAY).1, l.pin))); }
        let april = book(&|l| { let j = f(l, i64::MAX); let m = l.tin + H4; fine(if (20_544 * DAY..20_574 * DAY).contains(&m) { j.0 } else { j.1 }, l.pin) }); if past.is_empty() { say("K without April's memory", &april); }
        let stale: Vec<&L> = v.iter().filter(|l| l.stored && !fine(f(l, 0).0, l.pin)).collect(); let s = sum(&stale); println!("live took by a step not in force: {:.2} lots, {:.1} $; left out by one: {:.2}", s.2, s.0, v.iter().filter(|l| !l.stored && fine(f(l, 0).0, l.pin)).count() as f64 / 4.0);
        let finer: Vec<&L> = now.iter().copied().filter(|l| { let s0 = first(l); let j = f(l, 0).0; j < s0 && !fine(s0, l.pin) }).collect(); let s = sum(&finer); println!("in the list only by a finer step: {:.2} lots, {} coins, R {:.2}, {:.0} $", s.2, finer.iter().map(|l| &l.coin).collect::<BTreeSet<_>>().len(), s.0 / s.2 / 5.0, s.0);
        let lastfiner: Vec<&L> = now.iter().copied().filter(|l| st[&l.coin].1.iter().filter(|c| c.real && c.at <= l.blow).last().is_some_and(|c| c.new < c.old && !fine(c.old, l.pin))).collect(); let s = sum(&lastfiner); println!("in the list by the last change, a finer one: {:.2} lots, {} coins, R {:.2}, {:.0} $", s.2, lastfiner.iter().map(|l| &l.coin).collect::<BTreeSet<_>>().len(), s.0 / s.2 / 5.0, s.0);
        // the memory's lots before the deposit: by coin, by days since the coarsening, and by whether the coin had come back by price since
        let mem: Vec<(&L, i64)> = v.iter().filter_map(|l| { let j = f(l, i64::MAX); (fine(j.1, l.pin) && !fine(j.0, l.pin)).then_some((l, j.2)) }).collect(); let mut by: BTreeMap<&str, f64> = BTreeMap::new(); for m in &mem { *by.entry(&m.0.coin).or_default() += 0.25; } println!("the memory's lots before the deposit {:.2}: {:?}", mem.len() as f64 / 4.0, by);
        for (lo, hi) in [(0, 1), (1, 7), (7, 30), (30, 60), (60, 90), (90, 999)] { let x: Vec<&L> = mem.iter().filter(|m| (lo * DAY..hi * DAY).contains(&(m.0.blow - m.1))).map(|m| m.0).collect(); let u = x.iter().map(|l| l.usd).sum::<f64>(); println!("  {lo} - {hi} days: {:.2} lots, R {:.2}, {:.0} $", x.len() as f64 / 4.0, u / 5.0 / x.len() as f64, u / 4.0); }
        let coins: Vec<(String, i64)> = mem.iter().map(|m| (m.0.coin.clone(), m.1)).collect::<BTreeSet<_>>().into_iter().collect();
        let back: HashMap<(String, i64), i64> = par(coins, 2, |(c, at): (String, i64)| { let mut d = at.div_euclid(DAY); let r = loop { if d > last { break i64::MAX } if let Some(x) = tape(&c, d).last() { let s = judge(st[&c].0.values().copied().find(|s| ten(*s)).unwrap(), st[&c].1.iter().filter(|q| q.real && q.at <= x.t), x.t, i64::MAX).0; if fine(s, x.p as f64 / 1e8) { break (d + 1) * DAY } } d += 1; }; ((c, at), r) }).into_iter().collect();
        let after: Vec<&L> = mem.iter().filter(|m| m.0.blow >= back[&(m.0.coin.clone(), m.1)]).map(|m| m.0).collect(); let u = after.iter().map(|l| l.usd).sum::<f64>(); println!("  after a first return by price: {:.2} lots, R {:.2}, {:.0} $", after.len() as f64 / 4.0, u / 5.0 / after.len().max(1) as f64, u / 4.0);
        say("K, the memory ends at the first return by price", &book(&|l| { let j = f(l, i64::MAX); fine(if j.0 != j.1 && back.get(&(l.coin.clone(), j.2)).is_some_and(|b| l.blow >= *b) { j.0 } else { j.1 }, l.pin) }));
        if !past.is_empty() { say("K carried over, without IRYSUSDT", &book(&|l| fine(if l.coin == "IRYSUSDT" { f(l, i64::MAX).1 } else { carried(l).1 }, l.pin))); }
        past = st; }
}
