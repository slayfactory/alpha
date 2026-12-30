//! TK-1125 one position per coin (`onepos`; owner: «и если у нас открывается новая сделка на открытую - то это не отдельная сделка а одна, с ведением позиции», «Центр, как сейчас»).
//!
//! The walker of a cell with the `onepos` mark: the fills of a window are NOT walked as separate legs but as the adds of ONE net position of the coin. Same entries (the fills file), same exit RULE as `ctrl-live`: one maker order for the
//! whole size at the live centre (`tick_round` of the grid centre at `t - lat`), re-placed on every add; no take from the average entry, an add does not move the take. Everything the position knows is a position-level number:
//! coins `Q`, cost basis (so the average entry `A = cost / Q`), open units (lots of 500 $).
//! * add: a same-side fill adds its coins `500 / ep` and 500 $ of cost; its exit order is covered `lat` after the fill (the old size keeps resting: no gap);
//! * the exit: at a print through the centre by more than half a tick the whole COVERED size leaves at the centre (maker); a lot whose order arrives with the market already beyond its stored target leaves at that print (taker, the
//!   arrival print, as `ctrl-live`); a lot added within `lat` before the exit is not covered yet and stays: the position goes on with it;
//! * an opposite fill reduces the position by its oldest lot at the fill's price (both maker fees) and is itself no position (the data never meet one: 0 of 10 770 fills); flat ends the episode;
//! * the tape end closes what is open at the last print (taker).
//!
//! Money is booked at position level with the average cost (`gross = coins x side x (exit - A)`, fees = units x (entry maker + exit fee) x 500 $); an episode's total does not depend on which lot is matched. The per-fill rows (`x`: exit
//! print, time, price, how, net bps, mfe, mae) are written lot by lot as `ctrl-live` writes them, so every table that reads rows reads an `onepos` cell; the 1-s marks are the position's own (`pos_mtm_add`).
//! Windows are walked one at a time, as `ctrl-live`: two windows of a coin do not join (`audit.rs` counts the fills that would).

use super::kernel::{grid_at, lower, tick_round, Fill, Window, MK, POS, STEP, TK};
use super::mtm::{window_closes, MK_BPS};
use super::num::{f64_from_i64, f64_from_usize, i64_from_f64};

use std::fmt::Write as _;

/// `how` of a lot closed by an opposite fill.
pub const HOW_NET: i32 = 21;

#[derive(Clone, Copy)]
struct Lot {
    ep: f64,
    /// coins of the lot, 500 / ep
    q: f64,
    /// the stored target (the centre at the decision), read by the arrival test
    tgt0: f64,
    /// the first print at which the lot's exit order has arrived
    arrj: usize,
    /// 0 not admitted, 1 open, 2 closed
    st: i8,
    exk: i64,
    exv: f64,
    exh: i32,
    /// net bps of the 500 $ lot, both fees (the `ctrl-live` row column)
    net: f64,
}

/// One position of a coin in one window: from flat to flat.
#[derive(Clone, Debug, Default)]
pub struct PosRec {
    pub sd: f64,
    /// the lots added, in `PosOut::adds[a0..a1]` (fill indices, the first one first)
    pub a0: usize,
    pub a1: usize,
    pub units_max: usize,
    pub k_in: usize,
    pub k_out: usize,
    /// cost / coins after the last add
    pub avg_entry: f64,
    pub exit_coins: f64,
    pub exit_value: f64,
    pub gross: f64,
    pub fees: f64,
    pub n_exit: usize,
    pub n_taker: usize,
    pub n_reduce: usize,
    pub end_tape: bool,
    pub mfe: f64,
    pub mae: f64,
}

impl PosRec {
    pub fn net(&self) -> f64 {
        self.gross - self.fees
    }
    pub fn avg_exit(&self) -> f64 {
        if self.exit_coins > 0.0 {
            self.exit_value / self.exit_coins
        } else {
            f64::NAN
        }
    }
    pub fn fills(&self) -> usize {
        self.a1 - self.a0
    }
}

/// One change of a position: an add (`dq`, `dcost` > 0, `dn` = 1) or a close of covered lots (all three negative), with its realised net $ (0 for an add).
#[derive(Clone, Copy, Debug)]
pub struct Ev {
    pub pos: usize,
    pub k: usize,
    pub dq: f64,
    pub dcost: f64,
    pub dn: i64,
    pub real: f64,
}

/// What a window's walk leaves: its positions, their changes and the lots in the order they were added.
#[derive(Default, Debug)]
pub struct PosOut {
    pub pos: Vec<PosRec>,
    pub ev: Vec<Ev>,
    pub adds: Vec<usize>,
}

/// The position under way.
#[derive(Default)]
struct Cur {
    q: f64,
    cost: f64,
    rec: PosRec,
}

impl Cur {
    /// Close `nu` lots of `qc` coins at `xp` with exit fee `fx` (bps): the average cost leaves with them.
    fn close(
        &mut self,
        ev: &mut Vec<Ev>,
        pos: usize,
        k: usize,
        qc: f64,
        nu: usize,
        xp: f64,
        fx: f64,
    ) {
        let a = self.cost / self.q;
        let gross = qc * self.rec.sd * (xp - a);
        let fee = f64_from_usize(nu) * (MK + fx) * POS * 1e-4;
        self.rec.gross += gross;
        self.rec.fees += fee;
        self.rec.exit_coins += qc;
        self.rec.exit_value += qc * xp;
        self.rec.n_exit += 1;
        if fx.to_bits() == TK.to_bits() {
            self.rec.n_taker += nu;
        }
        self.q -= qc;
        self.cost -= qc * a;
        ev.push(Ev {
            pos,
            k,
            dq: -qc,
            dcost: -(qc * a),
            dn: -i64::try_from(nu).unwrap_or(0),
            real: gross - fee,
        });
    }
}

/// The `onepos` walk of one window: `fills` sorted by `ie`, one `x` row per fill as `stack_walk` writes it (`[exit index, exit time, exit price, how, net bps of the 500 $ lot, mfe, mae, 0]`), the positions in `out`.
/// Only the parameter row of `ctrl-live` exists here: the live-centre exit, no stop, take, cut, gate, far leg, size lever.
pub fn position_walk(w: &Window, fills: &[Fill], x: &mut [[f64; 8]], out: &mut PosOut) {
    position_walk_with(w, fills, x, out, None);
}

/// The same walk with the T1 exit floor (TK-1125, В-345, `exit-and-coin/SPEC.md` T1): `floor_m` = `Some(m)` lifts the exit order of a long to `max(centre, A + (2·MK + m) bps)` (a short: `min`), `A` = the average
/// entry of the COVERED lots of the open position (re-read at every print; an add re-places the order `lat` after its fill, critic C4); `None` is the base walk, bit for bit.
/// The end of the tape still closes the position as a taker (`end_tape`); the carry of such a position across the later windows of the coin is read from the rows by `exitcarry.rs`.
pub fn position_walk_with(
    w: &Window,
    fills: &[Fill],
    x: &mut [[f64; 8]],
    out: &mut PosOut,
    floor_m: Option<f64>,
) {
    let (t, p) = (w.t, w.p);
    let n = t.len();
    let nc = fills.len();
    let (lat, tick) = (w.lat, w.tick);
    let half = 0.5 * tick;
    let mut lots: Vec<Lot> = fills
        .iter()
        .map(|f| Lot {
            ep: f.ep,
            q: POS / f.ep,
            // the first exit order: the stored target of the base centre, or (an exit centre with its own memory, `own_gc` false) the target rounded from that centre at the decision second, as `stack_walk_ext` does
            tgt0: if w.own_gc {
                f.tgt
            } else {
                tick_round(
                    f.level + 1.0 * (grid_at(w.gcx, f.sec) - f.level),
                    f.sd,
                    tick,
                )
            },
            arrj: 0,
            st: 0,
            exk: -1,
            exv: 0.0,
            exh: 0,
            net: 0.0,
        })
        .collect();
    let mut open: Vec<usize> = Vec::with_capacity(nc);
    out.adds.reserve_exact(nc);
    out.ev.reserve_exact(3 * nc + 4);
    out.pos.reserve_exact(nc);
    let mut cur = Cur::default();
    let mut nx = 0usize;
    let mut k: usize = fills.first().map_or(n, |f| f.ie);
    while k < n {
        if open.is_empty() {
            let Some(nf) = fills.get(nx) else {
                break;
            };
            if nf.ie > k {
                k = nf.ie;
            }
        }
        let (Some(&tk), Some(&pk)) = (t.get(k), p.get(k)) else {
            break;
        };
        // 1. admissions of this print
        while let Some(f) = fills.get(nx).filter(|f| f.ie == k) {
            let li = nx;
            nx += 1;
            if open.is_empty() {
                cur = Cur {
                    q: 0.0,
                    cost: 0.0,
                    rec: PosRec {
                        sd: f.sd,
                        a0: out.adds.len(),
                        a1: out.adds.len(),
                        k_in: k,
                        ..PosRec::default()
                    },
                };
            }
            let pid = out.pos.len();
            if f.sd.to_bits() == cur.rec.sd.to_bits() {
                if let Some(g) = lots.get_mut(li) {
                    g.st = 1;
                    g.arrj = lower(t, tk + lat);
                    cur.q += g.q;
                    out.ev.push(Ev {
                        pos: pid,
                        k,
                        dq: g.q,
                        dcost: POS,
                        dn: 1,
                        real: 0.0,
                    });
                }
                cur.cost += POS;
                open.push(li);
                out.adds.push(li);
                cur.rec.a1 += 1;
                cur.rec.units_max = cur.rec.units_max.max(open.len());
                cur.rec.avg_entry = cur.cost / cur.q;
            } else {
                // an opposite fill: it reduces the position by its oldest lot, at its own price, both maker fees. It is a fill OF this position (TK-1125 T1: the longer holds make it common, and the
                // equity join needs every fill of a window inside a position block): its row is the zero-money pair of the lot it closes
                out.adds.push(li);
                cur.rec.a1 += 1;
                let o = open.remove(0);
                let (qc, xp, sd) = (lots.get(o).map_or(0.0, |g| g.q), f.ep, cur.rec.sd);
                if let Some(g) = lots.get_mut(o) {
                    g.st = 2;
                    g.exk = i64::try_from(k).unwrap_or(-1);
                    g.exv = xp;
                    g.exh = HOW_NET;
                    g.net = sd * (xp - g.ep) / g.ep * 1e4 - MK - MK;
                }
                if let Some(g) = lots.get_mut(li) {
                    g.st = 2;
                    g.exk = i64::try_from(k).unwrap_or(-1);
                    g.exv = xp;
                    g.exh = HOW_NET;
                    g.net = 0.0;
                }
                cur.close(&mut out.ev, pid, k, qc, 1, xp, MK);
                cur.rec.n_reduce += 1;
                if open.is_empty() {
                    cur.rec.k_out = k;
                    out.pos.push(std::mem::take(&mut cur.rec));
                    cur.q = 0.0;
                    cur.cost = 0.0;
                }
            }
        }
        if open.is_empty() {
            k += 1;
            continue;
        }
        // 2. the exit order of the position: the covered lots (their orders have arrived)
        let sd = cur.rec.sd;
        let prev_p = k.checked_sub(1).and_then(|i| p.get(i)).copied();
        let mut eff: Option<f64> = None;
        let (mut q_t, mut n_t, mut q_c, mut n_c) = (0.0f64, 0usize, 0.0f64, 0usize);
        let mut x_c = 0.0f64;
        // C4 (critic 3): the floor is read from the COVERED lots (their orders have arrived, `arrj <= k`), exactly the resting order; an add admitted at this print moves it only `lat` later
        let flr = floor_m.and_then(|m| {
            let (mut c, mut q) = (0.0f64, 0.0f64);
            for g in open
                .iter()
                .filter_map(|&l| lots.get(l))
                .filter(|g| g.arrj <= k)
            {
                c += POS;
                q += g.q;
            }
            (q > 0.0).then(|| {
                let a = c / q;
                tick_round(a + sd * a * (2.0 * MK + m) / 1e4, sd, tick)
            })
        });
        let lift = |c: f64| flr.map_or(c, |f| if sd > 0.0 { c.max(f) } else { c.min(f) });
        for &l in &open {
            let Some(g) = lots.get_mut(l) else {
                continue;
            };
            if g.arrj > k {
                continue;
            }
            if k == g.arrj && prev_p.is_some_and(|pp| sd * (pp - lift(g.tgt0)) > half) {
                // the order arrives with the market already beyond the target: a taker at this print
                g.st = 2;
                g.exk = i64::try_from(k).unwrap_or(-1);
                g.exv = pk;
                g.exh = 1;
                g.net = sd * (pk - g.ep) / g.ep * 1e4 - MK - TK;
                q_t += g.q;
                n_t += 1;
                continue;
            }
            let e = *eff.get_or_insert_with(|| {
                lift(tick_round(
                    grid_at(w.gcx, (tk - lat - w.w0).div_euclid(STEP)),
                    sd,
                    tick,
                ))
            });
            if sd * (pk - e) > half {
                g.st = 2;
                g.exk = i64::try_from(k).unwrap_or(-1);
                g.exv = e;
                g.exh = 0;
                g.net = sd * (e - g.ep) / g.ep * 1e4 - MK - MK;
                q_c += g.q;
                n_c += 1;
                x_c = e;
            }
        }
        if n_t + n_c > 0 {
            let pid = out.pos.len();
            if n_t > 0 {
                cur.close(&mut out.ev, pid, k, q_t, n_t, pk, TK);
            }
            if n_c > 0 {
                cur.close(&mut out.ev, pid, k, q_c, n_c, x_c, MK);
            }
            open.retain(|&l| lots.get(l).is_some_and(|g| g.st == 1));
            if open.is_empty() {
                cur.rec.k_out = k;
                out.pos.push(std::mem::take(&mut cur.rec));
                cur.q = 0.0;
                cur.cost = 0.0;
            }
        }
        k += 1;
    }
    // the end of the tape: everything still open leaves at the last print (taker)
    if !open.is_empty() {
        if let Some((i, &pl)) = n.checked_sub(1).and_then(|i| p.get(i).map(|pl| (i, pl))) {
            let sd = cur.rec.sd;
            let (mut qc, mut nu) = (0.0f64, 0usize);
            for &l in &open {
                if let Some(g) = lots.get_mut(l) {
                    g.st = 2;
                    g.exk = i64::try_from(i).unwrap_or(-1);
                    g.exv = pl;
                    g.exh = 3;
                    g.net = sd * (pl - g.ep) / g.ep * 1e4 - MK - TK;
                    qc += g.q;
                    nu += 1;
                }
            }
            let pid = out.pos.len();
            cur.close(&mut out.ev, pid, i, qc, nu, pl, TK);
            cur.rec.end_tape = true;
            cur.rec.k_out = i;
            out.pos.push(std::mem::take(&mut cur.rec));
        }
    }
    // the rows, lot by lot as `stack_walk` writes them
    for (f, (xo, g)) in fills.iter().zip(x.iter_mut().zip(&lots)) {
        let (sd, ep) = (f.sd, f.ep);
        let (Some(kxu), Some(&tie)) = (usize::try_from(g.exk).ok(), t.get(f.ie)) else {
            *xo = [f64::NAN; 8];
            continue;
        };
        let Some(&tx) = t.get(kxu) else {
            *xo = [f64::NAN; 8];
            continue;
        };
        let j0 = lower(t, tie + lat);
        let (mut mfe, mut mae) = (0.0f64, 0.0f64);
        for &pm in p.get(j0..=kxu).unwrap_or(&[]) {
            let r = sd * (pm - ep) / ep * 1e4;
            if r > mfe {
                mfe = r;
            }
            if r < mae {
                mae = r;
            }
        }
        *xo = [
            f64_from_i64(g.exk),
            f64_from_i64(tx),
            g.exv,
            f64::from(g.exh),
            g.net,
            mfe,
            mae,
            0.0,
        ];
    }
    // the position's own MFE / MAE against its average entry, bps, from the first lot's arrival to the last exit
    for pr in &mut out.pos {
        let Some(&tin) = t.get(pr.k_in) else { continue };
        let j0 = lower(t, tin + lat);
        for &pm in p.get(j0..=pr.k_out).unwrap_or(&[]) {
            let r = pr.sd * (pm - pr.avg_entry) / pr.avg_entry * 1e4;
            if r > pr.mfe {
                pr.mfe = r;
            }
            if r < pr.mae {
                pr.mae = r;
            }
        }
    }
}

/// The position's 1-s marks (the counterpart of `mtm_add_sized` for a lot-by-lot walk): at the close of second `s` the open position is worth `side x (Q x close - cost) - units x maker fee`, from the close of the second of a close
/// event the realised net of that event is booked into `acc_s`. Returns `(marks, lo, hi)` as `mtm_add_sized` does.
pub fn pos_mtm_add(
    t: &[i64],
    p: &[f64],
    ms0: f64,
    off: i64,
    out: &PosOut,
    acc_u: &mut [f64],
    acc_s: &mut [f64],
) -> (usize, usize, usize) {
    let (sa, cl) = window_closes(t, p, ms0);
    let fee = MK_BPS * 1e-4 * POS;
    let sec_of = |k: usize| {
        t.get(k)
            .map(|&v| i64_from_f64(((f64_from_i64(v) - ms0) / 1000.0).floor()))
    };
    let (mut nmark, mut lo, mut hi) = (0usize, usize::MAX, 0usize);
    let mut e0 = 0usize;
    for (pi, pr) in out.pos.iter().enumerate() {
        let len = out
            .ev
            .get(e0..)
            .unwrap_or(&[])
            .iter()
            .take_while(|e| e.pos == pi)
            .count();
        let evs = out.ev.get(e0..e0 + len).unwrap_or(&[]);
        e0 += len;
        let (Some(first), Some(last)) = (evs.first(), evs.last()) else {
            continue;
        };
        let (Some(s_a), Some(s_b)) = (sec_of(first.k), sec_of(last.k)) else {
            continue;
        };
        let (mut q, mut cost, mut nu) = (0.0f64, 0.0f64, 0i64);
        let mut e = 0usize;
        for s in s_a..=s_b {
            while let Some(ev) = evs.get(e).filter(|ev| sec_of(ev.k).is_some_and(|v| v <= s)) {
                q += ev.dq;
                cost += ev.dcost;
                nu += ev.dn;
                e += 1;
            }
            if nu > 0 {
                let c = usize::try_from(s - sa).ok().and_then(|i| cl.get(i));
                let ia = usize::try_from(s + off).ok();
                if let (Some(&c), Some(ia)) = (c, ia) {
                    if let Some(u) = acc_u.get_mut(ia) {
                        *u += pr.sd * (q * c - cost)
                            - f64::from(i32::try_from(nu).unwrap_or(0)) * fee;
                        nmark += 1;
                        lo = lo.min(ia);
                    }
                }
            }
        }
        for ev in evs.iter().filter(|ev| ev.real != 0.0) {
            if let Some(io) = sec_of(ev.k).and_then(|s| usize::try_from(s + off).ok()) {
                if let Some(a) = acc_s.get_mut(io) {
                    *a += ev.real;
                    hi = hi.max(io);
                    lo = lo.min(io);
                }
            }
        }
    }
    (nmark, lo, hi)
}
