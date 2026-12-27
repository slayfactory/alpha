//! `book stop-news` (TK-1125, H-536): the stop is not sent before the news of the fill, `n` ms after it. A stopped lot whose trigger
//! (`t_out_ms` less `mx_stop_gap_ms` of `macd-shape.tsv`) stands before the position's last fill + `n` leaves at the first print of the
//! exit's aggressor from that moment + the order's flight; the run's slippage is kept. Writes the run directories again with these
//! exits, so the walk and the readers run on them unchanged; a moved row's `mfe_bps` / `mae_bps` are counted again over its new life. A signal
//! between the two exits is not asked. No money printed.

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use super::risktables::par_map;
use super::stopat::{gaps, Key, HOW_STOP};
use super::tsv;
use crate::wickentry::engine::excursion;
use crate::wickentry::walk::{exit_side_ok, taker_fill_at_bm, TakerFill};
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::CoinTape;

/// the tape kept after the latest exit asked
const AFTER_MS: i64 = 600_000;

/// `id:from:news:lat`: the rows of cell `from` as cell `id`, its stops not sent before fill + `news`, the stop's order `lat` ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellCopy {
    pub id: u32,
    pub from: u32,
    pub news: i64,
    pub lat: i64,
}

pub fn parse_copies(specs: &[String]) -> Result<Vec<CellCopy>> {
    specs
        .iter()
        .map(|s| {
            let f: Vec<&str> = s.split(':').collect();
            let [id, from, news, lat] = f.as_slice() else {
                anyhow::bail!("--cell {s}: id:from:news:lat");
            };
            let copy = CellCopy {
                id: tsv::parse(id)?,
                from: tsv::parse(from)?,
                news: tsv::parse(news)?,
                lat: tsv::parse(lat)?,
            };
            ensure!(
                copy.news >= 0 && copy.lat > 0,
                "--cell {s}: news >= 0, lat > 0"
            );
            Ok(copy)
        })
        .collect()
}

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub copies: Vec<CellCopy>,
    pub ticks: PathBuf,
    pub out: PathBuf,
    pub threads: usize,
}

/// The prints around one stopped lot.
pub struct Prints<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
    pub bm: &'a [bool],
}

/// The stored exit of a stopped lot.
#[derive(Clone, Copy, Debug)]
pub struct Stored {
    pub sd: f64,
    pub trigger: i64,
    pub t_out: i64,
    pub p_out: f64,
}

/// The new exit of a stopped lot: `None` = the robot knew of the fill (`known`) by the trigger. The second value: the run's own fill
/// from the trigger is not the stored `t_out`.
pub fn moved_exit(
    tape: &Prints<'_>,
    s: Stored,
    known: i64,
    lat: i64,
) -> Result<(Option<(i64, f64)>, bool)> {
    let Prints { t, p, bm } = *tape;
    let k = t.partition_point(|&v| v < s.trigger);
    ensure!(
        t.get(k) == Some(&s.trigger),
        "{}: no print at the stop's trigger",
        s.trigger
    );
    let tf = TakerFill {
        delay_ms: lat,
        slip: 0.0,
        standing: false,
    };
    let last = t.len() - 1;
    let own = taker_fill_at_bm(t, p, k, s.sd, &tf, Some(bm)).map_or(last, |f| f.0);
    let off = t.get(own) != Some(&s.t_out);
    if s.trigger >= known {
        return Ok((None, off));
    }
    let slip = s.sd * (p.get(own).context("no print")? - s.p_out);
    let from = t.partition_point(|&v| v < known + lat).max(k);
    let m = (from..t.len())
        .find(|&q| exit_side_ok(Some(bm), q, s.sd))
        .unwrap_or(last);
    let at = (
        *t.get(m).context("no print")?,
        p.get(m).context("no print")? - s.sd * slip,
    );
    Ok((Some(at), off))
}

/// The lot's best and worst move over its life, bps of its price in, from 0, by the engine's own measure (`engine::excursion`): from its
/// fill print (the first print of the fill's ms strictly beyond its price on the side that fills it, `blow.rs`'s rule) to the print of its way
/// out at `out` (the first print of the exit's aggressor in that ms from the fill on, else the last print of the ms).
pub fn life_moves(
    tape: &Prints<'_>,
    sd: f64,
    t_in: i64,
    p_in: f64,
    out: i64,
) -> Result<(f64, f64)> {
    let Prints { t, p, bm } = *tape;
    let ms = |at: i64, from: usize| (from..t.len()).take_while(move |&q| t.get(q) == Some(&at));
    let first = t.partition_point(|&v| v < t_in);
    ensure!(t.get(first) == Some(&t_in), "{t_in}: no print at the fill");
    let beyond = |q: usize| p.get(q).is_some_and(|&x| sd * (p_in - x) > p_in * 1e-12);
    // the aggressor that fills a resting entry is the one the lot's taker exit shares
    let fill = ms(t_in, first)
        .find(|&q| beyond(q) && exit_side_ok(Some(bm), q, sd))
        .or_else(|| ms(t_in, first).find(|&q| beyond(q)))
        .unwrap_or(first);
    let from = t.partition_point(|&v| v < out).max(fill);
    ensure!(t.get(from) == Some(&out), "{out}: no print at the way out");
    let end = ms(out, from)
        .find(|&q| exit_side_ok(Some(bm), q, sd))
        .or_else(|| ms(out, from).last())
        .unwrap_or(from);
    let (t, p) = (
        t.get(fill..).context("no print")?,
        p.get(fill..).context("no print")?,
    );
    Ok(excursion(t, p, 0, 0, sd, p_in, end - fill, None))
}

/// One row of `fills.tsv` of a cell that is copied.
struct Row {
    file: usize,
    key: Key,
    fields: Vec<String>,
    sd: f64,
    t_in: i64,
    p_in: f64,
    t_out: i64,
    p_out: f64,
    how: u8,
    net_bps: f64,
    net_usd: f64,
    /// `mfe_bps`, `mae_bps`
    moves: (f64, f64),
}

/// `fills.tsv` of one grid: its head, the rows that stay as they are.
struct Grid {
    head: Vec<String>,
    kept: Vec<String>,
}

/// The lines of a table as they are, and its head.
fn lines_of(path: &Path) -> Result<(Vec<String>, Vec<String>)> {
    let (head, lines) = tsv::open(path)?;
    Ok((head, lines.collect::<std::io::Result<_>>()?))
}

fn place(head: &[String], name: &str) -> Result<usize> {
    head.iter()
        .position(|h| h == name)
        .with_context(|| format!("no column {name}"))
}

fn cell_of(line: &str, at: usize) -> Result<u32> {
    tsv::parse(line.split('\t').nth(at).context("short line")?)
}

fn read_grid(file: usize, path: &Path, copies: &[CellCopy], rows: &mut Vec<Row>) -> Result<Grid> {
    let (head, parts) = lines_of(&path.with_file_name("fills-parts.tsv"))?;
    let cell = place(&head, "cell")?;
    for line in &parts {
        let own = cell_of(line, cell)?;
        ensure!(
            !copies.iter().any(|c| c.from == own),
            "a part exit of cell {own}: not handled"
        );
    }
    let (head, lines) = lines_of(path)?;
    let at = tsv::places(
        &head,
        [
            "cell", "phase", "job", "coin", "pos", "lot", "sd", "how", "t_in_ms", "p_in",
            "t_out_ms", "p_out", "net_bps", "net_usd", "mfe_bps", "mae_bps",
        ],
    )?;
    let mut kept = Vec::new();
    for line in lines {
        let [cell, phase, job, coin, pos, lot, sd, how, t_in, p_in, t_out, p_out, net_bps, net_usd, mfe, mae] =
            tsv::fields(&line, &at)?;
        let own: u32 = tsv::parse(cell)?;
        if copies.iter().any(|c| c.from == own) {
            rows.push(Row {
                file,
                key: (
                    file,
                    own,
                    phase.into(),
                    job.into(),
                    coin.into(),
                    pos.into(),
                    lot.into(),
                ),
                sd: tsv::parse(sd)?,
                t_in: tsv::parse(t_in)?,
                p_in: tsv::parse(p_in)?,
                t_out: tsv::parse(t_out)?,
                p_out: tsv::parse(p_out)?,
                how: tsv::parse(how)?,
                net_bps: tsv::parse(net_bps)?,
                net_usd: tsv::parse(net_usd)?,
                moves: (tsv::parse(mfe)?, tsv::parse(mae)?),
                fields: line.split('\t').map(str::to_string).collect(),
            });
        }
        if !copies.iter().any(|c| c.id == own) {
            kept.push(line);
        }
    }
    Ok(Grid { head, kept })
}

/// A position: the lot's key without the lot.
fn position(r: &Row) -> (usize, u32, &str, &str, &str, &str) {
    let k = &r.key;
    (k.0, k.1, &k.2, &k.3, &k.4, &k.5)
}

/// The new exit of one stopped row as one copy.
struct Exit {
    row: usize,
    id: u32,
    at: Option<(i64, f64)>,
    off: bool,
    /// the moves over the new life, when the exit moved
    moves: Option<(f64, f64)>,
    /// the same count over the run's own exit is not the run's `mfe_bps` / `mae_bps`
    unlike: bool,
}

fn exits(args: &Args, rows: &[Row], gaps: &HashMap<Key, i64>) -> Result<Vec<Exit>> {
    // the position's last fill: the stop is watched from it
    let mut armed = HashMap::new();
    for r in rows {
        let at = armed.entry(position(r)).or_insert(r.t_in);
        *at = r.t_in.max(*at);
    }
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        if r.how == HOW_STOP {
            by.entry(&r.key.4).or_default().push(i);
        }
    }
    let coins: Vec<(&str, Vec<usize>)> = by.into_iter().collect();
    let max = args
        .copies
        .iter()
        .map(|c| c.news + c.lat)
        .max()
        .unwrap_or(0);
    let done = par_map(&coins, args.threads, |(coin, of)| -> Result<Vec<Exit>> {
        let last_day = of
            .iter()
            .filter_map(|&i| rows.get(i))
            .map(|r| (r.t_out + max + AFTER_MS).div_euclid(86_400_000))
            .max()
            .unwrap_or(0);
        let mut tape = CoinTape::with_last_day(&args.ticks, coin, last_day);
        let mut of = of.clone();
        of.sort_by_key(|&i| rows.get(i).map_or(0, |r| r.t_in));
        let mut out = Vec::new();
        for i in of {
            let r = rows.get(i).context("no row")?;
            let gap = *gaps.get(&r.key).with_context(|| {
                format!("{coin} at {}: a stop with no gap in macd-shape.tsv", r.t_in)
            })?;
            let (slice, _, bm) =
                tape.slice_usd_bm(r.t_in - 1_000, r.t_out + max + AFTER_MS, r.t_in);
            ensure!(
                slice.ok && !slice.t.is_empty(),
                "{coin} at {}: no tape",
                r.t_in
            );
            let p: Vec<f64> = slice.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
            let prints = Prints {
                t: &slice.t,
                p: &p,
                bm: &bm,
            };
            let stored = Stored {
                sd: r.sd,
                trigger: r.t_out - gap,
                t_out: r.t_out,
                p_out: r.p_out,
            };
            let arm = *armed.get(&position(r)).context("no position")?;
            let life = |out: i64| {
                life_moves(&prints, r.sd, r.t_in, r.p_in, out)
                    .with_context(|| format!("{coin} at {}", r.t_in))
            };
            let kept = life(r.t_out)?;
            let unlike =
                kept.0.to_bits() != r.moves.0.to_bits() || kept.1.to_bits() != r.moves.1.to_bits();
            for c in args.copies.iter().filter(|c| c.from == r.key.1) {
                let (at, off) = moved_exit(&prints, stored, arm + c.news, c.lat)
                    .with_context(|| format!("{coin} at {}", r.t_in))?;
                out.push(Exit {
                    standing: None,
                    row: i,
                    id: c.id,
                    at,
                    off,
                    moves: at.map(|(t, _)| life(t)).transpose()?,
                    unlike,
                });
            }
        }
        Ok(out)
    });
    let mut out = Vec::new();
    for d in done {
        out.extend(d?);
    }
    Ok(out)
}

/// The new exit of a row and its moves over the new life.
type Way = (i64, f64, f64, f64);

/// The fields of a row as a copy: its cell, and its exit when it moved.
fn copied(head: &[String], r: &Row, id: u32, at: Option<Way>) -> Result<String> {
    let mut f = r.fields.clone();
    let mut set = |name: &str, v: String| -> Result<()> {
        *f.get_mut(place(head, name)?).context("short line")? = v;
        Ok(())
    };
    set("cell", id.to_string())?;
    if let Some((t, p, mfe, mae)) = at {
        let shift = r.sd * (p - r.p_out) / r.p_in * 1e4;
        let size = if r.net_bps.abs() > 1e-6 {
            r.net_usd / r.net_bps * 1e4
        } else {
            500.0
        };
        set("t_out_ms", t.to_string())?;
        set("p_out", p.to_string())?;
        set("net_bps", (r.net_bps + shift).to_string())?;
        set("net_usd", (r.net_usd + size * shift * 1e-4).to_string())?;
        set("mfe_bps", mfe.to_string())?;
        set("mae_bps", mae.to_string())?;
    }
    Ok(f.join("\t"))
}

/// The file again, each row of a copied cell once a copy (under the copy's id), the other cells' rows as they are.
fn copy_rows(from: &Path, to: &Path, copies: &[CellCopy]) -> Result<()> {
    let (head, lines) = lines_of(from)?;
    let cell = place(&head, "cell")?;
    let mut text = head.join("\t");
    text.push('\n');
    for line in &lines {
        let own = cell_of(line, cell)?;
        if !copies.iter().any(|c| c.id == own) {
            text.push_str(line);
            text.push('\n');
        }
        for c in copies.iter().filter(|c| c.from == own) {
            let id = c.id.to_string();
            let mut fields: Vec<&str> = line.split('\t').collect();
            *fields.get_mut(cell).context("short line")? = &id;
            text.push_str(&fields.join("\t"));
            text.push('\n');
        }
    }
    std::fs::write(to, text).with_context(|| format!("write {}", to.display()))
}

pub fn run(args: &Args) -> Result<()> {
    let files: Vec<PathBuf> = args.runs.iter().map(|d| d.join("fills.tsv")).collect();
    let gaps = gaps(&files)?;
    let mut rows = Vec::new();
    let mut grids = Vec::new();
    for (file, path) in files.iter().enumerate() {
        grids.push(read_grid(file, path, &args.copies, &mut rows)?);
    }
    let moved = exits(args, &rows, &gaps)?;
    let at: HashMap<(usize, u32), Way> = moved
        .iter()
        .filter_map(|e| {
            let ((t, p), (mfe, mae)) = (e.at?, e.moves?);
            Some(((e.row, e.id), (t, p, mfe, mae)))
        })
        .collect();
    for (file, (dir, grid)) in args.runs.iter().zip(&grids).enumerate() {
        let to = args
            .out
            .join(dir.file_name().context("a run directory with no name")?);
        std::fs::create_dir_all(&to)?;
        let mut text = grid.head.join("\t");
        text.push('\n');
        for line in &grid.kept {
            text.push_str(line);
            text.push('\n');
        }
        for c in &args.copies {
            for (i, r) in rows.iter().enumerate() {
                if r.file == file && r.key.1 == c.from {
                    text.push_str(&copied(&grid.head, r, c.id, at.get(&(i, c.id)).copied())?);
                    text.push('\n');
                }
            }
        }
        std::fs::write(to.join("fills.tsv"), text)?;
        // `rr-lots.tsv` too: the reader takes each lot's way out from it (its exit time is not read back)
        for name in [
            "blow-orders.tsv",
            "cells.tsv",
            "fills-parts.tsv",
            "rr-lots.tsv",
        ] {
            copy_rows(&dir.join(name), &to.join(name), &args.copies)?;
        }
    }
    println!(
        "cell from news_ms lat_ms stop_lots sent_later exit_moved own_fill_not_stored moves_not_as_stored"
    );
    for c in &args.copies {
        let of: Vec<&Exit> = moved.iter().filter(|e| e.id == c.id).collect();
        let later = of
            .iter()
            .filter(|e| {
                e.at.is_some_and(|(t, _)| rows.get(e.row).is_some_and(|r| r.t_out != t))
            })
            .count();
        println!(
            "{} {} {} {} {} {} {later} {} {}",
            c.id,
            c.from,
            c.news,
            c.lat,
            of.len(),
            of.iter().filter(|e| e.at.is_some()).count(),
            of.iter().filter(|e| e.off).count(),
            of.iter().filter(|e| e.unlike).count()
        );
    }
    Ok(())
}

#[cfg(test)]
#[path = "stopnews_tests.rs"]
mod tests;
