//! Test 3 of the page: the stored lots of the live quick rule on one clock (cell 3404, four grids), where in the mark's second each was
//! filled and what the next row was foretold to do. `counts` prints lots only; `results` (R a lot, stopped within 1 s) is behind the flag.

use super::rows::{Mark, Told};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

const GRIDS: [u32; 4] = [0, 250, 500, 750];
const PLACE: [&str; 4] = [
    "0 - 50 ms",
    "50 - 250 ms",
    "250 - 1000 ms",
    "no row within 1 s",
];
const NEXT: [&str; 5] = [
    "0.3 % and more against us",
    "0.05 - 0.3",
    "quiet (under 0.05)",
    "0.3 % and more our way",
    "no next row",
];

pub struct Raw {
    grid: u32,
    sd: f64,
    t_in: i64,
    t_out: i64,
    stopped: bool,
    r: f64,
    fine: bool,
}

pub struct Lot {
    grid: u32,
    fine: bool,
    day: i64,
    place: usize,
    next: usize,
    /// the printed move of the last row, %
    last: f64,
    r: f64,
    quick_stop: bool,
}

fn fields<'a>(head: &[&str], line: &'a str, want: &[&str]) -> Result<Vec<&'a str>> {
    let cells: Vec<&str> = line.split('\t').collect();
    want.iter()
        .map(|w| {
            head.iter()
                .position(|h| h == w)
                .and_then(|i| cells.get(i).copied())
                .with_context(|| format!("no column {w}"))
        })
        .collect()
}

pub fn read(dir: &Path, fine: &Path) -> Result<HashMap<String, Vec<Raw>>> {
    let text = std::fs::read_to_string(fine).with_context(|| fine.display().to_string())?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
    let mut small: HashSet<(u32, String, i64)> = HashSet::new();
    for line in lines {
        let v = fields(&head, line, &["phase", "coin", "t_in_ms"])?;
        small.insert((v[0].parse()?, v[1].into(), v[2].parse()?));
    }
    let mut out: HashMap<String, Vec<Raw>> = HashMap::new();
    for grid in GRIDS {
        let path = dir.join(format!("p{grid}")).join("rr-lots.tsv");
        let text = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
        let mut lines = text.lines();
        let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
        for line in lines {
            let v = fields(
                &head,
                line,
                &["coin", "sd", "t_in_ms", "t_out_ms", "end", "net_r"],
            )?;
            let t_in: i64 = v[2].parse()?;
            out.entry(v[0].into()).or_default().push(Raw {
                grid,
                sd: v[1].parse()?,
                t_in,
                t_out: v[3].parse()?,
                stopped: v[4] == "stop",
                r: v[5].parse()?,
                fine: small.contains(&(grid, v[0].into(), t_in)),
            });
        }
    }
    Ok(out)
}

/// The place of each lot of one coin.
pub fn mark(raw: &[Raw], v: &[Mark], told: &[Told]) -> Vec<Lot> {
    raw.iter()
        .filter(|l| l.t_in.div_euclid(super::DAY_MS) <= super::LAST_DAY)
        .map(|l| {
            let j = v.partition_point(|m| m.t <= l.t_in).checked_sub(1);
            let ago = j.and_then(|j| v.get(j)).map(|m| l.t_in - m.t);
            let place = match ago {
                Some(0..=49) => 0,
                Some(50..=249) => 1,
                Some(250..=999) => 2,
                _ => 3,
            };
            let last = j
                .filter(|_| place < 3)
                .and_then(|j| told.get(j))
                .map_or(f64::NAN, |t| t.moved);
            let fore = j
                .filter(|_| place < 3)
                .and_then(|j| told.get(j + 1))
                .filter(|t| !t.reset)
                .map(|t| t.foretold * l.sd);
            let next = match fore {
                Some(x) if x <= -0.3 => 0,
                Some(x) if x >= 0.3 => 3,
                Some(x) if x.abs() >= 0.05 => 1,
                Some(_) => 2,
                None => 4,
            };
            Lot {
                grid: l.grid,
                fine: l.fine,
                day: l.t_in.div_euclid(super::DAY_MS),
                place,
                next,
                last,
                r: l.r,
                quick_stop: l.stopped && l.t_out - l.t_in <= 1_000,
            }
        })
        .collect()
}

fn classes(l: &Lot) -> [(&'static str, &'static str); 2] {
    let size = match l.last.abs() {
        x if x >= 0.3 => "last row 0.3 % and more",
        x if x >= 0.05 => "last row 0.05 - 0.3",
        x if x < 0.05 => "last row under 0.05",
        _ => "no last row",
    };
    [(PLACE[l.place.min(3)], "all"), (NEXT[l.next.min(4)], size)]
}

type Cells<'a> = BTreeMap<(bool, &'static str, String), Vec<&'a Lot>>;

fn cells(lots: &[Lot]) -> Cells<'_> {
    let mut out: Cells<'_> = BTreeMap::new();
    for l in lots {
        let [place, next] = classes(l);
        for fine in [false, true] {
            if fine && !l.fine {
                continue;
            }
            for (split, class) in [
                ("1 place in the second", place.0.to_string()),
                ("2 next row foretold", next.0.to_string()),
                (
                    "3 next row foretold, by the last row",
                    format!("{} | {}", next.0, next.1),
                ),
                ("4 the last row", next.1.to_string()),
            ] {
                out.entry((fine, split, class)).or_default().push(l);
            }
        }
    }
    out
}

pub fn counts(lots: &[Lot]) -> String {
    let mut s = String::from("\n## test 3: lots of cell 3404 (counts; the four grids together, / 4 = a grid)\nstep | split | class | lots | a grid | days\n");
    let mut total = [0usize; 4];
    for l in lots {
        if let Some(i) = GRIDS.iter().position(|&g| g == l.grid) {
            total[i] += 1;
        }
    }
    let _ = writeln!(
        s,
        "lots by grid {total:?}, fine step {}",
        lots.iter().filter(|l| l.fine).count()
    );
    for ((fine, split, class), v) in cells(lots) {
        let days: HashSet<i64> = v.iter().map(|l| l.day).collect();
        let _ = writeln!(
            s,
            "{} | {split} | {class} | {} | {:.1} | {}",
            if fine { "fine" } else { "every" },
            v.len(),
            super::n(v.len()) / 4.0,
            days.len()
        );
    }
    s
}

pub fn results(lots: &[Lot]) -> String {
    let mut s = String::from(
        "\n## test 3: results\nstep | split | class | lots a grid | R a lot | stopped within 1 s\n",
    );
    for ((fine, split, class), v) in cells(lots) {
        let n = super::n(v.len());
        let _ = writeln!(
            s,
            "{} | {split} | {class} | {:.1} | {:+.3} | {:.3}",
            if fine { "fine" } else { "every" },
            n / 4.0,
            v.iter().map(|l| l.r).sum::<f64>() / n,
            super::n(v.iter().filter(|l| l.quick_stop).count()) / n
        );
    }
    s
}
