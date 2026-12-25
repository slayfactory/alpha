// TK-1125 critic of H-555, 25.12.2026: the spot's OWN way for the rows of sign.tsv, from the spot tapes on disk (last price every 100 ms). Blind: nothing after the send (+ 342 ms), no $.
// in: sign.tsv (coin s w), /dev/shm/tk1125-spot-tape/<venue>/<sym>.{bin,hours}. out: spot.tsv, one line a row and venue.
use std::{collections::{BTreeMap, HashSet}, fs, io::Write};
fn main() {
    let mut by: BTreeMap<String, Vec<(i64, f64)>> = BTreeMap::new(); for l in fs::read_to_string("sign.tsv").unwrap().lines().skip(1) { let f: Vec<&str> = l.split('\t').collect(); by.entry(f[0].into()).or_default().push((f[1].parse().unwrap(), f[2].parse().unwrap())); }
    let mut o = String::from("coin\ts\tvenue\tsp60\tsp60lag\tsp2\tsp10\tage\n");
    let src = fs::read_to_string("/data/tk1125/mark-spot/sources.tsv").unwrap(); let mut seen: HashSet<(String, String)> = HashSet::new();
    for l in src.lines().skip(1) { let c: Vec<&str> = l.split('\t').collect(); let (sym, ven, vsym) = (c[0], c[1], c[3]); if ven == "-" || ven.contains("fut") || !seen.insert((sym.into(), ven.into())) { continue } if let Some(rows) = by.get(sym) {
        let dir = format!("/dev/shm/tk1125-spot-tape/{ven}/{vsym}"); let Ok(h) = fs::read_to_string(format!("{dir}.hours")) else { continue }; let hs: HashSet<i64> = h.split_whitespace().filter_map(|x| x.parse().ok()).collect(); let b = fs::read(format!("{dir}.bin")).unwrap_or_default();
        let mut v: Vec<(i64, f64)> = b.chunks_exact(16).map(|r| (i64::from_le_bytes(r[0..8].try_into().unwrap()), f64::from_le_bytes(r[8..16].try_into().unwrap()))).collect(); v.sort_by_key(|x| x.0);
        let last = |x: i64| { let i = v.partition_point(|r| r.0 <= x); if i == 0 || x - v[i - 1].0 > 60_000 { (0, f64::NAN) } else { v[i - 1] } };
        for &(s, w) in rows { if !hs.contains(&(s / 3_600_000)) || !hs.contains(&((s - 62_000) / 3_600_000)) { continue }
            let pc = |a: i64, z: i64| w * (last(s + a).1 / last(s + z).1 - 1.0) * 100.0; o += &format!("{sym}\t{s}\t{ven}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{}\n", pc(342, -60_000), pc(-1_750, -61_750), pc(342, -2_000), pc(342, -10_000), s + 342 - last(s + 342).0); }
    } }
    fs::File::create("spot.tsv").unwrap().write_all(o.as_bytes()).unwrap();
}
