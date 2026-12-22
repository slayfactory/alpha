//! TK-1108 part C: the rule columns of a table (`xcols.json` + `xcols.bin`, section «Rule columns» of `kb/task/TK-1108/format.md`).
//!
//! Per signal of a table (rows in `Table::sigs` order, keyed `(sym, sig_ms)`) the producer reads the coin's raw ticks from the tick store and computes
//! * **value columns** (`i32`, fixed point by `scale`, `i32::MIN` = unknown, `i32::MAX` = «never within the scan» for the age columns): the first closed bar against ATR(14)
//!   (ST-C1), the pre-entry references of the tape rules, the age of the first print below `L` / 10 bps our way;
//! * **fire columns**: `fire_ms` (`i64` engine ms of the first moment the rule fires after the entry, `i64::MAX` = never) with its **exit fill** — the first tick of the raw tape on the
//!   exit side with `ms ≥ fire_ms + latx` (`fill_ms`, `fill_p`, the same rule as `table::walk_tape`'s exit fill; `fill_ms = i64::MAX`, `fill_p = 0` = none within the horizon). A rule of
//!   the grid is `value OP threshold` (mask) or a fire column (an exit time that competes with the position's own exit: the earlier wins, the fill is stored here, because the compressed
//!   tape of the table does not hold the tick at an arbitrary moment).
//!
//! TK-1112 part A: the columns are produced by registered families (`FAMILIES`, `Registry`: names, kinds, the look-ahead class `known_at`, the `checked` flag, one `compute` per family), the
//! reader merges the native file with imported parts by name (`plug.rs`: the engine's `--ftab` and `P42_XE` files, the value-column mask reader, the run ledger).
//!
//! Ports (the Python reference of every column is named in its note and in `tools/p42/tk1108/xcols_parity.py`): `tools/p42/tk1107/path_pass.py` (1D: bars, ages, the 1-s path, BTC minute
//! closes) and `tools/p42/tk1107/w2a_rules.py` (2A: ST-C1 `c1_bars`, ST-A5 `a5_absorb` / `a5_dies`, ST-C2 `bounce_fire_ms`). The short side only (the K0N tables); a long table is refused.
//!
//! No look-ahead: a fire column reads ticks at or before its `fire_ms` (the exit fill reads the tape after it, as the exit order does); history before the signal is used only where the Python
//! rule uses it (ATR / flow references over the whole minutes / bars before the entry bar, the BTC low since the last whole minute before the entry minute). The scan runs 24 h after the entry
//! (the 1D horizon), `i64::MAX` after it. Prices are integers (×1e8); `f64` only where the Python reference uses it (notional sums, ratios).

use super::table::{Sig, Table};
use crate::breakout::rowcache;
use crate::breakout::store;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

#[cfg(test)]
#[path = "xcols_tests.rs"]
mod tests;

pub const FORMAT: &str = "xcols v1";
const DAY: i64 = 86_400_000;
const HOUR: i64 = 3_600_000;
const MIN: i64 = 60_000;
/// The isolation line of the TK-1107 passes (11.12.2026 00:00 UTC): a day at or after it is never opened.
pub const ISO_LAST_MS: i64 = 20_798 * DAY;
/// Scan of every rule after the entry (the 1D horizon); the pre-entry read and the post-entry read of the span (`path_pass.py` PRE_MS / POST_MS).
pub const SCAN_MS: i64 = 24 * HOUR;
const PRE_MS: i64 = 24 * HOUR;
const POST_MS: i64 = 25 * HOUR;
/// Whole bars read before the bar of the entry (ATR(14) needs 14 + the previous close).
const PRE_BARS: i64 = 15;
const BTC_POST_MIN: i64 = 1440;
const NEVER_I32: i32 = i32::MAX;
const UNK: i32 = i32::MIN;

const AGES_S: [i64; 4] = [30, 60, 300, 1800];
const STUCK_S: [i64; 5] = [30, 60, 120, 300, 600];
const TIMERS_S: [i64; 8] = [30, 60, 120, 300, 530, 900, 1800, 3600];
const BTC_D: [i64; 3] = [0, 30, 60];
const BTC_X: [i64; 4] = [5, 10, 20, 30];
const ABS_A: [i64; 3] = [2, 3, 5];
/// Tolerance of the absorption rule: (label, 1-bp scale of the window's first low, share of the coin's 1-min ATR).
const ABS_TOL: [(&str, f64, f64); 3] = [
    ("t1bp", 1.0, 0.0),
    ("t0.1atr", 0.0, 0.1),
    ("t0.25atr", 0.0, 0.25),
];
const ZS: [Option<i64>; 4] = [None, Some(0), Some(50), Some(100)];
const DIE_W: [i64; 2] = [30, 60];
const DIE_R: [i64; 3] = [3, 5, 10];
const BURST_A: [i64; 3] = [2, 3, 5];
const BURST_W: [i64; 2] = [30, 60];
const BARS: [(i64, &str); 3] = [(300, "5m"), (1800, "30m"), (3600, "1h")];

fn zlab(z: Option<i64>) -> String {
    z.map_or("none".to_string(), |v| v.to_string())
}

// ───────────────────────────── the file format ─────────────────────────────

/// When the value of a column is known — its look-ahead class (F7 of `docs/research/reviews/tk1108-turbo-critic-plugin-2026-12-15.md`). A mask on a value column (an entry filter, the engine's
/// `fa fo fv`) may read only a `Signal` column; an `Entry` or `Fire` column is known only after the signal and would be look-ahead there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KnownAt {
    /// At `sig_ms`: the data used ends before the signal.
    Signal,
    /// At the fill of lot 1 (after the signal by the entry latency), not at the signal.
    Entry,
    /// Only after the entry, at a later moment (the column's own fire moment, or its age).
    Fire,
}

impl KnownAt {
    pub fn name(self) -> &'static str {
        match self {
            KnownAt::Signal => "signal",
            KnownAt::Entry => "entry",
            KnownAt::Fire => "fire",
        }
    }

    pub fn parse(s: &str) -> Result<KnownAt> {
        match s.trim() {
            "signal" => Ok(KnownAt::Signal),
            "entry" => Ok(KnownAt::Entry),
            "fire" => Ok(KnownAt::Fire),
            o => bail!("known_at `{o}`: signal | entry | fire"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ColSpec {
    pub name: String,
    /// `i32` | `fire_ms` | `fill_ms` | `fill_p`.
    pub kind: String,
    pub scale: i64,
    pub note: String,
    /// The look-ahead class. Files written before TK-1112 have none: the reader takes it from the registry by name for the native columns; a column without one is refused as a mask.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub known_at: Option<KnownAt>,
    /// The column was compared with the engine's own input trade by trade (`CHECKED_AGAINST_ENGINE`); an imported column is never `checked` before the part C gate.
    #[serde(default)]
    pub checked: bool,
}

impl ColSpec {
    fn width(&self) -> usize {
        if self.kind == "i32" {
            4
        } else {
            8
        }
    }
}

/// Where the columns of an imported part came from (`plug.rs`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SourceInfo {
    /// `ftab` (engine `--ftab` CSV) | `xe` (engine `P42_XE` CSV).
    pub kind: String,
    pub file: String,
    /// FNV-1a 64 of the file's bytes, hex.
    pub file_fnv: String,
    pub file_rows: usize,
    /// File rows that matched a row of the table (a row is counted once per file row).
    pub rows_matched: usize,
    /// File rows of another coin or with a key the table does not have.
    pub rows_unmatched: usize,
    /// File rows whose key was already given (ftab: the later row wins as in the engine; xe: refused).
    pub rows_repeated: usize,
    /// Table rows with no row in the file (value unknown / never).
    pub table_rows_without_value: usize,
    /// `given`: the `asof_ms` column was read and checked against `known_at`; `absent`: the look-ahead claim is the importer's argument only.
    pub asof: String,
    /// Fire moments after the scan end (24 h after lot 1's entry): read as never, the native contract.
    pub beyond_scan: usize,
    /// Imported column, native column it was compared with, rows equal, rows different.
    pub compared: Vec<(String, String, usize, usize)>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct XMeta {
    pub format: String,
    pub rows: usize,
    pub window: String,
    /// FNV-1a 64 of every row's `(sym name, sig_ms)` in order, hex: the reader checks it against the table.
    pub rows_key: String,
    pub row_bytes: usize,
    pub t0_epoch_ms: i64,
    pub latx_ms: i64,
    pub scan_ms: i64,
    pub tick_roots: Vec<String>,
    /// Signals without a lot (dropped): every column unknown / never.
    pub n_no_lot: usize,
    /// Signals whose entry / bar days are not readable in the store (value unknown).
    pub n_missing_days: usize,
    /// Signals whose reference minute ends after `sig` (the entry minute differs from the signal minute).
    pub n_ref_after_sig: usize,
    /// Signals whose first tick price at the entry differs from the table's lot `p0`.
    pub n_p0_differs: usize,
    /// Signals whose reference exit (the engine's run alone under the base exit config) is later than the scan end: their rules are `never` after 24 h.
    pub n_lot_beyond_scan: usize,
    pub cols: Vec<ColSpec>,
    /// Set for an imported part (`xcols.<tag>.json`, `plug.rs`); `None` for the native file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<SourceInfo>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fire {
    pub ms: i64,
    pub fill_ms: i64,
    pub fill_p: i64,
}

pub const NEVER: Fire = Fire {
    ms: i64::MAX,
    fill_ms: i64::MAX,
    fill_p: 0,
};

/// One signal's output: value columns then fire columns, in the order of `value_specs()` / `fire_names()`.
#[derive(Clone, Debug, Default)]
pub struct RowOut {
    pub v: Vec<i32>,
    pub f: Vec<Fire>,
}

// ───────────────────────────── the column registry (TK-1112 part A) ─────────────────────────────
//
// A plug is a per-signal column computed once, before the evaluation; the hot path of the evaluator only reads arrays by row index. A native family is `defs` (the names, the kind, the
// look-ahead class, the note) and `compute` (one signal → its columns); both sit in `FAMILIES`. The file order is the registry order — the value columns of the families in order, then the fire
// columns of the families in order, each followed by its two fill columns — so a column is bound by its name and its family's slice, never by a position counted in two places.

/// The 14 fire columns compared with the engine's external exit `xx` trade by trade (TK-1108 rule parity: K0N, 16 windows, 224 cell-windows, 11 200 engine trades; the list is
/// `/data/tk1108/rule_cols.txt` on srv: one or two of each of the 15 families). The other fire columns are sweepable but were never compared with the engine (F6).
pub const CHECKED_AGAINST_ENGINE: [&str; 14] = [
    "bc5m_ms",
    "bc30m_ms",
    "bc1h_ms",
    "nobelowL_60s",
    "nofav10_60s",
    "underwater_60s",
    "btc_bounce_D0_X10",
    "absorb_a3_t1bp_Znone",
    "absorb_a2_t0.1atr_Z0",
    "dies_W30_r5_Znone_U15",
    "burst_a2_W30",
    "stuck_60s",
    "timer_sig_60s",
    "timer_ent_60s",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColKind {
    /// `i32`, fixed point `value = i / scale`, `i32::MIN` = unknown.
    Value { scale: i64 },
    /// A moment (epoch ms after the grid start) with its exit fill; `i64::MAX` = never.
    Fire,
}

/// One column of a family: its name (the value of the spec key that uses it), kind, look-ahead class and note.
#[derive(Clone, Debug)]
pub struct ColDef {
    pub name: String,
    pub kind: ColKind,
    pub known_at: KnownAt,
    pub checked: bool,
    pub note: &'static str,
}

impl ColDef {
    pub fn value(
        name: impl Into<String>,
        scale: i64,
        known_at: KnownAt,
        note: &'static str,
    ) -> ColDef {
        let name = name.into();
        ColDef {
            checked: CHECKED_AGAINST_ENGINE.contains(&name.as_str()),
            name,
            kind: ColKind::Value { scale },
            known_at,
            note,
        }
    }

    /// A fire column: known at its own moment.
    pub fn fire(name: impl Into<String>, note: &'static str) -> ColDef {
        let name = name.into();
        ColDef {
            checked: CHECKED_AGAINST_ENGINE.contains(&name.as_str()),
            name,
            kind: ColKind::Fire,
            known_at: KnownAt::Fire,
            note,
        }
    }
}

/// The output slices of one family for one signal, sized by its `defs()`: values in `defs` order, fire moments (the framework adds the exit fill) in `defs` order. Written with `put_v` / `put_f`;
/// the framework asserts after the family that every declared column was written once, so a column added in `defs` and not in `compute` (or the other way) stops the run instead of shifting the later columns.
pub struct FamOut<'a> {
    v: &'a mut [i32],
    f: &'a mut [Option<i64>],
    nv: usize,
    nf: usize,
    /// The producer's counters (`n_missing_days`, `n_ref_after_sig`, `n_p0_differs`).
    pub notes: &'a mut SigNotes,
}

impl FamOut<'_> {
    #[inline]
    pub fn put_v(&mut self, x: i32) {
        self.v[self.nv] = x;
        self.nv += 1;
    }

    #[inline]
    pub fn put_f(&mut self, moment: Option<i64>) {
        self.f[self.nf] = moment;
        self.nf += 1;
    }
}

/// A family of columns: one function plus one registry line.
#[derive(Clone, Copy)]
pub struct Family {
    pub name: &'static str,
    pub defs: fn() -> Vec<ColDef>,
    pub compute: fn(&SigCtx, &mut Scratch, &mut FamOut),
    /// The family reads the 1-s path of the entry-aligned bins and its window sums (`Scratch`); the framework builds them only when some registered family says so.
    pub needs_path: bool,
}

/// What the registry knows of a column name (the columns of the native file, the fill columns included).
#[derive(Clone, Copy, Debug)]
pub struct NativeInfo {
    pub family: &'static str,
    pub known_at: KnownAt,
    pub checked: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct FamSlot {
    v0: usize,
    nv: usize,
    f0: usize,
    nf: usize,
}

/// The families in file order, with the value and fire columns of each placed once.
#[derive(Default)]
pub struct Registry {
    fams: Vec<Family>,
    slots: Vec<FamSlot>,
    vdefs: Vec<ColDef>,
    fdefs: Vec<ColDef>,
    by_name: HashMap<String, NativeInfo>,
    path: bool,
}

impl Registry {
    /// Place the families; a repeated column name (or a name that collides with a fill column) is refused.
    pub fn new(fams: &[Family]) -> Result<Registry> {
        let mut r = Registry::default();
        for f in fams {
            if r.fams.iter().any(|g| g.name == f.name) {
                bail!("column family `{}` is registered twice", f.name);
            }
            let (v0, f0) = (r.vdefs.len(), r.fdefs.len());
            for d in (f.defs)() {
                if d.name.ends_with(".fill_ms") || d.name.ends_with(".fill_p") {
                    bail!("column `{}` of family `{}`: the suffixes `.fill_ms` / `.fill_p` are the fill columns of a fire column", d.name, f.name);
                }
                let info = NativeInfo {
                    family: f.name,
                    known_at: d.known_at,
                    checked: d.checked,
                };
                if let Some(old) = r.by_name.insert(d.name.clone(), info) {
                    bail!(
                        "column `{}` of family `{}` is already a column of family `{}`",
                        d.name,
                        f.name,
                        old.family
                    );
                }
                if d.kind == ColKind::Fire {
                    for sfx in [".fill_ms", ".fill_p"] {
                        r.by_name.insert(format!("{}{sfx}", d.name), info);
                    }
                    r.fdefs.push(d);
                } else {
                    r.vdefs.push(d);
                }
            }
            r.slots.push(FamSlot {
                v0,
                nv: r.vdefs.len() - v0,
                f0,
                nf: r.fdefs.len() - f0,
            });
            r.path |= f.needs_path;
            r.fams.push(*f);
        }
        Ok(r)
    }

    pub fn value_defs(&self) -> &[ColDef] {
        &self.vdefs
    }

    pub fn fire_defs(&self) -> &[ColDef] {
        &self.fdefs
    }

    /// Family, look-ahead class and `checked` of a column of the registry by name (a fire column's fill columns carry the fire column's).
    pub fn info(&self, name: &str) -> Option<NativeInfo> {
        self.by_name.get(name).copied()
    }

    pub fn family_names(&self) -> Vec<&'static str> {
        self.fams.iter().map(|f| f.name).collect()
    }

    /// All columns in file order: the value columns, then every fire column with its two fill columns.
    pub fn specs(&self) -> Vec<ColSpec> {
        let mut c = Vec::with_capacity(self.vdefs.len() + 3 * self.fdefs.len());
        for d in &self.vdefs {
            let ColKind::Value { scale } = d.kind else {
                continue;
            };
            c.push(ColSpec {
                name: d.name.clone(),
                kind: "i32".into(),
                scale,
                note: d.note.into(),
                known_at: Some(d.known_at),
                checked: d.checked,
            });
        }
        for d in &self.fdefs {
            let mut push = |name: String, kind: &str, note: &str| {
                c.push(ColSpec {
                    name,
                    kind: kind.into(),
                    scale: 1,
                    note: note.into(),
                    known_at: Some(KnownAt::Fire),
                    checked: d.checked,
                });
            };
            push(d.name.clone(), "fire_ms", d.note);
            push(
                format!("{}.fill_ms", d.name),
                "fill_ms",
                "engine ms of the first exit-side tick at or after fire_ms + latx (i64::MAX = none within the horizon)",
            );
            push(
                format!("{}.fill_p", d.name),
                "fill_p",
                "frame price e8 of that tick (0 = none)",
            );
        }
        c
    }
}

/// The native families, in file order (the order of the old `compute`: values refs, bars, ages; fires bars, ages, BTC bounce, absorption, dies, burst, stuck, timers).
pub const FAMILIES: &[Family] = &[
    Family {
        name: "refs",
        defs: refs_defs,
        compute: refs_compute,
        needs_path: false,
    },
    Family {
        name: "bars",
        defs: bars_defs,
        compute: bars_compute,
        needs_path: false,
    },
    Family {
        name: "ages",
        defs: ages_defs,
        compute: ages_compute,
        needs_path: false,
    },
    Family {
        name: "btc_bounce",
        defs: btc_defs,
        compute: btc_compute,
        needs_path: false,
    },
    Family {
        name: "absorb",
        defs: absorb_defs,
        compute: absorb_compute,
        needs_path: true,
    },
    Family {
        name: "dies",
        defs: dies_defs,
        compute: dies_compute,
        needs_path: true,
    },
    Family {
        name: "burst",
        defs: burst_defs,
        compute: burst_compute,
        needs_path: true,
    },
    Family {
        name: "stuck",
        defs: stuck_defs,
        compute: stuck_compute,
        needs_path: false,
    },
    Family {
        name: "timers",
        defs: timers_defs,
        compute: timers_compute,
        needs_path: false,
    },
];

/// The registry of the native families (built once; a failure to build it is a code error and stops at the first use).
pub fn native() -> &'static Registry {
    static R: OnceLock<Registry> = OnceLock::new();
    R.get_or_init(|| {
        let r = Registry::new(FAMILIES);
        assert!(r.is_ok(), "native column registry: {:?}", r.as_ref().err());
        r.unwrap_or_default()
    })
}

/// The value columns in file order.
pub fn value_specs() -> Vec<ColSpec> {
    native()
        .specs()
        .into_iter()
        .filter(|c| c.kind == "i32")
        .collect()
}

/// The fire columns (name, note) in file order; each is followed in the file by `<name>.fill_ms` and `<name>.fill_p`.
pub fn fire_names() -> Vec<(String, String)> {
    native()
        .fire_defs()
        .iter()
        .map(|d| (d.name.clone(), d.note.to_string()))
        .collect()
}

/// All columns in file order: the value columns, then every fire column with its two fill columns.
pub fn all_specs() -> Vec<ColSpec> {
    native().specs()
}

/// FNV-1a 64 over the rows' keys.
pub fn rows_key(sigs: &[Sig], syms: &[String]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |b: &[u8]| {
        for &x in b {
            h ^= u64::from(x);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for s in sigs {
        eat(syms
            .get(usize::from(s.sym))
            .map_or(&[][..], |n| n.as_bytes()));
        eat(&[0]);
        eat(&s.sig_ms.to_le_bytes());
    }
    format!("{h:016x}")
}

/// The stem of the native column files (`xcols.json` + `xcols.bin`); an imported part is `xcols.<tag>.json` + `xcols.<tag>.bin` (`plug.rs`).
pub const NATIVE_STEM: &str = "xcols";

/// A tag of an imported part: ASCII letters, digits, `_`, `-`.
pub fn valid_tag(t: &str) -> bool {
    !t.is_empty()
        && t.len() <= 48
        && t.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// The stems of the column files of a table directory: the native one first (when present), then the imported parts by name.
pub fn part_stems(dir: &Path) -> Result<Vec<String>> {
    let mut v = Vec::new();
    if dir.join(format!("{NATIVE_STEM}.json")).exists() {
        v.push(NATIVE_STEM.to_string());
    }
    let mut side = Vec::new();
    for e in fs::read_dir(dir).with_context(|| dir.display().to_string())? {
        let name = e?.file_name().to_string_lossy().into_owned();
        if let Some(tag) = name
            .strip_prefix("xcols.")
            .and_then(|s| s.strip_suffix(".json"))
        {
            if valid_tag(tag) {
                side.push(format!("xcols.{tag}"));
            }
        }
    }
    side.sort();
    v.extend(side);
    Ok(v)
}

/// One column file of a table: its stem and meta.
#[derive(Debug, Default)]
pub struct Part {
    pub stem: String,
    pub meta: XMeta,
}

/// A value column read: the `i32` values, `value = i / scale`, `i32::MIN` = unknown.
#[derive(Clone, Copy, Debug)]
pub struct ValCol<'a> {
    pub scale: i64,
    /// The look-ahead class in force (`Xcols::known_at`); `None` = unknown, refused as a mask.
    pub known_at: Option<KnownAt>,
    pub v: &'a [i32],
}

/// A read `xcols` directory: the columns of the native file and of every imported part, merged by name (a name in two files is an error).
#[derive(Debug, Default)]
pub struct Xcols {
    /// The meta of the first part (the native file when there is one).
    pub meta: XMeta,
    pub parts: Vec<Part>,
    /// Every column: the parts in order, each part's columns in file order.
    pub cols: Vec<ColSpec>,
    pub names: HashMap<String, usize>,
    part_of: Vec<usize>,
    i32s: Vec<Vec<i32>>,
    i64s: Vec<Vec<i64>>,
    slot: Vec<usize>,
}

/// A fire column with its exit fill.
#[derive(Clone, Copy, Debug)]
pub struct FireCol<'a> {
    pub ms: &'a [i64],
    pub fill_ms: &'a [i64],
    pub fill_p: &'a [i64],
}

impl Xcols {
    pub fn read(dir: &Path) -> Result<Xcols> {
        let stems = part_stems(dir)?;
        if stems.is_empty() {
            bail!(
                "{}: no xcols.json (run `alpha breakout xcols`) and no imported part xcols.<tag>.json",
                dir.display()
            );
        }
        let mut x = Xcols::default();
        for stem in &stems {
            x.add_part(dir, stem)?;
        }
        Ok(x)
    }

    fn add_part(&mut self, dir: &Path, stem: &str) -> Result<()> {
        let pi = self.parts.len();
        let jp = dir.join(format!("{stem}.json"));
        let mut meta: XMeta =
            serde_json::from_slice(&fs::read(&jp).with_context(|| jp.display().to_string())?)?;
        if meta.format != FORMAT {
            bail!(
                "{}: xcols format {:?}, expected {FORMAT}",
                jp.display(),
                meta.format
            );
        }
        if pi > 0 && meta.rows != self.meta.rows {
            bail!(
                "{}: {stem} has {} rows, {} has {}",
                dir.display(),
                meta.rows,
                self.parts[0].stem,
                self.meta.rows
            );
        }
        let bp = dir.join(format!("{stem}.bin"));
        let b = fs::read(&bp).with_context(|| bp.display().to_string())?;
        let rb: usize = meta.cols.iter().map(ColSpec::width).sum();
        if rb != meta.row_bytes || b.len() != meta.rows * rb {
            bail!(
                "{}: {stem}.bin {} bytes, rows {} x {rb}",
                dir.display(),
                b.len(),
                meta.rows
            );
        }
        // the native file of before TK-1112 has no look-ahead class and no `checked`: both come from the registry by name
        if stem == NATIVE_STEM {
            for c in &mut meta.cols {
                if let Some(i) = native().info(&c.name) {
                    if c.known_at.is_none() {
                        c.known_at = Some(i.known_at);
                    }
                    c.checked |= i.checked;
                }
            }
        }
        let base = self.cols.len();
        for (k, c) in meta.cols.iter().enumerate() {
            if let Some(&j) = self.names.get(&c.name) {
                bail!(
                    "{}: column `{}` is in {stem} and in {}",
                    dir.display(),
                    c.name,
                    self.parts[self.part_of[j]].stem
                );
            }
            self.names.insert(c.name.clone(), base + k);
            self.part_of.push(pi);
            if c.kind == "i32" {
                self.slot.push(self.i32s.len());
                self.i32s.push(Vec::with_capacity(meta.rows));
            } else {
                self.slot.push(self.i64s.len());
                self.i64s.push(Vec::with_capacity(meta.rows));
            }
        }
        let mut o = 0usize;
        for _ in 0..meta.rows {
            for (k, c) in meta.cols.iter().enumerate() {
                let s = self.slot[base + k];
                if c.kind == "i32" {
                    self.i32s[s].push(i32::from_le_bytes(b[o..o + 4].try_into()?));
                    o += 4;
                } else {
                    self.i64s[s].push(i64::from_le_bytes(b[o..o + 8].try_into()?));
                    o += 8;
                }
            }
        }
        self.cols.extend(meta.cols.iter().cloned());
        if pi == 0 {
            self.meta = meta.clone();
        }
        self.parts.push(Part {
            stem: stem.to_string(),
            meta,
        });
        Ok(())
    }

    /// The rows must be the table's rows in the table's order, in every part.
    pub fn check_rows(&self, sigs: &[Sig], syms: &[String]) -> Result<()> {
        let key = rows_key(sigs, syms);
        for p in &self.parts {
            if p.meta.rows != sigs.len() || p.meta.rows_key != key {
                bail!(
                    "{} of window {:?}: rows {} / key {} do not match the table (rows {} / key {})",
                    p.stem,
                    p.meta.window,
                    p.meta.rows,
                    p.meta.rows_key,
                    sigs.len(),
                    key
                );
            }
        }
        Ok(())
    }

    pub fn col_i32(&self, name: &str) -> Option<&[i32]> {
        let i = *self.names.get(name)?;
        (self.cols[i].kind == "i32").then(|| &self.i32s[self.slot[i]][..])
    }

    pub fn col_i64(&self, name: &str) -> Option<&[i64]> {
        let i = *self.names.get(name)?;
        (self.cols[i].kind != "i32").then(|| &self.i64s[self.slot[i]][..])
    }

    /// `name` (a fire column) with its fill columns, bound by name (`<name>.fill_ms`, `<name>.fill_p`), not by the place after it.
    pub fn fire(&self, name: &str) -> Option<FireCol<'_>> {
        let i = *self.names.get(name)?;
        if self.cols[i].kind != "fire_ms" {
            return None;
        }
        let fm = *self.names.get(&format!("{name}.fill_ms"))?;
        let fp = *self.names.get(&format!("{name}.fill_p"))?;
        if self.cols[fm].kind != "fill_ms" || self.cols[fp].kind != "fill_p" {
            return None;
        }
        Some(FireCol {
            ms: &self.i64s[self.slot[i]],
            fill_ms: &self.i64s[self.slot[fm]],
            fill_p: &self.i64s[self.slot[fp]],
        })
    }

    /// Names of the fire columns, the parts in order, each part in file order.
    pub fn fire_cols(&self) -> Vec<&str> {
        self.cols
            .iter()
            .filter(|c| c.kind == "fire_ms")
            .map(|c| c.name.as_str())
            .collect()
    }

    /// Names of the value columns, the parts in order, each part in file order.
    pub fn value_cols(&self) -> Vec<&str> {
        self.cols
            .iter()
            .filter(|c| c.kind == "i32")
            .map(|c| c.name.as_str())
            .collect()
    }

    /// The look-ahead class of a column in force. The two references of the tape rules are `Signal` columns only while the native file counts no signal whose reference minute ends after
    /// `sig` (`n_ref_after_sig = 0`, F7); otherwise they are `Entry`.
    pub fn known_at(&self, name: &str) -> Option<KnownAt> {
        let i = *self.names.get(name)?;
        let k = self.cols[i].known_at?;
        let native_part = self.parts[self.part_of[i]].stem == NATIVE_STEM;
        let refs = native()
            .info(name)
            .is_some_and(|n| n.family == "refs" && n.known_at == KnownAt::Signal);
        Some(
            if k == KnownAt::Signal
                && native_part
                && refs
                && self.parts[self.part_of[i]].meta.n_ref_after_sig > 0
            {
                KnownAt::Entry
            } else {
                k
            },
        )
    }

    /// A value column with its scale and look-ahead class.
    pub fn value(&self, name: &str) -> Option<ValCol<'_>> {
        let i = *self.names.get(name)?;
        let v = self.col_i32(name)?;
        Some(ValCol {
            scale: self.cols[i].scale,
            known_at: self.known_at(name),
            v,
        })
    }

    /// The column's `checked` flag (compared with the engine) and its origin: the family of the native registry, or `import:<tag>` of an imported part.
    pub fn origin(&self, name: &str) -> Option<(String, bool)> {
        let i = *self.names.get(name)?;
        let stem = &self.parts[self.part_of[i]].stem;
        let fam = if stem == NATIVE_STEM {
            native()
                .info(name)
                .map_or("native?".to_string(), |n| n.family.to_string())
        } else {
            format!("import:{}", stem.strip_prefix("xcols.").unwrap_or(stem))
        };
        Some((fam, self.cols[i].checked))
    }

    /// Differences between the native file's columns and the registry's (name, kind, scale in file order): empty when the file is what the registry would write.
    pub fn registry_diff(&self) -> Vec<String> {
        let Some(p) = self.parts.first().filter(|p| p.stem == NATIVE_STEM) else {
            return Vec::new();
        };
        let want = all_specs();
        let mut d = Vec::new();
        if p.meta.cols.len() != want.len() {
            d.push(format!(
                "the file has {} columns, the registry {}",
                p.meta.cols.len(),
                want.len()
            ));
        }
        for (i, (a, b)) in p.meta.cols.iter().zip(&want).enumerate() {
            if a.name != b.name || a.kind != b.kind || a.scale != b.scale {
                d.push(format!(
                    "column {i}: file `{}` {} x{}, registry `{}` {} x{}",
                    a.name, a.kind, a.scale, b.name, b.kind, b.scale
                ));
                if d.len() >= 6 {
                    break;
                }
            }
        }
        d
    }
}

/// Write `xcols.json` + `xcols.bin` (rows of the table in order).
pub fn write(dir: &Path, meta: &XMeta, rows: &[RowOut]) -> Result<()> {
    write_part(dir, NATIVE_STEM, meta, rows)
}

/// Write `<stem>.json` + `<stem>.bin` (the native file or an imported part).
pub fn write_part(dir: &Path, stem: &str, meta: &XMeta, rows: &[RowOut]) -> Result<()> {
    fs::create_dir_all(dir)?;
    let nv = meta.cols.iter().filter(|c| c.kind == "i32").count();
    let mut b: Vec<u8> = Vec::with_capacity(rows.len() * meta.row_bytes);
    for r in rows {
        if r.v.len() != nv || r.f.len() * 3 + nv != meta.cols.len() {
            bail!(
                "xcols write: row shape {} + {} does not match {} columns",
                r.v.len(),
                r.f.len(),
                meta.cols.len()
            );
        }
        for v in &r.v {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for f in &r.f {
            b.extend_from_slice(&f.ms.to_le_bytes());
            b.extend_from_slice(&f.fill_ms.to_le_bytes());
            b.extend_from_slice(&f.fill_p.to_le_bytes());
        }
    }
    let tmp = dir.join(format!("{stem}.bin.tmp"));
    fs::write(&tmp, &b)?;
    fs::rename(&tmp, dir.join(format!("{stem}.bin")))?;
    fs::write(
        dir.join(format!("{stem}.json")),
        serde_json::to_vec_pretty(meta)?,
    )?;
    Ok(())
}

// ───────────────────────────── the tick store (read without the zip check, as the 1D reader) ─────────────────────────────

const HEAD_LEN: usize = 96;
const POW10: [f64; 19] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
    1e17, 1e18,
];

/// A day of one coin: epoch ms, price e8, notional (price × quantity, `f64` as `ev_tape.read_day_file`), `is_buyer_maker`.
pub struct Day {
    pub t: Vec<i64>,
    pub p: Vec<i64>,
    pub v: Vec<f64>,
    pub bm: Vec<bool>,
}

/// One `.tk` file → a day (`None`: not v2, flagged, bad block — as `ev_tape.read_day_file`).
pub fn read_day_file(path: &Path, day: i64) -> Option<Day> {
    let b = fs::read(path).ok()?;
    if b.len() < HEAD_LEN || &b[0..4] != b"TK42" {
        return None;
    }
    let u32_at = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    let mut a8 = [0u8; 8];
    a8.copy_from_slice(&b[80..88]);
    let step = u64::from_le_bytes(a8);
    if u32_at(4) != store::STORE_VERSION {
        return None;
    }
    let n = u32_at(28) as usize;
    let (raw_a, comp_a, flags, qty_dec) = (
        u32_at(64) as usize,
        u32_at(68) as usize,
        u32_at(72),
        u32_at(76) as usize,
    );
    let (raw_q, comp_q) = (u32_at(88) as usize, u32_at(92) as usize);
    if flags & (store::F_PX_INEXACT | store::F_QTY_BAD | store::F_QTY_F64) != 0
        || qty_dec > 18
        || b.len() != HEAD_LEN + comp_a + comp_q
    {
        return None;
    }
    let raw = zstd::bulk::decompress(&b[HEAD_LEN..HEAD_LEN + comp_a], raw_a).ok()?;
    if raw.len() != raw_a {
        return None;
    }
    let ticks = store::decode(&raw, n)?;
    let qraw = zstd::bulk::decompress(&b[HEAD_LEN + comp_a..], raw_q).ok()?;
    if qraw.len() != raw_q {
        return None;
    }
    let (mut i, mut d) = (
        0usize,
        Day {
            t: Vec::with_capacity(n),
            p: Vec::with_capacity(n),
            v: Vec::with_capacity(n),
            bm: Vec::with_capacity(n),
        },
    );
    for tk in &ticks {
        let q = store::get(&qraw, &mut i)?.checked_mul(step)?;
        let px = tk.px;
        d.t.push(day * DAY + i64::from(tk.off()));
        d.p.push(px);
        d.v.push(px as f64 / 1e8 * (q as f64 / POW10[qty_dec]));
        d.bm.push(tk.bm());
    }
    (i == qraw.len()).then_some(d)
}

/// The reused buffers of `read_day_into` (one per reader): the file, the two decompressed streams and the zstd context.
#[derive(Default)]
pub struct DayBuf {
    file: Vec<u8>,
    raw: Vec<u8>,
    qraw: Vec<u8>,
    zstd: Option<zstd::bulk::Decompressor<'static>>,
}

/// `zstd::bulk::decompress(src, len)` into a reused buffer, refusing any other length (as `read_day_file` does).
fn unzstd(
    z: &mut zstd::bulk::Decompressor<'static>,
    src: &[u8],
    len: usize,
    out: &mut Vec<u8>,
) -> Option<()> {
    out.clear();
    out.reserve(len);
    z.decompress_to_buffer(src, out).ok()?;
    (out.len() == len).then_some(())
}

/// The second reader of a `.tk` file, for the walkers' tape (TK-1125): `read_day_file` without the `Vec<Tick>` in between, into the vectors of `out` that the caller reuses across days. The same files are refused
/// (`None`: `out` then holds nothing to read) and the same `t`, `p`, `bm` come out; `v` is computed only with `want_v` (else it stays empty), the quantity stream is walked and checked either way.
pub fn read_day_into(
    path: &Path,
    day: i64,
    want_v: bool,
    buf: &mut DayBuf,
    out: &mut Day,
) -> Option<()> {
    let DayBuf {
        file,
        raw,
        qraw,
        zstd: z,
    } = buf;
    file.clear();
    fs::File::open(path).ok()?.read_to_end(file).ok()?;
    let b: &[u8] = file;
    if b.len() < HEAD_LEN || &b[0..4] != b"TK42" {
        return None;
    }
    let u32_at = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    let mut a8 = [0u8; 8];
    a8.copy_from_slice(&b[80..88]);
    let step = u64::from_le_bytes(a8);
    if u32_at(4) != store::STORE_VERSION {
        return None;
    }
    let n = u32_at(28) as usize;
    let (raw_a, comp_a, flags, qty_dec) = (
        u32_at(64) as usize,
        u32_at(68) as usize,
        u32_at(72),
        u32_at(76) as usize,
    );
    let (raw_q, comp_q) = (u32_at(88) as usize, u32_at(92) as usize);
    if flags & (store::F_PX_INEXACT | store::F_QTY_BAD | store::F_QTY_F64) != 0
        || qty_dec > 18
        || b.len() != HEAD_LEN + comp_a + comp_q
    {
        return None;
    }
    let z = match z {
        Some(z) => z,
        None => z.insert(zstd::bulk::Decompressor::new().ok()?),
    };
    unzstd(z, &b[HEAD_LEN..HEAD_LEN + comp_a], raw_a, raw)?;
    // the price stream (`store::decode`), straight into `t`, `p` and `bm`
    let mut px = i64::from_le_bytes(raw.get(0..8)?.try_into().ok()?);
    let g = i64::try_from(u64::from_le_bytes(raw.get(8..16)?.try_into().ok()?)).ok()?;
    // a print takes at least two bytes: a corrupted count reserves no more than the stream could hold
    let cap = n.min(raw.len() / 2);
    out.t.clear();
    out.p.clear();
    out.v.clear();
    out.bm.clear();
    out.t.reserve(cap);
    out.p.reserve(cap);
    out.bm.reserve(cap);
    let (mut off, mut i) = (0u64, 16usize);
    for _ in 0..n {
        let zz = store::get(raw, &mut i)?;
        px = px.wrapping_add(((zz >> 1) as i64 ^ -((zz & 1) as i64)).wrapping_mul(g));
        let w = store::get(raw, &mut i)?;
        off += w >> 1;
        if off >= DAY as u64 {
            return None;
        }
        out.t.push(day * DAY + off as i64);
        out.p.push(px);
        out.bm.push(w & 1 == 1);
    }
    if i != raw.len() {
        return None;
    }
    unzstd(z, &b[HEAD_LEN + comp_a..], raw_q, qraw)?;
    let mut i = 0usize;
    if want_v {
        out.v.reserve(cap);
        for &px in &out.p {
            let q = store::get(qraw, &mut i)?.checked_mul(step)?;
            out.v.push(px as f64 / 1e8 * (q as f64 / POW10[qty_dec]));
        }
    } else {
        for _ in 0..n {
            store::get(qraw, &mut i)?.checked_mul(step)?;
        }
    }
    (i == qraw.len()).then_some(())
}

/// `YYYY-MM-DD` of an epoch day.
pub fn date_of_day(d: i64) -> String {
    let z = d + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dd = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{m:02}-{dd:02}", if m <= 2 { y + 1 } else { y })
}

/// Days of one thread: the roots in order (the first file that reads wins, as `ev_tape.Store`), a small LRU.
pub struct Cache<'a> {
    roots: &'a [PathBuf],
    slots: Vec<(String, i64, Option<Arc<Day>>)>,
    cap: usize,
}

impl<'a> Cache<'a> {
    pub fn new(roots: &'a [PathBuf], cap: usize) -> Cache<'a> {
        Cache {
            roots,
            slots: Vec::new(),
            cap,
        }
    }

    pub fn day(&mut self, sym: &str, d: i64) -> Option<Arc<Day>> {
        if d * DAY >= ISO_LAST_MS {
            return None;
        }
        if let Some(i) = self.slots.iter().position(|s| s.1 == d && s.0 == sym) {
            let e = self.slots.remove(i);
            let r = e.2.clone();
            self.slots.push(e);
            return r;
        }
        let date = date_of_day(d);
        let mut got = None;
        for root in self.roots {
            let p = root.join(sym).join(format!("{sym}-{date}.tk"));
            if p.exists() {
                if let Some(x) = read_day_file(&p, d) {
                    got = Some(Arc::new(x));
                    break;
                }
            }
        }
        self.slots.push((sym.to_string(), d, got.clone()));
        while self.slots.len() > self.cap {
            self.slots.remove(0);
        }
        got
    }
}

/// The ticks of one coin over `[a, b)` (b clipped to the isolation line) and which days were readable (`ev_tape.Store.span`).
#[derive(Default)]
pub struct Span {
    pub t: Vec<i64>,
    pub p: Vec<i64>,
    pub v: Vec<f64>,
    pub bm: Vec<bool>,
    pub ok: Vec<(i64, bool)>,
}

impl Span {
    pub fn fetch(&mut self, c: &mut Cache, sym: &str, a: i64, b: i64) {
        self.t.clear();
        self.p.clear();
        self.v.clear();
        self.bm.clear();
        self.ok.clear();
        let b = b.min(ISO_LAST_MS);
        if b <= a {
            return;
        }
        for d in a.div_euclid(DAY)..=(b - 1).div_euclid(DAY) {
            let day = c.day(sym, d);
            self.ok.push((d, day.is_some()));
            if let Some(x) = day {
                let i0 = x.t.partition_point(|&t| t < a);
                let i1 = x.t.partition_point(|&t| t < b);
                self.t.extend_from_slice(&x.t[i0..i1]);
                self.p.extend_from_slice(&x.p[i0..i1]);
                self.v.extend_from_slice(&x.v[i0..i1]);
                self.bm.extend_from_slice(&x.bm[i0..i1]);
            }
        }
    }

    fn day_ok(&self, d: i64) -> bool {
        self.ok.iter().any(|&(x, g)| x == d && g)
    }
}

// ───────────────────────────── bars (`path_pass.agg`, `atr14`) ─────────────────────────────

struct Bars {
    h: Vec<i64>,
    l: Vec<i64>,
    c: Vec<i64>,
    sv: Vec<f64>,
}

/// Bars `[start + k·step, start + (k+1)·step)`, k < nb: high, low, close (an empty bar carries the last close, `carry0` before any), taker-sell notional (`flow_bm` = `is_buyer_maker`).
fn agg(sp: &Span, start: i64, step: i64, nb: usize, carry0: i64, flow_bm: bool) -> Bars {
    let mut o = Bars {
        h: Vec::with_capacity(nb),
        l: Vec::with_capacity(nb),
        c: Vec::with_capacity(nb),
        sv: Vec::with_capacity(nb),
    };
    let n = sp.t.len();
    let mut j = sp.t.partition_point(|&t| t < start);
    let mut carry = carry0;
    for k in 0..nb {
        let end = start + (k as i64 + 1) * step;
        let s = j;
        while j < n && sp.t[j] < end {
            j += 1;
        }
        if j > s {
            let (mut h, mut l, mut sv) = (i64::MIN, i64::MAX, 0.0f64);
            for q in s..j {
                let p = sp.p[q];
                h = h.max(p);
                l = l.min(p);
                if sp.bm[q] == flow_bm {
                    sv += sp.v[q];
                }
            }
            carry = sp.p[j - 1];
            o.h.push(h);
            o.l.push(l);
            o.c.push(carry);
            o.sv.push(f64::from(sv as f32));
        } else {
            o.h.push(carry);
            o.l.push(carry);
            o.c.push(carry);
            o.sv.push(0.0);
        }
    }
    o
}

/// TK-1116: the producer's own `agg` bars as plain vectors (high, low, close, taker-sell flow as the f32-rounded f64), for the cube's equality checks (`P42_CUBE_VERIFY`, the unit tests).
pub(super) fn agg_planes(
    sp: &Span,
    start: i64,
    step: i64,
    nb: usize,
    carry0: i64,
) -> (Vec<i64>, Vec<i64>, Vec<i64>, Vec<f64>) {
    let b = agg(sp, start, step, nb, carry0, true);
    (b.h, b.l, b.c, b.sv)
}

/// `atr14(h, l, c, carry_c)[idx]` (idx ≥ 13): the mean true range of the 14 bars ending at `idx`.
fn atr_at(b: &Bars, carry_c: i64, idx: usize) -> f64 {
    let mut s = 0.0f64;
    for i in idx + 1 - 14..=idx {
        let pc = if i == 0 { carry_c } else { b.c[i - 1] };
        let tr = (b.h[i] - b.l[i])
            .max((b.h[i] - pc).abs())
            .max((b.l[i] - pc).abs());
        s += tr as f64;
    }
    s / 14.0
}

/// numpy's `np.sum` of a `float32` array of up to 128 values (pairwise, 8 accumulators).
pub fn np_sum_f32(a: &[f32]) -> f32 {
    let n = a.len();
    if n < 8 {
        let mut r = 0.0f32;
        for &x in a {
            r += x;
        }
        return r;
    }
    let mut r = [0.0f32; 8];
    r.copy_from_slice(&a[..8]);
    let mut i = 8;
    while i < n - n % 8 {
        for (j, rj) in r.iter_mut().enumerate() {
            *rj += a[i + j];
        }
        i += 8;
    }
    let mut res = ((r[0] + r[1]) + (r[2] + r[3])) + ((r[4] + r[5]) + (r[6] + r[7]));
    while i < n {
        res += a[i];
        i += 1;
    }
    res
}

fn scaled(x: f64, scale: f64) -> i32 {
    if !x.is_finite() {
        return UNK;
    }
    let v = (x * scale).round();
    if v >= f64::from(NEVER_I32) || v <= f64::from(UNK) {
        UNK
    } else {
        v as i32
    }
}

// ───────────────────────────── BTC minute closes ─────────────────────────────

/// BTCUSDT 1-min closes by epoch day (`path_pass.build_btc`): the readable days only; a minute of a missing day is 0.
#[derive(Default)]
pub struct BtcTab {
    pub days: HashMap<i64, Vec<i64>>,
}

impl BtcTab {
    fn close(&self, minute: i64) -> i64 {
        let d = minute.div_euclid(1440);
        self.days
            .get(&d)
            .map_or(0, |v| v[(minute - d * 1440) as usize])
    }
}

fn btc_day(c: &mut Cache, d: i64) -> Option<Vec<i64>> {
    let x = c.day("BTCUSDT", d)?;
    if x.t.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(1440);
    let (mut j, mut carry) = (0usize, x.p[0]);
    for k in 0..1440 {
        let end = d * DAY + (k + 1) * MIN;
        let s = j;
        while j < x.t.len() && x.t[j] < end {
            j += 1;
        }
        if j > s {
            carry = x.p[j - 1];
        }
        out.push(carry);
    }
    Some(out)
}

/// Port of `w2a_rules.bounce_fire_ms` without the life cap: the close ms of the first fire (`c[0]` = the close of the reference minute `ref_min`).
pub fn bounce_fire(c: &[i64], ref_min: i64, d: i64, x: i64) -> Option<i64> {
    if c.len() < 2 || c[0] <= 0 {
        return None;
    }
    let (mut m, mut lw, mut hb) = (c[0], c[0], c[0]);
    for (i, &ci) in c.iter().enumerate().skip(1) {
        if ci <= 0 {
            continue;
        }
        m = m.max(ci);
        if ci < lw {
            lw = ci;
            hb = m;
            continue;
        }
        if ci * 10_000 >= lw * (10_000 + x) && (hb - lw) * 10_000 >= hb * d {
            return Some((ref_min + i as i64 + 1) * MIN);
        }
    }
    None
}

// ───────────────────────────── one signal ─────────────────────────────

/// What the producer needs of a signal (epoch ms, real prices e8).
#[derive(Clone, Copy, Debug)]
pub struct SigIn {
    pub sig: i64,
    pub ent: i64,
    /// Broken level, real price (= −`Sig::lp` for a short).
    pub l8: i64,
    /// Fill price of lot 1, real (= −`Lot::e`).
    pub e8: i64,
    /// Lot 1 `p0` of the table, real.
    pub p0_tab: i64,
}

#[derive(Clone, Copy, Debug)]
pub struct Cfg {
    pub t0: i64,
    pub latx: i64,
    pub x_side: bool,
    pub horizon_ms: i64,
}

/// Sums over the windows of W bins of the 1-s path: `s[j]` = taker-sell flow of bins `j .. j + W`, `rmin[j]` = the lowest low of them.
#[derive(Default)]
struct Win {
    s: Vec<f64>,
    rmin: Vec<i64>,
}

/// Scratch buffers of one worker (the 1-s path and the window sums).
#[derive(Default)]
pub struct Scratch {
    last: Vec<i64>,
    hi: Vec<i64>,
    lo: Vec<i64>,
    c0: Vec<f64>,
    w30: Win,
    w60: Win,
    dq: std::collections::VecDeque<usize>,
    /// The fire moments of one signal before the exit fill is added (`compute_with`).
    mom: Vec<Option<i64>>,
}

impl Scratch {
    /// TK-1116: the 1-s path `build_path` wrote for the last signal of `compute`: `(last, hi, lo)` per bin (price e8) and `c0` (`c0[k]` = the f32-rounded taker-sell flow summed over the bins before k).
    pub(super) fn path(&self) -> (&[i64], &[i64], &[i64], &[f64]) {
        (&self.last, &self.hi, &self.lo, &self.c0)
    }
}

fn win_fill(
    win: &mut Win,
    c0: &[f64],
    lo: &[i64],
    w: usize,
    dq: &mut std::collections::VecDeque<usize>,
) {
    win.s.clear();
    win.rmin.clear();
    dq.clear();
    for i in 0..lo.len() {
        while let Some(&b) = dq.back() {
            if lo[b] >= lo[i] {
                dq.pop_back();
            } else {
                break;
            }
        }
        dq.push_back(i);
        if dq[0] + w <= i {
            dq.pop_front();
        }
        if i + 1 >= w {
            win.s.push(c0[i + 1] - c0[i + 1 - w]);
            win.rmin.push(lo[dq[0]]);
        }
    }
}

#[derive(Default, Debug)]
pub struct SigNotes {
    pub missing_days: bool,
    pub ref_after_sig: bool,
    pub p0_differs: bool,
}

struct Ctx<'a> {
    sp: &'a Span,
    cfg: &'a Cfg,
    si: &'a SigIn,
    /// First tick strictly after the entry.
    ie: usize,
}

impl Ctx<'_> {
    /// The exit fill of a fire at epoch ms `f`, as the engine's external exit (`xx`, TK-951) does it: the trigger is the first trade not earlier than `f` after the entry; the order arrives
    /// `latx` later; the fill is the first trade of the exit side (`bm == false` for a short) with `ms ≥ trigger + latx` — the trigger trade itself only when `latx = 0` and it is on the exit
    /// side — not after the horizon. (`f` at a trade's own moment gives the same fill as `ms ≥ f + latx`; between trades the engine's fill is later by the gap to the trigger trade.)
    fn fire(&self, f: Option<i64>) -> Fire {
        let Some(f) = f else { return NEVER };
        let sp = self.sp;
        let end = self.si.ent + self.cfg.horizon_ms;
        let jt = sp.t.partition_point(|&t| t < f).max(self.ie);
        let Some(&tt) = sp.t.get(jt) else {
            return Fire {
                ms: f - self.cfg.t0,
                fill_ms: i64::MAX,
                fill_p: 0,
            };
        };
        let want = tt + self.cfg.latx;
        let mut j = sp.t.partition_point(|&t| t < want).max(jt);
        while j < sp.t.len() && sp.t[j] <= end {
            if !self.cfg.x_side || !sp.bm[j] {
                return Fire {
                    ms: f - self.cfg.t0,
                    fill_ms: sp.t[j] - self.cfg.t0,
                    fill_p: -sp.p[j],
                };
            }
            j += 1;
        }
        Fire {
            ms: f - self.cfg.t0,
            fill_ms: i64::MAX,
            fill_p: 0,
        }
    }
}

/// What every family of one signal shares: the tape span, the signal, the references of the tape rules (the 15 whole minutes before the entry minute) and the cut points of the span. Built once per
/// signal by the framework (`compute_with`); a family only reads it.
pub struct SigCtx<'a> {
    pub sp: &'a Span,
    pub si: &'a SigIn,
    pub cfg: &'a Cfg,
    pub btc: &'a BtcTab,
    /// First tick strictly after the entry.
    pub ie: usize,
    /// First tick after `ent + SCAN_MS`.
    pub j24: usize,
    /// First print at or before the entry (the table's `p0` in the producer's frame).
    pub p0: i64,
    /// Entry minute (epoch minutes).
    pub m_ent: i64,
    /// End of the 1-s path: `ent + SCAN_MS` clipped to the isolation line.
    pub end24: i64,
    /// The days of the references are readable.
    pub pre_ok: bool,
    /// ATR(14) of the 1-min bars before the entry minute (price e8), NaN when not `pre_ok`.
    pub atr1: f64,
    /// Taker-sell notional of the 15 whole minutes before the entry minute / of the last of them (`f32` minute sums as the 1D npz), NaN when not `pre_ok`.
    pub u15: f64,
    pub u1: f64,
    /// Close of the last whole minute before the entry minute.
    pub c14: i64,
}

impl SigCtx<'_> {
    /// The price the first bar of a scan starts from: the last print before `start` (the first print of the span, or the fill, when there is none).
    pub fn carry_of(&self, start: i64) -> i64 {
        let t = &self.sp.t;
        let i0 = t.partition_point(|&x| x < start);
        if i0 > 0 {
            self.sp.p[i0 - 1]
        } else if !self.sp.p.is_empty() {
            self.sp.p[0]
        } else {
            self.si.e8
        }
    }
}

/// The shared part of one signal: the cut points and the references of the tape rules (`path_pass.py` PRE_MS: the 15 whole minutes before the entry minute).
fn prelude<'a>(
    sp: &'a Span,
    si: &'a SigIn,
    cfg: &'a Cfg,
    btc: &'a BtcTab,
    notes: &mut SigNotes,
) -> SigCtx<'a> {
    let (ent, e8) = (si.ent, si.e8);
    let t = &sp.t;
    let ie = t.partition_point(|&x| x <= ent);
    let p0 = if ie > 0 {
        sp.p[ie - 1]
    } else if ie < t.len() {
        sp.p[ie]
    } else {
        e8
    };
    notes.p0_differs = p0 != si.p0_tab;
    let end24 = (ent + SCAN_MS).min(ISO_LAST_MS);
    let j24 = ie + t[ie..].partition_point(|&x| x <= ent + SCAN_MS);
    let mut c = SigCtx {
        sp,
        si,
        cfg,
        btc,
        ie,
        j24,
        p0,
        m_ent: ent.div_euclid(MIN),
        end24,
        pre_ok: false,
        atr1: f64::NAN,
        u15: f64::NAN,
        u1: f64::NAN,
        c14: 0,
    };
    let start1 = (c.m_ent - PRE_BARS) * MIN;
    let carry1 = c.carry_of(start1);
    let b1 = agg(sp, start1, MIN, 15, carry1, true);
    c.pre_ok = (start1.div_euclid(DAY)..=(ent - 1).div_euclid(DAY)).all(|d| sp.day_ok(d));
    if c.pre_ok {
        let sv32: Vec<f32> = b1.sv.iter().map(|&x| x as f32).collect();
        c.atr1 = atr_at(&b1, carry1, 14);
        c.u15 = f64::from(np_sum_f32(&sv32));
        c.u1 = f64::from(sv32[14]);
        c.c14 = b1.c[14];
    }
    if start1 + 15 * MIN > si.sig {
        notes.ref_after_sig = true;
    }
    if !c.pre_ok {
        notes.missing_days = true;
    }
    c
}

/// The 1-s path of the entry-aligned bins (bin k = prints with age in (k s, k+1 s]) and the window sums of 30 and 60 bins, into the scratch.
fn build_path(c: &SigCtx, sc: &mut Scratch) {
    let (sp, ent) = (c.sp, c.si.ent);
    let t = &sp.t;
    let n = ((c.end24 - ent) / 1000).max(0) as usize;
    sc.last.clear();
    sc.hi.clear();
    sc.lo.clear();
    sc.c0.clear();
    sc.c0.push(0.0);
    let (mut j, mut carry, mut acc) = (c.ie, c.p0, 0.0f64);
    let nt = t.len();
    for k in 0..n {
        let end = ent + 1 + (k as i64 + 1) * 1000;
        let s = j;
        while j < nt && t[j] < end {
            j += 1;
        }
        let mut sv = 0.0f64;
        if j > s {
            let (mut h, mut l) = (i64::MIN, i64::MAX);
            for q in s..j {
                h = h.max(sp.p[q]);
                l = l.min(sp.p[q]);
                if sp.bm[q] {
                    sv += sp.v[q];
                }
            }
            carry = sp.p[j - 1];
            sc.hi.push(h);
            sc.lo.push(l);
        } else {
            sc.hi.push(carry);
            sc.lo.push(carry);
        }
        sc.last.push(carry);
        acc += f64::from(sv as f32);
        sc.c0.push(acc);
    }
    win_fill(&mut sc.w30, &sc.c0, &sc.lo, 30, &mut sc.dq);
    win_fill(&mut sc.w60, &sc.c0, &sc.lo, 60, &mut sc.dq);
}

/// All columns of one signal under the native registry. `btc` is the window's BTC table; the column order is `value_specs()` then `fire_names()`.
pub fn compute(
    sp: &Span,
    si: &SigIn,
    cfg: &Cfg,
    btc: &BtcTab,
    sc: &mut Scratch,
    out: &mut RowOut,
) -> SigNotes {
    compute_with(native(), sp, si, cfg, btc, sc, out)
}

/// All columns of one signal under `reg`: the shared part once, every family into its own slice, then the exit fill of every fire moment (`Ctx::fire`). A family that writes another number of
/// columns than its `defs()` declares stops the run.
pub fn compute_with(
    reg: &Registry,
    sp: &Span,
    si: &SigIn,
    cfg: &Cfg,
    btc: &BtcTab,
    sc: &mut Scratch,
    out: &mut RowOut,
) -> SigNotes {
    let mut notes = SigNotes::default();
    let c = prelude(sp, si, cfg, btc, &mut notes);
    if reg.path {
        build_path(&c, sc);
    }
    let mut mom = std::mem::take(&mut sc.mom);
    out.v.clear();
    out.v.resize(reg.vdefs.len(), UNK);
    mom.clear();
    mom.resize(reg.fdefs.len(), None);
    for (fam, s) in reg.fams.iter().zip(&reg.slots) {
        let mut fo = FamOut {
            v: &mut out.v[s.v0..s.v0 + s.nv],
            f: &mut mom[s.f0..s.f0 + s.nf],
            nv: 0,
            nf: 0,
            notes: &mut notes,
        };
        (fam.compute)(&c, sc, &mut fo);
        assert!(
            fo.nv == s.nv && fo.nf == s.nf,
            "column family `{}` wrote {} value and {} fire columns, its defs() declare {} and {}",
            fam.name,
            fo.nv,
            fo.nf,
            s.nv,
            s.nf
        );
    }
    let ctx = Ctx {
        sp,
        cfg,
        si,
        ie: c.ie,
    };
    out.f.clear();
    out.f.extend(mom.iter().map(|&m| ctx.fire(m)));
    sc.mom = mom;
    notes
}

// ── family: refs — the references of the tape rules, known at the signal ──

fn refs_defs() -> Vec<ColDef> {
    vec![
        ColDef::value(
            "pre_atr1m_bps",
            1000,
            KnownAt::Signal,
            "ATR(14) of the 1-min bars up to the last whole minute before the entry minute, bps of that minute's close (1D `b60_atr[14] / b60_c[14]`); known at the signal; i32::MIN = unreadable day",
        ),
        ColDef::value(
            "pre_flow15_kusd",
            1,
            KnownAt::Signal,
            "taker-sell notional of the 15 whole minutes before the entry minute, thousand USD (2A `Path.U`, f32 minute sums as the 1D npz); known at the signal",
        ),
    ]
}

fn refs_compute(c: &SigCtx, _sc: &mut Scratch, out: &mut FamOut) {
    out.put_v(if c.pre_ok {
        scaled(c.atr1 / c.c14 as f64 * 1e4, 1000.0)
    } else {
        UNK
    });
    out.put_v(if c.pre_ok {
        scaled(c.u15 / 1000.0, 1.0)
    } else {
        UNK
    });
}

// ── family: bars — ST-C1, the first closed clock bar ──

fn bars_defs() -> Vec<ColDef> {
    let mut v = Vec::new();
    for (_, nm) in BARS {
        v.push(ColDef::value(
            format!("bc{nm}_dL_atr"),
            1000,
            KnownAt::Fire,
            "first closed clock bar after the entry: (L - close) / ATR(14), 2A `c1_bars` dL (1D `bc*_below_L_atr`); the bar closes at the fire column `bc*_ms`; i32::MIN = bar unreadable / ATR not positive",
        ));
        v.push(ColDef::value(
            format!("bc{nm}_adv_atr"),
            1000,
            KnownAt::Fire,
            "the same bar: (close - fill) / ATR(14), 2A `c1_bars` advatr (positive = against the short); known at `bc*_ms`",
        ));
    }
    for (_, nm) in BARS {
        v.push(ColDef::fire(
            format!("bc{nm}_ms"),
            "close of the first closed clock bar after the entry (1D `bc*_age_ms` + entry); the rule of ST-C1 fires when `bc*_dL_atr` < d",
        ));
    }
    v
}

fn bars_compute(c: &SigCtx, _sc: &mut Scratch, out: &mut FamOut) {
    let (sp, ent, e8, l8) = (c.sp, c.si.ent, c.si.e8, c.si.l8);
    let mut bc_ms = [None; 3];
    for (bi, &(tfs, _)) in BARS.iter().enumerate() {
        let tfm = tfs * 1000;
        let start = (ent.div_euclid(tfm) - PRE_BARS) * tfm;
        let carry = c.carry_of(start);
        let bars = agg(sp, start, tfm, 16, carry, true);
        let s_k = start + PRE_BARS * tfm;
        let e_k = s_k + tfm;
        let ok = sp.day_ok(s_k.div_euclid(DAY))
            && sp.day_ok((e_k - 1).div_euclid(DAY))
            && e_k <= ISO_LAST_MS;
        let atr = atr_at(&bars, carry, 15);
        let cl = bars.c[15];
        if ok && atr.is_finite() && atr > 0.0 {
            out.put_v(scaled((l8 - cl) as f64 / atr, 1000.0));
            out.put_v(scaled((cl - e8) as f64 / atr, 1000.0));
            bc_ms[bi] = Some(e_k);
        } else {
            out.put_v(UNK);
            out.put_v(UNK);
            out.notes.missing_days |= !ok;
        }
    }
    for m in bc_ms {
        out.put_f(m);
    }
}

// ── family: ages — the first prints (1D) and the rules built on them ──

fn ages_defs() -> Vec<ColDef> {
    let mut v = vec![
        ColDef::value(
            "age_lt_L_ms",
            1,
            KnownAt::Fire,
            "ms after the entry of the first print strictly below L within 24 h (1D `age_lt_L_ms`); i32::MAX = none; known at that age",
        ),
        ColDef::value(
            "age_le_L_ms",
            1,
            KnownAt::Fire,
            "ms after the entry of the first print at or below L (1D `age_le_L_ms`); i32::MAX = none",
        ),
        ColDef::value(
            "age_mfe10_ms",
            1,
            KnownAt::Fire,
            "ms after the entry of the first print at or below fill - floor(fill * 10 / 10000) (1D `age_mfe10_ms`, integer threshold); i32::MAX = none",
        ),
        ColDef::value(
            "age_fav10_ms",
            1,
            KnownAt::Fire,
            "ms after the entry of the first print with (fill - p) / fill * 1e4 >= 10 (the float form of the twin tw10 of `count_age.py`); i32::MAX = none",
        ),
    ];
    for t in AGES_S {
        v.push(ColDef::fire(format!("nobelowL_{t}s"), "entry + T when no print was strictly below L within (0, T] (O20 rule L, `count_age.py`)"));
    }
    for t in AGES_S {
        v.push(ColDef::fire(format!("nofav10_{t}s"), "entry + T when the price never printed 10 bps our way within (0, T] (twin tw10 / the stuck-exit definition at age T)"));
    }
    for t in AGES_S {
        v.push(ColDef::fire(
            format!("underwater_{t}s"),
            "entry + T when the last print at age <= T is above the fill (twin tw0)",
        ));
    }
    v
}

fn ages_compute(c: &SigCtx, _sc: &mut Scratch, out: &mut FamOut) {
    let (sp, ent, e8, l8) = (c.sp, c.si.ent, c.si.e8, c.si.l8);
    let t = &sp.t;
    let post_t = &t[c.ie..c.j24];
    let post_p = &sp.p[c.ie..c.j24];
    let age_of = |pred: &dyn Fn(i64) -> bool| -> Option<i64> {
        post_p
            .iter()
            .position(|&p| pred(p))
            .map(|k| post_t[k] - ent)
    };
    let age_lt = age_of(&|p| p < l8);
    let age_le = age_of(&|p| p <= l8);
    let thr = e8 - e8 * 10 / 10_000;
    let age_m10 = age_of(&|p| p <= thr);
    let age_f10 = age_of(&|p| (e8 - p) as f64 / e8 as f64 * 1e4 >= 10.0);
    for a in [age_lt, age_le, age_m10, age_f10] {
        out.put_v(a.map_or(NEVER_I32, |x| x as i32));
    }
    for &tt in &AGES_S {
        out.put_f(
            age_lt
                .is_none_or(|a| a > tt * 1000)
                .then_some(ent + tt * 1000),
        );
    }
    for &tt in &AGES_S {
        out.put_f(
            age_f10
                .is_none_or(|a| a > tt * 1000)
                .then_some(ent + tt * 1000),
        );
    }
    for &tt in &AGES_S {
        let k = c.ie + t[c.ie..].partition_point(|&x| x <= ent + tt * 1000);
        let last = if k > c.ie { sp.p[k - 1] } else { c.p0 };
        out.put_f((last > e8).then_some(ent + tt * 1000));
    }
}

// ── family: btc_bounce — ST-C2 ──

fn btc_defs() -> Vec<ColDef> {
    let mut v = Vec::new();
    for d in BTC_D {
        for x in BTC_X {
            v.push(ColDef::fire(format!("btc_bounce_D{d}_X{x}"), "close ms of the first BTCUSDT 1-min close >= X bp above the running low with the drop high-to-low >= D bp (2A `bounce_fire_ms`, TK-1045); the evaluator applies the age limit N to fire_ms - entry"));
        }
    }
    v
}

fn btc_compute(c: &SigCtx, _sc: &mut Scratch, out: &mut FamOut) {
    let ref_min = c.m_ent - 1;
    let mut cb = Vec::with_capacity(BTC_POST_MIN as usize + 2);
    for i in 0..BTC_POST_MIN + 2 {
        cb.push(c.btc.close(ref_min + i));
    }
    for d in BTC_D {
        for x in BTC_X {
            out.put_f(bounce_fire(&cb, ref_min, d, x));
        }
    }
}

// ── families: absorb, dies, burst — the tape rules over the 1-s path ──

fn zmask(last: i64, e8: i64, z: Option<i64>) -> bool {
    z.is_none_or(|z| last as f64 >= e8 as f64 * (1.0 + z as f64 / 1e4))
}

fn absorb_defs() -> Vec<ColDef> {
    let mut v = Vec::new();
    for a in ABS_A {
        for (tl, _, _) in ABS_TOL {
            for z in ZS {
                v.push(ColDef::fire(format!("absorb_a{a}_{tl}_Z{}", zlab(z)), "ST-A5 E1 narrowed, W = 30 s (2A `a5_absorb`): taker-sell flow of the last 30 s >= a x the pre-entry rate, no lower low than the window's first second beyond the tolerance, price >= Z bp above the fill; decision at the bin end"));
            }
        }
    }
    v
}

/// E1 absorption (W = 30).
fn absorb_compute(c: &SigCtx, sc: &mut Scratch, out: &mut FamOut) {
    let (ent, e8) = (c.si.ent, c.si.e8);
    for a in ABS_A {
        for (_, tol_bp, tol_atr) in ABS_TOL {
            for z in ZS {
                let mut fire = None;
                if c.pre_ok && c.u15 > 0.0 {
                    let r = c.u15 * 30.0 / 900.0;
                    let w = &sc.w30;
                    for j in 0..w.s.len() {
                        let kk = j + 29;
                        let flo = sc.lo[j] as f64;
                        let tol = if tol_atr > 0.0 {
                            tol_atr * c.atr1
                        } else {
                            flo * tol_bp / 1e4
                        };
                        if w.s[j] >= a as f64 * r
                            && (sc.lo[j] - w.rmin[j]) as f64 <= tol
                            && zmask(sc.last[kk], e8, z)
                        {
                            fire = Some(ent + (kk as i64 + 1) * 1000);
                            break;
                        }
                    }
                }
                out.put_f(fire);
            }
        }
    }
}

fn dies_defs() -> Vec<ColDef> {
    let mut v = Vec::new();
    for w in DIE_W {
        for r in DIE_R {
            for z in ZS {
                v.push(ColDef::fire(format!("dies_W{w}_r{r}_Z{}_U15", zlab(z)), "ST-A5 E2 narrowed (2A `a5_dies`): taker-sell flow of the last W s < 1/r x the pre-entry rate (15 whole minutes), window after the entry"));
            }
        }
    }
    v.push(ColDef::fire(
        "dies_W30_r3_Znone_U1",
        "2A `a5_dies` with the reference of the last whole minute (ref U1)",
    ));
    v
}

/// E2: the sell tape dies.
fn dies_compute(c: &SigCtx, sc: &mut Scratch, out: &mut FamOut) {
    let (ent, e8) = (c.si.ent, c.si.e8);
    let sc = &*sc;
    let die = |w: &Win, wn: i64, r: i64, z: Option<i64>, refv: f64, per: f64| -> Option<i64> {
        let rr = refv * wn as f64 / per;
        if !c.pre_ok || rr <= 0.0 {
            return None;
        }
        (0..w.s.len())
            .find(|&j| w.s[j] * (r as f64) < rr && zmask(sc.last[j + wn as usize - 1], e8, z))
            .map(|j| ent + (j as i64 + wn) * 1000)
    };
    for wn in DIE_W {
        for r in DIE_R {
            for z in ZS {
                let w = if wn == 30 { &sc.w30 } else { &sc.w60 };
                out.put_f(die(w, wn, r, z, c.u15, 900.0));
            }
        }
    }
    out.put_f(die(&sc.w30, 30, 3, None, c.u1, 60.0));
}

fn burst_defs() -> Vec<ColDef> {
    let mut v = Vec::new();
    for a in BURST_A {
        for w in BURST_W {
            v.push(ColDef::fire(format!("burst_a{a}_W{w}"), "flow burst: the flow factor of E1 alone (taker-sell flow of the last W s >= a x the pre-entry rate), no price condition (derived from `a5_absorb`, no 2A function of its own)"));
        }
    }
    v
}

/// The flow factor of E1 alone.
fn burst_compute(c: &SigCtx, sc: &mut Scratch, out: &mut FamOut) {
    let ent = c.si.ent;
    for a in BURST_A {
        for wn in BURST_W {
            let w = if wn == 30 { &sc.w30 } else { &sc.w60 };
            let mut fire = None;
            if c.pre_ok && c.u15 > 0.0 {
                let r = c.u15 * wn as f64 / 900.0;
                fire = (0..w.s.len())
                    .find(|&j| w.s[j] >= a as f64 * r)
                    .map(|j| ent + (j as i64 + wn) * 1000);
            }
            out.put_f(fire);
        }
    }
}

// ── family: stuck — no new favourable extreme for T s ──

fn stuck_defs() -> Vec<ColDef> {
    STUCK_S
        .iter()
        .map(|t| ColDef::fire(format!("stuck_{t}s"), "no new favourable extreme (a print strictly below the lowest print since the entry, start = the table's lot p0, the kernel's initial maxp) for T s: last extreme ms + T (a tick at the deadline counts as in time)"))
        .collect()
}

fn stuck_compute(c: &SigCtx, _sc: &mut Scratch, out: &mut FamOut) {
    let (sp, ent) = (c.sp, c.si.ent);
    let t = &sp.t;
    let data_end = if t.is_empty() { ent } else { t[t.len() - 1] };
    let mut ext_t = Vec::new();
    let mut best = c.si.p0_tab;
    ext_t.push(ent);
    for (&tk, &pk) in t[c.ie..c.j24].iter().zip(&sp.p[c.ie..c.j24]) {
        if pk < best {
            best = pk;
            ext_t.push(tk);
        }
    }
    for tt in STUCK_S {
        let dt = tt * 1000;
        let mut fire = None;
        for (i, &te) in ext_t.iter().enumerate() {
            let next = ext_t.get(i + 1).copied();
            let due = te + dt;
            let hit = match next {
                Some(nx) => nx > due,
                None => data_end >= due && due <= ent + SCAN_MS,
            };
            if hit {
                fire = Some(due);
                break;
            }
        }
        out.put_f(fire);
    }
}

// ── family: timers — fixed ages from the signal and from the entry ──

fn timers_defs() -> Vec<ColDef> {
    let mut v: Vec<ColDef> = TIMERS_S
        .iter()
        .map(|t| ColDef::fire(format!("timer_sig_{t}s"), "sig_ms + T"))
        .collect();
    v.extend(
        TIMERS_S
            .iter()
            .map(|t| ColDef::fire(format!("timer_ent_{t}s"), "lot 1 entry_ms + T")),
    );
    v
}

fn timers_compute(c: &SigCtx, _sc: &mut Scratch, out: &mut FamOut) {
    for tt in TIMERS_S {
        out.put_f(Some(c.si.sig + tt * 1000));
    }
    for tt in TIMERS_S {
        out.put_f(Some(c.si.ent + tt * 1000));
    }
}

// ───────────────────────────── the producer ─────────────────────────────

#[derive(Debug, Default)]
pub struct Report {
    pub rows: usize,
    pub wall_s: f64,
    pub btc_days: usize,
    pub btc_missing: usize,
    pub meta: XMeta,
    /// Per fire column: rows that fire (`ms != i64::MAX`).
    pub fired: Vec<(String, usize)>,
    pub unknown: Vec<(String, usize)>,
}

/// The run constants and the per-row inputs of the producer of a table (epoch ms, real prices; `None` for a signal without a lot) and the count of lots that exit after the scan end.
/// The 1D / 2A definitions are short-side and a UTC-midnight grid start; any other table is refused.
pub fn table_inputs(tb: &Table, dir: &Path) -> Result<(Cfg, Vec<Option<SigIn>>, usize)> {
    let m = &tb.meta;
    if m.side != "short" {
        bail!(
            "xcols: the 1D / 2A definitions are short-side; table {} is {:?}",
            dir.display(),
            m.side
        );
    }
    if m.t0_epoch_ms % DAY != 0 {
        bail!("xcols: t0_epoch_ms {} is not a UTC midnight", m.t0_epoch_ms);
    }
    let cfg = Cfg {
        t0: m.t0_epoch_ms,
        latx: m.latx_ms,
        x_side: m.x_side,
        horizon_ms: m.horizon_ms,
    };
    let mut ins: Vec<Option<SigIn>> = Vec::with_capacity(tb.sigs.len());
    let mut beyond = 0usize;
    for s in &tb.sigs {
        if s.lot_lo == u32::MAX {
            ins.push(None);
            continue;
        }
        let l = &tb.lots[s.lot_lo as usize];
        if s.ref_net.is_finite() && s.ref_exit_ms - l.entry_ms > SCAN_MS {
            beyond += 1;
        }
        ins.push(Some(SigIn {
            sig: cfg.t0 + s.sig_ms,
            ent: cfg.t0 + l.entry_ms,
            l8: -s.lp,
            e8: -l.e,
            p0_tab: -l.p0,
        }));
    }
    Ok((cfg, ins, beyond))
}

/// The exit fill of a moment `f` (epoch ms) of signal `si` on the tape `sp` (the span the producer reads: `[ent - PRE_MS, ent + POST_MS)`): the engine's external exit `xx` (`Ctx::fire`).
/// `None` = no fire (`NEVER`). The one place that turns a moment into a `Fire`, for the native families and for an imported column.
pub fn fire_fill(sp: &Span, si: &SigIn, cfg: &Cfg, f: Option<i64>) -> Fire {
    let ie = sp.t.partition_point(|&x| x <= si.ent);
    Ctx { sp, cfg, si, ie }.fire(f)
}

/// The span of ticks the producer reads for a signal.
pub fn fetch_span(sp: &mut Span, c: &mut Cache, sym: &str, si: &SigIn) {
    sp.fetch(c, sym, si.ent - PRE_MS, si.ent + POST_MS);
}

/// Build `xcols.json` + `xcols.bin` for the table directory `dir` (written into the same directory).
pub fn build(dir: &Path, roots: &[PathBuf], threads: usize) -> Result<Report> {
    build_with(dir, roots, threads, None).map(|r| r.0)
}

/// TK-1115 part LS: the row cache's key of one table row: the coin, the signal's inputs, the config, the tick roots and the stamp of every source file of the days the row reads (the coin's days of
/// the span, BTC's days of the bounce columns), every root in order (a root whose file does not read hands the day to the next one).
fn cols_key(roots: &[PathBuf], name: &str, si: &SigIn, cfg: &Cfg) -> String {
    let stamps = |sym: &str, d0: i64, d1: i64| -> String {
        let mut o = String::new();
        for d in d0..=d1 {
            let date = date_of_day(d);
            for r in roots {
                o.push('|');
                o.push_str(&rowcache::file_stamp(
                    &r.join(sym).join(format!("{sym}-{date}.tk")),
                ));
            }
        }
        o
    };
    let m_ent = si.ent.div_euclid(MIN);
    format!(
        "cols|{name}|{si:?}|{cfg:?}|{}|{}|{}|btc{}",
        roots
            .iter()
            .map(|r| r.display().to_string())
            .collect::<Vec<_>>()
            .join(","),
        all_specs().len(),
        stamps(
            name,
            (si.ent - PRE_MS).div_euclid(DAY),
            (si.ent + POST_MS - 1).div_euclid(DAY)
        ),
        stamps(
            "BTCUSDT",
            (m_ent - 1).div_euclid(1440),
            (m_ent + BTC_POST_MIN + 1).div_euclid(1440)
        )
    )
}

type RowRes = (RowOut, bool, bool, bool);

fn encode_cols(r: &RowRes) -> Vec<u8> {
    let mut b = Vec::with_capacity(r.0.v.len() * 4 + r.0.f.len() * 24 + 3);
    for v in &r.0.v {
        b.extend_from_slice(&v.to_le_bytes());
    }
    for f in &r.0.f {
        b.extend_from_slice(&f.ms.to_le_bytes());
        b.extend_from_slice(&f.fill_ms.to_le_bytes());
        b.extend_from_slice(&f.fill_p.to_le_bytes());
    }
    b.extend_from_slice(&[u8::from(r.1), u8::from(r.2), u8::from(r.3)]);
    b
}

fn decode_cols(b: &[u8], nv: usize, nf: usize) -> Option<RowRes> {
    if b.len() != nv * 4 + nf * 24 + 3 {
        return None;
    }
    let i64_at = |o: usize| i64::from_le_bytes(b[o..o + 8].try_into().unwrap_or([0; 8]));
    let v = (0..nv)
        .map(|k| i32::from_le_bytes(b[k * 4..k * 4 + 4].try_into().unwrap_or([0; 4])))
        .collect();
    let f = (0..nf)
        .map(|k| {
            let o = nv * 4 + k * 24;
            Fire {
                ms: i64_at(o),
                fill_ms: i64_at(o + 8),
                fill_p: i64_at(o + 16),
            }
        })
        .collect();
    let t = nv * 4 + nf * 24;
    Some((RowOut { v, f }, b[t] != 0, b[t + 1] != 0, b[t + 2] != 0))
}

/// `build`, and with `cube` = a directory also the per-signal cube of the same pass (`cube.rs`, TK-1116): `xcols.bin` is the same bytes. Returns the report and the cube's summary line.
pub fn build_with(
    dir: &Path,
    roots: &[PathBuf],
    threads: usize,
    cube: Option<&Path>,
) -> Result<(Report, Option<String>)> {
    let t_start = Instant::now();
    let mut tb = Table::read(dir)?;
    tb.ticks = Default::default();
    tb.fund = Vec::new();
    let (cfg, ins, beyond) = table_inputs(&tb, dir)?;
    let cube = cube
        .map(|r| {
            super::cube::CubeWriter::create(r, &tb.meta.window, &tb.meta.syms, &tb.sigs, &cfg, &ins)
        })
        .transpose()?;
    // BTC days (with a cube also the 24 h before the entry: a feature of the cube reads BTC's closes of the hours before the signal)
    let btc_back = if cube.is_some() { 1440 } else { 1 };
    // TK-1115 part LS: the records of the rows already built (not with a cube: it needs the pass); every N-th record is computed again and compared
    let rc = if cube.is_some() {
        None
    } else {
        rowcache::get()
    };
    let (nv, nf) = (value_specs().len(), fire_names().len());
    let mut hit: Vec<Option<RowRes>> = vec![None; ins.len()];
    let mut keys: Vec<Option<String>> = vec![None; ins.len()];
    let mut recheck: Vec<Option<Vec<u8>>> = vec![None; ins.len()];
    if let Some(rc) = rc {
        for (i, si) in ins.iter().enumerate() {
            let Some(si) = si else { continue };
            let name = &tb.meta.syms[usize::from(tb.sigs[i].sym)];
            let key = cols_key(roots, name, si, &cfg);
            if let Some(b) = rc.lookup(rowcache::Kind::Cols, &key) {
                if let Some(x) = decode_cols(&b, nv, nf) {
                    if rc.verify_due() {
                        recheck[i] = Some(b);
                    } else {
                        hit[i] = Some(x);
                    }
                }
            }
            keys[i] = Some(key);
        }
    }
    let mut need: Vec<i64> = Vec::new();
    for si in ins
        .iter()
        .zip(&hit)
        .filter_map(|(x, h)| if h.is_none() { x.as_ref() } else { None })
    {
        let m_ent = si.ent.div_euclid(MIN);
        for d in (m_ent - btc_back).div_euclid(1440)..=(m_ent + BTC_POST_MIN + 1).div_euclid(1440) {
            need.push(d);
        }
    }
    need.sort_unstable();
    need.dedup();
    let nth = threads.max(1);
    let btc = {
        let next = AtomicUsize::new(0);
        let res = std::sync::Mutex::new(HashMap::new());
        std::thread::scope(|sc| {
            for _ in 0..nth.min(need.len().max(1)) {
                sc.spawn(|| {
                    let mut c = Cache::new(roots, 2);
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(&d) = need.get(i) else { break };
                        if let Some(v) = btc_day(&mut c, d) {
                            res.lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner)
                                .insert(d, v);
                        }
                    }
                });
            }
        });
        BtcTab {
            days: res
                .into_inner()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        }
    };
    // by coin
    let mut by: HashMap<u16, Vec<usize>> = HashMap::new();
    for (i, si) in ins.iter().enumerate() {
        if si.is_some() && hit[i].is_none() {
            by.entry(tb.sigs[i].sym).or_default().push(i);
        }
    }
    let mut groups: Vec<(u16, Vec<usize>)> = by.into_iter().collect();
    for g in &mut groups {
        g.1.sort_by_key(|&i| ins[i].map_or(0, |x| x.ent));
    }
    groups.sort_by_key(|g| std::cmp::Reverse(g.1.len()));
    let next = AtomicUsize::new(0);
    let results = std::sync::Mutex::new(Vec::<(usize, RowOut, bool, bool, bool)>::new());
    std::thread::scope(|scp| {
        for _ in 0..nth.min(groups.len().max(1)) {
            scp.spawn(|| {
                let mut c = Cache::new(roots, 4);
                let mut sp = Span::default();
                let mut sc = Scratch::default();
                let mut cs = super::cube::CubeScratch::default();
                let mut local = Vec::new();
                loop {
                    let g = next.fetch_add(1, Ordering::Relaxed);
                    let Some((sym, rows)) = groups.get(g) else {
                        break;
                    };
                    let name = &tb.meta.syms[usize::from(*sym)];
                    for &i in rows {
                        let Some(si) = ins[i] else { continue };
                        sp.fetch(&mut c, name, si.ent - PRE_MS, si.ent + POST_MS);
                        let mut ro = RowOut::default();
                        let n = compute(&sp, &si, &cfg, &btc, &mut sc, &mut ro);
                        if let Some(cw) = &cube {
                            cw.row(&mut cs, i, &sp, &si, &sc, &n);
                        }
                        let res = (ro, n.missing_days, n.ref_after_sig, n.p0_differs);
                        if let (Some(rc), Some(k)) = (rc, &keys[i]) {
                            let b = encode_cols(&res);
                            match &recheck[i] {
                                Some(old) if *old == b => rc.verified_ok(),
                                Some(_) => rc.mismatch(k),
                                None => {}
                            }
                            rc.store(rowcache::Kind::Cols, k, &b);
                        }
                        local.push((i, res.0, res.1, res.2, res.3));
                    }
                }
                results
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .extend(local);
            });
        }
    });
    let mut rows = vec![RowOut::default(); tb.sigs.len()];
    let (mut nmiss, mut nref, mut np0) = (0usize, 0usize, 0usize);
    let nfire = fire_names().len();
    let nval = value_specs().len();
    let cached = hit
        .into_iter()
        .enumerate()
        .filter_map(|(i, h)| h.map(|(ro, a, b, c)| (i, ro, a, b, c)));
    for (i, ro, a, b, c) in results
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .into_iter()
        .chain(cached)
    {
        rows[i] = ro;
        nmiss += usize::from(a);
        nref += usize::from(b);
        np0 += usize::from(c);
    }
    let n_no_lot = ins.iter().filter(|x| x.is_none()).count();
    for r in &mut rows {
        if r.v.is_empty() {
            r.v = vec![UNK; nval];
            r.f = vec![NEVER; nfire];
        }
    }
    let cols = all_specs();
    let meta = XMeta {
        format: FORMAT.into(),
        rows: tb.sigs.len(),
        window: tb.meta.window.clone(),
        rows_key: rows_key(&tb.sigs, &tb.meta.syms),
        row_bytes: cols.iter().map(ColSpec::width).sum(),
        t0_epoch_ms: cfg.t0,
        latx_ms: cfg.latx,
        scan_ms: SCAN_MS,
        tick_roots: roots.iter().map(|r| r.display().to_string()).collect(),
        n_no_lot,
        n_missing_days: nmiss,
        n_ref_after_sig: nref,
        n_p0_differs: np0,
        n_lot_beyond_scan: beyond,
        cols,
        source: None,
    };
    write(dir, &meta, &rows)?;
    let cube_line = cube.map(|cw| cw.finish(&btc)).transpose()?;
    let mut rep = Report {
        rows: rows.len(),
        wall_s: t_start.elapsed().as_secs_f64(),
        btc_days: need.len(),
        btc_missing: need.iter().filter(|d| !btc.days.contains_key(d)).count(),
        ..Default::default()
    };
    for (k, (name, _)) in fire_names().into_iter().enumerate() {
        rep.fired
            .push((name, rows.iter().filter(|r| r.f[k].ms != i64::MAX).count()));
    }
    for (k, c) in value_specs().into_iter().enumerate() {
        rep.unknown
            .push((c.name, rows.iter().filter(|r| r.v[k] == UNK).count()));
    }
    rep.meta = meta;
    Ok((rep, cube_line))
}

pub struct XcOpts {
    pub tables: Vec<PathBuf>,
    pub ticks: Vec<PathBuf>,
    pub threads: usize,
    /// Read the existing `xcols` of every table and check its rows against the table (`rows_key`), build nothing.
    pub check: bool,
    /// Import value columns from an engine `--ftab` CSV (`sym,sig_ms,<feature>…`; `{window}` in the path = the table's window) into an imported part (`plug.rs`).
    pub from_ftab: Option<String>,
    /// The ftab columns to import, comma list of `name[=native][:scale[:known_at]]` (scale default 1000, known_at default `signal`; `=native` compares the import with that column of the table).
    pub ftab_names: Option<String>,
    /// Import fire columns from an engine `P42_XE` CSV (`cell,sym,sig_ms,t_ms[,asof_ms]`) into an imported part; needs `--ticks` for the exit fill.
    pub from_xe: Option<String>,
    /// The xe cells in order (cell k = the k-th name), comma list of `name[=native]`.
    pub xe_names: Option<String>,
    /// Name of the imported part (`xcols.<tag>.json`); default: the stem of the source file.
    pub tag: Option<String>,
    /// Export value columns of the tables as engine ftab files `<out>/ftab-<window>.csv` (comma list of names).
    pub ftab_cols: Option<String>,
    pub out: Option<PathBuf>,
    /// TK-1116: write the per-signal cube of the same pass into `<dir>/<window>/` (+ `<dir>/btc/`); with `check_cube` compare the fills of the cube with the table's fire columns instead.
    pub cube: Option<PathBuf>,
    pub check_cube: bool,
}

/// `breakout xcols`: one `xcols` directory per table (written into the table directory).
pub fn run(o: XcOpts) -> Result<()> {
    if o.check {
        for d in &o.tables {
            let tb = Table::read(d)?;
            let x = Xcols::read(d)?;
            x.check_rows(&tb.sigs, &tb.meta.syms)?;
            let diff = x.registry_diff();
            let unchecked = x
                .fire_cols()
                .into_iter()
                .filter(|n| x.origin(n).is_some_and(|(_, c)| !c))
                .count();
            println!(
                "xcols check ok {} rows {} cols {} fire columns {} (not compared with the engine {}) parts {} registry {}",
                d.display(),
                x.meta.rows,
                x.cols.len(),
                x.fire_cols().len(),
                unchecked,
                x.parts.len(),
                if diff.is_empty() { "match" } else { "DIFFERENT" }
            );
            if !diff.is_empty() {
                bail!(
                    "the native columns differ from the registry: {}",
                    diff.join("; ")
                );
            }
        }
        return Ok(());
    }
    if o.check_cube {
        let Some(root) = &o.cube else {
            bail!("xcols: --check-cube needs --cube <dir>");
        };
        let mut bad = 0usize;
        for d in &o.tables {
            let r = super::cube::check_fills(d, root)?;
            println!(
                "cube check {} rows {} lots {} fire columns {} fires {} (with a fill {}) mismatches {}",
                d.display(),
                r.rows,
                r.rows_with_lot,
                r.columns,
                r.fires,
                r.fires_with_fill,
                r.mismatches
            );
            for l in &r.first {
                println!("  {l}");
            }
            bad += r.mismatches;
        }
        if bad > 0 {
            bail!("cube check: {bad} fills differ from the producer's");
        }
        return Ok(());
    }
    if o.ftab_cols.is_some() || o.from_ftab.is_some() || o.from_xe.is_some() {
        if o.cube.is_some() {
            bail!("xcols: --cube belongs to the native build, not to the importers");
        }
        return super::plug::run(&o);
    }
    if o.ticks.is_empty() {
        bail!("xcols: --ticks <store root> (repeatable, tried in order per coin-day)");
    }
    // TK-1115 part LS: `P42_ROWCACHE=<dir>` — the rows of the native columns already built are read back (the stamps of the tick files are in each key)
    let rc = rowcache::init_from_env("xcols");
    for d in &o.tables {
        let (r, cube_line) = build_with(d, &o.ticks, o.threads, o.cube.as_deref())?;
        let m = &r.meta;
        println!(
            "xcols {} rows {} cols {} no_lot {} missing_days {} ref_after_sig {} p0_differs {} beyond_scan {} btc_days {} (missing {}) wall {:.2}s",
            d.display(),
            r.rows,
            m.cols.len(),
            m.n_no_lot,
            m.n_missing_days,
            m.n_ref_after_sig,
            m.n_p0_differs,
            m.n_lot_beyond_scan,
            r.btc_days,
            r.btc_missing,
            r.wall_s
        );
        if let Some(l) = cube_line {
            println!("{l}");
        }
    }
    if let Some(rc) = rc {
        println!("{}", rc.summary());
        if rc.bad() > 0 {
            bail!("rowcache: {} rows differ from a recomputation — the cache is stale, clear the P42_ROWCACHE directory", rc.bad());
        }
    }
    Ok(())
}
