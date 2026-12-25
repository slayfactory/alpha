//! TK-1127 / H-575 (`alpha-look notices-delist`; page `kb/task/TK-1127/futures-delist-draft.md`, pre-registered PS-1572): the short
//! at h + 30 s of a contract Binance takes off, stop 5 %, target 10 %, 60 minutes; the post is the bet. Stages: the files wanted, the
//! gate on the seen post of 1 October, the blind counts (nothing after h + 30 s but the time of a print), the word with its rows.
//! Public daily files, unzipped beside each other by `tools/p42/tk1127/delist_fetch.py`.

use super::speed::first_away;
use super::trade::{enter, path, trade_until, Outcome, Prints, HOUR, MIN, SEC};
use super::{columns, utc};
use crate::nextwall::DAY_MS;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const START: i64 = 30 * SEC;
/// no bid-side print this long after the start: the pair is left out
const ENTRY_WAIT: i64 = 60 * SEC;
const HEAR: i64 = 60 * SEC;
const WEEK: i64 = 7 * DAY_MS;
/// (target, stop) in per mille of our price: the page's, then the rows
const MAIN: (i64, i64) = (100, 50);
const NO_TARGET: i64 = 100_000;
const BARS: [(&str, (i64, i64)); 5] = [
    ("stop 5, target 10 (the page)", MAIN),
    ("stop 5, target 5", (50, 50)),
    ("stop 5, target 7.5", (75, 50)),
    ("stop 10, target 10", (100, 100)),
    ("stop 5, no target", (NO_TARGET, 50)),
];
const INDICES: [&str; 3] = ["BLUEBIRD", "FOOTBALL", "DEFI"];
/// the settlement is this close after the stamp: no full hour, a row of its own
const SHORT_HOUR: i64 = 62 * MIN;
const SLIP: f64 = 0.3;
/// 2025-02-01: the posts before it are the clean part (never in our store)
const CLEAN_END: i64 = 1_738_368_000_000;
const GATE_STAMP: i64 = 1_790_822_713_435;
const GATE: [(&str, f64); 3] = [("1000000BOB", -5.12), ("PROMPT", 9.90), ("PUMPBTC", -6.56)];

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Stage {
    Want,
    Gate,
    Blind,
    Word,
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub stage: Stage,
    /// `past-past.tsv` of H-570
    #[arg(long)]
    pub past: PathBuf,
    /// where the unzipped daily files lie
    #[arg(long)]
    pub files: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
}

#[derive(Clone)]
struct Coin {
    name: String,
    settle: i64,
    spot_before: bool,
}

#[derive(Clone)]
struct Post {
    stamp: i64,
    coins: Vec<Coin>,
}

impl Post {
    fn short_hour(&self) -> bool {
        self.coins
            .iter()
            .any(|c| c.settle - self.stamp < SHORT_HOUR)
    }
}

fn parse_utc(s: &str) -> Option<i64> {
    chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S%.f")
        .ok()
        .map(|t| t.and_utc().timestamp_millis())
}

/// The futures posts of 2024 - 2025 with their contracts that could be entered.
fn posts(path: &Path) -> Result<Vec<Post>> {
    let rows = columns(
        path,
        &[
            "release_ms",
            "kind",
            "coin",
            "settle_utc",
            "contract_24h",
            "open_at_entry",
        ],
    )?;
    let mut spot: HashMap<String, i64> = HashMap::new();
    for r in &rows {
        let [stamp, kind, coin, ..] = r.as_slice() else {
            continue;
        };
        if kind == "spot" {
            let t: i64 = stamp.parse()?;
            let e = spot.entry(coin.clone()).or_insert(t);
            *e = (*e).min(t);
        }
    }
    let mut out: BTreeMap<i64, Vec<Coin>> = BTreeMap::new();
    for r in &rows {
        let [stamp, kind, coin, settle, contract, open] = r.as_slice() else {
            continue;
        };
        if kind != "fut" || contract != "yes" || open != "yes" {
            continue;
        }
        let stamp: i64 = stamp.parse()?;
        out.entry(stamp).or_default().push(Coin {
            name: coin.clone(),
            settle: parse_utc(settle).with_context(|| format!("settlement {coin} {settle}"))?,
            spot_before: spot.get(coin).is_some_and(|&t| t < stamp),
        });
    }
    Ok(out
        .into_iter()
        .map(|(stamp, coins)| Post { stamp, coins })
        .collect())
}

fn gate_post() -> Post {
    Post {
        stamp: GATE_STAMP,
        coins: GATE
            .iter()
            .map(|(c, _)| Coin {
                name: (*c).to_string(),
                settle: i64::MAX,
                spot_before: false,
            })
            .collect(),
    }
}

fn date(ms: i64) -> String {
    utc(ms).chars().take(10).collect()
}

/// The days whose files hold `[stamp - 70 min, stamp + 80 min]`.
fn days_of(stamp: i64) -> Vec<String> {
    let set: BTreeSet<String> = [date(stamp - 70 * MIN), date(stamp + 80 * MIN)].into();
    set.into_iter().collect()
}

/// The public paths a post needs: prints of its day and of a week earlier, BTC's minutes, the funding of the months.
fn wanted(posts: &[Post]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for p in posts {
        for at in [p.stamp, p.stamp - WEEK] {
            for d in days_of(at) {
                out.insert(format!(
                    "data/futures/um/daily/klines/BTCUSDT/1m/BTCUSDT-1m-{d}.zip"
                ));
                for c in &p.coins {
                    let s = format!("{}USDT", c.name);
                    out.insert(format!(
                        "data/futures/um/daily/aggTrades/{s}/{s}-aggTrades-{d}.zip"
                    ));
                    let m: String = d.chars().take(7).collect();
                    out.insert(format!(
                        "data/futures/um/monthly/fundingRate/{s}/{s}-fundingRate-{m}.zip"
                    ));
                }
            }
        }
    }
    out
}

/// A price of the file, x 1e8, without a float in between.
pub fn e8(s: &str) -> Option<i64> {
    let (whole, part) = s.split_once('.').unwrap_or((s, ""));
    let mut frac = 0i64;
    let mut digits = part.chars();
    for _ in 0..8 {
        frac = frac * 10 + i64::from(digits.next().and_then(|c| c.to_digit(10)).unwrap_or(0));
    }
    Some(whole.parse::<i64>().ok()? * 100_000_000 + frac)
}

struct Files<'a> {
    dir: &'a Path,
    /// symbol and day -> its prints
    days: HashMap<(String, String), Prints>,
}

impl Files<'_> {
    fn name(path: &str) -> String {
        path.rsplit('/')
            .next()
            .unwrap_or(path)
            .replace(".zip", ".csv")
    }

    fn day(&mut self, sym: &str, day: &str) -> Result<&Prints> {
        let key = (sym.to_string(), day.to_string());
        if !self.days.contains_key(&key) {
            let file = self.dir.join(format!("{sym}-aggTrades-{day}.csv"));
            let text =
                std::fs::read_to_string(&file).with_context(|| file.display().to_string())?;
            let mut x = Prints::default();
            for line in text.lines() {
                let f: Vec<&str> = line.split(',').collect();
                let [_, price, _, _, _, t, bm, ..] = f.as_slice() else {
                    anyhow::bail!("{}: a short line", file.display());
                };
                let (Some(p), Ok(t)) = (e8(price), t.parse::<i64>()) else {
                    continue; // the header
                };
                x.t.push(t);
                x.p.push(p);
                x.bm.push(bm.eq_ignore_ascii_case("true"));
            }
            anyhow::ensure!(!x.t.is_empty(), "{}: no print", file.display());
            self.days.insert(key.clone(), x);
        }
        self.days.get(&key).context("just read")
    }

    /// The prints of `[a, b)`.
    fn span(&mut self, coin: &str, stamp: i64, a: i64, b: i64) -> Result<Prints> {
        let sym = format!("{coin}USDT");
        let mut out = Prints::default();
        for d in days_of(stamp) {
            let x = self.day(&sym, &d)?;
            let (i, j) = (x.lower(a), x.lower(b));
            out.t.extend_from_slice(x.t.get(i..j).unwrap_or_default());
            out.p.extend_from_slice(x.p.get(i..j).unwrap_or_default());
            out.bm.extend_from_slice(x.bm.get(i..j).unwrap_or_default());
        }
        Ok(out)
    }

    /// (time, rate) of the funding moments of the months around `stamp`; a month without a file has none known.
    fn funding(&self, coin: &str, stamp: i64) -> Result<Vec<(i64, f64)>> {
        let mut out = Vec::new();
        let months: BTreeSet<String> = days_of(stamp)
            .iter()
            .map(|d| d.chars().take(7).collect())
            .collect();
        for m in months {
            let file = self.dir.join(format!("{coin}USDT-fundingRate-{m}.csv"));
            let text =
                std::fs::read_to_string(&file).with_context(|| file.display().to_string())?;
            for line in text.lines().skip(1) {
                let f: Vec<&str> = line.split(',').collect();
                let [t, _, rate, ..] = f.as_slice() else {
                    continue;
                };
                out.push((t.parse()?, rate.parse()?));
            }
        }
        Ok(out)
    }

    /// BTC's close of the minute that holds `at`.
    fn btc(&self, at: i64) -> Result<f64> {
        let file = self.dir.join(format!("BTCUSDT-1m-{}.csv", date(at)));
        let text = std::fs::read_to_string(&file).with_context(|| file.display().to_string())?;
        let minute = at - at.rem_euclid(MIN);
        text.lines()
            .find_map(|l| {
                let f: Vec<&str> = l.split(',').collect();
                let [t, _, _, _, close, ..] = f.as_slice() else {
                    return None;
                };
                (t.parse::<i64>().ok()? == minute).then(|| close.parse::<f64>().ok())?
            })
            .with_context(|| format!("no BTC minute {}", utc(at)))
    }
}

/// The hearing of a post: the first print 1 % away from the last one before the stamp, any coin, and its way (`true`: down).
fn hear(files: &mut Files, p: &Post) -> Result<Option<(i64, bool)>> {
    let mut best: Option<(i64, bool)> = None;
    for c in &p.coins {
        let x = files.span(&c.name, p.stamp, p.stamp - 70 * MIN, p.stamp + HEAR)?;
        let Some(h) = first_away(&x.t, &x.p, p.stamp, p.stamp + HEAR, 1) else {
            continue;
        };
        let before = x
            .price_at(p.stamp - 1)
            .context("no price before the stamp")?;
        let at = x.lower(h);
        let down =
            x.t.iter()
                .zip(&x.p)
                .skip(at)
                .take_while(|(t, _)| **t == h)
                .find(|(_, q)| (**q - before).abs() * 100 >= before)
                .context("the print of h")?
                .1
                < &before;
        if best.is_none_or(|b| h < b.0) {
            best = Some((h, down));
        }
    }
    Ok(best)
}

/// One pair's short from `start`.
#[derive(Clone, Copy)]
struct Shot {
    /// % after fees and funding
    pct: f64,
    funding: f64,
    outcome: Outcome,
    way: [Option<f64>; 3],
    far: f64,
    back: f64,
    /// BTC from the entry to 60 min later, %
    btc: f64,
}

fn shoot(
    files: &mut Files,
    c: &Coin,
    stamp: i64,
    start: i64,
    bars: (i64, i64),
) -> Result<Option<Shot>> {
    let x = files.span(&c.name, stamp, stamp - 70 * MIN, stamp + 80 * MIN)?;
    let Some(e) = enter(&x, start, false, true) else {
        return Ok(None);
    };
    let first = enter(&x, start, false, false).context("the first print")?;
    if first.t > start + ENTRY_WAIT {
        return Ok(None);
    }
    let end = (e.t + HOUR).min(c.settle.saturating_sub(MIN));
    let (outcome, pct, out_t) = trade_until(&x, e, false, bars, end);
    // a short is paid a positive rate and pays a negative one
    let funding: f64 = files
        .funding(&c.name, stamp)?
        .iter()
        .filter(|(t, _)| *t > e.t && *t <= out_t)
        .map(|(_, r)| r * 100.0)
        .sum();
    let seen = path(&x, e, false, start, stamp + 80 * MIN);
    let at = |k: usize| seen.at.get(k).copied().flatten();
    let btc = (files.btc(e.t + HOUR)? / files.btc(e.t)? - 1.0) * 100.0;
    Ok(Some(Shot {
        pct: pct + funding,
        funding,
        outcome,
        way: [at(1), at(2), at(4)],
        far: seen.far,
        back: seen.back,
        btc,
    }))
}

fn mean(v: &[f64]) -> Option<f64> {
    (!v.is_empty()).then(|| v.iter().sum::<f64>() / f64_from_usize(v.len()))
}

fn f2(x: Option<f64>) -> String {
    x.map_or_else(|| "-".into(), |x| format!("{x:+.2}"))
}

/// One-sided 5 % of Student's t at `n - 1` degrees of freedom, `n` posts from 15 to 23.
pub fn t_bar(n: usize) -> Option<f64> {
    [
        1.761, 1.753, 1.746, 1.740, 1.734, 1.729, 1.725, 1.721, 1.717,
    ]
    .get(n.checked_sub(15)?)
    .copied()
}

/// The page's word over the posts' % (PS-1572).
pub fn word(posts: &[f64]) -> String {
    let n = posts.len();
    let (Some(bar), Some(m)) = (t_bar(n), mean(posts)) else {
        return format!("no word: {n} posts with a trade, under 15");
    };
    let sd = (posts.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / f64_from_usize(n - 1)).sqrt();
    let t = m / (sd / f64_from_usize(n).sqrt());
    let best = posts.iter().copied().fold(f64::MIN, f64::max);
    let rest = posts.iter().sum::<f64>() - best;
    let said = if t > bar && rest > 0.0 {
        "goes on"
    } else {
        "not shown"
    };
    format!("{said}: {n} posts, mean {m:+.3} % a post, spread {sd:.3}, t {t:+.3} against {bar}, sum without the best post {rest:+.2}")
}

/// The numbers of one set of trades: `(stamp, coin, % )`.
fn summary(name: &str, v: &[(i64, String, f64)]) -> String {
    let mut posts: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
    for (s, _, x) in v {
        posts.entry(*s).or_default().push(*x);
    }
    let by_post: Vec<f64> = posts.values().filter_map(|v| mean(v)).collect();
    let pairs: Vec<f64> = v.iter().map(|x| x.2).collect();
    let gains: f64 = by_post.iter().filter(|x| **x > 0.0).sum();
    let losses: f64 = -by_post.iter().filter(|x| **x < 0.0).sum::<f64>();
    let (mut sum, mut top, mut deep) = (0.0_f64, 0.0_f64, 0.0_f64);
    for x in &by_post {
        sum += x;
        top = top.max(sum);
        deep = deep.min(sum - top);
    }
    let without = |drop: Option<usize>| {
        let rest: Vec<f64> = by_post
            .iter()
            .enumerate()
            .filter(|(i, _)| Some(*i) != drop)
            .map(|(_, x)| *x)
            .collect();
        mean(&rest)
    };
    let largest = (0..by_post.len()).max_by(|&a, &b| {
        let of = |i: usize| by_post.get(i).map_or(0.0, |x| x.abs());
        of(a).total_cmp(&of(b))
    });
    let coin = v
        .iter()
        .max_by(|a, b| a.2.abs().total_cmp(&b.2.abs()))
        .map(|x| x.1.clone());
    let rest_coin: Vec<(i64, f64)> = v
        .iter()
        .filter(|x| Some(&x.1) != coin.as_ref())
        .map(|x| (x.0, x.2))
        .collect();
    let mut left: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
    for (s, x) in rest_coin {
        left.entry(s).or_default().push(x);
    }
    let no_coin: Vec<f64> = left.values().filter_map(|v| mean(v)).collect();
    let won = |v: &[f64]| {
        (!v.is_empty()).then(|| {
            100.0 * f64_from_usize(v.iter().filter(|x| **x > 0.0).count()) / f64_from_usize(v.len())
        })
    };
    format!(
        "{name}\t{}\t{}\t{}\t{}\t{:+.2}\t{}\t{}\t{}\t{}\t{}\t{}\t{:+.2}\t{}\t{}\t{}\n",
        by_post.len(),
        v.len(),
        f2(mean(&by_post)),
        f2(mean(&pairs)),
        by_post.iter().sum::<f64>(),
        by_post.iter().filter(|x| **x > 0.0).count(),
        won(&by_post).map_or_else(|| "-".into(), |x| format!("{x:.0}")),
        won(&pairs).map_or_else(|| "-".into(), |x| format!("{x:.0}")),
        if losses > 0.0 {
            format!("{:.2}", gains / losses)
        } else {
            "-".into()
        },
        f2(by_post.iter().copied().reduce(f64::max)),
        f2(by_post.iter().copied().reduce(f64::min)),
        deep,
        f2(without(largest)),
        f2(mean(&no_coin)),
        coin.unwrap_or_default(),
    )
}

const SUMMARY_HEAD: &str = "row\tposts\tpairs\tpct_a_post\tpct_a_pair\tsum_of_posts\tposts_above_zero\twon_posts_of_100\twon_pairs_of_100\tplus_over_minus\tbest_post\tworst_post\tdeepest_fall\tpct_without_largest_post\tpct_without_largest_coin\tlargest_coin\n";

struct Heard {
    post: Post,
    h: Option<(i64, bool)>,
}

impl Heard {
    fn traded(&self) -> bool {
        matches!(self.h, Some((_, true))) && !self.post.short_hour()
    }
}

fn want(a: &Args, posts: &[Post]) -> Result<String> {
    let mut all = posts.to_vec();
    all.push(gate_post());
    let set = wanted(&all);
    let text: String = set.iter().map(|p| format!("{p}\n")).collect();
    std::fs::write(a.out.join("files.txt"), text)?;
    let names: BTreeSet<String> = set.iter().map(|p| Files::name(p)).collect();
    anyhow::ensure!(names.len() == set.len(), "two paths share a file name");
    Ok(format!("posts {}, files {}", posts.len(), set.len()))
}

fn gate(files: &mut Files) -> Result<String> {
    let p = gate_post();
    let (h, down) = hear(files, &p)?.context("no hearing")?;
    anyhow::ensure!(down, "the gate post jumped up");
    let mut out = format!(
        "gate: the post of {} heard {} ms after the stamp, down\n",
        utc(p.stamp),
        h - p.stamp
    );
    let mut sum = 0.0;
    let mut same = true;
    for (c, (_, asked)) in p.coins.iter().zip(GATE) {
        let s = shoot(files, c, p.stamp, h + START, MAIN)?.context("no entry")?;
        let _ = writeln!(
            out,
            "{}\t{:+.3} (asked {asked:+.2}), funding {:+.4}",
            c.name, s.pct, s.funding
        );
        sum += s.pct;
        same &= (s.pct - asked).abs() < 0.0051;
    }
    let _ = writeln!(
        out,
        "together {:+.3} (asked -0.59): {}",
        sum / 3.0,
        if same { "PASS" } else { "FAIL" }
    );
    Ok(out)
}

fn blind(files: &mut Files, heard: &[Heard]) -> Result<String> {
    let mut rows = String::from("post_utc\tcoins\tpairs\tshort_hour\th_ms\tfirst_jump\tpairs_with_an_entry\tpairs_without\n");
    let (mut full, mut none, mut up, mut down, mut traded, mut traded_pairs) = (0, 0, 0, 0, 0, 0);
    let mut left = 0;
    for x in heard {
        let p = &x.post;
        let mut with = Vec::new();
        let mut without = Vec::new();
        if let Some((h, true)) = x.h {
            for c in &p.coins {
                // the time of the first bid-side print only: no price after h + 30 s is read
                let span = files.span(&c.name, p.stamp, h + START, h + START + ENTRY_WAIT + 1)?;
                if span.bm.iter().any(|&bm| bm) {
                    with.push(c.name.clone());
                } else {
                    without.push(c.name.clone());
                }
            }
        }
        if !p.short_hour() {
            full += 1;
            match x.h {
                None => none += 1,
                Some((_, false)) => up += 1,
                Some((_, true)) => {
                    down += 1;
                    traded += usize::from(!with.is_empty());
                    traded_pairs += with.len();
                    left += without.len();
                }
            }
        }
        let _ = writeln!(
            rows,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            utc(p.stamp),
            p.coins
                .iter()
                .map(|c| c.name.as_str())
                .collect::<Vec<_>>()
                .join(","),
            p.coins.len(),
            if p.short_hour() { "yes" } else { "no" },
            x.h.map_or_else(|| "-".into(), |(h, _)| (h - p.stamp).to_string()),
            x.h.map_or("none", |(_, d)| if d { "down" } else { "up" }),
            with.join(","),
            without.join(","),
        );
    }
    let pairs: usize = heard.iter().map(|x| x.post.coins.len()).sum();
    let summary = format!(
        "posts {} (pairs {pairs}); with a full hour {full}: no 1 % print in 60 s {none}, first jump up {up}, down {down}; with a trade {traded} posts, {traded_pairs} pairs; pairs left out for no bid-side print by h + 90 s: {left}; posts with a short hour: {}\n",
        heard.len(),
        heard.len() - full
    );
    Ok(format!("{summary}{rows}"))
}

/// The trades of one start and one pair of bars over the chosen posts.
fn set(
    files: &mut Files,
    heard: &[Heard],
    after: i64,
    bars: (i64, i64),
    keep: &dyn Fn(&Heard) -> bool,
    keep_coin: &dyn Fn(&Coin) -> bool,
    week_before: bool,
) -> Result<Vec<(i64, String, Shot)>> {
    let mut out = Vec::new();
    for x in heard.iter().filter(|x| keep(x)) {
        let Some((h, _)) = x.h else { continue };
        for c in x.post.coins.iter().filter(|c| keep_coin(c)) {
            let shift = if week_before { WEEK } else { 0 };
            let mut c2 = c.clone();
            c2.settle = if week_before { i64::MAX } else { c.settle };
            if let Some(s) = shoot(files, &c2, x.post.stamp - shift, h - shift + after, bars)? {
                out.push((x.post.stamp, c.name.clone(), s));
            }
        }
    }
    Ok(out)
}

fn money(v: &[(i64, String, Shot)], f: impl Fn(&Shot) -> f64) -> Vec<(i64, String, f64)> {
    v.iter().map(|x| (x.0, x.1.clone(), f(&x.2))).collect()
}

fn by_post(v: &[(i64, String, f64)]) -> Vec<f64> {
    let mut posts: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
    for (s, _, x) in v {
        posts.entry(*s).or_default().push(*x);
    }
    posts.values().filter_map(|v| mean(v)).collect()
}

fn run_word(files: &mut Files, heard: &[Heard], out_dir: &Path) -> Result<String> {
    let all_coins = |_: &Coin| true;
    let traded = |x: &Heard| x.traded();
    let main = set(files, heard, START, MAIN, &traded, &all_coins, false)?;
    let pct = money(&main, |s| s.pct);
    let said = word(&by_post(&pct));
    let mut rows = String::from(SUMMARY_HEAD);
    rows += &summary("the page: stop 5 / target 10, h + 30 s", &pct);
    rows += &summary("exit 0.3 % worse", &money(&main, |s| s.pct - SLIP));
    rows += &summary("without funding", &money(&main, |s| s.pct - s.funding));
    for (name, bars) in BARS.iter().skip(1) {
        let v = set(files, heard, START, *bars, &traded, &all_coins, false)?;
        rows += &summary(name, &money(&v, |s| s.pct));
    }
    for after in [5, 60, 300] {
        let v = set(files, heard, after * SEC, MAIN, &traded, &all_coins, false)?;
        rows += &summary(&format!("start h + {after} s"), &money(&v, |s| s.pct));
    }
    for year in ["2024", "2025"] {
        let in_year = |x: &Heard| x.traded() && utc(x.post.stamp).starts_with(year);
        let v = set(files, heard, START, MAIN, &in_year, &all_coins, false)?;
        rows += &summary(year, &money(&v, |s| s.pct));
    }
    let clean = |x: &Heard| x.traded() && x.post.stamp < CLEAN_END;
    let v = set(files, heard, START, MAIN, &clean, &all_coins, false)?;
    rows += &summary("2024 and January 2025 (clean part)", &money(&v, |s| s.pct));
    let dirty = |x: &Heard| x.traded() && x.post.stamp >= CLEAN_END;
    let v = set(files, heard, START, MAIN, &dirty, &all_coins, false)?;
    rows += &summary("February 2025 on (in our store)", &money(&v, |s| s.pct));
    for (name, want) in [
        ("posts with a spot delisting posted before", true),
        ("posts without one", false),
    ] {
        let k = |x: &Heard| x.traded() && x.post.coins.iter().any(|c| c.spot_before) == want;
        let v = set(files, heard, START, MAIN, &k, &all_coins, false)?;
        rows += &summary(name, &money(&v, |s| s.pct));
    }
    let coins = |c: &Coin| !INDICES.contains(&c.name.as_str());
    let v = set(files, heard, START, MAIN, &traded, &coins, false)?;
    rows += &summary("without the indices", &money(&v, |s| s.pct));
    // the short goes with BTC's fall: what a short of BTC would have given is taken off
    rows += &summary("less BTCUSDT's hour", &money(&main, |s| s.pct + s.btc));
    let placebo = set(files, heard, START, MAIN, &traded, &all_coins, true)?;
    rows += &summary("the same coins a week earlier", &money(&placebo, |s| s.pct));
    let up = |x: &Heard| matches!(x.h, Some((_, false))) && !x.post.short_hour();
    let v = set(files, heard, START, MAIN, &up, &all_coins, false)?;
    rows += &summary(
        "posts that jumped up (no trade of the page)",
        &money(&v, |s| s.pct),
    );
    let short = |x: &Heard| matches!(x.h, Some((_, true))) && x.post.short_hour();
    let v = set(files, heard, START, MAIN, &short, &all_coins, false)?;
    rows += &summary("short hour (PORT3, AIA)", &money(&v, |s| s.pct));

    let mut trades = String::from("post_utc\tcoin\toutcome\tpct\tfunding\tway5\tway15\tway60\tfor60\tagainst60\tbtc60\thour_before_post\tspot_before\tweek_before_pct\n");
    for (stamp, coin, s) in &main {
        let p = heard
            .iter()
            .find(|x| x.post.stamp == *stamp)
            .context("post")?;
        let c = p
            .post
            .coins
            .iter()
            .find(|c| &c.name == coin)
            .context("coin")?;
        let x = files.span(coin, *stamp, stamp - 70 * MIN, *stamp)?;
        let hour = x
            .price_at(stamp - HOUR)
            .zip(x.price_at(stamp - 1))
            .map(|(a, b)| (f64_from_i64(b) / f64_from_i64(a) - 1.0) * 100.0);
        let week = placebo
            .iter()
            .find(|w| w.0 == *stamp && &w.1 == coin)
            .map(|w| w.2.pct);
        let _ = writeln!(
            trades,
            "{}\t{coin}\t{}\t{:+.3}\t{:+.4}\t{}\t{}\t{}\t{:+.2}\t{:+.2}\t{:+.2}\t{}\t{}\t{}",
            utc(*stamp),
            s.outcome.letter(),
            s.pct,
            s.funding,
            f2(s.way[0]),
            f2(s.way[1]),
            f2(s.way[2]),
            s.far,
            s.back,
            s.btc,
            f2(hour),
            if c.spot_before { "yes" } else { "no" },
            f2(week),
        );
    }
    let ways = |k: usize| {
        let v: Vec<(i64, String, f64)> = main
            .iter()
            .filter_map(|x| Some((x.0, x.1.clone(), x.2.way.get(k).copied().flatten()?)))
            .collect();
        (
            f2(mean(&by_post(&v))),
            f2(mean(&v.iter().map(|x| x.2).collect::<Vec<_>>())),
        )
    };
    let mut path_rows = String::from("number\tby_post\tby_pair\n");
    for (k, name) in ["way at 5 min", "way at 15 min", "way at 60 min"]
        .iter()
        .enumerate()
    {
        let (a, b) = ways(k);
        let _ = writeln!(path_rows, "{name}\t{a}\t{b}");
    }
    for (name, f) in [
        ("furthest for", (|s: &Shot| s.far) as fn(&Shot) -> f64),
        ("furthest against", |s| s.back),
        ("funding", |s| s.funding),
        ("BTC in the hour", |s| s.btc),
    ] {
        let v = money(&main, f);
        let _ = writeln!(
            path_rows,
            "{name}\t{}\t{}",
            f2(mean(&by_post(&v))),
            f2(mean(&v.iter().map(|x| x.2).collect::<Vec<_>>()))
        );
    }
    let count = |o: Outcome| main.iter().filter(|x| x.2.outcome == o).count();
    let report = format!(
        "{said}\ntarget first {}, stop first {}, neither {} (pairs)\n",
        count(Outcome::For),
        count(Outcome::Against),
        count(Outcome::Neither)
    );
    std::fs::write(out_dir.join("rows.tsv"), rows)?;
    std::fs::write(out_dir.join("trades.tsv"), trades)?;
    std::fs::write(out_dir.join("path.tsv"), path_rows)?;
    Ok(report)
}

pub fn run(a: &Args) -> Result<String> {
    std::fs::create_dir_all(&a.out)?;
    let posts = posts(&a.past)?;
    let mut files = Files {
        dir: &a.files,
        days: HashMap::new(),
    };
    let (name, report) = match a.stage {
        Stage::Want => return want(a, &posts),
        Stage::Gate => ("gate.txt", gate(&mut files)?),
        Stage::Blind | Stage::Word => {
            let heard = posts
                .into_iter()
                .map(|post| {
                    let h = hear(&mut files, &post)?;
                    Ok(Heard { post, h })
                })
                .collect::<Result<Vec<_>>>()?;
            if a.stage == Stage::Blind {
                ("blind.tsv", blind(&mut files, &heard)?)
            } else {
                ("word.txt", run_word(&mut files, &heard, &a.out)?)
            }
        }
    };
    std::fs::write(a.out.join(name), &report)?;
    Ok(report)
}
