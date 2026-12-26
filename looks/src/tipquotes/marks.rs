//! The moments, the marks at the send and the gate. Nothing here reads a print after the moment.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::ROOT;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use alpha::wickwalk::tape::{extend_last_day_to_month, CoinTape};
use anyhow::{Context, Result};

use super::data::{self, Print, Quote, Stick};
use super::stats;

/// A stick's part before `t0` that the book's extreme is taken over, ms.
const LEAD: i64 = 1_000;
/// Gate lags, ms: the quote taken is the last stamped at or before the print's ms plus the lag.
pub const LAGS: [i64; 11] = [-20, -10, -5, -2, -1, 0, 1, 2, 5, 10, 20];

/// The kind of a moment: 2 = live's (2 % back, sticks from 5 %), 3 = a third of the way, no less than 0.5 %.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    pub kind: u8,
    /// the ms of the send
    pub ts: i64,
    /// the running extreme: our price
    pub ext: i64,
    /// the print that called the moment
    pub p: i64,
}

/// The first print back from the running extreme, for both kinds.
pub fn moments(prints: &[Print], s: &Stick) -> Vec<Moment> {
    let mut out: Vec<Moment> = Vec::new();
    let mut ext: Option<(i64, i64)> = None;
    let r = f64_from_i64(s.ref_p);
    for x in prints.iter().skip_while(|x| x.t < s.t0) {
        if ext.is_none_or(|(e, _)| s.d * (x.p - e) > 0) {
            ext = Some((x.p, x.t));
        }
        let Some((e, te)) = ext else { continue };
        if x.t - te > data::WING || x.t > s.t0 + data::WING || out.len() == 2 {
            break;
        }
        let way = f64_from_i64(s.d * (e - s.ref_p)) / r;
        let back = f64_from_i64(s.d * (e - x.p));
        let mut add = |kind: u8| {
            if !out.iter().any(|m| m.kind == kind) {
                out.push(Moment {
                    kind,
                    ts: x.t,
                    ext: e,
                    p: x.p,
                });
            }
        };
        if way >= 0.025 - 1e-9 && back > 0.0 && back / r >= (way / 3.0).max(0.005) {
            add(3);
        }
        if way >= 0.05 - 1e-9 && back / f64_from_i64(e) >= 0.02 {
            add(2);
        }
    }
    out
}

/// The book at the send, all over the eaten side (the asks of a rise, the bids of a fall).
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    /// the middle's return from its own extreme over the print's return: the named mark
    pub both: f64,
    /// the middle's return over the way
    pub mid_back: f64,
    /// the eaten best's return from its extreme over the way
    pub back: f64,
    /// spread over the way
    pub spread: f64,
    /// $ at the eaten best
    pub usd: f64,
    /// the eaten best's last change: +1 went on with the stick, -1 came back, 0 none
    pub last: f64,
    /// how far the eaten best went beyond the extreme print, over the way
    pub air: f64,
}

/// `q` sorted by time; the quotes stamped before `cutoff` (µs) are seen, extremes from `start` (µs) on, the standing quote at `start` included.
/// `ret` = the print's return and `way` = the stick's way, both in price x1e8 and positive.
pub fn mark(
    q: &[Quote],
    start: i64,
    cutoff: i64,
    d: i64,
    ext: i64,
    ret: f64,
    way: f64,
) -> Option<Mark> {
    let hi = q.partition_point(|x| x.t < cutoff);
    let lo = q.partition_point(|x| x.t < start).saturating_sub(1);
    let seen = q.get(lo.min(hi)..hi)?;
    let now = *seen.last()?;
    let dir = f64_from_i64(d);
    let side = |x: &Quote| if d > 0 { x.ask } else { x.bid };
    let mid = |x: &Quote| dir * f64_from_i64(x.bid + x.ask) / 2.0;
    let (mut mid_max, mut side_max, mut prev, mut last) = (f64::MIN, i64::MIN, None, 0.0);
    for x in seen {
        mid_max = mid_max.max(mid(x));
        side_max = side_max.max(d * side(x));
        if let Some(p) = prev {
            if side(x) != p {
                last = if d * (side(x) - p) > 0 { 1.0 } else { -1.0 };
            }
        }
        prev = Some(side(x));
    }
    let size = if d > 0 { now.asz } else { now.bsz };
    Some(Mark {
        both: (mid_max - mid(&now)) / ret,
        mid_back: (mid_max - mid(&now)) / way,
        back: f64_from_i64(side_max - d * side(&now)) / way,
        spread: f64_from_i64(now.ask - now.bid) / way,
        usd: f64_from_i64(side(&now)) / 1e8 * size,
        last,
        air: f64_from_i64(side_max - d * ext) / way,
    })
}

/// The mark at send `ts` seen `older` ms earlier.
pub fn at_send(q: &[Quote], s: &Stick, m: &Moment, older: i64) -> Option<Mark> {
    mark(
        q,
        (s.t0 - LEAD) * 1_000,
        (m.ts - older + 1) * 1_000,
        s.d,
        m.ext,
        f64_from_i64(s.d * (m.ext - m.p)),
        f64_from_i64(s.d * (m.ext - s.ref_p)),
    )
}

/// The mark as a machine in Tokyo knows it at the bounce print: only the quotes that had arrived by then.
pub fn in_tokyo(q: &[Quote], arrivals: &[data::Arrival], s: &Stick, m: &Moment) -> Option<Mark> {
    let sale = s.d < 0;
    let arrived = arrivals
        .iter()
        .skip(arrivals.partition_point(|a| a.t < m.ts))
        .take_while(|a| a.t == m.ts)
        .find(|a| a.p == m.p && a.bm == sale)
        .or_else(|| {
            // the print that called the moment may be of the other side: then the price alone names it
            arrivals
                .iter()
                .skip(arrivals.partition_point(|a| a.t < m.ts))
                .take_while(|a| a.t == m.ts)
                .find(|a| a.p == m.p)
        })?
        .loc;
    let start = (s.t0 - LEAD) * 1_000;
    let lo = q.partition_point(|x| x.t < start).saturating_sub(1);
    let hi = q.partition_point(|x| x.t < (m.ts + 1_000) * 1_000);
    let seen: Vec<Quote> = q
        .get(lo.min(hi)..hi)?
        .iter()
        .filter(|x| x.loc <= arrived)
        .copied()
        .collect();
    mark(
        &seen,
        start,
        i64::MAX,
        s.d,
        m.ext,
        f64_from_i64(s.d * (m.ext - m.p)),
        f64_from_i64(s.d * (m.ext - s.ref_p)),
    )
}

/// The silences of our recording that touch a stick; Tardis days have none.
pub struct Holes {
    spans: HashMap<(i64, String), Vec<(i64, i64)>>,
}

impl Holes {
    pub fn load(dir: &Path) -> Result<Holes> {
        let mut spans = HashMap::new();
        for day in data::DISCOVERY.into_iter().chain([data::CHECK_DAY]) {
            let date = data::date_of(day)?;
            let path = dir.join(format!("holes-{date}.tsv"));
            if !path.exists() {
                continue;
            }
            let mut by_shard: HashMap<String, Vec<(i64, i64)>> = HashMap::new();
            let (head, lines) = tsv::open(&path)?;
            let at = tsv::places(&head, ["shard", "from_ms", "to_ms"])?;
            for line in lines {
                let line = line?;
                let [shard, a, b] = tsv::fields(&line, &at)?;
                by_shard
                    .entry(shard.to_string())
                    .or_default()
                    .push((a.parse()?, b.parse()?));
            }
            let (head, lines) = tsv::open(&dir.join(format!("coins-{date}.tsv")))?;
            let at = tsv::places(&head, ["coin", "shard"])?;
            for line in lines {
                let line = line?;
                let [coin, shard] = tsv::fields(&line, &at)?;
                let own = by_shard.get(shard).context("a shard without holes")?;
                spans
                    .entry((day, coin.to_string()))
                    .or_insert_with(Vec::new)
                    .extend_from_slice(own);
            }
        }
        Ok(Holes { spans })
    }

    pub fn touches(&self, s: &Stick) -> bool {
        self.spans
            .get(&(data::day_of(s.t0), s.coin.clone()))
            .is_some_and(|v| {
                v.iter()
                    .any(|&(a, b)| a < s.t0 + data::WING && b > s.t0 - 10_000)
            })
    }
}

#[derive(Clone, Copy, Default)]
struct Meet {
    at: u64,
    inside: u64,
    beyond: u64,
}

fn meet(counts: &mut BTreeMap<(i64, bool, i64), Meet>, day: i64, prints: &[Print], q: &[Quote]) {
    let mut seen = HashSet::new();
    for x in prints {
        let first = seen.insert((x.t, x.bm));
        for lag in LAGS {
            let hi = q.partition_point(|y| y.t < (x.t + lag + 1) * 1_000);
            let Some(y) = hi.checked_sub(1).and_then(|i| q.get(i)) else {
                continue;
            };
            // beyond: deeper into the eaten side than the best
            let over = if x.bm { y.bid - x.p } else { x.p - y.ask };
            for all in [false, true] {
                if !all && !first {
                    continue;
                }
                let c = counts.entry((day, !all, lag)).or_default();
                match over.cmp(&0) {
                    std::cmp::Ordering::Equal => c.at += 1,
                    std::cmp::Ordering::Less => c.inside += 1,
                    std::cmp::Ordering::Greater => c.beyond += 1,
                }
            }
        }
    }
}

#[derive(Default)]
struct Out {
    rows: Vec<String>,
    gate: BTreeMap<(i64, bool, i64), Meet>,
    /// sticks, covered, in a hole, without quotes
    cover: BTreeMap<i64, [u64; 4]>,
}

pub const NAMES: [&str; 7] = ["both", "mid_back", "back", "spread", "usd", "last", "air"];

fn values(m: Option<Mark>) -> [f64; 7] {
    m.map_or([f64::NAN; 7], |m| {
        [m.both, m.mid_back, m.back, m.spread, m.usd, m.last, m.air]
    })
}

fn one(
    out: &mut Out,
    day: i64,
    sticks: &[Stick],
    q: &[Quote],
    tape: &mut CoinTape,
    holes: &Holes,
    arrivals: &[data::Arrival],
) -> Result<()> {
    for s in sticks {
        let c = out.cover.entry(day).or_default();
        c[0] += 1;
        let a = q.partition_point(|x| x.t < (s.t0 - 10_000) * 1_000);
        let covered = q.get(a).is_some_and(|x| x.t < (s.t0 + 1_000) * 1_000);
        if holes.touches(s) {
            c[2] += 1;
            continue;
        }
        if !covered {
            c[3] += 1;
            continue;
        }
        c[1] += 1;
        let prints = data::tape(tape, s.t0 - 5_000, s.t0 + data::WING + 1);
        let near: Vec<Print> = prints
            .iter()
            .filter(|x| x.t <= s.t0 + 5_000)
            .copied()
            .collect();
        meet(&mut out.gate, day, &near, q);
        for m in moments(&prints, s) {
            let way = f64_from_i64(s.d * (m.ext - s.ref_p)) / f64_from_i64(s.ref_p);
            let mut row = format!(
                "{day}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{way}\t{}",
                s.coin, s.d, m.kind, s.t0, m.ts, s.ref_p, m.ext, m.p, s.step_pct
            );
            let tokyo = in_tokyo(q, arrivals, s, &m);
            for got in [at_send(q, s, &m, 0), at_send(q, s, &m, 4), tokyo] {
                for v in values(got) {
                    write!(row, "\t{v}")?;
                }
            }
            out.rows.push(row);
        }
    }
    Ok(())
}

pub fn head() -> String {
    let mut h = "day\tcoin\td\tkind\tt0\tts\tref\text\tp\tway\tstep".to_string();
    for suffix in ["", "4", "T"] {
        for n in NAMES {
            h.push('\t');
            h.push_str(n);
            h.push_str(suffix);
        }
    }
    h
}

/// Marks, gate and cover of every stick of the five days, then the blind tables of the four.
pub fn run(
    sticks: &[Stick],
    quotes: &Path,
    ticks: Option<&Path>,
    out: &Path,
    threads: usize,
    four: bool,
) -> Result<()> {
    extend_last_day_to_month(1_798_761_600_000); // the store's guard: up to 31 Dec 2026; only the five days are read
    let ticks = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let holes = Holes::load(quotes)?;
    let jobs: Vec<((i64, String), Vec<Stick>)> = data::by_coin_day(sticks).into_iter().collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new((Out::default(), Vec::new()));
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(((day, coin), s)) = jobs.get(i) else {
                    break;
                };
                let mut got = Out::default();
                let r = data::date_of(*day).and_then(|date| {
                    let path = quotes.join(format!("{coin}-{date}.q"));
                    let q = if path.exists() {
                        data::read_quotes(&path)?
                    } else {
                        Vec::new()
                    };
                    let mut tape = CoinTape::new(&ticks, coin);
                    let path = quotes.join(format!("{coin}-{date}.tr"));
                    let arrivals = if path.exists() {
                        data::read_arrivals(&path)?
                    } else {
                        Vec::new()
                    };
                    one(&mut got, *day, s, &q, &mut tape, &holes, &arrivals)
                });
                if let Ok(mut done) = done.lock() {
                    if let Err(e) = r {
                        done.1.push(e);
                    }
                    let all = &mut done.0;
                    all.rows.append(&mut got.rows);
                    for (k, m) in got.gate {
                        let c = all.gate.entry(k).or_default();
                        c.at += m.at;
                        c.inside += m.inside;
                        c.beyond += m.beyond;
                    }
                    for (k, v) in got.cover {
                        for (a, b) in all.cover.entry(k).or_default().iter_mut().zip(v) {
                            *a += b;
                        }
                    }
                }
            });
        }
    });
    let (mut all, errors) = done.into_inner().ok().context("a thread died")?;
    if let Some(e) = errors.into_iter().next() {
        return Err(e);
    }
    all.rows.sort();
    std::fs::write(
        out.join("marks.tsv"),
        format!("{}\n{}\n", head(), all.rows.join("\n")),
    )?;
    let mut gate = "day\tprints\tlag_ms\tn\tat_pct\tinside_pct\tbeyond_pct\n".to_string();
    for ((day, first, lag), c) in &all.gate {
        let n = c.at + c.inside + c.beyond;
        let pct = |x: u64| 100.0 * f64_from_u(x) / f64_from_u(n);
        writeln!(
            gate,
            "{}\t{}\t{lag}\t{n}\t{:.1}\t{:.1}\t{:.1}",
            data::date_of(*day)?,
            if *first { "first of ms" } else { "all" },
            pct(c.at),
            pct(c.inside),
            pct(c.beyond)
        )?;
    }
    std::fs::write(out.join("gate.tsv"), gate)?;
    let mut cover = "day\tsticks\tcovered\tin_hole\tno_quotes\n".to_string();
    for (day, c) in &all.cover {
        writeln!(
            cover,
            "{}\t{}\t{}\t{}\t{}",
            data::date_of(*day)?,
            c[0],
            c[1],
            c[2],
            c[3]
        )?;
    }
    std::fs::write(out.join("cover.tsv"), cover)?;
    // the blind tables are of the four days
    if four {
        blind(&out.join("marks.tsv"), out)?;
    }
    Ok(())
}

fn f64_from_u(x: u64) -> f64 {
    alpha::wickwalk::num::f64_from_u64(x)
}

/// One row of `marks.tsv`.
#[derive(Clone, Debug)]
pub struct Row {
    pub day: i64,
    pub coin: String,
    pub d: i64,
    pub kind: u8,
    pub t0: i64,
    pub ts: i64,
    pub ref_p: i64,
    pub ext: i64,
    pub way: f64,
    pub step: f64,
    /// the seven marks at the send, the seven seen 4 ms earlier, the seven by Tokyo's clock
    pub m: Vec<f64>,
}

impl Row {
    /// A mark by name; `way` and `step` are the controls.
    pub fn value(&self, name: &str) -> f64 {
        match name {
            "way" => self.way,
            "step" => self.step,
            _ => NAMES
                .iter()
                .position(|n| *n == name)
                .or_else(|| {
                    let (base, block) = name
                        .strip_suffix('4')
                        .map(|b| (b, 1))
                        .or_else(|| name.strip_suffix('T').map(|b| (b, 2)))?;
                    NAMES
                        .iter()
                        .position(|n| *n == base)
                        .map(|i| i + block * NAMES.len())
                })
                .and_then(|i| self.m.get(i).copied())
                .unwrap_or(f64::NAN),
        }
    }
}

pub fn read_rows(path: &Path) -> Result<Vec<Row>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "day", "coin", "d", "kind", "t0", "ts", "ref", "ext", "way", "step",
        ],
    )?;
    let first = tsv::places(&head, ["both"])?[0];
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let [day, coin, d, kind, t0, ts, ref_p, ext, way, step] = tsv::fields(&line, &at)?;
        out.push(Row {
            day: day.parse()?,
            coin: coin.to_string(),
            d: d.parse()?,
            kind: kind.parse()?,
            t0: t0.parse()?,
            ts: ts.parse()?,
            ref_p: ref_p.parse()?,
            ext: ext.parse()?,
            way: way.parse()?,
            step: step.parse()?,
            m: line
                .split('\t')
                .skip(first)
                .map(str::parse)
                .collect::<Result<_, _>>()?,
        });
    }
    Ok(out)
}

pub const BLIND: [&str; 9] = [
    "both", "mid_back", "back", "spread", "usd", "last", "air", "way", "step",
];

/// The two borders of the thirds of a mark, over the four days' moments of one kind.
pub fn borders(rows: &[Row], kind: u8, name: &str) -> (f64, f64) {
    if name == "last" {
        return (-0.5, 0.5);
    }
    let v = stats::finite_sorted(
        rows.iter()
            .filter(|r| r.kind == kind && data::DISCOVERY.contains(&r.day))
            .map(|r| r.value(name)),
    );
    (
        stats::quantile(&v, 1.0 / 3.0),
        stats::quantile(&v, 2.0 / 3.0),
    )
}

/// Counts, fifths, correlations and borders: nothing after the send.
pub fn blind(marks: &Path, out: &Path) -> Result<()> {
    let rows = read_rows(marks)?;
    let four: Vec<&Row> = rows
        .iter()
        .filter(|r| data::DISCOVERY.contains(&r.day))
        .collect();
    let mut t = "# Marks at the send, blind (four days; 9 Dec counted only)\n\n## Moments\n\n| day | live's (2 %) | a third of the way |\n|---|---|---|\n".to_string();
    for day in data::DISCOVERY.into_iter().chain([data::CHECK_DAY]) {
        let n = |k: u8| rows.iter().filter(|r| r.day == day && r.kind == k).count();
        writeln!(t, "| {} | {} | {} |", data::date_of(day)?, n(2), n(3))?;
    }
    let mut b = "kind\tmark\tthird1\tthird2\n".to_string();
    for kind in [3_u8, 2] {
        let of: Vec<&&Row> = four.iter().filter(|r| r.kind == kind).collect();
        writeln!(t, "\n## Moment {kind}: {} rows\n\n| mark | finite | p10 | p20 | p40 | p50 | p60 | p80 | p90 | third borders | rank corr. with way | with step |\n|{}", of.len(), "---|".repeat(12))?;
        let col = |name: &str| -> Vec<f64> { of.iter().map(|r| r.value(name)).collect() };
        for name in BLIND {
            let x = col(name);
            let v = stats::finite_sorted(x.iter().copied());
            let q = |p: f64| format!("{:.4}", stats::quantile(&v, p));
            let (lo, hi) = borders(&rows, kind, name);
            writeln!(
                t,
                "| {name} | {} | {} | {} | {} | {} | {} | {} | {} | {lo:.4} / {hi:.4} | {:.2} | {:.2} |",
                v.len(),
                q(0.1),
                q(0.2),
                q(0.4),
                q(0.5),
                q(0.6),
                q(0.8),
                q(0.9),
                stats::spearman(&x, &col("way")),
                stats::spearman(&x, &col("step"))
            )?;
            writeln!(b, "{kind}\t{name}\t{lo}\t{hi}")?;
        }
        let fine = of.iter().filter(|r| r.step < 0.01).count();
        let older = of
            .iter()
            .filter(|r| r.value("both").is_finite() && r.value("both4").is_finite())
            .count();
        let x = col("both");
        let y = col("both4");
        writeln!(t, "\nFine step (< 0.01 %): {fine} of {}. `both` seen 4 ms earlier: {older} rows, rank corr. {:.2}.", of.len(), stats::spearman(&x, &y))?;
        // the Tokyo clock exists on the three Tardis days
        let pairs: Vec<(f64, f64)> = of
            .iter()
            .map(|r| (r.value("both"), r.value("bothT")))
            .filter(|(a, b)| a.is_finite() && b.is_finite())
            .collect();
        let (lo, hi) = borders(&rows, kind, "both");
        let third = |v: f64| u8::from(v > lo) + u8::from(v > hi);
        let n = pairs.len();
        let same = pairs.iter().filter(|(a, b)| (a - b).abs() < 1e-9).count();
        let moved = pairs.iter().filter(|(a, b)| third(*a) != third(*b)).count();
        let (a, b): (Vec<f64>, Vec<f64>) = pairs.into_iter().unzip();
        writeln!(t, "`both` by Tokyo's clock (three Tardis days): {n} rows, the same value in {same}, another third in {moved}, rank corr. {:.2}, medians {:.3} -> {:.3}.", stats::spearman(&a, &b), stats::quantile(&stats::finite_sorted(a.iter().copied()), 0.5), stats::quantile(&stats::finite_sorted(b.iter().copied()), 0.5))?;
    }
    let _ = f64_from_usize(four.len());
    std::fs::write(out.join("blind.md"), t)?;
    std::fs::write(out.join("borders.tsv"), b)?;
    Ok(())
}
