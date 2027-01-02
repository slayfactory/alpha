//! The order of what rests on its way out: which request goes next, and what may be said of a request after its tries. No socket and no clock: [`crate::real`] runs it over HTTPS, the walks over a made exchange.

use alpha_bot_net::skew;

use crate::link::Want;

/// Requests that may wait.
pub const ROOM: usize = 256;
/// The connections that serve the lane: a request that hangs holds one, the stops go on by the other.
pub const CONNECTIONS: usize = 2;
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

/// A close with no order connection first, then the lots' own stops and their cancels, then the stops and theirs, the countdowns, the trigger dummies.
fn class(want: &Want) -> u8 {
    match want {
        Want::Rest { key, .. } if crate::road::is_key(*key) => 0,
        Want::Rest { key, .. } if crate::own::is_key(*key) => 1,
        Want::Rest { key, .. } if crate::trigger::is_key(*key) => 4,
        Want::Rest { path, .. } if path.as_bytes().starts_with(b"/fapi/v1/countdownCancelAll") => 3,
        _ => 2,
    }
}

fn key_of(want: &Want) -> u32 {
    match want {
        Want::Rest { key, .. } => *key,
        _ => 0,
    }
}

/// A cancel of all a coin's orders goes alone: what came before it is done first, what came after goes after it.
fn alone(want: &Want) -> bool {
    let Want::Rest { path, .. } = want else {
        return false;
    };
    let path = path.as_bytes();
    path.starts_with(b"/fapi/v1/algoOpenOrders") || path.starts_with(b"/fapi/v1/allOpenOrders")
}

/// What waits, each with its class and the order it came in. Of a fixed size: nothing is allocated after the start.
pub struct Lane {
    waiting: Box<[Option<(u8, u64, Want)>]>,
    n: u64,
    /// What the connections have in the air: the key, and whether it goes alone.
    flying: [Option<(u32, bool)>; CONNECTIONS],
}

impl Default for Lane {
    fn default() -> Lane {
        Lane {
            waiting: vec![None; ROOM].into_boxed_slice(),
            n: 0,
            flying: [None; CONNECTIONS],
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

    /// The most urgent request that may go now; of equals the oldest. Nothing goes beside one of its own key, so that a stop
    /// and its cancel keep their order. It is in the air until [`Lane::done`].
    pub fn take(&mut self) -> Option<Want> {
        if self.flying.iter().flatten().any(|f| f.1) {
            return None;
        }
        let free = self.flying.iter().position(Option::is_none)?;
        let flying = self.flying;
        // one trigger dummy in the air at most: the other connection is always the stops'
        let dummy = flying.iter().flatten().any(|f| crate::trigger::is_key(f.0));
        let may = |want: &Want| {
            let key = key_of(want);
            flying.iter().flatten().all(|f| f.0 != key) && !(dummy && crate::trigger::is_key(key))
        };
        let first = self
            .waiting
            .iter_mut()
            .filter(|w| w.is_some_and(|(_, _, want)| alone(&want) || may(&want)))
            .min_by_key(|w| w.map_or((u8::MAX, u64::MAX), |(class, n, _)| (class, n)))?;
        // one that goes alone holds all that came after it until the others are back
        if first.is_some_and(|(_, _, want)| alone(&want)) && flying.iter().any(Option::is_some) {
            return None;
        }
        let (_, _, want) = first.take()?;
        if let Some(to) = self.flying.get_mut(free) {
            *to = Some((key_of(&want), alone(&want)));
        }
        Some(want)
    }

    /// The request of `key` is over: answered or given up.
    pub fn done(&mut self, key: u32) {
        let mut of = self
            .flying
            .iter_mut()
            .filter(|f| f.is_some_and(|f| f.0 == key));
        if let Some(over) = of.next() {
            *over = None;
        }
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

    fn of(path: &str, key: u32) -> Want {
        Want::Rest {
            post: false,
            path: Text::new(path.as_bytes()).unwrap(),
            key,
            at_ms: 0,
            queued: std::time::Instant::now(),
        }
    }

    #[test]
    fn two_connections_keep_the_order_that_matters() {
        let stop = "/fapi/v1/algoOrder?a=1&";
        let all = "/fapi/v1/algoOpenOrders?recvWindow=600&symbol=A&";
        let mut lane = Lane::default();
        for want in [
            of(stop, 1),
            of(stop, 1),
            of(stop, 2),
            of(all, 0),
            of(stop, 3),
        ] {
            assert!(lane.push(want));
        }
        let keys = |lane: &mut Lane| lane.take().map(|w| key_of(&w));
        // its cancel waits for the stop, the next lot's does not
        assert_eq!((keys(&mut lane), keys(&mut lane)), (Some(1), Some(2)));
        lane.done(2);
        // the cancel of all waits for the air to be empty, and holds what came after it
        assert_eq!(keys(&mut lane), None);
        lane.done(1);
        assert_eq!((keys(&mut lane), keys(&mut lane)), (Some(1), None));
        lane.done(1);
        assert_eq!((keys(&mut lane), keys(&mut lane)), (Some(0), None));
        lane.done(0);
        assert_eq!(keys(&mut lane), Some(3));
    }

    #[test]
    fn two_trigger_dummies_never_hold_both_connections() {
        let (path, one) = ("/fapi/v1/algoOrder?a=1&", crate::trigger::FIRST + 1);
        let mut lane = Lane::default();
        assert!(lane.push(of(path, one)) && lane.push(of(path, one + 1)));
        let keys = |lane: &mut Lane| lane.take().map(|w| key_of(&w));
        assert_eq!((keys(&mut lane), keys(&mut lane)), (Some(one), None));
        // a stop that comes now has a connection at once
        assert!(lane.push(of(path, 5)));
        assert_eq!(keys(&mut lane), Some(5));
        lane.done(one);
        assert_eq!(keys(&mut lane), Some(one + 1));
    }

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
