//! The rows of one coin as the cells read them: each row's move, the forecast of the row from the rows before it, and the futures' own
//! move over the row's second (the control). Every value of row `j` is a move of the price, %, not yet turned by the lot's side.

use crate::clock::exit::Prints;
use crate::markevent::rows::Mark;

/// Two rows further apart than this are no one second.
pub const GAP_MS: i64 = 1_500;
/// The exchange's cap of one row's move, %.
const CAP: f64 = 3.0;

pub struct Rows {
    pub t: Vec<i64>,
    /// the row's move from the row before, %; NaN across a gap
    moved: Vec<f64>,
    /// the move of this row foretold from the rows before it, %: the index of the row before x the last ratio mark / index of a row
    /// off the cap, against the row before; NaN with no row before
    fore: Vec<f64>,
}

fn capped(moved: f64) -> bool {
    (moved.abs() - CAP).abs() < 0.005
}

impl Rows {
    pub fn new(marks: &[Mark]) -> Rows {
        let n = marks.len();
        let t = marks.iter().map(|m| m.t).collect();
        let mut moved = vec![f64::NAN; n];
        let mut fore = vec![f64::NAN; n];
        let mut ratio = 0.0;
        for (j, m) in marks.iter().enumerate() {
            if let Some(p) = j.checked_sub(1).and_then(|i| marks.get(i)) {
                if let Some(f) = fore.get_mut(j) {
                    *f = if ratio > 0.0 {
                        ((p.index * ratio / p.mark - 1.0) * 100.0).clamp(-CAP, CAP)
                    } else {
                        0.0
                    };
                }
                if m.t - p.t <= GAP_MS {
                    if let Some(x) = moved.get_mut(j) {
                        *x = (m.mark / p.mark - 1.0) * 100.0;
                    }
                }
            }
            let at_cap = moved.get(j).is_some_and(|&x| capped(x));
            if !at_cap {
                ratio = m.mark / m.index;
            }
        }
        Rows { t, moved, fore }
    }

    pub fn len(&self) -> usize {
        self.t.len()
    }

    pub fn moved(&self, j: usize) -> f64 {
        self.moved.get(j).copied().unwrap_or(f64::NAN)
    }

    pub fn fore(&self, j: usize) -> f64 {
        self.fore.get(j).copied().unwrap_or(f64::NAN)
    }
}

/// The last print at or before `x`.
pub fn last_at(tape: &Prints<'_>, x: i64) -> Option<f64> {
    let k = tape.t.partition_point(|&v| v <= x).checked_sub(1)?;
    tape.p.get(k).copied()
}

/// The futures' last-print move over `(s - 1 s, s]`, %.
pub fn futures_move(tape: &Prints<'_>, s: i64) -> f64 {
    match (last_at(tape, s), last_at(tape, s - 1_000)) {
        (Some(a), Some(b)) if b > 0.0 => (a / b - 1.0) * 100.0,
        _ => f64::NAN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(t: i64, mark: f64, index: f64) -> Mark {
        Mark { t, mark, index }
    }

    #[test]
    fn a_gap_gives_no_move_and_a_capped_row_foretells_the_next() {
        let r = Rows::new(&[
            mark(0, 100.0, 100.0),
            mark(1_000, 100.0, 100.0),
            mark(2_000, 103.0, 110.0),
            mark(3_000, 106.09, 110.0),
            mark(9_000, 106.09, 110.0),
        ]);
        assert!(r.moved(0).is_nan() && r.moved(4).is_nan());
        assert!((r.moved(2) - 3.0).abs() < 1e-9);
        // the row at 2 000 stands at the cap: the ratio stays 1.0, so the index alone foretells the next row, at the cap
        assert!((r.fore(3) - 3.0).abs() < 1e-9);
        assert!(r.fore(2).abs() < 1e-9);
    }

    #[test]
    fn the_futures_move_is_over_the_rows_own_second() {
        let (t, p, bm) = (
            [0, 500, 1_000, 1_001],
            [100.0, 101.0, 102.0, 90.0],
            [false; 4],
        );
        let tape = Prints {
            t: &t,
            p: &p,
            bm: &bm,
        };
        assert!((futures_move(&tape, 1_000) - 2.0).abs() < 1e-9);
        assert!(futures_move(&tape, 500).is_nan());
    }
}
