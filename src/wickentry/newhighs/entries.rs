//! `new-highs entries`: the three entries of every event over the compact paths, each lot in R at the first of +3R (a resting take) and -1R (a stop), costs in; a lot that touches neither within two hours is open, counted
//! apart and never closed by the clock (PS-1494 7).
//!
//! * E0: today's order, filled as `events` wrote it (the engine's rule); against the blow.
//! * E2: the first new extreme is let go; from it the engine's own bounce order (`blow::flight_fill`, `bx=2`: a 2 % bounce, post-only at the extreme, not taken back in flight, the wave's life), at most three orders a blow, one position at a time;
//!   R = a quarter of the leg from the bounce's low to the order, or of the blow, whichever is larger.
//! * E3: with the blow, a market order at the first print beyond the extreme (the new extreme).
//!
//! A market side (the stop, E3's entry) pays the worst print of the first millisecond with a print from its arrival on, plus 0.07 % (PS-1494 8); maker 0.02 %, taker 0.05 %. `net33` = the same lot at the tape's price
//! with 0.33 % of the entry a trade in all.

use super::event::Tape;
use super::events::{e0_cfg, parallel, BARS, LATS, MOVE};
use super::path;
use super::tsv::{self, Row};
use crate::wickentry::blow::{flight_fill, BlowCtx, BlowOrder, Drops, Gone, BLOW_RUNG};
use crate::wickentry::engine::{wave_end_on, WaveTape};
use crate::wickentry::fillcap::{ms_has_match, FillView};
use crate::wickwalk::num::{f64_from_i64, i64_from_f64};
use anyhow::Result;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub const MAKER: f64 = 0.0002;
pub const TAKER: f64 = 0.0005;
/// The read tape of a lot, ms.
pub const HOLD_MS: i64 = 7_200_000;
/// The most orders of E2 a blow.
pub const STEPS: u32 = 3;
/// A market order pays this many 1/10 000 of the price beyond the print.
pub const SLIP_BP: i64 = 7;
/// The whole cost of the pessimistic row, a share of the entry price.
pub const FLAT: f64 = 0.0033;

#[derive(clap::Args, Debug)]
pub struct EntryArgs {
    #[arg(long)]
    pub events: PathBuf,
    #[arg(long)]
    pub paths: PathBuf,
    /// `trades.tsv`
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 8)]
    pub threads: usize,
    /// E0 alone (the list of 2.5 %)
    #[arg(long)]
    pub only_e0: bool,
    /// E0 and E3: the money of E2 is not printed before the other reader has passed his gates (PS-1495 8)
    #[arg(long)]
    pub no_e2: bool,
}

/// One lot: side `s` (+1 long), prices x1e8, `entry` what was paid (`raw` = the tape's price), `r` the price of one R.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lot {
    pub s: i64,
    pub entry: i64,
    pub raw: i64,
    pub r: i64,
    pub t_in: i64,
    pub entry_fee: f64,
    /// a market entry that had no print in the millisecond it arrived in
    pub empty_in: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trade {
    pub t_out: i64,
    pub i_out: usize,
    pub exit: i64,
    pub how: &'static str,
    /// R before and after the fees and at the flat cost; `None` while open
    pub r: Option<(f64, f64, f64)>,
    /// +2R / +5R reached before the stop
    pub hit2: bool,
    pub hit5: bool,
    /// the largest moves for and against before the stop, in R
    pub mfe: f64,
    pub mae: f64,
    /// the stop had no print in the millisecond it arrived in
    pub empty_out: bool,
}

/// A market order arriving at `arrive`: the last print of the first millisecond with a print at or after it, the worst price of that millisecond, and whether it is the millisecond of arrival; the last price of the tape
/// without one.
pub fn taker(tape: &Tape, arrive: i64, buy: bool) -> (usize, i64, bool) {
    let from = tape.at_or_after(arrive);
    if from >= tape.len() {
        let last = tape.len().saturating_sub(1);
        return (last, tape.price(last), false);
    }
    let end = tape.at_or_after(tape.time(from) + 1);
    let prices = tape.p.get(from..end).unwrap_or(&[]).iter();
    let worst = if buy { prices.max() } else { prices.min() };
    (
        end - 1,
        worst.copied().unwrap_or(0),
        tape.time(from) == arrive,
    )
}

/// The price a market order pays at the print `price`.
pub fn slipped(price: i64, buy: bool) -> i64 {
    let slip = (price * SLIP_BP + 5_000) / 10_000;
    if buy {
        price + slip
    } else {
        price - slip
    }
}

/// The lot walked from the print `from`: -1R is a touch, +3R a print strictly beyond the resting take.
pub fn walk(tape: &Tape, from: usize, lot: Lot, lat: i64) -> Trade {
    let Lot { s, entry, r, .. } = lot;
    let until = lot.t_in.saturating_add(HOLD_MS);
    // (print, price paid, the tape's price, how, no print at arrival)
    let mut out: Option<(usize, i64, i64, &'static str, bool)> = None;
    let (mut mfe, mut mae, mut last) = (0i64, 0i64, from.saturating_sub(1));
    for k in from..tape.len() {
        let t = tape.time(k);
        if t > until {
            break;
        }
        last = k;
        let u = s * (tape.price(k) - entry);
        mae = mae.min(u);
        if u <= -r {
            if out.is_none() {
                let (m, raw, exact) = taker(tape, t + lat, s < 0);
                out = Some((m, slipped(raw, s < 0), raw, "stop", !exact));
            }
            break;
        }
        mfe = mfe.max(u);
        if out.is_none() && u > 3 * r {
            let take = entry + s * 3 * r;
            out = Some((k, take, take, "take", false));
        }
    }
    let (i_out, exit, raw, how, empty_out) =
        out.unwrap_or((last, tape.price(last), tape.price(last), "open", false));
    let rf = f64_from_i64(r);
    let result = (how != "open").then(|| {
        let gross = f64_from_i64(s * (exit - entry)) / rf;
        let exit_fee = if how == "take" { MAKER } else { TAKER };
        let fee = (lot.entry_fee * f64_from_i64(entry) + exit_fee * f64_from_i64(exit)) / rf;
        let flat = (f64_from_i64(s * (raw - lot.raw)) - FLAT * f64_from_i64(lot.raw)) / rf;
        (gross, gross - fee, flat)
    });
    Trade {
        t_out: tape.time(i_out),
        i_out,
        exit,
        how,
        r: result,
        hit2: mfe >= 2 * r,
        hit5: mfe >= 5 * r,
        mfe: f64_from_i64(mfe) / rf,
        mae: f64_from_i64(mae) / rf,
        empty_out,
    }
}

/// What an entry reads of its event.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    /// the blow's direction
    pub d: i64,
    pub ref_p: i64,
    pub ext: i64,
    /// the time of the print that set the extreme
    pub t_e: i64,
    pub t_new: i64,
    pub tick: f64,
}

/// The first print at the time `t` strictly beyond `price` in the blow's direction.
pub fn print_beyond(tape: &Tape, t: i64, d: i64, price: i64) -> Option<usize> {
    let from = tape.at_or_after(t);
    (from..tape.len())
        .take_while(|&k| tape.time(k) == t)
        .find(|&k| d * (tape.price(k) - price) > 0)
}

/// E0 filled at `t_fill` at `price`.
pub fn e0(tape: &Tape, b: &Blow, t_fill: i64, price: i64, lat: i64) -> Option<(Lot, Trade)> {
    let i = print_beyond(tape, t_fill, b.d, price)?;
    let lot = Lot {
        s: -b.d,
        entry: price,
        raw: price,
        r: ((price - b.ref_p).abs() / 4).max(1),
        t_in: t_fill,
        entry_fee: MAKER,
        empty_in: false,
    };
    Some((lot, walk(tape, i + 1, lot, lat)))
}

/// E3: with the blow at the new extreme.
pub fn e3(tape: &Tape, b: &Blow, lat: i64) -> Option<(Lot, Trade)> {
    if b.t_new == 0 {
        return None;
    }
    let (m, raw, exact) = taker(tape, b.t_new + lat, b.d > 0);
    let lot = Lot {
        s: b.d,
        entry: slipped(raw, b.d > 0),
        raw,
        r: ((b.ext - b.ref_p).abs() / 4).max(1),
        t_in: tape.time(m),
        entry_fee: TAKER,
        empty_in: !exact,
    };
    Some((lot, walk(tape, m + 1, lot, lat)))
}

/// The engine's bounce order from the print `j` on (`blow::flight_fill`, the running extreme starting at that print), against the blow of direction `d`.
pub fn bounce_order(tape: &Tape, d: i64, tick: f64, lat: i64, j: usize) -> Option<BlowOrder> {
    let (&t, &p) = (tape.t.get(j)?, tape.pf.get(j)?);
    let cfg = e0_cfg(MOVE, lat);
    let fv = FillView {
        v: &tape.v,
        bm: &tape.bm,
        cap: 1.0,
        lot_usd: 5.0,
    };
    let armed = |_: i64| true;
    let accept = |k: usize, sd: f64, price: f64| {
        tape.t
            .get(k)
            .is_some_and(|&te| ms_has_match(&fv, &tape.t, &tape.pf, te, sd > 0.0, true, price))
    };
    let wt = WaveTape {
        t: &tape.t,
        p: &tape.pf,
        lat,
        tick,
    };
    let wave = |k: usize, sd: f64| wave_end_on(&wt, &cfg, BARS, k, sd);
    let ctx = BlowCtx {
        armed: &armed,
        accept: &accept,
        wave: &wave,
        bars: cfg.wave_bars(BARS),
        slip: 0.0,
        marks: &[],
        crossed: &|_, _, _| false,
    };
    let order = BlowOrder {
        sd: if d > 0 { -1.0 } else { 1.0 },
        rung: BLOW_RUNG,
        t_blow: t,
        t_bounce: 0,
        t_break: 0,
        t_order: 0,
        t_gone: 0,
        why: Gone::NotSent,
        price: f64::NAN,
        t_ref: 0,
        t_end: 0,
        ref_p: p,
        ext: p,
        max1s: f64::NAN,
        i_fill: usize::MAX,
        parent: usize::MAX,
        taker: false,
        rejected: 0,
        old_ext: false,
        i_blow: j,
        i_ref: j,
        blow_move: f64::NAN,
        way_move: f64::NAN,
        drops: Drops::default(),
    };
    Some(flight_fill(
        &tape.t, &tape.pf, tick, j, j, &cfg, &ctx, None, &mut None, order,
    ))
}

/// The print from `from` to `to` (inclusive) furthest in the direction `d`.
fn furthest(tape: &Tape, from: usize, to: usize, d: i64) -> usize {
    let mut best = from;
    for k in from + 1..=to.min(tape.len().saturating_sub(1)) {
        if d * (tape.price(k) - tape.price(best)) > 0 {
            best = k;
        }
    }
    best
}

/// The lots of E2. The stop of each: the larger of a quarter of the way from the lowest print between the extreme before and the order's own (falls: the highest) and a quarter of the blow, both in percent (PS-1495 3).
pub fn e2(tape: &Tape, b: &Blow, lat: i64) -> Vec<(Lot, Trade)> {
    let mut out = Vec::new();
    if b.t_new == 0 {
        return out;
    }
    let Some(mut j) = print_beyond(tape, b.t_new, b.d, b.ext) else {
        return out;
    };
    // the print of the extreme before the order's
    let mut before = (tape.at_or_after(b.t_e)..j)
        .find(|&k| tape.price(k) == b.ext)
        .unwrap_or(j);
    let blow = f64_from_i64((b.ext - b.ref_p).abs()) / f64_from_i64(b.ref_p);
    for _ in 0..STEPS {
        let Some(o) = bounce_order(tape, b.d, b.tick, lat, j) else {
            break;
        };
        if o.why != Gone::Filled {
            break;
        }
        let price = i64_from_f64((o.price * 1e8).round());
        let top = (j..o.i_fill).find(|&k| tape.price(k) == price).unwrap_or(j);
        let low = tape.price(furthest(tape, before, top, -b.d));
        let way = f64_from_i64(b.d * (price - low)) / f64_from_i64(low);
        let r = i64_from_f64((way.max(blow) / 4.0 * f64_from_i64(price)).round()).max(1);
        let lot = Lot {
            s: -b.d,
            entry: price,
            raw: price,
            r,
            t_in: tape.time(o.i_fill),
            entry_fee: MAKER,
            empty_in: false,
        };
        let trade = walk(tape, o.i_fill + 1, lot, lat);
        before = top;
        // the next extreme: the furthest print while the lot was open
        j = furthest(tape, o.i_fill, trade.i_out.max(o.i_fill), b.d);
        out.push((lot, trade));
        if trade.r.is_none() {
            break;
        }
    }
    out
}

pub const HEADER: &str = "sym\tsd\tt_blow\tkind\tlat\tstep\ts\tt_in\tentry_e8\tr_e8\tt_out\texit_e8\thow\tgross_r\tnet_r\tnet33_r\thit2\thit5\tmfe_r\tmae_r\tempty_ms";

fn line(out: &mut String, key: &str, kind: &str, lat: i64, step: usize, (l, t): &(Lot, Trade)) {
    let r = |k: usize| {
        t.r.map_or(String::new(), |x| {
            format!("{:.6}", [x.0, x.1, x.2].get(k).copied().unwrap_or(f64::NAN))
        })
    };
    out.push_str(&format!(
        "\n{key}\t{kind}\t{lat}\t{step}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{}",
        l.s,
        l.t_in,
        l.entry,
        l.r,
        t.t_out,
        t.exit,
        t.how,
        r(0),
        r(1),
        r(2),
        u8::from(t.hit2),
        u8::from(t.hit5),
        t.mfe,
        t.mae,
        u8::from(l.empty_in) + u8::from(t.empty_out)
    ));
}

fn event_trades(tape: &Tape, r: Row, (only_e0, no_e2): (bool, bool), out: &mut String) {
    let sd = r.i("sd");
    let b = Blow {
        d: -sd,
        ref_p: r.i("ref_e8"),
        ext: r.i("e_e8"),
        t_e: r.i("t_e"),
        t_new: r.i("t_new"),
        tick: f64_from_i64(r.i("step_e8").max(1)) / 1e8,
    };
    let key = format!("{}\t{sd}\t{}", r.str("sym"), r.i("t_blow"));
    for (lat, cols) in LATS.into_iter().zip(["e0", "e0b"]) {
        let t_fill = r.i(&format!("{cols}_t_fill"));
        if t_fill > 0 {
            if let Some(x) = e0(tape, &b, t_fill, r.i(&format!("{cols}_price_e8")), lat) {
                line(out, &key, "E0", lat, 1, &x);
            }
        }
        if only_e0 {
            continue;
        }
        let second = if no_e2 { Vec::new() } else { e2(tape, &b, lat) };
        for (k, x) in second.iter().enumerate() {
            line(out, &key, "E2", lat, k + 1, x);
        }
        if let Some(x) = e3(tape, &b, lat) {
            line(out, &key, "E3", lat, 1, &x);
        }
    }
}

pub fn run(a: &EntryArgs) -> Result<()> {
    let events = tsv::read(&a.events)?;
    events.require(&[
        "sym",
        "sd",
        "t_blow",
        "ref_e8",
        "e_e8",
        "t_e",
        "t_new",
        "step_e8",
        "e0_t_fill",
    ])?;
    let mut by_sym: BTreeMap<&str, Vec<Row>> = BTreeMap::new();
    for r in events.rows() {
        by_sym.entry(r.str("sym")).or_default().push(r);
    }
    let coins: Vec<(&str, Vec<Row>)> = by_sym.into_iter().collect();
    let done = parallel(coins.len(), a.threads, |k| -> Result<String> {
        let mut out = String::new();
        if let Some((sym, rows)) = coins.get(k) {
            let tape = path::read(&a.paths.join(format!("{sym}.bin")))?;
            for &r in rows {
                event_trades(&tape, r, (a.only_e0, a.no_e2), &mut out);
            }
        }
        Ok(out)
    })?;
    let mut text = String::from(HEADER);
    for part in done {
        text.push_str(&part?);
    }
    text.push('\n');
    std::fs::write(&a.out, &text)?;
    let t = tsv::parse(&text);
    let (mut market, mut empty) = (0u64, 0u64);
    for r in t.rows() {
        market += u64::from(r.str("how") == "stop") + u64::from(r.str("kind") == "E3");
        empty += u64::try_from(r.i("empty_ms")).unwrap_or(0);
    }
    println!(
        "trades written {}; market sides {market}, of them with no print in their own millisecond {empty}",
        text.lines().count() - 1
    );
    Ok(())
}
