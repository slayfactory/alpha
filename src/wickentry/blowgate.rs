//! TK-1125, the gate of the short windows around blows (`blowlist.rs`): the run of one cell with the selector off over them against the run of the same cell over the 2 h windows. Counts only: the only columns read of
//! `fills.tsv` are the entry's and the exit's time and price, never a result. A fill of the new run inside an old window while the coin was armed must be an old fill; every other new fill is described by counts alone
//! (month and side, the traded $ of the coin the day before, the coins, the busiest day, the hour after a listing).

use super::filter::STEP;
use super::grid::Selector;
use super::io::read_ctx;
use super::retune::driver::parse_blocks;
use super::run::{LAT, T0_MS, WARM};
use super::scan::sec_of;
use crate::breakout::xgrid::xcols::date_of_day;
use crate::wickwalk::tape::DAY_MS;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// What `alpha-wickentry blow-gate` reads.
#[derive(clap::Args, Debug)]
pub struct GateArgs {
    /// the run over the 2 h windows (`fills.tsv`, `blow-orders.tsv`)
    #[arg(long)]
    pub old_run: PathBuf,
    /// its context root (`<dir>/<block>/`)
    #[arg(long)]
    pub old_ctx: PathBuf,
    /// the run over the short windows
    #[arg(long)]
    pub new_run: PathBuf,
    /// the cell of both runs
    #[arg(long)]
    pub cell: u32,
    #[arg(long)]
    pub blocks: String,
    /// the hour-rank bound of the old run's selector (`topn` of its cell) and its arming (`minutes:wicks`)
    #[arg(long, default_value_t = 25)]
    pub topn: i64,
    #[arg(long, default_value = "2880:0")]
    pub arm: String,
    /// coins left out of the comparison
    #[arg(long, default_value = "LYNUSDT")]
    pub exclude: String,
    /// `days.tsv` and `coins.tsv` of the list
    #[arg(long)]
    pub list: PathBuf,
    /// the counts, also printed
    #[arg(long)]
    pub out: PathBuf,
}

/// A lot: (coin, side, rung, entry time).
pub type Key = (u32, i8, u32, i64);

/// One lot as the gate compares it: the entry price and the exit's time and price, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lot {
    pub p_in: String,
    pub t_out: String,
    pub p_out: String,
    /// the blow it came from (`blow-orders.tsv`)
    pub t_blow: i64,
    /// its largest move in 1 s until the order was in the book (`max1s_pct`) is `BIG_MOVE_PCT` or more
    pub big: bool,
}

pub const BIG_MOVE_PCT: f64 = 5.0;

fn table<'a>(text: &'a str, cols: &[&str]) -> Result<impl Iterator<Item = Vec<&'a str>>> {
    let mut lines = text.lines();
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("an empty table"))?
        .split('\t')
        .collect();
    let at: Vec<usize> = cols
        .iter()
        .map(|c| {
            head.iter()
                .position(|h| h == c)
                .ok_or_else(|| anyhow!("no column {c}"))
        })
        .collect::<Result<_>>()?;
    Ok(lines.filter(|l| !l.is_empty()).map(move |l| {
        let f: Vec<&str> = l.split('\t').collect();
        at.iter()
            .map(|&i| f.get(i).copied().unwrap_or(""))
            .collect()
    }))
}

fn side(s: &str) -> Result<i8> {
    Ok(if s.parse::<f64>()? > 0.0 { 1 } else { -1 })
}

/// The lots of one cell of a run, each with the time of its blow; the filled orders by (coin, side, rung, `t_gone`). The run's tables name a coin by its symbol: `ids` gives its number, a symbol in `exclude` is left out.
pub fn read_lots(
    run: &Path,
    cell: u32,
    ids: &HashMap<String, u32>,
    exclude: &str,
) -> Result<BTreeMap<Key, Lot>> {
    let read = |name: &str| {
        fs::read_to_string(run.join(name))
            .with_context(|| format!("read {}", run.join(name).display()))
    };
    let cell = cell.to_string();
    let id = |sym: &str| -> Result<Option<u32>> {
        if exclude.split(',').any(|x| x == sym) {
            return Ok(None);
        }
        ids.get(sym)
            .copied()
            .map(Some)
            .ok_or_else(|| anyhow!("{sym}: a coin the list does not have"))
    };
    let mut blow: HashMap<Key, (i64, bool)> = HashMap::new();
    let text = read("blow-orders.tsv")?;
    for f in table(
        &text,
        &[
            "cell",
            "coin",
            "sd",
            "rung",
            "t_blow_ms",
            "t_gone_ms",
            "gone",
            "max1s_pct",
        ],
    )? {
        let [c, coin, sd, rung, t_blow, t_gone, gone, max1s] = f.as_slice() else {
            bail!("blow-orders.tsv: a short row");
        };
        if *c != cell || *gone != "filled" {
            continue;
        }
        if let Some(coin) = id(coin)? {
            blow.insert(
                (coin, side(sd)?, rung.parse()?, t_gone.parse()?),
                (
                    t_blow.parse()?,
                    max1s.parse::<f64>().is_ok_and(|x| x >= BIG_MOVE_PCT),
                ),
            );
        }
    }
    let text = read("fills.tsv")?;
    let mut lots = BTreeMap::new();
    for f in table(
        &text,
        &[
            "cell", "coin", "sd", "rung", "t_in_ms", "p_in", "t_out_ms", "p_out",
        ],
    )? {
        let [c, coin, sd, rung, t_in, p_in, t_out, p_out] = f.as_slice() else {
            bail!("fills.tsv: a short row");
        };
        if *c != cell {
            continue;
        }
        let Some(coin) = id(coin)? else {
            continue;
        };
        let key: Key = (coin, side(sd)?, rung.parse()?, t_in.parse()?);
        let (t_blow, big) = *blow
            .get(&key)
            .ok_or_else(|| anyhow!("fill {key:?}: no filled order of it"))?;
        let lot = Lot {
            p_in: (*p_in).to_string(),
            t_out: (*t_out).to_string(),
            p_out: (*p_out).to_string(),
            t_blow,
            big,
        };
        if lots.insert(key, lot).is_some() {
            bail!("two lots at {key:?}");
        }
    }
    Ok(lots)
}

/// What the selector reads of a coin: the wick times and the hour ranks.
type CoinSel = (Vec<i64>, Vec<i16>);

/// The old windows of the coins with what the selector reads of them.
pub struct OldWins {
    /// per coin: (D, wend, the context the window is from), by D
    wins: HashMap<u32, Vec<(i64, i64, usize)>>,
    /// per context: coin -> (wick times, hour ranks)
    ctx: Vec<HashMap<u32, CoinSel>>,
}

impl OldWins {
    pub fn read(root: &Path, keys: &[String], exclude: &str) -> Result<OldWins> {
        let mut o = OldWins {
            wins: HashMap::new(),
            ctx: Vec::new(),
        };
        for (i, key) in keys.iter().enumerate() {
            let mut m = HashMap::new();
            for c in read_ctx(&root.join(key), &[])? {
                if exclude.split(',').any(|x| x == c.sym) {
                    continue;
                }
                o.wins
                    .entry(c.coin)
                    .or_default()
                    .extend(c.wins.iter().map(|w| (w.d, w.wend, i)));
                m.insert(c.coin, (c.tk, c.rank));
            }
            o.ctx.push(m);
        }
        for w in o.wins.values_mut() {
            w.sort_unstable();
        }
        Ok(o)
    }

    /// Did the coin have any old window at all?
    #[must_use]
    pub fn has(&self, coin: u32) -> bool {
        self.wins.contains_key(&coin)
    }

    /// Was the blow at `t` of `coin` inside an old window, and was the coin armed then: (inside, armed).
    #[must_use]
    pub fn at(&self, coin: u32, t: i64, sel: &Selector) -> (bool, bool) {
        let mut inside = false;
        for &(d, wend, ci) in self.wins.get(&coin).map_or(&[][..], Vec::as_slice) {
            if d > t {
                break;
            }
            if t > wend {
                continue;
            }
            inside = true;
            // the engine's own second: the grid of the window at phase 0, the order delay taken off
            let w0 = (d - WARM).div_euclid(STEP) * STEP;
            let us = w0 + sec_of(t, LAT, w0) * STEP;
            let armed = self
                .ctx
                .get(ci)
                .and_then(|m| m.get(&coin))
                .is_some_and(|(tk, rank)| sel.armed_at(us, tk, rank, T0_MS));
            if armed {
                return (true, true);
            }
        }
        (inside, false)
    }
}

/// The counts of the comparison.
#[derive(Default, Debug)]
pub struct Cmp {
    pub old: usize,
    pub new: usize,
    pub matched: usize,
    /// the same entry, another entry price or exit
    pub differ: Vec<Key>,
    pub only_old: Vec<Key>,
    /// new fills inside an old window while the coin was armed that the old run does not have
    pub only_new_in: Vec<Key>,
    /// new fills inside an old window while the coin was not armed
    pub unarmed: Vec<Key>,
    /// new fills outside every old window
    pub outside: Vec<Key>,
}

pub fn compare(
    old: &BTreeMap<Key, Lot>,
    new: &BTreeMap<Key, Lot>,
    place: &dyn Fn(u32, i64) -> (bool, bool),
) -> Cmp {
    let mut c = Cmp {
        old: old.len(),
        new: new.len(),
        ..Cmp::default()
    };
    for (k, o) in old {
        match new.get(k) {
            Some(n) if (&n.p_in, &n.t_out, &n.p_out) == (&o.p_in, &o.t_out, &o.p_out) => {
                c.matched += 1;
            }
            Some(_) => c.differ.push(*k),
            None => c.only_old.push(*k),
        }
    }
    for (k, n) in new {
        if old.contains_key(k) {
            continue;
        }
        match place(k.0, n.t_blow) {
            (true, true) => c.only_new_in.push(*k),
            (true, false) => c.unarmed.push(*k),
            (false, _) => c.outside.push(*k),
        }
    }
    c
}

/// Why a lot of one run alone can be: the other run has an order of the same coin and side whose blow is within the quiet minute before (it took the minute), else unknown.
fn cause(k: &Key, t_blow: i64, other: &BTreeMap<Key, Lot>) -> String {
    let near = other
        .iter()
        .filter(|(o, l)| o.0 == k.0 && o.1 == k.1 && (t_blow - 60_000..t_blow).contains(&l.t_blow))
        .map(|(_, l)| l.t_blow)
        .max();
    match near {
        Some(t) => format!(
            "the other run has a blow of the coin and side {} ms earlier",
            t_blow - t
        ),
        None => "no lot of the coin and side in the minute before".to_string(),
    }
}

fn read_tsv_map(path: &Path, cols: [&str; 3]) -> Result<Vec<(u32, i64, f64)>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut out = Vec::new();
    for f in table(&text, &cols)? {
        let [a, b, c] = f.as_slice() else {
            bail!("{}: a short row", path.display());
        };
        out.push((a.parse()?, b.parse()?, c.parse()?));
    }
    Ok(out)
}

/// The counts about the new fills the old run does not have (item 6): the coin's traded $ the day before, the coins, the busiest day, the hour after a listing.
fn quality(
    s: &mut String,
    keys: &[Key],
    usd: &HashMap<(u32, i64), f64>,
    listed: &HashMap<u32, i64>,
) -> Result<()> {
    let n = keys.len();
    let share = |k: usize| format!("{k} ({:.1} %)", 100.0 * count(k) / count(n.max(1)));
    for bound in [5e6, 20e6, 70e6] {
        let under = keys
            .iter()
            .filter(|k| {
                usd.get(&(k.0, k.3.div_euclid(DAY_MS) - 1))
                    .is_some_and(|&v| v < bound)
            })
            .count();
        writeln!(
            s,
            "new fills of a coin that traded under {} M$ the day before (tick store, sum of price x quantity): {}",
            bound / 1e6,
            share(under)
        )?;
    }
    let none = keys
        .iter()
        .filter(|k| !usd.contains_key(&(k.0, k.3.div_euclid(DAY_MS) - 1)))
        .count();
    writeln!(
        s,
        "of them with no file for the day before: {}",
        share(none)
    )?;
    let coins: BTreeSet<u32> = keys.iter().map(|k| k.0).collect();
    writeln!(s, "coins: {}", coins.len())?;
    let mut day: BTreeMap<i64, usize> = BTreeMap::new();
    for k in keys {
        *day.entry(k.3.div_euclid(DAY_MS)).or_default() += 1;
    }
    if let Some((d, k)) = day.iter().max_by_key(|x| *x.1) {
        writeln!(s, "the busiest day {}: {}", date_of_day(*d), share(*k))?;
    }
    let fresh = keys
        .iter()
        .filter(|k| {
            listed
                .get(&k.0)
                .is_some_and(|&t| t > 0 && (0..=3_600_000).contains(&(k.3 - t)))
        })
        .count();
    writeln!(s, "within 1 h of a listing's first print: {}", share(fresh))?;
    Ok(())
}

fn count(n: usize) -> f64 {
    u32::try_from(n).map_or(f64::INFINITY, f64::from)
}

/// The new fills by group (N: the coin had no old window at all; H: a coin of the old windows at another hour), month and side, those of a big move apart.
fn groups(
    s: &mut String,
    keys: &[Key],
    new: &BTreeMap<Key, Lot>,
    in_old: &dyn Fn(u32) -> bool,
) -> Result<()> {
    let mut by: BTreeMap<(char, String, i8), [usize; 2]> = BTreeMap::new();
    let mut coins: BTreeSet<(char, u32)> = BTreeSet::new();
    for k in keys {
        let g = if in_old(k.0) { 'H' } else { 'N' };
        coins.insert((g, k.0));
        let month = date_of_day(k.3.div_euclid(DAY_MS));
        let month = month.get(..7).unwrap_or_default().to_string();
        let x = by.entry((g, month, k.1)).or_default();
        x[0] += 1;
        x[1] += usize::from(new.get(k).is_some_and(|l| l.big));
    }
    for g in ['N', 'H'] {
        let n: usize = by.iter().filter(|x| x.0 .0 == g).map(|x| x.1[0]).sum();
        let big: usize = by.iter().filter(|x| x.0 .0 == g).map(|x| x.1[1]).sum();
        let c = coins.iter().filter(|x| x.0 == g).count();
        writeln!(s, "group {g}: {n} fills of {c} coins, of them a move of {BIG_MOVE_PCT} % or more in 1 s {big}")?;
    }
    for ((g, month, sd), [n, big]) in &by {
        writeln!(
            s,
            "group {g} {month} side {sd}: {n}, of them {BIG_MOVE_PCT} % or more {big}"
        )?;
    }
    Ok(())
}

/// (minute of the day, coins, fills) of the busiest day of `keys`, the ten minutes with the most coins.
#[must_use]
pub fn busy_minutes(keys: &[Key]) -> (i64, Vec<(i64, usize, usize)>) {
    let mut day: BTreeMap<i64, usize> = BTreeMap::new();
    for k in keys {
        *day.entry(k.3.div_euclid(DAY_MS)).or_default() += 1;
    }
    let Some((&d, _)) = day.iter().max_by_key(|x| *x.1) else {
        return (0, Vec::new());
    };
    let mut min: BTreeMap<i64, (BTreeSet<u32>, usize)> = BTreeMap::new();
    for k in keys.iter().filter(|k| k.3.div_euclid(DAY_MS) == d) {
        let x = min.entry(k.3.rem_euclid(DAY_MS) / 60_000).or_default();
        x.0.insert(k.0);
        x.1 += 1;
    }
    let mut top: Vec<(i64, usize, usize)> = min.iter().map(|(&m, x)| (m, x.0.len(), x.1)).collect();
    top.sort_by_key(|&(m, coins, fills)| (std::cmp::Reverse((coins, fills)), m));
    top.truncate(10);
    (d, top)
}

/// `alpha-wickentry blow-gate`.
pub fn run(a: &GateArgs) -> Result<()> {
    let keys: Vec<String> = parse_blocks(&a.blocks)?
        .into_iter()
        .map(|b| b.key)
        .collect();
    let (m, k) = a
        .arm
        .split_once(':')
        .ok_or_else(|| anyhow!("--arm: minutes:wicks"))?;
    let sel = Selector {
        n: a.topn,
        k: k.parse()?,
        w_ms: m.parse::<i64>()? * 60_000,
    };
    let wins = OldWins::read(&a.old_ctx, &keys, &a.exclude)?;
    let coins_text = fs::read_to_string(a.list.join("coins.tsv")).context("read coins.tsv")?;
    let mut ids: HashMap<String, u32> = HashMap::new();
    let mut listed: HashMap<u32, i64> = HashMap::new();
    for f in table(&coins_text, &["coin", "sym", "listing_first_ms"])? {
        if let [c, sym, t] = f.as_slice() {
            ids.insert((*sym).to_string(), c.parse()?);
            listed.insert(c.parse()?, t.parse()?);
        }
    }
    let old = read_lots(&a.old_run, a.cell, &ids, &a.exclude)?;
    let new = read_lots(&a.new_run, a.cell, &ids, &a.exclude)?;
    let c = compare(&old, &new, &|coin, t| wins.at(coin, t, &sel));

    let mut s = String::new();
    writeln!(
        s,
        "old lots {} (without {}), new lots {}\nmatched (entry time and price, exit time and price) {}\nsame entry, another price or exit {}\nonly old {}\nonly new inside the old windows while armed {}\nnew inside an old window while not armed {}\nnew outside the old windows {}",
        c.old,
        a.exclude,
        c.new,
        c.matched,
        c.differ.len(),
        c.only_old.len(),
        c.only_new_in.len(),
        c.unarmed.len(),
        c.outside.len()
    )?;
    let names: HashMap<u32, &str> = ids.iter().map(|(s, &c)| (c, s.as_str())).collect();
    let sym = |coin: u32| names.get(&coin).copied().unwrap_or("?");
    for (name, list, from, other) in [
        ("differ", &c.differ, &old, &new),
        ("only old", &c.only_old, &old, &new),
        ("only new", &c.only_new_in, &new, &old),
    ] {
        for k in list.iter().take(40) {
            let t_blow = from.get(k).map_or(0, |l| l.t_blow);
            let exits = |m: &BTreeMap<Key, Lot>| {
                m.get(k).map_or_else(
                    || "-".to_string(),
                    |l| format!("in {} out {} at {}", l.p_in, l.p_out, l.t_out),
                )
            };
            writeln!(
                s,
                "{name}: coin {} {} sd {} rung {} t_in {} t_blow {t_blow} | old {} | new {} | {}",
                k.0,
                sym(k.0),
                k.1,
                k.2,
                k.3,
                exits(&old),
                exits(&new),
                cause(k, t_blow, other)
            )?;
        }
    }
    let mut by: BTreeMap<(String, i8), [usize; 2]> = BTreeMap::new();
    for (i, list) in [&c.outside, &c.unarmed].into_iter().enumerate() {
        for k in list {
            let month = date_of_day(k.3.div_euclid(DAY_MS));
            let month = month.get(..7).unwrap_or_default().to_string();
            if let Some(x) = by.entry((month, k.1)).or_default().get_mut(i) {
                *x += 1;
            }
        }
    }
    for ((month, sd), [out, unarmed]) in &by {
        writeln!(
            s,
            "new {month} side {sd}: outside the old windows {out}, inside and not armed {unarmed}"
        )?;
    }
    let usd: HashMap<(u32, i64), f64> =
        read_tsv_map(&a.list.join("days.tsv"), ["coin", "day", "usd"])?
            .into_iter()
            .map(|(c, d, v)| ((c, d), v))
            .collect();
    let mut fresh: Vec<Key> = c.outside.clone();
    fresh.extend(&c.unarmed);
    fresh.sort_unstable();
    quality(&mut s, &fresh, &usd, &listed)?;
    groups(&mut s, &fresh, &new, &|coin| wins.has(coin))?;
    let (day, minutes) = busy_minutes(&fresh);
    for (m, coins, fills) in minutes {
        writeln!(
            s,
            "busy minute of {} {:02}:{:02}: coins {coins}, fills {fills}",
            date_of_day(day),
            m / 60,
            m % 60
        )?;
    }
    print!("{s}");
    fs::write(&a.out, s).with_context(|| format!("write {}", a.out.display()))?;
    Ok(())
}

/// What `alpha-wickentry blow-diff` reads: two runs of one cell (grid by grid), and optionally a third to say which of the two it sides with.
#[derive(clap::Args, Debug)]
pub struct DiffArgs {
    #[arg(long, value_delimiter = ',')]
    pub a: Vec<PathBuf>,
    #[arg(long, value_delimiter = ',')]
    pub b: Vec<PathBuf>,
    #[arg(long, value_delimiter = ',')]
    pub against: Vec<PathBuf>,
    #[arg(long)]
    pub cell: u32,
    #[arg(long, default_value = "LYNUSDT")]
    pub exclude: String,
    /// sum `net_usd` as well: only for two runs over the 2 h windows (their money has been read)
    #[arg(long)]
    pub money: bool,
}

/// (coin, side, rung, entry time) -> (entry price, exit time, exit price) and the lot's net $.
type Exits = BTreeMap<(String, i8, u32, i64), ([String; 3], f64)>;

fn read_exits(run: &Path, cell: u32, exclude: &str, money: bool) -> Result<Exits> {
    let path = run.join("fills.tsv");
    let text = fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
    let cell = cell.to_string();
    let mut cols = vec![
        "cell", "coin", "sd", "rung", "t_in_ms", "p_in", "t_out_ms", "p_out",
    ];
    if money {
        cols.push("net_usd");
    }
    let mut m = Exits::new();
    for f in table(&text, &cols)? {
        let [c, coin, sd, rung, t_in, p_in, t_out, p_out, rest @ ..] = f.as_slice() else {
            bail!("{}: a short row", path.display());
        };
        if *c != cell || exclude.split(',').any(|x| x == *coin) {
            continue;
        }
        let usd = match rest.first() {
            Some(x) => x.parse()?,
            None => 0.0,
        };
        let key = ((*coin).to_string(), side(sd)?, rung.parse()?, t_in.parse()?);
        let lot = [p_in, t_out, p_out].map(|x| (*x).to_string());
        m.insert(key, (lot, usd));
    }
    Ok(m)
}

/// `alpha-wickentry blow-diff`: lots of `a` against lots of `b`.
pub fn diff(a: &DiffArgs) -> Result<()> {
    if a.a.len() != a.b.len() || !(a.against.is_empty() || a.against.len() == a.a.len()) {
        bail!("--a, --b and --against: one run a grid each");
    }
    let (mut n_a, mut n_b, mut same, mut differ, mut only_a, mut only_b) = (0, 0, 0, 0, 0, 0);
    let (mut as_a, mut as_b) = (0, 0);
    let (mut usd_a, mut usd_b, mut usd_differ) = (0.0, 0.0, 0.0);
    let mut shown = 0;
    for (i, (pa, pb)) in a.a.iter().zip(&a.b).enumerate() {
        let x = read_exits(pa, a.cell, &a.exclude, a.money)?;
        let y = read_exits(pb, a.cell, &a.exclude, a.money)?;
        let z = a
            .against
            .get(i)
            .map(|p| read_exits(p, a.cell, &a.exclude, false))
            .transpose()?;
        n_a += x.len();
        n_b += y.len();
        usd_a += x.values().map(|v| v.1).sum::<f64>();
        usd_b += y.values().map(|v| v.1).sum::<f64>();
        for (k, (lot, usd)) in &x {
            match y.get(k) {
                Some((other, _)) if other == lot => same += 1,
                Some((other, usd2)) => {
                    differ += 1;
                    usd_differ += usd2 - usd;
                    let third = z.as_ref().and_then(|z| z.get(k)).map(|v| &v.0);
                    as_a += usize::from(third == Some(lot));
                    as_b += usize::from(third == Some(other));
                    if shown < 40 {
                        shown += 1;
                        println!(
                            "differ grid {i}: {} sd {} t_in {}: exit a {} b {} against {}",
                            k.0,
                            k.1,
                            k.3,
                            lot[2],
                            other[2],
                            third.map_or("-", |t| t[2].as_str())
                        );
                    }
                }
                None => only_a += 1,
            }
        }
        only_b += y.keys().filter(|k| !x.contains_key(*k)).count();
    }
    println!("lots a {n_a}, b {n_b}: same {same}, another exit or entry price {differ}, only a {only_a}, only b {only_b}");
    if !a.against.is_empty() {
        println!("of the differing ones the third run has a's lot {as_a}, b's lot {as_b}");
    }
    if a.money {
        println!("net $ a {usd_a:.2}, b {usd_b:.2}; b - a over the differing lots {usd_differ:.2}");
    }
    Ok(())
}
