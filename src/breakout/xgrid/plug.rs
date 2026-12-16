//! TK-1112 part A: the plug-in side of the grid engine. An idea that can be written as a per-signal column plugs in as data, never as a kernel hook (`docs/research/reviews/tk1108-turbo-critic-plugin-2026-12-15.md`):
//!
//! * a **value column** known at the signal (`KnownAt::Signal`) is a mask `value OP threshold` — the engine's own `fa fo fv` — and is read by `ValTab` (`drop_mask` is `ftab::passes` over the column);
//! * a **fire column** is a moment after the entry with its exit fill — the engine's external exit `xx` / `P42_XE` — and is the value of the spec key `xr`;
//! * a **signal list** is the engine's `--ext-entries` (the entry axis of part B; not in this file).
//!
//! The same engine inputs feed the grid, so the parity needs no second implementation of the idea: the importers read the engine's own CSV forms (`--ftab`: `sym,sig_ms,<feature>…`; `P42_XE`:
//! `cell,sym,sig_ms,t_ms`) into an imported part `xcols.<tag>.json` + `.bin` beside the native `xcols.*` (merged by name under the `rows_key` check, `xcols::Xcols::read`), and the exporter
//! writes a value column as an engine ftab file. Every imported column carries its look-ahead class (`known_at`) and an optional `asof_ms` per row (the time of the last datum used); a row whose
//! `asof_ms` is later than the signal (a `Signal` column) or the fire (a fire column) is refused. An imported column is never `checked` (compared with the engine) before the part C gate does it.
//!
//! The trial counter is inside the interface: `ledger_line` is one line per run — spec hash, cells, walks, the columns used by family, the used columns never compared with the engine.

use super::spec::Source;
use super::table::{Sig, Table};
use super::walk::{WtCol, WT_ONE, WT_SHIFT};
use super::xcols::{
    self, fetch_span, fire_fill, native, part_stems, rows_key, table_inputs, valid_tag, Cache, Cfg,
    ColSpec, Fire, KnownAt, RowOut, SigIn, SourceInfo, Span, ValCol, XMeta, Xcols, FORMAT, NEVER,
    SCAN_MS,
};
use crate::breakout::ftab;
use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[cfg(test)]
#[path = "plug_tests.rs"]
mod tests;

const UNK: i32 = i32::MIN;
/// The default scale of an imported value column (three decimals).
pub const DEFAULT_SCALE: i64 = 1000;

/// FNV-1a 64 of bytes, hex (the same hash as `xcols::rows_key`).
pub fn fnv64_hex(b: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &x in b {
        h ^= u64::from(x);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

// ───────────────────────────── what an import is told ─────────────────────────────

/// One imported column: its name in the table, the native column to compare it with (`name=native`), and for a value column the fixed-point scale and the look-ahead class.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImpCol {
    pub name: String,
    pub vs: Option<String>,
    pub scale: i64,
    pub known_at: KnownAt,
}

/// `name[=native][:scale[:known_at]]` (value column), `name[=native]` (fire column; scale and class are not given).
pub fn parse_imp_cols(s: &str, fire: bool) -> Result<Vec<ImpCol>> {
    let mut out: Vec<ImpCol> = Vec::new();
    for item in s.split(',').map(str::trim).filter(|x| !x.is_empty()) {
        let mut it = item.split(':');
        let head = it.next().unwrap_or("");
        let (name, vs) = match head.split_once('=') {
            Some((a, b)) => (a.trim(), Some(b.trim().to_string())),
            None => (head.trim(), None),
        };
        if name.is_empty() || name.ends_with(".fill_ms") || name.ends_with(".fill_p") {
            bail!("column `{item}`: a name, not empty and not a fill column");
        }
        let scale = match it.next() {
            Some(x) if !fire => x
                .trim()
                .parse::<i64>()
                .ok()
                .filter(|&v| v >= 1)
                .with_context(|| format!("column `{item}`: scale must be a positive integer"))?,
            Some(_) => bail!("fire column `{item}`: only `name[=native]`"),
            None => DEFAULT_SCALE,
        };
        let known_at = match it.next() {
            Some(k) if !fire => KnownAt::parse(k)?,
            Some(_) => bail!("fire column `{item}`: only `name[=native]`"),
            None => {
                if fire {
                    KnownAt::Fire
                } else {
                    KnownAt::Signal
                }
            }
        };
        if it.next().is_some() {
            bail!("column `{item}`: too many `:` fields");
        }
        if out.iter().any(|c| c.name == name) {
            bail!("column `{name}` is given twice");
        }
        out.push(ImpCol {
            name: name.to_string(),
            vs,
            scale: if fire { 1 } else { scale },
            known_at,
        });
    }
    if out.is_empty() {
        bail!("no columns named");
    }
    Ok(out)
}

/// What an import needs of a table: its rows' keys and entry moments, and the run constants. Built from a `Table` (`TInfo::of`) or by hand in a test.
#[derive(Clone, Debug, Default)]
pub struct TInfo {
    pub window: String,
    pub rows_key: String,
    pub t0: i64,
    pub latx_ms: i64,
    pub syms: Vec<String>,
    /// Per row: (coin index, `sig_ms` relative to the grid start).
    pub keys: Vec<(u16, i64)>,
    /// Per row: the entry of lot 1, relative ms (`None` = no lot).
    pub entry: Vec<Option<i64>>,
}

impl TInfo {
    pub fn of(tb: &Table) -> TInfo {
        TInfo {
            window: tb.meta.window.clone(),
            rows_key: rows_key(&tb.sigs, &tb.meta.syms),
            t0: tb.meta.t0_epoch_ms,
            latx_ms: tb.meta.latx_ms,
            syms: tb.meta.syms.clone(),
            keys: tb.sigs.iter().map(|s| (s.sym, s.sig_ms)).collect(),
            entry: tb
                .sigs
                .iter()
                .map(|s| (s.lot_lo != u32::MAX).then(|| tb.lots[s.lot_lo as usize].entry_ms))
                .collect(),
        }
    }

    fn sym_idx(&self) -> HashMap<&str, u16> {
        self.syms
            .iter()
            .enumerate()
            .map(|(i, s)| (s.as_str(), i as u16))
            .collect()
    }

    /// Rows by key (the same `(coin, sig_ms)` can stand on several rows: every one gets the value, as the engine's lookup does).
    fn by_key(&self) -> HashMap<(u16, i64), Vec<usize>> {
        let mut m: HashMap<(u16, i64), Vec<usize>> = HashMap::new();
        for (i, k) in self.keys.iter().enumerate() {
            m.entry(*k).or_default().push(i);
        }
        m
    }

    fn part_meta(&self, cols: Vec<ColSpec>, row_bytes: usize, source: SourceInfo) -> XMeta {
        XMeta {
            format: FORMAT.into(),
            rows: self.keys.len(),
            window: self.window.clone(),
            rows_key: self.rows_key.clone(),
            row_bytes,
            t0_epoch_ms: self.t0,
            latx_ms: self.latx_ms,
            scan_ms: SCAN_MS,
            cols,
            source: Some(source),
            ..Default::default()
        }
    }
}

// ───────────────────────────── ftab import / export ─────────────────────────────

/// The engine's `ftab::parse_val`: an empty cell or `na` / `none` / `null` is «no value» (NaN); anything else is a number.
fn parse_feat(raw: &str) -> Option<f64> {
    let t = raw.trim();
    if t.is_empty() || ["na", "none", "null"].contains(&t.to_ascii_lowercase().as_str()) {
        return Some(f64::NAN);
    }
    t.parse::<f64>().ok()
}

/// An engine ftab text (`sym,sig_ms,<feature>…[,asof_ms]`, `sig_ms` in the engine's ms from the grid start of the window) → the imported part of `cols`: one `i32` column per name,
/// `round(value × scale)`, no value / NaN = unknown, a table row without a file row = unknown (the engine: the candidate passes). The key rule is the engine's: a later row of the same key wins.
pub fn import_ftab_text(
    info: &TInfo,
    text: &str,
    file: &str,
    cols: &[ImpCol],
) -> Result<(XMeta, Vec<RowOut>)> {
    let mut lines = text.lines().enumerate();
    let Some((_, head)) = lines.next() else {
        bail!("{file}: empty ftab file");
    };
    let head: Vec<&str> = head.trim_end_matches('\r').split(',').collect();
    if head.len() < 2 || head[0] != "sym" || head[1] != "sig_ms" {
        bail!("{file}: the header must start with `sym,sig_ms`");
    }
    let pos_of = |n: &str| head.iter().skip(2).position(|h| *h == n).map(|i| i + 2);
    let mut pos = Vec::new();
    for c in cols {
        let Some(p) = pos_of(&c.name) else {
            bail!("{file}: no column `{}` in the header", c.name);
        };
        pos.push(p);
    }
    let asof_pos = pos_of("asof_ms");
    let need = pos.iter().chain(asof_pos.iter()).max().map_or(2, |m| m + 1);
    let (sym_idx, by_key) = (info.sym_idx(), info.by_key());
    let rows = info.keys.len();
    let mut vals: Vec<Vec<i32>> = vec![vec![UNK; rows]; cols.len()];
    let mut have = vec![false; rows];
    let mut seen: HashSet<(u16, i64)> = HashSet::new();
    let (mut file_rows, mut matched, mut unmatched, mut repeated) = (0usize, 0, 0, 0);
    for (n, line) in lines {
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        file_rows += 1;
        let f: Vec<&str> = line.split(',').collect();
        if f.len() < need {
            bail!("{file} line {}: {} fields < {need}", n + 1, f.len());
        }
        let Some(&si) = sym_idx.get(f[0]) else {
            unmatched += 1;
            continue;
        };
        let ms: i64 = f[1]
            .trim()
            .parse()
            .with_context(|| format!("{file} line {}: sig_ms={}", n + 1, f[1]))?;
        let Some(rs) = by_key.get(&(si, ms)) else {
            unmatched += 1;
            continue;
        };
        if let Some(ap) = asof_pos {
            let asof: i64 = f[ap]
                .trim()
                .parse()
                .with_context(|| format!("{file} line {}: asof_ms={}", n + 1, f[ap]))?;
            for c in cols {
                // a `Signal` column may use no datum later than the signal; an `Entry` column none later than the entry of lot 1 (a `Fire` column's moment is not a row property)
                let limit = match c.known_at {
                    KnownAt::Signal => Some(ms),
                    KnownAt::Entry => rs.iter().filter_map(|&r| info.entry[r]).min(),
                    KnownAt::Fire => None,
                };
                if limit.is_some_and(|l| asof > l) {
                    bail!(
                        "{file} line {}: {} {} has asof_ms {asof} after its `{}` moment {} — look-ahead, refused",
                        n + 1,
                        f[0],
                        ms,
                        c.known_at.name(),
                        limit.unwrap_or(0)
                    );
                }
            }
        }
        if !seen.insert((si, ms)) {
            repeated += 1;
        }
        matched += 1;
        for (k, c) in cols.iter().enumerate() {
            let Some(x) = parse_feat(f[pos[k]]) else {
                bail!(
                    "{file} line {}: {}={} is not a number",
                    n + 1,
                    c.name,
                    f[pos[k]]
                );
            };
            let v = if x.is_nan() {
                UNK
            } else {
                let r = (x * c.scale as f64).round();
                if !(r >= -f64::from(i32::MAX) && r <= f64::from(i32::MAX)) {
                    bail!(
                        "{file} line {}: {}={} × scale {} does not fit an i32",
                        n + 1,
                        c.name,
                        f[pos[k]],
                        c.scale
                    );
                }
                r as i32
            };
            for &r in rs {
                vals[k][r] = v;
            }
        }
        for &r in rs {
            have[r] = true;
        }
    }
    let out: Vec<RowOut> = (0..rows)
        .map(|r| RowOut {
            v: vals.iter().map(|c| c[r]).collect(),
            f: Vec::new(),
        })
        .collect();
    let specs: Vec<ColSpec> = cols
        .iter()
        .map(|c| ColSpec {
            name: c.name.clone(),
            kind: "i32".into(),
            scale: c.scale,
            note: format!(
                "imported from the ftab file {file} (FNV {}); known at: {}",
                fnv64_hex(text.as_bytes()),
                c.known_at.name()
            ),
            known_at: Some(c.known_at),
            checked: false,
        })
        .collect();
    let src = SourceInfo {
        kind: "ftab".into(),
        file: file.to_string(),
        file_fnv: fnv64_hex(text.as_bytes()),
        file_rows,
        rows_matched: matched,
        rows_unmatched: unmatched,
        rows_repeated: repeated,
        table_rows_without_value: have.iter().filter(|h| !**h).count(),
        asof: if asof_pos.is_some() {
            "given"
        } else {
            "absent"
        }
        .into(),
        beyond_scan: 0,
        compared: Vec::new(),
    };
    let rb = 4 * specs.len();
    Ok((info.part_meta(specs, rb, src), out))
}

/// The engine ftab text of value columns of a table (`sym,sig_ms,<name>…`, every row of the table, `sig_ms` as the engine reads it; unknown = an empty cell, the engine's «no value»): the file the
/// engine's `--ftab` reads for the same window, so a mask `fa=<name> fo fv` has an engine reference. The text of a value is `i / scale` as an `f64`, which reads back to the same `i32`.
pub fn export_ftab_text(
    sigs: &[Sig],
    syms: &[String],
    x: &Xcols,
    names: &[String],
) -> Result<String> {
    use std::fmt::Write as _;
    let mut cols: Vec<ValCol> = Vec::new();
    for n in names {
        let Some(c) = x.value(n) else {
            bail!(
                "`{n}` is not a value column (value columns: {})",
                x.value_cols().join(", ")
            );
        };
        cols.push(c);
    }
    let mut s = String::from("sym,sig_ms");
    for n in names {
        s.push(',');
        s.push_str(n);
    }
    s.push('\n');
    for (i, sg) in sigs.iter().enumerate() {
        let sym = syms.get(usize::from(sg.sym)).map_or("", String::as_str);
        let _ = write!(s, "{sym},{}", sg.sig_ms);
        for c in &cols {
            s.push(',');
            if c.v[i] != UNK {
                let _ = write!(s, "{}", f64::from(c.v[i]) / c.scale as f64);
            }
        }
        s.push('\n');
    }
    Ok(s)
}

// ───────────────────────────── xe import ─────────────────────────────

/// The fire moments of an engine external-exit text (`cell,sym,sig_ms,t_ms[,asof_ms]`, epoch ms as the engine reads it): per cell (1-based, `ncells` of them) and per table row the moment, `None` =
/// no row (no exit). A repeated `(cell, sym, sig_ms)` is refused as the engine refuses it; a cell without a name is refused; an `asof_ms` after the fire moment is refused.
#[derive(Debug, Default)]
pub struct XeRows {
    pub moments: Vec<Vec<Option<i64>>>,
    pub file_rows: usize,
    pub matched: usize,
    pub unmatched: usize,
    pub asof_given: bool,
}

pub fn parse_xe(info: &TInfo, text: &str, file: &str, ncells: usize) -> Result<XeRows> {
    let mut lines = text.lines();
    let head = lines
        .next()
        .with_context(|| format!("{file}: empty file"))?;
    let head = head.trim_end_matches('\r');
    let asof_given = match head {
        "cell,sym,sig_ms,t_ms" => false,
        "cell,sym,sig_ms,t_ms,asof_ms" => true,
        _ => bail!("{file}: the header must be `cell,sym,sig_ms,t_ms` (the engine's) or the same with `,asof_ms`"),
    };
    let (sym_idx, by_key) = (info.sym_idx(), info.by_key());
    let mut o = XeRows {
        moments: vec![vec![None; info.keys.len()]; ncells],
        asof_given,
        ..Default::default()
    };
    let mut seen: HashSet<(usize, u16, i64)> = HashSet::new();
    let mut other_coin: HashSet<(usize, String, i64)> = HashSet::new();
    for (i, l) in lines.enumerate() {
        let l = l.trim_end_matches('\r');
        if l.is_empty() {
            continue;
        }
        let n = i + 2;
        let f: Vec<&str> = l.split(',').collect();
        if f.len() != 4 + usize::from(asof_given) {
            bail!(
                "{file} line {n}: {} fields expected",
                4 + usize::from(asof_given)
            );
        }
        let cell: usize = f[0]
            .parse()
            .with_context(|| format!("{file} line {n}: cell"))?;
        let sig: i64 = f[2]
            .parse()
            .with_context(|| format!("{file} line {n}: sig_ms"))?;
        let at: i64 = f[3]
            .parse()
            .with_context(|| format!("{file} line {n}: t_ms"))?;
        if cell == 0 || cell > ncells {
            bail!("{file} line {n}: cell {cell} has no name (names given: {ncells})");
        }
        if asof_given {
            let ap: i64 = f[4]
                .parse()
                .with_context(|| format!("{file} line {n}: asof_ms"))?;
            if ap > at {
                bail!("{file} line {n}: asof_ms {ap} is after the fire moment {at} — look-ahead, refused");
            }
        }
        o.file_rows += 1;
        let Some(&si) = sym_idx.get(f[1]) else {
            if !other_coin.insert((cell, f[1].to_string(), sig)) {
                bail!("{file} line {n}: repeated cell {cell} {} {sig}", f[1]);
            }
            o.unmatched += 1;
            continue;
        };
        if !seen.insert((cell, si, sig)) {
            bail!("{file} line {n}: repeated cell {cell} {} {sig}", f[1]);
        }
        let Some(rs) = by_key.get(&(si, sig - info.t0)) else {
            o.unmatched += 1;
            continue;
        };
        o.matched += 1;
        for &r in rs {
            o.moments[cell - 1][r] = Some(at);
        }
    }
    Ok(o)
}

/// The exit fills of the moments: `todo` = (row, [(cell, moment)]) → (row, cell, fill). Coins in parallel (a worker per coin, its own cache), the rows of a coin in turn, as `xcols::build`.
fn fills(
    info: &TInfo,
    ins: &[Option<SigIn>],
    cfg: &Cfg,
    todo: &[(usize, Vec<(usize, i64)>)],
    roots: &[PathBuf],
    threads: usize,
) -> Vec<(usize, usize, Fire)> {
    let mut by: HashMap<u16, Vec<usize>> = HashMap::new();
    for (k, (r, _)) in todo.iter().enumerate() {
        by.entry(info.keys[*r].0).or_default().push(k);
    }
    let mut groups: Vec<(u16, Vec<usize>)> = by.into_iter().collect();
    groups.sort_by_key(|g| (std::cmp::Reverse(g.1.len()), g.0));
    let next = AtomicUsize::new(0);
    let res = Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1).min(groups.len().max(1)) {
            sc.spawn(|| {
                let mut c = Cache::new(roots, 4);
                let mut sp = Span::default();
                let mut local = Vec::new();
                loop {
                    let g = next.fetch_add(1, Ordering::Relaxed);
                    let Some((sym, ks)) = groups.get(g) else {
                        break;
                    };
                    let name = info.syms.get(usize::from(*sym)).map_or("", String::as_str);
                    for &k in ks {
                        let (r, ms) = &todo[k];
                        let Some(si) = ins[*r] else { continue };
                        fetch_span(&mut sp, &mut c, name, &si);
                        for &(cell, m) in ms {
                            local.push((*r, cell, fire_fill(&sp, &si, cfg, Some(m))));
                        }
                    }
                }
                res.lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .extend(local);
            });
        }
    });
    res.into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// An engine external-exit text → the imported part of fire columns `cols` (cell k = the k-th), each with its exit fill from the raw tape; `todo` rows without a moment are `NEVER`; a moment
/// after the scan end (24 h after lot 1's entry) is read as never, the native contract (`scan_ms`).
#[allow(clippy::too_many_arguments)]
pub fn import_xe_rows(
    info: &TInfo,
    ins: &[Option<SigIn>],
    cfg: &Cfg,
    text: &str,
    file: &str,
    cols: &[ImpCol],
    roots: &[PathBuf],
    threads: usize,
) -> Result<(XMeta, Vec<RowOut>)> {
    let xe = parse_xe(info, text, file, cols.len())?;
    let mut todo: Vec<(usize, Vec<(usize, i64)>)> = Vec::new();
    let mut beyond = 0usize;
    for (r, si) in ins.iter().enumerate() {
        let Some(si) = si else { continue };
        let mut ms = Vec::new();
        for (k, m) in xe.moments.iter().enumerate() {
            if let Some(t) = m[r] {
                if t > si.ent + SCAN_MS {
                    beyond += 1;
                } else {
                    ms.push((k, t));
                }
            }
        }
        if !ms.is_empty() {
            todo.push((r, ms));
        }
    }
    let mut rows = vec![
        RowOut {
            v: Vec::new(),
            f: vec![NEVER; cols.len()],
        };
        info.keys.len()
    ];
    for (r, cell, f) in fills(info, ins, cfg, &todo, roots, threads) {
        rows[r].f[cell] = f;
    }
    let mut specs = Vec::new();
    for c in cols {
        let note = format!(
            "imported from the engine external-exit file {file} (FNV {}); the fire moment, the exit fill from the raw tape",
            fnv64_hex(text.as_bytes())
        );
        for (nm, kind, nt) in [
            (c.name.clone(), "fire_ms", note.as_str()),
            (
                format!("{}.fill_ms", c.name),
                "fill_ms",
                "engine ms of the first exit-side tick at or after the trigger trade + latx (i64::MAX = none within the horizon)",
            ),
            (
                format!("{}.fill_p", c.name),
                "fill_p",
                "frame price e8 of that tick (0 = none)",
            ),
        ] {
            specs.push(ColSpec {
                name: nm,
                kind: kind.into(),
                scale: 1,
                note: nt.to_string(),
                known_at: Some(KnownAt::Fire),
                checked: false,
            });
        }
    }
    let src = SourceInfo {
        kind: "xe".into(),
        file: file.to_string(),
        file_fnv: fnv64_hex(text.as_bytes()),
        file_rows: xe.file_rows,
        rows_matched: xe.matched,
        rows_unmatched: xe.unmatched,
        rows_repeated: 0,
        table_rows_without_value: xe
            .moments
            .iter()
            .map(|m| m.iter().filter(|x| x.is_none()).count())
            .sum(),
        asof: if xe.asof_given { "given" } else { "absent" }.into(),
        beyond_scan: beyond,
        compared: Vec::new(),
    };
    let rb = 24 * cols.len();
    Ok((info.part_meta(specs, rb, src), rows))
}

// ───────────────────────────── writing an imported part ─────────────────────────────

/// Names in the table's other column files (the native file and the other parts).
fn names_elsewhere(dir: &Path, stem: &str) -> Result<HashMap<String, String>> {
    let mut m = HashMap::new();
    for s in part_stems(dir)? {
        if s == stem {
            continue;
        }
        let p = dir.join(format!("{s}.json"));
        let meta: XMeta =
            serde_json::from_slice(&fs::read(&p).with_context(|| p.display().to_string())?)?;
        for c in meta.cols {
            m.insert(c.name, s.clone());
        }
    }
    Ok(m)
}

/// Compare every imported column that has a `vs` with that column of the table: (imported, native, rows equal, rows different). An `i32` column against an `i32` column of the same scale; a fire
/// column against a fire column (the three arrays).
fn compare_native(
    x: &Xcols,
    rows: &[RowOut],
    cols: &[ImpCol],
    fire: bool,
) -> Result<Vec<(String, String, usize, usize)>> {
    let mut out = Vec::new();
    for (k, c) in cols.iter().enumerate() {
        let Some(vs) = &c.vs else { continue };
        let (mut eq, mut ne) = (0usize, 0usize);
        if fire {
            let Some(n) = x.fire(vs) else {
                bail!("`{}=` : `{vs}` is not a fire column of the table", c.name);
            };
            for (r, ro) in rows.iter().enumerate() {
                let f = ro.f[k];
                if f.ms == n.ms[r] && f.fill_ms == n.fill_ms[r] && f.fill_p == n.fill_p[r] {
                    eq += 1;
                } else {
                    ne += 1;
                }
            }
        } else {
            let Some(n) = x.value(vs) else {
                bail!("`{}=` : `{vs}` is not a value column of the table", c.name);
            };
            if n.scale != c.scale {
                bail!(
                    "`{}=`: scale {} differs from that of `{vs}` ({})",
                    c.name,
                    c.scale,
                    n.scale
                );
            }
            for (r, ro) in rows.iter().enumerate() {
                if ro.v[k] == n.v[r] {
                    eq += 1;
                } else {
                    ne += 1;
                }
            }
        }
        out.push((c.name.clone(), vs.clone(), eq, ne));
    }
    Ok(out)
}

fn stem_of_path(p: &str) -> String {
    let base = p.rsplit(['/', '\\']).next().unwrap_or(p);
    let base = base.split('.').next().unwrap_or(base);
    base.replace("{window}", "")
        .trim_matches(|c: char| c == '-' || c == '_')
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn tag_of(o: &xcols::XcOpts, source: &str) -> Result<String> {
    let t = o.tag.clone().unwrap_or_else(|| stem_of_path(source));
    if !valid_tag(&t) {
        bail!("tag `{t}`: ASCII letters, digits, `_`, `-` (give --tag)");
    }
    Ok(t)
}

/// `--ftab-cols` / `--from-ftab` / `--from-xe` of `breakout xcols`.
pub fn run(o: &xcols::XcOpts) -> Result<()> {
    let n = [
        o.ftab_cols.is_some(),
        o.from_ftab.is_some(),
        o.from_xe.is_some(),
    ]
    .iter()
    .filter(|b| **b)
    .count();
    if n != 1 {
        bail!("xcols: one of --ftab-cols / --from-ftab / --from-xe per call");
    }
    if let Some(cols) = &o.ftab_cols {
        let out = o.out.as_ref().context("--ftab-cols needs --out <dir>")?;
        fs::create_dir_all(out)?;
        let names: Vec<String> = cols
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();
        for d in &o.tables {
            let tb = Table::read(d)?;
            let x = Xcols::read(d)?;
            x.check_rows(&tb.sigs, &tb.meta.syms)?;
            let text = export_ftab_text(&tb.sigs, &tb.meta.syms, &x, &names)?;
            let p = out.join(format!("ftab-{}.csv", tb.meta.window));
            fs::write(&p, &text)?;
            println!(
                "xcols ftab export {} rows {} -> {}",
                d.display(),
                tb.sigs.len(),
                p.display()
            );
        }
        return Ok(());
    }
    let (is_xe, pattern) = match (&o.from_xe, &o.from_ftab) {
        (Some(p), _) => (true, p.clone()),
        (_, Some(p)) => (false, p.clone()),
        _ => bail!("xcols: nothing to do"),
    };
    let names = if is_xe { &o.xe_names } else { &o.ftab_names };
    let cols = parse_imp_cols(
        names.as_deref().context(if is_xe {
            "--from-xe needs --xe-names"
        } else {
            "--from-ftab needs --ftab-names"
        })?,
        is_xe,
    )?;
    let tag = tag_of(o, &pattern)?;
    let stem = format!("xcols.{tag}");
    if is_xe && o.ticks.is_empty() {
        bail!("--from-xe needs --ticks <store root> (the exit fill is read from the raw tape)");
    }
    for d in &o.tables {
        let tb = Table::read(d)?;
        let info = TInfo::of(&tb);
        let file = pattern.replace("{window}", &tb.meta.window);
        let text = fs::read_to_string(&file).with_context(|| file.clone())?;
        let (mut meta, rows) = if is_xe {
            let (cfg, ins, _) = table_inputs(&tb, d)?;
            import_xe_rows(&info, &ins, &cfg, &text, &file, &cols, &o.ticks, o.threads)?
        } else {
            import_ftab_text(&info, &text, &file, &cols)?
        };
        let elsewhere = names_elsewhere(d, &stem)?;
        for c in &meta.cols {
            if let Some(s) = elsewhere.get(&c.name) {
                bail!(
                    "{}: column `{}` is already in {s}; name the import differently",
                    d.display(),
                    c.name
                );
            }
        }
        if cols.iter().any(|c| c.vs.is_some()) {
            let x = Xcols::read(d)?;
            let cmp = compare_native(&x, &rows, &cols, is_xe)?;
            if let Some(s) = meta.source.as_mut() {
                s.compared = cmp;
            }
        }
        xcols::write_part(d, &stem, &meta, &rows)?;
        let x = Xcols::read(d)?;
        x.check_rows(&tb.sigs, &tb.meta.syms)?;
        let s = meta.source.clone().unwrap_or_default();
        println!(
            "xcols import {} -> {stem}: {} columns, file rows {} matched {} unmatched {} repeated {}, table rows without a value {}, asof {}, beyond scan {}",
            d.display(),
            cols.len(),
            s.file_rows,
            s.rows_matched,
            s.rows_unmatched,
            s.rows_repeated,
            s.table_rows_without_value,
            s.asof,
            s.beyond_scan
        );
        for (a, b, eq, ne) in &s.compared {
            println!("  {a} vs {b}: {eq} rows equal, {ne} different");
        }
    }
    Ok(())
}

// ───────────────────────────── the value-column reader and the mask ─────────────────────────────

/// A value column of a window as the evaluator reads it.
#[derive(Clone, Debug)]
pub struct ValEntry {
    pub name: String,
    pub scale: i64,
    /// The look-ahead class in force; `None` = unknown, refused as a mask.
    pub known_at: Option<KnownAt>,
    pub v: Vec<i32>,
}

/// The value columns of a window by name (the native ones and the imported ones), for the mask axis of part B (`fa fo fv`).
#[derive(Clone, Debug, Default)]
pub struct ValTab {
    pub cols: Vec<ValEntry>,
}

impl ValTab {
    pub fn from_xcols(x: &Xcols) -> ValTab {
        let mut cols = Vec::new();
        for n in x.value_cols() {
            if let Some(c) = x.value(n) {
                cols.push(ValEntry {
                    name: n.to_string(),
                    scale: c.scale,
                    known_at: c.known_at,
                    v: c.v.to_vec(),
                });
            }
        }
        ValTab { cols }
    }

    pub fn index(&self, name: &str) -> Option<usize> {
        self.cols.iter().position(|c| c.name == name)
    }

    /// The value of row `row` as the engine's ftab holds it (`i / scale`); `None` = unknown.
    #[inline]
    pub fn value(&self, col: usize, row: usize) -> Option<f64> {
        let c = self.cols.get(col)?;
        let v = *c.v.get(row)?;
        (v != UNK).then(|| f64::from(v) / c.scale as f64)
    }

    /// The candidates the engine's filter `fa=<name> fo=<hi|lo> fv=<threshold>` drops (`ftab::passes`: no value passes), as a bit set over the rows (bit `r` of word `r / 64` = row `r` dropped).
    /// A column that is not known at the signal is refused by name: a mask on it would be look-ahead.
    pub fn drop_mask(&self, name: &str, hi: bool, fv: f64) -> Result<Vec<u64>> {
        let Some(k) = self.index(name) else {
            bail!(
                "fa={name}: not a value column of the tables (first of {}: {})",
                self.cols.len(),
                self.cols
                    .iter()
                    .take(6)
                    .map(|c| c.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        };
        match self.cols[k].known_at {
            Some(KnownAt::Signal) => {}
            Some(other) => bail!(
                "fa={name}: the column is known at the {} — an entry filter on it is look-ahead, refused",
                other.name()
            ),
            None => bail!("fa={name}: the column has no look-ahead class (`known_at`) — refused"),
        }
        let n = self.cols[k].v.len();
        let mut bits = vec![0u64; n.div_ceil(64)];
        for r in 0..n {
            if !ftab::passes(self.value(k, r), hi, fv) {
                bits[r / 64] |= 1u64 << (r % 64);
            }
        }
        Ok(bits)
    }
}

// ───────────────────────────── the stake weight (TK-1114 part S) ─────────────────────────────

/// The weight of a value `v / scale` in units of 2^-20, rounded to the nearest (half up); `v` is not negative and not above `scale` (a weight of 1 is the cap).
pub fn weight_q(v: i32, scale: i64) -> u32 {
    let n = (i64::from(v) << WT_SHIFT) * 2 + scale;
    (n / (2 * scale)) as u32
}

/// The weights of one window from the value column `name` of its columns: weight = value, a value column known at the signal (the stake is set when the order is placed — a column known later is
/// look-ahead and refused, as for a mask), every value in [0, 1] (the cap: a weight above 1 is leverage, and the model is one 500 $ deposit with none); a row without a value gets the weight
/// 0 (no information, no stake) and is counted. `two` (`spec::WEIGHT_TWO`) is the parity control: every weight 2, no column.
pub fn weight_col(x: Option<&Xcols>, name: &str, rows: usize, window: &str) -> Result<WtCol> {
    if name == super::spec::WEIGHT_TWO {
        return Ok(WtCol {
            name: name.to_string(),
            q: vec![2 * WT_ONE; rows],
            unknown: 0,
            max_q: 2 * WT_ONE,
        });
    }
    let Some(x) = x else {
        bail!("wt={name}: window {window} has no columns (run `alpha breakout xcols` on it)");
    };
    let Some(c) = x.value(name) else {
        bail!("wt={name}: not a value column of window {window}");
    };
    weight_from(&c, name, rows, window)
}

/// `weight_col` over a value column already read.
pub fn weight_from(c: &xcols::ValCol, name: &str, rows: usize, window: &str) -> Result<WtCol> {
    match c.known_at {
        Some(KnownAt::Signal) => {}
        Some(other) => bail!(
            "wt={name}: the column is known at the {} — a stake set on it is look-ahead, refused",
            other.name()
        ),
        None => bail!("wt={name}: the column has no look-ahead class (`known_at`) — refused"),
    }
    if c.v.len() != rows {
        bail!(
            "wt={name}: the column has {} rows, window {window} has {rows}",
            c.v.len()
        );
    }
    if c.scale < 1 {
        bail!("wt={name}: the column's scale {} is not positive", c.scale);
    }
    let (mut q, mut unknown, mut max_q) = (Vec::with_capacity(rows), 0u32, 0u32);
    let (mut neg, mut over, mut worst) = (0usize, 0usize, 0i64);
    for &v in c.v {
        if v == UNK {
            q.push(0);
            unknown += 1;
            continue;
        }
        if v < 0 {
            neg += 1;
            q.push(0);
            continue;
        }
        if i64::from(v) > c.scale {
            over += 1;
            worst = worst.max(i64::from(v));
            q.push(0);
            continue;
        }
        let w = weight_q(v, c.scale);
        max_q = max_q.max(w);
        q.push(w);
    }
    if neg > 0 {
        bail!("wt={name}: {neg} rows of window {window} have a negative value — a weight is not below 0");
    }
    if over > 0 {
        bail!(
            "wt={name}: {over} rows of window {window} are above 1 (largest {}) — a weight above 1 is leverage, the cap is 1; scale the column",
            worst as f64 / c.scale as f64
        );
    }
    Ok(WtCol {
        name: name.to_string(),
        q,
        unknown,
        max_q,
    })
}

// ───────────────────────────── the rules on past trades (TK-1114 part P) ─────────────────────────────

/// A rule on past trades of the first-come pass as an entry of the registry: not a column of the tables but a column of the pass — its value for a signal is computed from the counted trades that
/// had closed by then (`walk::fold_path`). It has the look-ahead class of a column known at the signal (its inputs end at or before the signal), is a family of its own in the trial counter
/// (`path`) and, since the engine has no such key, is never compared with the engine: its reference is the independent reader's replay (`tools/p42/tk1114/pr_reader.py`).
#[derive(Clone, Copy, Debug)]
pub struct PathRule {
    /// The spec key and the token of a cell line.
    pub key: &'static str,
    /// The name in the ledger (`columns_used`).
    pub name: &'static str,
    /// What the rule's inputs end at.
    pub known_at: KnownAt,
    /// The unit of the key's value in a spec.
    pub unit: &'static str,
}

pub const PATH_RULES: [PathRule; 2] = [
    PathRule {
        key: super::spec::PATH_LN,
        name: "path:ln",
        known_at: KnownAt::Signal,
        unit: "losses in a row (0 = off)",
    },
    PathRule {
        key: super::spec::PATH_CD,
        name: "path:cd",
        known_at: KnownAt::Signal,
        unit: "minutes after the close of a stop (0 = off)",
    },
];

/// The registry entries of the rules a run uses, by ledger name.
pub fn used_path_rules(src: &Source) -> Vec<String> {
    let keys = src.path_rules_used();
    PATH_RULES
        .iter()
        .filter(|r| keys.contains(&r.key))
        .map(|r| r.name.to_string())
        .collect()
}

/// What the ledger knows of the rules: the family `path`, not checked against the engine (it has no such key), not imported.
pub fn path_infos() -> Vec<ColInfo> {
    PATH_RULES
        .iter()
        .map(|r| ColInfo {
            name: r.name.to_string(),
            family: "path".to_string(),
            checked: false,
            imported: false,
            asof_absent: false,
        })
        .collect()
}

// ───────────────────────────── the run ledger (the trial counter) ─────────────────────────────

/// What a run knows of a column of the tables (from the `xcols*.json` of a window, without the data).
#[derive(Clone, Debug)]
pub struct ColInfo {
    pub name: String,
    /// The native family, or `import:<tag>`.
    pub family: String,
    pub checked: bool,
    pub imported: bool,
    /// An imported part whose rows carry no `asof_ms`: its look-ahead claim is the importer's argument only.
    pub asof_absent: bool,
}

/// The value and fire columns of a table directory's column files (the fill columns left out).
pub fn col_infos(dir: &Path) -> Result<Vec<ColInfo>> {
    let mut out = Vec::new();
    for s in part_stems(dir)? {
        let p = dir.join(format!("{s}.json"));
        let meta: XMeta =
            serde_json::from_slice(&fs::read(&p).with_context(|| p.display().to_string())?)?;
        let imported = s != xcols::NATIVE_STEM;
        let tag = s.strip_prefix("xcols.").unwrap_or(&s).to_string();
        for c in meta.cols {
            if c.kind != "i32" && c.kind != "fire_ms" {
                continue;
            }
            let nat = if imported {
                None
            } else {
                native().info(&c.name)
            };
            out.push(ColInfo {
                family: if imported {
                    format!("import:{tag}")
                } else {
                    nat.map_or("native?".to_string(), |n| n.family.to_string())
                },
                // a native file of before TK-1112 has no `checked`: the registry knows it by name
                checked: c.checked || nat.is_some_and(|n| n.checked),
                imported,
                asof_absent: imported && meta.source.as_ref().is_none_or(|x| x.asof != "given"),
                name: c.name,
            });
        }
    }
    Ok(out)
}

/// The rule columns a run uses: the values of the `xr` axis (spec) or the rule index of every cell line (list), by name, `none` left out.
pub fn used_rules(src: &Source, names: &[String]) -> Vec<String> {
    let mut u: Vec<String> = match src {
        Source::Grid { exit_axes, .. } => exit_axes
            .iter()
            .filter(|a| a.key == super::spec::RULE_KEY)
            .flat_map(|a| a.vals.iter().filter(|v| v.as_str() != "none").cloned())
            .collect(),
        Source::List { exits, .. } => exits
            .iter()
            .filter_map(|e| e.rule.and_then(|i| names.get(i).cloned()))
            .collect(),
    };
    u.sort();
    u.dedup();
    u
}

/// One line per run: the trial counter of the plug-in interface (RULEBOOK §2: «every cell»). Cells as written, cells evaluated, walks, the columns used by family, and how many of the used
/// columns were never compared with the engine; `distinct_result_vectors` is `None` where the evaluator does not count them (null in the line, with the reason).
#[allow(clippy::too_many_arguments)]
pub fn ledger_line(
    spec_file: &str,
    spec_text: &str,
    entry: &str,
    windows: usize,
    signals: usize,
    cells_written: u64,
    cells: u64,
    walks: u64,
    distinct_result_vectors: Option<u64>,
    used: &[String],
    infos: &[ColInfo],
    ts_unix_s: u64,
) -> serde_json::Value {
    let by_name: HashMap<&str, &ColInfo> = infos.iter().map(|c| (c.name.as_str(), c)).collect();
    let mut by_family: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let (mut unchecked, mut imported, mut no_asof) = (Vec::new(), 0usize, 0usize);
    for n in used {
        match by_name.get(n.as_str()) {
            Some(c) => {
                by_family
                    .entry(c.family.clone())
                    .or_default()
                    .push(n.clone());
                if !c.checked {
                    unchecked.push(n.clone());
                }
                imported += usize::from(c.imported);
                no_asof += usize::from(c.asof_absent);
            }
            None => {
                by_family
                    .entry("unknown".to_string())
                    .or_default()
                    .push(n.clone());
                unchecked.push(n.clone());
            }
        }
    }
    let counts: BTreeMap<&String, usize> = by_family.iter().map(|(k, v)| (k, v.len())).collect();
    let note = if distinct_result_vectors.is_none() {
        "«не посчитано»: the emitted boxes were not hashed (the null is off and `--count-distinct` was not given) or the hashes went past the budget `--null-max-rows`"
    } else {
        "counted by the evaluator"
    };
    serde_json::json!({
        "ledger": 1,
        "ts_unix_s": ts_unix_s,
        "spec_file": spec_file,
        "spec_fnv64": fnv64_hex(spec_text.as_bytes()),
        "entry": entry,
        "windows": windows,
        "signals": signals,
        "cells_written": cells_written,
        "cells": cells,
        "walks": walks,
        "distinct_result_vectors": distinct_result_vectors,
        "distinct_result_vectors_note": note,
        "columns_used": by_family,
        "columns_used_by_family": counts,
        "columns_used_total": used.len(),
        "unchecked_columns_used": unchecked.len(),
        "unchecked_column_names": unchecked,
        "imported_columns_used": imported,
        "imported_columns_without_asof_used": no_asof,
    })
}

/// Where a run's ledger line goes: the file named by `P42_XLEDGER` (one file for many runs) or, by default, `ledger.jsonl` beside the run output — the trial counter is not optional.
pub fn ledger_path(out: &Path, env: Option<std::ffi::OsString>) -> PathBuf {
    env.filter(|p| !p.is_empty())
        .map_or_else(|| out.join("ledger.jsonl"), PathBuf::from)
}

/// Append one ledger line (compact JSON) to `path`.
pub fn append_ledger(path: &Path, line: &serde_json::Value) -> Result<()> {
    use std::io::Write as _;
    if let Some(p) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(p)?;
    }
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .with_context(|| path.display().to_string())?;
    writeln!(f, "{line}")?;
    Ok(())
}
