// TK-1125: the autumn's lateness rows (late.rs, crowd.rs) again for 1 February .. 1 July 2026, the autumn beside them in the same run.
// Tardis free first-of-month trades are streamed (curl | zcat), no raw file is written. `late_fj count` prints the sends and reads nothing late.
use std::{collections::{BTreeMap, BTreeSet}, fs, io::{BufRead, BufReader, Read, Write}, process::{Command, Stdio}, sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex}};
const DAYS: [(&str, i64); 9] = [("2026-02", 1_769_904_000_000), ("2026-03", 1_772_323_200_000), ("2026-04", 1_775_001_600_000), ("2026-05", 1_777_593_600_000), ("2026-06", 1_780_272_000_000), ("2026-07", 1_782_864_000_000), ("2026-10", 1_790_812_800_000), ("2026-11", 1_793_491_200_000), ("2026-12", 1_796_083_200_000)];
const AUT: usize = 6;
const DAY: i64 = 86_400_000;
const CL: [usize; 5] = [1, 10, 100, 300, 1000];

#[derive(Clone)]
struct S { d: usize, c: String, t: i64, px: f64, fine: bool, fill: bool }
#[derive(Clone, Copy, Default)]
struct R { first: Option<f64>, at: f64, last: Option<f64>, worst: f64 }

fn day_of(t: i64) -> Option<usize> { DAYS.iter().position(|d| (d.1..d.1 + DAY).contains(&t)) }
fn sends() -> Vec<S> {
    let mut m: BTreeMap<(usize, String, i64), S> = BTreeMap::new();
    for p in [0, 250, 500, 750] {
        for l in fs::read_to_string(format!("/data/tk1125/assembly/lots/fj/p{p}/blow-orders.tsv")).unwrap().lines().skip(1) {
            let f: Vec<&str> = l.split('\t').collect();
            // version 1 (live's limit, one clock) and version 4 (0.05 % short); t_order 0 = never sent
            if !(f[0] == "3404" || f[0] == "7101") || f[8] == "0" { continue }
            let t: i64 = f[7].parse().unwrap();
            let Some(d) = day_of(t).filter(|d| *d < AUT) else { continue };
            let s = m.entry((d, f[3].into(), t)).or_insert(S { d, c: f[3].into(), t, px: f[11].parse().unwrap(), fine: false, fill: false });
            if f[0] == "3404" && f[10] == "filled" { s.fill = true }
        }
    }
    // the autumn page's sends, unchanged
    for l in fs::read_to_string("/data/tk1125/exit-ahead/out/orders.tsv").unwrap().lines().skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        let t: i64 = f[4].parse().unwrap();
        let Some(d) = day_of(t).filter(|d| *d >= AUT) else { continue };
        m.entry((d, f[2].into(), t)).or_insert(S { d, c: f[2].into(), t, px: f[6].parse().unwrap(), fine: f[9] == "1", fill: f[10] == "1" });
    }
    m.into_values().collect()
}

fn unz(b: &[u8]) -> Vec<u8> { let mut c = Command::new("zstd").args(["-dcq"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap(); let mut i = c.stdin.take().unwrap(); let b = b.to_vec(); let h = std::thread::spawn(move || { let _ = i.write_all(&b); }); let mut o = vec![]; c.stdout.take().unwrap().read_to_end(&mut o).unwrap(); h.join().unwrap(); c.wait().unwrap(); o }
fn get(b: &[u8], i: &mut usize) -> u64 { let (mut r, mut s) = (0u64, 0); loop { let c = b[*i]; *i += 1; r |= u64::from(c & 0x7f) << s; if c < 0x80 { return r; } s += 7; } }
fn date(d: i64) -> String { let z = d + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097); let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", if m <= 2 { yoe + era * 400 + 1 } else { yoe + era * 400 }) }
// the tick store (read only): the print times of a coin-day and its price step
fn store(coin: &str, d: i64) -> Option<(Vec<i64>, f64)> {
    let b = fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))).ok()?;
    if &b[0..4] != b"TK42" { return None }
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize;
    let (n, ca) = (u(28), u(68));
    let raw = unz(&b[96..96 + ca]);
    let step = u64::from_le_bytes(raw[8..16].try_into().unwrap()) as f64 / 1e8;
    let (mut off, mut i, mut t) = (0u64, 16, Vec::with_capacity(n));
    for _ in 0..n { get(&raw, &mut i); off += get(&raw, &mut i) >> 1; t.push(d * DAY + off as i64) }
    Some((t, step))
}

// every row of one Tardis day file, in the order of arrival: (exchange ms, ms late)
fn stream(month: &str, coin: &str, mut f: impl FnMut(i64, f64)) -> bool {
    let url = format!("https://datasets.tardis.dev/v1/binance-futures/trades/{}/{}/01/{coin}.csv.gz", &month[..4], &month[5..]);
    let mut c = Command::new("curl").args(["-sfL", "-m", "900", &url]).stdout(Stdio::piped()).spawn().unwrap();
    let mut z = Command::new("zcat").stdin(c.stdout.take().unwrap()).stdout(Stdio::piped()).spawn().unwrap();
    let mut rd = BufReader::with_capacity(1 << 20, z.stdout.take().unwrap());
    let mut b = vec![];
    rd.read_until(b'\n', &mut b).unwrap();
    loop {
        b.clear();
        if rd.read_until(b'\n', &mut b).unwrap() == 0 { break }
        let mut it = b.split(|c| *c == b',').skip(2);
        let mut n = || it.next().unwrap().iter().fold(0i64, |a, c| a * 10 + i64::from(c - b'0'));
        let (t, r) = (n(), n());
        f(t / 1000, (r - t) as f64 / 1000.0);
    }
    let (a, b) = (c.wait().unwrap(), z.wait().unwrap());
    a.success() && b.success()
}

fn pc(v: &[f64], p: f64) -> f64 { v[((v.len() - 1) as f64 * p) as usize] }
fn over(v: &[f64], x: f64) -> f64 { 100.0 * v.iter().filter(|l| **l >= x).count() as f64 / v.len() as f64 }
fn row(name: &str, mut v: Vec<f64>) -> String {
    if v.is_empty() { return format!("{name:<34} n 0") }
    v.sort_by(f64::total_cmp);
    format!("{name:<34} n {:>8} | 5% {:.1} | 25% {:.1} | half {:.1} | 75% {:.1} | 90% {:.1} | 99% {:.1} | >=5: {:.0} | >=8: {:.0}", v.len(), pc(&v, 0.05), pc(&v, 0.25), pc(&v, 0.5), pc(&v, 0.75), pc(&v, 0.9), pc(&v, 0.99), over(&v, 5.0), over(&v, 8.0))
}
fn stats(v: &mut [f64]) -> [f64; 5] { v.sort_by(f64::total_cmp); [pc(v, 0.5), pc(v, 0.75), pc(v, 0.9), over(v, 5.0), over(v, 8.0)] }
// Feb-Jul less the autumn: 95 % by drawing whole seconds (all coins of a second together)
fn differ(name: &str, sv: &[S], val: &[Option<f64>]) {
    let side = |aut: bool| { let mut m: BTreeMap<i64, Vec<f64>> = BTreeMap::new(); for (s, v) in sv.iter().zip(val) { if (s.d >= AUT) == aut { if let Some(x) = v { m.entry(s.t / 1000).or_default().push(*x) } } } m.into_values().collect::<Vec<_>>() };
    let (fj, au) = (side(false), side(true));
    let mut seed = 777u64;
    let mut draw = |g: &[Vec<f64>]| -> Vec<f64> { (0..g.len()).flat_map(|_| { seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407); g[((seed >> 33) as usize) % g.len()].iter().copied() }).collect() };
    let mut all: Vec<Vec<f64>> = vec![vec![]; 5];
    let mut one: Vec<Vec<f64>> = vec![vec![]; 5];
    for _ in 0..4000 {
        let (a, b) = (stats(&mut draw(&fj)), stats(&mut draw(&au)));
        for k in 0..5 { all[k].push(a[k] - b[k]); one[k].push(a[k]) }
    }
    println!("{name}: seconds {} against {}", fj.len(), au.len());
    let p = stats(&mut fj.concat()); let q = stats(&mut au.concat());
    for (k, n) in ["half", "75 %", "90 %", "of 100 at 5 and later", "of 100 at 8 and later"].iter().enumerate() {
        all[k].sort_by(f64::total_cmp); one[k].sort_by(f64::total_cmp);
        println!("  {n:<24} Feb-Jul {:.1} [{:.1} .. {:.1}] | autumn {:.1} | difference {:+.1} [{:+.1} .. {:+.1}]", p[k], one[k][100], one[k][3900], q[k], p[k] - q[k], all[k][100], all[k][3900]);
    }
}

fn main() {
    let sv = sends();
    for (d, day) in DAYS.iter().enumerate() {
        let v: Vec<&S> = sv.iter().filter(|s| s.d == d).collect();
        println!("sends {}-01: {:>4} moments, {:>2} coins, {:>3} filled, {:>3} in distinct seconds", day.0, v.len(), v.iter().map(|s| &s.c).collect::<BTreeSet<_>>().len(), v.iter().filter(|s| s.fill).count(), v.iter().map(|s| s.t / 1000).collect::<BTreeSet<_>>().len());
    }
    if std::env::args().nth(1).as_deref() == Some("count") { return }
    let mut by: BTreeMap<(usize, String), Vec<usize>> = BTreeMap::new();
    for (i, s) in sv.iter().enumerate() { by.entry((s.d, s.c.clone())).or_default().push(i) }
    let ks: Vec<_> = by.keys().cloned().collect();
    // whole day per month, per send what was heard, crowd classes [others, ours] per period
    let out = Mutex::new((vec![vec![]; 9], vec![R::default(); sv.len()], vec![false; sv.len()], vec![vec![vec![vec![]; CL.len()]; 2]; 2], 0usize));
    let nx = AtomicUsize::new(0);
    std::thread::scope(|sc| { for _ in 0..6 { sc.spawn(|| loop {
        let j = nx.fetch_add(1, Relaxed); if j >= ks.len() { break }
        let (d, c) = &ks[j]; let ids = &by[&ks[j]];
        let st = store(c, DAYS[*d].1 / DAY);
        // moments for the crowd: the most crowded ms of each second, then our sends over them
        let mut want: BTreeMap<i64, (usize, Option<usize>, f64)> = BTreeMap::new();
        if let Some((x, _)) = &st {
            let mut m: Vec<(i64, usize)> = vec![]; let (mut a, mut i) = (0, 0);
            while i < x.len() { let t = x[i]; let mut k = i; while k < x.len() && x[k] == t { k += 1 } while x[a] <= t - 24 { a += 1 } let n = k - a; match m.last_mut() { Some(l) if l.0 / 1000 == t / 1000 => if n > l.1 { *l = (t, n) }, _ => m.push((t, n)) } i = k }
            for (t, n) in m { want.insert(t, (n, None, -1.0)); }
            for &i in ids { let t = sv[i].t; let n = x.partition_point(|p| *p <= t) - x.partition_point(|p| *p <= t - 24); want.insert(t, (n, Some(i), -1.0)); }
        }
        let mut r = vec![R::default(); ids.len()]; let mut day = vec![]; let mut n = 0u64;
        let ok = stream(DAYS[*d].0, c, |ms, late| {
            n += 1; if n % 20 == 0 { day.push(late) }
            for (k, &i) in ids.iter().enumerate() { let t = sv[i].t; if ms <= t && ms > t - 24 { r[k].last = Some(late); r[k].worst = r[k].worst.max(late) } if ms == t && r[k].first.is_none() { r[k].first = Some(late); r[k].at = t as f64 + late } }
            if let Some(w) = want.get_mut(&ms) { w.2 = late }
        });
        let mut g = out.lock().unwrap();
        if !ok { println!("FAILED {c} {}-01", DAYS[*d].0); g.4 += 1; continue }
        g.0[*d].append(&mut day);
        for (k, &i) in ids.iter().enumerate() { g.1[i] = r[k]; if let Some((_, step)) = &st { g.2[i] = step / sv[i].px < 0.0001 } }
        if st.is_none() { println!("no store {c} {}-01", DAYS[*d].0) }
        for (_, (n, send, late)) in want { if late < 0.0 { continue } let k = CL.iter().rposition(|c| n >= *c).unwrap_or(0); g.3[usize::from(*d >= AUT)][usize::from(send.is_some())][k].push(late) }
    }); } });
    // BTCUSDT: its prints around each send's ms, of the same day
    let btc = Mutex::new(vec![vec![]; sv.len()]);
    let nx = AtomicUsize::new(0);
    std::thread::scope(|sc| { for _ in 0..3 { sc.spawn(|| loop {
        let d = nx.fetch_add(1, Relaxed); if d >= DAYS.len() { break }
        let ids: Vec<usize> = (0..sv.len()).filter(|&i| sv[i].d == d).collect();
        let ts: Vec<i64> = ids.iter().map(|&i| sv[i].t).collect();
        let mut order: Vec<usize> = (0..ts.len()).collect(); order.sort_by_key(|&k| ts[k]);
        let sorted: Vec<i64> = order.iter().map(|&k| ts[k]).collect();
        let mut near: Vec<Vec<(i64, f64)>> = vec![vec![]; ids.len()];
        let ok = stream(DAYS[d].0, "BTCUSDT", |ms, late| {
            let mut a = sorted.partition_point(|t| *t < ms - 200);
            while a < sorted.len() && sorted[a] <= ms + 200 { near[order[a]].push((ms, late)); a += 1 }
        });
        if !ok { println!("FAILED BTCUSDT {}-01", DAYS[d].0); out.lock().unwrap().4 += 1; continue }
        let mut g = btc.lock().unwrap();
        for (k, i) in ids.iter().enumerate() { g[*i] = std::mem::take(&mut near[k]) }
    }); } });
    let (mut day, r, step_fine, mut crowd, failed) = out.into_inner().unwrap();
    let btc = btc.into_inner().unwrap();
    assert!(failed == 0, "{failed} files failed");
    let fine = |i: usize| if sv[i].d >= AUT { sv[i].fine } else { step_fine[i] };
    let first: Vec<Option<f64>> = r.iter().map(|x| x.first).collect();
    let last: Vec<Option<f64>> = r.iter().map(|x| x.last).collect();
    let sel = |v: &[Option<f64>], keep: &dyn Fn(usize) -> bool| (0..sv.len()).filter(|&i| keep(i)).filter_map(|i| v[i]).collect::<Vec<f64>>();
    let worst: Vec<Option<f64>> = r.iter().map(|x| x.last.map(|_| x.worst)).collect();
    let aday: Vec<f64> = day[AUT..].concat(); let fday: Vec<f64> = day[..AUT].concat();
    for (name, lo, hi, dv) in [("Feb-Jul", 0, AUT, fday), ("autumn", AUT, 9, aday)] {
        println!("\n## {name}");
        let inp = |i: usize| (lo..hi).contains(&sv[i].d);
        println!("{}", row("whole day, every 20th print", dv));
        println!("{}", row("last print of the send's ms", sel(&last, &inp)));
        println!("{}", row("first print of the send's ms", sel(&first, &inp)));
        println!("{}", row("latest print of the 24 ms", sel(&worst, &inp)));
        println!("{}", row("fine step, first print", sel(&first, &|i| inp(i) && fine(i))));
        println!("{}", row("filled orders, first print", sel(&first, &|i| inp(i) && sv[i].fill)));
        let v = sel(&first, &inp);
        println!("first print within 2/3/4/6/8/12 ms, of 100: {}", [2.0, 3.0, 4.0, 6.0, 8.0, 12.0].iter().map(|b| format!("{:.0}", 100.0 * v.iter().filter(|x| **x <= *b).count() as f64 / v.len() as f64)).collect::<Vec<_>>().join(" / "));
        println!("no print of the send's ms in the file: {}", (0..sv.len()).filter(|&i| inp(i) && r[i].first.is_none()).count());
        let p = usize::from(lo == AUT);
        for k in 0..CL.len() { for (w, who) in [(1, "our sends"), (0, "most crowded ms")] { println!("{}", row(&format!("prints from {:>4}, {who}", CL[k]), std::mem::take(&mut crowd[p][w][k]))) } }
    }
    println!("\n## by month, last print of the send's ms");
    for d in 0..9 { println!("{}", row(&format!("{}-01 last", DAYS[d].0), sel(&last, &|i| sv[i].d == d))); println!("{}", row(&format!("{}-01 first", DAYS[d].0), sel(&first, &|i| sv[i].d == d))); println!("{}", row(&format!("{}-01 whole day", DAYS[d].0), std::mem::take(&mut day[d]))) }
    println!("\n## the difference");
    differ("last print", &sv, &last);
    differ("first print", &sv, &first);
    println!("\n## BTCUSDT at the same moments");
    // the median lateness of BTCUSDT's prints: heard within 50 ms of the send's first print; or with an exchange time within 50 ms of the send's ms
    let med = |mut v: Vec<f64>| { v.sort_by(f64::total_cmp); if v.is_empty() { None } else { Some(pc(&v, 0.5)) } };
    let heard: Vec<Option<f64>> = (0..sv.len()).map(|i| r[i].first.and_then(|_| med(btc[i].iter().filter(|q| (q.0 as f64 + q.1 - r[i].at).abs() <= 50.0).map(|q| q.1).collect()))).collect();
    let same: Vec<Option<f64>> = (0..sv.len()).map(|i| med(btc[i].iter().filter(|q| (q.0 - sv[i].t).abs() <= 50).map(|q| q.1).collect())).collect();
    for (name, lo, hi) in [("Feb-Jul", 0, AUT), ("autumn", AUT, 9)] {
        for (way, b) in [("heard together", &heard), ("same exchange ms", &same)] {
            for (cls, a, z) in [("first print under 5 ms", 0.0, 5.0), ("first print 5 ms and later", 5.0, 1e12)] {
                let k = |i: usize| (lo..hi).contains(&sv[i].d) && r[i].first.is_some_and(|x| x >= a && x < z);
                let v = sel(b, &k);
                println!("{} | BTC {way} | {} sends", row(&format!("{name}, {cls}"), v), (0..sv.len()).filter(|&i| k(i)).count());
            }
        }
    }
    println!("\nlate sends of Feb-Jul (first print 8 ms and later): {} in {} seconds", (0..sv.len()).filter(|&i| sv[i].d < AUT && r[i].first.is_some_and(|x| x >= 8.0)).count(), (0..sv.len()).filter(|&i| sv[i].d < AUT && r[i].first.is_some_and(|x| x >= 8.0)).map(|i| sv[i].t / 1000).collect::<BTreeSet<_>>().len());
}
