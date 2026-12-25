// TK-1125 critic (H-550), blind counts on the vendor's liquidation list and the mark rows. No tape, no price after a row, no $ of a burst.
// The exchange's rule (event-data-fitness 1.3): a window opens with an order at E - 1007 ms, the row shows the LAST order (trade time T) of it. E - T < 900: at least two orders, the first at E - 1007, the rest hidden; 900 - 1100: exactly one order; over 1100: a late row, what is behind it is not known.
use std::{collections::{BTreeMap, BTreeSet, HashSet}, fs};
#[derive(Clone, Copy)] struct L { e: i64, t: i64, up: bool, usd: f64 }
const DAY: i64 = 86_400_000;
fn marks(s: &str) -> Vec<(i64, f64, f64)> { let mut v = vec![]; for d in ["/dev/shm/tk1125-mark", "/dev/shm/tk1125-mev-mark"] { for r in fs::read(format!("{d}/{s}.mk")).unwrap_or_default().chunks_exact(24) { let g = |a: usize| i64::from_le_bytes(r[a..a + 8].try_into().unwrap()); v.push((g(0), g(8) as f64 / 1e8, g(16) as f64 / 1e8)); } } v.sort_by_key(|x: &(i64, f64, f64)| x.0); v.dedup_by_key(|x| x.0); v }
fn day_of(s: &str) -> i64 { let (y, m, d) = (s[0..4].parse::<i64>().unwrap(), s[5..7].parse::<i64>().unwrap(), s[8..10].parse::<i64>().unwrap()); let y2 = if m <= 2 { y - 1 } else { y }; let era = y2 / 400; let yoe = y2 - era * 400; let mp = (m + 9) % 12; let doy = (153 * mp + 2) / 5 + d - 1; era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468 }
#[derive(Default)] struct G { n: usize, coins: BTreeSet<usize>, cd: BTreeSet<(usize, i64)>, blk: BTreeSet<i64> }
fn main() {
    let dir = "/dev/shm/tk1125-critic-who"; let names: Vec<String> = fs::read_to_string(format!("{dir}/liq.names")).unwrap().lines().map(String::from).collect();
    let mut liq: Vec<Vec<L>> = vec![vec![]; names.len()]; for r in fs::read(format!("{dir}/liq.bin")).unwrap().chunks_exact(48) { let g = |a: usize| f64::from_le_bytes(r[a * 8..a * 8 + 8].try_into().unwrap()); liq[g(0) as usize].push(L { e: g(1) as i64, t: g(2) as i64, up: g(3) > 0.0, usd: g(4) * g(5) }); }
    let files: HashSet<i64> = fs::read_dir("/data/liq-vendor/all").unwrap().filter_map(|e| { let n = e.unwrap().file_name().into_string().unwrap(); (n.as_str() >= "2026-10-01").then(|| day_of(&n) * 24 + n[11..13].parse::<i64>().unwrap()) }).collect();
    let mut any: Vec<i64> = liq.iter().flatten().map(|l| l.t).collect(); any.sort_unstable();
    // a: the list itself
    let (mut n, mut lag, mut gap, mut edge, mut per, mut both, mut sm) = (0usize, [0usize; 4], i64::MAX, 0usize, BTreeMap::<usize, usize>::new(), 0usize, [0.0f64; 2]);
    let mut fine = BTreeMap::<i64, usize>::new(); let mut phase = [[0usize; 5]; 2];
    let bin = |x: i64| match x { 0..=39 => 0, 40..=89 => 1, 90..=249 => 2, 250..=299 => 3, _ => 4 };
    for (i, v) in liq.iter().enumerate() { if names[i] == "LYNUSDT" { continue }
        for w in v.windows(2) { let g = w[1].e - w[0].e; gap = gap.min(g); if g < 1100 { edge += 1 } }
        let mut sec: BTreeMap<i64, (usize, bool, bool)> = BTreeMap::new();
        for l in v { n += 1; let g = l.e - l.t; lag[if g < 900 { 0 } else if g <= 1100 { 1 } else if g <= 2000 { 2 } else { 3 }] += 1; *fine.entry(g.clamp(-100, 3000).div_euclid(100) * 100).or_default() += 1; let s = sec.entry(l.t.div_euclid(1000)).or_default(); s.0 += 1; if l.up { s.1 = true } else { s.2 = true }
            if g < 900 { phase[0][bin((l.e - 1007).rem_euclid(1000))] += 1; sm[0] += l.usd } else if g <= 1100 { phase[1][bin(l.t.rem_euclid(1000))] += 1; sm[1] += l.usd } }
        for s in sec.values() { *per.entry(s.0).or_default() += 1; if s.1 && s.2 { both += 1 } } }
    println!("a. rows {n}; hours with a file {} of {}; rows of one coin (both sides) in one second of trade time {per:?}, both sides in one second {both}; the least gap of event times of a coin {gap} ms, gaps under 1100 ms {edge}", files.len(), (day_of("2026-12-10") - day_of("2026-10-01")) * 24 + 20);
    println!("   E - T under 900 / 900 - 1100 / 1100 - 2000 / over 2000 ms: {lag:?}; by 100 ms {fine:?}");
    println!("   ms after the whole second [0-40, 40-90, 90-250, 250-300, 300+]: first order of a window of two and more {:?}; the only order of a window {:?}; mean $ of the shown order {:.0} / {:.0}", phase[0], phase[1], sm[0] / lag[0] as f64, sm[1] / lag[1] as f64);
    // the big rows
    let end = day_of("2026-12-10") * DAY + 20 * 3_600_000; let first = day_of("2026-10-01"); let mut g: BTreeMap<(usize, &str), G> = BTreeMap::new(); let sz = ["0.3 - 1", "1 - 1.5", "1.5 - 2", "2 - 2.9", "cap"];
    let mut cross = [[0usize; 4]; 6]; let mut prev = [0usize; 3]; let mut l1ms = [0usize; 5];
    let mut coins: Vec<String> = fs::read_dir("/dev/shm/tk1125-mark").unwrap().filter_map(|e| e.unwrap().file_name().into_string().unwrap().strip_suffix(".mk").map(String::from)).collect(); coins.sort();
    for (ci, c) in coins.iter().enumerate() { if c == "LYNUSDT" { continue } let empty = vec![]; let v = names.iter().position(|x| x == c).map_or(&empty, |i| &liq[i]);
        for w in marks(c).windows(2) { let (p, x) = (w[0], w[1]); if x.0 >= end || x.0 < first * DAY { continue } let mv = (x.1 / p.1 - 1.0) * 100.0; let a = mv.abs(); let cap = (a - 3.0).abs() < 0.005; if x.0 - p.0 > 1500 || (x.1 / x.2 - 1.0).abs() > 0.15 && !cap { continue }
            // round prices: step = 10^k / 10
            let k = x.1.log10().floor(); let st = 10f64.powf(k - 1.0); let st5 = st / 2.0; let cr = |s: f64| (p.1 / s).floor() != (x.1 / s).floor(); let b = if a < 0.05 { 0 } else if a < 0.3 { 1 } else if a < 1.0 { 2 } else if a < 2.0 { 3 } else if a < 2.9 { 4 } else { 5 };
            cross[b][0] += 1; cross[b][1] += usize::from(cr(st)); cross[b][2] += usize::from(cr(st5)); cross[b][3] += usize::from(st / x.1 * 100.0 <= a);
            if a < 0.3 { continue } let z = if a < 1.0 { 0 } else if a < 1.5 { 1 } else if a < 2.0 { 2 } else if a < 2.9 { 3 } else { 4 }; let s = x.0.div_euclid(1000) * 1000; let up = mv > 0.0; let d = s.div_euclid(DAY);
            let lo = v.partition_point(|l| l.e < s); let near: Vec<L> = v[lo..].iter().take_while(|l| l.e < s + 25_000).copied().collect();
            let shown = near.iter().any(|l| l.up == up && (s..s + 1000).contains(&l.t)); let opp = near.iter().any(|l| l.up != up && (s..s + 1000).contains(&l.t));
            let firstin = |a: i64, b: i64| near.iter().any(|l| l.e - l.t < 900 && (s + a..s + b).contains(&(l.e - 1007)));
            let hid = |a: i64, b: i64| near.iter().any(|l| l.e - l.t < 900 && l.e - 1007 < s + b && l.t > s + a);
            let late = |a: i64, b: i64| near.iter().any(|l| l.e - l.t > 1100 && l.t < s + b && l.e > s + a);
            let q = any.partition_point(|&t| t < s); let alive = q > 0 && any[q - 1] >= s - 60_000; let file = files.contains(&(s + 1100).div_euclid(3_600_000));
            let mut add = |k: &'static str| { let y = g.entry((z, k)).or_default(); y.n += 1; y.coins.insert(ci); y.cd.insert((ci, d)); y.blk.insert((d - first) / 3); };
            add("0 all");
            if shown { add("1 L1"); let hidden = hid(0, 1000) || firstin(0, 1000); if late(0, 1000) { add("1c late row about") } else if hidden { add("1b two and more orders") } else { add("1a the shown order is the only one") }
                if z > 0 { for l in near.iter().filter(|l| l.up == up && (s..s + 1000).contains(&l.t)) { l1ms[bin(l.t - s)] += 1 } } }
            else { add("2 L0 by the page's words, silent and no file included");
                if !file { add("2a no file of the hour") } else if !alive { add("2b silent 60 s") } else { add("3 L0 of the page");
                    if firstin(0, 1000) { add("3a an order did stand in the second, hidden (window opened there)") } else if late(0, 1000) { add("3c late row about, not known") } else if hid(0, 1000) { add("3b a window open over it, hidden orders possible") } else if opp { add("3d the other side only, nothing hidden") } else { add("3e clean: no order of either side in the second") }
                    if !(firstin(0, 300) || hid(0, 300) || late(0, 300)) { add("3f no order of our side in the first 300 ms") } } }
            if z > 0 { prev[0] += 1; }
        } }
    println!("\nbig rows by the size of the row, %: rows / coins / coin-days / blocks"); let keys: BTreeSet<&str> = g.keys().map(|k| k.1).collect();
    for k in keys { print!("{k:72}"); for z in 0..5 { let y = g.get(&(z, k)); print!(" | {} {}", sz[z], y.map_or("0".into(), |y| format!("{} / {} / {} / {}", y.n, y.coins.len(), y.cd.len(), y.blk.len()))); } let mut t = G::default(); for z in 1..5 { if let Some(y) = g.get(&(z, k)) { t.n += y.n; t.coins.extend(&y.coins); t.cd.extend(&y.cd); t.blk.extend(&y.blk); } } println!(" | 1 % and more: {} / {} / {} / {}", t.n, t.coins.len(), t.cd.len(), t.blk.len()); }
    println!("shown rows of our side in L1, 1 % and more, ms [0-40, 40-90, 90-250, 250-300, 300+] {l1ms:?}");
    println!("\nround prices by the size of the row [<0.05, 0.05-0.3, 0.3-1, 1-2, 2-2.9, cap]: rows, cross 10^k/10, cross its half, the step is no larger than the row (crosses always): {cross:?}"); let _ = prev;
}
