//! `alpha-rows [--gate] [--one-deposit] [--against] [--extra] [--rows FILE] [--row SPEC]... [--threads N] TABLE|DIR...`, the syntax of a row: `spec.rs`.

use std::path::{Path, PathBuf};
use std::time::Instant;

use alpha_rows::mark::{hard, marks, Pairing};
use alpha_rows::report::{beside, gate, table};
use alpha_rows::roads::Ground;
use alpha_rows::spec::{file, parse, Spec};
use alpha_rows::table::Table;
use anyhow::{bail, ensure, Context, Result};

const USAGE: &str = "alpha-rows [--gate] [--one-deposit] [--against] [--extra] [--rows FILE] [--row SPEC]... \
[--mark ROW|BASE[|ROW|BASE]]... [--print TABLE|DIR]... [--hard ROW|BASE[|ROW|BASE]]... [--threads N] TABLE|DIR...\n\
SPEC: [name:] [v4|set|d4|dc|f] streams=v4,s,c life=20 room=1000 caps=S,C big=2 under=1 bigmax=500 brake=on|off \
marks=4,2,7,3.5 coin=off|4,-8 stop=limit|now road=4|3|life:0.6 missed=50 first=1 drop=A,B cut=2025-10-10,2025-10-11 \
blind=drop|keep judge=send|fill apart=on|off\n\
--print: the same ranges with the empty-book lots at their print, read by the marks";

struct Asked {
    gate: bool,
    one_deposit: bool,
    against: bool,
    extra: bool,
    specs: Vec<Spec>,
    marks: Vec<Pairing>,
    hard: Vec<Pairing>,
    print: Vec<PathBuf>,
    threads: usize,
    paths: Vec<PathBuf>,
}

fn asked(mut words: impl Iterator<Item = String>) -> Result<Asked> {
    let mut out = Asked {
        gate: false,
        one_deposit: false,
        against: false,
        extra: false,
        specs: Vec::new(),
        marks: Vec::new(),
        hard: Vec::new(),
        print: Vec::new(),
        threads: std::thread::available_parallelism().map_or(1, std::num::NonZero::get),
        paths: Vec::new(),
    };
    while let Some(w) = words.next() {
        let mut value = || words.next().with_context(|| format!("{w}: no value"));
        match w.as_str() {
            "--gate" => out.gate = true,
            "--one-deposit" => out.one_deposit = true,
            "--against" => out.against = true,
            "--print" => out.print.push(PathBuf::from(value()?)),
            "--extra" => out.extra = true,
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
        !out.paths.is_empty() && (out.gate || !out.specs.is_empty()),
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
            if at
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("lots-") && n.ends_with(".tsv.zst"))
            {
                out.push(at);
            }
        }
    }
    out.sort();
    ensure!(!out.is_empty(), "no tables");
    Ok(out)
}

/// The tables of the paths, a ground a range.
fn load(paths: &[PathBuf]) -> Result<Vec<Ground>> {
    let paths = files(paths)?;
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
    Ground::of(tables)
}

fn main() -> Result<()> {
    let a = asked(std::env::args().skip(1))?;
    let start = Instant::now();
    let grounds = load(&a.paths)?;
    eprintln!("read in {:.1} s", start.elapsed().as_secs_f64());
    let mut met = true;
    if a.gate {
        let (text, all) = gate(&grounds, a.threads)?;
        print!("{text}");
        met = all;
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
            let print = load(&a.print)?;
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
        // one print at the end: a run that dies has said no figure
        print!("{text}");
    }
    eprintln!("wall {:.1} s", start.elapsed().as_secs_f64());
    ensure!(met, "the gate is not met");
    Ok(())
}
