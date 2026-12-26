const D: i64 = 86_400_000;
fn date(d: i64) -> String { let z = d + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097); let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", yoe + era * 400 + i64::from(m <= 2)) }
fn pipe(b: &[u8]) -> Vec<u8> { let mut c = Command::new("zstd").args(["-dcq"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap(); let mut i = c.stdin.take().unwrap(); let mut o = vec![]; std::thread::scope(|s| { s.spawn(move || { let _ = i.write_all(b); }); c.stdout.take().unwrap().read_to_end(&mut o).unwrap(); }); c.wait().unwrap(); o }
#[derive(Clone, Copy)] struct P { t: i64, p: i64, sell: bool }
fn day(coin: &str, d: i64) -> Vec<P> {
    let Ok(b) = fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))) else { return vec![] }; assert_eq!(&b[0..4], b"TK42");
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let (n, ca) = (u(28), u(68)); let a = pipe(&b[96..96 + ca]);
    let mut i = 16; let get = |i: &mut usize| { let (mut v, mut s) = (0u64, 0); loop { let c = a[*i]; *i += 1; v |= u64::from(c & 127) << s; if c < 128 { return v } s += 7 } };
    let mut p = i64::from_le_bytes(a[0..8].try_into().unwrap()); let g = i64::from_le_bytes(a[8..16].try_into().unwrap()); let mut t = d * D; let mut o = Vec::with_capacity(n);
    for _ in 0..n { let z = get(&mut i); let w = get(&mut i); p += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; t += (w >> 1) as i64; o.push(P { t, p, sell: w & 1 == 1 }) } o
}
const FEE: f64 = 0.000_49; const MK: f64 = 1.4e-4; const TK: f64 = 3.5e-4;
/// The prints one moment needs, as (t, price, a sale).
type Q = Vec<(i64, f64, bool)>;
fn cut(v: &[P], ts: i64) -> Q { let a = v.partition_point(|x| x.t < ts - 62_000); let lo = v.partition_point(|x| x.t <= ts).saturating_sub(1).max(a); let base = ts + 75_100; let mut o = vec![]; let (mut s, mut b) = (0, 0); for x in &v[lo..] { if x.t > ts + 120_000 { break } if x.t > base && s > 0 && b > 0 && x.t > s && x.t > b { break } if x.t > base { if x.sell { if s == 0 { s = x.t } } else if b == 0 { b = x.t } } o.push((x.t, x.p as f64 / 1e8, x.sell)); } o }
#[derive(Clone, Copy, Default)] struct Lot { pnl: f64, usd: f64, tf: i64, to: i64, stop: bool, px: f64, st: f64, n: usize }
/// parts = (price, weight); stop = Some(one price) or None (live's distance from each part)
fn play(q: &Q, o: &P0, fl: i64, parts: &[(f64, f64)], stop: Option<f64>, risk: f64) -> Option<Lot> {
    let at = o.ts + fl; let buy = o.sd > 0.0; let s_of = |p: f64| stop.unwrap_or(p * (1.0 - o.sd * o.d));
    let tot: f64 = parts.iter().map(|&(p, w)| w * (o.sd * (p - s_of(p)) / p + FEE)).sum(); let ws: f64 = parts.iter().map(|p| p.1).sum(); let unit = (risk / tot).min(500.0 / ws);
    let k0 = q.partition_point(|x| x.0 <= at); let mut f: Vec<(usize, f64, f64)> = vec![];
    for &(p, w) in parts { if k0 > 0 && q[k0 - 1].0 >= o.ts - 62_000 && o.sd * (q[k0 - 1].1 - p) < -1e-12 { continue } if let Some(k) = (k0..q.len()).take_while(|&k| q[k].0 <= at + 5_000).find(|&k| q[k].2 == buy && o.sd * (q[k].1 - p) < -1e-12) { f.push((k, p, w * unit)) } }
    let i0 = f.iter().map(|x| x.0).min()?; let tf = q[i0].0;
    let out = |from: usize, filled: i64, st: f64| -> (bool, i64) { match (from..q.len()).take_while(|&k| q[k].0 <= tf + 10_000).find(|&k| o.sd * (q[k].1 - st) <= 0.0) { Some(k) => (true, q[k].0.max(filled + fl) + fl), None => (false, tf + 10_000 + fl) } };
    let price = |go: i64| -> Option<f64> { let a = q.partition_point(|x| x.0 < go); let k = (a..q.len()).find(|&k| q[k].2 == buy)?; let t = q[k].0; let mut w = q[k].1; for x in q[k..].iter().take_while(|x| x.0 == t).filter(|x| x.2 == buy) { if o.sd * (x.1 - w) < 0.0 { w = x.1 } } Some(w) };
    let common = stop.map(|s| out(i0, tf, s)); let mut l = Lot { tf, to: tf, ..Lot::default() };
    for (k, p, usd) in f { let (hit, go) = common.unwrap_or_else(|| out(k, q[k].0, s_of(p))); if common.is_some() && q[k].0 >= go { continue } let px = price(go)?; l.pnl += usd * (o.sd * (px / p - 1.0) - FEE); l.usd += usd; l.to = l.to.max(go); l.stop |= hit; l.px = px; l.st = s_of(p); l.n += 1 } Some(l)
}
