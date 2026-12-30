//! The words of the doubling's marks for the 166 days of 2025 and of its hard row (`kb/task/TK-1125/double-2025.md`; the critic's
//! `tk1125-critic-2026-12-30-double-2025.md`, section 1). A row is read against its base: $ over it, times it, and the row's own
//! largest fall; a word holds over every reading it is made of.

use std::fmt::Write as _;

use anyhow::{ensure, Context, Result};

use crate::measure::pct;
use crate::report::read;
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
/// A pass = keep or better with a small fall: the largest fall and the bad case (% of the deposit) no higher, the mean winning
/// lot over the mean losing one no lower.
const SMALL_FALL: f64 = 8.5;
const SMALL_BAD: f64 = 9.0;
const REWARD: f64 = 1.8;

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
            Word::Between => "too few days",
            Word::Keep => "keep",
            Word::Near => "near",
            Word::Twice => "twice",
        }
    }
}

/// The word of a row that makes `usd` with a largest fall of `fall` % beside a base that makes `base` $.
#[must_use]
pub fn word(usd: f64, base: f64, fall: f64) -> Word {
    if fall > FALL || usd <= 0.0 {
        return Word::No;
    }
    let over = usd - base;
    if base < BASE {
        return match over {
            x if x <= 0.0 => Word::No,
            x if x >= KEEP_OVER => Word::Keep,
            _ => Word::Between,
        };
    }
    let x = usd / base;
    match x {
        _ if x < NO_X => Word::No,
        _ if x < KEEP_X || over < KEEP_OVER => Word::Between,
        _ if x >= TWICE_X => Word::Twice,
        _ if x >= NEAR_X => Word::Near,
        _ => Word::Keep,
    }
}

/// What made a no of the same three figures.
#[must_use]
pub fn cause(usd: f64, base: f64, fall: f64) -> &'static str {
    if fall > FALL {
        "fall over 11 %"
    } else if base >= BASE {
        "under version 4 x 1.1"
    } else if usd <= 0.0 {
        "at or under 0 $"
    } else {
        "at or under version 4"
    }
}

/// The word over the two readings, with all days and with some left out: a keep or better must hold both ways (the weaker one is
/// taken, and one that does not hold is «too few days»); a no or a too few days is read with all days in.
#[must_use]
pub fn both(all: Word, cut: Word) -> Word {
    match (all, cut) {
        (Word::No | Word::Between, _) => all,
        (_, Word::No | Word::Between) => Word::Between,
        _ => all.min(cut),
    }
}

/// Two readings of the tables: both keep or better = the weaker; both no = no; anything else = too few days.
#[must_use]
pub fn join(a: Word, b: Word) -> Word {
    match (a, b) {
        (Word::No, Word::No) => Word::No,
        (x, y) if x >= Word::Keep && y >= Word::Keep => x.min(y),
        _ => Word::Between,
    }
}

/// What is said after a keep, near or twice, over the readings the word is made of (each with its name): a fall or a bad case
/// over its line is said with the reading that missed by most; else a reward under its line with its worst reading; else a pass.
pub(crate) fn after(readings: &[(String, Sides)]) -> String {
    let over = |s: &Sides| (s.fall / SMALL_FALL).max(s.bad / SMALL_BAD);
    let worst_fall = readings
        .iter()
        .max_by(|a, b| over(&a.1).total_cmp(&over(&b.1)));
    let worst_reward = readings
        .iter()
        .min_by(|a, b| a.1.reward.total_cmp(&b.1.reward));
    let (Some((on, s)), Some((reward_on, r))) = (worst_fall, worst_reward) else {
        return String::new();
    };
    let falls = format!(
        "fall {:.2} vs version 4 {:.2} %, bad case {:.2} vs {:.2} %",
        s.fall, s.base_fall, s.bad, s.base_bad
    );
    if s.fall > SMALL_FALL || s.bad > SMALL_BAD {
        let missed: Vec<String> = [
            (s.fall > SMALL_FALL).then(|| format!("fall over {SMALL_FALL} %")),
            (s.bad > SMALL_BAD).then(|| format!("bad case over {SMALL_BAD} %")),
        ]
        .into_iter()
        .flatten()
        .collect();
        return format!(
            "more $, the fall is not small: {} on {on}; {falls}: not a pass",
            missed.join(" and ")
        );
    }
    if r.reward < REWARD {
        return format!(
            "more $ at a small fall, risk / reward {:.2} against version 4's {:.2}, under the frame's {REWARD} ({reward_on}; {falls}): not a pass",
            r.reward, r.base_reward
        );
    }
    format!(
        "a pass: {falls}, risk / reward {:.2} against {:.2}",
        r.reward, r.base_reward
    )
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

    /// (row, base) of every day, then of the days with some left out.
    fn readings(&self) -> impl Iterator<Item = (&str, &str)> {
        std::iter::once((self.row.as_str(), self.base.as_str()))
            .chain(self.cut.iter().map(|(a, b)| (a.as_str(), b.as_str())))
    }
}

/// The row of a name; `blind` = without the lots whose send had no picture of the book.
fn named(specs: &[Spec], name: &str, blind: bool) -> Result<Spec> {
    let mut spec = specs
        .iter()
        .find(|s| s.name == name)
        .with_context(|| format!("no row named {name}"))?
        .clone();
    spec.blind |= blind;
    Ok(spec)
}

/// A row's figures and its base's: $, largest fall %, bad case %, the mean winning lot over the mean losing one.
#[derive(Clone, Copy, Default)]
pub(crate) struct Sides {
    pub(crate) usd: f64,
    pub(crate) base: f64,
    pub(crate) fall: f64,
    pub(crate) base_fall: f64,
    pub(crate) bad: f64,
    pub(crate) base_bad: f64,
    pub(crate) reward: f64,
    pub(crate) base_reward: f64,
}

fn sides(g: &Ground, a: &Spec, b: &Spec, threads: usize) -> Result<Sides> {
    let (a, b) = (read(g, a, threads)?, read(g, b, threads)?);
    let (x, y) = (a.measure.sides[0], b.measure.sides[0]);
    Ok(Sides {
        usd: x.usd,
        base: y.usd,
        fall: pct(x.fall),
        base_fall: pct(y.fall),
        bad: pct(a.bad[0]),
        base_bad: pct(b.bad[0]),
        reward: x.reward,
        base_reward: y.reward,
    })
}

fn line(out: &mut String, start: &str, s: Sides) {
    let _ = write!(
        out,
        "{start}\tusd {:.1}\tbase {:.1}\tx {:.3}\tover {:.1}\tfall_pct {:.3}\tbase_fall_pct {:.3}\tbad_pct {:.3}\tbase_bad_pct {:.3}\trisk_reward {:.3}\tbase_risk_reward {:.3}",
        s.usd,
        s.base,
        s.usd / s.base,
        s.usd - s.base,
        s.fall,
        s.base_fall,
        s.bad,
        s.base_bad,
        s.reward,
        s.base_reward
    );
}

/// The word of one pairing on one range, every reading printed: the tables as they are and, where given, those with the
/// empty-book lots at their print; each with every lot and without those sent with no picture of the book; each with all days
/// and with some left out.
fn mark(
    out: &mut String,
    sets: &[(&str, &Ground)],
    specs: &[Spec],
    pair: &Pairing,
    threads: usize,
) -> Result<()> {
    let mut got: Option<Word> = None;
    // every reading by its name; the first one, with all days in, says the cause of a no
    let mut readings: Vec<(String, Sides)> = Vec::new();
    for &(set, g) in sets {
        for blind in [false, true] {
            let mut word_of = None;
            for (row, base) in pair.readings() {
                let s = sides(
                    g,
                    &named(specs, row, blind)?,
                    &named(specs, base, blind)?,
                    threads,
                )?;
                let w = word(s.usd, s.base, s.fall);
                let lots = if blind { "pictured" } else { "all lots" };
                readings.push((format!("{set}, {lots}, {row}"), s));
                line(
                    out,
                    &format!("mark\t{}\t{set}\t{lots}\t{row}\t{base}", g.name),
                    s,
                );
                let why = match w {
                    Word::No => cause(s.usd, s.base, s.fall),
                    _ => "",
                };
                let _ = writeln!(out, "\t{}\t{why}", w.text());
                word_of = Some(word_of.map_or(w, |all| both(all, w)));
            }
            let w = word_of.context("no reading")?;
            got = Some(got.map_or(w, |x| join(x, w)));
        }
    }
    let got = got.context("no tables")?;
    let s = readings.first().context("no reading")?.1;
    let range = sets.first().map_or("", |x| x.1.name.as_str());
    let _ = write!(out, "word\t{range}\t{}\t{}", pair.row, got.text());
    let _ = match got {
        Word::No => writeln!(
            out,
            "\t{}; version 4's fall {:.2} %",
            cause(s.usd, s.base, s.fall),
            s.base_fall
        ),
        Word::Between => writeln!(out),
        _ => writeln!(out, "\t{}", after(&readings)),
    };
    Ok(())
}

/// The range of the same name in the second set of tables.
fn twin<'g>(print: &'g [Ground], name: &str) -> Result<&'g Ground> {
    print
        .iter()
        .find(|g| g.name == name)
        .with_context(|| format!("{name}: not in the tables at the print"))
}

/// The marks of every pairing on every range; `word` = the answer over every reading.
pub fn marks(
    grounds: &[Ground],
    print: Option<&[Ground]>,
    specs: &[Spec],
    pairs: &[Pairing],
    threads: usize,
) -> Result<String> {
    let mut out = String::new();
    for p in pairs {
        for g in grounds {
            let mut sets = vec![("charged", g)];
            if let Some(print) = print {
                sets.push(("at print", twin(print, &g.name)?));
            }
            mark(&mut out, &sets, specs, p, threads)?;
        }
    }
    Ok(out)
}

/// The hard row: above its base in $ with a fall of 11 % or less, in every reading of the pairing.
pub fn hard(
    grounds: &[Ground],
    specs: &[Spec],
    pairs: &[Pairing],
    threads: usize,
) -> Result<String> {
    let mut out = String::new();
    for p in pairs {
        for g in grounds {
            let mut holds = true;
            for (row, base) in p.readings() {
                let s = sides(
                    g,
                    &named(specs, row, false)?,
                    &named(specs, base, false)?,
                    threads,
                )?;
                holds &= s.usd > s.base && s.fall <= FALL;
                line(&mut out, &format!("hard\t{}\t{row}\t{base}", g.name), s);
                out.push('\n');
            }
            let _ = writeln!(
                out,
                "hard-word\t{}\t{}\t{} on the slow road",
                g.name,
                p.row,
                if holds { "holds" } else { "does not hold" }
            );
        }
    }
    Ok(out)
}
