//! `alpha-rows [--gate] [--one-deposit] [--against] [--check-sends] [--extra] [--trades] [--runs] [--rows FILE] [--row SPEC]... [--threads N] TABLE|SENDS|DIR...`, the syntax of a row: `spec.rs`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use alpha_rows::blows::{self, Blows};
use alpha_rows::mark::{hard, marks, Pairing};
use alpha_rows::report::{beside, check_sends, gate, in_runs, listed, table};
use alpha_rows::roads::Ground;
use alpha_rows::spec::{file, parse, Spec};
use alpha_rows::table::{Sends, Table};
use anyhow::{bail, ensure, Context, Result};

const USAGE: &str = "alpha-rows [--gate] [--one-deposit] [--against] [--check-sends] [--extra] [--trades] [--rows FILE] [--row SPEC]... \
[--blows DIR]... [--mark ROW|BASE[|ROW|BASE]]... [--print TABLE|DIR]... [--hard ROW|BASE[|ROW|BASE]]... [--threads N] TABLE|SENDS|DIR...\n\
SPEC: [name:] [v4|set|d4|dc|f] streams=v4,s,c life=20 room=1000 caps=S,C big=2 under=1 bigmax=500 brake=on|off \
marks=4,2,7,3.5 coin=off|4,-8 stop=limit|now road=4|3|life:0.6 missed=50 first=1 drop=A,B cut=2025-10-10,2025-10-11 busy=3:8|won \
blind=drop|keep judge=send|fill apart=on|off resting=on|off rests=refuse|cancel beside=off|room|pair\n\
beside= (default off): version 4 goes beside a stick of its coin and side at the room left (pair: and the two risk no more \
than its own order); needs --blows, the directories of the engine's order lists (`sn/p<grid>/blow-orders.tsv`)\n\
resting=on (default off): every sent order holds its room and coin; needs the sends- table of the flight, judge=send, apart=on, \
road=3|4|6|8, and no missed= or first=; rests=refuse (default) or cancel\n\
--print: the same ranges with the empty-book lots at their print, read by the marks";

struct Asked {
    gate: bool,
    one_deposit: bool,
    against: bool,
    check_sends: bool,
    extra: bool,
    trades: bool,
    runs: bool,
    specs: Vec<Spec>,
    marks: Vec<Pairing>,
    hard: Vec<Pairing>,
    print: Vec<PathBuf>,
    blows: Vec<PathBuf>,
    threads: usize,
    paths: Vec<PathBuf>,
}

fn asked(mut words: impl Iterator<Item = String>) -> Result<Asked> {
    let mut out = Asked {
        gate: false,
        one_deposit: false,
        against: false,
        check_sends: false,
        extra: false,
        trades: false,
        runs: false,
        specs: Vec::new(),
        marks: Vec::new(),
        hard: Vec::new(),
        print: Vec::new(),
        blows: Vec::new(),
        threads: std::thread::available_parallelism().map_or(1, std::num::NonZero::get),
        paths: Vec::new(),
    };
    while let Some(w) = words.next() {
        let mut value = || words.next().with_context(|| format!("{w}: no value"));
        match w.as_str() {
            "--gate" => out.gate = true,
            "--one-deposit" => out.one_deposit = true,
            "--against" => out.against = true,
            "--check-sends" => out.check_sends = true,
            "--print" => out.print.push(PathBuf::from(value()?)),
            "--blows" => out.blows.push(PathBuf::from(value()?)),
            "--extra" => out.extra = true,
            "--trades" => out.trades = true,
            "--runs" => out.runs = true,
            "--row" => out.specs.push(parse(&value()?)?),
            "--rows" => {
                let path = value()?;
                let text = std::fs::read_to_string(&path).with_context(|| path.clone())?;
                out.specs.extend(file(&text)?);
            }
            "--mark" => out.marks.push(Pairing::parse(&value()?)?),
            "--hard" => out.hard.push(Pairing::parse(&value()?)?),
            "--threads" => out.threads = value()?.parse()?,
            x if x.starts_with("--") => bail!("{x}?\n{USAGE}"),
            _ => out.paths.push(PathBuf::from(w)),
        }
    }
    ensure!(
        !out.paths.is_empty() && (out.gate || out.check_sends || !out.specs.is_empty()),
        "{USAGE}"
    );
    Ok(out)
}

fn files(paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for p in paths {
        if !p.is_dir() {
            out.push(p.clone());
            continue;
        }
        for entry in std::fs::read_dir(p)? {
            let at = entry?.path();
            if at.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                (n.starts_with("lots-") || n.starts_with("sends-")) && n.ends_with(".tsv.zst")
            }) {
                out.push(at);
            }
        }
    }
    out.sort();
    ensure!(!out.is_empty(), "no tables");
    Ok(out)
}

/// The tables of the paths, a ground a range: the lots', and the sent orders' (`sends-...`) beside them.
fn load(paths: &[PathBuf]) -> Result<Vec<Ground>> {
    let (sends, paths): (Vec<PathBuf>, Vec<PathBuf>) = files(paths)?.into_iter().partition(|p| {
        p.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("sends-"))
    });
    let tables = std::thread::scope(|scope| {
        let running: Vec<_> = paths
            .iter()
            .map(|p| scope.spawn(move || Table::read(Path::new(p))))
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow::anyhow!("a read failed"))?)
            .collect::<Result<Vec<_>>>()
    })?;
    let mut grounds = Ground::of(tables)?;
    let sends = sends
        .iter()
        .map(|p| Sends::read(p))
        .collect::<Result<Vec<_>>>()?;
    Ground::with_sends(&mut grounds, sends)?;
    Ok(grounds)
}

fn main() -> Result<()> {
    let a = asked(std::env::args().skip(1))?;
    let start = Instant::now();
    let mut grounds = load(&a.paths)?;
    let mut blows = Blows::new();
    for dir in &a.blows {
        blows::read(dir, &mut blows)?;
    }
    let blows = Arc::new(blows);
    for g in &mut grounds {
        g.blows = Arc::clone(&blows);
    }
    eprintln!("read in {:.1} s", start.elapsed().as_secs_f64());
    let mut met = true;
    if a.check_sends {
        let (text, all) = check_sends(&grounds);
        print!("{text}");
        met = all;
    }
    if a.gate {
        let (text, all) = gate(&grounds, a.threads)?;
        print!("{text}");
        met &= all;
    }
    if !a.specs.is_empty() {
        // the gate is read range by range; the rows after it
        let grounds = if a.one_deposit {
            vec![Ground::join(grounds)?]
        } else {
            grounds
        };
        // `--against`: the lots of the first row beside every other row, in place of the rows' table
        let mut text = if a.against {
            beside(&grounds, &a.specs, a.threads)?
        } else {
            table(&grounds, &a.specs, a.threads, a.extra)?
        };
        let print = if a.print.is_empty() {
            None
        } else {
            let mut print = load(&a.print)?;
            // the rows beside a stick need the blows at the print as well
            for g in &mut print {
                g.blows = Arc::clone(&blows);
            }
            Some(if a.one_deposit {
                vec![Ground::join(print)?]
            } else {
                print
            })
        };
        text.push_str(&marks(
            &grounds,
            print.as_deref(),
            &a.specs,
            &a.marks,
            a.threads,
        )?);
        text.push_str(&hard(&grounds, &a.specs, &a.hard, a.threads)?);
        if a.trades {
            text.push_str(&listed(&grounds, &a.specs, a.threads)?);
        }
        if a.runs {
            text.push_str(&in_runs(&grounds, &a.specs, a.threads)?);
        }
        // one print at the end: a run that dies has said no figure
        print!("{text}");
    }
    eprintln!("wall {:.1} s", start.elapsed().as_secs_f64());
    ensure!(met, "the gate is not met");
    Ok(())
}
