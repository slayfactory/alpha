//! TK-1125 gap row 14 (prereg `kb/task/TK-1125/latency-msgs-prereg.md` § 6, H2): the ORDER MESSAGES of the entry engine's ladder and of the base exit, per second, and the account-level peaks against the venue's counters.
//! Owner: «лимиток сколько угодно много» (the limit orders: as many as we like) against the exchange's limit; «всё в раст» (В-339).
//!
//! The entry engine does not run a clock per rung: it jumps from fill to fill (`scan::next_entry`). The trace reads its own decisions (`engine::gen_traced` records one `Seg` per scan of a rung: from where the scan started to the
//! entry print, and how it ended) and replays the SECONDS of each scan with the same per-second conditions `next_entry` tests: a rung has a wanted order at second `s` when the second is armed, the unit, the base and the sigma are
//! finite and the unit positive, the rung is not shallower than the coin's floor from the live centre, the depth gate (off for the two bases) and the last print before the second is not through the level. The conditions that only say
//! whether a print of the second can fill (`smin` / `smax`) are NOT part of «wanted»: an order rests whether or not the price reaches it.
//!
//! Messages (A9 definitions, so the numbers compare with its 1 373): `E-place` = a wanted order where there was none (or a new scan after a refused fill), `E-amend` = wanted at s − 1 and s at another tick-rounded level (one
//! Modify Order), `E-cancel` = live at s − 1, not wanted (or not the holder of its price) at s, not consumed by a fill; a rung that fills sends nothing more. One order per price per coin and side (В-335): of several rungs at the
//! same level in one second only the lowest rung index holds the order, the others send nothing. A fill refused by the target guard or the one-price rule is read as a cancel at the next second followed by a new scan (a place); a fill
//! dropped by R0's gate or the cap is a cancel at the next second (the order is withdrawn where the strategy refuses the fill). The exit: `X-place` at the fill's decision second, `X-amend` at every later second at which the
//! tick-rounded centre target changes (the walker's own formula), none at the exit (it fills: `X-fill`); a taker exit (`how` 1) is an `X-cancel` + an `X-place` at its second; `how` 3 (end of the tape) sends nothing.
//! `E-fill` / `X-fill` count the filled orders (for the order-count and unfilled-ratio columns). Messages are booked to the decision second `w0 + s * 1000` (absolute ms).
//!
//! Venue units (Binance USD-M futures; read from its docs, quoted in the prereg): V = place + amend (a cancel is not counted against the order counters), 300 per 10 s and 1 200 per minute per account; a batch call of up to 5
//! orders costs 1 on the minute counter and 5 on the 10-s counter whatever its size. Brackets: C1 = place + cancel, C2 = place + amend + cancel. Cancels weigh 1 on the IP request-weight counter (2 400 a minute).
//!
//! Limits of the model (printed with the numbers): overlapping windows of one coin are summed (counted: `dup_ms`), the entry gate of R0 is applied where the engine applies it (at the fill), not as a mask each second.

use super::engine::{Fill, Seg, SegEnd};
use super::filter::{ceil_f, floor_f, tick_round, STEP};
use super::scan::{sec_of, Scan};
use super::walk::HOW_STOP;
use std::collections::HashMap;

pub const E_PLACE: usize = 0;
pub const E_AMEND: usize = 1;
pub const E_CANCEL: usize = 2;
pub const X_PLACE: usize = 3;
pub const X_AMEND: usize = 4;
pub const X_CANCEL: usize = 5;
pub const E_FILL: usize = 6;
pub const X_FILL: usize = 7;
/// the classes of one second's messages
pub const NC: usize = 8;
pub const CLASS_NAMES: [&str; NC] = [
    "e_place", "e_amend", "e_cancel", "x_place", "x_amend", "x_cancel", "e_fill", "x_fill",
];
pub type Counts = [u32; NC];

/// The venue's counters (read from `GET /fapi/v1/exchangeInfo` `rateLimits`, 19.12.2026).
pub const LIM_10S: u32 = 300;
pub const LIM_60S: u32 = 1200;
pub const LIM_WEIGHT_60S: u32 = 2400;

/// The messages of one decision second, absolute ms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MsgEv {
    pub ms: i64,
    pub c: Counts,
}

/// What the replay saw besides the messages (printed: a mismatch is a model fault, not a result).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceStats {
    pub segs: u64,
    /// the scans that end in an entry print whose second this replay does NOT call wanted (must be 0)
    pub entry_second_unwanted: u64,
    /// rung-seconds that sent nothing because a lower rung held the same price
    pub same_price_merged: u64,
    pub fills: u64,
    pub exits_maker: u64,
    pub exits_taker: u64,
    pub exits_end_of_tape: u64,
}

impl TraceStats {
    pub fn add(&mut self, o: &TraceStats) {
        self.segs += o.segs;
        self.entry_second_unwanted += o.entry_second_unwanted;
        self.same_price_merged += o.same_price_merged;
        self.fills += o.fills;
        self.exits_maker += o.exits_maker;
        self.exits_taker += o.exits_taker;
        self.exits_end_of_tape += o.exits_end_of_tape;
    }
}

/// The order of the rung `d` (side `sdi`, `sd` = +1 buy / −1 sell) wanted at second `s`: its level, or `None` (`scan::next_entry`'s tests but the reach of the second's prints).
pub(crate) fn wanted(sc: &Scan, sdi: usize, sd: f64, d: f64, s: usize) -> Option<f64> {
    if !*sc.act.get(s)? {
        return None;
    }
    let un = *sc.lunit.get(sdi)?.get(s)?;
    let bs = *sc.lbase.get(sdi)?.get(s)?;
    let ss = *sc.gs.get(s)?;
    if un.is_nan() || bs.is_nan() || ss.is_nan() || un <= 0.0 {
        return None;
    }
    let cc = *sc.gc.get(s)?;
    let tick = sc.tick;
    let half = 0.5 * tick;
    let raw = bs - sd * d * un;
    let l = if sd > 0.0 {
        floor_f(raw / tick + 1e-9) * tick
    } else {
        ceil_f(raw / tick - 1e-9) * tick
    };
    if sc.dfloor > 0.0 && sd * (cc - l) < sc.dfloor * ss {
        return None;
    }
    if sc.dmaxv > 0.0 && sd * (cc - l) > sc.dmaxv * un {
        return None;
    }
    if sc.ihs > 0.0 && sd * (bs - l) >= sc.ihs * bs {
        return None;
    }
    if sd * (*sc.gy.get(s)? - l) <= half {
        return None;
    }
    Some(l)
}

/// One rung's state in one second: the scan it belongs to (0 = no order) and the level.
type RungSec = (u32, f64);

fn add_at(cnt: &mut [Counts], off: usize, class: usize) {
    if let Some(c) = cnt.get_mut(off).and_then(|c| c.get_mut(class)) {
        *c = c.saturating_add(1);
    }
}

/// The order messages of one window and configuration: the scans `segs` of `engine::gen_traced` and the accepted `fills`, appended to `ev` by second (ascending). `lad` = the multiples of the ladder, `i1` the end of the window's prints.
pub fn window_msgs(
    sc: &Scan,
    lad: &[f64],
    segs: &[Seg],
    fills: &[Fill],
    i1: usize,
    ev: &mut Vec<MsgEv>,
) -> TraceStats {
    let mut st = TraceStats::default();
    let ns = sc.gc.len();
    let Some(ns_last) = ns.checked_sub(1) else {
        return st;
    };
    let nr = lad.len();
    // the second range of every scan: [s0, s1], inclusive
    struct Span {
        seg: Seg,
        id: u32,
        s0: usize,
        s1: usize,
    }
    let sec = |i: usize| -> Option<usize> {
        let t = *sc.t.get(i)?;
        Some(
            usize::try_from(sec_of(t, sc.lat, sc.w0).max(0))
                .ok()?
                .min(ns_last),
        )
    };
    let mut spans: Vec<Span> = Vec::with_capacity(segs.len());
    for (k, sg) in segs.iter().enumerate() {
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
        if s1 < s0 || sg.rung >= nr || sg.sdi > 1 {
            continue;
        }
        let Ok(id) = u32::try_from(k + 1) else {
            continue;
        };
        spans.push(Span {
            seg: *sg,
            id,
            s0,
            s1,
        });
    }
    st.segs = u64::try_from(spans.len()).unwrap_or(u64::MAX);
    // the exits: the second of the fill and of the exit
    let exit_secs: Vec<(usize, usize)> = fills
        .iter()
        .map(|f| {
            let sf = usize::try_from(f.sec.max(0)).unwrap_or(0).min(ns_last);
            let so = usize::try_from(sec_of(f.t_out, sc.lat, sc.w0).max(0))
                .unwrap_or(0)
                .clamp(sf, ns_last);
            (sf, so)
        })
        .collect();
    let mut lo = usize::MAX;
    let mut hi = 0usize;
    for sp in &spans {
        lo = lo.min(sp.s0);
        hi = hi.max(sp.s1 + 1);
    }
    for &(sf, so) in &exit_secs {
        lo = lo.min(sf);
        hi = hi.max(so);
    }
    if lo == usize::MAX {
        return st;
    }
    let width = hi - lo + 2;
    // the ladder's state per (side, rung, second)
    let mut lv: Vec<Vec<RungSec>> = (0..2 * nr).map(|_| vec![(0u32, f64::NAN); width]).collect();
    let mut consumed: Vec<Vec<usize>> = (0..2 * nr).map(|_| Vec::new()).collect();
    for sp in &spans {
        let sdi = sp.seg.sdi;
        let sd = if sdi == 0 { 1.0 } else { -1.0 };
        let d = lad.get(sp.seg.rung).copied().unwrap_or(f64::NAN);
        let slot = sdi * nr + sp.seg.rung;
        for s in sp.s0..=sp.s1 {
            let w = wanted(sc, sdi, sd, d, s);
            if s == sp.s1 && sp.seg.end != SegEnd::Open && w.is_none() {
                st.entry_second_unwanted += 1;
            }
            if let (Some(l), Some(cell)) = (w, lv.get_mut(slot).and_then(|v| v.get_mut(s - lo))) {
                *cell = (sp.id, l);
            }
        }
        if matches!(sp.seg.end, SegEnd::Fill | SegEnd::NoExit) {
            if let Some(v) = consumed.get_mut(slot) {
                v.push(sp.s1 + 1 - lo);
            }
        }
    }
    // one order per price: of the rungs of a side at the same level in one second the lowest holds it
    let half = 0.5 * sc.tick;
    for sdi in 0..2usize {
        for off in 0..width {
            let mut held: Vec<f64> = Vec::new();
            for r in 0..nr {
                let Some(cell) = lv.get_mut(sdi * nr + r).and_then(|v| v.get_mut(off)) else {
                    continue;
                };
                if cell.0 == 0 {
                    continue;
                }
                if held.iter().any(|&l| (l - cell.1).abs() < half) {
                    *cell = (0, f64::NAN);
                    st.same_price_merged += 1;
                } else {
                    held.push(cell.1);
                }
            }
        }
    }
    let mut cnt: Vec<Counts> = vec![[0u32; NC]; width];
    for slot in 0..2 * nr {
        let Some(v) = lv.get(slot) else {
            continue;
        };
        let cons = consumed.get(slot);
        let mut prev: RungSec = (0, f64::NAN);
        for off in 0..width {
            let cur = v.get(off).copied().unwrap_or((0, f64::NAN));
            let live_p = prev.0 != 0;
            let live_c = cur.0 != 0;
            if live_p && (!live_c || cur.0 != prev.0) {
                let eaten = cons.is_some_and(|c| c.contains(&off));
                if !eaten {
                    add_at(&mut cnt, off, E_CANCEL);
                }
            }
            if live_c && (!live_p || cur.0 != prev.0) {
                add_at(&mut cnt, off, E_PLACE);
            } else if live_c && live_p && (cur.1 - prev.1).abs() > 0.0 {
                add_at(&mut cnt, off, E_AMEND);
            }
            prev = cur;
        }
    }
    // the exits
    for (f, &(sf, so)) in fills.iter().zip(&exit_secs) {
        st.fills += 1;
        add_at(&mut cnt, sf - lo, E_FILL);
        add_at(&mut cnt, sf - lo, X_PLACE);
        let mut px = f.target;
        for s in sf + 1..=so {
            let Some(&gk) = sc.gc.get(s) else {
                break;
            };
            let tg = tick_round(f.level + 1.0 * (gk - f.level), f.sd, sc.tick);
            if tg.to_bits() != px.to_bits() {
                add_at(&mut cnt, s - lo, X_AMEND);
                px = tg;
            }
        }
        match f.how {
            0 => {
                add_at(&mut cnt, so - lo, X_FILL);
                st.exits_maker += 1;
            }
            1 | HOW_STOP => {
                add_at(&mut cnt, so - lo, X_CANCEL);
                add_at(&mut cnt, so - lo, X_PLACE);
                st.exits_taker += 1;
            }
            _ => st.exits_end_of_tape += 1,
        }
    }
    for (off, c) in cnt.iter().enumerate() {
        if c.iter().any(|&x| x != 0) {
            let Ok(s) = i64::try_from(lo + off) else {
                continue;
            };
            ev.push(MsgEv {
                ms: sc.w0 + s * STEP,
                c: *c,
            });
        }
    }
    st
}

/// Sort by time and add the events of one second (two windows of one coin can book the same second).
pub fn merge_events(mut v: Vec<MsgEv>) -> Vec<MsgEv> {
    v.sort_by_key(|e| e.ms);
    let mut out: Vec<MsgEv> = Vec::with_capacity(v.len());
    for e in v {
        match out.last_mut() {
            Some(l) if l.ms == e.ms => {
                for (a, b) in l.c.iter_mut().zip(e.c.iter()) {
                    *a = a.saturating_add(*b);
                }
            }
            _ => out.push(e),
        }
    }
    out
}

/// How many seconds two windows of one coin booked at once (before `merge_events`): a model limit, printed.
pub fn duplicate_ms(v: &[MsgEv]) -> usize {
    let mut ms: Vec<i64> = v.iter().map(|e| e.ms).collect();
    ms.sort_unstable();
    ms.windows(2).filter(|w| w.first() == w.get(1)).count()
}

// ---------------------------------------------------------------- the account level

/// One decision second of the account (all coins at once), the counts of the venue's units.
#[derive(Clone, Copy, Debug, Default)]
pub struct Grp {
    pub ms: i64,
    /// place + amend (the venue's order counters, single calls)
    pub v: u32,
    /// place + cancel, and all messages
    pub c1: u32,
    pub c2: u32,
    /// cancels (the IP request weight)
    pub w: u32,
    /// batch calls of ≤ 5 orders, all orders of the second in the same calls: ⌈places / 5⌉ + ⌈amends / 5⌉
    pub vb_mixed: u32,
    /// the same with calls per coin
    pub vb_sym: u32,
}

fn places(c: &Counts) -> u32 {
    c.get(E_PLACE).copied().unwrap_or(0) + c.get(X_PLACE).copied().unwrap_or(0)
}
fn amends(c: &Counts) -> u32 {
    c.get(E_AMEND).copied().unwrap_or(0) + c.get(X_AMEND).copied().unwrap_or(0)
}
fn cancels(c: &Counts) -> u32 {
    c.get(E_CANCEL).copied().unwrap_or(0) + c.get(X_CANCEL).copied().unwrap_or(0)
}
fn ceil5(x: u32) -> u32 {
    x.div_ceil(5)
}

/// The account's series: the coins' series of the given parts summed second by second (the same coin in two parts is one account's flow: its counts are added before the per-coin batch ceiling).
pub fn account_series(parts: &[&[(String, Vec<MsgEv>)]]) -> Vec<Grp> {
    let mut by_ms: HashMap<i64, HashMap<&str, Counts>> = HashMap::new();
    for coins in parts {
        for (sym, evs) in *coins {
            for e in evs {
                let m = by_ms.entry(e.ms).or_default();
                let c = m.entry(sym.as_str()).or_insert([0u32; NC]);
                for (a, b) in c.iter_mut().zip(e.c.iter()) {
                    *a = a.saturating_add(*b);
                }
            }
        }
    }
    let mut out: Vec<Grp> = by_ms
        .into_iter()
        .map(|(ms, m)| {
            let mut g = Grp {
                ms,
                ..Grp::default()
            };
            let mut all = [0u32; NC];
            for c in m.values() {
                for (a, b) in all.iter_mut().zip(c.iter()) {
                    *a = a.saturating_add(*b);
                }
                g.vb_sym += ceil5(places(c)) + ceil5(amends(c));
            }
            g.v = places(&all) + amends(&all);
            g.c1 = places(&all) + cancels(&all);
            g.c2 = places(&all) + amends(&all) + cancels(&all);
            g.w = cancels(&all);
            g.vb_mixed = ceil5(places(&all)) + ceil5(amends(&all));
            g
        })
        .collect();
    out.sort_by_key(|g| g.ms);
    out
}

/// The largest sum of `f` over `width_ms` of absolute time (the window `(end − width, end]`, evaluated at every second of the series): the value and the end time.
pub fn rolling_peak(g: &[Grp], width_ms: i64, f: impl Fn(&Grp) -> u32) -> (u32, i64) {
    let mut best = (0u32, 0i64);
    let mut lo = 0usize;
    let mut sum = 0u64;
    for e in g {
        sum += u64::from(f(e));
        while let Some(l) = g.get(lo) {
            if l.ms <= e.ms - width_ms {
                sum -= u64::from(f(l));
                lo += 1;
            } else {
                break;
            }
        }
        let s = u32::try_from(sum).unwrap_or(u32::MAX);
        if s > best.0 {
            best = (s, e.ms);
        }
    }
    best
}

/// Calendar buckets of `width_ms`: (buckets with a message, buckets whose `f` sum is over `limit`).
pub fn buckets_over(g: &[Grp], width_ms: i64, limit: u32, f: impl Fn(&Grp) -> u32) -> (u64, u64) {
    let mut m: HashMap<i64, (u64, u64)> = HashMap::new();
    for e in g {
        let b = m.entry(e.ms.div_euclid(width_ms)).or_insert((0, 0));
        b.0 += u64::from(f(e));
        b.1 += u64::from(e.c2);
    }
    let active = m.values().filter(|b| b.1 > 0).count();
    let over = m.values().filter(|b| b.0 > u64::from(limit)).count();
    (
        u64::try_from(active).unwrap_or(u64::MAX),
        u64::try_from(over).unwrap_or(u64::MAX),
    )
}

/// Totals of the classes of a set of parts.
pub fn class_totals(parts: &[&[(String, Vec<MsgEv>)]]) -> Counts {
    let mut t = [0u32; NC];
    for coins in parts {
        for (_, evs) in *coins {
            for e in evs {
                for (a, b) in t.iter_mut().zip(e.c.iter()) {
                    *a = a.saturating_add(*b);
                }
            }
        }
    }
    t
}

/// The order-count / unfilled-ratio columns of one coin over calendar buckets of 10 minutes (prereg § 6, UFR / GCR): the most orders placed in a bucket, the buckets at or above 5 000 and at or above 1 000 orders placed,
/// and for the buckets at or above 1 000: the largest count-based UFR (`1 − filled / placed`, equal-notional orders), the buckets at or above 0.995, the largest GCR (`cancelled / placed`) and the buckets at or above 0.99.
#[derive(Clone, Copy, Debug, Default)]
pub struct RatioCols {
    pub max_placed: u64,
    pub b5000: u64,
    pub b1000: u64,
    pub max_ufr: f64,
    pub ufr_995: u64,
    pub max_gcr: f64,
    pub gcr_99: u64,
}

pub fn ratio_cols(evs: &[MsgEv]) -> RatioCols {
    let mut m: HashMap<i64, [u64; 3]> = HashMap::new();
    for e in evs {
        let b = m.entry(e.ms.div_euclid(600_000)).or_insert([0; 3]);
        b[0] += u64::from(places(&e.c));
        b[1] += u64::from(
            e.c.get(E_FILL).copied().unwrap_or(0) + e.c.get(X_FILL).copied().unwrap_or(0),
        );
        b[2] += u64::from(cancels(&e.c));
    }
    let mut r = RatioCols::default();
    for b in m.values() {
        r.max_placed = r.max_placed.max(b[0]);
        if b[0] >= 5000 {
            r.b5000 += 1;
        }
        if b[0] >= 1000 {
            r.b1000 += 1;
            let p = crate::wickwalk::num::f64_from_u64(b[0]);
            let ufr = 1.0 - crate::wickwalk::num::f64_from_u64(b[1]) / p;
            let gcr = crate::wickwalk::num::f64_from_u64(b[2]) / p;
            r.max_ufr = r.max_ufr.max(ufr);
            r.max_gcr = r.max_gcr.max(gcr);
            if ufr >= 0.995 {
                r.ufr_995 += 1;
            }
            if gcr >= 0.99 {
                r.gcr_99 += 1;
            }
        }
    }
    r
}

// ---------------------------------------------------------------- the report

/// The label of a count of parts over a counter: k ≥ 4 of 8 OVER, 1..=3 MIXED, 0 UNDER (prereg § 11).
pub fn over_label(k: usize) -> &'static str {
    match k {
        0 => "UNDER",
        1..=3 => "MIXED",
        _ => "OVER",
    }
}

/// `reading.csv` from the `part` rows of `account.csv` text: per month, k of the parts over V10 (300 per 10 s), over V60 (1 200 per minute) and over either, with the labels (prereg § 11).
fn reading_csv(label: &str, acc: &str) -> String {
    let (mut n, mut k10, mut k60, mut kany) = (0usize, 0usize, 0usize, 0usize);
    let (mut lo10, mut hi10, mut lo60, mut hi60) = (u64::MAX, 0u64, u64::MAX, 0u64);
    for l in acc.lines().skip(1) {
        let f: Vec<&str> = l.split(',').collect();
        if f.get(2) != Some(&"part") {
            continue;
        }
        n += 1;
        let num = |i: usize| f.get(i).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
        let (o10, o60) = (num(7) == 1, num(8) == 1);
        k10 += usize::from(o10);
        k60 += usize::from(o60);
        kany += usize::from(o10 || o60);
        lo10 = lo10.min(num(3));
        hi10 = hi10.max(num(3));
        lo60 = lo60.min(num(5));
        hi60 = hi60.max(num(5));
    }
    format!(
        "month,parts,k_v10,k_v60,k_any,label_v10,label_v60,label_any,v10_peak_min,v10_peak_max,v60_peak_min,v60_peak_max\n{label},{n},{k10},{k60},{kany},{},{},{},{lo10},{hi10},{lo60},{hi60}\n",
        over_label(k10),
        over_label(k60),
        over_label(kany)
    )
}

fn utc(ms: i64) -> String {
    if ms == 0 {
        return String::new();
    }
    let day = ms.div_euclid(86_400_000);
    let sod = ms.rem_euclid(86_400_000) / 1000;
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        crate::breakout::xgrid::xcols::date_of_day(day),
        sod / 3600,
        sod % 3600 / 60,
        sod % 60
    )
}

/// The account-level row of a set of parts (one part, or the two bases of one phase together) as csv fields, and the peak minute's window for the per-coin shares.
fn account_row(
    label: &str,
    set: &str,
    kind: &str,
    parts: &[&[(String, Vec<MsgEv>)]],
) -> (String, i64, u32) {
    let g = account_series(parts);
    let (v10, v10_at) = rolling_peak(&g, 10_000, |x| x.v);
    let (v60, v60_at) = rolling_peak(&g, 60_000, |x| x.v);
    let (c1_60, _) = rolling_peak(&g, 60_000, |x| x.c1);
    let (c2_60, _) = rolling_peak(&g, 60_000, |x| x.c2);
    let (w60, _) = rolling_peak(&g, 60_000, |x| x.w);
    let (vbm60, _) = rolling_peak(&g, 60_000, |x| x.vb_mixed);
    let (vbs60, _) = rolling_peak(&g, 60_000, |x| x.vb_sym);
    let (vbm10, _) = rolling_peak(&g, 10_000, |x| 5 * x.vb_mixed);
    let (vbs10, _) = rolling_peak(&g, 10_000, |x| 5 * x.vb_sym);
    let (min_active, min_over) = buckets_over(&g, 60_000, LIM_60S, |x| x.v);
    let (b10_active, b10_over) = buckets_over(&g, 10_000, LIM_10S, |x| x.v);
    let (_, min_over_c1) = buckets_over(&g, 60_000, LIM_60S, |x| x.c1);
    let (_, min_over_c2) = buckets_over(&g, 60_000, LIM_60S, |x| x.c2);
    let (_, min_over_w) = buckets_over(&g, 60_000, LIM_WEIGHT_60S, |x| x.w);
    let tot = class_totals(parts);
    let tots: Vec<String> = tot.iter().map(u32::to_string).collect();
    // the classes of the peak minute's window (v60_at − 60 s, v60_at]: places, amends, cancels over all coins of the parts
    let (mut pk_p, mut pk_a, mut pk_c) = (0u64, 0u64, 0u64);
    for coins in parts {
        for (_, evs) in *coins {
            for e in evs
                .iter()
                .filter(|e| e.ms > v60_at - 60_000 && e.ms <= v60_at)
            {
                pk_p += u64::from(places(&e.c));
                pk_a += u64::from(amends(&e.c));
                pk_c += u64::from(cancels(&e.c));
            }
        }
    }
    let row = format!(
        "{label},{set},{kind},{v10},{},{v60},{},{},{},{c1_60},{c2_60},{w60},{vbm10},{vbs10},{vbm60},{vbs60},{min_active},{min_over},{b10_active},{b10_over},{min_over_c1},{min_over_c2},{min_over_w},{},{pk_p},{pk_a},{pk_c}",
        utc(v10_at),
        utc(v60_at),
        u8::from(v10 > LIM_10S),
        u8::from(v60 > LIM_60S),
        tots.join(",")
    );
    (row, v60_at, v60)
}

const ACCOUNT_HEAD: &str = "month,set,kind,v_peak10,v_peak10_end,v_peak60,v_peak60_end,over_10s_300,over_60s_1200,c1_peak60,c2_peak60,cancel_weight_peak60,v10_batched_mixed,v10_batched_sym,v60_batched_mixed,v60_batched_sym,minutes_active,minutes_over_1200_v,buckets10_active,buckets10_over_300_v,minutes_over_1200_c1,minutes_over_1200_c2,minutes_weight_over_2400,e_place,e_amend,e_cancel,x_place,x_amend,x_cancel,e_fill,x_fill,peak60_places,peak60_amends,peak60_cancels";

/// `account.csv`, `coins.csv`, `trace.csv` of the traced parts of one month.
pub fn write_report(
    parts: &[super::run::CfgMsgs],
    label: &str,
    out: &std::path::Path,
) -> anyhow::Result<()> {
    std::fs::create_dir_all(out)?;
    let mut acc = format!("{ACCOUNT_HEAD}\n");
    let mut coins = String::from("month,set,coin,v_peak10,v_peak60,v_peak60_end,share_of_account_peak60,v_total,c2_total,max_placed_10min,buckets_placed_ge5000,buckets_placed_ge1000,max_ufr_count,buckets_ufr_ge0.995,max_gcr,buckets_gcr_ge0.99\n");
    let mut tr = String::from("month,set,segs,entry_second_unwanted,same_price_merged,fills,exits_maker,exits_taker,exits_end_of_tape,dup_ms\n");
    for p in parts {
        let (row, at, peak) = account_row(label, &p.tag, "part", &[&p.coins]);
        acc.push_str(&row);
        acc.push('\n');
        for (sym, evs) in &p.coins {
            let own = account_series(&[std::slice::from_ref(&(sym.clone(), evs.clone()))]);
            let (c10, _) = rolling_peak(&own, 10_000, |x| x.v);
            let (c60, c60_at) = rolling_peak(&own, 60_000, |x| x.v);
            let in_window: u64 = evs
                .iter()
                .filter(|e| e.ms > at - 60_000 && e.ms <= at)
                .map(|e| u64::from(places(&e.c) + amends(&e.c)))
                .sum();
            let share = if peak > 0 {
                crate::wickwalk::num::f64_from_u64(in_window) / f64::from(peak)
            } else {
                0.0
            };
            let v_total: u64 = evs
                .iter()
                .map(|e| u64::from(places(&e.c) + amends(&e.c)))
                .sum();
            let c2_total: u64 = evs
                .iter()
                .map(|e| u64::from(places(&e.c) + amends(&e.c) + cancels(&e.c)))
                .sum();
            let rc = ratio_cols(evs);
            coins.push_str(&format!(
                "{label},{},{sym},{c10},{c60},{},{share:.4},{v_total},{c2_total},{},{},{},{:.5},{},{:.5},{}\n",
                p.tag,
                utc(c60_at),
                rc.max_placed,
                rc.b5000,
                rc.b1000,
                rc.max_ufr,
                rc.ufr_995,
                rc.max_gcr,
                rc.gcr_99
            ));
        }
        let dup: usize = p.coins.iter().map(|(_, e)| duplicate_ms(e)).sum();
        let t = &p.trace;
        tr.push_str(&format!(
            "{label},{},{},{},{},{},{},{},{},{dup}\n",
            p.tag,
            t.segs,
            t.entry_second_unwanted,
            t.same_price_merged,
            t.fills,
            t.exits_maker,
            t.exits_taker,
            t.exits_end_of_tape
        ));
    }
    // the two bases of one phase on one account
    for p in parts.iter().filter(|p| p.tag.starts_with("r3-")) {
        let ph = p.tag.trim_start_matches("r3-");
        if let Some(q) = parts.iter().find(|q| q.tag == format!("r2-{ph}")) {
            let (row, _, _) = account_row(
                label,
                &format!("{}+{}", p.tag, q.tag),
                "pair",
                &[&p.coins, &q.coins],
            );
            acc.push_str(&row);
            acc.push('\n');
        }
    }
    std::fs::write(out.join("reading.csv"), reading_csv(label, &acc))?;
    std::fs::write(out.join("account.csv"), acc)?;
    std::fs::write(out.join("coins.csv"), coins)?;
    std::fs::write(out.join("trace.csv"), tr)?;
    Ok(())
}

#[cfg(test)]
#[allow(clippy::indexing_slicing, clippy::float_cmp)]
mod tests {
    use super::*;

    fn grp(ms: i64, p: u32, a: u32, c: u32) -> Grp {
        Grp {
            ms,
            v: p + a,
            c1: p + c,
            c2: p + a + c,
            w: c,
            vb_mixed: ceil5(p) + ceil5(a),
            vb_sym: ceil5(p) + ceil5(a),
        }
    }

    #[test]
    fn the_reading_counts_the_parts_over_each_counter_and_labels_by_k() {
        // columns used: 2 kind, 3 v_peak10, 5 v_peak60, 7 over_10s, 8 over_60s; the pair row is not a part
        let acc = "h\n\
            A,p0,part,340,t,1500,t,1,1\n\
            A,p1,part,290,t,1300,t,0,1\n\
            A,p2,part,280,t,1100,t,0,0\n\
            A,p3,part,310,t,1000,t,1,0\n\
            A,p0+q0,pair,700,t,3000,t,1,1\n";
        let r = reading_csv("A", acc);
        assert_eq!(
            r.lines().nth(1),
            Some("A,4,2,2,3,MIXED,MIXED,MIXED,280,340,1000,1500")
        );
        assert_eq!(over_label(0), "UNDER");
        assert_eq!(over_label(3), "MIXED");
        assert_eq!(over_label(4), "OVER");
    }

    #[test]
    fn the_rolling_peak_is_the_busiest_window_and_the_edges_are_open() {
        // 10 messages at 0 s, 5 at 5 s, 7 at 10 s: a 10-s window (end − 10 s, end] holds 5 + 7 at the end 10 s, 10 + 5 at 5 s
        let g = [grp(0, 10, 0, 0), grp(5000, 5, 0, 0), grp(10_000, 7, 0, 0)];
        assert_eq!(rolling_peak(&g, 10_000, |x| x.v), (15, 5000));
        assert_eq!(rolling_peak(&g, 10_001, |x| x.v), (22, 10_000));
        assert_eq!(rolling_peak(&g, 60_000, |x| x.v), (22, 10_000));
    }

    #[test]
    fn batching_costs_five_on_the_ten_second_counter_for_any_batch() {
        // one place and one amend of one coin in one second: single calls V = 2; batched: 1 + 1 calls on the minute counter, 5 + 5 on the 10-s counter
        let ev = vec![(
            "AAAUSDT".to_string(),
            vec![MsgEv {
                ms: 0,
                c: [1, 1, 3, 0, 0, 0, 0, 0],
            }],
        )];
        let g = account_series(&[&ev]);
        assert_eq!(g.len(), 1);
        assert_eq!((g[0].v, g[0].c1, g[0].c2, g[0].w), (2, 4, 5, 3));
        assert_eq!((g[0].vb_mixed, g[0].vb_sym), (2, 2));
        // 7 places of two coins (4 + 3): mixed calls ⌈7/5⌉ = 2, per coin ⌈4/5⌉ + ⌈3/5⌉ = 2; 6 places of two coins (3 + 3): mixed 2, per coin 2; 5 places in one coin: 1
        let ev2 = vec![
            (
                "A".to_string(),
                vec![MsgEv {
                    ms: 0,
                    c: [4, 0, 0, 0, 0, 0, 0, 0],
                }],
            ),
            (
                "B".to_string(),
                vec![MsgEv {
                    ms: 0,
                    c: [3, 0, 0, 0, 0, 0, 0, 0],
                }],
            ),
        ];
        let g2 = account_series(&[&ev2]);
        assert_eq!((g2[0].v, g2[0].vb_mixed, g2[0].vb_sym), (7, 2, 2));
        let ev3 = vec![(
            "A".to_string(),
            vec![MsgEv {
                ms: 0,
                c: [5, 0, 0, 0, 0, 0, 0, 0],
            }],
        )];
        assert_eq!(account_series(&[&ev3])[0].vb_mixed, 1);
    }

    #[test]
    fn two_windows_of_one_coin_in_one_second_are_added() {
        let a = MsgEv {
            ms: 1000,
            c: [1, 0, 0, 0, 0, 0, 0, 0],
        };
        let b = MsgEv {
            ms: 1000,
            c: [2, 1, 0, 0, 0, 0, 0, 0],
        };
        let c = MsgEv {
            ms: 0,
            c: [0, 0, 1, 0, 0, 0, 0, 0],
        };
        assert_eq!(duplicate_ms(&[a, b, c]), 1);
        let m = merge_events(vec![a, b, c]);
        assert_eq!(m.len(), 2);
        assert_eq!((m[0].ms, m[1].ms), (0, 1000));
        assert_eq!(m[1].c, [3, 1, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn calendar_buckets_count_the_minutes_over_the_limit() {
        // minute 0: 700 + 600 = 1 300 > 1 200; minute 1: 100
        let g = [
            grp(1000, 700, 0, 0),
            grp(30_000, 600, 0, 0),
            grp(65_000, 100, 0, 0),
        ];
        assert_eq!(buckets_over(&g, 60_000, 1200, |x| x.v), (2, 1));
        assert_eq!(buckets_over(&g, 10_000, 300, |x| x.v), (3, 2));
    }

    #[test]
    fn the_order_count_columns_read_only_buckets_over_the_floor() {
        // one 10-minute bucket: 1 200 orders placed, 5 filled, 1 190 cancelled: UFR 1 - 5/1200 = 0.99583, GCR 0.99167
        let evs = [MsgEv {
            ms: 0,
            c: [1200, 0, 1190, 0, 0, 0, 5, 0],
        }];
        let r = ratio_cols(&evs);
        assert_eq!((r.max_placed, r.b1000, r.b5000), (1200, 1, 0));
        assert!((r.max_ufr - (1.0 - 5.0 / 1200.0)).abs() < 1e-12);
        assert_eq!((r.ufr_995, r.gcr_99), (1, 1));
        // a bucket of 100 orders is under the floor: no ratio is read
        let small = ratio_cols(&[MsgEv {
            ms: 0,
            c: [100, 0, 100, 0, 0, 0, 0, 0],
        }]);
        assert_eq!((small.b1000, small.max_ufr), (0, 0.0));
    }

    /// A hand-built window: 8 seconds, one print a second at `s * 1000 + 10` ms, `lat` 4, a buy ladder of one rung (multiple 0.5, unit 2: the level is `bs - 1`), tick 1.
    struct Fx {
        t: Vec<i64>,
        p: Vec<f64>,
        gy: Vec<f64>,
        gc: Vec<f64>,
        gs: Vec<f64>,
        low: Vec<f64>,
        v: Vec<f64>,
        act: Vec<bool>,
        nact: Vec<u32>,
        send: Vec<usize>,
        smin: Vec<f64>,
        smax: Vec<f64>,
    }

    fn fx(bs: &[f64], act: &[bool]) -> Fx {
        let n = bs.len();
        Fx {
            t: (0..n)
                .map(|s| i64::try_from(s).unwrap() * 1000 + 10)
                .collect(),
            p: vec![105.0; n],
            gy: vec![105.0; n],
            gc: vec![101.0, 101.0, 101.0, 101.0, 101.0, 102.0, 102.0, 102.0][..n].to_vec(),
            gs: vec![1.0; n],
            low: bs.to_vec(),
            v: vec![2.0; n],
            act: act.to_vec(),
            nact: vec![0; n],
            send: (1..=n).collect(),
            smin: vec![0.0; n],
            smax: vec![0.0; n],
        }
    }

    fn scan(x: &Fx) -> Scan<'_> {
        Scan {
            t: &x.t,
            p: &x.p,
            w0: 0,
            lat: 4,
            tick: 1.0,
            gy: &x.gy,
            gc: &x.gc,
            gx: &x.gc,
            gs: &x.gs,
            lbase: [&x.low, &x.low],
            lunit: [&x.v, &x.v],
            dfloor: 0.0,
            dmaxv: 0.0,
            ihs: 0.0,
            act: &x.act,
            nact: &x.nact,
            send: &x.send,
            smin: &x.smin,
            smax: &x.smax,
            cands: None,
            fill: None,
            flow: None,
        }
    }

    fn fill(sec: i64, t_out: i64, how: u8) -> Fill {
        Fill {
            rung: 0,
            sd: 1.0,
            ie: 3,
            t_in: 3010,
            p_in: 99.0,
            level: 99.0,
            centre: 101.0,
            sigma: 1.0,
            unit: 2.0,
            target: 101.0,
            sec,
            kx: 6,
            t_out,
            p_out: 102.0,
            how,
            net: 0.0,
            mfe: 0.0,
            mae: 0.0,
            nth: 0,
            share: f64::NAN,
            nsame: 0,
            shape: crate::wickentry::macd::Shape::NONE,
            w: 1.0,
            m_in: f64::NAN,
            parts: 0,
            r: 0.0,
        }
    }

    fn at(ev: &[MsgEv], s: i64) -> Counts {
        ev.iter()
            .find(|e| e.ms == s * 1000)
            .map_or([0; NC], |e| e.c)
    }

    #[test]
    fn a_rung_that_fills_places_once_amends_with_the_level_and_sends_no_cancel() {
        // the level is 99 at seconds 0, 1, 3 and 98 at second 2; the scan ends in a fill at second 3; the exit (target 101) is re-pegged to 102 at second 5 and fills at second 6
        let x = fx(
            &[100.0, 100.0, 99.0, 100.0, 100.0, 100.0, 100.0, 100.0],
            &[true; 8],
        );
        let sc = scan(&x);
        let segs = [Seg {
            sdi: 0,
            rung: 0,
            from: 0,
            to: 3,
            end: SegEnd::Fill,
        }];
        let mut ev = Vec::new();
        let st = window_msgs(&sc, &[0.5], &segs, &[fill(3, 6010, 0)], 8, &mut ev);
        assert_eq!(st.entry_second_unwanted, 0);
        assert_eq!(at(&ev, 0), [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 1), [0; NC]);
        assert_eq!(at(&ev, 2), [0, 1, 0, 0, 0, 0, 0, 0]);
        // second 3: back to 99 (an amend), the fill, the exit order placed
        assert_eq!(at(&ev, 3), [0, 1, 0, 1, 0, 0, 1, 0]);
        // no cancel after the fill; the exit target moves 101 -> 102 at second 5; the fill of the exit at 6
        assert_eq!(at(&ev, 4), [0; NC]);
        assert_eq!(at(&ev, 5), [0, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(at(&ev, 6), [0, 0, 0, 0, 0, 0, 0, 1]);
        assert_eq!((st.fills, st.exits_maker), (1, 1));
    }

    #[test]
    fn a_refused_fill_cancels_at_the_next_second_and_the_rescan_places_again() {
        // a scan refused at second 1 (target guard), the rung re-armed from the print of second 2 and open to the end of the window (second 4): cancel + place at second 2, a cancel at the window's end (second 5)
        let x = fx(&[100.0; 5], &[true; 5]);
        let sc = scan(&x);
        let segs = [
            Seg {
                sdi: 0,
                rung: 0,
                from: 0,
                to: 1,
                end: SegEnd::Refused,
            },
            Seg {
                sdi: 0,
                rung: 0,
                from: 2,
                to: 5,
                end: SegEnd::Open,
            },
        ];
        let mut ev = Vec::new();
        window_msgs(&sc, &[0.5], &segs, &[], 5, &mut ev);
        assert_eq!(at(&ev, 0), [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 1), [0; NC]);
        assert_eq!(at(&ev, 2), [1, 0, 1, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 5), [0, 0, 1, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn an_unarmed_second_withdraws_the_order_and_the_next_armed_second_places_it_again() {
        let x = fx(&[100.0; 5], &[true, true, false, true, true]);
        let sc = scan(&x);
        let segs = [Seg {
            sdi: 0,
            rung: 0,
            from: 0,
            to: 5,
            end: SegEnd::Open,
        }];
        let mut ev = Vec::new();
        window_msgs(&sc, &[0.5], &segs, &[], 5, &mut ev);
        assert_eq!(at(&ev, 0), [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 2), [0, 0, 1, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 3), [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 5), [0, 0, 1, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn rungs_at_one_price_send_one_order() {
        // two rungs of the same multiple resting at the same level: only the lowest rung index sends; the other one is merged
        let x = fx(&[100.0; 4], &[true; 4]);
        let sc = scan(&x);
        let segs = [
            Seg {
                sdi: 0,
                rung: 0,
                from: 0,
                to: 4,
                end: SegEnd::Open,
            },
            Seg {
                sdi: 0,
                rung: 1,
                from: 0,
                to: 4,
                end: SegEnd::Open,
            },
        ];
        let mut ev = Vec::new();
        let st = window_msgs(&sc, &[0.5, 0.5], &segs, &[], 4, &mut ev);
        assert_eq!(at(&ev, 0), [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(at(&ev, 4), [0, 0, 1, 0, 0, 0, 0, 0]);
        assert_eq!(st.same_price_merged, 4);
    }
}
