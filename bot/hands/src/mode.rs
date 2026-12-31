//! Each coin's margin, as the exchange's lists say it (16A.26): a coin that is not cross at the bot's leverage, or at its own maximum
//! where that is lower, takes no entry; the others do. Only a row closes a coin, save a new listing, which is closed until its row.

use alpha_bot::types::Coin;

/// The most coins the bot can know.
const COINS: usize = 4096;

#[derive(Clone, Copy, Default)]
struct Mode {
    /// (leverage, cross)
    row: Option<(i64, bool)>,
    /// 0 = not said
    max: i64,
    unseen: bool,
    told: bool,
}

pub(crate) struct Modes {
    /// `None` = not looked at.
    want: Option<i64>,
    coins: Vec<Mode>,
}

impl Modes {
    pub fn new(leverage: i64) -> Modes {
        Modes {
            want: Some(leverage),
            coins: vec![Mode::default(); COINS],
        }
    }

    pub fn want(&mut self, leverage: Option<i64>) {
        self.want = leverage;
    }

    pub fn row(&mut self, coin: Coin, leverage: i64, cross: bool) {
        if let Some(m) = self.coins.get_mut(usize::from(coin.0)) {
            m.row = Some((leverage, cross));
        }
    }

    pub fn max(&mut self, coin: Coin, leverage: i64) {
        if let Some(m) = self.coins.get_mut(usize::from(coin.0)) {
            m.max = leverage;
        }
    }

    /// A new listing: closed until its row.
    pub fn unseen(&mut self, coin: Coin) {
        if let Some(m) = self.coins.get_mut(usize::from(coin.0)) {
            *m = Mode {
                unseen: true,
                ..Mode::default()
            };
        }
    }

    pub fn tradable(&self, coin: Coin) -> bool {
        let Some(want) = self.want else {
            return true;
        };
        let Some(m) = self.coins.get(usize::from(coin.0)) else {
            return false;
        };
        match m.row {
            None => !m.unseen,
            Some((leverage, cross)) => {
                let most = if m.max > 0 { m.max.min(want) } else { want };
                cross && leverage == most
            }
        }
    }

    /// Is a new listing still without its row?
    pub fn waits(&self) -> bool {
        self.coins.iter().any(|m| m.unseen && m.row.is_none())
    }

    /// The first of the coins that closed since the last call; `None` = none did.
    pub fn newly_closed(&mut self) -> Option<Coin> {
        let mut first = None;
        for i in 0..COINS {
            let coin = Coin(i as u16);
            let open = self.tradable(coin);
            if let Some(m) = self.coins.get_mut(i) {
                if !open && !m.told {
                    first.get_or_insert(coin);
                }
                m.told = !open;
            }
        }
        first
    }

    pub fn closed(&self) -> impl Iterator<Item = Coin> + '_ {
        (0..COINS as u16)
            .map(Coin)
            .filter(|&coin| !self.tradable(coin))
    }
}
