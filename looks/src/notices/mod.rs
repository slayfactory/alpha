//! TK-1127 / H-559 (`alpha-look notices`; owner «а ты пробовал ивент дривен приколы?»): how often a stick has an exchange's
//! announcement behind it. A blind count: notices, blows of 5 % and more, the times of the live lots, first prints. No money, no
//! split of lots by result. Note: `kb/task/TK-1127/notices.md`.

pub mod delist;
pub(crate) mod join;
pub(crate) mod parse;
pub mod past;
mod rises;
pub mod seen;
pub(crate) mod speed;
pub mod tiers;
pub(crate) mod trade;

#[cfg(test)]
mod tests;

use crate::nextwall::{DAY_MS, FIRST_DAY, LAST_DAY};
use anyhow::{Context, Result};
use join::{CoinWindows, Window};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const DROPPED: &str = "LYNUSDT";
const BLOW_PCT: f64 = 5.0;
const SEC: i64 = 1_000;
const AROUND_MS: i64 = 600 * SEC;
/// the word of the brief: blows this long after a notice
const WORD_WINDOW: &str = "after60s";

/// name, from and to relative to the anchor
const WINDOWS: &[(&str, i64, i64)] = &[
    ("before10min", -600 * SEC, 0),
    ("before60s", -60 * SEC, 0),
    ("after5s", 0, 5 * SEC),
    ("after60s", 0, 60 * SEC),
    ("after10min", 0, 600 * SEC),
    ("after60min", 0, 3600 * SEC),
    ("aroundT10min", -AROUND_MS, AROUND_MS),
];

#[derive(clap::Args)]
pub struct Args {
    /// the announcements (`tools/p42/tk1127/notices_fetch.py`)
    #[arg(long)]
    pub notices: PathBuf,
    #[arg(long, default_value = "/data/tk1125/who-blow/marks25.tsv")]
    pub blows: PathBuf,
    /// the live lots (`one-clock/out/f1/lots.tsv`); only `coin` and `t_in_ms` are read
    #[arg(long, default_value = "/data/tk1125/one-clock/out/f1/lots.tsv")]
    pub lots: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 3)]
    pub threads: usize,
}

/// One announcement and what was read in it.
pub(crate) struct Notice {
    pub release: i64,
    pub publish: Option<i64>,
    pub catalog: String,
    pub kind: &'static str,
    pub title: String,
    pub body_read: bool,
    pub in_title: BTreeSet<String>,
    /// title and body
    pub named: BTreeSet<String>,
    /// per named coin
    pub effects: BTreeMap<String, Vec<i64>>,
}

pub(crate) struct Blow {
    pub t: i64,
    /// ext over ref in %, signed: plus is a rise
    pub pct: f64,
}

pub(crate) fn utc(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|t| t.format("%Y-%m-%d %H:%M:%S%.3f").to_string())
        .unwrap_or_default()
}

fn day_of(ms: i64) -> i64 {
    ms.div_euclid(DAY_MS)
}

/// The days of tape of every contract, 1 October - 18 December.
pub(crate) fn tape_days(root: &Path) -> Result<BTreeMap<String, BTreeSet<i64>>> {
    let mut out = BTreeMap::new();
    for dir in std::fs::read_dir(root).with_context(|| root.display().to_string())? {
        let dir = dir?;
        if !dir.file_type()?.is_dir() {
            continue;
        }
        let coin = dir.file_name().to_string_lossy().into_owned();
        let mut days = BTreeSet::new();
        for f in std::fs::read_dir(dir.path())? {
            let name = f?.file_name().to_string_lossy().into_owned();
            let day = name
                .strip_suffix(".tk")
                .and_then(|n| n.get(n.len().checked_sub(10)?..))
                .and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
                .and_then(|d| d.and_hms_opt(0, 0, 0))
                .map(|t| day_of(t.and_utc().timestamp_millis()));
            days.extend(day.filter(|d| (FIRST_DAY..=LAST_DAY).contains(d)));
        }
        out.insert(coin, days);
    }
    Ok(out)
}

pub(crate) fn read_notices(path: &Path, u: &parse::Universe) -> Result<Vec<Notice>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut out = Vec::new();
    for line in text.lines() {
        let v: serde_json::Value = serde_json::from_str(line)?;
        let release = v
            .get("release_ms")
            .and_then(serde_json::Value::as_i64)
            .context("release_ms")?;
        let title = v
            .get("title")
            .and_then(serde_json::Value::as_str)
            .context("title")?
            .to_string();
        let body = v.get("text").and_then(serde_json::Value::as_str);
        let in_title = parse::title_coins(u, &title);
        let mut named = in_title.clone();
        named.extend(parse::body_coins(u, body.unwrap_or_default()));
        let all = format!("{title}\n{}", body.unwrap_or_default());
        let effects = named
            .iter()
            .map(|c| (c.clone(), parse::effect_times(u, &all, release, c)))
            .collect();
        if day_of(release) > LAST_DAY {
            continue;
        }
        out.push(Notice {
            release,
            publish: v.get("publish_ms").and_then(serde_json::Value::as_i64),
            catalog: v
                .get("catalog")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .into(),
            kind: parse::kind(
                v.get("catalog_id")
                    .and_then(serde_json::Value::as_i64)
                    .unwrap_or(0),
                &title,
            ),
            title,
            body_read: body.is_some(),
            in_title,
            named,
            effects,
        });
    }
    out.sort_by_key(|n| n.release);
    Ok(out)
}

/// A tsv: the header, then the asked columns of every line.
pub(crate) fn columns(path: &Path, names: &[&str]) -> Result<Vec<Vec<String>>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
    let at = names
        .iter()
        .map(|n| head.iter().position(|h| h == n).context((*n).to_string()))
        .collect::<Result<Vec<_>>>()?;
    Ok(lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            at.iter()
                .map(|&i| f.get(i).copied().unwrap_or_default().to_string())
                .collect()
        })
        .collect())
}

pub(crate) fn read_blows(path: &Path) -> Result<BTreeMap<String, Vec<Blow>>> {
    let mut out: BTreeMap<String, Vec<Blow>> = BTreeMap::new();
    for row in columns(path, &["coin", "t0", "ref", "ext", "status"])? {
        let [coin, t0, reference, ext, status] = row.as_slice() else {
            continue;
        };
        if status != "ok" || coin == DROPPED {
            continue;
        }
        let pct = (ext.parse::<f64>()? / reference.parse::<f64>()? - 1.0) * 100.0;
        let t: i64 = t0.parse()?;
        if pct.abs() >= BLOW_PCT && (FIRST_DAY..=LAST_DAY).contains(&day_of(t)) {
            out.entry(coin.clone()).or_default().push(Blow { t, pct });
        }
    }
    out.values_mut().for_each(|v| v.sort_by_key(|b| b.t));
    Ok(out)
}

pub(crate) fn read_lots(path: &Path) -> Result<BTreeMap<String, Vec<i64>>> {
    let mut out: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for row in columns(path, &["coin", "t_in_ms"])? {
        let [coin, t] = row.as_slice() else { continue };
        out.entry(coin.clone()).or_default().push(t.parse()?);
    }
    out.values_mut().for_each(|v| v.sort_unstable());
    Ok(out)
}

/// Does the coin trade on the day of the release.
fn trading(days: &BTreeMap<String, BTreeSet<i64>>, coin: &str, release: i64) -> bool {
    days.get(coin).is_some_and(|d| d.contains(&day_of(release)))
}

/// The anchors of a window for one (notice, coin): the release, or the times of effect.
fn anchors(n: &Notice, coin: &str, around: bool) -> Vec<i64> {
    if around {
        n.effects.get(coin).cloned().unwrap_or_default()
    } else {
        vec![n.release]
    }
}

/// The windows of one kind and one naming rule, per coin, with what other days must avoid.
fn windows(
    notices: &[Notice],
    days: &BTreeMap<String, BTreeSet<i64>>,
    title_only: bool,
    kind: Option<&str>,
    (from, to): (i64, i64),
    around: bool,
) -> BTreeMap<String, CoinWindows> {
    let mut out: BTreeMap<String, CoinWindows> = BTreeMap::new();
    for (i, n) in notices.iter().enumerate() {
        if kind.is_some_and(|k| k != n.kind) {
            continue;
        }
        let named = if title_only { &n.in_title } else { &n.named };
        for coin in named.iter().filter(|c| trading(days, c, n.release)) {
            for a in anchors(n, coin, around) {
                // a time of effect is known only from the stamp on
                let start = if around {
                    (a + from).max(n.release)
                } else {
                    a + from
                };
                let end = a + to;
                let have = days.get(coin).is_some_and(|d| d.contains(&day_of(a)));
                if have && start < end {
                    out.entry(coin.clone()).or_default().windows.push(Window {
                        notice: i,
                        from: start,
                        to: end,
                    });
                }
            }
        }
    }
    // other days keep clear of any notice's minutes, whatever the cut read
    for n in notices {
        for coin in &n.named {
            if let Some(c) = out.get_mut(coin) {
                c.busy
                    .extend(anchors(n, coin, around).iter().map(|a| (a + from, a + to)));
            }
        }
    }
    for (coin, c) in &mut out {
        c.days = days.get(coin).cloned().unwrap_or_default();
    }
    out
}

fn opt(x: Option<f64>) -> String {
    x.map_or_else(|| "-".into(), |x| format!("{x:.2}"))
}

/// Item 3 and the word: every cut, kind and window against other days.
fn joined(
    notices: &[Notice],
    days: &BTreeMap<String, BTreeSet<i64>>,
    blows: &BTreeMap<String, Vec<i64>>,
    lots: &BTreeMap<String, Vec<i64>>,
) -> (String, String) {
    let mut out = String::from("cut\tkind\twindow\tset\tnotices\twindows\tno_other_day\tobserved\tnotices_with_one\texpected\tratio\tlo\thi\tp_draws\n");
    let mut word = String::new();
    let kinds: BTreeSet<&str> = notices.iter().map(|n| n.kind).collect();
    for (cut, title_only) in [("named", false), ("title", true)] {
        for kind in std::iter::once(None).chain(kinds.iter().copied().map(Some)) {
            for &(name, from, to) in WINDOWS {
                let coins = windows(
                    notices,
                    days,
                    title_only,
                    kind,
                    (from, to),
                    name.starts_with("around"),
                );
                for (set, events) in [("blows", blows), ("lots", lots)] {
                    let r = join::read(&coins, events);
                    if r.windows == 0 {
                        continue;
                    }
                    let k = kind.unwrap_or("all");
                    let _ = writeln!(
                        out,
                        "{cut}\t{k}\t{name}\t{set}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{}\t{}\t{}\t{:.3}",
                        r.notices,
                        r.windows,
                        r.no_other,
                        r.observed,
                        r.notices_hit,
                        r.expected,
                        opt(r.ratio),
                        opt(r.lo),
                        opt(r.hi),
                        r.p
                    );
                    if kind.is_none() && name == WORD_WINDOW && set == "blows" {
                        let verdict = if r.notices_hit < 10 {
                            "too rare for the stick strategy"
                        } else if r.ratio.is_some_and(|x| x >= 3.0) && r.lo.is_some_and(|x| x > 1.0)
                        {
                            "notices make sticks"
                        } else {
                            "the word is not met"
                        };
                        let _ = writeln!(word, "{cut}: {verdict}; blows within 60 s {} behind {} notices (of {} with a window), other days {:.3}, ratio {} band [{}; {}]", r.observed, r.notices_hit, r.notices, r.expected, opt(r.ratio), opt(r.lo), opt(r.hi));
                    }
                }
            }
        }
    }
    (out, word)
}

fn joined_names(set: &BTreeSet<String>) -> String {
    let mut names: Vec<&str> = set
        .iter()
        .take(12)
        .map(|c| c.strip_suffix("USDT").unwrap_or(c))
        .collect();
    let more = set.len().saturating_sub(names.len());
    let tail = format!("+{more}");
    if more > 0 {
        names.push(&tail);
    }
    names.join(",")
}

/// Why a notice has no coin of ours, or `ok`.
fn cause(n: &Notice, days: &BTreeMap<String, BTreeSet<i64>>) -> &'static str {
    if n.named.iter().any(|c| trading(days, c, n.release)) {
        "ok"
    } else if !n.named.is_empty() {
        "contract not trading that day"
    } else if !n.body_read {
        "title names none, body refused"
    } else {
        "no contract of ours named"
    }
}

/// Items 1 and 2: the list, and what touches our coins by kind.
fn listed(notices: &[Notice], days: &BTreeMap<String, BTreeSet<i64>>) -> (String, String) {
    let mut list = String::from(
        "release_utc\tms\tcatalog\tkind\tcause\ttitle_coins\tnamed\teffect_utc\ttitle\n",
    );
    #[derive(Default)]
    struct Kind {
        notices: usize,
        named: usize,
        ours: usize,
        pairs: usize,
        title_ours: usize,
        coins: BTreeSet<String>,
        days: BTreeSet<i64>,
    }
    let mut kinds: BTreeMap<&str, Kind> = BTreeMap::new();
    for n in notices {
        let effect = n.effects.values().flatten().min().copied();
        let _ = writeln!(
            list,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            utc(n.release),
            n.release,
            n.catalog,
            n.kind,
            cause(n, days),
            joined_names(&n.in_title),
            joined_names(&n.named),
            effect.map(utc).unwrap_or_default(),
            n.title.replace('\t', " ")
        );
        for name in [n.kind, "all"] {
            let k = kinds.entry(name).or_default();
            k.notices += 1;
            k.named += usize::from(!n.named.is_empty());
            let ours: Vec<&String> = n
                .named
                .iter()
                .filter(|c| trading(days, c, n.release))
                .collect();
            if !ours.is_empty() {
                k.ours += 1;
                k.days.insert(day_of(n.release));
                k.pairs += ours.len();
                k.coins.extend(ours.into_iter().cloned());
            }
            k.title_ours += usize::from(n.in_title.iter().any(|c| trading(days, c, n.release)));
        }
    }
    let mut by_kind = String::from("kind\tnotices\tnaming_a_contract\ttouching_a_trading_one\tof_them_by_title\tnotice_coin_pairs\tcoins\tdays\n");
    for (name, k) in kinds {
        let _ = writeln!(
            by_kind,
            "{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            k.notices,
            k.named,
            k.ours,
            k.title_ours,
            k.pairs,
            k.coins.len(),
            k.days.len()
        );
    }
    (list, by_kind)
}

/// The notice that names the coin and was stamped last before `t`, no older than `reach`.
fn last_before<'a>(notices: &'a [Notice], coin: &str, t: i64, reach: i64) -> Option<&'a Notice> {
    notices
        .iter()
        .rev()
        .find(|n| n.release <= t && t - n.release <= reach && n.named.contains(coin))
}

/// Item 4: what stands behind the blows and lots within 60 s, the ten largest rises, and POWER.
fn behind(
    notices: &[Notice],
    blows: &BTreeMap<String, Vec<Blow>>,
    lots: &BTreeMap<String, Vec<i64>>,
) -> (String, String, String) {
    let line = |coin: &str, b: &Blow, n: Option<&Notice>| {
        let (ms, kind, title) = n.map_or((String::from("-"), "-", "no notice"), |n| {
            ((b.t - n.release).to_string(), n.kind, n.title.as_str())
        });
        format!(
            "{}\t{coin}\t{:+.1}\t{ms}\t{kind}\t{title}\n",
            utc(b.t),
            b.pct
        )
    };
    let head = "blow_utc\tcoin\tpct\tms_after_stamp\tkind\tnotice\n";
    let all: Vec<(&str, &Blow)> = blows
        .iter()
        .flat_map(|(c, v)| v.iter().map(move |b| (c.as_str(), b)))
        .collect();
    let mut near = all.clone();
    near.sort_by_key(|(_, b)| b.t);
    let mut minute = String::from(head);
    for (coin, b) in &near {
        if let Some(n) = last_before(notices, coin, b.t, 60 * SEC) {
            minute.push_str(&line(coin, b, Some(n)));
        }
    }
    minute.push_str(
        "# live lots entered within 60 s of a notice: time, coin, -, ms after the stamp\n",
    );
    for (coin, times) in lots {
        for &t in times {
            if let Some(n) = last_before(notices, coin, t, 60 * SEC) {
                let _ = writeln!(
                    minute,
                    "{}\t{coin}\t-\t{}\t{}\t{}",
                    utc(t),
                    t - n.release,
                    n.kind,
                    n.title
                );
            }
        }
    }
    let mut rises: Vec<(&str, &Blow)> = all.iter().copied().filter(|(_, b)| b.pct > 0.0).collect();
    rises.sort_by(|a, b| b.1.pct.total_cmp(&a.1.pct));
    let mut top = String::from("blow_utc\tcoin\tpct\tms_after_stamp\tkind\tlast_notice_naming_it_before\tfirst_notice_of_the_60min_after\tmin_to_that_notices_effect\n");
    for (coin, b) in rises.iter().take(10) {
        let later = notices
            .iter()
            .find(|n| n.release > b.t && n.release - b.t <= 3600 * SEC && n.named.contains(*coin))
            .map_or_else(
                || "-".into(),
                |n| format!("+{} ms: {}", n.release - b.t, n.title),
            );
        let last = last_before(notices, coin, b.t, i64::MAX);
        let effect = last
            .and_then(|n| n.effects.get(*coin))
            .and_then(|e| e.iter().find(|&&t| t >= b.t))
            .map_or_else(|| "-".into(), |t| ((t - b.t) / (60 * SEC)).to_string());
        let row = line(coin, b, last);
        let _ = writeln!(top, "{}\t{later}\t{effect}", row.trim_end());
    }
    let mut power = String::from(head);
    for (coin, b) in all.iter().filter(|(c, _)| *c == "POWERUSDT") {
        if utc(b.t).starts_with("2026-12-07") {
            power.push_str(&line(coin, b, last_before(notices, coin, b.t, DAY_MS)));
        }
    }
    power.push_str("# every notice of the 79 days naming POWER\n");
    for n in notices.iter().filter(|n| n.named.contains("POWERUSDT")) {
        let _ = writeln!(power, "{}\t{}\t{}", utc(n.release), n.kind, n.title);
    }
    (minute, top, power)
}

pub fn run(a: &Args) -> Result<String> {
    let days = tape_days(&a.tape)?;
    let universe = parse::Universe::new(days.keys().map(String::as_str));
    let notices = read_notices(&a.notices, &universe)?;
    let blows = read_blows(&a.blows)?;
    let lots = read_lots(&a.lots)?;
    let times: BTreeMap<String, Vec<i64>> = blows
        .iter()
        .map(|(c, v)| (c.clone(), v.iter().map(|b| b.t).collect()))
        .collect();
    std::fs::create_dir_all(&a.out)?;
    let save = |name: &str, text: &str| std::fs::write(a.out.join(name), text);
    let (list, by_kind) = listed(&notices, &days);
    save("list.tsv", &list)?;
    save("kinds.tsv", &by_kind)?;
    let (table, word) = joined(&notices, &days, &times, &lots);
    save("join.tsv", &table)?;
    save("word.txt", &word)?;
    let (minute, top, power) = behind(&notices, &blows, &lots);
    save("behind-60s.tsv", &minute)?;
    save("top10.tsv", &top)?;
    save("power.tsv", &power)?;
    save(
        "rises.tsv",
        &rises::table(&notices, &days, &a.tape, a.threads),
    )?;
    let speed = speed::run(&notices, &days, &a.tape, a.threads);
    save("speed.tsv", &speed.speed)?;
    save("stamp.tsv", &speed.stamp)?;
    save("stamp-summary.txt", &speed.summary)?;
    let whole = notices.iter().filter(|n| n.release % SEC == 0).count();
    let edited = notices
        .iter()
        .filter(|n| n.publish.is_some_and(|p| p != n.release))
        .count();
    let count = |m: &BTreeMap<String, Vec<i64>>| m.values().map(Vec::len).sum::<usize>();
    let out = format!(
        "notices {} (body refused {}), stamps on a whole second {whole}, publishDate differs {edited}\nblows {} of {} coins, live lots {} of {} coins\n{word}",
        notices.len(),
        notices.iter().filter(|n| !n.body_read).count(),
        count(&times),
        times.len(),
        count(&lots),
        lots.len(),
    );
    save("run.txt", &out)?;
    Ok(out)
}
