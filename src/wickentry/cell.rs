//! The cell of the R2 grid (`wick_r2.py`: `parse_cell`, `cell_name`): the leg window W of the rungs, the floor (the coin's own p15 floor in sigma, none, or a number of % of the price) and ONE slide gate
//! (none, the depth gate `d<v>` = the rung lies at most v units from the live centre, or the approach share `a<th>@<q>` = R_short / R_long >= th on the windows `q` = 0 / 1 / 2 = 5 / 30, 10 / 60, 20 / 120 s).
//! The string form is the Python's `W:floor:gate` (`60:2:a0.33@0`); the base of the CLI is `g2:` + that string.

use anyhow::{anyhow, bail, Result};

/// The approach-share windows (short, long) in s, `wick_r2.SHP`.
pub const SHP: [(usize, usize); 3] = [(5, 30), (10, 60), (20, 120)];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Floor {
    /// the coin's own p15 floor in sigma (the E1 base)
    P15,
    None,
    /// a floor in % of the price: a rung must lie at least that far from the live centre
    Pct(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gate {
    None,
    /// the rung lies at most `v` units (the burst unit of its instant) from the live centre
    Depth(f64),
    /// approach share R_short / R_long >= `th`
    Share {
        th: f64,
        q: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub w: usize,
    pub floor: Floor,
    pub gate: Gate,
}

/// `wick_r2.parse_cell`: `W:floor:gate`, floor `p15` | `none` | a number, gate `none` | `d<v>` | `a<th>@<q>`.
pub fn parse_cell(s: &str) -> Result<Cell> {
    let f: Vec<&str> = s.split(':').collect();
    let [w, fl, g] = f.as_slice() else {
        bail!("cell {s:?}: expected W:floor:gate");
    };
    let floor = match *fl {
        "p15" => Floor::P15,
        "none" => Floor::None,
        x => Floor::Pct(x.parse().map_err(|_| anyhow!("floor {x:?}"))?),
    };
    let gate = if *g == "none" {
        Gate::None
    } else if let Some(v) = g.strip_prefix('d') {
        Gate::Depth(v.parse().map_err(|_| anyhow!("gate {g:?}"))?)
    } else if let Some(r) = g.strip_prefix('a') {
        let (th, q) = r
            .split_once('@')
            .ok_or_else(|| anyhow!("gate {g:?}: no @q"))?;
        let q: usize = q.parse().map_err(|_| anyhow!("gate {g:?}: q"))?;
        if q >= SHP.len() {
            bail!("gate {g:?}: q must be 0, 1 or 2");
        }
        Gate::Share {
            th: th.parse().map_err(|_| anyhow!("gate {g:?}: th"))?,
            q,
        }
    } else {
        bail!("gate {g:?}");
    };
    Ok(Cell {
        w: w.parse().map_err(|_| anyhow!("W {w:?}"))?,
        floor,
        gate,
    })
}

/// The floor as the stored cell names write it: `p15`, `none`, `f2`.
pub fn floor_name(f: Floor) -> String {
    match f {
        Floor::P15 => "p15".into(),
        Floor::None => "none".into(),
        Floor::Pct(x) => format!("f{x}"),
    }
}

/// The gate as the stored cell names write it: `none`, `d10`, `a0.33@5/30`.
pub fn gate_name(g: Gate) -> String {
    match g {
        Gate::None => "none".into(),
        Gate::Depth(v) => format!("d{v}"),
        Gate::Share { th, q } => {
            let (a, b) = SHP.get(q).copied().unwrap_or((0, 0));
            format!("a{th}@{a}/{b}")
        }
    }
}

/// `wick_r2.cell_name`: `W60-f2-a0.33@5/30`.
pub fn cell_name(c: &Cell) -> String {
    format!("W{}-{}-{}", c.w, floor_name(c.floor), gate_name(c.gate))
}

/// The cell as the string of `parse_cell` (the base name of the CLI is `g2:` + this).
pub fn cell_spec(c: &Cell) -> String {
    let fl = match c.floor {
        Floor::P15 => "p15".to_string(),
        Floor::None => "none".to_string(),
        Floor::Pct(x) => format!("{x}"),
    };
    let g = match c.gate {
        Gate::None => "none".to_string(),
        Gate::Depth(v) => format!("d{v}"),
        Gate::Share { th, q } => format!("a{th}@{q}"),
    };
    format!("{}:{}:{}", c.w, fl, g)
}

/// The windows of the grid of R2 (`wick_r2_agg.WS`, `FLOORS`, `GATES`): W 10 / 20 / 30 / 60 s, floor none / 1 / 2 / 3 %, 9 gates.
pub const GRID_W: [usize; 4] = [10, 20, 30, 60];
pub const GRID_FLOORS: [Floor; 4] = [
    Floor::None,
    Floor::Pct(1.0),
    Floor::Pct(2.0),
    Floor::Pct(3.0),
];

pub fn grid_gates() -> Vec<Gate> {
    let mut g = vec![Gate::None, Gate::Depth(10.0), Gate::Depth(15.0)];
    for q in 0..3 {
        for th in [0.2, 0.33] {
            g.push(Gate::Share { th, q });
        }
    }
    g
}
