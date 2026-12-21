//! TK-1125, H-465: the reading of the two-setting MACD run (`kb/task/TK-1125/macd-exit/two-set-prereg.md` § 4 with `two-set-amendment-1.md` items 2, 2a, 3, 5, 6, 8). Written before the run; every number and label is computed here.
//!
//! `alpha-wickentry retune two-set-tables --runs p0=DIR,p250=DIR,p500=DIR,p750=DIR --out DIR`: each DIR is a `retune run --marks --dump-fills` pass of the cells of `tools/p42/tk1125/two_set_cells.py` at one phase
//! (`fills.tsv`, `macd-shape.tsv`, `risk.tsv`, `risk-days.tsv`, `marks.tsv`, `margin.tsv`; also found under `DIR/out/`). Writes `gate.txt`, `two-set.md` (labels, comparisons), `two-set-cmp.tsv` (with months and phases),
//! `two-set-live.tsv`, `two-set-cells.tsv`. The gate: cell 4060 equals cell 4000 in phase 0 lot by lot; a difference = `Ok(false)` (the binary exits 3) and no labels are written.
//!
//! Per lot, from the dump: the entry colour (`mx_p_entry_fav`), the seconds from the middle to the exit print (`mx_t_sig_ms` less `mx_p_nrun` bars; P-kind exits only), the granted share `w` (`fills-cap.tsv`), the re-entry gap.
//! What the dump does not carry is printed as `not in the dump`. LYNUSDT in the input, or a lot whose money is not a number, is an error.
//!
//! The paired lots are matched within a phase by (coin, side, window, rung, entry print). The band is a day-block bootstrap of the pooled mean (the day of the entry print, UTC): the same drawn days for every phase and comparison.

use super::combos_tables::{draws_of, id_of, parse_f, read_days, read_risk, read_tsv, sc, Rec};
use super::risk::DayRow;
use super::volcut::{median, write_file};
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

pub const PHASES: [i64; 4] = [0, 250, 500, 750];
const POS_USD: f64 = 500.0;
const EXCLUDED_COIN: &str = "LYNUSDT";
const NOT_IN_DUMP: &str = "not in the dump";
/// The label of § 3 B: this long since the rung's exit.
const REENTRY_MS: i64 = 120_000;
const DAY_MS: i64 = 86_400_000;
const HOW_STOP: u8 = 4;
const KIND_P: u8 = 8;
const GATE_CELL: u32 = 4060;
const GATE_REF: u32 = 4000;
const LEVS: [f64; 4] = [2.0, 3.0, 5.0, 10.0];

pub struct TwoSetArgs {
    /// `(phase, run directory)`, one per phase of [`PHASES`]
    pub runs: Vec<(i64, PathBuf)>,
    pub out: PathBuf,
    /// the first UTC day of the run's blocks (`2026-10-01`); default = the first block key of `marks.tsv` + `-01`
    pub from: Option<String>,
    pub d0: f64,
    pub draws: usize,
    pub block: usize,
    pub seed: u64,
}

/// `p0=DIR,p250=DIR,p500=DIR,p750=DIR`.
pub fn parse_runs(s: &str) -> Result<Vec<(i64, PathBuf)>> {
    let mut out: Vec<(i64, PathBuf)> = Vec::new();
    for item in s.split(',').filter(|x| !x.is_empty()) {
        let (p, d) = item
            .split_once('=')
            .ok_or_else(|| anyhow!("--runs item {item:?}: `p<phase>=DIR`"))?;
        let ph: i64 = p
            .strip_prefix('p')
            .and_then(|v| v.parse().ok())
            .ok_or_else(|| anyhow!("--runs item {item:?}: `p<phase>=DIR`"))?;
        out.push((ph, PathBuf::from(d)));
    }
    out.sort_by_key(|x| x.0);
    let got: Vec<i64> = out.iter().map(|x| x.0).collect();
    if got != PHASES {
        bail!("--runs: the phases are {got:?}, want {PHASES:?}");
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the cells of `two_set_cells.py`

/// One block (main = the owner's set on 0.25-s bars, second = 2 / 39 / 15 on 0.1-s bars).
pub struct BlockDef {
    pub name: &'static str,
    pub base: u32,
    pub first: &'static str,
    pub sets: [&'static str; 3],
    /// (cell id, bars)
    pub timers: &'static [(u32, u32)],
    /// the delayed plain P: (cell id, extra ms), plain P itself first
    pub delayed: &'static [(u32, u32)],
    /// the cell the zero-line cells are read against
    pub zero_base: u32,
}

pub const MAIN: BlockDef = BlockDef {
    name: "main",
    base: 4000,
    first: "6/52/21",
    sets: ["9/78/32", "12/104/42", "15/130/53"],
    timers: &[
        (4010, 21),
        (4011, 26),
        (4012, 32),
        (4013, 40),
        (4014, 48),
        (4015, 56),
    ],
    delayed: &[(4000, 0), (4041, 1000), (4042, 2000), (4043, 4000)],
    zero_base: 4020,
};

pub const SECOND: BlockDef = BlockDef {
    name: "second",
    base: 4100,
    first: "2/39/15",
    sets: ["3/58/22", "4/78/30", "5/98/38"],
    timers: &[(4110, 13), (4111, 16), (4112, 20), (4113, 25), (4114, 30)],
    delayed: &[],
    zero_base: 4100,
};

/// The live (re-entry) cells: (cell, what).
pub const LIVE: [(u32, &str); 10] = [
    (4030, "main live plain P, new impulse"),
    (4031, "main live Z x1.5"),
    (4032, "main live Z x2"),
    (4033, "main live Z x2.5"),
    (4051, "main live T, new impulse"),
    (4034, "main live plain P, free re-entry"),
    (4130, "second live plain P, new impulse"),
    (4131, "second live Z x1.5"),
    (4132, "second live Z x2"),
    (4133, "second live Z x2.5"),
];

/// Every cell of one phase with its name.
#[must_use]
pub fn cell_names(phase: i64) -> Vec<(u32, String)> {
    let mut v: Vec<(u32, String)> = Vec::new();
    for b in [&MAIN, &SECOND] {
        v.push((b.base, format!("{} plain P {}", b.name, b.first)));
        for (j, s) in (1u32..).zip(b.sets) {
            v.push((b.base + j, format!("{} Z {s}", b.name)));
            v.push((b.base + 3 + j, format!("{} set alone {s}", b.name)));
            v.push((b.base + 20 + j, format!("{} Z to zero line {s}", b.name)));
        }
        for &(id, bars) in b.timers {
            v.push((id, format!("{} timer {bars} bars", b.name)));
        }
    }
    v.push((4020, "main Z to zero line, second = first".into()));
    for &(id, ms) in MAIN.delayed.iter().skip(1) {
        v.push((id, format!("main plain P, signal +{ms} ms")));
    }
    v.push((4050, "main T, one fill".into()));
    v.push((4052, "2/39/15 then 6/52/21".into()));
    v.extend(LIVE.iter().map(|&(i, w)| (i, w.to_string())));
    if phase == 0 {
        v.push((GATE_CELL, "gate: Z second = first".into()));
    }
    v.sort_by_key(|x| x.0);
    v
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the files of one pass

/// One lot of `fills.tsv` with the labels of `macd-shape.tsv`.
#[derive(Clone, Debug)]
pub struct Lot {
    pub coin: u32,
    pub long: bool,
    pub rung: u32,
    pub win_d: i64,
    pub t_in: i64,
    pub t_out: i64,
    pub p_out: f64,
    pub net_bps: f64,
    pub net_usd: f64,
    pub how: u8,
    pub job: u32,
    pub pos: u32,
    /// `mx_kind` (255 = none)
    pub kind: u8,
    /// `mx_brk_new`, NaN = empty
    pub brk_new: f64,
    /// `mx_p_entry_fav` 1 / 0, NaN = not in the dump
    pub entry_fav: f64,
    /// seconds from the middle to the exit print, NaN = not in the dump
    pub mid_s: f64,
    /// the granted share of the 500 $ lot and the pieces of its maker exit (`fills-cap.tsv`)
    pub w: f64,
    pub parts: u32,
}

type Key = (u32, bool, i64, u32, i64);

impl Lot {
    #[must_use]
    pub fn key(&self) -> Key {
        (self.coin, self.long, self.win_d, self.rung, self.t_in)
    }

    #[must_use]
    pub fn hold_s(&self) -> f64 {
        f64_from_i64(self.t_out - self.t_in) / 1000.0
    }
}

/// Names -> numbers, shared by the passes after their reading.
#[derive(Default)]
struct Intern {
    names: Vec<String>,
    ids: HashMap<String, u32>,
}

impl Intern {
    fn id(&mut self, s: &str) -> u32 {
        if let Some(&i) = self.ids.get(s) {
            return i;
        }
        let i = u32::try_from(self.names.len()).unwrap_or(u32::MAX);
        self.names.push(s.to_string());
        self.ids.insert(s.to_string(), i);
        i
    }
}

struct Pass {
    lots: HashMap<u32, Vec<Lot>>,
    coins: Intern,
    risk: HashMap<u32, Rec>,
    days: HashMap<u32, Vec<DayRow>>,
    /// the blocks of the run: (key, days)
    blocks: Vec<(String, usize)>,
    /// (cell, block key) -> liquidated positions at 2x, 3x, 5x, 10x
    liq: HashMap<(u32, String), [f64; 4]>,
}

fn file_of(dir: &Path, name: &str) -> PathBuf {
    let p = dir.join(name);
    if p.exists() {
        p
    } else {
        dir.join("out").join(name)
    }
}

struct Reader {
    rd: BufReader<std::fs::File>,
    head: Vec<String>,
    line: String,
    path: PathBuf,
}

impl Reader {
    fn open(path: PathBuf) -> Result<Self> {
        let f = std::fs::File::open(&path).with_context(|| format!("open {}", path.display()))?;
        let mut rd = BufReader::new(f);
        let mut h = String::new();
        rd.read_line(&mut h)?;
        Ok(Self {
            rd,
            head: h.trim_end().split('\t').map(str::to_string).collect(),
            line: String::new(),
            path,
        })
    }

    fn col(&self, n: &str) -> Result<usize> {
        self.head
            .iter()
            .position(|c| c == n)
            .ok_or_else(|| anyhow!("{}: no column {n}", self.path.display()))
    }

    fn next(&mut self) -> Result<bool> {
        self.line.clear();
        Ok(self.rd.read_line(&mut self.line)? > 0)
    }

    fn fields(&self) -> Vec<&str> {
        self.line
            .trim_end_matches(['\n', '\r'])
            .split('\t')
            .collect()
    }
}

fn num<T: std::str::FromStr>(f: &[&str], i: usize, what: &str) -> Result<T> {
    let s = f.get(i).copied().unwrap_or("");
    s.parse().map_err(|_| anyhow!("fills: bad {what}: {s:?}"))
}

/// `fills.tsv` and `macd-shape.tsv` of one pass, read side by side (the driver writes a row of each per lot in the same order).
fn read_lots(dir: &Path) -> Result<(HashMap<u32, Vec<Lot>>, Intern)> {
    let mut f = Reader::open(file_of(dir, "fills.tsv"))?;
    let mut s = Reader::open(file_of(dir, "macd-shape.tsv"))?;
    let mut k = Reader::open(file_of(dir, "fills-cap.tsv"))?;
    let c = |n: &str| f.col(n);
    let (ic, ij, iep, icoin, ipos, ilot) = (
        c("cell")?,
        c("job")?,
        c("ep")?,
        c("coin")?,
        c("pos")?,
        c("lot")?,
    );
    let (isd, irung, iwin, itin, itout, ipout) = (
        c("sd")?,
        c("rung")?,
        c("win_d_ms")?,
        c("t_in_ms")?,
        c("t_out_ms")?,
        c("p_out")?,
    );
    let (ihow, ibps, iusd) = (c("how")?, c("net_bps")?, c("net_usd")?);
    let (sc_, sj, sep, slot) = (s.col("cell")?, s.col("job")?, s.col("ep")?, s.col("lot")?);
    let (skind, snew) = (s.col("mx_kind")?, s.col("mx_brk_new")?);
    let (sfav, snrun, stsig) = (
        s.col("mx_p_entry_fav")?,
        s.col("mx_p_nrun")?,
        s.col("mx_t_sig_ms")?,
    );
    let (kc, kj, kep, klot) = (k.col("cell")?, k.col("job")?, k.col("ep")?, k.col("lot")?);
    let (kw, kparts) = (k.col("w")?, k.col("parts")?);
    let (mut coins, mut jobs) = (Intern::default(), Intern::default());
    let mut out: HashMap<u32, Vec<Lot>> = HashMap::new();
    while f.next()? {
        if !s.next()? {
            bail!("{}: fewer rows than fills.tsv", s.path.display());
        }
        if !k.next()? {
            bail!("{}: fewer rows than fills.tsv", k.path.display());
        }
        let v = f.fields();
        let w = s.fields();
        let cap = k.fields();
        for (a, b) in [(ic, sc_), (ij, sj), (iep, sep), (ilot, slot)] {
            if v.get(a) != w.get(b) {
                bail!("{}: the rows are not those of fills.tsv", s.path.display());
            }
        }
        for (a, b) in [(ic, kc), (ij, kj), (iep, kep), (ilot, klot)] {
            if v.get(a) != cap.get(b) {
                bail!("{}: the rows are not those of fills.tsv", k.path.display());
            }
        }
        let get = |i: usize| v.get(i).copied().unwrap_or("");
        let shape = |i: usize| w.get(i).copied().unwrap_or("");
        let cell: u32 = num(&v, ic, "cell")?;
        let name = || {
            format!(
                "{}: cell {cell} coin {} side {} rung {} entry {} ms",
                f.path.display(),
                get(icoin),
                get(isd),
                get(irung),
                get(itin)
            )
        };
        if get(icoin) == EXCLUDED_COIN {
            bail!("{}: {EXCLUDED_COIN} is excluded from this run", name());
        }
        let (net_bps, net_usd): (f64, f64) = (num(&v, ibps, "net_bps")?, num(&v, iusd, "net_usd")?);
        if !net_bps.is_finite() || !net_usd.is_finite() {
            bail!(
                "{}: net_bps {net_bps}, net_usd {net_usd}: not a number",
                name()
            );
        }
        let (t_out, kind): (i64, u8) = (
            num(&v, itout, "t_out_ms")?,
            shape(skind).parse().unwrap_or(255),
        );
        // the bar of the cell's block: the middle is `mx_p_nrun` bars before the end of the signal's bar
        let bar_ms = if cell >= SECOND.base { 100.0 } else { 250.0 };
        let nrun = parse_f(shape(snrun));
        let t_sig = parse_f(shape(stsig));
        let mid_s = if kind == KIND_P && t_sig > 0.0 {
            (f64_from_i64(t_out) - (t_sig - nrun * bar_ms)) / 1000.0
        } else {
            f64::NAN
        };
        let lot = Lot {
            coin: coins.id(get(icoin)),
            long: !get(isd).starts_with('-'),
            rung: num(&v, irung, "rung")?,
            win_d: num(&v, iwin, "win_d_ms")?,
            t_in: num(&v, itin, "t_in_ms")?,
            t_out,
            p_out: num(&v, ipout, "p_out")?,
            net_bps,
            net_usd,
            how: num(&v, ihow, "how")?,
            job: jobs.id(get(ij)),
            pos: num(&v, ipos, "pos")?,
            kind,
            brk_new: parse_f(shape(snew)),
            entry_fav: parse_f(shape(sfav)),
            mid_s,
            w: num(&cap, kw, "w")?,
            parts: num(&cap, kparts, "parts")?,
        };
        out.entry(cell).or_default().push(lot);
    }
    for r in [&mut s, &mut k] {
        if r.next()? {
            bail!("{}: more rows than fills.tsv", r.path.display());
        }
    }
    Ok((out, coins))
}

fn read_marks_blocks(p: &Path, cell: u32) -> Result<Vec<(String, usize)>> {
    let (h, rows) = read_tsv(p)?;
    let ix = |n: &str| {
        h.iter()
            .position(|c| c == n)
            .ok_or_else(|| anyhow!("marks: no column {n}"))
    };
    let (ic, ib, is) = (ix("cell")?, ix("block")?, ix("seconds")?);
    let g = |r: &Vec<String>, i: usize| r.get(i).cloned().unwrap_or_default();
    Ok(rows
        .iter()
        .filter(|r| g(r, ic).parse() == Ok(cell))
        .map(|r| {
            let s: usize = g(r, is).parse().unwrap_or(0);
            (g(r, ib), s / 86_400)
        })
        .collect())
}

fn read_liq(p: &Path) -> Result<HashMap<(u32, String), [f64; 4]>> {
    let (h, rows) = read_tsv(p)?;
    let ix = |n: &str| {
        h.iter()
            .position(|c| c == n)
            .ok_or_else(|| anyhow!("margin: no column {n}"))
    };
    let (ic, ib) = (ix("cell")?, ix("block")?);
    let cols = [ix("B2_n")?, ix("B3_n")?, ix("B5_n")?, ix("B10_n")?];
    let g = |r: &Vec<String>, i: usize| parse_f(r.get(i).map_or("", String::as_str));
    Ok(rows
        .iter()
        .map(|r| {
            let mut a = [0.0; 4];
            for (v, &i) in a.iter_mut().zip(&cols) {
                *v = g(r, i);
            }
            ((id_of(g(r, ic)), r.get(ib).cloned().unwrap_or_default()), a)
        })
        .collect())
}

fn read_pass(phase: i64, dir: &Path) -> Result<Pass> {
    let (lots, coins) = read_lots(dir)?;
    let risk = read_risk(&file_of(dir, "risk.tsv"))?;
    for (id, name) in cell_names(phase) {
        let r = risk
            .get(&id)
            .ok_or_else(|| anyhow!("{}: cell {id} ({name}) is not in risk.tsv", dir.display()))?;
        if sc(r, "phase").to_bits() != f64_from_i64(phase).to_bits() {
            bail!(
                "{}: cell {id} has phase {}, not {phase}",
                dir.display(),
                sc(r, "phase")
            );
        }
    }
    Ok(Pass {
        lots,
        coins,
        days: read_days(&file_of(dir, "risk-days.tsv"))?,
        blocks: read_marks_blocks(&file_of(dir, "marks.tsv"), GATE_REF)?,
        liq: read_liq(&file_of(dir, "margin.tsv"))?,
        risk,
    })
}

/// The four passes with one coin numbering.
struct Data {
    passes: Vec<Pass>,
    /// the first day (days since the unix epoch) and the number of days
    day0: i64,
    ndays: usize,
    /// (block key, first day index, days)
    months: Vec<(String, usize, usize)>,
}

fn load(a: &TwoSetArgs) -> Result<Data> {
    let res: Vec<Result<Pass>> = std::thread::scope(|sc_| {
        let h: Vec<_> = a
            .runs
            .iter()
            .map(|(ph, d)| sc_.spawn(move || read_pass(*ph, d)))
            .collect();
        h.into_iter()
            .map(|j| {
                j.join()
                    .unwrap_or_else(|_| Err(anyhow!("a reader thread failed")))
            })
            .collect()
    });
    let mut passes = res.into_iter().collect::<Result<Vec<_>>>()?;
    let mut coins = Intern::default();
    for p in &mut passes {
        let map: Vec<u32> = p.coins.names.iter().map(|n| coins.id(n)).collect();
        for l in p.lots.values_mut().flatten() {
            l.coin = map
                .get(usize::try_from(l.coin).unwrap_or(usize::MAX))
                .copied()
                .unwrap_or(u32::MAX);
        }
    }
    let blocks = passes.first().map(|p| p.blocks.clone()).unwrap_or_default();
    if blocks.is_empty() || passes.iter().any(|p| p.blocks != blocks) {
        bail!("marks.tsv: the passes have no or different blocks");
    }
    let from = match &a.from {
        Some(s) => s.clone(),
        None => format!("{}-01", blocks.first().map_or("", |b| b.0.as_str())),
    };
    let day0 = chrono::NaiveDate::parse_from_str(&from, "%Y-%m-%d")
        .with_context(|| format!("first day {from:?} (give --from)"))?
        .and_hms_opt(0, 0, 0)
        .map(|d| d.and_utc().timestamp_millis() / DAY_MS)
        .ok_or_else(|| anyhow!("bad first day"))?;
    let mut months = Vec::new();
    let mut ndays = 0;
    for (k, n) in blocks {
        months.push((k, ndays, n));
        ndays += n;
    }
    for p in &passes {
        for l in p.lots.values().flatten() {
            let d = l.t_in.div_euclid(DAY_MS) - day0;
            if d < 0 || usize::try_from(d).map_or(true, |d| d >= ndays) {
                bail!("a lot's entry day {d} is outside the {ndays} days from {from}");
            }
        }
    }
    Ok(Data {
        passes,
        day0,
        ndays,
        months,
    })
}

impl Data {
    fn day_of(&self, t: i64) -> usize {
        usize::try_from(t.div_euclid(DAY_MS) - self.day0).unwrap_or(0)
    }

    fn month_of(&self, day: usize) -> usize {
        self.months
            .iter()
            .position(|m| day >= m.1 && day < m.1 + m.2)
            .unwrap_or(0)
    }

    fn cell(&self, phase: usize, id: u32) -> &[Lot] {
        self.passes
            .get(phase)
            .and_then(|p| p.lots.get(&id))
            .map_or(&[], Vec::as_slice)
    }

    fn pooled(&self, id: u32) -> Vec<&Lot> {
        (0..self.passes.len())
            .flat_map(|p| self.cell(p, id))
            .collect()
    }

    fn med_hold(&self, id: u32) -> f64 {
        median(
            &self
                .pooled(id)
                .iter()
                .map(|l| l.hold_s())
                .collect::<Vec<_>>(),
        )
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the gate

/// Cell 4060 against cell 4000 of phase 0: lots matched by key; a lot only on one side, or with another exit print, price or net, is a difference.
#[must_use]
pub fn gate(reference: &[Lot], gate: &[Lot]) -> (usize, usize) {
    let mut m: HashMap<Key, Vec<&Lot>> = HashMap::new();
    for l in reference {
        m.entry(l.key()).or_default().push(l);
    }
    let (mut same, mut diff) = (0usize, 0usize);
    for g in gate {
        match m.get_mut(&g.key()).and_then(Vec::pop) {
            Some(r)
                if r.t_out == g.t_out
                    && r.p_out.to_bits() == g.p_out.to_bits()
                    && r.net_bps.to_bits() == g.net_bps.to_bits()
                    && r.net_usd.to_bits() == g.net_usd.to_bits() =>
            {
                same += 1;
            }
            _ => diff += 1,
        }
    }
    diff += m.values().map(Vec::len).sum::<usize>();
    (same, diff)
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the pairing and the statistic

/// One matched lot's difference.
#[derive(Clone, Copy, Debug)]
pub struct Diff {
    pub d: f64,
    pub day: usize,
    pub phase: usize,
    pub coin: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Paired {
    pub diffs: Vec<Diff>,
    /// lots of the arm without a partner; lots of the reference(s) without a partner; lots left out for a key used twice in a cell
    pub un_arm: usize,
    pub un_ref: usize,
    pub dup: usize,
}

fn by_key(v: &[Lot]) -> (HashMap<Key, &Lot>, usize) {
    let mut m: HashMap<Key, &Lot> = HashMap::new();
    let mut twice: BTreeSet<Key> = BTreeSet::new();
    for l in v {
        if m.insert(l.key(), l).is_some() {
            twice.insert(l.key());
        }
    }
    let mut dup = 0;
    for l in v {
        dup += usize::from(twice.contains(&l.key()));
    }
    for k in &twice {
        m.remove(k);
    }
    (m, dup)
}

/// Pair the arm's lots with the reference's of one phase: `refs` = one cell, or two with the weight of the second (`(1-w) lo + w hi`, lot by lot). `day` maps an entry time to its day index.
pub fn pair_phase(
    arm: &[Lot],
    refs: &[&[Lot]],
    w: f64,
    phase: usize,
    day: &dyn Fn(i64) -> usize,
    out: &mut Paired,
) {
    let (am, dup_a) = by_key(arm);
    let maps: Vec<(HashMap<Key, &Lot>, usize)> = refs.iter().map(|r| by_key(r)).collect();
    out.dup += dup_a + maps.iter().map(|m| m.1).sum::<usize>();
    let mut matched = 0usize;
    // the arm's own order, so that sums do not depend on the hash map
    for l in arm {
        if !am.contains_key(&l.key()) {
            continue;
        }
        let found: Vec<f64> = maps
            .iter()
            .filter_map(|m| m.0.get(&l.key()).map(|r| r.net_bps))
            .collect();
        let reference = match found.as_slice() {
            [a] if refs.len() == 1 => *a,
            [a, b] if refs.len() == 2 => (1.0 - w) * a + w * b,
            _ => {
                out.un_arm += 1;
                continue;
            }
        };
        matched += 1;
        out.diffs.push(Diff {
            d: l.net_bps - reference,
            day: day(l.t_in),
            phase,
            coin: l.coin,
        });
    }
    out.un_ref += maps.iter().map(|m| m.0.len() - matched).sum::<usize>();
}

/// The interpolation of a hold `h` among `points` = (median hold, cell): the two cells around it and the weight of the upper one; `None` outside the range.
#[must_use]
pub fn bracket(points: &[(f64, u32)], h: f64) -> Option<(u32, u32, f64)> {
    let mut p: Vec<(f64, u32)> = points.iter().copied().filter(|x| x.0.is_finite()).collect();
    p.sort_by(|a, b| a.0.total_cmp(&b.0));
    p.windows(2).find_map(|s| match s {
        [lo, hi] if h >= lo.0 && h <= hi.0 => {
            let w = if hi.0 > lo.0 {
                (h - lo.0) / (hi.0 - lo.0)
            } else {
                0.0
            };
            Some((lo.1, hi.1, w))
        }
        _ => None,
    })
}

/// The bootstrap of the pooled mean: per draw `sum of the drawn days' sums / sum of the drawn days' counts`; `(SE, 5 %, 95 %)`.
#[must_use]
pub fn boot(diffs: &[Diff], ndays: usize, draws: &[Vec<usize>]) -> (f64, f64, f64) {
    let mut sum = vec![0.0f64; ndays];
    let mut cnt = vec![0.0f64; ndays];
    for d in diffs {
        if let (Some(s), Some(c)) = (sum.get_mut(d.day), cnt.get_mut(d.day)) {
            *s += d.d;
            *c += 1.0;
        }
    }
    let mut m: Vec<f64> = draws
        .iter()
        .filter_map(|idx| {
            let (mut s, mut c) = (0.0, 0.0);
            for &i in idx {
                s += sum.get(i).copied().unwrap_or(0.0);
                c += cnt.get(i).copied().unwrap_or(0.0);
            }
            (c > 0.0).then(|| s / c)
        })
        .collect();
    let n = m.len();
    if n == 0 {
        return (f64::NAN, f64::NAN, f64::NAN);
    }
    let mean = m.iter().sum::<f64>() / f64_from_usize(n);
    let se = (m.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / f64_from_usize(n)).sqrt();
    m.sort_by(f64::total_cmp);
    let at = |i: usize| m.get(i.min(n - 1)).copied().unwrap_or(f64::NAN);
    (se, at(n * 5 / 100), at(n * 95 / 100))
}

fn mean_of<'a>(it: impl Iterator<Item = &'a Diff>) -> (f64, usize) {
    let (mut s, mut n) = (0.0, 0usize);
    for d in it {
        s += d.d;
        n += 1;
    }
    (
        if n > 0 {
            s / f64_from_usize(n)
        } else {
            f64::NAN
        },
        n,
    )
}

/// The keys of the `top` groups with the largest summed difference.
fn best_groups<K: Ord + Copy>(diffs: &[Diff], key: impl Fn(&Diff) -> K, top: usize) -> Vec<K> {
    let mut m: BTreeMap<K, f64> = BTreeMap::new();
    for d in diffs {
        *m.entry(key(d)).or_insert(0.0) += d.d;
    }
    let mut v: Vec<(K, f64)> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.into_iter().take(top).map(|x| x.0).collect()
}

/// The numbers of one comparison.
#[derive(Clone, Debug)]
pub struct Cmp {
    pub name: String,
    pub arm: u32,
    /// false = outside the range of holds: not read
    pub matched: bool,
    pub refs: String,
    pub mean: f64,
    pub n: usize,
    pub un_arm: usize,
    pub un_ref: usize,
    pub dup: usize,
    pub se: f64,
    pub lo: f64,
    pub hi: f64,
    pub no_best_day: f64,
    pub no_top2_coins: f64,
    pub months: Vec<(f64, usize)>,
    pub phases: Vec<(f64, usize)>,
}

impl Cmp {
    #[must_use]
    pub fn mde(&self) -> f64 {
        2.8 * self.se
    }

    fn above(&self) -> bool {
        self.matched && self.lo > 0.0
    }

    fn below(&self) -> bool {
        self.matched && self.hi < 0.0
    }

    fn band(&self) -> String {
        if self.matched {
            format!("{} [{} .. {}]", f2(self.mean), f2(self.lo), f2(self.hi))
        } else {
            "no match".into()
        }
    }
}

struct Ctx<'a> {
    data: &'a Data,
    draws: Vec<Vec<usize>>,
}

impl Ctx<'_> {
    fn unmatched_cmp(&self, name: String, arm: u32, refs: &str) -> Cmp {
        Cmp {
            name,
            arm,
            matched: false,
            refs: refs.into(),
            mean: f64::NAN,
            n: 0,
            un_arm: 0,
            un_ref: 0,
            dup: 0,
            se: f64::NAN,
            lo: f64::NAN,
            hi: f64::NAN,
            no_best_day: f64::NAN,
            no_top2_coins: f64::NAN,
            months: Vec::new(),
            phases: Vec::new(),
        }
    }

    fn compare(&self, name: String, arm: u32, refs: &[u32], w: f64) -> Cmp {
        let data = self.data;
        let mut p = Paired::default();
        for ph in 0..data.passes.len() {
            let r: Vec<&[Lot]> = refs.iter().map(|&c| data.cell(ph, c)).collect();
            pair_phase(data.cell(ph, arm), &r, w, ph, &|t| data.day_of(t), &mut p);
        }
        let (mean, n) = mean_of(p.diffs.iter());
        let (se, lo, hi) = boot(&p.diffs, data.ndays, &self.draws);
        let day = best_groups(&p.diffs, |d| d.day, 1);
        let coins = best_groups(&p.diffs, |d| d.coin, 2);
        let months = (0..data.months.len())
            .map(|m| mean_of(p.diffs.iter().filter(|d| data.month_of(d.day) == m)))
            .collect();
        let phases = (0..data.passes.len())
            .map(|ph| mean_of(p.diffs.iter().filter(|d| d.phase == ph)))
            .collect();
        let refs = match refs {
            [a, b] => format!("{a}+{b} w={w:.3}"),
            _ => refs
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join("+"),
        };
        Cmp {
            name,
            arm,
            matched: true,
            refs,
            mean,
            n,
            un_arm: p.un_arm,
            un_ref: p.un_ref,
            dup: p.dup,
            se,
            lo,
            hi,
            no_best_day: mean_of(p.diffs.iter().filter(|d| !day.contains(&d.day))).0,
            no_top2_coins: mean_of(p.diffs.iter().filter(|d| !coins.contains(&d.coin))).0,
            months,
            phases,
        }
    }

    /// Against the cell(s) interpolated at the arm's median hold.
    fn interp(&self, name: String, arm: u32, points: &[(f64, u32)]) -> Cmp {
        match bracket(points, self.data.med_hold(arm)) {
            Some((lo, hi, w)) => self.compare(name, arm, &[lo, hi], w),
            None => self.unmatched_cmp(name, arm, "no match"),
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the labels of § 4 and amendment items 2, 3, 5

/// The comparisons of one second set; `delayed` only in the main block.
#[derive(Clone, Debug)]
pub struct SetCmps {
    pub x1: Cmp,
    pub timer: Cmp,
    pub alone: Cmp,
    pub delayed: Option<Cmp>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlockLabel {
    pub supports: bool,
    pub two_settings: bool,
    /// only meaningful with `supports` and a delayed comparison
    pub wider_shown: Option<bool>,
    /// supports through x2 and x2.5 without x1.5
    pub wider_only: bool,
    pub against: bool,
}

/// § 4: «Supports» = for x1.5 and x2, or x2 and x2.5, the bands of Z − x1 and of Z − timer above 0.
#[must_use]
pub fn block_label(s: &[SetCmps; 3]) -> BlockLabel {
    let [a, b, c] = s;
    let q = |x: &SetCmps| x.x1.above() && x.timer.above();
    let pairs: Vec<(&SetCmps, &SetCmps)> = [(a, b), (b, c)]
        .into_iter()
        .filter(|(x, y)| q(x) && q(y))
        .collect();
    let supports = !pairs.is_empty();
    BlockLabel {
        supports,
        two_settings: pairs
            .iter()
            .any(|(x, y)| x.alone.above() && y.alone.above()),
        wider_shown: (supports && a.delayed.is_some()).then(|| {
            pairs.iter().any(|(x, y)| {
                [x, y]
                    .iter()
                    .all(|v| v.delayed.as_ref().is_some_and(Cmp::above))
            })
        }),
        wider_only: supports && !q(a),
        against: s.iter().all(|x| x.x1.below()),
    }
}

/// The words of the block's label alone (§ 4).
#[must_use]
pub fn words(l: &BlockLabel) -> String {
    let mut v: Vec<&str> = vec![if l.supports {
        "supports"
    } else if l.against {
        "against"
    } else {
        "not visible"
    }];
    if l.wider_only {
        v.push("a wider set, not a slightly wider one");
    }
    if l.two_settings {
        v.push("two settings matter");
    }
    match l.wider_shown {
        Some(true) => v.push("the wider second set matters"),
        Some(false) => v.push("holds longer, the second set is not shown"),
        None => {}
    }
    v.join("; ")
}

/// The result line of the main block with the second block's label beside it (amendment item 3).
#[must_use]
pub fn main_line(main: &BlockLabel, second: &BlockLabel) -> String {
    let mut s = words(main);
    if main.supports && !second.supports {
        s = s.replacen("supports", "this first set only (6 / 52 / 21 on 0.25 s)", 1);
    }
    if !main.supports && second.supports {
        s.push_str("; not visible on the main block; a direction for a new protocol");
    }
    format!("{s} | second block (2/39/15 on 0.1 s): {}", words(second))
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the live part and the per-cell table

/// The worst position (the coin's lots of one job and position number): its loss as a share of its filled notional (500 $ x `w` a lot), over `lots`.
#[must_use]
pub fn worst_pos_frac<'a>(lots: impl Iterator<Item = &'a Lot>) -> f64 {
    let mut m: HashMap<(u32, u32, u32), (f64, f64)> = HashMap::new();
    for l in lots {
        let e = m.entry((l.job, l.coin, l.pos)).or_insert((0.0, 0.0));
        e.0 += l.net_usd;
        e.1 += POS_USD * l.w;
    }
    m.values()
        .filter(|&&(_, size)| size > 0.0)
        .fold(0.0, |a, &(net, size)| f64::max(a, -net / size))
}

/// The repeats among one (cell, phase)'s lots — every lot after the first of its rung (coin, side, window) — with the label «120 s passed since the rung's previous exit».
#[must_use]
pub fn repeats(lots: &[Lot]) -> Vec<(&Lot, bool)> {
    let mut v: Vec<&Lot> = lots.iter().collect();
    v.sort_by_key(|l| (l.coin, l.long, l.win_d, l.rung, l.t_in));
    v.windows(2)
        .filter_map(|p| match p {
            [a, b] if (a.coin, a.long, a.win_d, a.rung) == (b.coin, b.long, b.win_d, b.rung) => {
                Some((*b, b.t_in - a.t_out >= REENTRY_MS))
            }
            _ => None,
        })
        .collect()
}

/// Per block of the run: (marked drawdown % of `d0` within the block, days without a new high of the whole-run equity). The day rows chain from `d0`.
#[must_use]
pub fn month_days(days: &[DayRow], months: &[(usize, usize)], d0: f64) -> Vec<(f64, usize)> {
    let mut out = vec![(0.0f64, 0usize); months.len()];
    let (mut ec, mut peak) = (d0, d0);
    let mut mpeak = d0;
    for (i, d) in days.iter().enumerate() {
        let Some(m) = months.iter().position(|m| i >= m.0 && i < m.0 + m.1) else {
            continue;
        };
        if months.get(m).is_some_and(|x| x.0 == i) {
            mpeak = ec;
        }
        if let Some(o) = out.get_mut(m) {
            let under = (mpeak - (ec + d.dn)).max(d.dd_in);
            o.0 = o.0.max(100.0 * under / d0);
            if ec + d.up <= peak {
                o.1 += 1;
            }
        }
        peak = peak.max(ec + d.up);
        mpeak = mpeak.max(ec + d.up);
        ec += d.e;
    }
    out
}

fn f2(x: f64) -> String {
    if x.is_nan() {
        "-".into()
    } else {
        format!("{x:.2}")
    }
}

fn quant(sorted: &[f64], p: usize) -> f64 {
    sorted
        .get((sorted.len() * p / 100).min(sorted.len().saturating_sub(1)))
        .copied()
        .unwrap_or(f64::NAN)
}

const LIVE_HEAD: &str = "cell\twhat\tphase\tmonth\tret_pct\tdd_marked_pct\tdays\tdays_without_new_high\tlongest_gap_days\tworst_pos_pct_notional\tmargin2x_pct\tmargin3x_pct\tmargin5x_pct\tmargin10x_pct\tliq2x\tliq3x\tliq5x\tliq10x\tliq_eq0\tliq_cross1\tlots";

/// `month` = `all` for the whole run; the whole-run drawdown is % of the running peak (`risk.tsv`), a month's is % of the deposit from the month's own start.
fn live_tsv(data: &Data, d0: f64) -> String {
    let mut t = format!("{LIVE_HEAD}\n");
    let months: Vec<(usize, usize)> = data.months.iter().map(|m| (m.1, m.2)).collect();
    for (id, what) in LIVE {
        for (pi, p) in data.passes.iter().enumerate() {
            let Some(r) = p.risk.get(&id) else { continue };
            let lots = data.cell(pi, id);
            let days = p.days.get(&id).map_or(&[][..], Vec::as_slice);
            let md = month_days(days, &months, d0);
            let row = |t: &mut String,
                       month: &str,
                       ret: f64,
                       dd: f64,
                       nd: f64,
                       no_high: f64,
                       gap: f64,
                       worst: f64,
                       liq: [f64; 4],
                       extra: (f64, f64),
                       n: usize| {
                let _ = write!(
                    t,
                    "{id}\t{what}\t{}\t{month}\t{}\t{}\t{nd:.0}\t{no_high:.0}\t{}\t{}",
                    PHASES.get(pi).copied().unwrap_or(0),
                    f2(ret),
                    f2(dd),
                    f2(gap),
                    f2(100.0 * worst)
                );
                for l in LEVS {
                    let _ = write!(t, "\t{}", f2(100.0 * worst * l));
                }
                for v in liq {
                    let _ = write!(t, "\t{v:.0}");
                }
                let _ = writeln!(t, "\t{}\t{}\t{n}", f2(extra.0), f2(extra.1));
            };
            let nd = sc(r, "days");
            row(
                &mut t,
                "all",
                sc(r, "ret_pct"),
                sc(r, "dd_pct"),
                nd,
                nd - sc(r, "hi_days"),
                sc(r, "gap_max_h") / 24.0,
                worst_pos_frac(lots.iter()),
                [
                    sc(r, "liq_iso2"),
                    sc(r, "liq_iso3"),
                    sc(r, "liq_iso5"),
                    sc(r, "liq_iso10"),
                ],
                (sc(r, "liq_eq0"), sc(r, "liq_cross1")),
                lots.len(),
            );
            for (mi, (key, start, n)) in data.months.iter().enumerate() {
                let inm: Vec<&Lot> = lots
                    .iter()
                    .filter(|l| {
                        let d = data.day_of(l.t_in);
                        d >= *start && d < start + n
                    })
                    .collect();
                let (dd, nh) = md.get(mi).copied().unwrap_or((f64::NAN, 0));
                row(
                    &mut t,
                    key,
                    r.get("month_pct")
                        .and_then(|v| v.get(mi))
                        .copied()
                        .unwrap_or(f64::NAN),
                    dd,
                    f64_from_usize(*n),
                    f64_from_usize(nh),
                    f64::NAN,
                    worst_pos_frac(inm.iter().copied()),
                    p.liq
                        .get(&(id, key.clone()))
                        .copied()
                        .unwrap_or([f64::NAN; 4]),
                    (f64::NAN, f64::NAN),
                    inm.len(),
                );
            }
        }
    }
    t
}

/// Refused repeats: lots of plain P live with free re-entry (4034) less with the new-impulse rule (4030), per phase and month (by the entry day); beside them the repeats of both with the 120 s label.
fn repeats_md(data: &Data) -> String {
    let mut t = String::from("## Refused repeats (main plain P live: free re-entry lots less new-impulse lots)\n\n| phase | month | free | new impulse | difference | free repeats | of them 120 s+ after the exit | new-impulse repeats | of them 120 s+ |\n|---|---|---|---|---|---|---|---|---|\n");
    for (pi, ph) in PHASES.iter().enumerate() {
        let (free_r, new_r) = (repeats(data.cell(pi, 4034)), repeats(data.cell(pi, 4030)));
        for (mi, m) in data.months.iter().enumerate() {
            let here = |l: &Lot| data.month_of(data.day_of(l.t_in)) == mi;
            let n = |id: u32| data.cell(pi, id).iter().filter(|l| here(l)).count();
            let r = |v: &[(&Lot, bool)]| {
                let all = v.iter().filter(|x| here(x.0)).count();
                (all, v.iter().filter(|x| here(x.0) && x.1).count())
            };
            let (free, new, fr, nr) = (n(4034), n(4030), r(&free_r), r(&new_r));
            let _ = writeln!(
                t,
                "| {ph} | {} | {free} | {new} | {} | {} | {} | {} | {} |",
                m.0,
                i64::try_from(free).unwrap_or(0) - i64::try_from(new).unwrap_or(0),
                fr.0,
                fr.1,
                nr.0,
                nr.1
            );
        }
    }
    t
}

const CELLS_HEAD: &str = "cell\twhat\tlots\tlots_p0\tlots_p250\tlots_p500\tlots_p750\thold_p25_s\thold_med_s\thold_p75_s\thold_p90_s\texit_take\texit_end\texit_netted\texit_macd\texit_timer\texit_low\texit_target\texit_stop\texit_other\talive_past_10s\tp_exits\tp_empty_run_labels_pct\tp_new_high_after_pct\tentry_fav_colour_pct\tmid_to_exit_n\tmid_to_exit_med_s\tmid_to_exit_p75_s\tmid_to_exit_p90_s\tcap_part_filled\tcap_cut_usd\tcap_split_exits\trepeats\trepeats_120s_after_exit";

/// The `how` columns of `two-set-cells.tsv`: take, end of tape, netted, MACD, timer, low, target, stop, other.
#[must_use]
pub fn how_col(how: u8) -> usize {
    match how {
        0 | 1 => 0,
        3 => 1,
        21 => 2,
        30 => 3,
        31 => 4,
        32 => 5,
        33 => 6,
        HOW_STOP => 7,
        _ => 8,
    }
}

fn cells_tsv(data: &Data) -> String {
    let mut t = format!("{CELLS_HEAD}\n");
    for (id, name) in cell_names(0) {
        let lots = data.pooled(id);
        let mut holds: Vec<f64> = lots.iter().map(|l| l.hold_s()).collect();
        holds.sort_by(f64::total_cmp);
        let mut how = [0usize; 9];
        for l in &lots {
            if let Some(c) = how.get_mut(how_col(l.how)) {
                *c += 1;
            }
        }
        let p: Vec<&&Lot> = lots.iter().filter(|l| l.kind == KIND_P).collect();
        let empty = p.iter().filter(|l| l.brk_new.is_nan()).count();
        let known = p.len() - empty;
        let new = p.iter().filter(|l| l.brk_new > 0.5).count();
        let pct = |a: usize, b: usize| {
            if b > 0 {
                f2(100.0 * f64_from_usize(a) / f64_from_usize(b))
            } else {
                "-".into()
            }
        };
        let _ = write!(t, "{id}\t{name}\t{}", lots.len());
        for ph in 0..data.passes.len() {
            let _ = write!(t, "\t{}", data.cell(ph, id).len());
        }
        for q in [25, 50, 75, 90] {
            let v = if q == 50 {
                median(&holds)
            } else {
                quant(&holds, q)
            };
            let _ = write!(t, "\t{}", f2(v));
        }
        for c in how {
            let _ = write!(t, "\t{c}");
        }
        let _ = write!(
            t,
            "\t{}\t{}\t{}\t{}",
            holds.iter().filter(|&&h| h > 10.0).count(),
            p.len(),
            pct(empty, p.len()),
            pct(new, known)
        );
        let coloured = lots.iter().filter(|l| l.entry_fav.is_finite()).count();
        if coloured > 0 {
            let fav = lots.iter().filter(|l| l.entry_fav > 0.5).count();
            let _ = write!(t, "\t{}", pct(fav, coloured));
        } else {
            let _ = write!(t, "\t{NOT_IN_DUMP}");
        }
        let mut mid: Vec<f64> = lots
            .iter()
            .map(|l| l.mid_s)
            .filter(|x| x.is_finite())
            .collect();
        mid.sort_by(f64::total_cmp);
        if mid.is_empty() {
            let _ = write!(t, "\t0\t{NOT_IN_DUMP}\t{NOT_IN_DUMP}\t{NOT_IN_DUMP}");
        } else {
            let _ = write!(
                t,
                "\t{}\t{}\t{}\t{}",
                mid.len(),
                f2(median(&mid)),
                f2(quant(&mid, 75)),
                f2(quant(&mid, 90))
            );
        }
        let cut = lots.iter().filter(|l| l.w < 1.0);
        let rep: Vec<bool> = (0..data.passes.len())
            .flat_map(|ph| repeats(data.cell(ph, id)))
            .map(|x| x.1)
            .collect();
        let _ = writeln!(
            t,
            "\t{}\t{}\t{}\t{}\t{}",
            cut.clone().count(),
            f2(cut.map(|l| POS_USD * (1.0 - l.w)).sum::<f64>()),
            lots.iter().filter(|l| l.parts > 1).count(),
            rep.len(),
            rep.iter().filter(|&&x| x).count()
        );
    }
    t
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the comparisons and the command

struct Read {
    cmps: Vec<Cmp>,
    main: [SetCmps; 3],
    second: [SetCmps; 3],
    t_lines: Vec<String>,
}

fn timer_points(data: &Data, b: &BlockDef) -> Vec<(f64, u32)> {
    b.timers
        .iter()
        .map(|&(id, _)| (data.med_hold(id), id))
        .collect()
}

fn set_cmps(ctx: &Ctx, b: &BlockDef, j: u32, arm: u32, label: &str) -> SetCmps {
    let timers = timer_points(ctx.data, b);
    let delayed: Vec<(f64, u32)> = b
        .delayed
        .iter()
        .map(|&(id, _)| (ctx.data.med_hold(id), id))
        .collect();
    let base = if label == "Z0" { b.zero_base } else { b.base };
    let n = |what: &str| {
        format!(
            "{} {label} {} - {what}",
            b.name,
            b.sets
                .get(usize::try_from(j - 1).unwrap_or(0))
                .copied()
                .unwrap_or("")
        )
    };
    let mut timer = ctx.interp(n("timer at its hold"), arm, &timers);
    if label == "Z0" && !timer.matched {
        timer.refs = "no timer match".into();
    }
    SetCmps {
        x1: ctx.compare(
            n(if label == "Z0" { "base" } else { "plain P" }),
            arm,
            &[base],
            0.0,
        ),
        timer,
        alone: ctx.compare(n("the set alone"), arm, &[b.base + 3 + j], 0.0),
        delayed: (!delayed.is_empty())
            .then(|| ctx.interp(n("delayed P at its hold"), arm, &delayed)),
    }
}

fn push_set(out: &mut Vec<Cmp>, s: &SetCmps) {
    out.push(s.x1.clone());
    out.push(s.timer.clone());
    out.push(s.alone.clone());
    out.extend(s.delayed.clone());
}

/// The Z and zero-line comparisons of one block; the Z sets are returned for the labels.
fn block_sets(ctx: &Ctx, b: &BlockDef, cmps: &mut Vec<Cmp>) -> [SetCmps; 3] {
    let z = [1u32, 2, 3].map(|j| set_cmps(ctx, b, j, b.base + j, "Z"));
    for s in &z {
        push_set(cmps, s);
    }
    for j in [1u32, 2, 3] {
        push_set(cmps, &set_cmps(ctx, b, j, b.base + 20 + j, "Z0"));
    }
    z
}

fn comparisons(ctx: &Ctx) -> Read {
    let data = ctx.data;
    let mut cmps = Vec::new();
    let main = block_sets(ctx, &MAIN, &mut cmps);
    let second = block_sets(ctx, &SECOND, &mut cmps);
    // the rule T of the main block and the cell 2/39/15 then 6/52/21
    let timers = timer_points(data, &MAIN);
    let t_p = ctx.compare("main T - plain P".into(), 4050, &[4000], 0.0);
    let t_timer = ctx.interp("main T - timer at its hold".into(), 4050, &timers);
    let mut t_lines = Vec::new();
    for (j, set) in [1u32, 2, 3].into_iter().zip(MAIN.sets) {
        let zt = ctx.compare(format!("main Z {set} - T"), 4000 + j, &[4050], 0.0);
        let zp = main
            .get(usize::try_from(j - 1).unwrap_or(0))
            .map_or(f64::NAN, |s| s.x1.mean);
        if zp > 0.0 && zt.mean < 0.0 {
            t_lines.push(format!(
                "Z {set}: the second set adds {} bps to plain P and earns {} bps less than holding to the zero line; T holds {} s longer, and T against a timer of the same hold is {}",
                f2(zp),
                f2(-zt.mean),
                f2(data.med_hold(4050) - data.med_hold(4000 + j)),
                t_timer.band()
            ));
        }
        cmps.push(zt);
    }
    cmps.push(t_p);
    cmps.push(t_timer);
    cmps.push(ctx.compare(
        "2/39/15 then 6/52/21 - main plain P".into(),
        4052,
        &[4000],
        0.0,
    ));
    Read {
        cmps,
        main,
        second,
        t_lines,
    }
}

fn cmp_tsv(data: &Data, cmps: &[Cmp]) -> String {
    let mut t = String::from("name\tarm\treference\tmean_bps\tse\tlo5\thi95\tsmallest_visible\tpairs\tunmatched_arm\tunmatched_ref\tdup_key\tno_best_day\tno_top2_coins");
    for m in &data.months {
        let _ = write!(t, "\t{0}_mean\t{0}_n", m.0);
    }
    for ph in PHASES {
        let _ = write!(t, "\tp{ph}_mean\tp{ph}_n");
    }
    t.push('\n');
    for c in cmps {
        let _ = write!(
            t,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            c.name,
            c.arm,
            c.refs,
            f2(c.mean),
            f2(c.se),
            f2(c.lo),
            f2(c.hi),
            f2(c.mde()),
            c.n,
            c.un_arm,
            c.un_ref,
            c.dup,
            f2(c.no_best_day),
            f2(c.no_top2_coins)
        );
        for (m, n) in c.months.iter().chain(&c.phases) {
            let _ = write!(t, "\t{}\t{n}", f2(*m));
        }
        t.push('\n');
    }
    t
}

fn md(data: &Data, r: &Read) -> String {
    let (m, s) = (block_label(&r.main), block_label(&r.second));
    let mut t = format!("# Two-set MACD run: the reading (TK-1125, H-465)\n\n## Labels\n\n- **Main block (6/52/21, 0.25 s): {}**\n- Second block (2/39/15, 0.1 s): {}\n\n", main_line(&m, &s), words(&s));
    t.push_str("Inputs (mean bps of the difference [5 % .. 95 %], smallest visible effect 2.8 x SE):\n\n| block, second set | Z - plain P (visible) | Z - timer | Z - set alone | Z - delayed P |\n|---|---|---|---|---|\n");
    for (b, sets) in [(&MAIN, &r.main), (&SECOND, &r.second)] {
        for (name, c) in b.sets.iter().zip(sets) {
            let _ = writeln!(
                t,
                "| {} {name} | {} ({}) | {} | {} | {} |",
                b.name,
                c.x1.band(),
                f2(c.x1.mde()),
                c.timer.band(),
                c.alone.band(),
                c.delayed.as_ref().map_or_else(|| "-".into(), Cmp::band)
            );
        }
    }
    if !r.t_lines.is_empty() {
        t.push_str("\n## Rule T (a reference of money, not an arm)\n\n");
        for l in &r.t_lines {
            let _ = writeln!(t, "- {l}");
        }
    }
    t.push_str("\n## All comparisons (zero-line Z0 and T are label only; months and phases: two-set-cmp.tsv)\n\n| comparison | reference | mean [5 % .. 95 %] | visible | pairs | unmatched arm / ref | without best day | without 2 best coins |\n|---|---|---|---|---|---|---|---|\n");
    for c in &r.cmps {
        let _ = writeln!(
            t,
            "| {} | {} | {} | {} | {} | {} / {} | {} | {} |",
            c.name,
            c.refs,
            c.band(),
            f2(c.mde()),
            c.n,
            c.un_arm,
            c.un_ref,
            f2(c.no_best_day),
            f2(c.no_top2_coins)
        );
    }
    let _ = write!(t, "\n{}", repeats_md(data));
    t.push_str("\n## Per-lot labels (two-set-cells.tsv)\n\nEntry colour, seconds from the middle to the exit print, fill cap, repeats. Not in the dump: the second set's colour at the middle; the middle of a zero-line, T or timer exit; entries the fill cap refused in full.\n");
    t
}

/// `retune two-set-tables`; `Ok(false)` = the gate failed (no labels written).
pub fn cmd_two_set_tables(a: &TwoSetArgs) -> Result<bool> {
    let data = load(a)?;
    std::fs::create_dir_all(&a.out)?;
    let (same, diff) = gate(data.cell(0, GATE_REF), data.cell(0, GATE_CELL));
    let ok = diff == 0 && same > 0;
    write_file(
        &a.out.join("gate.txt"),
        &format!(
            "gate cell {GATE_CELL} vs {GATE_REF}, phase 0: {same} equal lots, {diff} differences -> {}\n",
            if ok { "PASS" } else { "FAIL" }
        ),
    )?;
    if !ok {
        eprintln!("two-set-tables: the gate failed: {same} equal lots, {diff} differences");
        return Ok(false);
    }
    let ctx = Ctx {
        data: &data,
        draws: draws_of(data.ndays, a.block, a.draws, a.seed),
    };
    let r = comparisons(&ctx);
    write_file(&a.out.join("two-set.md"), &md(&data, &r))?;
    write_file(&a.out.join("two-set-cmp.tsv"), &cmp_tsv(&data, &r.cmps))?;
    write_file(&a.out.join("two-set-live.tsv"), &live_tsv(&data, a.d0))?;
    write_file(&a.out.join("two-set-cells.tsv"), &cells_tsv(&data))?;
    println!(
        "two-set-tables: {same} gate lots, {} comparisons -> {}",
        r.cmps.len(),
        a.out.display()
    );
    Ok(true)
}
