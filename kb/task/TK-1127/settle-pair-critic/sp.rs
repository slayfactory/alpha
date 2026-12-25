// TK-1127 / H-578 critic: own count of the pair on the 11 seen contracts (analysis only, not a base of anything).
// rustc -O sp.rs && ./sp <dir of csv> <mode>;  modes: mark | pair | entry | split | alone
use std::{env, fs};
#[derive(Clone, Copy)]
struct P { t: i64, p: f64, q: f64, bm: bool }
#[derive(Clone, Copy)]
struct B { t: i64, o: f64, h: f64, l: f64, c: f64 }
const M: i64 = 60_000;
// coin, T, days, own bound (exchangeInfo of 25.12.2026), enterable
const EV: [(&str, i64, &[&str], f64, bool); 11] = [
    ("1000000BOB", 1791190800000, &["2026-10-05"], 0.25, true),
    ("PROMPT", 1791190800000, &["2026-10-05"], 0.15, true),
    ("PUMPBTC", 1791190800000, &["2026-10-05"], 0.15, true),
    ("EPIC", 1792486800000, &["2026-10-20"], 0.15, true),
    ("MITO", 1792746000000, &["2026-10-22", "2026-10-23"], 0.15, false),
    ("PTB", 1792746000000, &["2026-10-22", "2026-10-23"], 0.15, false),
    ("VELODROME", 1793178000000, &["2026-10-28"], 0.15, true),
    ("HEI", 1797238800000, &["2026-12-14"], 0.15, true),
    ("MOVR", 1797238800000, &["2026-12-14"], 0.15, true),
    ("PNUT", 1797420600000, &["2026-12-15", "2026-12-16"], 0.15, false),
    ("GUA", 1797498000000, &["2026-12-16", "2026-12-17"], 0.20, false),
];
fn rows(f: String) -> Vec<Vec<String>> {
    fs::read_to_string(&f).expect(&f).lines().filter(|l| l.as_bytes()[0].is_ascii_digit())
        .map(|l| l.split(',').map(String::from).collect()).collect()
}
fn bars(dir: &str, c: &str, k: &str, ds: &[&str]) -> Vec<B> {
    ds.iter().flat_map(|d| rows(format!("{dir}/{c}USDT-{k}-{d}.csv"))).map(|r| B {
        t: r[0].parse().unwrap(), o: r[1].parse().unwrap(), h: r[2].parse().unwrap(), l: r[3].parse().unwrap(), c: r[4].parse().unwrap(),
    }).collect()
}
fn mid(b: &B) -> f64 { (b.o + b.c) / 2.0 }
fn avg(ix: &[B], a: i64, b: i64) -> f64 {
    let v: Vec<f64> = ix.iter().filter(|x| x.t >= a && x.t < b).map(mid).collect();
    v.iter().sum::<f64>() / v.len() as f64
}
fn last_close(ix: &[B], at: i64) -> f64 { ix.iter().filter(|x| x.t + M <= at).last().unwrap().c }
fn big_f(ix: &[B], at: i64, end: i64) -> f64 {
    let n = ((at - (end - 30 * M)) / M).clamp(0, 30) as f64;
    let now = last_close(ix, at);
    if n == 0.0 { now } else { avg(ix, end - 30 * M, at) * n / 30.0 + now * (1.0 - n / 30.0) }
}
// worst own-side print of the second; else the first later one: (price, seconds late)
fn mkt(p: &[P], at: i64, buy: bool) -> (f64, i64) {
    let k = p.partition_point(|x| x.t < at);
    let mut it = p[k..].iter().filter(|x| x.bm != buy);
    let f = it.next().unwrap();
    if f.t >= at + 1000 { return (f.p, (f.t - at) / 1000) }
    let mut w = f.p;
    for x in it.take_while(|x| x.t < at + 1000) { w = if buy { w.max(x.p) } else { w.min(x.p) } }
    (w, 0)
}
#[derive(Clone, Copy)]
struct Cfg { x: f64, bound: Option<f64>, clamp: bool, alone: Option<f64>, entry_min: i64, fair: bool }
struct R { pnl: f64, l: f64, s: f64, tl: i64, ts: i64, taker: f64, dist: f64, bound_hit: u32 }
fn pair(p: &[P], ix: &[B], mk: &[B], end: i64, settle: f64, c: &Cfg) -> R {
    let at = end - c.entry_min * M;
    let (mut el, _) = mkt(p, at, true);
    let (mut es, _) = mkt(p, at, false);
    if c.fair && es > el { let m = (el + es) / 2.0; el = m; es = m; }
    let q = 500.0 / ((el + es) / 2.0);
    let (mut ol, mut os) = (q, q);
    let (mut cash, mut fee) = (q * (es - el), q * (es + el) * 0.00035);
    let (mut tl, mut ts, mut taker) = (99, 99, 0.0);
    // dist: what the limits stood off F at the fills, $; the rest of the profit is F running while one leg is alone
    let (mut dist, mut bound_hit) = (0.0, 0u32);
    for k in (1..=30).rev() {
        let a = end - k * M;
        let f = big_f(ix, a, end);
        let m = last_close(mk, a);
        // a leg left alone from an earlier minute may stand at another distance
        let (xu, xd) = match c.alone {
            Some(y) if os == 0.0 && ol > 0.0 => (y, c.x),
            Some(y) if ol == 0.0 && os > 0.0 => (c.x, y),
            _ => (c.x, c.x),
        };
        let (mut up, mut dn) = (f * (1.0 + xu), f * (1.0 - xd));
        let (mut u_ok, mut d_ok) = (true, true);
        if let Some(b) = c.bound {
            let (lo, hi) = (m * (1.0 - b), m * (1.0 + b));
            if up < lo { if ol > 0.0 { bound_hit += 1 } if c.clamp { up = lo } else { u_ok = false } }
            if dn > hi { if os > 0.0 { bound_hit += 1 } if c.clamp { dn = hi } else { d_ok = false } }
        }
        let i = p.partition_point(|x| x.t < a + 1000);
        for x in p[i..].iter().take_while(|x| x.t < a + M) {
            if u_ok && ol > 0.0 && x.p > up {
                let z = ol.min(x.q); ol -= z; dist += z * (up - f); cash += z * up; fee += z * up * 0.00014; tl = tl.min(30 - k);
                if x.t < a + 2000 { taker += z * up }
            }
            if d_ok && os > 0.0 && x.p < dn {
                let z = os.min(x.q); os -= z; dist += z * (f - dn); cash -= z * dn; fee += z * dn * 0.00014; ts = ts.min(30 - k);
                if x.t < a + 2000 { taker += z * dn }
            }
            // a dust rest counts as closed
            if ol < q * 1e-9 { ol = 0.0 }
            if os < q * 1e-9 { os = 0.0 }
        }
    }
    cash += (ol - os) * settle;
    fee += (ol + os) * settle * 0.00035;
    // entry legs were booked as cash q*(es-el); the closing legs above are full notionals: long sold, short bought
    R { pnl: cash - fee, l: 1.0 - ol / q, s: 1.0 - os / q, tl, ts, taker, dist, bound_hit }
}
fn show(name: &str, v: &[(f64, bool, i64)]) {
    let s = |f: &dyn Fn(&(f64, bool, i64)) -> bool| -> (f64, usize, usize, f64) {
        let w: Vec<f64> = v.iter().filter(|x| f(x)).map(|x| x.0).collect();
        (w.iter().sum(), w.iter().filter(|x| **x > 0.0).count(), w.len(), w.iter().cloned().fold(f64::MAX, f64::min))
    };
    let mut ts: Vec<i64> = v.iter().map(|x| x.2).collect(); ts.dedup();
    let per: Vec<f64> = ts.iter().map(|t| v.iter().filter(|x| x.2 == *t).map(|x| x.0).sum()).collect();
    let (a, e) = (s(&|_| true), s(&|x| x.1));
    println!("{name:<34} all {:+7.0} {:>2}/{:<2} worst {:+6.0} | can enter {:+7.0} {}/{} | T {}/{} {}", a.0, a.1, a.2, a.3, e.0, e.1, e.2,
        per.iter().filter(|x| **x > 0.0).count(), per.len(), per.iter().map(|x| format!("{x:+.0}")).collect::<Vec<_>>().join(" "));
}
fn main() {
    let a: Vec<String> = env::args().collect();
    let (dir, mode) = (&a[1], a[2].as_str());
    let d: Vec<_> = EV.iter().map(|&(c, end, ds, b, ok)| {
        let mut p: Vec<P> = ds.iter().flat_map(|d| rows(format!("{dir}/{c}USDT-aggTrades-{d}.csv"))).map(|r| P {
            t: r[5].parse().unwrap(), p: r[1].parse().unwrap(), q: r[2].parse().unwrap(), bm: r[6].eq_ignore_ascii_case("true") }).collect();
        p.sort_by_key(|x| x.t);
        let ix = bars(dir, c, "indexPriceKlines", ds);
        let mk = bars(dir, c, "markPriceKlines", ds);
        // the block of the settlement: the price with the most quantity from T on
        let mut by: std::collections::HashMap<u64, f64> = Default::default();
        for x in p.iter().filter(|x| x.t >= end) { *by.entry(x.p.to_bits()).or_default() += x.q }
        let st = f64::from_bits(*by.iter().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0);
        (c, end, b, ok, p, ix, mk, st)
    }).collect();
    if mode == "mark" {
        println!("coin min | index close, running average, F, mark close, last print | mark/index, mark/average, F*1.03/mark, F*0.97/mark, print/F");
        for (c, end, _, _, p, ix, mk, _) in &d {
            for k in [31, 30, 28, 25, 20, 15, 10, 5, 1] {
                let at = end - k * M;
                let i = last_close(ix, at); let m = last_close(mk, at); let f = big_f(ix, at, *end);
                let r = avg(ix, (end - 30 * M).min(at - M), at);
                let lp = p[p.partition_point(|x| x.t < at) - 1].p;
                println!("{c:<11}-{k:<3}| {i:.7} {r:.7} {f:.7} {m:.7} {lp:.7} | {:+6.2} {:+6.2} {:+6.1} {:+6.1} {:+6.1}",
                    (m / i - 1.) * 100., (m / r - 1.) * 100., (f * 1.03 / m - 1.) * 100., (f * 0.97 / m - 1.) * 100., (lp / f - 1.) * 100.);
            }
        }
    }
    let base = Cfg { x: 0.03, bound: Some(0.10), clamp: true, alone: None, entry_min: 31, fair: false };
    let run = |name: &str, c: Cfg, own: bool| {
        let v: Vec<_> = d.iter().map(|(_, end, b, ok, p, ix, mk, st)| {
            let c = if own { Cfg { bound: Some(*b), ..c } } else { c };
            (pair(p, ix, mk, *end, *st, &c).pnl, *ok, *end)
        }).collect();
        show(name, &v);
    };
    if mode == "pair" {
        for x in [0.02, 0.03, 0.05, 0.08, 0.12] {
            let b = Cfg { x, ..base };
            run(&format!("x{:.0} bound 10 moved (page)", x * 100.), b, false);
            run(&format!("x{:.0} bound 10 rejected", x * 100.), Cfg { clamp: false, ..b }, false);
            run(&format!("x{:.0} own bound moved", x * 100.), b, true);
            run(&format!("x{:.0} own bound rejected", x * 100.), Cfg { clamp: false, ..b }, true);
            run(&format!("x{:.0} own bound moved, no gift", x * 100.), Cfg { fair: true, ..b }, true);
        }
        println!("by contract, x3 own bound moved: pnl, long part, short part, minute of each, $ filled in the first second of an order");
        for (c, end, b, _, p, ix, mk, st) in &d {
            let r = pair(p, ix, mk, *end, *st, &Cfg { bound: Some(*b), ..base });
            println!("{c:<11} {:+7.2} {:.2} {:.2} {:>3} {:>3} {:.0}", r.pnl, r.l, r.s, r.tl, r.ts, r.taker);
        }
    }
    if mode == "entry" {
        println!("coin: minutes before T: cost of the pair in % of the leg (buy - sell), seconds late of buy / sell");
        for (c, end, _, ok, p, ..) in &d {
            let s: Vec<String> = [31, 45, 60, 120, 240, 480].iter().map(|k| {
                let (b, lb) = mkt(p, end - k * M, true); let (s, ls) = mkt(p, end - k * M, false);
                format!("-{k}: {:+.2} ({lb}/{ls})", (b / s - 1.) * 100.)
            }).collect();
            println!("{c:<11}{} {}", if *ok { "+" } else { "-" }, s.join("  "));
        }
        for k in [31, 45, 60, 120, 240, 480] {
            run(&format!("x3 own bound, entry T-{k}"), Cfg { entry_min: k, ..base }, true);
            run(&format!("x3 own bound, T-{k}, no gift"), Cfg { entry_min: k, fair: true, ..base }, true);
        }
    }
    if mode == "split" {
        for x in [0.03, 0.08] {
            println!("x{:.0} own bound moved, no gift: coin, $ | distance from F at the fills | F running while a leg is alone | entry + fees | orders on the bound", x * 100.);
            let mut z = [0.0; 4];
            for (c, end, b, _, p, ix, mk, st) in &d {
                let r = pair(p, ix, mk, *end, *st, &Cfg { x, bound: Some(*b), fair: true, ..base });
                let at = end - 31 * M; let (e, s) = (mkt(p, at, true).0, mkt(p, at, false).0);
                let cost = if s > e { 0.0 } else { 500.0 * (e - s) / ((e + s) / 2.0) } + 0.5;
                let run = r.pnl - r.dist + cost;
                for (a, v) in z.iter_mut().zip([r.pnl, r.dist, run, -cost]) { *a += v }
                println!("{c:<11} {:+7.1} | {:+6.1} | {:+7.1} | {:+6.1} | {}", r.pnl, r.dist, run, -cost, r.bound_hit);
            }
            println!("sum         {:+7.1} | {:+6.1} | {:+7.1} | {:+6.1}", z[0], z[1], z[2], z[3]);
        }
    }
    if mode == "alone" {
        for x in [0.03, 0.08] {
            for (n, y) in [("held to T", None), ("limit at F", Some(0.0)), ("limit 1 % off F", Some(0.01))] {
                run(&format!("x{:.0} own bound, other leg {n}", x * 100.), Cfg { x, alone: y, fair: true, ..base }, true);
            }
        }
        for (c, end, b, _, p, ix, mk, st) in &d {
            let s: Vec<String> = [None, Some(0.0), Some(0.01)].iter().map(|y| {
                let r = pair(p, ix, mk, *end, *st, &Cfg { bound: Some(*b), alone: *y, fair: true, ..base });
                format!("{:+7.2} ({:.2}/{:.2})", r.pnl, r.l, r.s)
            }).collect();
            println!("x3 {c:<11} {}", s.join("  "));
        }
    }
}
