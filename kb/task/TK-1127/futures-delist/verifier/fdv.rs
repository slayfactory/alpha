// Verifier of H-575: own reader of Binance's public futures aggTrades and funding (checksum asked); nothing of the project's crates.
// usage: fdv pairs.tsv dir   (stamp_ms coin settle_ms|- ); prints one row a pair: hearing, the jump's first seconds, noise before, the short
use std::{collections::BTreeMap, process::Command, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
type P = (i64, f64, bool); // time, price, a sell hit the bid
const DAY: i64 = 86_400_000;
fn day(ms: i64) -> String {
    let z = ms.div_euclid(DAY) + 719468; let era = z.div_euclid(146097); let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), m, d)
}
fn get(path: &str, dir: &str) -> String {
    let f = path.rsplit('/').next().unwrap(); let l = format!("{dir}/{f}"); let u = format!("https://data.binance.vision/data/futures/um/{path}");
    let curl = |u: &str| Command::new("curl").args(["-sf", "--retry", "3", "--max-time", "90", u]).output().ok().filter(|o| o.status.success()).map(|o| o.stdout);
    if !std::path::Path::new(&l).exists() {
        let z = curl(&u).unwrap_or_else(|| panic!("no file {f}")); std::fs::write(&l, z).unwrap();
        let want = String::from_utf8(curl(&format!("{u}.CHECKSUM")).expect("no checksum")).unwrap();
        let have = String::from_utf8(Command::new("sha256sum").arg(&l).output().unwrap().stdout).unwrap(); assert_eq!(want[..64], have[..64], "{f}");
    }
    String::from_utf8(Command::new("unzip").args(["-p", &l]).output().unwrap().stdout).unwrap()
}
fn load(c: &str, a: i64, b: i64, dir: &str) -> Vec<P> {
    let mut v = vec![]; let mut d = a.div_euclid(DAY);
    while d * DAY <= b { for l in get(&format!("daily/aggTrades/{c}USDT/{c}USDT-aggTrades-{}.zip", day(d * DAY)), dir).lines() {
        let f: Vec<&str> = l.split(',').collect(); let (Ok(t), Ok(p)) = (f[5].parse::<i64>(), f[1].parse::<f64>()) else { continue }; if t >= a && t <= b { v.push((t, p, f[6].eq_ignore_ascii_case("true"))) } } d += 1 }
    v
}
fn last(x: &[P], at: i64) -> Option<P> { x[..x.partition_point(|q| q.0 < at)].last().copied() } // the last print strictly before
fn away(x: &[P], from: i64, to: i64) -> Option<(i64, f64)> { let p0 = last(x, from)?.1; x[x.partition_point(|q| q.0 < from)..].iter().take_while(|q| q.0 < to).map(|q| (q.0, (q.1 / p0 - 1.0) * 100.0)).find(|q| q.1.abs() >= 1.0 - 1e-9) }
// short: worst bid-side print of the second from the first one after `s`; stop at 5, target at 10, end
fn short(x: &[P], s: i64, end_max: i64, f: &[(i64, f64)], up: f64, dn: f64, slip: f64) -> Option<(i64, f64, char, f64, i64, f64, f64)> {
    let i = (x.partition_point(|q| q.0 < s)..x.len()).find(|&i| x[i].2)?; if x[i].0 > s + 60_000 { return None }
    let mut e = i; for k in i..x.len() { if x[k].0 > x[i].0 + 1000 { break } if x[k].2 && x[k].1 < x[e].1 { e = k } }
    let p = x[e].1; let end = (x[e].0 + 3_600_000).min(end_max); let (mut why, mut pct, mut out, mut l) = ('N', 0.0, x[e].0, x[e]);
    for k in e + 1..x.len() { let q = x[k]; if q.0 > end { break }
        if q.1 <= p * (1.0 - up / 100.0) * (1.0 + 1e-12) { why = 'U'; pct = up; out = q.0; break }
        if q.1 >= p * (1.0 + dn / 100.0) * (1.0 - 1e-12) { why = 'D'; let o = x[k..].iter().find(|r| r.0 >= q.0 + 100 && !r.2).unwrap_or(&q); pct = (1.0 - o.1 / p) * 100.0; out = o.0; break } l = q }
    if why == 'N' { pct = (1.0 - l.1 / p) * 100.0; out = l.0 }
    let fund: f64 = f.iter().filter(|r| r.0 > x[e].0 && r.0 <= out).map(|r| r.1 * 100.0).sum();
    let w60 = last(x, s + 3_600_001).map_or(f64::NAN, |q| (1.0 - q.1 / p) * 100.0);
    Some((x[e].0 - s, p, why, pct - 0.1 - slip + fund, out - x[e].0, fund, w60))
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let mut posts: BTreeMap<i64, Vec<(String, i64)>> = BTreeMap::new();
    for l in std::fs::read_to_string(&a[1]).unwrap().lines() { let f: Vec<&str> = l.split('\t').collect(); posts.entry(f[0].parse().unwrap()).or_default().push((f[1].into(), f[2].parse().unwrap_or(i64::MAX))) }
    let posts: Vec<_> = posts.into_iter().collect(); let (n, out) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|sc| { for _ in 0..3 { sc.spawn(|| loop { let i = n.fetch_add(1, Ordering::Relaxed); let Some((s, cs)) = posts.get(i) else { break }; let s = *s; let mut o = String::new();
        let xs: Vec<Vec<P>> = cs.iter().map(|c| load(&c.0, s - 70 * 60_000, s + 80 * 60_000, &a[2])).collect();
        let hs: Vec<Option<(i64, f64)>> = xs.iter().map(|x| away(x, s, s + 60_000)).collect();
        let h = hs.iter().enumerate().filter_map(|(k, h)| h.map(|h| (h.0, k, h.1))).min_by_key(|q| (q.0, q.1));
        for (k, (c, settle)) in cs.iter().enumerate() { let x = &xs[k]; let p0 = last(x, s).unwrap(); let r = |t: i64| last(x, t).map_or(f64::NAN, |q| (q.1 / p0.1 - 1.0) * 100.0);
            let noise = (0..360).filter(|j| away(x, s - 3_600_000 + j * 10_000 - 60_000, s - 3_600_000 + j * 10_000).is_some()).count() as f64 / 3.6;
            let pm = x.iter().filter(|q| q.0 >= s - 3_600_000 && q.0 < s).count() as f64 / 60.0;
            let (hh, lead) = h.map_or((0, false), |q| (q.0, q.1 == k)); let ex = |to: i64| x.iter().filter(|q| q.0 >= hh && q.0 < to).fold((0.0f64, 0.0f64), |m, q| { let v = (q.1 / p0.1 - 1.0) * 100.0; (m.0.max(v), m.1.min(v)) });
            let mut fund: Vec<(i64, f64)> = vec![]; let mut ms: Vec<String> = [s, s + 80 * 60_000].iter().map(|t| day(*t)[..7].to_string()).collect(); ms.dedup();
            for m in ms { for l in get(&format!("monthly/fundingRate/{c}USDT/{c}USDT-fundingRate-{m}.zip"), &a[2]).lines().skip(1) { let f: Vec<&str> = l.split(',').collect(); fund.push((f[0].parse().unwrap(), f[2].parse().unwrap())) } }
            o += &format!("{} {}\t{c}\t{}\t{}\t{}\t{:.0}\t{:.1}\t", day(s), { let t = s.rem_euclid(DAY) / 1000; format!("{:02}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60) }, s - p0.0, hs[k].map_or("-".into(), |q| (q.0 - s).to_string()), hs[k].map_or("-".into(), |q| format!("{:+.2}", q.1)), pm, noise);
            if h.is_none() { o += "none\n"; continue }
            let e5 = ex(hh + 5000); let cnt = x.iter().filter(|q| q.0 >= hh && q.0 < hh + 1000).count();
            o += &format!("{}\t{}\t{:+.2}\t{:+.2}\t{:+.2}\t{:+.2}\t{:+.2}\t{:+.2}\t", if lead { "LEAD" } else { "." }, cnt, r(hh + 1000), r(hh + 5000), r(hh + 30_000), e5.0, e5.1, r(s + 60_000));
            match short(x, hh + 30_000, settle.saturating_sub(60_000), &fund, 10.0, 5.0, 0.0) { None => o += "noentry\n", Some(t) => o += &format!("{}\t{}\t{}\t{:+.3}\t{}\t{:+.4}\t{:+.2}\n", t.0, t.1, t.2, t.3, t.4, t.5, t.6) } }
        if let Some(h) = h { let side = if h.2 < 0.0 { "down" } else { "up" };
            for (name, w, back, up, dn, slip) in [("page 5/10 h+30", 30, 0, 10.0, 5.0, 0.0), ("exit 0.3 worse", 30, 0, 10.0, 5.0, 0.3), ("5/5", 30, 0, 5.0, 5.0, 0.0), ("5/7.5", 30, 0, 7.5, 5.0, 0.0), ("10/10", 30, 0, 10.0, 10.0, 0.0), ("5/none", 30, 0, 99.0, 5.0, 0.0), ("start 5 s", 5, 0, 10.0, 5.0, 0.0), ("start 60 s", 60, 0, 10.0, 5.0, 0.0), ("start 300 s", 300, 0, 10.0, 5.0, 0.0), ("week before", 30, 7, 10.0, 5.0, 0.0)] {
                let v: Vec<f64> = cs.iter().enumerate().filter_map(|(k, (c, settle))| { let mut fund: Vec<(i64, f64)> = vec![]; let sh = s - back * DAY; let mut ms: Vec<String> = [sh, sh + 80 * 60_000].iter().map(|t| day(*t)[..7].to_string()).collect(); ms.dedup();
                    for m in ms { for l in get(&format!("monthly/fundingRate/{c}USDT/{c}USDT-fundingRate-{m}.zip"), &a[2]).lines().skip(1) { let f: Vec<&str> = l.split(',').collect(); fund.push((f[0].parse().unwrap(), f[2].parse().unwrap())) } }
                    let y; let x = if back == 0 { &xs[k] } else { y = load(c, sh - 70 * 60_000, sh + 80 * 60_000, &a[2]); &y };
                    short(x, h.0 - back * DAY + w * 1000, settle.saturating_sub(60_000), &fund, up, dn, slip).map(|t| t.3) }).collect();
                o += &format!("ROW\t{name}\t{side}\t{}\t{}\t{:.4}\n", day(s), v.len(), v.iter().sum::<f64>() / v.len() as f64); } }
        out.lock().unwrap().push((i, o)); }); } });
    let mut v = out.into_inner().unwrap(); v.sort(); println!("post\tcoin\tage_ms\town_h\town_first\tprints_min\tnoise60\tlead\tsec_prints\tat1s\tat5s\tat30s\tup5s\tdown5s\tstamp60\twait\tentry\tend\tnet\tout_ms\tfund\tway60"); for r in v { print!("{}", r.1) }
}
