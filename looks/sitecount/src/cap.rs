//! The fill cap's ledger (moved from `alpha::wickentry::fillcap`, TK-1125; the rule itself is described there).

/// The life of a resting order at one price after the touch, ms (the engine re-places the rung and the exit centre every grid second).
pub const LIFE_MS: i64 = 1_000;

/// A price as the tape's integer (x1e8, rounded): the unit `fillreal` compares in.
#[inline]
#[must_use]
pub fn e8(x: f64) -> i64 {
    #[allow(clippy::cast_possible_truncation)]
    let v = (x * 1e8).round() as i64;
    v
}

/// One fill the cap knows: its time, price (x1e8), side, role, the $ granted, the most its window may hold (`cap x M`) and what the window holds now.
#[derive(Clone, Copy, Debug)]
struct CapEv {
    t: i64,
    e8: i64,
    buy: bool,
    /// a resting order (an entry, a maker exit piece) or a taker piece of the rest of an exit: the two roles are filled by different prints, so they are different pools
    maker: bool,
    usd: f64,
    lim: f64,
    ours: f64,
}

/// Our price `a` is as deep as `b` or deeper: a buy at a lower or equal price, a sell at a higher or equal one.
#[inline]
fn deeper(buy: bool, a: i64, b: i64) -> bool {
    if buy {
        a <= b
    } else {
        a >= b
    }
}

/// The resting fills of one coin (entries and maker exits of every lot, both sides) for Hall's condition. Carried with the `Ledger`, so a coin's windows share it.
#[derive(Clone, Debug, Default)]
pub struct CapBook {
    evs: Vec<CapEv>,
}

impl CapBook {
    /// Forget the fills whose window ended at or before `now` (no later order can share their prints).
    pub fn prune(&mut self, now: i64) {
        self.evs.retain(|e| e.t.saturating_add(LIFE_MS) > now);
    }

    /// Grant a fill: `want` $ at `e8` / `buy` / `maker` at time `t`, whose own window may hold `lim` $ (`cap x M`). Returns the $ granted, `0 <= g <= want`: the window of this fill (the known fills of the same side and role, as deep or deeper,
    /// from `t` on) and the window of every earlier fill that the new one falls into (as deep or deeper than that fill) stay within their limits. The grant is booked. A resting order (`maker`) and a taker order of one side are
    /// different pools: the prints that fill the one are of the other aggressor than the prints that serve the other (`fillreal` groups them by side and role as well).
    pub fn grant(&mut self, t: i64, e8: i64, buy: bool, maker: bool, want: f64, lim: f64) -> f64 {
        let end = t.saturating_add(LIFE_MS);
        // the known fills in this fill's window, as deep or deeper than it
        let own: f64 = self
            .evs
            .iter()
            .filter(|e| {
                e.buy == buy && e.maker == maker && e.t >= t && e.t < end && deeper(buy, e.e8, e8)
            })
            .map(|e| e.usd)
            .sum();
        let mut g = want.min(lim - own);
        // the earlier fills whose window holds this one (this fill is as deep or deeper than theirs)
        let holds = |e: &CapEv| {
            e.buy == buy
                && e.maker == maker
                && e.t <= t
                && t < e.t.saturating_add(LIFE_MS)
                && deeper(buy, e8, e.e8)
        };
        for e in self.evs.iter().filter(|e| holds(e)) {
            g = g.min(e.lim - e.ours);
        }
        let g = g.max(0.0);
        for e in self.evs.iter_mut().filter(|e| holds(e)) {
            e.ours += g;
        }
        self.evs.push(CapEv {
            t,
            e8,
            buy,
            maker,
            usd: g,
            lim,
            ours: g + own,
        });
        g
    }

    /// The fills held (tests).
    #[must_use]
    pub fn len(&self) -> usize {
        self.evs.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.evs.is_empty()
    }
}
