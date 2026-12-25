// Verifier of H-569: own reader of Binance's public aggTrades (futures, daily zips, checksum asked), nothing of the project's crates.
// usage: own in.tsv dir days_back   (in: coin contract stamp_ms kind; days_back 0 = the notice, 7 = the same clock a week before, h from mine.tsv)
use std::process::Command;
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};
type P = (i64, f64, f64, bool);
fn day(ms: i64) -> String {
    let z = ms.div_euclid(86_400_000) + 719468; let era = z.div_euclid(146097); let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), m, d)
}
fn load(sym: &str, from: i64, to: i64, dir: &str) -> Option<Vec<P>> {
    let mut v: Vec<P> = Vec::new(); let mut d = from.div_euclid(86_400_000);
    while d * 86_400_000 <= to {
        let f = format!("{sym}-aggTrades-{}.zip", day(d * 86_400_000)); let u = format!("https://data.binance.vision/data/futures/um/daily/aggTrades/{sym}/{f}"); let l = format!("{dir}/{f}");
        let get = |u: &str| Command::new("curl").args(["-sf", "--retry", "2", "--max-time", "80", u]).output().ok().filter(|o| o.status.success()).map(|o| o.stdout);
        let (body, sum) = (get(&u)?, get(&format!("{u}.CHECKSUM"))?); std::fs::write(&l, &body).unwrap();
        let mine = Command::new("sha256sum").arg(&l).output().unwrap().stdout; if mine[..64] != sum[..64] { panic!("checksum {f}"); }
        let o = Command::new("unzip").args(["-p", &l]).output().unwrap().stdout; std::fs::remove_file(&l).unwrap();
        for x in String::from_utf8(o).unwrap().lines() { let c: Vec<&str> = x.split(',').collect(); let Ok(t) = c[5].parse::<i64>() else { continue }; if t >= from && t <= to { v.push((t, c[1].parse().unwrap(), c[2].parse().unwrap(), c[6].starts_with(['t', 'T']))); } }
        d += 1;
    }
    v.sort_by_key(|x| x.0); Some(v)
}
// a buyer's entry at `s`: the worst price a buyer paid within 1 s of the first buyer's print, or that print's own price
fn enter(v: &[P], s: i64, worst: bool) -> Option<(usize, i64)> {
    let k = (v.partition_point(|x| x.0 < s)..v.len()).find(|&k| !v[k].3)?; let mut b = k;
    if worst { for j in k..v.len() { if v[j].0 > v[k].0 + 1000 { break; } if !v[j].3 && v[j].1 > v[b].1 { b = j; } } }
    Some((b, v[k].0 - s))
}
fn pay(v: &[P], b: usize, up: f64, dn: f64) -> (&'static str, f64, i64) {
    let (t0, p0) = (v[b].0, v[b].1); let mut l = p0;
    for x in &v[b + 1..] {
        if x.0 > t0 + 3_600_000 { break; }
        if x.1 >= p0 * (1.0 + up) * (1.0 - 1e-12) { return ("far", up * 100.0 - 0.1, x.0 - t0); }
        if x.1 <= p0 * (1.0 - dn) * (1.0 + 1e-12) { let j = (v.partition_point(|y| y.0 < x.0 + 100)..v.len()).find(|&j| v[j].3).unwrap(); return ("near", (v[j].1 / p0 - 1.0) * 100.0 - 0.1, x.0 - t0); }
        l = x.1;
    }
    ("neither", (l / p0 - 1.0) * 100.0 - 0.1, 3_600_000)
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let back: i64 = a[3].parse().unwrap();
    let rows: Vec<Vec<String>> = std::fs::read_to_string(&a[1]).unwrap().lines().map(|l| l.split('\t').map(String::from).collect()).collect();
    let hs: std::collections::HashMap<String, i64> = if back == 0 { Default::default() } else { std::fs::read_to_string(&a[4]).unwrap().lines().filter_map(|l| { let c: Vec<&str> = l.split('\t').collect(); Some((format!("{}{}", c[0], c[1]), c[3].parse().ok()?)) }).collect() };
    let (n, out) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|s| { for _ in 0..3 { s.spawn(|| loop { let i = n.fetch_add(1, Ordering::Relaxed); let Some(r) = rows.get(i) else { break }; let x = one(r, &a[2], back, &hs); out.lock().unwrap().push((i, x)); }); } });
    let mut o = out.into_inner().unwrap(); o.sort(); println!("contract\tstamp\tkind\th\tjump\tprints\tback\tmoved\tmoved10\te30_wait\te30\tend30\tnet30\tms30\tfirst30\tway60_30\te5\tend5\tnet5\tfirst5\tlim5\tlim30\tway60_5\tway1_30\tfor30\tag30\tseen30\tshort30\tshort5"); for x in o { println!("{}", x.1); }
}
fn one(r: &[String], dir: &str, back: i64, hs: &std::collections::HashMap<String, i64>) -> String {
    let (sym, st) = (&r[1], r[2].parse::<i64>().unwrap() - back * 86_400_000); let hd = format!("{sym}\t{}\t{}", r[2], r[3]);
    let Some(v) = load(sym, st - 700_000, st + 3_900_000, dir) else { return format!("{hd}\tnofile") };
    let at = |t: i64| v[v.partition_point(|x| x.0 <= t).max(1) - 1].1;
    let (h, mut o);
    if back == 0 {
        let k0 = v.partition_point(|x| x.0 < st); if k0 == 0 { return format!("{hd}\tnotape"); } let p = v[k0 - 1].1;
        let Some(k) = (k0..v.len()).take_while(|&k| v[k].0 < st + 120_000).find(|&k| (v[k].1 / p - 1.0).abs() >= 0.01 - 1e-12) else { return format!("{hd}\tnoh") };
        h = v[k].0; let q = v[v.partition_point(|x| x.0 < h) - 1].1; let s: Vec<&P> = v.iter().filter(|x| x.0 >= h && x.0 <= h + 1000).collect();
        let far = s.iter().map(|x| x.1 / q - 1.0).max_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap(); let hi = s.iter().map(|x| x.1).fold(0.0, f64::max);
        let b1 = at(st - 120_001); let mv = v.iter().any(|x| x.0 >= st - 120_000 && x.0 < st && (x.1 / b1 - 1.0).abs() >= 0.01);
        let w: Vec<f64> = v.iter().filter(|x| x.0 >= st - 600_000 && x.0 < st).map(|x| x.1).collect(); let rg = w.iter().copied().fold(0.0, f64::max) / w.iter().copied().fold(f64::MAX, f64::min);
        o = format!("{hd}\t{}\t{:+.2}\t{}\t{:.3}\t{mv}\t{:.2}", h - st, far * 100.0, s.len(), (hi - s[s.len() - 1].1) / q * 100.0, (rg - 1.0) * 100.0);
    } else { let Some(x) = hs.get(&format!("{sym}{}", r[2])) else { return format!("{hd}\tnoh") }; h = st + x; if v.is_empty() { return format!("{hd}\tnotape"); } o = format!("{hd}\t{x}\t0\t0\t0\t-\t0"); }
    let Some((b, w)) = enter(&v, h + 30_000, true) else { return format!("{hd}\tnoentry") }; let e = pay(&v, b, 0.10, 0.05); let f = enter(&v, h + 30_000, false).unwrap(); let ff = pay(&v, f.0, 0.10, 0.05);
    let w60 = |b: usize| (at(v[b].0 + 3_600_000) / v[b].1 - 1.0) * 100.0; let (p0, t0) = (v[b].1, v[b].0);
    o += &format!("\t{w}\t{}\t{}\t{:+.2}\t{}\t{:+.2}\t{:+.2}", p0, e.0, e.1, e.2, ff.1, w60(b));
    let (c, _) = enter(&v, h + 5000, true).unwrap(); let g = pay(&v, c, 0.10, 0.05); let gf = pay(&v, enter(&v, h + 5000, false).unwrap().0, 0.10, 0.05);
    let lim = |s: i64| { let (b, w) = enter(&v, s, true).unwrap(); w > 250 && v[b].1 / at(s) - 1.0 >= 0.025 - 1e-12 };
    let (mx, mn) = v.iter().filter(|x| x.0 > t0 && x.0 <= t0 + 3_600_000).fold((p0, p0), |a, x| (a.0.max(x.1), a.1.min(x.1)));
    // sold: the worst price a seller got within 1 s of the first seller's print; - 10 before + 5, bought back at a buyer's print
    let short = |s: i64| { let k = (v.partition_point(|x| x.0 < s)..v.len()).find(|&k| v[k].3).unwrap(); let mut b = k; for j in k..v.len() { if v[j].0 > v[k].0 + 1000 { break; } if v[j].3 && v[j].1 < v[b].1 { b = j; } } let (t0, p0) = (v[b].0, v[b].1); let mut l = p0;
        for x in &v[b + 1..] { if x.0 > t0 + 3_600_000 { break; } if x.1 <= p0 * 0.90 * (1.0 + 1e-12) { return 9.9; } if x.1 >= p0 * 1.05 * (1.0 - 1e-12) { let j = (v.partition_point(|y| y.0 < x.0 + 100)..v.len()).find(|&j| !v[j].3).unwrap(); return (1.0 - v[j].1 / p0) * 100.0 - 0.1; } l = x.1; } (1.0 - l / p0) * 100.0 - 0.1 };
    o + &format!("\t{}\t{}\t{:+.2}\t{:+.2}\t{}\t{}\t{:+.2}\t{:+.2}\t{:+.2}\t{:+.2}\t{}\t{:+.2}\t{:+.2}", v[c].1, g.0, g.1, gf.1, lim(h + 5000), lim(h + 30_000), w60(c), (at(t0 + 60_000) / p0 - 1.0) * 100.0, (mx / p0 - 1.0) * 100.0, (mn / p0 - 1.0) * 100.0, at(h + 30_000), short(h + 30_000), short(h + 5000))
}
