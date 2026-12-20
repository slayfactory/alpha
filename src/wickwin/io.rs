//! The flat input files of the window builder: the coin list, the burst attributes, the wick events and the hour-rank table.
//!
//! * `syms.txt` — one symbol per line, the line number is the coin id of `attrs.tsv`;
//! * `attrs.tsv` — the header `coin_fit.ACOLS`, one row per burst (`repr` floats, `nan` allowed), the rows of one coin in burst order;
//! * `events.tsv` — `sym tk tx half side`: the wicks of one coin, sorted by `tk` (stable), as `levers.stage_run` builds `ev`;
//! * `rank.i16` + `rank-syms.txt` — the `alpha-wickfit watch` layout: hours x coins, little endian `i16`, the coin order of the symbol list.
//!
//! The stored A / B inputs are written by `tools/p42/tk1125/wickwin_inputs.py inputs`; the month-C inputs by the Rust stages that build bursts, events and bars (the same names).

use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// `coin_fit.ACOLS` index of a column the builder reads.
pub struct AttrCols {
    pub coin: usize,
    pub t_first: usize,
    pub t_last: usize,
    pub depth_sig: usize,
    pub cls: usize,
}

pub struct Attrs {
    pub cols: AttrCols,
    pub rows: Vec<Vec<f64>>,
}

/// The wicks of one coin (the arrays `ev` of `levers.stage_run`): the known time (candle close, ms), the wick's own time, the half-return time in s (NaN = none), the side.
#[derive(Default, Clone)]
pub struct CoinEv {
    pub tk: Vec<i64>,
    pub tx: Vec<i64>,
    pub half: Vec<f64>,
    pub side: Vec<i64>,
}

pub struct Rank {
    pub syms: Vec<String>,
    pub nh: usize,
    /// hours x coins, row-major
    pub data: Vec<i16>,
}

impl Rank {
    /// The rank row of a coin (`rank[:, widx[sym]]`), zeros when the watch table does not hold the coin.
    pub fn column(&self, sym: &str) -> Vec<i16> {
        let nc = self.syms.len();
        match self.syms.iter().position(|s| s == sym) {
            Some(k) => (0..self.nh)
                .map(|h| self.data.get(h * nc + k).copied().unwrap_or(0))
                .collect(),
            None => vec![0; self.nh],
        }
    }
}

pub struct Inputs {
    pub syms: Vec<String>,
    pub attrs: Attrs,
    pub events: HashMap<String, CoinEv>,
    pub rank: Rank,
}

fn lines_of(path: &Path) -> Result<Vec<String>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    Ok(text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect())
}

fn col_of(head: &[&str], name: &str, file: &str) -> Result<usize> {
    head.iter()
        .position(|c| *c == name)
        .ok_or_else(|| anyhow!("{file}: no column {name}"))
}

pub fn read_attrs(path: &Path) -> Result<Attrs> {
    let lines = lines_of(path)?;
    let mut it = lines.iter();
    let head_line = it
        .next()
        .ok_or_else(|| anyhow!("{}: empty", path.display()))?;
    let head: Vec<&str> = head_line.split('\t').collect();
    let f = path.display().to_string();
    let cols = AttrCols {
        coin: col_of(&head, "coin", &f)?,
        t_first: col_of(&head, "t_first", &f)?,
        t_last: col_of(&head, "t_last", &f)?,
        depth_sig: col_of(&head, "depth_sig", &f)?,
        cls: col_of(&head, "cls", &f)?,
    };
    let mut rows = Vec::new();
    for (n, ln) in it.enumerate() {
        let row: Result<Vec<f64>> = ln
            .split('\t')
            .map(|x| {
                x.parse::<f64>()
                    .with_context(|| format!("{f} row {}: {x}", n + 2))
            })
            .collect();
        let row = row?;
        if row.len() != head.len() {
            bail!(
                "{f} row {}: {} fields, header has {}",
                n + 2,
                row.len(),
                head.len()
            );
        }
        rows.push(row);
    }
    Ok(Attrs { cols, rows })
}

pub fn read_events(path: &Path) -> Result<HashMap<String, CoinEv>> {
    let lines = lines_of(path)?;
    let mut it = lines.iter();
    let head_line = it
        .next()
        .ok_or_else(|| anyhow!("{}: empty", path.display()))?;
    let head: Vec<&str> = head_line.split('\t').collect();
    let f = path.display().to_string();
    let (is, ik, ix, ih, id) = (
        col_of(&head, "sym", &f)?,
        col_of(&head, "tk", &f)?,
        col_of(&head, "tx", &f)?,
        col_of(&head, "half", &f)?,
        col_of(&head, "side", &f)?,
    );
    let mut out: HashMap<String, CoinEv> = HashMap::new();
    for (n, ln) in it.enumerate() {
        let v: Vec<&str> = ln.split('\t').collect();
        let get = |i: usize| -> Result<&str> {
            v.get(i)
                .copied()
                .ok_or_else(|| anyhow!("{f} row {}: too few fields", n + 2))
        };
        let e = out.entry(get(is)?.to_string()).or_default();
        e.tk.push(
            get(ik)?
                .parse()
                .with_context(|| format!("{f} row {} tk", n + 2))?,
        );
        e.tx.push(
            get(ix)?
                .parse()
                .with_context(|| format!("{f} row {} tx", n + 2))?,
        );
        e.half.push(
            get(ih)?
                .parse()
                .with_context(|| format!("{f} row {} half", n + 2))?,
        );
        e.side.push(
            get(id)?
                .parse()
                .with_context(|| format!("{f} row {} side", n + 2))?,
        );
    }
    Ok(out)
}

pub fn read_rank(dir: &Path) -> Result<Rank> {
    let syms = lines_of(&dir.join("rank-syms.txt")).or_else(|_| lines_of(&dir.join("syms.txt")))?;
    let bytes = fs::read(dir.join("rank.i16"))
        .with_context(|| format!("read {}/rank.i16", dir.display()))?;
    let nc = syms.len();
    if nc == 0 || bytes.len() % (2 * nc) != 0 {
        bail!("rank.i16: {} bytes do not fit {} coins", bytes.len(), nc);
    }
    let data: Vec<i16> = bytes
        .chunks_exact(2)
        .map(|c| {
            i16::from_le_bytes([
                c.first().copied().unwrap_or(0),
                c.get(1).copied().unwrap_or(0),
            ])
        })
        .collect();
    Ok(Rank {
        nh: bytes.len() / (2 * nc),
        syms,
        data,
    })
}

pub fn read_inputs(inputs: &Path, rank_dir: Option<&Path>) -> Result<Inputs> {
    Ok(Inputs {
        syms: lines_of(&inputs.join("syms.txt"))?,
        attrs: read_attrs(&inputs.join("attrs.tsv"))?,
        events: read_events(&inputs.join("events.tsv"))?,
        rank: read_rank(rank_dir.unwrap_or(inputs))?,
    })
}
