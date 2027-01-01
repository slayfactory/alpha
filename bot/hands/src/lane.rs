//! The order of what rests on its way out: which request goes next, and what may be said of a request after its tries. No socket and no clock: [`crate::real`] runs it over HTTPS, the walks over a made exchange.

use alpha_bot_net::skew;

use crate::link::Want;

/// Requests that may wait.
pub const ROOM: usize = 256;
/// An answer to the first try not whole this long after it left is given up: the second goes on a new connection. Shorter than
/// the second's 2 s, so that a request that hangs holds the stops of the other lots under a second, not two.
pub const FIRST_WAIT_MS: u64 = 700;
/// The `recvWindow` of what goes on the lane: under [`FIRST_WAIT_MS`], so that a try given up is not carried out later.
pub const WINDOW_MS: u64 = 600;
const _: () = assert!(WINDOW_MS < FIRST_WAIT_MS);

/// Does `want` go beside the lane, by the lists' thread? The time's question does: one that hangs would hold the stops.
pub fn apart(want: &Want) -> bool {
    matches!(want, Want::Rest { path, .. } if path.as_bytes() == skew::PATH.as_bytes())
}

/// The stops and their cancels first, then the countdowns.
fn class(want: &Want) -> u8 {
    match want {
        Want::Rest { path, .. } if path.as_bytes().starts_with(b"/fapi/v1/countdownCancelAll") => 2,
        _ => 1,
    }
}

/// What waits, each with its class and the order it came in. Of a fixed size: nothing is allocated after the start.
pub struct Lane {
    waiting: Box<[Option<(u8, u64, Want)>]>,
    n: u64,
}

impl Default for Lane {
    fn default() -> Lane {
        Lane {
            waiting: vec![None; ROOM].into_boxed_slice(),
            n: 0,
        }
    }
}

impl Lane {
    /// `false` = no room: asked again later.
    pub fn push(&mut self, want: Want) -> bool {
        let Some(free) = self.waiting.iter_mut().find(|w| w.is_none()) else {
            return false;
        };
        self.n += 1;
        *free = Some((class(&want), self.n, want));
        true
    }

    /// The most urgent request that waits; of equals the oldest, so that a stop and its cancel keep their order.
    pub fn take(&mut self) -> Option<Want> {
        let first = self
            .waiting
            .iter_mut()
            .filter(|w| w.is_some())
            .min_by_key(|w| w.map_or((u8::MAX, u64::MAX), |(class, n, _)| (class, n)))?;
        first.take().map(|(_, _, want)| want)
    }
}

/// May the answer of a second try be taken at its word? The first try had no answer, so the request may have been done. A stop
/// then refused for its stamp is not known to be absent: it is kept as one that may stand, and asked for again by its own id.
pub fn says(post: bool, first_unanswered: bool, code: i64) -> bool {
    !(post && first_unanswered && code == i64::from(skew::OUT_OF_TIME))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link::Text;

    #[test]
    fn the_times_question_is_not_of_the_lane() {
        let rest = |path: &str| Want::Rest {
            post: false,
            path: Text::new(path.as_bytes()).unwrap(),
            key: 0,
            at_ms: 0,
            queued: std::time::Instant::now(),
        };
        assert!(apart(&rest(skew::PATH)));
        assert!(!apart(&rest("/fapi/v1/algoOrder?a=1&")));
        assert!(!apart(&rest("/fapi/v1/countdownCancelAll?a=1&")));
    }
}
