//! TK-1125 retune reducer, part 1 (SPEC `kb/task/TK-1125/retune/SPEC.md` § 4.4 item 4, § 5): the account BOOK of the retune driver (`book-schema.md`, v1) and the exact calendar-month numbers composed from it.
//!
//! Owner: «МЕСЯЦ а не рандомный набор дат или не 30 ДНЕЙ» · «блять статистику мне нужно развернутую» · «обязательно прогоняй не по одному гиперпараметру а по много сразу тоже».
//! The driver writes ONE ROW PER (cell, part, calendar block) — `book.tsv` — and every number of a row is the one `calmonth::span_row` gives for the same positions; the row also carries the block's
//! `daily` net $ by exit day, from which the reducer builds Sharpe / перехай / recovery / drawdown across consecutive blocks. This module reads the file in ONE pass (header-driven, columns by name,
//! an absent optional column makes its numbers `none`, never 0) and composes a row for a calendar month (one block: the book's own numbers) or for several consecutive blocks (the `all tune days` row:
//! sums, `daily`-based numbers exactly, the drawdown and the losing run as stated lower bounds — the book has no start / end equity of a block, see `report.md`).
//!
//! Row (cell, part, block): `days` · `n_pos` positions with `t_close` in the block · `n_fills` · `coins` · `net` · `dd` realised drawdown (block start = 0) · `n_win usd_win n_loss usd_loss best worst` · `loss_run`
//! · `sharpe` · `best_coin no_best no_top3` · `peak_open mean_open p99_open` · `max_lots max_lots_coin` · `n_end end_net n_netted netted_net n_ov` · `net_bps_fill` · `fp_in` · `daily`.

use super::calmonth::{peak_open, span_row, Lot, Pos, Row, Span, DAY_MS};
use super::num::{f64_from_i64, f64_from_usize, i64_from_f64, usize_from_f64};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// The refusal counters of book schema v3: the names and the order of `wickentry::drops::DROP_COLUMNS` (a test holds the two lists equal). A book of schema ≤ 2 has none of them.
pub const DROP_COLS: [&str; 31] = [
    "d_calls",
    "d_st5_sel",
    "d_st5_rg",
    "d_st5_sh",
    "d_st6",
    "d_sel_s",
    "d_rg_s",
    "d_sh_s",
    "d_arm_s",
    "d_rs_unit",
    "d_rs_floor",
    "d_rs_depth",
    "d_rs_thru",
    "d_rs_touch",
    "d_rs_far",
    "d_att",
    "d_rej_target",
    "d_rej_gate",
    "d_rej_price",
    "d_rej_cap",
    "d_noexit",
    "d_acc",
    "d_dead_gate",
    "d_dead_cap",
    "d_dead_s",
    "d_spent",
    "d_sel_pr",
    "d_rg_pr",
    "d_sh_pr",
    "d_arm_pr",
    "d_rs_none",
];

/// One row of the book: a (cell, part, block). An absent column is NaN (an absent text is empty).
#[derive(Clone, Debug)]
pub struct BlockRow {
    pub cell: String,
    pub part: String,
    pub block: String,
    pub days: i64,
    pub n_pos: f64,
    pub n_fills: f64,
    pub coins: f64,
    pub net: f64,
    pub dd: f64,
    pub n_win: f64,
    pub usd_win: f64,
    pub n_loss: f64,
    pub usd_loss: f64,
    pub best: f64,
    pub worst: f64,
    pub loss_run: f64,
    pub sharpe: f64,
    pub best_coin: String,
    pub no_best: f64,
    pub no_top3: f64,
    pub peak_open: f64,
    pub mean_open: f64,
    pub p99_open: f64,
    pub max_lots: f64,
    pub max_lots_coin: String,
    pub n_end: f64,
    pub end_net: f64,
    pub n_netted: f64,
    pub netted_net: f64,
    pub n_ov: f64,
    pub net_bps_fill: f64,
    pub fp_in: String,
    pub daily: Vec<f64>,
    /// the refusal counters of the block (`DROP_COLS`, in that order); `None` when the book has not all of them (schema ≤ 2). They count the windows of the block's context, not the lots booked by their exit. No bar reads them.
    pub drops: Option<Vec<f64>>,
}

impl BlockRow {
    /// A block with nothing in it: every count and $ is 0, a number that needs a position stays NaN.
    pub fn zero(cell: &str, part: &str, block: &str, days: i64) -> BlockRow {
        BlockRow {
            cell: cell.to_string(),
            part: part.to_string(),
            block: block.to_string(),
            days,
            n_pos: 0.0,
            n_fills: 0.0,
            coins: 0.0,
            net: 0.0,
            dd: 0.0,
            n_win: 0.0,
            usd_win: 0.0,
            n_loss: 0.0,
            usd_loss: 0.0,
            best: f64::NAN,
            worst: f64::NAN,
            loss_run: 0.0,
            sharpe: f64::NAN,
            best_coin: String::new(),
            no_best: 0.0,
            no_top3: 0.0,
            peak_open: 0.0,
            mean_open: 0.0,
            p99_open: 0.0,
            max_lots: 0.0,
            max_lots_coin: String::new(),
            n_end: 0.0,
            end_net: 0.0,
            n_netted: 0.0,
            netted_net: 0.0,
            n_ov: 0.0,
            net_bps_fill: f64::NAN,
            fp_in: String::new(),
            daily: vec![0.0; usize::try_from(days).unwrap_or(0)],
            drops: None,
        }
    }
}

/// Which column groups the book has; a group that is absent makes its numbers `none`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Caps {
    pub fills: bool,
    pub wl: bool,
    pub dd: bool,
    pub runs: bool,
    pub how: bool,
    pub ovl: bool,
    pub expo: bool,
    pub p99: bool,
    pub lots: bool,
    pub coin: bool,
    pub bps: bool,
    pub daily: bool,
    pub fp: bool,
}

impl Caps {
    /// The groups both books have (several stage books are read as one: a number needs its column in every one of them).
    pub fn and(self, o: Caps) -> Caps {
        Caps {
            fills: self.fills && o.fills,
            wl: self.wl && o.wl,
            dd: self.dd && o.dd,
            runs: self.runs && o.runs,
            how: self.how && o.how,
            ovl: self.ovl && o.ovl,
            expo: self.expo && o.expo,
            p99: self.p99 && o.p99,
            lots: self.lots && o.lots,
            coin: self.coin && o.coin,
            bps: self.bps && o.bps,
            daily: self.daily && o.daily,
            fp: self.fp && o.fp,
        }
    }
}

/// The first comment line of the book: `# d0=<D0> blocks=<k,k,…> phases=<ms,…> stage=<name>`.
#[derive(Clone, Debug)]
pub struct BookMeta {
    pub d0: f64,
    pub blocks: Vec<String>,
    pub phases: Vec<String>,
    pub stage: String,
}

fn parse_meta(line: &str) -> Option<BookMeta> {
    let body = line.trim_start_matches('#').trim();
    if !body.contains("d0=") {
        return None;
    }
    let mut m = BookMeta {
        d0: f64::NAN,
        blocks: Vec::new(),
        phases: Vec::new(),
        stage: String::new(),
    };
    for tok in body.split_whitespace() {
        let Some((k, v)) = tok.split_once('=') else {
            continue;
        };
        let list = || v.split(',').map(str::to_string).collect::<Vec<_>>();
        match k {
            "d0" => m.d0 = parse_num(v).unwrap_or(f64::NAN),
            "blocks" => m.blocks = list(),
            "phases" => m.phases = list(),
            "stage" => m.stage = v.to_string(),
            _ => {}
        }
    }
    Some(m)
}

/// The leading comment lines of a book (`# d0=… blocks=… phases=… stage=…`), without reading the rows.
pub fn read_meta(path: &Path) -> Result<BookMeta> {
    let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
    for l in BufReader::new(file).lines() {
        let l = l?;
        if !l.starts_with('#') {
            break;
        }
        if let Some(m) = parse_meta(&l) {
            return Ok(m);
        }
    }
    Ok(BookMeta {
        d0: f64::NAN,
        blocks: Vec::new(),
        phases: Vec::new(),
        stage: String::new(),
    })
}

/// The column positions of the book header (an optional column is `None` when absent).
#[derive(Clone, Debug, Default)]
struct Cols {
    cell: usize,
    part: usize,
    block: usize,
    days: usize,
    n_pos: usize,
    net: usize,
    n_fills: Option<usize>,
    coins: Option<usize>,
    dd: Option<usize>,
    n_win: Option<usize>,
    usd_win: Option<usize>,
    n_loss: Option<usize>,
    usd_loss: Option<usize>,
    best: Option<usize>,
    worst: Option<usize>,
    loss_run: Option<usize>,
    sharpe: Option<usize>,
    best_coin: Option<usize>,
    no_best: Option<usize>,
    no_top3: Option<usize>,
    peak_open: Option<usize>,
    mean_open: Option<usize>,
    p99_open: Option<usize>,
    max_lots: Option<usize>,
    max_lots_coin: Option<usize>,
    n_end: Option<usize>,
    end_net: Option<usize>,
    n_netted: Option<usize>,
    netted_net: Option<usize>,
    n_ov: Option<usize>,
    net_bps_fill: Option<usize>,
    fp_in: Option<usize>,
    daily: Option<usize>,
    /// the positions of the `DROP_COLS` columns, when the header has all of them
    drops: Option<Vec<usize>>,
}

/// The days of a `YYYY-MM-DD` string.
pub fn parse_date(s: &str) -> Result<i64> {
    let mut it = s.trim().splitn(3, '-');
    let bad = || anyhow!("date {s:?}: YYYY-MM-DD");
    let y: i64 = it.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
    let m: i64 = it.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
    let d: i64 = it.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err(bad());
    }
    Ok(super::calmonth::days_from_civil(y, m, d))
}

/// A number of a cell; empty, `none`, `nan` are NaN.
pub fn parse_num(s: &str) -> Result<f64> {
    let t = s.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("none") || t.eq_ignore_ascii_case("nan") {
        return Ok(f64::NAN);
    }
    t.parse::<f64>().with_context(|| format!("number {t:?}"))
}

/// Per (cell, part, block) numbers the selection reads (`StatMap`): one row of the book, nothing else is kept for the ~10⁶ rows of a stage.
#[derive(Clone, Debug)]
pub struct BlockStat {
    pub days: i64,
    pub pos: f64,
    pub fills: f64,
    pub net: f64,
    pub how3_fills: f64,
    pub how3_net: f64,
    pub how21_fills: f64,
    pub how21_net: f64,
    pub ovl_fills: f64,
    pub open_usd_s: f64,
    pub peak: f64,
    pub p99: f64,
    pub coins: f64,
    /// the block's net without its three best coins (the book's `no_top3`)
    pub no_top3: f64,
    /// rows read into this block (0 = the book has no row for it, 1 = normal, more is refused)
    pub rows: usize,
}

impl BlockStat {
    pub fn new(days: i64) -> BlockStat {
        BlockStat {
            days,
            pos: 0.0,
            fills: 0.0,
            net: 0.0,
            how3_fills: 0.0,
            how3_net: 0.0,
            how21_fills: 0.0,
            how21_net: 0.0,
            ovl_fills: 0.0,
            open_usd_s: 0.0,
            peak: 0.0,
            p99: 0.0,
            coins: 0.0,
            no_top3: 0.0,
            rows: 0,
        }
    }
    pub fn from_row(r: &BlockRow) -> BlockStat {
        BlockStat {
            days: r.days,
            pos: r.n_pos,
            fills: r.n_fills,
            net: r.net,
            how3_fills: r.n_end,
            how3_net: r.end_net,
            how21_fills: r.n_netted,
            how21_net: r.netted_net,
            ovl_fills: r.n_ov,
            open_usd_s: r.mean_open * 86_400.0 * f64_from_i64(r.days),
            peak: r.peak_open,
            p99: r.p99_open,
            coins: r.coins,
            no_top3: r.no_top3,
            rows: 1,
        }
    }
    /// The time average of the open notional over the block's days, idle time included.
    pub fn mean_open(&self) -> f64 {
        self.open_usd_s / (86_400.0 * f64_from_i64(self.days.max(1)))
    }
}

fn need(h: &HashMap<String, usize>, path: &Path, n: &str) -> Result<usize> {
    h.get(n)
        .copied()
        .ok_or_else(|| anyhow!("{}: no column {n}", path.display()))
}

fn cols_of(h: &HashMap<String, usize>, path: &Path) -> Result<Cols> {
    let o = |n: &str| h.get(n).copied();
    Ok(Cols {
        cell: need(h, path, "cell")?,
        part: need(h, path, "part")?,
        block: need(h, path, "block")?,
        days: need(h, path, "days")?,
        n_pos: need(h, path, "n_pos")?,
        net: need(h, path, "net")?,
        n_fills: o("n_fills"),
        coins: o("coins"),
        dd: o("dd"),
        n_win: o("n_win"),
        usd_win: o("usd_win"),
        n_loss: o("n_loss"),
        usd_loss: o("usd_loss"),
        best: o("best"),
        worst: o("worst"),
        loss_run: o("loss_run"),
        sharpe: o("sharpe"),
        best_coin: o("best_coin"),
        no_best: o("no_best"),
        no_top3: o("no_top3"),
        peak_open: o("peak_open"),
        mean_open: o("mean_open"),
        p99_open: o("p99_open"),
        max_lots: o("max_lots"),
        max_lots_coin: o("max_lots_coin"),
        n_end: o("n_end"),
        end_net: o("end_net"),
        n_netted: o("n_netted"),
        netted_net: o("netted_net"),
        n_ov: o("n_ov"),
        net_bps_fill: o("net_bps_fill"),
        fp_in: o("fp_in"),
        daily: o("daily"),
        drops: DROP_COLS.iter().map(|n| o(n)).collect(),
    })
}

fn caps_of(c: &Cols) -> Caps {
    Caps {
        fills: c.n_fills.is_some(),
        wl: [c.n_win, c.usd_win, c.n_loss, c.usd_loss, c.best, c.worst]
            .iter()
            .all(Option::is_some),
        dd: c.dd.is_some(),
        runs: c.loss_run.is_some(),
        how: [c.n_end, c.end_net, c.n_netted, c.netted_net]
            .iter()
            .all(Option::is_some),
        ovl: c.n_ov.is_some(),
        expo: c.mean_open.is_some() && c.peak_open.is_some(),
        p99: c.p99_open.is_some(),
        lots: c.max_lots.is_some() && c.max_lots_coin.is_some(),
        coin: [c.coins, c.best_coin, c.no_best, c.no_top3]
            .iter()
            .all(Option::is_some),
        bps: c.net_bps_fill.is_some(),
        daily: c.daily.is_some(),
        fp: c.fp_in.is_some(),
    }
}

/// Reads the header and calls `f(row)` for every data row, in file order; `want_daily` parses the `daily` column (the heavy one), `want_text` keeps the coin names and `fp_in`.
pub fn visit_blocks<F>(
    path: &Path,
    want_daily: bool,
    want_text: bool,
    mut f: F,
) -> Result<(BookMeta, Caps, usize)>
where
    F: FnMut(BlockRow) -> Result<()>,
{
    let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut lines = BufReader::with_capacity(1 << 20, file).lines();
    let mut meta: Option<BookMeta> = None;
    let head = loop {
        match lines.next() {
            Some(l) => {
                let l = l?;
                if l.is_empty() {
                    continue;
                }
                if l.starts_with('#') {
                    if meta.is_none() {
                        meta = parse_meta(&l);
                    }
                    continue;
                }
                break l;
            }
            None => bail!("{} is empty", path.display()),
        }
    };
    let mut h: HashMap<String, usize> = HashMap::new();
    for (i, n) in head.split('\t').enumerate() {
        h.insert(n.trim().to_string(), i);
    }
    let c = cols_of(&h, path)?;
    let caps = caps_of(&c);
    let meta = meta.unwrap_or(BookMeta {
        d0: f64::NAN,
        blocks: Vec::new(),
        phases: Vec::new(),
        stage: String::new(),
    });
    let mut n = 0usize;
    for (k, l) in lines.enumerate() {
        let l = l?;
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = l.split('\t').collect();
        let ctx = || format!("{} row {}", path.display(), k + 1);
        let num = |i: Option<usize>| -> Result<f64> {
            match i {
                None => Ok(f64::NAN),
                Some(i) => parse_num(parts.get(i).copied().unwrap_or("")).with_context(ctx),
            }
        };
        let text = |i: Option<usize>| -> String {
            if want_text {
                i.and_then(|i| parts.get(i).copied())
                    .unwrap_or("")
                    .trim()
                    .to_string()
            } else {
                String::new()
            }
        };
        let txt = |i: usize| parts.get(i).copied().unwrap_or("").trim().to_string();
        let days = i64_from_f64(num(Some(c.days))?);
        let net = num(Some(c.net))?;
        let daily = match (want_daily, c.daily) {
            (true, Some(i)) => {
                let raw = parts.get(i).copied().unwrap_or("").trim();
                let v: Vec<f64> = if raw.is_empty() {
                    Vec::new()
                } else {
                    raw.split(',')
                        .map(parse_num)
                        .collect::<Result<Vec<f64>>>()
                        .with_context(ctx)?
                };
                if i64::try_from(v.len()).unwrap_or(-1) != days {
                    bail!("{}: `daily` has {} values, `days` = {days}", ctx(), v.len());
                }
                let s: f64 = v.iter().sum();
                if (s - net).abs() > 1e-3 * f64_from_i64(days.max(1)) + 1e-6 * net.abs() {
                    bail!("{}: Σ `daily` = {s} but `net` = {net}", ctx());
                }
                v
            }
            _ => Vec::new(),
        };
        let row = BlockRow {
            cell: txt(c.cell),
            part: txt(c.part),
            block: txt(c.block),
            days,
            n_pos: num(Some(c.n_pos))?,
            n_fills: num(c.n_fills)?,
            coins: num(c.coins)?,
            net,
            dd: num(c.dd)?,
            n_win: num(c.n_win)?,
            usd_win: num(c.usd_win)?,
            n_loss: num(c.n_loss)?,
            usd_loss: num(c.usd_loss)?,
            best: num(c.best)?,
            worst: num(c.worst)?,
            loss_run: num(c.loss_run)?,
            sharpe: num(c.sharpe)?,
            best_coin: text(c.best_coin),
            no_best: num(c.no_best)?,
            no_top3: num(c.no_top3)?,
            peak_open: num(c.peak_open)?,
            mean_open: num(c.mean_open)?,
            p99_open: num(c.p99_open)?,
            max_lots: num(c.max_lots)?,
            max_lots_coin: text(c.max_lots_coin),
            n_end: num(c.n_end)?,
            end_net: num(c.end_net)?,
            n_netted: num(c.n_netted)?,
            netted_net: num(c.netted_net)?,
            n_ov: num(c.n_ov)?,
            net_bps_fill: num(c.net_bps_fill)?,
            fp_in: text(c.fp_in),
            daily,
            drops: match &c.drops {
                Some(ix) => Some(
                    ix.iter()
                        .map(|&i| num(Some(i)))
                        .collect::<Result<Vec<f64>>>()?,
                ),
                None => None,
            },
        };
        f(row)?;
        n += 1;
    }
    Ok((meta, caps, n))
}

/// The block numbers of one (cell, part), one per span.
#[derive(Clone, Debug)]
pub struct PhaseStat {
    pub blocks: Vec<BlockStat>,
}

pub type StatMap = BTreeMap<String, BTreeMap<String, PhaseStat>>;

/// What one pass over a book leaves: the block numbers of every (cell, part) over the spans, the caps, the header, the row counts, the fill set of every cell (a hash of its `fp_in` series).
pub struct Scan {
    pub stats: StatMap,
    pub caps: Caps,
    pub meta: BookMeta,
    pub rows: usize,
    /// rows whose block is in no span (counted, skipped)
    pub outside: usize,
    /// (cell, part, span) the book has no row for although the cell-part has others (read as a zero block, reported)
    pub missing: usize,
    /// cell → 16 hex digits: the order-independent hash of the `fp_in` of all its (part, block) rows
    pub fillsets: BTreeMap<String, String>,
    /// (cell-id prefix, the parts the header of that book lists): the missing-phase condition (p) reads the list of the book a cell came from
    pub book_phases: Vec<(String, Vec<String>)>,
}

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    // the splitmix64 finalizer: the sum of several hashes of near-equal strings must not collapse onto a few values
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
}

/// The block statistics of every (cell, part) over `spans` (a book block is matched to a span by the calendar key `YYYY-MM`), one pass over the file; `prefix` is put before every cell id.
/// A (cell, part, block) twice is refused, a block whose `days` differs from its span's is refused.
pub fn scan_stats(path: &Path, spans: &[Span], prefix: &str) -> Result<Scan> {
    let mut stats: StatMap = BTreeMap::new();
    let mut fp: BTreeMap<String, u64> = BTreeMap::new();
    let mut outside = 0usize;
    let (meta, caps, rows) = visit_blocks(path, false, true, |row| {
        let Some((si, sp)) = spans.iter().enumerate().find(|(_, s)| s.key == row.block) else {
            outside += 1;
            return Ok(());
        };
        if row.days != sp.hi - sp.lo {
            bail!(
                "book: {} / {} / {}: days = {} but the span {} has {} days",
                row.cell,
                row.part,
                row.block,
                row.days,
                sp.name,
                sp.hi - sp.lo
            );
        }
        let cell = format!("{prefix}{}", row.cell);
        if !row.fp_in.is_empty() {
            let e = fp.entry(cell.clone()).or_insert(0);
            // order-independent: the sum of the hashes of (part, block, fp_in)
            *e = e.wrapping_add(fnv(&format!("{}|{}|{}", row.part, row.block, row.fp_in)));
        }
        let phases = stats.entry(cell.clone()).or_default();
        let ps = phases.entry(row.part.clone()).or_insert_with(|| PhaseStat {
            blocks: spans.iter().map(|s| BlockStat::new(s.hi - s.lo)).collect(),
        });
        let Some(b) = ps.blocks.get_mut(si) else {
            return Ok(());
        };
        if b.rows > 0 {
            bail!(
                "book: {cell} / {} / {}: the row is there twice",
                row.part,
                row.block
            );
        }
        *b = BlockStat::from_row(&row);
        Ok(())
    })?;
    let tune_blocks: BTreeSet<&str> = meta.blocks.iter().map(String::as_str).collect();
    let missing = stats
        .values()
        .flat_map(BTreeMap::values)
        .map(|ps| {
            ps.blocks
                .iter()
                .zip(spans.iter())
                .filter(|(b, s)| {
                    b.rows == 0 && (tune_blocks.is_empty() || tune_blocks.contains(s.key.as_str()))
                })
                .count()
        })
        .sum();
    Ok(Scan {
        stats,
        caps,
        book_phases: vec![(prefix.to_string(), meta.phases.clone())],
        meta,
        rows,
        outside,
        missing,
        fillsets: fp
            .into_iter()
            .map(|(c, h)| (c, format!("{h:016x}")))
            .collect(),
    })
}

impl Scan {
    /// Several stage books as one scan (cell ids carry their stage prefix, so the maps are disjoint).
    pub fn merge(parts: Vec<Scan>) -> Option<Scan> {
        let mut it = parts.into_iter();
        let mut acc = it.next()?;
        for p in it {
            acc.stats.extend(p.stats);
            acc.caps = acc.caps.and(p.caps);
            acc.rows += p.rows;
            acc.outside += p.outside;
            acc.missing += p.missing;
            acc.fillsets.extend(p.fillsets);
            acc.book_phases.extend(p.book_phases);
            let fresh: Vec<String> = p
                .meta
                .blocks
                .into_iter()
                .filter(|b| !acc.meta.blocks.contains(b))
                .collect();
            acc.meta.blocks.extend(fresh);
        }
        Some(acc)
    }
}

/// The rows (with `daily`) of the wanted (cell, part) pairs, in file order (the second, filtered pass); `prefix` as in [`scan_stats`].
pub fn scan_blocks(
    path: &Path,
    prefix: &str,
    want: &dyn Fn(&str, &str) -> bool,
) -> Result<BTreeMap<(String, String), Vec<BlockRow>>> {
    let mut out: BTreeMap<(String, String), Vec<BlockRow>> = BTreeMap::new();
    visit_blocks(path, true, true, |mut row| {
        row.cell = format!("{prefix}{}", row.cell);
        if want(&row.cell, &row.part) {
            out.entry((row.cell.clone(), row.part.clone()))
                .or_default()
                .push(row);
        }
        Ok(())
    })?;
    Ok(out)
}

/// The numbers of the § 5 table that `calmonth::Row` has no field for.
#[derive(Clone, Debug)]
pub struct Extra {
    pub fills: f64,
    pub mean_open: f64,
    pub how3_share_pct: f64,
    pub how3_net_share_pct: f64,
    pub how21_share_pct: f64,
    pub how21_net_share_pct: f64,
    pub ties: f64,
    pub ovl_share_pct: f64,
    pub lev_peak: f64,
    pub lev_p99: f64,
    pub depth_pct_d: f64,
    pub net_per_k_open: f64,
    pub bps_per_fill: f64,
    pub recovery_days: i64,
    pub recovery_open: bool,
    pub recovery_known: bool,
}

fn nan_if(ok: bool, x: f64) -> f64 {
    if ok {
        x
    } else {
        f64::NAN
    }
}

/// What a composition needs besides the rows: the columns the book has, D0 in $, the base lot in $ (`pos_usd`, the pyramid depth in % of D).
#[derive(Clone, Copy, Debug)]
pub struct Ctx {
    pub caps: Caps,
    pub deposit: f64,
    pub lot_usd: f64,
}

/// The largest fall of the cumulative `daily` from its running high (the start is the high 0): the daily-close drawdown.
pub fn daily_drawdown(daily: &[f64]) -> f64 {
    let (mut cum, mut high, mut dd) = (0.0f64, 0.0f64, 0.0f64);
    for d in daily {
        cum += d;
        high = high.max(cum);
        dd = dd.max(high - cum);
    }
    dd
}

/// The row of `sp` composed from its blocks `members` (consecutive, in order; one block for a calendar month).
///
/// One block: the book's own numbers (the driver's `calmonth::span_row` values); Sharpe, перехай and recovery are recomputed from `daily` when the book has it (the same definitions, a test proves it).
/// Several blocks: counts and $ are sums; best / worst the extremes; Sharpe, перехай, recovery from the concatenated `daily` (exact); the drawdown = the larger of the largest block drawdown and the daily-close
/// drawdown of the concatenation, the losing run = the longest block run, `no_best` / `no_top3` = the sum of the blocks' own — all three are LOWER bounds of the continuous values (the book has no start / end
/// equity of a block); the coins = the most coins of one block; the best coin is left empty.
pub fn compose_blocks(sp: &Span, members: &[&BlockRow], ctx: Ctx) -> (Row, Extra) {
    let (caps, deposit) = (ctx.caps, ctx.deposit);
    let single = members.len() == 1;
    let days: i64 = members.iter().map(|b| b.days).sum();
    let sum = |f: &dyn Fn(&BlockRow) -> f64| -> f64 { members.iter().map(|b| f(b)).sum() };
    let maxn = |f: &dyn Fn(&BlockRow) -> f64| -> f64 {
        members.iter().fold(f64::NEG_INFINITY, |a, b| {
            let x = f(b);
            if a.is_nan() || x.is_nan() {
                f64::NAN
            } else {
                a.max(x)
            }
        })
    };
    let daily: Vec<f64> = if caps.daily {
        members
            .iter()
            .flat_map(|b| b.daily.iter().copied())
            .collect()
    } else {
        Vec::new()
    };
    let pos = sum(&|b| b.n_pos);
    let net = sum(&|b| b.net);
    let fills = sum(&|b| b.n_fills);
    let mut r = Row {
        key: sp.key.clone(),
        name: sp.name.clone(),
        days,
        deposit,
        positions: usize_from_f64(pos),
        usd: net,
        sharpe: f64::NAN,
        rr: f64::NAN,
        avg_win: f64::NAN,
        avg_loss: f64::NAN,
        best: f64::NAN,
        worst: f64::NAN,
        no_best: f64::NAN,
        no_best_pct: f64::NAN,
        no_top3: f64::NAN,
        no_top3_pct: f64::NAN,
        peak: nan_if(caps.expo, maxn(&|b| b.peak_open)),
        ..Row::default()
    };
    if caps.coin {
        r.coins = usize_from_f64(maxn(&|b| b.coins));
        if single {
            if let Some(b) = members.first() {
                r.best_coin.clone_from(&b.best_coin);
            }
        }
        r.no_best = sum(&|b| b.no_best);
        r.no_top3 = sum(&|b| b.no_top3);
        if deposit > 0.0 {
            r.no_best_pct = 100.0 * r.no_best / deposit;
            r.no_top3_pct = 100.0 * r.no_top3 / deposit;
        }
    }
    if caps.wl {
        let (win_n, loss_n) = (sum(&|b| b.n_win), sum(&|b| b.n_loss));
        r.n_win = usize_from_f64(win_n);
        r.usd_win = sum(&|b| b.usd_win);
        r.n_loss = usize_from_f64(loss_n);
        r.usd_loss = sum(&|b| b.usd_loss);
        r.avg_win = if win_n > 0.0 { r.usd_win / win_n } else { 0.0 };
        r.avg_loss = if loss_n > 0.0 {
            r.usd_loss / loss_n
        } else {
            0.0
        };
        if r.avg_loss < 0.0 {
            r.rr = r.avg_win / -r.avg_loss;
        }
        if pos > 0.0 {
            r.wr = 100.0 * win_n / pos;
            // a block without a position has `best` / `worst` NaN: the extreme of the blocks that have one
            let ext = |pick: fn(f64, f64) -> f64, f: &dyn Fn(&BlockRow) -> f64| {
                members
                    .iter()
                    .filter(|b| b.n_pos > 0.0)
                    .map(|b| f(b))
                    .reduce(|a, x| {
                        if a.is_nan() || x.is_nan() {
                            f64::NAN
                        } else {
                            pick(a, x)
                        }
                    })
                    .unwrap_or(f64::NAN)
            };
            r.best = ext(f64::max, &|b| b.best);
            r.worst = ext(f64::min, &|b| b.worst);
        }
    }
    r.loss_run = if caps.runs {
        usize_from_f64(maxn(&|b| b.loss_run))
    } else {
        0
    };
    r.dd_usd = if caps.dd {
        let block_dd = maxn(&|b| b.dd);
        if single || !caps.daily {
            block_dd
        } else {
            block_dd.max(daily_drawdown(&daily))
        }
    } else {
        f64::NAN
    };
    r.max_lots = nan_if(caps.lots, maxn(&|b| b.max_lots));
    if caps.lots {
        let mut best = (f64::NEG_INFINITY, String::new());
        for b in members {
            if b.max_lots > best.0 {
                best = (b.max_lots, b.max_lots_coin.clone());
            }
        }
        r.max_lots_sym = best.1;
    }
    if deposit > 0.0 {
        r.pct = 100.0 * net / deposit;
        r.dd_pct = 100.0 * r.dd_usd / deposit;
    }
    if caps.daily {
        let n_days = daily.len();
        if n_days > 1 {
            let n = f64_from_usize(n_days);
            let mean = daily.iter().sum::<f64>() / n;
            let var = daily.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0);
            if var > 0.0 && !net.is_nan() {
                r.sharpe = mean / var.sqrt() * 365.0f64.sqrt();
            }
        }
        let (ph, open) = perehai_of(&daily);
        r.perehai = ph;
        r.perehai_open = open;
    } else if single {
        r.sharpe = members.first().map_or(f64::NAN, |b| b.sharpe);
    }
    let (rec, rec_open, rec_known) = if caps.daily {
        recovery_of(&daily)
    } else {
        (0, false, false)
    };
    let nz = |x: f64, d: f64| if d > 0.0 { 100.0 * x / d } else { f64::NAN };
    let mean_open = nan_if(
        caps.expo,
        sum(&|b| b.mean_open * f64_from_i64(b.days)) / f64_from_i64(days.max(1)),
    );
    let bps = if caps.bps && caps.fills {
        let w: f64 = members
            .iter()
            .filter(|b| !b.net_bps_fill.is_nan())
            .map(|b| b.n_fills)
            .sum();
        if w > 0.0 {
            members
                .iter()
                .filter(|b| !b.net_bps_fill.is_nan())
                .map(|b| b.net_bps_fill * b.n_fills)
                .sum::<f64>()
                / w
        } else {
            f64::NAN
        }
    } else {
        f64::NAN
    };
    let h3n = sum(&|b| b.end_net);
    let h21n = sum(&|b| b.netted_net);
    let ex = Extra {
        fills: nan_if(caps.fills, fills),
        mean_open,
        how3_share_pct: nan_if(caps.how && caps.fills, nz(sum(&|b| b.n_end), fills)),
        how3_net_share_pct: nan_if(caps.how, nz(h3n.abs(), net.abs())),
        how21_share_pct: nan_if(caps.how && caps.fills, nz(sum(&|b| b.n_netted), fills)),
        how21_net_share_pct: nan_if(caps.how, nz(h21n.abs(), net.abs())),
        // the book has no tie count (`how` = 21 rows at one instant): `none`
        ties: f64::NAN,
        ovl_share_pct: nan_if(caps.ovl && caps.fills, nz(sum(&|b| b.n_ov), fills)),
        lev_peak: nan_if(caps.expo && deposit > 0.0, maxn(&|b| b.peak_open) / deposit),
        lev_p99: nan_if(caps.p99 && deposit > 0.0, maxn(&|b| b.p99_open) / deposit),
        depth_pct_d: nan_if(
            caps.lots && deposit > 0.0,
            100.0 * maxn(&|b| b.max_lots) * ctx.lot_usd / deposit,
        ),
        net_per_k_open: nan_if(caps.expo && mean_open > 0.0, 1000.0 * net / mean_open),
        bps_per_fill: bps,
        recovery_days: rec,
        recovery_open: rec_open,
        recovery_known: rec_known,
    };
    (r, ex)
}

/// The longest stretch of days between two daily-close highs (the start is the high 0 at day -1; an open stretch to the end counts), `calmonth`'s definition.
pub fn perehai_of(daily: &[f64]) -> (i64, bool) {
    let (mut cum, mut high, mut at, mut best) = (0.0f64, 0.0f64, -1i64, 0i64);
    for (i, d) in daily.iter().enumerate() {
        let day = i64::try_from(i).unwrap_or(0);
        cum += d;
        if cum > high {
            best = best.max(day - at);
            high = cum;
            at = day;
        }
    }
    let n = i64::try_from(daily.len()).unwrap_or(0);
    let tail = n - 1 - at;
    (best.max(tail), tail > best)
}

/// `perehai` of each span of a consecutive range with the high CARRIED over the spans: `daily` is the whole range, `cuts` the `[a, b)` day indices of the spans.
pub fn perehai_carried(daily: &[f64], cuts: &[(usize, usize)]) -> Vec<(i64, bool)> {
    let mut highs: Vec<i64> = vec![-1];
    let (mut cum, mut high) = (0.0f64, 0.0f64);
    for (i, d) in daily.iter().enumerate() {
        let day = i64::try_from(i).unwrap_or(0);
        cum += d;
        if cum > high {
            high = cum;
            highs.push(day);
        }
    }
    cuts.iter()
        .map(|&(a, b)| {
            let a = i64::try_from(a).unwrap_or(0);
            let b = i64::try_from(b).unwrap_or(0);
            // the previous high before the span starts the first stretch
            let mut at = highs
                .iter()
                .copied()
                .filter(|&h| h < a)
                .max()
                .unwrap_or(-1)
                .max(a - 1);
            let mut best = 0i64;
            for &h in highs.iter().filter(|&&h| h >= a && h < b) {
                best = best.max(h - at);
                at = h;
            }
            let tail = b - 1 - at;
            (best.max(tail), tail > best)
        })
        .collect()
}

/// Days from the deepest daily-close drawdown's trough to the next daily-close high; `(days, open, known)`; open = no new high inside the block.
pub fn recovery_of(daily: &[f64]) -> (i64, bool, bool) {
    let (mut cum, mut high, mut deepest) = (0.0f64, 0.0f64, 0.0f64);
    let (mut trough, mut high_at_trough) = (-1i64, 0.0f64);
    for (i, d) in daily.iter().enumerate() {
        let day = i64::try_from(i).unwrap_or(0);
        cum += d;
        if cum > high {
            high = cum;
        }
        if high - cum > deepest {
            deepest = high - cum;
            trough = day;
            high_at_trough = high;
        }
    }
    if trough < 0 {
        return (0, false, true);
    }
    let mut cum = 0.0f64;
    for (i, d) in daily.iter().enumerate() {
        let day = i64::try_from(i).unwrap_or(0);
        cum += d;
        if day > trough && cum > high_at_trough {
            return (day - trough, false, true);
        }
    }
    (
        i64::try_from(daily.len()).unwrap_or(0) - 1 - trough,
        true,
        true,
    )
}

/// The REFERENCE of the column definitions: positions and lots (as `calmonth` reads them) → the row of the book for the block `sp` (`span_row` is the definition of every number). A driver that writes the
/// book must agree with this on the same positions; the tests build their synthetic books from it.
pub fn block_from_positions(
    cell: &str,
    part: &str,
    sp: &Span,
    pos: &[Pos],
    lots: &[Lot],
    d0: f64,
) -> BlockRow {
    let r = span_row(sp, pos, lots, Some(d0));
    let (t0, t1) = (sp.lo * DAY_MS, sp.hi * DAY_MS);
    let mut b = BlockRow::zero(cell, part, &sp.key, sp.hi - sp.lo);
    let mine: Vec<&Pos> = pos
        .iter()
        .filter(|p| p.t_close >= t0 && p.t_close < t1)
        .collect();
    for p in &mine {
        if let Some(slot) = usize::try_from(p.t_close.div_euclid(DAY_MS) - sp.lo)
            .ok()
            .and_then(|k| b.daily.get_mut(k))
        {
            *slot += p.usd;
        }
    }
    b.n_pos = f64_from_usize(r.positions);
    b.n_fills = f64_from_usize(
        lots.iter()
            .filter(|l| l.t_out >= t0 && l.t_out < t1)
            .count(),
    );
    b.coins = f64_from_usize(r.coins);
    b.net = r.usd;
    b.dd = r.dd_usd;
    b.n_win = f64_from_usize(r.n_win);
    b.usd_win = r.usd_win;
    b.n_loss = f64_from_usize(r.n_loss);
    b.usd_loss = r.usd_loss;
    if !mine.is_empty() {
        b.best = r.best;
        b.worst = r.worst;
    }
    b.loss_run = f64_from_usize(r.loss_run);
    b.sharpe = r.sharpe;
    b.best_coin = r.best_coin.clone();
    b.no_best = r.no_best;
    b.no_top3 = r.no_top3;
    let all: Vec<&Lot> = lots.iter().collect();
    b.peak_open = peak_open(&all, t0, t1);
    let (area, p99, _, _) = open_profile(lots, t0, t1);
    b.mean_open = area / (86_400.0 * f64_from_i64((sp.hi - sp.lo).max(1)));
    b.p99_open = p99;
    b.max_lots = r.max_lots;
    b.max_lots_coin = r.max_lots_sym.clone();
    b
}

/// The open-notional integral ($·s), its time-weighted 99th percentile, the most lots of one coin, its coin, over `[t0, t1)`.
fn open_profile(lots: &[Lot], t0: i64, t1: i64) -> (f64, f64, f64, String) {
    let mut ev: Vec<(i64, f64)> = Vec::new();
    for l in lots {
        if l.t_out <= t0 || l.t_in >= t1 || l.t_out <= l.t_in {
            continue;
        }
        ev.push((l.t_in.max(t0), l.size));
        ev.push((l.t_out.min(t1), -l.size));
    }
    ev.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let (mut level, mut last, mut area) = (0.0f64, t0, 0.0f64);
    let mut weights: Vec<(f64, i64)> = Vec::new();
    for (t, d) in &ev {
        weights.push((level, t - last));
        area += level * f64_from_i64(t - last) / 1000.0;
        level += d;
        last = *t;
    }
    weights.push((level, t1 - last));
    area += level * f64_from_i64(t1 - last) / 1000.0;
    weights.sort_by(|a, b| a.0.total_cmp(&b.0));
    let total = f64_from_i64(t1 - t0);
    let (mut acc, mut p99) = (0.0f64, 0.0f64);
    for (lv, w) in &weights {
        acc += f64_from_i64(*w);
        p99 = *lv;
        if acc >= 0.99 * total {
            break;
        }
    }
    let unit = lots
        .iter()
        .map(|l| l.size)
        .filter(|s| *s > 0.0)
        .fold(f64::INFINITY, f64::min);
    let mut by_sym: BTreeMap<&str, Vec<&Lot>> = BTreeMap::new();
    for l in lots {
        by_sym.entry(l.sym.as_str()).or_default().push(l);
    }
    let (mut best, mut sym) = (0.0f64, String::new());
    for (s, ls) in &by_sym {
        let pk = peak_open(ls, t0, t1);
        if pk > best {
            best = pk;
            sym = (*s).to_string();
        }
    }
    let lots_n = if unit.is_finite() { best / unit } else { 0.0 };
    (area, p99, lots_n, sym)
}
