//! The trade, written from the rules alone. `s` = +1 after a rise (we sell), -1 after a fall (we buy).
use crate::tape::Tk;

#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub s: i64,
    pub t0: i64,
    pub i0: usize,
    pub refpx: i64,
}

#[derive(Clone, Copy)]
pub struct Rule {
    /// The limit 0.05 % short of the extreme (version 4), else at the extreme (version 1).
    pub near: bool,
    /// The order stands no longer than 1 s (version 4); in any case until the MACD 6/52/21 breaks.
    pub clock: bool,
    /// Where the 0.25-s bars start inside the quarter second, ms (the four grids: 125, 187, 0, 62).
    pub mo: i64,
    /// Mode P: a print beyond our price just before the arrival refuses the send. Mode Q: it rests.
    pub refuse: bool,
    /// Half taken at 2.5 %.
    pub take: bool,
    /// At the stop a limit for 100 ms, then the market.
    pub lim: bool,
    pub fl: i64,
    /// A planted look-ahead (the extreme of the 5 ms after the send): the test must see it. Never in a run.
    pub peek: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Order {
    pub ext: i64,
    pub px: i64,
    pub dist: f64,
    pub first_send: i64,
    pub send: i64,
    pub refused: u32,
    pub last: i64,
    pub at: usize,
    pub off: i64,
}

#[derive(Clone, Debug, Default)]
pub struct Lot {
    pub fill: i64,
    pub n: f64,
    pub plan: f64,
    pub cap: f64,
    pub stop: f64,
    pub trig: i64,
    pub kind: char,
    pub out: i64,
    pub out_px: f64,
    pub take_t: i64,
    pub take_part: f64,
    pub pnl: f64,
}

/// A decision: when, what, its number. Compared by the look-ahead test.
pub type Ev = (i64, u8, i64);

pub const MAKER: f64 = 0.000_14;
pub const TAKER: f64 = 0.000_35;

/// Blows of prints `from..`; `last` = when the open minute of each side began.
pub fn blows(tk: &[Tk], from: usize, last: &mut [i64; 2]) -> Vec<Blow> {
    let mut out = Vec::new();
    let mut j = 0usize;
    for i in from..tk.len() {
        let (t, px) = (tk[i].t, tk[i].px);
        while j + 1 < tk.len() && tk[j + 1].t <= t - 1000 {
            j += 1;
        }
        if tk[j].t > t - 1000 {
            continue;
        }
        let r = tk[j].px;
        let s = if px * 20 >= r * 21 {
            1
        } else if px * 20 <= r * 19 {
            -1
        } else {
            continue;
        };
        let k = usize::from(s < 0);
        // Strictly more than 60 s since the blow that opened the minute.
        if t - last[k] <= 60_000 {
            continue;
        }
        last[k] = t;
        out.push(Blow { s, t0: t, i0: i, refpx: r });
    }
    out
}

fn back(s: i64, px: i64, ext: i64) -> bool {
    if s > 0 {
        px * 100 <= ext * 98
    } else {
        px * 100 >= ext * 102
    }
}

/// Close of the first 0.25-s bar weaker than the one before it, after the histogram has crossed zero to our side.
/// Bars that close before `from` cannot arm.
pub fn colour(tk: &[Tk], from: i64, s: i64, mo: i64, (f, l, g): (f64, f64, f64)) -> Option<i64> {
    let (af, al, ag) = (2.0 / (f + 1.0), 2.0 / (l + 1.0), 2.0 / (g + 1.0));
    let mut i = tk.partition_point(|x| x.t < from - 1_200_000);
    if i >= tk.len() {
        return None;
    }
    let mut b = (tk[i].t - mo) / 250 * 250 + 250 + mo;
    let (mut ef, mut el, mut sg) = (0.0, 0.0, 0.0);
    let (mut h0, mut first, mut armed) = (0.0f64, true, false);
    let end = tk[tk.len() - 1].t;
    while b <= end {
        while i < tk.len() && tk[i].t < b {
            i += 1;
        }
        let c = tk[i - 1].px as f64;
        if first {
            (ef, el, first) = (c, c, false);
        } else {
            ef += af * (c - ef);
            el += al * (c - el);
        }
        let m = ef - el;
        sg += ag * (m - sg);
        let h = -(s as f64) * (m - sg);
        if b >= from {
            if armed && h < h0 {
                return Some(b);
            }
            if h > 0.0 && h0 <= 0.0 {
                armed = true;
            }
        }
        h0 = h;
        b += 250;
    }
    None
}

/// The resting order of one blow, or none.
pub fn order(tk: &[Tk], b: &Blow, r: &Rule, step: i64, ev: &mut Vec<Ev>) -> Option<Order> {
    let s = b.s;
    // The life is that of the last new extreme before a send: an extreme starts it again, one in the flight of an
    // order does not. Worked out only when a print has left the bar of that extreme.
    let life = |from: i64| colour(tk, from, s, r.mo, (6.0, 52.0, 21.0)).unwrap_or(i64::MAX / 2);
    let (mut from, mut end, mut flown) = (b.t0, None, 0);
    let mut i = b.i0;
    // The running extreme starts with the second of the blow itself, not with the print that opened it.
    let mut ext = tk[i].px;
    for k in tk[..i].iter().rev().take_while(|k| k.t > b.t0 - 1000) {
        if s * k.px > s * ext {
            ext = k.px;
        }
    }
    let mut o = Order::default();
    // The bounce stands from the ms that ends 2 % back until a print beyond the extreme.
    let mut stands = false;
    let mut ready = 0;
    loop {
        while i < tk.len() && (!stands || tk[i].t <= ready) {
            let m = tk[i].t;
            let mut hit = false;
            if end.is_none() && m > (from - r.mo).div_euclid(250) * 250 + 250 + r.mo {
                end = Some(life(from));
            }
            if end.is_some_and(|x| m > x + r.fl) {
                return None;
            }
            while i < tk.len() && tk[i].t == m {
                if s * tk[i].px > s * ext {
                    ext = tk[i].px;
                    (hit, stands) = (false, false);
                    if i > b.i0 && m > flown {
                        (from, end) = (m, None);
                    }
                } else if back(s, tk[i].px, ext) {
                    hit = true;
                }
                i += 1;
            }
            stands |= hit && back(s, tk[i - 1].px, ext);
        }
        let send = tk[i - 1].t.max(ready);
        if !stands || send > tk[tk.len() - 1].t {
            return None;
        }
        let over = *end.get_or_insert_with(|| life(from));
        if send > over {
            return None;
        }
        if r.peek {
            for k in tk[i..].iter().take_while(|k| k.t <= send + 5) {
                ext = if s * k.px > s * ext { k.px } else { ext };
            }
        }
        let short = if r.near { ext * 5 / 10_000 / step * step } else { 0 };
        (o.ext, o.off) = (ext, over + r.fl);
        o.px = ext - s * short;
        let p = o.px as f64;
        // A quarter of the blow counted in % of the price it started from, put on our own price.
        o.dist = p * ((ext - b.refpx).abs() as f64 / b.refpx as f64 / 4.0).clamp(0.003, 0.05);
        o.send = send;
        o.last = tk[i - 1].px;
        if o.first_send == 0 {
            o.first_send = send;
        }
        ev.push((send, b'S', o.px));
        ev.push((send, b'D', o.dist as i64));
        let arr = send + r.fl;
        let mut e = i;
        // The arrival's own ms is over before the order stands: it refuses, it does not fill.
        while e < tk.len() && tk[e].t <= arr {
            e += 1;
        }
        o.at = e;
        if !r.refuse || s * tk[e - 1].px <= s * o.px {
            if r.clock {
                o.off = o.off.min(arr + 1001);
            }
            return Some(o);
        }
        o.refused += 1;
        flown = arr;
        // Learned one flight later: sent again at once if the bounce stands then, else at the next one.
        ready = arr + r.fl;
        ev.push((ready, b'R', 0));
    }
}

/// Index of the print that fills the order (a full step beyond it) and the $ traded at our price or beyond in the
/// second from the ms of that print on, by the takers that would have met us.
pub fn fill(tk: &[Tk], q: &[f64], s: i64, px: i64, step: i64, at: usize, off: i64) -> Option<(usize, f64)> {
    let k = (at..tk.len()).take_while(|&k| tk[k].t < off)
        // The taker that would have met us: a buyer for our sell.
        .find(|&k| s * tk[k].px >= s * px + step && tk[k].sold == (s < 0))?;
    let ms = tk.partition_point(|x| x.t < tk[k].t);
    let cap = (ms..tk.len())
        .take_while(|&x| tk[x].t <= tk[k].t + 1000)
        .filter(|&x| s * tk[x].px >= s * px && tk[x].sold == (s < 0))
        .map(|x| tk[x].px as f64 / 1e8 * q[x])
        .sum();
    Some((k, cap))
}

/// From the fill to the way out. `s` = +1 holds a short. `n` = $ of the lot, `fee_in` = the fee of the entry.
#[allow(clippy::too_many_arguments)]
pub fn walk(
    tk: &[Tk], q: &[f64], step: i64, s: i64, tf: i64, px: i64, dist: f64, n: f64, r: &Rule, fee_in: f64, ev: &mut Vec<Ev>,
) -> Lot {
    let e = px as f64;
    let stop = e + s as f64 * dist;
    let coins = n / (e / 1e8);
    let mut l = Lot { fill: tf, n, stop, ..Lot::default() };
    let at = |t: i64| tk.partition_point(|x| x.t < t);
    let beyond = |k: &Tk| s as f64 * (k.px as f64 - stop) >= 0.0;
    // Our own side's taker on the way out: a buyer for a short.
    let own = |k: &Tk| k.sold == (s < 0);
    let bar = colour(tk, tf + r.fl, s, r.mo, (12.0, 104.0, 42.0));
    // Awake at once: the ms of the fill counts, but nothing is sent before the news of the fill.
    let a = at(tf);
    let lim_t = bar.unwrap_or(i64::MAX);
    let hit = tk[a..].iter().take_while(|k| k.t < lim_t).find(|k| beyond(k)).map(|k| k.t.max(tf + r.fl));
    let last = tk.len() - 1;
    let market = |t: i64| (at(t)..tk.len()).find(|&k| own(&tk[k]));
    // The take: half, 2.5 % away rounded further to a whole step, standing from the fill + 2 flights.
    let d = ((e * 0.025 / step as f64).ceil() as i64) * step;
    let tp = px - s * d;
    let mut taken = 0.0f64;
    let mut take_t = 0;
    let mut take = |from: usize, to: usize| {
        if !r.take {
            return 0.0;
        }
        for k in from..to {
            if tk[k].sold == (s > 0) && s * tk[k].px <= s * tp - step && taken < coins / 2.0 {
                taken = (taken + q[k]).min(coins / 2.0);
                take_t = tk[k].t;
            }
        }
        taken
    };
    let from = at(tf + 2 * r.fl);
    let mut got = 0.0; // $ of the way out, before fees
    let mut fees = coins * e / 1e8 * fee_in;
    let mut rest;
    let mut sum_px = 0.0;
    let mut add = |c: f64, p: f64, fee: f64, main: bool| {
        got += c * s as f64 * (e - p) / 1e8;
        fees += c * p / 1e8 * fee;
        if main {
            sum_px += c * p;
        }
    };
    let main_coins;
    match (hit, bar) {
        (Some(ts), _) if r.lim => {
            ev.push((ts, b'X', stop as i64));
            l.trig = ts;
            let (w0, w1) = (at(ts + r.fl), at(ts + r.fl + 100));
            let got_take = take(from, w0.max(from));
            rest = coins - got_take;
            main_coins = rest;
            l.kind = 'l';
            for k in w0..w1 {
                let p = tk[k].px as f64;
                if own(&tk[k]) && !(s as f64 * (p - stop) > 0.0) {
                    add(rest, p, TAKER, true);
                    rest = 0.0;
                } else if !own(&tk[k]) && s as f64 * (p - stop) < 0.0 {
                    let c = rest.min(q[k]);
                    add(c, stop, MAKER, true);
                    rest -= c;
                }
                if rest <= coins * 1e-9 {
                    rest = 0.0;
                    l.out = tk[k].t;
                    break;
                }
            }
            if rest > 0.0 {
                l.kind = 'm';
                ev.push((ts + r.fl + 100, b'M', 0));
                let k = market(ts + 2 * r.fl + 100).unwrap_or(last);
                add(rest, tk[k].px as f64, TAKER, true);
                l.out = tk[k].t;
            }
        }
        (Some(t), _) | (None, Some(t)) => {
            l.kind = if hit.is_some() { 's' } else { 'c' };
            ev.push((t, if hit.is_some() { b'X' } else { b'C' }, 0));
            l.trig = t;
            let k = market(t + r.fl).unwrap_or(last);
            let got_take = take(from, k.max(from));
            rest = coins - got_take;
            main_coins = rest;
            add(rest, tk[k].px as f64, TAKER, true);
            l.out = tk[k].t;
        }
        (None, None) => {
            l.kind = 'e';
            let got_take = take(from, tk.len().max(from));
            rest = coins - got_take;
            main_coins = rest;
            add(rest, tk[last].px as f64, TAKER, true);
            l.out = tk[last].t;
            l.trig = l.out;
        }
    }
    if taken > 0.0 {
        add(taken, tp as f64, MAKER, false);
    }
    l.out_px = sum_px / main_coins / 1e8;
    l.take_t = take_t;
    l.take_part = taken / coins;
    l.pnl = got - fees;
    l.stop = stop / 1e8;
    l
}

/// 5 $ at the stop with both fees in it, 500 $ at most.
pub fn size(px: i64, dist: f64) -> f64 {
    (5.0 / (dist / px as f64 + MAKER + TAKER)).min(500.0)
}
