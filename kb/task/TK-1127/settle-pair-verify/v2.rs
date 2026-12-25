// verifier's own rebuild of H-578 (nothing taken from looks/src/settle)
use std::collections::HashMap;
use std::fs;
struct Tr { t: i64, p: f64, q: f64, sell: bool }        // sell: taker sold
struct K { t: i64, o: f64, h: f64, l: f64, c: f64 }
struct Ev { post: i64, sym: String, t: i64, ban: i64, win: i64, day0: String, day1: String, tt: String }
fn ms(s: &str) -> i64 { // "2025-02-21 09:00:00.000"
    let g = |a: usize, b: usize| s[a..b].parse::<i64>().unwrap();
    let (y, m, d) = (g(0, 4), g(5, 7), g(8, 10));
    let (yy, mm) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = yy / 400; let yoe = yy - era * 400;
    let doy = (153 * mm + 2) / 5 + d - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    let msx = if s.len() > 20 { s[20..23].parse::<i64>().unwrap_or(0) } else { 0 };
    (days * 86400 + g(11, 13) * 3600 + g(14, 16) * 60 + if s.len() >= 19 { g(17, 19) } else { 0 }) * 1000 + msx
}
fn day(t: i64) -> String {
    let z = t.div_euclid(86_400_000) + 719468; let era = z / 146097; let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), m, d)
}
fn hms(t: i64) -> String { let s = t.rem_euclid(86_400_000); format!("{:02}:{:02}:{:02}.{:03}", s / 3_600_000, s / 60_000 % 60, s / 1000 % 60, s % 1000) }
fn trades(dir: &str, sym: &str, days: &[&str]) -> Vec<Tr> {
    let mut v = vec![];
    for d in days { for l in fs::read_to_string(format!("{dir}/{sym}-aggTrades-{d}.csv")).unwrap().lines() {
        if !l.as_bytes()[0].is_ascii_digit() { continue }
        let f: Vec<&str> = l.split(',').collect();
        v.push(Tr { t: f[5].parse().unwrap(), p: f[1].parse().unwrap(), q: f[2].parse().unwrap(), sell: f[6].trim().eq_ignore_ascii_case("true") });
    } }
    v.sort_by_key(|x| x.t); v
}
fn kl(dir: &str, sym: &str, kind: &str, days: &[&str]) -> Vec<K> {
    let mut v = vec![];
    for d in days { for l in fs::read_to_string(format!("{dir}/{sym}-{kind}-{d}.csv")).unwrap().lines() {
        if !l.as_bytes()[0].is_ascii_digit() { continue }
        let f: Vec<f64> = l.split(',').take(5).map(|x| x.parse().unwrap()).collect();
        v.push(K { t: f[0] as i64, o: f[1], h: f[2], l: f[3], c: f[4] });
    } }
    v.sort_by_key(|x| x.t); v
}
#[derive(Clone, Copy, PartialEq)] enum Set { Block, Avg, First, Vwap5, LastBefore, OneSec, Mark }
#[derive(Clone, Copy)]
struct Par { x: f64, live: i64, lag: i64, set: Set, reject: bool, entry_raw: bool, slip: f64, need: f64, hist: bool, every: i64, wide: i64, ent: i64, start: i64, share: f64, leg: f64 }
#[derive(Default, Clone)]
struct R { pnl: f64, el: f64, es: f64, up: f64, dn: f64, um: i64, dm: i64, s: f64, avg: f64, hasb: bool, sellgain: f64, buygain: f64, cost: f64, nu: usize, nd: usize, long: f64, short: f64, late: (i64, i64), touched: u32, ubey: f64, dbey: f64, drift: f64 }
struct D { tr: Vec<Tr>, ix: Vec<K>, mk: Vec<K> }
fn avg(ix: &[K], a: i64, b: i64) -> Option<f64> { let v: Vec<f64> = ix.iter().filter(|k| k.t >= a && k.t < b).map(|k| (k.o + k.c) / 2.0).collect(); if v.is_empty() { None } else { Some(v.iter().sum::<f64>() / v.len() as f64) } }
fn last(b: &[K], at: i64) -> Option<f64> { b.iter().rev().find(|k| k.t + 60_000 <= at).map(|k| k.c) }
fn ff(d: &D, e: &Ev, at: i64) -> Option<f64> { // what is known at `at`: closed minutes only
    let a0 = e.t - e.win * 60_000; let now = last(&d.ix, at)?;
    let gone = ((at - a0).max(0) / 60_000).min(e.win);
    let known = if gone > 0 { avg(&d.ix, a0, a0 + gone * 60_000).unwrap_or(now) } else { now };
    Some((known * gone as f64 + now * (e.win - gone) as f64) / e.win as f64)
}
fn side(tr: &[Tr], at: i64, buy: bool) -> Option<(f64, i64)> {
    let i = tr.partition_point(|x| x.t < at);
    let it: Vec<&Tr> = tr[i..].iter().filter(|x| x.sell != buy).take(4000).collect();
    let f = it.first()?;
    if f.t - at >= 1000 { return Some((f.p, (f.t - at) / 1000)) }
    let w = it.iter().filter(|x| x.t - at < 1000).map(|x| x.p);
    Some((if buy { w.fold(f64::MIN, f64::max) } else { w.fold(f64::MAX, f64::min) }, 0))
}
fn settle(d: &D, e: &Ev, m: Set) -> (f64, f64, bool) {
    let a = avg(&d.ix, e.t - e.win * 60_000, e.t).unwrap();
    let i = d.tr.partition_point(|x| x.t < e.t); let after = &d.tr[i..];
    let has = !after.is_empty();
    let s = match m {
        Set::Avg => a,
        Set::Block => { let mut h: HashMap<u64, f64> = HashMap::new(); for x in after { *h.entry(x.p.to_bits()).or_default() += x.q }
            h.iter().max_by(|x, y| x.1.partial_cmp(y.1).unwrap()).map_or(a, |x| f64::from_bits(*x.0)) }
        Set::Mark => last(&d.mk, e.t).unwrap(),
        Set::First => after.first().map_or(a, |x| x.p),
        Set::Vwap5 => { let (mut n, mut q) = (0.0, 0.0); for x in after.iter().take_while(|x| x.t < e.t + 5000) { n += x.p * x.q; q += x.q } if q > 0.0 { n / q } else { a } }
        Set::LastBefore => d.tr[..i].last().map_or(a, |x| x.p),
        Set::OneSec => { let mut h: HashMap<u64, f64> = HashMap::new(); for x in after.iter().take_while(|x| x.t < e.t + 1000) { *h.entry(x.p.to_bits()).or_default() += x.q }
            h.iter().max_by(|x, y| x.1.partial_cmp(y.1).unwrap()).map_or(a, |x| f64::from_bits(*x.0)) }
    };
    (s, a, has)
}
fn run(d: &D, e: &Ev, bnd: (f64, f64), p: &Par, show: bool) -> Option<R> {
    const T: f64 = 0.00035; const M: f64 = 0.00014;
    let mut r = R { um: -1, dm: -1, ..R::default() };
    let en = if p.ent == 31 { (e.t - 31 * 60_000).min(e.ban - 60_000) } else { (e.t - p.ent * 60_000).max(e.post + 60_000).min(e.t - 31 * 60_000) }; // never before a minute after the post
    let (mut b, lb) = side(&d.tr, en, true)?; let (mut s, ls) = side(&d.tr, en, false)?;
    if p.wide > 0 { for x in d.tr[d.tr.partition_point(|x| x.t < en)..].iter().take_while(|x| x.t < en + p.wide * 1000) { if x.sell { s = s.min(x.p) } else { b = b.max(x.p) } } }
    r.late = (lb, ls);
    let (mut el, mut es) = if s > b && !p.entry_raw { ((b + s) / 2.0, (b + s) / 2.0) } else { (b, s) };
    if p.entry_raw && s > b { el = s.max(b); es = s.min(b) } // charge the gap
    el *= 1.0 + p.slip; es *= 1.0 - p.slip;
    r.el = el; r.es = es;
    let q0 = p.leg / ((el + es) / 2.0); let (mut lo, mut sh) = (q0, q0);
    let (st, a, has) = settle(d, e, p.set); r.s = st; r.avg = a; r.hasb = has;
    let (mut fee, mut pl) = ((el + es) * q0 * T, 0.0); let (mut lpl, mut spl) = (-el * q0 * T, -es * q0 * T);
    for k in (1..=p.start).rev() {
        let a = e.t - k * 60_000; let old = (p.start - k) % p.every; let known = a - old * 60_000 - p.lag;
        let Some(f) = ff(d, e, known) else { continue };
        let Some(mk) = last(&d.mk, known) else { continue };
        let (mut u, mut n) = (Some(f * (1.0 + p.x)), Some(f * (1.0 - p.x)));
        if u.unwrap() < mk * bnd.0 { r.touched += u32::from(lo > 0.0); u = if p.reject { None } else { Some(mk * bnd.0) } }
        if n.unwrap() > mk * bnd.1 { r.touched += u32::from(sh > 0.0); n = if p.reject { None } else { Some(mk * bnd.1) } }
        let i = d.tr.partition_point(|x| x.t < if old > 0 { a } else { a + p.live });
        if show { println!("  min -{k}: F {f:.7} idx {:.7} mark {mk:.7} sell {:.7} buy {:.7}", last(&d.ix, known).unwrap(), u.unwrap_or(0.0), n.unwrap_or(0.0)) }
        let end = a + 60_000 + if p.hist { p.live } else { 0 };
        for x in d.tr[i..].iter().take_while(|x| x.t < end && x.t < e.t) {
            if let Some(u) = u { if x.p > u * (1.0 + p.need) { r.ubey += x.p * x.q; if lo > 0.0 {
                let mut q = (x.q * p.share).min(lo); if lo - q < q0 * 1e-9 { q = lo } lo -= q; r.nu += 1; if r.um < 0 { r.um = k }
                fee += q * u * M; pl += q * (u - el); lpl += q * (u - el) - q * u * M; r.sellgain += q * (u - st);
                if show { println!("    SELL {} print {} x {} taker {} -> ours {:.7} q {:.3} left {:.3}", hms(x.t), x.p, x.q, if x.sell { "sell" } else { "buy" }, u, q, lo / q0) } } } }
            if let Some(n) = n { if x.p < n * (1.0 - p.need) { r.dbey += x.p * x.q; if sh > 0.0 {
                let mut q = (x.q * p.share).min(sh); if sh - q < q0 * 1e-9 { q = sh } sh -= q; r.nd += 1; if r.dm < 0 { r.dm = k }
                fee += q * n * M; pl += q * (es - n); spl += q * (es - n) - q * n * M; r.buygain += q * (st - n);
                if show { println!("    BUY  {} print {} x {} taker {} -> ours {:.7} q {:.3} left {:.3}", hms(x.t), x.p, x.q, if x.sell { "sell" } else { "buy" }, n, q, sh / q0) } } } }
        }
    }
    pl += lo * (st - el) + sh * (es - st); fee += (lo + sh) * st * T;
    lpl += lo * (st - el) - lo * st * T; spl += sh * (es - st) - sh * st * T;
    r.up = (q0 - lo) / q0; r.dn = (q0 - sh) / q0; r.pnl = pl - fee; r.cost = q0 * (es - el) - fee; r.long = lpl; r.short = spl;
    r.drift = q0 * (st - (el + es) / 2.0);
    Some(r)
}
fn word(ev: &[Ev], rs: &[Option<R>], f: impl Fn(&R) -> f64) -> String {
    let mut b: Vec<(i64, f64)> = vec![];
    for (e, r) in ev.iter().zip(rs) { let Some(r) = r else { continue }; if let Some(x) = b.iter_mut().find(|x| x.0 == e.t) { x.1 += f(r) } else { b.push((e.t, f(r))) } }
    let n = b.len() as f64; let s: f64 = b.iter().map(|x| x.1).sum(); let m = s / n;
    let se = (b.iter().map(|x| (x.1 - m).powi(2)).sum::<f64>() / (n - 1.0) / n).sqrt(); let best = b.iter().map(|x| x.1).fold(f64::MIN, f64::max);
    let lo = m - 1.678 * se;
    format!("sum {s:.2} noBest {:.2} mean {m:.2} m-te {lo:.2} T+ {}/{} c+ {} => {}", s - best, b.iter().filter(|x| x.1 > 0.0).count(), b.len(), rs.iter().flatten().filter(|r| f(r) > 0.0).count(), if s - best > 0.0 && lo > 0.0 { "PAYS" } else if m + 1.678 * se < 0.0 { "DOES NOT" } else { "not shown" })
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (dir, list, bfile, mode) = (&a[1], &a[2], &a[3], a[4].as_str());
    let mut bn: HashMap<String, (f64, f64)> = HashMap::new();
    for l in fs::read_to_string(bfile).unwrap().lines().skip(1) { let f: Vec<&str> = l.split('\t').collect(); bn.insert(f[1].into(), (f[5].parse().unwrap(), f[4].parse().unwrap())); }
    let mut ev = vec![];
    for l in fs::read_to_string(list).unwrap().lines().skip(1) {
        let f: Vec<&str> = l.split('\t').collect(); if f[8] != "all" || f[9] != "at T" { continue }
        let t = ms(f[4]); assert!(t < ms("2025-12-12 00:00:00") && t > ms("2024-01-01 00:00:00"));
        ev.push(Ev { post: ms(f[1]), sym: f[0].into(), t, ban: ms(f[2]), win: if t < ms("2024-11-11 08:00:00") { 60 } else { 30 }, day0: day(t - 86_400_000), day1: day(t), tt: f[4][..16].into() });
    }
    let only = a.get(5).cloned().unwrap_or_default();
    let pick: Vec<&Ev> = ev.iter().filter(|e| only.is_empty() || e.sym == only).collect();
    let load = |e: &Ev| -> D { let ds = [e.day0.as_str(), e.day1.as_str()]; D { tr: trades(dir, &e.sym, &ds), ix: kl(dir, &e.sym, "indexPriceKlines", &ds), mk: kl(dir, &e.sym, "markPriceKlines", &ds) } };
    let next = std::sync::atomic::AtomicUsize::new(0); let got: std::sync::Mutex<Vec<(usize, D)>> = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop { let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst); if i >= pick.len() { break } let d = load(pick[i]); got.lock().unwrap().push((i, d)); }); });
    let mut got = got.into_inner().unwrap(); got.sort_by_key(|x| x.0); let data: Vec<D> = got.into_iter().map(|x| x.1).collect(); drop(pick);
    let ev: Vec<Ev> = ev.into_iter().filter(|e| only.is_empty() || e.sym == only).collect();
    let b = Par { x: 0.08, live: 1000, lag: 0, set: Set::Block, reject: false, entry_raw: false, slip: 0.0, need: 0.0, hist: false, every: 1, wide: 0, ent: 31, start: 30, share: 1.0, leg: 500.0 };
    let all = |p: &Par| -> Vec<Option<R>> { ev.iter().zip(&data).map(|(e, d)| run(d, e, *bn.get(&e.sym).unwrap_or(&(0.85, 1.15)), p, false)).collect() };
    match mode {
        "rows" => for (e, r) in ev.iter().zip(all(&b)) { let r = r.unwrap();
            println!("{}\t{}\t{:.2}\t{:.3}\t{:.3}\t{}\t{}\t{:.0}\t{:.0}\t{}\t{}\t{}\t{}\t{:.7}\t{}\t{:.3}\t{:.3}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{}\t{}\t{}", e.sym, e.tt, r.pnl, r.up, r.dn, r.um, r.dm, r.ubey, r.dbey, r.touched, r.el, r.es, r.s, r.avg, r.hasb, r.nu, r.nd, r.sellgain, r.buygain, r.cost, r.long, r.short, r.drift, r.late.0, r.late.1, e.win) },
        "vars" => {
            let base = all(&b);
            let mut say = |n: &str, p: Par| { let r = all(&p);
                let (mut fb, mut same, mut fv) = (0, 0, 0);
                for (x, y) in base.iter().flatten().zip(r.iter().flatten()) { for (u, v) in [(x.up, y.up), (x.dn, y.dn)] { fb += u32::from(u > 0.0); fv += u32::from(v > 0.0); same += u32::from(u > 0.0 && v > 0.0) } }
                println!("{n}\t{}\tfilled legs base {fb} here {fv} both {same}", word(&ev, &r, |r| r.pnl)) };
            for x in [0.02, 0.03, 0.05, 0.08, 0.12] { say(&format!("x{x}"), Par { x, ..b }) }
            for s in [1000, 2000, 3000, 5000, 10000, 20000] { say(&format!("live {s}ms after minute"), Par { live: s, hist: true, ..b }) }
            say("F one more minute old", Par { lag: 60_000, ..b }); say("F 2 s old (last closed minute as of a-2s)", Par { lag: 2_000, ..b });
            say("settle avg", Par { set: Set::Avg, ..b }); say("settle first print", Par { set: Set::First, ..b }); say("settle vwap 5s", Par { set: Set::Vwap5, ..b });
            say("settle last before T", Par { set: Set::LastBefore, ..b }); say("settle block of the first second", Par { set: Set::OneSec, ..b });
            say("rejected", Par { reject: true, ..b }); say("entry gap charged", Par { entry_raw: true, ..b });
            for s in [0.0005, 0.001, 0.002, 0.005] { say(&format!("entry slip {s} a leg"), Par { slip: s, ..b }); say(&format!("entry slip {s} a leg, avg"), Par { slip: s, set: Set::Avg, ..b }) }
            for s in [0.001, 0.0025, 0.005, 0.01] { say(&format!("print {s} beyond the limit"), Par { need: s, ..b }); }
            say("settle mark at T", Par { set: Set::Mark, ..b }); say("settle mark at T, F a minute older", Par { set: Set::Mark, lag: 60_000, ..b }); say("settle mark, live 3 s", Par { set: Set::Mark, live: 3000, hist: true, ..b }); say("settle mark, rejected", Par { set: Set::Mark, reject: true, ..b }); say("settle mark, slip 0.2 %", Par { set: Set::Mark, slip: 0.002, ..b }); say("settle mark, slip 0.5 %", Par { set: Set::Mark, slip: 0.005, ..b });
            let mk = all(&Par { set: Set::Mark, ..b }); for (n, r) in [("block", &base), ("mark", &mk)] { println!("{n} sell fills only\t{}", word(&ev, r, |r| r.sellgain)); println!("{n} buy fills only\t{}", word(&ev, r, |r| r.buygain)); println!("{n} long\t{}", word(&ev, r, |r| r.long)); println!("{n} short\t{}", word(&ev, r, |r| r.short)); }
            let old = all(&Par { lag: 60_000, ..b }); let av = all(&Par { set: Set::Avg, ..b });
            for (((e, x), (y, z)), w) in ev.iter().zip(&base).zip(mk.iter().zip(&old)).zip(&av) { let (x, y, z, w) = (x.as_ref().unwrap(), y.as_ref().unwrap(), z.as_ref().unwrap(), w.as_ref().unwrap()); if (x.pnl - y.pnl).abs() > 5.0 || (x.pnl - z.pnl).abs() > 5.0 { println!("  {} {} page {:.1} avg {:.1} mark {:.1} F-minute-older {:.1}", e.sym, e.tt, x.pnl, w.pnl, y.pnl, z.pnl) } }
            println!("sell fills only\t{}", word(&ev, &base, |r| r.sellgain)); println!("buy fills only\t{}", word(&ev, &base, |r| r.buygain));
            println!("costs\t{}", word(&ev, &base, |r| r.cost)); println!("long only\t{}", word(&ev, &base, |r| r.long)); println!("short only\t{}", word(&ev, &base, |r| r.short));
            println!("drift of the contract entry to settlement, per long leg\t{}", word(&ev, &base, |r| r.drift));
        }
        "second" => {
            let say = |n: &str, p: Par| { let r = all(&p); let late = r.iter().flatten().filter(|r| r.late.0.max(r.late.1) > 0).count(); println!("{n}\t{}\tentry late {late}", word(&ev, &r, |r| r.pnl)) };
            say("page", b); for n in [2, 5, 10, 30] { say(&format!("moved every {n} min"), Par { every: n, ..b }) }
            for x in [0.03, 0.05] { say(&format!("x{x} never moved"), Par { x, every: 30, ..b }) }
            say("never moved, settled at the mark", Par { every: 30, set: Set::Mark, ..b }); say("every 10, mark", Par { every: 10, set: Set::Mark, ..b });
            for w in [5, 15, 55] { say(&format!("entry worst own-side print of {w} s"), Par { wide: w, ..b }) }
            for (n, e0, s0) in [("limits from T-60, entry T-61 (the row start60)", 61, 60), ("entry T-61, limits from T-30", 61, 30), ("entry T-60, limits from T-30", 60, 30), ("entry T-240, limits from T-30", 240, 30)] {
                for x in [0.03, 0.08] { say(&format!("x{x} {n}"), Par { x, ent: e0, start: s0, ..b }) }
                for w in [15, 55] { say(&format!("x0.08 {n}, worst print of {w} s"), Par { ent: e0, start: s0, wide: w, ..b }) } }
            for (l, s) in [(1000.0, 1.0), (5000.0, 1.0), (5000.0, 0.1), (2000.0, 0.1), (1000.0, 0.1)] { say(&format!("leg {l} share {s}"), Par { leg: l, share: s, ..b }) }
            let (mut n5, mut n05) = (0, 0); for (e, d) in ev.iter().zip(&data) { let en = e.t - 31 * 60_000; let v = |sell: bool| -> f64 { d.tr.iter().filter(|x| x.t >= en && x.t < en + 60_000 && x.sell == sell).map(|x| x.p * x.q).sum() }; let m = v(true).min(v(false)); n5 += u32::from(m < 5000.0); n05 += u32::from(m < 500.0) }
            for w in [0, 55] { let r: Vec<Option<R>> = all(&Par { ent: 61, start: 60, wide: w, ..b }).into_iter().zip(&ev).map(|(r, e)| if e.post + 60_000 > e.t - 61 * 60_000 { None } else { r }).collect(); println!("limits from T-60 without the contracts posted later, worst print {w} s\t{}", word(&ev, &r, |r| r.pnl)) }
            println!("one side of the entry minute under 5000 $: {n5}, under 500 $: {n05}");
            let r = all(&b); let (mut on, mut lt) = (vec![], vec![]); for r in r.iter().flatten() { let sp = (r.el - r.es) / ((r.el + r.es) / 2.0) * 100.0; if r.late.0.max(r.late.1) > 0 { lt.push(sp) } else { on.push(sp) } }
            println!("mean spread % on time {:.3} ({}), late {:.3} ({})", on.iter().sum::<f64>() / on.len() as f64, on.len(), lt.iter().sum::<f64>() / lt.len() as f64, lt.len());
            println!("sells: F at first fill against entry %: {}", ev.iter().zip(&data).zip(&r).filter_map(|((e, d), r)| { let r = r.as_ref()?; if r.um < 0 { return None } let f = ff(d, e, e.t - r.um * 60_000)?; Some(format!("{} {:+.1}", e.sym.trim_end_matches("USDT"), (f / ((r.el + r.es) / 2.0) - 1.0) * 100.0)) }).collect::<Vec<_>>().join(", "));
        }
        "after" => for (e, d) in ev.iter().zip(&data) { let i = d.tr.partition_point(|x| x.t < e.t); let av = avg(&d.ix, e.t - e.win * 60_000, e.t).unwrap();
            let lb = d.tr[..i].last().unwrap(); let af = &d.tr[i..]; let q: f64 = af.iter().map(|x| x.q * x.p).sum();
            let (s, _, _) = settle(d, e, Set::Block); let mut pr: Vec<f64> = af.iter().map(|x| x.p).collect(); pr.sort_by(f64::total_cmp); pr.dedup();
            let blk: f64 = af.iter().filter(|x| x.p == s).map(|x| x.q * x.p).sum();
            println!("{}\t{}\tn {}\tprices {}\t$ {:.0}\tblock$ {:.0}\tfirst {} last {}\tavg {:.7} block {:+.2}% range {:+.2}..{:+.2}% lastbefore {} {:+.2}%\tidx {:+.2}% mark {:+.2}%", e.sym, e.tt, af.len(), pr.len(), q, blk, af.first().map_or("-".into(), |x| hms(x.t)), af.last().map_or("-".into(), |x| hms(x.t)), av, (s / av - 1.0) * 100.0, pr.first().map_or(0.0, |x| (x / av - 1.0) * 100.0), pr.last().map_or(0.0, |x| (x / av - 1.0) * 100.0), hms(lb.t), (lb.p / av - 1.0) * 100.0, (last(&d.ix, e.t).unwrap() / av - 1.0) * 100.0, (last(&d.mk, e.t).unwrap() / av - 1.0) * 100.0) },
        "show" => { let e = &ev[0]; let r = run(&data[0], e, *bn.get(&e.sym).unwrap_or(&(0.85, 1.15)), &b, true).unwrap();
            println!("{} {} entry {} buy {} sell {} late {:?} settle {} avg {} pnl {:.2} sellgain {:.2} buygain {:.2} cost {:.2}", e.sym, e.tt, hms(e.t - 31 * 60_000), r.el, r.es, r.late, r.s, r.avg, r.pnl, r.sellgain, r.buygain, r.cost) }
        _ => {}
    }
    let _ = data.first().and_then(|d| d.ix.first()).map(|k| k.h + k.l);
}
