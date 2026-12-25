// Verifier of H-570: own reader of the seen pairs and of the control jumps, Binance's public aggTrades. usage: seen pairs.tsv dir | seen control.tsv dir control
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

// our entry on side sg from s: the worst own-side print of the second from the first one
fn enter(v: &[P], s: i64, sg: f64) -> Option<usize> { let k = (v.partition_point(|x| x.0 < s)..v.len()).find(|&k| v[k].3 == (sg < 0.0))?; let mut b = k; for j in k..v.len() { if v[j].0 > v[k].0 + 1000 { break; } if v[j].3 == (sg < 0.0) && sg * (v[j].1 - v[b].1) > 0.0 { b = j; } } Some(b) }
fn pay(v: &[P], b: usize, sg: f64, up: f64, dn: f64) -> (char, f64) { let (t0, p0) = (v[b].0, v[b].1); let mut l = p0; for x in &v[b + 1..] { if x.0 > t0 + 3_600_000 { break; } let w = sg * (x.1 / p0 - 1.0); if w >= up - 1e-12 { return ('U', up * 100.0 - 0.1); } if w <= -dn + 1e-12 { let q = v[v.partition_point(|y| y.0 < x.0 + 100)..].iter().find(|y| y.3 == (sg > 0.0)).map_or(x.1, |y| y.1); return ('D', sg * (q / p0 - 1.0) * 100.0 - 0.1); } l = x.1; } ('N', sg * (l / p0 - 1.0) * 100.0 - 0.1) }
fn at(v: &[P], t: i64) -> f64 { v[v.partition_point(|x| x.0 <= t).max(1) - 1].1 }
fn row(v: &[P], h: i64, s: i64, sg: f64) -> String { let Some(b) = enter(v, h + s * 1000, sg) else { return "noentry".into() }; let w = |m: i64| sg * (at(v, h + s * 1000 + m * 60_000) / v[b].1 - 1.0) * 100.0; let mut o = format!("{s}\t{:+.2}\t{:+.2}\t{:+.2}\t{:+.2}", sg * (v[b].1 / at(v, h - 1) - 1.0) * 100.0, w(5), w(15), w(60)); for (u, d) in [(0.03, 0.015), (0.05, 0.05), (0.10, 0.05), (0.10, 0.10)] { let z = pay(v, b, sg, u, d); o += &format!("\t{}:{:+.2}", z.0, z.1); } o }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let ctl = a.len() > 3;
    let mut g: Vec<Vec<Vec<String>>> = Vec::new();
    for l in std::fs::read_to_string(&a[1]).unwrap().lines() { let c: Vec<String> = l.split('\t').map(String::from).collect(); if !ctl && g.last().is_some_and(|x| x[0][0] == c[0] && x[0][2] == c[2]) { g.last_mut().unwrap().push(c) } else { g.push(vec![c]) } }
    let (n, out) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|s| { for _ in 0..3 { s.spawn(|| loop { let i = n.fetch_add(1, Ordering::Relaxed); let Some(r) = g.get(i) else { break }; let x = if ctl { control(&r[0], &a[2]) } else { post(r, &a[2]) }; out.lock().unwrap().push((i, x)); }); } });
    let mut o = out.into_inner().unwrap(); o.sort(); for x in o { print!("{}", x.1); }
}
fn post(r: &[Vec<String>], dir: &str) -> String {
    let st: i64 = r[0][0].parse().unwrap(); let t: Vec<Option<Vec<P>>> = r.iter().map(|c| load(&format!("{}USDT", c[1]), st - 600_000, st + 7_600_000, dir)).collect();
    let h = t.iter().flatten().filter_map(|v| { let k = v.partition_point(|x| x.0 < st); if k == 0 { return None; } let p = v[k - 1].1; v[k..].iter().take_while(|x| x.0 < st + 60_000).find(|x| (x.1 / p - 1.0).abs() >= 0.01 - 1e-12).map(|x| x.0) }).min();
    let mut o = String::new(); for (c, v) in r.iter().zip(&t) { let hd = format!("{}\t{}\t{}", c[0], c[2], c[1]); let (Some(v), Some(h)) = (v, h) else { o += &format!("{hd}\tout\n"); continue }; let p = at(v, h - 1); let f = v.iter().filter(|x| x.0 >= h && x.0 <= h + 1000).map(|x| x.1 / p - 1.0).max_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.0); let sg = f.signum(); for s in [5, 30, 60, 300] { o += &format!("{hd}\t{}\t{:+.2}\t{}\n", h - st, f * 100.0, row(v, h, s, sg)); } } o
}
// c: coin, clock stamp of the notice, the day (ms of its midnight)
fn control(c: &[String], dir: &str) -> String {
    let (st, d): (i64, i64) = (c[1].parse().unwrap(), c[2].parse().unwrap()); let from = d + st.rem_euclid(86_400_000) - 1_800_000; let to = from + 3_600_000; let hd = format!("{}\t{}", c[0], day(d));
    let Some(v) = load(&format!("{}USDT", c[0]), from - 600_000, to + 3_700_000, dir) else { return format!("{hd}\tnofile\n") };
    let mut b = 0; for x in &v { while v[b].0 <= x.0 - 1000 { b += 1; } if b == 0 || x.0 < from { continue; } if x.0 >= to { break; } let w = (x.1 / v[b - 1].1 - 1.0) * 100.0; if w.abs() >= 1.0 - 1e-9 { return format!("{hd}\t{}\t{:+.2}\t{}\n", x.0, w, row(&v, x.0, 30, w.signum())); } } String::new()
}
