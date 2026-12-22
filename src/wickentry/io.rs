//! The flat inputs and outputs of the entry engines (no npz reader: the exporter `tools/p42/tk1125/wick_entry_export.py` writes TSV with shortest round-trip floats, so a float is exact on both sides).
//!
//! INPUT (the context directory `--ctx`; the fit inputs of a coin arrive as arrays, the entry engines do not compute them: `coin_fit` / `levers` / `setups` are ported by the `wickfit` module):
//!   `windows.tsv`  `coin sym D wend src dfl` per window (ms as integers; `D`, `wend` whole ms; `dfl` = the coin's own floor in sigma at the window start, `nan` = the window is skipped with status 4:
//!                  fewer than MINKNOWN earlier known wicks or no ladder), sorted by (coin, D)
//!   `tk.tsv`       `sym<TAB>t1,t2,...` the known times of the coin's wicks (ms, sorted; `(minute + 1) * 60000` of the events)
//!   `rank.tsv`     `sym<TAB>r0,r1,...` the coin's hour rank row (`NH` = 8088 values, i16; a coin without a row is all 0)
//!   `natr/<SYM>.f32`  optional, little-endian f32 per minute from `T0_MS` = the NATR over the 180 candles before the minute (NaN = unknown); a coin without a file has no NATR (natf = NaN)
//! OUTPUT (per base and phase): `fills-<engine>-ph<P>.tsv` in the walker's fills format (`wickwalk::io`: line 1 `#meta`, line 2 the columns, then one row per fill; the extra columns after `cap` are the base exit of the fill,
//! which the walker's `ctrl-live` reproduces) and `windows-<engine>-ph<P>.tsv` (the status of every window).

use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::Write;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Win {
    pub coin: u32,
    pub d: i64,
    pub wend: i64,
    pub src: i64,
    pub dfl: f64,
}

pub struct CoinCtx {
    pub coin: u32,
    pub sym: String,
    pub wins: Vec<Win>,
    pub tk: Vec<i64>,
    pub rank: Vec<i16>,
    pub natr: Vec<f32>,
    /// TK-1125: the same series over 1 440 candles (`natr24/<SYM>.f32`, optional; empty without the file)
    pub natr24: Vec<f32>,
    /// TK-1125 coin-day liquidity ban (`coinban`): the coin's ban codes by UTC hour from the table of `retune run --coin-ban-file`; `None` = no table row (a cell with `cb` != 0 then bans every day of the coin)
    /// the price step of each day (`ticks.tsv`, `tick_on`); `None` = no such file, the step is read from each window's prints
    pub ticks: Option<DaySteps>,
    pub ban: Option<super::coinban::BanCodes>,
}

fn parse_list<T: std::str::FromStr>(s: &str, what: &str) -> Result<Vec<T>>
where
    T::Err: std::fmt::Display,
{
    if s.is_empty() {
        return Ok(Vec::new());
    }
    s.split(',')
        .map(|x| {
            x.parse::<T>()
                .map_err(|e| anyhow!("{what}: bad value {x:?}: {e}"))
        })
        .collect()
}

/// UTC day number -> the price step of the coin on that day.
pub type DaySteps = BTreeMap<i64, f64>;

/// The rows `sym <tab> day <tab> step` of `ticks.tsv`.
pub fn parse_ticks(text: &str) -> Result<HashMap<String, DaySteps>> {
    let mut m: HashMap<String, DaySteps> = HashMap::new();
    for ln in text.lines().filter(|l| !l.is_empty()) {
        let mut f = ln.split('\t');
        let (Some(sym), Some(day), Some(step), None) = (f.next(), f.next(), f.next(), f.next())
        else {
            bail!("ticks.tsv: expected 3 fields in {ln:?}");
        };
        let day: i64 = day
            .parse()
            .with_context(|| format!("ticks.tsv: day {day:?}"))?;
        let step: f64 = step
            .parse()
            .with_context(|| format!("ticks.tsv: step {step:?}"))?;
        if !(step.is_finite() && step > 0.0) {
            bail!("ticks.tsv: bad step in {ln:?}");
        }
        m.entry(sym.to_string()).or_default().insert(day, step);
    }
    Ok(m)
}

/// The step of the day the window starts on; `None` without a file or without that day (the window then reads its own prints).
pub fn tick_on(ticks: Option<&DaySteps>, d_ms: i64) -> Option<f64> {
    ticks?.get(&d_ms.div_euclid(86_400_000)).copied()
}

fn read_sym_lists<T: std::str::FromStr>(path: &Path, what: &str) -> Result<HashMap<String, Vec<T>>>
where
    T::Err: std::fmt::Display,
{
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut m = HashMap::new();
    for ln in text.lines() {
        if ln.is_empty() {
            continue;
        }
        let (sym, rest) = ln.split_once('\t').unwrap_or((ln, ""));
        m.insert(sym.to_string(), parse_list::<T>(rest, what)?);
    }
    Ok(m)
}

/// Read the context directory; `only` = the coins to keep (empty = all). The coins come back sorted by coin id.
pub fn read_ctx(dir: &Path, only: &[String]) -> Result<Vec<CoinCtx>> {
    let text = fs::read_to_string(dir.join("windows.tsv")).context("read windows.tsv")?;
    let mut lines = text.lines();
    let head = lines.next().ok_or_else(|| anyhow!("empty windows.tsv"))?;
    if head != "coin\tsym\tD\twend\tsrc\tdfl" {
        bail!("windows.tsv: unexpected header {head:?}");
    }
    let tk = read_sym_lists::<i64>(&dir.join("tk.tsv"), "tk")?;
    let rank = read_sym_lists::<i16>(&dir.join("rank.tsv"), "rank")?;
    // TK-1125: one price step a coin and day for the whole context (without it a window reads it from its own prints, and a shorter or longer window can get another one)
    let tick_path = dir.join("ticks.tsv");
    let ticks = tick_path
        .exists()
        .then(|| {
            fs::read_to_string(&tick_path)
                .with_context(|| format!("read {}", tick_path.display()))
                .and_then(|t| parse_ticks(&t))
        })
        .transpose()?;
    let mut by_sym: Vec<CoinCtx> = Vec::new();
    let mut ix: HashMap<String, usize> = HashMap::new();
    for (n, ln) in lines.enumerate() {
        if ln.is_empty() {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        let [c_coin, c_sym, c_d, c_wend, c_src, c_dfl] = f.as_slice() else {
            bail!("windows.tsv row {}: {} fields, expected 6", n + 2, f.len());
        };
        let sym = (*c_sym).to_string();
        if !only.is_empty() && !only.contains(&sym) {
            continue;
        }
        let coin: u32 = c_coin.parse().with_context(|| format!("coin {c_coin:?}"))?;
        let i = *ix.entry(sym.clone()).or_insert_with(|| {
            by_sym.push(CoinCtx {
                coin,
                sym: sym.clone(),
                wins: Vec::new(),
                tk: Vec::new(),
                rank: Vec::new(),
                natr: Vec::new(),
                natr24: Vec::new(),
                ticks: None,
                ban: None,
            });
            by_sym.len() - 1
        });
        let cc = by_sym
            .get_mut(i)
            .ok_or_else(|| anyhow!("windows.tsv row {}: no slot for coin {coin}", n + 2))?;
        cc.wins.push(Win {
            coin,
            d: c_d.parse().with_context(|| format!("D {c_d:?}"))?,
            wend: c_wend.parse().with_context(|| format!("wend {c_wend:?}"))?,
            src: c_src.parse().with_context(|| format!("src {c_src:?}"))?,
            dfl: c_dfl.parse().with_context(|| format!("dfl {c_dfl:?}"))?,
        });
    }
    for c in &mut by_sym {
        c.wins.sort_by_key(|w| w.d);
        if let Some(t) = &ticks {
            c.ticks = t.get(&c.sym).cloned();
            if c.ticks.is_none() {
                bail!("ticks.tsv: no price step of {}", c.sym);
            }
        }
        c.tk = tk.get(&c.sym).cloned().unwrap_or_default();
        c.rank = rank
            .get(&c.sym)
            .cloned()
            .unwrap_or_else(|| vec![0; super::NH]);
        for (sub, slot) in [("natr", &mut c.natr), ("natr24", &mut c.natr24)] {
            let np = dir.join(sub).join(format!("{}.f32", c.sym));
            if np.exists() {
                let b = fs::read(&np).with_context(|| format!("read {}", np.display()))?;
                *slot = b
                    .chunks_exact(4)
                    .filter_map(|x| <[u8; 4]>::try_from(x).ok().map(f32::from_le_bytes))
                    .collect();
            }
        }
    }
    by_sym.sort_by_key(|c| c.coin);
    Ok(by_sym)
}

/// The capital of every coin in $ (`coin`, `capital` columns of the E1 base's `base-per-coin.csv`).
pub fn read_caps(path: &Path) -> Result<HashMap<String, f64>> {
    let mut rd =
        csv::Reader::from_path(path).with_context(|| format!("read {}", path.display()))?;
    let h = rd.headers()?.clone();
    let ic = h
        .iter()
        .position(|x| x == "coin")
        .ok_or_else(|| anyhow!("caps csv has no column coin"))?;
    let ik = h
        .iter()
        .position(|x| x == "capital")
        .ok_or_else(|| anyhow!("caps csv has no column capital"))?;
    let mut m = HashMap::new();
    for r in rd.records() {
        let r = r?;
        let (Some(sym), Some(cap)) = (r.get(ic), r.get(ik)) else {
            bail!("caps csv: a row is shorter than the columns coin / capital");
        };
        m.insert(sym.to_string(), cap.parse::<f64>()?);
    }
    Ok(m)
}

/// A float as the shortest string that reads back to the same double (`nan` as the Python writes it).
pub fn ff(x: f64) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else {
        format!("{x:?}")
    }
}

/// One fill row of the output file.
pub struct FillRow {
    pub coin: u32,
    pub sym: String,
    pub d: i64,
    pub wend: i64,
    pub src: i64,
    pub f: super::engine::Fill,
    pub natf: f64,
    pub cap: f64,
    /// the order met a print already through its level at arrival (prereg latency-msgs § 1, CROSSING): written to `cross-<tag>.tsv`, not to the fills file
    pub cross: bool,
}

/// One window row of the status file.
pub struct WinRow {
    pub coin: u32,
    pub sym: String,
    pub d: i64,
    pub wend: i64,
    pub src: i64,
    pub status: u8,
    pub n_act: usize,
    pub n_cand: usize,
    pub rej: super::engine::Rej,
}

pub const FILL_COLS: [&str; 24] = [
    "coin", "sym", "D", "wend", "src", "rung", "sd", "ie", "t_in", "p_in", "level", "centre",
    "sigma", "unit", "sec", "natf", "cap", "kx0", "t_out0", "p_out0", "net0", "how0", "mfe0",
    "mae0",
];

pub struct Meta<'a> {
    pub phase: i64,
    pub ms0: i64,
    pub ms1: i64,
    pub off: i64,
    pub lad: &'a [f64],
    pub base: &'a str,
    /// the order delay of the pass, ms; the meta line names it only when it is not the stored 4 ms (`lat=`), so the stored files stay byte for byte
    pub lat: i64,
}

pub fn write_fills(path: &Path, meta: &Meta, rows: &[FillRow]) -> Result<()> {
    let mut w = std::io::BufWriter::new(
        fs::File::create(path).with_context(|| format!("create {}", path.display()))?,
    );
    let lad: Vec<String> = meta.lad.iter().map(|x| ff(*x)).collect();
    let lat = if meta.lat == super::run::LAT {
        String::new()
    } else {
        format!(" lat={}", meta.lat)
    };
    writeln!(
        w,
        "#meta phase={} ms0={} ms1={} off={} lad={} base={} rows={}{lat}",
        meta.phase,
        meta.ms0,
        meta.ms1,
        meta.off,
        lad.join(","),
        meta.base,
        rows.len()
    )?;
    writeln!(w, "{}", FILL_COLS.join("\t"))?;
    for r in rows {
        let f = &r.f;
        let cols = [
            r.coin.to_string(),
            r.sym.clone(),
            ff(f64_from_i64(r.d)),
            ff(f64_from_i64(r.wend)),
            ff(f64_from_i64(r.src)),
            ff(f64_from_usize(f.rung)),
            ff(f.sd),
            ff(f64_from_usize(f.ie)),
            ff(f64_from_i64(f.t_in)),
            ff(f.p_in),
            ff(f.level),
            ff(f.centre),
            ff(f.sigma),
            ff(f.unit),
            ff(f64_from_i64(f.sec)),
            ff(r.natf),
            ff(r.cap),
            ff(f64_from_usize(f.kx)),
            ff(f64_from_i64(f.t_out)),
            ff(f.p_out),
            ff(f.net),
            ff(f64::from(f.how)),
            ff(f.mfe),
            ff(f.mae),
        ];
        writeln!(w, "{}", cols.join("\t"))?;
    }
    w.flush()?;
    Ok(())
}

/// `cross-<tag>.tsv`: the fills (coin, D, src, sd, rung, ie) whose order met a print already through the level.
pub fn write_cross(path: &Path, rows: &[FillRow]) -> Result<()> {
    let mut w = std::io::BufWriter::new(
        fs::File::create(path).with_context(|| format!("create {}", path.display()))?,
    );
    writeln!(w, "coin\tD\tsrc\tsd\trung\tie")?;
    for r in rows.iter().filter(|r| r.cross) {
        let f = &r.f;
        let sd = if f.sd > 0.0 { 1 } else { -1 };
        writeln!(
            w,
            "{}\t{}\t{}\t{sd}\t{}\t{}",
            r.coin, r.d, r.src, f.rung, f.ie
        )?;
    }
    w.flush()?;
    Ok(())
}

pub fn write_wins(path: &Path, rows: &[WinRow]) -> Result<()> {
    let mut w = std::io::BufWriter::new(
        fs::File::create(path).with_context(|| format!("create {}", path.display()))?,
    );
    writeln!(
        w,
        "coin\tsym\tD\twend\tsrc\tstatus\tn_act\tn_cand\trej_target\trej_gate\trej_price\trej_cap"
    )?;
    for r in rows {
        writeln!(
            w,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.coin,
            r.sym,
            r.d,
            r.wend,
            r.src,
            r.status,
            r.n_act,
            r.n_cand,
            r.rej.target,
            r.rej.gate,
            r.rej.price,
            r.rej.cap
        )?;
    }
    w.flush()?;
    Ok(())
}
