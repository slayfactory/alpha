//! The way out of one lot over the prints of its coin: the stop as the live rule has it (not sent before the news of the fill, 4 ms; the order flies
//! 4 ms and takes the first print of the exit's own side) against a market order sent at a clock.

use alpha::wickentry::walk::{exit_side_ok, stop_edge};

/// ms from the fill to its news, and from an order's send to the exchange.
pub const NEWS_MS: i64 = 4;
pub const FLIGHT_MS: i64 = 4;

/// The prints of a coin: time, price, `bm` (the buyer was the maker).
#[derive(Clone, Copy)]
pub struct Prints<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
    pub bm: &'a [bool],
}

impl Prints<'_> {
    /// The first print from `at` whose aggressor is the exit's own side.
    pub fn own_from(&self, sd: f64, at: i64) -> Option<usize> {
        let from = self.t.partition_point(|&v| v < at);
        (from..self.t.len()).find(|&k| exit_side_ok(Some(self.bm), k, sd))
    }

    /// The print that filled the lot: the first of its ms at our price or beyond it.
    pub fn fill_print(&self, sd: f64, t_in: i64, p_in: f64) -> Option<usize> {
        let from = self.t.partition_point(|&v| v < t_in);
        (from..self.t.len())
            .take_while(|&k| self.t.get(k) == Some(&t_in))
            .find(|&k| {
                self.p
                    .get(k)
                    .is_some_and(|&p| sd * (p - p_in) <= p_in * 1e-12)
            })
    }

    /// The first print from `ie` at the stop or beyond it, of either side.
    pub fn stop_trigger(&self, sd: f64, stop: f64, ie: usize) -> Option<usize> {
        let edge = stop_edge(sd, stop);
        self.p
            .get(ie..)?
            .iter()
            .position(|&p| sd * p <= edge)
            .map(|k| ie + k)
    }

    /// Best and worst of the prints `ie ..= kx` against the entry, bps: (>= 0, <= 0).
    pub fn excursion(&self, sd: f64, p_in: f64, ie: usize, kx: usize) -> (f64, f64) {
        self.p.get(ie..=kx.max(ie)).unwrap_or(&[]).iter().fold(
            (0.0_f64, 0.0_f64),
            |(hi, lo), &p| {
                let x = sd * (p - p_in) / p_in * 1e4;
                (hi.max(x), lo.min(x))
            },
        )
    }
}

/// The send time of the stop's order: at the trigger, not before the news of the position's last fill.
pub fn stop_send(tape: &Prints<'_>, trigger: Option<usize>, armed: i64) -> Option<i64> {
    trigger
        .and_then(|k| tape.t.get(k))
        .map(|&t| t.max(armed + NEWS_MS))
}

/// Which order leaves first: the stop (a tie is the stop's) or the clock's.
pub fn first_send(stop: Option<i64>, clock: i64) -> (i64, bool) {
    match stop {
        Some(s) if s <= clock => (s, true),
        _ => (clock, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: [i64; 7] = [1000, 1000, 1002, 1007, 1010, 1011, 1020];
    const P: [f64; 7] = [101.0, 100.0, 99.0, 98.0, 98.5, 99.5, 97.0];
    const BM: [bool; 7] = [true, true, false, true, false, true, true];

    fn tape() -> Prints<'static> {
        Prints {
            t: &T,
            p: &P,
            bm: &BM,
        }
    }

    #[test]
    fn a_long_leaves_on_a_sellers_print_and_a_short_on_a_buyers() {
        assert_eq!(tape().own_from(1.0, 1002), Some(3));
        assert_eq!(tape().own_from(-1.0, 1007), Some(4));
        assert_eq!(tape().own_from(1.0, 1021), None);
    }

    #[test]
    fn the_fill_print_is_the_first_at_our_price_in_its_ms() {
        assert_eq!(tape().fill_print(1.0, 1000, 100.0), Some(1));
        assert_eq!(tape().fill_print(1.0, 1000, 99.0), None);
    }

    #[test]
    fn the_stop_is_not_sent_before_the_news_of_the_fill() {
        let k = tape().stop_trigger(1.0, 99.0, 1);
        assert_eq!(k, Some(2));
        assert_eq!(stop_send(&tape(), k, 1000), Some(1004));
        assert_eq!(stop_send(&tape(), Some(6), 1000), Some(1020));
    }

    #[test]
    fn a_clock_ending_in_the_flight_of_a_stop_keeps_the_stop() {
        // the stop left at 1007, the clock rings at 1008, the stop's print comes at 1011
        assert_eq!(first_send(Some(1007), 1008), (1007, true));
        assert_eq!(first_send(Some(1007), 1007), (1007, true));
        assert_eq!(first_send(Some(1009), 1008), (1008, false));
        assert_eq!(first_send(None, 1008), (1008, false));
    }

    #[test]
    fn excursion_runs_from_the_fill_print_to_the_exit_print() {
        let (hi, lo) = tape().excursion(1.0, 100.0, 1, 3);
        assert!(hi.abs() < 1e-9 && (lo + 200.0).abs() < 1e-9);
    }
}
