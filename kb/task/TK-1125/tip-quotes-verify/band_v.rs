// Bands of the ratio left out / kept (stopped within 1 s) by whole coin-days: the page's own draws, then other seeds and more draws.
use std::collections::BTreeMap;
struct R(u64);
impl R { fn below(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 % n as u64) as usize } }
fn band(cs: &[[f64; 4]], seed: u64, draws: usize) -> (f64, f64) {
    let mut g = R(seed); let mut v = Vec::with_capacity(draws);
    for _ in 0..draws { let mut t = [0.0; 4]; for _ in 0..cs.len() { let c = &cs[g.below(cs.len())]; for i in 0..4 { t[i] += c[i] } } let r = (t[2] / t[0]) / (t[3] / t[1]); if r.is_finite() { v.push(r) } }
    v.sort_by(f64::total_cmp); let q = |p: f64| v[((p * v.len() as f64).floor() as usize).min(v.len() - 1)]; (q(0.025), q(0.975))
}
fn main() {
    let s = std::fs::read_to_string("/data/tk1125/return-speed/speed-lots.tsv").unwrap(); let mut l = s.lines();
    let h: BTreeMap<&str, usize> = l.next().unwrap().split('\t').enumerate().map(|(i, x)| (x, i)).collect();
    let rows: Vec<Vec<&str>> = l.map(|x| x.split('\t').collect()).collect(); let five = [20_727i64, 20_758, 20_788, 20_795, 20_796];
    for (name, want) in [("fine", Some("1")), ("coarse", Some("0")), ("all", None)] {
        let mut m: BTreeMap<String, [f64; 4]> = BTreeMap::new();
        for f in &rows { let day = f[h["t_send"]].parse::<i64>().unwrap().div_euclid(86_400_000); if five.contains(&day) || f[h["filled"]] != "1" || want.is_some_and(|w| f[h["fine"]] != w) { continue }
            let k: f64 = f[h["mark4"]].parse().unwrap(); if k.is_nan() { continue } let i = usize::from(k >= 0.244); let e = m.entry(format!("{}|{day}", f[h["coin"]])).or_default(); e[i] += 1.0; e[2 + i] += f64::from(u8::from(f[h["dead1s"]] == "1")) }
        let cs: Vec<_> = m.into_values().collect(); let t = cs.iter().fold([0.0; 4], |mut a, c| { for i in 0..4 { a[i] += c[i] } a });
        println!("{name}: left out {} lots, {} stopped | kept {}, {} | {} coin-days | ratio {:.3}", t[0], t[2], t[1], t[3], cs.len(), (t[2] / t[0]) / (t[3] / t[1]));
        let p = band(&cs, 0x9e37_79b9_7f4a_7c15, 2_000); println!("  the page's seed, 2 000 draws: {:.3} .. {:.3}", p.0, p.1);
        for d in [1_000usize, 2_000] { let mut a = vec![]; let mut b = vec![]; for s in 1..=200u64 { let x = band(&cs, s.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1, d); a.push(x.0); b.push(x.1) } a.sort_by(f64::total_cmp); b.sort_by(f64::total_cmp);
            println!("  200 seeds, {d} draws: low end {:.3} .. {:.3} (95 of 100: {:.3} .. {:.3}), high end {:.3} .. {:.3} (95 of 100: {:.3} .. {:.3})", a[0], a[199], a[5], a[194], b[0], b[199], b[5], b[194]) }
        let x = band(&cs, 77_777_777, 200_000); println!("  200 000 draws: {:.3} .. {:.3}", x.0, x.1);
    }
}
