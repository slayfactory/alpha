//! The saw of one stick (item 4): its two edges, its teeth, the share of the $ on the stick's side.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::turns::{sawed, Point, Prints, Zig, MAIN, SIZES};
use super::Read;
use crate::fastturn::load::Cases;
use crate::fastturn::money::count;

/// The saw ends at the first such pause without a turn, ms.
const PAUSE: i64 = 100;
/// The prints read before the first 5 % print and after the send, ms.
pub const BEFORE: i64 = 100;
pub const AFTER: i64 = 2_000;
/// The coins the page names.
const NAMED: [&str; 4] = ["SIRENUSDT", "AGTUSDT", "HUSDT", "RAVEUSDT"];

/// One sawed stick.
#[derive(Clone, Copy, Default)]
pub struct Anat {
    pub teeth: f64,
    /// median width of a tooth, %
    pub width: f64,
    /// the furthest sweep against the furthest return, %
    pub span: f64,
    /// median ms from a sweep's end to the next
    pub tooth_ms: f64,
    pub saw_ms: f64,
    /// the takers' $ in the blow's way, % of all
    pub share: f64,
    /// how far a sweep's end moves in the blow's way from a tooth to the next, % (median)
    pub drift: f64,
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

fn ms(a: i64, b: i64) -> f64 {
    f64::from(u32::try_from((b - a).max(0)).unwrap_or(u32::MAX))
}

/// The ends of the legs of the saw that begins at the first turn from `from` on.
fn points(x: &Prints, from: i64, to: i64) -> Vec<Point> {
    let mut z = Zig::new(SIZES[MAIN.1]);
    let (a, b) = x.span(from, to);
    let mut out: Vec<Point> = Vec::new();
    for i in a..b {
        let (Some(&t), Some(&p)) = (x.t.get(i), x.p.get(i)) else {
            break;
        };
        if let Some(point) = z.push(t, p) {
            if out.last().is_some_and(|l| point.seen - l.seen > PAUSE) {
                break;
            }
            out.push(point);
        }
    }
    out
}

/// The saw of a stick: `sd` our side, `send` when the order left.
pub fn of(x: &Prints, sd: i8, t_blow: i64, send: i64) -> Option<Anat> {
    let way = -f64::from(sd);
    let v = points(x, t_blow - BEFORE, send + AFTER);
    // a sweep ends where the price goes furthest in the blow's way
    let sweeps: Vec<usize> = (0..v.len())
        .filter(|&i| v.get(i).is_some_and(|p| p.top == (way > 0.0)))
        .collect();
    if sweeps.len() < 2 {
        return None;
    }
    let (mut widths, mut lengths, mut drifts) = (Vec::new(), Vec::new(), Vec::new());
    for pair in sweeps.windows(2) {
        let [i, j] = pair else { continue };
        let (Some(a), Some(back), Some(b)) = (v.get(*i), v.get(*i + 1), v.get(*j)) else {
            continue;
        };
        widths.push((a.p / back.p - 1.0).abs() * 100.0);
        lengths.push(ms(a.t, b.t));
        drifts.push(way * (b.p / a.p - 1.0) * 100.0);
    }
    let furthest = |top: bool| {
        v.iter()
            .filter(move |p| p.top == top)
            .map(|p| p.p)
            .reduce(move |a, b| if top { a.max(b) } else { a.min(b) })
    };
    let (first, last) = (v.first()?.t, v.last()?.t);
    let (a, b) = x.span(first, last);
    let (mut all, mut ours) = (0.0, 0.0);
    for i in a..b {
        let (Some(&usd), Some(&bm)) = (x.usd.get(i), x.bm.get(i)) else {
            break;
        };
        all += usd;
        if bm == (sd > 0) {
            ours += usd;
        }
    }
    Some(Anat {
        teeth: count(widths.len()),
        width: median(widths),
        span: (furthest(true)? / furthest(false)? - 1.0) * 100.0,
        tooth_ms: median(lengths),
        saw_ms: ms(first, last),
        share: 100.0 * ours / all,
        drift: median(drifts),
    })
}

/// Every sawed stick once (a coin, side and blow), by coin.
fn sticks<'a>(c: &'a Cases, read: &[Read]) -> BTreeMap<&'a str, Vec<Anat>> {
    let mut seen = BTreeSet::new();
    let mut out: BTreeMap<&str, Vec<Anat>> = BTreeMap::new();
    for ((l, m), r) in c.lots.iter().zip(&c.meta).zip(read) {
        let Some(a) = r.anat else { continue };
        if m.broken || !sawed(r.turns[MAIN.0][MAIN.1][MAIN.2]) {
            continue;
        }
        if seen.insert((l.coin.as_str(), l.sd, m.t_blow)) {
            out.entry(l.coin.as_str()).or_default().push(a);
        }
    }
    out
}

pub fn table(c: &Cases, read: &[Read]) -> String {
    let by = sticks(c, read);
    let mut out = String::from(
        "coin\tsticks\tteeth_med\tteeth_p90\twidth_pct\tspan_pct\ttooth_ms\tsaw_ms\tshare_pct\tdrift_pct\n",
    );
    let mut row = |name: &str, v: &[Anat]| {
        if v.is_empty() {
            return;
        }
        let of = |f: fn(&Anat) -> f64| median(v.iter().map(f).collect());
        let mut teeth: Vec<f64> = v.iter().map(|a| a.teeth).collect();
        teeth.sort_by(f64::total_cmp);
        let p90 = teeth.get(teeth.len() * 9 / 10).copied().unwrap_or(f64::NAN);
        let _ = writeln!(
            out,
            "{name}\t{}\t{:.0}\t{p90:.0}\t{:.2}\t{:.2}\t{:.0}\t{:.0}\t{:.0}\t{:.3}",
            v.len(),
            of(|a| a.teeth),
            of(|a| a.width),
            of(|a| a.span),
            of(|a| a.tooth_ms),
            of(|a| a.saw_ms),
            of(|a| a.share),
            of(|a| a.drift),
        );
    };
    let all: Vec<Anat> = by.values().flatten().copied().collect();
    row("all", &all);
    for name in NAMED {
        row(name, by.get(name).map_or(&[], |v| v.as_slice()));
    }
    for (name, v) in &by {
        if v.len() >= 10 && !NAMED.contains(name) {
            row(name, v);
        }
    }
    out
}

/// The prints around a moment, for a picture: ms from it, price, $, the taker's side.
pub fn csv(x: &Prints, at: i64) -> String {
    let mut out = String::from("ms,price,usd,taker\n");
    let (a, b) = x.span(at - 60, at + 60);
    for i in a..b {
        let (Some(&t), Some(&p), Some(&usd), Some(&bm)) =
            (x.t.get(i), x.p.get(i), x.usd.get(i), x.bm.get(i))
        else {
            break;
        };
        let side = if bm { "sell" } else { "buy" };
        let _ = writeln!(out, "{},{p},{usd:.2},{side}", t - at);
    }
    out
}
