//! What the fetched files hold of each blow of the open half: rows and prints of every venue.

use super::fetch::{liqs_of, path, unpack, Liq, Trade};
use super::{binance, blows, may_trade, names, Args, Blows, Seen, HOUR, VENUES};
use anyhow::{Context, Result};

/// The longest window a row's absence or presence is asked about before `t`.
pub const BACK: i64 = 65_000;

pub struct Venue {
    /// the coin trades there that day (Binance: always)
    pub traded: bool,
    /// the vendor has the hours of (t - 65 s, t]
    pub has: bool,
    /// every liquidation row in the blow's window, by the exchange's time, exact doubles dropped
    pub rows: Vec<Liq>,
    /// the venue's own prints in the window (empty for Binance)
    pub prints: Vec<Trade>,
    /// $ a unit of the quantity, per unit of price
    pub unit: f64,
}

impl Venue {
    pub fn usd(&self, r: &Liq) -> f64 {
        r.q * r.p * self.unit
    }
    /// The venue's last own price at or before `t`.
    pub fn price_at(&self, t: i64) -> Option<f64> {
        let k = self.prints.partition_point(|x| x.t <= t);
        self.prints.get(..k).and_then(<[Trade]>::last).map(|x| x.p)
    }
}

static NONE: Venue = Venue {
    traded: false,
    has: false,
    rows: Vec::new(),
    prints: Vec::new(),
    unit: 1.0,
};

impl Data {
    pub fn venue(&self, i: usize, v: usize) -> &Venue {
        self.venues.get(i).and_then(|x| x.get(v)).unwrap_or(&NONE)
    }
    pub fn seen_of(&self, i: usize) -> Option<&Seen> {
        self.seen.get(i).and_then(Option::as_ref)
    }
}

pub struct Data {
    pub blows: Blows,
    pub seen: Vec<Option<Seen>>,
    /// by blow, then venue; empty for the shut half
    pub venues: Vec<Vec<Venue>>,
    pub doubles: [usize; 4],
}

pub fn dedup(rows: &mut Vec<Liq>) -> usize {
    rows.sort_by(|a, b| {
        (a.t, a.buy, a.q.to_bits(), a.p.to_bits()).cmp(&(b.t, b.buy, b.q.to_bits(), b.p.to_bits()))
    });
    let before = rows.len();
    rows.dedup_by(|a, b| {
        (a.t, a.buy, a.q.to_bits(), a.p.to_bits()) == (b.t, b.buy, b.q.to_bits(), b.p.to_bits())
    });
    before - rows.len()
}

pub fn load(a: &Args) -> Result<Data> {
    let blows = blows(&a.blows)?;
    let names = names(&a.out)?;
    let list: Vec<_> = blows.list.iter().filter(|b| b.open).cloned().collect();
    let seen = binance(&a.tape, &list, a.threads)?;
    let parts = crate::markwho::parallel(
        list.len(),
        a.threads,
        |i| -> Result<(Vec<Venue>, [usize; 4])> {
            let b = list.get(i).context("blow")?;
            let t = seen.get(i).and_then(Option::as_ref).map_or(b.t0, |s| s.t);
            let (from, to) = b.window();
            let mut out = Vec::new();
            let mut doubles = [0; 4];
            for (v, venue) in VENUES.iter().enumerate() {
                let name = if v == 0 {
                    None
                } else {
                    Some(
                        names
                            .get(&(v, b.coin.clone()))
                            .context("a coin without a name")?,
                    )
                };
                let traded = name.is_none_or(|n| may_trade(n, b.day()));
                let mut has = traded;
                let (mut rows, mut prints) = (Vec::new(), Vec::new());
                if traded {
                    for h in from.div_euclid(HOUR)..=to.div_euclid(HOUR) {
                        let p = path(&a.raw, v, &b.coin, h, false);
                        if p.exists() {
                            rows.extend(
                                liqs_of(std::fs::read(&p)?)
                                    .with_context(|| format!("{venue} {p:?}"))?,
                            );
                        }
                        if v == 0 {
                            continue;
                        }
                        let p = path(&a.raw, v, &b.coin, h, true);
                        if p.exists() {
                            prints.extend(unpack(&std::fs::read(&p)?));
                        } else if h >= (t - BACK).div_euclid(HOUR) && h <= t.div_euclid(HOUR) {
                            anyhow::ensure!(
                                p.with_extension("trno").exists(),
                                "not fetched: {p:?}"
                            );
                            has = false;
                        }
                    }
                }
                rows.retain(|r| r.t >= from && r.t < to);
                let dropped = dedup(&mut rows);
                if let Some(x) = doubles.get_mut(v) {
                    *x = dropped;
                }
                prints.retain(|x| x.t >= from && x.t < to);
                prints.sort_by_key(|x| x.t);
                let unit = match (v, name) {
                    (1, Some(n)) => n.ctval,
                    _ => 1.0,
                };
                out.push(Venue {
                    traded,
                    has: has && traded,
                    rows,
                    prints,
                    unit,
                });
            }
            Ok((out, doubles))
        },
    )?;
    let mut venues = Vec::new();
    let mut doubles = [0; 4];
    for p in parts {
        let (v, d) = p?;
        venues.push(v);
        for (sum, x) in doubles.iter_mut().zip(d) {
            *sum += x;
        }
    }
    let mut blows = blows;
    let shut: Vec<_> = blows.list.iter().filter(|b| !b.open).cloned().collect();
    blows.list = list;
    blows.list.extend(shut);
    Ok(Data {
        blows,
        seen,
        venues,
        doubles,
    })
}

/// The side of the forced order (true = buys), by the venue's meaning of `side`.
pub fn forced_buys(r: &Liq, venue: usize, flip: &[usize]) -> bool {
    r.buy != flip.contains(&venue)
}

/// Rows of the stick's way with the exchange's time in `(from, to]`.
pub fn stick_rows<'a>(
    v: &'a Venue,
    venue: usize,
    flip: &'a [usize],
    dir: i64,
    from: i64,
    to: i64,
) -> impl Iterator<Item = &'a Liq> {
    let a = v.rows.partition_point(|r| r.t <= from);
    v.rows
        .iter()
        .skip(a)
        .take_while(move |r| r.t <= to)
        .filter(move |r| forced_buys(r, venue, flip) == (dir > 0))
}
