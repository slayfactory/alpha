//! `mark-open --stage make`: the stored lots of the live cell of every contract, each cell's way out written as run directories the
//! stored walk and reader take; the blind counts (lots touched, no money).

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use alpha::wickentry::book::tsv;
use anyhow::{ensure, Context, Result};

use super::rules::{decide, Cell, Ctx, Signal, KNOWN_MS};
use super::signal::{Rows, GAP_MS};
use super::{variants, Args, LIVE_ID};
use crate::clock::colour::{bars, break_at, BAR_MS, LIVE_SET, OFFSETS};
use crate::clock::exit::{stop_send, Prints, FLIGHT_MS, NEWS_MS};
use crate::clock::make::{
    fine_set, grid_dir, key, per_lot, read_lots_of, row, write_run, Lot, Out,
};
use crate::markevent::fade::merged;
use crate::markevent::rows;

const STOP: u8 = 4;
/// the tape kept after the longest stored hold (the loader's own constant)
const AFTER_MS: i64 = 900_000;

/// One cell's way out of one lot.
#[derive(Clone, Copy, Default)]
struct Way {
    out: Out,
    changed: bool,
    /// the rule's send and the stamp of its row
    at: i64,
    row: i64,
    /// the rule's order found no print of its side: live's way out kept
    lost: bool,
}

#[derive(Clone, Default)]
struct Done {
    /// by variant; 0 = live
    ways: Vec<Way>,
    live_send: i64,
    /// the replayed colour gives the stored print (colour lots only)
    replayed: bool,
    /// a row known in the 1.5 s before the fill
    marked: bool,
    /// a row becomes known after the fill and before live's send
    sees_row: bool,
    /// a row becomes known in the ms of live's send
    same_ms: bool,
    /// the replayed colour of a stopped lot stands before its stop
    turn_first: bool,
    /// the replayed stop (stopped lots only) does not give the stored print
    stop_off: bool,
}

/// The colour's send of every lot under each offset of the bars, and the offset of each grid: the one that gives back the most colour
/// exits.
fn turns(a: &Args, lots: &[Lot], longest: i64) -> Result<(Vec<Option<i64>>, String)> {
    let (all, _) = per_lot(
        &a.ticks,
        a.threads,
        lots,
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
                    (send, out)
                })
            }))
        },
    )?;
    let mut said = String::from("grid\toffset\treplayed\tcolour_lots\n");
    let mut offsets = Vec::new();
    for grid in 0..a.runs.len() {
        let mut best = (0, 0);
        for (j, off) in OFFSETS.iter().enumerate() {
            let of = lots
                .iter()
                .zip(&all)
                .filter(|(l, _)| l.grid == grid && l.how != STOP);
            let hit = of
                .clone()
                .filter(|(l, t)| t.get(j).copied().flatten().and_then(|x| x.1) == Some(l.t_out))
                .count();
            let _ = writeln!(said, "{grid}\t{off}\t{hit}\t{}", of.count());
            if hit > best.1 {
                best = (j, hit);
            }
        }
        offsets.push(best.0);
    }
    let turn = lots
        .iter()
        .zip(&all)
        .map(|(l, t)| {
            offsets
                .get(l.grid)
                .and_then(|&j| t.get(j).copied().flatten())
                .map(|x| x.0)
        })
        .collect();
    Ok((turn, said))
}

fn lot_ways(
    tape: &Prints<'_>,
    l: &Lot,
    rows: &Rows,
    turn: Option<i64>,
    cells: &[(String, Option<(Cell, Signal)>)],
) -> Result<Done> {
    let who = || format!("{} at {}", l.coin, l.t_in);
    let ie = tape
        .fill_print(l.sd, l.t_in, l.p_in)
        .with_context(|| format!("{}: no fill print", who()))?;
    let own = tape
        .own_from(l.sd, l.t_out)
        .with_context(|| format!("{}: no print at the stored exit", who()))?;
    let px = |k: usize| tape.p.get(k).copied().unwrap_or(f64::NAN);
    let slip = l.sd * (px(own) - l.p_out);
    let stopped = l.how == STOP;
    // the print an order sent at `send` takes
    let own_time = |send: i64| {
        tape.own_from(l.sd, send + FLIGHT_MS)
            .and_then(|k| tape.t.get(k).copied())
    };
    let replayed = turn.and_then(own_time) == Some(l.t_out);
    let live = if stopped {
        stop_send(tape, tape.stop_trigger(l.sd, l.stop, ie), l.armed)
            .with_context(|| format!("{}: a stopped lot with no print at its stop", who()))?
    } else {
        match turn {
            Some(t) if replayed => t,
            _ => l.t_out - FLIGHT_MS,
        }
    };
    let turn = if stopped { turn } else { Some(live) };
    let stored = Way {
        out: Out {
            t: l.t_out,
            p: l.p_out,
            how: l.how,
            mfe: l.mfe,
            mae: l.mae,
        },
        at: live,
        ..Way::default()
    };
    let mut ways = Vec::with_capacity(cells.len());
    for (_, c) in cells {
        let Some((cell, signal)) = *c else {
            ways.push(stored);
            continue;
        };
        let ctx = Ctx {
            tape: *tape,
            rows,
            signal,
            sd: l.sd,
            t_in: l.t_in,
            p_in: l.p_in,
            stop: l.stop,
            armed: l.armed,
            ie,
        };
        let Some(s) = decide(cell, &ctx, live, turn, stopped) else {
            ways.push(stored);
            continue;
        };
        // the same order at the same ms as live's: live's print
        if s.at == live && (s.how == STOP) == stopped {
            ways.push(stored);
            continue;
        }
        let Some(k) = tape.own_from(l.sd, s.at + FLIGHT_MS) else {
            ways.push(Way {
                lost: true,
                ..stored
            });
            continue;
        };
        let (mfe, mae) = tape.excursion(l.sd, l.p_in, ie, k);
        let t = tape.t.get(k).copied().unwrap_or(l.t_out);
        ways.push(Way {
            out: Out {
                t,
                p: px(k) - l.sd * slip,
                how: s.how,
                mfe,
                mae,
            },
            changed: t != l.t_out,
            at: s.at,
            row: s.row,
            lost: false,
        });
    }
    let known = |j: usize| rows.t.get(j).map(|&t| t + KNOWN_MS);
    let first = rows.t.partition_point(|&t| t + KNOWN_MS <= l.t_in);
    let stop_off = stopped && own_time(live) != Some(l.t_out);
    Ok(Done {
        stop_off,
        ways,
        live_send: live,
        replayed,
        marked: first
            .checked_sub(1)
            .and_then(known)
            .is_some_and(|k| l.t_in - k < GAP_MS),
        sees_row: known(first).is_some_and(|k| k < live),
        same_ms: rows.t.binary_search(&(live - KNOWN_MS)).is_ok(),
        turn_first: stopped && turn.is_some_and(|t| t < live),
    })
}

/// The counts a grid (the sum of the four / 4). No money.
fn blind(lots: &[Lot], fine: &[bool], done: &[Done], names: &[String]) -> String {
    let mut s = String::from("set\tline\tall\tstopped\tcolour\n");
    for (set, only_fine) in [("fine", true), ("every", false)] {
        let pick: Vec<(&Lot, &Done)> = lots
            .iter()
            .zip(fine)
            .zip(done)
            .filter(|((_, f), _)| !only_fine || **f)
            .map(|((l, _), d)| (l, d))
            .collect();
        let mut line = |name: &str, keep: &dyn Fn(&Lot, &Done) -> bool| {
            let n = |stop: Option<bool>| {
                let c = pick
                    .iter()
                    .filter(|(l, d)| stop.is_none_or(|x| (l.how == STOP) == x) && keep(l, d))
                    .count();
                f64::from(u32::try_from(c).unwrap_or(u32::MAX)) / 4.0
            };
            let _ = writeln!(
                s,
                "{set}\t{name}\t{:.2}\t{:.2}\t{:.2}",
                n(None),
                n(Some(true)),
                n(Some(false))
            );
        };
        line("lots", &|_, _| true);
        line("out_within_100ms", &|l, _| l.t_out - l.t_in <= 100);
        line("row_known_before_live_send", &|_, d| d.sees_row);
        line("no_row_known_1.5s_before_fill", &|_, d| !d.marked);
        line("row_known_in_the_ms_of_live_send", &|_, d| d.same_ms);
        line("colour_print_not_replayed", &|l, d| {
            l.how != STOP && !d.replayed
        });
        line("stop_lot_colour_turn_before_stop", &|_, d| d.turn_first);
        line("stop_print_not_replayed", &|_, d| d.stop_off);
        for (i, name) in names.iter().enumerate().skip(1) {
            let way = |d: &Done| d.ways.get(i).copied().unwrap_or_default();
            line(&format!("{name}_touched"), &|_, d| way(d).changed);
            line(&format!("{name}_row_stamped_before_fill"), &|l, d| {
                way(d).changed && way(d).row > 0 && way(d).row <= l.t_in
            });
            line(&format!("{name}_no_print"), &|_, d| way(d).lost);
        }
    }
    s
}

/// The row of `fills.tsv` with the new way out; `half` = the lot at half its size.
fn fill_row(head: &[String], l: &Lot, cell: u32, w: Out, half: bool) -> Result<String> {
    let line = row(head, l, cell, w)?;
    if !half {
        return Ok(line);
    }
    let at = head
        .iter()
        .position(|h| h == "net_usd")
        .context("no column net_usd")?;
    let mut f: Vec<String> = line.split('\t').map(str::to_string).collect();
    let cell = f.get_mut(at).context("short line")?;
    *cell = (tsv::parse::<f64>(cell)? * 0.5).to_string();
    Ok(f.join("\t"))
}

fn exits(lots: &[Lot], fine: &[bool], done: &[Done], names: &[String]) -> String {
    let mut s = String::from("grid\tfine\tcoin\tsd\tt_in_ms\tpos\tp_in\tstop\thow\tway\tsend_ms\trow_ms\tt_out_ms\tp_out\n");
    let (phase_at, pos_at) = (1, 5);
    for ((l, f), d) in lots.iter().zip(fine).zip(done) {
        for (name, w) in names.iter().zip(&d.ways) {
            if name != "live" && !w.changed {
                continue;
            }
            let _ = writeln!(
                s,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{name}\t{}\t{}\t{}\t{}",
                l.fields.get(phase_at).map_or("", String::as_str),
                u8::from(*f),
                l.coin,
                l.sd,
                l.t_in,
                l.fields.get(pos_at).map_or("", String::as_str),
                l.p_in,
                l.stop,
                l.how,
                if name == "live" { d.live_send } else { w.at },
                w.row,
                w.out.t,
                w.out.p
            );
        }
    }
    s
}

pub fn run(a: &Args) -> Result<String> {
    let (head, lots) = read_lots_of(&a.runs, &[], None)?;
    ensure!(!lots.is_empty(), "no lot");
    let cells = variants();
    let names: Vec<String> = cells.iter().map(|x| x.0.clone()).collect();
    let fine_keys: HashSet<String> = fine_set(&a.fine)?;
    let at = tsv::places(&head, ["phase", "coin", "sd", "t_in_ms", "pos", "lot"])?;
    let fine: Vec<bool> = lots
        .iter()
        .map(|l| {
            let f = |i: usize| {
                l.fields
                    .get(at.get(i).copied().unwrap_or(0))
                    .map_or("", String::as_str)
            };
            fine_keys.contains(&key(f(0), f(1), f(2), f(3), f(4), f(5)))
        })
        .collect();
    let longest = lots.iter().map(|l| l.t_out - l.t_in).max().unwrap_or(0);
    let (turn, replay) = turns(a, &lots, longest)?;

    let (done, _) = per_lot(
        &a.ticks,
        a.threads,
        &lots,
        longest,
        |prints, i, l, cache: &mut Option<(String, Rows)>| {
            if cache.as_ref().map(|c| c.0.as_str()) != Some(l.coin.as_str()) {
                let marks = merged(
                    rows::load(&a.marks, &l.coin).unwrap_or_default(),
                    rows::load(&a.more, &l.coin).unwrap_or_default(),
                );
                *cache = Some((l.coin.clone(), Rows::new(&marks)));
            }
            let (_, rows) = cache.as_ref().context("no rows")?;
            lot_ways(prints, l, rows, turn.get(i).copied().flatten(), &cells)
        },
    )?;

    std::fs::create_dir_all(&a.out)?;
    std::fs::write(a.out.join("replay.tsv"), &replay)?;
    let counts = blind(&lots, &fine, &done, &names);
    std::fs::write(a.out.join("blind.tsv"), &counts)?;
    std::fs::write(a.out.join("exits.tsv"), exits(&lots, &fine, &done, &names))?;

    // one walk takes every way out under its own cell id; each way's own run directories carry the live cell's id
    let mut ids = HashMap::new();
    for (grid, stored) in a.runs.iter().enumerate() {
        let name = grid_dir(stored)?;
        let mut comb = String::new();
        for (i, (way, cell)) in cells.iter().enumerate() {
            let id = LIVE_ID + 100 + u32::try_from(i)?;
            ids.insert(i, id);
            let half = matches!(cell, Some((Cell::L4, _)));
            let mut own = String::new();
            for (l, d) in lots.iter().zip(&done).filter(|(l, _)| l.grid == grid) {
                let w = d.ways.get(i).context("no way")?.out;
                let _ = writeln!(comb, "{}", fill_row(&head, l, id, w, half)?);
                let _ = writeln!(own, "{}", fill_row(&head, l, LIVE_ID, w, half)?);
            }
            write_run(
                &a.out.join("v").join(way).join(&name),
                stored,
                &head,
                &own,
                true,
            )?;
        }
        write_run(&a.out.join("comb").join(&name), stored, &head, &comb, false)?;
    }
    let list: String = names
        .iter()
        .enumerate()
        .map(|(i, n)| format!("{}\t{n}\n", ids.get(&i).copied().unwrap_or(0)))
        .collect();
    std::fs::write(a.out.join("variants.tsv"), list)?;
    Ok(format!("{replay}{counts}"))
}
