//! `exit-clock make`: the stored lots of the live cell with the way out replaced, written as run directories the stored walk and reader take.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use alpha::wickentry::book::tsv;
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{ensure, Context, Result};

use super::colour::{bars, break_at, BAR_MS, LIVE_SET, OFFSETS};
use super::exit::{first_send, stop_send, Prints, FLIGHT_MS, NEWS_MS};
use super::Rng;

const LIVE: u32 = 3404;
const ALT: u32 = 1714;
const STOP: u8 = 4;
/// The tape kept after the longest stored hold of a coin.
const AFTER_MS: i64 = 900_000;
/// The tape read before the fill: the warm-up of the slow average (1 040 s) and more.
const BEFORE_MS: i64 = 1_100_000;

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub alt: Vec<PathBuf>,
    pub fine: PathBuf,
    pub ticks: PathBuf,
    pub out: PathBuf,
    pub deals: u32,
    pub per_walk: usize,
    pub threads: usize,
}

pub(crate) struct Lot {
    pub grid: usize,
    pub fields: Vec<String>,
    pub coin: String,
    pub sd: f64,
    pub t_in: i64,
    pub p_in: f64,
    pub t_out: i64,
    pub p_out: f64,
    pub how: u8,
    pub net_bps: f64,
    pub net_usd: f64,
    pub mfe: f64,
    pub mae: f64,
    pub stop: f64,
    pub armed: i64,
    /// the same fill's way out under 2/39/15: (time, price, how)
    alt: Option<(i64, f64, u8)>,
}

/// A way out: print time, price after the run's slippage, how, excursions.
#[derive(Clone, Copy, Default)]
pub(crate) struct Out {
    pub t: i64,
    pub p: f64,
    pub how: u8,
    pub mfe: f64,
    pub mae: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    /// the stored way out, written and priced as every other one
    Stored,
    Clock(i64),
    Alt,
    /// deal `n` of the times of the colour's turn
    Deal(u32),
}

impl Variant {
    fn id(self) -> u32 {
        match self {
            Variant::Stored => LIVE,
            Variant::Clock(ms) => 3400 + u32::try_from(ms / 1000).unwrap_or(0),
            Variant::Alt => 3415,
            Variant::Deal(n) => 5000 + n,
        }
    }

    fn name(self) -> String {
        match self {
            Variant::Stored => "live".into(),
            Variant::Clock(ms) => format!("clock{}", ms / 1000),
            Variant::Alt => "x2-39-15".into(),
            Variant::Deal(n) => format!("deal{n:03}"),
        }
    }
}

pub(crate) fn key(phase: &str, coin: &str, sd: &str, t_in: &str, pos: &str, lot: &str) -> String {
    format!("{phase} {coin} {sd} {t_in} {pos} {lot}")
}

fn table(path: &Path) -> Result<(Vec<String>, Vec<String>)> {
    let (head, lines) = tsv::open(path)?;
    Ok((head, lines.collect::<std::io::Result<_>>()?))
}

pub(crate) fn fine_set(path: &Path) -> Result<HashSet<String>> {
    let (head, lines) = table(path)?;
    let at = tsv::places(&head, ["phase", "coin", "sd", "t_in_ms", "pos", "lot"])?;
    lines
        .iter()
        .map(|l| {
            let [a, b, c, d, e, f] = tsv::fields(l, &at)?;
            Ok(key(a, b, c, d, e, f))
        })
        .collect()
}

const COLS: [&str; 15] = [
    "cell", "phase", "job", "coin", "pos", "lot", "sd", "t_in_ms", "p_in", "t_out_ms", "p_out",
    "how", "net_bps", "net_usd", "mfe_bps",
];

fn read_lots(a: &Args) -> Result<(Vec<String>, Vec<Lot>)> {
    read_lots_of(&a.runs, &a.alt, Some(&fine_set(&a.fine)?))
}

/// The lots of the live cell in the run directories, one a grid; `fine` = only those of that set.
pub(crate) fn read_lots_of(
    runs: &[PathBuf],
    alt_runs: &[PathBuf],
    fine: Option<&HashSet<String>>,
) -> Result<(Vec<String>, Vec<Lot>)> {
    let mut lots = Vec::new();
    let mut head_out = Vec::new();
    for (grid, dir) in runs.iter().enumerate() {
        let (rhead, rr) = table(&dir.join("rr-lots.tsv"))?;
        let rat = tsv::places(
            &rhead,
            ["cell", "phase", "coin", "sd", "t_in_ms", "pos", "r_pct"],
        )?;
        let mut r = HashMap::new();
        for l in &rr {
            let [cell, phase, coin, sd, t_in, pos, pct] = tsv::fields(l, &rat)?;
            if tsv::parse::<u32>(cell)? == LIVE {
                r.insert(key(phase, coin, sd, t_in, pos, ""), tsv::parse::<f64>(pct)?);
            }
        }
        let mut alt = HashMap::new();
        if let Some(d) = alt_runs.get(grid) {
            let (ahead, rows) = table(&d.join("fills.tsv"))?;
            let at = tsv::places(
                &ahead,
                [
                    "cell", "phase", "coin", "sd", "t_in_ms", "t_out_ms", "p_out", "how",
                ],
            )?;
            for l in &rows {
                let [cell, phase, coin, sd, t_in, t_out, p_out, how] = tsv::fields(l, &at)?;
                if tsv::parse::<u32>(cell)? == ALT {
                    alt.insert(
                        key(phase, coin, sd, t_in, "", ""),
                        (tsv::parse(t_out)?, tsv::parse(p_out)?, tsv::parse(how)?),
                    );
                }
            }
        }
        let (head, rows) = table(&dir.join("fills.tsv"))?;
        let at = tsv::places(&head, COLS)?;
        let [mae_at] = tsv::places(&head, ["mae_bps"])?;
        for l in &rows {
            let [cell, phase, job, coin, pos, lot, sd, t_in, p_in, t_out, p_out, how, net_bps, net_usd, mfe] =
                tsv::fields(l, &at)?;
            if tsv::parse::<u32>(cell)? != LIVE
                || fine.is_some_and(|f| !f.contains(&key(phase, coin, sd, t_in, pos, lot)))
            {
                continue;
            }
            let _ = job;
            let fields: Vec<String> = l.split('\t').map(str::to_string).collect();
            let mae = tsv::parse(fields.get(mae_at).context("short line")?)?;
            let sd_n: f64 = tsv::parse(sd)?;
            let p_in: f64 = tsv::parse(p_in)?;
            let pct = *r
                .get(&key(phase, coin, sd, t_in, pos, ""))
                .with_context(|| format!("no rr-lots row: {l}"))?;
            lots.push(Lot {
                grid,
                coin: coin.to_string(),
                sd: sd_n,
                t_in: tsv::parse(t_in)?,
                p_in,
                t_out: tsv::parse(t_out)?,
                p_out: tsv::parse(p_out)?,
                how: tsv::parse(how)?,
                net_bps: tsv::parse(net_bps)?,
                net_usd: tsv::parse(net_usd)?,
                mfe: tsv::parse(mfe)?,
                mae,
                stop: p_in * (1.0 - sd_n * pct / 100.0),
                armed: 0,
                alt: alt.get(&key(phase, coin, sd, t_in, "", "")).copied(),
                fields,
            });
        }
        head_out = head;
    }
    // the stop is watched and sent from the position's last fill
    let pos_of = |l: &Lot| {
        let [_, phase, job, coin, pos] = [0, 1, 2, 4, 5].map(|i| l.fields.get(i).cloned());
        (l.grid, phase, job, coin, pos, l.sd > 0.0)
    };
    let col = |n: &str| head_out.iter().position(|h| h == n);
    ensure!(
        [col("phase"), col("job"), col("coin"), col("pos")] == [Some(1), Some(2), Some(4), Some(5)],
        "fills.tsv: unexpected columns"
    );
    let mut armed = HashMap::new();
    for l in &lots {
        let e = armed.entry(pos_of(l)).or_insert(l.t_in);
        *e = l.t_in.max(*e);
    }
    for l in &mut lots {
        l.armed = armed.get(&pos_of(l)).copied().unwrap_or(l.t_in);
    }
    ensure!(!lots.is_empty(), "no lots");
    Ok((head_out, lots))
}

/// Deal `n`: each lot gets the time of the colour's turn after the fill of another lot of its grid and side (`turns`: per lot,
/// `None` = no turn in the tape read).
fn deal(lots: &[Lot], turns: &[Option<i64>], n: u32) -> Vec<i64> {
    let mut pools: BTreeMap<(usize, bool), Vec<i64>> = BTreeMap::new();
    for (l, t) in lots.iter().zip(turns) {
        if let Some(t) = t {
            pools.entry((l.grid, l.sd > 0.0)).or_default().push(*t);
        }
    }
    let mut rng = Rng::new(u64::from(n) + 1);
    for p in pools.values_mut() {
        for i in (1..p.len()).rev() {
            p.swap(i, rng.below(i + 1));
        }
    }
    let mut next: BTreeMap<(usize, bool), usize> = BTreeMap::new();
    lots.iter()
        .map(|l| {
            let k = (l.grid, l.sd > 0.0);
            let i = next.entry(k).or_default();
            let v = pools
                .get(&k)
                .and_then(|p| p.get(*i % p.len().max(1)).copied())
                .unwrap_or(FLIGHT_MS);
            *i += 1;
            v
        })
        .collect()
}

/// What the tape says of the stored row: the run's slippage (price), and the gates.
#[derive(Default, Debug)]
pub struct Gate {
    pub lots: usize,
    pub stops: usize,
    pub stops_equal: usize,
    pub colour: usize,
    pub colour_print: usize,
    /// a lot the colour closed whose stop would have filled earlier
    pub colour_late: usize,
    pub excursion_equal: usize,
    pub no_print_after: usize,
    /// slippage in bps of entry: min, max
    pub slip_bps: (f64, f64),
    pub hand: Vec<String>,
}

impl Gate {
    fn add(&mut self, o: Gate) {
        self.lots += o.lots;
        self.stops += o.stops;
        self.stops_equal += o.stops_equal;
        self.colour += o.colour;
        self.colour_print += o.colour_print;
        self.colour_late += o.colour_late;
        self.excursion_equal += o.excursion_equal;
        self.no_print_after += o.no_print_after;
        self.slip_bps = (
            self.slip_bps.0.min(o.slip_bps.0),
            self.slip_bps.1.max(o.slip_bps.1),
        );
        self.hand.extend(o.hand);
    }
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= a.abs().max(b.abs()).max(1e-12) * 1e-9
}

/// Every variant's way out of one lot.
fn ways(
    tape: &Prints<'_>,
    l: &Lot,
    variants: &[Variant],
    dealt: &[Vec<i64>],
    i: usize,
    gate: &mut Gate,
) -> Result<Vec<Out>> {
    let who = || format!("{} at {}", l.coin, l.t_in);
    let ie = tape
        .fill_print(l.sd, l.t_in, l.p_in)
        .with_context(|| format!("{}: no fill print", who()))?;
    let own = tape
        .own_from(l.sd, l.t_out)
        .with_context(|| format!("{}: no print at the stored exit", who()))?;
    let px = |k: usize| tape.p.get(k).copied().unwrap_or(f64::NAN);
    let slip = l.sd * (px(own) - l.p_out);
    let trigger = tape.stop_trigger(l.sd, l.stop, ie);
    let send = stop_send(tape, trigger, l.armed);
    let out = |k: usize, how: u8| {
        let (mfe, mae) = tape.excursion(l.sd, l.p_in, ie, k);
        Out {
            t: tape.t.get(k).copied().unwrap_or(l.t_out),
            p: px(k) - l.sd * slip,
            how,
            mfe,
            mae,
        }
    };
    let last = tape.t.len() - 1;
    let mut lost = 0;
    let mut at = |send: i64| {
        tape.own_from(l.sd, send + FLIGHT_MS).unwrap_or_else(|| {
            lost += 1;
            last
        })
    };

    // gates on the stored row
    gate.lots += 1;
    let bps = slip / l.p_in * 1e4;
    gate.slip_bps = (gate.slip_bps.0.min(bps), gate.slip_bps.1.max(bps));
    let stored = out(own, l.how);
    if (stored.mfe - l.mfe).abs() < 0.01 && (stored.mae - l.mae).abs() < 0.01 {
        gate.excursion_equal += 1;
    }
    let stop_print = send.map(&mut at);
    if l.how == STOP {
        gate.stops += 1;
        let ok = stop_print
            .is_some_and(|k| tape.t.get(k) == Some(&l.t_out) && same(px(k) - l.sd * slip, l.p_out));
        gate.stops_equal += usize::from(ok);
    } else {
        gate.colour += 1;
        gate.colour_print += usize::from(tape.t.get(own) == Some(&l.t_out));
        gate.colour_late +=
            usize::from(stop_print.is_some_and(|k| tape.t.get(k).is_some_and(|&t| t < l.t_out)));
    }

    let mut ws = Vec::with_capacity(variants.len());
    for &v in variants {
        let clock = |ms: i64, at: &mut dyn FnMut(i64) -> usize| {
            let (s, stopped) = first_send(send, ms);
            out(at(s), if stopped { STOP } else { 30 })
        };
        ws.push(match v {
            Variant::Stored => Out {
                t: l.t_out,
                p: l.p_out,
                how: l.how,
                mfe: l.mfe,
                mae: l.mae,
            },
            Variant::Clock(h) => clock(l.t_in + h, &mut at),
            Variant::Deal(n) => {
                let h = dealt
                    .get(n as usize)
                    .and_then(|d| d.get(i))
                    .copied()
                    .context("no deal")?;
                clock(l.t_in + h, &mut at)
            }
            Variant::Alt => match l.alt {
                None => stored,
                Some((t, p, how)) => match stop_print {
                    Some(k) if how == STOP || tape.t.get(k).is_some_and(|&s| s <= t) => {
                        out(k, STOP)
                    }
                    _ => {
                        let k = tape
                            .own_from(l.sd, t)
                            .with_context(|| format!("{}: no print at the 2/39/15 exit", who()))?;
                        Out {
                            p,
                            how,
                            ..out(k, how)
                        }
                    }
                },
            },
        });
    }
    gate.no_print_after += usize::from(lost > 0);
    Ok(ws)
}

/// The row of `fills.tsv` with the new way out.
pub(crate) fn row(head: &[String], l: &Lot, cell: u32, w: Out) -> Result<String> {
    let mut f = l.fields.clone();
    let mut set = |name: &str, v: String| -> Result<()> {
        let i = head
            .iter()
            .position(|h| h == name)
            .with_context(|| format!("no column {name}"))?;
        *f.get_mut(i).context("short line")? = v;
        Ok(())
    };
    let fee = l.sd * (l.p_out - l.p_in) / l.p_in * 1e4 - l.net_bps;
    let notional = if l.net_bps.abs() > 1e-6 {
        l.net_usd / l.net_bps * 1e4
    } else {
        500.0
    };
    let net = l.sd * (w.p - l.p_in) / l.p_in * 1e4 - fee;
    set("cell", cell.to_string())?;
    set("t_out_ms", w.t.to_string())?;
    set("p_out", w.p.to_string())?;
    set("how", w.how.to_string())?;
    set("net_bps", net.to_string())?;
    set("net_usd", (notional * net * 1e-4).to_string())?;
    set("mfe_bps", w.mfe.to_string())?;
    set("mae_bps", w.mae.to_string())?;
    Ok(f.join("\t"))
}

pub(crate) fn grid_dir(run: &Path) -> Result<String> {
    Ok(run
        .file_name()
        .and_then(|n| n.to_str())
        .context("no grid name")?
        .to_string())
}

/// `fills.tsv` of one grid under `dir`, the other files of the stored run linked beside it.
pub(crate) fn write_run(
    dir: &Path,
    stored: &Path,
    head: &[String],
    rows: &str,
    all: bool,
) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(
        dir.join("fills.tsv"),
        format!("{}\n{rows}", head.join("\t")),
    )?;
    let names: &[&str] = if all {
        &[
            "fills-parts.tsv",
            "rr-lots.tsv",
            "blow-orders.tsv",
            "cells.tsv",
            "fills-cap.tsv",
        ]
    } else {
        &["fills-parts.tsv"]
    };
    for n in names {
        std::fs::copy(stored.join(n), dir.join(n)).with_context(|| format!("copy {n}"))?;
    }
    Ok(())
}

/// `f` over every lot with its coin's prints (from the warm-up of the averages on), the coins shared out over the threads: the
/// results in the order of the lots, and each thread's state.
pub(crate) fn per_lot<R: Send + Default + Clone, S: Send + Default>(
    ticks: &Path,
    threads: usize,
    lots: &[Lot],
    longest: i64,
    f: impl Fn(&Prints<'_>, usize, &Lot, &mut S) -> Result<R> + Sync,
) -> Result<(Vec<R>, Vec<S>)> {
    let mut coins: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        coins.entry(&l.coin).or_default().push(i);
    }
    let coins: Vec<(&str, Vec<usize>)> = coins.into_iter().collect();
    let threads = threads.max(1);
    type Done<R, S> = Result<(Vec<(usize, R)>, S)>;
    let done: Vec<Done<R, S>> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|w| {
                let (coins, f) = (&coins, &f);
                s.spawn(move || -> Done<R, S> {
                    let mut got = Vec::new();
                    let mut state = S::default();
                    for (coin, of) in coins.iter().skip(w).step_by(threads) {
                        let mut of = of.clone();
                        of.sort_by_key(|&i| lots.get(i).map_or(0, |l| l.t_in));
                        let last_day = of
                            .iter()
                            .filter_map(|&i| lots.get(i))
                            .map(|l| (l.t_in + longest + AFTER_MS).div_euclid(86_400_000))
                            .max()
                            .unwrap_or(0);
                        let mut tape = CoinTape::with_last_day(ticks, coin, last_day);
                        for i in of {
                            let l = lots.get(i).context("no lot")?;
                            let (slice, _, bm) = tape.slice_usd_bm(
                                l.t_in - BEFORE_MS,
                                l.t_in + longest + AFTER_MS,
                                l.t_in,
                            );
                            ensure!(!slice.t.is_empty(), "{coin} at {}: no tape", l.t_in);
                            let p: Vec<f64> =
                                slice.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
                            let prints = Prints {
                                t: &slice.t,
                                p: &p,
                                bm: &bm,
                            };
                            got.push((i, f(&prints, i, l, &mut state)?));
                        }
                    }
                    Ok((got, state))
                })
            })
            .collect();
        hs.into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or_else(|_| Err(anyhow::anyhow!("a thread died")))
            })
            .collect()
    });
    let mut all = vec![R::default(); lots.len()];
    let mut states = Vec::new();
    for d in done {
        let (got, state) = d?;
        states.push(state);
        for (i, r) in got {
            *all.get_mut(i).context("no lot")? = r;
        }
    }
    Ok((all, states))
}

pub fn run(a: &Args) -> Result<Gate> {
    let (head, lots) = read_lots(a)?;
    let mut variants = vec![
        Variant::Stored,
        Variant::Clock(8_000),
        Variant::Clock(10_000),
        Variant::Clock(12_000),
        Variant::Alt,
    ];
    for n in 0..a.deals {
        variants.push(Variant::Deal(n));
    }
    let longest = lots.iter().map(|l| l.t_out - l.t_in).max().unwrap_or(0);

    // first pass: the colour's turn of every lot, as if there were no stop, under each offset of the bars
    let (turns, _) = per_lot(
        &a.ticks,
        a.threads,
        &lots,
        longest,
        |prints, _, l, (): &mut ()| {
            Ok(OFFSETS.map(|off| {
                let b = bars(
                    prints.t,
                    prints.p,
                    off,
                    LIVE_SET,
                    l.t_in,
                    l.t_in + longest + AFTER_MS - 2 * BAR_MS,
                );
                break_at(&b, off, l.sd, l.t_in).map(|s| {
                    let send = s.max(l.t_in + NEWS_MS);
                    let out = prints
                        .own_from(l.sd, send + FLIGHT_MS)
                        .and_then(|k| prints.t.get(k).copied());
                    (send - l.t_in, out)
                })
            }))
        },
    )?;
    // the offset of a grid is the one that replays its stored colour exits
    let mut offsets = Vec::new();
    let mut replay = String::from("grid\toffset\texits replayed\tof\tlots without a turn\n");
    for grid in 0..a.runs.len() {
        let mut best = (0, 0);
        for (j, off) in OFFSETS.iter().enumerate() {
            let of = lots.iter().zip(&turns).filter(|(l, _)| l.grid == grid);
            let colour = of.clone().filter(|(l, _)| l.how != STOP);
            let hit = colour
                .clone()
                .filter(|(l, t)| t.get(j).copied().flatten().and_then(|x| x.1) == Some(l.t_out))
                .count();
            let none = of
                .filter(|(_, t)| t.get(j).copied().flatten().is_none())
                .count();
            let _ = writeln!(replay, "{grid}\t{off}\t{hit}\t{}\t{none}", colour.count());
            if hit > best.1 {
                best = (j, hit);
            }
        }
        offsets.push(best.0);
    }
    let turns: Vec<Option<i64>> = lots
        .iter()
        .zip(&turns)
        .map(|(l, t)| {
            offsets
                .get(l.grid)
                .and_then(|&j| t.get(j).copied().flatten())
                .map(|x| x.0)
        })
        .collect();
    let dealt: Vec<Vec<i64>> = (0..a.deals).map(|n| deal(&lots, &turns, n)).collect();
    let mut t_rows = String::from("grid\tcoin\tsd\tt_in_ms\thow\tstored_hold_ms\tturn_ms\n");
    for (l, t) in lots.iter().zip(&turns) {
        let _ = writeln!(
            t_rows,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            l.grid,
            l.coin,
            l.sd,
            l.t_in,
            l.how,
            l.t_out - l.t_in,
            t.map_or(String::new(), |v| v.to_string())
        );
    }

    let (ws, gates) = per_lot(
        &a.ticks,
        a.threads,
        &lots,
        longest,
        |prints, i, l, gate: &mut Gate| {
            let w = ways(prints, l, &variants, &dealt, i, gate)?;
            // three lots by hand: the raw prints of a fixed pick
            if i % (lots.len() / 3).max(1) == 7 {
                gate.hand.push(hand(prints, l, &w));
            }
            Ok(w)
        },
    )?;
    let all = ws;
    let mut gate = Gate::default();
    for g in gates {
        gate.add(g);
    }
    std::fs::create_dir_all(&a.out)?;
    std::fs::write(a.out.join("replay.tsv"), replay)?;
    std::fs::write(a.out.join("turns.tsv"), t_rows)?;

    // one walk takes `per_walk` variants under their own cell ids; each variant's own run directories carry the live cell's id
    for (c, chunk) in variants.chunks(a.per_walk.max(1)).enumerate() {
        let first = c * a.per_walk.max(1);
        for (grid, stored) in a.runs.iter().enumerate() {
            let name = grid_dir(stored)?;
            let mut comb = String::new();
            for (j, v) in chunk.iter().enumerate() {
                let mut own = String::new();
                for (l, ws) in lots.iter().zip(&all).filter(|(l, _)| l.grid == grid) {
                    let w = *ws.get(first + j).context("no way")?;
                    let _ = writeln!(comb, "{}", row(&head, l, v.id(), w)?);
                    let _ = writeln!(own, "{}", row(&head, l, LIVE, w)?);
                }
                write_run(
                    &a.out.join("v").join(v.name()).join(&name),
                    stored,
                    &head,
                    &own,
                    true,
                )?;
            }
            write_run(
                &a.out.join("comb").join(format!("c{c}")).join(&name),
                stored,
                &head,
                &comb,
                false,
            )?;
        }
    }
    let ids: String = variants
        .iter()
        .enumerate()
        .map(|(j, v)| format!("{}\t{}\tc{}\n", v.id(), v.name(), j / a.per_walk.max(1)))
        .collect();
    std::fs::write(a.out.join("variants.tsv"), ids)?;
    std::fs::write(a.out.join("hand.txt"), gate.hand.join("\n"))?;
    Ok(gate)
}

/// The raw prints of one lot, from the fill to the last way out read.
fn hand(tape: &Prints<'_>, l: &Lot, ws: &[Out]) -> String {
    let clock10 = ws.get(2).copied();
    let end = clock10.map_or(l.t_out, |w| w.t.max(l.t_out));
    let mut s = format!(
        "{} sd {} t_in {} p_in {} stop {:.10} stored t_out +{} p_out {} how {}; clock10 t +{} p {} how {}\n",
        l.coin,
        l.sd,
        l.t_in,
        l.p_in,
        l.stop,
        l.t_out - l.t_in,
        l.p_out,
        l.how,
        clock10.map_or(0, |w| w.t - l.t_in),
        clock10.map_or(0.0, |w| w.p),
        clock10.map_or(0, |w| w.how),
    );
    let near = |t: i64| {
        (0..8).contains(&(t - l.t_in))
            || (l.t_out - t).abs() <= 6
            || (t - l.t_in - 10_004).abs() <= 40
    };
    for (k, &t) in tape.t.iter().enumerate() {
        if t >= l.t_in && t <= end + 20 && near(t) {
            let _ = writeln!(
                s,
                "  +{} {} {}",
                t - l.t_in,
                tape.p.get(k).copied().unwrap_or(f64::NAN),
                if tape.bm.get(k).copied().unwrap_or(false) {
                    "sell"
                } else {
                    "buy"
                }
            );
        }
    }
    s
}
