// TK-1125 H-543 critic: four ways to foretell a row, all with the 3 % cap, same rows. Counts only.
use std::{collections::HashMap, fs};
fn load(s: &str) -> Vec<(i64, f64, f64)> { fs::read(format!("/dev/shm/tk1125-mark/{s}.mk")).unwrap_or_default().chunks_exact(24).map(|r| { let g = |a: usize| i64::from_le_bytes(r[a..a + 8].try_into().unwrap()); (g(0), g(8) as f64 / 1e8, g(16) as f64 / 1e8) }).collect() }
fn q(v: &mut Vec<f64>, p: f64) -> f64 { if v.is_empty() { return f64::NAN } v.sort_by(|a, b| a.total_cmp(b)); v[((v.len() - 1) as f64 * p).round() as usize] }
fn main() {
    let mut mid: HashMap<(String, i64), f64> = HashMap::new(); let txt = fs::read_to_string("q.tsv").unwrap(); let mut it = txt.lines(); let h: Vec<&str> = it.next().unwrap().split('\t').collect(); let c = |n: &str| h.iter().position(|x| *x == n).unwrap(); let (a, b, d, e) = (c("T"), c("bid"), c("ask"), c("coin"));
    for l in it { let f: Vec<&str> = l.split('\t').collect(); if let (Ok(t), Ok(x), Ok(y)) = (f[a].parse::<i64>(), f[b].parse::<f64>(), f[d].parse::<f64>()) { mid.insert((f[e].into(), t), (x + y) / 2.0); } }
    let edges = [(-60, 0), (0, 2), (2, 5), (5, 10), (10, 60)]; let mut o = vec![vec![Vec::<f64>::new(); 7]; 5]; let mut used = 0;
    for l in fs::read_to_string("b.tsv").unwrap().lines().skip(1) { let f: Vec<&str> = l.split('\t').collect(); let (s, t0): (&str, i64) = (f[0], f[2].parse().unwrap()); let v = load(s); let (lo, hi) = (v.partition_point(|x| x.0 < t0 - 200_000), v.partition_point(|x| x.0 <= t0 + 60_000)); let v = &v[lo..hi];
        if v.len() < 200 || v.iter().any(|x| (x.1 / x.2 - 1.0).abs() > 0.15) { continue } used += 1; let g: Vec<f64> = v.iter().map(|x| mid.get(&(s.to_string(), x.0)).map_or(f64::NAN, |m| m - x.2)).collect(); let mean = |j: usize| g[j - 29..=j].iter().sum::<f64>() / 30.0; let mut ratio = 1.0;
        for j in 60..v.len() { let (p, x) = (v[j - 1], v[j]); let step = x.1 / p.1 - 1.0; let cl = |y: f64| y.max(p.1 * 0.97).min(p.1 * 1.03); let med = |i: f64, d: f64, f: f64| { let mut z = [i, i + d, f]; z.sort_by(|a, b| a.total_cmp(b)); z[1] }; let r = |y: f64| (y - x.1).abs() / x.1 * 100.0;
            let k = (x.0 - t0).div_euclid(1000); if let Some(n) = edges.iter().position(|w| k >= w.0 && k < w.1) { let (gi, gp) = (g[j], g[j - 1]); if gi.is_finite() && gp.is_finite() && mean(j).is_finite() {
                // last row; printed rows + cap; the same with the mean and quotes of now, index held; index of now x last ratio; index of now, median of three; futures of now alone x its share is not tried
                for (z, y) in [p.1, cl(p.2 * ratio), cl(med(p.2, mean(j), p.2 + gp + (gi + x.2 - gp - p.2))), cl(x.2 * ratio), cl(med(x.2, mean(j), x.2 + gi)), cl(x.2), cl(x.2 + mean(j))].iter().enumerate() { o[n][z].push(r(*y)); } } }
            if (step.abs() - 0.03).abs() > 5e-5 { ratio = x.1 / x.2 } } }
    println!("blows {used}. share of |move| foretold, error p50/p90: printed rows + cap | + own quotes now, index held | index now x last ratio | index now, median of three | index now alone | index now + mean");
    for (n, w) in edges.iter().enumerate() { let base: f64 = o[n][0].iter().sum(); print!("{}..{}\trows {}\tlast row {:.3}/{:.3}", w.0, w.1, o[n][0].len(), q(&mut o[n][0].clone(), 0.5), q(&mut o[n][0].clone(), 0.9)); for z in 1..7 { print!("\t{:.2} {:.3}/{:.3}", 1.0 - o[n][z].iter().sum::<f64>() / base, q(&mut o[n][z].clone(), 0.5), q(&mut o[n][z].clone(), 0.9)); } println!(); }
}
