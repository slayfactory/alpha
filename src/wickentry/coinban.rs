//! TK-1125 liquidity ban of a coin for a block of time (В-352; design `docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-coin-ban.md`).
//!
//! Owner (21.12.2026): «есть монеты в которые в целом нелльзхя заливаться потому что есть риски огромных проскальзываний и неоткрытий и незакрытий по тем ценам по которым нам надо» · «просто ну потому что там мало крутится» · «вот такие монеты мы не торгуем LYNUSDT посмотри они не двигаются там буквально не будет косаря или двух косарей объёма» ·
//! on the block: «Над протитровать как лучше почасовой блок или на основе суточного».
//!
//! A RULE is (cadence, lookback, bar, optional wake): at the start of every block — an hour (`h`) or a UTC day (`d`) — the coin is banned for that whole block when the MEDIAN traded $ per minute over the `lookback` minutes
//! strictly before the block start is under `bar` $. With a wake `w` > 0 the ban is lifted when the median minute of the block before alone is `w` $ or more (S2: «busy yesterday»). A minute without a print counts as 0 $. A window
//! the store does not fully hold is unknown (NaN) and an unknown window is a ban (a new listing). Only minutes before the block start are read; the flags of a block are fixed at its start. The unit (per minute, the median minute,
//! the lookback) is OURS, the numbers 1 000 / 2 000 $ are his. The three rules of the critic keep their names and places: 1 = P (`d:7d:2000`), 2 = S1 (`d:7d:1000`), 3 = S2 (`d:7d:2000:2000`).
//!
//! * [`median_usd`], [`ban_blocks`]: the measure and the flags of one coin from its minute column of quote volume (`$`, NaN for a minute of a day the store lacks);
//! * [`cmd_coin_ban`] (`alpha-wickentry retune coin-ban`): the table `ban.tsv` — one row per (coin, UTC hour) with the medians and one 0 / 1 flag per rule (a daily rule holds its flag for the 24 hours of the day) — from the minute store `<m42>/<SYM>.m42`;
//! * [`BanTable`]: the table as the engine reads it (`retune run --coin-ban-file`); the cell key `cb` = k picks the k-th rule of the table (1-based), 0 (the default) is off; [`ban_sel`] removes the banned hours' seconds from the arming mask before the walk
//!   (a position opened before a ban exits by its own rules: nothing is force-closed). A coin without a row, or an hour outside the table, is banned (unknown = banned).

use crate::breakout::bars42::{decode_day, MAGIC_STORE};
use crate::wickentry::filter::STEP;
use crate::wickentry::retune::natr::days_from_civil;
use crate::wickwalk::calmonth::civil_from_days;
use crate::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// Minutes of a UTC day.
pub const DAY_MIN: usize = 1440;
const HOUR_MIN: usize = 60;
const HOUR_MS: i64 = 3_600_000;
/// The quote volume of the store is in 1e-5 $.
const Q_DIV: f64 = 1e5;
/// A rule is one bit of the 32-bit code of an hour.
pub const MAX_RULES: usize = 32;
/// The rules of the critic's design, in the places `cb` = 1, 2, 3 (P, S1, S2).
pub const DEFAULT_RULES: &str = "P=d:7d:2000,S1=d:7d:1000,S2=d:7d:2000:2000";
/// The first columns of `ban.tsv` before the medians.
const FIXED_HEAD: [&str; 4] = ["coin", "hour", "utc", "have"];

/// The block a rule recomputes at: an hour or a UTC day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cadence {
    Hour,
    Day,
}

impl Cadence {
    fn block_min(self) -> usize {
        match self {
            Cadence::Hour => HOUR_MIN,
            Cadence::Day => DAY_MIN,
        }
    }

    fn letter(self) -> char {
        match self {
            Cadence::Hour => 'h',
            Cadence::Day => 'd',
        }
    }
}

/// One ban rule: its name, the cadence of the block, the lookback in minutes, the bar `min_usd` (0 = off), the wake `wake_usd` (0 = none: the ban is lifted when the median minute of the block before is at or above it).
#[derive(Clone, Debug, PartialEq)]
pub struct CoinBan {
    pub name: String,
    pub cadence: Cadence,
    pub lookback_min: usize,
    pub min_usd: f64,
    pub wake_usd: f64,
}

/// `7d` / `24h` / `90m` as minutes.
pub fn parse_lookback(s: &str) -> Result<usize> {
    let unit = s.chars().last().ok_or_else(|| anyhow!("empty lookback"))?;
    let n: usize = s
        .get(..s.len() - unit.len_utf8())
        .unwrap_or("")
        .parse()
        .with_context(|| format!("lookback {s:?}: `<n>m`, `<n>h` or `<n>d`"))?;
    let per = match unit {
        'm' => 1,
        'h' => HOUR_MIN,
        'd' => DAY_MIN,
        _ => bail!("lookback {s:?}: `<n>m`, `<n>h` or `<n>d`"),
    };
    if n == 0 {
        bail!("lookback {s:?}: at least one unit");
    }
    Ok(n * per)
}

fn lookback_text(min: usize) -> String {
    if min.is_multiple_of(DAY_MIN) {
        format!("{}d", min / DAY_MIN)
    } else if min.is_multiple_of(HOUR_MIN) {
        format!("{}h", min / HOUR_MIN)
    } else {
        format!("{min}m")
    }
}

impl CoinBan {
    /// `name=d:7d:2000` or `name=h:1h:1000:2000` (cadence `h` / `d`, lookback, bar $, optional wake $).
    pub fn parse(s: &str) -> Result<CoinBan> {
        let (name, rest) = s
            .split_once('=')
            .ok_or_else(|| anyhow!("rule {s:?}: `name=cadence:lookback:bar[:wake]`"))?;
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "@_.-".contains(c))
        {
            bail!("rule name {name:?}: letters, digits and `@ _ . -` only");
        }
        let f: Vec<&str> = rest.split(':').collect();
        let (c, l, b, w) = match f.as_slice() {
            [c, l, b] => (*c, *l, *b, "0"),
            [c, l, b, w] => (*c, *l, *b, *w),
            _ => bail!("rule {s:?}: `name=cadence:lookback:bar[:wake]`"),
        };
        let cadence = match c {
            "h" => Cadence::Hour,
            "d" => Cadence::Day,
            _ => bail!("rule {s:?}: the cadence is `h` (hour) or `d` (UTC day)"),
        };
        let (min_usd, wake_usd): (f64, f64) = (b.parse()?, w.parse()?);
        if !min_usd.is_finite() || min_usd <= 0.0 || !wake_usd.is_finite() || wake_usd < 0.0 {
            bail!("rule {s:?}: the bar must be above 0 $, the wake not below 0 $");
        }
        Ok(CoinBan {
            name: name.to_string(),
            cadence,
            lookback_min: parse_lookback(l)?,
            min_usd,
            wake_usd,
        })
    }

    /// The text `parse` reads back.
    pub fn spec(&self) -> String {
        let mut s = format!(
            "{}={}:{}:{}",
            self.name,
            self.cadence.letter(),
            lookback_text(self.lookback_min),
            self.min_usd
        );
        if self.wake_usd > 0.0 {
            let _ = write!(s, ":{}", self.wake_usd);
        }
        s
    }
}

/// The rules of a comma list of specs; 1 to `MAX_RULES`, names unique.
pub fn parse_rules(s: &str) -> Result<Vec<CoinBan>> {
    let rules: Vec<CoinBan> = s
        .split(',')
        .filter(|x| !x.is_empty())
        .map(CoinBan::parse)
        .collect::<Result<_>>()?;
    if rules.is_empty() || rules.len() > MAX_RULES {
        bail!("rules: 1 to {MAX_RULES}");
    }
    for (i, r) in rules.iter().enumerate() {
        if rules.iter().skip(i + 1).any(|o| o.name == r.name) {
            bail!("rules: the name {:?} twice", r.name);
        }
    }
    Ok(rules)
}

/// The median (numpy's: the mean of the two middle values for an even count) of the `len` minutes `end - len .. end` of `q` (the column of quote volume, `$`). NaN when the window starts before the series, runs past it, holds a minute the
/// store lacks (NaN), or `len` is 0.
pub fn median_usd(q: &[f64], end: usize, len: usize) -> f64 {
    if len == 0 || end < len {
        return f64::NAN;
    }
    let Some(w) = q.get(end - len..end) else {
        return f64::NAN;
    };
    if w.iter().any(|x| x.is_nan()) {
        return f64::NAN;
    }
    let mut v = w.to_vec();
    let n = v.len();
    let (left, hi, _) = v.select_nth_unstable_by(n / 2, f64::total_cmp);
    let hi = *hi;
    if n % 2 == 1 {
        return hi;
    }
    let lo = left.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (lo + hi) / 2.0
}

/// The decision of a rule for one block: `m` = the median minute of the lookback before the block, `prev` = the median minute of the block before it alone. Unknown `m` bans; a bar of 0 is off; a known `prev` at or above the wake lifts the ban.
fn banned_block(m: f64, prev: f64, rule: &CoinBan) -> bool {
    if rule.min_usd <= 0.0 {
        return false;
    }
    if m.is_nan() {
        return true;
    }
    if m >= rule.min_usd {
        return false;
    }
    // an unknown block before never lifts the ban
    !(rule.wake_usd > 0.0 && prev >= rule.wake_usd)
}

/// One flag per block of a rule, the blocks starting at the minutes `starts` of `q`: true = banned for the whole block.
pub fn ban_blocks(q: &[f64], starts: &[usize], rule: &CoinBan) -> Vec<bool> {
    starts
        .iter()
        .map(|&s| {
            banned_block(
                median_usd(q, s, rule.lookback_min),
                median_usd(q, s, rule.cadence.block_min()),
                rule,
            )
        })
        .collect()
}

/// The quote volume ($) of every minute of the UTC days `d0 ..= d1` of one `.m42` file (`(d1 - d0 + 1) * DAY_MIN` values, NaN for a day the store lacks); `None` when the coin has no file.
pub fn read_q_days(path: &Path, d0: i64, d1: i64) -> Result<Option<Vec<f64>>> {
    if !path.exists() {
        return Ok(None);
    }
    let b = fs::read(path).with_context(|| path.display().to_string())?;
    if b.get(..4) != Some(&MAGIC_STORE[..]) {
        bail!("{}: not an .m42", path.display());
    }
    let u32_at = |p: usize| -> Result<u32> {
        let s: [u8; 4] = b
            .get(p..p + 4)
            .and_then(|x| x.try_into().ok())
            .context("m42 truncated")?;
        Ok(u32::from_le_bytes(s))
    };
    let nd = u32_at(4)? as usize;
    let span = usize::try_from(d1 - d0 + 1).map_err(|_| anyhow!("days {d0}..{d1}"))?;
    let mut q = vec![f64::NAN; span * DAY_MIN];
    let mut day = [0i64; 5 * DAY_MIN];
    for k in 0..nd {
        let e = 12 + k * 12;
        let d = i64::from(u32_at(e)? as i32);
        if !(d0..=d1).contains(&d) {
            continue;
        }
        let (off, len) = (u32_at(e + 4)? as usize, u32_at(e + 8)? as usize);
        let z = b.get(off..off + len).context("m42 chunk out of file")?;
        decode_day(z, &mut day).with_context(|| format!("{} day {d}", path.display()))?;
        let p0 = usize::try_from(d - d0)? * DAY_MIN;
        if let (Some(dst), Some(src)) = (
            q.get_mut(p0..p0 + DAY_MIN),
            day.get(4 * DAY_MIN..5 * DAY_MIN),
        ) {
            for (o, &v) in dst.iter_mut().zip(src) {
                *o = f64_from_i64(v) / Q_DIV;
            }
        }
    }
    Ok(Some(q))
}

/// `YYYY-MM-DD` of an epoch day.
pub fn iso(day: i64) -> String {
    let (y, m, d) = civil_from_days(day);
    format!("{y:04}-{m:02}-{d:02}")
}

/// What `coin-ban` reads.
pub struct BanArgs {
    pub m42: PathBuf,
    pub out: PathBuf,
    /// the first and last UTC day of the table, ISO (both inclusive)
    pub from: String,
    pub to: String,
    pub rules: Vec<CoinBan>,
    /// coins by name (`BTCUSDT`); empty = every `.m42` of the store
    pub coins: Vec<String>,
    pub threads: usize,
}

/// One row of the table: a coin and an UTC hour.
#[derive(Clone, Debug, PartialEq)]
pub struct BanRow {
    pub coin: String,
    /// the epoch hour (`ms / 3 600 000`)
    pub hour: i64,
    /// of the 7 UTC days before the hour's day, the days the store holds
    pub have: usize,
    /// the median minute at the hour's start over each lookback of the rules ([`lookbacks_of`] order)
    pub meds: Vec<f64>,
    /// the median minute of the hour before, and of the UTC day before the hour's day (what the wake reads)
    pub prev_hour: f64,
    pub prev_day: f64,
    /// bit `i` = the rule `i` bans the hour
    pub code: u32,
}

/// The distinct lookbacks of the rules in minutes, ascending.
pub fn lookbacks_of(rules: &[CoinBan]) -> Vec<usize> {
    let mut l: Vec<usize> = rules.iter().map(|r| r.lookback_min).collect();
    l.sort_unstable();
    l.dedup();
    l
}

/// The rows of one coin for the epoch hours `from_h .. to_h` (`from_h` at the start of a UTC day) from its minute column `q`, which starts at the start of the epoch day `q_day0`.
pub fn coin_rows(
    coin: &str,
    q: &[f64],
    q_day0: i64,
    from_h: i64,
    to_h: i64,
    rules: &[CoinBan],
) -> Vec<BanRow> {
    let lbs = lookbacks_of(rules);
    let n_days_q = q.len() / DAY_MIN;
    let present: Vec<bool> = (0..n_days_q)
        .map(|d| {
            q.get(d * DAY_MIN..(d + 1) * DAY_MIN)
                .is_some_and(|w| !w.iter().any(|x| x.is_nan()))
        })
        .collect();
    let minute_of = |h: i64| usize::try_from((h - q_day0 * 24) * 60).ok();
    let mut rows: Vec<BanRow> = Vec::new();
    // the rows by hour, the measures at the start of the hour
    for h in from_h..to_h {
        let m0 = minute_of(h);
        let at = |len: usize| m0.map_or(f64::NAN, |m| median_usd(q, m, len));
        let day_ix = usize::try_from(h.div_euclid(24) - q_day0).ok();
        let have = day_ix.map_or(0, |di| {
            (di.saturating_sub(7)..di)
                .filter(|&d| present.get(d).copied().unwrap_or(false))
                .count()
        });
        let day_start = minute_of(h.div_euclid(24) * 24);
        rows.push(BanRow {
            coin: coin.to_string(),
            hour: h,
            have,
            meds: lbs.iter().map(|&l| at(l)).collect(),
            prev_hour: at(HOUR_MIN),
            prev_day: day_start.map_or(f64::NAN, |m| median_usd(q, m, DAY_MIN)),
            code: 0,
        });
    }
    // the flags: an hourly rule reads the hour's own row, a daily rule the first row of the day
    let day_first: Vec<usize> = rows
        .iter()
        .enumerate()
        .map(|(j, r)| j - usize::try_from(r.hour.rem_euclid(24)).unwrap_or(0).min(j))
        .collect();
    for (ri, rule) in rules.iter().enumerate() {
        let li = lbs.iter().position(|&l| l == rule.lookback_min);
        let flags: Vec<bool> = (0..rows.len())
            .map(|j| {
                let src = match rule.cadence {
                    Cadence::Hour => j,
                    Cadence::Day => day_first.get(j).copied().unwrap_or(j),
                };
                let Some(r) = rows.get(src) else { return true };
                let m = li.and_then(|i| r.meds.get(i)).copied().unwrap_or(f64::NAN);
                let prev = match rule.cadence {
                    Cadence::Hour => r.prev_hour,
                    Cadence::Day => r.prev_day,
                };
                banned_block(m, prev, rule)
            })
            .collect();
        for (r, f) in rows.iter_mut().zip(flags) {
            r.code |= u32::from(f) << ri;
        }
    }
    rows
}

fn num(x: f64) -> String {
    format!("{x}")
}

/// `ban.tsv` text: the rules line, the header, the rows (coin, hour order as given).
pub fn table_text(rows: &[BanRow], rules: &[CoinBan]) -> String {
    let lbs = lookbacks_of(rules);
    let mut s = String::from("#rules");
    for r in rules {
        let _ = write!(s, "\t{}", r.spec());
    }
    s.push('\n');
    s.push_str(&FIXED_HEAD.join("\t"));
    for l in &lbs {
        let _ = write!(s, "\tmed_{l}");
    }
    s.push_str("\tprev_hour\tprev_day");
    for r in rules {
        let _ = write!(s, "\t{}", r.name);
    }
    s.push('\n');
    for r in rows {
        let _ = write!(
            s,
            "{}\t{}\t{}T{:02}\t{}",
            r.coin,
            r.hour,
            iso(r.hour.div_euclid(24)),
            r.hour.rem_euclid(24),
            r.have
        );
        for m in &r.meds {
            let _ = write!(s, "\t{}", num(*m));
        }
        let _ = write!(s, "\t{}\t{}", num(r.prev_hour), num(r.prev_day));
        for i in 0..rules.len() {
            let _ = write!(s, "\t{}", u8::from((r.code >> i) & 1 == 1));
        }
        s.push('\n');
    }
    s
}

/// `alpha-wickentry retune coin-ban`: the ban table of the coins for the UTC days `from ..= to`. Returns (coins read, coins without a minute file, banned coin-hours per rule).
pub fn cmd_coin_ban(a: &BanArgs) -> Result<(usize, usize, Vec<usize>)> {
    let from = days_from_civil(&a.from)?;
    let to = days_from_civil(&a.to)?;
    if to < from || a.rules.is_empty() || a.rules.len() > MAX_RULES {
        bail!("coin-ban: --from <= --to and 1 to {MAX_RULES} rules");
    }
    let max_lb = a.rules.iter().map(|r| r.lookback_min).max().unwrap_or(0);
    // the column starts at the first day that holds a minute any lookback of the first hour reads
    let q_day0 = from - i64::try_from(max_lb.div_ceil(DAY_MIN))?;
    let (from_h, to_h) = (from * 24, (to + 1) * 24);
    let mut coins = a.coins.clone();
    if coins.is_empty() {
        for e in fs::read_dir(&a.m42).with_context(|| a.m42.display().to_string())? {
            let name = e?.file_name().to_string_lossy().into_owned();
            if let Some(c) = name.strip_suffix(".m42") {
                coins.push(c.to_string());
            }
        }
    }
    coins.sort();
    coins.dedup();
    let nt = a.threads.max(1);
    let chunk = coins.len().div_ceil(nt).max(1);
    type Part = Result<Vec<Option<Vec<BanRow>>>>;
    let parts: Vec<Part> = std::thread::scope(|s| {
        let hs: Vec<_> = coins
            .chunks(chunk)
            .map(|cs| {
                let (m42, rules) = (&a.m42, &a.rules);
                s.spawn(move || -> Part {
                    cs.iter()
                        .map(|c| {
                            let q = read_q_days(&m42.join(format!("{c}.m42")), q_day0, to)?;
                            Ok(q.map(|q| coin_rows(c, &q, q_day0, from_h, to_h, rules)))
                        })
                        .collect()
                })
            })
            .collect();
        hs.into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or_else(|_| Err(anyhow!("coin-ban worker panicked")))
            })
            .collect()
    });
    let mut rows: Vec<BanRow> = Vec::new();
    let (mut read, mut missing) = (0usize, 0usize);
    for p in parts {
        for r in p? {
            match r {
                Some(v) => {
                    read += 1;
                    rows.extend(v);
                }
                None => missing += 1,
            }
        }
    }
    fs::create_dir_all(&a.out)?;
    fs::write(a.out.join("ban.tsv"), table_text(&rows, &a.rules))?;
    let mut n = vec![0usize; a.rules.len()];
    for r in &rows {
        for (i, x) in n.iter_mut().enumerate() {
            *x += usize::from((r.code >> i) & 1 == 1);
        }
    }
    Ok((read, missing, n))
}

/// The codes of one coin by UTC hour: hour `hour0 + i` has `codes[i]`.
#[derive(Clone, Debug, PartialEq)]
pub struct BanCodes {
    pub hour0: i64,
    pub codes: Vec<u32>,
}

impl BanCodes {
    /// Whether the coin is banned at the instant `ms` (epoch ms) under the rule `cb` (1-based place in the table); an hour outside the table is banned (unknown = banned); `cb` 0 never bans.
    pub fn banned(&self, ms: i64, cb: u8) -> bool {
        if cb == 0 {
            return false;
        }
        let bit = u32::from(cb) - 1;
        usize::try_from(ms.div_euclid(HOUR_MS) - self.hour0)
            .ok()
            .and_then(|i| self.codes.get(i))
            .is_none_or(|&c| bit >= 32 || (c >> bit) & 1 == 1)
    }
}

/// The table as the engine holds it: the rules and the codes by coin name.
#[derive(Clone, Debug, Default)]
pub struct BanTable {
    pub rules: Vec<CoinBan>,
    pub by_sym: HashMap<String, BanCodes>,
}

/// Reads `ban.tsv` (the rules line and the header of [`table_text`]; the rows of a coin must be consecutive hours).
pub fn read_table(path: &Path) -> Result<BanTable> {
    let text = fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut lines = text.lines();
    let rules_line = lines.next().unwrap_or("");
    let mut it = rules_line.split('\t');
    if it.next() != Some("#rules") {
        bail!(
            "{}: the first line must be `#rules<TAB>spec...`",
            path.display()
        );
    }
    let rules: Vec<CoinBan> = it.map(CoinBan::parse).collect::<Result<_>>()?;
    if rules.is_empty() || rules.len() > MAX_RULES {
        bail!("{}: 1 to {MAX_RULES} rules", path.display());
    }
    let head: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    if head.get(..FIXED_HEAD.len()) != Some(&FIXED_HEAD[..])
        || head.len() < FIXED_HEAD.len() + rules.len()
    {
        bail!("{}: unexpected header", path.display());
    }
    let first_flag = head.len() - rules.len();
    let names_ok = head
        .get(first_flag..)
        .is_some_and(|h| h.iter().zip(&rules).all(|(a, r)| *a == r.name));
    if !names_ok {
        bail!(
            "{}: the flag columns are not the rules in order",
            path.display()
        );
    }
    let mut t = BanTable {
        rules,
        by_sym: HashMap::new(),
    };
    for (n, ln) in lines.enumerate() {
        if ln.is_empty() {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        if f.len() != head.len() {
            bail!(
                "{} row {}: {} fields, expected {}",
                path.display(),
                n + 3,
                f.len(),
                head.len()
            );
        }
        let (Some(coin), Some(hour)) = (f.first(), f.get(1)) else {
            bail!("{} row {}: a short row", path.display(), n + 3);
        };
        let hour: i64 = hour
            .parse()
            .with_context(|| format!("row {}: hour", n + 3))?;
        let mut code = 0u32;
        for (i, x) in f.get(first_flag..).unwrap_or(&[]).iter().enumerate() {
            match *x {
                "1" => code |= 1 << i,
                "0" => {}
                _ => bail!("{} row {}: flag {x:?}", path.display(), n + 3),
            }
        }
        let e = t.by_sym.entry((*coin).to_string()).or_insert(BanCodes {
            hour0: hour,
            codes: Vec::new(),
        });
        if e.hour0 + i64::try_from(e.codes.len())? != hour {
            bail!(
                "{} row {}: {coin} hours are not consecutive",
                path.display(),
                n + 3
            );
        }
        e.codes.push(code);
    }
    Ok(t)
}

/// The arming mask of a window with the seconds of banned hours removed: second `s` is `w0 + s STEP` ms; seconds outside the mask stay false. Returns the mask and the number of seconds the ban refused. A coin without a row (`None`) is banned.
pub fn ban_sel(sel: &[bool], codes: Option<&BanCodes>, cb: u8, w0: i64) -> (Vec<bool>, u64) {
    let mut out = sel.to_vec();
    let mut refused = 0u64;
    for (s, slot) in out.iter_mut().enumerate() {
        if !*slot {
            continue;
        }
        let ms = w0 + i64::try_from(s).unwrap_or(0) * STEP;
        if codes.is_none_or(|c| c.banned(ms, cb)) {
            *slot = false;
            refused += 1;
        }
    }
    (out, refused)
}
