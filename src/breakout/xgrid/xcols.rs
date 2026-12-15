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
//! Ports (the Python reference of every column is named in its note and in `tools/p42/tk1108/xcols_parity.py`): `tools/p42/tk1107/path_pass.py` (1D: bars, ages, the 1-s path, BTC minute
//! closes) and `tools/p42/tk1107/w2a_rules.py` (2A: ST-C1 `c1_bars`, ST-A5 `a5_absorb` / `a5_dies`, ST-C2 `bounce_fire_ms`). The short side only (the K0N tables); a long table is refused.
//!
//! No look-ahead: a fire column reads ticks at or before its `fire_ms` (the exit fill reads the tape after it, as the exit order does); history before the signal is used only where the Python
//! rule uses it (ATR / flow references over the whole minutes / bars before the entry bar, the BTC low since the last whole minute before the entry minute). The scan runs 24 h after the entry
//! (the 1D horizon), `i64::MAX` after it. Prices are integers (×1e8); `f64` only where the Python reference uses it (notional sums, ratios).

use super::table::{Sig, Table};
use crate::breakout::store;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ColSpec {
    pub name: String,
    /// `i32` | `fire_ms` | `fill_ms` | `fill_p`.
    pub kind: String,
    pub scale: i64,
    pub note: String,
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

/// One signal's output: value columns then fire columns, in the order of `value_specs()` / `fire_specs()`.
#[derive(Clone, Debug, Default)]
pub struct RowOut {
    pub v: Vec<i32>,
    pub f: Vec<Fire>,
}

fn v_spec(name: &str, scale: i64, note: &str) -> ColSpec {
    ColSpec {
        name: name.into(),
        kind: "i32".into(),
        scale,
        note: note.into(),
    }
}

/// The value columns in file order.
pub fn value_specs() -> Vec<ColSpec> {
    let mut v = vec![
        v_spec(
            "pre_atr1m_bps",
            1000,
            "ATR(14) of the 1-min bars up to the last whole minute before the entry minute, bps of that minute's close (1D `b60_atr[14] / b60_c[14]`); known at the signal; i32::MIN = unreadable day",
        ),
        v_spec(
            "pre_flow15_kusd",
            1,
            "taker-sell notional of the 15 whole minutes before the entry minute, thousand USD (2A `Path.U`, f32 minute sums as the 1D npz); known at the signal",
        ),
    ];
    for (_, nm) in BARS {
        v.push(v_spec(
            &format!("bc{nm}_dL_atr"),
            1000,
            "first closed clock bar after the entry: (L - close) / ATR(14), 2A `c1_bars` dL (1D `bc*_below_L_atr`); the bar closes at the fire column `bc*_ms`; i32::MIN = bar unreadable / ATR not positive",
        ));
        v.push(v_spec(
            &format!("bc{nm}_adv_atr"),
            1000,
            "the same bar: (close - fill) / ATR(14), 2A `c1_bars` advatr (positive = against the short); known at `bc*_ms`",
        ));
    }
    v.push(v_spec(
        "age_lt_L_ms",
        1,
        "ms after the entry of the first print strictly below L within 24 h (1D `age_lt_L_ms`); i32::MAX = none; known at that age",
    ));
    v.push(v_spec(
        "age_le_L_ms",
        1,
        "ms after the entry of the first print at or below L (1D `age_le_L_ms`); i32::MAX = none",
    ));
    v.push(v_spec(
        "age_mfe10_ms",
        1,
        "ms after the entry of the first print at or below fill - floor(fill * 10 / 10000) (1D `age_mfe10_ms`, integer threshold); i32::MAX = none",
    ));
    v.push(v_spec(
        "age_fav10_ms",
        1,
        "ms after the entry of the first print with (fill - p) / fill * 1e4 >= 10 (the float form of the twin tw10 of `count_age.py`); i32::MAX = none",
    ));
    v
}

fn f_name(out: &mut Vec<(String, String)>, name: String, note: &str) {
    out.push((name, note.to_string()));
}

/// The fire columns (name, note) in file order; each is followed in the file by `<name>.fill_ms` and `<name>.fill_p`.
pub fn fire_names() -> Vec<(String, String)> {
    let mut o = Vec::new();
    for (_, nm) in BARS {
        f_name(&mut o, format!("bc{nm}_ms"), "close of the first closed clock bar after the entry (1D `bc*_age_ms` + entry); the rule of ST-C1 fires when `bc*_dL_atr` < d");
    }
    for t in AGES_S {
        f_name(&mut o, format!("nobelowL_{t}s"), "entry + T when no print was strictly below L within (0, T] (O20 rule L, `count_age.py`)");
    }
    for t in AGES_S {
        f_name(&mut o, format!("nofav10_{t}s"), "entry + T when the price never printed 10 bps our way within (0, T] (twin tw10 / the stuck-exit definition at age T)");
    }
    for t in AGES_S {
        f_name(
            &mut o,
            format!("underwater_{t}s"),
            "entry + T when the last print at age <= T is above the fill (twin tw0)",
        );
    }
    for d in BTC_D {
        for x in BTC_X {
            f_name(&mut o, format!("btc_bounce_D{d}_X{x}"), "close ms of the first BTCUSDT 1-min close >= X bp above the running low with the drop high-to-low >= D bp (2A `bounce_fire_ms`, TK-1045); the evaluator applies the age limit N to fire_ms - entry");
        }
    }
    for a in ABS_A {
        for (tl, _, _) in ABS_TOL {
            for z in ZS {
                f_name(&mut o, format!("absorb_a{a}_{tl}_Z{}", zlab(z)), "ST-A5 E1 narrowed, W = 30 s (2A `a5_absorb`): taker-sell flow of the last 30 s >= a x the pre-entry rate, no lower low than the window's first second beyond the tolerance, price >= Z bp above the fill; decision at the bin end");
            }
        }
    }
    for w in DIE_W {
        for r in DIE_R {
            for z in ZS {
                f_name(&mut o, format!("dies_W{w}_r{r}_Z{}_U15", zlab(z)), "ST-A5 E2 narrowed (2A `a5_dies`): taker-sell flow of the last W s < 1/r x the pre-entry rate (15 whole minutes), window after the entry");
            }
        }
    }
    f_name(
        &mut o,
        "dies_W30_r3_Znone_U1".into(),
        "2A `a5_dies` with the reference of the last whole minute (ref U1)",
    );
    for a in BURST_A {
        for w in BURST_W {
            f_name(&mut o, format!("burst_a{a}_W{w}"), "flow burst: the flow factor of E1 alone (taker-sell flow of the last W s >= a x the pre-entry rate), no price condition (derived from `a5_absorb`, no 2A function of its own)");
        }
    }
    for t in STUCK_S {
        f_name(&mut o, format!("stuck_{t}s"), "no new favourable extreme (a print strictly below the lowest print since the entry, start = the table's lot p0, the kernel's initial maxp) for T s: last extreme ms + T (a tick at the deadline counts as in time)");
    }
    for t in TIMERS_S {
        f_name(&mut o, format!("timer_sig_{t}s"), "sig_ms + T");
    }
    for t in TIMERS_S {
        f_name(&mut o, format!("timer_ent_{t}s"), "lot 1 entry_ms + T");
    }
    o
}

/// All columns in file order: the value columns, then every fire column with its two fill columns.
pub fn all_specs() -> Vec<ColSpec> {
    let mut c = value_specs();
    for (n, note) in fire_names() {
        c.push(ColSpec {
            name: n.clone(),
            kind: "fire_ms".into(),
            scale: 1,
            note,
        });
        c.push(ColSpec {
            name: format!("{n}.fill_ms"),
            kind: "fill_ms".into(),
            scale: 1,
            note: "engine ms of the first exit-side tick at or after fire_ms + latx (i64::MAX = none within the horizon)".into(),
        });
        c.push(ColSpec {
            name: format!("{n}.fill_p"),
            kind: "fill_p".into(),
            scale: 1,
            note: "frame price e8 of that tick (0 = none)".into(),
        });
    }
    c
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

/// A read `xcols` directory: the columns by name.
#[derive(Debug, Default)]
pub struct Xcols {
    pub meta: XMeta,
    pub names: HashMap<String, usize>,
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
        let meta: XMeta = serde_json::from_slice(
            &fs::read(dir.join("xcols.json")).with_context(|| dir.display().to_string())?,
        )?;
        if meta.format != FORMAT {
            bail!(
                "{}: xcols format {:?}, expected {FORMAT}",
                dir.display(),
                meta.format
            );
        }
        let b = fs::read(dir.join("xcols.bin")).with_context(|| dir.display().to_string())?;
        let rb: usize = meta.cols.iter().map(ColSpec::width).sum();
        if rb != meta.row_bytes || b.len() != meta.rows * rb {
            bail!(
                "{}: xcols.bin {} bytes, rows {} x {rb}",
                dir.display(),
                b.len(),
                meta.rows
            );
        }
        let mut x = Xcols {
            names: HashMap::new(),
            ..Default::default()
        };
        for (i, c) in meta.cols.iter().enumerate() {
            x.names.insert(c.name.clone(), i);
            if c.kind == "i32" {
                x.slot.push(x.i32s.len());
                x.i32s.push(Vec::with_capacity(meta.rows));
            } else {
                x.slot.push(x.i64s.len());
                x.i64s.push(Vec::with_capacity(meta.rows));
            }
        }
        let mut o = 0usize;
        for _ in 0..meta.rows {
            for (i, c) in meta.cols.iter().enumerate() {
                if c.kind == "i32" {
                    let v = i32::from_le_bytes(b[o..o + 4].try_into()?);
                    x.i32s[x.slot[i]].push(v);
                    o += 4;
                } else {
                    let v = i64::from_le_bytes(b[o..o + 8].try_into()?);
                    x.i64s[x.slot[i]].push(v);
                    o += 8;
                }
            }
        }
        x.meta = meta;
        Ok(x)
    }

    /// The rows must be the table's rows in the table's order.
    pub fn check_rows(&self, sigs: &[Sig], syms: &[String]) -> Result<()> {
        if self.meta.rows != sigs.len() || self.meta.rows_key != rows_key(sigs, syms) {
            bail!(
                "xcols of window {:?}: rows {} / key {} do not match the table (rows {} / key {})",
                self.meta.window,
                self.meta.rows,
                self.meta.rows_key,
                sigs.len(),
                rows_key(sigs, syms)
            );
        }
        Ok(())
    }

    pub fn col_i32(&self, name: &str) -> Option<&[i32]> {
        let i = *self.names.get(name)?;
        (self.meta.cols[i].kind == "i32").then(|| &self.i32s[self.slot[i]][..])
    }

    pub fn col_i64(&self, name: &str) -> Option<&[i64]> {
        let i = *self.names.get(name)?;
        (self.meta.cols[i].kind != "i32").then(|| &self.i64s[self.slot[i]][..])
    }

    /// `name` (a fire column) with its fill columns.
    pub fn fire(&self, name: &str) -> Option<FireCol<'_>> {
        let i = *self.names.get(name)?;
        if self.meta.cols[i].kind != "fire_ms" {
            return None;
        }
        Some(FireCol {
            ms: &self.i64s[self.slot[i]],
            fill_ms: &self.i64s[self.slot[i + 1]],
            fill_p: &self.i64s[self.slot[i + 2]],
        })
    }

    /// Names of the fire columns in file order.
    pub fn fire_cols(&self) -> Vec<&str> {
        self.meta
            .cols
            .iter()
            .filter(|c| c.kind == "fire_ms")
            .map(|c| c.name.as_str())
            .collect()
    }
}

/// Write `xcols.json` + `xcols.bin` (rows of the table in order).
pub fn write(dir: &Path, meta: &XMeta, rows: &[RowOut]) -> Result<()> {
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
    let tmp = dir.join("xcols.bin.tmp");
    fs::write(&tmp, &b)?;
    fs::rename(&tmp, dir.join("xcols.bin"))?;
    fs::write(dir.join("xcols.json"), serde_json::to_vec_pretty(meta)?)?;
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

/// All columns of one signal. `btc` is the window's BTC table; the column order is `value_specs()` then `fire_names()`.
pub fn compute(
    sp: &Span,
    si: &SigIn,
    cfg: &Cfg,
    btc: &BtcTab,
    sc: &mut Scratch,
    out: &mut RowOut,
) -> SigNotes {
    let mut notes = SigNotes::default();
    out.v.clear();
    out.f.clear();
    let (ent, e8, l8) = (si.ent, si.e8, si.l8);
    let t = &sp.t;
    let ie = t.partition_point(|&x| x <= ent);
    let ctx = Ctx { sp, cfg, si, ie };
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

    // ── references of the tape rules: the 15 whole minutes before the entry minute (1-min bars) ──
    let m_ent = ent.div_euclid(MIN);
    let start1 = (m_ent - PRE_BARS) * MIN;
    let carry_of = |start: i64| -> i64 {
        let i0 = t.partition_point(|&x| x < start);
        if i0 > 0 {
            sp.p[i0 - 1]
        } else if !sp.p.is_empty() {
            sp.p[0]
        } else {
            e8
        }
    };
    let carry1 = carry_of(start1);
    let b1 = agg(sp, start1, MIN, 15, carry1, true);
    let pre_ok = (start1.div_euclid(DAY)..=(ent - 1).div_euclid(DAY)).all(|d| sp.day_ok(d));
    let (atr1, u15, u1) = if pre_ok {
        let sv32: Vec<f32> = b1.sv.iter().map(|&x| x as f32).collect();
        (
            atr_at(&b1, carry1, 14),
            f64::from(np_sum_f32(&sv32)),
            f64::from(sv32[14]),
        )
    } else {
        (f64::NAN, f64::NAN, f64::NAN)
    };
    if start1 + 15 * MIN > si.sig {
        notes.ref_after_sig = true;
    }
    if !pre_ok {
        notes.missing_days = true;
    }
    out.v.push(if pre_ok {
        scaled(atr1 / b1.c[14] as f64 * 1e4, 1000.0)
    } else {
        UNK
    });
    out.v.push(if pre_ok {
        scaled(u15 / 1000.0, 1.0)
    } else {
        UNK
    });

    // ── ST-C1: the first closed clock bar ──
    let mut bc_ms = [None; 3];
    for (bi, &(tfs, _)) in BARS.iter().enumerate() {
        let tfm = tfs * 1000;
        let start = (ent.div_euclid(tfm) - PRE_BARS) * tfm;
        let carry = carry_of(start);
        let bars = agg(sp, start, tfm, 16, carry, true);
        let s_k = start + PRE_BARS * tfm;
        let e_k = s_k + tfm;
        let ok = sp.day_ok(s_k.div_euclid(DAY))
            && sp.day_ok((e_k - 1).div_euclid(DAY))
            && e_k <= ISO_LAST_MS;
        let atr = atr_at(&bars, carry, 15);
        let c = bars.c[15];
        if ok && atr.is_finite() && atr > 0.0 {
            out.v.push(scaled((l8 - c) as f64 / atr, 1000.0));
            out.v.push(scaled((c - e8) as f64 / atr, 1000.0));
            bc_ms[bi] = Some(e_k);
        } else {
            out.v.push(UNK);
            out.v.push(UNK);
            notes.missing_days |= !ok;
        }
    }

    // ── ages of the first prints (1D) ──
    let post_t = &t[ie..j24];
    let post_p = &sp.p[ie..j24];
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
        out.v.push(a.map_or(NEVER_I32, |x| x as i32));
    }

    // ── the fire columns, in the order of `fire_names()` ──
    for m in bc_ms {
        out.f.push(ctx.fire(m));
    }
    for &tt in &AGES_S {
        out.f.push(
            ctx.fire(
                age_lt
                    .is_none_or(|a| a > tt * 1000)
                    .then_some(ent + tt * 1000),
            ),
        );
    }
    for &tt in &AGES_S {
        out.f.push(
            ctx.fire(
                age_f10
                    .is_none_or(|a| a > tt * 1000)
                    .then_some(ent + tt * 1000),
            ),
        );
    }
    for &tt in &AGES_S {
        let k = ie + t[ie..].partition_point(|&x| x <= ent + tt * 1000);
        let last = if k > ie { sp.p[k - 1] } else { p0 };
        out.f.push(ctx.fire((last > e8).then_some(ent + tt * 1000)));
    }

    // ── ST-C2: BTC bounce ──
    let ref_min = m_ent - 1;
    let mut cb = Vec::with_capacity(BTC_POST_MIN as usize + 2);
    for i in 0..BTC_POST_MIN + 2 {
        cb.push(btc.close(ref_min + i));
    }
    for d in BTC_D {
        for x in BTC_X {
            out.f.push(ctx.fire(bounce_fire(&cb, ref_min, d, x)));
        }
    }

    // ── the 1-s path of the entry-aligned bins (bin k = prints with age in (k s, k+1 s]) ──
    let n = ((end24 - ent) / 1000).max(0) as usize;
    sc.last.clear();
    sc.hi.clear();
    sc.lo.clear();
    sc.c0.clear();
    sc.c0.push(0.0);
    {
        let (mut j, mut carry, mut acc) = (ie, p0, 0.0f64);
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
    }
    let zmask = |last: i64, z: Option<i64>| -> bool {
        z.is_none_or(|z| last as f64 >= e8 as f64 * (1.0 + z as f64 / 1e4))
    };
    win_fill(&mut sc.w30, &sc.c0, &sc.lo, 30, &mut sc.dq);
    win_fill(&mut sc.w60, &sc.c0, &sc.lo, 60, &mut sc.dq);
    // E1 absorption (W = 30)
    for a in ABS_A {
        for (_, tol_bp, tol_atr) in ABS_TOL {
            for z in ZS {
                let mut fire = None;
                if pre_ok && u15 > 0.0 {
                    let r = u15 * 30.0 / 900.0;
                    let w = &sc.w30;
                    for j in 0..w.s.len() {
                        let kk = j + 29;
                        let flo = sc.lo[j] as f64;
                        let tol = if tol_atr > 0.0 {
                            tol_atr * atr1
                        } else {
                            flo * tol_bp / 1e4
                        };
                        if w.s[j] >= a as f64 * r
                            && (sc.lo[j] - w.rmin[j]) as f64 <= tol
                            && zmask(sc.last[kk], z)
                        {
                            fire = Some(ent + (kk as i64 + 1) * 1000);
                            break;
                        }
                    }
                }
                out.f.push(ctx.fire(fire));
            }
        }
    }
    // E2 the sell tape dies
    let die = |w: &Win, wn: i64, r: i64, z: Option<i64>, refv: f64, per: f64| -> Option<i64> {
        let rr = refv * wn as f64 / per;
        if !pre_ok || rr <= 0.0 {
            return None;
        }
        (0..w.s.len())
            .find(|&j| w.s[j] * (r as f64) < rr && zmask(sc.last[j + wn as usize - 1], z))
            .map(|j| ent + (j as i64 + wn) * 1000)
    };
    for wn in DIE_W {
        for r in DIE_R {
            for z in ZS {
                let w = if wn == 30 { &sc.w30 } else { &sc.w60 };
                out.f.push(ctx.fire(die(w, wn, r, z, u15, 900.0)));
            }
        }
    }
    out.f.push(ctx.fire(die(&sc.w30, 30, 3, None, u1, 60.0)));
    // flow burst: the flow factor of E1 alone
    for a in BURST_A {
        for wn in BURST_W {
            let w = if wn == 30 { &sc.w30 } else { &sc.w60 };
            let mut fire = None;
            if pre_ok && u15 > 0.0 {
                let r = u15 * wn as f64 / 900.0;
                fire = (0..w.s.len())
                    .find(|&j| w.s[j] >= a as f64 * r)
                    .map(|j| ent + (j as i64 + wn) * 1000);
            }
            out.f.push(ctx.fire(fire));
        }
    }

    // ── the stuck exit: no new favourable extreme for T s ──
    {
        let data_end = if t.is_empty() { ent } else { t[t.len() - 1] };
        let mut ext_t = Vec::new();
        let mut best = si.p0_tab;
        ext_t.push(ent);
        for (&tk, &pk) in t[ie..j24].iter().zip(&sp.p[ie..j24]) {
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
            out.f.push(ctx.fire(fire));
        }
    }

    // ── timers ──
    for tt in TIMERS_S {
        out.f.push(ctx.fire(Some(si.sig + tt * 1000)));
    }
    for tt in TIMERS_S {
        out.f.push(ctx.fire(Some(ent + tt * 1000)));
    }
    notes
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

/// Build `xcols.json` + `xcols.bin` for the table directory `dir` (written into the same directory).
pub fn build(dir: &Path, roots: &[PathBuf], threads: usize) -> Result<Report> {
    let t_start = Instant::now();
    let mut tb = Table::read(dir)?;
    tb.ticks = Vec::new();
    tb.fund = Vec::new();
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
    // BTC days
    let mut need: Vec<i64> = Vec::new();
    for si in ins.iter().flatten() {
        let m_ent = si.ent.div_euclid(MIN);
        for d in (m_ent - 1).div_euclid(1440)..=(m_ent + BTC_POST_MIN + 1).div_euclid(1440) {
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
        if si.is_some() {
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
                        local.push((i, ro, n.missing_days, n.ref_after_sig, n.p0_differs));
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
    for (i, ro, a, b, c) in results
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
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
    };
    write(dir, &meta, &rows)?;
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
    Ok(rep)
}

pub struct XcOpts {
    pub tables: Vec<PathBuf>,
    pub ticks: Vec<PathBuf>,
    pub threads: usize,
    /// Read the existing `xcols` of every table and check its rows against the table (`rows_key`), build nothing.
    pub check: bool,
}

/// `breakout xcols`: one `xcols` directory per table (written into the table directory).
pub fn run(o: XcOpts) -> Result<()> {
    if o.check {
        for d in &o.tables {
            let tb = Table::read(d)?;
            let x = Xcols::read(d)?;
            x.check_rows(&tb.sigs, &tb.meta.syms)?;
            println!(
                "xcols check ok {} rows {} cols {} fire columns {}",
                d.display(),
                x.meta.rows,
                x.meta.cols.len(),
                x.fire_cols().len()
            );
        }
        return Ok(());
    }
    if o.ticks.is_empty() {
        bail!("xcols: --ticks <store root> (repeatable, tried in order per coin-day)");
    }
    for d in &o.tables {
        let r = build(d, &o.ticks, o.threads)?;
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
    }
    Ok(())
}
