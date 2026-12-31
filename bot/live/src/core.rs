//! What the first thread asks. `alpha-bot`'s `main_loop` will be this core; until it is written, [`NoCore`] takes the events and
//! says nothing: the feed, the counts and the log run alone.

use alpha_bot::types::{Coin, Ns, Out, Timed};

pub trait Core {
    fn on(&mut self, t: Timed, out: &mut Out);
    /// When the core wants an `Event::Clock`, if it does.
    fn deadline(&self) -> Option<Ns> {
        None
    }
    /// Prints of this coin were lost and no connection filled them: the coin is blind until whole again.
    fn hole(&mut self, _coin: Coin, _at: Ns) {}
}

pub struct NoCore;

impl Core for NoCore {
    fn on(&mut self, _t: Timed, _out: &mut Out) {}
}
