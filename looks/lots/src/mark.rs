//! The words of the doubling's marks for the 166 days of 2025 and of its hard row (`kb/task/TK-1125/double-2025.md`; the critic's
//! section 6 of `tk1125-critic-2026-12-30-double-2.md`). A row is read against its base: $ over it, times it, and the row's own
//! largest fall.

use std::fmt::Write as _;

use anyhow::{ensure, Context, Result};

use crate::measure::pct;
use crate::report::made;
use crate::roads::Ground;
use crate::spec::Spec;

/// keep: at least this many times the base and this many $ over it.
const KEEP_X: f64 = 1.2;
const KEEP_OVER: f64 = 350.0;
const NEAR_X: f64 = 1.7;
const TWICE_X: f64 = 2.0;
/// no: under this many times the base, or a fall over this many % of the deposit.
const NO_X: f64 = 1.1;
const FALL: f64 = 11.0;
/// A base under this many $ has no ratio: the $ over it are read alone.
const BASE: f64 = 300.0;

/// Between `Keep` and `Twice` the order is the words' own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Word {
    No,
    Between,
    Keep,
    Near,
    Twice,
}

impl Word {
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Word::No => "no",
            Word::Between => "between",
            Word::Keep => "keep",
            Word::Near => "near",
            Word::Twice => "twice",
        }
    }
}

/// The word of a row that makes `usd` with a largest fall of `fall` % beside a base that makes `base` $.
#[must_use]
pub fn word(usd: f64, base: f64, fall: f64) -> Word {
    let x = (base >= BASE).then(|| usd / base);
    if fall > FALL || x.is_some_and(|x| x < NO_X) {
        return Word::No;
    }
    if usd - base < KEEP_OVER || x.is_some_and(|x| x < KEEP_X) {
        return Word::Between;
    }
    match x {
        Some(x) if x >= TWICE_X => Word::Twice,
        Some(x) if x >= NEAR_X => Word::Near,
        _ => Word::Keep,
    }
}

/// The word over the two readings, with all days and with some left out: a keep or better must hold both ways (the weaker one is
/// taken, and one that does not hold is «between»); a no or a between is read with all days in.
#[must_use]
pub fn both(all: Word, cut: Word) -> Word {
    match (all, cut) {
        (Word::No | Word::Between, _) => all,
        (_, Word::No | Word::Between) => Word::Between,
        _ => all.min(cut),
    }
}

/// `ROW|BASE` or `ROW|BASE|ROW_CUT|BASE_CUT`, rows by their names.
pub struct Pairing {
    row: String,
    base: String,
    cut: Option<(String, String)>,
}

impl Pairing {
    pub fn parse(text: &str) -> Result<Pairing> {
        let names: Vec<String> = text.split('|').map(|x| x.trim().to_owned()).collect();
        ensure!(
            matches!(names.len(), 2 | 4),
            "{text}: ROW|BASE or ROW|BASE|ROW|BASE"
        );
        let mut names = names.into_iter();
        let mut next = || names.next().unwrap_or_default();
        let (row, base) = (next(), next());
        let (a, b) = (next(), next());
        Ok(Pairing {
            row,
            base,
            cut: (!a.is_empty()).then_some((a, b)),
        })
    }
}

fn named<'s>(specs: &'s [Spec], name: &str) -> Result<&'s Spec> {
    specs
        .iter()
        .find(|s| s.name == name)
        .with_context(|| format!("no row named {name}"))
}

/// One reading of a row against its base: its line and its word.
fn read(
    out: &mut String,
    g: &Ground,
    specs: &[Spec],
    (row, base): (&str, &str),
    threads: usize,
) -> Result<Word> {
    let a = made(g, named(specs, row)?, threads)?;
    let b = made(g, named(specs, base)?, threads)?;
    let got = word(a.usd, b.usd, pct(a.fall));
    let _ = writeln!(
        out,
        "mark\t{}\t{row}\t{base}\tusd {:.1}\tbase {:.1}\tx {:.3}\tover {:.1}\tfall_pct {:.3}\t{}",
        g.name,
        a.usd,
        b.usd,
        a.usd / b.usd,
        a.usd - b.usd,
        pct(a.fall),
        got.text()
    );
    Ok(got)
}

/// The marks of every pairing on every range; `word` = the answer over both readings.
pub fn marks(
    grounds: &[Ground],
    specs: &[Spec],
    pairs: &[Pairing],
    threads: usize,
) -> Result<String> {
    let mut out = String::new();
    for p in pairs {
        for g in grounds {
            let all = read(&mut out, g, specs, (&p.row, &p.base), threads)?;
            let got = match &p.cut {
                None => all,
                Some((row, base)) => both(all, read(&mut out, g, specs, (row, base), threads)?),
            };
            let _ = writeln!(out, "word\t{}\t{}\t{}", g.name, p.row, got.text());
        }
    }
    Ok(out)
}

/// The hard row: above its base in $ or not.
pub fn hard(
    grounds: &[Ground],
    specs: &[Spec],
    pairs: &[Pairing],
    threads: usize,
) -> Result<String> {
    let mut out = String::new();
    for p in pairs {
        for g in grounds {
            let a = made(g, named(specs, &p.row)?, threads)?;
            let b = made(g, named(specs, &p.base)?, threads)?;
            let _ = writeln!(
                out,
                "hard\t{}\t{}\t{}\tusd {:.1}\tbase {:.1}\t{}",
                g.name,
                p.row,
                p.base,
                a.usd,
                b.usd,
                if a.usd > b.usd { "above" } else { "not above" }
            );
        }
    }
    Ok(out)
}
