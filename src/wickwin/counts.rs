//! TK-1125 open windows: the counts of what the pre-axis window filters remove (`alpha-wickwin count`). Reads the window table of an OPEN build (`alpha-wickwin build --open`: `windows.tsv` with the columns
//! `nw nb_run nw_run selmask`, `frozen.tsv` / `skipped.tsv` with `selmask`) and writes, for the windows that START in a time range (the tune months), by calendar month of `D`:
//! * `counts-month.tsv`: per month × kind (`bursts` = known bursts at `D`, `wicks` = known catalogue wicks at `D`) × class (0 .. 5, `6+`): the armed windows, their statuses, and of those that run (status 0)
//!   how many the selector «top 20, 24 h» arms, how many it does not, how many the «top 40» and the «no list» selectors arm, how many sit in a coin with ≥ 6 bursts over the run, and how many the stored rules keep;
//! * `counts-coin.tsv`: the same by coin;
//! * `counts.md`: the tables as text.
//!
//! The stored rules = D4 (`nk >= 6` known bursts at `D`) + C1 (`nb_run >= 6` bursts over the whole run) + D7 (`selmask` bit of «top 20, 24 h»). With `--base` (a DEFAULT build of the same inputs) the open table is
//! reduced by exactly those three rules and compared with the base's armed rows and its frozen / skipped sets: equal = the open build contains the stored build and nothing else removed.

use super::ctx::read_table;
use crate::wickfit::levers::MAIN_SEL;
use crate::wickwalk::num::{i64_from_f64, usize_from_f64};
use anyhow::{anyhow, Context, Result};
use chrono::DateTime;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// The classes of a known count: 0 .. 5 and `6+`.
const NC: usize = 7;
/// The stored C1 / D4 floor: 6 bursts.
const FLOOR: usize = 6;
const SEL_NOLIST: usize = 0;
const SEL_TOP40: usize = 9;

pub struct CountOpts {
    pub wins: PathBuf,
    pub inputs: PathBuf,
    pub out: PathBuf,
    /// windows with `from_ms <= D < to_ms`
    pub from_ms: i64,
    pub to_ms: i64,
    pub base: Option<PathBuf>,
}

/// One armed window (family 1) of the open table.
#[derive(Clone, Copy)]
struct Row {
    coin: usize,
    d: i64,
    wend: i64,
    status: i32,
    nk: usize,
    nw: usize,
    nb_run: usize,
    sel: u16,
}

impl Row {
    fn top20(&self) -> bool {
        (self.sel >> MAIN_SEL) & 1 == 1
    }
    fn runs(&self) -> bool {
        self.status == 0
    }
    /// the three rules of the stored build keep this window
    fn kept(&self) -> bool {
        self.nk >= FLOOR && self.nb_run >= FLOOR && self.top20()
    }
}

/// The counts of one group of armed windows.
#[derive(Default, Clone)]
struct Cell {
    rows: usize,
    /// statuses -1 (no ladder), -2 (no selector arms), 1 (tape missing), 2 (tape short), 3 (buffer), 0 (runs)
    st: [usize; 6],
    top20: usize,
    not_top20: usize,
    top40: usize,
    nolist: usize,
    c1_in: usize,
    c1_out: usize,
    kept: usize,
}

const CELL_HEAD: [&str; 14] = [
    "rows",
    "st_noladder",
    "st_nosel",
    "st_notape",
    "st_short",
    "st_buf",
    "st_run",
    "run_top20",
    "run_not_top20",
    "run_top40",
    "run_nolist",
    "run_c1_in",
    "run_c1_out",
    "kept_stored",
];

impl Cell {
    fn add(&mut self, r: &Row) {
        self.rows += 1;
        let k = match r.status {
            -1 => 0,
            -2 => 1,
            1 => 2,
            2 => 3,
            3 => 4,
            _ => 5,
        };
        if let Some(x) = self.st.get_mut(k) {
            *x += 1;
        }
        if r.runs() {
            if r.top20() {
                self.top20 += 1;
            } else {
                self.not_top20 += 1;
            }
            self.top40 += usize::from((r.sel >> SEL_TOP40) & 1 == 1);
            self.nolist += usize::from((r.sel >> SEL_NOLIST) & 1 == 1);
            if r.nb_run >= FLOOR {
                self.c1_in += 1;
            } else {
                self.c1_out += 1;
            }
            self.kept += usize::from(r.kept());
        }
    }
    fn cols(&self) -> Vec<usize> {
        let mut v = vec![self.rows];
        v.extend(self.st);
        v.extend([
            self.top20,
            self.not_top20,
            self.top40,
            self.nolist,
            self.c1_in,
            self.c1_out,
            self.kept,
        ]);
        v
    }
}

fn class(n: usize) -> usize {
    n.min(NC - 1)
}

fn class_name(c: usize) -> String {
    if c + 1 == NC {
        format!("{c}+")
    } else {
        c.to_string()
    }
}

fn month_of(ms: i64) -> Result<String> {
    Ok(DateTime::from_timestamp_millis(ms)
        .ok_or_else(|| anyhow!("time {ms}"))?
        .format("%Y-%m")
        .to_string())
}

/// The armed windows (family 1) of `windows.tsv`, and the burst and wick counts of each coin over the whole run.
fn read_open(dir: &Path) -> Result<(Vec<Row>, BTreeMap<usize, (usize, usize)>)> {
    let t = read_table(
        &dir.join("windows.tsv"),
        &[
            "coin", "fam", "D", "wend", "status", "nk", "nw", "nb_run", "nw_run", "selmask",
        ],
    )
    .context("the table is not an open build (no columns nw nb_run nw_run selmask): build with --open or --cols")?;
    let mut rows = Vec::new();
    let mut per_coin: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    for r in &t {
        if let [coin, fam, d, wend, status, nk, nw, nb, nwr, sel] = r.as_slice() {
            let coin = usize_from_f64(*coin);
            per_coin.insert(coin, (usize_from_f64(*nb), usize_from_f64(*nwr)));
            if i64_from_f64(*fam) == 1 {
                rows.push(Row {
                    coin,
                    d: i64_from_f64(*d),
                    wend: i64_from_f64(*wend),
                    status: i32::try_from(i64_from_f64(*status)).unwrap_or(0),
                    nk: usize_from_f64(*nk),
                    nw: usize_from_f64(*nw),
                    nb_run: usize_from_f64(*nb),
                    sel: u16::try_from(i64_from_f64(*sel)).unwrap_or(0),
                });
            }
        }
    }
    Ok((rows, per_coin))
}

type Key = (usize, i64, i64);

/// frozen (`vf`) and skipped (`why` + 100) sets of a build: key -> label, and the selector mask when the files carry it.
fn read_sets(dir: &Path, with_sel: bool) -> Result<BTreeMap<Key, (i64, u16)>> {
    let mut m = BTreeMap::new();
    let extra: &[&str] = if with_sel { &["selmask"] } else { &[] };
    let fz: Vec<&str> = ["coin", "D", "wend", "vf"]
        .into_iter()
        .chain(extra.iter().copied())
        .collect();
    let sk: Vec<&str> = ["coin", "D", "wend", "why"]
        .into_iter()
        .chain(extra.iter().copied())
        .collect();
    for (file, want, off) in [("frozen.tsv", fz, 0i64), ("skipped.tsv", sk, 100)] {
        for r in read_table(&dir.join(file), &want)? {
            if let [coin, d, wend, lab, rest @ ..] = r.as_slice() {
                m.insert(
                    (usize_from_f64(*coin), i64_from_f64(*d), i64_from_f64(*wend)),
                    (
                        off + i64_from_f64(*lab),
                        rest.first()
                            .map_or(0, |&s| u16::try_from(i64_from_f64(s)).unwrap_or(0)),
                    ),
                );
            }
        }
    }
    Ok(m)
}

/// The open table reduced by the three stored rules against a default build of the same inputs: (armed rows equal, frozen / skipped equal, the numbers).
fn check_base(open: &Path, base: &Path, rows: &[Row]) -> Result<String> {
    let brows = read_table(
        &base.join("windows.tsv"),
        &["coin", "fam", "D", "wend", "status"],
    )?;
    let mut base_armed: BTreeMap<Key, i32> = BTreeMap::new();
    for r in &brows {
        if let [coin, fam, d, wend, st] = r.as_slice() {
            if i64_from_f64(*fam) == 1 {
                base_armed.insert(
                    (usize_from_f64(*coin), i64_from_f64(*d), i64_from_f64(*wend)),
                    i32::try_from(i64_from_f64(*st)).unwrap_or(0),
                );
            }
        }
    }
    // the stored build keeps an armed row when the window has 6 known bursts at D and the coin 6 over the run (D4, C1); D7 acts later (frozen / skipped)
    let reduced: BTreeMap<Key, i32> = rows
        .iter()
        .filter(|r| r.nk >= FLOOR && r.nb_run >= FLOOR)
        .map(|r| ((r.coin, r.d, r.wend), r.status))
        .collect();
    let rows_equal = reduced == base_armed;
    let open_sets = read_sets(open, true)?;
    let base_sets = read_sets(base, false)?;
    let kept_rows: BTreeSet<Key> = rows
        .iter()
        .filter(|r| r.nk >= FLOOR && r.nb_run >= FLOOR)
        .map(|r| (r.coin, r.d, r.wend))
        .collect();
    let reduced_sets: BTreeMap<Key, i64> = open_sets
        .iter()
        .filter(|(k, (_, sel))| (sel >> MAIN_SEL) & 1 == 1 && kept_rows.contains(*k))
        .map(|(k, (lab, _))| (*k, *lab))
        .collect();
    let base_labels: BTreeMap<Key, i64> = base_sets.iter().map(|(k, (l, _))| (*k, *l)).collect();
    let sets_equal = reduced_sets == base_labels;
    Ok(format!(
        "base check: armed rows open→(nk>=6, coin>=6 bursts) {} vs base {}: {}; frozen+skipped open→(top20, nk>=6, coin>=6) {} vs base {}: {}\n",
        reduced.len(),
        base_armed.len(),
        if rows_equal { "EQUAL" } else { "DIFFER" },
        reduced_sets.len(),
        base_labels.len(),
        if sets_equal { "EQUAL" } else { "DIFFER" }
    ))
}

pub fn run(o: &CountOpts) -> Result<String> {
    let (all, per_coin) = read_open(&o.wins)?;
    let syms: Vec<String> = fs::read_to_string(o.inputs.join("syms.txt"))
        .context("read syms.txt")?
        .lines()
        .map(str::to_string)
        .collect();
    let sym = |c: usize| syms.get(c).map_or("?", String::as_str);
    let rows: Vec<Row> = all
        .iter()
        .filter(|r| r.d >= o.from_ms && r.d < o.to_ms)
        .copied()
        .collect();
    let mut months: BTreeSet<String> = BTreeSet::new();
    let mut row_month: Vec<String> = Vec::with_capacity(rows.len());
    // (month or "all", kind, class) -> cell
    let mut cells: BTreeMap<(String, &'static str, usize), Cell> = BTreeMap::new();
    for r in &rows {
        let m = month_of(r.d)?;
        row_month.push(m.clone());
        months.insert(m.clone());
        for (kind, n) in [("bursts", r.nk), ("wicks", r.nw)] {
            for key in [m.clone(), "all".to_string()] {
                cells.entry((key, kind, class(n))).or_default().add(r);
            }
        }
    }
    fs::create_dir_all(&o.out).with_context(|| format!("create {}", o.out.display()))?;
    let mut tsv = format!("month\tkind\tknown\t{}\n", CELL_HEAD.join("\t"));
    let mut md = String::new();
    let mut keys: Vec<String> = months.iter().cloned().collect();
    keys.push("all".to_string());
    for m in &keys {
        for kind in ["bursts", "wicks"] {
            let mut tot = Cell::default();
            let _ = writeln!(
                md,
                "\n### {m}, known {kind} at the window start (armed windows by their `D` in the month)\n\n| known | windows | no ladder | no selector | no tape | tape short | **run** | run, top-20 arms | run, top-20 does not | run, top-40 arms | run, no-list arms | run, coin ≥ 6 bursts | run, coin < 6 | kept by the stored rules |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"
            );
            for c in 0..NC {
                let cell = cells
                    .get(&(m.clone(), kind, c))
                    .cloned()
                    .unwrap_or_default();
                let v = cell.cols();
                let _ = writeln!(tsv, "{m}\t{kind}\t{}\t{}", class_name(c), join(&v));
                let _ = writeln!(
                    md,
                    "| {} | {} | {} | {} | {} | {} | **{}** | {} | {} | {} | {} | {} | {} | {} |",
                    class_name(c),
                    cell.rows,
                    cell.st[0],
                    cell.st[1],
                    cell.st[2],
                    cell.st[3] + cell.st[4],
                    cell.st[5],
                    cell.top20,
                    cell.not_top20,
                    cell.top40,
                    cell.nolist,
                    cell.c1_in,
                    cell.c1_out,
                    cell.kept
                );
                tot.rows += cell.rows;
                for (a, b) in tot.st.iter_mut().zip(cell.st) {
                    *a += b;
                }
                tot.top20 += cell.top20;
                tot.not_top20 += cell.not_top20;
                tot.top40 += cell.top40;
                tot.nolist += cell.nolist;
                tot.c1_in += cell.c1_in;
                tot.c1_out += cell.c1_out;
                tot.kept += cell.kept;
            }
            let _ = writeln!(
                md,
                "| all | {} | {} | {} | {} | {} | **{}** | {} | {} | {} | {} | {} | {} | {} |",
                tot.rows,
                tot.st[0],
                tot.st[1],
                tot.st[2],
                tot.st[3] + tot.st[4],
                tot.st[5],
                tot.top20,
                tot.not_top20,
                tot.top40,
                tot.nolist,
                tot.c1_in,
                tot.c1_out,
                tot.kept
            );
        }
    }
    fs::write(o.out.join("counts-month.tsv"), tsv).context("write counts-month.tsv")?;
    // the three rules in every combination: the windows that run and stay (by month of D, in all, and the coins that keep a window); `true` = the rule is ON
    let months_v: Vec<String> = months.iter().cloned().collect();
    let combos: [(&str, bool, bool, bool); 8] = [
        ("none off (the stored rules)", true, true, true),
        ("D7 off", true, true, false),
        ("C1 off", true, false, true),
        ("D4 off", false, true, true),
        ("D7 + C1 off", true, false, false),
        ("D7 + D4 off", false, true, false),
        ("C1 + D4 off", false, false, true),
        ("D7 + C1 + D4 off (open)", false, false, false),
    ];
    let mut rules_tsv = format!("rules_off\t{}\tall\tcoins\n", months_v.join("\t"));
    let _ = writeln!(
        md,
        "\n### The three rules in every combination: windows that run (status 0) and stay, by month of `D`\n\nD7 = only a window the selector «top 20, 24 h» arms; C1 = a coin has ≥ 6 bursts over the run; D4 = ≥ 6 bursts known at the window start.\n\n| rules off | {} | all | coins with a window |\n|---|{}---|---|",
        months_v.join(" | "),
        "---|".repeat(months_v.len())
    );
    for (name, d4, c1, d7) in combos {
        let keep = |r: &Row| {
            r.runs() && (!d4 || r.nk >= FLOOR) && (!c1 || r.nb_run >= FLOOR) && (!d7 || r.top20())
        };
        let by_month: Vec<usize> = months_v
            .iter()
            .map(|m| {
                rows.iter()
                    .zip(&row_month)
                    .filter(|(r, rm)| keep(r) && rm == &m)
                    .count()
            })
            .collect();
        let all_n = rows.iter().filter(|r| keep(r)).count();
        let coins_n = rows
            .iter()
            .filter(|r| keep(r))
            .map(|r| r.coin)
            .collect::<BTreeSet<_>>()
            .len();
        let _ = writeln!(rules_tsv, "{name}\t{}\t{all_n}\t{coins_n}", join(&by_month));
        let _ = writeln!(
            md,
            "| {name} | {} | {all_n} | {coins_n} |",
            by_month
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" | ")
        );
    }
    fs::write(o.out.join("counts-rules.tsv"), rules_tsv).context("write counts-rules.tsv")?;
    // the coins by their bursts over the run (the quantity C1 reads)
    let buckets: [(&str, usize, usize); 8] = [
        ("1", 1, 1),
        ("2", 2, 2),
        ("3", 3, 3),
        ("4", 4, 4),
        ("5", 5, 5),
        ("6 - 9", 6, 9),
        ("10 - 19", 10, 19),
        ("20+", 20, usize::MAX),
    ];
    let _ = writeln!(
        md,
        "\n### Coins by bursts over the whole run (what C1 reads)\n\n| bursts over the run | coins in the build | coins with a window that runs | windows that run | run, top-20 arms | kept by the stored rules |\n|---|---|---|---|---|---|"
    );
    for (name, lo, hi) in buckets {
        let in_b = |c: &usize| per_coin.get(c).is_some_and(|&(nb, _)| nb >= lo && nb <= hi);
        let coins_all = per_coin.keys().filter(|c| in_b(c)).count();
        let run_rows: Vec<&Row> = rows.iter().filter(|r| r.runs() && in_b(&r.coin)).collect();
        let coins_run = run_rows
            .iter()
            .map(|r| r.coin)
            .collect::<BTreeSet<_>>()
            .len();
        let _ = writeln!(
            md,
            "| {name} | {coins_all} | {coins_run} | {} | {} | {} |",
            run_rows.len(),
            run_rows.iter().filter(|r| r.top20()).count(),
            run_rows.iter().filter(|r| r.kept()).count()
        );
    }
    // by coin: the windows that run, by known bursts and known wicks, in and out of the top-20 selector, by month
    let mut coin_tsv = format!(
        "coin\tsym\tnb_run\tnw_run\tc1_kept\twin_rows\twin_run\t{}\t{}\trun_top20\trun_not_top20\tkept_stored\t{}\n",
        (0..NC)
            .map(|c| format!("run_nk{}", class_name(c)))
            .collect::<Vec<_>>()
            .join("\t"),
        (0..NC)
            .map(|c| format!("run_nw{}", class_name(c)))
            .collect::<Vec<_>>()
            .join("\t"),
        months
            .iter()
            .map(|m| format!("run_{m}"))
            .collect::<Vec<_>>()
            .join("\t")
    );
    let mut by_coin: BTreeMap<usize, Vec<&Row>> = BTreeMap::new();
    for r in &rows {
        by_coin.entry(r.coin).or_default().push(r);
    }
    let (mut coins_run, mut coins_run_c1_out, mut win_c1_out, mut win_c1_out_nk6) =
        (0usize, 0usize, 0usize, 0usize);
    for (c, rs) in &by_coin {
        let (nb, nwr) = per_coin.get(c).copied().unwrap_or((0, 0));
        let run: Vec<&&Row> = rs.iter().filter(|r| r.runs()).collect();
        let mut by_nk = [0usize; NC];
        let mut by_nw = [0usize; NC];
        for r in &run {
            if let Some(x) = by_nk.get_mut(class(r.nk)) {
                *x += 1;
            }
            if let Some(x) = by_nw.get_mut(class(r.nw)) {
                *x += 1;
            }
        }
        let mut bym = Vec::new();
        for m in &months {
            let mut n = 0usize;
            for r in &run {
                if &month_of(r.d)? == m {
                    n += 1;
                }
            }
            bym.push(n);
        }
        if !run.is_empty() {
            coins_run += 1;
            if nb < FLOOR {
                coins_run_c1_out += 1;
                win_c1_out += run.len();
                win_c1_out_nk6 += run.iter().filter(|r| r.nk >= FLOOR).count();
            }
        }
        let _ = writeln!(
            coin_tsv,
            "{c}\t{}\t{nb}\t{nwr}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            sym(*c),
            u8::from(nb >= FLOOR),
            rs.len(),
            run.len(),
            join(&by_nk),
            join(&by_nw),
            run.iter().filter(|r| r.top20()).count(),
            run.iter().filter(|r| !r.top20()).count(),
            run.iter().filter(|r| r.kept()).count(),
            join(&bym)
        );
    }
    fs::write(o.out.join("counts-coin.tsv"), coin_tsv).context("write counts-coin.tsv")?;
    // coins of the run by the stored C1 (bursts and wicks)
    let c1_in = per_coin.values().filter(|(b, _)| *b >= FLOOR).count();
    let w6 = per_coin.values().filter(|(_, w)| *w >= FLOOR).count();
    let mut head = String::new();
    let _ = writeln!(
        head,
        "coins in the open build {} (≥ 1 burst); with ≥ 6 bursts over the run (the stored C1) {}; with ≥ 6 catalogue wicks {}; coins with a runnable window starting in the range {}, of them with < 6 bursts over the run (added by dropping C1) {} holding {} runnable windows, {} of them with ≥ 6 known bursts at D",
        per_coin.len(),
        c1_in,
        w6,
        coins_run,
        coins_run_c1_out,
        win_c1_out,
        win_c1_out_nk6
    );
    if let Some(b) = &o.base {
        head.push_str(&check_base(&o.wins, b, &all)?);
    }
    let text = format!("{head}{md}");
    fs::write(o.out.join("counts.md"), &text).context("write counts.md")?;
    Ok(text)
}

fn join<T: ToString>(v: &[T]) -> String {
    v.iter().map(T::to_string).collect::<Vec<_>>().join("\t")
}
