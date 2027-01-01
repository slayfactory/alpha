//! The coins by what holds them, as the core says it ([`Bot::blind_at`]): the log keeps no clocks of its own.

use alpha_bot::main_loop::Bot;
use alpha_bot::types::Coin;

pub use alpha_bot::main_loop::Blind;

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

/// `ms` = the exchange's time.
pub fn census(bot: &Bot, ms: i64) -> Census {
    let mut s = Census {
        silences: u32::try_from(bot.silences()).unwrap_or(u32::MAX),
        ..Census::default()
    };
    for coin in (0..u16::MAX).take(bot.room()).map(Coin) {
        let Some(rules) = bot.rules_of(coin) else {
            continue;
        };
        // not listened to ([`crate::slow::heard`]): it would stand for ever among the coins with no print
        if rules.foreign || bot.is_out(coin) {
            continue;
        }
        s.coins += 1;
        s.not_traded += u32::from(!rules.traded);
        match bot.blind_at(coin, ms) {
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
