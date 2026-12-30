//! `alpha-rows [--gate] [--one-deposit] [--against] [--check-sends] [--rows FILE] [--row SPEC]... [--extra] [--threads N] TABLE|DIR...`, the syntax of a row: `spec.rs`.

use std::path::{Path, PathBuf};
use std::time::Instant;

use alpha_rows::report::{beside, check_sends, gate, table};
use alpha_rows::roads::Ground;
use alpha_rows::spec::{file, parse, Spec};
use alpha_rows::table::{Sends, Table};
use anyhow::{bail, ensure, Context, Result};

const USAGE: &str = "alpha-rows [--gate] [--one-deposit] [--against] [--check-sends] [--rows FILE] [--row SPEC]... [--extra] [--threads N] TABLE|SENDS|DIR...\n\
SPEC: [name:] [v4|set|d4|dc|f] streams=v4,s,c life=20 room=1000 caps=S,C big=2 under=1 bigmax=500 brake=on|off \
marks=4,2,7,3.5 coin=off|4,-8 stop=limit|now road=4|3|life:0.6 missed=50 first=1 drop=A,B judge=send|fill apart=on|off resting=on|off rests=refuse|cancel";

struct Asked {
    gate: bool,
    one_deposit: bool,
    against: bool,
    check_sends: bool,
    extra: bool,
    specs: Vec<Spec>,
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
        specs: Vec::new(),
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
            "--extra" => out.extra = true,
            "--row" => out.specs.push(parse(&value()?)?),
            "--rows" => {
                let path = value()?;
                let text = std::fs::read_to_string(&path).with_context(|| path.clone())?;
                out.specs.extend(file(&text)?);
            }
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

fn main() -> Result<()> {
    let a = asked(std::env::args().skip(1))?;
    let start = Instant::now();
    // the tables of lots, and of sent orders (`sends-...`)
    let (sends, paths): (Vec<PathBuf>, Vec<PathBuf>) =
        files(&a.paths)?.into_iter().partition(|p| {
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
    eprintln!(
        "read {} tables in {:.1} s",
        paths.len(),
        start.elapsed().as_secs_f64()
    );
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
        let text = if a.against {
            beside(&grounds, &a.specs, a.threads)?
        } else {
            table(&grounds, &a.specs, a.threads, a.extra)?
        };
        print!("{text}");
    }
    eprintln!("wall {:.1} s", start.elapsed().as_secs_f64());
    ensure!(met, "the gate is not met");
    Ok(())
}
