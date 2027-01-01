//! The exchange's clock less ours, learned when it refuses a stamp ([`OUT_OF_TIME`]): one way for every program that signs.
//!
//! [`Skew::refused`] asks for the time; while [`Skew::wanted`] the caller sends [`PATH`] when [`Skew::ask`] says so and gives the
//! answer to [`Skew::answered`]. From then every stamp is the caller's wall clock and [`Skew::ms`].

/// The exchange's time, not signed.
pub const PATH: &str = "/fapi/v1/time";
/// The exchange's code for a stamp outside its window.
pub const OUT_OF_TIME: i32 = -1021;
/// A question with no answer for this long is asked again.
const LOST_NS: i64 = 2_000_000_000;

#[derive(Clone, Copy, Debug, Default)]
pub struct Skew {
    ms: i64,
    wanted: bool,
    /// The question in the air: our wall clock, ms, and the monotonic one, ns, at its send.
    sent: Option<(i64, i64)>,
}

impl Skew {
    /// The last answer showed no more than the road's doubt: the clock is where it was.
    pub fn keep(&mut self, ms: i64) {
        self.ms = ms;
    }

    /// What is added to our wall clock to stamp a request.
    pub fn ms(&self) -> i64 {
        self.ms
    }

    /// A stamp was refused, or the clock has jumped: the time is to be asked.
    pub fn refused(&mut self) {
        self.wanted = true;
    }

    /// Is the time still to be learned?
    pub fn wanted(&self) -> bool {
        self.wanted
    }

    /// The time cannot be had: the caller goes on with what it has, and a next refusal asks again.
    pub fn give_up(&mut self) {
        (self.wanted, self.sent) = (false, None);
    }

    /// `true` = send [`PATH`] now.
    pub fn ask(&mut self, wall_ms: i64, mono_ns: i64) -> bool {
        let waiting = self.sent.is_some_and(|s| mono_ns - s.1 < LOST_NS);
        if !self.wanted || waiting {
            return false;
        }
        self.sent = Some((wall_ms, mono_ns));
        true
    }

    /// The question will not be answered: [`Skew::ask`] sends the next.
    pub fn lost(&mut self) {
        self.sent = None;
    }

    /// The answer's body. `Some(uncertainty, ns)` = learned, to half of the round trip.
    pub fn answered(&mut self, body: &[u8], mono_ns: i64) -> Option<i64> {
        let key = b"\"serverTime\":";
        let at = body.windows(key.len()).position(|w| w == key)? + key.len();
        let digits = body
            .get(at..)?
            .iter()
            .skip_while(|b| b.is_ascii_whitespace());
        let server = digits
            .take_while(|b| b.is_ascii_digit())
            .try_fold(0_i64, |n, &b| {
                n.checked_mul(10)?.checked_add(i64::from(b - b'0'))
            })?;
        self.learned(server, mono_ns)
    }

    /// [`Skew::answered`] for who has read the answer's `serverTime` already.
    pub fn learned(&mut self, server: i64, mono_ns: i64) -> Option<i64> {
        let (wall_ms, sent) = self.sent.take()?;
        if server <= 0 {
            return None;
        }
        let road = (mono_ns - sent).max(0);
        self.ms = server - (wall_ms + road / 2_000_000);
        self.wanted = false;
        Some(road / 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learned_from_the_answer_and_the_road() {
        let mut s = Skew::default();
        assert!(!s.ask(1_000, 0));
        s.refused();
        assert!(s.ask(1_000, 0));
        assert!(!s.ask(1_001, 1_000_000), "one in the air");
        let road = s.answered(br#"{"serverTime":5003}"#, 6_000_000);
        assert_eq!((road, s.ms(), s.wanted()), (Some(3_000_000), 4_000, false));
    }
}
