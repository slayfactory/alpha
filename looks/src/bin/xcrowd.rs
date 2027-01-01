//! TK-1129 `kb/task/TK-1129/exchange-queue.md`, the crowd known at the send. Owner: «На тихих палках как будто идея не плохая
//! но надо тестить да все остальное тоже». Nothing here sizes or sums a deposit: `alpha-rows` does.
//!
//! `xcrowd count OUT THREADS SYMBOLS ROOTS FILES...` - for every version 4 send of FILES (`sends-*` and `lots-*` tables) and
//! every 4 % fall of a `falls.tsv` among them: the coin's prints and $ in (t - w, t], all coins' in (t - 10, t], and the coin's
//! prints after it. One read of the tick store's days, no engine pass.
//!
//! `xcrowd thirds MOMENTS` - how well each of those foretells the prints after the send.
//!
//! `xcrowd split MOMENTS FEATURE OUT TABLES...` - version 4's lot tables cut by the thirds of FEATURE at the send (bounds of
//! February - July's sends), and the mixed rows.
//!
//! `xcrowd sticks MOMENTS FEATURE FALLS OUT NAME=DIR...` - lot tables of H-649 (sent at a fall) and of version 4, on the sticks
//! whose crowd is in the high third: `a` = the crowd at version 4's send, `b` = the crowd at the 4 % print.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use alpha::breakout::xgrid::xcols::{date_of_day, read_day_file};
use alpha::wickwalk::num::f64_from_i64;
use alpha_rows::table::{Lot, Sends, Stream, Table};
use anyhow::{bail, ensure, Context, Result};

const DAY_MS: i64 = 86_400_000;
/// 1.02.2026 and 29.12.2026: no day outside them is read.
const FIRST: i64 = 20_485;
const LAST: i64 = 20_816;
const WINDOWS: [i64; 4] = [1, 10, 50, 200];
/// February - July, the first of the four ranges by GMT+4 days, ends before 1.08.2026; October - 18 December.
const AUGUST: i64 = 20_666;
const OCTOBER: i64 = 20_727;
const DEC_19: i64 = 20_806;
const FEATURES: [&str; 10] = [
    "n1", "n10", "n50", "n200", "usd1", "usd10", "usd50", "usd200", "all_n", "all_usd",
];

/// What is counted at a moment.
#[derive(Clone, Copy, Default)]
struct Seen {
    /// the coin's prints and $ in (t - w, t] of each window
    n: [f64; 4],
    usd: [f64; 4],
    all_n: f64,
    all_usd: f64,
    /// the coin's prints in (t, t + 10] and, as the older count had it, in [t, t + 10)
    after: f64,
    after_old: f64,
    read: bool,
}

fn gmt4_day(t: i64) -> i64 {
    (t + 4 * 3_600_000).div_euclid(DAY_MS)
}

fn span_of(t: i64) -> &'static str {
    match gmt4_day(t) {
        d if d < AUGUST => "feb-jul",
        d if d < OCTOBER => "other",
        d if d < DEC_19 => "oct-18dec",
        _ => "other",
    }
}

/// The version 4 sends of the files; `true` = of a 4 ms `sends-` table (the stored sends).
fn moments(files: &[String], falls: &str) -> Result<BTreeMap<(String, i64), (bool, bool)>> {
    let mut out: BTreeMap<(String, i64), (bool, bool)> = BTreeMap::new();
    for path in files {
        let name = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if name.starts_with("sends-") {
            let stored = name.contains("-4ms");
            for o in Sends::read(Path::new(path))?.orders {
                if o.stream == Stream::V4 {
                    out.entry((o.coin, o.send)).or_default().0 |= stored;
                }
            }
        } else {
            for l in Table::read(Path::new(path))?.lots {
                if l.stream == Stream::V4 {
                    out.entry((l.coin, l.send)).or_default();
                }
            }
        }
    }
    let text = std::fs::read_to_string(falls).with_context(|| falls.to_owned())?;
    for line in text.lines().skip(1) {
        let mut f = line.split('\t').skip(1);
        let (Some(coin), Some(_), Some(t)) = (f.next(), f.next(), f.next()) else {
            bail!("a short line of falls");
        };
        out.entry((coin.to_owned(), t.parse()?)).or_default().1 = true;
    }
    Ok(out)
}

fn count(a: &[String]) -> Result<()> {
    let [out, threads, symbols, roots, falls, files @ ..] = a else {
        bail!("usage: xcrowd count OUT THREADS SYMBOLS ROOTS FALLS FILES...");
    };
    let symbols = std::fs::read_to_string(symbols).context("symbols")?;
    let mut coins: BTreeSet<&str> = symbols
        .split([',', '\n', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "LYNUSDT")
        .collect();
    let all = moments(files, falls)?;
    let list: Vec<(&str, i64, bool, bool)> = all
        .iter()
        .map(|((c, t), f)| (c.as_str(), *t, f.0, f.1))
        .collect();
    coins.extend(list.iter().map(|m| m.0));
    let coins: Vec<&str> = coins.into_iter().collect();
    let mut by_day: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (i, m) in list.iter().enumerate() {
        by_day.entry(m.1.div_euclid(DAY_MS)).or_default().push(i);
    }
    let roots: Vec<PathBuf> = roots.split(',').map(PathBuf::from).collect();
    let (next, sum) = (
        AtomicUsize::new(0),
        Mutex::new(vec![Seen::default(); list.len()]),
    );
    std::thread::scope(|scope| {
        for _ in 0..threads.parse().unwrap_or(1_usize).max(1) {
            scope.spawn(|| loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                let Some(&coin) = coins.get(n) else { break };
                let mut mine: Vec<(usize, Seen)> = Vec::new();
                for (&day, at) in by_day.range(FIRST - 1..=LAST) {
                    let name = format!("{coin}-{}.tk", date_of_day(day));
                    let Some(d) = roots
                        .iter()
                        .find_map(|r| read_day_file(&r.join(coin).join(&name), day))
                    else {
                        continue;
                    };
                    let upto = |ms: i64| d.t.partition_point(|&x| x <= ms);
                    let usd = |a: usize, b: usize| -> f64 { d.v.iter().take(b).skip(a).sum() };
                    let prints =
                        |a: usize, b: usize| f64_from_i64(i64::try_from(b - a).unwrap_or(0));
                    for &i in at {
                        let Some(&(who, t, _, _)) = list.get(i) else {
                            continue;
                        };
                        let b = upto(t);
                        let a = upto(t - 10);
                        let mut s = Seen {
                            all_n: prints(a, b),
                            all_usd: usd(a, b),
                            ..Seen::default()
                        };
                        if who == coin {
                            s.read = true;
                            for ((n, v), w) in s.n.iter_mut().zip(&mut s.usd).zip(WINDOWS) {
                                let a = upto(t - w);
                                *n = prints(a, b);
                                *v = usd(a, b);
                            }
                            s.after = prints(b, upto(t + 10));
                            s.after_old = prints(upto(t - 1), upto(t + 9));
                        }
                        if s.read || s.all_n > 0.0 {
                            mine.push((i, s));
                        }
                    }
                }
                if let Ok(mut sum) = sum.lock() {
                    for (i, s) in mine {
                        if let Some(x) = sum.get_mut(i) {
                            x.all_n += s.all_n;
                            x.all_usd += s.all_usd;
                            if s.read {
                                let (all_n, all_usd) = (x.all_n, x.all_usd);
                                *x = s;
                                x.all_n = all_n;
                                x.all_usd = all_usd;
                            }
                        }
                    }
                }
                if n % 50 == 0 {
                    eprintln!("coin {n} of {}", coins.len());
                }
            });
        }
    });
    let sum = sum
        .into_inner()
        .map_err(|_| anyhow::anyhow!("a thread died"))?;
    let mut text = String::from("coin\tt\tstored\tfall\tread\tafter\tafter_old");
    for f in FEATURES {
        let _ = write!(text, "\t{f}");
    }
    text.push('\n');
    for (m, s) in list.iter().zip(&sum) {
        let _ = write!(
            text,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            m.0,
            m.1,
            u8::from(m.2),
            u8::from(m.3),
            u8::from(s.read),
            s.after,
            s.after_old
        );
        for v in s.n.iter().chain(&s.usd).chain([&s.all_n, &s.all_usd]) {
            let _ = write!(text, "\t{v}");
        }
        text.push('\n');
    }
    std::fs::write(out, text)?;
    println!(
        "moments\t{}\tread {}",
        list.len(),
        sum.iter().filter(|s| s.read).count()
    );
    Ok(())
}

/// One line of `moments.tsv`.
struct Moment {
    coin: String,
    t: i64,
    stored: bool,
    read: bool,
    after: f64,
    after_old: f64,
    features: Vec<f64>,
}

fn read_moments(path: &str) -> Result<Vec<Moment>> {
    let text = std::fs::read_to_string(path).with_context(|| path.to_owned())?;
    text.lines()
        .skip(1)
        .map(|line| {
            let mut f = line.split('\t');
            let mut next = || f.next().context("a short line of moments");
            let (coin, t) = (next()?.to_owned(), next()?.parse()?);
            let stored = next()? == "1";
            let _fall = next()?;
            let read = next()? == "1";
            let (after, after_old) = (next()?.parse()?, next()?.parse()?);
            let features = FEATURES
                .iter()
                .map(|_| Ok(next()?.parse()?))
                .collect::<Result<Vec<f64>>>()?;
            Ok(Moment {
                coin,
                t,
                stored,
                read,
                after,
                after_old,
                features,
            })
        })
        .collect()
}

/// Ranks with ties at their mean.
fn ranks(v: &[f64]) -> Vec<f64> {
    let mut at: Vec<usize> = (0..v.len()).collect();
    let val = |i: usize| v.get(i).copied().unwrap_or(0.0);
    at.sort_by(|&a, &b| val(a).total_cmp(&val(b)));
    let mut out = vec![0.0; v.len()];
    let mut i = 0;
    while i < at.len() {
        let first = at.get(i).copied().map_or(0.0, val);
        let mut j = i;
        while at.get(j).is_some_and(|&k| val(k).total_cmp(&first).is_eq()) {
            j += 1;
        }
        let mean = f64_from_i64(i64::try_from(i + j - 1).unwrap_or(0)) / 2.0;
        for &k in at.iter().take(j).skip(i) {
            if let Some(x) = out.get_mut(k) {
                *x = mean;
            }
        }
        i = j;
    }
    out
}

fn correlation(a: &[f64], b: &[f64]) -> f64 {
    let n = f64_from_i64(i64::try_from(a.len()).unwrap_or(0)).max(1.0);
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        ab += (x - ma) * (y - mb);
        aa += (x - ma) * (x - ma);
        bb += (y - mb) * (y - mb);
    }
    ab / (aa * bb).sqrt().max(f64::MIN_POSITIVE)
}

/// The bounds of the thirds of a feature over February - July's stored sends.
fn bounds(all: &[Moment], feature: usize) -> (f64, f64) {
    let mut v: Vec<f64> = all
        .iter()
        .filter(|m| m.stored && m.read && span_of(m.t) == "feb-jul")
        .filter_map(|m| m.features.get(feature).copied())
        .collect();
    v.sort_by(f64::total_cmp);
    let at = |q: usize| {
        v.get(v.len().saturating_sub(1) * q / 3)
            .copied()
            .unwrap_or(0.0)
    };
    (at(1), at(2))
}

fn third(v: f64, (low, high): (f64, f64)) -> usize {
    usize::from(v > low) + usize::from(v > high)
}

/// The thirds of `crowd.txt` (the prints of [send, send + 10 ms)): up to 52, 53 - 213, over 213.
const OLD: (f64, f64) = (52.0, 213.0);

fn thirds(a: &[String]) -> Result<()> {
    let [path] = a else {
        bail!("usage: xcrowd thirds MOMENTS");
    };
    let all = read_moments(path)?;
    println!("span\tsends\tfeature\tlow\thigh\trank_after\trank_old\tshare_old_third\tquiet_is_quiet\tcrowded_is_crowded");
    for span in ["feb-jul", "oct-18dec", "other"] {
        let mine: Vec<&Moment> = all
            .iter()
            .filter(|m| m.stored && m.read && span_of(m.t) == span)
            .collect();
        let after = ranks(&mine.iter().map(|m| m.after).collect::<Vec<_>>());
        let old: Vec<f64> = mine.iter().map(|m| m.after_old).collect();
        let old_rank = ranks(&old);
        for (i, name) in FEATURES.iter().enumerate() {
            let v: Vec<f64> = mine
                .iter()
                .map(|m| m.features.get(i).copied().unwrap_or(0.0))
                .collect();
            let cut = bounds(&all, i);
            let r = ranks(&v);
            let (mut right, mut hits, mut said) = (0_u32, [0_u32; 3], [0_u32; 3]);
            for (x, y) in v.iter().zip(&old) {
                let (mine, theirs) = (third(*x, cut), third(*y, OLD));
                right += u32::from(mine == theirs);
                if let (Some(s), Some(h)) = (said.get_mut(mine), hits.get_mut(mine)) {
                    *s += 1;
                    *h += u32::from(mine == theirs);
                }
            }
            let share = |h: u32, n: u32| 100.0 * f64::from(h) / f64::from(n.max(1));
            let [q, _, c] = hits;
            let [qn, _, cn] = said;
            println!(
                "{span}\t{}\t{name}\t{}\t{}\t{:.3}\t{:.3}\t{:.1}\t{:.1}\t{:.1}",
                mine.len(),
                cut.0,
                cut.1,
                correlation(&r, &after),
                correlation(&r, &old_rank),
                share(right, u32::try_from(v.len()).unwrap_or(0)),
                share(q, qn),
                share(c, cn),
            );
        }
    }
    Ok(())
}

fn save(t: &Table, dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(t.file_name());
    std::fs::write(&path, zstd::encode_all(t.text().as_bytes(), 3)?)
        .with_context(|| path.display().to_string())
}

/// The third of the crowd at each moment.
struct Crowd(HashMap<(String, i64), usize>);

impl Crowd {
    fn new(path: &str, feature: &str) -> Result<Self> {
        let all = read_moments(path)?;
        let i = FEATURES
            .iter()
            .position(|f| *f == feature)
            .with_context(|| format!("no feature {feature}"))?;
        let cut = bounds(&all, i);
        println!("bounds\t{feature}\t{}\t{}", cut.0, cut.1);
        Ok(Crowd(
            all.into_iter()
                .filter(|m| m.read)
                .filter_map(|m| {
                    let v = m.features.get(i).copied()?;
                    Some(((m.coin, m.t), third(v, cut)))
                })
                .collect(),
        ))
    }

    fn at(&self, coin: &str, t: i64) -> Option<usize> {
        self.0.get(&(coin.to_owned(), t)).copied()
    }
}

/// A table under the 4 ms name (a row reads it by `road=4`) with the lots `keep` says.
fn cut(t: &Table, keep: impl Fn(&Lot) -> bool) -> Table {
    Table {
        ground: t.ground.clone(),
        first: t.first,
        days: t.days,
        flight: 4,
        lots: t
            .lots
            .iter()
            .filter(|l| l.stream == Stream::V4 && keep(l))
            .cloned()
            .collect(),
        books: t.books,
    }
}

fn split(a: &[String]) -> Result<()> {
    let [moments, feature, out, tables @ ..] = a else {
        bail!("usage: xcrowd split MOMENTS FEATURE OUT TABLES...");
    };
    let crowd = Crowd::new(moments, feature)?;
    let out = Path::new(out);
    // (range) -> the 4 ms and the 8 ms table
    let mut by: BTreeMap<String, [Option<Table>; 2]> = BTreeMap::new();
    for path in tables {
        let t = Table::read(Path::new(path))?;
        let slot = usize::from(t.flight == 8);
        ensure!(t.flight == 4 || t.flight == 8, "a 4 or 8 ms table");
        if let Some(x) = by.entry(t.ground.clone()).or_default().get_mut(slot) {
            *x = Some(t);
        }
    }
    for (ground, pair) in &by {
        let [Some(four), Some(eight)] = pair else {
            bail!("{ground}: both flights");
        };
        let mut unknown = 0;
        for l in four.lots.iter().chain(&eight.lots) {
            if l.stream == Stream::V4 && crowd.at(&l.coin, l.send).is_none() {
                unknown += 1;
            }
        }
        println!("unknown\t{ground}\t{unknown}");
        // (11,8) low: only the 8 ms lots that filled later than send + 11 ms
        let low = |l: &Lot| l.wait() > 3;
        let any = |_: &Lot| true;
        let third = |l: &Lot, k: usize| crowd.at(&l.coin, l.send) == Some(k);
        for (pair, table, filter) in [
            ("p44", four, &any as &dyn Fn(&Lot) -> bool),
            ("p88", eight, &any),
            ("p118", eight, &low),
        ] {
            save(&cut(table, filter), &out.join(pair).join("all"))?;
            for (k, name) in ["quiet", "middle", "crowded"].iter().enumerate() {
                save(
                    &cut(table, |l| filter(l) && third(l, k)),
                    &out.join(pair).join(name),
                )?;
            }
        }
        // the mixed rows: the thirds up to `quiet_to` at (4,4), the rest at (11,8), its low or its high bound
        for (name, quiet_to, bound) in [
            ("mix1_low", 0, &low as &dyn Fn(&Lot) -> bool),
            ("mix1_high", 0, &any),
            ("mix2_low", 1, &low),
            ("mix2_high", 1, &any),
        ] {
            let quick = |l: &Lot| crowd.at(&l.coin, l.send).is_some_and(|k| k <= quiet_to);
            let mut t = cut(four, quick);
            t.lots.extend(cut(eight, |l| bound(l) && !quick(l)).lots);
            save(&t, &out.join(name))?;
        }
    }
    Ok(())
}

fn sticks(a: &[String]) -> Result<()> {
    let [moments, feature, falls, out, dirs @ ..] = a else {
        bail!("usage: xcrowd sticks MOMENTS FEATURE FALLS OUT NAME=DIR...");
    };
    let crowd = Crowd::new(moments, feature)?;
    let out = Path::new(out);
    // the falls of a coin and side: (the 4 % print)
    let mut at: HashMap<(String, i8), Vec<i64>> = HashMap::new();
    let text = std::fs::read_to_string(falls).with_context(|| falls.clone())?;
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').take(4).collect();
        let [_, coin, sd, t] = f.as_slice() else {
            bail!("a short line of falls");
        };
        at.entry(((*coin).to_owned(), sd.parse()?))
            .or_default()
            .push(t.parse()?);
    }
    for v in at.values_mut() {
        v.sort_unstable();
    }
    // the fall a version 4 send answers, and the sticks version 4 sent on with a crowded send
    let fall_of = |coin: &str, sd: i8, send: i64| -> Option<i64> {
        let v = at.get(&(coin.to_owned(), sd))?;
        let k = v.partition_point(|&t| t <= send);
        v.get(k.checked_sub(1)?)
            .copied()
            .filter(|&t| send - t <= 60_000)
    };
    let mut tables: Vec<(String, Vec<Table>)> = Vec::new();
    for arg in dirs {
        let (name, dir) = arg.split_once('=').context("NAME=DIR")?;
        let mut v = Vec::new();
        for entry in std::fs::read_dir(dir).with_context(|| dir.to_owned())? {
            v.push(Table::read(&entry?.path())?);
        }
        tables.push((name.to_owned(), v));
    }
    // version 4's crowded sticks (`a`), from the sends of its own directories (names starting with V)
    let mut sent: BTreeSet<(String, i8, i64)> = BTreeSet::new();
    for (name, v) in &tables {
        if name.starts_with('V') {
            for l in v.iter().flat_map(|t| &t.lots) {
                if crowd.at(&l.coin, l.send) == Some(2) {
                    if let Some(t4) = fall_of(&l.coin, l.sd, l.send) {
                        sent.insert((l.coin.clone(), l.sd, t4));
                    }
                }
            }
        }
    }
    println!("sticks\ta\t{}", sent.len());
    for (name, v) in &tables {
        let own = name.starts_with('V');
        for t in v {
            // the fall of a lot: its send for H-649, the fall its send answers for version 4
            let stick = |l: &Lot| {
                if own {
                    fall_of(&l.coin, l.sd, l.send)
                } else {
                    Some(l.send)
                }
            };
            let a = cut(t, |l| {
                if own {
                    crowd.at(&l.coin, l.send) == Some(2)
                } else {
                    sent.contains(&(l.coin.clone(), l.sd, l.send))
                }
            });
            let b = cut(t, |l| {
                stick(l).is_some_and(|t4| crowd.at(&l.coin, t4) == Some(2))
            });
            save(&a, &out.join(format!("{name}-a")))?;
            save(&b, &out.join(format!("{name}-b")))?;
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.split_first() {
        Some((word, rest)) if word == "count" => count(rest),
        Some((word, rest)) if word == "thirds" => thirds(rest),
        Some((word, rest)) if word == "split" => split(rest),
        Some((word, rest)) if word == "sticks" => sticks(rest),
        _ => bail!("usage: xcrowd count|thirds|split|sticks ..."),
    }
}
