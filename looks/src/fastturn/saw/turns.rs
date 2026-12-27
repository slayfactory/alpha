//! The prints of one lot: the zigzag and its turns, the saw's other edge, the prints that may fill a take there.

/// The turn sizes read, a share of the price; the second is the main one.
pub const SIZES: [f64; 3] = [0.003, 0.005, 0.01];
pub const SIZE_NAMES: [&str; 3] = ["0.3", "0.5", "1.0"];
/// The windows up to the bounce print, ms; `None` = since the first 5 % print. The second is the main one.
pub const WINDOWS: [Option<i64>; 3] = [Some(30), Some(100), None];
pub const WINDOW_NAMES: [&str; 3] = ["30ms", "100ms", "since5"];
/// How the prints are taken: all; known 4 ms earlier; each ms reduced to its first, last or furthest print in the blow's way.
pub const VARIANTS: [&str; 5] = ["all", "shift4", "ms-first", "ms-last", "ms-extreme"];
/// The main size, window and variant.
pub const MAIN: (usize, usize, usize) = (0, 1, 1);
/// The shift of the 8 ms line, ms.
const SHIFT: i64 = 4;

/// The turns of one lot: variant, size, window.
pub type Turns = [[[u32; 3]; 3]; 5];

/// The prints of a coin around one lot, in time order.
#[derive(Default)]
pub struct Prints {
    pub t: Vec<i64>,
    pub p: Vec<f64>,
    pub usd: Vec<f64>,
    /// the buyer was the maker: a taker's sell
    pub bm: Vec<bool>,
}

impl Prints {
    /// The places of the prints stamped in `[from, to]`.
    pub fn span(&self, from: i64, to: i64) -> (usize, usize) {
        let a = self.t.partition_point(|&x| x < from);
        let b = self.t.partition_point(|&x| x <= to);
        (a, b.max(a))
    }
}

/// An end of a leg the price has turned from.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub t: i64,
    pub p: f64,
    pub top: bool,
    /// when the turn was seen
    pub seen: i64,
}

/// A turn = the price goes back by `th` or more from the zigzag's last extreme.
pub struct Zig {
    th: f64,
    way: i8,
    hi: (f64, i64),
    lo: (f64, i64),
    pub turns: u32,
}

impl Zig {
    pub fn new(th: f64) -> Self {
        Zig {
            th,
            way: 0,
            hi: (f64::NEG_INFINITY, 0),
            lo: (f64::INFINITY, 0),
            turns: 0,
        }
    }

    /// The next print; the leg's end it has just turned from, the first leg's included (not counted as a turn).
    pub fn push(&mut self, t: i64, v: f64) -> Option<Point> {
        if self.way >= 0 && v > self.hi.0 {
            self.hi = (v, t);
        }
        if self.way <= 0 && v < self.lo.0 {
            self.lo = (v, t);
        }
        if self.way >= 0 && v < self.hi.0 * (1.0 - self.th) {
            let end = Point {
                t: self.hi.1,
                p: self.hi.0,
                top: true,
                seen: t,
            };
            self.turns += u32::from(self.way != 0);
            self.way = -1;
            self.lo = (v, t);
            return Some(end);
        }
        if self.way <= 0 && v > self.lo.0 * (1.0 + self.th) {
            let end = Point {
                t: self.lo.1,
                p: self.lo.0,
                top: false,
                seen: t,
            };
            self.turns += u32::from(self.way != 0);
            self.way = 1;
            self.hi = (v, t);
            return Some(end);
        }
        None
    }
}

/// The turns of `(time, price)` in order.
pub fn turns_of(prints: impl Iterator<Item = (i64, f64)>, th: f64) -> u32 {
    let mut z = Zig::new(th);
    for (t, p) in prints {
        z.push(t, p);
    }
    z.turns
}

/// One print a ms: 2 = the first, 3 = the last, 4 = the furthest in the blow's way (`way` = +1 up).
fn reduced(x: &Prints, variant: usize, way: f64) -> Vec<(i64, f64)> {
    let mut out: Vec<(i64, f64)> = Vec::new();
    for (&t, &p) in x.t.iter().zip(&x.p) {
        match out.last_mut() {
            Some(last) if last.0 == t => {
                if variant == 3 || (variant == 4 && way * p > way * last.1) {
                    last.1 = p;
                }
            }
            _ => out.push((t, p)),
        }
    }
    out
}

/// The turns of every variant, size and window, of the prints known at the send (`t_bounce`'s ms included). `sd` is our side.
pub fn turns_at(x: &Prints, sd: i8, t_blow: i64, t_bounce: i64) -> Turns {
    let mut out = Turns::default();
    let all: Vec<(i64, f64)> = x.t.iter().copied().zip(x.p.iter().copied()).collect();
    for (v, by_size) in out.iter_mut().enumerate() {
        let own;
        let seq = if v >= 2 {
            own = reduced(x, v, -f64::from(sd));
            &own
        } else {
            &all
        };
        let end = if v == 1 { t_bounce - SHIFT } else { t_bounce };
        for (s, by_window) in by_size.iter_mut().enumerate() {
            let th = SIZES.get(s).copied().unwrap_or(f64::NAN);
            for (w, slot) in by_window.iter_mut().enumerate() {
                let from = WINDOWS
                    .get(w)
                    .copied()
                    .flatten()
                    .map_or(t_blow, |ms| end - ms);
                let a = seq.partition_point(|&(t, _)| t < from);
                let b = seq.partition_point(|&(t, _)| t <= end);
                *slot = turns_of(seq.iter().copied().take(b).skip(a), th);
            }
        }
    }
    out
}

/// The groups of the turns: 0, 1, 2-3, 4-7, 8-19, 20+.
pub const GROUPS: [&str; 6] = ["0", "1", "2-3", "4-7", "8-19", "20+"];

pub fn group_of(n: u32) -> usize {
    match n {
        0 => 0,
        1 => 1,
        2..=3 => 2,
        4..=7 => 3,
        8..=19 => 4,
        _ => 5,
    }
}

/// The stick flew without a step back.
pub fn clean(n: u32) -> bool {
    n == 1
}

/// Sawed: four turns and more.
pub fn sawed(n: u32) -> bool {
    n >= 4
}

/// The saw's other edge known at the send: the furthest print back after the blow's running extreme, up to the end of the send's
/// ms. `None` = no print after the extreme.
pub fn edge(x: &Prints, sd: i8, t_blow: i64, t_bounce: i64) -> Option<f64> {
    // the blow's way is -sd
    let way = -f64::from(sd);
    let (a, b) = x.span(t_blow, t_bounce);
    let price = |i: usize| x.p.get(i).copied().unwrap_or(f64::NAN);
    let top = (a..b).fold(None, |best: Option<usize>, i| {
        if best.is_none_or(|j| way * price(i) >= way * price(j)) {
            Some(i)
        } else {
            best
        }
    })?;
    (top + 1..b)
        .map(price)
        .reduce(|back, p| if way * p < way * back { p } else { back })
}

/// The take's price of a level: the edge, or half way to it, on the price step and toward the profit; `None` = not a full step
/// our way.
pub fn level(p_in: f64, edge: f64, half: bool, sd: i8, step: f64) -> Option<f64> {
    let way = f64::from(sd);
    let at = if half {
        let steps = (p_in + edge) / 2.0 / step;
        let whole = if sd > 0 {
            (steps - 1e-6).ceil()
        } else {
            (steps + 1e-6).floor()
        };
        whole * step
    } else {
        edge
    };
    (way * (at - p_in) >= step * (1.0 - 1e-6)).then_some(at)
}

/// Where a lot's take may be filled: the prints of `[from, t_out)` by the other side's taker, a full step beyond `lim`, until
/// `want` coins are printed. (ms, coins).
pub fn quals(
    x: &Prints,
    sd: i8,
    lim: f64,
    step: f64,
    from: i64,
    t_out: i64,
    want: f64,
) -> Vec<(i64, f64)> {
    let mut out = Vec::new();
    let mut got = 0.0;
    let start = x.t.partition_point(|&t| t < from);
    for i in start..x.t.len() {
        let (Some(&t), Some(&p), Some(&usd), Some(&bm)) =
            (x.t.get(i), x.p.get(i), x.usd.get(i), x.bm.get(i))
        else {
            break;
        };
        if t >= t_out || got >= want {
            break;
        }
        if bm == (sd < 0) && f64::from(sd) * (p - lim) >= step * (1.0 - 1e-6) {
            out.push((t, usd / p));
            got += usd / p;
        }
    }
    out
}
