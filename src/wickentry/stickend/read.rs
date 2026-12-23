//! `stick-end read`: every stick of the path files, its moments, answers and marks; then the tables of step 0 (`ceiling`) and step 1 (`marks`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use anyhow::{Context, Result};

use super::ceiling;
use super::lots;
use super::marks_table;
use super::stick::{
    answer, marks, moments, stick_of, way_back, Answer, Kind, Marks, Moment, Stick, BACK_MS,
};
use super::store::{read_coin, Seg, LOTS, MAIN};
use crate::wickentry::newhighs::events::parallel;
use crate::wickwalk::num::f64_from_i64;

pub const DAY_MS: i64 = 86_400_000;
/// 1 October 2026, days since 1970.
pub const DAY0: i64 = 20_727;

#[derive(clap::Args, Debug)]
pub struct ReadArgs {
    /// the path files of `stick-end paths`
    #[arg(long)]
    pub paths: PathBuf,
    /// the exchange's settings by coin (`{sym: [marketTakeBound, ..]}`)
    #[arg(long)]
    pub exinfo: PathBuf,
    /// `lots.tsv` of cell 1504 (mended exits)
    #[arg(long)]
    pub lots: PathBuf,
    /// `blow-orders.tsv` of the same cell, one a grid (the file's folder is `p<phase>`)
    #[arg(long, num_args = 1..)]
    pub orders: Vec<PathBuf>,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 8)]
    pub threads: usize,
}

/// One moment read: what a mark knew at T and what came after.
#[derive(Clone, Copy)]
pub struct Row {
    pub m: Moment,
    pub a: Answer,
    pub marks: Marks,
    /// the way at T, a share of the reference price
    pub way: f64,
    /// the ways back from the true end and from the live order's fill, only of a passed 2 % bounce
    pub back: [Option<(f64, f64, bool)>; 3],
    pub back_live: [Option<(f64, f64, bool)>; 3],
}

/// One stick, read.
pub struct One {
    pub sym: String,
    pub coin: usize,
    pub list: u8,
    pub t_blow: i64,
    pub d: i64,
    pub day: i64,
    pub stick: Stick,
    /// the final way, a share
    pub way: f64,
    pub ref_p: i64,
    pub rows: Vec<Row>,
    /// of a lot's stick only: each new extreme and its ms
    pub records: Vec<(i64, i64)>,
}

impl One {
    pub fn rise(&self) -> bool {
        self.d > 0
    }
}

struct Loaded {
    sym: String,
    segs: Vec<(Seg, Stick)>,
}

/// The median final way of the coin's sticks of the same list on earlier days, five at least.
fn own_of(hist: &[(i64, f64)], day: i64) -> Option<f64> {
    let mut v: Vec<f64> = hist.iter().filter(|x| x.0 < day).map(|x| x.1).collect();
    if v.len() < 5 {
        return None;
    }
    v.sort_by(f64::total_cmp);
    let mid = v.len() / 2;
    let hi = v.get(mid).copied()?;
    if v.len() % 2 == 1 {
        return Some(hi);
    }
    Some(f64::midpoint(hi, v.get(mid - 1).copied()?))
}

fn read_one(l: &Loaded, coin: usize, bound: Option<f64>) -> Vec<One> {
    let mut hist: BTreeMap<u8, Vec<(i64, f64)>> = BTreeMap::new();
    for (g, s) in &l.segs {
        hist.entry(g.want.list)
            .or_default()
            .push((g.want.t_blow.div_euclid(DAY_MS), g.want.blow().way(s.far)));
    }
    l.segs
        .iter()
        .map(|(g, s)| {
            let b = g.want.blow();
            let day = g.want.t_blow.div_euclid(DAY_MS);
            let own = own_of(hist.get(&g.want.list).map_or(&[], Vec::as_slice), day);
            let ms = if g.want.list == LOTS {
                Vec::new()
            } else {
                moments(&g.prints, &b, s)
            };
            let rows = ms
                .into_iter()
                .map(|m| {
                    let a = answer(&g.prints, &b, s, &m);
                    let upto = g.prints.get(..m.k).unwrap_or(&[]);
                    let mut row = Row {
                        m,
                        a,
                        marks: marks(upto, &b, (s.i0, s.t0), m.t, own, bound),
                        way: b.way(m.ext),
                        back: [None; 3],
                        back_live: [None; 3],
                    };
                    if m.kind == Kind::Bounce2 {
                        let from_far = g.prints.partition_point(|q| q.t <= s.t_far);
                        for (k, &h) in BACK_MS.iter().enumerate() {
                            if let Some(x) = row.back.get_mut(k) {
                                *x = Some(way_back(&g.prints, &b, from_far, (s.far, s.far, h)));
                            }
                            if let (Some(f), Some(x)) = (a.fill, row.back_live.get_mut(k)) {
                                *x = Some(way_back(&g.prints, &b, f, (m.ext, m.ext, h)));
                            }
                        }
                    }
                    row
                })
                .collect();
            let mut records: Vec<(i64, i64)> = Vec::new();
            if g.want.list == LOTS {
                let mut far = b.ref_p;
                for q in g.prints.iter().skip(s.i0) {
                    if b.d * (q.p - far) > 0 {
                        far = q.p;
                        records.push((q.t, q.p));
                    }
                }
            }
            One {
                records,
                sym: l.sym.clone(),
                coin,
                list: g.want.list,
                t_blow: g.want.t_blow,
                d: g.want.d,
                day,
                stick: *s,
                way: b.way(s.far),
                ref_p: g.want.ref_p,
                rows,
            }
        })
        .collect()
}

pub fn load_all(a: &ReadArgs) -> Result<Vec<One>> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(&a.paths)
        .with_context(|| a.paths.display().to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "stk"))
        .collect();
    files.sort();
    let text = std::fs::read_to_string(&a.exinfo)
        .with_context(|| format!("read {}", a.exinfo.display()))?;
    let bounds: BTreeMap<String, Vec<String>> = serde_json::from_str(&text)?;
    let done = parallel(files.len(), a.threads, |k| -> Result<Vec<One>> {
        let Some(path) = files.get(k) else {
            return Ok(Vec::new());
        };
        let sym = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let segs = read_coin(path)?
            .into_iter()
            .filter_map(|g| {
                let s = stick_of(&g.prints, &g.want.blow())?;
                Some((g, s))
            })
            .collect();
        let bound = bounds
            .get(&sym)
            .and_then(|v| v.first())
            .and_then(|x| x.parse().ok());
        Ok(read_one(&Loaded { sym, segs }, k, bound))
    })?;
    let mut out = Vec::new();
    for r in done {
        out.extend(r?);
    }
    Ok(out)
}

/// The coins with the most sticks of the main list.
pub fn busiest(all: &[One], n: usize) -> BTreeSet<usize> {
    let mut count: BTreeMap<usize, usize> = BTreeMap::new();
    for s in all.iter().filter(|s| s.list == MAIN) {
        *count.entry(s.coin).or_default() += 1;
    }
    let mut v: Vec<(usize, usize)> = count.into_iter().map(|(c, n)| (n, c)).collect();
    v.sort_by(|a, b| b.cmp(a));
    v.into_iter().take(n).map(|(_, c)| c).collect()
}

/// The 3-day block of a day, from 1 October: one block starts on 3 December.
pub fn block(day: i64) -> i64 {
    (day - DAY0).div_euclid(3)
}

pub fn pct(x: f64) -> String {
    format!("{:.1}", 100.0 * x)
}

pub fn share(n: usize, of: usize) -> f64 {
    f64_from_i64(i64::try_from(n).unwrap_or(0))
        / f64_from_i64(i64::try_from(of.max(1)).unwrap_or(1))
}

pub fn run(a: &ReadArgs) -> Result<()> {
    let started = std::time::Instant::now();
    let all = load_all(a)?;
    std::fs::create_dir_all(&a.out)?;
    println!(
        "sticks {} read, wall {:.1} s",
        all.len(),
        started.elapsed().as_secs_f64()
    );
    for (name, text) in [
        ("counts", ceiling::counts(&all)),
        ("inertia", ceiling::inertia(&all)),
        ("bounce", ceiling::bounce(&all)),
        ("back", ceiling::back(&all)),
        ("lots", lots::tables(&all, a)?),
    ] {
        std::fs::write(a.out.join(format!("stick-end-{name}.tsv")), text)?;
    }
    println!(
        "step 0 written, wall {:.1} s",
        started.elapsed().as_secs_f64()
    );
    let (main, fifths) = marks_table::tables(&all);
    std::fs::write(a.out.join("stick-end-marks.tsv"), main)?;
    std::fs::write(a.out.join("stick-end-fifths.tsv"), fifths)?;
    std::fs::write(a.out.join("stick-end-hand.tsv"), ceiling::hand(&all))?;
    println!(
        "tables in {}, wall {:.1} s",
        a.out.display(),
        started.elapsed().as_secs_f64()
    );
    Ok(())
}
