// Verifier of H-576: own reader of Binance's public 1-minute candles and aggTrades (checksum asked); nothing of the project's crates.
// usage: tv tiers.tsv dir > looks   reads rows of the open half, of 1 April and the seen days; never a day of the closed half
use std::{collections::{BTreeMap, BTreeSet}, process::Command, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
const DAY: i64 = 86_400_000; const H: i64 = 3_600_000;
fn day(d: i64) -> String { let z = d + 719468; let era = z.div_euclid(146097); let doe = z.rem_euclid(146097); let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), m, doy - (153 * mp + 2) / 5 + 1) }
fn get(path: &str, dir: &str) -> Option<String> {
    let u = format!("https://data.binance.vision/data/futures/um/daily/{path}"); let l = format!("{dir}/{}", path.rsplit('/').next().unwrap());
    let curl = |u: &str| Command::new("curl").args(["-sf", "--retry", "3", "--max-time", "90", u]).output().ok().filter(|o| o.status.success()).map(|o| o.stdout);
    if !std::path::Path::new(&l).exists() { let z = curl(&u)?; std::fs::write(&l, z).unwrap(); let want = String::from_utf8(curl(&format!("{u}.CHECKSUM")).expect("no checksum")).unwrap(); let have = String::from_utf8(Command::new("sha256sum").arg(&l).output().unwrap().stdout).unwrap(); assert_eq!(want[..64], have[..64], "{l}"); }
    Some(String::from_utf8(Command::new("unzip").args(["-p", &l]).output().unwrap().stdout).unwrap())
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let txt = std::fs::read_to_string(&a[1]).unwrap();
    let rows: Vec<Vec<&str>> = txt.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    let closed: BTreeSet<i64> = rows.iter().filter(|r| r[0] == "closed").map(|r| r[4].parse::<i64>().unwrap().div_euclid(DAY)).collect();
    let rows: Vec<_> = rows.into_iter().filter(|r| r[0] != "closed").collect(); let (n, out) = (AtomicUsize::new(0), Mutex::new(BTreeMap::new()));
    std::thread::scope(|sc| { for _ in 0..4 { sc.spawn(|| loop { let i = n.fetch_add(1, Ordering::Relaxed); let Some(r) = rows.get(i) else { break }; let t0: i64 = r[4].parse().unwrap(); let mut s = String::new();
        for off in [0i64, -1, -7, 1] { let t = t0 + off * DAY; let (f, e) = (t - H, t + 3 * H); let ds: Vec<i64> = (f.div_euclid(DAY)..=(e - 1).div_euclid(DAY)).collect();
            let head = format!("{}\t{}\t{}\t{}\t{}\t{off}", r[0], r[1], r[6], r[3], r[8]);
            if ds.iter().any(|d| closed.contains(d)) { s += &format!("{head}\tCLOSED\n"); continue }
            let mut c: Vec<(i64, [f64; 4])> = vec![]; let mut miss = false;
            for d in &ds { match get(&format!("klines/{0}/1m/{0}-1m-{1}.zip", r[6], day(*d)), &a[2]) { None => miss = true, Some(x) => for l in x.lines() { let q: Vec<&str> = l.split(',').collect(); if let Ok(u) = q[0].parse::<i64>() { if u >= f && u < e { c.push((u, [1, 2, 3, 4].map(|k| q[k].parse().unwrap()))) } } } } }
            let base = c.iter().find(|x| x.0 == t); if miss || base.is_none() { s += &format!("{head}\tNOFILE\n"); continue } let base = base.unwrap().1[0];
            let hit: Vec<i64> = c.iter().filter(|x| x.1[1] / x.1[2] - 1.0 >= 0.05 - 1e-12).map(|x| (x.0 - t) / 60_000).collect(); let hour = hit.iter().any(|m| (0..60).contains(m));
            let top = c.iter().filter(|x| x.0 >= t && x.0 < t + H).map(|x| (x.1[1] / x.1[2] - 1.0) * 100.0).fold(0.0, f64::max);
            let w = |m: i64| c.iter().find(|x| x.0 == t + (m - 1) * 60_000).map_or(f64::NAN, |x| (x.1[3] / base - 1.0) * 100.0);
            let (mut sh, mut sw) = (false, false);
            if !hit.is_empty() { let mut p: Vec<(i64, f64)> = vec![]; for d in &ds { if let Some(x) = get(&format!("aggTrades/{0}/{0}-aggTrades-{1}.zip", r[6], day(*d)), &a[2]) { for l in x.lines() { let q: Vec<&str> = l.split(',').collect(); if let Ok(u) = q[5].parse::<i64>() { if u >= f && u < e { p.push((u, q[1].parse().unwrap())) } } } } }
                let mut j = 0; for i in 0..p.len() { while p[i].0 - p[j].0 > 1000 { j += 1 } let (lo, hi) = p[j..=i].iter().fold((f64::MAX, 0.0f64), |m, q| (m.0.min(q.1), m.1.max(q.1))); if p[i].1 >= lo * 1.05 * (1.0 - 1e-12) || p[i].1 <= hi * 0.95 * (1.0 + 1e-12) { sw = true; sh |= p[i].0 >= t && p[i].0 < t + H } } }
            s += &format!("{head}\t{}\t{}\t{}\t{}\t{top:.2}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{}\n", hour as u8, !hit.is_empty() as u8, sh as u8, sw as u8, w(5), w(15), w(60), w(180), hit.iter().map(|m| m.to_string()).collect::<Vec<_>>().join(",")); }
        out.lock().unwrap().insert(i, s); }); } });
    println!("half\tid\tsymbol\tt\tclass\toff\thour\twin\tsec_hour\tsec_win\ttop\tway5\tway15\tway60\tway180\tminutes"); for s in out.into_inner().unwrap().values() { print!("{s}") }
}
