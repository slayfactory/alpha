//! Bands: whole units (coins, 3-day blocks) drawn again with replacement.

use std::collections::BTreeMap;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_is_taken_inside_the_strata() {
        let mut s = Sides::default();
        for (stratum, a, b) in [("low", 2.0, 1.0), ("high", 12.0, 11.0)] {
            s.put("X", stratum, true, a);
            s.put("X", stratum, false, b);
        }
        s.put("Y", "low", true, 100.0);
        let s = s.paired();
        let g = s.gap();
        assert_eq!((s.units(), g.n_a, g.n_b), (1, 2.0, 2.0));
        assert!((g.diff - 1.0).abs() < 1e-12, "{}", g.diff);
    }
}
