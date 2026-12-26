// How late a print of Binance futures reaches a recorder in Tokyo (Tardis, first-of-month files): in the rush of our sends against the whole day.
use std::{collections::{BTreeMap, BTreeSet}, fs, io::{BufRead, BufReader}, process::{Command, Stdio}, sync::Mutex, sync::atomic::{AtomicUsize, Ordering}};
fn q(v: &mut Vec<f64>) -> String { if v.is_empty() { return "-".into() } v.sort_by(f64::total_cmp); let g = |p: f64| v[((v.len() - 1) as f64 * p) as usize]; format!("n {} | 5% {:.1} | 25% {:.1} | half {:.1} | 75% {:.1} | 90% {:.1} | 99% {:.1}", v.len(), g(0.05), g(0.25), g(0.5), g(0.75), g(0.9), g(0.99)) }
fn main() {
    let days = [("10", 1_790_812_800_000i64), ("11", 1_793_491_200_000), ("12", 1_796_083_200_000)];
    let mut by: BTreeMap<(usize, String), Vec<(i64, bool, bool)>> = BTreeMap::new(); let mut seen = BTreeSet::new();
    for l in fs::read_to_string("/data/tk1125/exit-ahead/out/orders.tsv").unwrap().lines().skip(1) { let f: Vec<&str> = l.split('\t').collect(); let t: i64 = f[4].parse().unwrap(); if let Some(d) = days.iter().position(|d| t >= d.1 && t < d.1 + 86_400_000) { if seen.insert((f[2].to_string(), t)) { by.entry((d, f[2].into())).or_default().push((t, f[9] == "1", f[10] == "1")); } } }
    let ks: Vec<_> = by.keys().cloned().collect(); let nx = AtomicUsize::new(0); let out = Mutex::new((vec![], vec![], vec![], vec![], vec![0usize; 3], vec![], vec![]));
    println!("coin-days {} sends {}", ks.len(), seen.len());
    std::thread::scope(|s| { for _ in 0..4 { s.spawn(|| loop { let j = nx.fetch_add(1, Ordering::Relaxed); if j >= ks.len() { break } let (d, c) = &ks[j]; let p = format!("/dev/shm/tk1125-late/{}-{c}.csv.gz", days[*d].0);
        let url = format!("https://datasets.tardis.dev/v1/binance-futures/trades/2026/{}/01/{c}.csv.gz", days[*d].0); let ok = Command::new("curl").args(["-sfL", "-m", "60", "-o", &p, &url]).status().unwrap().success(); if !ok { println!("no file {c} {}", days[*d].0); continue }
        let ch = Command::new("zcat").arg(&p).stdout(Stdio::piped()).spawn().unwrap(); let (mut day, mut send, mut mx, mut first) = (vec![], vec![], vec![], vec![]); let v = &by[&ks[j]]; let mut last: Vec<Option<f64>> = vec![None; v.len()]; let mut worst = vec![0f64; v.len()]; let mut fst: Vec<Option<f64>> = vec![None; v.len()]; let mut n = 0u64;
        for l in BufReader::new(ch.stdout.unwrap()).lines().skip(1) { let l = l.unwrap(); let mut f = l.split(',').skip(2); let t: i64 = f.next().unwrap().parse().unwrap(); let r: i64 = f.next().unwrap().parse().unwrap(); let late = (r - t) as f64 / 1000.0; n += 1; if n % 20 == 0 { day.push(late) }
            let ms = t / 1000; for (i, o) in v.iter().enumerate() { if ms <= o.0 && ms > o.0 - 24 { last[i] = Some(late); worst[i] = worst[i].max(late) } if ms == o.0 && fst[i].is_none() { fst[i] = Some(late) } } }
        for (i, l) in last.iter().enumerate() { if let Some(x) = l { send.push(*x); mx.push(worst[i]); } if let Some(x) = fst[i] { first.push(x) } }
        let mut fine = vec![]; let mut fill = vec![]; for (i, o) in v.iter().enumerate() { if let Some(x) = fst[i] { if o.1 { fine.push(x) } if o.2 { fill.push(x) } } }
        let _ = fs::remove_file(&p); let mut g = out.lock().unwrap(); g.0.append(&mut day); g.1.append(&mut send); g.2.append(&mut mx); g.3.append(&mut first); g.5.append(&mut fine); g.6.append(&mut fill); }); } });
    let mut g = out.into_inner().unwrap(); println!("whole day (every 20th print)       {}", q(&mut g.0)); println!("first print of the send's own ms   {}", q(&mut g.3)); println!("last print of the 24 ms before     {}", q(&mut g.1)); println!("latest print of those 24 ms        {}", q(&mut g.2)); println!("fine step, first of the send's ms  {}", q(&mut g.5)); println!("filled orders, the same            {}", q(&mut g.6));
    for b in [2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 20.0] { println!("<= {b} ms: {:.0} of 100 sends", 100.0 * g.3.iter().filter(|x| **x <= b).count() as f64 / g.3.len().max(1) as f64); }
}
