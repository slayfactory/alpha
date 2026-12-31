//! Is the clock known well enough to send (live)? The offset against the exchange is taken only from a short round trip
//! ([`crate::slow`]), and the feed itself checks it: the quickest print of each minute must be heard 0 - 4 ms after its stamp.

/// The quickest print of a minute may be heard this long after its stamp, and no sooner than it.
const QUICKEST_MOST_NS: i64 = 4_000_000;
/// An offset older than this is no offset: it is asked every minute.
const OFFSET_NS: i64 = 180_000_000_000;
const MINUTE_NS: i64 = 60_000_000_000;

#[derive(Default)]
pub struct Sound {
    minute: i64,
    /// Of the minute under way.
    quickest: Option<i64>,
    /// Of the last whole minute.
    last: Option<i64>,
}

impl Sound {
    /// A print heard `late_ns` after its stamp, on the exchange's scale as we hold it.
    pub fn print(&mut self, late_ns: i64) {
        self.quickest = Some(self.quickest.map_or(late_ns, |q| q.min(late_ns)));
    }

    /// `(may entries go, the quickest print of the last whole minute)` at `now_ns`; `offset_ns_at` = when the offset in use was
    /// read, 0 = no round trip was short enough yet.
    pub fn judge(&mut self, now_ns: i64, offset_at_ns: i64) -> (bool, Option<i64>) {
        let minute = now_ns / MINUTE_NS;
        if minute > self.minute {
            // the first minute is a part of one: not judged
            self.last = (self.minute > 0).then_some(self.quickest).flatten();
            (self.minute, self.quickest) = (minute, None);
        }
        let fresh = offset_at_ns > 0 && now_ns - offset_at_ns < OFFSET_NS;
        let heard = self
            .last
            .is_some_and(|q| (0..=QUICKEST_MOST_NS).contains(&q));
        (fresh && heard, self.last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_go_only_with_a_short_round_trip_and_a_quickest_print_of_0_to_4_ms() {
        let mut s = Sound::default();
        let at = |minute: i64| minute * MINUTE_NS;
        s.print(1_000_000);
        assert_eq!(s.judge(at(10), at(10)), (false, None), "nothing judged yet");
        s.print(9_000_000);
        s.print(1_600_000);
        assert_eq!(s.judge(at(11), at(11)), (true, Some(1_600_000)));
        assert!(
            !s.judge(at(11) + 1, 0).0,
            "no offset from a short round trip"
        );
        assert!(!s.judge(at(11) + 2, at(11) - OFFSET_NS).0, "an old one");
        for late in [-1_000_000, 4_000_001] {
            let mut s = Sound::default();
            s.judge(at(10), at(10));
            s.print(late);
            assert_eq!(s.judge(at(11), at(11)), (false, Some(late)));
        }
        // a minute without a print
        assert_eq!(s.judge(at(13), at(13)), (false, None));
    }
}
