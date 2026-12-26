use std::{collections::BTreeMap, fs, io::{Read, Write}, process::{Command, Stdio}, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
const DAY: i64 = 86_400_000;
fn unz(b: &[u8]) -> Vec<u8> { let mut c = Command::new("zstd").args(["-dcq"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap(); let mut i = c.stdin.take().unwrap(); let b = b.to_vec(); let h = std::thread::spawn(move || { let _ = i.write_all(&b); }); let mut o = vec![]; c.stdout.take().unwrap().read_to_end(&mut o).unwrap(); h.join().unwrap(); c.wait().unwrap(); o }
fn get(b: &[u8], i: &mut usize) -> u64 { let (mut r, mut s) = (0u64, 0); loop { let c = b[*i]; *i += 1; r |= u64::from(c & 0x7f) << s; if c < 0x80 { return r; } s += 7; } }
fn date(d: i64) -> String { let z = d + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097); let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", if m <= 2 { yoe + era * 400 + 1 } else { yoe + era * 400 }) }
#[derive(Clone, Copy)]
struct P { t: i64, p: i64, v: f64, bm: bool }
fn day(coin: &str, d: i64) -> Option<Vec<P>> { let b = fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))).ok()?; if &b[0..4] != b"TK42" { return None; } let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let step = u64::from_le_bytes(b[80..88].try_into().unwrap()); let (n, ca, qd) = (u(28), u(68), u(76)); let raw = unz(&b[96..96 + ca]); let q = unz(&b[96 + ca..]);
    let mut px = i64::from_le_bytes(raw[0..8].try_into().unwrap()); let g = u64::from_le_bytes(raw[8..16].try_into().unwrap()) as i64; let (mut off, mut i, mut j) = (0u64, 16, 0); let mut o = Vec::with_capacity(n); for _ in 0..n { let z = get(&raw, &mut i); px += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; let w = get(&raw, &mut i); off += w >> 1; let k = get(&q, &mut j) * step; o.push(P { t: d * DAY + off as i64, p: px, v: px as f64 / 1e8 * k as f64 / 10f64.powi(qd as i32), bm: w & 1 == 1 }); } Some(o) }
impl P { fn v2(&self) -> f64 { self.p as f64 / 1e8 } }
struct O { g: usize, mon: String, coin: String, sd: f64, ts: i64, p: f64, m1: f64 }
// a row: grid, month, coin, time, per variant None | Some(usd, worst part known, added)
type Row = (usize, String, String, i64, Vec<Option<(f64, bool, f64)>>);
fn main() {
    let want = std::env::args().nth(1).unwrap(); let th: usize = std::env::args().nth(2).unwrap().parse().unwrap();
    let mut by: BTreeMap<(String, i64), Vec<O>> = BTreeMap::new();
    for l in fs::read_to_string("/data/tk1125/exit-ahead/out/orders.tsv").unwrap().lines().skip(1) { let f: Vec<&str> = l.split('\t').collect(); if f[9] != want { continue } let n = |i: usize| f[i].parse::<f64>().unwrap(); let ts: i64 = f[4].parse().unwrap();
        by.entry((f[2].into(), ts.div_euclid(DAY))).or_default().push(O { g: n(0) as usize / 250, mon: f[1].into(), coin: f[2].into(), sd: n(3), ts, p: n(6), m1: n(8) }); }
    // first part, the return that calls the second (in units of the stop's distance), stop: false = stays, true = to our own price once added
    let mut va: Vec<(f64, f64, bool)> = vec![(1.0, 0.0, false)]; for f in [0.5, 0.25, 0.0] { for g in [0.5, 1.0, 2.0] { for m in [false, true] { va.push((f, g, m)) } } }
    let keys: Vec<&(String, i64)> = by.keys().collect(); let next = AtomicUsize::new(0); let out = Mutex::new(Vec::<Row>::new());
    std::thread::scope(|sc| { for _ in 0..th { sc.spawn(|| loop { let j = next.fetch_add(1, Ordering::Relaxed); if j >= keys.len() { break } let k = keys[j]; let Some(x) = day(&k.0, k.1) else { continue };
        let mut a = vec![]; for o in &by[k] { let ia = x.partition_point(|p| p.t <= o.ts + 4); let l = o.p; let mut r = vec![None; va.len()]; let push = |r: Vec<Option<(f64, bool, f64)>>| (o.g, o.mon.clone(), o.coin.clone(), o.ts, r);
            if ia > 0 && o.sd * (x[ia - 1].v2() - l) < -1e-12 { a.push(push(r)); continue }
            let Some(i) = x[ia..].iter().take_while(|p| p.t <= o.ts + 5004).position(|p| o.sd * (p.v2() - l) < -1e-12 && p.bm == (o.sd > 0.0)).map(|i| ia + i) else { a.push(push(r)); continue };
            let stop = (o.m1 / 4.0).clamp(0.3, 5.0) / 100.0; let usd = (5.0 / (stop + 0.00049)).min(500.0); let tf = x[i].t;
            // market order at ms t: worst print of the taking side in the first ms that has one; sell = our way out
            let mkt = |t: i64, sell: bool| -> Option<(i64, f64)> { let side = (o.sd > 0.0) == sell; let b = x.partition_point(|p| p.t < t); let z = x[b..].iter().find(|p| p.bm == side)?; let it = x[b..].iter().skip_while(|p| p.t < z.t).take_while(|p| p.t == z.t).filter(|p| p.bm == side).map(|p| o.sd * (p.v2() / l - 1.0)); Some((z.t, if sell { it.fold(f64::MAX, f64::min) } else { it.fold(f64::MIN, f64::max) })) };
            // way out: a print at or beyond lv from ms t0 on, else the clock
            let leave = |t0: i64, lv: f64| -> i64 { let b = x.partition_point(|p| p.t < t0); x[b..].iter().take_while(|p| p.t <= tf + 10_000).find(|p| o.sd * (p.v2() / l - 1.0) <= lv).map_or(tf + 10_004, |p| p.t.max(tf + 4) + 4) };
            let g0 = leave(tf, -stop); let Some((z0, w0)) = mkt(g0, true) else { a.push(push(r)); continue };
            for (n, (f, g, m)) in va.iter().enumerate() { if n == 0 { r[0] = Some((usd * (w0 - 0.00049), g0 < tf + 10_004, 0.0)); continue }
                let add = x[i..].iter().take_while(|p| p.t <= tf + 10_000).find(|p| o.sd * (p.v2() / l - 1.0) >= g * stop).map(|p| p.t.max(tf + 4) + 4).filter(|t| *t < g0).and_then(|t| mkt(t, false)).filter(|(t, _)| *t < z0);
                let Some((ta, pa)) = add else { if *f > 0.0 { r[n] = Some((usd * f * (w0 - 0.00049), g0 < tf + 10_004, 0.0)) } continue };
                let (ge, we) = if *m { let ge = leave(ta + 4, 0.0).min(g0); let Some((_, w)) = mkt(ge, true) else { continue }; (ge, w) } else { (g0, w0) };
                // the added part is paid from its own price: both ways by the market
                let own = (1.0 + o.sd * we) / (1.0 + o.sd * pa) - 1.0; r[n] = Some((usd * (f * (we - 0.00049) + (1.0 - f) * (o.sd * own - 0.0007)), ge < tf + 10_004, usd * (1.0 - f) * (o.sd * own - 0.0007))); }
            a.push(push(r)); }
        out.lock().unwrap().append(&mut a); }); } });
    let mut v = out.into_inner().unwrap(); v.sort_by_key(|r| (r.0, r.3));
    println!("orders {}\n| first part | the second at | stop after it | lots | $ | minuses | $ per 1 $ of minuses | won | plus / minus | worst | fall | lots with the second part | its own $ | Oct / Nov / Dec | without 3 best coins | less live, 95 % by coin-days | less live at the first part's size |", v.len()); println!("|{}", "---|".repeat(17));
    for (c, (f, gg, mv)) in va.iter().enumerate() { let (mut s, mut m, mut pl, mut np, mut nm, mut w, mut dd, mut n, mut na, mut sa) = (0.0, 0.0, 0.0, 0.0f64, 0.0f64, 0.0f64, 0.0, 0.0f64, 0.0, 0.0); let mut mon: BTreeMap<&str, f64> = BTreeMap::new(); let mut coin: BTreeMap<&str, f64> = BTreeMap::new(); let mut cd: BTreeMap<(&str, i64), (f64, f64)> = BTreeMap::new();
        for g in 0..4 { let (mut e, mut p, mut d) = (0.0f64, 0.0f64, 0.0f64); for r in v.iter().filter(|r| r.0 == g) { let u0 = r.4[0].map_or(0.0, |x| x.0); let u1 = r.4[c].map_or(0.0, |x| x.0); let q = cd.entry((&r.2, r.3.div_euclid(DAY))).or_default(); q.0 += (u1 - u0) / 4.0; q.1 += (u1 - f * u0) / 4.0; let Some((u, _, ad)) = r.4[c] else { continue };
            n += 0.25; s += u / 4.0; if ad != 0.0 { na += 0.25; sa += ad / 4.0 } e += u; p = p.max(e); d = d.max(p - e); if u < 0.0 { m += u / 4.0; nm += 0.25 } else { pl += u / 4.0; np += 0.25 } w = w.min(u); *mon.entry(&r.1).or_default() += u / 4.0; *coin.entry(&r.2).or_default() += u / 4.0; } dd += d / 4.0 }
        let mut co: Vec<f64> = coin.values().copied().collect(); co.sort_by(f64::total_cmp); let b3: f64 = co.iter().rev().take(3).sum(); let band = |i: usize| { let d: Vec<f64> = cd.values().map(|x| if i == 0 { x.0 } else { x.1 }).collect(); let a: f64 = d.iter().sum(); let e = d.iter().map(|x| x * x).sum::<f64>().sqrt() * 1.96; format!("{a:+.0} [{:.0} .. {:.0}]", a - e, a + e) };
        println!("| {f} | {gg} | {} | {n:.0} | {s:.0} | {m:.0} | {:.2} | {:.0} | {:.2} | {w:.1} | {dd:.0} | {na:.0} | {sa:.0} | {:?} | {:.0} | {} | {} |", if *mv { "to our price" } else { "stays" }, s / -m, 100.0 * np / n, (pl / np) / (-m / nm), mon.values().map(|x| x.round() as i64).collect::<Vec<_>>(), s - b3, band(0), band(1)); }
}
