//! TK-1125, validation A: a second engine of the stick strategy, written from the rules alone.
//! `second run <store> <out dir> <range> [threads]` | `second extract | steps` (the same, once), then `second again` and `second cut` on what they kept.
//! The blows are kept in `<out dir>/blows-<range>.tsv`; when the file stands, only their coin-days are read again.
mod cmp;
mod sim;
mod tape;

use sim::{blows, fill, order, size, walk, Blow, Ev, Lot, Order, Rule};
use std::fmt::Write as _;
use std::io::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;
use tape::{date, day_no, grid, read, Tk, DAY};

/// The four rows and the flight.
const FL: i64 = 4;
const V4: Rule = Rule { near: true, clock: true, refuse: true, take: true, lim: true, fl: FL, mo: 0, peek: false };
const V1: Rule = Rule { near: false, clock: false, refuse: true, take: false, lim: false, fl: FL, mo: 0, peek: false };

#[derive(Clone, Copy, PartialEq)]
enum Class {
    Fine,
    Still,
    Out,
}

struct Ctx {
    coin: String,
    day: i64,
    tk: Vec<Tk>,
    q: Vec<f64>,
    /// First print of the day itself and of the day after.
    d0: usize,
    d1: usize,
    step: i64,
}

fn load(root: &str, coin: &str, day: i64, lo: i64, hi: i64) -> Option<Ctx> {
    let rd = |d: i64| if d < lo || d > hi { None } else { read(root, coin, &date(d), d * DAY, true) };
    let cur = rd(day)?;
    let mut c = Ctx {
        coin: coin.into(), day, tk: vec![], q: vec![], d0: 0, d1: 0, step: grid(&cur),
    };
    if let Some(p) = rd(day - 1).filter(|p| !p.tk.is_empty()) {
        c.step = grid(&p);
        c.tk = p.tk;
        c.q = p.q;
    }
    c.d0 = c.tk.len();
    c.tk.extend(cur.tk);
    c.q.extend(cur.q);
    c.d1 = c.tk.len();
    if let Some(n) = rd(day + 1) {
        c.tk.extend(n.tk);
        c.q.extend(n.q);
    }
    Some(c)
}

/// High over low of the minute closes of the 240 minutes complete before the stick's minute.
fn still(tk: &[Tk], t0: i64) -> Option<f64> {
    let m1 = t0 / 60_000 * 60_000;
    let m0 = m1 - 240 * 60_000;
    if tk[0].t > m0 {
        return None;
    }
    let a = tk.partition_point(|x| x.t < m0);
    let (mut lo, mut hi) = (i64::MAX, 0);
    for k in a..tk.len() {
        if tk[k].t >= m1 {
            break;
        }
        if k + 1 == tk.len() || tk[k + 1].t / 60_000 != tk[k].t / 60_000 {
            lo = lo.min(tk[k].px);
            hi = hi.max(tk[k].px);
        }
    }
    (hi > 0).then(|| hi as f64 / lo as f64 - 1.0)
}

struct Row {
    var: &'static str,
    coin: String,
    day: i64,
    class: Class,
    b: Blow,
    o: Option<Order>,
    l: Option<Lot>,
    step: i64,
}

const RULES: [(&str, Rule); 5] = [
    ("v4w", Rule { near: true, ..V1 }),
    ("v4p", V4),
    ("v4q", Rule { refuse: false, ..V4 }),
    ("v1p", V1),
    ("v1q", Rule { refuse: false, ..V1 }),
];

/// The list looks at the order: the step of the day before is under 0.01 % of its price.
fn listed(c: &Ctx, o: &Order) -> bool {
    c.step * 10_000 < o.px
}

/// `class` = still or out as the coin stood before the blow; the order's price may put it on the list.
fn trade(c: &Ctx, b: &Blow, r: &Rule, class: &mut Class, ev: &mut Vec<Ev>) -> (Option<Order>, Option<Lot>) {
    // The second and the half belong to the list; the still line keeps the order until the MACD breaks, and the lot whole.
    let Some(mut o) = order(&c.tk, b, &Rule { clock: false, ..*r }, c.step, ev) else { return (None, None) };
    if listed(c, &o) {
        *class = Class::Fine;
    }
    let take = *class == Class::Fine;
    if r.clock && take {
        o.off = o.off.min(o.send + r.fl + 1001);
    }
    let Some((k, cap)) = fill(&c.tk, &c.q, b.s, o.px, c.step, o.at, o.off) else { return (Some(o), None) };
    let plan = size(o.px, o.dist);
    let r = Rule { take: r.take && take, ..*r };
    let mut l = walk(&c.tk, &c.q, c.step, b.s, c.tk[k].t, o.px, o.dist, plan.min(cap), &r, sim::MAKER, ev);
    (l.plan, l.cap) = (plan, cap);
    (Some(o), Some(l))
}

/// Minutes of tape kept around a blow by `extract`: 5 before (the averages of the MACD), 4 after (the way out).
const AROUND: (i64, i64) = (300_000, 240_000);

/// The step of the day before and whether it is under 0.01 % of its last price, for each day of a coin that has a blow.
fn steps(root: &str, coin: &str, lo: i64, days: &Blows, w: &mut Vec<u8>) {
    for (d, _, _) in days {
        let y = if *d > lo { read(root, coin, &date(d - 1), (d - 1) * DAY, false) } else { None };
        let first = y.is_none();
        let y = y.unwrap_or_else(|| read(root, coin, &date(*d), d * DAY, false).unwrap());
        let p = if first { y.tk[0].px } else { y.tk[y.tk.len() - 1].px };
        let g = grid(&y);
        writeln!(w, "{coin}\t{d}\t{g}\t{}\t{}", u8::from(g * 10_000 < p), u8::from(first)).unwrap();
    }
}

fn kept_steps(path: &str) -> std::collections::HashMap<(String, i64), i64> {
    let s = std::fs::read_to_string(path).unwrap();
    s.lines()
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            ((f[0].into(), f[1].parse().unwrap()), f[2].parse().unwrap())
        })
        .collect()
}

/// Everything a blow needs, cut out once: later passes read these and not the days.
fn extract(root: &str, coin: &str, lo: i64, hi: i64, days: Blows, w: &mut Vec<u8>) {
    for (d, v, _) in days {
        let c = load(root, coin, d, lo, hi).unwrap();
        for mut b in v {
            seat(&c, &mut b);
            let a = c.tk.partition_point(|k| k.t < b.t0 - AROUND.0);
            let z = c.tk.partition_point(|k| k.t < b.t0 + AROUND.1);
            w.push(coin.len() as u8);
            w.extend(coin.as_bytes());
            let calm = i64::from(b.s < 0 && still(&c.tk, b.t0).is_some_and(|r| r <= 0.10));
            for x in [d, class_of(&c, &b) as i64, c.step, b.s, b.t0, b.refpx, (b.i0 - a) as i64, (z - a) as i64, calm] {
                w.extend(x.to_le_bytes());
            }
            for k in a..z {
                w.extend(c.tk[k].px.to_le_bytes());
                w.extend(((c.tk[k].t - b.t0) as i32).to_le_bytes());
                w.push(u8::from(c.tk[k].sold));
                w.extend(c.q[k].to_le_bytes());
            }
        }
    }
}

/// The kept slices of a range, one blow at a time.
fn slices(path: &str, mut each: impl FnMut(Ctx, Blow, Class)) {
    let steps = kept_steps(&path.replace("slices-", "steps-").replace(".zst", ".tsv"));
    let f = std::fs::File::open(path).unwrap();
    let mut r = std::io::BufReader::with_capacity(1 << 20, zstd::stream::read::Decoder::new(f).unwrap());
    let mut one = [0u8; 1];
    while std::io::Read::read(&mut r, &mut one).unwrap() == 1 {
        let mut take = |n: usize| {
            let mut v = vec![0u8; n];
            std::io::Read::read_exact(&mut r, &mut v).unwrap();
            v
        };
        let coin = String::from_utf8(take(one[0] as usize)).unwrap();
        let h: Vec<i64> = take(72).chunks(8).map(|x| i64::from_le_bytes(x.try_into().unwrap())).collect();
        let body = take(h[7] as usize * 21);
        let step = steps[&(coin.clone(), h[0])];
        let class = if h[8] == 1 { Class::Still } else { Class::Out };
        let (mut tk, mut q) = (Vec::with_capacity(h[7] as usize), Vec::with_capacity(h[7] as usize));
        for x in body.chunks(21) {
            tk.push(Tk {
                px: i64::from_le_bytes(x[..8].try_into().unwrap()),
                t: h[4] + i64::from(i32::from_le_bytes(x[8..12].try_into().unwrap())),
                sold: x[12] == 1,
            });
            q.push(f64::from_le_bytes(x[13..21].try_into().unwrap()));
        }
        let b = Blow { s: h[3], t0: h[4], i0: h[6] as usize, refpx: h[5] };
        each(Ctx { coin, day: h[0], tk, q, d0: 0, d1: 0, step }, b, class);
    }
}

fn from_slices(path: &str, mo: i64) -> Vec<Row> {
    let mut out = Vec::new();
    slices(path, |c, b, before| {
        for (var, r) in RULES {
            let mut class = before;
            let (o, l) = trade(&c, &b, &Rule { mo, ..r }, &mut class, &mut vec![]);
            out.push(Row { var, coin: c.coin.clone(), day: c.day, class, b, o, l, step: c.step });
        }
    });
    out
}

/// The placebos of one version-4 blow: the side turned over at the fill, and orders at random moments.
fn placebo(c: &Ctx, b: &Blow, o: &Order, l: Option<&Lot>, class: Class, rnd: &mut u64, out: &mut Vec<Row>) {
    let r = Rule { take: class == Class::Fine, ..V4 };
    let mut push = |var, l: Lot| {
        out.push(Row { var, coin: c.coin.clone(), day: c.day, class, b: *b, o: Some(o.clone()), l: Some(l), step: c.step });
    };
    if let Some(l) = l {
        let mut x = walk(&c.tk, &c.q, c.step, -b.s, l.fill, o.px, o.dist, l.n, &r, sim::MAKER, &mut vec![]);
        x.plan = l.plan;
        push("flip0", x);
        // A robot that joins the break: a market order one flight after the print beyond the price.
        let a = c.tk.partition_point(|k| k.t < l.fill + FL);
        if let Some(k) = (a..c.tk.len()).find(|&k| c.tk[k].sold == (b.s < 0)) {
            let mut x = walk(&c.tk, &c.q, c.step, -b.s, c.tk[k].t, c.tk[k].px, o.dist, l.n, &r, sim::TAKER, &mut vec![]);
            x.plan = l.plan;
            push("flip1", x);
        }
    }
    const SEEDS: [&str; 20] = [
        "rnd00", "rnd01", "rnd02", "rnd03", "rnd04", "rnd05", "rnd06", "rnd07", "rnd08", "rnd09", "rnd10", "rnd11",
        "rnd12", "rnd13", "rnd14", "rnd15", "rnd16", "rnd17", "rnd18", "rnd19",
    ];
    let (t0, t1) = (c.tk[c.d0].t, c.tk[c.d1 - 1].t);
    for var in SEEDS {
        *rnd ^= *rnd << 13;
        *rnd ^= *rnd >> 7;
        *rnd ^= *rnd << 17;
        let t = t0 + (*rnd % (t1 - t0).max(1) as u64) as i64;
        let i = c.tk.partition_point(|k| k.t <= t) - 1;
        let px = c.tk[i].px;
        let at = c.tk.partition_point(|k| k.t <= t + FL);
        if b.s * c.tk[at - 1].px > b.s * px {
            continue;
        }
        let dist = o.dist * px as f64 / o.px as f64;
        if let Some((k, cap)) = fill(&c.tk, &c.q, b.s, px, c.step, at, t + 1000 + FL) {
            let n = size(px, dist).min(cap);
            let x = walk(&c.tk, &c.q, c.step, b.s, c.tk[k].t, px, dist, n, &r, sim::MAKER, &mut vec![]);
            push(var, x);
        }
    }
}

/// The print that opened the blow, on the tape of its own day.
fn seat(c: &Ctx, b: &mut Blow) {
    b.i0 = c.tk.partition_point(|k| k.t < b.t0);
    while (b.s > 0 && c.tk[b.i0].px * 20 < b.refpx * 21) || (b.s < 0 && c.tk[b.i0].px * 20 > b.refpx * 19) {
        b.i0 += 1;
    }
    assert_eq!(c.tk[b.i0].t, b.t0);
}

/// The coin before the blow: a long on a coin that stood still, or nothing.
fn class_of(c: &Ctx, b: &Blow) -> Class {
    if b.s < 0 && still(&c.tk, b.t0).is_some_and(|r| r <= 0.10) {
        Class::Still
    } else {
        Class::Out
    }
}

/// A day of a coin: its number, its blows, and when the open minute of each side had begun before it.
type Blows = Vec<(i64, Vec<Blow>, [i64; 2])>;
type Kept = std::collections::HashMap<String, Blows>;

fn keep_blows(path: &str, all: &Kept) {
    let mut w = String::new();
    let mut names: Vec<_> = all.keys().collect();
    names.sort();
    for c in names {
        for (d, v, was) in &all[c] {
            for b in v {
                let _ = writeln!(w, "{c}\t{d}\t{}\t{}\t{}\t{}\t{}", b.s, b.t0, b.refpx, was[0], was[1]);
            }
        }
    }
    std::fs::write(path, w).unwrap();
}

fn kept_blows(path: &str) -> Option<Kept> {
    let mut all = Kept::new();
    for l in std::fs::read_to_string(path).ok()?.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        let n: Vec<i64> = f[1..].iter().map(|x| x.parse().unwrap()).collect();
        let b = Blow { s: n[1], t0: n[2], i0: 0, refpx: n[3] };
        let days = all.entry(f[0].into()).or_default();
        match days.last_mut() {
            Some(x) if x.0 == n[0] => x.1.push(b),
            _ => days.push((n[0], vec![b], [n[4], n[5]])),
        }
    }
    Some(all)
}

/// Blows of a coin over the range, day by day, with prices only.
fn scan(root: &str, coin: &str, lo: i64, hi: i64) -> (Blows, u64) {
    let (mut carry, mut out, mut last, mut prints): (Vec<Tk>, _, _, _) = (vec![], vec![], [i64::MIN / 2; 2], 0u64);
    for d in lo..=hi {
        let Some(day) = read(root, coin, &date(d), d * DAY, false) else {
            carry.clear();
            continue;
        };
        prints += day.tk.len() as u64;
        let from = carry.len();
        let mut tk = std::mem::take(&mut carry);
        tk.extend(day.tk);
        let was = last;
        let v = blows(&tk, from, &mut last);
        if !v.is_empty() {
            out.push((d, v, was));
        }
        if let Some(e) = tk.last().map(|x| x.t) {
            let k = tk.partition_point(|x| x.t <= e - 1000).saturating_sub(1);
            carry = tk[k..].to_vec();
        }
    }
    (out, prints)
}

fn coin_run(root: &str, coin: &str, lo: i64, hi: i64, days: Blows, mo: i64) -> Vec<Row> {
    let mut out = Vec::new();
    for (d, v, _) in days {
        let c = load(root, coin, d, lo, hi).unwrap();
        let mut rnd = coin.bytes().fold(d as u64 + 1, |a, x| a.wrapping_mul(1_000_003) ^ u64::from(x)) | 1;
        for mut b in v {
            seat(&c, &mut b);
            let before = class_of(&c, &b);
            for (var, r) in RULES {
                let (mut class, r) = (before, Rule { mo, ..r });
                let (o, l) = trade(&c, &b, &r, &mut class, &mut vec![]);
                if var == "v4p" && class != Class::Out {
                    if let Some(o) = &o {
                        placebo(&c, &b, o, l.as_ref(), class, &mut rnd, &mut out);
                    }
                }
                out.push(Row { var, coin: coin.into(), day: d, class, b, o, l, step: c.step });
            }
        }
    }
    out
}

/// The look-ahead test: every decision of a blow against the same rules on a tape that ends there, or goes on as noise.
/// `part` = k of 3: three processes share the blows.
fn cut(path: &str, mo: i64, part: usize) {
    let mut n = [0u64; 6]; // blows, decisions, tapes that end, differ, tapes that go on as noise, differ
    let (mut at, mut given) = (0, 0u64);
    let peek = std::env::var("PEEK").is_ok();
    slices(path, |c, b, class| {
        at += 1;
        if at % 3 != part {
            return;
        }
        n[0] += 1;
        given += u64::from(c.tk[0].t > b.t0 - 1000);
        for (_, r) in RULES {
            let r = Rule { mo, peek, ..r };
            let mut full = vec![(b.t0, b'B', b.refpx)];
            trade(&c, &b, &r, &mut class.clone(), &mut full);
            let mut when: Vec<i64> = full.iter().map(|e| e.0).collect();
            when.dedup();
            n[1] += full.len() as u64;
            for t in when {
                let k = c.tk.partition_point(|z| z.t <= t);
                for noise in [false, true] {
                    let mut z = Ctx {
                        coin: String::new(), day: c.day, tk: c.tk[..k].to_vec(), q: c.q[..k].to_vec(), d0: 0, d1: 0,
                        step: c.step,
                    };
                    if noise {
                        let (mut g, mut p) = (t as u64 | 1, c.tk[k - 1].px);
                        for m in 1..20_000i64 {
                            g ^= g << 13;
                            g ^= g >> 7;
                            g ^= g << 17;
                            p += p / 1000 * ((g % 21) as i64 - 10);
                            p = (p / c.step).max(10) * c.step;
                            z.tk.push(Tk { px: p, t: t + m * 7, sold: g & 64 == 0 });
                            z.q.push(1e9);
                        }
                    } else {
                        // The clock goes on without prints: a bar closes by itself.
                        z.tk.push(Tk { t: t + 1, ..c.tk[k - 1] });
                        z.q.push(0.0);
                    }
                    let mut ev = Vec::new();
                    // A coin silent for the 5 minutes before: its price of 1 s ago is not in the slice, the blow is taken as given.
                    let again = if c.tk[0].t > b.t0 - 1000 { vec![b] } else { blows(&z.tk, b.i0, &mut [i64::MIN / 2; 2]) };
                    if let Some(b2) = again.first().filter(|x| x.t0 == b.t0) {
                        ev.push((b2.t0, b'B', b2.refpx));
                        trade(&z, b2, &r, &mut class.clone(), &mut ev);
                    }
                    let keep = |v: &[Ev]| v.iter().filter(|e| e.0 <= t).copied().collect::<Vec<_>>();
                    let w = if noise { 4 } else { 2 };
                    n[w] += 1;
                    if keep(&full) != keep(&ev) {
                        n[w + 1] += 1;
                        if n[w + 1] < 4 {
                            println!("{} {} noise {noise} t {t}\n  {:?}\n  {:?}", c.coin, date(c.day), keep(&full), keep(&ev));
                        }
                    }
                }
            }
        }
    });
    println!(
        "part {part}: blows {} ({given} taken as given), decisions {}, tapes that end there {}, differ {}, tapes of noise after {}, differ {}",
        n[0], n[1], n[2], n[3], n[4], n[5]
    );
}

fn px(x: i64) -> f64 {
    x as f64 / 1e8
}

fn line(w: &mut String, r: &Row, dealt: bool) {
    let cl = ["fine", "still", "out"][r.class as usize];
    let _ = write!(
        w, "{}\t{}\t{}\t{cl}\t{}\t{}\t{}", r.var, r.coin, date(r.day), if r.b.s > 0 { "short" } else { "long" }, r.b.t0, px(r.b.refpx)
    );
    let o = r.o.clone().unwrap_or_default();
    let _ = write!(w, "\t{}\t{}\t{}\t{}\t{}\t{:.10}", px(o.ext), o.first_send, o.send, o.refused, px(o.px), o.dist / 1e8);
    let l = r.l.clone().unwrap_or_default();
    let k = if r.l.is_some() { l.kind } else { '-' };
    let _ = writeln!(
        w, "\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.10}\t{}\t{k}\t{}\t{:.10}\t{}\t{:.4}\t{:.6}\t{}\t{}",
        l.fill, l.plan, l.cap, l.n, l.stop, l.trig, l.out, l.out_px, l.take_t, l.take_part, l.pnl, px(r.step), u8::from(dealt)
    );
}

/// Which lots one deposit of 500 $ takes: in the order of their fills, those that fit; a take frees its part at once.
fn deal(v: &[&Lot]) -> Vec<bool> {
    let mut open: Vec<(i64, f64)> = vec![];
    let mut out = vec![false; v.len()];
    let mut at: Vec<usize> = (0..v.len()).collect();
    at.sort_by_key(|&i| v[i].fill);
    for i in at {
        let l = v[i];
        open.retain(|x| x.0 > l.fill);
        if l.n <= 0.0 || open.iter().map(|x| x.1).sum::<f64>() + l.n > 500.0 + 1e-6 {
            continue;
        }
        if l.take_part > 0.0 {
            open.push((l.take_t, l.n * l.take_part));
        }
        open.push((l.out, l.n * (1.0 - l.take_part)));
        out[i] = true;
    }
    out
}

/// One deposit -> $, fall, lots, won, plus / minus.
fn deposit(rows: &[&Row]) -> (f64, f64, usize, f64, f64) {
    let v: Vec<&Lot> = rows.iter().filter_map(|r| r.l.as_ref()).collect();
    let mut got: Vec<(i64, f64)> = v.iter().zip(deal(&v)).filter(|x| x.1).map(|x| (x.0.out, x.0.pnl)).collect();
    got.sort_by_key(|x| x.0);
    let (mut c, mut top, mut fall) = (0.0f64, 0.0f64, 0.0f64);
    let (mut pl, mut mi, mut np) = (0.0, 0.0, 0usize);
    for g in &got {
        c += g.1;
        top = top.max(c);
        fall = fall.max(top - c);
        if g.1 > 0.0 {
            pl += g.1;
            np += 1;
        } else {
            mi -= g.1;
        }
    }
    let nm = (got.len() - np).max(1) as f64;
    (c, fall, got.len(), np as f64 / got.len().max(1) as f64, pl / np.max(1) as f64 / (mi / nm).max(1e-9))
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "cmp" => return cmp::main(&a[2..]),
        "site" => return cmp::site(&a[2..]),
        "tape" => {
            // second tape <store> <coin> <from ms> <to ms>: the prints themselves, one line a print.
            let (t0, t1) = (a[4].parse::<i64>().unwrap(), a[5].parse::<i64>().unwrap());
            let d = read(&a[2], &a[3], &date(t0 / DAY), t0 / DAY * DAY, true).unwrap();
            for (k, q) in d.tk.iter().zip(&d.q).filter(|x| x.0.t >= t0 && x.0.t <= t1) {
                println!("{} {} {} {:.1}$", k.t % 1_000_000, px(k.px), if k.sold { "sell" } else { "buy" }, px(k.px) * q);
            }
            return;
        }
        _ => {}
    }
    let (cmd, root, dir, range) = (&a[1], a[2].clone(), &a[3], &a[4]);
    let th: usize = a.get(5).map_or(3, |x| x.parse().unwrap());
    let (lo, hi) = match range.as_str() {
        "fj" => (day_no("2026-02-01"), day_no("2026-07-31")),
        "oct" => (day_no("2026-10-01"), day_no("2026-12-18")),
        _ => panic!("range fj | oct"),
    };
    let mut coins: Vec<String> = std::fs::read_dir(&root).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    coins.retain(|c| c != "LYNUSDT" && std::path::Path::new(&format!("{root}/{c}")).is_dir());
    coins.sort();
    let mo: i64 = std::env::var("MO").map_or(0, |x| x.parse().unwrap());
    let t = std::time::Instant::now();
    let next = AtomicUsize::new(0);
    let sl = format!("{dir}/slices-{range}.zst");
    if cmd == "cut" {
        return cut(&sl, mo, th % 3);
    }
    if cmd == "again" {
        return report(from_slices(&sl, mo), dir, range, mo, lo);
    }
    let sink: Box<dyn std::io::Write + Send> =
        if cmd == "extract" { Box::new(std::fs::File::create(&sl).unwrap()) } else { Box::new(std::io::sink()) };
    let table = Mutex::new(Vec::<u8>::new());
    let slices = Mutex::new(zstd::stream::write::Encoder::new(sink, 1).unwrap());
    let all = Mutex::new((Vec::<Row>::new(), 0u64));
    let path = format!("{dir}/blows-{range}.tsv");
    std::fs::create_dir_all(dir).unwrap();
    let old = kept_blows(&path);
    let found = Mutex::new(Kept::new());
    std::thread::scope(|s| {
        for _ in 0..th {
            s.spawn(|| loop {
                let Some(c) = coins.get(next.fetch_add(1, Relaxed)) else { break };
                let days = if let Some(k) = &old {
                    k.get(c).cloned().unwrap_or_default()
                } else {
                    let (d, p) = scan(&root, c, lo, hi);
                    all.lock().unwrap().1 += p;
                    found.lock().unwrap().insert(c.clone(), d.clone());
                    d
                };
                if cmd == "steps" {
                    let mut w = Vec::new();
                    steps(&root, c, lo, &days, &mut w);
                    table.lock().unwrap().extend(w);
                } else if cmd == "extract" {
                    let mut w = Vec::new();
                    extract(&root, c, lo, hi, days, &mut w);
                    slices.lock().unwrap().write_all(&w).unwrap();
                } else {
                    let r = coin_run(&root, c, lo, hi, days, mo);
                    all.lock().unwrap().0.extend(r);
                }
            });
        }
    });
    let (rows, prints) = all.into_inner().unwrap();
    if old.is_none() {
        keep_blows(&path, &found.into_inner().unwrap());
    }
    slices.into_inner().unwrap().finish().unwrap();
    if cmd == "steps" {
        std::fs::write(format!("{dir}/steps-{range}.tsv"), table.into_inner().unwrap()).unwrap();
    }
    if cmd == "extract" || cmd == "steps" {
        return;
    }
    println!("{range}: {} coins, {prints} prints, {:.0} s", coins.len(), t.elapsed().as_secs_f64());
    report(rows, dir, range, mo, lo);
}

fn report(mut rows: Vec<Row>, dir: &str, range: &str, mo: i64, lo: i64) {
    rows.sort_by(|x, y| (x.b.t0, &x.coin, x.var).cmp(&(y.b.t0, &y.coin, y.var)));
    let mut w = String::from("var\tcoin\tday\tclass\tside\tt0\tref\text\tfirst_send\tsend\trefused\tord\tdist\tfill\tplan\tcap\tn\tstop\ttrig\tkind\tout\tout_px\ttake_t\ttake_part\tpnl\tstep\tdeal\n");
    // The deposit of each row name over the list and the still line.
    let mut dealt = vec![false; rows.len()];
    let mut names: Vec<&str> = rows.iter().map(|r| r.var).collect();
    names.sort_unstable();
    names.dedup();
    for v in &names {
        let at: Vec<usize> =
            (0..rows.len()).filter(|&i| rows[i].var == *v && rows[i].class != Class::Out && rows[i].l.is_some()).collect();
        let l: Vec<&Lot> = at.iter().map(|&i| rows[i].l.as_ref().unwrap()).collect();
        for (i, d) in at.iter().zip(deal(&l)) {
            dealt[*i] = d;
        }
    }
    rows.iter().zip(&dealt).for_each(|(r, d)| line(&mut w, r, *d));
    std::fs::write(format!("{dir}/lots-{range}-{mo}.tsv"), w).unwrap();
    println!("var\tset\t$\tfall\tlots\twon\tplus/minus");
    for v in names {
        for (set, f) in [("list", 0), ("list+still", 1), ("every", 2)] {
            let of: Vec<&Row> = rows
                .iter()
                .filter(|r| r.var == v && r.day > lo && (r.class == Class::Fine || f == 2 || (f == 1 && r.class == Class::Still)))
                .collect();
            let d = deposit(&of);
            println!("{v}\t{set}\t{:.0}\t{:.0}\t{}\t{:.3}\t{:.2}", d.0, d.1, d.2, d.3, d.4);
        }
    }
}
