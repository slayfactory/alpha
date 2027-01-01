//! TK-1129, the verifier's own recount of `queues.md` (plain `rustc -O`, no crate; the executor's readers are not used).
//! `tapes DIR`, `gaps DIR`: the three lines of 29.12. `filter SRC DST K won|none`: version 4's lots of the busy minutes taken out of the
//! 4 ms tables, for the old `alpha-rows`. `need SRC` / `lots SRC DAYS`: the lots of 1 - 10 November by their news' lateness.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

fn pipe(cmd: &str, file: &str, mut f: impl FnMut(&str)) {
    let mut c = Command::new(cmd).args(["-dcq", file]).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    for l in BufReader::with_capacity(1 << 20, c.stdout.take().unwrap()).split(b'\n') {
        f(std::str::from_utf8(&l.unwrap()).unwrap_or(""));
    }
    c.wait().unwrap();
}
fn files(dir: &str, pre: &str, post: &str) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.starts_with(pre) && n.ends_with(post)).map(|n| format!("{dir}/{n}")).collect();
    v.sort();
    v
}
fn pct(a: usize, b: usize) -> f64 { 100.0 * a as f64 / b.max(1) as f64 }
fn clock(s: i64) -> String { let d = s.rem_euclid(86_400); format!("{:02}:{:02}:{:02}", d / 3600, d / 60 % 60, d % 60) }

/// a coin's ms on a line: last arrival µs, prints, the latest trade ms of another coin heard before its first print
struct Ms { a: i64, n: u32, over: i64 }

fn tapes(dir: &str) {
    let mut ids: HashMap<String, u32> = HashMap::new();
    let mut raw: Vec<Vec<(u32, i64, i64)>> = Vec::new();
    for d in ["b", "c", "d"] {
        let (mut v, mut from) = (Vec::new(), None);
        for f in files(&format!("{dir}/{d}"), "prints-", ".zst") {
            pipe("zstd", &f, |l| {
                let x: Vec<&str> = l.split('\t').collect();
                if x.len() != 4 { return; }
                let (Ok(t), Ok(_), Ok(ns)) = (x[1].parse::<i64>(), x[2].parse::<i64>(), x[3].parse::<i64>()) else { return };
                let a = ns / 1000;
                if a > *from.get_or_insert(a) + 3_000_000 {
                    let n = ids.len() as u32;
                    let c = match ids.get(x[0]) { Some(&c) => c, None => { ids.insert(x[0].into(), n); n } };
                    v.push((c, t, a));
                }
            });
        }
        raw.push(v);
    }
    let lo = raw.iter().map(|v| v.iter().map(|p| p.1).min().unwrap()).max().unwrap() + 1000;
    let hi = raw.iter().map(|v| v.iter().map(|p| p.1).max().unwrap()).min().unwrap() - 1000;
    let mut lines: Vec<HashMap<(u32, i64), Ms>> = Vec::new();
    for v in &raw {
        let mut m: HashMap<(u32, i64), Ms> = HashMap::new();
        let (mut b1, mut c1, mut b2) = (i64::MIN, u32::MAX, i64::MIN);
        for &(c, t, a) in v.iter().filter(|p| p.1 > lo && p.1 < hi) {
            let over = if c == c1 { b2 } else { b1 };
            let e = m.entry((c, t)).or_insert(Ms { a, n: 0, over });
            e.a = e.a.max(a);
            e.n += 1;
            if c == c1 { b1 = b1.max(t) } else if t > b1 { b2 = b1; b1 = t; c1 = c } else { b2 = b2.max(t) }
        }
        lines.push(m);
    }
    for thr in [8_000, 16_000, 50_000_i64] {
        let (mut on, mut over) = ([0usize; 4], 0);
        let mut by = [0usize; 3];
        let mut others: Vec<(i64, i64)> = Vec::new();
        let mut when: BTreeMap<i64, [usize; 4]> = BTreeMap::new();
        for (k, m) in &lines[0] {
            let Some(all) = lines.iter().map(|l| l.get(k)).collect::<Option<Vec<_>>>() else { continue };
            if all.iter().any(|x| x.n != m.n) { continue; }
            let late: Vec<i64> = all.iter().map(|x| x.a - k.1 * 1000).collect();
            let n = late.iter().filter(|&&x| x >= thr).count();
            on[n] += 1;
            if n == 0 { continue; }
            over += usize::from(all.iter().zip(&late).any(|(x, &l)| l >= thr && x.over >= k.1 + 3));
            when.entry(k.1 / 10_000).or_default()[n] += 1;
            if n == 1 {
                by[late.iter().position(|&x| x >= thr).unwrap()] += 1;
                let mut o: Vec<i64> = late.iter().copied().filter(|&x| x < thr).collect();
                o.sort();
                others.push((o[0], o[1]));
            }
        }
        let any = on[1] + on[2] + on[3];
        println!("{} ms+\tcoin-ms {any}\ton 1/2/3 lines {} / {} / {} = {:.1} / {:.1} / {:.1} %\tother coins first {over}\tthe one line: {by:?}",
            thr / 1000, on[1], on[2], on[3], pct(on[1], any), pct(on[2], any), pct(on[3], any));
        for o in [3_000, 8_000, 16_000, 30_000] {
            println!("\tof the {} on one line: both others under {} ms {} ({:.0} %), another line that late too {}", others.len(), o / 1000,
                others.iter().filter(|x| x.1 < o).count(), pct(others.iter().filter(|x| x.1 < o).count(), others.len()),
                others.iter().filter(|x| x.1 >= o).count());
        }
        if thr == 50_000 { for (w, n) in when { println!("\t{}\ton 1/2/3 lines {:?}", clock(w * 10), &n[1..]); } }
    }
    // the half-seconds in which a line's middle print is 12 ms late and more, every line beside
    let mut bins: BTreeMap<i64, [(Vec<i64>, i64); 3]> = BTreeMap::new();
    for (i, v) in raw.iter().enumerate() {
        let mut last = 0;
        for &(_, t, a) in v {
            let b = &mut bins.entry(a / 500_000).or_insert_with(|| [(vec![], 0), (vec![], 0), (vec![], 0)])[i];
            b.0.push(a - t * 1000);
            if last > 0 { b.1 = b.1.max(a - last); }
            last = a;
        }
    }
    println!("half-seconds: middle lateness ms | longest gap ms | prints, by line");
    for (k, mut b) in bins {
        let mid: Vec<f64> = b.iter_mut().map(|x| { x.0.sort(); x.0.get(x.0.len() / 2).map_or(0.0, |&y| y as f64 / 1000.0) }).collect();
        if mid.iter().any(|&x| x >= 12.0) {
            println!("{}.{}\t{:.1} {:.1} {:.1}\t{:.1} {:.1} {:.1}\t{} {} {}", clock(k / 2), k % 2 * 5, mid[0], mid[1], mid[2],
                b[0].1 as f64 / 1e3, b[1].1 as f64 / 1e3, b[2].1 as f64 / 1e3, b[0].0.len(), b[1].0.len(), b[2].0.len());
        }
    }
}


/// The silences of 15 ms and more that end with a print 10 ms late and more (so trades were made meanwhile): on how many of the
/// three lines at once; and the order line's requests (`probe.tsv`) sent inside the common ones.
fn gaps(dir: &str) {
    let mut g: Vec<Vec<(i64, i64, i64)>> = Vec::new();
    let mut asked: Vec<(i64, i64)> = Vec::new();
    let mut span = (i64::MIN, i64::MAX);
    for d in ["b", "c", "d"] {
        let (mut v, mut last, mut from) = (Vec::new(), 0, 0);
        for f in files(&format!("{dir}/{d}"), "prints-", ".zst") {
            pipe("zstd", &f, |l| {
                let x: Vec<&str> = l.split('\t').collect();
                if x.len() != 4 { return; }
                let (Ok(t), Ok(ns)) = (x[1].parse::<i64>(), x[3].parse::<i64>()) else { return };
                let a = ns / 1000;
                if from == 0 { from = a; }
                if last > from + 3_000_000 && a - last >= 15_000 && a - t * 1000 >= 10_000 { v.push((last, a, a - t * 1000)); }
                last = last.max(a);
            });
        }
        span = (span.0.max(from + 3_000_000), span.1.min(last));
        g.push(v);
        for l in std::fs::read_to_string(format!("{dir}/{d}/probe.tsv")).unwrap().lines() {
            let x: Vec<&str> = l.split('\t').collect();
            if x[0] != "ws" { continue; }
            if let (Ok(s), Ok(r)) = (x[5].parse::<i64>(), x[6].parse::<i64>()) { asked.push((s / 1000, r / 1000)); }
        }
    }
    for v in &mut g { v.retain(|x| x.0 > span.0 && x.1 < span.1); }
    println!("silences 15 ms+ ending 10 ms+ late, by line {:?}", g.iter().map(Vec::len).collect::<Vec<_>>());
    let near = |v: &[(i64, i64, i64)], x: &(i64, i64, i64)| v.iter().any(|y| (y.0 - x.0).abs() <= 2_000 && (y.1 - x.1).abs() <= 2_000);
    let (mut on, mut inside, mut both) = ([0usize; 4], Vec::new(), Vec::new());
    for (i, v) in g.iter().enumerate() {
        for x in v {
            let n = (0..3).filter(|&j| j == i || near(&g[j], x)).count();
            on[n] += 1;
            if n == 3 && i == 0 { both.push(*x); }
        }
    }
    println!("of them (a line's silence each) on 1 / 2 / 3 lines within 2 ms at both ends: {} / {} / {}", on[1], on[2], on[3]);
    let mut all: Vec<i64> = asked.iter().map(|x| x.1 - x.0).collect();
    all.sort();
    for b in &both { for a in &asked { if a.0 > b.0 + 1_000 && a.0 < b.1 - 3_000 { inside.push((a.1 - a.0, b.1 - a.0)); } } }
    inside.sort();
    let q = |v: &[i64], p: f64| v.get(((v.len().max(1) - 1) as f64 * p) as usize).map_or(f64::NAN, |&x| x as f64 / 1e3);
    println!("order line, every request: n {}, answer ms at 50 / 90 / 99: {:.2} / {:.2} / {:.2}", all.len(), q(&all, 0.5), q(&all, 0.9), q(&all, 0.99));
    println!("sent inside a common silence, 3 ms+ before its end: n {}, answered before it ended {}, answer ms {:?}", inside.len(),
        inside.iter().filter(|x| x.0 < x.1).count(), inside.iter().map(|x| x.0 as f64 / 1e3).collect::<Vec<_>>());
    both.sort_by_key(|x| std::cmp::Reverse(x.1 - x.0));
    for b in both.iter().take(8) { println!("\t{}\tsilent {:.1} ms on all three, first print {:.1} ms late", clock(b.1 / 1_000_000), (b.1 - b.0) as f64 / 1e3, b.2 as f64 / 1e3); }
}

struct Table { head: Vec<String>, rows: Vec<String> }
struct Lot { v4: bool, grid: String, coin: String, send: i64, wait: i64, size: f64, pnl: f64 }
fn table(f: &str) -> Table {
    let mut v = Vec::new();
    pipe("zstd", f, |l| if !l.is_empty() { v.push(l.to_owned()) });
    let rows = v.split_off(3);
    Table { head: v, rows }
}
fn lot(l: &str) -> Lot {
    let f: Vec<&str> = l.split('\t').collect();
    let n = |i: usize| f[i].parse::<f64>().unwrap();
    let t = |i: usize| f[i].parse::<i64>().unwrap();
    // stream grid coin sd send arrive fill line size p_in price share t_out net t_market net_market quals
    let (size, pin, price) = (n(8).min(500.0), n(9), n(10));
    let (mut left, mut taken, mut pnl) = (size * n(11) / pin, 0.0, 0.0);
    for q in f[16].split(',').filter(|q| !q.is_empty()) {
        if left <= 0.0 { break; }
        let g = q.split_once(':').unwrap().1.parse::<f64>().unwrap().min(left);
        left -= g;
        taken += g;
        pnl += g * n(3) * (price - pin) - g * (price + pin) * 1.4e-4;
    }
    pnl += (size - taken * pin).max(0.0) * n(13);
    Lot { v4: f[0] == "v4", grid: f[1].into(), coin: f[2].into(), send: t(4), wait: t(6) - t(5), size, pnl }
}
fn filter(src: &str, dst: &str, k: usize, won: bool) {
    let (mut minutes, mut lots, mut winners) = (0, 0, 0);
    for f in files(src, "lots-", "-4ms.tsv.zst") {
        let t = table(&f);
        let l: Vec<Lot> = t.rows.iter().map(|r| lot(r)).collect();
        let mut by: HashMap<i64, BTreeSet<&str>> = HashMap::new();
        for x in l.iter().filter(|x| x.v4 || x.wait <= 20) { by.entry(x.send / 60_000).or_default().insert(&x.coin); }
        by.retain(|_, c| c.len() >= k);
        minutes += by.len();
        let mut out = t.head.join("\n") + "\n";
        for (x, r) in l.iter().zip(&t.rows) {
            let busy = x.v4 && by.contains_key(&(x.send / 60_000));
            lots += usize::from(busy);
            winners += usize::from(busy && x.pnl > 0.0);
            if !(busy && (!won || x.pnl > 0.0)) { out.push_str(r); out.push('\n'); }
        }
        let to = format!("{dst}/{}", f.rsplit_once('/').unwrap().1);
        let mut c = Command::new("zstd").args(["-qf", "-o", &to]).stdin(Stdio::piped()).spawn().unwrap();
        c.stdin.take().unwrap().write_all(out.as_bytes()).unwrap();
        c.wait().unwrap();
    }
    println!("{k}+ coins: minutes {minutes}, version 4's lots in them {lots} (/4 = {}), winners {winners}", lots as f64 / 4.0);
}
fn nine(src: &str) -> Vec<Lot> {
    files(src, "lots-", "-4ms.tsv.zst").iter().flat_map(|f| table(f).rows.iter().map(|r| lot(r)).collect::<Vec<_>>())
        .filter(|l| (20_758..=20_767).contains(&(l.send / 86_400_000)) && (l.v4 || l.wait <= 40)).collect()
}
fn lots(src: &str, days: &str) {
    let l = nine(src);
    let mut want: BTreeMap<(String, i64), BTreeSet<i64>> = BTreeMap::new();
    for x in &l { want.entry((x.coin.clone(), x.send / 86_400_000)).or_default().insert(x.send); }
    let work: Vec<_> = want.into_iter().collect();
    let late: HashMap<(String, i64), f64> = std::thread::scope(|s| {
        let h: Vec<_> = (0..3).map(|i| { let work = &work; s.spawn(move || {
            let mut out = Vec::new();
            for ((coin, day), sends) in work.iter().skip(i).step_by(3) {
                let mut last: BTreeMap<i64, (i64, i64)> = BTreeMap::new();
                pipe("gzip", &format!("{days}/trades-{coin}-{day}.csv.gz"), |r| {
                    let mut f = r.split(',').skip(2);
                    let (Some(Ok(t)), Some(Ok(a))) = (f.next().map(str::parse::<i64>), f.next().map(str::parse::<i64>)) else { return };
                    for &m in sends.range(t / 1000..t / 1000 + 24) { last.insert(m, (t / 1000, a)); }
                });
                out.extend(last.into_iter().map(|(m, (t, a))| ((coin.clone(), m), (a - t * 1000) as f64 / 1000.0)));
            }
            out }) }).collect();
        h.into_iter().flat_map(|x| x.join().unwrap()).collect()
    });
    let class = |x: f64| [4.0, 5.0, 8.0, 16.0].iter().filter(|&&e| x >= e).count();
    let mut sum: BTreeMap<(bool, usize), (BTreeSet<(&str, i64)>, usize, f64, f64)> = BTreeMap::new();
    let mut big: BTreeMap<(bool, &str, i64), (f64, usize, f64)> = BTreeMap::new();
    for x in &l {
        let Some(&t) = late.get(&(x.coin.clone(), x.send)) else { println!("no print {} {}", x.coin, x.send); continue };
        let s = sum.entry((x.v4, class(t))).or_default();
        s.0.insert((&x.coin, x.send));
        (s.1, s.2, s.3) = (s.1 + 1, s.2 + x.pnl / 4.0, s.3 + x.size / 4.0);
        if t >= 8.0 { let b = big.entry((x.v4, &x.coin, x.send)).or_insert((t, 0, 0.0)); b.1 += 1; b.2 += x.pnl / 4.0; }
    }
    for ((v4, c), (d, n, usd, out)) in &sum {
        println!("{}\t{}\tsends {}\tlots {}\t$ {usd:.1}\tbps {:.0}", if *v4 { "version 4" } else { "sticks" }, ["under 4", "4 - 5", "5 - 8", "8 - 16", "16+"][*c], d.len(), *n as f64 / 4.0, 1e4 * usd / out);
    }
    for ((v4, c, m), (t, n, usd)) in &big { println!("{}\t{c}\t{m}\tlate {t:.1}\tgrids {n}\t$ {usd:.2}", if *v4 { "version 4" } else { "sticks" }); }
    let all: f64 = big.values().map(|b| b.2).sum();
    println!("8 ms+ $ {all:.1}, of it 16 ms+ $ {:.1}", big.values().filter(|b| b.0 >= 16.0).map(|b| b.2).sum::<f64>());
    let _ = l.iter().map(|x| &x.grid).count();
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    match a[..] {
        ["tapes", d] => tapes(d),
        ["gaps", d] => gaps(d),
        ["filter", s, d, k, what] => filter(s, d, k.parse().unwrap(), what == "won"),
        ["need", s] => { let v: BTreeSet<_> = nine(s).iter().map(|l| format!("trades-{}-{}.csv.gz", l.coin, l.send / 86_400_000)).collect(); for f in v { println!("{f}"); } }
        ["lots", s, d] => lots(s, d),
        _ => panic!("tapes DIR | filter SRC DST K won|none | need SRC | lots SRC DAYS"),
    }
}
