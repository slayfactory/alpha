//! TK-1125, validation A: a second engine of the stick strategy, written from the rules alone.
//! `second run <store> <out dir> <range> [threads]` | `second cut <store> <out dir> <range> [threads]`.
mod sim;
mod tape;

use sim::{blows, fill, order, size, walk, Blow, Ev, Lot, Order, Rule};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;
use tape::{date, day_no, read, Tk, DAY};

/// The four rows and the flight.
const FL: i64 = 4;
const V4: Rule = Rule { near: true, clock: true, refuse: true, take: true, lim: true, fl: FL };
const V1: Rule = Rule { near: false, clock: false, refuse: true, take: false, lim: false, fl: FL };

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
    fine: bool,
    /// No day before could be read: the step is the day's own.
    own_step: bool,
}

fn load(root: &str, coin: &str, day: i64, lo: i64, hi: i64) -> Option<Ctx> {
    let rd = |d: i64| if d < lo || d > hi { None } else { read(root, coin, &date(d), d * DAY, true) };
    let cur = rd(day)?;
    let mut c = Ctx {
        coin: coin.into(), day, tk: vec![], q: vec![], d0: 0, d1: 0, step: cur.step, fine: false, own_step: true,
    };
    let fine = |step: i64, px: i64| step * 10_000 < px;
    c.fine = fine(cur.step, cur.tk[0].px);
    if let Some(p) = rd(day - 1).filter(|p| !p.tk.is_empty()) {
        c.fine = fine(p.step, p.tk[p.tk.len() - 1].px);
        c.own_step = false;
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
}

const RULES: [(&str, Rule); 4] = [
    ("v4p", V4),
    ("v4q", Rule { refuse: false, ..V4 }),
    ("v1p", V1),
    ("v1q", Rule { refuse: false, ..V1 }),
];

fn trade(c: &Ctx, b: &Blow, r: &Rule, take: bool, ev: &mut Vec<Ev>) -> (Option<Order>, Option<Lot>) {
    let Some(o) = order(&c.tk, b, r, c.step, ev) else { return (None, None) };
    let Some((k, cap)) = fill(&c.tk, &c.q, b.s, o.px, o.at, o.off) else { return (Some(o), None) };
    let plan = size(o.px, o.dist);
    let r = Rule { take: r.take && take, ..*r };
    let mut l = walk(&c.tk, &c.q, c.step, b.s, c.tk[k].t, o.px, o.dist, plan.min(cap), &r, sim::MAKER, ev);
    (l.plan, l.cap) = (plan, cap);
    (Some(o), Some(l))
}

/// The placebos of one version-4 blow: the side turned over at the fill, and orders at random moments.
fn placebo(c: &Ctx, b: &Blow, o: &Order, l: Option<&Lot>, class: Class, rnd: &mut u64, out: &mut Vec<Row>) {
    let r = Rule { take: class == Class::Fine, ..V4 };
    let mut push = |var, l: Lot| {
        out.push(Row { var, coin: c.coin.clone(), day: c.day, class, b: *b, o: Some(o.clone()), l: Some(l) });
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
        let at = c.tk.partition_point(|k| k.t < t + FL);
        if b.s * c.tk[at - 1].px > b.s * px {
            continue;
        }
        let dist = o.dist * px as f64 / o.px as f64;
        if let Some((k, cap)) = fill(&c.tk, &c.q, b.s, px, at, t + 1000 + FL) {
            let n = size(px, dist).min(cap);
            let x = walk(&c.tk, &c.q, c.step, b.s, c.tk[k].t, px, dist, n, &r, sim::MAKER, &mut vec![]);
            push(var, x);
        }
    }
}

fn class_of(c: &Ctx, b: &Blow) -> Class {
    if c.fine {
        Class::Fine
    } else if b.s < 0 && still(&c.tk, b.t0).is_some_and(|r| r <= 0.10) {
        Class::Still
    } else {
        Class::Out
    }
}

/// Blows of a coin over the range, day by day, with prices only.
fn scan(root: &str, coin: &str, lo: i64, hi: i64) -> (Vec<(i64, Vec<Blow>, [i64; 2])>, u64) {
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
        let mut v = blows(&tk, from, &mut last);
        for b in &mut v {
            b.i0 -= from;
        }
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

fn coin_run(root: &str, coin: &str, lo: i64, hi: i64) -> (Vec<Row>, u64) {
    let (days, prints) = scan(root, coin, lo, hi);
    let mut out = Vec::new();
    for (d, v, _) in days {
        let c = load(root, coin, d, lo, hi).unwrap();
        let mut rnd = coin.bytes().fold(d as u64 + 1, |a, x| a.wrapping_mul(1_000_003) ^ u64::from(x)) | 1;
        for mut b in v {
            b.i0 += c.d0;
            let class = class_of(&c, &b);
            for (var, r) in RULES {
                let (o, l) = trade(&c, &b, &r, class == Class::Fine, &mut vec![]);
                if var == "v4p" && class != Class::Out {
                    if let Some(o) = &o {
                        placebo(&c, &b, o, l.as_ref(), class, &mut rnd, &mut out);
                    }
                }
                out.push(Row { var, coin: coin.into(), day: d, class, b, o, l });
            }
        }
    }
    (out, prints)
}

/// The look-ahead test: every decision of a blow, against the same rules on a tape that ends (or turns to noise) there.
fn coin_cut(root: &str, coin: &str, lo: i64, hi: i64) -> [u64; 6] {
    let mut n = [0u64; 6]; // blows, decisions, cut runs, differ, noise runs, differ
    for (d, v, was) in scan(root, coin, lo, hi).0 {
        let c = load(root, coin, d, lo, hi).unwrap();
        for (x, mut b) in v.into_iter().enumerate() {
            b.i0 += c.d0;
            let class = class_of(&c, &b);
            if class == Class::Out {
                continue;
            }
            n[0] += 1;
            for r in [V4, V1] {
                let mut full = vec![(b.t0, b'B', b.refpx), (b.t0, b'K', class as i64)];
                trade(&c, &b, &r, class == Class::Fine, &mut full);
                let mut at: Vec<i64> = full.iter().map(|e| e.0).collect();
                at.dedup();
                n[1] += full.len() as u64;
                for t in at {
                    let k = c.tk.partition_point(|z| z.t <= t);
                    for noise in [false, true] {
                        let mut z = Ctx {
                            coin: String::new(), day: d, tk: c.tk[..k].to_vec(), q: c.q[..k].to_vec(), d0: c.d0, d1: k,
                            step: c.step, fine: c.fine, own_step: c.own_step,
                        };
                        if noise {
                            let (mut g, mut px) = (t as u64 | 1, c.tk[k - 1].px);
                            for m in 1..20_000i64 {
                                g ^= g << 13;
                                g ^= g >> 7;
                                g ^= g << 17;
                                px += px / 1000 * ((g % 21) as i64 - 10);
                                px = (px / c.step).max(10) * c.step;
                                z.tk.push(Tk { px, t: t + m * 7, sold: g & 64 == 0 });
                                z.q.push(1e9);
                            }
                        }
                        let mut l = was;
                        let from = c.d0;
                        let nb = blows(&z.tk[..], from, &mut l);
                        let mut ev = Vec::new();
                        if let Some(b2) = nb.get(x) {
                            let cl = class_of(&z, b2);
                            ev = vec![(b2.t0, b'B', b2.refpx), (b2.t0, b'K', cl as i64)];
                            trade(&z, b2, &r, cl == Class::Fine, &mut ev);
                        }
                        let keep = |v: &[Ev]| v.iter().filter(|e| e.0 <= t).copied().collect::<Vec<_>>();
                        let w = if noise { 4 } else { 2 };
                        n[w] += 1;
                        if keep(&full) != keep(&ev) {
                            n[w + 1] += 1;
                            if n[w + 1] < 3 {
                                eprintln!("{coin} {} noise {noise} t {t}\n  {:?}\n  {:?}", date(d), keep(&full), keep(&ev));
                            }
                        }
                    }
                }
            }
        }
    }
    n
}

fn px(x: i64) -> f64 {
    x as f64 / 1e8
}

fn line(w: &mut String, r: &Row) {
    let cl = ["fine", "still", "out"][r.class as usize];
    let _ = write!(
        w, "{}\t{}\t{}\t{cl}\t{}\t{}\t{}", r.var, r.coin, date(r.day), if r.b.s > 0 { "short" } else { "long" }, r.b.t0, px(r.b.refpx)
    );
    let o = r.o.clone().unwrap_or_default();
    let _ = write!(w, "\t{}\t{}\t{}\t{}\t{}\t{:.10}", px(o.ext), o.first_send, o.send, o.refused, px(o.px), o.dist / 1e8);
    let l = r.l.clone().unwrap_or_default();
    let k = if r.l.is_some() { l.kind } else { '-' };
    let _ = writeln!(
        w, "\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.10}\t{}\t{k}\t{}\t{:.10}\t{}\t{:.4}\t{:.6}",
        l.fill, l.plan, l.cap, l.n, l.stop, l.trig, l.out, l.out_px, l.take_t, l.take_part, l.pnl
    );
}

/// One deposit of 500 $: lots in the order of their fills, taken if they fit. -> $, fall, lots, won, plus / minus.
fn deposit(rows: &[&Row]) -> (f64, f64, usize, f64, f64) {
    let mut v: Vec<&Lot> = rows.iter().filter_map(|r| r.l.as_ref()).collect();
    v.sort_by_key(|l| l.fill);
    let mut open: Vec<(i64, f64)> = vec![];
    let mut got: Vec<(i64, f64)> = vec![];
    for l in v {
        open.retain(|x| x.0 > l.fill);
        if l.n <= 0.0 || open.iter().map(|x| x.1).sum::<f64>() + l.n > 500.0 + 1e-6 {
            continue;
        }
        if l.take_part > 0.0 {
            open.push((l.take_t, l.n * l.take_part));
        }
        open.push((l.out, l.n * (1.0 - l.take_part)));
        got.push((l.out, l.pnl));
    }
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
    let t = std::time::Instant::now();
    let next = AtomicUsize::new(0);
    let all = Mutex::new((Vec::<Row>::new(), 0u64, [0u64; 6]));
    std::thread::scope(|s| {
        for _ in 0..th {
            s.spawn(|| loop {
                let Some(c) = coins.get(next.fetch_add(1, Relaxed)) else { break };
                if cmd == "cut" {
                    let n = coin_cut(&root, c, lo, hi);
                    let mut g = all.lock().unwrap();
                    (0..6).for_each(|i| g.2[i] += n[i]);
                } else {
                    let (r, p) = coin_run(&root, c, lo, hi);
                    let mut g = all.lock().unwrap();
                    g.0.extend(r);
                    g.1 += p;
                }
            });
        }
    });
    let (mut rows, prints, cut) = all.into_inner().unwrap();
    if cmd == "cut" {
        println!("{range}: blows {}, decisions {}, cut runs {}, differ {}, noise runs {}, differ {}", cut[0], cut[1], cut[2], cut[3], cut[4], cut[5]);
        return;
    }
    rows.sort_by(|x, y| (x.b.t0, &x.coin, x.var).cmp(&(y.b.t0, &y.coin, y.var)));
    let mut w = String::from("var\tcoin\tday\tclass\tside\tt0\tref\text\tfirst_send\tsend\trefused\tord\tdist\tfill\tplan\tcap\tn\tstop\ttrig\tkind\tout\tout_px\ttake_t\ttake_part\tpnl\n");
    rows.iter().for_each(|r| line(&mut w, r));
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(format!("{dir}/lots-{range}.tsv"), w).unwrap();
    println!("{range}: {} coins, {prints} prints, {:.0} s", coins.len(), t.elapsed().as_secs_f64());
    let mut names: Vec<&str> = rows.iter().map(|r| r.var).collect();
    names.sort_unstable();
    names.dedup();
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
