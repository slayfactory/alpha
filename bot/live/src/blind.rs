//! Why a coin's blow would be refused `Blind`, for the log. The core says only «blind»; this keeps the same clocks beside it
//! (`main_loop`: silence, lost prints, the 1 040 s of bars, the 240 minutes of a still coin), reading nothing of its state.

use alpha_bot::coin::{listed, Rules};
use alpha_bot::types::{Ns, Px, NS_IN_MS};

const WARM_MS: i64 = 1_040_000;
const STILL_MINUTES: i64 = 240;
const MINUTE_MS: i64 = 60_000;
/// `Settings::silence_ms`.
const SILENCE_NS: Ns = 1_000 * NS_IN_MS;

/// What holds a coin, and how much longer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blind {
    /// No print of it since the start or the last silence.
    NoPrint,
    /// Lost prints: the 1 040 s after the hole.
    Hole { left_s: i64 },
    /// The 1 040 s of bars.
    WarmUp { left_s: i64 },
    /// A long on a coin off the list: the 240 closed minutes.
    Minutes { left_min: i64 },
}

/// The coins of the table by what holds them now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Census {
    pub coins: u32,
    /// Not traded by their rules (no step of yesterday, not a dollar quote), whatever else holds them.
    pub not_traded: u32,
    pub no_print: u32,
    pub hole: u32,
    pub hole_left_s: i64,
    pub warm_up: u32,
    pub warm_up_left_s: i64,
    /// Longs only, of coins off the list.
    pub minutes: u32,
    pub minutes_left: i64,
    /// Nothing holds them.
    pub open: u32,
    /// Silences since the start.
    pub silences: u32,
}

#[derive(Clone, Copy, Default)]
struct Clocks {
    rules: Rules,
    first_ms: Option<i64>,
    hole_until_ms: i64,
    past: Option<(i64, i64)>,
    last_px: Px,
}

pub struct Watch {
    coins: Box<[Clocks]>,
    heard_since_ms: Option<i64>,
    last_print: Option<Ns>,
    silences: u32,
}

impl Watch {
    pub fn new(coins: usize) -> Watch {
        Watch {
            coins: vec![Clocks::default(); coins].into_boxed_slice(),
            heard_since_ms: None,
            last_print: None,
            silences: 0,
        }
    }

    pub fn rules(&mut self, coin: usize, rules: Rules) {
        if let Some(c) = self.coins.get_mut(coin) {
            c.rules = rules;
        }
    }

    /// `at` as the core was given it.
    pub fn print(&mut self, coin: usize, t_ms: i64, px: Px, at: Ns) {
        if self
            .last_print
            .is_some_and(|l| at >= l.saturating_add(SILENCE_NS))
        {
            self.silences += 1;
            self.heard_since_ms = None;
            for c in &mut self.coins {
                (c.first_ms, c.past) = (None, None);
            }
        }
        self.last_print = Some(at);
        self.heard_since_ms.get_or_insert(t_ms);
        if let Some(c) = self.coins.get_mut(coin) {
            c.first_ms.get_or_insert(t_ms);
            c.last_px = px;
        }
    }

    pub fn hole(&mut self, coin: usize, at: Ns) {
        if let Some(c) = self.coins.get_mut(coin) {
            c.hole_until_ms = at.div_euclid(NS_IN_MS).saturating_add(WARM_MS);
        }
    }

    /// The same run of minutes as `Bot::past_closes` keeps. Allocates.
    pub fn past(&mut self, coin: usize, now_ms: i64, closes: &[(i64, Px)]) {
        let Some(c) = self.coins.get_mut(coin) else {
            return;
        };
        let running = now_ms.div_euclid(MINUTE_MS);
        let mut minutes: Vec<i64> = closes
            .iter()
            .map(|&(open_ms, _)| open_ms.div_euclid(MINUTE_MS))
            .filter(|&m| m < running)
            .collect();
        minutes.sort_unstable();
        minutes.dedup();
        let Some(&last) = minutes.last() else {
            return;
        };
        let mut first = last;
        for &m in minutes.iter().rev() {
            if m < first - 1 {
                break;
            }
            first = m;
        }
        c.past = Some((first, last));
    }

    pub fn silences(&self) -> u64 {
        u64::from(self.silences)
    }

    /// What holds `coin` at `ms` of the exchange; `None` = nothing.
    pub fn why(&self, coin: usize, ms: i64) -> Option<Blind> {
        let c = self.coins.get(coin)?;
        let left = |until: i64| (until - ms + 999).div_euclid(1_000);
        if ms < c.hole_until_ms {
            return Some(Blind::Hole {
                left_s: left(c.hole_until_ms),
            });
        }
        let Some(first) = c.first_ms else {
            return Some(Blind::NoPrint);
        };
        if ms - first < WARM_MS {
            return Some(Blind::WarmUp {
                left_s: left(first + WARM_MS),
            });
        }
        if listed(c.rules.step80, c.last_px) {
            return None;
        }
        let minute = |t: i64| t.div_euclid(MINUTE_MS);
        let mut since = minute(first);
        if let (Some((from, to)), Some(heard)) = (c.past, self.heard_since_ms) {
            if to + 1 >= minute(heard) {
                since = since.min(from);
            }
        }
        let behind = minute(ms) - since;
        (behind <= STILL_MINUTES).then_some(Blind::Minutes {
            left_min: STILL_MINUTES + 1 - behind,
        })
    }

    pub fn census(&self, ms: i64) -> Census {
        let mut s = Census {
            silences: self.silences,
            ..Census::default()
        };
        for (i, c) in self.coins.iter().enumerate() {
            // A place of the table with no coin yet.
            if c.rules == Rules::default() && c.first_ms.is_none() {
                continue;
            }
            s.coins += 1;
            s.not_traded += u32::from(!c.rules.traded);
            match self.why(i, ms) {
                None => s.open += 1,
                Some(Blind::NoPrint) => s.no_print += 1,
                Some(Blind::Hole { left_s }) => {
                    s.hole += 1;
                    s.hole_left_s = s.hole_left_s.max(left_s);
                }
                Some(Blind::WarmUp { left_s }) => {
                    s.warm_up += 1;
                    s.warm_up_left_s = s.warm_up_left_s.max(left_s);
                }
                Some(Blind::Minutes { left_min }) => {
                    s.minutes += 1;
                    s.minutes_left = s.minutes_left.max(left_min);
                }
            }
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warm_up_then_the_minutes_of_an_off_list_coin_then_a_hole() {
        let mut w = Watch::new(2);
        // off the list: a step of 1 at a price of 1 000
        let rules = Rules::new(1, 1, 1, true, false, Some(1));
        w.rules(0, rules);
        let t = 600 * MINUTE_MS;
        assert_eq!(w.why(0, t), Some(Blind::NoPrint));
        w.print(0, t, 1_000, t * NS_IN_MS);
        assert_eq!(w.why(0, t + 40_000), Some(Blind::WarmUp { left_s: 1_000 }));
        let later = t + WARM_MS;
        assert!(matches!(w.why(0, later), Some(Blind::Minutes { .. })));
        let closes: Vec<(i64, Px)> = (355..600).map(|m| (m * MINUTE_MS, 1_000)).collect();
        w.past(0, t, &closes);
        assert_eq!(w.why(0, later), None);
        w.hole(0, later * NS_IN_MS);
        assert_eq!(w.why(0, later), Some(Blind::Hole { left_s: 1_040 }));
        assert_eq!(w.census(later).hole, 1);
    }
}
