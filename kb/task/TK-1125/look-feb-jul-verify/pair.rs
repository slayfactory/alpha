//! `pair same <fl-lots.tsv> <sn dir>`: own rebuild against the stored one-clock lots, every cell: price in, ms in, ms out, price out.
//! `pair diff <dump a> <dump b>`: the deposit's fine lots of two flights (dumps of `sum`), matched by grid, coin, side and blow: gone, new, kept; $ a grid.
use std::collections::{BTreeMap, HashMap};
type R = HashMap<String, String>;
fn rd(p: &str) -> Vec<R> { let s = std::fs::read_to_string(p).unwrap(); let mut l = s.lines(); let h: Vec<&str> = l.next().unwrap().split('\t').collect(); l.map(|x| h.iter().map(|a| (*a).to_string()).zip(x.split('\t').map(String::from)).collect()).collect() }
fn f(r: &R, k: &str) -> f64 { r[k].parse().unwrap_or(f64::NAN) }
fn eq(a: f64, b: f64) -> bool { (a / b - 1.0).abs() < 1e-8 }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "same" {
        let mut mine: HashMap<(String, String, String, String, String), R> = HashMap::new();
        for r in rd(&a[2]) { mine.insert((r["cell"].clone(), r["grid"].clone(), r["coin"].clone(), r["sd"].clone(), r["tin"].clone()), r); }
        let mut n: BTreeMap<String, [usize; 7]> = BTreeMap::new(); let mut cm: BTreeMap<String, std::collections::HashSet<String>> = BTreeMap::new(); let mut shown = 0; let mut seen = std::collections::HashSet::new();
        for g in ["0", "250", "500", "750"] { for r in rd(&format!("{}/p{g}/fills.tsv", a[3])) {
            let c = r["cell"].clone(); if c == "1504" || r["coin"] == "LYNUSDT" { continue; } let k = (c.clone(), g.to_string(), r["coin"].clone(), r["sd"].clone(), r["t_in_ms"].clone()); let e = n.entry(c.clone()).or_default(); e[0] += 1;
            cm.entry(c).or_default().insert(format!("{}{}", r["coin"], r["t_in_ms"].parse::<i64>().unwrap() / 2_629_800_000));
            let Some(m) = mine.get(&k) else { if shown < 12 { shown += 1; println!("not in mine {k:?} out {} how {}", r["t_out_ms"], r["how"]); } continue; };
            seen.insert(k.clone()); e[1] += 1; e[2] += usize::from(eq(f(m, "pin"), f(&r, "p_in"))); let o = m["tout"] == r["t_out_ms"]; e[3] += usize::from(o); e[4] += usize::from(eq(f(m, "pout"), f(&r, "p_out"))); e[5] += usize::from(m["stop"] == "1");
            if !o && shown < 24 { shown += 1; println!("ms out {k:?} mine {} stored {} how {}", m["tout"], r["t_out_ms"], r["how"]); } } }
        for k in mine.keys() { if !seen.contains(k) && k.2 != "LYNUSDT" { n.entry(k.0.clone()).or_default()[6] += 1; } }
        println!("cell\tstored\tfound\tprice in\tms out\tprice out\tby stop\tmine only\tcoin-months"); for (c, e) in n { println!("{c}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", e[0], e[1], e[2], e[3], e[4], e[5], e[6], cm.get(&c).map_or(0, |x| x.len())); }
        return;
    }
    let key = |r: &R| (r["grid"].clone(), r["coin"].clone(), r["sd"].clone(), r["blow"].clone());
    let (x, y): (Vec<R>, Vec<R>) = (rd(&a[2]), rd(&a[3])); let on = |r: &&R| r["fine"] == "1" && r["dep"] == "1";
    let (mx, my): (HashMap<_, _>, HashMap<_, _>) = (x.iter().map(|r| (key(r), r)).collect(), y.iter().map(|r| (key(r), r)).collect());
    let mut g: BTreeMap<&str, (usize, f64, f64)> = BTreeMap::new(); let mut parts: BTreeMap<(&str, String, i64), f64> = BTreeMap::new();
    let day = |r: &R| r["tin"].parse::<i64>().unwrap() / 86_400_000;
    for r in x.iter().filter(on) { let u = f(r, "usd") / 4.0; match my.get(&key(r)) {
        Some(q) if on(q) => { let d: f64 = r["sd"].parse().unwrap(); let b = -d * (f(q, "pin") / f(r, "pin") - 1.0) * 1e4; let t = if b > 0.01 { "kept, better price in" } else if b < -0.01 { "kept, worse price in" } else { "kept, same price in" }; let e = g.entry(t).or_default(); e.0 += 1; e.1 += u; e.2 += f(q, "usd") / 4.0; *parts.entry((t, r["coin"].clone(), day(r))).or_default() += f(q, "usd") / 4.0 - u; }
        o => { let t = match o { None => "gone, not filled", Some(q) if q["fine"] != "1" => "gone, mark", Some(_) => "gone, deposit" }; let e = g.entry(t).or_default(); e.0 += 1; e.1 += u; *parts.entry((t, r["coin"].clone(), day(r))).or_default() -= u; } } }
    for q in y.iter().filter(on) { let u = f(q, "usd") / 4.0; let o = mx.get(&key(q)); if o.is_some_and(|r| on(r)) { continue; } let t = match o { None => "new, not filled before", Some(r) if r["fine"] != "1" => "new, mark", Some(_) => "new, deposit" }; let e = g.entry(t).or_default(); e.0 += 1; e.2 += u; *parts.entry((t, q["coin"].clone(), day(q))).or_default() += u; }
    println!("group\tlots a grid\t$ first\t$ second\tchange"); let mut s = (0.0, 0.0); for (t, e) in &g { println!("{t}\t{:.2}\t{:.1}\t{:.1}\t{:+.1}", e.0 as f64 / 4.0, e.1, e.2, e.2 - e.1); s.0 += e.1; s.1 += e.2; } println!("sum\t\t{:.1}\t{:.1}\t{:+.1}", s.0, s.1, s.1 - s.0);
    let mut cd: BTreeMap<(String, i64), f64> = BTreeMap::new(); let mut dd: BTreeMap<i64, f64> = BTreeMap::new(); for ((_, c, d), v) in &parts { *cd.entry((c.clone(), *d)).or_default() += v; *dd.entry(*d).or_default() += v; }
    let mut v: Vec<_> = cd.into_iter().collect(); v.sort_by(|p, q| q.1.total_cmp(&p.1)); let up: f64 = v.iter().filter(|p| p.1 > 0.0).map(|p| p.1).sum(); println!("coin-days up {} (+{up:.0} $), down {}", v.iter().filter(|p| p.1 > 0.0).count(), v.iter().filter(|p| p.1 < 0.0).count());
    let sh = |p: &((String, i64), f64)| format!("{} d{} {:+.1}", p.0.0, p.0.1 - 20_485, p.1); println!("most up: {}", v.iter().take(8).map(sh).collect::<Vec<_>>().join(", ")); println!("most down: {}", v.iter().rev().take(8).map(sh).collect::<Vec<_>>().join(", "));
    let (se, tot) = (dd.values().map(|v| v * v).sum::<f64>().sqrt(), dd.values().sum::<f64>()); println!("change {tot:+.0} $, its error by days {se:.0} $ (root of the sum of squares of the day changes)");
    let mut w: Vec<_> = dd.into_iter().collect(); w.sort_by(|p, q| q.1.total_cmp(&p.1)); println!("days up {}, down {}; most up {:?}; most down {:?} (day 1 = 1 February)", w.iter().filter(|p| p.1 > 0.0).count(), w.iter().filter(|p| p.1 < 0.0).count(), w.iter().take(5).map(|p| (p.0 - 20_484, p.1.round())).collect::<Vec<_>>(), w.iter().rev().take(5).map(|p| (p.0 - 20_484, p.1.round())).collect::<Vec<_>>());
}
