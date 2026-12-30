//! The draws of H-636 (`kb/task/TK-1125/delay-tail.md`): a number fixed by its parts, the news' lateness and an order's way.
//! Owner: «типа отработка p99» · «ну да у нас очевидно считается не avg p99 а терминальный хвост».

/// The news' lateness, ms, at these shares of the sends (`feed-lateness.md`, last print of the send's ms).
const SHARES: [f64; 8] = [0.0, 0.05, 0.25, 0.5, 0.75, 0.9, 0.99, 1.0];
pub(in crate::assembly) const NEWS: [(&str, [f64; 8]); 2] = [
    ("news autumn", [2.0, 2.4, 3.0, 3.3, 4.0, 7.2, 11.0, 14.0]),
    ("news Feb-Jul", [1.8, 2.4, 2.9, 3.7, 4.6, 6.0, 27.2, 40.0]),
];
/// The normal's 90th percentile: a way's one in ten over twice the middle.
const Z90: f64 = 1.281_551_565_5;

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// A number of `[0, 1)` fixed by its parts.
pub(in crate::assembly) fn uniform(parts: &[u64]) -> f64 {
    let h = parts.iter().fold(0, |h, &p| mix(h ^ p));
    count(usize::try_from(h >> 34).unwrap_or(0)) / count(1 << 30)
}

pub(in crate::assembly) fn hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

pub(in crate::assembly) fn lateness(table: &[f64; 8], u: f64) -> f64 {
    along(&SHARES, table, u)
}

/// The value at share `u`, straight between the table's own points.
fn along(shares: &[f64], table: &[f64], u: f64) -> f64 {
    for (s, v) in shares.windows(2).zip(table.windows(2)) {
        if let ([a, b], [x, y]) = (s, v) {
            if u <= *b {
                return x + (y - x) * (u - a) / (b - a);
            }
        }
    }
    table.last().copied().unwrap_or(0.0)
}

pub(in crate::assembly) fn way(middle: f64, u: f64, v: f64) -> f64 {
    if middle <= 0.0 {
        return 0.0;
    }
    let z = (-2.0 * (1.0 - u).ln()).sqrt() * (std::f64::consts::TAU * v).cos();
    middle * (std::f64::consts::LN_2 / Z90 * z).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn the_news_lateness_is_the_tables_own_at_its_shares() {
        let t = &NEWS[0].1;
        assert!(near(lateness(t, 0.5), 3.3));
        assert!(near(lateness(t, 0.9), 7.2));
        assert!(near(lateness(t, 1.0), 14.0));
        assert!(near(lateness(t, 0.825), 5.6));
    }

    #[test]
    fn the_way_is_one_in_ten_over_twice_its_middle() {
        // the draw's angle 0: z = sqrt(-2 ln(1 - u))
        assert!(near(way(0.0, 0.3, 0.7), 0.0));
        let u = 1.0 - (-Z90 * Z90 / 2.0).exp();
        assert!(near(way(1.5, u, 0.0), 3.0));
        assert!(near(way(1.5, 0.0, 0.0), 1.5));
    }

    #[test]
    fn a_draw_is_fixed_by_its_parts() {
        let a = uniform(&[1, 2, 3]);
        assert!((0.0..1.0).contains(&a));
        assert!(near(a, uniform(&[1, 2, 3])));
        assert!(!near(a, uniform(&[1, 2, 4])));
        let n = 10_000;
        let under = (0..n).filter(|&k| uniform(&[k, 7]) < 0.18).count();
        assert!((1_650..1_950).contains(&under));
    }
}
