// TK-1125 H-543 critic: what of the next mark row is known from the printed rows alone, and what the index brings. Mark store only, no quotes, no money.
use std::{env, fs, collections::HashMap};
fn load(s: &str) -> Vec<(i64, f64, f64)> { fs::read(format!("/dev/shm/tk1125-mark/{s}.mk")).unwrap_or_default().chunks_exact(24).map(|r| { let g = |a: usize| i64::from_le_bytes(r[a..a + 8].try_into().unwrap()); (g(0), g(8) as f64 / 1e8, g(16) as f64 / 1e8) }).collect() }
fn q(v: &mut Vec<f64>, p: f64) -> f64 { if v.is_empty() { return f64::NAN } v.sort_by(|a, b| a.total_cmp(b)); v[((v.len() - 1) as f64 * p).round() as usize] }
#[derive(Default)] struct B { n: usize, move_: f64, cap: f64, ceil: f64, two: f64, capped: usize, cap_move: f64, still: usize, idx: f64, e: [Vec<f64>; 3], big: usize, big_cap: usize, signed: [f64; 4], runs: usize }
fn main() {
    let a: Vec<String> = env::args().collect(); let txt = fs::read_to_string(&a[1]).unwrap(); let mut it = txt.lines(); let h: Vec<&str> = it.next().unwrap().split('\t').collect(); let c = |n: &str| h.iter().position(|x| *x == n);
    let (cs, cd, ct) = (c("sym").or(c("coin")).unwrap(), c("sd").unwrap(), c("t_blow").or(c("t_in")).unwrap()); let crun = c("run");
    let edges: [(i64, i64); 7] = [(-60, 0), (0, 2), (2, 5), (5, 10), (10, 20), (20, 60), (0, 10)]; let mut o: Vec<B> = (0..7).map(|_| B::default()).collect(); let (mut used, mut skipped, mut delist) = (0, 0, 0); let mut cache: HashMap<String, Vec<(i64, f64, f64)>> = HashMap::new(); let mut any_cap = 0;
    for l in it { let f: Vec<&str> = l.split('\t').collect(); if let Some(r) = crun { if f[r] != "main" || f[c("place_pct").unwrap()] != "1.5" { continue } }
        let (s, sd, t0): (&str, f64, i64) = (f[cs], f[cd].parse().unwrap(), f[ct].parse().unwrap()); let v = cache.entry(s.into()).or_insert_with(|| load(s));
        let lo = v.partition_point(|x| x.0 < t0 - 60_000); let hi = v.partition_point(|x| x.0 < t0 + 60_000); if hi < lo + 110 || lo < 3 { skipped += 1; continue }
        if (v[lo].1 / v[lo].2 - 1.0).abs() > 0.15 { delist += 1; continue } used += 1; let toward = -sd; let mut basis = v[lo - 1].1 / v[lo - 1].2; let mut had = false;
        let mut prevcap = false;
        for j in lo..hi { let (p, x) = (v[j - 1], v[j]); if x.0 - p.0 > 1500 { basis = x.1 / x.2; continue } let sec = (x.0 - t0).div_euclid(1000);
            let clamp = |y: f64, from: f64| y.max(from * 0.97).min(from * 1.03); let step = (x.1 / p.1 - 1.0) * 100.0; let capped = (step.abs() - 3.0).abs() < 0.005;
            let r = |y: f64| (y - x.1).abs() / x.1 * 100.0; let from_rows = clamp(p.2 * basis, p.1); let with_index = clamp(x.2 * basis, p.1);
            for (k, e) in edges.iter().enumerate() { if sec >= e.0 && sec < e.1 { let b = &mut o[k]; b.n += 1; b.move_ += r(p.1); b.cap += r(from_rows); b.ceil += r(with_index); b.idx += (x.2 / p.2 - 1.0).abs() * 100.0; if capped { b.capped += 1; b.cap_move += r(p.1) } if x.2 == p.2 { b.still += 1 }
                b.e[0].push(r(p.1)); b.e[1].push(r(from_rows)); b.e[2].push(r(with_index)); if step.abs() > 1.0 { b.big += 1; if r(from_rows) < 0.5 * r(p.1) { b.big_cap += 1 } } b.signed[0] += step * toward; b.signed[1] += (x.2 / p.2 - 1.0) * 100.0 * toward; b.signed[2] += (from_rows / p.1 - 1.0) * 100.0 * toward; } }
            if capped && (0..10).contains(&sec) { had = true } prevcap = capped; if !capped { basis = x.1 / x.2; } }
        let _ = prevcap; if had { any_cap += 1 } }
    println!("{}: used {used}, no rows {skipped}, mark over 15 % off the index (before a delisting) {delist}; with a capped row in 0..10 s {any_cap}", a[1]);
    println!("sec | rows | |move| a row % | index still | capped rows, their part of the move | part foretold: from printed rows alone, with the index at the stamp | error p50/p90/p99: last row; printed rows + cap; index at the stamp + cap | rows over 1 %: n, over half foretold by printed rows | signed toward the blow: mark, index, foretold from rows");
    for (k, e) in edges.iter().enumerate() { let b = &mut o[k]; let n = b.n as f64; let mut z = |i: usize| format!("{:.3}/{:.3}/{:.3}", q(&mut b.e[i], 0.5), q(&mut b.e[i], 0.9), q(&mut b.e[i], 0.99)); let (z0, z1, z2) = (z(0), z(1), z(2));
        println!("{:>3}..{:<3} | {} | {:.3} | {:.2} | {:.3}, {:.2} | {:.2}, {:.2} | {z0}; {z1}; {z2} | {}, {:.2} | {:.3} {:.3} {:.3}", e.0, e.1, b.n, b.move_ / n, b.still as f64 / n, b.capped as f64 / n, b.cap_move / b.move_, 1.0 - b.cap / b.move_, 1.0 - b.ceil / b.move_, b.big, b.big_cap as f64 / b.big.max(1) as f64, b.signed[0] / n, b.signed[1] / n, b.signed[2] / n); }
}
