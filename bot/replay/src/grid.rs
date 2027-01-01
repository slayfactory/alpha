//! A coin's price grid as its prints of a day show it: a second reading of the exchange's `tickSize`, beside the file the program
//! writes once at the day's start. A few prints off a right tick are ordinary, and the exchange changes ticks inside a day.

/// A print in [`STRAY`] off a grid is a stray of it. The largest share of a right tick's strays on twelve days of 515 - 524 coins
/// was 2.55 %; a tick twice too coarse leaves about half of the prints off.
const STRAY: usize = 20;
/// A side of a change has to have so many prints,
const SIDE: usize = 100;
/// the coarser side so many prices among them (a still price stands on any coarser grid),
const PRICES: usize = 10;
/// and the finer side over three prints in ten off the coarser grid (a change by 2 leaves half off).
const MOSTLY: usize = 3;

/// The change of a tick within the day: from `at` on prints stand on `after`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    pub at: i64,
    pub before: i64,
    pub after: i64,
}

/// What the prints of one day say of a coin's grid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    /// The coarsest step of [`steps`] all but the strays of the day stand on.
    pub day: i64,
    /// The tick asked about, or `day` with none.
    pub tick: i64,
    /// Prints off `tick`, of `prints`.
    pub off: usize,
    pub prints: usize,
    pub change: Option<Change>,
}

impl Grid {
    /// Are the prints off the asked tick no more than strays?
    pub fn holds(&self) -> bool {
        self.off * STRAY < self.prints
    }

    /// The change that the asked tick is a side of.
    pub fn changed(&self) -> Option<Change> {
        self.change
            .filter(|c| c.before == self.tick || c.after == self.tick)
    }

    /// The tick in force at `ms`: the change's side where there is one, else the asked one.
    pub fn at(&self, ms: i64) -> i64 {
        match self.changed() {
            Some(c) if ms < c.at => c.before,
            Some(c) => c.after,
            None => self.tick,
        }
    }
}

/// 1, 2, 2.5 and 5 by the powers of ten, in 1e-8, the coarsest first: the steps a tick of the exchange is.
fn steps() -> impl Iterator<Item = i64> {
    (0..13).rev().flat_map(|e| {
        let ten = 10_i64.pow(e);
        let quarter = (ten > 1).then_some(ten * 5 / 2);
        [Some(5 * ten), quarter, Some(2 * ten), Some(ten)]
            .into_iter()
            .flatten()
    })
}

/// How many of the prints are off `step`.
fn off(prints: &[(i64, i64)], step: i64) -> usize {
    prints.iter().filter(|p| p.1 % step != 0).count()
}

fn clean(prints: &[(i64, i64)], step: i64) -> bool {
    off(prints, step) * STRAY < prints.len()
}

/// A print off the coarser grid says more of the side it is on than one on it: a right grid has a print in a hundred off it,
/// a finer one from a half to nine in ten.
const TELLS: usize = 4;

/// Where the prints go from `a` to `b`: the likeliest place, if both sides are then clean and the two grids differ indeed.
fn split(prints: &[(i64, i64)], a: i64, b: i64) -> Option<usize> {
    let n = prints.len();
    // the first and the last prints already have to stand on their steps: this keeps the whole day from being read for each pair
    if n < 2 * SIDE || !clean(prints.get(..SIDE)?, a) || !clean(prints.get(n - SIDE..)?, b) {
        return None;
    }
    let coarse = a.max(b);
    // what a print costs on the side of `step`
    let cost = |px: i64, step: i64| match (px % coarse == 0, step == coarse) {
        (false, true) => TELLS,
        (true, false) => 1,
        _ => 0,
    };
    let mut total: usize = prints.iter().map(|p| cost(p.1, b)).sum();
    let (mut best, mut at) = (usize::MAX, 0);
    for (k, p) in prints.iter().enumerate() {
        if k >= SIDE && k <= n - SIDE && total < best {
            (best, at) = (total, k);
        }
        total = total + cost(p.1, a) - cost(p.1, b);
    }
    let (before, after) = (prints.get(..at)?, prints.get(at..)?);
    let (coarser, finer) = if a > b {
        (before, after)
    } else {
        (after, before)
    };
    let mut prices: Vec<i64> = Vec::with_capacity(PRICES);
    for p in coarser {
        if prices.len() < PRICES && !prices.contains(&p.1) {
            prices.push(p.1);
        }
    }
    let differ = off(finer, coarse) * 10 > finer.len() * MOSTLY && prices.len() == PRICES;
    (at > 0 && differ && clean(before, a) && clean(after, b)).then_some(at)
}

/// A coin that leaves the exchange ends its last day in a burst of settlement prints, all at one price off its grid.
const BURST: usize = 20;

/// The prints without that burst: it is not a tick.
fn living(prints: &[(i64, i64)]) -> &[(i64, i64)] {
    let Some(&(_, last)) = prints.last() else {
        return prints;
    };
    let from = prints
        .iter()
        .rposition(|p| p.1 != last)
        .map_or(0, |i| i + 1);
    let (head, burst) = prints.split_at(from);
    let off_it = || {
        steps()
            .find(|&s| clean(head, s))
            .is_some_and(|s| last % s != 0)
    };
    if burst.len() >= BURST && head.len() >= SIDE && off_it() {
        head
    } else {
        prints
    }
}

/// `prints` = (ms, price) of one coin's day in the order of time; `tick` = the saved one, where there is one.
pub fn read(prints: &[(i64, i64)], tick: Option<i64>) -> Grid {
    let prints = living(prints);
    let day = steps().find(|&s| clean(prints, s)).unwrap_or(1);
    let tick = tick.unwrap_or(day).max(1);
    // the change to or from the coarsest other step that both sides of it stand on
    let change = steps().filter(|&s| s != tick).find_map(|s| {
        [(tick, s), (s, tick)].into_iter().find_map(|(a, b)| {
            let at = split(prints, a, b)?;
            let ms = prints.get(at)?.0;
            Some(Change {
                at: ms,
                before: a,
                after: b,
            })
        })
    });
    Grid {
        day,
        tick,
        off: off(prints, tick),
        prints: prints.len(),
        change,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A thousand prints a second apart on each of the stretches, every price a multiple of the stretch's step and of no
    /// coarser one but by chance.
    fn day(stretches: &[i64]) -> Vec<(i64, i64)> {
        let mut out = Vec::new();
        for &step in stretches {
            for k in 0..1_000 {
                let ms = out.len() as i64 * 1_000;
                out.push((ms, 1_000_000 + step * (k * 7 % 41)));
            }
        }
        out
    }

    #[test]
    fn a_right_tick_keeps_its_strays() {
        let mut p = day(&[1_000, 1_000]);
        for k in [5, 400, 401, 1_990] {
            p[k].1 += 100;
        }
        let g = read(&p, Some(1_000));
        assert_eq!((g.off, g.holds(), g.change, g.day), (4, true, None, 1_000));
    }

    #[test]
    fn a_change_within_the_day_is_found_both_ways_and_from_either_tick() {
        for (first, second) in [(1_000, 100), (100, 1_000), (200, 100), (1_000, 250)] {
            let p = day(&[first, second]);
            let want = Change {
                at: 1_000_000,
                before: first,
                after: second,
            };
            for tick in [Some(first), Some(second), None] {
                let g = read(&p, tick);
                let got = g.changed().expect("a change");
                assert_eq!((got.before, got.after), (first, second), "{tick:?}");
                // a coarser price may stand on the finer side of the border by chance
                assert!((got.at - want.at).abs() <= 5_000, "{tick:?}: {got:?}");
                assert_eq!((g.at(0), g.at(1_999_000)), (first, second), "{tick:?}");
            }
        }
    }

    #[test]
    fn a_wrong_tick_is_no_change_and_does_not_hold() {
        let p = day(&[1_000, 1_000]);
        for wrong in [2_000, 5_000, 10_000] {
            let g = read(&p, Some(wrong));
            assert!(!g.holds(), "{wrong}: {g:?}");
            assert_eq!(g.changed(), None, "{wrong}");
        }
        // a finer one holds: the day's grid says what it is
        let g = read(&p, Some(100));
        assert_eq!((g.holds(), g.day, g.changed()), (true, 1_000, None));
    }

    #[test]
    fn a_still_price_at_the_end_is_no_change() {
        let mut p = day(&[100]);
        let n = p.len() as i64;
        p.extend((n..n + 300).map(|k| (k * 1_000, 1_000_000)));
        assert_eq!(read(&p, Some(100)).change, None);
        assert_eq!(read(&p, None).change, None);
    }

    #[test]
    fn the_settlement_burst_of_a_delisting_is_no_change() {
        let mut p = day(&[1_000]);
        let n = p.len() as i64;
        p.extend((n..n + 600).map(|k| (k * 1_000, 1_234_560)));
        let g = read(&p, Some(1_000));
        assert_eq!((g.off, g.holds(), g.change, g.day), (0, true, None, 1_000));
        assert_eq!(read(&p, None).tick, 1_000);
    }

    #[test]
    fn the_steps_are_whole_and_fall() {
        let all: Vec<i64> = steps().collect();
        assert!(all.windows(2).all(|w| w[0] > w[1]), "{all:?}");
        assert!(all.ends_with(&[25, 20, 10, 5, 2, 1]), "{all:?}");
    }
}
