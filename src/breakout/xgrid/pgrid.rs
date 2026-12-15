//! TK-1108: the portfolio part of a grid as an index space, and its decomposition into margin boxes. A walk of one portfolio config (`walk::walk::<true>`) also returns the region of the
//! numeric keys inside which every decision of the walk comes out the same (`walk::Margin`); every variant of the grid inside that region has exactly the same trades and metrics. So the grid is
//! covered by disjoint boxes (a walk per box, not per variant): the minimum corner of an uncovered rectangle is walked, its box is cut out, the rest of the rectangle is split into at most
//! `2 × axes` rectangles. The keys `reentry`, `busy`, `fu` are exact axes (a box holds one value of each). The result of every variant is the box's result, bit for bit.

use super::spec::{check_supported, Axis};
use super::walk::{Margin, PortC, AX_C, AX_M, AX_MM, AX_P, AX_SG, AX_W, AX_WW};
use crate::breakout::params::Params;
use anyhow::{bail, Result};

pub const MAXAX: usize = 10;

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
    /// `fu` needs `reentry = 0` (the base config filters candidates).
    fu_live: bool,
}

impl PGrid {
    pub fn new(base: &Params, axes: &[Axis]) -> Result<PGrid> {
        if axes.len() > MAXAX {
            bail!("at most {MAXAX} portfolio axes");
        }
        let base_pc = PortC::new(base)?;
        let mut out = Vec::new();
        let mut np_all = 1u64;
        let mut lens = Vec::new();
        for a in axes {
            let Some(key) = PKey::parse(&a.key) else {
                bail!("`{}` is not a portfolio key", a.key);
            };
            let mut vals: Vec<(i64, u32)> = Vec::new();
            for (i, t) in a.vals.iter().enumerate() {
                let mut p = base.clone();
                p.set(&a.key, t)?;
                if p.validate().is_err() {
                    continue;
                }
                check_supported(&p, base)?;
                vals.push((key.get(&PortC::new(&p)?), i as u32));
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
        let mut strides = vec![1u64; axes.len()];
        for k in (0..axes.len().saturating_sub(1)).rev() {
            strides[k] = strides[k + 1] * lens[k + 1];
        }
        Ok(PGrid {
            axes: out,
            base: base_pc,
            np_all,
            strides,
            fu_live: base.filt.on(),
        })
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
            a.key.set(&mut pc, a.vals[usize::from(cell[k])]);
        }
        pc
    }

    /// The combined rule of the keys: `fu` needs `reentry = 0` when the candidates are filtered.
    pub fn valid(&self, pc: &PortC) -> bool {
        !(self.fu_live && pc.fu && pc.reentry != 0)
    }

    /// The variant id of a cell of exit config `e` (the exit config is the slow index).
    pub fn id_of(&self, e: u64, cell: &Cell) -> u64 {
        let mut id = e * self.np_all;
        for (k, a) in self.axes.iter().enumerate() {
            id += u64::from(a.orig[usize::from(cell[k])]) * self.strides[k];
        }
        id
    }

    /// The text of a variant's portfolio keys (`key=value …`) from its id.
    pub fn describe(&self, id: u64) -> String {
        let mut rest = id % self.np_all;
        let mut s = String::new();
        for (k, a) in self.axes.iter().enumerate() {
            let i = (rest / self.strides[k]) as usize;
            rest %= self.strides[k];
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
