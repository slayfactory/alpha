//! TK-1108: the per-signal table (`xgrid-table v1`, `kb/task/TK-1108/format.md`): types, binary reader / writer and the builder that runs inside `breakout tick`.
//!
//! One table = one window × one entry config. The builder walks the coin's tape after each lot's entry once and keeps only the ticks that can change what the
//! engine's position state machine does for any exit config of the supported set (`R`: raises `maxp`; `A`: a strict new minimum of the frame price inside a segment
//! that starts at the last `R` / `T` tick; `T`: the touch tick), each with its exit fill tick. Prices are integers (frame = `s·price`, ×1e8), no `f64` for price.

use super::index::LotIdx;
use crate::breakout::costs::leg_fee_bps;
use crate::breakout::data::{t0_ms, Sym, MIN_MS};
use crate::breakout::params::{Params, U_TP, U_TR};
use crate::breakout::tick::{
    entry_decision, exit_units, lot2_decision, lot2_dist, run_tick_skip, Cursor, EntryDec, Lot2Dec,
    RunOpts, TSig, TradeSrc, DAY_MS,
};
use crate::breakout::trade::{frac, ExitKind};
use crate::breakout::Side;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::Path;
use std::time::Instant;

use super::parwrite;

#[path = "table_map.rs"]
pub mod map;
pub use map::Col;

#[cfg(test)]
#[path = "table_map_tests.rs"]
mod table_map_tests;

/// `P42_XTIMES=1` (TK-1115): the timers of the table stages on stderr; no effect on any file.
pub fn xtimes() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("P42_XTIMES").is_some())
}

pub const MAGIC: [u8; 4] = *b"XGT1";
pub const VERSION: u32 = 1;
pub const NONE_SEQ: u32 = u32::MAX;

pub const F_DROPPED: u16 = 1;
pub const F_WOULD: u16 = 2;
pub const F_OWNKEY: u16 = 4;
pub const F_OWNED: u16 = 8;

pub const K_R: u8 = 1;
pub const K_A: u8 = 2;
pub const K_T: u8 = 4;

/// Exit kind codes (the table and the evaluator; `ExitKind` of the engine mapped once).
pub const X_STOP: u8 = 0;
pub const X_BE: u8 = 1;
pub const X_TRAIL: u8 = 2;
pub const X_FORCED: u8 = 3;
pub const X_RETURN: u8 = 5;
pub const X_TAKES: u8 = 13;
/// A rule column fired before the position's own exit (`xcols.rs`): the exit is the rule's own fill.
pub const X_RULE: u8 = 20;
pub const X_OTHER: u8 = 99;

pub fn kind_code(k: ExitKind) -> u8 {
    match k {
        ExitKind::HardStop => X_STOP,
        ExitKind::BreakEven => X_BE,
        ExitKind::Trail => X_TRAIL,
        ExitKind::Forced => X_FORCED,
        ExitKind::Return => X_RETURN,
        ExitKind::Takes => X_TAKES,
        ExitKind::TimeExit => X_RULE,
        _ => X_OTHER,
    }
}

/// `repr(C)`: the mapped table (`table_map.rs`) reads these rows straight out of the file; the offsets are asserted there at compile time.
#[derive(Clone, Debug, Default)]
#[repr(C)]
pub struct Sig {
    pub sig_ms: i64,
    pub lp: i64,
    pub unit_tp: i64,
    pub unit_tr: i64,
    pub ref_net: f64,
    pub ref_exit_ms: i64,
    pub level: u32,
    pub lot_lo: u32,
    pub kid: u32,
    pub ent_day: i32,
    pub sym: u16,
    pub flags: u16,
    pub ref_kind: u8,
}

pub const SIG_BYTES: usize = 72;

#[derive(Clone, Debug, Default)]
#[repr(C)]
pub struct Lot {
    pub present: u8,
    pub imm: u8,
    pub eod: u8,
    pub pre: u8,
    pub entry_ms: i64,
    pub p0: i64,
    pub e: i64,
    pub trig_ms: i64,
    pub last_ms: i64,
    pub last_p: i64,
    pub tick_lo: u32,
    pub tick_hi: u32,
    pub fund_lo: u32,
    pub fund_hi: u32,
}

pub const LOT_BYTES: usize = 68;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct XTick {
    pub seq: u32,
    pub kind: u8,
    pub ms: i64,
    pub p: i64,
    pub xseq: u32,
    pub xms: i64,
    pub xp: i64,
}

pub const TICK_BYTES: usize = 48;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Fnd {
    pub ms: i64,
    pub rate_e8: i64,
    pub mark: i64,
}

pub const FUND_BYTES: usize = 24;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Meta {
    pub format: String,
    pub window: String,
    pub t0_epoch_ms: i64,
    pub side: String,
    pub own_lo: String,
    pub own_hi: String,
    pub lat_ms: i64,
    pub latx_ms: i64,
    pub slip_bps: i64,
    pub x_side: bool,
    pub horizon_ms: i64,
    pub entry_line: String,
    pub graph: String,
    pub params_debug: String,
    pub n_sig: usize,
    pub n_dropped: usize,
    pub n_entry_rej: usize,
    pub n_units_bad: usize,
    pub n_lot: usize,
    pub n_tick: usize,
    pub n_fund: usize,
    pub n_at_horizon: usize,
    pub n_ref_mismatch_entry: usize,
    pub syms: Vec<String>,
}

/// `ticks` (and the arrays of the lot index) are `Col`s: a heap vector (a table being built, a batch view) or a slice of a mapped `xtable.xm` file (`table_map.rs`, zero-copy, shared by every clone). The row tables `sigs`,
/// `lots` and `fund` stay vectors: a few thousand rows per window (about 1 MB over the 16 windows of the benches), copied out of the map at open.
#[derive(Clone, Debug, Default)]
pub struct Table {
    /// The index of every lot's stored ticks (`index.rs`): derived from the ticks (`derive`) or, in a mapped table, read from the file.
    pub idx: Vec<LotIdx>,
    pub meta: Meta,
    pub sigs: Vec<Sig>,
    pub lots: Vec<Lot>,
    pub ticks: Col<XTick>,
    pub fund: Vec<Fnd>,
}

fn w32(b: &mut Vec<u8>, v: u32) {
    b.extend_from_slice(&v.to_le_bytes());
}
/// The rows of a table as bytes (`xtable.bin` and, but for the lot, the mapped copy): each row is `size` bytes, little endian, the padding zero. `o` is the row's slice, zeros to start with.
pub(super) fn enc_sig(s: &Sig, o: &mut [u8]) {
    o[0..8].copy_from_slice(&s.sig_ms.to_le_bytes());
    o[8..16].copy_from_slice(&s.lp.to_le_bytes());
    o[16..24].copy_from_slice(&s.unit_tp.to_le_bytes());
    o[24..32].copy_from_slice(&s.unit_tr.to_le_bytes());
    o[32..40].copy_from_slice(&s.ref_net.to_le_bytes());
    o[40..48].copy_from_slice(&s.ref_exit_ms.to_le_bytes());
    o[48..52].copy_from_slice(&s.level.to_le_bytes());
    o[52..56].copy_from_slice(&s.lot_lo.to_le_bytes());
    o[56..60].copy_from_slice(&s.kid.to_le_bytes());
    o[60..64].copy_from_slice(&s.ent_day.to_le_bytes());
    o[64..66].copy_from_slice(&s.sym.to_le_bytes());
    o[66..68].copy_from_slice(&s.flags.to_le_bytes());
    o[68] = s.ref_kind;
}

fn enc_lot(l: &Lot, o: &mut [u8]) {
    o[0..4].copy_from_slice(&[l.present, l.imm, l.eod, l.pre]);
    o[4..12].copy_from_slice(&l.entry_ms.to_le_bytes());
    o[12..20].copy_from_slice(&l.p0.to_le_bytes());
    o[20..28].copy_from_slice(&l.e.to_le_bytes());
    o[28..36].copy_from_slice(&l.trig_ms.to_le_bytes());
    o[36..44].copy_from_slice(&l.last_ms.to_le_bytes());
    o[44..52].copy_from_slice(&l.last_p.to_le_bytes());
    o[52..56].copy_from_slice(&l.tick_lo.to_le_bytes());
    o[56..60].copy_from_slice(&l.tick_hi.to_le_bytes());
    o[60..64].copy_from_slice(&l.fund_lo.to_le_bytes());
    o[64..68].copy_from_slice(&l.fund_hi.to_le_bytes());
}

pub(super) fn enc_tick(t: &XTick, o: &mut [u8]) {
    o[0..4].copy_from_slice(&t.seq.to_le_bytes());
    o[4] = t.kind;
    o[8..16].copy_from_slice(&t.ms.to_le_bytes());
    o[16..24].copy_from_slice(&t.p.to_le_bytes());
    o[24..28].copy_from_slice(&t.xseq.to_le_bytes());
    o[32..40].copy_from_slice(&t.xms.to_le_bytes());
    o[40..48].copy_from_slice(&t.xp.to_le_bytes());
}

pub(super) fn enc_fund(f: &Fnd, o: &mut [u8]) {
    o[0..8].copy_from_slice(&f.ms.to_le_bytes());
    o[8..16].copy_from_slice(&f.rate_e8.to_le_bytes());
    o[16..24].copy_from_slice(&f.mark.to_le_bytes());
}

/// `rows` as consecutive `size`-byte rows of `b` (`rows.len() * size` bytes), by the encoder `enc`.
pub(super) fn enc_rows<T>(b: &mut [u8], rows: &[T], size: usize, enc: fn(&T, &mut [u8])) {
    for (r, o) in rows.iter().zip(b.chunks_exact_mut(size)) {
        enc(r, o);
    }
}

struct Rd<'a> {
    b: &'a [u8],
    o: usize,
}

impl<'a> Rd<'a> {
    fn arr<const N: usize>(&mut self) -> [u8; N] {
        let mut a = [0u8; N];
        a.copy_from_slice(&self.b[self.o..self.o + N]);
        self.o += N;
        a
    }
    fn i64(&mut self) -> i64 {
        i64::from_le_bytes(self.arr())
    }
    fn f64(&mut self) -> f64 {
        f64::from_le_bytes(self.arr())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.arr())
    }
    fn i32(&mut self) -> i32 {
        i32::from_le_bytes(self.arr())
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.arr())
    }
    fn u8(&mut self) -> u8 {
        let v = self.b[self.o];
        self.o += 1;
        v
    }
    fn skip(&mut self, n: usize) {
        self.o += n;
    }
}

impl Table {
    /// `xtable.json` + `xtable.bin` into `dir`, then the mapped copy `xtable.xm` (`table_map.rs`; the derived form the evaluator opens without a parse). A map left from an earlier write
    /// is removed first, so a write that stops half way never leaves a map beside a newer `xtable.bin`.
    pub fn write(&self, dir: &Path) -> Result<()> {
        self.write_with(dir, 1)
    }

    /// `write` with `threads` workers for the two big files (`parwrite.rs`): the same bytes for any number of workers.
    pub fn write_with(&self, dir: &Path, threads: usize) -> Result<()> {
        let t0 = Instant::now();
        let json = self.write_bin_with(dir, threads)?;
        let t1 = Instant::now();
        map::write_map_with(dir, self, &json, threads)?;
        if xtimes() {
            eprintln!(
                "xtimes table write: bin {:.3} s, map {:.3} s ({threads} threads)",
                (t1 - t0).as_secs_f64(),
                t1.elapsed().as_secs_f64()
            );
        }
        Ok(())
    }

    /// The old format only (`xtable.json` + `xtable.bin`); returns the bytes of the json (what the map's header is tied to).
    pub fn write_bin(&self, dir: &Path) -> Result<Vec<u8>> {
        self.write_bin_with(dir, 1)
    }

    /// `write_bin` with `threads` workers: the file is the bytes of `body_bytes`, cut into pieces that the workers encode and write (`parwrite.rs`).
    pub fn write_bin_with(&self, dir: &Path, threads: usize) -> Result<Vec<u8>> {
        self.write_bin_cfg(dir, &parwrite::Cfg::of(threads))
    }

    pub(super) fn write_bin_cfg(&self, dir: &Path, cfg: &parwrite::Cfg) -> Result<Vec<u8>> {
        fs::create_dir_all(dir)?;
        map::remove_map(dir)?;
        let mut m = self.meta.clone();
        m.n_sig = self.sigs.len();
        m.n_lot = self.lots.len();
        m.n_tick = self.ticks.len();
        m.n_fund = self.fund.len();
        let json = serde_json::to_vec_pretty(&m)?;
        fs::write(dir.join("xtable.json"), &json)?;
        let t0 = Instant::now();
        let f = fs::File::create(dir.join("xtable.bin"))?;
        // the pieces: the header, then the signal rows, the lots, the ticks and the funding rows, each cut into runs of rows
        let head = self.body_head();
        let mut at = head.len() as u64;
        let mut pieces = vec![parwrite::Piece {
            off: 0,
            len: head.len(),
        }];
        let mut what: Vec<(u8, usize, usize)> = vec![(0, 0, 0)];
        for (kind, n, size) in [
            (1u8, self.sigs.len(), SIG_BYTES),
            (2, self.lots.len(), LOT_BYTES),
            (3, self.ticks.len(), TICK_BYTES),
            (4, self.fund.len(), FUND_BYTES),
        ] {
            for (p, first, k) in parwrite::cut(at, n, size, cfg.piece) {
                pieces.push(p);
                what.push((kind, first, k));
            }
            at += (n * size) as u64;
        }
        f.set_len(at)?;
        let fill = |i: usize, b: &mut [u8]| {
            let (kind, first, k) = what[i];
            match kind {
                0 => b.copy_from_slice(&head),
                1 => enc_rows(b, &self.sigs[first..first + k], SIG_BYTES, enc_sig),
                2 => enc_rows(b, &self.lots[first..first + k], LOT_BYTES, enc_lot),
                3 => enc_rows(b, &self.ticks[first..first + k], TICK_BYTES, enc_tick),
                _ => enc_rows(b, &self.fund[first..first + k], FUND_BYTES, enc_fund),
            }
        };
        parwrite::write_pieces(&f, &pieces, cfg, &fill)?;
        if xtimes() {
            eprintln!(
                "xtimes table bin: file {:.3} s ({} bytes, {} pieces, {} threads)",
                t0.elapsed().as_secs_f64(),
                at,
                pieces.len(),
                cfg.threads
            );
        }
        Ok(json)
    }

    /// The first 24 bytes of `xtable.bin`: the magic, the version and the four counts.
    fn body_head(&self) -> Vec<u8> {
        let mut b: Vec<u8> = Vec::with_capacity(24);
        b.extend_from_slice(&MAGIC);
        w32(&mut b, VERSION);
        w32(&mut b, self.sigs.len() as u32);
        w32(&mut b, self.lots.len() as u32);
        w32(&mut b, self.ticks.len() as u32);
        w32(&mut b, self.fund.len() as u32);
        b
    }

    /// The bytes of `xtable.bin`: the magic, the counts, the signal rows, the lots, the ticks, the funding rows (also the payload of a row-cache record, `rowcache.rs`).
    pub fn body_bytes(&self) -> Vec<u8> {
        let mut b: Vec<u8> = Vec::with_capacity(
            32 + self.sigs.len() * SIG_BYTES
                + self.lots.len() * LOT_BYTES
                + self.ticks.len() * TICK_BYTES
                + self.fund.len() * FUND_BYTES,
        );
        b.extend_from_slice(&self.body_head());
        for (n, size) in [
            (self.sigs.len(), SIG_BYTES),
            (self.lots.len(), LOT_BYTES),
            (self.ticks.len(), TICK_BYTES),
            (self.fund.len(), FUND_BYTES),
        ] {
            let at = b.len();
            b.resize(at + n * size, 0);
        }
        let mut o = 24;
        let n = self.sigs.len() * SIG_BYTES;
        enc_rows(&mut b[o..o + n], &self.sigs, SIG_BYTES, enc_sig);
        o += n;
        let n = self.lots.len() * LOT_BYTES;
        enc_rows(&mut b[o..o + n], &self.lots, LOT_BYTES, enc_lot);
        o += n;
        let n = self.ticks.len() * TICK_BYTES;
        enc_rows(&mut b[o..o + n], &self.ticks, TICK_BYTES, enc_tick);
        o += n;
        let n = self.fund.len() * FUND_BYTES;
        enc_rows(&mut b[o..o + n], &self.fund, FUND_BYTES, enc_fund);
        b
    }

    /// A table directory: the mapped copy `xtable.xm` when there is one (zero-copy, no parse, the lot index stored; a copy that does not belong to `xtable.bin` / `xtable.json` is refused,
    /// not used — convert again with `breakout xmap`), otherwise the old files (parse and derive the lot index). `P42_XMAP=0` skips the map.
    pub fn read(dir: &Path) -> Result<Table> {
        let json = fs::read(dir.join("xtable.json")).with_context(|| dir.display().to_string())?;
        let meta: Meta = serde_json::from_slice(&json)?;
        if let Some(t) = map::open(dir, &meta, &json)? {
            return Ok(t);
        }
        Table::read_bin(dir, meta)
    }

    /// The old files only: `xtable.bin` parsed into heap columns, the lot index derived.
    pub fn read_bin(dir: &Path, meta: Meta) -> Result<Table> {
        let mut tb = Table::parse_bin(dir, meta)?;
        tb.derive();
        Ok(tb)
    }

    /// `xtable.bin` parsed into heap columns; no lot index (the converter derives it itself).
    pub fn parse_bin(dir: &Path, meta: Meta) -> Result<Table> {
        let b = fs::read(dir.join("xtable.bin")).with_context(|| dir.display().to_string())?;
        Table::from_body(&b, meta, &dir.display().to_string())
    }

    /// A table from the bytes of `xtable.bin` (`body_bytes`); `what` names the source in an error.
    pub fn from_body(b: &[u8], meta: Meta, what: &str) -> Result<Table> {
        if b.len() < 24 || b[0..4] != MAGIC {
            bail!("{what}: not an xgrid table");
        }
        let mut r = Rd { b, o: 4 };
        let ver = r.u32();
        if ver != VERSION {
            bail!("{what}: table version {ver}, expected {VERSION}");
        }
        let (ns, nl, nt, nf) = (
            r.u32() as usize,
            r.u32() as usize,
            r.u32() as usize,
            r.u32() as usize,
        );
        let want = 24 + ns * SIG_BYTES + nl * LOT_BYTES + nt * TICK_BYTES + nf * FUND_BYTES;
        if b.len() != want {
            bail!("{what}: size {} != {want}", b.len());
        }
        let mut sigs = Vec::with_capacity(ns);
        for _ in 0..ns {
            let mut s = Sig {
                sig_ms: r.i64(),
                lp: r.i64(),
                unit_tp: r.i64(),
                unit_tr: r.i64(),
                ref_net: r.f64(),
                ref_exit_ms: r.i64(),
                level: r.u32(),
                lot_lo: r.u32(),
                kid: r.u32(),
                ent_day: r.i32(),
                sym: r.u16(),
                flags: r.u16(),
                ref_kind: 0,
            };
            s.ref_kind = r.u8();
            r.skip(3);
            sigs.push(s);
        }
        let mut lots = Vec::with_capacity(nl);
        for _ in 0..nl {
            let (present, imm, eod, pre) = (r.u8(), r.u8(), r.u8(), r.u8());
            lots.push(Lot {
                present,
                imm,
                eod,
                pre,
                entry_ms: r.i64(),
                p0: r.i64(),
                e: r.i64(),
                trig_ms: r.i64(),
                last_ms: r.i64(),
                last_p: r.i64(),
                tick_lo: r.u32(),
                tick_hi: r.u32(),
                fund_lo: r.u32(),
                fund_hi: r.u32(),
            });
        }
        let mut ticks = Vec::with_capacity(nt);
        for _ in 0..nt {
            let seq = r.u32();
            let kind = r.u8();
            r.skip(3);
            let ms = r.i64();
            let p = r.i64();
            let xseq = r.u32();
            r.skip(4);
            let xms = r.i64();
            let xp = r.i64();
            ticks.push(XTick {
                seq,
                kind,
                ms,
                p,
                xseq,
                xms,
                xp,
            });
        }
        let mut fund = Vec::with_capacity(nf);
        for _ in 0..nf {
            fund.push(Fnd {
                ms: r.i64(),
                rate_e8: r.i64(),
                mark: r.i64(),
            });
        }
        Ok(Table {
            meta,
            sigs,
            lots,
            ticks: ticks.into(),
            fund,
            ..Table::default()
        })
    }

    /// The index of every lot (`LotIdx::build`), for the segment and the event kernel.
    pub fn derive(&mut self) {
        self.idx = build_idx(&self.lots, &self.ticks);
    }

    /// The index of lot `i` and of the lot after it (the second lot of the signal).
    pub fn idx_of(&self, i: usize) -> (&LotIdx, &LotIdx) {
        (&self.idx[i], self.idx.get(i + 1).unwrap_or(&self.idx[i]))
    }
}

/// The index of every lot of a table (an absent lot has the empty default).
pub fn build_idx(lots: &[Lot], ticks: &[XTick]) -> Vec<LotIdx> {
    build_idx_with(lots, ticks, (1, 0))
}

/// `build_idx` on `threads` threads once there are `min_ticks` ticks (a lot's index depends on its own ticks only): the same vector for any number of threads.
pub fn build_idx_with(
    lots: &[Lot],
    ticks: &[XTick],
    (threads, min_ticks): (usize, usize),
) -> Vec<LotIdx> {
    let one = |l: &Lot| {
        if l.present != 0 {
            LotIdx::build(l, &ticks[l.tick_lo as usize..l.tick_hi as usize])
        } else {
            LotIdx::default()
        }
    };
    if threads <= 1 || ticks.len() < min_ticks {
        return lots.iter().map(one).collect();
    }
    crate::breakout::par_map(lots, threads, one)
}

/// End of a lot's walk.
#[derive(Clone, Copy, Debug, Default)]
pub struct TapeEnd {
    pub last_ms: i64,
    pub last_p: i64,
    pub eod: bool,
    pub unres: bool,
}

/// Walk the tape after an entry and keep the compressed ticks (see the module header). `next` is the engine's tape closure (`(ms, price, is_buyer_maker)`); ticks with
/// `ms ≤ entry_ms` are skipped as `sim_fill` does. `s` = side sign, `p0` frame price before slippage (the engine's initial `maxp`), `lp` frame level price.
#[allow(clippy::too_many_arguments)]
pub fn walk_tape(
    next: &mut dyn FnMut() -> Option<(i64, i64, bool)>,
    entry_ms: i64,
    s: i64,
    (p0, lp, pre): (i64, i64, bool),
    (latx, x_side): (i64, bool),
    end_ms: i64,
    out: &mut Vec<XTick>,
) -> TapeEnd {
    let x_bm = s > 0;
    let base = out.len();
    let mut maxp = p0;
    let mut segmin = i64::MAX;
    // `pre`: the level was touched between the signal and the fill (`rp`, TK-787) — the lot starts as touched
    let mut touched = pre;
    let mut seq: u32 = 0;
    let mut last = (entry_ms, p0);
    let mut queue: VecDeque<usize> = VecDeque::new();
    let mut unres = false;
    let mut eod = true;
    while let Some((ms, px, bm)) = next() {
        if ms <= entry_ms {
            continue;
        }
        if ms > end_ms {
            unres = true;
            eod = false;
            break;
        }
        let p = s * px;
        last = (ms, p);
        let is_r = p > maxp;
        let is_t = !touched && p >= lp;
        if is_t {
            touched = true;
        }
        let mut store = seq == 0;
        if is_r || is_t || p < segmin {
            segmin = p;
            store = true;
        }
        let mut kind = 0u8;
        if is_r {
            kind |= K_R;
            maxp = p;
        }
        if is_t {
            kind |= K_T;
        }
        if kind == 0 && store {
            kind = K_A;
        }
        if store {
            queue.push_back(out.len());
            out.push(XTick {
                seq,
                kind,
                ms,
                p,
                xseq: NONE_SEQ,
                xms: 0,
                xp: 0,
            });
        }
        // exit fills: the first tick on the exit side not earlier than trigger + latx (the trigger tick itself only when latx = 0)
        if !x_side || bm == x_bm {
            while let Some(&q) = queue.front() {
                if out[q].ms + latx <= ms {
                    out[q].xseq = seq;
                    out[q].xms = ms;
                    out[q].xp = p;
                    queue.pop_front();
                } else {
                    break;
                }
            }
        }
        seq += 1;
    }
    let _ = base;
    TapeEnd {
        last_ms: last.0,
        last_p: last.1,
        eod,
        unres,
    }
}

/// Inputs of the table builder (one window, one entry config).
pub struct BuildIn<'a> {
    pub syms: &'a [Sym],
    pub src: &'a dyn TradeSrc,
    pub side: Side,
    pub p: &'a Params,
    pub sigs: &'a [TSig],
    pub skip: Option<&'a HashSet<(u16, i64)>>,
    pub window: String,
    pub own: (String, String),
    pub graph: String,
    pub entry_line: String,
    pub horizon_ms: i64,
    /// The run's base config and an optional file of engine cell lines for the in-process reference (`xref-<cell>.csv`, full-precision money).
    pub base: &'a Params,
    pub cells: Option<std::path::PathBuf>,
}

fn epoch_day(ms: i64) -> i32 {
    (ms.div_euclid(DAY_MS)) as i32
}

/// Lot walk from the engine's tape cursor.
fn walk_lot(
    inp: &BuildIn,
    sym: &Sym,
    t: &mut Table,
    (entry_ms, p0, e): (i64, i64, i64),
    lp: i64,
    rp_from: (usize, usize),
) -> Lot {
    let s = inp.side.s();
    let ex = &inp.p.exit;
    let day = (entry_ms.max(0) / DAY_MS) as usize;
    let base = day as i64 * DAY_MS;
    let idx = inp.src.day(&sym.name, day).map_or(0, |v| {
        v.partition_point(|x| base + i64::from(x.off()) <= entry_ms)
    });
    let mut cur = Cursor::new(inp.src, &sym.name, day, idx);
    let tick_lo = t.ticks.len() as u32;
    // TK-787 (`rp`): a trade at or beyond the level between the signal and this fill — the engine's `pre_touch` (ticks from the signal's place up to `entry_ms` inclusive)
    let pre = ex.rt_p && {
        let mut c0 = Cursor::new(inp.src, &sym.name, rp_from.0, rp_from.1);
        let mut hit = false;
        while let Some((ms, px, _)) = c0.next_tick() {
            if ms > entry_ms {
                break;
            }
            if s * px >= lp {
                hit = true;
                break;
            }
        }
        hit
    };
    let end = walk_tape(
        &mut || cur.next_tick(),
        entry_ms,
        s,
        (p0, lp, pre),
        (ex.lat_exit_ms, ex.x_side),
        entry_ms + inp.horizon_ms,
        &mut t.ticks.vec_mut(),
    );
    let tick_hi = t.ticks.len() as u32;
    let fund_lo = t.fund.len() as u32;
    for f in &sym.fund {
        let fms = i64::from(f.min) * MIN_MS;
        if fms > entry_ms && fms <= end.last_ms {
            t.fund.push(Fnd {
                ms: fms,
                rate_e8: f.rate_e8,
                mark: f.mark,
            });
        }
    }
    let fund_hi = t.fund.len() as u32;
    Lot {
        present: 1,
        imm: 0,
        eod: u8::from(end.eod),
        pre: u8::from(pre),
        entry_ms,
        p0,
        e,
        trig_ms: entry_ms,
        last_ms: end.last_ms,
        last_p: end.last_p,
        tick_lo,
        tick_hi,
        fund_lo,
        fund_hi,
    }
}

/// The table of one window and one entry config. Refuses entry paths the table cannot represent (`mk`, `ek`, `xb`, `e1t`, the old entry, line signals, the ladder).
pub fn build(inp: &BuildIn) -> Result<Table> {
    let p = inp.p;
    let ex = &p.exit;
    if RunOpts::of(p) != RunOpts::default() {
        bail!("xgrid table: entry paths mk / ek / xb are not representable (lot 2 and the fill differ)");
    }
    if ex.e1t != 0
        || ex.lq != 0
        || ex.e2t > 0
        || ex.e2x_bp > 0
        || ex.x2 > 0
        || ex.x2c > 0
        || ex.gk > 0
        || ex.e1b_pm > 0
    {
        bail!("xgrid table: e1t / lq / e2t / e2x / x2 / x2c / gk / e1b are not representable");
    }
    if !ex.tape_entry() {
        bail!("xgrid table: needs the tape entry (ew > 0)");
    }
    if p.port.pr != 0 || p.port.pw_ms != 0 {
        bail!("xgrid table: pr / pw are not representable");
    }
    let side = inp.side;
    let s = side.s();
    let mut t = Table::default();
    let mut kids: HashMap<u64, u32> = HashMap::new();
    let t0 = t0_ms();
    for sg in inp.sigs {
        if sg.lx != 0 {
            bail!("xgrid table: line signals (jw) are not representable");
        }
        let sym = &inp.syms[usize::from(sg.sym)];
        let dropped = inp.skip.is_some_and(|k| k.contains(&(sg.sym, sg.ms)));
        let units = exit_units(sym, ex, sg.t as usize);
        let key =
            (u64::from(sg.sym) << 32) | u64::from(sg.level) | if sg.sw.own { 1 << 31 } else { 0 };
        let nk = kids.len() as u32;
        let kid = *kids.entry(key).or_insert(nk);
        let mut flags = if sg.sw.own { F_OWNKEY } else { 0 };
        if dropped {
            let would = units.ok(ex, false)
                && !matches!(
                    entry_decision(inp.src, sym, side, sg, ex),
                    EntryDec::Reject(_)
                );
            flags |= F_DROPPED | if would { F_WOULD } else { 0 };
            t.sigs.push(Sig {
                sig_ms: sg.ms,
                lp: sg.lp,
                ref_net: f64::NAN,
                level: sg.level,
                lot_lo: u32::MAX,
                kid,
                sym: sg.sym,
                flags,
                ..Sig::default()
            });
            t.meta.n_dropped += 1;
            continue;
        }
        if !units.ok(ex, false) {
            t.meta.n_units_bad += 1;
            continue;
        }
        let (ms, p0) = match entry_decision(inp.src, sym, side, sg, ex) {
            EntryDec::Fill { ms, p0 } => (ms, p0),
            EntryDec::Next => bail!("xgrid table: the old entry (ew = 0) is not representable"),
            EntryDec::Reject(_) => {
                t.meta.n_entry_rej += 1;
                continue;
            }
        };
        let slip = ex.slip_bps;
        let e = p0 + frac(p0.abs(), slip, 10_000);
        let lot_lo = t.lots.len() as u32;
        let rp_from = (usize::from(sg.day), sg.idx as usize + 1);
        let l1 = walk_lot(inp, sym, &mut t, (ms, p0, e), sg.lp, rp_from);
        t.lots.push(l1);
        // lot 2: the decision with lot 1 held open for ever; the evaluator applies the cancel rule against the lot-1 exit of each variant
        let mut l2 = Lot::default();
        if ex.split() {
            let d2 = lot2_dist(sg.lp, ex.e2_pm);
            let (dec, trig, _why) =
                lot2_decision(inp.src, sym, side, sg, ex, (ms, p0), i64::MAX, d2);
            if let Lot2Dec::Fill {
                ms: m2,
                p0: q0,
                immediate,
            } = dec
            {
                let e2 = q0 + frac(q0.abs(), slip, 10_000);
                l2 = walk_lot(inp, sym, &mut t, (m2, q0, e2), sg.lp, rp_from);
                l2.imm = u8::from(immediate);
                l2.trig_ms = if immediate { ms } else { trig };
            }
        }
        t.lots.push(l2);
        // the engine's own outcome of this signal alone under the base exit config (self-check column)
        let r = run_tick_skip(
            inp.syms,
            std::slice::from_ref(sg),
            side,
            (&p.exit, &p.port),
            inp.src,
            (RunOpts::of(p), None),
        );
        let (ref_net, ref_exit_ms, ref_kind) = match r.trades.first() {
            Some(tr) => {
                if tr.entry_ms != ms {
                    t.meta.n_ref_mismatch_entry += 1;
                }
                (tr.net, tr.exit_ms, kind_code(tr.kind))
            }
            None => (f64::NAN, 0, X_OTHER),
        };
        let ent_day = epoch_day(t0 + ms);
        let own = in_own(&inp.own, ent_day);
        t.sigs.push(Sig {
            sig_ms: sg.ms,
            lp: sg.lp,
            unit_tp: units.v[U_TP],
            unit_tr: units.v[U_TR],
            ref_net,
            ref_exit_ms,
            level: sg.level,
            lot_lo,
            kid,
            ent_day,
            sym: sg.sym,
            flags: flags | if own { F_OWNED } else { 0 },
            ref_kind,
        });
    }
    t.meta.n_at_horizon = t
        .lots
        .iter()
        .filter(|l| l.present != 0 && l.eod == 0)
        .count();
    t.meta.format = "xgrid-table v1".into();
    t.meta.window = inp.window.clone();
    t.meta.t0_epoch_ms = t0;
    t.meta.side = side.name().into();
    t.meta.own_lo = inp.own.0.clone();
    t.meta.own_hi = inp.own.1.clone();
    t.meta.lat_ms = ex.lat_ms;
    t.meta.latx_ms = ex.lat_exit_ms;
    t.meta.slip_bps = ex.slip_bps;
    t.meta.x_side = ex.x_side;
    t.meta.horizon_ms = inp.horizon_ms;
    t.meta.entry_line = inp.entry_line.clone();
    t.meta.graph = inp.graph.clone();
    t.meta.params_debug = format!("{p:?}");
    t.meta.syms = inp.syms.iter().map(|x| x.name.clone()).collect();
    let _ = s;
    let _ = leg_fee_bps(true);
    Ok(t)
}

/// Epoch day inside `own = (lo, hi)` (`YYYY-MM-DD`, inclusive); an empty `lo` owns every day.
pub fn in_own(own: &(String, String), epoch_day: i32) -> bool {
    let parse = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok();
    let d = i64::from(epoch_day);
    let base = chrono::NaiveDate::from_ymd_opt(1970, 1, 1).unwrap_or_default();
    let n = |x: chrono::NaiveDate| (x - base).num_days();
    match (parse(&own.0), parse(&own.1)) {
        (Some(lo), Some(hi)) => n(lo) <= d && d <= n(hi),
        _ => true,
    }
}

/// Hook of `breakout tick` (`P42_XTABLE=<dir>`): build the table of the variant and write it to `<dir>/<id>/`; with `P42_XCELLS=<file>` also the engine's own per-trade
/// result of every listed cell whose entry config equals the table's (`xref-<cell>.csv`, the reference of the trade-by-trade parity).
pub fn hook(dir: &Path, id: &str, inp: &BuildIn) -> Result<()> {
    let t = build(inp)?;
    let out = dir.join(id);
    t.write(&out)?;
    eprintln!(
        "xgrid table {id}: signals {} (dropped {}, entry rejected {}, units bad {}), lots {}, ticks {}, funding {}, lots whose tape reaches the horizon {}",
        t.sigs.len(),
        t.meta.n_dropped,
        t.meta.n_entry_rej,
        t.meta.n_units_bad,
        t.lots.len(),
        t.ticks.len(),
        t.fund.len(),
        t.meta.n_at_horizon
    );
    let Some(cf) = &inp.cells else {
        return Ok(());
    };
    let text = fs::read_to_string(cf).with_context(|| cf.display().to_string())?;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, pc) = crate::breakout::params::parse_variant_on(line, inp.base)?;
        if let Err(e) = super::spec::check_supported_xref(&pc, inp.p) {
            eprintln!("xgrid xref: cell {name} skipped: {e}");
            continue;
        }
        // `fu = 0`: the engine removes the dropped candidates from the stream before the portfolio (`filter_sigs`); `fu = 1`: they stay and use their level up (`skip_set`)
        let kept: Vec<TSig>;
        let (sigs, skip) = match inp.skip {
            Some(k) if !pc.filt.fu => {
                kept = inp
                    .sigs
                    .iter()
                    .filter(|sg| !k.contains(&(sg.sym, sg.ms)))
                    .copied()
                    .collect();
                (&kept[..], None)
            }
            sk => (inp.sigs, sk),
        };
        let r = run_tick_skip(
            inp.syms,
            sigs,
            inp.side,
            (&pc.exit, &pc.port),
            inp.src,
            (RunOpts::of(&pc), skip),
        );
        let mut s = String::from(
            "sym,level,sig_ms,entry_ms,exit_ms,entry_px_e8,kind,takes,gross,fees,funding,net\n",
        );
        for tr in &r.trades {
            s.push_str(&format!(
                "{},{},{},{},{},{},{},{},{:?},{:?},{:?},{:?}\n",
                inp.syms[usize::from(tr.sym)].name,
                tr.level,
                tr.sig_ms,
                tr.entry_ms,
                tr.exit_ms,
                tr.entry_px,
                tr.kind.name(),
                tr.takes,
                tr.gross,
                tr.fees,
                tr.funding,
                tr.net
            ));
        }
        fs::write(out.join(format!("xref-{name}.csv")), s)?;
    }
    Ok(())
}
