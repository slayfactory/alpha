//! `--dump-fills` overlays (the site layer of the retune books): what the ENGINE itself held around its fills, written beside `fills.tsv` so that the page draws it and never recomputes it (В-339).
//! Owner: «я не вижу калмана» · «я не понимаю где срабатывает сигнал и где лимитки установлены».
//!
//! * the Kalman centre: `Scan::gc`, the live centre the entry reads (the `centre` column of a fill is `gc[s]` of its decision second `s`), one point per second at `u_s = w0 + 1000 s` (the time the level of second `s` is decided; the order is live `LAT` ms later);
//! * the burst signal: the transitions of `Scan::act`, the armed mask the scan reads (selector AND range gate AND the share mask of an R2 cell). The mask is one array for both ladders, so every transition is written twice, once for the buy side and once for the sell side;
//! * the resting limit orders: the scans the engine ran (`engine::gen_counted_traced_memo`, one `Seg` per scan of a rung) replayed second by second with the level `msgs::wanted` reads (the conditions of `Scan::next_entry` without the reach of the second's prints); seconds at the same level are one order,
//!   `t_from` / `t_to` = live from `u_s + LAT` to the end of the last such second, a filled order ends at the fill print. The order of a fill is the run whose last second is the fill's decision second: its level is the fill's `level`.
//!
//! Only the stretches around the fills are kept (`PRE_S` before the first entry, `POST_S` after the last exit of a window's fills, merged where they touch).

use crate::wickentry::engine::{Fill, Seg, SegEnd};
use crate::wickentry::filter::STEP;
use crate::wickentry::msgs::wanted;
use crate::wickentry::scan::{sec_of, Scan};
use std::fmt::Write as _;

/// Seconds kept before the first entry and after the last exit of the fills of one window run (the page's tick window: 5 min before the entry, 2 min after the exit).
pub(super) const PRE_S: i64 = 300;
pub(super) const POST_S: i64 = 120;

/// One resting order: side `sdi` (0 buy, 1 sell), the rung index of the cell's ladder (`Fill::rung`), the level, live from `t_from` to `t_to` (ms), `filled` = the fill print when the scan ended in a fill.
#[derive(Clone, Copy, Debug)]
pub(super) struct LimRun {
    pub(super) sdi: u8,
    pub(super) rung: usize,
    pub(super) price: f64,
    pub(super) t_from: i64,
    pub(super) t_to: i64,
    pub(super) filled: Option<i64>,
}

/// One kept stretch of one window run: the seconds `s_lo ..` of the grid `w0 + 1000 s`.
#[derive(Clone, Debug, Default)]
pub(super) struct WinOv {
    pub(super) job: usize,
    pub(super) coin: u16,
    pub(super) win_d: i64,
    pub(super) w0: i64,
    pub(super) s_lo: usize,
    pub(super) centre: Vec<f64>,
    /// `(t_ms, armed)`: the latest rise before the stretch when it is armed at its first second, then every change inside it
    pub(super) arm: Vec<(i64, bool)>,
    pub(super) limits: Vec<LimRun>,
}

impl WinOv {
    /// The first / last second of the stretch in ms.
    pub(super) fn span_ms(&self) -> (i64, i64) {
        let n = i64::try_from(self.centre.len()).unwrap_or(0);
        (
            self.w0 + i64_of(self.s_lo) * STEP,
            self.w0 + (i64_of(self.s_lo) + n) * STEP,
        )
    }
}

fn i64_of(x: usize) -> i64 {
    i64::try_from(x).unwrap_or(i64::MAX)
}

/// Where one window run of one (cell, phase) leaves its stretches (`run_cell_with`): the key of the window (`job`, `coin`, `win_d` = the key `DumpLot` carries) and `ms1` (a fill entering at or after it is not accounted, so it is not kept).
pub(super) struct OvSink {
    pub(super) job: usize,
    pub(super) coin: u16,
    pub(super) win_d: i64,
    pub(super) ms1: i64,
    pub(super) parts: Vec<WinOv>,
}

impl OvSink {
    pub(super) fn new(job: usize, coin: u16, win_d: i64, ms1: i64) -> OvSink {
        OvSink {
            job,
            coin,
            win_d,
            ms1,
            parts: Vec::new(),
        }
    }

    /// Keep the stretches around the accounted fills of the window run: `sc` the scan the cell ran, `lad` its ladder, `segs` the scans of its rungs (`gen_counted_traced_memo`), `fills` the final fills (netted), `i1` the end of the window's prints.
    pub(super) fn capture(
        &mut self,
        sc: &Scan,
        lad: &[f64],
        segs: &[Seg],
        fills: &[Fill],
        i1: usize,
    ) {
        let ns = sc.gc.len();
        let Some(ns_last) = ns.checked_sub(1) else {
            return;
        };
        let clamp_s = |s: i64| usize::try_from(s.max(0)).unwrap_or(0).min(ns_last);
        let mut rg: Vec<(usize, usize)> = fills
            .iter()
            .filter(|f| f.t_in < self.ms1)
            .map(|f| {
                (
                    clamp_s(sec_of(f.t_in, sc.lat, sc.w0) - PRE_S),
                    clamp_s(sec_of(f.t_out, sc.lat, sc.w0) + POST_S),
                )
            })
            .collect();
        rg.sort_unstable();
        let mut merged: Vec<(usize, usize)> = Vec::new();
        for (a, b) in rg {
            match merged.last_mut() {
                Some(m) if a <= m.1 + 1 => m.1 = m.1.max(b),
                _ => merged.push((a, b)),
            }
        }
        for (s_lo, s_hi) in merged {
            self.parts
                .push(one_part(self, sc, lad, segs, fills, i1, (s_lo, s_hi)));
        }
    }
}

fn one_part(
    k: &OvSink,
    sc: &Scan,
    lad: &[f64],
    segs: &[Seg],
    fills: &[Fill],
    i1: usize,
    (s_lo, s_hi): (usize, usize),
) -> WinOv {
    let centre: Vec<f64> = sc.gc.get(s_lo..=s_hi).unwrap_or_default().to_vec();
    let at = |s: usize| sc.w0 + i64_of(s) * STEP;
    // the burst signal: the changes of the armed mask; armed at the first kept second = the rise before it comes first
    let mut arm: Vec<(i64, bool)> = Vec::new();
    let armed = |s: usize| sc.act.get(s).copied().unwrap_or(false);
    let mut prev = s_lo.checked_sub(1).is_some_and(armed);
    if armed(s_lo) && prev {
        let mut s = s_lo;
        while s > 0 && armed(s - 1) {
            s -= 1;
        }
        arm.push((at(s), true));
    }
    for s in s_lo..=s_hi {
        let a = armed(s);
        if a != prev {
            arm.push((at(s), a));
        }
        prev = a;
    }
    // the resting orders
    let nr = lad.len();
    let sec = |i: usize| -> Option<usize> {
        let t = *sc.t.get(i)?;
        usize::try_from(sec_of(t, sc.lat, sc.w0).max(0))
            .ok()
            .map(|s| s.min(sc.gc.len().saturating_sub(1)))
    };
    let mut limits: Vec<LimRun> = Vec::new();
    for sg in segs {
        if sg.rung >= nr || sg.sdi > 1 {
            continue;
        }
        let to = sg.to.min(i1);
        let (Some(s0), Some(s1)) = (
            sec(sg.from),
            if sg.end == SegEnd::Open {
                to.checked_sub(1).and_then(sec)
            } else {
                sec(sg.to)
            },
        ) else {
            continue;
        };
        let (a, b) = (s0.max(s_lo), s1.min(s_hi));
        if s1 < s0 || a > b {
            continue;
        }
        let sd = if sg.sdi == 0 { 1.0 } else { -1.0 };
        let d = lad.get(sg.rung).copied().unwrap_or(f64::NAN);
        let sdi = u8::try_from(sg.sdi).unwrap_or(0);
        // the fill that ended this scan: its rung, side and entry print
        let fill = (sg.end == SegEnd::Fill)
            .then(|| {
                fills
                    .iter()
                    .find(|f| f.rung == sg.rung && f.ie == sg.to && (f.sd > 0.0) == (sd > 0.0))
            })
            .flatten();
        let first = limits.len();
        let mut last_s = usize::MAX;
        for s in a..=b {
            let Some(l) = wanted(sc, sg.sdi, sd, d, s) else {
                continue;
            };
            match limits.get_mut(first..).and_then(<[LimRun]>::last_mut) {
                Some(r)
                    if last_s != usize::MAX
                        && last_s + 1 == s
                        && r.price.to_bits() == l.to_bits() =>
                {
                    r.t_to = at(s + 1) + sc.lat;
                }
                _ => limits.push(LimRun {
                    sdi,
                    rung: sg.rung,
                    price: l,
                    t_from: at(s) + sc.lat,
                    t_to: at(s + 1) + sc.lat,
                    filled: None,
                }),
            }
            last_s = s;
        }
        if let (Some(f), Some(r)) = (fill, limits.get_mut(first..).and_then(<[LimRun]>::last_mut)) {
            // the order that filled: the run of the entry second at the fill's level; it ends at the fill print
            if last_s == s1 && r.price.to_bits() == f.level.to_bits() {
                r.filled = Some(f.t_in);
                r.t_to = f.t_in;
            }
        }
    }
    WinOv {
        job: k.job,
        coin: k.coin,
        win_d: k.win_d,
        w0: sc.w0,
        s_lo,
        centre,
        arm,
        limits,
    }
}

/// The text of the three overlay files for one (cell, phase): `overlay-kalman.tsv` (`t_ms`, `price`), `overlay-signals.tsv` (`t_ms`, `side` +1 buy / -1 sell, `kind` arm / disarm), `overlay-limits.tsv` (`t_from_ms`, `t_to_ms`, `price`, `side`, `rung`, `filled_t_ms`),
/// each row keyed by the position `ep`.
#[derive(Default)]
pub(super) struct OverlayText {
    pub(super) kalman: String,
    pub(super) signals: String,
    pub(super) limits: String,
}

pub(super) const KALMAN_HEAD: &str = "cell\tphase\tep\tt_ms\tprice\n";
pub(super) const SIGNALS_HEAD: &str = "cell\tphase\tep\tt_ms\tside\tkind\n";
pub(super) const LIMITS_HEAD: &str =
    "cell\tphase\tep\tt_from_ms\tt_to_ms\tprice\tside\trung\tfilled_t_ms\n";

impl OverlayText {
    pub(super) fn new() -> OverlayText {
        OverlayText {
            kalman: String::from(KALMAN_HEAD),
            signals: String::from(SIGNALS_HEAD),
            limits: String::from(LIMITS_HEAD),
        }
    }

    /// One position: `chain` = the stretches its lots were walked in, in the order of the lots' first entries, each with the entry time of its first lot; `win` = the position's window (ms). The centre of a stretch is used from the entry of its first lot until the entry of the
    /// next stretch's first lot (the first from the window's start, the last to its end), so the centre at every fill is the centre of the window run that filled it.
    pub(super) fn position(&mut self, key: &str, chain: &[(&WinOv, i64)], win: (i64, i64)) {
        let (t_lo, t_hi) = win;
        for (j, (ov, first_in)) in chain.iter().enumerate() {
            let own_lo = if j == 0 { t_lo } else { (*first_in).max(t_lo) };
            // the owned stretch is [own_lo, hi_ex): up to the next stretch's first entry, the last one through the window's end
            let hi_ex = chain.get(j + 1).map_or(t_hi + 1, |n| n.1.min(t_hi + 1));
            for (k, c) in ov.centre.iter().enumerate() {
                let t = ov.w0 + (i64_of(ov.s_lo) + i64_of(k)) * STEP;
                if t >= own_lo && t < hi_ex && c.is_finite() {
                    let _ = writeln!(self.kalman, "{key}\t{t}\t{c}");
                }
            }
            // the armed state at the start of the owned stretch: the last change before it when it is a rise, then the changes inside it
            let mut ev: Vec<(i64, bool)> = Vec::new();
            if let Some(&(t, true)) = ov.arm.iter().rev().find(|e| e.0 < own_lo) {
                ev.push((t, true));
            }
            ev.extend(
                ov.arm
                    .iter()
                    .copied()
                    .filter(|e| e.0 >= own_lo && e.0 < hi_ex),
            );
            for (t, on) in ev {
                for side in ["1", "-1"] {
                    let _ = writeln!(
                        self.signals,
                        "{key}\t{t}\t{side}\t{}",
                        if on { "arm" } else { "disarm" }
                    );
                }
            }
            for r in &ov.limits {
                if r.t_to >= t_lo && r.t_from <= t_hi {
                    let side = if r.sdi == 0 { "1" } else { "-1" };
                    let _ = write!(
                        self.limits,
                        "{key}\t{}\t{}\t{}\t{side}\t{}\t",
                        r.t_from, r.t_to, r.price, r.rung
                    );
                    if let Some(t) = r.filled {
                        let _ = write!(self.limits, "{t}");
                    }
                    self.limits.push('\n');
                }
            }
        }
    }
}
