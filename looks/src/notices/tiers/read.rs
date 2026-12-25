//! One post on leverage and margin tiers: which contract, the time the change takes effect, whether open positions are touched,
//! the old and the new table.

use crate::notices::parse::line_times;

/// one percent, one dollar and so on, in units of 1e-8
const ONE: i64 = 100_000_000;
/// the position at which the maintenance rates are compared, $
const AT_USD: u64 = 50_000;
/// a post may say a time up to this long before its own release: it is read, and then dropped as not known beforehand
const BACK_MS: i64 = 10 * 86_400_000;

fn times_of(line: &str, release: i64) -> Vec<i64> {
    line_times(line, release - BACK_MS)
}

/// `At <time>: <contracts>` or `<time> (UTC): <contracts>`: the contracts stand after their time.
fn listed_after(lower: &str) -> bool {
    lower.starts_with("at ") || lower.starts_with(|c: char| c.is_ascii_digit())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tier {
    /// the highest leverage of the tier
    pub lev: u32,
    /// the largest notional of the tier, $
    pub cap: u64,
    /// maintenance rate, % in units of 1e-8
    pub mmr: i64,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub symbol: String,
    pub t: Option<i64>,
    pub affected: Option<bool>,
    pub old: Vec<Tier>,
    pub new: Vec<Tier>,
    /// a row could not be given a side, or a side's leverage runs out of order
    pub unsure: bool,
}

#[derive(Default)]
pub struct Post {
    pub blocks: Vec<Block>,
    /// table headers of COIN-M contracts, left out
    pub coin_m: usize,
}

struct Section {
    t: Option<i64>,
    affected: Option<bool>,
}

/// Full contract names a line says: `TIAUSDT`, `BTCUSDC`.
pub fn symbols(line: &str) -> Vec<String> {
    // some contracts are named in Chinese
    let part = |c: char| {
        c.is_ascii_uppercase()
            || c.is_ascii_digit()
            || c == '_'
            || ('\u{4e00}'..='\u{9fff}').contains(&c)
    };
    line.split(|c: char| !part(c))
        .filter(|w| {
            ["USDT", "USDC", "BUSD"]
                .iter()
                .any(|q| w.len() > q.len() && w.ends_with(q))
        })
        .map(str::to_string)
        .collect()
}

fn affected(lower: &str) -> Option<bool> {
    if lower.contains("not be affected") {
        Some(false)
    } else if lower.contains("will be affected") {
        Some(true)
    } else {
        None
    }
}

/// A sentence that says when tiers change (not a funding one).
fn about_change(lower: &str) -> bool {
    !lower.contains("funding")
        && [
            "leverage",
            "margin tier",
            "effective time",
            "will also update",
            "will update",
        ]
        .iter()
        .any(|w| lower.contains(w))
        || lower.starts_with("at ")
        || !lower.contains("funding")
            && lower.starts_with(|c: char| c.is_ascii_digit())
            && lower.contains("perpetual contract")
}

#[derive(Clone, Copy)]
enum Cell {
    Lev(u32),
    /// the notional a tier starts after and the largest it holds
    Cap(u64, u64),
    Mmr(i64),
    Gone,
}

fn digits(s: &str) -> Option<u64> {
    let whole = s.split('.').next()?;
    let d: String = whole.chars().filter(char::is_ascii_digit).collect();
    d.parse().ok()
}

/// `0 < Position ≤ 5,000` -> (0, 5 000).
fn range_of(s: &str) -> Option<(u64, u64)> {
    if !s.contains('≤') && !s.contains('=') && s.contains('>') {
        return Some((digits(s.rsplit('>').next()?)?, u64::MAX));
    }
    let lower = s.split_once('<').and_then(|p| digits(p.0)).unwrap_or(0);
    Some((lower, digits(s.rsplit(['≤', '=']).next()?)?))
}

fn mmr_of(s: &str) -> Option<i64> {
    let s = s.strip_suffix('%')?.trim();
    let (whole, part) = s.split_once('.').unwrap_or((s, ""));
    // `0.65.00%` stands in one post: the digits before the second point
    let part = part.split('.').next().unwrap_or_default();
    let whole: i64 = whole.parse().ok()?;
    let part = format!("{part:0<8}");
    let part: i64 = part.get(..8)?.parse().ok()?;
    Some(whole * ONE + part)
}

fn cell(line: &str) -> Option<Cell> {
    let s = line.trim_start_matches('|').trim();
    if ["n/a", "na", "nil", "-"]
        .iter()
        .any(|w| s.eq_ignore_ascii_case(w))
    {
        return Some(Cell::Gone);
    }
    if s.ends_with('%') {
        return mmr_of(s).map(Cell::Mmr);
    }
    if s.to_lowercase().contains("position") {
        return if s.contains('<') || s.contains('>') || s.contains('≤') {
            range_of(s).map(|r| Cell::Cap(r.0, r.1))
        } else {
            None
        };
    }
    let lev = s.strip_suffix('x')?;
    let top = lev.rsplit(['-', '–', '~']).next()?.trim();
    top.parse().ok().map(Cell::Lev)
}

/// A tier with the notional it starts after.
type Step = (u64, Tier);

/// A tier of a row, or a blank standing where one side's tier would be.
#[derive(Clone, Copy)]
enum Item {
    Tier(Step),
    Blank,
}

fn items(cells: &[Cell]) -> Vec<Item> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&c) = cells.get(i) {
        match (c, cells.get(i + 1), cells.get(i + 2)) {
            (Cell::Lev(lev), Some(&Cell::Cap(from, cap)), Some(&Cell::Mmr(mmr))) => {
                out.push(Item::Tier((from, Tier { lev, cap, mmr })));
                i += 3;
            }
            (Cell::Gone, ..) => {
                if !matches!(out.last(), Some(Item::Blank)) {
                    out.push(Item::Blank);
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    out
}

/// Whether `step` can stand in `side`: it touches a tier there, overlaps none and keeps the leverage falling.
fn fits(side: &[Step], step: Step) -> bool {
    let (from, t) = step;
    let in_order = side.iter().all(|&(f, s)| {
        if f < from {
            s.cap <= from && s.lev >= t.lev
        } else {
            t.cap <= f && s.lev <= t.lev
        }
    });
    in_order && side.iter().any(|&(f, s)| s.cap == from || f == t.cap)
}

/// Whether the leverage never rises along the side.
fn falling(side: &[Step]) -> bool {
    side.windows(2)
        .all(|w| !matches!(w, [a, b] if b.1.lev > a.1.lev))
}

#[derive(Default)]
struct Table {
    /// old and new
    sides: [Vec<Step>; 2],
    /// a tier alone in its row: the other cell is spanned from above, its side is not written
    loose: Vec<Step>,
    /// the side that was written blank
    blank: [bool; 2],
}

impl Table {
    fn row(&mut self, cells: &[Cell]) {
        let [old, new] = &mut self.sides;
        match *items(cells).as_slice() {
            [Item::Tier(a), Item::Tier(b), ..] => {
                old.push(a);
                new.push(b);
            }
            [Item::Blank, Item::Tier(b), ..] => {
                new.push(b);
                self.blank[0] = true;
            }
            [Item::Tier(a), Item::Blank, ..] => {
                old.push(a);
                self.blank[1] = true;
            }
            [Item::Tier(a)] => self.loose.push(a),
            _ => {}
        }
    }

    fn is_empty(&self) -> bool {
        self.loose.is_empty() && self.sides.iter().all(Vec::is_empty)
    }

    /// Gives every loose tier the only side it fits; `(old, new, unsure)`.
    fn settle(mut self) -> (Vec<Tier>, Vec<Tier>, bool) {
        loop {
            let [old, new] = &self.sides;
            let found = self.loose.iter().enumerate().find_map(|(i, &step)| {
                let side = match (fits(old, step), fits(new, step), self.blank) {
                    (true, false, _) | (true, true, [false, true]) => 0,
                    (false, true, _) | (true, true, [true, false]) => 1,
                    _ => return None,
                };
                Some((i, side))
            });
            let Some((i, side)) = found else {
                break;
            };
            let step = self.loose.remove(i);
            if let Some(s) = self.sides.get_mut(side) {
                s.push(step);
            }
        }
        let mut unsure = !self.loose.is_empty();
        let [old, new] = self.sides.map(|mut side| {
            // a post may mistype one bound of a tier: the order has to hold by the other
            side.sort_by_key(|s| s.1.cap);
            let by_cap = falling(&side);
            side.sort_by_key(|s| s.0);
            unsure |= !by_cap && !falling(&side);
            side.into_iter().map(|s| s.1).collect()
        });
        (old, new, unsure)
    }
}

struct Open {
    symbols: Vec<String>,
    table: Table,
    cells: Vec<Cell>,
    /// opened by a `<time>: <contracts>` line, which may be a list with no table of its own
    listed: bool,
}

impl Open {
    fn new(symbols: Vec<String>, listed: bool) -> Open {
        Open {
            symbols,
            table: Table::default(),
            cells: Vec::new(),
            listed,
        }
    }

    fn end_row(&mut self) {
        self.table.row(&self.cells);
        self.cells.clear();
    }
}

#[derive(Default)]
struct Reader {
    sections: Vec<Section>,
    /// a contract named in a sentence -> its section
    named: Vec<(String, usize)>,
    /// every word on open positions the post says, wherever it stands
    said: Vec<bool>,
    /// (old time, new time) of an amendment
    moved: Vec<(i64, i64)>,
    open: Option<Open>,
    blocks: Vec<(Block, Option<usize>)>,
    coin_m: usize,
}

impl Reader {
    fn close(&mut self) {
        let Some(mut o) = self.open.take() else {
            return;
        };
        o.end_row();
        if o.listed && o.table.is_empty() {
            return;
        }
        let (old, new, unsure) = o.table.settle();
        let latest = self.sections.len().checked_sub(1);
        for symbol in o.symbols {
            let own = self.named.iter().rev().find(|n| n.0 == symbol).map(|n| n.1);
            let block = Block {
                symbol,
                t: None,
                affected: None,
                old: old.clone(),
                new: new.clone(),
                unsure,
            };
            self.blocks.push((block, own.or(latest)));
        }
    }

    /// A sentence with times: each time takes the contracts named before it (after it in an `At T:` line).
    fn sentence(&mut self, line: &str, lower: &str, times: &[i64], release: i64) {
        if lower.contains("instead of") {
            if let [new, old] = *times {
                self.moved.push((old, new));
                return;
            }
        }
        self.close();
        let says = affected(lower);
        self.said.extend(says);
        let norm = line.replace(" at ", " ");
        let mut segments = Vec::new();
        let mut from = 0;
        for (at, mark) in norm.match_indices("UTC") {
            let end = at + mark.len();
            segments.push(norm.get(from..end).unwrap_or_default());
            from = end;
        }
        let tail = norm.get(from..).unwrap_or_default();
        let after = listed_after(lower);
        let count = segments.len();
        for (i, seg) in segments.iter().enumerate() {
            let Some(&t) = times_of(seg, release).first() else {
                continue;
            };
            let names = if after {
                symbols(segments.get(i + 1).copied().unwrap_or(tail))
            } else {
                symbols(seg)
            };
            self.sections.push(Section {
                t: Some(t),
                affected: says,
            });
            let at = self.sections.len() - 1;
            self.named.extend(names.into_iter().map(|n| (n, at)));
        }
        if count > 1 {
            // several times in one sentence: a table of a contract it does not name has no time
            self.sections.push(Section {
                t: None,
                affected: says,
            });
        }
    }

    fn line(&mut self, line: &str, release: i64) {
        let line = line.trim_start_matches('•').trim_start();
        let lower = line.to_lowercase();
        let norm = line.replace(" at ", " ");
        let times = times_of(&norm, release);
        if !times.is_empty() && about_change(&lower) {
            self.sentence(line, &lower, &times, release);
            let heads = line.starts_with(|c: char| c.is_ascii_digit())
                && line.contains("Perpetual Contract")
                && !lower.contains("will");
            if heads && !symbols(line).is_empty() {
                self.open = Some(Open::new(symbols(line), true));
            }
            return;
        }
        if let Some(says) = affected(&lower) {
            self.said.push(says);
            let from = self.sections.len().saturating_sub(1);
            if let Some(s) = self.sections.get_mut(from) {
                s.affected.get_or_insert(says);
            }
            return;
        }
        // a heading that lists a dozen contracts is long, and ends with its bracket
        let header = (line.len() < 160 || line.ends_with(')'))
            && line.contains("Perpetual Contract")
            && !lower.contains("will")
            && !symbols(line).is_empty()
            || line.len() < 60 && line.contains("COIN-M Perpetual Contract");
        if header {
            self.close();
            if line.contains("COIN-M") && !line.contains("USDⓈ-M") {
                self.coin_m += 1;
            } else {
                self.open = Some(Open::new(symbols(line), false));
            }
            return;
        }
        if let Some(o) = self.open.as_mut() {
            if line == "|" {
                o.end_row();
            } else if let Some(c) = cell(line) {
                o.cells.push(c);
            }
        }
    }
}

pub fn post(text: &str, release: i64) -> Post {
    let mut r = Reader::default();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        r.line(line, release);
    }
    r.close();
    // a sentence about the whole post may stand before every table and after none
    let only = match r.sections.as_slice() {
        [one] => Some((one.t, one.affected)),
        _ => None,
    };
    let one_word = r
        .said
        .first()
        .copied()
        .filter(|&f| r.said.iter().all(|&a| a == f));
    let blocks = r
        .blocks
        .into_iter()
        .map(|(mut b, at)| {
            let s = at.and_then(|i| r.sections.get(i));
            let t = s.and_then(|s| s.t).or(only.and_then(|o| o.0));
            b.t = t.map(|t| r.moved.iter().find(|m| m.0 == t).map_or(t, |m| m.1));
            b.affected = s.and_then(|s| s.affected).or(one_word);
            b
        })
        .collect();
    Post {
        blocks,
        coin_m: r.coin_m,
    }
}

/// The largest notional a position of leverage `lev` may have.
pub fn cap_at(tiers: &[Tier], lev: u32) -> u64 {
    tiers
        .iter()
        .filter(|t| t.lev >= lev)
        .map(|t| t.cap)
        .max()
        .unwrap_or(0)
}

/// The maintenance rate of a position of `usd`; past the last tier - the rate of the last.
pub fn mmr_at(tiers: &[Tier], usd: u64) -> Option<i64> {
    tiers
        .iter()
        .filter(|t| t.cap >= usd)
        .min_by_key(|t| t.cap)
        .or_else(|| tiers.iter().max_by_key(|t| t.cap))
        .map(|t| t.mmr)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Tighter,
    Looser,
    Mixed,
    /// neither of the two measures moves
    Same,
    /// a side of the table was not read
    Unread,
}

impl Class {
    pub fn word(self) -> &'static str {
        match self {
            Class::Tighter => "tighter",
            Class::Looser => "looser",
            Class::Mixed => "mixed",
            Class::Same => "same",
            Class::Unread => "unknown",
        }
    }
}

/// By the largest notional at the old top leverage and the maintenance rate at 50 000 $.
pub fn class(old: &[Tier], new: &[Tier]) -> Class {
    let Some(top) = old.iter().map(|t| t.lev).max() else {
        return Class::Unread;
    };
    let (Some(a), Some(b)) = (mmr_at(old, AT_USD), mmr_at(new, AT_USD)) else {
        return Class::Unread;
    };
    let (c, d) = (cap_at(old, top), cap_at(new, top));
    match (d < c || b > a, d > c || b < a) {
        (true, false) => Class::Tighter,
        (false, true) => Class::Looser,
        (true, true) => Class::Mixed,
        (false, false) => Class::Same,
    }
}
