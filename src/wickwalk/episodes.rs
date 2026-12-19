//! TK-1125 (В-341): the episodes of one coin = one position from net flat to net flat.
//!
//! Owner: «и если у нас открывается новая сделка на открытую - то это не отдельная сделка а одна, с ведением позиции».
//! A fill that comes while the coin's position is open is NOT a new trade: it is an add (same side) or a reduce (opposite side) inside the episode. An opposite-side fill that crosses zero closes the episode and
//! opens a new one. The walker's rows are fills (one rung of a stack, one exit); this module groups the fills of ONE coin by the NET signed position (`+ size` while a long fill is open, `- size` while a short one is):
//!
//! * the book goes from 0 to non-zero: a new episode opens at that time;
//! * the book returns to 0: the episode closes at that time;
//! * the book changes its sign (an opposite fill, or the exit of the larger side, crosses zero): the episode closes at the crossing time and the next one opens at the same time;
//! * a fill belongs to the episode that is open when it ENTERS (so the sum of the episodes' $ = the sum of the fills' $ to the last bit: nothing is re-priced, only regrouped); at one millisecond the exits come first.
//!
//! Size is the notional `500 x multiplier` of the fill (the rung weight). The average entry / exit of an episode is weighted by the coin quantity `size / entry price` of each fill.

/// One fill of a coin: entry and exit ms, side (+ long, - short), notional size $, entry / exit price, net $, the walker's exit code.
#[derive(Clone, Copy, Debug)]
pub struct Fl {
    pub t_in: i64,
    pub t_out: i64,
    pub sd: f64,
    pub size: f64,
    pub p_in: f64,
    pub p_out: f64,
    pub usd: f64,
    pub how: i64,
}

/// One episode: the fills (indices into the input slice, in order of entry) and what the episode shows as one trade.
#[derive(Clone, Debug, Default)]
pub struct Episode {
    pub fills: Vec<usize>,
    /// + long, - short (the sign of the net position when the episode opened)
    pub sd: f64,
    pub t_open: i64,
    pub t_close: i64,
    /// the largest |net position| in $ notional while the episode was open
    pub max_size: f64,
    pub avg_in: f64,
    pub avg_out: f64,
    pub usd: f64,
    /// the walker's exit code of the fill that left last
    pub last_how: i64,
    pub n_forced: usize,
    pub n_stop: usize,
    /// closed because the net position crossed zero (its fills may leave after `t_close`)
    pub crossed: bool,
}

const EPS: f64 = 1e-6;

/// Exit codes of a hard stop (the walker's `how` 8 / 9 / 17 / 19 / 20) and of the end of the tape (3).
pub const fn is_stop(how: i64) -> bool {
    matches!(how, 8 | 9 | 17 | 19 | 20)
}

fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// Group the fills of one coin into episodes by the net signed position; the result is sorted by the opening time.
pub fn group(fl: &[Fl]) -> Vec<Episode> {
    // events: (time, 0 = exit / 1 = entry, fill); at one ms the exits first
    let mut ev: Vec<(i64, u8, usize)> = Vec::with_capacity(fl.len() * 2);
    for (i, f) in fl.iter().enumerate() {
        ev.push((f.t_in, 1, i));
        ev.push((f.t_out, 0, i));
    }
    ev.sort_unstable();
    let mut eps: Vec<Episode> = Vec::new();
    let mut cur: Option<usize> = None;
    let mut pos = 0.0f64;
    for (t, kind, i) in ev {
        let Some(f) = fl.get(i) else { continue };
        let s = sign(f.sd) * f.size;
        let before = pos;
        if kind == 1 {
            pos += s;
        } else {
            pos -= s;
        }
        let was_flat = before.abs() < EPS;
        let flat = pos.abs() < EPS;
        let crossed = !was_flat && !flat && (before > 0.0) != (pos > 0.0);
        if (was_flat && !flat) || crossed {
            if let Some(c) = cur.and_then(|c| eps.get_mut(c)) {
                c.t_close = t;
                c.crossed = crossed;
            }
            eps.push(Episode {
                sd: sign(pos),
                t_open: t,
                ..Episode::default()
            });
            cur = Some(eps.len() - 1);
        }
        if let Some(c) = cur.and_then(|c| eps.get_mut(c)) {
            if kind == 1 {
                c.fills.push(i);
            }
            c.max_size = c.max_size.max(pos.abs());
            if flat {
                c.t_close = t;
            }
        }
        if flat {
            cur = None;
        }
    }
    // a book that never returned to zero (cannot happen: every fill has an exit): close at the last exit
    eps.retain(|e| !e.fills.is_empty());
    for e in &mut eps {
        let (mut q, mut qin, mut qout, mut last) = (0.0f64, 0.0f64, 0.0f64, (i64::MIN, 0usize));
        for &i in &e.fills {
            let Some(f) = fl.get(i) else { continue };
            let qty = f.size / f.p_in;
            q += qty;
            qin += qty * f.p_in;
            qout += qty * f.p_out;
            e.usd += f.usd;
            e.n_forced += usize::from(f.how == 3);
            e.n_stop += usize::from(is_stop(f.how));
            if (f.t_out, i) >= last {
                last = (f.t_out, i);
            }
        }
        if q > 0.0 {
            e.avg_in = qin / q;
            e.avg_out = qout / q;
        }
        e.last_how = fl.get(last.1).map_or(0, |f| f.how);
        if !e.crossed {
            e.t_close = e.t_close.max(last.0);
        }
    }
    eps.sort_by_key(|e| e.t_open);
    eps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fl(t_in: i64, t_out: i64, sd: f64, size: f64, usd: f64) -> Fl {
        Fl {
            t_in,
            t_out,
            sd,
            size,
            p_in: 100.0,
            p_out: 101.0,
            usd,
            how: 0,
        }
    }

    #[test]
    fn two_overlapping_fills_are_one_episode_and_a_fill_after_flat_is_a_new_one() {
        // the first fill is open 0..100, the second enters at 50 (an add) and leaves at 150; the third enters at 200 (flat since 150)
        let v = [
            fl(0, 100, 1.0, 500.0, 3.0),
            fl(50, 150, 1.0, 250.0, -1.0),
            fl(200, 260, 1.0, 500.0, 4.0),
        ];
        let e = group(&v);
        assert_eq!(e.len(), 2);
        assert_eq!(e[0].fills, vec![0, 1]);
        assert_eq!((e[0].t_open, e[0].t_close), (0, 150));
        assert!((e[0].max_size - 750.0).abs() < 1e-9);
        assert!((e[0].usd - 2.0).abs() < 1e-12);
        assert_eq!(e[1].fills, vec![2]);
        assert_eq!((e[1].t_open, e[1].t_close), (200, 260));
        // the episodes' $ are the fills' $
        let s: f64 = e.iter().map(|x| x.usd).sum();
        assert!((s - 6.0).abs() < 1e-12);
    }

    #[test]
    fn an_exit_and_an_entry_at_one_millisecond_are_two_episodes() {
        let v = [fl(0, 100, 1.0, 500.0, 1.0), fl(100, 160, 1.0, 500.0, 1.0)];
        assert_eq!(group(&v).len(), 2, "the exit comes first: flat in between");
    }

    #[test]
    fn an_opposite_fill_that_crosses_zero_closes_the_episode_and_opens_a_new_one() {
        // a long 500 open 0..300; a short 750 enters at 100 (net -250: crossed), leaves at 400; a long enters at 500 (flat since 400)
        let v = [
            fl(0, 300, 1.0, 500.0, 2.0),
            fl(100, 400, -1.0, 750.0, -1.0),
            fl(500, 560, 1.0, 500.0, 5.0),
        ];
        let e = group(&v);
        assert_eq!(e.len(), 3);
        assert_eq!(e[0].fills, vec![0]);
        assert_eq!(e[0].t_close, 100, "closed at the crossing");
        assert!((e[0].sd - 1.0).abs() < 1e-12);
        assert_eq!(e[1].fills, vec![1]);
        assert!((e[1].sd + 1.0).abs() < 1e-12, "the short opens the second");
        assert_eq!(e[1].t_open, 100);
        assert_eq!(e[2].fills, vec![2]);
        let s: f64 = e.iter().map(|x| x.usd).sum();
        assert!((s - 6.0).abs() < 1e-12);
    }

    #[test]
    fn a_same_size_opposite_fill_reduces_the_book_to_flat_inside_one_episode() {
        let v = [fl(0, 100, 1.0, 500.0, 1.0), fl(40, 90, -1.0, 500.0, 1.0)];
        let e = group(&v);
        assert_eq!(
            e.len(),
            1,
            "the short reduces the long to flat: one episode with both fills"
        );
        assert_eq!(e[0].fills, vec![0, 1]);
        assert_eq!(e[0].t_close, 100, "it closes when its last fill has left");
    }

    #[test]
    fn the_average_entry_and_exit_are_weighted_by_quantity() {
        let a = Fl {
            p_in: 100.0,
            p_out: 110.0,
            ..fl(0, 100, 1.0, 500.0, 1.0)
        };
        let b = Fl {
            p_in: 50.0,
            p_out: 55.0,
            ..fl(10, 100, 1.0, 500.0, 1.0)
        };
        let e = group(&[a, b]);
        assert_eq!(e.len(), 1);
        // quantities 5 and 10: (5 x 100 + 10 x 50) / 15, (5 x 110 + 10 x 55) / 15
        assert!((e[0].avg_in - 1000.0 / 15.0).abs() < 1e-9);
        assert!((e[0].avg_out - 1100.0 / 15.0).abs() < 1e-9);
    }
}
