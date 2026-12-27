// TK-1125 verifier, H-604: the list a day, counted from the minute store: coins of the day table (LYNUSDT out) whose price step of the day before is under 0.01 % of the day's close;
// beside it the coins of a 10 % / 20 % day and the median day range. No crate of the project.
// li <days.tsv,...> <ticks.tsv,...>      rustc --edition 2021 -O li.rs -C link-arg=-l:libzstd.so.1
use std::collections::{BTreeMap, BTreeSet, HashMap};
extern "C" { fn ZSTD_decompress(d: *mut u8, dc: usize, s: *const u8, sc: usize) -> usize; }
const M: usize = 1440;
fn per(d: i64) -> Option<&'static str> { Some(match d { 20485..=20665 => "a Feb-Jul", 20727..=20757 => "b Oct", 20758..=20787 => "c Nov", 20788..=20789 => "d Dec 1-2", 20790..=20793 => "e Dec 3-6", 20794..=20805 => "f Dec 7-18", 20806..=20812 => "g Dec 19-25", _ => return None }) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let mut names = BTreeSet::new(); for f in a[1].split(',') { for l in std::fs::read_to_string(f).unwrap().lines().skip(1) { let v: Vec<&str> = l.split('\t').collect(); if v[1] != "LYNUSDT" { names.insert(v[1].to_string()); } } }
    let mut step: HashMap<(String, i64), f64> = HashMap::new(); for f in a[2].split(',') { for l in std::fs::read_to_string(f).unwrap().lines() { let v: Vec<&str> = l.split('\t').collect(); step.insert((v[0].into(), v[1].parse().unwrap()), v[2].parse().unwrap()); } }
    let mut day: BTreeMap<i64, (Vec<f64>, usize, usize)> = BTreeMap::new(); let mut raw = vec![0u8; 5 * 8 * M];
    for c in &names { let Ok(b) = std::fs::read(format!("/data/bars/m42/{c}.m42")) else { continue }; let u = |p: usize| u32::from_le_bytes(b[p..p + 4].try_into().unwrap()) as usize;
        for k in 0..u(4) { let at = 12 + 12 * k; let d = i64::from(u(at) as u32 as i32); if per(d).is_none() { continue } let (off, len) = (u(at + 4), u(at + 8)); let n = unsafe { ZSTD_decompress(raw.as_mut_ptr(), raw.len(), b[off..].as_ptr(), len) }; assert_eq!(n, raw.len());
            let v = |k: usize, i: usize| { let x = (0..8).fold(0u64, |s, j| s | u64::from(raw[k * 8 * M + j * M + i]) << (8 * j)); (x >> 1) as i64 ^ -((x & 1) as i64) }; let (mut pc, mut hi, mut lo, mut last) = (0i64, 0i64, i64::MAX, 0i64);
            for i in 0..M { let o = v(0, i) + pc; let c = v(3, i) + o; let (h, l) = (v(1, i) + o.max(c), o.min(c) - v(2, i)); pc = c; if c > 0 && l > 0 { hi = hi.max(h); lo = lo.min(l); last = c; } } if last == 0 { continue }
            let e = day.entry(d).or_default(); let r = hi as f64 / lo as f64 - 1.0; e.0.push(r); let f = step.get(&(c.clone(), d)).is_some_and(|s| s / (last as f64 / 1e8) < 1e-4); e.1 += usize::from(f); e.2 += usize::from(f && r >= 0.1); } }
    let mut o: BTreeMap<&str, Vec<[f64; 6]>> = BTreeMap::new(); for (d, (mut r, f, w)) in day { r.sort_by(f64::total_cmp); let n = r.len(); let x = [n as f64, f as f64, r.iter().filter(|x| **x >= 0.1).count() as f64, r.iter().filter(|x| **x >= 0.2).count() as f64, 100.0 * (r[n / 2] + r[(n - 1) / 2]) / 2.0, w as f64]; if d == 20791 { println!("4 December: {x:?}") } o.entry(per(d).unwrap()).or_default().push(x); if (20788..=20805).contains(&d) { o.entry("h Dec 1-18").or_default().push(x) } if d == 20727 || d == 20812 { println!("day {d}: list {f}") } }
    let med = |v: &[[f64; 6]], k: usize| { let mut x: Vec<f64> = v.iter().map(|x| x[k]).collect(); x.sort_by(f64::total_cmp); (x[x.len() / 2] + x[(x.len() - 1) / 2]) / 2.0 }; for (p, v) in &o { println!("{p}: the median day has {} coins of 10 %, {} of 20 %, {} in the list", med(v, 2), med(v, 3), med(v, 1)); }
    println!("period\tdays\tcoins\tlist\t>=10%\t>=20%\tmedian range\t>=10% in the list"); for (p, v) in o { let m = |k: usize| v.iter().map(|x| x[k]).sum::<f64>() / v.len() as f64; println!("{p}\t{}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.1}", v.len(), m(0), m(1), m(2), m(3), m(4), m(5)); }
}
