//! TK-1108: the portfolio part of a grid as an index space, and its decomposition into margin boxes. A walk of one portfolio config (`walk::walk::<true>`) also returns the region of the
//! numeric keys inside which every decision of the walk comes out the same (`walk::Margin`); every variant of the grid inside that region has exactly the same trades and metrics. So the grid is
//! covered by disjoint boxes (a walk per box, not per variant): the minimum corner of an uncovered rectangle is walked, its box is cut out, the rest of the rectangle is split into at most
//! `2 × axes` rectangles. The keys `reentry`, `busy`, `fu` are exact axes (a box holds one value of each). The result of every variant is the box's result, bit for bit.
//! TK-1112: `en` — the entry config of a batch (`batch.rs`) — is one more exact axis, kept FIRST: a box holds one config, and the rectangle search then decomposes the slice of every config
//! exactly as a run of that config alone does (the pieces split off along the first axis are whole slices), so the boxes, their `cells` and their metrics are those of the separate runs.
//! TK-1114 part S: `wt` — the stake weight column of the cell — is an exact axis too, kept LAST: the box search pops the piece split off along the last axis first, so the cells that differ in
//! `wt` only are walked one after the other, and the book's decisions (which do not read a weight) are made once for them (`walk.rs`, `WSlot`).

use super::mask::Entry;
use super::spec::{
    check_supported, path_value, weight_index, weight_names, Axis, PATH_CD, PATH_LN, WEIGHT_KEY,
    WEIGHT_ONE,
};
use super::walk::{Margin, PortC, AX_C, AX_M, AX_MM, AX_P, AX_SG, AX_W, AX_WW};
use crate::breakout::params::Params;
use anyhow::{bail, Result};

/// The most portfolio axes of a grid: the fourteen keys at once (`c m mm s_glob w ww p busy reentry fu en wt ln cd`; the eleventh to fourteenth are TK-1112's `en`, TK-1114's `wt` and the two rules
/// on past trades `ln`, `cd`; TK-1110's R4 spec uses ten).
pub const MAXAX: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PKey {
    C,
    M,
    Mm,
    Sg,
    W,
    Ww,
    P,
    Reentry,
    Busy,
    Fu,
    /// The entry config (TK-1112): a value is the index into the run's entry list.
    Mask,
    /// The stake weight column (TK-1114 part S): a value is `PortC::wt` — 0 for `one`, else 1 + the place in the run's weight list.
    Wt,
    /// A rule on past trades (TK-1114 part P): skip the next entry after N losses in a row; a value is `PortC::ln`.
    Ln,
    /// A rule on past trades: no entry for T after the close of a stop; a value is `PortC::cd_ms` (a spec gives minutes).
    Cd,
}

impl PKey {
    pub fn parse(k: &str) -> Option<PKey> {
        Some(match k {
            "c" => PKey::C,
            "m" => PKey::M,
            "mm" => PKey::Mm,
            "s_glob" => PKey::Sg,
            "w" => PKey::W,
            "ww" => PKey::Ww,
            "p" => PKey::P,
            "reentry" => PKey::Reentry,
            "busy" => PKey::Busy,
            "fu" => PKey::Fu,
            "en" => PKey::Mask,
            "wt" => PKey::Wt,
            PATH_LN => PKey::Ln,
            PATH_CD => PKey::Cd,
            _ => return None,
        })
    }
    /// The margin axis of a numeric key; `None` — an exact key.
    pub fn margin_axis(self) -> Option<usize> {
        match self {
            PKey::C => Some(AX_C),
            PKey::M => Some(AX_M),
            PKey::Mm => Some(AX_MM),
            PKey::Sg => Some(AX_SG),
            PKey::W => Some(AX_W),
            PKey::Ww => Some(AX_WW),
            PKey::P => Some(AX_P),
            _ => None,
        }
    }
    fn get(self, pc: &PortC) -> i64 {
        match self {
            PKey::C => pc.cool_ms,
            PKey::M => i64::from(pc.m_stops),
            PKey::Mm => pc.mm_ms,
            PKey::Sg => i64::from(pc.s_glob),
            PKey::W => pc.w_ms,
            PKey::Ww => pc.ww_ms,
            PKey::P => i64::from(pc.p),
            PKey::Reentry => i64::from(pc.reentry),
            PKey::Busy => i64::from(pc.busy),
            PKey::Fu => i64::from(pc.fu),
            PKey::Mask => i64::from(pc.mask),
            PKey::Wt => i64::from(pc.wt),
            PKey::Ln => i64::from(pc.ln),
            PKey::Cd => pc.cd_ms,
        }
    }
    fn set(self, pc: &mut PortC, v: i64) {
        match self {
            PKey::C => pc.cool_ms = v,
            PKey::M => pc.m_stops = v as u32,
            PKey::Mm => pc.mm_ms = v,
            PKey::Sg => pc.s_glob = v as u32,
            PKey::W => pc.w_ms = v,
            PKey::Ww => pc.ww_ms = v,
            PKey::P => pc.p = v as u32,
            PKey::Reentry => pc.reentry = v as u8,
            PKey::Busy => pc.busy = v != 0,
            PKey::Fu => pc.fu = v != 0,
            PKey::Mask => pc.mask = v as u16,
            PKey::Wt => pc.wt = v as u16,
            PKey::Ln => pc.ln = v as u32,
            PKey::Cd => pc.cd_ms = v,
        }
    }
}

/// One axis of the portfolio grid: the valid values in the order of the box search (numeric keys ascending), and where each one stands in the spec line (for ids and descriptions).
#[derive(Clone, Debug)]
pub struct PAx {
    pub key: PKey,
    pub name: String,
    pub vals: Vec<i64>,
    pub orig: Vec<u32>,
    pub texts: Vec<String>,
}

pub type Cell = [u16; MAXAX];

/// A hyper-rectangle of positions.
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub lo: Cell,
    pub hi: Cell,
}

impl Rect {
    pub fn count(&self, n: usize) -> u64 {
        (0..n)
            .map(|a| u64::from(self.hi[a] - self.lo[a]) + 1)
            .product()
    }
}

#[derive(Clone, Debug)]
pub struct PGrid {
    pub axes: Vec<PAx>,
    pub base: PortC,
    /// Variants of the grid as written in the spec (every value of every axis).
    pub np_all: u64,
    /// Stride of an axis in the id (over the spec order of its values).
    strides: Vec<u64>,
    /// `fu` needs `reentry = 0` when the entry config filters candidates: per entry config of the run (one element without an `en` axis).
    fu_live: Vec<bool>,
    /// The portfolio keys an entry config brings with it (`fu` of its entry line), per entry config of the run; empty without an `en` axis.
    ent_pc: Vec<PortC>,
    /// The weight columns of the `wt` axis, in order of first appearance, `one` left out (`PortC::wt = k` is the k-th, from 1); empty without a `wt` axis.
    wts: Vec<String>,
}

impl PGrid {
    /// `entries`: the entry configs of the run (the batch configs `en` picks from); `base` is the first of them (or the one `--entry`). An `en` axis, when there is one, is moved to the front.
    pub fn new(base: &Params, axes: &[Axis], entries: &[Entry]) -> Result<PGrid> {
        if axes.len() > MAXAX {
            bail!("at most {MAXAX} portfolio axes");
        }
        let base_pc = PortC::new(base)?;
        if axes.iter().filter(|a| a.key == "en").count() > 1 {
            bail!("the axis `en` is given twice");
        }
        for k in [PATH_LN, PATH_CD] {
            if axes.iter().filter(|a| a.key == k).count() > 1 {
                bail!("the axis `{k}` is given twice");
            }
        }
        if axes.iter().filter(|a| a.key == WEIGHT_KEY).count() > 1 {
            bail!("the axis `{WEIGHT_KEY}` is given twice");
        }
        let wts = weight_names(
            axes.iter()
                .filter(|a| a.key == WEIGHT_KEY)
                .flat_map(|a| a.vals.iter().map(String::as_str)),
        );
        let has_en = axes.iter().any(|a| a.key == "en");
        let ents: Vec<&Params> = if has_en {
            entries.iter().map(|e| &e.p).collect()
        } else {
            vec![base]
        };
        let mut order: Vec<&Axis> = axes.iter().filter(|a| a.key == "en").collect();
        let late = |k: &str| k == WEIGHT_KEY || k == PATH_LN || k == PATH_CD;
        order.extend(axes.iter().filter(|a| a.key != "en" && !late(&a.key)));
        order.extend(axes.iter().filter(|a| a.key == WEIGHT_KEY));
        order.extend(axes.iter().filter(|a| a.key == PATH_LN));
        order.extend(axes.iter().filter(|a| a.key == PATH_CD));
        let mut out = Vec::new();
        let mut np_all = 1u64;
        let mut lens = Vec::new();
        let (mut fu_live, mut ent_pc) = (vec![base.filt.on()], Vec::new());
        for a in order {
            let Some(key) = PKey::parse(&a.key) else {
                bail!("`{}` is not a portfolio key", a.key);
            };
            let mut vals: Vec<(i64, u32)> = Vec::new();
            if key == PKey::Mask {
                if entries.is_empty() {
                    bail!("the axis `en` needs the entry configs of a batch (`--entries <file>`)");
                }
                for (i, t) in a.vals.iter().enumerate() {
                    let Some(k) = entries.iter().position(|e| e.id == *t) else {
                        bail!(
                            "en={t}: not an entry config of --entries (first of {}: {})",
                            entries.len(),
                            entries
                                .iter()
                                .take(6)
                                .map(|e| e.id.as_str())
                                .collect::<Vec<_>>()
                                .join(", ")
                        );
                    };
                    if vals.iter().any(|x| x.0 == k as i64) {
                        bail!("en={t} is listed twice");
                    }
                    vals.push((k as i64, i as u32));
                }
                fu_live = entries.iter().map(|e| e.p.filt.on()).collect();
                for (k, e) in entries.iter().enumerate() {
                    let mut pc = PortC::new(&e.p)?;
                    pc.mask = k as u16;
                    ent_pc.push(pc);
                }
            } else if key == PKey::Wt {
                // a weight changes no field of the entry config nor of the exit: every value is valid for every entry config; its index is the place of the name in the run's list
                for (i, t) in a.vals.iter().enumerate() {
                    let Some(k) = weight_index(t, &wts) else {
                        bail!("wt={t}: not a weight column of the run");
                    };
                    if vals.iter().any(|x| x.0 == i64::from(k)) {
                        bail!("wt={t} is listed twice");
                    }
                    vals.push((i64::from(k), i as u32));
                }
            } else if key == PKey::Ln || key == PKey::Cd {
                // a rule on past trades changes no field of the entry config nor of the exit: every value is valid for every entry config
                for (i, t) in a.vals.iter().enumerate() {
                    let v = path_value(&a.key, t)?;
                    if vals.iter().any(|x| x.0 == v) {
                        bail!("{}={t} is listed twice", a.key);
                    }
                    vals.push((v, i as u32));
                }
            } else {
                for (i, t) in a.vals.iter().enumerate() {
                    let mut p = base.clone();
                    p.set(&a.key, t)?;
                    // a value is valid or not for each entry config of the run: `fu` needs a filter (`fa`), which only some of the configs have, and a line with `fu=1` takes no `reentry` — such
                    // a value stays on the axis and `valid` refuses it for the configs it is not valid for, as the run of one config leaves it off the axis. For any other key the entry
                    // configs must agree (nothing else is known to depend on them): a split run is asked for
                    let oks: Vec<bool> = ents
                        .iter()
                        .map(|e| {
                            let mut q = (*e).clone();
                            q.set(&a.key, t).is_ok() && q.validate().is_ok()
                        })
                        .collect();
                    if !matches!(a.key.as_str(), "fu" | "reentry")
                        && oks.iter().any(|&x| x != oks[0])
                    {
                        bail!(
                            "{}={t} is valid for some entry configs of the run and not for others: put them in separate runs",
                            a.key
                        );
                    }
                    if !oks.iter().any(|&x| x) {
                        continue;
                    }
                    check_supported(&p, base)?;
                    vals.push((key.get(&PortC::new(&p)?), i as u32));
                }
            }
            if key.margin_axis().is_some() {
                vals.sort();
            }
            np_all *= a.vals.len() as u64;
            lens.push(a.vals.len() as u64);
            out.push(PAx {
                key,
                name: a.key.clone(),
                vals: vals.iter().map(|x| x.0).collect(),
                orig: vals.iter().map(|x| x.1).collect(),
                texts: a.vals.clone(),
            });
        }
        let mut strides = vec![1u64; out.len()];
        for k in (0..out.len().saturating_sub(1)).rev() {
            strides[k] = strides[k + 1] * lens[k + 1];
        }
        Ok(PGrid {
            axes: out,
            base: base_pc,
            np_all,
            strides,
            fu_live,
            ent_pc,
            wts,
        })
    }

    /// The weight columns of the run: `PortC::wt = k` reads the k-th (from 1); `one` (0) is no column.
    pub fn wt_names(&self) -> &[String] {
        &self.wts
    }

    pub fn n_axes(&self) -> usize {
        self.axes.len()
    }

    /// Variants that survive the per-value validation (before the combined `fu` / `reentry` rule).
    pub fn np_kept(&self) -> u64 {
        self.axes.iter().map(|a| a.vals.len() as u64).product()
    }

    pub fn full(&self) -> Option<Rect> {
        let mut r = Rect {
            lo: [0; MAXAX],
            hi: [0; MAXAX],
        };
        for (k, a) in self.axes.iter().enumerate() {
            if a.vals.is_empty() {
                return None;
            }
            r.hi[k] = (a.vals.len() - 1) as u16;
        }
        Some(r)
    }

    pub fn portc(&self, cell: &Cell) -> PortC {
        let mut pc = self.base;
        for (k, a) in self.axes.iter().enumerate() {
            let v = a.vals[usize::from(cell[k])];
            if a.key == PKey::Mask {
                // the entry config first (it is the first axis): its own `fu`, then the axes of the spec over it
                pc = self.ent_pc[v as usize];
            } else {
                a.key.set(&mut pc, v);
            }
        }
        pc
    }

    /// The combined rule of the keys: `fu` needs a filter on the entry config and `reentry = 0`; a line that carries `fu=1` takes no `reentry` ≠ 0 whatever the axis `fu` says. (A run of one config
    /// never holds `fu` for a config without a filter, nor `reentry` ≠ 0 for a line with `fu=1` — those values are refused on the axis; in a run over entry configs they stay for the configs they
    /// are valid for and are refused here for the others.)
    pub fn valid(&self, pc: &PortC) -> bool {
        let m = usize::from(pc.mask);
        // the `fu` the entry line itself carries (a value of the axis `fu` overrides `pc.fu`, not this)
        let baked = self.ent_pc.get(m).map_or(self.base.fu, |e| e.fu);
        !((pc.fu && (!self.fu_live[m] || pc.reentry != 0)) || (baked && pc.reentry != 0))
    }

    /// The variant id of a cell of exit config `e` (the exit config is the slow index).
    pub fn id_of(&self, e: u64, cell: &Cell) -> u64 {
        let mut id = e * self.np_all;
        for (k, a) in self.axes.iter().enumerate() {
            id += u64::from(a.orig[usize::from(cell[k])]) * self.strides[k];
        }
        id
    }

    /// The portfolio config of variant `id` (the inverse of `id_of` on its portfolio part; TK-1112 part D): `None` when the id stands on a value the axis left out as invalid.
    pub fn portc_of_id(&self, id: u64) -> Option<PortC> {
        let mut rest = id % self.np_all;
        let mut cell: Cell = [0; MAXAX];
        for (k, a) in self.axes.iter().enumerate() {
            let i = (rest / self.strides[k]) as u32;
            rest %= self.strides[k];
            cell[k] = u16::try_from(a.orig.iter().position(|&o| o == i)?).ok()?;
        }
        Some(self.portc(&cell))
    }

    /// The text of a variant's portfolio keys (`key=value …`) from its id.
    pub fn describe(&self, id: u64) -> String {
        let mut rest = id % self.np_all;
        let mut s = String::new();
        for (k, a) in self.axes.iter().enumerate() {
            let i = (rest / self.strides[k]) as usize;
            rest %= self.strides[k];
            // `wt = one` alone says nothing (the engine's stake): the text of a run with it is the text of the run without
            if a.key == PKey::Wt && a.texts.len() == 1 && a.texts[0] == WEIGHT_ONE {
                continue;
            }
            s.push_str(&format!("{}={} ", a.name, a.texts[i]));
        }
        s.trim_end().to_string()
    }

    /// The box of walked cell `cell` inside rectangle `r` for the margin `mg`: numeric axes to the positions whose value lies in the bounds, exact axes to the cell itself.
    pub fn box_of(&self, r: &Rect, cell: &Cell, mg: &Margin) -> Rect {
        let mut b = *r;
        for (k, a) in self.axes.iter().enumerate() {
            match a.key.margin_axis() {
                Some(ax) => {
                    let (lo, hi) = (mg.lo[ax], mg.hi[ax]);
                    let mut p = usize::from(cell[k]);
                    while p > usize::from(r.lo[k]) && a.vals[p - 1] >= lo {
                        p -= 1;
                    }
                    b.lo[k] = p as u16;
                    let mut p = usize::from(cell[k]);
                    while p < usize::from(r.hi[k]) && a.vals[p + 1] <= hi {
                        p += 1;
                    }
                    b.hi[k] = p as u16;
                }
                None => {
                    b.lo[k] = cell[k];
                    b.hi[k] = cell[k];
                }
            }
        }
        b
    }

    /// The box of an invalid combination: exact axes at the cell, numeric axes whole.
    pub fn box_invalid(&self, r: &Rect, cell: &Cell) -> Rect {
        let mut b = *r;
        for (k, a) in self.axes.iter().enumerate() {
            if a.key.margin_axis().is_none() {
                b.lo[k] = cell[k];
                b.hi[k] = cell[k];
            }
        }
        b
    }

    /// `r` without `b` (b ⊆ r) as disjoint rectangles pushed on `out`.
    pub fn split(&self, r: &Rect, b: &Rect, out: &mut Vec<Rect>) {
        let mut cur = *r;
        for a in 0..self.axes.len() {
            if b.lo[a] > cur.lo[a] {
                let mut x = cur;
                x.hi[a] = b.lo[a] - 1;
                out.push(x);
            }
            if b.hi[a] < cur.hi[a] {
                let mut x = cur;
                x.lo[a] = b.hi[a] + 1;
                out.push(x);
            }
            cur.lo[a] = b.lo[a];
            cur.hi[a] = b.hi[a];
        }
    }
}
