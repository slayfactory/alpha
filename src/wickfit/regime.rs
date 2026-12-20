//! TK-1125 trend filter (`kb/task/TK-1125/trend-filter/SPEC.md`, decision В-343): the regime measures, the cell grid and the verdict at a print. Rule В-339: computing code is Rust.
//!
//! Owner: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «у нас конвенция скорости».
//!
//! What this module is: the causal features of a coin's minute bars (spec § 3), the per-coin thresholds from the fit period, the grid of the cells (spec § 4) and the verdict of one cell at one gate minute. What it is not:
//! the file layer (the fills file in, one filtered fills file per cell out) is `regime_run.rs`, the controls are `wickwalk::blocknull`, the labels are `wickwalk::regimelabels`.
//!
//! **ONE table.** Every formula constant is in [`CONSTS`], every grid in [`GRID`]: a change of the critic's is an edit of the table, not of the code.
//!
//! Time. Array index `i` = the minute being formed (`i = k + DM`, `k` = minute index from `T0_MS`, the array holds one day in front for the NATR look-back, `bars::Minutes`). A feature at `i` reads the bars `< i` ONLY
//! (`natr_full[i]` = the mean TR of the 180 bars before bar `i` is the same convention). This is checked by [`feat_at`] on a store cut at `i` (E1, `regime_tests.rs`) and by `regime --e1 K` on the real store.
//!
//! Numbers: research statistics off the event path; `f64` throughout; windows by prefix sums (`R`, `P`, `r^2` free). An unknown feature (NaN) never refuses: [`Tri::U`].

use super::bars::{bad_into, natr_one, prefix_sums, true_range};
use super::regimeg::KWS;
use super::regimek::KMin;
use super::{DM, LOOK, NH, T0_MS};
use crate::wickwalk::num::{f32_from_f64, f64_from_usize};
use std::collections::{HashMap, VecDeque};

/// Every constant of the formulas (spec § 3 «Fixed constants»), in one place.
pub struct Consts {
    /// candles of the NATR window
    pub look: usize,
    /// days of the fit period before the month
    pub fit_days: usize,
    /// finite fit minutes a coin needs for a threshold
    pub n_min: usize,
    /// hours of the hour-sd window
    pub hour_sd_h: usize,
    /// finite hours the hour-sd window needs
    pub hour_sd_min: u32,
    /// minutes of the new-extreme run window
    pub run_min: usize,
    /// a spike bar: `TR >= spike_mult x NATR`
    pub spike_mult: f64,
    /// the drift floor of C3: `Y >= drift_floor`
    pub drift_floor: f64,
    /// the edge of a minute boundary, ms (spec § 2, check E9)
    pub edge_ms: i64,
    /// v6: days of one chunk of the Kalman store builder
    pub k_chunk_days: i64,
    /// v6: days of filter warm-up in front of a chunk
    pub k_warm_days: i64,
    /// v7 (spec § 3): a cell is degenerate when at least this share of its coins with a threshold have `Q` = the minimum of the fit values
    pub degen_share: f64,
    /// v7: the minimum tie mass at `Q` that `ties.csv` lists
    pub tie_report: f64,
    /// v8 (E8b): a v6 cell is a twin of a v5 cell when the Jaccard of their pooled refused sets is at least this in either month
    pub twin_jaccard: f64,
    /// v8 (§ 7): the seed of the per-cell permutation of the draw indices in the bars of `regimechoice`
    pub choice_seed: u64,
}

pub const CONSTS: Consts = Consts {
    look: LOOK,
    fit_days: 60,
    n_min: 20_000,
    hour_sd_h: 336,
    hour_sd_min: 200,
    run_min: 60,
    spike_mult: 5.0,
    drift_floor: 1.0,
    edge_ms: 1000,
    k_chunk_days: 5,
    k_warm_days: 1,
    degen_share: 0.10,
    tie_report: 0.05,
    twin_jaccard: 0.8,
    choice_seed: 0x7E57_1125,
};

/// The concepts of spec § 4.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    C1,
    C2,
    C3,
    C4,
    C5,
    C6,
    C7,
    C7c,
    C8,
    C8q,
    /// v6: the slope of the Kalman centre of the base (owner: two Kalman filters)
    K1,
    /// v6: the distance of the price from the centre over the window (distance x time away)
    K2,
    /// «flat with spikes» (`kb/task/TK-1125/flat-spikes/SPEC.md` § 3): keep the fills whose centre drift `Yk` is below the coin's quantile AND whose window before the fill's own minute holds `Sx_W >= s` spike bars
    Fs1,
    /// the same with the spikes of the newest `W` bars (`S_W`, the fill's own minute included): the ablation of «own wick»
    Fs2,
    /// price flat (`Y`, `ER` at the quantile) AND `Sx_W >= s`: the ablation of «flat measure»
    Fs3,
    /// reference half of Fs1 / Fs3: the spikes only, `Sx_W >= s`
    Spx,
    /// reference half of Fs2: the spikes only, `S_W >= s`
    Sp,
}

impl Kind {
    pub fn tag(self) -> &'static str {
        match self {
            Kind::C1 => "c1",
            Kind::C2 => "c2",
            Kind::C3 => "c3",
            Kind::C4 => "c4",
            Kind::C5 => "c5",
            Kind::C6 => "c6",
            Kind::C7 => "c7",
            Kind::C7c => "c7c",
            Kind::C8 => "c8",
            Kind::C8q => "c8q",
            Kind::K1 => "k1",
            Kind::K2 => "k2",
            Kind::Fs1 => "fs1",
            Kind::Fs2 => "fs2",
            Kind::Fs3 => "fs3",
            Kind::Spx => "spx",
            Kind::Sp => "sp",
        }
    }

    pub fn parse(s: &str) -> Option<Kind> {
        [
            Kind::C1,
            Kind::C2,
            Kind::C3,
            Kind::C4,
            Kind::C5,
            Kind::C6,
            Kind::C7,
            Kind::C7c,
            Kind::C8,
            Kind::C8q,
            Kind::K1,
            Kind::K2,
            Kind::Fs1,
            Kind::Fs2,
            Kind::Fs3,
            Kind::Spx,
            Kind::Sp,
        ]
        .into_iter()
        .find(|k| k.tag() == s)
    }
}

/// One row of the grid: the cells are the product `ws x qs x ss`. `ws` = the window (minutes; hours for C5 / C6), `qs` = (q1, q2) in whole percents (the meaning per kind is in [`Cell`]), `ss` = the count `s` / `k`.
pub struct Row {
    pub kind: Kind,
    pub ws: &'static [usize],
    pub qs: &'static [(u32, u32)],
    pub ss: &'static [u32],
}

/// The grid of spec § 4 (94 cells). The ONE table of windows and thresholds.
pub const GRID: [Row; 10] = [
    Row {
        kind: Kind::C1,
        ws: &[30, 60, 120, 240],
        qs: &[(90, 0), (95, 0), (98, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::C2,
        ws: &[60, 120, 240],
        qs: &[(70, 90), (85, 95)],
        ss: &[0],
    },
    Row {
        kind: Kind::C3,
        ws: &[30, 60, 120, 240],
        qs: &[(70, 0), (85, 0), (95, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::C4,
        ws: &[60, 120, 240],
        qs: &[(80, 50), (80, 25), (90, 50), (90, 25)],
        ss: &[0],
    },
    Row {
        kind: Kind::C5,
        ws: &[6, 12, 24, 72],
        qs: &[(80, 0), (90, 0), (95, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::C6,
        ws: &[1, 4, 12, 24],
        qs: &[(0, 0)],
        ss: &[2, 4, 8],
    },
    Row {
        kind: Kind::C7,
        ws: &[60, 120, 240],
        qs: &[(30, 0), (50, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::C7c,
        ws: &[60, 120, 240],
        qs: &[(30, 0), (50, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::C8,
        ws: &[120, 240],
        qs: &[(50, 0), (70, 0)],
        ss: &[1, 3],
    },
    Row {
        kind: Kind::C8q,
        ws: &[120, 240],
        qs: &[(50, 0), (70, 0)],
        ss: &[1, 3],
    },
];

/// One cell. `w`: minutes (C1 – C4, C7 – C8q), hours `L` (C5), hours `N` (C6). `q1`, `q2`: whole percents; C1 / C3 / C5 / C7 / C7c / C8 / C8q use `q1`; C2 (lo, hi) and C4 (qy, qe) use both. `s`: C6 `k`, C8 / C8q `s`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub name: String,
    pub kind: Kind,
    pub w: usize,
    pub q1: u32,
    pub q2: u32,
    pub s: u32,
}

/// The window of the stored Kalman measures a spike window `w` is paired with in the «flat with spikes» cells: the smallest stored one that is at least `w` (15 -> 15, 29 -> 30; the record holds the centre only at the
/// windows of [`KWS`], and `Sx` stops at 29 bars).
pub fn centre_window(w: usize) -> usize {
    KWS.iter().copied().find(|&k| k >= w).unwrap_or(w)
}

impl Cell {
    pub fn new(kind: Kind, w: usize, q1: u32, q2: u32, s: u32) -> Cell {
        let name = match kind {
            Kind::C1 | Kind::C3 | Kind::C7 | Kind::C7c | Kind::K1 | Kind::K2 => {
                format!("{}-w{w}-q{q1}", kind.tag())
            }
            Kind::C2 => format!("c2-w{w}-lo{q1}-hi{q2}"),
            Kind::C4 => format!("c4-w{w}-y{q1}-e{q2}"),
            Kind::C5 => format!("c5-l{w}-q{q1}"),
            Kind::C6 => format!("c6-n{w}-k{s}"),
            Kind::C8 | Kind::C8q | Kind::Fs1 | Kind::Fs2 | Kind::Fs3 => {
                format!("{}-w{w}-q{q1}-s{s}", kind.tag())
            }
            Kind::Spx | Kind::Sp => format!("{}-w{w}-s{s}", kind.tag()),
        };
        Cell {
            name,
            kind,
            w,
            q1,
            q2,
            s,
        }
    }

    /// The series and thresholds the cell reads.
    pub fn plan(&self) -> Plan {
        let w = self.w;
        let (y, er, s) = (Feat::Y(w), Feat::Er(w), Feat::S(w));
        let none = Plan {
            f1: None,
            f2: None,
            f3: None,
            sg: Feat::R(w),
            t1: None,
            t2: None,
        };
        match self.kind {
            Kind::C1 => Plan {
                f1: Some(y),
                t1: Some((y, self.q1)),
                ..none
            },
            Kind::C2 => Plan {
                f1: Some(y),
                t1: Some((y, self.q1)),
                t2: Some((y, self.q2)),
                ..none
            },
            Kind::C3 => Plan {
                f1: Some(er),
                f2: Some(y),
                t1: Some((er, self.q1)),
                ..none
            },
            Kind::C4 => Plan {
                f1: Some(y),
                f2: Some(er),
                t1: Some((y, self.q1)),
                t2: Some((er, self.q2)),
                ..none
            },
            Kind::C5 => Plan {
                f1: Some(Feat::Yh(w)),
                sg: Feat::Rh(w),
                t1: Some((Feat::Yh(w), self.q1)),
                ..none
            },
            Kind::C6 => Plan {
                f1: Some(Feat::X(w)),
                sg: Feat::Xs(w),
                ..none
            },
            Kind::C7 => Plan {
                f1: Some(y),
                f2: Some(er),
                t1: Some((y, self.q1)),
                t2: Some((er, self.q1)),
                ..none
            },
            Kind::C7c | Kind::C8 => Plan {
                f1: Some(y),
                f2: Some(er),
                f3: Some(s),
                t1: Some((y, self.q1)),
                t2: Some((er, self.q1)),
                ..none
            },
            Kind::C8q => Plan {
                f1: Some(Feat::Qt(w)),
                f3: Some(s),
                t1: Some((Feat::Qt(w), self.q1)),
                ..none
            },
            Kind::K1 => Plan {
                f1: Some(Feat::Yk(w)),
                sg: Feat::Rk(w),
                t1: Some((Feat::Yk(w), self.q1)),
                ..none
            },
            Kind::K2 => Plan {
                f1: Some(Feat::Dk(w)),
                sg: Feat::Dks(w),
                t1: Some((Feat::Dk(w), self.q1)),
                ..none
            },
            Kind::Fs1 | Kind::Fs2 => {
                let wk = centre_window(w);
                Plan {
                    f1: Some(Feat::Yk(wk)),
                    f3: Some(if self.kind == Kind::Fs1 {
                        Feat::Sx(w)
                    } else {
                        s
                    }),
                    sg: Feat::Rk(wk),
                    t1: Some((Feat::Yk(wk), self.q1)),
                    ..none
                }
            }
            Kind::Fs3 => Plan {
                f1: Some(y),
                f2: Some(er),
                f3: Some(Feat::Sx(w)),
                t1: Some((y, self.q1)),
                t2: Some((er, self.q1)),
                ..none
            },
            Kind::Spx => Plan {
                f3: Some(Feat::Sx(w)),
                ..none
            },
            Kind::Sp => Plan {
                f3: Some(s),
                ..none
            },
        }
    }
}

/// The grid of spec v6 (`kb/task/TK-1125/trend-filter/SPEC-v8.md` § 5, 87 cells, none of them in [`GRID`]): the price concepts at the short windows v5 lacks, and the two Kalman concepts K1 (slope of the centre) and K2 (distance from the centre).
pub const GRID_V6: [Row; 8] = [
    Row {
        kind: Kind::C1,
        ws: &[1, 5, 15],
        qs: &[(90, 0), (95, 0), (98, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::C2,
        ws: &[5, 15, 30],
        qs: &[(70, 90), (85, 95)],
        ss: &[0],
    },
    Row {
        kind: Kind::C3,
        ws: &[5, 15],
        qs: &[(70, 0), (85, 0), (95, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::C4,
        ws: &[15, 30],
        qs: &[(80, 50), (80, 25), (90, 50), (90, 25)],
        ss: &[0],
    },
    Row {
        kind: Kind::C8,
        ws: &[15, 30],
        qs: &[(50, 0), (70, 0)],
        ss: &[1, 3],
    },
    Row {
        kind: Kind::C8q,
        ws: &[15, 30],
        qs: &[(50, 0), (70, 0)],
        ss: &[1, 3],
    },
    Row {
        kind: Kind::K1,
        ws: &[1, 5, 15, 30, 60, 120, 240],
        qs: &[(90, 0), (95, 0), (98, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::K2,
        ws: &[1, 5, 15, 30, 60, 120, 240],
        qs: &[(90, 0), (95, 0), (98, 0)],
        ss: &[0],
    },
];

/// The grid of «flat with spikes» (`kb/task/TK-1125/flat-spikes/SPEC.md` § 3, v2): 8 readable cells (`s = 1`; `s = 3` is dropped, critic F5: 0 – 8 flagged lots a part) and 12 reference cells (the two halves of every
/// concept: the centre flat only (`K1`), the price flat only (`C7`), the spikes only (`Sx` / `S`); and the seen price-form cells `C8` for the twin rule). `W = 29` pairs the spike window with the stored 30-minute centre
/// window ([`centre_window`]).
pub const GRID_FS: [Row; 8] = [
    Row {
        kind: Kind::Fs1,
        ws: &[15, 29],
        qs: &[(30, 0), (50, 0)],
        ss: &[1],
    },
    Row {
        kind: Kind::Fs2,
        ws: &[15, 29],
        qs: &[(50, 0)],
        ss: &[1],
    },
    Row {
        kind: Kind::Fs3,
        ws: &[15, 29],
        qs: &[(50, 0)],
        ss: &[1],
    },
    Row {
        kind: Kind::Spx,
        ws: &[15, 29],
        qs: &[(0, 0)],
        ss: &[1],
    },
    Row {
        kind: Kind::Sp,
        ws: &[15, 29],
        qs: &[(0, 0)],
        ss: &[1],
    },
    Row {
        kind: Kind::K1,
        ws: &[15, 30],
        qs: &[(30, 0), (50, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::C7,
        ws: &[15, 29],
        qs: &[(50, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::C8,
        ws: &[15, 30],
        qs: &[(50, 0)],
        ss: &[1],
    },
];

/// The windows above 240 one-minute bars of the «long windows» run (`kb/task/TK-1125/trend-filter/windows/SPEC.md`), in MINUTES = completed one-minute bars: 6, 8, 12, 24 hours. Owner: «Я говорил тестить другие окна» ·
/// «Окно 240 ЧЕГО???». v5 stopped at 240 minutes (C4 at 240 minutes is its only near-miss); the window LENGTHS of 1 / 5 / 15 / 30 minutes ran in v6 ([`GRID_V6`]) and are not repeated.
pub const W_LONG: [usize; 4] = [360, 480, 720, 1440];

/// The long windows of the concepts that have a minute-window axis, with the thresholds of their v5 row (96 cells, none of them in [`GRID`], [`GRID_V6`] or [`GRID_FS`]). C5 / C6 (hour axes) already hold 6, 12, 24 hours;
/// K1 / K2 are not here: the stored Kalman record has the windows of `regimeg::KWS` only.
pub const GRID_W: [Row; 8] = [
    Row {
        kind: Kind::C1,
        ws: &W_LONG,
        qs: &[(90, 0), (95, 0), (98, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::C2,
        ws: &W_LONG,
        qs: &[(70, 90), (85, 95)],
        ss: &[0],
    },
    Row {
        kind: Kind::C3,
        ws: &W_LONG,
        qs: &[(70, 0), (85, 0), (95, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::C4,
        ws: &W_LONG,
        qs: &[(80, 50), (80, 25), (90, 50), (90, 25)],
        ss: &[0],
    },
    Row {
        kind: Kind::C7,
        ws: &W_LONG,
        qs: &[(30, 0), (50, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::C7c,
        ws: &W_LONG,
        qs: &[(30, 0), (50, 0)],
        ss: &[0],
    },
    Row {
        kind: Kind::C8,
        ws: &W_LONG,
        qs: &[(50, 0), (70, 0)],
        ss: &[1, 3],
    },
    Row {
        kind: Kind::C8q,
        ws: &W_LONG,
        qs: &[(50, 0), (70, 0)],
        ss: &[1, 3],
    },
];

/// The 96 cells of [`GRID_W`] (the long windows).
pub fn grid_w() -> Vec<Cell> {
    expand(&GRID_W)
}

/// The 94 cells of [`GRID`] (spec v5).
pub fn grid() -> Vec<Cell> {
    expand(&GRID)
}

/// The 87 cells of [`GRID_V6`] (spec v6).
pub fn grid_v6() -> Vec<Cell> {
    expand(&GRID_V6)
}

/// The 20 cells of [`GRID_FS`] (the «flat with spikes» run).
pub fn grid_fs() -> Vec<Cell> {
    expand(&GRID_FS)
}

/// The built-in grid of a name: `v5` (94 cells), `v6` (87 cells), `fs` (20 cells) or `w` (96 cells, the long windows); the one place the `--grid` switches of the commands read.
pub fn grid_named(name: &str) -> Result<Vec<Cell>, String> {
    match name {
        "v5" => Ok(grid()),
        "v6" => Ok(grid_v6()),
        "fs" => Ok(grid_fs()),
        "w" => Ok(grid_w()),
        g => Err(format!("--grid {g:?}: v5, v6, fs or w")),
    }
}

fn expand(rows: &[Row]) -> Vec<Cell> {
    let mut out = Vec::new();
    for r in rows {
        for &w in r.ws {
            for &(q1, q2) in r.qs {
                for &s in r.ss {
                    out.push(Cell::new(r.kind, w, q1, q2, s));
                }
            }
        }
    }
    out
}

/// The cells file: `name kind w q1 q2 s` per line (TAB), `#` lines and empty lines skipped.
pub fn cells_tsv(cells: &[Cell]) -> String {
    let mut s = String::from("#name\tkind\tw\tq1\tq2\ts\n");
    for c in cells {
        s.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            c.name,
            c.kind.tag(),
            c.w,
            c.q1,
            c.q2,
            c.s
        ));
    }
    s
}

pub fn parse_cells(text: &str) -> Result<Vec<Cell>, String> {
    let mut out = Vec::new();
    for (n, ln) in text.lines().enumerate() {
        if ln.is_empty() || ln.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        let [name, kind, w, q1, q2, s] = f.as_slice() else {
            return Err(format!("cells line {}: need 6 TAB fields", n + 1));
        };
        let kind = Kind::parse(kind).ok_or_else(|| format!("cells line {}: kind {kind}", n + 1))?;
        let pu = |x: &str| {
            x.parse::<u32>()
                .map_err(|e| format!("cells line {}: {x}: {e}", n + 1))
        };
        out.push(Cell {
            name: (*name).to_string(),
            kind,
            w: usize::try_from(pu(w)?).map_err(|e| format!("cells line {}: {e}", n + 1))?,
            q1: pu(q1)?,
            q2: pu(q2)?,
            s: pu(s)?,
        });
    }
    Ok(out)
}

/// A feature series: the window / hours in its argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Feat {
    /// drift over volatility, `W` minutes
    Y(usize),
    /// efficiency, `W` minutes
    Er(usize),
    /// higher-timeframe drift over volatility, `L` hours
    Yh(usize),
    /// quietness (median TR over NATR), `W` minutes
    Qt(usize),
    /// spike count, `W` minutes
    S(usize),
    /// new-extreme run, `N` hours
    X(usize),
    /// signed move `R_W` (the direction of a minute window)
    R(usize),
    /// signed hour move `RH_L`
    Rh(usize),
    /// signed new-extreme count `#up - #down`
    Xs(usize),
    /// the volatility burst `P_W / (N x sqrt(W))` (the comparator R3b ranks by it)
    V(usize),
    /// v6: drift of the Kalman centre over volatility, `W` minutes (spec-v6 § 3)
    Yk(usize),
    /// v6: signed move of the centre `ln(cb_i / cb_{i-W})`
    Rk(usize),
    /// v6: mean signed distance of the price from the centre in sigmas, `W` minutes
    Dk(usize),
    /// v6: the same, signed
    Dks(usize),
    /// «flat with spikes»: the spike bars among the `W` bars BEFORE the newest one (bars `1 ..= W` of the g-anchored record), the window without the minute that holds the fill's own wick
    Sx(usize),
}

impl Feat {
    /// The features that read the Kalman store (spec v6).
    pub fn is_kalman(self) -> bool {
        matches!(self, Feat::Yk(_) | Feat::Rk(_) | Feat::Dk(_) | Feat::Dks(_))
    }

    /// The features whose per-coin thresholds are quantiles of the fit period.
    pub fn has_threshold(self) -> bool {
        matches!(
            self,
            Feat::Y(_) | Feat::Er(_) | Feat::Yh(_) | Feat::Qt(_) | Feat::Yk(_) | Feat::Dk(_)
        )
    }
}

/// What a cell reads (see [`Cell::plan`]): up to three series, the direction series, and the two quantile thresholds `(feature, whole percent)`.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub f1: Option<Feat>,
    pub f2: Option<Feat>,
    pub f3: Option<Feat>,
    pub sg: Feat,
    pub t1: Option<(Feat, u32)>,
    pub t2: Option<(Feat, u32)>,
}

impl Plan {
    pub fn feats(&self) -> Vec<Feat> {
        let mut v: Vec<Feat> = [self.f1, self.f2, self.f3].into_iter().flatten().collect();
        v.push(self.sg);
        v
    }
}

/// Three-valued logic: a feature that is unknown leaves the fill in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tri {
    F,
    T,
    U,
}

impl Tri {
    pub fn and(self, b: Tri) -> Tri {
        match (self, b) {
            (Tri::F, _) | (_, Tri::F) => Tri::F,
            (Tri::T, Tri::T) => Tri::T,
            _ => Tri::U,
        }
    }

    pub fn negate(self) -> Tri {
        match self {
            Tri::F => Tri::T,
            Tri::T => Tri::F,
            Tri::U => Tri::U,
        }
    }
}

fn ge(x: f64, t: Option<f64>) -> Tri {
    match t {
        Some(t) if x.is_finite() => {
            if x >= t {
                Tri::T
            } else {
                Tri::F
            }
        }
        _ => Tri::U,
    }
}

fn le(x: f64, t: Option<f64>) -> Tri {
    match t {
        Some(t) if x.is_finite() => {
            if x <= t {
                Tri::T
            } else {
                Tri::F
            }
        }
        _ => Tri::U,
    }
}

/// The resolved inputs of a cell for a coin and a month: the series over the position range that starts at `off`, and the thresholds.
pub struct Res<'a> {
    pub f1: &'a [f64],
    pub f2: &'a [f64],
    pub f3: &'a [f64],
    pub sg: &'a [f64],
    pub t1: Option<f64>,
    pub t2: Option<f64>,
    pub off: usize,
}

fn at(v: &[f64], i: usize, off: usize) -> f64 {
    i.checked_sub(off)
        .and_then(|k| v.get(k))
        .copied()
        .unwrap_or(f64::NAN)
}

/// The verdict of a cell at position `i`: `T` = refuse, `F` = keep, `U` = unknown (kept, counted); and the sign of the cell's move (+1 up, -1 down, 0 unknown).
pub fn verdict(cell: &Cell, r: &Res, i: usize) -> (Tri, i8) {
    let v1 = at(r.f1, i, r.off);
    let v2 = at(r.f2, i, r.off);
    let v3 = at(r.f3, i, r.off);
    let flat = || le(v1, r.t1).and(le(v2, r.t2));
    let s_ge = |k: u32| ge(v3, Some(f64::from(k)));
    let refuse = match cell.kind {
        Kind::C1 | Kind::C5 | Kind::K1 | Kind::K2 => ge(v1, r.t1),
        Kind::C2 => ge(v1, r.t1).and(ge(v1, r.t2).negate()),
        Kind::C3 => ge(v1, r.t1).and(ge(v2, Some(CONSTS.drift_floor))),
        Kind::C4 => ge(v1, r.t1).and(le(v2, r.t2)),
        Kind::C6 => ge(v1, Some(f64::from(cell.s))),
        Kind::C7 => flat().negate(),
        Kind::C7c => flat().and(if v3.is_finite() {
            if v3 < 0.5 {
                Tri::T
            } else {
                Tri::F
            }
        } else {
            Tri::U
        }),
        Kind::C8 => flat().and(s_ge(cell.s)).negate(),
        Kind::C8q => le(v1, r.t1).and(s_ge(cell.s)).negate(),
        Kind::Fs1 | Kind::Fs2 => ge(v1, r.t1).negate().and(s_ge(cell.s)).negate(),
        Kind::Fs3 => flat().and(s_ge(cell.s)).negate(),
        Kind::Spx | Kind::Sp => s_ge(cell.s).negate(),
    };
    let g = at(r.sg, i, r.off);
    let sign = if !g.is_finite() {
        0
    } else if g > 0.0 {
        1
    } else if g < 0.0 {
        -1
    } else {
        0
    };
    (refuse, sign)
}

/// The order statistic `ceil(q x n)` (1-based; `q` in whole percents, integer arithmetic) of the sorted finite fit values; `None` when fewer than `n_min` finite minutes.
pub fn threshold(sorted: &[f64], q_pct: u32) -> Option<f64> {
    let n = sorted.len();
    if n < CONSTS.n_min {
        return None;
    }
    let rank = (n * usize::try_from(q_pct).unwrap_or(100))
        .div_ceil(100)
        .clamp(1, n);
    sorted.get(rank - 1).copied()
}

/// The tie mass at the threshold `Q` of the sorted finite fit values (the share of them equal to `Q`) and whether `Q` is their minimum (spec v7 § 3: `f >= Q` then refuses every known minute); `None` when there is no threshold.
pub fn tie_at(sorted: &[f64], q_pct: u32) -> Option<(f64, bool)> {
    let t = threshold(sorted, q_pct)?;
    let lo = sorted.partition_point(|x| x.total_cmp(&t).is_lt());
    let hi = sorted.partition_point(|x| x.total_cmp(&t).is_le());
    let mass = f64_from_usize(hi - lo) / f64_from_usize(sorted.len().max(1));
    Some((mass, lo == 0))
}

/// The finite values, sorted ascending.
pub fn sorted_finite(v: &[f64]) -> Vec<f64> {
    let mut s: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    s.sort_by(f64::total_cmp);
    s
}

/// The prefix counts of the new-extreme bars of one `N` (hours): `up`, `down`, `unknown`.
struct Ext {
    up: Vec<u32>,
    dn: Vec<u32>,
    unk: Vec<u32>,
}

/// The extreme of `v` over `[j - len, j - 1]` for every `j` (NaN before `len` bars and when the window holds no finite value), by a monotone deque: linear in the bars.
pub fn sliding_extreme(v: &[f64], len: usize, max: bool) -> Vec<f64> {
    let mut out = vec![f64::NAN; v.len()];
    let mut dq: VecDeque<usize> = VecDeque::new();
    for j in 0..v.len() {
        while dq.front().is_some_and(|&f| f + len < j) {
            dq.pop_front();
        }
        if j >= len {
            if let (Some(slot), Some(&f)) = (out.get_mut(j), dq.front()) {
                *slot = v.get(f).copied().unwrap_or(f64::NAN);
            }
        }
        let x = v.get(j).copied().unwrap_or(f64::NAN);
        if x.is_finite() {
            while let Some(&b) = dq.back() {
                let vb = v.get(b).copied().unwrap_or(f64::NAN);
                if (max && vb <= x) || (!max && vb >= x) {
                    dq.pop_back();
                } else {
                    break;
                }
            }
            dq.push_back(j);
        }
    }
    out
}

fn build_ext(c: &[f64], h: &[f64], l: &[f64], hours: usize) -> Ext {
    let len = hours * 60;
    let hmax = sliding_extreme(h, len, true);
    let lmin = sliding_extreme(l, len, false);
    let n = c.len();
    let mut hl_bad = Vec::with_capacity(n + 1);
    let mut b = 0u32;
    hl_bad.push(b);
    for (&hi, &lo) in h.iter().zip(l) {
        if !(hi.is_finite() && lo.is_finite()) {
            b += 1;
        }
        hl_bad.push(b);
    }
    let (mut up, mut dn, mut unk) = (
        Vec::with_capacity(n + 1),
        Vec::with_capacity(n + 1),
        Vec::with_capacity(n + 1),
    );
    let (mut cu, mut cd, mut ck) = (0u32, 0u32, 0u32);
    up.push(cu);
    dn.push(cd);
    unk.push(ck);
    for j in 0..n {
        let cj = c.get(j).copied().unwrap_or(f64::NAN);
        let bad_win = j < len
            || hl_bad.get(j).copied().unwrap_or(1) != hl_bad.get(j - len).copied().unwrap_or(0);
        let hm = hmax.get(j).copied().unwrap_or(f64::NAN);
        let lm = lmin.get(j).copied().unwrap_or(f64::NAN);
        if !cj.is_finite() || bad_win || !hm.is_finite() || !lm.is_finite() {
            ck += 1;
        } else if cj > hm {
            cu += 1;
        } else if cj < lm {
            cd += 1;
        }
        up.push(cu);
        dn.push(cd);
        unk.push(ck);
    }
    Ext { up, dn, unk }
}

/// The causal inputs of one coin built once from its bars (arrays of the same length, index = array position; a store cut shorter than the window is legal: positions past it are unknown).
pub struct Core {
    c: Vec<f64>,
    abs_cs: Vec<f64>,
    r_bad: Vec<u32>,
    tr: Vec<f64>,
    tr_bad: Vec<u32>,
    natr: Vec<f64>,
    sp_cs: Vec<u32>,
    sp_unk: Vec<u32>,
    hc: Vec<f64>,
    u_cs: Vec<f64>,
    u2_cs: Vec<f64>,
    u_n: Vec<u32>,
    ext: HashMap<usize, Ext>,
    kmin: Option<KMin>,
}

fn ln_ratio(a: f64, b: f64) -> f64 {
    if a.is_finite() && b.is_finite() && a > 0.0 && b > 0.0 {
        (a / b).ln()
    } else {
        f64::NAN
    }
}

fn gu(v: &[u32], i: usize) -> Option<u32> {
    v.get(i).copied()
}

fn gf(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}

impl Core {
    /// `ext_hours`: the `N` of the C6 cells in the run (each costs one pass).
    pub fn new(c: &[f64], h: &[f64], l: &[f64], ext_hours: &[usize]) -> Core {
        let n = c.len();
        let tr = true_range(h, l, c);
        let cs = prefix_sums(&tr);
        let mut tr_bad = Vec::new();
        bad_into(&tr, &mut tr_bad);
        // N_k as the research stores it (`natr[k]`, f32)
        let natr: Vec<f64> = (0..n)
            .map(|i| f64::from(f32_from_f64(natr_one(&cs, &tr_bad, CONSTS.look, i))))
            .collect();
        let mut abs_cs = Vec::with_capacity(n + 1);
        let mut r_bad = Vec::with_capacity(n + 1);
        let (mut acc, mut nb) = (0.0f64, 0u32);
        abs_cs.push(acc);
        r_bad.push(nb);
        for j in 0..n {
            let r = if j == 0 {
                f64::NAN
            } else {
                ln_ratio(gf(c, j), gf(c, j - 1))
            };
            if r.is_finite() {
                acc += r.abs();
            } else {
                nb += 1;
            }
            abs_cs.push(acc);
            r_bad.push(nb);
        }
        let (mut sp_cs, mut sp_unk) = (Vec::with_capacity(n + 1), Vec::with_capacity(n + 1));
        let (mut a, mut u) = (0u32, 0u32);
        sp_cs.push(a);
        sp_unk.push(u);
        for j in 0..n {
            let (t, nn) = (gf(&tr, j), gf(&natr, j));
            if t.is_finite() && nn.is_finite() && nn > 0.0 {
                if t >= CONSTS.spike_mult * nn {
                    a += 1;
                }
            } else {
                u += 1;
            }
            sp_cs.push(a);
            sp_unk.push(u);
        }
        let hc: Vec<f64> = (0..NH)
            .map(|j| {
                let x = gf(c, DM + 60 * j + 59);
                if x.is_finite() && x > 0.0 {
                    x
                } else {
                    f64::NAN
                }
            })
            .collect();
        let (mut u_cs, mut u2_cs, mut u_n) = (
            Vec::with_capacity(NH + 1),
            Vec::with_capacity(NH + 1),
            Vec::with_capacity(NH + 1),
        );
        let (mut s1, mut s2, mut cnt) = (0.0f64, 0.0f64, 0u32);
        u_cs.push(s1);
        u2_cs.push(s2);
        u_n.push(cnt);
        for j in 0..NH {
            let u = if j == 0 {
                f64::NAN
            } else {
                ln_ratio(gf(&hc, j), gf(&hc, j - 1))
            };
            if u.is_finite() {
                s1 += u;
                s2 += u * u;
                cnt += 1;
            }
            u_cs.push(s1);
            u2_cs.push(s2);
            u_n.push(cnt);
        }
        let mut ext = HashMap::new();
        for &hrs in ext_hours {
            ext.entry(hrs).or_insert_with(|| build_ext(c, h, l, hrs));
        }
        Core {
            c: c.to_vec(),
            abs_cs,
            r_bad,
            tr,
            tr_bad,
            natr,
            sp_cs,
            sp_unk,
            hc,
            u_cs,
            u2_cs,
            u_n,
            ext,
            kmin: None,
        }
    }

    /// The NATR of the 180 completed minute bars before the minute that holds `t_ms` (the scale of a window that starts at `t_ms`, spec v7 § 3a); `NaN` outside the stored window.
    pub fn natr_at_ms(&self, t_ms: i64) -> f64 {
        let m = (t_ms - T0_MS).div_euclid(60_000) + i64::try_from(DM).unwrap_or(0);
        usize::try_from(m).map_or(f64::NAN, |i| gf(&self.natr, i))
    }

    /// The Kalman store of the coin (spec-v6 § 3): without it every K feature is unknown.
    pub fn with_kmin(mut self, k: KMin) -> Core {
        self.kmin = Some(k);
        self
    }

    fn kwin(&self, i: usize, w: usize) -> Option<super::regimek::KWin> {
        self.kmin.as_ref().and_then(|k| k.window(i, w))
    }

    /// `R_W` and `P_W` of the clean window `[i - w, i - 1]` (every one of its `r_j` finite), and the NATR before the window start.
    fn window(&self, i: usize, w: usize) -> Option<(f64, f64, f64)> {
        let lo = i.checked_sub(w)?;
        if lo < 1 || w == 0 {
            return None;
        }
        if gu(&self.r_bad, i)? != gu(&self.r_bad, lo)? {
            return None;
        }
        let r = ln_ratio(gf(&self.c, i - 1), gf(&self.c, lo - 1));
        let p = gf(&self.abs_cs, i) - gf(&self.abs_cs, lo);
        let nn = gf(&self.natr, lo);
        if r.is_finite() && p.is_finite() {
            Some((r, p, nn))
        } else {
            None
        }
    }

    fn ext_of(&self, hours: usize) -> Option<&Ext> {
        self.ext.get(&hours)
    }

    /// `(RH_L, sigma_H)` at position `i`: the move of the last `L` completed hours and the population sd of the hourly log returns over the 336 hours ending where the window starts.
    fn hour(&self, i: usize, l: usize) -> Option<(f64, f64)> {
        let m = i.checked_sub(DM)?;
        let j = (m / 60).checked_sub(1)?;
        let a = j.checked_sub(l)?;
        let rh = ln_ratio(gf(&self.hc, j), gf(&self.hc, a));
        if !rh.is_finite() {
            return None;
        }
        let lo = a.saturating_sub(CONSTS.hour_sd_h - 1).max(1);
        let n = gu(&self.u_n, a + 1)?.checked_sub(gu(&self.u_n, lo)?)?;
        if n < CONSTS.hour_sd_min {
            return None;
        }
        let nf = f64::from(n);
        let m1 = (gf(&self.u_cs, a + 1) - gf(&self.u_cs, lo)) / nf;
        let m2 = (gf(&self.u2_cs, a + 1) - gf(&self.u2_cs, lo)) / nf;
        let sd = (m2 - m1 * m1).max(0.0).sqrt();
        if sd > 0.0 && sd.is_finite() {
            Some((rh, sd))
        } else {
            None
        }
    }

    /// `Qt_W` at `i` by a direct sort of the window (the sliding series [`Core::series`] must equal it).
    fn qt_point(&self, i: usize, w: usize) -> f64 {
        let Some(lo) = i.checked_sub(w) else {
            return f64::NAN;
        };
        if w == 0 || gu(&self.tr_bad, i) != gu(&self.tr_bad, lo) || gu(&self.tr_bad, i).is_none() {
            return f64::NAN;
        }
        let mut v: Vec<f64> = self.tr.get(lo..i).unwrap_or(&[]).to_vec();
        if v.len() != w {
            return f64::NAN;
        }
        v.sort_by(f64::total_cmp);
        let nn = gf(&self.natr, lo);
        if nn.is_finite() && nn > 0.0 {
            median_of_sorted(&v) / nn
        } else {
            f64::NAN
        }
    }

    /// The feature `f` at position `i` (the minute being formed): reads the bars `< i` only.
    pub fn feat_at(&self, f: Feat, i: usize) -> f64 {
        match f {
            Feat::Y(w) => match self.window(i, w) {
                Some((r, _, nn)) if nn.is_finite() && nn > 0.0 => {
                    r.abs() / (nn * f64_from_usize(w).sqrt())
                }
                _ => f64::NAN,
            },
            Feat::Er(w) => match self.window(i, w) {
                Some((r, p, _)) if p > 0.0 => r.abs() / p,
                _ => f64::NAN,
            },
            Feat::R(w) => self.window(i, w).map_or(f64::NAN, |(r, _, _)| r),
            Feat::V(w) => match self.window(i, w) {
                Some((_, p, nn)) if nn.is_finite() && nn > 0.0 => {
                    p / (nn * f64_from_usize(w).sqrt())
                }
                _ => f64::NAN,
            },
            Feat::Yh(l) => self.hour(i, l).map_or(f64::NAN, |(rh, sd)| {
                rh.abs() / (sd * f64_from_usize(l).sqrt())
            }),
            Feat::Rh(l) => self.hour(i, l).map_or(f64::NAN, |(rh, _)| rh),
            Feat::Qt(w) => self.qt_point(i, w),
            Feat::Rk(w) => self.kwin(i, w).map_or(f64::NAN, |k| k.rk),
            Feat::Yk(w) => match self.kwin(i, w) {
                Some(k) => {
                    let nn = gf(&self.natr, i.saturating_sub(w));
                    if nn.is_finite() && nn > 0.0 {
                        k.rk.abs() / (nn * f64_from_usize(w).sqrt())
                    } else {
                        f64::NAN
                    }
                }
                None => f64::NAN,
            },
            Feat::Dks(w) => self.kwin(i, w).map_or(f64::NAN, |k| k.distance()),
            Feat::Dk(w) => self.kwin(i, w).map_or(f64::NAN, |k| k.distance().abs()),
            Feat::Sx(w) => i
                .checked_sub(1)
                .map_or(f64::NAN, |j| self.feat_at(Feat::S(w), j)),
            Feat::S(w) => {
                let Some(lo) = i.checked_sub(w) else {
                    return f64::NAN;
                };
                match (
                    gu(&self.sp_unk, i),
                    gu(&self.sp_unk, lo),
                    gu(&self.sp_cs, i),
                    gu(&self.sp_cs, lo),
                ) {
                    (Some(u1), Some(u0), Some(s1), Some(s0)) if u1 == u0 => f64::from(s1 - s0),
                    _ => f64::NAN,
                }
            }
            Feat::X(n) | Feat::Xs(n) => {
                let (Some(e), Some(lo)) = (self.ext_of(n), i.checked_sub(CONSTS.run_min)) else {
                    return f64::NAN;
                };
                match (
                    gu(&e.unk, i),
                    gu(&e.unk, lo),
                    gu(&e.up, i),
                    gu(&e.up, lo),
                    gu(&e.dn, i),
                    gu(&e.dn, lo),
                ) {
                    (Some(k1), Some(k0), Some(u1), Some(u0), Some(d1), Some(d0)) if k1 == k0 => {
                        let net = f64::from(u1 - u0) - f64::from(d1 - d0);
                        if matches!(f, Feat::X(_)) {
                            net.abs()
                        } else {
                            net
                        }
                    }
                    _ => f64::NAN,
                }
            }
        }
    }

    /// The series of `f` over the positions `[lo, hi)`.
    pub fn series(&self, f: Feat, lo: usize, hi: usize) -> Vec<f64> {
        match f {
            Feat::Qt(w) => self.qt_series(w, lo, hi),
            _ => (lo..hi).map(|i| self.feat_at(f, i)).collect(),
        }
    }

    /// `Qt_W` over `[lo, hi)` with a sorted sliding window (insert and remove one value per minute).
    fn qt_series(&self, w: usize, lo: usize, hi: usize) -> Vec<f64> {
        let mut out = Vec::with_capacity(hi.saturating_sub(lo));
        let mut win: Vec<f64> = Vec::new();
        let mut built_for: Option<usize> = None;
        for i in lo..hi {
            let ok = i >= w && w > 0 && gu(&self.tr_bad, i).is_some() && {
                let s = i - w;
                gu(&self.tr_bad, i) == gu(&self.tr_bad, s)
            };
            if !ok {
                out.push(f64::NAN);
                built_for = None;
                continue;
            }
            match built_for {
                Some(p) if p + 1 == i => {
                    // slide: drop tr[i-1-w], add tr[i-1]
                    let old = gf(&self.tr, i - 1 - w);
                    let new = gf(&self.tr, i - 1);
                    if let Ok(k) = win.binary_search_by(|x| x.total_cmp(&old)) {
                        win.remove(k);
                    }
                    let k = win.partition_point(|x| x.total_cmp(&new).is_lt());
                    win.insert(k, new);
                }
                _ => {
                    win = self.tr.get(i - w..i).unwrap_or(&[]).to_vec();
                    win.sort_by(f64::total_cmp);
                }
            }
            built_for = Some(i);
            let nn = gf(&self.natr, i - w);
            out.push(if win.len() == w && nn.is_finite() && nn > 0.0 {
                median_of_sorted(&win) / nn
            } else {
                f64::NAN
            });
        }
        out
    }
}

pub(super) fn median_of_sorted(v: &[f64]) -> f64 {
    let n = v.len();
    if n == 0 {
        return f64::NAN;
    }
    if n % 2 == 1 {
        gf(v, n / 2)
    } else {
        (gf(v, n / 2 - 1) + gf(v, n / 2)) / 2.0
    }
}

/// The average ranks (1-based, ties share the mean rank) of `v`.
fn ranks(v: &[f64]) -> Vec<f64> {
    let n = v.len();
    let mut ix: Vec<usize> = (0..n).collect();
    ix.sort_by(|&a, &b| gf(v, a).total_cmp(&gf(v, b)));
    let mut r = vec![0.0f64; n];
    let mut a = 0usize;
    while a < n {
        let va = ix.get(a).map_or(f64::NAN, |&k| gf(v, k));
        let mut b = a;
        while ix
            .get(b + 1)
            .is_some_and(|&k| gf(v, k).total_cmp(&va).is_eq())
        {
            b += 1;
        }
        let avg = (f64_from_usize(a) + f64_from_usize(b)) / 2.0 + 1.0;
        for t in a..=b {
            if let Some(slot) = ix.get(t).and_then(|&k| r.get_mut(k)) {
                *slot = avg;
            }
        }
        a = b + 1;
    }
    r
}

/// Spearman rank correlation of the pairs where both values are finite (average ranks for ties); `(pairs, rho)`, rho NaN with fewer than 3 pairs or a constant side.
pub fn spearman(xs: &[f64], ys: &[f64]) -> (usize, f64) {
    let (px, py): (Vec<f64>, Vec<f64>) = xs
        .iter()
        .zip(ys)
        .filter(|(x, y)| x.is_finite() && y.is_finite())
        .map(|(&x, &y)| (x, y))
        .unzip();
    let n = px.len();
    if n < 3 {
        return (n, f64::NAN);
    }
    let (rx, ry) = (ranks(&px), ranks(&py));
    let nf = f64_from_usize(n);
    let (mx, my) = (rx.iter().sum::<f64>() / nf, ry.iter().sum::<f64>() / nf);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (a, b) in rx.iter().zip(&ry) {
        sxy += (a - mx) * (b - my);
        sxx += (a - mx) * (a - mx);
        syy += (b - my) * (b - my);
    }
    if sxx > 0.0 && syy > 0.0 {
        (n, sxy / (sxx * syy).sqrt())
    } else {
        (n, f64::NAN)
    }
}

/// The distinct `N` (hours) of the C6 cells.
pub fn ext_hours(cells: &[Cell]) -> Vec<usize> {
    let mut v: Vec<usize> = cells
        .iter()
        .filter(|c| c.kind == Kind::C6)
        .map(|c| c.w)
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}
