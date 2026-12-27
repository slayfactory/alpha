// TK-1125 verifier: (1) `shift` - the vendor book's clock against the trades by month; (2) `exit` - every exit price of the look against the raw
// prints of its second and a walk of the full price levels of the stored book. rustc --edition 2021 -O ex.rs -C link-arg=-l:libzstd.so.1
include!("com.rs");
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
/// whole order of `coins` through the levels: (price, age, best, enough)
fn walk(k: &Bk, t: i64, long: bool, coins: f64) -> Option<(f64, i64, f64, bool)> { if !k.cover.iter().any(|c| c.0 <= t && t <= c.1) { return None } let mut out = None; run(k, t, t, |at, b, a| { let mut left = coins; let mut paid = 0.0; let mut best = f64::NAN; let mut far = f64::NAN;
        let mut step = |x: &u64, q: &u64| { let p = (x * k.tick) as f64 / k.pu; if best.is_nan() { best = p; } if left > 0.0 { let g = left.min((q * k.lot) as f64 / k.qu); left -= g; paid += g * p; far = p; } };
        if long { b.iter().rev().for_each(|(x, q)| step(x, q)); } else { a.iter().for_each(|(x, q)| step(x, q)); } if best.is_finite() { let miss = left > 1e-9 * coins; if miss { paid += left * far; } out = Some((paid / coins, t - at, best, !miss)); } }); out }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let th = 3;
    if a[1] == "shift" { // store, files a month at most
        const D: [i64; 27] = [-1000, -250, -100, -50, -30, -20, -10, -5, -2, 0, 1, 2, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 60, 70, 100, 250, 1000]; let max: usize = a[3].parse().unwrap(); let mut by: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for c in std::fs::read_dir(&a[2]).unwrap() { let c = c.unwrap().file_name().into_string().unwrap(); for f in std::fs::read_dir(format!("{}/{c}", a[2])).unwrap() { let f = f.unwrap().file_name().into_string().unwrap(); if f.ends_with(".bk") { by.entry(f[..7].into()).or_default().push((c.clone(), f)); } } }
        println!("month\tfiles\tprints\tms between messages (quarter, half, 3 quarters)\t{}", D.iter().map(|d| d.to_string()).collect::<Vec<_>>().join("\t"));
        for (m, mut v) in by { v.sort(); let st = v.len().div_ceil(max); let v: Vec<_> = v.into_iter().step_by(st).collect(); let nf = v.len();
            let r = par(v, th, |(c, f)| { let mut hit = ([[0u64; 2]; 27], Vec::<i64>::new()); let Some(k) = bk(&format!("{}/{c}/{f}", a[2])) else { return hit }; let Some(&(w0, _)) = k.cover.first() else { return hit }; let x = tape(&c, w0.div_euclid(DAY));
                for &(lo, hi) in &k.cover { let mut st: Vec<(i64, u64, u64)> = vec![]; run(&k, lo, hi, |t, b, s| if let (Some(b), Some(s)) = (b.keys().next_back(), s.keys().next()) { st.push((t, *b, *s)); }); if st.len() < 5 { continue } hit.1.extend(st.windows(2).map(|w| w[1].0 - w[0].0).filter(|&g| g > 0));
                    let (u, w) = (x.partition_point(|p| p.t < lo + 1002), x.partition_point(|p| p.t <= hi - 1002)); let pr = &x[u..w.max(u)]; let mut prev = 0; for p in pr { if p.t == prev { continue } prev = p.t; let px = (p.p as f64 / 1e8 * k.pu / k.tick as f64).round() as u64;
                        for (i, d) in D.iter().enumerate() { let q = st.partition_point(|s| s.0 < p.t + d); if q == 0 { continue } let s = st[q - 1]; hit.0[i][1] += 1; hit.0[i][0] += u64::from(px == if p.bm { s.1 } else { s.2 }); } } } hit });
            let mut s = [[0u64; 2]; 27]; let mut gaps = vec![]; for (h, g) in r { gaps.extend(g); for i in 0..27 { s[i][0] += h[i][0]; s[i][1] += h[i][1]; } } gaps.sort(); let q = |x: usize| gaps[gaps.len() * x / 4]; println!("{m}\t{nf}\t{}\t{}/{}/{}\t{}", s[9][1], q(1), q(2), q(3), s.iter().map(|x| format!("{:.1}", 100.0 * x[0] as f64 / x[1].max(1) as f64)).collect::<Vec<_>>().join("\t")); }
        return;
    }
    if a[1] == "book" { // <file> <from> <to>: the first levels of both sides after every message
        let k = bk(&a[2]).unwrap(); run(&k, a[3].parse().unwrap(), a[4].parse().unwrap(), |t, b, s| { let f = |x: (&u64, &u64)| format!("{}x{:.0}", (x.0 * k.tick) as f64 / k.pu, (x.1 * k.lot) as f64 / k.qu); println!("{t}\tbids {} ({} levels)\tasks {} ({} levels)", b.iter().rev().take(4).map(f).collect::<Vec<_>>().join(" "), b.len(), s.iter().take(6).map(f).collect::<Vec<_>>().join(" "), s.len()); }); return;
    }
    if a[1] == "arrive" { // <lots-mine.tsv> <dump of sum> <store>: the order's own ms of arrival in place of the next print of its side
        let m = T::rd(&a[2]); let t = T::rd(&a[3]); let mut arr: HashMap<(String, String, String, String), (i64, bool)> = HashMap::new(); for r in &m.r { let st = m.g(r, "stop1") == "true"; let tr = m.i(r, "trig") + 4; arr.insert((m.g(r, "grid").into(), m.g(r, "coin").into(), m.g(r, "sd").into(), m.g(r, "tin").into()), (if st { tr.max(m.i(r, "tin") + 8) } else { tr }, st)); }
        let rows: Vec<&Vec<String>> = t.r.iter().filter(|r| t.g(r, "dep") == "1").collect(); let res = par(rows, th, |r| { let k = (t.g(r, "grid").to_string(), t.g(r, "coin").to_string(), t.g(r, "sd").to_string(), t.g(r, "tin").to_string()); let Some(&(at, st)) = arr.get(&k) else { return None }; let o = t.i(r, "tout"); let (sd, pin, size) = (t.f(r, "sd"), t.f(r, "pin"), t.f(r, "size")); let w = bk(&format!("{}/{}/{}.bk", a[4], k.1, hour(o))).and_then(|b| walk(&b, at, sd > 0.0, size / pin)); let own = t.f(r, "own_px"); Some((st, o - at, w.filter(|_| own.is_finite()).map(|w| sd * (w.0 - own) / pin * size), t.f(r, "usd"))) });
        for st in [true, false] { let v: Vec<_> = res.iter().flatten().filter(|x| x.0 == st).collect(); let mut w: Vec<i64> = v.iter().map(|x| x.1).collect(); w.sort(); let q = |p: usize| w[(w.len() - 1) * p / 100]; let b: Vec<f64> = v.iter().filter_map(|x| x.2).collect(); println!("{}: rows {}, wait from the arrival to the print, ms: half {} 90 {} 99 {} longest {}; with a book at the arrival {}: its whole walk less the price used, $ a grid {:.1} (worse {:.1} on {}, better {:.1})", if st { "stop" } else { "colour" }, v.len(), q(50), q(90), q(99), q(100), b.len(), b.iter().sum::<f64>() / 4.0, b.iter().filter(|x| **x < 0.0).sum::<f64>() / 4.0, b.iter().filter(|x| **x < 0.0).count(), b.iter().filter(|x| **x > 0.0).sum::<f64>() / 4.0); }
        println!("lots without a pair {}", res.iter().filter(|x| x.is_none()).count()); return;
    }
    // exit <dump of sum> <store> <out>
    let t = T::rd(&a[2]); let mut by: BTreeMap<(String, i64), Vec<usize>> = BTreeMap::new(); for (i, r) in t.r.iter().enumerate() { by.entry((t.g(r, "coin").into(), t.i(r, "tout").div_euclid(DAY))).or_default().push(i); }
    let res = par(by.into_iter().collect(), th, |((c, d), v): ((String, i64), Vec<usize>)| { let x = tape(&c, d); v.into_iter().map(|i| { let r = &t.r[i]; let (sd, o, own) = (t.i(r, "sd"), t.i(r, "tout"), t.f(r, "own_px")); let coins = t.f(r, "size") / t.f(r, "pin");
        let near = |a: i64, b: i64, side: bool| { let q = &x[x.partition_point(|p| p.t < a)..x.partition_point(|p| p.t <= b)]; let it = q.iter().filter(|p| !side || p.bm == (sd > 0)).map(|p| p.p as f64 / 1e8); it.fold((f64::INFINITY, f64::NEG_INFINITY), |m, p| (m.0.min(p), m.1.max(p))) };
        let (sec, ms, aft) = (near(o - 500, o + 500, false), near(o, o, true), near(o, o + 1000, true)); let b = bk(&format!("{}/{c}/{}.bk", a[3], hour(o))); let w = b.as_ref().and_then(|k| walk(k, o, sd > 0, coins)); let w = w.map_or("-\t-\t-\t-".to_string(), |w| format!("{}\t{}\t{}\t{}", w.0, w.1, w.2, u8::from(w.3)));
        (i, format!("{}\t{}\t{own}\t{}\t{}\t{}\t{}\t{}\t{}\t{w}", r[..5].join("\t"), r[5..].join("\t"), sec.0, sec.1, ms.0, ms.1, aft.0, aft.1)) }).collect::<Vec<_>>() });
    let mut l: Vec<(usize, String)> = res.into_iter().flatten().collect(); l.sort(); let mut h: Vec<(&String, usize)> = t.h.iter().map(|(k, v)| (k, *v)).collect(); h.sort_by_key(|x| x.1);
    let mut s = format!("{}\town\tlo\thi\tmslo\tmshi\talo\tahi\tlev_px\tlev_age\tlev_best\tlev_all\n", h.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join("\t")); for (_, x) in l { s.push_str(&x); s.push('\n'); } std::fs::write(&a[4], s).unwrap();
}
