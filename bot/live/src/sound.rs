//! Is the clock known well enough to send (live)? The offset against the exchange is taken only from a short round trip
//! ([`crate::slow`]), and the feed itself checks it: the quickest print of each minute must be heard no later than 4 ms after its
//! stamp, and no sooner than it by more than the offset may be wrong by.

/// The quickest print of a minute may be heard this long after its stamp.
const QUICKEST_MOST_NS: i64 = 4_000_000;
/// An offset older than this is no offset: it is asked every minute.
const OFFSET_NS: i64 = 180_000_000_000;
const MINUTE_NS: i64 = 60_000_000_000;

/// A round trip over this may be 2 ms wrong: no better than a shorter one before it, for [`KEPT_NS`].
const POOR_NS: i64 = 4_000_000;
const KEPT_NS: i64 = 600_000_000_000;

/// One measured offset: (exchange's clock less ours), the round trip it was read on, and when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trip {
    pub offset_ns: i64,
    pub rtt_ns: i64,
    pub at_ns: i64,
}

/// The offset to use once `new` is read, and whether it counts as read now. A trip over 4 ms never replaces a better one younger
/// than 10 min; the better one counts as read again if the two agree within the new trip's half.
pub fn keep(best: Option<Trip>, new: Trip) -> (Trip, bool) {
    match best {
        Some(b)
            if new.rtt_ns > POOR_NS && b.rtt_ns < new.rtt_ns && new.at_ns - b.at_ns < KEPT_NS =>
        {
            let agree = (new.offset_ns - b.offset_ns).abs() <= new.rtt_ns / 2;
            (b, agree)
        }
        _ => (new, true),
    }
}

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
    /// read, 0 = no round trip was short enough yet; `error_ns` = what that offset may be wrong by: a print heard before its stamp
    /// by no more than this is a good one.
    pub fn judge(&mut self, now_ns: i64, offset_at_ns: i64, error_ns: i64) -> (bool, Option<i64>) {
        let minute = now_ns / MINUTE_NS;
        if minute > self.minute {
            // the first minute is a part of one: not judged
            self.last = (self.minute > 0).then_some(self.quickest).flatten();
            (self.minute, self.quickest) = (minute, None);
        }
        let fresh = offset_at_ns > 0 && now_ns - offset_at_ns < OFFSET_NS;
        let heard = self
            .last
            .is_some_and(|q| (-error_ns.max(0)..=QUICKEST_MOST_NS).contains(&q));
        (fresh && heard, self.last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_poor_trip_does_not_replace_a_better_young_one() {
        let trip = |offset_ms: i64, rtt_ms: i64, minute: i64| Trip {
            offset_ns: offset_ms * 1_000_000,
            rtt_ns: rtt_ms * 1_000_000,
            at_ns: minute * MINUTE_NS,
        };
        let good = trip(7, 1, 100);
        assert_eq!(keep(None, good), (good, true));
        // 4.5 ms: the good one stays; confirmed if they agree
        assert_eq!(keep(Some(good), trip(8, 5, 101)), (good, true));
        assert_eq!(keep(Some(good), trip(11, 5, 101)), (good, false));
        // under the poor mark, a shorter one, or a good one older than 10 min: the new one
        for new in [trip(8, 4, 101), trip(8, 5, 110)] {
            assert_eq!(keep(Some(good), new), (new, true));
        }
        let shorter = trip(8, 5, 101);
        assert_eq!(keep(Some(trip(7, 6, 100)), shorter), (shorter, true));
    }

    #[test]
    fn entries_go_only_with_a_short_round_trip_and_a_quickest_print_of_0_to_4_ms() {
        let mut s = Sound::default();
        let at = |minute: i64| minute * MINUTE_NS;
        s.print(1_000_000);
        assert_eq!(
            s.judge(at(10), at(10), 0),
            (false, None),
            "nothing judged yet"
        );
        s.print(9_000_000);
        s.print(1_600_000);
        assert_eq!(s.judge(at(11), at(11), 0), (true, Some(1_600_000)));
        assert!(
            !s.judge(at(11) + 1, 0, 0).0,
            "no offset from a short round trip"
        );
        assert!(!s.judge(at(11) + 2, at(11) - OFFSET_NS, 0).0, "an old one");
        for late in [-1_000_000, 4_000_001] {
            let mut s = Sound::default();
            s.judge(at(10), at(10), 0);
            s.print(late);
            assert_eq!(s.judge(at(11), at(11), 0), (false, Some(late)));
        }
        // a minute without a print
        assert_eq!(s.judge(at(13), at(13), 0), (false, None));
    }

    /// The verifier's minutes on loopback: the offset known within 0.3 ms, the quickest print -0.07 to -0.30 ms.
    #[test]
    fn a_print_before_its_stamp_within_the_offsets_error_is_a_good_minute() {
        let at = |minute: i64| minute * MINUTE_NS;
        for (late, error, goes) in [
            (-70_000, 300_000, true),
            (-300_000, 300_000, true),
            (-300_001, 300_000, false),
            (-70_000, 0, false),
        ] {
            let mut s = Sound::default();
            s.judge(at(10), at(10), error);
            s.print(late);
            assert_eq!(s.judge(at(11), at(11), error), (goes, Some(late)));
        }
    }
}
