//! My lots against the stored ones, blow by blow. `second cmp <my lots.tsv> <stored grid dir> <cell> <row> [show]`.
use std::collections::{BTreeMap, HashMap};

struct Table {
    at: HashMap<String, usize>,
    rows: Vec<Vec<String>>,
}

impl Table {
    fn read(path: &str) -> Table {
        let s = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let mut l = s.lines();
        let at = l.next().unwrap().split('\t').enumerate().map(|(i, x)| (x.to_string(), i)).collect();
        Table { at, rows: l.map(|x| x.split('\t').map(String::from).collect()).collect() }
    }
    fn s<'a>(&self, r: &'a [String], c: &str) -> &'a str {
        &r[self.at[c]]
    }
    fn f(&self, r: &[String], c: &str) -> f64 {
        self.s(r, c).parse().unwrap()
    }
    fn i(&self, r: &[String], c: &str) -> i64 {
        self.f(r, c) as i64
    }
}

/// Every field is printed with a shown pair.
#[allow(dead_code)]
#[derive(Clone, Debug, Default)]
struct One {
    class: String,
    day: String,
    t0: i64,
    order: i64,
    px: f64,
    ext: f64,
    rf: f64,
    refused: i64,
    fill: i64,
    stop: f64,
    out: i64,
    kind: char,
    out_px: f64,
    step: f64,
    n: f64,
    usd: f64,
    gone: String,
}

type Set = BTreeMap<(String, i64, i64), One>;

fn mine(path: &str, var: &str) -> Set {
    let t = Table::read(path);
    let mut m = Set::new();
    for r in t.rows.iter().filter(|r| r[0] == var) {
        let side = if t.s(r, "side") == "short" { 1 } else { -1 };
        let (px, d) = (t.f(r, "ord"), t.f(r, "dist"));
        let kind = t.s(r, "kind").chars().next().unwrap();
        let o = One {
            class: t.s(r, "class").into(),
            day: t.s(r, "day").into(),
            t0: t.i(r, "t0"),
            order: t.i(r, "send"),
            px,
            ext: t.f(r, "ext"),
            rf: t.f(r, "ref"),
            refused: t.i(r, "refused"),
            fill: t.i(r, "fill"),
            stop: if px > 0.0 { d / px * 100.0 } else { 0.0 },
            out: t.i(r, "out"),
            kind,
            out_px: t.f(r, "out_px"),
            step: t.f(r, "step"),
            n: t.f(r, "n"),
            usd: t.f(r, "pnl"),
            gone: String::new(),
        };
        m.insert((t.s(r, "coin").into(), side, o.t0), o);
    }
    m
}

fn stored(dir: &str, cell: &str) -> Set {
    let (o, f, l) = (
        Table::read(&format!("{dir}/blow-orders.tsv")),
        Table::read(&format!("{dir}/fills.tsv")),
        Table::read(&format!("{dir}/rr-lots.tsv")),
    );
    let mut lots: HashMap<(String, i64, i64), Vec<usize>> = HashMap::new();
    for (i, r) in f.rows.iter().enumerate().filter(|(_, r)| r[0] == cell) {
        lots.entry((f.s(r, "coin").into(), f.i(r, "sd"), f.i(r, "t_in_ms"))).or_default().push(i);
    }
    let mut size: HashMap<(String, i64, i64), (f64, f64)> = HashMap::new();
    for r in l.rows.iter().filter(|r| r[0] == cell) {
        size.insert((l.s(r, "coin").into(), l.i(r, "sd"), l.i(r, "t_in_ms")), (l.f(r, "size_usd"), l.f(r, "r_pct")));
    }
    let mut m = Set::new();
    for r in o.rows.iter().filter(|r| r[0] == cell) {
        let coin = o.s(r, "coin").to_string();
        let sd = o.i(r, "sd");
        let mut x = One {
            t0: o.i(r, "t_blow_ms"),
            order: o.i(r, "t_order_ms"),
            px: o.f(r, "price"),
            ext: o.f(r, "extreme"),
            rf: o.f(r, "ref_price"),
            refused: o.i(r, "rejected"),
            gone: o.s(r, "gone").into(),
            ..One::default()
        };
        if x.gone == "filled" {
            let k = (coin.clone(), sd, o.i(r, "t_gone_ms"));
            let i = lots.get(&k).unwrap_or_else(|| panic!("no lot for {k:?}"))[0];
            let y = &f.rows[i];
            x.fill = k.2;
            x.out = f.i(y, "t_out_ms");
            x.out_px = f.f(y, "p_out");
            x.usd = f.f(y, "net_usd");
            x.kind = match f.s(y, "how") {
                "4" => 's',
                "30" | "36" => 'c',
                _ => 'h',
            };
            (x.n, x.stop) = size[&k];
        }
        m.insert((coin, -sd, x.t0), x);
    }
    m
}

/// The first thing that differs, in the order of the trade.
fn verdict(a: &One, b: &One) -> &'static str {
    let near = |x: f64, y: f64, e: f64| (x - y).abs() <= e * y.abs().max(1e-12);
    match (a.fill > 0, b.fill > 0) {
        (false, false) => "neither fills",
        (true, false) => "only mine fills",
        (false, true) => "only stored fills",
        _ if !near(a.px, b.px, 1e-9) => "price of the order",
        _ if a.fill != b.fill => "time of the fill",
        _ if !near(a.stop, b.stop, 1e-3) => "stop",
        _ if a.out != b.out => "time of the exit",
        _ if a.kind != b.kind => "kind of the exit",
        // The stored run charges every market exit two price steps on top of the print.
        _ if ((a.out_px - b.out_px).abs() / a.step - 2.0).abs() > 0.01 => "price of the exit",
        _ if !near(a.n, b.n, 2e-3) => "size",
        _ => "equal",
    }
}

pub fn main(a: &[String]) {
    let (x, y) = (mine(&a[0], &a[3]), stored(&a[1], &a[2]));
    let show = a.get(4).map(String::as_str);
    let cut: i64 = std::env::var("LIFE").ok().map_or(i64::MAX, |v| v.parse().unwrap());
    let from: i64 = std::env::var("FROM").ok().map_or(0, |v| v.parse().unwrap());
    let mut c: BTreeMap<(String, String), (usize, f64, f64)> = BTreeMap::new();
    let mut left = 12;
    for (k, m) in &x {
        if m.t0 < from {
            continue;
        }
        let e = One::default();
        let mut s = y.get(k).cloned().unwrap_or(One { gone: "no blow".into(), ..e.clone() });
        // A stored life longer than ours: a fill later than the cut is no fill.
        if s.fill > 0 && s.fill > s.order.saturating_add(cut) {
            s = One { gone: "late".into(), ..e };
        }
        let v = if s.gone == "no blow" && m.fill > 0 { "only mine: no such blow" } else { verdict(m, &s) };
        let q = c.entry((m.class.clone(), v.into())).or_default();
        q.0 += 1;
        q.1 += m.usd;
        q.2 += s.usd;
        if show == Some(v) && left > 0 {
            left -= 1;
            println!("{} {} {}\n  mine   {m:?}\n  stored {s:?}", k.0, k.1, m.day);
        }
    }
    for (k, s) in &y {
        if !x.contains_key(k) && k.2 >= from && s.fill > 0 && s.fill <= s.order.saturating_add(cut) {
            let q = c.entry(("-".into(), "only stored: no such blow".into())).or_default();
            q.0 += 1;
            q.2 += s.usd;
            if show == Some("only stored: no such blow") && left > 0 {
                left -= 1;
                println!("{k:?} {s:?}");
            }
        }
    }
    println!("class\twhat\tblows\tmine $\tstored $");
    for (k, v) in &c {
        println!("{}\t{}\t{}\t{:.0}\t{:.0}", k.0, k.1, v.0, v.1, v.2);
    }
    let (mut eq, mut all) = (0, 0);
    for (k, v) in &c {
        if k.1 != "neither fills" {
            all += v.0;
            eq += if k.1 == "equal" { v.0 } else { 0 };
        }
    }
    println!("equal {eq} of {all} blows that fill in either = {:.1} %", 100.0 * eq as f64 / all as f64);
}

/// $, largest fall of closed $, lots, won, mean plus over mean minus.
fn curve(name: &str, mut v: Vec<(i64, f64)>) {
    v.sort_by_key(|x| x.0);
    let (mut c, mut top, mut fall, mut pl, mut mi, mut np) = (0.0f64, 0.0f64, 0.0f64, 0.0, 0.0, 0usize);
    for x in &v {
        c += x.1;
        top = top.max(c);
        fall = fall.max(top - c);
        if x.1 > 0.0 {
            pl += x.1;
            np += 1;
        } else {
            mi -= x.1;
        }
    }
    let n = v.len();
    println!(
        "{name}\t$ {c:.0}\tfall {fall:.0} = {:.1} % of 500\tlots {n}\twon {:.3}\tplus/minus {:.2}",
        fall / 5.0,
        np as f64 / n as f64,
        pl / np as f64 / (mi / (n - np) as f64)
    );
}

/// My version 4 against the lots the site shows (grid 0). `second site <my lots.tsv> <site4.tsv> <row> [show]`.
/// Whole trades by the first thing that differs; the $ of the sizes are ours and theirs as they stand.
pub fn site(a: &[String]) {
    let (m, t) = (Table::read(&a[0]), Table::read(&a[1]));
    let show = a.get(3).map(String::as_str);
    let (lo, hi) = if a[0].contains("-fj") { (1_769_904_000_000, 1_785_542_400_000) } else { (1_790_812_800_000, 1_797_638_400_000) };
    let mut by: HashMap<(String, i64, i64), &Vec<String>> = HashMap::new();
    for r in &t.rows {
        let f = t.i(r, "fill");
        if f >= lo && f < hi {
            by.insert((t.s(r, "coin").into(), t.i(r, "sd"), f), r);
        }
    }
    let total = by.len();
    let stored: Vec<(i64, f64)> = by.values().map(|q| (t.i(q, "out"), t.f(q, "usd"))).collect();
    let (mut own, mut same_size, mut same_theirs) = (vec![], vec![], vec![]);
    let mut c: BTreeMap<String, (usize, f64, f64, f64)> = BTreeMap::new();
    let mut left = 10;
    let mut add = |v: &str, x: f64, y: f64, unit: f64, text: String| {
        let e = c.entry(v.into()).or_default();
        e.0 += 1;
        e.1 += x;
        e.2 += y;
        e.3 += unit;
        if show == Some(v) && left > 0 {
            left -= 1;
            println!("{text}");
        }
    };
    // 1 February is not in the stored sums (its day before is not read).
    for r in m.rows.iter().filter(|r| r[0] == a[2] && m.s(r, "class") != "out" && m.f(r, "n") > 0.0 && m.s(r, "day") != "2026-02-01") {
        let sd = if m.s(r, "side") == "short" { -1 } else { 1 };
        let k = (m.s(r, "coin").to_string(), sd, m.i(r, "fill"));
        let usd = m.f(r, "pnl");
        if m.s(r, "deal") == "1" {
            own.push((m.i(r, "out"), usd));
        }
        let Some(q) = by.remove(&k) else {
            add(if m.s(r, "deal") == "1" { "only mine" } else { "only mine, no room in my deposit" }, usd, 0.0, 0.0, format!("mine {}", r.join(" ")));
            continue;
        };
        let near = |x: f64, y: f64, e: f64| (x - y).abs() <= e * y.abs().max(1e-12);
        let kind = m.s(r, "kind").chars().next().unwrap();
        let v = if !near(m.f(r, "ord"), t.f(q, "ord"), 1e-9) {
            "price of the order"
        } else if !near(m.f(r, "stop"), t.f(q, "stop_px"), 1e-5) {
            "stop"
        // My time of the take is its last piece, the stored one its first: only a take on one side alone counts.
        } else if (m.i(r, "take_t") > 0) != (t.i(q, "take_ms") > 0) {
            "a take in one of the two only"
        } else if (kind == 'c') != (t.i(q, "kind") == 0) {
            "kind of the exit"
        } else if (m.i(r, "out") - t.i(q, "out")).abs() > if kind == 'c' { 0 } else { 5 } {
            if kind == 'c' { "time of the colour exit" } else { "time of the stop exit" }
        } else if !near(m.f(r, "out_px"), t.f(q, "out_px"), 5e-4) {
            if kind == 'c' { "same trade, colour exit priced apart by > 0.05 %" } else { "same trade, stop exit priced apart by > 0.05 %" }
        } else {
            "equal"
        };
        // The stored size is under ours where the book is thin: my $ at the stored size.
        let same = usd / m.f(r, "n") * t.f(q, "size");
        same_size.push((m.i(r, "out"), same));
        same_theirs.push((t.i(q, "out"), t.f(q, "usd")));
        add(v, usd, t.f(q, "usd"), same, format!("mine {}\nsite {}", r.join(" "), q.join(" ")));
    }
    for (k, q) in &by {
        add("only stored", 0.0, t.f(q, "usd"), 0.0, format!("{k:?} site {}", q.join(" ")));
    }
    println!("what\tlots\tmine $\tstored $\tmine $ at the stored size");
    for (k, v) in &c {
        println!("{k}\t{}\t{:.0}\t{:.0}\t{:.0}", v.0, v.1, v.2, v.3);
    }
    println!("stored lots {total}");
    curve("stored, version 4 of the site", stored);
    curve("mine, my own deposit and sizes", own);
    curve("the lots both have, stored $", same_theirs);
    curve("the lots both have, my $ at the stored size", same_size);
}
