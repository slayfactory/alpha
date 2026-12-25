// TK-1127 / H-578 critic of the reading: sensitivity of the named trade (x 8 %) on the 84 contracts of the past read, own code.
// Analysis only, not a base of anything. rustc -O sc.rs && ./sc <files dir> <settle.tsv>
use std::{collections::BTreeMap, env, fs, io::{BufRead, BufReader}};
#[derive(Clone, Copy)]
struct P { t: i64, p: f64, q: f64, bm: bool }
#[derive(Clone, Copy)]
struct B { t: i64, o: f64, h: f64, l: f64, c: f64 }
const M: i64 = 60_000;
struct C { coin: String, ts: String, end: i64, win: i64, down: f64, up: f64, s: f64, p: Vec<P>, ix: Vec<B>, mk: Vec<B> }
// days since 1970 of a civil date
fn days(y: i64, m: i64, d: i64) -> i64 { let y = if m <= 2 { y - 1 } else { y }; let era = y.div_euclid(400); let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1; era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468 }
fn civil(z: i64) -> String { let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), m, d) }
fn ms(s: &str) -> i64 { let n = |a: usize, b: usize| s[a..b].parse::<i64>().unwrap();
    (days(n(0, 4), n(5, 7), n(8, 10)) * 86400 + n(11, 13) * 3600 + n(14, 16) * 60 + n(17, 19)) * 1000 }
fn lines(f: &str) -> impl Iterator<Item = String> { BufReader::with_capacity(1 << 20, fs::File::open(f).expect(f)).lines().map(|l| l.unwrap()).filter(|l| l.as_bytes().first().is_some_and(|b| b.is_ascii_digit())) }
fn bars(dir: &str, sym: &str, k: &str, end: i64) -> Vec<B> {
    let mut v = vec![];
    for d in [end - 86_400_000, end] { let f = format!("{dir}/{sym}-{k}-{}.csv", civil(d.div_euclid(86_400_000)));
        if fs::metadata(&f).is_err() { continue }
        for l in lines(&f) { let x: Vec<&str> = l.split(',').collect(); let g = |i: usize| x[i].parse::<f64>().unwrap();
            v.push(B { t: x[0].parse().unwrap(), o: g(1), h: g(2), l: g(3), c: g(4) }) } }
    v
}
fn load(dir: &str, r: &[&str]) -> C {
    let end = ms(r[1]); let sym = format!("{}USDT", r[0]); let mut p = vec![];
    for d in [end - 86_400_000, end] { let f = format!("{dir}/{sym}-aggTrades-{}.csv", civil(d.div_euclid(86_400_000)));
        if fs::metadata(&f).is_err() { continue }
        for l in lines(&f) { let x: Vec<&str> = l.split(',').collect(); let t: i64 = x[5].parse().unwrap();
            if t >= end - 40 * M && t < end { p.push(P { t, p: x[1].parse().unwrap(), q: x[2].parse().unwrap(), bm: x[6].eq_ignore_ascii_case("true") }) } } }
    C { coin: r[0].into(), ts: r[1][..10].into(), end, win: r[6].parse().unwrap(), down: r[7].parse().unwrap(), up: r[8].parse().unwrap(), s: r[10].parse().unwrap(), p,
        ix: bars(dir, &sym, "indexPriceKlines", end), mk: bars(dir, &sym, "markPriceKlines", end) }
}
fn close(b: &[B], at: i64) -> f64 { b[b.partition_point(|x| x.t + M <= at) - 1].c }
fn big_f(c: &C, at: i64) -> f64 { let a = c.end - c.win * M; let gone = ((at - a) / M).clamp(0, c.win) as f64; let now = close(&c.ix, at);
    let v: Vec<f64> = c.ix.iter().filter(|x| x.t >= a && x.t < at).map(|x| (x.o + x.c) / 2.0).collect();
    if v.is_empty() { now } else { v.iter().sum::<f64>() / v.len() as f64 * gone / c.win as f64 + now * (1.0 - gone / c.win as f64) } }
fn mkt(p: &[P], at: i64, buy: bool) -> f64 { let k = p.partition_point(|x| x.t < at); let mut it = p[k..].iter().filter(|x| x.bm != buy);
    let Some(f) = it.next() else { return f64::NAN }; if f.t >= at + 1000 { return f.p }
    it.take_while(|x| x.t < at + 1000).fold(f.p, |w, x| if buy { w.max(x.p) } else { w.min(x.p) }) }
#[derive(Clone, Copy)]
struct G { x: f64, leg: f64, share: f64, live_s: i64, every: i64, stop_at: i64, wide: i64, adl: f64, avg: bool }
const BASE: G = G { x: 0.08, leg: 500.0, share: 1.0, live_s: 1, every: 1, stop_at: 0, wide: 0, adl: 0.0, avg: false };
#[derive(Default, Clone, Copy)]
struct R { pnl: f64, sf: f64, bf: f64, hit: bool, ds: f64, db: f64, us: f64, ub: f64, fs: f64, fb: f64 }
fn run(c: &C, g: &G) -> R {
    let at = c.end - 31 * M; let (mut el, mut es) = (mkt(&c.p, at, true), mkt(&c.p, at, false));
    if g.wide > 0 { // the worst own-side print of the whole stretch after the entry moment, no middle
        for x in c.p.iter().filter(|x| x.t >= at && x.t < at + g.wide * 1000) { if x.bm { es = es.min(x.p) } else { el = el.max(x.p) } } }
    if es > el { let m = (el + es) / 2.0; el = m; es = m }
    let q = g.leg / ((el + es) / 2.0); let (mut l, mut s, mut cash, mut fee) = (q, q, 0.0, q * (el + es) * 0.00035);
    let (mut up, mut dn, mut f0) = (f64::INFINITY, 0.0, 0.0); let mut r = R::default();
    for k in (1..=30).rev() { let a = c.end - k * M;
        if g.adl > 0.0 && !r.hit { // the winning side is taken at the mark of the last closed minute once the mark ran `adl` off the entry; orders are gone,
            // the other side goes by market 5 s later
            let m = close(&c.mk, a); let e = (el + es) / 2.0;
            if (m <= e * (1.0 - g.adl) && s > 0.0) || (m >= e * (1.0 + g.adl) && l > 0.0) { r.hit = true;
                if m < e { cash += s * (es - m); fee += s * m * 0.00035; s = 0.0; if l > 0.0 { let z = mkt(&c.p, a + 5000, false); if !z.is_nan() { cash += l * (z - el); fee += l * z * 0.00035; l = 0.0 } } }
                else { cash += l * (m - el); fee += l * m * 0.00035; l = 0.0; if s > 0.0 { let z = mkt(&c.p, a + 5000, true); if !z.is_nan() { cash += s * (es - z); fee += s * z * 0.00035; s = 0.0 } } }
                break } }
        let fresh = (30 - k) % g.every == 0 && (g.stop_at == 0 || k == 30);
        if fresh { let f = big_f(c, a); f0 = f; let m = close(&c.mk, a); up = (f * (1.0 + g.x)).max(m * c.down); dn = (f * (1.0 - g.x)).min(m * c.up) }
        let from = a + if fresh { g.live_s * 1000 } else { 0 };
        for x in &c.p[c.p.partition_point(|x| x.t < from)..c.p.partition_point(|x| x.t < a + M)] {
            if x.p > up && l > 0.0 { let v = l.min(x.q * g.share); l -= v; r.ds += v * (up - f0); r.us += v / q * up; r.fs += v / q * f0; cash += v * (up - el); fee += v * up * 0.00014 }
            if x.p < dn && s > 0.0 { let v = s.min(x.q * g.share); s -= v; r.db += v * (f0 - dn); r.ub += v / q * dn; r.fb += v / q * f0; cash += v * (es - dn); fee += v * dn * 0.00014 } } }
    let z = if g.avg { let a = c.end - c.win * M; let v: Vec<f64> = c.ix.iter().filter(|x| x.t >= a && x.t < c.end).map(|x| (x.o + x.c) / 2.0).collect(); v.iter().sum::<f64>() / v.len() as f64 } else { c.s };
    cash += l * (z - el) + s * (es - z); fee += (l + s) * z * 0.00035;
    r.pnl = cash - fee; r.sf = 1.0 - l / q; r.bf = 1.0 - s / q; r
}
fn stat(name: &str, c: &[C], v: &[R]) {
    let mut t: BTreeMap<i64, f64> = BTreeMap::new(); for (c, r) in c.iter().zip(v) { *t.entry(c.end).or_default() += r.pnl }
    let n = t.len() as f64; let s: f64 = t.values().sum(); let m = s / n; let e = (t.values().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0) / n).sqrt();
    println!("{name}\t{s:.1}\t{:.1}\t{:.2}\t{}\t{}\t{:.1}\t{:.1}\t{}", s - t.values().cloned().fold(f64::MIN, f64::max), m - 1.678 * e, t.values().filter(|x| **x > 0.0).count(),
        v.iter().filter(|r| r.pnl > 0.0).count(), t.values().cloned().fold(f64::MAX, f64::min), v.iter().map(|r| r.pnl).fold(f64::MAX, f64::min), v.iter().filter(|r| r.hit).count());
}
fn main() {
    let a: Vec<String> = env::args().collect(); let txt = fs::read_to_string(&a[2]).unwrap();
    let ls: Vec<&str> = txt.lines().skip(1).collect(); let dir = a[1].as_str();
    let cs: Vec<C> = std::thread::scope(|z| { let h: Vec<_> = ls.chunks(21).map(|w| z.spawn(move || w.iter().map(|l| load(dir, &l.split('\t').collect::<Vec<_>>())).collect::<Vec<C>>())).collect(); h.into_iter().flat_map(|h| h.join().unwrap()).collect() });
    println!("variant\tsum\tno_best_T\tmean-t*e\tT>0\tc>0\tworst_T\tworst_c\tadl_hits");
    let go = |n: &str, g: G| { let v: Vec<R> = cs.iter().map(|c| run(c, &g)).collect(); stat(n, &cs, &v); v };
    let base = go("base", BASE);
    go("base, all settled at the average", G { avg: true, ..BASE });
    for leg in [500.0, 1000.0, 2000.0, 5000.0, 10000.0, 20000.0] { for share in [1.0, 0.25, 0.1, 0.03] { go(&format!("leg {leg} share {share}"), G { leg, share, ..BASE }); } }
    for s in [5, 20, 40] { go(&format!("order live {s} s after the minute"), G { live_s: s, ..BASE }); }
    for e in [2, 5, 10] { go(&format!("moved every {e} min"), G { every: e, ..BASE }); }
    go("closing limits set once at T-30, never moved", G { stop_at: 1, ..BASE });
    for w in [5, 15, 55] { go(&format!("entry at the worst own-side print of {w} s, no middle where crossed"), G { wide: w, ..BASE }); }
    for d in [0.1, 0.15, 0.2, 0.3] { let v = go(&format!("ADL once the mark ran {d}"), G { adl: d, ..BASE });
        println!("   hit: {}", cs.iter().zip(&v).zip(&base).filter(|x| x.0 .1.hit).map(|((c, r), b)| format!("{} {:.0}>{:.0}", c.coin, b.pnl, r.pnl)).collect::<Vec<_>>().join(", ")); }
    println!("distance: sells {:.0}, buys {:.0}", base.iter().map(|r| r.ds).sum::<f64>(), base.iter().map(|r| r.db).sum::<f64>());
    let diff = |n: &str, g: G| { let v: Vec<R> = cs.iter().map(|c| run(c, &g)).collect(); stat(n, &cs, &v);
        println!("   moved over 15 $: {}", cs.iter().zip(&v).zip(&base).filter(|x| (x.0 .1.pnl - x.1.pnl).abs() > 15.0 * g.leg / 500.0).map(|((c, r), b)| format!("{} {:.0}>{:.0}", c.coin, b.pnl, r.pnl)).collect::<Vec<_>>().join(", ")); };
    diff("live 10 s", G { live_s: 10, ..BASE }); diff("live 20 s", G { live_s: 20, ..BASE }); diff("moved every 5", G { every: 5, ..BASE }); diff("never moved", G { stop_at: 1, ..BASE }); diff("entry 55 s worst", G { wide: 55, ..BASE });
    let mix = G { share: 0.1, live_s: 5, wide: 5, ..BASE }; diff("mixed: share .1, live 5 s, entry worst of 5 s", mix); diff("mixed + ADL .2", G { adl: 0.2, ..mix }); diff("mixed + ADL .1", G { adl: 0.1, ..mix });
    for leg in [1000.0, 2000.0, 5000.0, 10000.0] { diff(&format!("mixed leg {leg}"), G { leg, ..mix }); }
    for x in [0.02, 0.03, 0.05] { let g = G { x, ..BASE }; go(&format!("x {x}"), g); go(&format!("x {x} mixed"), G { x, ..mix }); go(&format!("x {x} never moved"), G { stop_at: 1, ..g }); go(&format!("x {x} live 20 s"), G { live_s: 20, ..g }); }
    // the short alone, no order after the ban: sold at the entry moment, settled at T
    for w in [1, 5, 15, 55] { let v: Vec<R> = cs.iter().map(|c| { let at = c.end - 31 * M; let (b, s0) = (mkt(&c.p, at, true), mkt(&c.p, at, false));
        let s = if w == 1 { if s0 > b { (s0 + b) / 2.0 } else { s0 } } else { c.p.iter().filter(|x| x.t >= at && x.t < at + w * 1000 && x.bm).map(|x| x.p).fold(s0.min(b), f64::min) };
        let q = 500.0 / s; R { pnl: q * (s - c.s) - q * (s + c.s) * 0.00035, ..R::default() } }).collect(); stat(&format!("short alone, held, no limit, worst sell print of {w} s"), &cs, &v); }
    println!("\ncoin\tT\tpnl\tentry minute buy $\tentry minute sell $\tprints beyond sell: taker buy share\tbeyond buy: taker sell share\tlast30 $");
    for (c, r) in cs.iter().zip(&base) { let at = c.end - 31 * M; let w = |b: bool| -> f64 { c.p.iter().filter(|x| x.t >= at && x.t < at + M && x.bm != b).map(|x| x.p * x.q).sum() };
        let (mut bu, mut bt, mut su, mut st) = (0.0, 0.0, 0.0, 0.0);
        for k in 1..=30 { let a = c.end - k * M; let f = big_f(c, a); for x in c.p.iter().filter(|x| x.t >= a + 1000 && x.t < a + M) { let d = x.p * x.q;
            if x.p > f * 1.08 { bt += d; if !x.bm { bu += d } } if x.p < f * 0.92 { st += d; if x.bm { su += d } } } }
        println!("{}\t{}\t{:.1}\t{:.0}\t{:.0}\t{:.2}\t{:.2}\t{:.0}", c.coin, c.ts, r.pnl, w(true), w(false), bu / bt, su / st, c.p.iter().filter(|x| x.t >= c.end - 30 * M).map(|x| x.p * x.q).sum::<f64>()) }
    println!();
    println!("coin\tT\tpnl\tside\tfill price against entry %\tF at the fill against entry %");
    for c in &cs { let r = run(c, &BASE); let at = c.end - 31 * M; let e = (mkt(&c.p, at, true) + mkt(&c.p, at, false)) / 2.0;
        for (n, sh, u, f) in [("sell", r.sf, r.us, r.fs), ("buy", r.bf, r.ub, r.fb)] { if sh > 0.0 { println!("{}\t{}\t{:.1}\t{n}\t{:+.1}\t{:+.1}", c.coin, c.ts, r.pnl, (u / sh / e - 1.0) * 100.0, (f / sh / e - 1.0) * 100.0) } } }
}
