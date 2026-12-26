include!("com.rs");
struct Bk { b: Vec<u8>, tick: u64, lot: u64, pu: f64, qu: f64, cover: Vec<(i64, i64)>, idx: Vec<(i64, i64, usize, usize, usize, usize, usize)>, snap: bool }
fn bk(f: &str) -> Option<Bk> { let b = std::fs::read(f).ok()?; if b.len() < 80 { return None } let u4 = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let u8_ = |o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap()); assert!(&b[..4] == b"TKBK");
    let (nb, ns, nw) = (u4(40), u4(44), u8_(72) as usize); let mut o = 80 + nb * 8; let cover = (0..nw).map(|k| (u8_(o + 16 * k) as i64, u8_(o + 16 * k + 8) as i64)).collect(); o += nw * 16;
    let idx = (0..ns).map(|k| { let q = o + 48 * k; (u8_(q) as i64, u8_(q + 8) as i64, u8_(q + 16) as usize, u4(q + 24), u4(q + 28), u4(q + 32), u4(q + 36)) }).collect();
    Some(Bk { tick: u8_(8), lot: u8_(16), pu: 10f64.powi(b[6].into()), qu: 10f64.powi(b[7].into()), snap: u8_(48) != 0, cover, idx, b }) }
type Side = BTreeMap<u64, u64>;
/// the messages of [a, b] one after another: `f(time, bids, asks)` after each; the first call is the state at `a`
fn run(k: &Bk, a: i64, b: i64, mut f: impl FnMut(i64, &Side, &Side)) { if !k.snap { return }
    let from = k.idx.iter().rposition(|e| e.0 <= a).unwrap_or(0); let mut side = [Side::new(), Side::new()]; let mut told = false; let mut seen: Option<i64> = None;
    for (n, s) in k.idx.iter().enumerate().skip(from) { if s.0 > b { break }
        let ck = unz(&k.b[s.2..s.2 + s.3], s.4); let de = unz(&k.b[s.2 + s.3..s.2 + s.3 + s.5], s.6); if n == from { let mut i = 0; for m in &mut side { let c = vi(&ck, &mut i); let mut p = 0; for _ in 0..c { p += vi(&ck, &mut i); let q = vi(&ck, &mut i); m.insert(p, q); } } seen = Some(s.1); }
        let (mut j, mut c, mut last) = (0, 0u64, s.1);
        while j < de.len() { let mut i = j; let t = last + vi(&de, &mut i) as i64; if t > b { break } if t > a && !told { told = true; f(seen.unwrap_or(a), &side[0], &side[1]); }
            let h = vi(&de, &mut i); if h & 1 == 1 { side[0].clear(); side[1].clear(); } for _ in 0..h >> 1 { let x = vi(&de, &mut i); let z = x >> 1; c = if z & 1 == 0 { c + (z >> 1) } else { c - (z >> 1) - 1 }; let q = vi(&de, &mut i); let m = &mut side[usize::from(x & 1 == 0)]; if q == 0 { m.remove(&c); } else { m.insert(c, q); } }
            last = t; j = i; seen = Some(t); if t > a { f(t, &side[0], &side[1]); } } }
    if !told { if let Some(t) = seen { f(t, &side[0], &side[1]); } } }
fn hour(t: i64) -> String { let h = t.div_euclid(3_600_000); format!("{}-{:02}", date(h.div_euclid(24)), h.rem_euclid(24)) }
