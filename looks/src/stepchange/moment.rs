//! The moment the exchange changed a coin's price step, read from the prints of the days around it.

/// The off-grid share must differ by this much between the two sides, or the days are mixed and nothing changed.
const JUMP: f64 = 0.5;
/// A side of the split holds at least this many prints: a few prints at an end always look apart.
const SIDE: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// the first print of the new step, ms
    pub at: i64,
    /// its index among the prints given
    pub first: usize,
    /// the share of prints off the coarser of the two steps before and after it
    pub before: f64,
    pub after: f64,
}

fn count(x: usize) -> f64 {
    f64::from(u32::try_from(x).unwrap_or(u32::MAX))
}

/// `-ln` likelihood of `k` hits in `n` trials at their own share.
fn loss(k: usize, n: usize) -> f64 {
    if k == 0 || k == n {
        return 0.0;
    }
    let (k, n) = (count(k), count(n));
    -(k * (k / n).ln() + (n - k) * ((n - k) / n).ln())
}

/// Where the step went from `old` to `new` (x 1e8) in prints `(t, price x 1e8)` in time order: the split that best parts the prints on the
/// coarser grid from those off it. `None` = the shares of the two sides do not differ the way the change says.
pub fn moment(prints: &[(i64, i64)], old: i64, new: i64) -> Option<Moment> {
    let coarse = old.max(new);
    if coarse <= 0 {
        return None;
    }
    let off: Vec<bool> = prints.iter().map(|p| p.1 % coarse != 0).collect();
    let (n, all) = (off.len(), off.iter().filter(|&&x| x).count());
    let mut best: Option<(f64, usize, usize)> = None;
    let mut seen = 0;
    for (i, &x) in off.iter().enumerate() {
        if i >= SIDE && n - i >= SIDE {
            let cost = loss(seen, i) + loss(all - seen, n - i);
            if best.is_none_or(|b| cost < b.0) {
                best = Some((cost, i, seen));
            }
        }
        seen += usize::from(x);
    }
    let (_, k, hits) = best?;
    let (before, after) = (count(hits) / count(k), count(all - hits) / count(n - k));
    let finer = new < old;
    let jump = if finer {
        after - before
    } else {
        before - after
    };
    if jump < JUMP {
        return None;
    }
    // a finer step shows with its first print off the coarse grid, a coarser one after the last such print
    let first = if finer {
        k + off.get(k..)?.iter().position(|&x| x)?
    } else {
        off.get(..k)?.iter().rposition(|&x| x)? + 1
    };
    let at = prints.get(first)?.0;
    Some(Moment {
        at,
        first,
        before,
        after,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prints one ms apart: on the grid of 100 before `at`, on the grid of 10 from it, one print in 50 off its grid before.
    fn tape(at: i64, n: i64, finer: bool) -> Vec<(i64, i64)> {
        (0..n)
            .map(|t| {
                let fine = (t >= at) == finer;
                let price = if fine {
                    10_000 + 10 * (1 + t % 7)
                } else if t % 50 == 17 {
                    10_003
                } else {
                    10_000 + 100 * (t % 3)
                };
                (t, price)
            })
            .collect()
    }

    #[test]
    fn a_finer_step_starts_at_its_first_print() {
        let m = moment(&tape(400, 1000, true), 100, 10);
        assert_eq!(m.map(|m| m.at), Some(400));
    }

    #[test]
    fn a_coarser_step_starts_after_the_last_fine_print() {
        let m = moment(&tape(700, 1000, false), 10, 100);
        assert_eq!(m.map(|m| m.at), Some(700));
    }

    #[test]
    fn mixed_days_and_the_wrong_way_are_no_change() {
        let mixed: Vec<(i64, i64)> = (0..1000).map(|t| (t, 10_000 + 10 * (t % 5))).collect();
        assert_eq!(moment(&mixed, 100, 10), None);
        assert_eq!(moment(&tape(400, 1000, true), 10, 100), None);
    }
}
