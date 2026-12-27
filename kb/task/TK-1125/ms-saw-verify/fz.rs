// TK-1125 verifier, `sb` after its repair (t3/tk1125-stop-repair): the exit gone at the order's arrival. Master's `src/wickentry/walk.rs` (old/) before the key (00d687f7d, old/) against the branch's (new/) on random tapes; the two files are taken as they are, only
// `tick_round` and `sec_of` stand beside them. rustc --edition 2021 -O fz.rs && ./fz
#![allow(dead_code, clippy::all)]
mod old { pub mod filter; pub mod scan; pub mod walk; }
mod new { pub mod filter; pub mod scan; pub mod walk; }
use std::time::Instant;
struct R(u64); impl R { fn n(&mut self, k: u64) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) % k } }
fn w(x: Option<(usize, usize, f64, u8, f64, f64, f64)>) -> Option<(usize, usize, u64, u8, u64, u64, u64)> { x.map(|x| (x.0, x.1, x.2.to_bits(), x.3, x.4.to_bits(), x.5.to_bits(), x.6.to_bits())) }
fn main() {
    let mut r = R(88172645463325252); let tick = 0.01; let (mut same, mut stops) = (0u64, 0u64); let (mut fired, mut quiet, mut late, mut before, mut inside, mut own_entry) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut c = [0u64; 5];
    for _ in 0..400_000 {
        let n = 5 + r.n(60) as usize; let (mut t, mut p, mut b) = (vec![], vec![], vec![]); let (mut at, mut px) = (1_000i64, 10_000i64);
        for _ in 0..n { at += [0, 0, 0, 1, 2, 3, 5, 9, 400, 1500][r.n(10) as usize]; px += r.n(41) as i64 - 20; t.push(at); p.push(px as f64 * tick); b.push(r.n(2) == 1); }
        let ie = r.n(n as u64 / 2 + 1) as usize; let sd = if r.n(2) == 1 { 1.0 } else { -1.0 }; if r.n(8) > 0 { b[ie] = sd > 0.0; } let ep = p[ie];
        let stop = if r.n(5) == 0 { 0.0 } else { ep - sd * r.n(60) as f64 * tick }; let gc: Vec<f64> = (0..40).map(|_| ep + (r.n(400) as f64 - 200.0) * tick).collect();
        let (arm, dl, bm) = (if r.n(3) == 0 { t[ie] + r.n(900) as i64 } else { i64::MIN }, [0, 4, 8][r.n(3) as usize], if r.n(3) == 0 { None } else { Some(b.as_slice()) });
        let start = if r.n(6) == 0 { Some((ie + 1).min(n - 1)) } else { None }; let slip = r.n(3) as f64 * tick; let tgt = ep + sd * r.n(200) as f64 * tick;
        let o = old::walk::walk_centre_stop_fill_bm(&t, &p, ie, ep, sd, tick, 4, &gc, 0, ep, tgt, stop, arm, old::walk::TakerFill { delay_ms: dl, slip }, bm, start).map(|x| (x.kx, x.kt, x.xp, x.how, x.net, x.mfe, x.mae));
        let full = |t: &[i64], p: &[f64], on: bool| new::walk::walk_centre_stop_fill_bm(t, p, ie, ep, sd, tick, 4, &gc, 0, ep, tgt, stop, arm, new::walk::TakerFill { delay_ms: dl, slip, standing: on }, bm, start); let run = |t: &[i64], p: &[f64], on: bool| full(t, p, on).map(|x| (x.kx, x.kt, x.xp, x.how, x.net, x.mfe, x.mae));
        assert!(full(&t, &p, false).is_none_or(|x| x.standing.is_none() && x.when(&t) == Some(t[x.kx]) && x.sent(&t) == Some(t[x.kt])));
        let off = run(&t, &p, false); assert_eq!(w(o), w(off)); same += 1; if off.is_some_and(|x| x.3 == 4) { stops += 1 }
        // the key on: my own rule, and nothing after the arrival is read
        let on = run(&t, &p, true); let armed = (t[ie] + 4).max(arm); let go = armed + dl; let last = (0..n).filter(|&k| t[k] <= armed).last().unwrap(); let side = |k: usize| bm.is_none_or(|b| b[k] == (sd > 0.0));
        let stands = stop > 0.0 && start.is_none() && last >= ie && sd * (p[last] - stop) <= 1e-9;
        if !stands { assert_eq!(w(on), w(off)); quiet += 1; continue }
        let m = (ie..n).filter(|&k| t[k] <= go && side(k)).last().or_else(|| (ie..n).find(|&k| t[k] > go && side(k)));
        let Some(m) = m else { assert_eq!(w(on), w(off)); continue }; let x = on.unwrap(); let z = full(&t, &p, true).unwrap(); let gone = if t[m] > go { t[m] } else { go };
        assert_eq!((x.3, z.when(&t), z.sent(&t)), (4, Some(gone), Some(armed))); assert!((x.2 - (p[m] - sd * slip)).abs() < 1e-9); assert_eq!(x.1, last); fired += 1; c[usize::from(dl > 0)] += 1;
        // what looks past the exit's print looks past the sale, and the print itself is not after it
        assert!(t[x.0] <= gone && (x.0 + 1 == n || t[x.0 + 1] > gone || t[m] > go)); assert!(x.1 <= x.0);
        if t[m] > go { late += 1 } else { let mut q = p.clone(); for k in 0..n { if t[k] > go { q[k] = ep + sd * 5.0 } } assert_eq!(w(run(&t, &q, true)), w(on)); }
        if z.when(&t).unwrap() < go { before += 1 } if sd * (p[m] - stop) > 1e-9 { inside += 1 } if m == ie { own_entry += 1 }
    }
    println!("key off: {same} walks equal to master bit for bit, {stops} of them stops");
    println!("key on: {quiet} walks with nothing standing at the arming = key off; {fired} standing: fired at the arming, price and print by my own rule, no print after the arrival read; {late} took the first own-side print after it");
    println!("  of the {fired}: exit stamped before the order arrives {before}; at the entry print itself {own_entry}; at a price still inside the stop {inside}");
    // the cost with the key off: the same long walk, old and new
    let n = 400_000; let (mut t, mut p) = (vec![], vec![]); for i in 0..n { t.push(1_000 + i as i64 / 4); p.push((10_000 + r.n(100) as i64) as f64 * tick); } let gc = vec![300.0; 110]; let mut e = [f64::INFINITY; 2]; let mut s = 0.0;
    for _ in 0..40 { for k in 0..2 { let a = Instant::now(); for ie in 0..5 { s += if k == 0 { old::walk::walk_centre_stop_fill_bm(&t, &p, ie, 100.0, 1.0, tick, 4, &gc, 0, 100.0, 300.0, 50.0, i64::MIN, old::walk::TakerFill::NONE, None, None).unwrap().net } else { new::walk::walk_centre_stop_fill_bm(&t, &p, ie, 100.0, 1.0, tick, 4, &gc, 0, 100.0, 300.0, 50.0, i64::MIN, new::walk::TakerFill::NONE, None, None).unwrap().net } } e[k] = e[k].min(a.elapsed().as_secs_f64()) } }
    println!("a walk of 400 000 prints, best of 40: master {:.3} ms, branch {:.3} ms ({s:.0})", e[0] * 200.0, e[1] * 200.0);
    // and the short one, where one more test could show
    let mut e = [f64::INFINITY; 2]; for _ in 0..40 { for k in 0..2 { let a = Instant::now(); for i in 0..200_000usize { let ie = i % 1000; s += if k == 0 { old::walk::walk_centre_stop_fill_bm(&t[..ie + 60], &p[..ie + 60], ie, 100.0, 1.0, tick, 4, &gc, 0, 100.0, 300.0, 50.0, i64::MIN, old::walk::TakerFill::NONE, None, None).unwrap().net } else { new::walk::walk_centre_stop_fill_bm(&t[..ie + 60], &p[..ie + 60], ie, 100.0, 1.0, tick, 4, &gc, 0, 100.0, 300.0, 50.0, i64::MIN, new::walk::TakerFill::NONE, None, None).unwrap().net } } e[k] = e[k].min(a.elapsed().as_secs_f64()) } }
    println!("a walk of 60 prints, best of 40: master {:.1} ns, branch {:.1} ns ({s:.0})", e[0] / 2e-4, e[1] / 2e-4);
}
