//! The book of one moment and the price an order walking it gets (moved from `alpha::wickentry::book`, TK-1125: one code for the
//! walk, the counter and the page).

pub const MAKER_BPS: f64 = 1.4;
pub const TAKER_BPS: f64 = 3.5;

/// The order's money beyond the 10 % band is priced this far from the best, a fraction.
const BEYOND: f64 = 0.12;

/// The distances from the best price at which the standing money is summed, %.
pub const BANDS_PCT: [f64; 14] = [
    0.05, 0.1, 0.2, 0.3, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0, 7.0, 10.0,
];

/// The book at one moment. `b` / `a`: the $ standing within each of `BANDS_PCT` of the best bid / ask.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Book {
    pub bid: f64,
    pub ask: f64,
    /// ms since the last message
    pub age: i64,
    /// ms since the last chain break of the hour, -1 = none before the moment
    pub sgap: i64,
    pub b: [f64; 14],
    pub a: [f64; 14],
}

/// The mean price of an order of `coins` coins: a long (`sd` 1) sells into the bids, a short buys from the asks. The money standing between two
/// bands is taken as spread evenly over them.
pub fn price(book: &Book, sd: i8, coins: f64) -> f64 {
    price_behind(book, sd, coins, 0.0)
}

/// The same for an order that stands behind `ahead` $ of the side: somebody took that much first.
pub fn price_behind(book: &Book, sd: i8, coins: f64, ahead: f64) -> f64 {
    let (top, depth, s) = if sd > 0 {
        (book.bid, &book.b, 1.0)
    } else {
        (book.ask, &book.a, -1.0)
    };
    let usd = coins * top;
    let before = if ahead > 0.0 { cost(depth, ahead) } else { 0.0 };
    top * (1.0 - s * (cost(depth, ahead + usd) - before) / usd.max(1e-9))
}

/// The $ of one side standing within the fraction `d` of its best price (the inverse of the walk's own spread of a band's $).
fn within_dist(depth: &[f64; 14], d: f64) -> f64 {
    let (mut below, mut near) = (0.0, 0.0);
    for (&usd, pct) in depth.iter().zip(BANDS_PCT) {
        let far = pct / 100.0;
        if d <= far {
            return below + (usd - below) * (d - near).max(0.0) / (far - near);
        }
        below = usd;
        near = far;
    }
    below
}

/// `price_behind` of a book whose levels better than the tape's last print `tape` are gone (bids above it for a sale, asks below it for a
/// buy): a stale book cannot pay what the tape no longer does. Never better than `tape`; without a print the book as it is.
pub fn through_tape(book: &Book, sd: i8, coins: f64, tape: Option<f64>, behind: f64) -> f64 {
    let Some(tape) = tape else {
        return price_behind(book, sd, coins, behind);
    };
    let (top, depth, s) = if sd > 0 {
        (book.bid, &book.b, 1.0)
    } else {
        (book.ask, &book.a, -1.0)
    };
    let d = s * (top - tape) / top;
    let gone = if d > 0.0 { within_dist(depth, d) } else { 0.0 };
    let px = price_behind(book, sd, coins, gone + behind);
    if sd > 0 {
        px.min(tape)
    } else {
        px.max(tape)
    }
}

/// Is the price `through_tape` gives this order made of `BEYOND`: some of its $ lie past the last band and the tape's print did not
/// take the place of the book's price.
pub fn priced_beyond(book: &Book, sd: i8, coins: f64, tape: Option<f64>) -> bool {
    let (top, depth, s) = if sd > 0 {
        (book.bid, &book.b, 1.0)
    } else {
        (book.ask, &book.a, -1.0)
    };
    let d = tape.map_or(0.0, |t| s * (top - t) / top);
    let gone = if d > 0.0 { within_dist(depth, d) } else { 0.0 };
    let last = depth.last().copied().unwrap_or(0.0);
    gone + coins * top > last
        && tape.is_none_or(|t| s * (price_behind(book, sd, coins, gone) - t) < 0.0)
}

/// $ lost against the best price by the first `usd` $ of one side.
fn cost(depth: &[f64; 14], usd: f64) -> f64 {
    let (mut below, mut near, mut cost) = (0.0, 0.0, 0.0);
    for (&d, pct) in depth.iter().zip(BANDS_PCT) {
        let far = pct / 100.0;
        let w = d - below;
        let g = (usd - below).max(0.0).min(w);
        let part = if w > 0.0 { g / w.max(1e-9) } else { 0.0 };
        cost += g * (near + (far - near) * part / 2.0);
        below = d;
        near = far;
    }
    cost + (usd - below).max(0.0) * BEYOND
}
