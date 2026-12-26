// TK-1125 H-601, the verifier's own count of the risk row on the SEEN days, from the launcher's stored runs and walks and the raw prints. No crate of the project.
// rustc -O rk.rs -C link-arg=-l:libzstd.so.1
// usage: rk asks <look dir> <risk dir>             -> the books LS asks (coin, moment, side, extreme, stop), fine step
//        rk count <look dir> <risk dir> <behind.tsv> [threads]
use std::collections::{BTreeMap, BTreeSet, HashMap};
extern "C" { fn ZSTD_decompress(d: *mut u8, dc: usize, s: *const u8, sc: usize) -> usize; }
const MK: f64 = 1.4e-4; const D: i64 = 86_400_000; const D0: i64 = 20_727; const D1: i64 = 20_805;
#[derive(Clone, Copy)] struct P { t: i64, p: f64, q: f64, bm: bool }
fn unz(s: &[u8], n: usize) -> Vec<u8> { let mut o = vec![0u8; n]; let r = unsafe { ZSTD_decompress(o.as_mut_ptr(), n, s.as_ptr(), s.len()) }; assert_eq!(r, n, "zstd"); o }
fn vi(b: &[u8], i: &mut usize) -> u64 { let (mut r, mut s) = (0u64, 0); loop { let c = b[*i]; *i += 1; r |= u64::from(c & 0x7f) << s; if c < 0x80 { return r } s += 7; } }
fn date(d: i64) -> String { let z = d + 719_468; let e = z.div_euclid(146_097); let o = z.rem_euclid(146_097); let y = (o - o / 1460 + o / 36_524 - o / 146_096) / 365; let doy = o - (365 * y + y / 4 - y / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", y + e * 400 + i64::from(m <= 2)) }
fn tape(coin: &str, d: i64) -> Option<Vec<P>> {
    if !(D0 - 1..=D1).contains(&d) { return None }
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
#[derive(Clone, Debug)] struct L { g: usize, coin: String, sd: i64, ti: i64, to: i64, arr: i64, ext: f64, pin: f64, stop: f64, usd: f64, net: f64, walked: bool, step: f64, fine: bool, lim: f64, q: Vec<(i64, f64)>, behind: Option<f64>, why: u8, prints: usize, hole: bool }
fn band(v: f64) -> usize { if v.is_nan() { 9 } else { [5e6, 20e6, 70e6, 850e6].iter().filter(|x| v >= **x).count() } }
fn wq(mut v: Vec<f64>) -> f64 { v.sort_by(f64::total_cmp); let n = v.len().div_ceil(4).max(1); v[v.len() - n..].iter().sum::<f64>() / n as f64 }
fn lots(look: &str, runs: &str, walk: &str, cell: &str) -> Vec<L> {
    let mut vol = HashMap::new(); let t = T::rd(&format!("{look}/list/days.tsv")); for r in &t.r { vol.insert((t.g(r, "sym").to_string(), t.i(r, "day")), t.f(r, "usd")); }
    let mut step = HashMap::new(); for m in std::fs::read_dir(format!("{look}/list/ctx")).unwrap() { for l in std::fs::read_to_string(m.unwrap().path().join("ticks.tsv")).unwrap().lines() { let c: Vec<&str> = l.split('\t').collect(); step.insert((c[0].to_string(), c[1].parse::<i64>().unwrap()), c[2].parse::<f64>().unwrap()); } }
    let mut ord = HashMap::new(); let mut stop = HashMap::new();
    for g in 0..4usize { let p = format!("{runs}/p{}", g * 250); let t = T::rd(&format!("{p}/blow-orders.tsv")); for r in t.r.iter().filter(|r| t.g(r, "cell") == cell && t.g(r, "gone") == "filled") { ord.insert((g, t.g(r, "coin").to_string(), t.i(r, "sd").signum(), t.i(r, "t_gone_ms")), (t.i(r, "t_blow_ms"), t.i(r, "t_order_ms"), t.f(r, "extreme"))); }
        let t = T::rd(&format!("{p}/rr-lots.tsv")); for r in t.r.iter().filter(|r| t.g(r, "cell") == cell) { stop.insert((g, t.g(r, "coin").to_string(), t.i(r, "sd").signum(), t.i(r, "t_in_ms")), t.f(r, "r_pct")); } }
    let t = T::rd(walk); let mut raw: Vec<(L, f64, Option<f64>, f64, usize)> = vec![];
    for r in t.r.iter().filter(|r| t.g(r, "cell") == cell && t.g(r, "coin") != "LYNUSDT") {
        let (g, c, sd, ti, pin) = ((t.i(r, "phase") / 250) as usize, t.g(r, "coin").to_string(), t.i(r, "sd").signum(), t.i(r, "t_in_ms"), t.f(r, "p_in")); let k = (g, c.clone(), sd, ti);
        let (tb, arr, ext) = ord[&k]; let day = tb.div_euclid(D); let st = step.get(&(c.clone(), day - 1)).or_else(|| step.get(&(c.clone(), day))).copied().unwrap_or_else(|| panic!("no step {c} {day}"));
        let walked = match t.g(r, "status") { "walked" => Some(t.f(r, "real_net_bps")), "maker" | "zero_leg" => Some(t.f(r, "net_bps")), _ => None }; let shift = if walked.is_some() { let (o, u) = (t.f(r, "own_px"), t.f(r, "real_px")); if o.is_nan() || u.is_nan() { 0.0 } else { sd as f64 * (o - u) / pin * 1e4 } } else { 0.0 };
        let b = band(vol.get(&(c.clone(), day - 1)).copied().unwrap_or(f64::NAN)); let l = L { g, coin: c, sd, ti, to: t.i(r, "t_out_ms"), arr, ext, pin, stop: pin * (1.0 - sd as f64 * stop[&k] / 100.0), usd: t.f(r, "notional_usd"), net: 0.0, walked: walked.is_some(), step: st, fine: st / pin < 1e-4, lim: 0.0, q: vec![], behind: None, why: 0, prints: 0, hole: false }; raw.push((l, t.f(r, "net_bps"), walked, shift, b)) }
    let all = wq(raw.iter().filter_map(|x| x.2.map(|w| x.1 - w)).collect()); let ch: Vec<f64> = (0..10).map(|b| { let v: Vec<f64> = raw.iter().filter(|x| x.4 == b).filter_map(|x| x.2.map(|w| x.1 - w)).collect(); if v.is_empty() { all } else { wq(v) } }).collect();
    let mut by: BTreeMap<(usize, i64, String, i64), L> = BTreeMap::new();
    for (mut l, m, w, s, b) in raw { l.net = (w.unwrap_or(m - ch[b]) + s) * 1e-4; let k = (l.g, l.ti, l.coin.clone(), l.sd); match by.get_mut(&k) { None => { by.insert(k, l); } Some(a) => { let z = a.usd + l.usd; a.net = (a.net * a.usd + l.net * l.usd) / z; a.usd = z; a.to = a.to.max(l.to) } } }
    by.into_values().filter(|l| (D0..=D1).contains(&l.ti.div_euclid(D))).collect()
}
fn takes(v: &mut [L]) { let mut by: BTreeMap<(String, i64), Vec<usize>> = BTreeMap::new(); for (i, l) in v.iter().enumerate() { for d in l.ti.div_euclid(D)..=l.to.div_euclid(D) { by.entry((l.coin.clone(), d)).or_default().push(i) } }
    for ((c, d), ix) in by { let p = tape(&c, d); for i in ix { let l = &mut v[i]; let Some(p) = &p else { l.hole = true; continue };
        let n = l.pin * (1.0 + 0.025 * l.sd as f64) / l.step; l.lim = l.step * if l.sd > 0 { (n - 1e-6).ceil() } else { (n + 1e-6).floor() };
        for x in &p[p.partition_point(|x| x.t <= l.ti)..] { if x.t > l.to { break } l.prints += 1; if x.t >= l.ti + 8 && x.t < l.to && x.bm == (l.sd < 0) && l.sd as f64 * (x.p - l.lim) / l.step > 1.0 - 1e-6 { l.q.push((x.t, x.q)) } } } } }
struct B<'a> { l: &'a L, usd: f64, pnl: f64, pc: Vec<(i64, f64, f64)> }
fn book<'a>(v: &'a [L], fine: bool, s: bool, take: u8) -> Vec<B<'a>> { // take: 0 none, 1 the page's, 2 the arrival ms does not pay, 3 a lot whose first print falls in that ms has no take
    let mut o: Vec<B> = vec![]; let mut held: Vec<(i64, f64)> = vec![]; let mut g = 9; let mut x: Vec<&L> = v.iter().filter(|l| !fine || l.fine).collect(); x.sort_by(|a, b| (a.g, a.ti, &a.coin).cmp(&(b.g, b.ti, &b.coin)));
    for l in x { if l.g != g { held.clear(); g = l.g } let usd = l.usd * if s { l.behind.map_or(1.0, |b| (b / if l.sd > 0 { 35_425.0 } else { 50_067.0 }).min(1.0)) } else { 1.0 }; if usd <= 0.0 { continue } held.retain(|h| h.0 > l.ti); if held.iter().map(|h| h.1).sum::<f64>() + usd > 500.0 + 1e-9 { continue }
        let mut left = usd / 2.0 / l.pin; let mut sold = 0.0; let mut pc = vec![]; let dead = take == 3 && l.q.first().is_some_and(|q| q.0 == l.ti + 8);
        if take > 0 && !dead { for q in &l.q { if left <= 0.0 { break } if take == 2 && q.0 == l.ti + 8 { continue } let n = q.1.min(left); left -= n; sold += n; pc.push((q.0, n * l.pin, n * (l.sd as f64 * (l.lim - l.pin) - MK * (l.lim + l.pin)))) } }
        let rest = usd - sold * l.pin; pc.push((l.to, rest, rest * l.net)); held.extend(pc.iter().map(|p| (p.0, p.1))); o.push(B { l, usd, pnl: pc.iter().map(|p| p.2).sum(), pc }) } o }
struct S { usd: f64, n: f64, fall: f64, five: f64, plus: f64, minus: f64, zero: f64 }
fn sum(b: &[B]) -> S { let mut s = S { usd: 0.0, n: b.len() as f64 / 4.0, fall: 0.0, five: 0.0, plus: 0.0, minus: 0.0, zero: 0.0 }; for x in b { s.usd += x.pnl / 4.0; if x.pnl > 0.0 { s.plus += x.pnl / 4.0 } else { s.minus -= x.pnl / 4.0 } if x.usd < 0.01 * x.l.usd { s.zero += 0.25 } }
    for g in 0..4 { let mut e: Vec<(i64, f64)> = b.iter().filter(|x| x.l.g == g).flat_map(|x| x.pc.iter().map(|p| (p.0, p.2))).collect(); e.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))); let (mut c, mut h, mut d) = (0.0, 0.0, 0.0f64); let mut f = vec![]; for x in e { c += x.1; if c >= h { f.push(d); h = c; d = 0.0 } else { d = d.max(h - c) } } f.push(d); f.sort_by(|a, b| b.total_cmp(a)); s.fall += f[0] / 4.0; s.five += f.iter().take(5).sum::<f64>() / 20.0 } s }
struct R(u64); impl R { fn n(&mut self, n: usize) -> usize { self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9); z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb); ((z ^ (z >> 31)) % n as u64) as usize } }
fn draw(a: &[B], b: &[B], coin: bool, len: i64) -> Vec<f64> { let mut k: BTreeMap<(String, i64), [f64; 4]> = BTreeMap::new(); if !coin { for d in 0..79 { k.entry((String::new(), d / len)).or_default(); } }
    for (v, i) in [(a, 0), (b, 2)] { for x in v { let d = ((x.l.ti + 14_400_000).div_euclid(D) - D0).min(78); let e = k.entry(if coin { (x.l.coin.clone(), d) } else { (String::new(), d / len) }).or_default(); if x.pnl > 0.0 { e[i] += x.pnl } else { e[i + 1] -= x.pnl } } }
    let u: Vec<[f64; 4]> = k.into_values().collect(); let mut r = R(20_261_227); let mut o: Vec<f64> = (0..20_000).map(|_| { let mut e = [0.0; 4]; for _ in 0..u.len() { let x = u[r.n(u.len())]; for i in 0..4 { e[i] += x[i] } } (e[0] / e[1]) / (e[2] / e[3]) }).collect(); o.sort_by(f64::total_cmp); o }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (look, risk) = (&a[2], &a[3]); let mut life = lots(look, &format!("{risk}/x"), &format!("{risk}/walk-life.tsv"), "3405");
    if a[1] == "asks" { let s: BTreeSet<String> = life.iter().filter(|l| l.fine).map(|l| format!("{}\t{}\t{}\t{}\t{}", l.coin, l.arr - 5, l.sd, l.ext, l.stop)).collect(); for x in s { println!("{x}") } return }
    let mut live = lots(look, &format!("{look}/sn"), &format!("{look}/walk-news.tsv"), "3404");
    let mut m = HashMap::new(); for l in std::fs::read_to_string(&a[4]).unwrap().lines() { let c: Vec<&str> = l.split('\t').collect(); m.insert(c[..5].join("\t"), (c[5].to_string(), c[6].parse::<f64>().unwrap_or(f64::NAN), c[7].parse::<f64>().unwrap_or(f64::NAN))); }
    for l in life.iter_mut().filter(|l| l.fine) { let k = format!("{}\t{}\t{}\t{}\t{}", l.coin, l.arr - 5, l.sd, l.ext, l.stop); let (w, best, usd) = m.get(&k).unwrap_or_else(|| panic!("no answer {k}")); l.why = match w.as_str() { "nofile" => 1, "oneside" => 2, _ if (l.stop / best - 1.0).abs() > 0.1 => 3, _ => 0 }; if l.why == 0 { l.behind = Some(*usd) } }
    takes(&mut live); takes(&mut life);
    for (n, v) in [("live", &live), ("life", &life)] { for fine in [true, false] { let w: Vec<&L> = v.iter().filter(|l| !fine || l.fine).collect(); println!("{n} {}: lots {} a grid {:.2} | without a walked exit {} | no print from the fill to the exit {} | a day of the tape missing or past the range {} | exit on the day after the last {}", if fine { "fine" } else { "every" }, w.len(), w.len() as f64 / 4.0, w.iter().filter(|l| !l.walked).count(), w.iter().filter(|l| l.prints == 0).count(), w.iter().filter(|l| l.hole).count(), w.iter().filter(|l| l.to.div_euclid(D) > D1).count()) } }
    let f: Vec<&L> = life.iter().filter(|l| l.fine).collect(); println!("size, fine lots: no file {} | one side of the warm book empty {} | stop past 10 % {} | $ behind 0: {} | under 1 % of the border {} | cut {} of {}", f.iter().filter(|l| l.why == 1).count(), f.iter().filter(|l| l.why == 2).count(), f.iter().filter(|l| l.why == 3).count(), f.iter().filter(|l| l.behind == Some(0.0)).count(), f.iter().filter(|l| l.behind.is_some_and(|b| b < 400.0)).count(), f.iter().filter(|l| l.behind.is_some_and(|b| b < if l.sd > 0 { 35_425.0 } else { 50_067.0 })).count(), f.len());
    let b0 = book(&live, true, false, 0); let base = sum(&b0); println!("row | $ | lots a grid | fall | mean of five | plus | minus | plus/minus | times live's | 3-day 5 / 95 (2.5) | coin-days 5 / 95 (2.5) | 7-day 5 | $ of live's | yes by the page's rule | by the 2.5 % end | cut under 1 %");
    let rows: Vec<(&str, Vec<B>)> = vec![("live", book(&live, true, false, 0)), ("take alone", book(&live, true, false, 1)), ("life alone", book(&life, true, false, 0)), ("LS", book(&life, true, true, 0)), ("LST", book(&life, true, true, 1)), ("LST, arrival ms does not pay", book(&life, true, true, 2)), ("LST, a lot first paid in that ms has no take", book(&life, true, true, 3))];
    for (n, b) in &rows { let s = sum(b); let (x, y, z) = (draw(b, &b0, false, 3), draw(b, &b0, true, 3), draw(b, &b0, false, 7)); let q = |v: &[f64], p: f64| v[((v.len() - 1) as f64 * p) as usize]; let w = if q(&y, 0.95) - q(&y, 0.05) > q(&x, 0.95) - q(&x, 0.05) { &y } else { &x };
        println!("{n} | {:.2} | {:.2} | {:.2} | {:.2} | {:.1} | {:.1} | {:.3} | {:.3} | {:.3} / {:.3} ({:.3}) | {:.3} / {:.3} ({:.3}) | {:.3} | {:.3} | {} | {} | {:.2}", s.usd, s.n, s.fall, s.five, s.plus, s.minus, s.plus / s.minus, s.plus / s.minus / (base.plus / base.minus), q(&x, 0.05), q(&x, 0.95), q(&x, 0.025), q(&y, 0.05), q(&y, 0.95), q(&y, 0.025), q(&z, 0.05), s.usd / base.usd, q(w, 0.05) > 1.0 && s.usd >= 0.8 * base.usd, q(w, 0.025) > 1.0 && s.usd >= 0.8 * base.usd, s.zero) }
}
