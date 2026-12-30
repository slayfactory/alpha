//! H-635, the brake on the size of the next order after losses (`kb/task/TK-1125/brake.md`): the critic's definition. A running sum
//! of closed results with fees, each over the working deposit its own order was sized from; its peak; two marks. No clock, open
//! lots are not counted. The replays, the site and the robot take this one.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// A mark goes on from this fall (a share of the deposit) and off once the fall is under the second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub on: f64,
    pub off: f64,
}

/// The falls at which the next orders are halved and quartered.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Form {
    pub half: Mark,
    pub quarter: Option<Mark>,
}

/// The form for the launch: half from 4 % until under 2 %, a quarter from 7 % until under 3.5 %.
pub const LAUNCH: Form = Form {
    half: Mark {
        on: 0.04,
        off: 0.02,
    },
    quarter: Some(Mark {
        on: 0.07,
        off: 0.035,
    }),
};

/// A sum of shares is not exact: a fall on a mark counts as on it.
const EPS: f64 = 1e-9;

/// The whole state: what a robot writes to disk and reads after a restart.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Brake {
    pub sum: f64,
    pub peak: f64,
    pub half: bool,
    pub quarter: bool,
}

fn set(on: bool, mark: Mark, fall: f64) -> bool {
    fall >= if on { mark.off } else { mark.on } - EPS
}

impl Brake {
    /// A piece closed: its $ result with fees, and the working deposit its order was sized from.
    pub fn closed(&mut self, form: &Form, result: f64, work: f64) {
        if work <= 0.0 {
            return;
        }
        self.sum += result / work;
        self.peak = self.peak.max(self.sum);
        let fall = self.peak - self.sum;
        self.half = set(self.half, form.half, fall);
        self.quarter = form.quarter.is_some_and(|m| set(self.quarter, m, fall));
    }

    /// The share of its full size the next order is sent at.
    #[must_use]
    pub fn size(&self) -> f64 {
        if self.quarter {
            0.25
        } else if self.half {
            0.5
        } else {
            1.0
        }
    }
}

#[derive(PartialEq)]
struct Piece {
    t: i64,
    result: f64,
    work: f64,
}

impl Eq for Piece {}

impl PartialOrd for Piece {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Piece {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.t
            .cmp(&o.t)
            .then_with(|| self.result.total_cmp(&o.result))
    }
}

/// The brake inside a replay that walks its lots by the fill: a lot's size is set by what had closed at its **send**, and sends do
/// not come in the order of the fills. A piece must be given before any send past its time is asked for.
pub struct Replay {
    form: Form,
    now: Brake,
    waiting: BinaryHeap<Reverse<Piece>>,
    /// the state after each piece, in time order
    states: Vec<(i64, Brake)>,
}

impl Replay {
    #[must_use]
    pub fn new(form: Form) -> Self {
        Replay {
            form,
            now: Brake::default(),
            waiting: BinaryHeap::new(),
            states: Vec::new(),
        }
    }

    /// A piece that will close at `t`.
    pub fn piece(&mut self, t: i64, result: f64, work: f64) {
        self.waiting.push(Reverse(Piece { t, result, work }));
    }

    /// The size of an order sent at `send`.
    pub fn size(&mut self, send: i64) -> f64 {
        while self.waiting.peek().is_some_and(|p| p.0.t <= send) {
            let Some(Reverse(p)) = self.waiting.pop() else {
                break;
            };
            self.now.closed(&self.form, p.result, p.work);
            self.states.push((p.t, self.now));
        }
        let at = self.states.partition_point(|s| s.0 <= send);
        at.checked_sub(1)
            .and_then(|i| self.states.get(i))
            .map_or(1.0, |s| s.1.size())
    }

    /// The fall of the closed $ from its top at `send`, a share of the working deposit (after [`Self::size`] of that send).
    #[must_use]
    pub fn fall(&self, send: i64) -> f64 {
        let at = self.states.partition_point(|s| s.0 <= send);
        at.checked_sub(1)
            .and_then(|i| self.states.get(i))
            .map_or(0.0, |s| s.1.peak - s.1.sum)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Closes one result on a 500 $ deposit and names the size of the next order.
    fn after(b: &mut Brake, usd: f64) -> f64 {
        b.closed(&LAUNCH, usd, 500.0);
        b.size()
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-12
    }

    #[test]
    fn steps_down_and_back_up() {
        let mut b = Brake::default();
        assert!(near(after(&mut b, 50.0), 1.0));
        // 3.8 % under the peak: full; 4 %: half; 7 %: a quarter
        assert!(near(after(&mut b, -19.0), 1.0));
        assert!(near(after(&mut b, -1.0), 0.5));
        assert!(near(after(&mut b, -15.0), 0.25));
        // 3.6 % under: still a quarter; 3.4 %: the quarter lets go to half, not to full
        assert!(near(after(&mut b, 17.0), 0.25));
        assert!(near(after(&mut b, 1.0), 0.5));
        // 2 % under: half stays; under 2 %: full
        assert!(near(after(&mut b, 7.0), 0.5));
        assert!(near(after(&mut b, 0.5), 1.0));
    }

    #[test]
    fn seven_percent_straight_from_full() {
        let mut b = Brake::default();
        assert!(near(after(&mut b, -35.0), 0.25));
        assert!(b.half && b.quarter);
        // and all the way back in one close
        assert!(near(after(&mut b, 30.0), 1.0));
    }

    #[test]
    fn the_share_is_of_the_deposit_each_order_came_from() {
        let mut b = Brake::default();
        b.closed(&LAUNCH, -30.0, 1_000.0);
        assert!(near(b.size(), 1.0));
        b.closed(&LAUNCH, -10.0, 1_000.0);
        assert!(near(b.size(), 0.5));
    }

    #[test]
    fn a_restart_from_the_stored_state() {
        let mut b = Brake::default();
        for usd in [40.0, -37.0, 16.0] {
            after(&mut b, usd);
        }
        let line = format!("{} {} {} {}", b.sum, b.peak, b.half, b.quarter);
        let w: Vec<&str> = line.split(' ').collect();
        let mut back = Brake {
            sum: w[0].parse().unwrap(),
            peak: w[1].parse().unwrap(),
            half: w[2].parse().unwrap(),
            quarter: w[3].parse().unwrap(),
        };
        assert_eq!(b, back);
        for usd in [3.0, -30.0, 25.0, 30.0] {
            assert!(near(after(&mut b, usd), after(&mut back, usd)));
        }
        assert_eq!(b, back);
    }

    #[test]
    fn a_replay_reads_the_state_at_the_send() {
        let mut r = Replay::new(LAUNCH);
        r.piece(100, -20.0, 500.0);
        r.piece(300, 20.0, 500.0);
        assert!(near(r.size(400), 1.0));
        // asked later for an earlier send: what had closed then
        assert!(near(r.size(200), 0.5));
        assert!(near(r.size(99), 1.0));
    }
}
