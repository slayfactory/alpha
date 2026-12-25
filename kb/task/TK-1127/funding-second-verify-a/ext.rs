// TK-1127 H-577, verifier, read A: own reading of rates, premium index and prints. Cap 2 % for every coin. For every coin-stamp of the half named with |paid| or |predicted| >= 0.1 %
// the prints of T - 61 s .. T + 130 s go to one file; the analysis (ana.rs) reads that file. None of 2025.
use std::{collections::{BTreeMap, HashMap}, env, fs, io::{Read, Write}, process::{Command, Stdio}, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
const D: i64 = 86_400_000; const D0: i64 = 20_727; const H: i64 = 3_600_000;
const OPEN: [i64; 14] = [1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27];
fn open(d: i64) -> bool { (D0..=20_805).contains(&d) && OPEN.contains(&((d - D0) / 3 + 1)) }
const SHUT: [i64; 13] = [4, 7, 9, 13, 14, 15, 16, 18, 19, 20, 22, 24, 25]; // as the page writes them
fn shut(d: i64) -> bool { (D0..=20_805).contains(&d) && SHUT.contains(&((d - D0) / 3 + 1)) }
fn date(d: i64) -> String { let z = d + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097); let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", yoe + era * 400 + i64::from(m <= 2)) }
fn pipe(cmd: &str, args: &[&str], b: &[u8]) -> Vec<u8> { let mut c = Command::new(cmd).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap(); let mut i = c.stdin.take().unwrap(); let mut o = vec![]; std::thread::scope(|s| { s.spawn(move || { let _ = i.write_all(b); }); c.stdout.take().unwrap().read_to_end(&mut o).unwrap(); }); c.wait().unwrap(); o }
#[derive(Clone, Copy)] struct P { t: i64, p: i64, v: f64, sell: bool }
fn day(coin: &str, d: i64) -> Option<Vec<P>> {
    let b = fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))).ok()?; assert_eq!(&b[0..4], b"TK42");
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let qs = u64::from_le_bytes(b[80..88].try_into().unwrap()); let (n, ca, fl, qd) = (u(28), u(68), u(72), u(76)); if fl & 7 != 0 { eprintln!("flags {fl} {coin} {d}") }
    let a = pipe("zstd", &["-dcq"], &b[96..96 + ca]); let q = pipe("zstd", &["-dcq"], &b[96 + ca..]);
    let mut i = 16; let mut j = 0; let get = |r: &[u8], i: &mut usize| { let (mut v, mut s) = (0u64, 0); loop { let c = r[*i]; *i += 1; v |= u64::from(c & 127) << s; if c < 128 { return v } s += 7 } };
    let mut p = i64::from_le_bytes(a[0..8].try_into().unwrap()); let g = i64::from_le_bytes(a[8..16].try_into().unwrap()); let mut t = d * D; let mut o = Vec::with_capacity(n);
    for _ in 0..n { let z = get(&a, &mut i); let w = get(&a, &mut i); p += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; t += (w >> 1) as i64; let k = get(&q, &mut j) * qs; o.push(P { t, p, v: p as f64 / 1e8 * k as f64 / 10f64.powi(qd as i32), sell: w & 1 == 1 }) } Some(o)
}
fn gcd(a: i64, b: i64) -> i64 { let (mut a, mut b) = (a.abs(), b.abs()); while b != 0 { (a, b) = (b, a % b) } a }
fn field(s: &str, key: &str) -> Option<f64> { let k = format!("\"{key}\":"); let i = s.find(&k)? + k.len(); s[i..].trim_start_matches([' ', '"']).split(['"', ',', '}']).next()?.parse().ok() }
struct St { t: i64, h: i64, pred: f64, raw: f64, paid: f64 }
fn main() {
    let dir = env::args().nth(1).unwrap(); let half = env::args().nth(2).unwrap(); let want = move |d: i64| if half == "shut" { shut(d) } else { open(d) }; for d in D0..=20_805 { assert!(open(d) != shut(d)) } let src = "/dev/shm/tk1127-fundsec";
    let mut rates: BTreeMap<String, BTreeMap<i64, f64>> = BTreeMap::new(); for l in fs::read_to_string(format!("{src}/rates-all.tsv")).unwrap().lines() { let f: Vec<&str> = l.split('\t').collect(); let t: i64 = f[1].parse().unwrap(); rates.entry(f[0].into()).or_default().insert((t + 500) / 1000 * 1000, f[2].parse().unwrap()); }
    let js = fs::read_to_string(format!("{src}/exchangeInfo.json")).unwrap(); let ticks: HashMap<String, i64> = js.split("\"symbol\"").skip(1).filter_map(|x| { let name = x.trim_start_matches([':', ' ', '"']).split('"').next()?.to_string(); Some((name, (field(x, "tickSize")? * 1e8).round() as i64)) }).collect();
    eprintln!("coins {} ticks {}", rates.len(), ticks.len());
    let coins: Vec<_> = rates.iter().filter(|c| c.0 != "LYNUSDT").collect(); let next = AtomicUsize::new(0); let out = Mutex::new((Vec::<(String, i64, Vec<u8>)>::new(), Vec::<String>::new(), [0usize; 6]));
    std::thread::scope(|s| { for _ in 0..3 { { let want = &want; let (coins, next, out, rates, ticks) = (&coins, &next, &out, &rates, &ticks); let _ = rates; s.spawn(move || loop { let j = next.fetch_add(1, Ordering::Relaxed); if j >= coins.len() { break } let (c, st) = coins[j];
        let ts: Vec<i64> = st.keys().copied().collect(); let mut prem: BTreeMap<i64, f64> = BTreeMap::new(); let mut any = false; let mut lists: BTreeMap<i64, Vec<St>> = BTreeMap::new(); let mut cnt = [0usize; 6];
        for tag in ["2026-10".to_string(), "2026-11".into()].into_iter().chain((1..=18).map(|d| format!("2026-12-{d:02}"))) { let z = format!("{src}/prem/{c}-1m-{tag}.zip"); if fs::metadata(&z).is_err() { continue } any = true; let b = Command::new("unzip").args(["-p", &z]).output().unwrap().stdout; for l in String::from_utf8(b).unwrap().lines() { let mut f = l.split(','); let Some(Ok(t)) = f.next().map(str::parse::<i64>) else { continue }; if let Some(Ok(v)) = f.nth(3).map(str::parse::<f64>) { prem.insert(t, v); } } }
        if !any { cnt[0] += 1 }
        for (i, &t) in ts.iter().enumerate() { if !want(t.div_euclid(D)) { continue } let paid = st[&t]; let gap = if i > 0 { t - ts[i - 1] } else if i + 1 < ts.len() { ts[i + 1] - t } else { 8 * H }; let h = match (gap as f64 / H as f64).round() as i64 { x if x <= 1 => 1, 2 => 2, 3..=5 => 4, _ => 8 };
            let v: Vec<f64> = prem.range(t - h * H..t - 60_000).map(|x| *x.1).collect(); let (mut raw, mut pred) = (f64::NAN, f64::NAN);
            if v.len() as f64 >= 0.9 * (h * 60 - 1) as f64 { let (mut a, mut w) = (0.0, 0.0); for (k, x) in v.iter().enumerate() { let q = if h == 1 { 1.0 } else { (k + 1) as f64 }; a += q * x; w += q } let a = a / w; raw = (a + (0.0001 - a).clamp(-0.0005, 0.0005)) * h as f64 / 8.0; pred = raw.clamp(-0.02, 0.02) }
            if paid.abs() >= 0.001 || pred.abs() >= 0.001 || raw.abs() >= 0.001 { cnt[1] += 1; lists.entry(t.div_euclid(D)).or_default().push(St { t, h, pred, raw, paid }) } }
        let mut rows = Vec::new(); let mut miss = Vec::new();
        for (d, l) in lists { let Some(x) = day(c, d) else { cnt[2] += l.len(); for s in &l { miss.push(format!("{c}\t{}\tno day\t{:.6}\t{:.6}", s.t, s.pred, s.paid)) } continue }; let mut pre = Vec::new(); if l.iter().any(|s| s.t % D == 0) { if let Some(y) = day(c, d - 1) { pre = y.into_iter().filter(|p| p.t >= d * D - 61_000).collect() } }
            for s in &l { let k = x.partition_point(|p| p.t < s.t - 10); let head = &x[..k.min(200_000)]; let mut g = 0; if let Some(f) = head.first() { for p in head { g = gcd(g, p.p - f.p); if g == 1 { break } } } let step = if k < 2000 { ticks.get(c).copied().unwrap_or(g.max(1)) } else { g.max(1) };
                let mut w: Vec<P> = pre.iter().filter(|p| s.t % D == 0 && p.t < d * D).copied().collect(); w.extend(x.iter().filter(|p| p.t >= s.t - 61_000 && p.t <= s.t + 130_000)); 
                let mut b = Vec::with_capacity(w.len() * 25 + 100); b.extend((s.h).to_le_bytes()); for v in [s.pred, s.raw, s.paid] { b.extend(v.to_le_bytes()) } b.extend(step.to_le_bytes()); b.extend((k as i64).to_le_bytes()); b.extend((w.len() as i64).to_le_bytes()); for p in &w { b.extend(p.t.to_le_bytes()); b.extend(p.p.to_le_bytes()); b.extend(p.v.to_le_bytes()); b.push(p.sell as u8) } rows.push((c.clone(), s.t, b)) } }
        let mut o = out.lock().unwrap(); o.0.extend(rows); o.1.extend(miss); for i in 0..6 { o.2[i] += cnt[i] } }); } } });
    let (mut rows, mut miss, cnt) = out.into_inner().unwrap(); rows.sort_by(|a, b| (a.1, &a.0).cmp(&(b.1, &b.0))); miss.sort(); let mut f = std::io::BufWriter::new(fs::File::create(format!("{dir}/win.bin")).unwrap());
    for (c, t, b) in &rows { f.write_all(&[c.len() as u8]).unwrap(); f.write_all(c.as_bytes()).unwrap(); f.write_all(&t.to_le_bytes()).unwrap(); f.write_all(b).unwrap() } fs::write(format!("{dir}/miss.tsv"), miss.join("\n")).unwrap(); println!("rows {} missing {} counts {cnt:?}", rows.len(), miss.len());
}
