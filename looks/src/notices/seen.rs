//! TK-1127 / H-570, part 1 (`alpha-look notices-seen`): what the hour after the first jump of a notice gave, on the days already seen
//! (1 October - 18 December 2026). A look, not a word. The control: the same coins, the same hour of other days, a 1 % jump of one
//! second in place of the notice.

use super::speed::first_away;
use super::trade::{enter, path, trade, Outcome, Path, Prints, AT_MIN, BARS, HOUR, MIN, SEC};
use super::{columns, parse, read_notices, tape_days, utc, DROPPED};
use crate::nextwall::{DAY_MS, FIRST_DAY, LAST_DAY};
use crate::upbit::measure::{jump, own_jumps, spread, Tape};
use alpha::wickentry::tape::{tick_of, CoinTape};
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;

const STARTS: [i64; 4] = [5, 30, 60, 300];
/// the kinds of the thesis; the rest of the critic's list is shown, not counted in «thesis»
const THESIS: [&str; 6] = ["fut", "spot", "margin", "tag", "list", "swap"];
/// a print this close before the stamp: the contract trades
const TRADING_MS: i64 = 600 * SEC;
const FINE_STEP: f64 = 0.000_1;
const CONTROL_A_PAIR: usize = 50;

#[derive(clap::Args)]
pub struct Args {
    /// the critic's `events.tsv` (ms, coin, kind, way, label; no header)
    #[arg(long)]
    pub events: PathBuf,
    /// the announcements of the seen days
    #[arg(long, default_value = "/data/tk1127/notices/notices.jsonl")]
    pub notices: PathBuf,
    /// coin, from_ms, to_ms: new positions forbidden
    #[arg(long)]
    pub bans: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 4)]
    pub threads: usize,
}

#[derive(Clone)]
pub struct Post {
    pub stamp: i64,
    pub kind: String,
    /// contract (with USDT), and whether the critic's list had it
    pub coins: Vec<String>,
}

fn kind_of_list(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "delist_futures" => "fut",
        "delist_spot" => "spot",
        "delist_margin" => "margin",
        "tag" => "tag",
        "list_spot" => "list",
        _ => return None,
    })
}

/// The posts of the critic's list, and the tag, delisting and listing posts of the CMS list it does not hold.
fn posts(a: &Args, days: &BTreeMap<String, BTreeSet<i64>>) -> Result<(Vec<Post>, Vec<String>)> {
    let mut posts: BTreeMap<(i64, String), BTreeSet<String>> = BTreeMap::new();
    let text = std::fs::read_to_string(&a.events).context("events")?;
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let [ms, coin, kind, ..] = f.as_slice() else {
            continue;
        };
        if *kind == "bybit" {
            continue;
        }
        posts
            .entry((ms.parse()?, (*kind).to_string()))
            .or_default()
            .insert(format!("{coin}USDT"));
    }
    let stamps: BTreeSet<i64> = posts.keys().map(|k| k.0).collect();
    let universe = parse::Universe::new(days.keys().map(String::as_str));
    let mut none = Vec::new();
    for n in read_notices(&a.notices, &universe)? {
        let Some(kind) = kind_of_list(n.kind) else {
            continue;
        };
        if stamps.contains(&n.release) {
            continue;
        }
        let named = if n.in_title.is_empty() {
            &n.named
        } else {
            &n.in_title
        };
        let coins: BTreeSet<String> = named
            .iter()
            .filter(|c| c.ends_with("USDT"))
            .cloned()
            .collect();
        if coins.is_empty() {
            none.push(format!("{}\t{kind}\t{}", utc(n.release), n.title));
        } else {
            posts.insert((n.release, kind.to_string()), coins);
        }
    }
    let posts = posts
        .into_iter()
        .map(|((stamp, kind), coins)| Post {
            stamp,
            kind,
            coins: coins.into_iter().collect(),
        })
        .collect();
    Ok((posts, none))
}

/// The prints of `[a, b)` inside the period read.
fn prints(tape: &mut CoinTape, a: i64, b: i64) -> Prints {
    let a = a.max(FIRST_DAY * DAY_MS);
    let b = b.min((LAST_DAY + 1) * DAY_MS);
    if a >= b {
        return Prints::default();
    }
    let (s, _, bm) = tape.slice_usd_bm(a, b, a);
    Prints {
        t: s.t,
        p: s.pe8,
        bm,
    }
}

/// One start, one price rule.
#[derive(Clone, Copy)]
struct Shot {
    path: Path,
    bars: [(Outcome, f64); 4],
    /// our price over the last price before the hearing, in the way, %
    paid: f64,
    entry_t: i64,
}

fn shot(x: &Prints, h: i64, start: i64, long: bool, worst: bool) -> Option<Shot> {
    let end = (LAST_DAY + 1) * DAY_MS;
    if start + HOUR + 2 * SEC >= end {
        return None;
    }
    let e = enter(x, start, long, worst)?;
    let before = x.price_at(h - 1)?;
    let sg = if long { 1 } else { -1 };
    Some(Shot {
        path: path(x, e, long, start, end),
        bars: BARS.map(|b| trade(x, e, long, b)),
        paid: f64_from_i64(sg * (e.p - before)) / f64_from_i64(before) * 100.0,
        entry_t: e.t,
    })
}

#[derive(Clone)]
struct Pair {
    post: i64,
    kind: String,
    coin: String,
    /// why it fell out
    out: Option<&'static str>,
    h: i64,
    jump: f64,
    long: bool,
    step: f64,
    /// per start: worst price, first print
    shots: [[Option<Shot>; 2]; 4],
    /// other days: per start, worst price and first print
    other: [[Vec<Shot>; 2]; 4],
}

fn blank(post: &Post, coin: &str) -> Pair {
    Pair {
        post: post.stamp,
        kind: post.kind.clone(),
        coin: coin.to_string(),
        out: None,
        h: 0,
        jump: 0.0,
        long: true,
        step: 0.0,
        shots: Default::default(),
        other: Default::default(),
    }
}

/// The prints around one stamp: enough for the last start and its 4 hours.
fn around(tape: &mut CoinTape, stamp: i64) -> Prints {
    prints(tape, stamp - TRADING_MS, stamp + 4 * HOUR + 10 * MIN)
}

/// The dealt times of one coin: per other day, the first 1 % jump of one second within half an hour of the stamp's clock time.
fn dealt(
    tape: &mut CoinTape,
    stamp: i64,
    days: &BTreeSet<i64>,
    busy: &BTreeSet<i64>,
) -> Vec<(i64, bool)> {
    let clock = stamp.rem_euclid(DAY_MS);
    let day0 = stamp.div_euclid(DAY_MS);
    let mut found = Vec::new();
    for &d in days.iter().filter(|&&d| d != day0 && !busy.contains(&d)) {
        let (from, to) = (d * DAY_MS + clock - 30 * MIN, d * DAY_MS + clock + 30 * MIN);
        let x = prints(tape, from - 60 * SEC, to);
        let view = Tape { t: &x.t, p: &x.p };
        let first = [true, false]
            .iter()
            .filter_map(|&up| {
                let mut at = Vec::new();
                own_jumps(&view, from, 1.0, up, &[], &mut at);
                at.first().map(|&t| (t, up))
            })
            .min();
        found.extend(first);
    }
    let times: Vec<i64> = found.iter().map(|f| f.0).collect();
    let keep: BTreeSet<i64> = spread(&times, CONTROL_A_PAIR).into_iter().collect();
    found.retain(|f| keep.contains(&f.0));
    found
}

/// One post: the hearing by any of its coins, then every coin.
fn read_post(
    post: &Post,
    days: &BTreeMap<String, BTreeSet<i64>>,
    busy: &BTreeMap<String, BTreeSet<i64>>,
    root: &std::path::Path,
) -> Vec<Pair> {
    let mut pairs: Vec<Pair> = post.coins.iter().map(|c| blank(post, c)).collect();
    let mut loaded = Vec::new();
    let mut hearing: Option<i64> = None;
    for pair in &mut pairs {
        let mut tape = CoinTape::with_last_day(root, &pair.coin, LAST_DAY);
        let x = around(&mut tape, post.stamp);
        let at_stamp = x.lower(post.stamp).checked_sub(1).and_then(|k| x.get(k));
        pair.out = if pair.coin == DROPPED {
            Some("LYNUSDT (dropped by rule)")
        } else if !days.contains_key(&pair.coin) {
            Some("no contract on the tape")
        } else {
            match at_stamp {
                Some((t, p, _)) if post.stamp - t <= TRADING_MS => {
                    let day = post.stamp.div_euclid(DAY_MS) * DAY_MS;
                    let whole = prints(&mut tape, day, day + DAY_MS);
                    pair.step = tick_of(&whole.p) / (f64_from_i64(p) / 1e8);
                    None
                }
                _ => Some("contract not trading at the stamp"),
            }
        };
        if pair.out.is_none() {
            let h = first_away(&x.t, &x.p, post.stamp, post.stamp + 60 * SEC, 1);
            hearing = match (hearing, h) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
        }
        loaded.push((tape, x));
    }
    for (pair, (tape, x)) in pairs.iter_mut().zip(&mut loaded) {
        if pair.out.is_some() {
            continue;
        }
        let Some(h) = hearing else {
            pair.out = Some("no 1 % in 60 s on any coin of the post");
            continue;
        };
        pair.h = h - post.stamp;
        let j = jump(&Tape { t: &x.t, p: &x.p }, h);
        match j {
            Some(j) if j.pct.abs() > 0.0 => {
                pair.jump = j.pct;
                pair.long = j.pct > 0.0;
            }
            _ => {
                pair.out = Some("no jump of its own in the first second");
                continue;
            }
        }
        for (i, sec) in STARTS.iter().enumerate() {
            let start = h + sec * SEC;
            for (w, worst) in [true, false].into_iter().enumerate() {
                if let Some(slot) = pair.shots.get_mut(i).and_then(|s| s.get_mut(w)) {
                    *slot = shot(x, h, start, pair.long, worst);
                }
            }
        }
        let none = BTreeSet::new();
        let coin_days = days.get(&pair.coin).unwrap_or(&none);
        let coin_busy = busy.get(&pair.coin).unwrap_or(&none);
        for (at, up) in dealt(tape, post.stamp, coin_days, coin_busy) {
            let y = prints(tape, at - TRADING_MS, at + 4 * HOUR + 10 * MIN);
            for (i, sec) in STARTS.iter().enumerate() {
                for (w, worst) in [true, false].into_iter().enumerate() {
                    let got = shot(&y, at, at + sec * SEC, up, worst);
                    if let (Some(got), Some(v)) =
                        (got, pair.other.get_mut(i).and_then(|s| s.get_mut(w)))
                    {
                        v.push(got);
                    }
                }
            }
        }
    }
    pairs
}

/// Was a new position forbidden at `t`.
fn banned(bans: &[(String, i64, i64)], coin: &str, t: i64) -> bool {
    bans.iter()
        .any(|(c, from, to)| c == coin && t >= *from && t < *to)
}

fn mean(v: &[f64]) -> Option<f64> {
    (!v.is_empty()).then(|| v.iter().sum::<f64>() / f64_from_usize(v.len()))
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let m = v.len() / 2;
    if v.len() % 2 == 1 {
        v.get(m).copied()
    } else {
        Some((v.get(m.checked_sub(1)?)? + v.get(m)?) / 2.0)
    }
}

fn f2(x: Option<f64>) -> String {
    x.map_or_else(|| "-".into(), |x| format!("{x:+.2}"))
}

/// The mean without the one furthest from zero, the one a result leans on most.
pub fn without_largest(v: &[f64]) -> Option<f64> {
    let top = v
        .iter()
        .copied()
        .max_by(|a, b| a.abs().total_cmp(&b.abs()))?;
    (v.len() > 1).then(|| (v.iter().sum::<f64>() - top) / f64_from_usize(v.len() - 1))
}

/// The groups a pair stands in (by what is known at the entry).
fn groups(p: &Pair) -> Vec<String> {
    let thesis = THESIS.contains(&p.kind.as_str());
    let mut g = vec![p.kind.clone()];
    if thesis {
        g.push("thesis".into());
        g.push(if p.long { "thesis rise" } else { "thesis fall" }.into());
        g.push(
            if p.step < FINE_STEP {
                "thesis step under 0.01 %"
            } else {
                "thesis step 0.01 % and more"
            }
            .into(),
        );
    } else {
        g.push("not of the thesis".into());
    }
    g
}

/// Per group: (post, shot) of the pairs that could be entered (`open`), or of those that could not.
fn set<'a>(
    pairs: &'a [Pair],
    bans: &[(String, i64, i64)],
    start: usize,
    rule: usize,
) -> BTreeMap<String, Vec<(i64, &'a Pair, Shot)>> {
    let mut out: BTreeMap<String, Vec<(i64, &Pair, Shot)>> = BTreeMap::new();
    for p in pairs.iter().filter(|p| p.out.is_none()) {
        let Some(s) = p
            .shots
            .get(start)
            .and_then(|s| s.get(rule))
            .copied()
            .flatten()
        else {
            continue;
        };
        if banned(bans, &p.coin, s.entry_t) {
            out.entry("cannot be entered".into())
                .or_default()
                .push((p.post, p, s));
            continue;
        }
        for g in groups(p) {
            out.entry(g).or_default().push((p.post, p, s));
        }
    }
    out
}

fn by_post(v: &[(i64, f64)]) -> Vec<f64> {
    let mut m: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
    for &(post, x) in v {
        m.entry(post).or_default().push(x);
    }
    m.values().filter_map(|v| mean(v)).collect()
}

const RULES: [&str; 2] = ["worst", "first"];

fn tables(pairs: &[Pair], bans: &[(String, i64, i64)]) -> (String, String, String, usize) {
    let mut bars = String::from("price\tgroup\tstart_s\tbar\tpairs\tfor\tagainst\tneither\tmean_pct\tposts\tmean_by_post\tposts_plus\tmean_without_largest_pair\tmean_without_largest_post\n");
    let mut ways = String::from("price\tgroup\tstart_s\tpairs\tposts\tpaid_median\tway1\tway5\tway15\tway30\tway60\tway240\tway60_median\tfor60_median\tagainst60_median\tpairs_for_beyond_against\tpairs_way60_plus\tway60_by_post\tposts_way60_plus\tway60_without_largest_pair\tway60_without_largest_post\n");
    let mut control = String::from("price\tgroup\tstart_s\tbar\tpairs_with_control\tmoments\tfor\tagainst\tneither\tmean_pct\tmean_by_pair\tway60_by_pair\n");
    let mut cells = 0;
    for (rule, price) in RULES.iter().enumerate() {
        for (i, start) in STARTS.iter().enumerate() {
            for (group, v) in set(pairs, bans, i, rule) {
                let posts: BTreeSet<i64> = v.iter().map(|x| x.0).collect();
                for (b, &(up, down)) in BARS.iter().enumerate() {
                    let got: Vec<(i64, Outcome, f64)> = v
                        .iter()
                        .filter_map(|&(post, _, s)| s.bars.get(b).map(|&(o, x)| (post, o, x)))
                        .collect();
                    let count = |o: Outcome| got.iter().filter(|x| x.1 == o).count();
                    let all: Vec<f64> = got.iter().map(|x| x.2).collect();
                    let keyed: Vec<(i64, f64)> = got.iter().map(|x| (x.0, x.2)).collect();
                    let per = by_post(&keyed);
                    cells += 1;
                    let _ = writeln!(
                        bars,
                        "{price}\t{group}\t{start}\t{}/{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        f64_from_i64(up) / 10.0,
                        f64_from_i64(down) / 10.0,
                        got.len(),
                        count(Outcome::For),
                        count(Outcome::Against),
                        count(Outcome::Neither),
                        f2(mean(&all)),
                        per.len(),
                        f2(mean(&per)),
                        per.iter().filter(|x| **x > 0.0).count(),
                        f2(without_largest(&all)),
                        f2(without_largest(&per)),
                    );
                    let others: Vec<Vec<(Outcome, f64)>> = v
                        .iter()
                        .map(|&(_, p, _)| {
                            p.other
                                .get(i)
                                .and_then(|s| s.get(rule))
                                .map(|v| v.iter().filter_map(|s| s.bars.get(b).copied()).collect())
                                .unwrap_or_default()
                        })
                        .filter(|v: &Vec<(Outcome, f64)>| !v.is_empty())
                        .collect();
                    let flat: Vec<(Outcome, f64)> = others.iter().flatten().copied().collect();
                    let n = |o: Outcome| flat.iter().filter(|x| x.0 == o).count();
                    let by_pair: Vec<f64> = others
                        .iter()
                        .filter_map(|v| mean(&v.iter().map(|x| x.1).collect::<Vec<_>>()))
                        .collect();
                    let way60: Vec<f64> = v
                        .iter()
                        .filter_map(|&(_, p, _)| {
                            let o = p.other.get(i)?.get(rule)?;
                            mean(
                                &o.iter()
                                    .filter_map(|s| s.path.at.get(4).copied().flatten())
                                    .collect::<Vec<_>>(),
                            )
                        })
                        .collect();
                    let _ = writeln!(
                        control,
                        "{price}\t{group}\t{start}\t{}/{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        f64_from_i64(up) / 10.0,
                        f64_from_i64(down) / 10.0,
                        others.len(),
                        flat.len(),
                        n(Outcome::For),
                        n(Outcome::Against),
                        n(Outcome::Neither),
                        f2(mean(&flat.iter().map(|x| x.1).collect::<Vec<_>>())),
                        f2(mean(&by_pair)),
                        f2(mean(&way60)),
                    );
                }
                let at = |k: usize| -> Vec<f64> {
                    v.iter()
                        .filter_map(|x| x.2.path.at.get(k).copied().flatten())
                        .collect()
                };
                let means: Vec<String> = (0..AT_MIN.len()).map(|k| f2(mean(&at(k)))).collect();
                let hour: Vec<(i64, f64)> = v
                    .iter()
                    .filter_map(|x| Some((x.0, x.2.path.at.get(4).copied().flatten()?)))
                    .collect();
                let per = by_post(&hour);
                cells += 1;
                let _ = writeln!(
                    ways,
                    "{price}\t{group}\t{start}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    v.len(),
                    posts.len(),
                    f2(median(v.iter().map(|x| x.2.paid).collect())),
                    means.join("\t"),
                    f2(median(at(4))),
                    f2(median(v.iter().map(|x| x.2.path.far).collect())),
                    f2(median(v.iter().map(|x| x.2.path.back).collect())),
                    v.iter().filter(|x| x.2.path.far > -x.2.path.back).count(),
                    hour.iter().filter(|x| x.1 > 0.0).count(),
                    f2(mean(&per)),
                    per.iter().filter(|x| **x > 0.0).count(),
                    f2(without_largest(&at(4))),
                    f2(without_largest(&per)),
                );
            }
        }
    }
    (bars, ways, control, cells)
}

fn per_pair(pairs: &[Pair], bans: &[(String, i64, i64)]) -> String {
    let mut out = String::from("post_utc\tpost_ms\tkind\tcoin\tstatus\th_ms\tjump_pct\tway\tstep_pct\tprice\tstart_s\tentered\tpaid_pct\tway1\tway5\tway15\tway30\tway60\tway240\tfor60\tagainst60\tb3/1.5\tb5/5\tb10/5\tb10/10\n");
    for p in pairs {
        let head = format!(
            "{}\t{}\t{}\t{}",
            utc(p.post),
            p.post,
            p.kind,
            p.coin.trim_end_matches("USDT")
        );
        if let Some(why) = p.out {
            let _ = writeln!(out, "{head}\t{why}");
            continue;
        }
        let mid = format!(
            "ok\t{}\t{:+.2}\t{}\t{:.4}",
            p.h,
            p.jump,
            if p.long { "up" } else { "down" },
            p.step * 100.0
        );
        for (rule, price) in RULES.iter().enumerate() {
            for (i, start) in STARTS.iter().enumerate() {
                let Some(s) = p.shots.get(i).and_then(|s| s.get(rule)).copied().flatten() else {
                    let _ = writeln!(out, "{head}\t{mid}\t{price}\t{start}\tno print of our side within the hour, or past the days read");
                    continue;
                };
                let entered = if banned(bans, &p.coin, s.entry_t) {
                    "cannot be entered"
                } else {
                    "yes"
                };
                let ways: Vec<String> = s.path.at.iter().map(|x| f2(*x)).collect();
                let bars: Vec<String> = s
                    .bars
                    .iter()
                    .map(|(o, x)| format!("{}:{x:+.2}", o.letter()))
                    .collect();
                let _ = writeln!(
                    out,
                    "{head}\t{mid}\t{price}\t{start}\t{entered}\t{:+.2}\t{}\t{:+.2}\t{:+.2}\t{}",
                    s.paid,
                    ways.join("\t"),
                    s.path.far,
                    s.path.back,
                    bars.join("\t")
                );
            }
        }
    }
    out
}

pub fn run(a: &Args) -> Result<String> {
    let days = tape_days(&a.tape)?;
    let (posts, no_coin) = posts(a, &days)?;
    let bans: Vec<(String, i64, i64)> = columns(&a.bans, &["coin", "from_ms", "to_ms"])?
        .into_iter()
        .filter_map(|r| {
            let [c, f, t] = r.as_slice() else { return None };
            Some((format!("{c}USDT"), f.parse().ok()?, t.parse().ok()?))
        })
        .collect();
    let mut busy: BTreeMap<String, BTreeSet<i64>> = BTreeMap::new();
    for p in &posts {
        for c in &p.coins {
            busy.entry(c.clone())
                .or_default()
                .insert(p.stamp.div_euclid(DAY_MS));
        }
    }
    let universe = parse::Universe::new(days.keys().map(String::as_str));
    for n in read_notices(&a.notices, &universe)? {
        for c in &n.in_title {
            busy.entry(c.clone())
                .or_default()
                .insert(n.release.div_euclid(DAY_MS));
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done: Vec<Vec<(usize, Vec<Pair>)>> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..a.threads.max(1))
            .map(|_| {
                let (posts, days, busy, next, root) = (&posts, &days, &busy, &next, &a.tape);
                scope.spawn(move || {
                    let mut out = Vec::new();
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(post) = posts.get(k) else { break };
                        out.push((k, read_post(post, days, busy, root)));
                    }
                    out
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|h| h.join().unwrap_or_default())
            .collect()
    });
    let mut done: Vec<(usize, Vec<Pair>)> = done.into_iter().flatten().collect();
    anyhow::ensure!(done.len() == posts.len(), "a reading thread died");
    done.sort_by_key(|x| x.0);
    let pairs: Vec<Pair> = done.into_iter().flat_map(|x| x.1).collect();
    std::fs::create_dir_all(&a.out)?;
    let (bars, ways, control, cells) = tables(&pairs, &bans);
    let save = |name: &str, text: &str| std::fs::write(a.out.join(name), text);
    save("pairs.tsv", &per_pair(&pairs, &bans))?;
    save("bars.tsv", &bars)?;
    save("ways.tsv", &ways)?;
    save("control.tsv", &control)?;
    let ok = pairs.iter().filter(|p| p.out.is_none()).count();
    let mut fell: BTreeMap<&str, usize> = BTreeMap::new();
    for why in pairs.iter().filter_map(|p| p.out) {
        *fell.entry(why).or_default() += 1;
    }
    let report = format!(
        "posts {}, pairs {}, read {ok}, fell out {fell:?}; cells read {cells}; posts of the CMS list with no contract: {}\n{}\n",
        posts.len(),
        pairs.len(),
        no_coin.len(),
        no_coin.join("\n")
    );
    save("run.txt", &report)?;
    Ok(report)
}
