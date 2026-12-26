//! One deposit walked ms by ms: 500 $ + the closed lots + the open lots at their marks.

use alpha::wickwalk::num::f64_from_i64;

use super::mark::Marks;
use super::rules::{Grid, DAYS, DAY_MS, OCT1};
use crate::exit_ahead::orders::{DEPOSIT, MAKER, TAKER};

/// The maintenance margin tried, a share of the open notional at the mark (a stated rule, not the venue's tier table).
pub const MMR: [f64; 2] = [0.025, 0.05];

#[derive(Clone, Copy)]
pub struct Ev {
    t: i64,
    lot: usize,
    /// 0 the fill, 1 a new mark, 2 the end
    kind: u8,
    r: f64,
}

/// The grid's events in time, once; a walk skips the lots its rule did not take.
pub fn events(g: &Grid, marks: &Marks) -> Vec<Ev> {
    let mut ev = Vec::new();
    for (lot, l) in g.lots.iter().enumerate() {
        let Some(m) = marks.of(l) else { continue };
        for (k, &(t, r)) in m.path.iter().enumerate() {
            ev.push(Ev {
                t,
                lot,
                kind: u8::from(k > 0),
                r,
            });
        }
        ev.push(Ev {
            t: l.t_out,
            lot,
            kind: 2,
            r: 1.0,
        });
    }
    ev.sort_by_key(|e| (e.t, e.kind));
    ev
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Low {
    /// $ (or a share, for the relative fall)
    pub v: f64,
    pub t: i64,
}

impl Low {
    fn up(&mut self, v: f64, t: i64) {
        if v > self.v {
            *self = Low { v, t };
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Walk {
    pub lots: usize,
    pub income: f64,
    /// marked: the largest fall from a high, $
    pub fall: Low,
    /// the same over the high it fell from
    pub fall_rel: Low,
    /// by closed trades alone
    pub cfall: Low,
    pub cfall_rel: Low,
    /// the fall with the prints of one ms taken in the worst order
    pub fall_worst_order: Low,
    /// marked under the highest closed balance before it: the fall with no open profit in the high
    pub fall_booked: Low,
    /// inside one clock minute, from the deposit at its start
    pub minute: Low,
    /// a day's end under its start
    pub day: Low,
    /// inside a day, under its start
    pub day_low: Low,
    /// one lot's worst open loss, $, and the lot
    pub mae: f64,
    pub mae_lot: usize,
    /// all open lots together at their worst, $
    pub open_low: Low,
    pub notional: f64,
    /// the lowest deposit seen, worst order of a ms
    pub lowest: f64,
    /// per `MMR`: the least of deposit less margin and the fee to close
    pub cushion: [f64; 2],
    /// the same left over the margin had the run started flat with 500 $ at the worst moment
    pub cushion_start: [f64; 2],
    /// per day: change, highest and lowest over its start, largest fall inside it
    pub days: Vec<[f64; 4]>,
}

#[derive(Clone, Copy)]
pub struct Size {
    pub lev: f64,
    /// the lot grows with the closed deposit
    pub reinvest: bool,
}

pub const PLAIN: Size = Size {
    lev: 1.0,
    reinvest: false,
};

#[derive(Clone, Copy, Default)]
struct Open {
    /// the lot's $ as sized
    usd: f64,
    value: f64,
    ratio: f64,
    worst: f64,
    stamp: usize,
    before: f64,
    low: f64,
}

struct Day {
    start: f64,
    high: f64,
    low: f64,
    peak: f64,
    fall: f64,
}

impl Day {
    fn new(e: f64) -> Day {
        Day {
            start: e,
            high: e,
            low: e,
            peak: e,
            fall: 0.0,
        }
    }
}

pub fn walk(g: &Grid, ev: &[Ev], share: &[f64], size: Size) -> Walk {
    let mut w = Walk {
        cushion: [f64::INFINITY; 2],
        cushion_start: [f64::INFINITY; 2],
        lowest: DEPOSIT,
        days: vec![[0.0; 4]; DAYS],
        ..Walk::default()
    };
    let mut st = vec![Open::default(); g.lots.len()];
    let (mut closed, mut open, mut notional, mut alive) = (0.0, 0.0, 0.0, 0usize);
    let (mut peak, mut cpeak, mut worst_peak, mut e) = (DEPOSIT, DEPOSIT, DEPOSIT, DEPOSIT);
    let (mut day, mut day_at) = (Day::new(DEPOSIT), i64::MIN);
    let (mut minute, mut minute_start) = (i64::MIN, DEPOSIT);
    let mut touched: Vec<usize> = Vec::new();
    let taken = |lot: usize| share.get(lot).copied().unwrap_or(0.0) > 0.0;
    let mut i = 0;
    let mut stamp = 0;
    while let Some(first) = ev.get(i) {
        let t = first.t;
        let group = ev.iter().skip(i).take_while(|x| x.t == t).count();
        stamp += 1;
        touched.clear();
        let mut any = false;
        for x in ev.iter().skip(i).take(group) {
            if !taken(x.lot) {
                continue;
            }
            let (Some(l), Some(s)) = (g.lots.get(x.lot), st.get_mut(x.lot)) else {
                continue;
            };
            any = true;
            if s.stamp != stamp {
                s.stamp = stamp;
                s.before = s.value;
                s.low = f64::INFINITY;
                touched.push(x.lot);
            }
            let sh = share.get(x.lot).copied().unwrap_or(0.0);
            let value = match x.kind {
                2 => 0.0,
                _ => {
                    if x.kind == 0 {
                        let grown = if size.reinvest {
                            ((DEPOSIT + closed) / DEPOSIT).max(0.0)
                        } else {
                            1.0
                        };
                        s.usd = l.usd * sh * size.lev * grown;
                        s.worst = 0.0;
                        alive += 1;
                        w.lots += 1;
                    }
                    s.usd * (l.sd * (x.r - 1.0) - MAKER - TAKER * x.r)
                }
            };
            let ratio = if x.kind == 2 { 0.0 } else { x.r };
            notional += s.usd * ratio - s.usd * s.ratio;
            s.ratio = ratio;
            open += value - s.value;
            s.value = value;
            if x.kind == 2 {
                // the stored book figure, in the lot's size
                let got = l.live * s.usd / l.usd;
                closed += got;
                alive -= 1;
                s.low = s.low.min(got);
                s.worst = s.worst.min(got);
                if s.worst < w.mae {
                    w.mae = s.worst;
                    w.mae_lot = x.lot;
                }
            } else {
                s.low = s.low.min(value);
                s.worst = s.worst.min(value);
            }
        }
        i += group;
        if !any {
            continue;
        }
        if alive == 0 {
            open = 0.0;
            notional = 0.0;
        }
        let before = e;
        e = DEPOSIT + closed + open;
        // every touched lot at its worst inside the ms
        let low = before
            + touched
                .iter()
                .filter_map(|&k| st.get(k))
                .map(|s| (s.low - s.before).min(0.0))
                .sum::<f64>();
        let low = low.min(e);
        let d = t.div_euclid(DAY_MS);
        if d != day_at {
            close_day(&mut w, day_at, &day, before);
            day_at = d;
            day = Day::new(before);
        }
        let m = t.div_euclid(60_000);
        if m != minute {
            minute = m;
            minute_start = before;
        }
        w.minute.up(minute_start - e, t);
        day.high = day.high.max(e);
        day.low = day.low.min(e);
        day.peak = day.peak.max(e);
        day.fall = day.fall.max(day.peak - e);
        peak = peak.max(e);
        w.fall.up(peak - e, t);
        w.fall_rel.up((peak - e) / peak, t);
        w.fall_worst_order.up(worst_peak - low, t);
        worst_peak = worst_peak.max(e);
        let c = DEPOSIT + closed;
        cpeak = cpeak.max(c);
        w.cfall.up(cpeak - c, t);
        w.cfall_rel.up((cpeak - c) / cpeak, t);
        w.fall_booked.up(cpeak - e, t);
        w.open_low.up(-open, t);
        w.notional = w.notional.max(notional);
        w.lowest = w.lowest.min(low);
        for ((slot, start), rate) in w.cushion.iter_mut().zip(&mut w.cushion_start).zip(MMR) {
            let kept = (rate + TAKER) * notional;
            *slot = slot.min(low - kept);
            *start = start.min(DEPOSIT - (cpeak - low) - kept);
        }
    }
    close_day(&mut w, day_at, &day, e);
    w.income = closed;
    w
}

fn close_day(w: &mut Walk, d: i64, day: &Day, end: f64) {
    if d == i64::MIN {
        return;
    }
    let change = end - day.start;
    let noon = d * DAY_MS + DAY_MS / 2;
    w.day.up(-change, noon);
    w.day_low.up(day.start - day.low, noon);
    if let Some(slot) = usize::try_from(d - OCT1)
        .ok()
        .and_then(|k| w.days.get_mut(k))
    {
        *slot = [change, day.high - day.start, day.low - day.start, day.fall];
    }
}

/// The income and the largest marked fall of the days taken in this order.
pub fn replay(days: &[[f64; 4]], order: &[usize]) -> (f64, f64) {
    let (mut base, mut peak, mut fall) = (0.0_f64, 0.0_f64, 0.0_f64);
    for &k in order {
        let [change, high, low, inside] = days.get(k).copied().unwrap_or_default();
        fall = fall.max(inside).max(peak - (base + low));
        peak = peak.max(base + high);
        base += change;
    }
    (base, fall)
}

/// A time as `04.12 13:05:07`.
pub fn when(t: i64) -> String {
    chrono::DateTime::from_timestamp_millis(t)
        .map(|d| d.format("%d.%m %H:%M:%S").to_string())
        .unwrap_or_else(|| format!("{} s", f64_from_i64(t) / 1000.0))
}

#[cfg(test)]
mod tests {
    use super::super::rules::Lot;
    use super::*;

    #[test]
    fn the_marked_fall_and_the_booked_one() {
        let t = OCT1 * DAY_MS;
        let g = Grid {
            lots: vec![Lot {
                coin: "A".into(),
                sd: 1.0,
                t_send: t - 10,
                t_in: t,
                t_out: t + 30,
                price: 1.0,
                usd: 100.0,
                live: -1.0,
                stop: 0.01,
                fine: true,
            }],
            rests: Vec::new(),
        };
        let ev = |dt, kind, r| Ev {
            t: t + dt,
            lot: 0,
            kind,
            r,
        };
        let w = walk(
            &g,
            &[
                ev(0, 0, 1.0),
                ev(10, 1, 1.02),
                ev(20, 1, 0.97),
                ev(30, 2, 1.0),
            ],
            &[1.0],
            PLAIN,
        );
        let open = |r: f64| 100.0 * (r - 1.0 - MAKER - TAKER * r);
        assert!((w.income + 1.0).abs() < 1e-9);
        assert!((w.fall.v - (open(1.02) - open(0.97))).abs() < 1e-9);
        assert!((w.fall_booked.v + open(0.97)).abs() < 1e-9);
        assert!((w.cfall.v - 1.0).abs() < 1e-9);
        assert!((w.mae - open(0.97)).abs() < 1e-9);
    }
}
