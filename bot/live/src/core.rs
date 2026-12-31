//! What the first thread asks. `alpha-bot`'s `main_loop` will be this core; until it is written, [`NoCore`] takes the events and
//! says nothing: the feed, the counts and the log run alone.

use alpha_bot::coin::Rules;
use alpha_bot::types::{Coin, Ns, Out, Px, Timed};

pub trait Core {
    fn on(&mut self, t: Timed, out: &mut Out);
    /// When the core wants an `Event::Clock`, if it does.
    fn deadline(&self) -> Option<Ns> {
        None
    }
    /// The exchange's steps and yesterday's price step of a coin.
    fn rules(&mut self, _coin: Coin, _rules: Rules) {}
    /// The close of a past minute, for the still window.
    fn minute_close(&mut self, _coin: Coin, _open_ms: i64, _px: Px) {}
    /// Prints of this coin were lost and no connection filled them: the coin is blind until whole again.
    fn hole(&mut self, _coin: Coin, _at: Ns) {}
}

pub struct NoCore;

impl Core for NoCore {
    fn on(&mut self, _t: Timed, _out: &mut Out) {}
}
