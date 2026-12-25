//! Question 1: who trades with the wave. Rows of 1 % and more against the five nearest quiet seconds where no order stood.

use super::band::{band, Band, Val};
use super::list::Kind;
use super::rows::{self, Data, Quiet, Row, BINS, BIN_FROM};
use super::walk::Day;
use super::Args;
use crate::markevent::{date, DAY_MS, FIRST_DAY, HOUR_MS, LAST_DAY};
use alpha::wickentry::tape::CoinTape;
use alpha::wickwalk::num::f64_from_usize;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

const TWINS: usize = 5;
const LEAF: usize = 16;

/// The pool as a tree over its features divided by their spread in the treated rows.
pub struct Tree {
    pts: Vec<[f64; 5]>,
    /// the places of the pool, every span split at its middle by one feature
    order: Vec<u32>,
    axis: Vec<u8>,
}

fn dist(a: &[f64; 5], b: &[f64; 5]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum()
}

impl Tree {
    pub fn new(pts: Vec<[f64; 5]>) -> Tree {
        let order: Vec<u32> = (0..u32::try_from(pts.len()).unwrap_or(0)).collect();
        let mut t = Tree {
            axis: vec![0; pts.len()],
            pts,
            order,
        };
        t.split(0, t.order.len());
        t
    }

    fn at(&self, i: u32) -> &[f64; 5] {
        &self.pts[usize::try_from(i).unwrap_or(0)]
    }

    fn split(&mut self, a: usize, b: usize) {
        if b - a <= LEAF {
            return;
        }
        let mut best = (0, -1.0);
        for k in 0..5 {
            let (lo, hi) = self.order[a..b].iter().fold((f64::MAX, f64::MIN), |x, &i| {
                let v = self.at(i)[k];
                (x.0.min(v), x.1.max(v))
            });
            if hi - lo > best.1 {
                best = (k, hi - lo);
            }
        }
        let (k, mid) = (best.0, (a + b) / 2);
        let pts = &self.pts;
        let get = |i: u32| pts[usize::try_from(i).unwrap_or(0)][k];
        self.order[a..b].select_nth_unstable_by(mid - a, |&x, &y| get(x).total_cmp(&get(y)));
        self.axis[mid] = u8::try_from(k).unwrap_or(0);
        self.split(a, mid);
        self.split(mid + 1, b);
    }

    /// The `TWINS` nearest to `q`, as (distance, place in the pool), nearest first.
    pub fn nearest(&self, q: &[f64; 5]) -> Vec<(f64, u32)> {
        let mut best = Vec::with_capacity(TWINS + 1);
        self.look(q, 0, self.order.len(), &mut best);
        best
    }

    fn take(&self, q: &[f64; 5], i: u32, best: &mut Vec<(f64, u32)>) {
        let d = dist(q, self.at(i));
        if best.len() < TWINS || d < best[TWINS - 1].0 {
            let at = best.partition_point(|x| x.0 <= d);
            best.insert(at, (d, i));
            best.truncate(TWINS);
        }
    }

    fn look(&self, q: &[f64; 5], a: usize, b: usize, best: &mut Vec<(f64, u32)>) {
        if b - a <= LEAF {
            for &i in &self.order[a..b] {
                self.take(q, i, best);
            }
            return;
        }
        let mid = (a + b) / 2;
        let k = usize::from(self.axis[mid]);
        let off = q[k] - self.at(self.order[mid])[k];
        self.take(q, self.order[mid], best);
        let (near, far) = if off < 0.0 {
            ((a, mid), (mid + 1, b))
        } else {
            ((mid + 1, b), (a, mid))
        };
        self.look(q, near.0, near.1, best);
        if best.len() < TWINS || off * off < best[TWINS - 1].0 {
            self.look(q, far.0, far.1, best);
        }
    }
}

/// The same second read for the other way: the four features of a price turn their sign.
fn mirror(mut q: [f64; 5]) -> [f64; 5] {
    for x in q.iter_mut().take(4) {
        *x = -*x;
    }
    q
}

/// The five nearest quiet seconds of either way: (place in the pool, the way it is read).
pub fn twins(tree: &Tree, q: [f64; 5]) -> Vec<(u32, bool)> {
    let mut all: Vec<(f64, u32, bool)> = tree
        .nearest(&q)
        .into_iter()
        .map(|(d, i)| (d, i, true))
        .chain(
            tree.nearest(&mirror(q))
                .into_iter()
                .map(|(d, i)| (d, i, false)),
        )
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    all.into_iter().take(TWINS).map(|x| (x.1, x.2)).collect()
}

/// One treated row with what its twins gave.
struct Treated {
    /// place in the rows
    row: usize,
    r: Row,
    kind: Kind,
    twins: Vec<(u32, bool)>,
    /// y less the twins': the forced side, less the other side's the same, the rest without the known order
    excess: f64,
    less_other: f64,
    rest: f64,
    y: f64,
    twin_usd: f64,
}

impl Treated {
    fn size(&self) -> usize {
        self.r.size()
    }
    /// the futures went under 0.3 % the row's way in the 10 s before
    fn still(&self) -> bool {
        self.r.mv10 * if self.r.up() { 1.0 } else { -1.0 } < 0.3
    }
}

fn treated_rows(data: &Data) -> impl Iterator<Item = (usize, &Row, Kind)> {
    data.rows.iter().enumerate().filter_map(|(i, r)| {
        let kind = super::list::KINDS[r.kind];
        (r.size() > 0
            && r.has(rows::LISTED)
            && r.has(rows::TAPE)
            && !r.has(rows::CLOSING)
            && matches!(kind, Kind::None | Kind::One | Kind::More))
        .then_some((i, r, kind))
    })
}

fn query(r: &Row) -> [f64; 5] {
    let up = rows::features(r.sp1, r.sp250, r.mv10, r.idx, r.usd1);
    if r.up() {
        up
    } else {
        mirror(up)
    }
}

fn twin_y(q: &Quiet, up: bool) -> (f64, f64, f64) {
    let (side, u) = (usize::from(!up), 0.002 * f64::from(q.m60) + 10.0);
    let of = |s: usize| rows::y(f64::from(q.w[s]), f64::from(q.wb[s]), u);
    (of(side), of(1 - side), f64::from(q.w[side]))
}

fn build(data: &Data, threads: usize) -> Result<(Vec<Treated>, usize)> {
    let all: Vec<(usize, &Row, Kind)> = treated_rows(data).collect();
    let finite: Vec<(usize, &Row, Kind)> = all
        .iter()
        .copied()
        .filter(|x| query(x.1).iter().all(|v| v.is_finite()))
        .collect();
    let lost = all.len() - finite.len();
    let n = f64_from_usize(finite.len());
    let mut sd = [0.0; 5];
    for (k, s) in sd.iter_mut().enumerate() {
        let m = finite.iter().map(|x| query(x.1)[k]).sum::<f64>() / n;
        *s = (finite
            .iter()
            .map(|x| (query(x.1)[k] - m).powi(2))
            .sum::<f64>()
            / n)
            .sqrt();
    }
    let scale = |mut v: [f64; 5]| {
        for (x, s) in v.iter_mut().zip(sd) {
            *x /= s;
        }
        v
    };
    let tree = Tree::new(
        data.pool
            .iter()
            .map(|q| scale(q.f.map(f64::from)))
            .collect(),
    );
    let got = crate::markwho::parallel(finite.len(), threads, |j| {
        let (row, r, kind) = finite[j];
        let found = twins(&tree, scale(query(r)));
        let mut mean = (0.0, 0.0, 0.0);
        for &(i, way) in &found {
            let y = twin_y(&data.pool[usize::try_from(i).unwrap_or(0)], way);
            let k = f64_from_usize(found.len());
            mean = (mean.0 + y.0 / k, mean.1 + y.1 / k, mean.2 + y.2 / k);
        }
        let u = r.u();
        let y = rows::y(r.w, r.wb, u);
        let excess = y - mean.0;
        Treated {
            row,
            r: *r,
            kind,
            twins: found,
            excess,
            less_other: excess - (rows::y(r.wo, r.wob, u) - mean.1),
            rest: rows::y((r.w - r.known).max(0.0), r.wb, u) - mean.0,
            y,
            twin_usd: mean.2,
        }
    })?;
    Ok((got, lost))
}

/// The weights of the page: a bin of the row's size counts as its rows of the kind «one» do.
fn weighted(all: &[&Treated], kind: Kind, value: fn(&Treated) -> f64) -> Band {
    let mut one = [0.0; 5];
    let mut mine = [0.0; 5];
    for t in all {
        if t.kind == Kind::One {
            one[t.size()] += 1.0;
        }
        if t.kind == kind {
            mine[t.size()] += 1.0;
        }
    }
    let v: Vec<Val> = all
        .iter()
        .filter(|t| t.kind == kind)
        .map(|t| Val {
            x: value(t),
            weight: one[t.size()] / mine[t.size()],
            cluster: (u64::from(t.r.coin) << 32) | t.r.day.unsigned_abs(),
            block: (t.r.day - FIRST_DAY).div_euclid(3),
        })
        .collect();
    band(&v)
}

const KINDS: [Kind; 3] = [Kind::None, Kind::One, Kind::More];
/// What is read of a kind: a name and the value of a row.
type Measure = (&'static str, fn(&Treated) -> f64);
const MEASURES: [Measure; 3] = [
    ("excess", |t| t.excess),
    ("excess less the other side's", |t| t.less_other),
    ("excess of the rest (W less the known order)", |t| t.rest),
];

fn table(all: &[&Treated], name: &str, out: &mut String) {
    for kind in KINDS {
        for (what, value) in MEASURES {
            if what.starts_with("excess of the rest") && kind != Kind::One {
                continue;
            }
            let mine: Vec<&&Treated> = all.iter().filter(|t| t.kind == kind).collect();
            if mine.is_empty() {
                continue;
            }
            let b = weighted(all, kind, value);
            let n = f64_from_usize(mine.len());
            let days: std::collections::HashSet<_> =
                mine.iter().map(|t| (t.r.coin, t.r.day)).collect();
            let mean = |g: &dyn Fn(&Treated) -> f64| mine.iter().map(|t| g(t)).sum::<f64>() / n;
            let _ = writeln!(
                out,
                "{name}\t{}\t{what}\t{}\t{}\t{}\t{:.4}\t{:+.4}\t{:.0}\t{:.0}\t{:.0}",
                kind.name(),
                mine.len(),
                days.len(),
                b.text(),
                b.seen(),
                mean(&|t| t.y),
                mean(&|t| t.r.w),
                mean(&|t| t.r.wb),
                mean(&|t| t.twin_usd),
            );
        }
    }
}

/// The page's one word.
pub fn word(none: &Band, less_other: &Band, still: &Band, rest: &Band, one: f64) -> &'static str {
    let tenth = 0.1 * one;
    match () {
        () if none.lo > 0.0 && less_other.lo > 0.0 && still.lo > 0.0 => "others act with the wave",
        () if none.hi < tenth && rest.hi < tenth => "nobody else",
        () if none.hi < tenth => "nobody where nobody is liquidated",
        () => "not decidable",
    }
}

fn known(all: &[&Treated]) -> String {
    let names = ["1 - 1.5", "1.5 - 2", "2 - 2.9", "cap", "all"];
    let mut out = String::from(
        "row size, %\trows of one order\tknown order mean $\trest mean $\tknown median $\trest median $\tW mean $\n",
    );
    for (k, name) in names.iter().enumerate() {
        let mine: Vec<&&Treated> = all
            .iter()
            .filter(|t| t.kind == Kind::One && (k == 4 || t.size() == k + 1))
            .collect();
        let n = f64_from_usize(mine.len());
        let stat = |g: fn(&Row) -> f64| {
            let mut v: Vec<f64> = mine.iter().map(|t| g(&t.r)).collect();
            v.sort_by(f64::total_cmp);
            (
                v.iter().sum::<f64>() / n,
                v.get(v.len() / 2).copied().unwrap_or(f64::NAN),
            )
        };
        let (a, b) = (stat(|r| r.known), stat(|r| (r.w - r.known).max(0.0)));
        let _ = writeln!(
            out,
            "{name}\t{}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}",
            mine.len(),
            a.0,
            b.0,
            a.1,
            b.1,
            stat(|r| r.w).0
        );
    }
    out
}

/// Are the twins like their rows: the five features of the match and the $ in both windows, by kind (means, the page's weights not used).
fn balance(data: &Data, all: &[Treated]) -> String {
    let mut out = String::from(
        "kind\tn\twho\tmove 1 s %\tmove 250 ms %\tmove 10 s %\tprice over index %\tln $ of 1 s\tW $\tbefore $\tmean log W\tmean log before\n",
    );
    for kind in KINDS {
        let mine: Vec<&Treated> = all.iter().filter(|t| t.kind == kind).collect();
        let n = f64_from_usize(mine.len());
        // [features (5), W, before, ln(W + u), ln(before + u)] of the rows and of the twins
        let mut sum = [[0.0f64; 9]; 2];
        for t in &mine {
            let (q, u) = (query(&t.r), t.r.u());
            let row = [
                q[0],
                q[1],
                q[2],
                q[3],
                q[4],
                t.r.w,
                t.r.wb,
                (t.r.w + u).ln(),
                (t.r.wb + u).ln(),
            ];
            for (s, x) in sum[0].iter_mut().zip(row) {
                *s += x / n;
            }
            for &(i, way) in &t.twins {
                let p = &data.pool[usize::try_from(i).unwrap_or(0)];
                let f = p.f.map(f64::from);
                let f = if way { f } else { mirror(f) };
                let side = usize::from(!way);
                let (w, wb) = (f64::from(p.w[side]), f64::from(p.wb[side]));
                let u = 0.002 * f64::from(p.m60) + 10.0;
                let twin = [
                    f[0],
                    f[1],
                    f[2],
                    f[3],
                    f[4],
                    w,
                    wb,
                    (w + u).ln(),
                    (wb + u).ln(),
                ];
                for (s, x) in sum[1].iter_mut().zip(twin) {
                    *s += x / n / f64_from_usize(t.twins.len());
                }
            }
        }
        for (who, s) in ["rows", "twins"].iter().zip(sum) {
            let _ = write!(out, "{}\t{}\t{who}", kind.name(), mine.len());
            for x in s {
                let _ = write!(out, "\t{x:.4}");
            }
            out.push('\n');
        }
    }
    out
}

/// A twin asked for: the treated row, the twin's stamp, its side and its share of the five.
type Asked = (usize, i64, usize, f64);
/// A cut of the rows: its name and which it keeps.
type Cut = (String, Box<dyn Fn(&Treated) -> bool>);

/// $ of the forced side by 10 ms of the twins of every treated row, one mean of five a row: one more walk, over the twins' coin-days.
fn twin_bins(a: &Args, data: &Data, all: &[Treated]) -> Result<Vec<[f64; BINS]>> {
    let mut days: BTreeMap<(u32, i64), Vec<Asked>> = BTreeMap::new();
    for (j, t) in all.iter().enumerate() {
        for &(i, way) in &t.twins {
            let q = &data.pool[usize::try_from(i).unwrap_or(0)];
            let share = 1.0 / f64_from_usize(t.twins.len());
            days.entry((q.coin, q.t.div_euclid(DAY_MS)))
                .or_default()
                .push((j, q.t, usize::from(!way), share));
        }
    }
    let days: Vec<_> = days.into_iter().collect();
    let got = crate::markwho::parallel(days.len(), a.threads, |k| {
        let ((coin, d), want) = &days[k];
        let mut tape = CoinTape::with_last_day(&a.tape, data.name(*coin), LAST_DAY);
        let (s, usd, sell) =
            tape.slice_usd_bm(d * DAY_MS - HOUR_MS, (d + 1) * DAY_MS + 2_000, d * DAY_MS);
        let day = Day::new(s.t, s.pe8, &usd, &sell, *d);
        want.iter()
            .map(|&(j, t, side, share)| {
                let v: Vec<f64> = (0..BINS)
                    .map(|b| {
                        let from = t + BIN_FROM + 10 * i64::try_from(b).unwrap_or(0);
                        share * day.usd(side, from, from + 10)
                    })
                    .collect();
                (j, v)
            })
            .collect::<Vec<_>>()
    })?;
    let mut out = vec![[0.0; BINS]; all.len()];
    for (j, v) in got.into_iter().flatten() {
        for (x, y) in out[j].iter_mut().zip(v) {
            *x += y;
        }
    }
    Ok(out)
}

fn by_ms(data: &Data, all: &[Treated], twins: &[[f64; BINS]]) -> String {
    let rows: HashMap<usize, &Vec<f32>> = data.bins.iter().map(|(i, v)| (*i, v)).collect();
    let mut one = [0.0; 5];
    let mut mine = [[0.0; 5]; 3];
    for t in all {
        let k = KINDS.iter().position(|x| *x == t.kind).unwrap_or(0);
        mine[k][t.size()] += 1.0;
        if t.kind == Kind::One {
            one[t.size()] += 1.0;
        }
    }
    let mut curve = vec![[[0.0f64; 2]; 3]; BINS];
    let mut weight = [0.0; 3];
    for (t, twin) in all.iter().zip(twins) {
        let k = KINDS.iter().position(|x| *x == t.kind).unwrap_or(0);
        let Some(row) = rows.get(&t.row) else {
            continue;
        };
        let w = one[t.size()] / mine[k][t.size()];
        weight[k] += w;
        for b in 0..BINS {
            curve[b][k][0] += w * f64::from(row[b]);
            curve[b][k][1] += w * twin[b];
        }
    }
    let mut out = String::from(
        "ms from the stamp\tnone row $\tnone twins $\tone row $\tone twins $\tmore row $\tmore twins $\n",
    );
    for (b, c) in curve.iter().enumerate() {
        let _ = write!(out, "{}", BIN_FROM + 10 * i64::try_from(b).unwrap_or(0));
        for k in 0..3 {
            let _ = write!(
                out,
                "\t{:.1}\t{:.1}",
                c[k][0] / weight[k],
                c[k][1] / weight[k]
            );
        }
        out.push('\n');
    }
    out
}

/// Three rows drawn by their hash, one of each kind.
fn hand(data: &Data, all: &[Treated]) -> String {
    let mut out = String::from(
        "coin\tstamp\tmoved\tkind\tknown_usd\tw\twb\tm60\ty\texcess\ttwins (coin, stamp, way)\n",
    );
    for kind in KINDS {
        let pick = all
            .iter()
            .filter(|t| t.kind == kind)
            .min_by_key(|t| super::hash(&[17, u64::from(t.r.coin), t.r.t.unsigned_abs()]));
        let Some(t) = pick else {
            continue;
        };
        let twins: Vec<String> = t
            .twins
            .iter()
            .map(|&(i, way)| {
                let q = &data.pool[usize::try_from(i).unwrap_or(0)];
                format!("{} {} {}", data.name(q.coin), q.t, if way { 1 } else { -1 })
            })
            .collect();
        let _ = writeln!(
            out,
            "{}\t{}\t{:.6}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.6}\t{:.6}\t{}",
            data.name(t.r.coin),
            t.r.t,
            t.r.moved,
            t.kind.name(),
            t.r.known,
            t.r.w,
            t.r.wb,
            t.r.m60,
            t.y,
            t.excess,
            twins.join("; ")
        );
    }
    out
}

pub fn run(a: &Args, data: &Data) -> Result<()> {
    let write = |name: &str, body: &str| {
        std::fs::write(a.out.join(name), body).with_context(|| name.to_string())
    };
    let (all, lost) = build(data, a.threads)?;
    let every: Vec<&Treated> = all.iter().collect();
    let still: Vec<&Treated> = all.iter().filter(|t| t.still()).collect();
    let mut out = String::from(
        "rows\tkind\tmeasure\tn\tcoin_days\tmean\tlo\thi\tseen\ty\tW_usd\tbefore_usd\ttwins_W_usd\n",
    );
    table(&every, "all", &mut out);
    table(&still, "futures under 0.3 % that way in 10 s", &mut out);
    let top = |key: fn(&Treated) -> i64| {
        let mut m: BTreeMap<i64, usize> = BTreeMap::new();
        for t in &all {
            if t.kind == Kind::None {
                *m.entry(key(t)).or_default() += 1;
            }
        }
        m.into_iter().max_by_key(|x| x.1).map_or(0, |x| x.0)
    };
    let (coin, day) = (top(|t| i64::from(t.r.coin)), top(|t| t.r.day));
    let name = data.name(u32::try_from(coin).unwrap_or(0));
    let cut: [Cut; 5] = [
        (
            format!("without the coin with most rows, {name}"),
            Box::new(move |t| i64::from(t.r.coin) != coin),
        ),
        (
            format!("without the day with most rows, {}", date(day)),
            Box::new(move |t| t.r.day != day),
        ),
        ("October".into(), Box::new(|t| t.r.day < 20_758)),
        (
            "November".into(),
            Box::new(|t| (20_758..20_788).contains(&t.r.day)),
        ),
        ("1 - 10 December".into(), Box::new(|t| t.r.day >= 20_788)),
    ];
    for (name, keep) in &cut {
        let some: Vec<&Treated> = all.iter().filter(|t| keep(t)).collect();
        table(&some, name, &mut out);
    }
    write("q1.tsv", &out)?;
    let none = weighted(&every, Kind::None, |t| t.excess);
    let less = weighted(&every, Kind::None, |t| t.less_other);
    let quiet = weighted(&still, Kind::None, |t| t.excess);
    let rest = weighted(&every, Kind::One, |t| t.rest);
    let one = weighted(&every, Kind::One, |t| t.excess);
    let said = word(&none, &less, &quiet, &rest, one.mean);
    write(
        "q1-word.txt",
        &format!(
            "{said}\nnone {}; less the other side {}; still futures {}; the rest in one {}; one {}; seen in none {:.4}; pool {} quiet seconds; rows without their features {lost}\n",
            none.text(),
            less.text(),
            quiet.text(),
            rest.text(),
            one.text(),
            none.seen(),
            data.pool.len()
        ),
    )?;
    write("q1-known.tsv", &known(&every))?;
    write("q1-balance.tsv", &balance(data, &all))?;
    let twins = twin_bins(a, data, &all)?;
    write("q1-ms.tsv", &by_ms(data, &all, &twins))?;
    write("q1-hand.tsv", &hand(data, &all))?;
    eprintln!("mark-who q1: {} rows", all.len());
    Ok(())
}
