//! TK-1127 / H-576 (`alpha-look notices-tiers`): the hour in which Binance changes a contract's leverage and margin tiers, a time
//! known beforehand. The stage `parse` reads post bodies only; `count` reads prices of the open half of the days (and of the named
//! own rows), never of the closed half.

mod count;
mod read;

#[cfg(test)]
mod tests;

use crate::notices::{utc, DROPPED};
use crate::upbitpast::fetch::DAY_MS;
use anyhow::{bail, Context, Result};
use read::{cap_at, class, mmr_at, Tier};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const HOUR: i64 = 3_600_000;
/// 2024-01-01, 2025-04-01 and 2025-12-12, UTC, days since 1970
const FIRST_DAY: i64 = 19_723;
const APRIL_DAY: i64 = 20_179;
const SHUT_DAY: i64 = 20_434;
/// the days of the three posts already looked at: 16.10, 30.10 and 4.12.2026
const SEEN_DAYS: [i64; 3] = [20_742, 20_756, 20_791];
/// the fetch glue once kept this many characters of a body and no more
const CUT_CHARS: usize = 20_000;

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Stage {
    /// bodies -> a row a post and contract, with the half of its day; no price
    Parse,
    /// prices, open interest and funding of the rows outside the closed half
    Count,
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long, value_enum)]
    pub stage: Stage,
    /// bodies of the past posts, `past.jsonl` (stage parse)
    #[arg(long)]
    pub posts: Option<PathBuf>,
    /// bodies of the posts of the seen days, `notices.jsonl` (stage parse)
    #[arg(long)]
    pub seen: Option<PathBuf>,
    /// the contract names of the public daily files, one a line (stage parse)
    #[arg(long)]
    pub symbols: Option<PathBuf>,
    /// `tiers.tsv` of the stage parse (stage count)
    #[arg(long)]
    pub rows: Option<PathBuf>,
    /// where the zips live while they are read
    #[arg(long, default_value = "/dev/shm/tk1127-tiers/zip")]
    pub dir: PathBuf,
    #[arg(long, default_value_t = 8)]
    pub jobs: usize,
    #[arg(long)]
    pub out: PathBuf,
}

pub fn run(a: &Args) -> Result<String> {
    std::fs::create_dir_all(&a.out)?;
    match a.stage {
        Stage::Parse => parse(a),
        Stage::Count => count::run(a),
    }
}

struct Raw {
    id: i64,
    release: i64,
    title: String,
    text: String,
}

fn bodies(path: &Path) -> Result<Vec<Raw>> {
    let file = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut out = Vec::new();
    for line in file.lines() {
        let v: serde_json::Value = serde_json::from_str(line)?;
        let word = |k: &str| {
            v.get(k)
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        out.push(Raw {
            id: v
                .get("id")
                .and_then(serde_json::Value::as_i64)
                .context("id")?,
            release: v
                .get("release_ms")
                .and_then(serde_json::Value::as_i64)
                .context("release_ms")?,
            title: word("title"),
            text: word("text"),
        });
    }
    out.sort_by_key(|r| (r.release, r.id));
    Ok(out)
}

fn tiers_word(t: &[Tier]) -> String {
    t.iter()
        .map(|t| format!("{}:{}:{}", t.lev, t.cap, pct(t.mmr)))
        .collect::<Vec<_>>()
        .join(";")
}

/// A rate in 1e-8 of a percent as a decimal.
fn pct(v: i64) -> String {
    let part = format!("{:08}", v % 100_000_000);
    let part = part.trim_end_matches('0');
    let whole = v / 100_000_000;
    if part.is_empty() {
        whole.to_string()
    } else {
        format!("{whole}.{part}")
    }
}

fn title_wanted(title: &str) -> bool {
    let t = title.to_lowercase();
    t.contains("tier") && (t.contains("leverage") || t.contains("margin")) && !t.contains("delist")
}

struct Row {
    seen: bool,
    id: i64,
    release: i64,
    t: i64,
    symbol: String,
    affected: Option<bool>,
    old: Vec<Tier>,
    new: Vec<Tier>,
    unsure: bool,
}

#[derive(Default)]
struct Drops {
    lines: Vec<String>,
    counts: BTreeMap<&'static str, usize>,
}

impl Drops {
    fn add(&mut self, why: &'static str, what: &str) {
        *self.counts.entry(why).or_default() += 1;
        self.lines.push(format!("{why}\t{what}"));
    }
}

/// The contracts a post names anywhere that got no table of their own.
fn unread(text: &str, blocks: &[read::Block]) -> BTreeSet<String> {
    let mut named: BTreeSet<String> = text.lines().flat_map(read::symbols).collect();
    for b in blocks {
        named.remove(&b.symbol);
    }
    named
}

fn take(
    raw: &Raw,
    seen: bool,
    symbols: &BTreeSet<String>,
    rows: &mut Vec<Row>,
    drops: &mut Drops,
) -> Result<()> {
    let id = raw.id;
    if raw.text.chars().count() == CUT_CHARS {
        bail!("post {id}: the body stops at {CUT_CHARS} characters, fetch it whole");
    }
    let post = read::post(&raw.text, raw.release);
    for s in unread(&raw.text, &post.blocks) {
        drops.add(
            "named in the post, no table of its own",
            &format!("{id}\t{s}"),
        );
    }
    for _ in 0..post.coin_m {
        drops.add("COIN-M table", &id.to_string());
    }
    if post.blocks.is_empty() {
        drops.add("post without a table read", &format!("{id}\t{}", raw.title));
    }
    for b in post.blocks {
        let what = format!("{id}\t{}", b.symbol);
        let Some(t) = b.t else {
            drops.add("no time of effect", &what);
            continue;
        };
        let day = t.div_euclid(DAY_MS);
        if b.symbol == DROPPED {
            drops.add("LYNUSDT (owner's word)", &what);
        } else if !symbols.contains(&b.symbol) {
            drops.add("no daily files for the contract", &what);
        } else if !seen && !(FIRST_DAY..SHUT_DAY).contains(&day) {
            drops.add("time of effect outside 2024-01-01 - 2025-12-11", &what);
        } else if t <= raw.release {
            drops.add("post released after the time of effect", &what);
        } else if rows.iter().any(|r| r.symbol == b.symbol && r.t == t) {
            drops.add("same contract and time in another table", &what);
        } else {
            rows.push(Row {
                seen,
                id,
                release: raw.release,
                t,
                symbol: b.symbol,
                affected: b.affected,
                old: b.old,
                new: b.new,
                unsure: b.unsure,
            });
        }
    }
    Ok(())
}

/// Days of T in order: the 1st, 3rd, 5th are open, the others closed. 1 April 2025 and the seen days stand apart.
fn halves(days: &BTreeSet<i64>) -> BTreeMap<i64, &'static str> {
    days.iter()
        .filter(|&&d| d != APRIL_DAY)
        .enumerate()
        .map(|(i, &d)| (d, if i % 2 == 0 { "open" } else { "closed" }))
        .collect()
}

fn parse(a: &Args) -> Result<String> {
    let symbols: BTreeSet<String> =
        std::fs::read_to_string(a.symbols.as_ref().context("--symbols")?)?
            .lines()
            .map(|l| l.trim().to_string())
            .collect();
    let (mut rows, mut drops) = (Vec::new(), Drops::default());
    let past = bodies(a.posts.as_ref().context("--posts")?)?;
    for raw in &past {
        take(raw, false, &symbols, &mut rows, &mut drops)?;
    }
    let mut seen_posts = 0;
    if let Some(path) = &a.seen {
        for raw in bodies(path)?.iter().filter(|r| title_wanted(&r.title)) {
            let times = read::post(&raw.text, raw.release);
            let looked_at = times.blocks.iter().any(|b| {
                b.t.is_some_and(|t| SEEN_DAYS.contains(&t.div_euclid(DAY_MS)))
            });
            if looked_at {
                seen_posts += 1;
                take(raw, true, &symbols, &mut rows, &mut drops)?;
            }
        }
    }
    let days: BTreeSet<i64> = rows
        .iter()
        .filter(|r| !r.seen)
        .map(|r| r.t.div_euclid(DAY_MS))
        .collect();
    let half = halves(&days);
    rows.sort_by(|x, y| (x.t, &x.symbol).cmp(&(y.t, &y.symbol)));
    let mut out = String::from(
        "half\tid\trelease_utc\tt_utc\tt_ms\tlead_h\tsymbol\taffected\tclass\ttop_lev_old\ttop_lev_new\tcap_old\tcap_new\t\
         mmr50_old\tmmr50_new\ttiers_old\ttiers_new\n",
    );
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for r in &rows {
        let day = r.t.div_euclid(DAY_MS);
        let h = if r.seen {
            "seen"
        } else if day == APRIL_DAY {
            "april"
        } else {
            half.get(&day).copied().context("half")?
        };
        let top = |t: &[Tier]| t.iter().map(|t| t.lev).max().unwrap_or(0);
        let lev = top(&r.old);
        let kind = if r.unsure {
            "unknown"
        } else {
            class(&r.old, &r.new).word()
        };
        let affected = match r.affected {
            Some(true) => "yes",
            Some(false) => "no",
            None => "unsaid",
        };
        *counts.entry(format!("{h}: rows")).or_default() += 1;
        *counts.entry(format!("{h}: {kind}")).or_default() += 1;
        *counts
            .entry(format!("{h}: affected {affected}"))
            .or_default() += 1;
        let mmr = |t: &[Tier]| mmr_at(t, 50_000).map(pct).unwrap_or_default();
        writeln!(
            out,
            "{h}\t{}\t{}\t{}\t{}\t{:.1}\t{}\t{affected}\t{kind}\t{lev}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.id,
            utc(r.release),
            utc(r.t),
            r.t,
            alpha::wickwalk::num::f64_from_i64(r.t - r.release)
                / alpha::wickwalk::num::f64_from_i64(HOUR),
            r.symbol,
            top(&r.new),
            cap_at(&r.old, lev),
            cap_at(&r.new, lev),
            mmr(&r.old),
            mmr(&r.new),
            tiers_word(&r.old),
            tiers_word(&r.new),
        )?;
    }
    std::fs::write(a.out.join("tiers.tsv"), out)?;
    std::fs::write(
        a.out.join("drops.tsv"),
        format!("why\tid\twhat\n{}\n", drops.lines.join("\n")),
    )?;
    let mut s = format!(
        "past posts {}, seen posts {seen_posts}, rows {}\n",
        past.len(),
        rows.len()
    );
    let of = |h: &str| half.values().filter(|&&x| x == h).count();
    writeln!(s, "days of T: open {}, closed {}", of("open"), of("closed"))?;
    for (k, v) in &counts {
        writeln!(s, "{k}\t{v}")?;
    }
    for (k, v) in &drops.counts {
        writeln!(s, "dropped, {k}\t{v}")?;
    }
    std::fs::write(a.out.join("parse.txt"), &s)?;
    Ok(s)
}
