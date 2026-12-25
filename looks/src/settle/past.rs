//! 2024 - 11.12.2025, blind: which contracts the exchange took off, when, and whether their files are there. Text, the existence of
//! files and the klines cut to (open time, quote volume) before they reach the disk: not one price of these days is read.
//! Stage `past-read` alone reads the prices.

use super::data::date;
use super::play::{self, Event};
use super::sim::{DAY, MIN};
use super::{need, Args, Stage};
use crate::notices::parse::{self, line_coins, stamp_at, title_coins, Universe};
use crate::notices::{columns, past, utc};
use alpha::wickwalk::num::f64_from_usize;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

/// the settlement average was 60 minutes before this moment (2024-11-11 08:00 UTC)
const SHORT_WINDOW_FROM: i64 = 1_731_312_000_000;
/// no settlement is announced further ahead
const REACH: i64 = 40 * DAY;

struct Post {
    release: i64,
    title: String,
    text: String,
}

fn posts(path: &Path) -> Result<Vec<Post>> {
    let file = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut out = Vec::new();
    for line in file.lines() {
        let v: serde_json::Value = serde_json::from_str(line)?;
        let text = |k: &str| v.get(k).and_then(serde_json::Value::as_str);
        let release = v
            .get("release_ms")
            .and_then(serde_json::Value::as_i64)
            .context("release_ms")?;
        if !(past::FROM_MS..past::TO_MS).contains(&release) {
            continue;
        }
        out.push(Post {
            release,
            title: text("title").context("title")?.to_string(),
            text: text("text").unwrap_or_default().to_string(),
        });
    }
    out.sort_by_key(|p| p.release);
    Ok(out)
}

#[derive(Clone, Copy)]
enum Section {
    Settle,
    Ban,
}

/// The UTC stamps of a line: (byte position, moment).
fn stamps(line: &str, release: i64) -> Vec<(usize, i64)> {
    line.match_indices("20")
        .filter_map(|(at, _)| Some((at, line.get(at..).and_then(stamp_at)?)))
        .filter(|(_, t)| (release..=release + REACH).contains(t))
        .collect()
}

/// Each contract of a line with its stamp: a line that opens with a stamp names its contracts after it, any other before it.
fn timed(u: &Universe, line: &str, at: &[(usize, i64)]) -> Vec<(String, i64)> {
    let leads = line.trim_start().starts_with("20");
    let mut out = Vec::new();
    for (k, &(pos, t)) in at.iter().enumerate() {
        let (a, b) = if leads {
            (pos, at.get(k + 1).map_or(line.len(), |n| n.0))
        } else {
            (
                k.checked_sub(1).and_then(|j| at.get(j)).map_or(0, |p| p.0),
                pos,
            )
        };
        let mut named = BTreeSet::new();
        line_coins(u, line.get(a..b).unwrap_or_default(), &mut named);
        out.extend(named.into_iter().map(|c| (c, t)));
    }
    out
}

pub struct Found {
    pub coin: String,
    pub settle: i64,
    pub ban: Option<i64>,
}

/// What one post says of USDT contracts: the settlement of each and its ban.
pub fn found(u: &Universe, release: i64, title: &str, text: &str) -> Vec<Found> {
    let mut settle: BTreeMap<String, i64> = BTreeMap::new();
    let mut ban: BTreeMap<String, i64> = BTreeMap::new();
    let (mut all_settle, mut all_ban) = (None, None);
    let mut section = None;
    // a paragraph says the settlement and the ban in two sentences
    for line in text.lines().flat_map(|l| l.split(". ")) {
        let low = line.to_lowercase();
        let at = stamps(line, release);
        let futures =
            low.contains("futures") || low.contains("perpetual") || low.contains("contract");
        if low.contains("not allowed to open") || low.contains("not be able to open") {
            section = Some(Section::Ban);
        } else if futures && low.contains("settlement") && !low.contains("funding") {
            section = Some(Section::Settle);
        } else if !line.trim_start().starts_with("20") {
            section = None;
        }
        let (Some(kind), Some(&(_, first))) = (section, at.first()) else {
            continue;
        };
        let named = timed(u, line, &at);
        if named.is_empty() {
            match kind {
                // only a line that points back at the post's tokens, and not at its coin-margined ones
                Section::Settle if low.contains("aforementioned") && !low.contains("coin-m") => {
                    all_settle = all_settle.or(Some(first));
                }
                Section::Settle => {}
                Section::Ban => all_ban = all_ban.or(Some(first)),
            }
        }
        let map = match kind {
            Section::Settle => &mut settle,
            Section::Ban => &mut ban,
        };
        for (c, t) in named {
            map.entry(c).or_insert(t);
        }
    }
    // «the contracts of the aforementioned tokens»: the title's
    if let (Some(t), true) = (all_settle, settle.is_empty()) {
        for c in title_coins(u, &title.replace("COIN-M", "")) {
            settle.insert(c, t);
        }
    }
    settle
        .into_iter()
        .filter(|(c, _)| c.ends_with("USDT") && c != "LYNUSDT")
        .map(|(coin, settle)| Found {
            ban: ban.get(&coin).copied().or(all_ban),
            coin,
            settle,
        })
        .collect()
}

struct PastEvent {
    sym: String,
    release: i64,
    ban: i64,
    /// the post says no ban: the standard half hour is taken
    ban_assumed: bool,
    settle: i64,
    title: String,
    mended: bool,
}

impl PastEvent {
    fn window(&self) -> i64 {
        if self.settle < SHORT_WINDOW_FROM {
            60
        } else {
            30
        }
    }

    fn enterable(&self) -> bool {
        self.ban - self.release >= MIN
    }
}

/// The contracts the picked bodies did not give, each with its own post's moment and ban (none in the post: T - 30, marked).
fn lost(a: &Args, by: &mut BTreeMap<(String, i64), PastEvent>) -> Result<()> {
    let path = need(a.lost.as_ref(), "lost")?;
    let names = ["symbol", "T_utc", "post_id", "release_utc", "ban_utc"];
    for row in columns(path, &names)? {
        let [sym, end, post, release, ban] = row.as_slice() else {
            anyhow::bail!("{}: a short line", path.display());
        };
        let at = |s: &str| stamp_at(s).with_context(|| format!("{sym}: {s}"));
        let settle = at(end)?;
        let ban = stamp_at(ban);
        by.entry((sym.clone(), settle))
            .or_insert_with(|| PastEvent {
                sym: sym.clone(),
                release: at(release).unwrap_or(settle),
                ban: ban.unwrap_or(settle - 30 * MIN),
                ban_assumed: ban.is_none(),
                settle,
                title: format!("own post {post}"),
                mended: false,
            });
    }
    Ok(())
}

/// One row a (contract, settlement): the earliest post that says it; a postponement replaces the moment.
fn events(a: &Args) -> Result<Vec<PastEvent>> {
    let symbols = std::fs::read_to_string(need(a.symbols.as_ref(), "symbols")?)?;
    let u = parse::Universe::new(symbols.lines().map(str::trim));
    let mut by: BTreeMap<(String, i64), PastEvent> = BTreeMap::new();
    for p in posts(need(a.posts.as_ref(), "posts")?)? {
        for f in found(&u, p.release, &p.title, &p.text) {
            by.entry((f.coin.clone(), f.settle))
                .or_insert_with(|| PastEvent {
                    sym: f.coin,
                    release: p.release,
                    ban: f.ban.unwrap_or(f.settle - 30 * MIN),
                    ban_assumed: f.ban.is_none(),
                    settle: f.settle,
                    title: p.title.clone(),
                    mended: false,
                });
        }
    }
    lost(a, &mut by)?;
    let mut out: Vec<PastEvent> = by.into_values().collect();
    if let Some(mend) = &a.mend {
        for row in columns(mend, &["coin", "settle_utc"])? {
            let [coin, to] = row.as_slice() else { continue };
            let to = stamp_at(to).with_context(|| format!("mend {coin} {to}"))?;
            for e in out.iter_mut().filter(|e| e.sym == *coin) {
                e.ban += to - e.settle;
                e.settle = to;
                e.mended = true;
            }
        }
    }
    out.sort_by(|a, b| (a.settle, &a.sym).cmp(&(b.settle, &b.sym)));
    Ok(out)
}

const KINDS: [&str; 3] = ["aggTrades", "indexPriceKlines", "markPriceKlines"];

fn zip(kind: &str, sym: &str, day: &str) -> String {
    let base = "data/futures/um/daily";
    if kind == "aggTrades" {
        format!("{base}/aggTrades/{sym}/{sym}-aggTrades-{day}.zip")
    } else {
        format!("{base}/{kind}/{sym}/1m/{sym}-1m-{day}.zip")
    }
}

/// The day of T and the next: whether the trading went on. The closed days (from 12.12.2025) are never asked.
fn days_after(e: &PastEvent) -> Vec<String> {
    [e.settle, e.settle + DAY]
        .into_iter()
        .filter(|t| *t - t.rem_euclid(DAY) < past::TO_MS)
        .map(date)
        .collect()
}

fn want(events: &[PastEvent], out: &Path) -> Result<String> {
    let mut head = BTreeSet::new();
    let mut vol = BTreeSet::new();
    for e in events {
        for d in [date(e.settle - DAY), date(e.settle)] {
            head.extend(KINDS.iter().map(|k| zip(k, &e.sym, &d)));
        }
        for d in days_after(e) {
            vol.insert(format!(
                "{}\t{}-vol-{d}.csv",
                zip("klines", &e.sym, &d),
                e.sym
            ));
        }
    }
    let n = (head.len(), vol.len());
    let lines = |s: BTreeSet<String>| s.into_iter().map(|l| l + "\n").collect::<String>();
    std::fs::write(out.join("exists.want"), lines(head))?;
    std::fs::write(out.join("volume.want"), lines(vol))?;
    Ok(format!(
        "events {}, files to ask {}, volume files {}",
        events.len(),
        n.0,
        n.1
    ))
}

/// Dollars of the last half hour and the last minute that traded, from `open_time,quote_volume` alone.
fn volume(dir: &Path, e: &PastEvent) -> Result<(f64, Option<i64>)> {
    let mut usd = 0.0;
    let mut last = None;
    for d in days_after(e) {
        // no file of the day after: the contract was gone
        let Ok(text) = std::fs::read_to_string(dir.join(format!("{}-vol-{d}.csv", e.sym))) else {
            continue;
        };
        for line in text
            .lines()
            .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
        {
            let mut f = line.split(',');
            let (Some(t), Some(v), None) = (f.next(), f.next(), f.next()) else {
                anyhow::bail!("{}: a volume file has two columns", e.sym);
            };
            let (t, v): (i64, f64) = (t.parse()?, v.parse()?);
            if v > 0.0 {
                last = last.max(Some(t));
                if (e.settle - 30 * MIN..e.settle).contains(&t) {
                    usd += v;
                }
            }
        }
    }
    Ok((usd, last))
}

#[derive(Default)]
struct Count {
    contracts: usize,
    posts: BTreeSet<i64>,
    ends: BTreeSet<i64>,
}

impl Count {
    fn add(&mut self, e: &PastEvent) {
        self.contracts += 1;
        self.posts.insert(e.release);
        self.ends.insert(e.settle);
    }
}

/// `path -> HTTP code` of the files asked.
fn codes(a: &Args) -> Result<BTreeMap<String, String>> {
    Ok(std::fs::read_to_string(need(a.exists.as_ref(), "exists")?)?
        .lines()
        .filter_map(|l| {
            let mut f = l.split('\t');
            Some((f.next()?.to_string(), f.next()?.to_string()))
        })
        .collect())
}

/// What the file names and the volume say of one contract.
struct Check {
    missing: Vec<String>,
    usd: f64,
    last: Option<i64>,
    /// the minute that opens at T holds the settlement's own block
    at_t: bool,
}

fn check(exists: &BTreeMap<String, String>, dir: &Path, e: &PastEvent) -> Result<Check> {
    let mut missing = Vec::new();
    for d in [date(e.settle - DAY), date(e.settle)] {
        for k in KINDS {
            let path = zip(k, &e.sym, &d);
            let code = exists
                .get(&path)
                .with_context(|| format!("not asked: {path}"))?;
            if code != "200" {
                missing.push(format!("{k} {d} {code}"));
            }
        }
    }
    let (usd, last) = volume(dir, e)?;
    let at_t = last.is_some_and(|t| (e.settle - 30 * MIN..=e.settle + 2 * MIN).contains(&t));
    Ok(Check {
        missing,
        usd,
        last,
        at_t,
    })
}

/// The contracts the pair is played on: all their files are there and they traded to T (who could not be entered too).
fn playable(a: &Args, events: &[PastEvent]) -> Result<Vec<Event>> {
    let exists = codes(a)?;
    let dir = need(a.files.as_ref(), "files")?;
    let bounds = match &a.bounds {
        Some(path) => play::bounds(path)?,
        None => BTreeMap::new(),
    };
    let mut out = Vec::new();
    for e in events {
        let c = check(&exists, dir, e)?;
        if c.missing.is_empty() && c.at_t {
            let coin = e.sym.strip_suffix("USDT").context("a USDT contract")?;
            out.push(Event::new(
                &bounds,
                coin,
                e.release,
                e.ban,
                e.settle,
                e.window(),
            ));
        }
    }
    Ok(out)
}

fn table(a: &Args, events: &[PastEvent]) -> Result<String> {
    let exists = codes(a)?;
    let dir = need(a.files.as_ref(), "files")?;
    let mut rows = String::from("coin\trelease_utc\tban_utc\tban_assumed\tT_utc\tmended\twindow_min\tenterable\tfiles\ttrades_end\tusd_last_30min\ttitle\n");
    let mut counts: BTreeMap<(String, &str), Count> = BTreeMap::new();
    let mut usd_used = Vec::new();
    for e in events {
        let Check {
            missing,
            usd,
            last,
            at_t,
        } = check(&exists, dir, e)?;
        let _ = writeln!(
            rows,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{usd:.0}\t{}",
            e.sym,
            utc(e.release),
            utc(e.ban),
            e.ban_assumed,
            utc(e.settle),
            e.mended,
            e.window(),
            e.enterable(),
            if missing.is_empty() {
                "all".into()
            } else {
                missing.join("; ")
            },
            if at_t {
                "at T".into()
            } else {
                last.map_or_else(|| "no trade".into(), |t| format!("last {}", utc(t)))
            },
            e.title,
        );
        let year: String = utc(e.release).chars().take(4).collect();
        let set = if !missing.is_empty() {
            "files missing"
        } else if !at_t {
            "trades do not end at T"
        } else if !e.enterable() {
            "could not be entered"
        } else {
            usd_used.push(usd);
            "used"
        };
        for y in [year, "both".into()] {
            counts.entry((y.clone(), set)).or_default().add(e);
            if set == "used" && e.window() == 30 {
                counts
                    .entry((y, "used, 30-min average"))
                    .or_default()
                    .add(e);
            }
        }
    }
    let mut out = String::from("year\tset\tcontracts\tposts\tt_moments\twinners_needed_model\tshare_seen_80_of_100_model\n");
    for ((year, set), c) in &counts {
        let power = past::seen_share(c.ends.len())
            .map_or_else(|| "-\t-".into(), |(k, p)| format!("{k}\t{p:.3}"));
        let _ = writeln!(
            out,
            "{year}\t{set}\t{}\t{}\t{}\t{power}",
            c.contracts,
            c.posts.len(),
            c.ends.len()
        );
    }
    usd_used.sort_by(f64::total_cmp);
    let q = |k: usize| {
        usd_used
            .get(k * usd_used.len().saturating_sub(1) / 4)
            .copied()
            .unwrap_or_default()
    };
    let _ = writeln!(
        out,
        "dollars in the last 30 min, used contracts: n {}, min {:.0}, quarter {:.0}, median {:.0}, three quarters {:.0}, max {:.0}, mean {:.0}",
        usd_used.len(),
        q(0),
        q(1),
        q(2),
        q(3),
        q(4),
        usd_used.iter().sum::<f64>() / f64_from_usize(usd_used.len().max(1)),
    );
    std::fs::write(a.out.join("past.tsv"), rows)?;
    std::fs::write(a.out.join("past-counts.tsv"), &out)?;
    play::want(&playable(a, events)?, &a.out)?;
    Ok(out)
}

pub fn run(a: &Args) -> Result<String> {
    let events = events(a)?;
    match a.stage {
        Stage::PastWant => want(&events, &a.out),
        Stage::PastRead => {
            need(a.bounds.as_ref(), "bounds")?;
            let dir = need(a.files.as_ref(), "files")?;
            play::all(&playable(a, &events)?, dir, &a.out)
        }
        _ => table(a, &events),
    }
}
