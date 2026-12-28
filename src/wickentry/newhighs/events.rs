//! `new-highs events`: the one pass over the tick store. The blows are the engine's own (`blow_fills`, which reads `ref_print`, `short_of`, `take_quiet`): the object = 5 % and more within 1 s with the engine's quiet minute, the same
//! rows as the cell 61 of the pass over every coin (PS-1494 1); the list of 2.5 % is written beside it for «why 5» a - c. E = the extreme at which the engine's order rests (4 ms after the 2 % bounce, a rejected one sent
//! again); the new extreme = the print that fills it (PS-1494 3).

use super::entries;
use super::event::{self, before, Minutes, Tape, DAY_MS, WAIT_MS};
use super::liq::{self, Liqs};
use super::path;
use super::repro;
use super::tsv::{self, opt};
use crate::wickentry::blow::{
    blow_fills, ref_print, short_of, BlowCfg, BlowCtx, BlowFill, BlowOrder, Gone,
};
use crate::wickentry::blowlist::grid_step;
use crate::wickentry::engine::{wave_end_on, WaveTape};
use crate::wickentry::fillcap::{ms_has_match, FillView};
use crate::wickentry::retune::driver::parse_blocks;
use crate::wickwalk::num::{f64_from_i64, i64_from_f64};
use crate::wickwalk::tape::CoinTape;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// The blow of the object (and of the engine's cell), a fraction.
pub const ENGINE_MOVE: f64 = 0.05;
/// The blow of the list: «why 5» a - c, and what `wave` counts.
pub const MOVE: f64 = 0.025;
/// `wave`: a new burst after this much time without a print of the move, ms (PS-1495 9).
pub const BURST_MS: i64 = 1_000;
pub const WIN_MS: i64 = 1_000;
/// The exit's bars of the cell (`mo` / `mw`): the wave the order lives by is read over them.
pub const BARS: (i64, i64) = (125, 250);
/// The order of today's cell in the book: `bf` 4 ms, 2 ms beside.
pub const LATS: [i64; 2] = [4, 2];
/// The path of an event: from this long before `t0` (the wave's warm-up) to this long after the blow (2 h of a lot and the steps before it).
pub const PATH_PRE_MS: i64 = 1_200_000;
pub const PATH_AFTER_MS: i64 = 9_000_000;

pub fn e0_cfg(x: f64, lat: i64) -> BlowCfg {
    BlowCfg {
        x,
        win_ms: WIN_MS,
        bounce: 0.02,
        // post-only and not taken back in flight; a rejected one is sent again (PS-1494 3, the cell 401 of the line)
        bx: 2,
        flight_ms: lat,
        wave: Some(BlowCfg::WAVE),
        alone: true,
        ..BlowCfg::OFF
    }
}

#[derive(clap::Args, Debug)]
pub struct EventArgs {
    /// the tick store (`<root>/<SYM>/<SYM>-<day>.tk`)
    #[arg(long)]
    pub root: PathBuf,
    /// the list of blows of `blow-list`: it says which coin-days are read
    #[arg(long)]
    pub blows: PathBuf,
    /// `key:first-day:last-day,...`; no day after the last is opened
    #[arg(long)]
    pub blocks: String,
    /// the liquidation files (`<YYYY-MM-DD_HH>.parquet`)
    #[arg(long)]
    pub liq: PathBuf,
    /// the context of the engine's cell (`<dir>/<block>/windows.tsv`): its coins are «on the list»
    #[arg(long)]
    pub engine_ctx: PathBuf,
    /// the engine's `blow-orders.tsv` over every coin: its rows of `--object-cell` with a move of 5 % or more are the object
    #[arg(long)]
    pub object: PathBuf,
    #[arg(long, default_value_t = 61)]
    pub object_cell: u32,
    /// the entries of the site book (`coin sd t m1 h1`), for the gates
    #[arg(long)]
    pub site: PathBuf,
    /// the engine's `blow-orders.tsv` of the cell E0 is checked against (grid 0)
    #[arg(long)]
    pub engine_orders: PathBuf,
    #[arg(long, default_value_t = 401)]
    pub engine_cell: u32,
    #[arg(long)]
    pub out: PathBuf,
    /// where the paths go (default `<out>/paths`)
    #[arg(long)]
    pub paths: Option<PathBuf>,
    #[arg(long, default_value_t = 8)]
    pub threads: usize,
}

/// One order of the engine's rule (prices x1e8, `max1s` in %).
#[derive(Clone, Copy, Debug)]
pub struct Order {
    pub why: Gone,
    pub t_order: i64,
    pub price: i64,
    pub t_fill: i64,
    pub t_bounce: i64,
    pub t_gone: i64,
    pub ext: i64,
    pub max1s: f64,
}

impl Order {
    fn of(o: &BlowOrder, tape: &Tape) -> Order {
        let e8 = |x: f64| i64_from_f64((x * 1e8).round());
        Order {
            why: o.why,
            t_order: o.t_order,
            price: e8(o.price),
            t_fill: if o.why == Gone::Filled {
                tape.time(o.i_fill)
            } else {
                0
            },
            t_bounce: o.t_bounce,
            t_gone: o.t_gone,
            ext: e8(o.ext),
            max1s: o.max1s * 100.0,
        }
    }
}

/// The engine's orders over the prints `i0..i1` of `tape` at the threshold `x` and the flight `lat`, by `(order side, t_blow)`.
pub fn e0_orders(
    tape: &Tape,
    (i0, i1): (usize, usize),
    tick: f64,
    (x, lat): (f64, i64),
    last: &mut [Option<i64>; 2],
) -> BTreeMap<(i8, i64), Order> {
    let cfg = e0_cfg(x, lat);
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
    let mut fills: [Vec<BlowFill>; 2] = [Vec::new(), Vec::new()];
    let mut log = Vec::new();
    blow_fills(
        &tape.t, &tape.pf, tick, i0, i1, &cfg, &ctx, last, &mut fills, &mut log,
    );
    log.iter()
        .map(|o| {
            let sd: i8 = if o.sd > 0.0 { 1 } else { -1 };
            ((sd, o.t_blow), Order::of(o, tape))
        })
        .collect()
}

/// The bursts of the prints `i0..i1`: `(time of the first print, order side)`. A print of a move of `x` within 1 s (the engine's `ref_print`, `short_of`) starts a burst when none such came for `quiet_ms`; no quiet minute (PS-1495 9).
pub fn detect(tape: &Tape, (i0, i1): (usize, usize), (x, quiet_ms): (f64, i64)) -> Vec<(i64, i8)> {
    let mut out = Vec::new();
    for sd in [1i8, -1] {
        let mut j = 0usize;
        let mut last: Option<i64> = None;
        for i in i0..i1.min(tape.len()) {
            let Some(jr) = ref_print(&tape.t, i, WIN_MS, &mut j) else {
                continue;
            };
            let (Some(&ti), Some(&pi), Some(&pj)) =
                (tape.t.get(i), tape.pf.get(i), tape.pf.get(jr))
            else {
                continue;
            };
            if short_of(f64::from(sd), pi, pj, x) {
                continue;
            }
            if last.is_none_or(|l| ti - l > quiet_ms) {
                out.push((ti, sd));
            }
            last = Some(ti);
        }
    }
    out.sort_unstable();
    out
}

/// The bursts of the blow's side in the minute before the causal end of a blow at `t_blow`.
pub fn wave(bursts: &[(i64, i8)], sd: i8, t_blow: i64) -> usize {
    let end = t_blow - WIN_MS;
    bursts
        .iter()
        .filter(|b| b.1 == sd && b.0 >= end - 60_000 && b.0 <= end)
        .count()
}

/// One row of `events.tsv` / `wide.tsv` and what the gates and the reproduction read of it.
pub struct Event {
    pub sym: String,
    pub sd: i8,
    pub t_blow: i64,
    pub m1: Option<f64>,
    pub h1: Option<f64>,
    pub wave: usize,
    pub on_list: bool,
    pub liq_cov: bool,
    pub new: bool,
    pub late_new: bool,
    pub e0: Order,
    /// the first order of E2 (the order of `wx=2`), when it was sent: a row of `e2-first-step.tsv`
    pub e2: Option<String>,
    /// a site entry matched to it
    pub site: bool,
    pub row: String,
}

pub const HEADER: &str = "sym\tsd\tmonth\ton_list\tt_ref\tt_blow\tref_e8\te_e8\tt_e\tsize_pct\tmax1s_pct\tt_bounce\tlow_e8\tt_new\tlate_new\tstep_e8\twave\twave5\tm1\th1\th4\td1\tbeyond1h\tbeyond4h\tbeyond24h\tdist_1s\tdist_60s\tdist_hour_near\tdist_hour_far\tdist_open\tdist_24h\tnoise_pct\tblow_usd\tmed_sec_usd\tround_dist\tround_moved\tcoarse\tliq_cov\tliq1m_usd\tliq_in_n\tliq_in_usd\tliq_plc_n\tgiveback30\te0_why\te0_t_order\te0_price_e8\te0_t_fill\te0b_why\te0b_t_order\te0b_price_e8\te0b_t_fill\tsite";

struct Ctx<'a> {
    root: &'a Path,
    liqs: &'a Liqs,
    on_list: &'a BTreeSet<String>,
    /// the blows of the object: `(coin, order side, t_blow)`
    object: &'a BTreeSet<(String, i8, i64)>,
    lo: i64,
    hi: i64,
}

/// The days `days` of a coin, one after the other; a day that is missing or unreadable adds nothing.
pub fn load(tape: &mut CoinTape, days: &[i64]) -> (Tape, Vec<(i64, usize, usize)>) {
    let mut out = Tape::default();
    let mut spans = Vec::new();
    for &d in days {
        let (sl, v, bm) = tape.slice_usd_bm(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS);
        if !sl.ok {
            continue;
        }
        let start = out.t.len();
        out.pf.extend(sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8));
        out.t.extend(sl.t);
        out.p.extend(sl.pe8);
        out.v.extend(v);
        out.bm.extend(bm);
        spans.push((d, start, out.t.len()));
    }
    (out, spans)
}

/// The detection days of a coin from the times of its rows in the list: the day of each, and the next one for a row in the last 2 minutes.
fn days_of(times: &[i64], lo: i64, hi: i64) -> BTreeMap<i64, bool> {
    // day -> the next day is read too (a path crosses midnight)
    let mut days: BTreeMap<i64, bool> = BTreeMap::new();
    for &t in times {
        let d = t.div_euclid(DAY_MS);
        if d < lo || d > hi {
            continue;
        }
        let next = t + PATH_AFTER_MS >= (d + 1) * DAY_MS;
        *days.entry(d).or_insert(false) |= next;
        if t + 120_000 >= (d + 1) * DAY_MS && d < hi {
            days.entry(d + 1).or_insert(false);
        }
    }
    days
}

/// What one coin gives.
#[derive(Default)]
struct Coin {
    events: Vec<Event>,
    wide: Vec<Event>,
    /// the engine's orders at 5 % (flight 4 ms), for the reproduction
    mine: Vec<repro::Mine>,
}

fn coin(ctx: &Ctx, sym: &str, times: &[i64]) -> (Coin, path::Writer) {
    let mut out = Coin::default();
    let mut writer = path::Writer::default();
    let mut tape = CoinTape::with_last_day(ctx.root, sym, ctx.hi);
    // the quiet times of the engine's four passes
    let mut quiet = [[None; 2]; 4];
    for (d, next) in days_of(times, ctx.lo, ctx.hi) {
        let mut days = vec![d - 1, d];
        if next && d < ctx.hi {
            days.push(d + 1);
        }
        let (win, spans) = load(&mut tape, &days);
        let Some(&(_, i0, i1)) = spans.iter().find(|s| s.0 == d) else {
            continue;
        };
        let step = grid_step(win.p.get(i0..i1).unwrap_or(&[]));
        let tick = f64_from_i64(step.max(1)) / 1e8;
        let [q5, q5b, qw, qwb] = &mut quiet;
        let five = [
            e0_orders(&win, (i0, i1), tick, (ENGINE_MOVE, LATS[0]), q5),
            e0_orders(&win, (i0, i1), tick, (ENGINE_MOVE, LATS[1]), q5b),
        ];
        let wide = [
            e0_orders(&win, (i0, i1), tick, (MOVE, LATS[0]), qw),
            e0_orders(&win, (i0, i1), tick, (MOVE, LATS[1]), qwb),
        ];
        if five[0].is_empty() && wide[0].is_empty() {
            continue;
        }
        let from = win.at_or_after(d * DAY_MS - 120_000);
        let bursts = [
            detect(&win, (from, i1), (MOVE, BURST_MS)),
            detect(&win, (from, i1), (ENGINE_MOVE, BURST_MS)),
        ];
        let minutes = Minutes::build(&win);
        for (&(sd, t_blow), o) in &five[0] {
            out.mine.push(repro::Mine {
                sym: sym.to_string(),
                sd,
                t_blow,
                t_order: o.t_order,
                why: o.why.word(),
            });
        }
        for (set, orders) in [(&mut out.events, &five), (&mut out.wide, &wide)] {
            for (&(sd, t_blow), &o) in &orders[0] {
                let o2 = orders[1].get(&(sd, t_blow)).copied().unwrap_or(Order {
                    why: Gone::NotSent,
                    t_order: 0,
                    t_fill: 0,
                    ..o
                });
                let Some(ev) = event_row(
                    ctx,
                    &win,
                    &minutes,
                    &bursts,
                    (sym, sd, step),
                    t_blow,
                    [o, o2],
                ) else {
                    continue;
                };
                writer.take(&win, t_blow - PATH_PRE_MS, t_blow + PATH_AFTER_MS);
                set.push(ev);
            }
        }
    }
    let object = ctx.object;
    out.events
        .retain(|e| object.contains(&(e.sym.clone(), e.sd, e.t_blow)));
    (out, writer)
}

fn event_row(
    ctx: &Ctx,
    win: &Tape,
    minutes: &Minutes,
    bursts: &[Vec<(i64, i8)>; 2],
    (sym, sd, step): (&str, i8, i64),
    t_blow: i64,
    e0: [Order; 2],
) -> Option<Event> {
    // the blow's own direction is against the order's side
    let d = -i64::from(sd);
    let o = e0[0];
    let end = t_blow - WIN_MS;
    let jr = win.t.partition_point(|&x| x <= end).checked_sub(1)?;
    let (t_ref, ref_p) = (win.time(jr), win.price(jr));
    let e = o.ext;
    let till = win.at_or_after(o.t_bounce.max(o.t_gone).max(t_blow) + 1);
    let i_e = (jr..till).find(|&k| win.price(k) == e).unwrap_or(jr);
    let t_e = win.time(i_e);
    let b = before(win, minutes, jr, end, d);
    let size = (e - ref_p).abs();
    let size_pct = f64_from_i64(size) / f64_from_i64(ref_p) * 100.0;
    let dist = |x: Option<i64>| x.map(|q| f64_from_i64((e - q).abs()) / f64_from_i64(q) * 100.0);
    let beyond = |k: usize| {
        b.earlier
            .get(k)
            .copied()
            .flatten()
            .map(|q| u8::from(d * (e - q) > 0))
    };
    let blow_usd: f64 = win
        .v
        .get(jr + 1..=i_e.max(jr + 1))
        .map_or(0.0, |v| v.iter().sum());
    // the new extreme is the print that fills E0; one after the order's life and within 2 minutes of the bounce is counted apart
    let new_t = o.t_fill;
    let beyond_e = |from: i64, to: i64| {
        (win.at_or_after(from)..win.at_or_after(to + 1)).find(|&k| d * (win.price(k) - e) > 0)
    };
    let late =
        new_t == 0 && o.t_order > 0 && beyond_e(o.t_gone + 1, o.t_bounce + WAIT_MS).is_some();
    let low = (o.t_bounce > 0).then(|| {
        let to = if new_t > 0 {
            new_t
        } else {
            o.t_bounce + WAIT_MS
        };
        let mut low = e;
        for k in win.at_or_after(o.t_bounce)..win.at_or_after(to + 1) {
            let p = win.price(k);
            if new_t > 0 && d * (p - e) > 0 {
                break;
            }
            if d * (low - p) > 0 {
                low = p;
            }
        }
        low
    });
    let (round, spacing) = event::round_dist(e);
    let (moved, _) = event::round_dist(e + spacing * 37 / 100);
    let liq = ctx.liqs.around(sym, d > 0, end, t_e.max(end));
    // the share of the blow given back within 30 s of the extreme
    let back = win
        .p
        .get(i_e..win.at_or_after(t_e + 30_001))
        .unwrap_or(&[])
        .iter()
        .map(|&p| d * (e - p))
        .max()
        .unwrap_or(0);
    let giveback = (size > 0).then(|| f64_from_i64(back) / f64_from_i64(size));
    let month = crate::breakout::xgrid::xcols::date_of_day(t_blow.div_euclid(DAY_MS));
    let month = month.get(..7).unwrap_or_default();
    let on_list = ctx.on_list.contains(sym);
    let waves = [wave(&bursts[0], sd, t_blow), wave(&bursts[1], sd, t_blow)];
    let [m1, h1, h4, d1] = b.moves;
    let mut cells: Vec<String> = vec![
        sym.to_string(),
        sd.to_string(),
        month.to_string(),
        u8::from(on_list).to_string(),
        t_ref.to_string(),
        t_blow.to_string(),
        ref_p.to_string(),
        e.to_string(),
        t_e.to_string(),
        size_pct.to_string(),
        o.max1s.to_string(),
        o.t_bounce.to_string(),
        opt(low),
        new_t.to_string(),
        u8::from(late).to_string(),
        step.to_string(),
        waves[0].to_string(),
        waves[1].to_string(),
        opt(m1),
        opt(h1),
        opt(h4),
        opt(d1),
        opt(beyond(0)),
        opt(beyond(1)),
        opt(beyond(2)),
        opt(dist(b.p1s)),
        opt(dist(b.p60s)),
        opt(dist(b.earlier[0])),
        opt(dist(b.far_1h)),
        opt(dist(b.day_open)),
        opt(dist(b.p24h)),
        opt(b.noise),
        blow_usd.to_string(),
        b.med_sec_usd.to_string(),
        round.to_string(),
        moved.to_string(),
        u8::from(step * 10 > spacing).to_string(),
        u8::from(liq.is_some()).to_string(),
        opt(liq.map(|x| x.usd_1m)),
        opt(liq.map(|x| x.n_in)),
        opt(liq.map(|x| x.usd_in)),
        opt(liq.map(|x| x.n_placebo)),
        opt(giveback),
    ];
    for o in e0 {
        cells.extend([
            o.why.word().to_string(),
            o.t_order.to_string(),
            o.price.to_string(),
            o.t_fill.to_string(),
        ]);
    }
    let e2 = (new_t > 0)
        .then(|| entries::print_beyond(win, new_t, d, e))
        .flatten()
        .and_then(|j| {
            let tick = f64_from_i64(step.max(1)) / 1e8;
            entries::bounce_order(win, d, tick, LATS[0], j)
        })
        .filter(|x| x.t_order > 0)
        .map(|x| {
            let second = i64_from_f64((x.ext * 1e8).round());
            let filled = (x.why == Gone::Filled).then(|| win.time(x.i_fill));
            format!(
                "{sym}\t{sd}\t{}\t{}\t{}\t{e}\t{second}\t{}",
                x.t_bounce,
                x.t_order,
                i64_from_f64((x.price * 1e8).round()),
                opt(filled)
            )
        });
    Some(Event {
        e2,
        sym: sym.to_string(),
        sd,
        t_blow,
        m1,
        h1,
        wave: waves[0],
        on_list,
        liq_cov: liq.is_some(),
        new: new_t > 0,
        late_new: late,
        e0: o,
        site: false,
        row: cells.join("\t"),
    })
}

/// The coins of the engine's context.
fn listed(ctx: &Path, keys: &[String]) -> Result<BTreeSet<String>> {
    let mut set = BTreeSet::new();
    for key in keys {
        let t = tsv::read(&ctx.join(key).join("windows.tsv"))?;
        t.require(&["sym"])?;
        set.extend(t.rows().map(|r| r.str("sym").to_string()));
    }
    set.remove("LYNUSDT");
    Ok(set)
}

/// `f` over `n` jobs on `threads` threads, the results in job order.
pub fn parallel<T: Send>(
    n: usize,
    threads: usize,
    f: impl Fn(usize) -> T + Sync,
) -> Result<Vec<T>> {
    let next = AtomicUsize::new(0);
    let done: Mutex<BTreeMap<usize, T>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                if k >= n {
                    break;
                }
                let r = f(k);
                if let Ok(mut m) = done.lock() {
                    m.insert(k, r);
                }
            });
        }
    });
    let done = done.into_inner().map_err(|_| anyhow!("a job panicked"))?;
    if done.len() != n {
        bail!("{} jobs of {n} came back", done.len());
    }
    Ok(done.into_values().collect())
}

/// `(coin, order side, t_blow)` of the rows of `cell` on grid 0 with a move of 5 % or more.
fn object_of(path: &Path, cell: u32) -> Result<BTreeSet<(String, i8, i64)>> {
    let t = tsv::read(path)?;
    t.require(&["cell", "phase", "coin", "sd", "t_blow_ms", "max1s_pct"])?;
    Ok(t.rows()
        .filter(|r| {
            r.i("cell") == i64::from(cell)
                && r.i("phase") == 0
                && r.f("max1s_pct").is_some_and(|x| x >= ENGINE_MOVE * 100.0)
        })
        .map(|r| {
            (
                r.str("coin").to_string(),
                i8::try_from(r.i("sd")).unwrap_or(0),
                r.i("t_blow_ms"),
            )
        })
        .collect())
}

fn write_set(path: &Path, events: &mut [Event]) -> Result<()> {
    events.sort_by(|x, y| (&x.sym, x.t_blow, x.sd).cmp(&(&y.sym, y.t_blow, y.sd)));
    let mut text = String::from(HEADER);
    for e in events.iter() {
        text.push('\n');
        text.push_str(&e.row);
        text.push_str(if e.site { "\t1" } else { "\t0" });
    }
    text.push('\n');
    std::fs::write(path, text).with_context(|| path.display().to_string())
}

/// The gates of PS-1494 1 and 2 on the entries of the site book: found in the object by coin and side within a minute before the entry, and the class by the same borders.
fn site_gate(path: &Path, events: &mut [Event], out: &Path) -> Result<()> {
    let t = tsv::read(path)?;
    t.require(&["coin", "sd", "t", "m1", "h1"])?;
    let mut by: HashMap<(String, i8), Vec<usize>> = HashMap::new();
    for (k, e) in events.iter().enumerate() {
        by.entry((e.sym.clone(), e.sd)).or_default().push(k);
    }
    let (mut all, mut found, mut same) = (0u32, 0u32, 0u32);
    let mut missing = String::from("coin\tsd\tt\tm1\th1\n");
    let mut differ = String::from("coin\tsd\tt\tt_blow\tlook_m1\tlook_h1\tmy_m1\tmy_h1\n");
    for r in t.rows() {
        all += 1;
        let (coin, sd, at) = (
            r.str("coin"),
            i8::try_from(r.i("sd")).unwrap_or(0),
            r.i("t"),
        );
        let hit = by.get(&(coin.to_string(), sd)).and_then(|v| {
            v.iter()
                .copied()
                .filter(|&k| {
                    events
                        .get(k)
                        .is_some_and(|e| e.t_blow <= at && at - e.t_blow <= 60_000)
                })
                .max_by_key(|&k| events.get(k).map_or(0, |e| e.t_blow))
        });
        let Some(e) = hit.and_then(|k| events.get_mut(k)) else {
            missing.push_str(&format!(
                "{coin}\t{sd}\t{at}\t{}\t{}\n",
                r.str("m1"),
                r.str("h1")
            ));
            continue;
        };
        found += 1;
        e.site = true;
        let look = super::tables::class_of(r.f("m1"), r.f("h1"), 3.0, 15.0);
        if look == super::tables::class_of(e.m1, e.h1, 3.0, 15.0) {
            same += 1;
        } else {
            differ.push_str(&format!(
                "{coin}\t{sd}\t{at}\t{}\t{}\t{}\t{}\t{}\n",
                e.t_blow,
                r.str("m1"),
                r.str("h1"),
                opt(e.m1),
                opt(e.h1)
            ));
        }
    }
    let line = format!(
        "site entries {all}, in the object {found} ({:.1} %), same class {same} of them ({:.1} %)",
        100.0 * f64::from(found) / f64::from(all.max(1)),
        100.0 * f64::from(same) / f64::from(found.max(1))
    );
    println!("{line}");
    std::fs::write(out.join("site-gate.txt"), format!("{line}\n"))?;
    std::fs::write(out.join("site-missing.tsv"), missing)?;
    std::fs::write(out.join("site-class-differs.tsv"), differ)?;
    Ok(())
}

pub fn run(a: &EventArgs) -> Result<()> {
    let started = std::time::Instant::now();
    let blocks = parse_blocks(&a.blocks)?;
    let (Some(first), Some(last)) = (blocks.first(), blocks.last()) else {
        bail!("no blocks");
    };
    let (lo, hi) = (first.lo, last.hi - 1);
    let list = tsv::read(&a.blows)?;
    list.require(&["sym", "t_blow_ms"])?;
    let mut by_sym: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for r in list.rows() {
        by_sym
            .entry(r.str("sym").to_string())
            .or_default()
            .push(r.i("t_blow_ms"));
    }
    by_sym.remove("LYNUSDT");
    let coins: Vec<(String, Vec<i64>)> = by_sym.into_iter().collect();
    let keys: Vec<String> = blocks.iter().map(|b| b.key.clone()).collect();
    let on_list = listed(&a.engine_ctx, &keys)?;
    let object = object_of(&a.object, a.object_cell)?;
    let liqs = liq::load(&a.liq, lo - 1, hi)?;
    println!(
        "coins with a blow in the list {}, on the engine's list {}, rows of the object {}; liquidation hours {} of {}",
        coins.len(),
        on_list.len(),
        object.len(),
        liqs.hours.len(),
        (hi - lo + 2) * 24
    );
    let ctx = Ctx {
        root: &a.root,
        liqs: &liqs,
        on_list: &on_list,
        object: &object,
        lo,
        hi,
    };
    let paths = a.paths.clone().unwrap_or_else(|| a.out.join("paths"));
    std::fs::create_dir_all(&paths).with_context(|| paths.display().to_string())?;
    std::fs::create_dir_all(&a.out)?;
    let done = parallel(coins.len(), a.threads, |k| {
        let Some((sym, times)) = coins.get(k) else {
            return Ok((Coin::default(), 0));
        };
        let (got, writer) = coin(&ctx, sym, times);
        let bytes = if got.events.is_empty() && got.wide.is_empty() {
            0
        } else {
            writer.write(&paths.join(format!("{sym}.bin")))?
        };
        anyhow::Ok((got, bytes))
    })?;
    let (mut events, mut wide, mut mine, mut bytes) = (Vec::new(), Vec::new(), Vec::new(), 0u64);
    for r in done {
        let (c, b) = r?;
        events.extend(c.events);
        wide.extend(c.wide);
        mine.extend(c.mine);
        bytes += b;
    }
    println!(
        "object: {} events of {} rows of the engine's; the list of 2.5 %: {}; paths {} MB; wall {:.0} s",
        events.len(),
        object.len(),
        wide.len(),
        bytes / 1_000_000,
        started.elapsed().as_secs_f64()
    );
    site_gate(&a.site, &mut events, &a.out)?;
    repro::run(
        &a.engine_orders,
        a.engine_cell,
        (&mine, &events),
        &on_list,
        &a.out,
    )?;
    counts(&events, &a.out)?;
    write_set(&a.out.join("events.tsv"), &mut events)?;
    let mut second =
        String::from("coin\tsd\tt_send_ms\tt_arrive_ms\tprice_e8\te_e8\te2_e8\tt_fill_ms\n");
    for row in events.iter().filter_map(|e| e.e2.as_ref()) {
        second.push_str(row);
        second.push('\n');
    }
    std::fs::write(a.out.join("e2-first-step.tsv"), second)?;
    let mut waves = [0u32; 4];
    for e in &events {
        if let Some(x) = waves.get_mut(e.wave.min(3)) {
            *x += 1;
        }
    }
    println!(
        "wave 0 / 1 / 2 / 3+: {waves:?}; first orders of E2 sent {}",
        events.iter().filter(|e| e.e2.is_some()).count()
    );
    write_set(&a.out.join("wide.tsv"), &mut wide)?;
    Ok(())
}

/// The counts of gate b: what is in the table, nothing of an outcome. By class and by `wave`.
fn counts(events: &[Event], out: &Path) -> Result<()> {
    let mut rows: BTreeMap<(String, &str, String), [u64; 9]> = BTreeMap::new();
    for e in events {
        let side = if e.sd < 0 { "rise" } else { "fall" };
        let month = crate::breakout::xgrid::xcols::date_of_day(e.t_blow.div_euclid(DAY_MS));
        let month = month.get(..7).unwrap_or_default().to_string();
        let class = super::tables::class_of(e.m1, e.h1, 3.0, 15.0).to_string();
        let waves = format!(
            "wave {}",
            ["0", "1", "2+"].get(e.wave.min(2)).copied().unwrap_or("")
        );
        for group in [class, waves, "any".to_string()] {
            for m in [month.clone(), "all".to_string()] {
                let c = rows.entry((m, side, group.clone())).or_default();
                for (slot, hit) in c.iter_mut().zip([
                    true,
                    e.e0.t_bounce > 0,
                    e.e0.t_order > 0,
                    e.e0.t_fill > 0,
                    e.new,
                    e.late_new,
                    e.on_list,
                    e.liq_cov,
                    e.site,
                ]) {
                    *slot += u64::from(hit);
                }
            }
        }
    }
    let mut s = String::from(
        "month\tside\tgroup\tevents\tbounce\te0_sent\te0_filled\tnew_extreme\tnew_after_life\ton_list\tliq_covered\tsite\n",
    );
    for ((m, side, group), c) in &rows {
        s.push_str(&format!("{m}\t{side}\t{group}"));
        for x in c {
            s.push_str(&format!("\t{x}"));
        }
        s.push('\n');
        if m == "all" {
            println!("{side} {group}: {c:?}");
        }
    }
    std::fs::write(out.join("counts.tsv"), &s)?;
    let coins: BTreeSet<&str> = events.iter().map(|e| e.sym.as_str()).collect();
    let days: BTreeSet<(&str, i64)> = events
        .iter()
        .map(|e| (e.sym.as_str(), e.t_blow / DAY_MS))
        .collect();
    println!(
        "coins with an event {}, coin-days {}",
        coins.len(),
        days.len()
    );
    Ok(())
}
