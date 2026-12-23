//! `new-highs before-wall`: the orders of H-537 over every coin's tape, step 0 (blind). The wave and the exit are the engine's (`wave_end_on`) on closed 250-ms bars: 6 / 52 / 21 takes the order away,
//! 12 / 104 / 42 ends a lot (beside the stop) and frees the side.

use super::machine::{Ends, Machine, Tape};
use super::report::{self, LiveLots, Tally};
use super::{parallel, symbols, wall_bound, VARIANTS};
use crate::wickentry::blow::BlowCfg;
use crate::wickentry::engine::{wave_end_on, WaveTape};
use crate::wickentry::newhighs::event::DAY_MS;
use crate::wickentry::newhighs::tables::bounds;
use crate::wickentry::newhighs::tsv;
use crate::wickentry::newhighs::wall_stream::Marks;
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::{CoinTape, ROOT};
use anyhow::{Context, Result};
use std::path::PathBuf;

/// The tape of a day is read with this much before it (the MACD's history) and after it (the waves and exits that run past it).
const PAD_MS: i64 = 3_600_000;
/// The bars of the wave and of the exit, `(off_ms, bar_ms)`: cell 1504's (`mo=0`, `mw=250`).
const BARS: (i64, i64) = (0, 250);
const WAVE: (u32, u32, u32) = (6, 52, 21);
const EXIT: (u32, u32, u32) = (12, 104, 42);

#[derive(clap::Args, Debug)]
pub struct ReadArgs {
    /// the contracts, commas or lines
    #[arg(long)]
    pub symbols: PathBuf,
    #[arg(long)]
    pub exinfo: PathBuf,
    /// the compact mark files
    #[arg(long)]
    pub mark: PathBuf,
    /// the live rule's lots (`lots.tsv` of cell 1504)
    #[arg(long)]
    pub lots: PathBuf,
    #[arg(long, default_value = ROOT)]
    pub root: PathBuf,
    /// days since 1970
    #[arg(long, default_value_t = 20_727)]
    pub first_day: i64,
    #[arg(long, default_value_t = 20_805)]
    pub last_day: i64,
    #[arg(long, default_value_t = 6)]
    pub threads: usize,
    #[arg(long)]
    pub out: PathBuf,
}

pub(super) struct TapeEnds<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
    pub tick: f64,
}

impl TapeEnds<'_> {
    fn at(&self, k: usize, sd: i8, periods: (u32, u32, u32)) -> i64 {
        let cfg = BlowCfg {
            wave: Some(periods),
            ..BlowCfg::OFF
        };
        let tape = WaveTape {
            t: self.t,
            p: self.p,
            lat: super::machine::FLIGHT_MS,
            tick: self.tick,
        };
        wave_end_on(&tape, &cfg, BARS, k, f64::from(sd))
    }
}

impl Ends for TapeEnds<'_> {
    fn wave(&mut self, k: usize, sd: i8) -> i64 {
        self.at(k, sd, WAVE)
    }
    fn exit(&mut self, k: usize, sd: i8) -> i64 {
        self.at(k, sd, EXIT)
    }
}

pub(super) fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn coin(a: &ReadArgs, index: usize, sym: &str, bound: f64) -> Result<Tally> {
    let marks = Marks::load(&a.mark, sym)?;
    let walls = (0..VARIANTS)
        .map(|v| wall_bound(super::split(v).0, bound))
        .collect();
    let mut machine = Machine::new(&marks, walls);
    let mut tally = Tally::new(index, bound);
    let mut tape = CoinTape::with_last_day(&a.root, sym, a.last_day);
    for day in a.first_day..=a.last_day {
        let (from, till) = (day * DAY_MS, (day + 1) * DAY_MS);
        let sl = tape.slice(from - PAD_MS, till + PAD_MS, from);
        if sl.t.is_empty() {
            tally.missing_days += 1;
            continue;
        }
        // the price step of these days: the largest that every print is a multiple of
        let tick = sl.pe8.iter().fold(0, |acc, &x| gcd(acc, x)).max(1);
        let prices: Vec<f64> = sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
        let mut ends = TapeEnds {
            t: &sl.t,
            p: &prices,
            tick: f64_from_i64(tick) / 1e8,
        };
        machine.run(
            Tape {
                t: &sl.t,
                p: &sl.pe8,
                tick,
            },
            from,
            till,
            &mut ends,
        );
        tally.take(&machine.done);
        machine.done.clear();
    }
    machine.finish((a.last_day + 1) * DAY_MS);
    tally.take(&machine.done);
    tally.signals = machine.signals;
    Ok(tally)
}

fn live_lots(path: &std::path::Path) -> Result<LiveLots> {
    let table = tsv::read(path)?;
    table.require(&["coin", "sd", "phase", "t_in_ms", "t_out_ms"])?;
    let mut out = LiveLots::new();
    for r in table.rows() {
        let sd = if r.i("sd") > 0 { 1 } else { -1 };
        out.entry((r.str("coin").to_string(), sd))
            .or_default()
            .push((r.i("t_in_ms"), r.i("t_out_ms"), r.i("phase")));
    }
    Ok(out)
}

pub fn run(a: &ReadArgs) -> Result<()> {
    let bounds = bounds(&a.exinfo)?;
    let names: Vec<String> = symbols(&a.symbols)?
        .into_iter()
        .filter(|s| bounds.contains_key(s))
        .collect();
    let live = live_lots(&a.lots)?;
    let items: Vec<(usize, &String)> = names.iter().enumerate().collect();
    let tallies: Vec<Tally> = parallel(&items, a.threads, |&(k, sym)| {
        coin(a, k, sym, bounds.get(sym).copied().unwrap_or(0.0))
    })
    .into_iter()
    .collect::<Result<_>>()?;
    let got = report::tables(&tallies, &names, &live);
    std::fs::create_dir_all(&a.out).context("out dir")?;
    for (name, text) in [
        ("counts", &got.counts),
        ("by-bound", &got.by_bound),
        ("at-once", &got.at_once),
        ("rows", &got.rows),
        ("refused", &got.refused),
    ] {
        std::fs::write(a.out.join(format!("bw-{name}.tsv")), text)?;
    }
    let missing: u32 = tallies.iter().map(|x| x.missing_days).sum();
    println!("coins\t{}\ncoin_days_without_tape\t{missing}", names.len());
    Ok(())
}
