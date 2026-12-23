//! `explosion events`: the one pass. Coin after coin, the days the minute bars name, their tape with the day before and the day after; every event of the four kinds, its order, its lots and their exits.

use super::days::{bars_of, day_has};
use super::detect::{events, Event, Kind, BIG20, FAST5, MAIN, SLOW};
use super::sim::{
    back, bracket, fade, macd_signal, pullback, result, travel, Depth, Exit, Fill, Placed, HALF,
    HOLD_MS, KILL_MS, THIRD,
};
use crate::wickentry::blowlist::grid_step;
use crate::wickentry::newhighs::event::{Tape, DAY_MS};
use crate::wickentry::newhighs::events::{load, parallel};
use crate::wickentry::newhighs::tsv;
use crate::wickentry::retune::driver::parse_blocks;
use crate::wickfit::bars::{read_minutes_into_span, Minutes};
use crate::wickfit::{DAY0, DM};
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::CoinTape;
use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

#[derive(clap::Args, Debug)]
pub struct EventArgs {
    /// the tick store (`<root>/<SYM>/<SYM>-<day>.tk`)
    #[arg(long)]
    pub root: PathBuf,
    /// the minute bars (`<bars>/<SYM>.m42`)
    #[arg(long)]
    pub bars: PathBuf,
    /// `key:first-day:last-day,...`; no day after the last is opened
    #[arg(long)]
    pub blocks: String,
    /// the blows of 5 % of the new-highs run (`events.tsv`: `sym sd t_blow`)
    #[arg(long)]
    pub blows: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 8)]
    pub threads: usize,
    /// these coins only (a probe)
    #[arg(long, value_delimiter = ',')]
    pub only: Vec<String>,
}

/// The books: the event kind and the depth of its order.
pub const BOOKS: [(Kind, Depth); 7] = [
    (MAIN, HALF),
    (MAIN, THIRD),
    (FAST5, HALF),
    (FAST5, THIRD),
    (BIG20, HALF),
    (BIG20, THIRD),
    (SLOW, HALF),
];
pub const EXITS: [&str; 5] = ["tgt", "r2", "r3", "macd", "half"];

pub const EVENT_HEADER: &str = "book\tdepth\tsym\td\tmonth\tt_origin\tt_ev\torigin\text\tleg_pct\tfilled\tt_fill\trefused\tblow\tjump\tt_last";
pub const LOT_HEADER: &str = "book\tdepth\tsym\td\ts\tmonth\tt_origin\tt_ev\tt_fill\torigin\text_o\tentry\tstop\ttarget\tprint\tleg_pct\tstep_pct\trefused\tblow\tjump\tzero_gross\tzero_win\tmfe\tmae\tunder_min\ttgt_how\ttgt_t\ttgt_price\ttgt_gross\ttgt_net\tr2_how\tr2_t\tr2_price\tr2_gross\tr2_net\tr3_how\tr3_t\tr3_price\tr3_gross\tr3_net\tmacd_how\tmacd_t\tmacd_price\tmacd_gross\tmacd_net\thalf_how\thalf_t\thalf_price\thalf_gross\thalf_net";

/// `(coin, the blow's direction)` -> the times of its blows.
type Blows = HashMap<(String, i64), Vec<i64>>;

fn read_blows(path: &Path) -> Result<Blows> {
    let t = tsv::read(path)?;
    t.require(&["sym", "sd", "t_blow"])?;
    let mut out = Blows::new();
    for r in t.rows() {
        // `sd` is the order's side, against the blow
        out.entry((r.str("sym").to_string(), -r.i("sd")))
            .or_default()
            .push(r.i("t_blow"));
    }
    Ok(out)
}

fn holds_blow(blows: &Blows, sym: &str, d: i64, from: i64, to: i64) -> bool {
    blows
        .get(&(sym.to_string(), d))
        .is_some_and(|v| v.iter().any(|&t| t >= from && t <= to))
}

/// One lot as the tables read it.
pub struct Lot {
    pub s: i64,
    pub fill: Fill,
    pub stop: i64,
    pub target: i64,
}

/// The five exits of a lot and its travel, as the columns of `lots.tsv`.
fn exits(tape: &Tape, lot: &Lot) -> String {
    let (s, f) = (lot.s, lot.fill);
    let entry = f.price;
    let risk = (s * (entry - lot.stop)).max(1);
    let at = (f.i, f.t);
    let time = (f.t + HOLD_MS, "time");
    let tgt = bracket(tape, at, s, lot.stop, Some(lot.target), time);
    let two = bracket(tape, at, s, lot.stop, Some(entry + s * 2 * risk), time);
    let three = bracket(tape, at, s, lot.stop, Some(entry + s * 3 * risk), time);
    let signal = macd_signal(tape, s, f.t, f.t + HOLD_MS);
    let macd = bracket(
        tape,
        at,
        s,
        lot.stop,
        None,
        signal.map_or(time, |x| (x, "macd")),
    );
    let tight = entry - s * (risk / 2).max(1);
    let half = bracket(tape, at, s, tight, Some(lot.target), time);
    let (mfe, mae, under) = travel(tape, s, entry, risk, f.i, tgt.i);
    let zero_gross = f64_from_i64(s * (f.print - entry)) / f64_from_i64(risk);
    let width = (s * (lot.target - lot.stop)).max(1);
    let zero_win = (f64_from_i64(s * (f.print - lot.stop)) / f64_from_i64(width)).clamp(0.0, 1.0);
    let mut out = format!("{zero_gross:.6}\t{zero_win:.6}\t{mfe:.4}\t{mae:.4}\t{under:.3}");
    let each = [
        (&tgt, risk),
        (&two, risk),
        (&three, risk),
        (&macd, risk),
        (&half, (risk / 2).max(1)),
    ];
    for (x, r) in each {
        let x: &Exit = x;
        let (gross, net) = result(s, entry, r, x);
        let _ = write!(
            out,
            "\t{}\t{}\t{}\t{gross:.6}\t{net:.6}",
            x.how, x.t, x.price
        );
    }
    out
}

/// What one coin gives.
#[derive(Default)]
struct Coin {
    events: String,
    lots: String,
    days: usize,
}

struct Head<'a> {
    book: &'a str,
    depth: &'a str,
    sym: &'a str,
    month: &'a str,
    step_pct: f64,
}

fn lot_row(out: &mut String, h: &Head, tape: &Tape, ev: &Event, lot: &Lot, placed: (u32, bool)) {
    let f = lot.fill;
    let risk = (lot.s * (f.price - lot.stop)).max(1);
    let leg = f64_from_i64(ev.d * (f.ext - ev.origin)) / f64_from_i64(ev.origin) * 100.0;
    let jump = f64_from_i64(lot.s * (f.price - f.print)) / f64_from_i64(risk);
    let _ = writeln!(
        out,
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{leg:.4}\t{:.5}\t{}\t{}\t{jump:.4}\t{}",
        h.book,
        h.depth,
        h.sym,
        ev.d,
        lot.s,
        h.month,
        ev.t_origin,
        ev.t,
        f.t,
        ev.origin,
        f.ext,
        f.price,
        lot.stop,
        lot.target,
        f.print,
        h.step_pct,
        placed.0,
        u8::from(placed.1),
        exits(tape, lot),
    );
}

fn one_event(
    out: &mut Coin,
    h: &Head,
    (tape, step): (&Tape, i64),
    blows: &Blows,
    (ev, depth): (&Event, Depth),
    main: bool,
) {
    let Placed {
        fill,
        refused,
        ext,
        t_ext,
    } = pullback(tape, ev, depth, step);
    let end = fill.map_or(t_ext + KILL_MS, |f| f.t);
    let blow = holds_blow(blows, h.sym, ev.d, ev.t_origin - 1_000, end);
    let leg = f64_from_i64(ev.d * (ext - ev.origin)) / f64_from_i64(ev.origin) * 100.0;
    let lot = fill.map(|f| Lot {
        s: ev.d,
        fill: f,
        stop: back(ev.origin, f.ext, depth.stop, step),
        target: f.ext,
    });
    let jump = lot.as_ref().map_or(String::new(), |l| {
        let risk = f64_from_i64((l.s * (l.fill.price - l.stop)).max(1));
        format!(
            "{:.4}",
            f64_from_i64(l.s * (l.fill.price - l.fill.print)) / risk
        )
    });
    let _ = writeln!(
        out.events,
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{ext}\t{leg:.4}\t{}\t{}\t{refused}\t{}\t{jump}\t{t_ext}",
        h.book,
        h.depth,
        h.sym,
        ev.d,
        h.month,
        ev.t_origin,
        ev.t,
        ev.origin,
        u8::from(fill.is_some()),
        fill.map_or(0, |f| f.t),
        u8::from(blow),
    );
    let Some(lot) = lot else {
        return;
    };
    lot_row(&mut out.lots, h, tape, ev, &lot, (refused, blow));
    if !main {
        return;
    }
    // the fade: at the along fill, a limit at the running extreme, the stop a third of the leg beyond it
    let f = lot.fill;
    let (mut top, mut t_top) = (f.ext, f.t_ext);
    for k in ev.i..=f.i {
        if ev.d * (tape.price(k) - top) > 0 {
            (top, t_top) = (tape.price(k), tape.time(k));
        }
    }
    if let Some(x) = fade(tape, f.i, f.t, ev.d, top, t_top) {
        let other = Lot {
            s: -ev.d,
            fill: x,
            stop: top + (top - ev.origin) / 3,
            target: back(ev.origin, top, HALF.entry, step),
        };
        let h = Head { book: "fade", ..*h };
        lot_row(&mut out.lots, &h, tape, ev, &other, (0, blow));
    }
}

fn coin(a: &EventArgs, blows: &Blows, sym: &str, (lo, hi): (i64, i64)) -> Result<Coin> {
    let mut out = Coin::default();
    let mut minutes = Minutes::with_len(usize::try_from(hi - DAY0 + 2).unwrap_or(0) * DM);
    if !read_minutes_into_span(&a.bars.join(format!("{sym}.m42")), &mut minutes, hi)? {
        return Ok(out);
    }
    // day -> the kinds whose bars name it
    let mut days: BTreeMap<i64, Vec<&str>> = BTreeMap::new();
    for kind in [MAIN, FAST5, BIG20, SLOW] {
        for d in lo..=hi {
            if day_has(&minutes, d, bars_of(kind), kind.x) {
                days.entry(d).or_default().push(kind.name);
            }
        }
    }
    if days.is_empty() {
        return Ok(out);
    }
    let mut tape = CoinTape::with_last_day(&a.root, sym, hi);
    for (d, names) in days {
        let mut around = vec![d - 1, d];
        if d < hi {
            around.push(d + 1);
        }
        let (win, spans) = load(&mut tape, &around);
        let Some(&(_, i0, i1)) = spans.iter().find(|s| s.0 == d) else {
            continue;
        };
        out.days += 1;
        let step = grid_step(win.p.get(i0..i1).unwrap_or(&[])).max(1);
        let month = crate::breakout::xgrid::xcols::date_of_day(d);
        let month = month.get(..7).unwrap_or_default();
        let price = win.price(i0).max(1);
        let step_pct = f64_from_i64(step) / f64_from_i64(price) * 100.0;
        for kind in [MAIN, FAST5, BIG20, SLOW] {
            if !names.contains(&kind.name) {
                continue;
            }
            for dir in [1i64, -1] {
                for ev in events(&win, kind, dir) {
                    if ev.t.div_euclid(DAY_MS) != d {
                        continue;
                    }
                    for (k, depth) in BOOKS.iter().filter(|b| b.0 == kind) {
                        let h = Head {
                            book: k.name,
                            depth: depth.name,
                            sym,
                            month,
                            step_pct,
                        };
                        let main = *k == MAIN && *depth == HALF;
                        one_event(&mut out, &h, (&win, step), blows, (&ev, *depth), main);
                    }
                }
            }
        }
    }
    Ok(out)
}

pub fn run(a: &EventArgs) -> Result<()> {
    let started = std::time::Instant::now();
    let blocks = parse_blocks(&a.blocks)?;
    let (Some(first), Some(last)) = (blocks.first(), blocks.last()) else {
        bail!("no blocks");
    };
    let span = (first.lo, last.hi - 1);
    let blows = read_blows(&a.blows)?;
    let mut coins: Vec<String> = Vec::new();
    for e in std::fs::read_dir(&a.root).with_context(|| a.root.display().to_string())? {
        let name = e?.file_name().to_string_lossy().into_owned();
        if name != "LYNUSDT" && (a.only.is_empty() || a.only.contains(&name)) {
            coins.push(name);
        }
    }
    coins.sort();
    std::fs::create_dir_all(&a.out)?;
    let done = parallel(coins.len(), a.threads, |k| {
        coins
            .get(k)
            .map_or_else(|| Ok(Coin::default()), |s| coin(a, &blows, s, span))
    })?;
    let (mut ev, mut lots, mut days) = (format!("{EVENT_HEADER}\n"), format!("{LOT_HEADER}\n"), 0);
    for c in done {
        let c = c?;
        ev.push_str(&c.events);
        lots.push_str(&c.lots);
        days += c.days;
    }
    std::fs::write(a.out.join("events.tsv"), &ev)?;
    std::fs::write(a.out.join("lots.tsv"), &lots)?;
    println!(
        "coins {}, coin-days opened {days}, events rows {}, lot rows {}; wall {:.0} s",
        coins.len(),
        ev.lines().count() - 1,
        lots.lines().count() - 1,
        started.elapsed().as_secs_f64()
    );
    Ok(())
}
