//! TK-1127 / H-570, parts 2 - 3 (`alpha-look notices-past`): the posts of 1 January 2024 - 11 December 2025, counted blind. Text and
//! the existence of daily files only: not one price of these days. The days from 12.12.2025 to 30.09.2026 are never taken in.

use super::{columns, parse, utc, DROPPED};
use crate::nextwall::DAY_MS;
use crate::upbit::stat::tail;
use alpha::wickwalk::num::f64_from_usize;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// 2024-01-01 and 2025-12-12, UTC
pub const FROM_MS: i64 = 1_704_067_200_000;
pub const TO_MS: i64 = 1_765_497_600_000;
/// h + 30 s, with h about 2 s after the stamp
const ENTRY_MS: i64 = 32_000;

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum Stage {
    /// titles -> the ids whose bodies are wanted
    Pick,
    /// bodies -> the daily files whose existence is asked
    Want,
    /// the tables and counts
    Table,
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub stage: Stage,
    /// `titles.jsonl` (stage pick) or the bodies `past.jsonl` (the others)
    #[arg(long)]
    pub posts: PathBuf,
    /// the contract names of the public daily files, one a line
    #[arg(long)]
    pub symbols: Option<PathBuf>,
    /// `symbol, date, exists` of the files asked (stage table)
    #[arg(long)]
    pub exists: Option<PathBuf>,
    /// `pairs.tsv` of the seen days, for their spread (stage table)
    #[arg(long)]
    pub seen: Option<PathBuf>,
    #[arg(long)]
    pub out: PathBuf,
}

struct Raw {
    id: i64,
    catalog: i64,
    release: i64,
    title: String,
    text: String,
}

fn read(path: &Path) -> Result<Vec<Raw>> {
    let file = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut out = Vec::new();
    for line in file.lines() {
        let v: serde_json::Value = serde_json::from_str(line)?;
        let int = |k: &str| v.get(k).and_then(serde_json::Value::as_i64);
        let text = |k: &str| v.get(k).and_then(serde_json::Value::as_str);
        let release = int("release_ms").context("release_ms")?;
        if !(FROM_MS..TO_MS).contains(&release) {
            continue;
        }
        out.push(Raw {
            id: int("id").context("id")?,
            catalog: int("catalog_id").context("catalog_id")?,
            release,
            title: text("title").context("title")?.to_string(),
            text: text("text").unwrap_or_default().to_string(),
        });
    }
    out.sort_by_key(|r| (r.release, r.id));
    Ok(out)
}

/// The kind of the thesis a title stands for.
pub fn past_kind(catalog: i64, title: &str) -> Option<&'static str> {
    let t = title.to_lowercase();
    let has = |k: &str| t.contains(k);
    let word = |k: &str| t.split(|c: char| !c.is_alphanumeric()).any(|w| w == k);
    if has("will support")
        && (has("swap") || has("token merge") || has("redenomination"))
        && !has("completed")
        && !has("airdrop")
    {
        return Some("swap");
    }
    match parse::kind(catalog, title) {
        // a futures or an options listing is another thing than the coin's spot market
        // whole words: «SynFutures» is a coin's name
        "list_spot" if !word("futures") && !word("options") => Some("list"),
        "tag" if has("monitoring tag") => Some("tag"),
        // a COIN-M post names no USDT contract; a postponement is no new delisting
        "delist_futures"
            if has("delist") && !has("postponed") && (has("usdt") || !has("coin-m")) =>
        {
            Some("fut")
        }
        "delist_spot" if has("will delist") && !has("loan") && !has("earn") => Some("spot"),
        "delist_margin" if has("delist") => Some("margin"),
        _ => None,
    }
}

/// The way the post itself writes for the coin: a market taken away or a warning is down, a market given is up, a swap none.
pub fn written_way(kind: &str) -> i64 {
    match kind {
        "list" => 1,
        "swap" => 0,
        _ => -1,
    }
}

/// A Monitoring Tag title in two: the part that puts the tag on, and the part that takes it off (the Seed Tag's removals are neither).
pub fn tag_parts(title: &str) -> (&str, &str) {
    let Some(i) = title.find("Remove") else {
        return (title, "");
    };
    let (on, off) = title.split_at(i);
    let off = off.find("Monitoring Tag").and_then(|k| off.get(k..));
    let off = off.unwrap_or_default();
    (on, off.split("Seed Tag").next().unwrap_or_default())
}

/// The USDT contracts a post is about: the title's; a title that says «Multiple» names them in the body.
pub fn coins(u: &parse::Universe, title: &str, body: &str) -> (BTreeSet<String>, &'static str) {
    let usdt = |s: BTreeSet<String>| -> BTreeSet<String> {
        s.into_iter()
            .filter(|c| c.ends_with("USDT") && c != DROPPED)
            .collect()
    };
    // «COIN-M» is a margin kind, not the coin COIN
    let t = usdt(parse::title_coins(u, &title.replace("COIN-M", "")));
    if !t.is_empty() || !title.to_lowercase().contains("multiple") {
        return (t, "title");
    }
    let body = body.replace("COIN-M", "");
    (usdt(parse::body_coins(u, &body)), "body")
}

/// The time of the line that holds `words`, or of the dated lines right under it, that names the coin; none names it - the first.
pub fn time_of(
    u: &parse::Universe,
    body: &str,
    release: i64,
    coin: &str,
    words: &str,
) -> Option<i64> {
    let mut any = None;
    let mut under = false;
    for line in body.lines() {
        let holds = line.to_lowercase().contains(words);
        let dated = under && line.starts_with("20");
        under = holds || dated;
        if !holds && !dated {
            continue;
        }
        let Some(t) = parse::line_times(line, release).first().copied() else {
            continue;
        };
        if parse::title_coins(u, line).contains(coin) {
            return Some(t);
        }
        any = any.or(Some(t));
    }
    any
}

struct Row {
    release: i64,
    kind: &'static str,
    coin: String,
    named_in: &'static str,
    way: i64,
    ban: Option<i64>,
    settle: Option<i64>,
    title: String,
}

fn rows(u: &parse::Universe, posts: &[Raw]) -> (Vec<Row>, Vec<String>) {
    let mut out = Vec::new();
    let mut none = Vec::new();
    for p in posts {
        let Some(kind) = past_kind(p.catalog, &p.title) else {
            continue;
        };
        let (mut named, named_in) = if kind == "tag" {
            let (on, off) = tag_parts(&p.title);
            let mut on = coins(u, on, "").0;
            on.extend(coins(u, off, "").0);
            (on, "title")
        } else {
            coins(u, &p.title, &p.text)
        };
        let taken_off = if kind == "tag" {
            coins(u, tag_parts(&p.title).1, "").0
        } else {
            BTreeSet::new()
        };
        named.retain(|c| c != DROPPED);
        if named.is_empty() {
            none.push(format!("{}\t{kind}\t{}", utc(p.release), p.title));
        }
        for coin in named {
            let fut = kind == "fut";
            out.push(Row {
                release: p.release,
                kind,
                way: if taken_off.contains(&coin) {
                    1
                } else {
                    written_way(kind)
                },
                ban: fut
                    .then(|| time_of(u, &p.text, p.release, &coin, "new position"))
                    .flatten(),
                settle: fut
                    .then(|| time_of(u, &p.text, p.release, &coin, "settlement"))
                    .flatten(),
                coin,
                named_in,
                title: p.title.clone(),
            });
        }
    }
    (out, none)
}

fn date_before(release: i64) -> String {
    utc(release - DAY_MS).chars().take(10).collect()
}

fn year(release: i64) -> String {
    utc(release).chars().take(4).collect()
}

fn pick(posts: &[Raw], out: &Path) -> Result<String> {
    let mut ids = String::new();
    let mut table = String::from("id\tkind\trelease_utc\ttitle\n");
    let mut n: BTreeMap<&str, usize> = BTreeMap::new();
    for p in posts {
        let Some(kind) = past_kind(p.catalog, &p.title) else {
            continue;
        };
        *n.entry(kind).or_default() += 1;
        let _ = writeln!(ids, "{}", p.id);
        let _ = writeln!(table, "{}\t{kind}\t{}\t{}", p.id, utc(p.release), p.title);
    }
    std::fs::write(out.join("ids.txt"), ids)?;
    std::fs::write(out.join("picked.tsv"), table)?;
    Ok(format!("titles {}, picked by kind {n:?}", posts.len()))
}

fn want(u: &parse::Universe, posts: &[Raw], out: &Path) -> Result<String> {
    let (rows, _) = rows(u, posts);
    let set: BTreeSet<(String, String)> = rows
        .iter()
        .map(|r| (r.coin.clone(), date_before(r.release)))
        .collect();
    let text: String = set.iter().map(|(c, d)| format!("{c}\t{d}\n")).collect();
    std::fs::write(out.join("wanted.tsv"), text)?;
    Ok(format!("pairs {}, files to ask {}", rows.len(), set.len()))
}

/// Φ⁻¹ by bisection of a series of Φ (the tails a count of posts needs, |z| < 4).
pub fn z_of(p: f64) -> f64 {
    let phi = |z: f64| {
        let (mut term, mut sum) = (z, z);
        for k in 1..80 {
            term *= z * z / f64_from_usize(2 * k + 1);
            sum += term;
        }
        0.5 + (-0.5 * z * z).exp() / (2.0 * std::f64::consts::PI).sqrt() * sum
    };
    let (mut lo, mut hi) = (-4.0_f64, 4.0_f64);
    for _ in 0..60 {
        let mid = f64::midpoint(lo, hi);
        if phi(mid) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// With `n` bets against a half at one side 5 %: the winners needed, and the true share of winners that is seen 80 times of 100.
pub fn seen_share(n: usize) -> Option<(usize, f64)> {
    let k = (0..=n).find(|&k| tail(k, n, 0.5) <= 0.05)?;
    let p = (500..1000)
        .map(|m| f64_from_usize(m) / 1000.0)
        .find(|&p| tail(k, n, p) >= 0.8)?;
    Some((k, p))
}

fn spread_of(v: &[f64]) -> Option<f64> {
    if v.len() < 2 {
        return None;
    }
    let m = v.iter().sum::<f64>() / f64_from_usize(v.len());
    Some((v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / f64_from_usize(v.len() - 1)).sqrt())
}

/// Per kind of the seen days: the way at 60 min of each post (mean of its coins), our worst price at h + 30 s.
fn seen_ways(path: &Path) -> Result<BTreeMap<String, Vec<f64>>> {
    let mut posts: BTreeMap<(String, String), Vec<f64>> = BTreeMap::new();
    for row in columns(
        path,
        &["post_ms", "kind", "price", "start_s", "entered", "way60"],
    )? {
        let [post, kind, price, start, entered, way] = row.as_slice() else {
            continue;
        };
        if price != "worst" || start != "30" || entered != "yes" {
            continue;
        }
        let Ok(way) = way.parse::<f64>() else {
            continue;
        };
        if !["fut", "spot", "margin", "tag", "list", "swap"].contains(&kind.as_str()) {
            continue;
        }
        for k in [kind.as_str(), "all"] {
            posts
                .entry((k.to_string(), post.clone()))
                .or_default()
                .push(way);
        }
    }
    let mut out: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for ((kind, _), v) in posts {
        out.entry(kind)
            .or_default()
            .push(v.iter().sum::<f64>() / f64_from_usize(v.len()));
    }
    Ok(out)
}

#[derive(Default)]
struct Count {
    posts: BTreeSet<i64>,
    pairs: usize,
    days: BTreeSet<i64>,
    with_contract: usize,
    open_posts: BTreeSet<i64>,
    open_pairs: usize,
    open_days: BTreeSet<i64>,
}

fn table(a: &Args, u: &parse::Universe, posts: &[Raw]) -> Result<String> {
    let exists = a.exists.as_ref().context("--exists")?;
    let have: BTreeMap<(String, String), bool> = std::fs::read_to_string(exists)?
        .lines()
        .filter_map(|l| {
            let mut f = l.split('\t');
            Some(((f.next()?.into(), f.next()?.into()), f.next()? == "yes"))
        })
        .collect();
    let (rows, none) = rows(u, posts);
    // bans of the posts themselves, for a later post of the same coin
    let bans: Vec<(&str, i64, i64)> = rows
        .iter()
        .filter_map(|r| {
            let from = r.ban?;
            Some((
                r.coin.as_str(),
                from,
                r.settle.unwrap_or(from + 30 * 60_000),
            ))
        })
        .collect();
    let mut out = String::from("release_utc\trelease_ms\tkind\tcoin\tnamed_in\tway_written\tban_utc\tsettle_utc\tcontract_24h\topen_at_entry\ttitle\n");
    let mut counts: BTreeMap<(String, String), Count> = BTreeMap::new();
    let t = |x: Option<i64>| x.map_or_else(|| "-".into(), utc);
    for r in &rows {
        let has = *have
            .get(&(r.coin.clone(), date_before(r.release)))
            .with_context(|| format!("not asked: {} {}", r.coin, date_before(r.release)))?;
        let entry = r.release + ENTRY_MS;
        let banned = bans
            .iter()
            .any(|&(c, from, to)| c == r.coin && from <= entry && entry < to);
        let open = has && !banned;
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            utc(r.release),
            r.release,
            r.kind,
            r.coin.trim_end_matches("USDT"),
            r.named_in,
            r.way,
            t(r.ban),
            t(r.settle),
            if has { "yes" } else { "no" },
            if open { "yes" } else { "no" },
            r.title
        );
        let day = r.release.div_euclid(DAY_MS);
        for kind in [r.kind, "all"] {
            for y in [year(r.release), "both".into()] {
                let c = counts.entry((kind.to_string(), y)).or_default();
                c.posts.insert(r.release);
                c.pairs += 1;
                c.days.insert(day);
                c.with_contract += usize::from(has);
                if open {
                    c.open_posts.insert(r.release);
                    c.open_pairs += 1;
                    c.open_days.insert(day);
                }
            }
        }
    }
    let mut tally = String::from(
        "kind\tyear\tposts\tpairs\tdays\tpairs_with_contract\tposts_open\tpairs_open\tdays_open\n",
    );
    for ((kind, y), c) in &counts {
        let _ = writeln!(
            tally,
            "{kind}\t{y}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            c.posts.len(),
            c.pairs,
            c.days.len(),
            c.with_contract,
            c.open_posts.len(),
            c.open_pairs,
            c.open_days.len()
        );
    }
    let ways = seen_ways(a.seen.as_ref().context("--seen")?)?;
    let mut power = String::from("kind\tbets_posts\twinners_needed\tshare_seen_80_of_100_model\tseen_posts\tseen_winners\tseen_way60_mean\tseen_way60_sd\tsd_from\tmean_way60_that_share_means_model\n");
    for ((kind, y), c) in &counts {
        if y != "both" {
            continue;
        }
        let seen = ways.get(kind).cloned().unwrap_or_default();
        let (sd, from) = match spread_of(&seen).filter(|_| seen.len() >= 5) {
            Some(s) => (Some(s), kind.as_str()),
            None => (ways.get("all").and_then(|v| spread_of(v)), "all"),
        };
        let got = seen_share(c.open_posts.len());
        let show = |x: Option<f64>| x.map_or_else(|| "-".into(), |x| format!("{x:.2}"));
        let mean =
            (!seen.is_empty()).then(|| seen.iter().sum::<f64>() / f64_from_usize(seen.len()));
        let _ = writeln!(
            power,
            "{kind}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{from}\t{}",
            c.open_posts.len(),
            got.map_or_else(|| "-".into(), |g| g.0.to_string()),
            got.map_or_else(|| "-".into(), |g| format!("{:.3}", g.1)),
            seen.len(),
            seen.iter().filter(|x| **x > 0.0).count(),
            show(mean),
            show(spread_of(&seen)),
            show(got.zip(sd).map(|(g, sd)| sd * z_of(g.1))),
        );
    }
    std::fs::write(a.out.join("past.tsv"), out)?;
    std::fs::write(a.out.join("counts.tsv"), &tally)?;
    std::fs::write(a.out.join("power.tsv"), &power)?;
    std::fs::write(a.out.join("no-contract-named.tsv"), none.join("\n"))?;
    Ok(format!(
        "{tally}\n{power}\nposts of a kind naming no contract: {}",
        none.len()
    ))
}

pub fn run(a: &Args) -> Result<String> {
    let posts = read(&a.posts)?;
    std::fs::create_dir_all(&a.out)?;
    if let Stage::Pick = a.stage {
        return pick(&posts, &a.out);
    }
    let symbols = a.symbols.as_ref().context("--symbols")?;
    let text = std::fs::read_to_string(symbols)?;
    let u = parse::Universe::new(text.lines().map(str::trim));
    match a.stage {
        Stage::Want => want(&u, &posts, &a.out),
        _ => table(a, &u, &posts),
    }
}
