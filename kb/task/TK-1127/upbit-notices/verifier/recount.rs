// Verifier of H-567: own reader of Binance's public aggTrades (futures, daily zips), nothing of the project's crates.
// usage: recount pairs.tsv zipdir   (id, stamp_ms, kind by the title, coin, contract, market by the text)
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
#[derive(Clone, Copy)]
struct P { t: i64, p: f64, q: f64, sell: bool }
fn civil(ms: i64) -> String {
    let z = ms.div_euclid(86_400_000) + 719468; let era = z.div_euclid(146097); let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), m, d)
}
fn last(v: &[P], at: i64) -> usize { v.partition_point(|x| x.t <= at) - 1 }
// first of +up / -dn (fractions) after index k0 from price p0 till `end`: +1, -1, 0; and the ms and index of it
fn first(v: &[P], k0: usize, p0: f64, up: f64, dn: f64, end: i64) -> (i32, i64, usize) {
    for (k, x) in v.iter().enumerate().skip(k0) {
        if x.t > end { break; }
        if x.p >= p0 * (1.0 + up) - 1e-12 { return (1, x.t, k); }
        if x.p <= p0 * (1.0 - dn) + 1e-12 { return (-1, x.t, k); }
    }
    (0, end, 0)
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rows: Vec<Vec<String>> = std::fs::read_to_string(&a[1]).unwrap().lines().map(|l| l.split('\t').map(String::from).collect()).collect();
    let hs: Vec<_> = rows.into_iter().map(|r| { let dir = a[2].clone(); std::thread::spawn(move || one(&r, &dir)) }).collect();
    println!("id\tcoin\ttitle\ttext\tmonth\th_ms\tmoved_before\tjump\tprints\thalf\tl5\tl5_ms\tl10\tl30\tt5\tt5_wait\tt10\tt30\tw5\tw30\tfull5\tfull30\tw60_5\tw60_30\tfor5\tag5\tw1_5\tw5_5\tw30_5\ttt_l10x5_30\ttt_pay\tw_l10x5_30\tw_pay\tslip1s_5\tslip1s_30\tusd1s_at_5\tusd100ms_at_5\tpin5\tpin30\tsell_first\tdown_first3x15_5\tmfirst30");
    for h in hs { println!("{}", h.join().unwrap()); }
}
fn one(r: &[String], dir: &str) -> String {
    let (id, st, kind, coin, sym, text) = (&r[0], r[1].parse::<i64>().unwrap(), &r[2], &r[3], &r[4], &r[5]);
    let f = format!("{dir}/{sym}-aggTrades-{}.zip", civil(st));
    let mut ch = Command::new("unzip").args(["-p", &f]).stdout(Stdio::piped()).spawn().unwrap();
    let mut v: Vec<P> = Vec::new();
    for l in BufReader::with_capacity(1 << 20, ch.stdout.take().unwrap()).lines() {
        let l = l.unwrap(); let c: Vec<&str> = l.split(',').collect();
        let Ok(t) = c[5].parse::<i64>() else { continue };
        if t < st - 300_000 || t > st + 7_500_000 { continue; }
        v.push(P { t, p: c[1].parse().unwrap(), q: c[2].parse().unwrap(), sell: c[6].starts_with('t') || c[6].starts_with('T') });
    }
    let _ = ch.wait(); v.sort_by_key(|x| x.t);
    let head = format!("{id}\t{coin}\t{kind}\t{text}\t{}", &civil(st)[5..7]);
    let k0 = v.partition_point(|x| x.t < st) - 1; let pre = v[k0].p;
    let b0 = v.partition_point(|x| x.t < st - 120_000) - 1;
    let moved = v[b0..=k0].iter().any(|x| (x.p / v[b0].p - 1.0).abs() >= 0.01);
    let Some(kh) = (k0 + 1..v.len()).take_while(|&k| v[k].t < st + 120_000).find(|&k| (v[k].p / pre - 1.0).abs() >= 0.01 - 1e-12) else { return format!("{head}\t-\t{moved}") };
    let h = v[kh].t; let j0 = v[v.partition_point(|x| x.t < h) - 1].p;
    let sec: Vec<P> = v[v.partition_point(|x| x.t < h)..].iter().take_while(|x| x.t <= h + 1000).copied().collect();
    let far = sec.iter().map(|x| x.p / j0 - 1.0).max_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap();
    let half = sec.iter().filter(|x| (x.p / j0 - 1.0).abs() * 2.0 >= far.abs()).count();
    let mut o = format!("{head}\t{}\t{moved}\t{:+.2}\t{}\t{half}", h - st, far * 100.0, sec.len());
    let hr = 3_600_000; let nm = |x: i32| match x { 1 => "up", -1 => "down", _ => "none" };
    let lab = |s: i64, u: f64, d: f64| { let k = last(&v, s); first(&v, k + 1, v[k].p, u, d, s + hr) };
    // the first taker buyer at or after s; the worst taker buyer of the second after s
    let tb = |s: i64| { let k = (v.partition_point(|x| x.t < s)..v.len()).find(|&k| !v[k].sell).unwrap(); (k, v[k].t, v[k].p) };
    let wb = |s: i64| { let (k, t, _) = tb(s); let e = t.max(s) + 1000; let m = v[k..].iter().take_while(|x| x.t <= e).filter(|x| !x.sell).map(|x| x.p).fold(0.0, f64::max); (v.partition_point(|x| x.t <= e), e, m) };
    let l5 = lab(h + 5000, 0.03, 0.015);
    o += &format!("\t{}\t{}\t{}\t{}", nm(l5.0), l5.1 - h - 5000, nm(lab(h + 10_000, 0.03, 0.015).0), nm(lab(h + 30_000, 0.03, 0.015).0));
    let t = |s: i64, u: f64, d: f64| { let (k, t0, p0) = tb(s); (first(&v, k + 1, p0, u, d, t0 + hr), p0, t0) };
    let w = |s: i64, u: f64, d: f64| { let (k, t0, p0) = wb(s); (first(&v, k, p0, u, d, t0 + hr), p0, t0) };
    let t5 = t(h + 5000, 0.03, 0.015);
    o += &format!("\t{}\t{}\t{}\t{}\t{}\t{}", nm(t5.0 .0), t5.2 - h - 5000, nm(t(h + 10_000, 0.03, 0.015).0 .0), nm(t(h + 30_000, 0.03, 0.015).0 .0), nm(w(h + 5000, 0.03, 0.015).0 .0), nm(w(h + 30_000, 0.03, 0.015).0 .0));
    let way = |s: i64, m: i64| { let p0 = v[last(&v, s)].p; (v[last(&v, s + m)].p / p0 - 1.0) * 100.0 };
    // 1 000 $ taken by the buyers' prints after s: the mean price against the last print
    let fill = |s: i64, usd: f64| { let p0 = v[last(&v, s)].p; let (mut a, mut b) = (0.0, 0.0); for x in &v[v.partition_point(|x| x.t < s)..] { if x.sell { continue; } let u = (x.p * x.q).min(usd - a); a += u; b += u / x.p; if a >= usd { break; } } (a / b / p0 - 1.0) * 100.0 };
    o += &format!("\t{:+.2}\t{:+.2}\t{:+.1}\t{:+.1}", fill(h + 5000, 5000.0), fill(h + 30_000, 5000.0), way(h + 5000, hr), way(h + 30_000, hr));
    let s5 = h + 5000; let p5 = v[last(&v, s5)].p; let path: Vec<f64> = v.iter().filter(|x| x.t > s5 && x.t <= s5 + hr).map(|x| (x.p / p5 - 1.0) * 100.0).collect();
    o += &format!("\t{:+.1}\t{:+.1}\t{:+.1}\t{:+.1}\t{:+.1}", path.iter().copied().fold(0.0, f64::max), path.iter().copied().fold(0.0, f64::min), way(s5, 60_000), way(s5, 300_000), way(s5, hr / 2));
    // + 10 before - 5 from h + 30 s: in at the buyer's print; out at the first seller's print 100 ms after the bar, or at 60 min; 0.1 % of fees in all
    let pay = |z: ((i32, i64, usize), f64, i64)| { let ((_, te, _), p0, _) = z; let k = (v.partition_point(|x| x.t < te + 100)..v.len()).find(|&k| v[k].sell).unwrap(); (v[k].p / p0 - 1.0) * 100.0 - 0.1 };
    let a30 = t(h + 30_000, 0.10, 0.05); let b30 = w(h + 30_000, 0.10, 0.05);
    o += &format!("\t{}\t{:+.2}\t{}\t{:+.2}", nm(a30.0 .0), pay(a30), nm(b30.0 .0), pay(b30));
    let slip = |s: i64| (wb(s).2 / v[last(&v, s)].p - 1.0) * 100.0; o += &format!("\t{:+.2}\t{:+.2}", slip(s5), slip(h + 30_000));
    let usd = |ms: i64| v.iter().filter(|x| x.t >= s5 && x.t <= s5 + ms && !x.sell && x.p <= p5 * 1.001).map(|x| x.p * x.q).sum::<f64>(); o += &format!("\t{:.0}\t{:.0}", usd(1000), usd(100));
    // at the wall: the price at s is the highest since h (within 0.05 %) and every buyer's print of the 2 s before s is at a new high of its own second step
    let pin = |s: i64| { let hi = v.iter().filter(|x| x.t >= h && x.t <= s).map(|x| x.p).fold(0.0, f64::max); let lo = v.iter().filter(|x| x.t > s - 2000 && x.t <= s).map(|x| x.p).fold(f64::MAX, f64::min); let n: std::collections::BTreeSet<u64> = v.iter().filter(|x| x.t > s - 2000 && x.t <= s).map(|x| x.p.to_bits()).collect(); format!("{:.2}/{:.2}/{}", (1.0 - v[last(&v, s)].p / hi) * 100.0, (hi / lo - 1.0) * 100.0, n.len()) };
    o += &format!("\t{}\t{}", pin(s5), pin(h + 30_000));
    let ks = v.partition_point(|x| x.t < s5); let sb = v[ks..].iter().find(|x| x.sell).map(|x| x.t - s5).unwrap_or(-1);
    let dn = { let k = last(&v, s5); let p0 = v[k].p; let mut z = "none"; for x in &v[k + 1..] { if x.t > s5 + hr { break; } if x.p <= p0 * 0.97 { z = "fell"; break; } if x.p >= p0 * 1.015 { z = "rose"; break; } } z };
    o + &format!("\t{sb}\t{dn}\t{}", nm(lab(h + 30_000, 0.10, 0.05).0))
}
