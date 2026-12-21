//! TK-1125 MACD exit, the stage-B tables (the pre-registration L-1058, `kb/task/TK-1125/macd-exit/prereg-draft.md` § 5 – § 6; В-339: every number is computed here, `tools/p42/tk1125/macd_md.py` only formats).
//!
//! `alpha-wickentry retune macd-tables --host H-H --dir <passes> --out <dir>`: reads the four passes of one host (`<dir>/<host>-p<phase>/{cellmap.tsv, out/book.tsv, out/coin3.tsv, out/fills.tsv}`, one pass = OFF + 384 cells at one
//! phase with the bucket offset paired with it) and writes
//! * `cells-<host>.tsv`: one row per cell, the medians over the 4 phases (the mean of the two middle ones) of the book's money by calendar block, positions, lots, net per position and per lot, the share of the host's OFF net, S and S_own
//!   (SPEC § 5: `S = median_p(min_b m) − ½ (max_p − min_p)` of `m = 100 · net · 30 / days / D0`, `S_own = S · D0 / peak open`), the reject bars (a) (e) (p) and the labels (b) (c) (d) (h) of L-1049, X-f (stage-B net ≥ the host's OFF net in each of
//!   the 3 months at the median phase), the best baseline of the cell's mode, the split of the lots against the OFF row of the same phase (common / new / lost by the key coin, side, entry print, rung), the lots by exit kind (take / end of tape /
//!   netted / signal) and by side;
//! * `levels-<host>.tsv`: by level of rule, mode, bar reading, fast, slow, signal;
//! * `summary-<host>.tsv`: the counts of the report (all exit cells and by mode);
//! * `pairs-<host>.tsv`: the paired same-entries table of `macd_pairs.rs` (the cell's lots paired with OFF's lots of the same pass: $ on the same entries, OFF's winners and losers, the hold);
//! * `gates-<host>.txt`: the OFF row against run J's book (every block and phase), S of the OFF row, the sum of the lots' $ against the book's net, rows per pass, the distinct fill sets.
//!
//! No word of the read rule is printed here: X-a … X-e and X-g need stage A (frozen entries, `mh`), which is not built; the words column is the md's line «not read: stage A missing».

use super::macd_pairs;
use super::volcut::{fld, fmt_f, median, num, write_file, Tsv};
use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::str::FromStr;

/// The grid phases in ms, in the order of the `mo` pairing (0 / 62 / 125 / 187 ms).
pub const PHASES: [i64; 4] = [0, 250, 500, 750];
/// The calendar blocks of the tune months (Dec 1 – 18).
pub const BLOCKS: [&str; 3] = ["2026-10", "2026-11", "2026-12"];
const NB: usize = 3;
/// The columns of `cells-<host>.tsv`.
const HEAD: &str = "id\trole\tkind\trule\tmode\tintrabar\tfast\tslow\tsig\ttimer_k\ttarget\tpre\tnet\tnet_oct\tnet_nov\tnet_dec\tnet_p0\tnet_p250\tnet_p500\tnet_p750\tband\tn_pos\tn_lots\tnet_per_pos\tnet_per_lot\tshare_of_off_pct\tdiff_off\tS\tS_own\tpeak_open\tmin_block_net\tpos30_min\tno_top3\tend_share_fills_pct\tend_share_net_pct\tper_k\tper_k_vs_off\trej_a\trej_e\tmissing_p\tlbl_b\tlbl_c\tlbl_d\tlbl_h\txf\tbest_base_id\tbest_base_net\tdiff_best_base\tsame_fill_set_as_off\tcommon_n\tcommon_net\tcommon_off_net\teffect_on_common\tnew_n\tnew_net\tnew_net_per_lot\tlost_n\tlost_off_net\ttake_n\ttake_net\teot_n\teot_net\tnetted_n\tnetted_net\tsig_n\tsig_net\tlong_n\tlong_net\tshort_n\tshort_net\tlots_vs_book_diff";
/// The axes of the by-level table; `true` = over the lattice cells only (the periods), `false` = over every MACD cell.
const AXES: [(&str, bool); 6] = [
    ("rule", false),
    ("mode", false),
    ("reading", false),
    ("fast", true),
    ("slow", true),
    ("sig", true),
];

/// A lot's identity across books: coin, side, entry print time, rung.
pub type Key = (u32, i8, i64, u16);

/// What `alpha-wickentry retune macd-tables` reads.
pub struct MacdTablesArgs {
    pub host: String,
    /// the directory that holds `<host>-p0` … `<host>-p750`
    pub dir: PathBuf,
    /// run J's `book.tsv` and the cell id of this host's book in it (0 = H-J, 32 = H-H); the OFF row must equal it
    pub ref_book: Option<PathBuf>,
    pub ref_cell: Option<u32>,
    /// S of the host's OFF row as run J scored it (41.8515 / 29.0108)
    pub ref_s: Option<f64>,
    pub out: PathBuf,
    pub d0: f64,
}

/// One cell of `cellmap.tsv` (`macd_cells.py`).
#[derive(Clone, Debug)]
pub struct CellDef {
    pub id: u32,
    pub role: String,
    pub kind: String,
    pub rule: String,
    pub mode: i64,
    pub intrabar: i64,
    pub fast: i64,
    pub slow: i64,
    pub sig: i64,
    pub timer_k: i64,
    pub target: String,
    pub pre: i64,
}

/// One row of the account book: a (cell, phase, block).
#[derive(Clone, Debug, Default)]
pub struct Blk {
    pub days: f64,
    pub n_pos: f64,
    pub n_fills: f64,
    pub net: f64,
    pub dd_pct: f64,
    pub n_end: f64,
    pub end_net: f64,
    pub n_netted: f64,
    pub netted_net: f64,
    pub peak_open: f64,
    pub mean_open: f64,
    pub fp_in: String,
    pub fp_all: String,
}

/// The sums of one (cell, phase) over the three blocks.
#[derive(Clone, Debug, Default)]
pub struct CellPhase {
    pub have: bool,
    pub net_b: [f64; NB],
    pub n_pos: f64,
    pub n_fills: f64,
    pub net: f64,
    pub min_m: f64,
    pub peak: f64,
    pub mean_open: f64,
    pub per_k: f64,
    pub n_end: f64,
    pub end_net: f64,
    pub n_netted: f64,
    pub netted_net: f64,
    pub pos30_min: f64,
    pub dd_pct: f64,
    pub min_block_net: f64,
    pub fp_in: String,
    pub fp_all: String,
    pub no3: f64,
}

impl CellPhase {
    /// The net of block `b` (Oct, Nov, Dec).
    #[must_use]
    pub fn nb(&self, b: usize) -> f64 {
        self.net_b.get(b).copied().unwrap_or(f64::NAN)
    }
}

/// A lot as the fills file has it.
#[derive(Clone, Copy, Debug)]
pub struct Lot {
    pub key: Key,
    pub net: f64,
    pub how: u8,
    /// `t_out_ms − t_in_ms`, seconds (the pairing table of `macd_pairs` reads it)
    pub hold_s: f64,
}

/// The lots of one (cell, phase) against the OFF row of the same phase.
#[derive(Clone, Debug, Default)]
pub struct LotStats {
    pub lots: f64,
    pub sum_net: f64,
    pub kind_n: [f64; 5],
    pub kind_net: [f64; 5],
    pub side_n: [f64; 2],
    pub side_net: [f64; 2],
    pub common_n: f64,
    pub common_net: f64,
    pub common_off_net: f64,
    pub new_n: f64,
    pub new_net: f64,
    pub lost_n: f64,
    pub lost_off_net: f64,
}

fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}

fn add(a: &mut [f64], i: usize, x: f64) {
    if let Some(v) = a.get_mut(i) {
        *v += x;
    }
}

impl LotStats {
    /// Lots (`n`) and $ of the exit kind `k` of [`kind_of`].
    #[must_use]
    pub fn kind(&self, k: usize) -> (f64, f64) {
        (at(&self.kind_n, k), at(&self.kind_net, k))
    }

    /// Lots and $ of one side: 1 long, 0 short.
    #[must_use]
    pub fn side(&self, s: usize) -> (f64, f64) {
        (at(&self.side_n, s), at(&self.side_net, s))
    }
}

/// The exit kind of a lot: 0 take (`how` 0 / 1), 1 end of tape (3), 2 netted by an opposite fill (21), 3 signal exit (30 – 33), 4 other.
#[must_use]
pub fn kind_of(how: u8) -> usize {
    match how {
        0 | 1 => 0,
        3 => 1,
        21 => 2,
        30..=33 => 3,
        _ => 4,
    }
}

/// `m(p, b)`: the month's net as % of D0 per 30 days.
#[must_use]
pub fn month_pct(net: f64, days: f64, d0: f64) -> f64 {
    100.0 * net * 30.0 / days / d0
}

/// SPEC § 5: `S = median over phases of (min over blocks of m) − ½ (the largest − the smallest of that min over phases)`.
#[must_use]
pub fn score_s(min_m: &[f64]) -> f64 {
    let hi = min_m.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let lo = min_m.iter().copied().fold(f64::INFINITY, f64::min);
    median(min_m) - 0.5 * (hi - lo)
}

/// The median over the phases that exist (an unknown value is left out).
fn med(v: &[f64]) -> f64 {
    let k: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    median(&k)
}

fn vmax(v: &[f64]) -> f64 {
    v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}

fn vmin(v: &[f64]) -> f64 {
    v.iter().copied().fold(f64::INFINITY, f64::min)
}

fn fmt(x: f64, d: usize) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else {
        fmt_f(x, d)
    }
}

fn parse<T: FromStr>(s: &str, what: &str) -> Result<T> {
    s.trim()
        .parse::<T>()
        .map_err(|_| anyhow!("bad {what}: {s:?}"))
}

fn read_cellmap(p: &Path) -> Result<Vec<CellDef>> {
    let t = Tsv::read(p)?;
    let c = |n: &str| t.col(n);
    let (i_id, i_role, i_kind, i_rule, i_mode, i_ib) = (
        c("id")?,
        c("role")?,
        c("kind")?,
        c("rule")?,
        c("mode")?,
        c("intrabar")?,
    );
    let (i_f, i_s, i_g, i_k, i_t, i_pre) = (
        c("fast")?,
        c("slow")?,
        c("sig")?,
        c("timer_k")?,
        c("target_pct")?,
        c("pre")?,
    );
    t.rows
        .iter()
        .map(|r| -> Result<CellDef> {
            Ok(CellDef {
                id: parse(fld(r, i_id), "id")?,
                role: fld(r, i_role).to_string(),
                kind: fld(r, i_kind).to_string(),
                rule: fld(r, i_rule).to_string(),
                mode: parse(fld(r, i_mode), "mode")?,
                intrabar: parse(fld(r, i_ib), "intrabar")?,
                fast: parse(fld(r, i_f), "fast")?,
                slow: parse(fld(r, i_s), "slow")?,
                sig: parse(fld(r, i_g), "sig")?,
                timer_k: parse(fld(r, i_k), "timer_k")?,
                target: fld(r, i_t).to_string(),
                pre: parse(fld(r, i_pre), "pre")?,
            })
        })
        .collect()
}

type BookMap = HashMap<(u32, i64, String), Blk>;

/// `book.tsv` -> (cell, part ms, block key) -> row.
fn read_book(p: &Path) -> Result<BookMap> {
    let t = Tsv::read(p)?;
    let (ic, ip, ib) = (t.col("cell")?, t.col("part")?, t.col("block")?);
    let (i_days, i_pos, i_fills, i_net, i_dd) = (
        t.col("days")?,
        t.col("n_pos")?,
        t.col("n_fills")?,
        t.col("net")?,
        t.col("dd_pct")?,
    );
    let (i_end, i_endn, i_nt, i_ntn, i_peak, i_mean) = (
        t.col("n_end")?,
        t.col("end_net")?,
        t.col("n_netted")?,
        t.col("netted_net")?,
        t.col("peak_open")?,
        t.col("mean_open")?,
    );
    let (ifi, ifa) = (t.col("fp_in")?, t.col("fp_all")?);
    let mut m = HashMap::new();
    for r in &t.rows {
        let g = |k: usize| num(fld(r, k)).unwrap_or(f64::NAN);
        let b = Blk {
            days: g(i_days),
            n_pos: g(i_pos),
            n_fills: g(i_fills),
            net: g(i_net),
            dd_pct: g(i_dd),
            n_end: g(i_end),
            end_net: g(i_endn),
            n_netted: g(i_nt),
            netted_net: g(i_ntn),
            peak_open: g(i_peak),
            mean_open: g(i_mean),
            fp_in: fld(r, ifi).to_string(),
            fp_all: fld(r, ifa).to_string(),
        };
        m.insert(
            (
                parse(fld(r, ic), "cell")?,
                parse(fld(r, ip), "part")?,
                fld(r, ib).to_string(),
            ),
            b,
        );
    }
    Ok(m)
}

/// `coin3.tsv` (the column is `phase`, as the driver writes it), the span `tune`: (cell, phase) -> the sum of the three best coins' nets.
fn read_coin3(p: &Path) -> Result<HashMap<(u32, i64), f64>> {
    let t = Tsv::read(p)?;
    let (ic, ip, isp) = (t.col("cell")?, t.col("phase")?, t.col("span")?);
    let (a, b, c) = (t.col("c1_net")?, t.col("c2_net")?, t.col("c3_net")?);
    let mut m = HashMap::new();
    for r in &t.rows {
        if fld(r, isp) != "tune" {
            continue;
        }
        let v = |i: usize| num(fld(r, i)).unwrap_or(0.0);
        m.insert(
            (parse(fld(r, ic), "cell")?, parse(fld(r, ip), "phase")?),
            v(a) + v(b) + v(c),
        );
    }
    Ok(m)
}

/// The sums of one cell at one phase from its three block rows (`have` is false when a block row is missing: bar (p)).
#[must_use]
pub fn cell_phase(blocks: &[Option<&Blk>], top3: Option<f64>, d0: f64) -> CellPhase {
    if blocks.len() != NB || blocks.iter().any(Option::is_none) {
        return CellPhase::default();
    }
    let mut c = CellPhase {
        min_m: f64::INFINITY,
        pos30_min: f64::INFINITY,
        min_block_net: f64::INFINITY,
        ..CellPhase::default()
    };
    let (mut days, mut open_w) = (0.0, 0.0);
    for (i, b) in blocks.iter().flatten().enumerate() {
        if let Some(v) = c.net_b.get_mut(i) {
            *v = b.net;
        }
        c.net += b.net;
        c.n_pos += b.n_pos;
        c.n_fills += b.n_fills;
        c.min_m = c.min_m.min(month_pct(b.net, b.days, d0));
        c.peak = c.peak.max(b.peak_open);
        days += b.days;
        open_w += b.mean_open * b.days;
        c.n_end += b.n_end;
        c.end_net += b.end_net;
        c.n_netted += b.n_netted;
        c.netted_net += b.netted_net;
        c.pos30_min = c.pos30_min.min(b.n_pos * 30.0 / b.days);
        c.dd_pct = c.dd_pct.max(b.dd_pct);
        c.min_block_net = c.min_block_net.min(b.net);
        c.fp_in.push_str(&b.fp_in);
        c.fp_in.push(',');
        c.fp_all.push_str(&b.fp_all);
        c.fp_all.push(',');
    }
    c.mean_open = open_w / days;
    c.per_k = if c.mean_open > 0.0 {
        c.net / (c.mean_open / 1000.0)
    } else {
        f64::NAN
    };
    c.no3 = top3.map_or(f64::NAN, |t| c.net - t);
    c.have = true;
    c
}

fn field<'a>(f: &[&'a str], i: usize) -> &'a str {
    f.get(i).copied().unwrap_or("")
}

/// The lots of every cell of a pass from `fills.tsv` (streamed: only the columns the tables read).
fn read_fills(p: &Path) -> Result<HashMap<u32, Vec<Lot>>> {
    let f = std::fs::File::open(p).with_context(|| format!("open {}", p.display()))?;
    let mut rd = BufReader::new(f);
    let mut head = String::new();
    rd.read_line(&mut head)?;
    let h: Vec<&str> = head.trim_end().split('\t').collect();
    let ix = |n: &str| {
        h.iter()
            .position(|c| *c == n)
            .ok_or_else(|| anyhow!("fills.tsv: no column {n}"))
    };
    let (ic, icoin, isd, irung, itin, ihow, inet, itout) = (
        ix("cell")?,
        ix("coin")?,
        ix("sd")?,
        ix("rung")?,
        ix("t_in_ms")?,
        ix("how")?,
        ix("net_usd")?,
        ix("t_out_ms")?,
    );
    let need = [ic, icoin, isd, irung, itin, ihow, inet, itout]
        .into_iter()
        .max()
        .unwrap_or(0);
    let mut coins: HashMap<String, u32> = HashMap::new();
    let mut out: HashMap<u32, Vec<Lot>> = HashMap::new();
    let mut line = String::new();
    loop {
        line.clear();
        if rd.read_line(&mut line)? == 0 {
            break;
        }
        let f: Vec<&str> = line.trim_end().split('\t').collect();
        if f.len() <= need {
            continue;
        }
        let n = coins.len();
        let coin = *coins
            .entry(field(&f, icoin).to_string())
            .or_insert_with(|| u32::try_from(n).unwrap_or(u32::MAX));
        let lot = Lot {
            key: (
                coin,
                if field(&f, isd).starts_with('-') {
                    -1
                } else {
                    1
                },
                parse(field(&f, itin), "t_in_ms")?,
                parse(field(&f, irung), "rung")?,
            ),
            net: parse(field(&f, inet), "net_usd")?,
            how: parse(field(&f, ihow), "how")?,
            hold_s: (parse::<f64>(field(&f, itout), "t_out_ms")?
                - parse::<f64>(field(&f, itin), "t_in_ms")?)
                / 1000.0,
        };
        out.entry(parse(field(&f, ic), "cell")?)
            .or_default()
            .push(lot);
    }
    Ok(out)
}

/// The lots of one cell against the OFF lots of the same phase.
#[must_use]
pub fn lot_stats(lots: &[Lot], off: &HashMap<Key, f64>) -> LotStats {
    let mut s = LotStats::default();
    let mut seen: HashSet<Key> = HashSet::new();
    for l in lots {
        s.lots += 1.0;
        s.sum_net += l.net;
        let k = kind_of(l.how);
        add(&mut s.kind_n, k, 1.0);
        add(&mut s.kind_net, k, l.net);
        let sd = usize::from(l.key.1 > 0);
        add(&mut s.side_n, sd, 1.0);
        add(&mut s.side_net, sd, l.net);
        seen.insert(l.key);
        if let Some(o) = off.get(&l.key) {
            s.common_n += 1.0;
            s.common_net += l.net;
            s.common_off_net += o;
        } else {
            s.new_n += 1.0;
            s.new_net += l.net;
        }
    }
    for (k, o) in off {
        if !seen.contains(k) {
            s.lost_n += 1.0;
            s.lost_off_net += o;
        }
    }
    s
}

/// The data of one phase's pass.
struct PhaseData {
    ph: i64,
    fills: HashMap<u32, Vec<Lot>>,
    off: HashMap<Key, f64>,
}

/// Everything of one cell over the four phases.
struct CellRes {
    def: CellDef,
    cp: Vec<CellPhase>,
    ls: Vec<LotStats>,
}

impl CellRes {
    fn pv(&self, f: impl Fn(&CellPhase) -> f64) -> Vec<f64> {
        self.cp.iter().map(f).collect()
    }

    fn lv(&self, f: impl Fn(&LotStats) -> f64) -> Vec<f64> {
        self.ls.iter().map(f).collect()
    }

    /// The median over the phases of a column of the book.
    fn pm(&self, f: impl Fn(&CellPhase) -> f64) -> f64 {
        med(&self.pv(f))
    }

    fn lm(&self, f: impl Fn(&LotStats) -> f64) -> f64 {
        med(&self.lv(f))
    }

    fn months(&self) -> [f64; NB] {
        [0, 1, 2].map(|b| self.pm(|x| x.nb(b)))
    }

    fn any_phase(&self, f: impl Fn(&CellPhase) -> bool) -> bool {
        self.cp.iter().any(|x| x.have && f(x))
    }

    fn peak(&self) -> f64 {
        vmax(&self.pv(|x| x.peak))
    }

    fn s(&self) -> f64 {
        score_s(&self.pv(|x| x.min_m))
    }

    fn rej_a(&self) -> bool {
        self.any_phase(|x| x.min_block_net < 0.0)
    }

    fn x_f(&self, off_months: &[f64; NB]) -> bool {
        self.months().iter().zip(off_months).all(|(a, b)| a >= b)
    }
}

/// The OFF row against run J's book: per (phase, block) the net, positions, lots and the fingerprint of the whole book.
fn gate_ref(
    book: &BookMap,
    ref_book: &Path,
    ref_cell: u32,
    off_id: u32,
    g: &mut String,
) -> Result<()> {
    let rb = read_book(ref_book)?;
    let (mut n, mut eq) = (0, 0);
    for ph in PHASES {
        for b in BLOCKS {
            let (Some(a), Some(r)) = (
                book.get(&(off_id, ph, b.to_string())),
                rb.get(&(ref_cell, ph, b.to_string())),
            ) else {
                continue;
            };
            n += 1;
            let same = (a.net - r.net).abs() < 1e-6
                && (a.n_pos - r.n_pos).abs() < 0.5
                && (a.n_fills - r.n_fills).abs() < 0.5
                && a.fp_all == r.fp_all;
            if same {
                eq += 1;
            } else {
                let _ = writeln!(
                    g,
                    "ref MISMATCH phase {ph} block {b}: net {} vs {}, pos {} vs {}, lots {} vs {}, fp_all equal {}",
                    a.net,
                    r.net,
                    a.n_pos,
                    r.n_pos,
                    a.n_fills,
                    r.n_fills,
                    a.fp_all == r.fp_all
                );
            }
        }
    }
    let _ = writeln!(
        g,
        "ref_equal {eq} of {n} (phase x block rows of run J cell {ref_cell}: net, positions, lots, fp_all)"
    );
    Ok(())
}

/// The level of a cell on an axis of [`AXES`].
fn level_of(axis: &str, d: &CellDef) -> String {
    match axis {
        "rule" => d.rule.clone(),
        "mode" => d.mode.to_string(),
        "reading" => d.intrabar.to_string(),
        "fast" => d.fast.to_string(),
        "slow" => d.slow.to_string(),
        _ => d.sig.to_string(),
    }
}

/// What the four passes of a host hold: the cell list, the account book, the lots by phase, the three-best-coins sums.
type Passes = (
    Vec<CellDef>,
    BookMap,
    Vec<PhaseData>,
    HashMap<(u32, i64), f64>,
);

/// Reads the four passes of the host.
fn read_passes(a: &MacdTablesArgs, g: &mut String) -> Result<Passes> {
    let host = a.host.as_str();
    let mut defs: Vec<CellDef> = Vec::new();
    let mut book: BookMap = HashMap::new();
    let mut top3: HashMap<(u32, i64), f64> = HashMap::new();
    let mut pds: Vec<PhaseData> = Vec::new();
    for ph in PHASES {
        let d = a.dir.join(format!("{host}-p{ph}"));
        if defs.is_empty() {
            defs = read_cellmap(&d.join("cellmap.tsv"))?;
        }
        let o = d.join("out");
        book.extend(read_book(&o.join("book.tsv"))?);
        top3.extend(read_coin3(&o.join("coin3.tsv"))?);
        let fills = read_fills(&o.join("fills.tsv"))?;
        let rows = book.keys().filter(|k| k.1 == ph).count();
        let _ = writeln!(
            g,
            "pass {host}-p{ph}: book rows {rows} (cells x blocks), cells with lots {}",
            fills.len()
        );
        pds.push(PhaseData {
            ph,
            fills,
            off: HashMap::new(),
        });
    }
    Ok((defs, book, pds, top3))
}

/// `alpha-wickentry retune macd-tables`.
#[allow(clippy::too_many_lines)]
pub fn cmd_macd_tables(a: &MacdTablesArgs) -> Result<()> {
    let host = a.host.as_str();
    let mut g = String::new();
    let (defs, book, mut pds, top3) = read_passes(a, &mut g)?;
    let off_id = defs
        .iter()
        .find(|c| c.role == "off")
        .map(|c| c.id)
        .ok_or_else(|| anyhow!("no OFF cell in cellmap"))?;
    for pd in &mut pds {
        pd.off = pd
            .fills
            .get(&off_id)
            .map(|v| v.iter().map(|l| (l.key, l.net)).collect())
            .unwrap_or_default();
    }
    let [b0, b1, b2] = BLOCKS;
    let res: Vec<CellRes> = defs
        .iter()
        .map(|def| {
            let (cp, ls): (Vec<CellPhase>, Vec<LotStats>) = pds
                .iter()
                .map(|pd| {
                    let get = |b: &str| book.get(&(def.id, pd.ph, b.to_string()));
                    let cp = cell_phase(
                        &[get(b0), get(b1), get(b2)],
                        top3.get(&(def.id, pd.ph)).copied(),
                        a.d0,
                    );
                    let lots = pd.fills.get(&def.id).map_or(&[][..], Vec::as_slice);
                    (cp, lot_stats(lots, &pd.off))
                })
                .unzip();
            CellRes {
                def: def.clone(),
                cp,
                ls,
            }
        })
        .collect();
    let off = res
        .iter()
        .find(|c| c.def.id == off_id)
        .ok_or_else(|| anyhow!("OFF row missing"))?;
    let off_months = off.months();
    let off_net = off.pm(|x| x.net);
    let off_per_k = off.pm(|x| x.per_k);
    // gates
    let off_s = off.s();
    let off_peak = off.peak();
    let _ = writeln!(
        g,
        "OFF {host}: S {} S_own {} peak open {} net median-phase {} (months {} / {} / {})",
        fmt(off_s, 4),
        fmt(off_s * a.d0 / off_peak, 4),
        fmt(off_peak, 0),
        fmt(off_net, 2),
        fmt(at(&off_months, 0), 2),
        fmt(at(&off_months, 1), 2),
        fmt(at(&off_months, 2), 2)
    );
    if let Some(rs) = a.ref_s {
        let _ = writeln!(
            g,
            "S_ref {} S_here {} equal_to_4_digits {}",
            fmt(rs, 4),
            fmt(off_s, 4),
            fmt(rs, 4) == fmt(off_s, 4)
        );
    }
    if let (Some(rb), Some(rc)) = (&a.ref_book, a.ref_cell) {
        gate_ref(&book, rb, rc, off_id, &mut g)?;
    }
    let lot_diff = |c: &CellRes| {
        c.cp.iter()
            .zip(&c.ls)
            .filter(|(cp, ls)| cp.have && ls.lots > 0.0)
            .map(|(cp, ls)| (cp.net - ls.sum_net).abs())
            .fold(0.0, f64::max)
    };
    let _ = writeln!(
        g,
        "lots_vs_book_max_abs_diff_usd {}",
        fmt(res.iter().map(lot_diff).fold(0.0, f64::max), 6)
    );
    let first_in = |c: &CellRes| c.cp.first().map(|x| x.fp_in.clone());
    let distinct_in: HashSet<Option<String>> = res.iter().map(first_in).collect();
    let distinct_all: HashSet<Option<String>> = res
        .iter()
        .map(|c| c.cp.first().map(|x| x.fp_all.clone()))
        .collect();
    let _ = writeln!(
        g,
        "distinct_fill_sets_phase0 {} of {} cells (fp_in), distinct_books {} (fp_all)",
        distinct_in.len(),
        res.len(),
        distinct_all.len()
    );
    // the best baseline of each mode (median-phase net)
    let mut best_base: BTreeMap<i64, (u32, f64)> = BTreeMap::new();
    for c in &res {
        if matches!(c.def.role.as_str(), "timer" | "lower" | "target") {
            let n = c.pm(|x| x.net);
            let e = best_base.entry(c.def.mode).or_insert((c.def.id, n));
            if n > e.1 {
                *e = (c.def.id, n);
            }
        }
    }
    let off_in = first_in(off);
    let mut t = String::from(HEAD);
    t.push('\n');
    for c in &res {
        let net_v = c.pv(|x| x.net);
        let net = med(&net_v);
        let nb = c.months();
        let ph_med = |f: &dyn Fn(&CellPhase) -> f64| med(&c.pv(|x| f(x)));
        let s = c.s();
        let peak = c.peak();
        let all_have = c.cp.iter().all(|x| x.have);
        let per_k = c.pm(|x| x.per_k);
        let bb = best_base.get(&c.def.mode).copied();
        let ph_sum = |f: &dyn Fn(&LotStats) -> (f64, f64)| (c.lm(|l| f(l).0), c.lm(|l| f(l).1));
        let (take_n, take_net) = ph_sum(&|l| l.kind(0));
        let (eot_n, eot_net) = ph_sum(&|l| l.kind(1));
        let (net_n, net_net) = ph_sum(&|l| l.kind(2));
        let (sig_n, sig_net) = ph_sum(&|l| l.kind(3));
        let (long_n, long_net) = ph_sum(&|l| l.side(1));
        let (short_n, short_net) = ph_sum(&|l| l.side(0));
        let d = &c.def;
        let row: Vec<String> = vec![
            d.id.to_string(),
            d.role.clone(),
            d.kind.clone(),
            d.rule.clone(),
            d.mode.to_string(),
            d.intrabar.to_string(),
            d.fast.to_string(),
            d.slow.to_string(),
            d.sig.to_string(),
            d.timer_k.to_string(),
            d.target.clone(),
            d.pre.to_string(),
            fmt(net, 2),
            fmt(at(&nb, 0), 2),
            fmt(at(&nb, 1), 2),
            fmt(at(&nb, 2), 2),
            fmt(at(&net_v, 0), 2),
            fmt(at(&net_v, 1), 2),
            fmt(at(&net_v, 2), 2),
            fmt(at(&net_v, 3), 2),
            fmt(vmax(&net_v) - vmin(&net_v), 2),
            fmt(c.pm(|x| x.n_pos), 1),
            fmt(c.pm(|x| x.n_fills), 1),
            fmt(ph_med(&|x| x.net / x.n_pos), 3),
            fmt(ph_med(&|x| x.net / x.n_fills), 3),
            fmt(100.0 * net / off_net, 2),
            fmt(net - off_net, 2),
            fmt(s, 4),
            fmt(s * a.d0 / peak, 4),
            fmt(peak, 0),
            fmt(c.pm(|x| x.min_block_net), 2),
            fmt(c.pm(|x| x.pos30_min), 1),
            fmt(c.pm(|x| x.no3), 2),
            fmt(ph_med(&|x| 100.0 * x.n_end / x.n_fills), 2),
            fmt(ph_med(&|x| 100.0 * x.end_net.abs() / x.net.abs()), 2),
            fmt(per_k, 3),
            fmt(per_k / off_per_k, 3),
            u8::from(c.rej_a()).to_string(),
            u8::from(c.any_phase(|x| x.peak > a.d0)).to_string(),
            u8::from(!all_have).to_string(),
            u8::from(c.any_phase(|x| x.pos30_min < 100.0)).to_string(),
            u8::from(c.any_phase(|x| x.no3 < 0.0)).to_string(),
            u8::from(
                c.any_phase(|x| x.n_end > 0.05 * x.n_fills || x.end_net.abs() > 0.1 * x.net.abs()),
            )
            .to_string(),
            u8::from(per_k < 0.9 * off_per_k).to_string(),
            u8::from(c.x_f(&off_months)).to_string(),
            bb.map_or(-1, |x| i64::from(x.0)).to_string(),
            fmt(bb.map_or(f64::NAN, |x| x.1), 2),
            fmt(net - bb.map_or(f64::NAN, |x| x.1), 2),
            u8::from(first_in(c) == off_in).to_string(),
            fmt(c.lm(|l| l.common_n), 1),
            fmt(c.lm(|l| l.common_net), 2),
            fmt(c.lm(|l| l.common_off_net), 2),
            fmt(c.lm(|l| l.common_net - l.common_off_net), 2),
            fmt(c.lm(|l| l.new_n), 1),
            fmt(c.lm(|l| l.new_net), 2),
            fmt(c.lm(|l| l.new_net / l.new_n), 3),
            fmt(c.lm(|l| l.lost_n), 1),
            fmt(c.lm(|l| l.lost_off_net), 2),
            fmt(take_n, 1),
            fmt(take_net, 2),
            fmt(eot_n, 1),
            fmt(eot_net, 2),
            fmt(net_n, 1),
            fmt(net_net, 2),
            fmt(sig_n, 1),
            fmt(sig_net, 2),
            fmt(long_n, 1),
            fmt(long_net, 2),
            fmt(short_n, 1),
            fmt(short_net, 2),
            fmt(lot_diff(c), 6),
        ];
        debug_assert_eq!(row.len(), HEAD.split('\t').count());
        t.push_str(&row.join("\t"));
        t.push('\n');
    }
    // by level: the periods over the lattice cells, rule / mode / reading over every MACD cell
    let mut lv = String::from(
        "axis\tlevel\tn_cells\tshare_of_off_med\tshare_of_off_min\tshare_of_off_max\tn_rej_a\tn_xf\n",
    );
    let macd_cells: Vec<&CellRes> = res.iter().filter(|c| c.def.kind == "m").collect();
    for (name, lattice_only) in AXES {
        let mut groups: BTreeMap<String, Vec<&CellRes>> = BTreeMap::new();
        for &c in &macd_cells {
            if lattice_only && c.def.role != "lattice" {
                continue;
            }
            groups.entry(level_of(name, &c.def)).or_default().push(c);
        }
        for (lvl, cs) in groups {
            let sh: Vec<f64> = cs
                .iter()
                .map(|c| 100.0 * c.pm(|x| x.net) / off_net)
                .collect();
            let _ = writeln!(
                lv,
                "{name}\t{lvl}\t{}\t{}\t{}\t{}\t{}\t{}",
                cs.len(),
                fmt(median(&sh), 2),
                fmt(vmin(&sh), 2),
                fmt(vmax(&sh), 2),
                cs.iter().filter(|c| c.rej_a()).count(),
                cs.iter().filter(|c| c.x_f(&off_months)).count()
            );
        }
    }
    // the counts of the report: all exit cells and by mode, against the best baseline
    let mut sm = String::from(
        "scope\tn_exit\tn_net_ge_off\tn_xf\tn_rej_a\tn_rej_e\tshare_best_pct\tshare_median_pct\tbest_base_id\tbest_base_net\tn_above_best_base\tbest_exit_id\tbest_exit_net\n",
    );
    for (scope, mode) in [("all", 0i64), ("m1", 1), ("m2", 2)] {
        let cs: Vec<&CellRes> = macd_cells
            .iter()
            .copied()
            .filter(|c| mode == 0 || c.def.mode == mode)
            .collect();
        let nets: Vec<f64> = cs.iter().map(|c| c.pm(|x| x.net)).collect();
        let shares: Vec<f64> = nets.iter().map(|n| 100.0 * n / off_net).collect();
        let bb = best_base
            .iter()
            .filter(|(m, _)| mode == 0 || **m == mode)
            .map(|(_, v)| *v)
            .fold(None, |m: Option<(u32, f64)>, x| match m {
                Some(y) if y.1 >= x.1 => Some(y),
                _ => Some(x),
            });
        let bbn = bb.map_or(f64::NAN, |x| x.1);
        let (bi, bn) = cs
            .iter()
            .zip(&nets)
            .fold((-1i64, f64::NEG_INFINITY), |m, (c, n)| {
                if *n > m.1 {
                    (i64::from(c.def.id), *n)
                } else {
                    m
                }
            });
        let _ = writeln!(
            sm,
            "{scope}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{bi}\t{}",
            cs.len(),
            nets.iter().filter(|n| **n >= off_net).count(),
            cs.iter().filter(|c| c.x_f(&off_months)).count(),
            cs.iter().filter(|c| c.rej_a()).count(),
            cs.iter().filter(|c| c.any_phase(|x| x.peak > a.d0)).count(),
            fmt(vmax(&shares), 2),
            fmt(median(&shares), 2),
            bb.map_or(-1, |x| i64::from(x.0)),
            fmt(bbn, 2),
            nets.iter().filter(|n| **n > bbn).count(),
            fmt(bn, 2)
        );
    }
    // the paired same-entries table (the lots of every pass are already in memory)
    let ids: Vec<u32> = defs.iter().map(|d| d.id).collect();
    let passes: Vec<(i64, &HashMap<u32, Vec<Lot>>)> =
        pds.iter().map(|pd| (pd.ph, &pd.fills)).collect();
    let (pairs, pair_gates) = macd_pairs::pairs_tsv(&ids, off_id, &passes);
    g.push_str(&pair_gates);
    std::fs::create_dir_all(&a.out)?;
    write_file(&a.out.join(format!("pairs-{host}.tsv")), &pairs)?;
    write_file(&a.out.join(format!("cells-{host}.tsv")), &t)?;
    write_file(&a.out.join(format!("levels-{host}.tsv")), &lv)?;
    write_file(&a.out.join(format!("summary-{host}.tsv")), &sm)?;
    write_file(&a.out.join(format!("gates-{host}.txt")), &g)?;
    println!(
        "macd-tables {host}: {} cells, {} gate lines",
        res.len(),
        g.lines().count()
    );
    Ok(())
}
