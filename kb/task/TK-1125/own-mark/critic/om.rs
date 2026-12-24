// TK-1125 H-543 critic: rebuild the mark from stored index rows and stored quotes on a few blows. Counts only, no money.
use std::{collections::{BTreeMap, HashMap}, env, fs, io::Write};
struct Mk { t: Vec<i64>, m: Vec<f64>, i: Vec<f64> }
fn load(sym: &str) -> Mk {
    let raw = fs::read(format!("/dev/shm/tk1125-mark/{sym}.mk")).unwrap_or_default();
    let mut k = Mk { t: vec![], m: vec![], i: vec![] };
    for r in raw.chunks_exact(24) {
        let g = |a: usize| i64::from_le_bytes(r[a..a + 8].try_into().unwrap());
        k.t.push(g(0)); k.m.push(g(8) as f64 / 1e8); k.i.push(g(16) as f64 / 1e8);
    }
    k
}
fn blows(p: &str) -> Vec<(String, i64, i64, f64, f64)> { // sym, sd, t, bound, size
    fs::read_to_string(p).unwrap().lines().skip(1).map(|l| { let f: Vec<&str> = l.split('\t').collect();
        (f[0].into(), f[1].parse().unwrap(), f[2].parse().unwrap(), f[3].parse().unwrap(), f[4].parse().unwrap()) }).collect()
}
fn q(v: &mut Vec<f64>, p: f64) -> f64 { if v.is_empty() { return f64::NAN } v.sort_by(|a, b| a.total_cmp(b)); v[((v.len() - 1) as f64 * p).round() as usize] }
fn main() {
    let a: Vec<String> = env::args().collect();
    let b = blows(&a[2]);
    if a[1] == "list" { // stamps from 200 s before to 60 s after
        let mut out = fs::File::create(&a[3]).unwrap(); writeln!(out, "coin\tms").unwrap();
        for (s, _, t, _, _) in &b { let k = load(s); let (lo, hi) = (k.t.partition_point(|&x| x < t - 200_000), k.t.partition_point(|&x| x <= t + 60_000));
            for j in lo..hi { writeln!(out, "{s}\t{}", k.t[j]).unwrap(); } }
        return;
    }
    // calc: <blows> <quotes.tsv>
    let mut mid: HashMap<(String, i64), f64> = HashMap::new();
    let txt = fs::read_to_string(&a[3]).unwrap(); let mut it = txt.lines(); let h: Vec<&str> = it.next().unwrap().split('\t').collect();
    let c = |n: &str| h.iter().position(|x| *x == n).unwrap();
    let (ct, cb, ca, cc) = (c("T"), c("bid"), c("ask"), c("coin"));
    for l in it { let f: Vec<&str> = l.split('\t').collect(); if let (Ok(t), Ok(x), Ok(y)) = (f[ct].parse::<i64>(), f[cb].parse::<f64>(), f[ca].parse::<f64>()) { if x > 0.0 && y > 0.0 { mid.insert((f[cc].into(), t), (x + y) / 2.0); } } }
    let lens = [10usize, 15, 20, 30, 45, 60, 90, 120, 150];
    let bins: [(i64, i64, &str); 7] = [(-60, 0, "-60..0"), (0, 2, "0..2"), (2, 5, "2..5"), (5, 10, "5..10"), (10, 20, "10..20"), (20, 40, "20..40"), (40, 60, "40..60")];
    let mut err: BTreeMap<(usize, usize, i64), Vec<f64>> = BTreeMap::new(); // bin, len, offset
    let mut last: BTreeMap<usize, Vec<f64>> = BTreeMap::new(); let mut which: BTreeMap<usize, [usize; 4]> = BTreeMap::new();
    let mut parts: BTreeMap<usize, Vec<[f64; 6]>> = BTreeMap::new(); let mut used = 0; let mut per: Vec<String> = vec![];
    for (s, sd, t0, bound, size) in &b {
        let k = load(s); let lo = k.t.partition_point(|&x| x < t0 - 200_000); let hi = k.t.partition_point(|&x| x <= t0 + 60_000);
        if hi - lo < 200 { continue }
        let gap: Vec<Option<f64>> = (0..hi - lo).map(|j| mid.get(&(s.clone(), k.t[lo + j])).map(|m| m - k.i[lo + j])).collect();
        if gap.iter().filter(|g| g.is_some()).count() * 100 < 95 * (hi - lo) { continue }
        used += 1; let mean = |end: usize, n: usize| -> Option<f64> { if end + 1 < n { return None } let w: Vec<f64> = gap[end + 1 - n..=end].iter().flatten().copied().collect(); if w.len() * 10 < 9 * n { None } else { Some(w.iter().sum::<f64>() / w.len() as f64) } };
        let mut be: Vec<f64> = vec![];
        for j in 152..hi - lo {
            let (tt, m, i) = (k.t[lo + j], k.m[lo + j], k.i[lo + j]); let sec = (tt - t0).div_euclid(1000);
            let Some(bn) = bins.iter().position(|x| sec >= x.0 && sec < x.1) else { continue };
            let Some(g) = gap[j] else { continue }; let fut = i + g;
            for (li, &n) in lens.iter().enumerate() { for off in [0i64, 1] {
                if let Some(d) = mean(j - off as usize, n) { let p2 = i + d; err.entry((bn, li, off)).or_default().push((p2 / m - 1.0).abs() * 100.0); } } }
            if let (Some(d), Some(dp)) = (mean(j, 30), mean(j - 1, 30)) {
                let p2 = i + d; let med = { let mut v = [i, p2, fut]; v.sort_by(|a, b| a.total_cmp(b)); v[1] };
                let w = which.entry(bn).or_default(); let e = [(i / m - 1.0).abs(), (p2 / m - 1.0).abs(), (fut / m - 1.0).abs()];
                let arg = if e[1] <= e[0] && e[1] <= e[2] { 1 } else if e[0] <= e[2] { 0 } else { 2 }; w[arg] += 1; if med == p2 { w[3] += 1 }
                let r = |x: f64| x / m * 100.0; let (pm, pi) = (k.m[lo + j - 1], k.i[lo + j - 1]);
                last.entry(bn).or_default().push(r((m - pm).abs()));
                // signed toward the blow: row's move, index's part, mean's part, error of the median rebuilt, gap, rebuilt error of the change
                let toward = -(*sd as f64);
                parts.entry(bn).or_default().push([r(m - pm) * toward, r(i - pi) * toward, r(d - dp) * toward, r((med - m).abs()), r(g) * toward, r(((i - pi) + (d - dp) - (m - pm)).abs())]);
                if sec >= 0 { be.push(r((med - m).abs())); }
            }
        }
        per.push(format!("{s}\t{sd}\t{t0}\t{bound}\t{size:.1}\t{:.3}\t{:.3}", q(&mut be.clone(), 0.5), q(&mut be, 0.9)));
    }
    println!("blows used {used} of {}", b.len());
    println!("|index + mean gap / printed - 1|, %, p50 / p90, by length of the mean; last point at the stamp (0) or one second before (1)");
    for (bi, bx) in bins.iter().enumerate() { for off in [0, 1] { print!("{}\toff{off}", bx.2); for li in 0..lens.len() { if let Some(v) = err.get(&(bi, li, off)) { print!("\t{}:{:.3}/{:.3}", lens[li], q(&mut v.clone(), 0.5), q(&mut v.clone(), 0.9)); } } println!(); } }
    println!("which number is nearest to the printed one: index / index+mean / futures; index+mean is the median of the three");
    for (bi, w) in &which { let n = (w[0] + w[1] + w[2]) as f64; println!("{}\tn{}\t{:.2} {:.2} {:.2}\t{:.2}", bins[*bi].2, n, w[0] as f64 / n, w[1] as f64 / n, w[2] as f64 / n, w[3] as f64 / n); }
    println!("a row's move toward the blow, sums and shares: mark, index, mean; |last row error| p50 p90 p99; median rebuilt error p50 p90 p99; sum abs: mark index mean unexplained; gap median");
    for (bi, v) in &parts { let n = v.len() as f64; let s = |c: usize| v.iter().map(|r| r[c]).sum::<f64>(); let sa = |c: usize| v.iter().map(|r| r[c].abs()).sum::<f64>(); let col = |c: usize| v.iter().map(|r| r[c]).collect::<Vec<_>>();
        let l = &last[bi]; println!("{}\tn{}\tmean per row {:.3} = index {:.3} + mean {:.3}\tlast {:.3} {:.3} {:.3}\trebuilt {:.3} {:.3} {:.3}\tabs {:.3} {:.3} {:.3} {:.3}\tgap {:.2}", bins[*bi].2, n, s(0) / n, s(1) / n, s(2) / n, q(&mut l.clone(), 0.5), q(&mut l.clone(), 0.9), q(&mut l.clone(), 0.99), q(&mut col(3), 0.5), q(&mut col(3), 0.9), q(&mut col(3), 0.99), sa(0) / n, sa(1) / n, sa(2) / n, sa(5) / n, q(&mut col(4), 0.5)); }
    for p in per { println!("B\t{p}"); }
}
