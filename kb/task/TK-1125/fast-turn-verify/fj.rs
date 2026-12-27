// TK-1125 verifier, February - July: the live cell rebuilt from the raw prints of the tick store - blow, bounce, send, flight, fill, stop,
// MACD exit, the one-clock stop - then held against the stored lots. No crate of the project; no key string read.
// rustc --edition 2021 -O fj.rs -C link-arg=-l:libzstd.so.1
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};
extern "C" { fn ZSTD_decompress(d: *mut u8, dc: usize, s: *const u8, sc: usize) -> usize; }
const DAY: i64 = 86_400_000; const FEB1: i64 = 20_485; const JUL31: i64 = 20_665;
/// 1 February - 31 July and 1 October - 18 December 2026, no other day is opened
fn study(d: i64) -> bool { (FEB1..=JUL31).contains(&d) || (20_727..=20_805).contains(&d) }
const O: &str = "/data/tk1125/newdays/2026-02-01_2026-07-31";
const GRID: [(i64, i64); 4] = [(0, 125), (250, 187), (500, 0), (750, 62)];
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
/// the widest step 1 / 2 / 5 x 10^k that 90 % of a day's prints (every 32nd) stand on (a few prints of a day stand off the grid), 0 = no file; nothing of the day is kept
fn price_step(coin: &str, d: i64) -> i64 {
    if !study(d) { return 0 } let Ok(b) = std::fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))) else { return 0 };
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let a = unz(&b[96..96 + u(68)], u(64)); let (mut px, k) = (i64::from_le_bytes(a[0..8].try_into().unwrap()), i64::from_le_bytes(a[8..16].try_into().unwrap()));
    let s: Vec<i64> = (0..9).flat_map(|e| [1, 2, 5].map(|m| m * 10i64.pow(e))).collect(); let mut on = vec![0usize; s.len()]; let mut i = 16; for n in 0..u(28) { let z = vi(&a, &mut i); px += ((z >> 1) as i64 ^ -((z & 1) as i64)) * k; vi(&a, &mut i); if n % 32 != 0 { continue } for (o, w) in on.iter_mut().zip(&s) { *o += usize::from(px % w == 0); } }
    s.iter().zip(&on).rev().find(|(_, &o)| o as f64 >= 0.9 * u(28).div_ceil(32) as f64).map_or(1, |x| *x.0)
}
struct T { h: HashMap<String, usize>, r: Vec<Vec<String>> }
impl T {
    fn rd(f: &str) -> T { let s = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{f} {e}")); let mut l = s.lines(); let h = l.next().unwrap().split('\t').enumerate().map(|(i, x)| (x.to_string(), i)).collect(); T { h, r: l.map(|x| x.split('\t').map(String::from).collect()).collect() } }
    fn g<'a>(&self, r: &'a [String], c: &str) -> &'a str { &r[*self.h.get(c).unwrap_or_else(|| panic!("no column {c}"))] }
    fn f(&self, r: &[String], c: &str) -> f64 { self.g(r, c).parse().unwrap_or(f64::NAN) } fn i(&self, r: &[String], c: &str) -> i64 { self.f(r, c) as i64 }
}
fn e8(x: f64) -> i64 { (x * 1e8).round() as i64 }
fn par<X: Send, Y: Send>(v: Vec<X>, n: usize, f: impl Fn(X) -> Y + Sync) -> Vec<Y> { let it: Vec<Mutex<Option<X>>> = v.into_iter().map(|x| Mutex::new(Some(x))).collect(); let at = AtomicUsize::new(0); let out: Vec<Mutex<Option<Y>>> = it.iter().map(|_| Mutex::new(None)).collect(); std::thread::scope(|s| { for _ in 0..n { s.spawn(|| loop { let i = at.fetch_add(1, Relaxed); if i >= it.len() { break } let x = it[i].lock().unwrap().take().unwrap(); *out[i].lock().unwrap() = Some(f(x)); }); } }); out.into_iter().map(|x| x.into_inner().unwrap().unwrap()).collect() }

/// first bar end after print `k0` at which the colour rule leaves: the histogram (fast, slow, sig) crosses to the side `sd`, then the first weaker bar
fn colour(x: &[P], k0: usize, sd: f64, off: i64, per: (f64, f64, f64)) -> i64 {
    let bar = |t: i64| (t - off).div_euclid(250); let b0 = bar(x[k0].t); let warm = 40 * per.1.max(per.2) as i64;
    let mut b = (b0 - warm).max(bar(x[0].t)); let mut i = x.partition_point(|p| bar(p.t) < b); if i > 0 { i -= 1; }
    let mut c = x[i].p as f64 / 1e8; let (mut ef, mut es, mut eg) = (0.0, 0.0, 0.0); let mut first = true; let (mut h1, mut armed) = (0.0f64, false);
    let k = |n: f64| 2.0 / (n + 1.0); let last = bar(x[x.len() - 1].t);
    while b <= last {
        while i < x.len() && bar(x[i].t) <= b { c = x[i].p as f64 / 1e8; i += 1; }
        if first { ef = c; es = c; first = false; } else { ef += k(per.0) * (c - ef); es += k(per.1) * (c - es); }
        let m = ef - es; eg += k(per.2) * (m - eg); let h = sd * (m - eg);
        if b > b0 && armed && h < h1 { return (b + 1) * 250 + off; }
        if b >= b0 && h > 0.0 && h1 <= 0.0 { armed = true; }
        h1 = h; b += 1;
    }
    i64::MAX
}
#[derive(Clone, Debug)] struct Lot { cell: i64, coin: String, sd: i64, grid: i64, blow: i64, send: i64, arr: i64, bounce: i64, first: i64, raw: i64, tin: i64, pin: i64, r: f64, size: f64, trig: i64, tout: i64, pout: i64, stop: bool, tout1: i64, pout1: i64, stop1: bool, nrej: u32, m1s: f64, kept: bool }
/// the first print at or after `at` by the exit's own aggressor
fn leave(x: &[P], at: i64, from: usize, sd: f64) -> Option<usize> { let s = x.partition_point(|p| p.t < at).max(from); (s..x.len()).find(|&k| x[k].bm == (sd > 0.0)) }
/// cell, flight ms, the order's life (none = the wave)
type Cell = (i64, i64, Option<i64>);
const LIVE: [Cell; 1] = [(3404, 4, None)];
const FLIGHTS: [Cell; 9] = [(3402, 2, None), (3404, 4, None), (3405, 5, None), (3406, 6, None), (3408, 8, None), (4404, 4, Some(1000)), (4405, 5, Some(1000)), (4406, 6, Some(1000)), (4408, 8, Some(1000))];
fn replay(cells: &[Cell], coin: &str, x: &[P], lo: i64, hi: i64, tick: i64, out: &mut Vec<Lot>, blows: &mut Vec<(i64, i64)>) {
    let n = x.len(); if n < 2 { return }
    for sd in [1.0f64, -1.0] {
        let s = sd as i64; let beyond = |a: i64, b: i64| 2 * s * (a - b) > tick; // b strictly beyond a
        let (mut j, mut quiet) = (0usize, i64::MIN / 2);
        for i in 0..n {
            while j + 1 < n && x[j + 1].t <= x[i].t - 1000 { j += 1; }
            if x[j].t > x[i].t - 1000 { continue }
            if sd * (x[i].p as f64 / x[j].p as f64 - 1.0) > -0.05 { continue }
            if x[i].t - quiet <= 60_000 { continue }
            quiet = x[i].t; if x[i].t < lo || x[i].t >= hi { continue }
            blows.push((x[i].t, s));
            for &(cell, fl, clock) in cells { for (g, off) in GRID {
                let wave = |a: usize| clock.map_or_else(|| colour(x, a.max(i), sd, off, (6.0, 52.0, 21.0)), |l| x[i].t + l).saturating_add(fl);
                let (mut ext, mut ke) = (x[j].p, i); let mut k = j; let mut bounced = false; let (mut tb, mut fb, mut rb, mut own) = (0i64, 0i64, 0i64, 0i64); let mut life: Option<i64> = None;
                // sent: (send, arrival, price, prints read)
                let mut sent: Option<(i64, i64, i64, usize)> = None; let mut rest = false; let mut last = 0i64; let mut known: Option<i64> = None; let mut nrej = 0;
                let fill = 'o: loop {
                    if k >= n { break None } let (t, p) = (x[k].t, x[k].p);
                    loop {
                        match sent {
                            Some((_, arr, pr, _)) if !rest && t > arr => {
                                if arr > *life.get_or_insert_with(|| wave(ke)) { break 'o None }
                                if !beyond(pr, last) { rest = true; } else { nrej += 1; sent = None; known = Some(arr + fl); life = None; }
                            }
                            None if bounced && known.is_some_and(|a| t > a) => { let a = known.unwrap(); if a > *life.get_or_insert_with(|| wave(ke)) { break 'o None } own = tb; sent = Some((a, a + fl, ext, k)); rest = false; known = None; last = x[k - 1].p; }
                            _ => break,
                        }
                    }
                    if k > i && (clock.is_some() || t > ((x[ke].t - off).div_euclid(250) + 1) * 250 + off) && t > *life.get_or_insert_with(|| wave(ke)) { break None }
                    if let Some((_, arr, pr, _)) = sent { if t <= arr { last = p; } if rest && beyond(pr, p) && x[k].bm == (sd > 0.0) { break Some(k) } }
                    if beyond(ext, p) { ext = p; ke = k; bounced = false; if k > i && sent.is_none() { life = None; } }
                    else if k > i && sd * (p as f64 / ext as f64 - 1.0) >= 0.02 {
                        if rb == 0 { rb = t; }
                        // the whole ms: no new extreme in it, its last print still 2 % back
                        let mut m = k; let mut ok = true; while m < n && x[m].t == t { ok &= !beyond(ext, x[m].p); m += 1; }
                        if ok && sd * (x[m - 1].p as f64 / ext as f64 - 1.0) >= 0.02 { if !bounced { tb = t; } if fb == 0 { fb = t; } bounced = true; if sent.is_none() && known.is_none_or(|a| t > a) { own = tb; sent = Some((t, t + fl, ext, k + 1)); rest = false; known = None; last = p; } }
                    }
                    k += 1;
                };
                let Some(kf) = fill else { continue }; let (send, arr, pr, read) = sent.unwrap();
                let mut q = 0usize; let mut m1 = 0f64; for a in j..read { while q + 1 < n && x[q + 1].t <= x[a].t - 1000 { q += 1; } if x[q].t <= x[a].t - 1000 { m1 = m1.max(-sd * (x[a].p as f64 / x[q].p as f64 - 1.0)); } }
                let r = (((sent.unwrap().2 as f64 - x[j].p as f64) / x[j].p as f64).abs() * 25.0).clamp(0.3, 5.0) / 100.0; let pin = pr as f64 / 1e8; let stop = pin * (1.0 - sd * r);
                let took: f64 = x[x.partition_point(|p| p.t < x[kf].t)..].iter().take_while(|p| p.t < x[kf].t + 1000).filter(|p| p.bm == (sd > 0.0) && s * (pr - p.p) >= 0).map(|p| p.p as f64 / 1e8 * p.q).sum();
                let size = (5.0 / (r + 4.9e-4)).min(500.0).min(took);
                let e = colour(x, kf, sd, off, (12.0, 104.0, 42.0)); let hit = |p: &P| sd * (p.p as f64 / 1e8) <= sd * stop + stop * 1e-12;
                let ks = (kf + 1..n).find(|&a| hit(&x[a])); let kc = if e == i64::MAX { None } else { leave(x, e + fl, kf + 1, sd) };
                let go = |news: i64| -> Option<(usize, bool, i64)> {
                    let st = ks.and_then(|a| leave(x, (x[a].t + fl).max(x[kf].t + news), a, sd).map(|m| (m, x[a].t)));
                    match (st, kc) { (Some((m, tr)), Some(c)) if m <= c || tr < e => Some((m, true, tr)), (_, Some(c)) => Some((c, false, e)), (Some((m, tr)), None) => Some((m, true, tr)), _ => None }
                };
                let (Some((a, sa, tr)), Some((b, sb, _))) = (go(0), go(2 * fl)) else { continue };
                out.push(Lot { cell, coin: coin.into(), sd: s, grid: g, blow: x[i].t, send, arr, bounce: own, first: fb, raw: rb, tin: x[kf].t, pin: pr, r, size, trig: tr, tout: x[a].t, pout: x[a].p - 2 * s * tick, stop: sa, tout1: x[b].t, pout1: x[b].p - 2 * s * tick, stop1: sb, nrej, m1s: m1, kept: true });
            } }
        }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let what = a[1].as_str();
    match what {
        "prints" => { // coin from to: every print
            let (f, t): (i64, i64) = (a[3].parse().unwrap(), a[4].parse().unwrap()); let mut d = f.div_euclid(DAY); while d <= t.div_euclid(DAY) { for p in tape(&a[2], d) { if p.t >= f && p.t <= t { println!("{}\t{}\t{}\t{}", p.t, p.p as f64 / 1e8, p.q, if p.bm { "sell" } else { "buy" }); } } d += 1; }
        }
        "lots" => { // rebuild on every coin-day with an order row of cell 1504
            let mut days: BTreeMap<(String, i64), ()> = BTreeMap::new(); let mut want: HashMap<(String, i64, i64), u32> = HashMap::new();
            for (g, _) in GRID { let t = T::rd(&format!("{O}/run/p{g}/blow-orders.tsv")); for r in &t.r { if t.g(r, "cell") != "1504" { continue } let (c, b) = (t.g(r, "coin").to_string(), t.i(r, "t_blow_ms")); days.insert((c.clone(), b.div_euclid(DAY)), ()); if g == 0 { *want.entry((c, b, t.f(r, "sd") as i64)).or_default() += 1; } } }
            let steps: HashMap<(String, i64), i64> = { let mut m = HashMap::new(); for q in 2..=7 { for l in std::fs::read_to_string(format!("{O}/ctx-db/2026-0{q}/tk.tsv")).unwrap().lines() { let v: Vec<&str> = l.split('\t').collect(); if v.len() >= 3 { if let (Ok(d), Ok(p)) = (v[1].parse(), v[2].parse::<f64>()) { m.insert((v[0].to_string(), d), e8(p)); } } } } m };
            let th: usize = a[2].parse().unwrap(); if let Some(o) = a.get(4) { days.retain(|k, _| o.split(',').any(|c| c == k.0)); }
            let res = par(days.into_keys().collect(), th, |(c, d): (String, i64)| {
                let mut x = tape(&c, d - 1); x.retain(|p| p.t >= d * DAY - 3 * 3_600_000); let today = tape(&c, d); let mut g = 0i64; for w in today.windows(2) { let mut u = (w[1].p - w[0].p).abs(); while u != 0 { (g, u) = (u, g % u); } } let _ = &steps;
                x.extend(today); x.extend(tape(&c, d + 1).into_iter().take_while(|p| p.t < (d + 1) * DAY + 3 * 3_600_000)); let (mut o, mut b) = (vec![], vec![]); replay(&LIVE, &c, &x, d * DAY, (d + 1) * DAY, g, &mut o, &mut b); (c, b, o)
            });
            let mut s = String::from("coin\tsd\tgrid\tblow\tsend\ttin\tpin\tr\tsize\ttrig\ttout\tpout\tstop\ttout1\tpout1\tstop1\tnrej\tm1s\n"); let (mut mine, mut both) = (0u32, 0u32);
            for (c, b, o) in &res { for (t, sd) in b { mine += 1; if want.contains_key(&(c.clone(), *t, *sd)) { both += 1; } } for l in o { let f = |p: i64| p as f64 / 1e8; let _ = writeln!(s, "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.6}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.6}", l.coin, l.sd, l.grid, l.blow, l.send, l.tin, f(l.pin), l.r, l.size, l.trig, l.tout, f(l.pout), l.stop, l.tout1, f(l.pout1), l.stop1, l.nrej, l.m1s); debug_assert!(l.kept); } }
            std::fs::write(&a[3], s).unwrap(); println!("blows mine {mine}, stored {}, in both {both}", want.len());
        }
        "turns" => { // <dir> <stored cell with every blow> <cells: page:flight,..> <threads> <out>: the lots of a range with the times of the turn
            let o = a[2].as_str(); let cells: Vec<Cell> = a[4].split(',').map(|c| { let (p, f) = c.split_once(':').unwrap(); (p.parse().unwrap(), f.parse().unwrap(), None) }).collect();
            let mut days: BTreeMap<(String, i64), (i64, i64)> = BTreeMap::new(); for (g, _) in GRID { let t = T::rd(&format!("{o}/run/p{g}/blow-orders.tsv")); for r in &t.r { if t.g(r, "cell") == a[3] { let b = t.i(r, "t_blow_ms"); let e = days.entry((t.g(r, "coin").into(), b.div_euclid(DAY))).or_insert((b, b)); *e = (e.0.min(b), e.1.max(b)); } } }
            days.retain(|k, _| study(k.1)); let mut steps: HashMap<(String, i64), i64> = HashMap::new(); for m in std::fs::read_dir(format!("{o}/ctx-db")).unwrap() { if let Ok(s) = std::fs::read_to_string(m.unwrap().path().join("ticks.tsv")) { for l in s.lines() { let v: Vec<&str> = l.split('\t').collect(); steps.insert((v[0].into(), v[1].parse().unwrap()), e8(v[2].parse().unwrap())); } } }
            let res = par(days.into_iter().collect(), a[5].parse().unwrap(), |((c, d), (b0, b1)): ((String, i64), (i64, i64))| { let mut x: Vec<P> = if b0 < d * DAY + 1_800_000 { let y = tape(&c, d - 1); y[y.partition_point(|p| p.t < d * DAY - 1_800_000)..].to_vec() } else { vec![] }; { let y = tape(&c, d); let f = y.partition_point(|p| p.t < b0 - 1_800_000); let l = y.partition_point(|p| p.t < b1 + 4 * 3_600_000); x.extend_from_slice(&y[f..l]); } if b1 > (d + 1) * DAY - 4 * 3_600_000 { x.extend(tape(&c, d + 1).into_iter().take_while(|p| p.t < (d + 1) * DAY + 3 * 3_600_000)); }
                let (mut o, mut b) = (vec![], vec![]); replay(&cells, &c, &x, d * DAY, (d + 1) * DAY, steps[&(c.clone(), d)], &mut o, &mut b); o });
            let mut s = String::from("cell\tgrid\tcoin\tsd\ttin\tpin\tsize\tblow\tbounce\tfirst\traw\tsend\tarr\ttout\tnrej\n"); for l in res.iter().flatten() { let _ = writeln!(s, "{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", l.cell, l.grid, l.coin, l.sd, l.tin, l.pin as f64 / 1e8, l.size, l.blow, l.bounce, l.first, l.raw, l.send, l.arr, l.tout1, l.nrej); } std::fs::write(&a[6], s).unwrap(); println!("coin-days {}, lots {}", res.len(), res.iter().map(Vec::len).sum::<usize>());
        }
        "steps" => { // <dump of sum>: the step of the day before by the raw prices against the one the look used, and the fine mark by both and by the same day's step
            let t = T::rd(&a[2]); let mut by: BTreeMap<(String, i64), Vec<usize>> = BTreeMap::new(); for (i, r) in t.r.iter().enumerate() { by.entry((t.g(r, "coin").into(), t.i(r, "blow").div_euclid(DAY))).or_default().push(i); }
            let n = by.len();
            let r = par(by.into_iter().collect(), 2, |((c, d), v): ((String, i64), Vec<usize>)| { let y = price_step(&c, d - 1); let z = price_step(&c, d); v.into_iter().map(|i| { let r = &t.r[i]; let pin = t.f(r, "pin") * 1e8; let f = t.i(r, "fine") == 1; let m = |s: i64| (s as f64 / pin) < 1e-4; (y == 0, f, if y > 0 { m(y) } else { m(z) }, m(z), t.f(r, "usd") / 4.0, format!("{c} day {} step before {y} same day {z}", d - FEB1)) }).collect::<Vec<_>>() });
            let v: Vec<_> = r.into_iter().flatten().collect(); println!("coin-days {n}, rows {}, no day before in the files read {}", v.len(), v.iter().filter(|x| x.0).count()); let mut names: BTreeMap<String, u32> = BTreeMap::new();
            let (mut a1, mut b1) = ((0, 0f64), (0, 0f64)); for x in &v { if x.1 != x.2 { a1.0 += 1; a1.1 += x.4; *names.entry(x.5.clone()).or_default() += 1; } if x.1 != x.3 { b1.0 += 1; b1.1 += x.4; } } println!("fine mark not that of my day-before step: {a1:?}; not that of the same day's step: {b1:?}; {names:?}");
        }
        _ => panic!("what"),
    }
}
