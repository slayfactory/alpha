//! The mark rows of the store and the critic's foretold row (`told.rs`, to the letter): last ratio mark / index from the last row off the cap,
//! the index of the last printed row, cap 3 %; rows more than 1.5 s apart or a mark over 15 % off the index (not at the cap) reset it.

use anyhow::{Context, Result};
use std::path::Path;

/// The least foretold (or printed) move that makes a row an event, %.
pub const BIG: f64 = 0.3;
const CAP: f64 = 3.0;
const GAP_MS: i64 = 1_500;
const OFF: f64 = 0.15;

/// One printed mark row.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub t: i64,
    pub mark: f64,
    pub index: f64,
}

/// What is known of the row at place `j` of the store.
#[derive(Clone, Copy, Debug)]
pub struct Told {
    /// the printed move from the row before, %
    pub moved: f64,
    /// the move foretold from the rows before, % (0 with no ratio yet)
    pub foretold: f64,
    /// the place in a run of foretold rows of `BIG` and more (1 = the first), 0 = not one of them
    pub run: u32,
    /// the row itself resets the ratio: it is no row of the study
    pub reset: bool,
    /// the reset is by the 15 % alone and the row would have been foretold to move `BIG` and more
    pub lost_far: bool,
}

pub fn load(dir: &Path, coin: &str) -> Result<Vec<Mark>> {
    let path = dir.join(format!("{coin}.mk"));
    let bytes = std::fs::read(&path).with_context(|| path.display().to_string())?;
    Ok(bytes
        .chunks_exact(24)
        .filter_map(|r| {
            let at = |a: usize| {
                r.get(a..a + 8)
                    .and_then(|x| <[u8; 8]>::try_from(x).ok())
                    .map(i64::from_le_bytes)
            };
            Some(Mark {
                t: at(0)?,
                mark: super::f(at(8)?),
                index: super::f(at(16)?),
            })
        })
        .collect())
}

fn capped(moved: f64) -> bool {
    (moved.abs() - CAP).abs() < 0.005
}

/// One answer a row, the first row (nothing before it) as a reset one.
pub fn told(v: &[Mark]) -> Vec<Told> {
    let none = Told {
        moved: f64::NAN,
        foretold: f64::NAN,
        run: 0,
        reset: true,
        lost_far: false,
    };
    let mut out = Vec::with_capacity(v.len());
    if !v.is_empty() {
        out.push(none);
    }
    let mut ratio = 0.0;
    let mut run = 0u32;
    for pair in v.windows(2) {
        let [p, x] = [pair[0], pair[1]];
        let a = (x.mark / p.mark - 1.0) * 100.0;
        let cap = capped(a);
        let fore = if ratio > 0.0 {
            ((p.index * ratio)
                .max(p.mark * (1.0 - CAP / 100.0))
                .min(p.mark * (1.0 + CAP / 100.0))
                / p.mark
                - 1.0)
                * 100.0
        } else {
            0.0
        };
        let apart = x.t - p.t > GAP_MS;
        if apart || (x.mark / x.index - 1.0).abs() > OFF && !cap {
            ratio = x.mark / x.index;
            run = 0;
            out.push(Told {
                moved: a,
                lost_far: !apart && fore.abs() >= BIG,
                ..none
            });
            continue;
        }
        if !cap {
            ratio = x.mark / x.index;
        }
        run = if fore.abs() >= BIG { run + 1 } else { 0 };
        out.push(Told {
            moved: a,
            foretold: fore,
            run,
            reset: false,
            lost_far: false,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(t: i64, mark: f64, index: f64) -> Mark {
        Mark { t, mark, index }
    }

    #[test]
    fn a_capped_row_keeps_the_ratio_and_foretells_the_next() {
        // the index jumps 10 % and the mark follows at the cap: the next row is foretold at the cap; a late row resets
        let v = [
            row(0, 100.0, 100.0),
            row(1_000, 100.0, 100.0),
            row(2_000, 103.0, 110.0),
            row(3_000, 106.09, 110.0),
            row(9_000, 106.09, 110.0),
        ];
        let t = told(&v);
        assert_eq!(t.len(), v.len());
        assert!(t[2].run == 0 && (t[2].moved - 3.0).abs() < 1e-9);
        assert!((t[3].foretold - 3.0).abs() < 1e-9 && t[3].run == 1);
        assert!(t[4].reset && t[4].run == 0 && !t[4].lost_far);
    }
}
