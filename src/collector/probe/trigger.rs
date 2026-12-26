//! TK-1125, В-378: when a burst of requests starts, and how many requests a line may send.

use std::collections::{HashMap, VecDeque};

/// A print this far from the last print at least `QUIET_MS` old is a jump.
pub const JUMP: f64 = 0.02;
pub const QUIET_MS: i64 = 1_000;
/// This many prints of one coin inside `CROWD_MS` are a crowd.
pub const CROWD_PRINTS: u64 = 300;
pub const CROWD_MS: i64 = 24;
/// At most one burst in this time, over all coins.
pub const BURST_GAP_MS: i64 = 10_000;

#[derive(Default)]
struct Coin {
    /// `(T, last price of that ms)`; the front is the newest entry at least `QUIET_MS` old, if there is one.
    prices: VecDeque<(i64, f64)>,
    /// `(T, prints)` of the last `CROWD_MS`.
    recent: VecDeque<(i64, u64)>,
    sum: u64,
}

/// The trade stream of the coins: says whether a print starts the rush.
#[derive(Default)]
pub struct Detector {
    coins: HashMap<String, Coin>,
}

impl Detector {
    /// One print (or one aggregate of `prints` prints) of `sym` at trade time `t_ms`.
    pub fn print(&mut self, sym: &str, t_ms: i64, price: f64, prints: u64) -> Option<&'static str> {
        if !self.coins.contains_key(sym) {
            self.coins.insert(sym.to_string(), Coin::default());
        }
        let c = self.coins.get_mut(sym)?;
        while c.prices.get(1).is_some_and(|p| p.0 <= t_ms - QUIET_MS) {
            c.prices.pop_front();
        }
        let jumped = c.prices.front().is_some_and(|&(t, p)| {
            t <= t_ms - QUIET_MS && p > 0.0 && ((price - p) / p).abs() >= JUMP
        });
        match c.prices.back_mut() {
            Some(b) if b.0 == t_ms => b.1 = price,
            _ => c.prices.push_back((t_ms, price)),
        }
        while c.recent.front().is_some_and(|f| f.0 <= t_ms - CROWD_MS) {
            if let Some((_, n)) = c.recent.pop_front() {
                c.sum = c.sum.saturating_sub(n);
            }
        }
        c.recent.push_back((t_ms, prints));
        c.sum = c.sum.saturating_add(prints);
        if jumped {
            Some("jump")
        } else if c.sum >= CROWD_PRINTS {
            Some("crowd")
        } else {
            None
        }
    }
}

/// One burst in `BURST_GAP_MS`.
#[derive(Default)]
pub struct BurstGate {
    last_ms: Option<i64>,
}

impl BurstGate {
    pub fn admit(&mut self, now_ms: i64) -> bool {
        if self
            .last_ms
            .is_some_and(|l| now_ms.saturating_sub(l) < BURST_GAP_MS)
        {
            return false;
        }
        self.last_ms = Some(now_ms);
        true
    }
}

/// No more than `cap` sends inside any `window_ms`.
pub struct RateGuard {
    cap: usize,
    window_ms: i64,
    sent: VecDeque<i64>,
}

impl RateGuard {
    pub fn new(cap: usize, window_ms: i64) -> Self {
        Self {
            cap,
            window_ms,
            sent: VecDeque::new(),
        }
    }

    /// May a request go now? `true` counts it.
    pub fn allow(&mut self, now_ms: i64) -> bool {
        while self
            .sent
            .front()
            .is_some_and(|&t| t <= now_ms - self.window_ms)
        {
            self.sent.pop_front();
        }
        if self.sent.len() >= self.cap {
            return false;
        }
        self.sent.push_back(now_ms);
        true
    }
}
