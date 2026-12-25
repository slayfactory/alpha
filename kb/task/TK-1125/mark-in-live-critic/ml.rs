// TK-1125 critic of H-571 (cell A: no order after a mark row of 1 %): the stored lots of the site reader (live 3404, A 3611, C 3613), the stored mark rows and the tape.
// Lots, R and $ a grid (sum / 4); R = $ / 5. Everything here is a look at seen days after the fact.
use std::{collections::{BTreeMap, BTreeSet}, fs, io::{Read, Write}, process::{Command, Stdio}, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
const DAY: i64 = 86_400_000; const D0: i64 = 20_727; const OPEN: [i64; 14] = [1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27];
fn unz(b: &[u8]) -> Vec<u8> { let mut c = Command::new("zstd").args(["-dcq"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap(); let mut i = c.stdin.take().unwrap(); let b = b.to_vec(); let h = std::thread::spawn(move || { let _ = i.write_all(&b); }); let mut o = vec![]; c.stdout.take().unwrap().read_to_end(&mut o).unwrap(); h.join().unwrap(); c.wait().unwrap(); o }
fn get(b: &[u8], i: &mut usize) -> u64 { let (mut r, mut s) = (0u64, 0); loop { let c = b[*i]; *i += 1; r |= u64::from(c & 0x7f) << s; if c < 0x80 { return r; } s += 7; } }
fn date(d: i64) -> String { let z = d + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097); let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", if m <= 2 { yoe + era * 400 + 1 } else { yoe + era * 400 }) }
fn marks(s: &str) -> Vec<(i64, f64, f64)> { let mut v = vec![]; for d in ["/dev/shm/tk1125-mark", "/dev/shm/tk1125-mev-mark"] { for r in fs::read(format!("{d}/{s}.mk")).unwrap_or_default().chunks_exact(24) { let g = |a: usize| i64::from_le_bytes(r[a..a + 8].try_into().unwrap()); v.push((g(0), g(8) as f64 / 1e8, g(16) as f64 / 1e8)); } } v.sort_by_key(|x: &(i64, f64, f64)| x.0); v.dedup_by_key(|x| x.0); v }
#[derive(Clone, Copy)]
struct P { t: i64, p: i64, v: f64, bm: bool }
fn day(coin: &str, d: i64) -> Option<Vec<P>> { let b = fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))).ok()?; if &b[0..4] != b"TK42" { return None; } let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let step = u64::from_le_bytes(b[80..88].try_into().unwrap()); let (n, ca, qd) = (u(28), u(68), u(76)); let raw = unz(&b[96..96 + ca]); let q = unz(&b[96 + ca..]);
    let mut px = i64::from_le_bytes(raw[0..8].try_into().unwrap()); let g = u64::from_le_bytes(raw[8..16].try_into().unwrap()) as i64; let (mut off, mut i, mut j) = (0u64, 16, 0); let mut o = Vec::with_capacity(n); for _ in 0..n { let z = get(&raw, &mut i); px += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; let w = get(&raw, &mut i); off += w >> 1; let k = get(&q, &mut j) * step; o.push(P { t: d * DAY + off as i64, p: px, v: px as f64 / 1e8 * k as f64 / 10f64.powi(qd as i32), bm: w & 1 == 1 }); } Some(o) }
struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn k(&mut self, m: usize) -> usize { (self.n() >> 11) as usize % m }
}
#[derive(Clone)]
struct L { g: usize, coin: String, sd: f64, send: i64, tin: i64, tout: i64, stop: bool, usd: f64, cl: usize, a: bool, c: bool, big_age: i64, last_big: bool, nbig: f64, tape: Vec<f64>, s1: bool }
type Raw = (usize, String, f64, i64, i64, i64, bool, f64);
fn grid(p: i64) -> usize { match p { 0 => 0, 500 => 1, 250 => 2, _ => 3 } }
fn lots(path: &str) -> Vec<Raw> {
    fs::read_to_string(path).unwrap().lines().skip(1).map(|l| { let f: Vec<&str> = l.split('\t').collect();
        (grid(f[1].parse().unwrap()), f[3].into(), f[6].parse().unwrap(), f[22].parse::<i64>().unwrap() - 4, f[7].parse().unwrap(), f[8].parse().unwrap(), f[9] == "4", f[18].parse().unwrap()) }).collect()
}
// the page's row: move from the stored row before, NaN after a reset
fn moves(m: &[(i64, f64, f64)]) -> Vec<(i64, f64)> {
    let mut o = vec![];
    for (i, x) in m.iter().enumerate() {
        let mv = if i == 0 { f64::NAN } else { let p = m[i - 1]; let v = (x.1 / p.1 - 1.0) * 100.0; let cap = (v.abs() - 3.0).abs() < 0.005; if x.0 - p.0 > 1500 || ((x.1 / x.2 - 1.0).abs() > 0.15 && !cap) { f64::NAN } else { v } };
        o.push((x.0, mv));
    }
    o
}
// age of the last big row known at `at` (-1 none), is the last known row itself big, the number of big rows
fn state(r: &[(i64, f64)], at: i64, sd: f64, known: i64) -> (i64, bool, f64) {
    let k = r.partition_point(|x| x.0 <= at - known); let (mut age, mut n) = (-1, 0.0);
    for x in r[..k].iter().rev().take_while(|x| at - x.0 <= 60_000) { if -sd * x.1 >= 1.0 { if age < 0 { age = at - x.0 } n += 1.0 } }
    (age, r[..k].last().is_some_and(|x| at - x.0 <= 3000 && -sd * x.1 >= 1.0), n)
}
// v is sorted by the exit time; $ and the mean of the grids' drawdowns
fn ev(v: &[L], keep: &dyn Fn(usize) -> bool) -> (f64, f64) {
    let mut u = 0.0; let mut s = [[0.0f64; 3]; 4];
    for (i, l) in v.iter().enumerate() { if keep(i) { u += l.usd; let z = &mut s[l.g]; z[0] += l.usd; z[1] = z[1].max(z[0]); z[2] = z[2].max(z[1] - z[0]) } }
    (u / 4.0, s.iter().map(|z| z[2]).sum::<f64>() / 4.0)
}
fn q(v: &[f64], p: f64) -> f64 { let mut v = v.to_vec(); v.sort_by(f64::total_cmp); if v.is_empty() { f64::NAN } else { v[((v.len() - 1) as f64 * p).round() as usize] } }
fn share(v: &[f64], f: &dyn Fn(f64) -> bool) -> f64 { v.iter().filter(|&&x| f(x)).count() as f64 / v.len() as f64 }
// 3-day blocks drawn together: share of draws in which `keep` beats `base` at an equal drawdown; how much less its drawdown is
fn boot(v: &[L], keep: &[bool], base: &[bool], n: usize, g: &mut R) -> (f64, [f64; 3]) {
    let mut b: Vec<Vec<usize>> = vec![vec![]; 27]; for (i, l) in v.iter().enumerate() { b[((l.tout.div_euclid(DAY) - D0) / 3).clamp(0, 26) as usize].push(i) }
    let (mut w, mut dif) = (0, vec![]);
    for _ in 0..n {
        let mut s = [[[0.0f64; 3]; 4]; 2];
        for _ in 0..27 { for &i in &b[g.k(27)] { let l = &v[i]; for (j, k) in [keep, base].iter().enumerate() { if k[i] { let z = &mut s[j][l.g]; z[0] += l.usd; z[1] = z[1].max(z[0]); z[2] = z[2].max(z[1] - z[0]) } } } }
        let m = |j: usize, k: usize| s[j].iter().map(|z| z[k]).sum::<f64>() / 4.0;
        if m(0, 0) * m(1, 2).max(0.01) > m(1, 0) * m(0, 2).max(0.01) { w += 1 }
        dif.push(m(1, 2) - m(0, 2));
    }
    (f64::from(w) / n as f64, [q(&dif, 0.025), q(&dif, 0.5), q(&dif, 0.975)])
}
// losing days, five worst days, downside deviation of a day, mean fall below the top, worst day
fn steady(v: &[L], keep: &dyn Fn(usize) -> bool) -> [f64; 5] {
    let mut d = vec![vec![0.0f64; 79]; 4]; for (i, l) in v.iter().enumerate() { if keep(i) { d[l.g][(l.tout.div_euclid(DAY) - D0).clamp(0, 78) as usize] += l.usd } }
    let mut o = [0.0; 5];
    for g in &d { let mut s = g.clone(); s.sort_by(f64::total_cmp); o[0] += s.iter().filter(|x| **x < 0.0).sum::<f64>() / 4.0; o[1] += s[..5].iter().sum::<f64>() / 4.0; o[2] += (s.iter().map(|x| x.min(0.0).powi(2)).sum::<f64>() / 79.0).sqrt() / 4.0; let (mut e, mut h, mut a) = (0.0f64, 0.0f64, 0.0); for x in g { e += x; h = h.max(e); a += h - e } o[3] += a / 79.0 / 4.0; o[4] += s[0] / 4.0 }
    o
}
fn blows(size: &[usize], want: usize, g: &mut R) -> Vec<bool> { let mut out = vec![false; size.len()]; let mut k = 0; while k < want { let c = g.k(size.len()); if !out[c] { out[c] = true; k += size[c] } } out }
fn main() {
    let set = std::env::args().nth(1).unwrap(); let mut g = R(88172645463325252);
    let dir = format!("/dev/shm/tk1125-mark-in-live/site/{set}"); let live = lots(&format!("{dir}/3404/f1/lots.tsv"));
    let key = |x: &Raw| (x.0, x.1.clone(), x.2 as i64, x.4); let kept = |c: &str| -> BTreeSet<_> { lots(&format!("{dir}/{c}/f1/lots.tsv")).iter().map(key).collect() }; let (al, cl) = (kept("3611"), kept("3613"));
    let s1: Vec<(usize, String, i64, i64)> = fs::read_to_string(format!("/dev/shm/tk1125-life-flight/lots-4-s1-{}.tsv", if set == "fine" { "fine" } else { "every" })).unwrap_or_default().lines().skip(1).map(|l| { let f: Vec<&str> = l.split('\t').collect(); (grid(f[7].parse().unwrap()), f[0].into(), f[1].parse().unwrap(), f[2].parse().unwrap()) }).collect(); let sk: BTreeSet<_> = s1.iter().cloned().collect();
    // the tape's whole seconds before each send, read coin by coin on 4 threads
    let mut by: BTreeMap<String, BTreeSet<i64>> = BTreeMap::new(); for x in &live { by.entry(x.1.clone()).or_default().insert(x.3); } let jobs: Vec<_> = by.into_iter().collect(); let next = AtomicUsize::new(0); let got = Mutex::new((BTreeMap::<(String, i64), Vec<f64>>::new(), BTreeMap::<String, Vec<(i64, f64)>>::new()));
    std::thread::scope(|sc| { for _ in 0..4 { sc.spawn(|| loop {
        let j = next.fetch_add(1, Ordering::Relaxed); if j >= jobs.len() { break } let (coin, at) = &jobs[j]; let mk = moves(&marks(coin)); let mut have: BTreeMap<i64, Vec<P>> = BTreeMap::new(); let mut o = vec![];
        for &s in at { let d0 = s.div_euclid(DAY); have.retain(|d, _| *d + 1 >= d0); for d in [d0 - 1, d0] { if (d == d0 || s - d0 * DAY < 62_000) && !have.contains_key(&d) { have.insert(d, day(coin, d).unwrap_or_default()); } }
            let last = |u: i64| -> Option<f64> { [d0, d0 - 1].iter().find_map(|d| have.get(d).and_then(|p| { let k = p.partition_point(|y| y.t <= u); (k > 0).then(|| p[k - 1].p as f64) })) };
            let s0 = (s - 250).div_euclid(1000) * 1000; let t: Vec<f64> = (0..61).map(|i| s0 - i * 1000).map(|u| if s - u > 60_000 { f64::NAN } else { match (last(u), last(u - 1000)) { (Some(a), Some(b)) => (a / b - 1.0) * 100.0, _ => f64::NAN } }).collect(); o.push(((coin.clone(), s), t)); }
        let mut z = got.lock().unwrap(); z.0.extend(o); z.1.insert(coin.clone(), mk);
    }); } });
    let (tape, mk) = got.into_inner().unwrap();
    let mut v: Vec<L> = live.iter().map(|x| { let st = state(&mk[&x.1], x.3, x.2, 250); L { g: x.0, coin: x.1.clone(), sd: x.2, send: x.3, tin: x.4, tout: x.5, stop: x.6, usd: x.7, cl: 0, a: !al.contains(&key(x)), c: !cl.contains(&key(x)), big_age: st.0, last_big: st.1, nbig: st.2, tape: tape[&(x.1.clone(), x.3)].iter().map(|m| -x.2 * m).collect(), s1: sk.contains(&(x.0, x.1.clone(), x.2 as i64, x.4)) } }).collect();
    // one blow over the grids: coin, side, fills within 60 s
    v.sort_by(|a, b| (&a.coin, a.sd as i64, a.tin).cmp(&(&b.coin, b.sd as i64, b.tin))); let mut n = 0; for i in 1..v.len() { if v[i].coin != v[i - 1].coin || v[i].sd != v[i - 1].sd || v[i].tin - v[i - 1].tin > 60_000 { n += 1 } v[i].cl = n } let ncl = n + 1; v.sort_by_key(|l| (l.tout, l.tin)); let v = v; let all = vec![true; v.len()];
    let pr = |t: &str, k: &dyn Fn(&L) -> bool| { let z: Vec<&L> = v.iter().filter(|l| k(l)).collect(); let u: f64 = z.iter().map(|l| l.usd).sum(); let m = z.len().max(1) as f64; let dead = |ms: i64| z.iter().filter(|l| l.stop && l.tout - l.tin <= ms).count() as f64; println!("{t}: {:.1} lots, {:.0} $, {:+.2} R a lot, won {:.0} of 100, stopped within 0.1 s {:.1} ({:.0} of 100), 1 s {:.1} ({:.0})", z.len() as f64 / 4.0, u / 4.0, u / 5.0 / m, 100.0 * z.iter().filter(|l| l.usd > 0.0).count() as f64 / m, dead(100) / 4.0, 100.0 * dead(100) / m, dead(1000) / 4.0, 100.0 * dead(1000) / m) };
    let base = ev(&v, &|_| true); let show = |t: &str, k: &dyn Fn(&L) -> bool, g: &mut R| { let kp: Vec<bool> = v.iter().map(k).collect(); let e = ev(&v, &|i| kp[i]); let b = boot(&v, &kp, &all, 2000, g); println!("{t}: {:.1} lots, {:.0} $, drawdown {:.1}, $ at live's drawdown {:.0}; beats live at an equal drawdown in {:.2}; drawdown less by {:.0} [{:.0}; {:.0}]", kp.iter().filter(|x| **x).count() as f64 / 4.0, e.0, e.1, e.0 * base.1 / e.1, b.0, b.1[1], b.1[0], b.1[2]) };
    if std::env::args().nth(2).is_some() { // the second pass: off the fine step, without the hours of live's fall, random within the day and side, the index beside the mark
        let fk: BTreeSet<_> = lots("/dev/shm/tk1125-mark-in-live/site/fine/3404/f1/lots.tsv").iter().map(|x| (x.0, x.1.clone(), x.2 as i64, x.4)).collect();
        let inf: Vec<bool> = v.iter().map(|l| fk.contains(&(l.g, l.coin.clone(), l.sd as i64, l.tin))).collect();
        println!("======== {set}, second pass\nlots also on the fine step {:.1}", inf.iter().filter(|x| **x).count() as f64 / 4.0);
        let ep = |l: &L| { let (d, r) = (l.tin.div_euclid(DAY), l.tin.rem_euclid(DAY)); d == 20_749 && r >= 71_700_000 || d == 20_750 && r <= 5_400_000 }; // 23.10 19:55 - 24.10 01:30
        let mut st: Vec<(i64, i64)> = vec![(0, 0); ncl]; for l in &v { st[l.cl] = (l.tin.div_euclid(DAY), l.sd as i64) }
        let ac: BTreeSet<usize> = v.iter().filter(|l| l.a).map(|l| l.cl).collect();
        let on = |f: &dyn Fn(&L) -> bool| -> Vec<bool> { v.iter().map(f).collect() }; let day_of = |l: &L| l.tout.div_euclid(DAY);
        let subs: Vec<(&str, Vec<bool>)> = vec![("all of the set", all.clone()), ("without 23.10 19:55 - 24.10 01:30", on(&|l| !ep(l))), ("without 24.10", on(&|l| day_of(l) != 20_750)), ("without 23.10 and 24.10", on(&|l| ![20_749, 20_750].contains(&day_of(l)))), ("off the fine step", inf.iter().map(|x| !x).collect())];
        for (t, s) in &subs {
            let n = s.iter().filter(|x| **x).count(); if n < 50 { continue }
            let b = ev(&v, &|i| s[i]); let ka: Vec<bool> = (0..v.len()).map(|i| s[i] && !v[i].a).collect(); let a = ev(&v, &|i| ka[i]); let ta = a.0 * b.1 / a.1;
            let z = boot(&v, &ka, s, 2000, &mut g); let gone = (0..v.len()).filter(|&i| s[i] && v[i].a).count();
            let r = |k: bool| { let o: Vec<f64> = (0..v.len()).filter(|&i| s[i] && v[i].a == k).map(|i| v[i].usd).collect(); o.iter().sum::<f64>() / 5.0 / o.len().max(1) as f64 };
            println!("{t}: live {:.1} lots, {:.0} $, fall {:.1}; A {:.0} $, fall {:.1}, at live's fall {ta:.0}, better in {:.2} of resamples, fall less by {:.0} [{:.0}; {:.0}]; out {:.1} lots of {:+.2} R, kept {:+.2}", n as f64 / 4.0, b.0, b.1, a.0, a.1, z.0, z.1[1], z.1[0], z.1[2], gone as f64 / 4.0, r(true), r(false));
            let mut bl = vec![[0.0f64; 4]; 27];
            for (i, l) in v.iter().enumerate() { if s[i] { let e = &mut bl[((day_of(l) - D0) / 3).clamp(0, 26) as usize]; let o = if l.a { 0 } else { 2 }; e[o] += 1.0; e[o + 1] += l.usd / 5.0 } }
            let y: Vec<f64> = (0..4000).map(|_| { let mut q = [0.0; 4]; for _ in 0..27 { let x = bl[g.k(27)]; for i in 0..4 { q[i] += x[i] } } q[3] / q[2] - q[1] / q[0] }).filter(|x| x.is_finite()).collect();
            println!("   kept less taken out, R a lot, 3-day blocks: {:+.2} [{:+.2}; {:+.2}]", q(&y, 0.5), q(&y, 0.025), q(&y, 0.975));
            // random blows of the same number of lots inside the set; then as many blows in each day and side as A takes
            let mut sz: BTreeMap<usize, usize> = BTreeMap::new(); for i in 0..v.len() { if s[i] { *sz.entry(v[i].cl).or_insert(0) += 1 } } let ids: Vec<usize> = sz.keys().copied().collect();
            let mut strat: BTreeMap<(i64, i64), (Vec<usize>, usize)> = BTreeMap::new(); for &c in &ids { let e = strat.entry(st[c]).or_default(); e.0.push(c); if ac.contains(&c) { e.1 += 1 } }
            { let (sl, sa) = (steady(&v, &|i| s[i]), steady(&v, &|i| ka[i])); let mut nz = vec![]; for _ in 0..3000 { let mut o = vec![false; ncl]; let mut k = 0; while k < gone { let c = ids[g.k(ids.len())]; if !o[c] { o[c] = true; k += sz[&c] } } nz.push(steady(&v, &|i| s[i] && !o[v[i].cl])) }
              for (j, n) in [(0usize, "losing days"), (3, "mean fall below the top")] { let z: Vec<f64> = nz.iter().map(|x| x[j]).collect(); println!("   {n}, $: live {:.1}, A {:.1}, random blows {:.1}, as good as A {:.4}", sl[j], sa[j], q(&z, 0.5), share(&z, &|x| if j == 0 { x >= sa[j] } else { x <= sa[j] })) } }
            for by in [false, true] {
                let mut h = [0usize; 3]; let (mut f, mut us, mut zz) = (vec![], vec![], vec![]);
                for _ in 0..6000 {
                    let mut o = vec![false; ncl];
                    if by { for (c, k) in strat.values() { let mut j = 0; while j < *k { let x = c[g.k(c.len())]; if !o[x] { o[x] = true; j += 1 } } } } else { let mut k = 0; while k < gone { let c = ids[g.k(ids.len())]; if !o[c] { o[c] = true; k += sz[&c] } } }
                    let e = ev(&v, &|i| s[i] && !o[v[i].cl]); let t = e.0 * b.1 / e.1;
                    h[0] += usize::from(e.1 <= a.1); h[1] += usize::from(t >= ta); h[2] += usize::from(e.0 >= a.0); f.push(e.1); us.push(e.0); zz.push((e.1, t));
                }
                let mut best = vec![];
                for k in [10usize, 30] { let mut c = [0usize; 2]; for _ in 0..4000 { let mut m = (f64::MAX, f64::MIN); for _ in 0..k { let x: (f64, f64) = zz[g.k(zz.len())]; m = (m.0.min(x.0), m.1.max(x.1)) } c[0] += usize::from(m.0 <= a.1); c[1] += usize::from(m.1 >= ta) } best.push((c[0] as f64 / 4000.0, c[1] as f64 / 4000.0)) }
                println!("   random blows{}: fall {:.1} [{:.1}; {:.1}], as low {:.4}; $ {:.0}, as many {:.4}; $ at live's fall as many {:.4}; best of 10 / 30: fall as low {:.2} / {:.2}, $ at live's fall as many {:.2} / {:.2}", if by { ", as many in each day and side as A takes" } else { "" }, q(&f, 0.5), q(&f, 0.025), q(&f, 0.975), h[0] as f64 / 6000.0, q(&us, 0.5), h[2] as f64 / 6000.0, h[1] as f64 / 6000.0, best[0].0, best[1].0, best[0].1, best[1].1);
            }
        }
        // one idea: how far the index itself went the stick's way in the 60 s before the send, and the mark's way beyond it
        let raw: BTreeMap<String, Vec<(i64, f64, f64)>> = mk.keys().map(|c| (c.clone(), marks(c))).collect();
        let ix: Vec<(f64, f64)> = v.iter().map(|l| { let m = &raw[&l.coin]; let e = m.partition_point(|x| x.0 <= l.send - 250); let b = m.partition_point(|x| x.0 <= l.send - 60_250); if e == 0 || b >= e { return (f64::NAN, f64::NAN) } let (x, y) = (m[b.saturating_sub(1)], m[e - 1]); (-l.sd * (y.2 / x.2 - 1.0) * 100.0, -l.sd * (y.1 / x.1 - 1.0) * 100.0) }).collect();
        for (t, w) in [("the index's own way in 60 s", 0), ("the mark's way less the index's in 60 s", 1)] {
            let val = |i: usize| if w == 0 { ix[i].0 } else { ix[i].1 - ix[i].0 };
            for (sn, s) in [&subs[0], &subs[4]] {
                let mut o: Vec<usize> = (0..v.len()).filter(|&i| s[i] && val(i).is_finite()).collect(); if o.len() < 50 { continue } o.sort_by(|a, b| val(*a).total_cmp(&val(*b))); print!("{t}, {sn}, thirds:");
                for k in 0..3 { let z = &o[o.len() * k / 3..o.len() * (k + 1) / 3]; let n = z.len() as f64; print!(" {:+.2}..{:+.2} %: {:+.2} R, won {:.0}, dead in 0.1 s {:.0} of 100;", val(z[0]), val(z[z.len() - 1]), z.iter().map(|i| v[*i].usd).sum::<f64>() / 5.0 / n, 100.0 * z.iter().filter(|i| v[**i].usd > 0.0).count() as f64 / n, 100.0 * z.iter().filter(|i| v[**i].stop && v[**i].tout - v[**i].tin <= 100).count() as f64 / n) }
                println!();
            }
        }
        return;
    }
    let tp = |l: &L, thr: f64, w: usize| l.tape[..w].iter().any(|x| *x >= thr); let cnt = |k: &dyn Fn(&L) -> bool| v.iter().filter(|l| k(l)).count();
    println!("======== {set}\n== 0. {:.1} lots a grid, {ncl} blows; the state from the stored rows against the lots A lacks: both {}, only the rows {}, only A {}; the seconds of the tape against the lots C lacks: both {}, only the tape {}, only C {}", v.len() as f64 / 4.0, cnt(&|l| l.a && l.big_age >= 0), cnt(&|l| !l.a && l.big_age >= 0), cnt(&|l| l.a && l.big_age < 0), cnt(&|l| l.c && tp(l, 1.0, 61)), cnt(&|l| !l.c && tp(l, 1.0, 61)), cnt(&|l| l.c && !tp(l, 1.0, 61)));
    show("live", &|_| true, &mut g); show("A", &|l| !l.a, &mut g); show("C", &|l| !l.c, &mut g); pr("A takes out", &|l| l.a); pr("A keeps", &|l| !l.a);
    // 1. the choice
    let gone = cnt(&|l| l.a); let (ua, da) = ev(&v, &|i| !v[i].a); let ta = ua * base.1 / da; let ra = v.iter().filter(|l| l.a).map(|l| l.usd).sum::<f64>() / gone as f64 / 5.0;
    let mut size = vec![0usize; ncl]; for l in &v { size[l.cl] += 1 } let mut cday = vec![0usize; ncl]; { let mut m: BTreeMap<(String, i64), usize> = BTreeMap::new(); for l in &v { let k = m.len(); cday[l.cl] = *m.entry((l.coin.clone(), l.tin.div_euclid(DAY))).or_insert(k) } } let nd = cday.iter().max().unwrap() + 1; let mut ofd = vec![vec![]; nd]; for c in 0..ncl { ofd[cday[c]].push(c) }
    let aclu: BTreeSet<usize> = v.iter().filter(|l| l.a).map(|l| l.cl).collect(); let ad: BTreeSet<usize> = aclu.iter().map(|c| cday[*c]).collect(); println!("== 1. A takes out {} blows of {ncl} on {} coin-days of {nd}; their R a lot {ra:+.3}; drawdown {da:.1}, $ at live's drawdown {ta:.0}", aclu.len(), ad.len());
    let mut nulls: Vec<(&str, Vec<[f64; 3]>)> = vec![];
    for (name, kind) in [("lots, each grid by itself", 0), ("blows, the same in all four grids", 1), ("whole coin-days", 2)] {
        let mut z = vec![];
        for _ in 0..10_000 {
            let mut solo = vec![]; let mut out = vec![];
            if kind == 0 { solo = vec![false; v.len()]; let mut k = 0; while k < gone { let i = g.k(v.len()); if !solo[i] { solo[i] = true; k += 1 } } } else if kind == 1 { out = blows(&size, gone, &mut g) } else { out = vec![false; ncl]; let (mut k, mut t) = (0, 0); while k < gone && t < 5000 { t += 1; let d = g.k(nd); if ofd[d].is_empty() || out[ofd[d][0]] { continue } let s: usize = ofd[d].iter().map(|c| size[*c]).sum(); if k + s > gone + 12 { continue } for c in &ofd[d] { out[*c] = true } k += s } }
            let kp = |i: usize| if kind == 0 { !solo[i] } else { !out[v[i].cl] }; let (u, d) = ev(&v, &kp); let m = (0..v.len()).filter(|&i| !kp(i)).count() as f64; z.push([d, u * base.1 / d, (base.0 - u) * 4.0 / 5.0 / m]);
        }
        let c = |j: usize| z.iter().map(|x| x[j]).collect::<Vec<f64>>(); let (d, t, r) = (c(0), c(1), c(2)); println!("random {name}: drawdown {:.1} [{:.1}; {:.1}], as low as A's {:.4}; $ at live's drawdown {:.0} [{:.0}; {:.0}], as many as A's {:.4}; R a lot taken out as low as A's {:.4}", q(&d, 0.5), q(&d, 0.025), q(&d, 0.975), share(&d, &|x| x <= da), q(&t, 0.5), q(&t, 0.025), q(&t, 0.975), share(&t, &|x| x >= ta), share(&r, &|x| x <= ra)); nulls.push((name, z));
    }
    for (name, z) in &nulls[1..] { for k in [10usize, 30, 150] { let mut b = [vec![], vec![], vec![]]; for _ in 0..4000 { let mut m = [f64::MAX, f64::MIN, f64::MAX]; for _ in 0..k { let x = z[g.k(z.len())]; m[0] = m[0].min(x[0]); m[1] = m[1].max(x[1]); m[2] = m[2].min(x[2]) } for j in 0..3 { b[j].push(m[j]) } } println!("best of {k}, {name}: drawdown {:.1} (as low as A's in {:.2}), $ at live's drawdown {:.0} (as many in {:.2}), R a lot taken out {:+.2} (as low in {:.2})", q(&b[0], 0.5), share(&b[0], &|x| x <= da), q(&b[1], 0.5), share(&b[1], &|x| x >= ta), q(&b[2], 0.5), share(&b[2], &|x| x <= ra)) } }
    for by_dd in [false, true] { let mut sh = vec![]; for _ in 0..100 { let mut best = (f64::MIN, vec![]); for _ in 0..150 { let out = blows(&size, gone, &mut g); let (u, d) = ev(&v, &|i| !out[v[i].cl]); let s = if by_dd { u * base.1 / d } else { u }; if s > best.0 { best = (s, out) } } let kp: Vec<bool> = v.iter().map(|l| !best.1[l.cl]).collect(); sh.push(boot(&v, &kp, &all, 300, &mut g).0) } println!("the best of 150 random cuts by {}: beats live at an equal drawdown in {:.2} [{:.2}; {:.2}] of the resamples; in 0.94 and more in {:.2} of the tries", if by_dd { "$ at live's drawdown" } else { "R a lot taken out" }, q(&sh, 0.5), q(&sh, 0.025), q(&sh, 0.975), share(&sh, &|x| x >= 0.94)) }
    // 2. one episode?
    println!("== 2. live's largest fall by grid"); let tm = |t: i64| format!("{} {:02}:{:02}", date(t.div_euclid(DAY)), t.rem_euclid(DAY) / 3_600_000, t.rem_euclid(3_600_000) / 60_000);
    for gr in 0..4 { for cell in ["live", "A"] { let w: Vec<&L> = v.iter().filter(|l| l.g == gr && (cell == "live" || !l.a)).collect(); let (mut e, mut h, mut hi, mut m, mut fr, mut to) = (0.0f64, 0.0f64, 0usize, 0.0f64, 0usize, 0usize); for (i, l) in w.iter().enumerate() { e += l.usd; if e > h { h = e; hi = i + 1 } if h - e > m { m = h - e; fr = hi; to = i } } let s = &w[fr..=to]; let mut c: BTreeMap<&str, f64> = BTreeMap::new(); for l in s { *c.entry(&l.coin).or_default() += l.usd } let mut c: Vec<_> = c.into_iter().collect(); c.sort_by(|a, b| a.1.total_cmp(&b.1)); println!("grid {gr} {cell}: {m:.1} $, {} .. {}, {} lots, of them out by A {} with {:+.1} $; {:?}", tm(s[0].tin), tm(s[s.len() - 1].tout), s.len(), s.iter().filter(|l| l.a).count(), s.iter().filter(|l| l.a).map(|l| l.usd).sum::<f64>(), c.iter().take(4).map(|x| format!("{} {:.0}", x.0, x.1)).collect::<Vec<_>>()) } }
    let mon = |l: &L| match l.tout.div_euclid(DAY) - D0 { x if x < 31 => 0, x if x < 61 => 1, _ => 2 }; let rl = |k: &dyn Fn(&L) -> bool| { let o: Vec<f64> = v.iter().filter(|l| k(l)).map(|l| l.usd).collect(); (o.len() as f64 / 4.0, o.iter().sum::<f64>() / 5.0 / o.len().max(1) as f64) };
    let part = |t: &str, f: &dyn Fn(&L) -> bool| { let (l, a) = (ev(&v, &|i| f(&v[i])), ev(&v, &|i| f(&v[i]) && !v[i].a)); let (o, k) = (rl(&|l| f(l) && l.a), rl(&|l| f(l) && !l.a)); println!("{t}: live {:.0} $ / fall {:.1}; A {:.0} / {:.1}, at live's fall {:.0}; taken out {:.1} lots of {:+.2} R, kept {:+.2}", l.0, l.1, a.0, a.1, a.0 * l.1 / a.1.max(0.01), o.0, o.1, k.1) };
    for (i, m) in ["October", "November", "December"].iter().enumerate() { part(m, &|l| mon(l) == i) } part("longs", &|l| l.sd > 0.0); part("shorts", &|l| l.sd < 0.0);
    let dt = |l: &L| date(l.tout.div_euclid(DAY)); let sums = |f: &dyn Fn(&L) -> String| { let mut m: BTreeMap<String, f64> = BTreeMap::new(); for l in v.iter().filter(|l| l.a) { *m.entry(f(l)).or_default() += l.usd / 4.0 } let mut z: Vec<(String, f64)> = m.into_iter().collect(); z.sort_by(|a, b| a.1.total_cmp(&b.1)); z }; let (wd, wc) = (sums(&dt), sums(&|l| l.coin.clone())); let f3 = |z: &[(String, f64)]| z.iter().map(|x| format!("{} {:+.0}", x.0, x.1)).collect::<Vec<_>>(); println!("the $ of the lots taken out, lowest days {:?} coins {:?}; highest days {:?} coins {:?}", f3(&wd[..4]), f3(&wc[..4]), f3(&wd[wd.len() - 3..]), f3(&wc[wc.len() - 3..]));
    part(&format!("without the day A saves most on ({})", wd[0].0), &|l| dt(l) != wd[0].0); part("without the three days it saves most on", &|l| !wd[..3].iter().any(|x| x.0 == dt(l))); part(&format!("without the coin A saves most on ({})", wc[0].0), &|l| l.coin != wc[0].0); part("without the three coins", &|l| !wc[..3].iter().any(|x| x.0 == l.coin)); part("without IRYSUSDT", &|l| l.coin != "IRYSUSDT");
    let mut byd: BTreeMap<String, f64> = BTreeMap::new(); for l in &v { *byd.entry(dt(l)).or_default() += l.usd / 4.0 } let mut bd: Vec<(String, f64)> = byd.into_iter().collect(); bd.sort_by(|a, b| a.1.total_cmp(&b.1)); println!("live's worst days {:?}", f3(&bd[..5])); part("without live's worst day", &|l| dt(l) != bd[0].0);
    let (sl, sa, sc) = (steady(&v, &|_| true), steady(&v, &|i| !v[i].a), steady(&v, &|i| !v[i].c)); let mut nz: Vec<[f64; 6]> = vec![]; for _ in 0..4000 { let out = blows(&size, gone, &mut g); let s = steady(&v, &|i| !out[v[i].cl]); nz.push([s[0], s[1], s[2], s[3], s[4], ev(&v, &|i| !out[v[i].cl]).0]) }
    for (j, n) in ["losing days, sum $", "five worst days, sum $", "downside deviation of a day, $", "mean fall below the top, $", "worst day, $"].iter().enumerate() { let z: Vec<f64> = nz.iter().map(|x| x[j]).collect(); let up = j < 2 || j == 4; println!("{n}: live {:.1}, A {:.1}, C {:.1}; random blows of A's number {:.1}, as good as A {:.4}", sl[j], sa[j], sc[j], q(&z, 0.5), share(&z, &|x| if up { x >= sa[j] } else { x <= sa[j] })) }
    { let uc = ev(&v, &|i| !v[i].c).0; for (t, j) in [("losing days", 0usize), ("downside deviation", 2)] { let z: Vec<f64> = nz.iter().map(|x| x[5] / x[j].abs()).collect(); println!("$ for one $ of {t}: live {:.2}, A {:.2}, C {:.2}, random {:.2}, as good as A {:.4}", base.0 / sl[j].abs(), ua / sa[j].abs(), uc / sc[j].abs(), q(&z, 0.5), share(&z, &|x| x >= ua / sa[j].abs())) } }
    // the R of the taken against the kept, by blocks
    { let mut b = vec![[0.0f64; 4]; 27]; for l in &v { let e = &mut b[((l.tout.div_euclid(DAY) - D0) / 3).clamp(0, 26) as usize]; let o = if l.a { 0 } else { 2 }; e[o] += 1.0; e[o + 1] += l.usd / 5.0 } let z: Vec<f64> = (0..4000).map(|_| { let mut s = [0.0; 4]; for _ in 0..27 { let x = b[g.k(27)]; for i in 0..4 { s[i] += x[i] } } s[3] / s[2] - s[1] / s[0] }).collect(); println!("kept less taken out, R a lot, 3-day blocks: {:+.2} [{:+.2}; {:+.2}]", q(&z, 0.5), q(&z, 0.025), q(&z, 0.975)) }
    // 3. A against C
    println!("== 3. the mark against the prints"); pr("both take out", &|l| l.a && l.c); pr("only A", &|l| l.a && !l.c); pr("only C", &|l| !l.a && l.c); pr("neither", &|l| !l.a && !l.c);
    let mx = |l: &L| l.tape.iter().copied().filter(|x| x.is_finite()).fold(-9.0, f64::max); let mut s: Vec<f64> = v.iter().map(mx).collect(); s.sort_by(|a, b| b.total_cmp(a)); let thr = s[gone - 1]; show(&format!("the prints at a border of {thr:.2} % (as many lots as A)"), &|l| mx(l) < thr, &mut g); pr("  taken out", &|l| mx(l) >= thr); pr("  only A", &|l| l.a && mx(l) < thr); pr("  only the border", &|l| !l.a && mx(l) >= thr);
    let w = (1..=61).find(|&w| v.iter().filter(|l| tp(l, 1.0, w)).count() >= gone).unwrap_or(61); show(&format!("the prints, 1 % within the last {w} s"), &|l| !tp(l, 1.0, w), &mut g); pr("  taken out", &|l| tp(l, 1.0, w));
    println!("== 4. how late the row is known"); let k2: Vec<bool> = v.iter().map(|l| state(&mk[&l.coin], l.send, l.sd, 250).0 >= 0).collect(); for kn in [95i64, 250, 500, 1000, 2000] { let k: Vec<bool> = v.iter().map(|l| state(&mk[&l.coin], l.send, l.sd, kn).0 >= 0).collect(); let e = ev(&v, &|i| !k[i]); let f: Vec<f64> = (0..v.len()).filter(|&i| k[i] != k2[i]).map(|i| v[i].usd).collect(); println!("{kn} ms: taken out {:.1}, {:.0} $, drawdown {:.1}, at live's {:.0}; other than at 250 ms {:.1} lots, {:+.1} $", k.iter().filter(|x| **x).count() as f64 / 4.0, e.0, e.1, e.0 * base.1 / e.1, f.len() as f64 / 4.0, f.iter().sum::<f64>() / 4.0) }
    println!("== 6. in the flying stick"); pr("live", &|_| true); pr("last known row itself big (the wave runs)", &|l| l.a && l.last_big); pr("a big row, then a smaller one", &|l| l.a && !l.last_big); pr("one big row", &|l| l.a && l.nbig == 1.0); pr("two and more", &|l| l.a && l.nbig >= 2.0); pr("the big row up to 2 s old", &|l| l.a && l.big_age <= 2000); pr("2 - 10 s", &|l| l.a && l.big_age > 2000 && l.big_age <= 10_000); pr("10 - 60 s", &|l| l.a && l.big_age > 10_000); show("only the running wave out", &|l| !(l.a && l.last_big), &mut g);
    println!("== 7. beside the order's life of 1 s: its lots {:.1}, found among live's {:.1}", s1.len() as f64 / 4.0, cnt(&|l| l.s1) as f64 / 4.0); pr("out by both", &|l| l.a && !l.s1); pr("only by A", &|l| l.a && l.s1); pr("only by the life", &|l| !l.a && !l.s1); pr("in both", &|l| !l.a && l.s1); show("the life of 1 s", &|l| l.s1, &mut g); show("the life and A", &|l| l.s1 && !l.a, &mut g); let (s, b): (Vec<bool>, Vec<bool>) = (v.iter().map(|l| l.s1).collect(), v.iter().map(|l| l.s1 && !l.a).collect()); let z = boot(&v, &b, &s, 2000, &mut g); println!("both against the life of 1 s alone at an equal drawdown: better in {:.2}; drawdown less by {:.1} [{:.1}; {:.1}]", z.0, z.1[1], z.1[0], z.1[2]);
}
