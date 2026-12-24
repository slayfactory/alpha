// TK-1125 H-544 critic: foretold rows split by the way of the capped row that foretells them (on / back). Mark store only, counts only, no price of the futures.
use std::{collections::{BTreeMap, HashSet}, fs};
fn main() {
    const A: [i64; 13] = [4, 7, 9, 13, 14, 15, 16, 18, 19, 20, 22, 24, 25]; let day0 = 1_790_812_800_000i64 / 86_400_000; // 1 October 2026
    #[derive(Default)] struct R { n: usize, same: usize, half: usize, further3: usize, e: Vec<f64>, first: usize, cd: HashSet<(String, i64)>, coins: HashSet<String>, half_a: usize, runs_a: usize }
    let mut o: BTreeMap<(&str, &str), R> = BTreeMap::new();
    for e in fs::read_dir("/dev/shm/tk1125-mark").unwrap() { let n = e.unwrap().file_name().into_string().unwrap(); let Some(s) = n.strip_suffix(".mk") else { continue }; if s == "LYNUSDT" { continue }
        let v: Vec<(i64, f64, f64)> = fs::read(format!("/dev/shm/tk1125-mark/{n}")).unwrap().chunks_exact(24).map(|r| { let g = |a: usize| i64::from_le_bytes(r[a..a + 8].try_into().unwrap()); (g(0), g(8) as f64, g(16) as f64) }).collect(); let (mut ratio, mut prev, mut back_a) = (0.0, "", 0.0f64);
        for j in 1..v.len() { let (p, x) = (v[j - 1], v[j]); let a = (x.1 / p.1 - 1.0) * 100.0; let cap = (a.abs() - 3.0).abs() < 0.005; if x.0 - p.0 > 1500 || (x.1 / x.2 - 1.0).abs() > 0.15 && !cap { ratio = x.1 / x.2; prev = ""; back_a = 0.0; continue }
            let f = if ratio > 0.0 { ((p.2 * ratio).max(p.1 * 0.97).min(p.1 * 1.03) / p.1 - 1.0) * 100.0 } else { 0.0 }; if !cap { ratio = x.1 / x.2 }
            if f.abs() >= 0.3 { let way = if f * back_a > 0.0 { "on, the way of the capped row" } else { "back, against it" }; let b = (x.0.div_euclid(86_400_000) - day0) / 3 + 1; let ina = A.contains(&b); let first = prev != way;
                for k in [if f.abs() < 1.0 { "0.3 - 1" } else if f.abs() < 2.9 { "1 - 2.9" } else { "3" }, "all"] { let r = o.entry((way, k)).or_default(); r.n += 1; if a * f > 0.0 { r.same += 1; if a.abs() >= 0.5 * f.abs() { r.half += 1 } } else if cap { r.further3 += 1 } r.e.push((a - f).abs()); if first { r.first += 1 } r.coins.insert(s.into()); r.cd.insert((s.into(), x.0.div_euclid(86_400_000))); if ina { r.half_a += 1; if first { r.runs_a += 1 } } } prev = way } else { prev = "" }
            back_a = a } }
    println!("foretold way | foretold % | rows | first of a run | went that way | at least half as far | went the other way by a full 3 % | error p50 / p90 | coins, coin-days | rows / runs in the closed half"); for (k, r) in &mut o { r.e.sort_by(f64::total_cmp); let q = |p: f64| r.e[((r.e.len() - 1) as f64 * p).round() as usize]; println!("{} | {} | {} | {} | {:.3} | {:.3} | {} | {:.2} / {:.2} | {}, {} | {} / {}", k.0, k.1, r.n, r.first, r.same as f64 / r.n as f64, r.half as f64 / r.n as f64, r.further3, q(0.5), q(0.9), r.coins.len(), r.cd.len(), r.half_a, r.runs_a); }
}
