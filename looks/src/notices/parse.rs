//! What a notice says: the contracts of ours it names, its kind, the times of its effect. Pure text rules, no market data.

use std::collections::{BTreeMap, BTreeSet};

/// Quote assets and fiat codes: a pair's right side, never the coin a notice is about.
const QUOTES: &[&str] = &[
    "USDT", "USDC", "FDUSD", "TUSD", "USD1", "RWUSD", "BUSD", "USDE", "DAI", "USD", "U", "EUR",
    "TRY", "BRL", "JPY", "ARS", "MXN", "COP", "PLN", "ZAR", "UAH", "GBP",
];
/// Capitals of a title that are words, not tickers (a bracket or a contract symbol still names them).
const WORDS: &[&str] = &[
    "AI", "VIP", "APAC", "US", "UK", "EU", "ETF", "API", "ADR", "P2P", "UTC", "NFT", "ID", "APY",
    "APR", "NEW", "PAY", "ALL", "IN", "ON", "AT", "TO", "FOR", "OFF", "GO", "ME", "PK",
];
const DAY_MS: i64 = 86_400_000;
/// a time of effect further than this from the release is another story
const EFFECT_REACH_MS: i64 = 30 * DAY_MS;

/// The contracts of the store, and every name a notice can call them by.
#[derive(Debug, Default)]
pub struct Universe {
    contracts: BTreeSet<String>,
    by_base: BTreeMap<String, Vec<String>>,
}

impl Universe {
    pub fn new<'a>(contracts: impl IntoIterator<Item = &'a str>) -> Universe {
        let mut u = Universe::default();
        for c in contracts {
            let Some(base) = base_of(c) else { continue };
            u.contracts.insert(c.to_string());
            u.by_base.entry(base.into()).or_default().push(c.into());
            for mult in ["1000000", "1000", "1M"] {
                if let Some(short) = base.strip_prefix(mult) {
                    u.by_base.entry(short.into()).or_default().push(c.into());
                    break;
                }
            }
        }
        u
    }

    fn base(&self, name: &str) -> &[String] {
        if QUOTES.contains(&name) {
            return &[];
        }
        self.by_base.get(name).map_or(&[], Vec::as_slice)
    }

    fn contract(&self, name: &str) -> Option<&str> {
        let c = self.contracts.get(name)?;
        (!base_of(c).is_some_and(|b| QUOTES.contains(&b))).then_some(c.as_str())
    }
}

fn base_of(contract: &str) -> Option<&str> {
    contract
        .strip_suffix("USDT")
        .or_else(|| contract.strip_suffix("USDC"))
        .filter(|b| !b.is_empty())
}

/// Words of a line; `/` stays inside a word, so a pair is one word.
fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split(|c: char| !(c.is_alphanumeric() || c == '/'))
        .filter(|w| !w.is_empty())
}

/// Capitals (or letters without a case) only: how a ticker is written.
fn ticker_like(w: &str) -> bool {
    w.chars().any(char::is_alphabetic) && !w.chars().any(char::is_lowercase)
}

/// The text inside `( … )`, if it is one word.
fn bracketed(line: &str) -> impl Iterator<Item = &str> {
    line.split(['(', '（'])
        .skip(1)
        .filter_map(|rest| rest.split([')', '）']).next())
        .map(str::trim)
        .filter(|w| !w.is_empty() && !w.contains(' ') && ticker_like(w))
}

/// Contracts a line names: symbols, pairs, bracketed tickers, and the first cell of a table row.
pub(crate) fn line_coins(u: &Universe, line: &str, out: &mut BTreeSet<String>) {
    for w in words(line) {
        if let Some((left, right)) = w.split_once('/') {
            if ticker_like(left) && ticker_like(right) {
                out.extend(u.base(left).iter().cloned());
            }
        } else if let Some(c) = u.contract(w) {
            out.insert(c.into());
        }
    }
    for w in bracketed(line) {
        out.extend(u.base(w).iter().cloned());
    }
    if let Some((cell, _)) = line.split_once(" | ") {
        let cell = cell.trim();
        if ticker_like(cell) {
            out.extend(u.base(cell).iter().cloned());
        }
    }
}

/// Contracts the title names: what `line_coins` finds and every bare ticker.
pub fn title_coins(u: &Universe, title: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    line_coins(u, title, &mut out);
    for w in words(title).flat_map(|w| w.split('/')) {
        if w.chars().count() >= 2 && ticker_like(w) && !WORDS.contains(&w) {
            out.extend(u.base(w).iter().cloned());
        }
    }
    out
}

/// Contracts the body names.
pub fn body_coins(u: &Universe, body: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut lines = body.lines().peekable();
    while let Some(line) = lines.next() {
        line_coins(u, line, &mut out);
        // a table cell that holds a paragraph ends its line before the `|`: the next line starts with it
        if lines.peek().is_some_and(|n| n.starts_with('|')) && !line.starts_with('|') {
            for cell in line.split(',').map(str::trim) {
                if ticker_like(cell) {
                    out.extend(u.base(cell).iter().cloned());
                }
            }
        }
    }
    out
}

/// `YYYY-MM-DD HH:MM` at the start of `s`, as UTC ms.
pub(crate) fn stamp_at(s: &str) -> Option<i64> {
    let head = s.get(..16)?;
    chrono::NaiveDateTime::parse_from_str(head, "%Y-%m-%d %H:%M")
        .ok()
        .map(|t| t.and_utc().timestamp_millis())
}

/// The times of effect a line says in UTC, from the release to 30 days after it.
pub(crate) fn line_times(line: &str, release: i64) -> Vec<i64> {
    if !line.contains("UTC") {
        return Vec::new();
    }
    line.match_indices("20")
        .filter_map(|(at, _)| line.get(at..).and_then(stamp_at))
        .filter(|t| (release..=release + EFFECT_REACH_MS).contains(t))
        .collect()
}

/// The times of effect for one coin: of the lines that name it; none there - the first of the text.
pub fn effect_times(u: &Universe, text: &str, release: i64, coin: &str) -> Vec<i64> {
    let mut own = BTreeSet::new();
    let mut first = None;
    for line in text.lines() {
        let times = line_times(line, release);
        if times.is_empty() {
            continue;
        }
        first = first.or_else(|| times.first().copied());
        let mut named = title_coins(u, line);
        line_coins(u, line, &mut named);
        if named.contains(coin) {
            own.extend(times);
        }
    }
    if own.is_empty() {
        own.extend(first);
    }
    own.into_iter().collect()
}

/// The kind of a notice by its catalogue and title; the first rule that fits.
pub fn kind(catalog: i64, title: &str) -> &'static str {
    let t = title.to_lowercase();
    let has = |k: &str| t.contains(k);
    if has("will list") && catalog != 161 && !has("delist") {
        "list_spot"
    } else if has("monitoring tag") || has("seed tag") {
        "tag"
    } else if catalog == 161 || has("delist") {
        // «ALPHA» is also a ticker: only the product's own name makes a removal from Binance Alpha
        if has("binance alpha") {
            "alpha_remove"
        } else if has("futures") || has("perpetual") {
            "delist_futures"
        } else if has("trading pair") {
            "pair_removal"
        } else if has("margin") {
            "delist_margin"
        } else if has("delist") {
            "delist_spot"
        } else {
            "delist_other"
        }
    } else if has("margin tier") || has("leverage") {
        "tiers_leverage"
    } else if has("price index") {
        "index"
    } else if (has("futures") || has("perpetual")) && has("launch") {
        "list_futures"
    } else if has("tick size")
        || has("funding")
        || has("collateral ratio")
        || has("price cap")
        || has("trading rules")
    {
        "rules"
    } else if has("alpha") || has("airdrop") || has("launchpool") || has("hodler") {
        "alpha_airdrop"
    } else if catalog == 93 {
        "campaign"
    } else if catalog == 157 {
        "maintenance"
    } else if has("will add") || has("adds") {
        "add_pairs_services"
    } else if has("futures") {
        "futures_news"
    } else {
        "other"
    }
}
