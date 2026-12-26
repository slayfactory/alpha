//! H-594 verifier: the outcome of every moment of `thin-rows.tsv` by an own reader of the tick store. No crate of the project.
//! usage: out <thin-rows.tsv> <out.tsv> <threads>
use std::{collections::BTreeMap, fs, io::{Read, Write}, process::{Command, Stdio}, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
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
struct R { i: usize, d: i64, ts: i64, rf: i64, ext: i64 }
/// fill offset ms (-1 none), refused, went on a quarter before back a quarter within 60 s, the same at 1 %, a quarter on within 1 s, furthest beyond our price in 60 s in % of it, ms of the outcome
fn one(v: &[P], r: &R) -> String {
    let beyond = |p: i64| r.d * (p - r.ext); let way = r.d * (r.ext - r.rf);
    let i0 = v.partition_point(|x| x.t <= r.ts + 4); let last = v[..i0].last().filter(|x| x.t >= r.ts - 60_000); let refused = last.is_some_and(|x| beyond(x.p) > 0);
    let a = v.partition_point(|x| x.t < r.ts + 4); let end = r.ts + 60_000; let hit = v[a..].iter().take_while(|x| x.t <= end).position(|x| beyond(x.p) > 0 && x.sell == (r.d < 0));
    let race = |w: i64| -> (bool, i64) { let Some(k) = hit else { return (false, -1) }; for x in v[a + k..].iter().take_while(|x| x.t <= end) { let q = 4 * beyond(x.p); if q >= w { return (true, x.t - r.ts) } if q <= -w { return (false, x.t - r.ts) } } (false, -1) };
    let (f, tf) = race(way); let (f1, _) = race(r.ext / 25);
    let s = v.partition_point(|x| x.t <= r.ts); let b = v[s..].iter().take_while(|x| x.t <= r.ts + 1_000).any(|x| 4 * beyond(x.p) >= way); let far = v[s..].iter().take_while(|x| x.t <= end).map(|x| beyond(x.p)).max().unwrap_or(0);
    format!("{}\t{}\t{}\t{}\t{}\t{}\t{:.5}\t{}\t{}", r.i, hit.map_or(-1, |k| v[a + k].t - r.ts), u8::from(refused), u8::from(f), u8::from(f1), u8::from(b), far as f64 / r.ext as f64 * 100.0, tf, v[s.saturating_sub(1)..].first().map_or(0, |x| x.p))
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let s = fs::read_to_string(&a[1]).unwrap(); let mut l = s.lines(); let h: Vec<&str> = l.next().unwrap().split('\t').collect(); let c = |n: &str| h.iter().position(|x| *x == n).unwrap();
    let (cc, cd, ct, cr, ce) = (c("coin"), c("d"), c("ts"), c("ref"), c("ext")); let mut by: BTreeMap<(String, i64), Vec<R>> = BTreeMap::new();
    for (i, x) in l.enumerate() { let f: Vec<&str> = x.split('\t').collect(); let r = R { i, d: f[cd].parse().unwrap(), ts: f[ct].parse().unwrap(), rf: f[cr].parse().unwrap(), ext: f[ce].parse().unwrap() }; by.entry((f[cc].into(), r.ts.div_euclid(D))).or_default().push(r) }
    let jobs: Vec<_> = by.into_iter().collect(); let next = AtomicUsize::new(0); let out = Mutex::new(Vec::new());
    std::thread::scope(|s| { for _ in 0..a[3].parse().unwrap() { s.spawn(|| loop { let k = next.fetch_add(1, Ordering::Relaxed); let Some(((coin, d), rs)) = jobs.get(k) else { break };
        let near = |e: i64| rs.iter().any(|r| if e < 0 { r.ts - 60_000 < d * D } else { r.ts + 60_000 >= (d + 1) * D });
        let mut v = if near(-1) { day(coin, d - 1) } else { vec![] }; v.extend(day(coin, *d)); if near(1) && *d < 20_805 { v.extend(day(coin, d + 1)) } assert!(v.windows(2).all(|w| w[0].t <= w[1].t));
        let got: Vec<String> = rs.iter().map(|r| one(&v, r)).collect(); out.lock().unwrap().extend(got) }); } });
    let mut o = fs::File::create(&a[2]).unwrap(); writeln!(o, "i\tfill\trefused\tfly\tfly1\tb\tfar\ttend\tplast").unwrap(); for x in out.into_inner().unwrap() { writeln!(o, "{x}").unwrap() }
}
