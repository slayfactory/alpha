// Verifier of H-567, second look on the same prints: other starts and distances, the way from the worst buyer's price of the next second,
// and who trades at the last price in the second after h + 5 s. usage: extra pairs.tsv zipdir mine.tsv (h from the first program)
use std::process::Command;
fn day(ms: i64) -> String { let o = Command::new("date").args(["-u", "-d", &format!("@{}", ms / 1000), "+%F"]).output().unwrap(); String::from_utf8(o.stdout).unwrap().trim().into() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let hs: std::collections::HashMap<(String, String), i64> = std::fs::read_to_string(&a[3]).unwrap().lines().skip(1).filter_map(|l| { let c: Vec<&str> = l.split('\t').collect(); Some(((c[0].into(), c[1].into()), c[5].parse().ok()?)) }).collect();
    let js: Vec<_> = std::fs::read_to_string(&a[1]).unwrap().lines().map(|l| l.split('\t').map(String::from).collect::<Vec<_>>()).filter_map(|r| { let h = *hs.get(&(r[0].clone(), r[3].clone()))?; let z = a[2].clone(); Some(std::thread::spawn(move || one(&r, h, &z))) }).collect();
    println!("coin\ttitle\ttext\ts2_3x15\ts5_2x1\ts5_5x25\ts10_10x5\ts60_10x5\tw60_worst5\tw60_worst30\tbuy_1s_usd\tsell_1s_usd\tbuyers_1s_before\tsteps");
    for j in js { println!("{}", j.join().unwrap()); }
}
fn one(r: &[String], hms: i64, z: &str) -> String {
    let st: i64 = r[1].parse().unwrap(); let h = st + hms; let f = format!("{z}/{}-aggTrades-{}.zip", r[4], day(st));
    let o = Command::new("unzip").args(["-p", &f]).output().unwrap(); let s = String::from_utf8(o.stdout).unwrap();
    let mut v: Vec<(i64, f64, f64, bool)> = s.lines().filter_map(|l| { let c: Vec<&str> = l.split(',').collect(); let t: i64 = c[5].parse().ok()?; (t > st - 130_000 && t < h + 3_700_000).then(|| (t, c[1].parse().unwrap(), c[2].parse().unwrap(), c[6].starts_with(['t', 'T']))) }).collect();
    v.sort_by_key(|x| x.0);
    let last = |t: i64| v[v.partition_point(|x| x.0 <= t) - 1].1;
    let race = |from: i64, u: f64, d: f64| { let p = last(from); for x in &v[v.partition_point(|x| x.0 <= from)..] { if x.0 > from + 3_600_000 { break; } if x.1 >= p * (1.0 + u) - 1e-12 { return "up"; } if x.1 <= p * (1.0 - d) + 1e-12 { return "down"; } } "none" };
    let worst = |from: i64| { let b = v.iter().find(|x| x.0 >= from && !x.3).unwrap().0; let w = v.iter().filter(|x| x.0 >= b && x.0 <= b + 1000 && !x.3).map(|x| x.1).fold(0.0, f64::max); (last(from + 3_600_000) / w - 1.0) * 100.0 };
    let s5 = h + 5000; let usd = |sell: bool, a: i64, b: i64| v.iter().filter(|x| x.0 > a && x.0 <= b && x.3 == sell).map(|x| x.1 * x.2).sum::<f64>();
    // new highs of h + 2 s .. h + 8 s: ms past the full second : %
    let mut hi = v.iter().filter(|x| x.0 >= h && x.0 < h + 2000).map(|x| x.1).fold(0.0, f64::max); let mut st2 = String::new(); let mut lt = 0;
    for x in v.iter().filter(|x| x.0 >= h + 2000 && x.0 <= h + 8000) { if x.1 > hi { if x.0 - lt > 300 { st2 += &format!("{}.{:03} ", (x.0 / 1000) % 60, x.0 % 1000); } lt = x.0; hi = x.1; } }
    format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:+.1}\t{:+.1}\t{:.0}\t{:.0}\t{}\t{}", r[3], r[2], r[5], race(h + 2000, 0.03, 0.015), race(s5, 0.02, 0.01), race(s5, 0.05, 0.025), race(h + 10_000, 0.10, 0.05), race(h + 60_000, 0.10, 0.05), worst(s5), worst(h + 30_000), usd(false, s5, s5 + 1000), usd(true, s5, s5 + 1000), v.iter().filter(|x| x.0 > s5 - 1000 && x.0 <= s5 && !x.3).count(), st2)
}
