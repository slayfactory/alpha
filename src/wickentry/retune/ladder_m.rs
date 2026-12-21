//! TK-1125 retune run M (`alpha-wickentry retune ladder-tables --run m`): the tables M1 - M6 of PS-1437 and its amendment PS-1438, computed here (В-339; `tools/p42/tk1125/retune/md_m.py` only formats).
//!
//! A child of `ladder.rs` (it reads the private `Cell`, `Grid`, `Refs` of the run K / L tables). The candidates are the 240 GRID rows (ids 1 - 240); row 0 (the centre) and rows 241 - 243 (references 183, 245, 2874) are controls: printed, never M*.
//! The cap axis is ordered by how much it binds, none - 12 - 8 (F3). WITH (e) is the primary reading, WITHOUT (e) (the cells that pass (a) and (p)) a label (F4).
//!
//! * `m1.tsv`, `m1-refs.tsv`: the best S_own M* (WITH / WITHOUT (e)), its gain over run L's 373 and 245 against max(the larger own band, 4.73); the control rows.
//! * `m2.tsv`, `m2-neighbours.tsv`, `m2-refs.tsv`: Y(M*) over the one-step neighbours (a plateau test, F2), «M2 on N of 8 neighbours, not bracketed»; Y of 373.
//! * `m3.tsv`, `m3-triples.tsv`, `m3-deep.tsv`: the paired `ln` 13 / 15 against 11 per (`ls`, `lr`, cap) triple, the cells (e) removes (F4), the lots filled at rung index >= 11 per phase (F6; from the dump pass).
//! * `m4.tsv`, `m4-edges.tsv`, `m4-cap.tsv`: the top 5 distinct books by S_own (d1, the deepest rung, per month, the top-3-coin share), the edge rule of L-1049 (4), where the cap binds and the cap twins.
//! * `m5.tsv`: marked drawdown and margin labels per (cell, month) from the dump pass (`marks.tsv`, `margin.tsv`).
//! * `m6.tsv`, `m6-gain.tsv`, `m6-counts.tsv`: month concentration (F1), the label «chosen on November».
//! * `m-reading.tsv`: the parts of the thesis and its label; `dump-ids.txt`: the cells of the dump pass; `m-summary.tsv`: the counts.

use super::*;

/// The grid rows are the ids 1 - 240 of `cells-m.tsv`.
pub(super) const GRID_LAST: u32 = 240;
/// Run L's 373 and 245 as re-run in this run's cells file.
const ROW_373: u32 = 111;
const ROW_245: u32 = 242;
/// The floor of the bar of M1: run L's bar against run K's best (the larger own band).
const BAR_FLOOR: f64 = 4.73;
/// The cap levels in the order of how much they bind: none, 12 lots, 8 lots (F3).
const CAP_ORDER: [f64; 3] = [0.0, 12.0, 8.0];
/// The four axes of the grid: name, index in `Cell::ax`.
const M_AX: [(&str, usize); 4] = [("ls", 0), ("lr", 3), ("ln", 2), ("cap", 4)];
const LN_LEVELS: [f64; 4] = [9.0, 11.0, 13.0, 15.0];
/// A «deep» fill: the `rung` column (0-based) of the fills table at or past this index (the 12th rung and deeper; run L's `ln` 11 has indices 0 - 10).
const DEEP_RUNG: usize = 11;
const TOP_M: usize = 5;
const NOV_BLOCK: &str = "2026-11";

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn axv(c: &Cell, ax: usize) -> f64 {
    c.ax.get(ax).copied().unwrap_or(f64::NAN)
}

/// The band as a share of the cell's own peak: `band x D0 / peak`.
fn own_band(c: &Cell) -> f64 {
    c.band * D0 / c.peak
}

fn yn(b: bool) -> String {
    if b { "yes" } else { "no" }.to_string()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Var {
    With,
    Without,
}

const VARS: [Var; 2] = [Var::With, Var::Without];

impl Var {
    fn name(self) -> &'static str {
        match self {
            Var::With => "with_e",
            Var::Without => "without_e",
        }
    }

    /// WITH (e): the cells that pass (a), (e), (p); WITHOUT: (a) and (p), (e) only a label.
    fn ok(self, c: &Cell) -> bool {
        match self {
            Var::With => c.elig(),
            Var::Without => c.flag(0) && c.flag(6),
        }
    }
}

fn grid_rows(cells: &[Cell]) -> Vec<&Cell> {
    cells
        .iter()
        .filter(|c| (1..=GRID_LAST).contains(&c.id))
        .collect()
}

fn cands<'a>(grid: &[&'a Cell], var: Var) -> Vec<&'a Cell> {
    grid.iter().copied().filter(|c| var.ok(c)).collect()
}

/// The highest S_own (the lower id on a tie).
fn best<'a>(set: &[&'a Cell]) -> Option<&'a Cell> {
    set.iter()
        .copied()
        .max_by(|a, b| a.s_own().total_cmp(&b.s_own()).then(b.id.cmp(&a.id)))
}

fn by_own<'a>(set: &[&'a Cell]) -> Vec<&'a Cell> {
    let mut v = set.to_vec();
    v.sort_by(|a, b| b.s_own().total_cmp(&a.s_own()).then(a.id.cmp(&b.id)));
    v
}

/// The levels of an axis in the order of the tables: ascending, the cap by how much it binds (F3).
fn lv(grid: &[&Cell], ax: usize) -> Vec<f64> {
    if ax == 4 {
        return CAP_ORDER.to_vec();
    }
    let mut v: Vec<f64> = grid.iter().map(|c| axv(c, ax)).collect();
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| same(*a, *b));
    v
}

/// The one-step neighbours of `c` on the grid: `(axis, "-" | "+", cell)`; one level down / up on ONE axis, the other three equal; every one that exists.
fn neighbours<'a>(grid: &[&'a Cell], c: &Cell) -> Vec<(&'static str, &'static str, &'a Cell)> {
    let mut out = Vec::new();
    for &(name, ax) in &M_AX {
        let levels = lv(grid, ax);
        let Some(i) = levels.iter().position(|&x| same(x, axv(c, ax))) else {
            continue;
        };
        let mut steps: Vec<(&'static str, usize)> = vec![("+", i + 1)];
        if let Some(j) = i.checked_sub(1) {
            steps.push(("-", j));
        }
        for (dir, j) in steps {
            let Some(&t) = levels.get(j) else { continue };
            let hit = grid.iter().copied().find(|n| {
                M_AX.iter().all(|&(_, x)| {
                    if x == ax {
                        same(axv(n, x), t)
                    } else {
                        same(axv(n, x), axv(c, x))
                    }
                })
            });
            if let Some(n) = hit {
                out.push((name, dir, n));
            }
        }
    }
    out
}

/// Y = max - min of S_own over `c` and its neighbours, and the neighbour count.
fn y_of(grid: &[&Cell], c: &Cell) -> (f64, usize) {
    let ns = neighbours(grid, c);
    let own: Vec<f64> = std::iter::once(c.s_own())
        .chain(ns.iter().map(|n| n.2.s_own()))
        .collect();
    let hi = own.iter().copied().fold(f64::NAN, f64::max);
    let lo = own.iter().copied().fold(f64::NAN, f64::min);
    (hi - lo, ns.len())
}

struct Gn {
    gain: f64,
    bar: f64,
    holds: bool,
}

/// M1: the gain of `m` over the reference `r` and the bar max(the larger own band of the two, 4.73).
fn gain_of(m: &Cell, r: &Refs) -> Gn {
    let gain = m.s_own() - r.own;
    let bar = own_band(m).max(r.band * D0 / r.peak).max(BAR_FLOOR);
    Gn {
        gain,
        bar,
        holds: gain > bar,
    }
}

fn star_cols(c: &Cell) -> Vec<String> {
    vec![
        c.id.to_string(),
        fmt_g(axv(c, 0), 6),
        fmt_g(axv(c, 3), 6),
        fmt_g(axv(c, 2), 6),
        fmt_g(axv(c, 4), 6),
        fmt_f(c.peak, 0),
        fmt_f(c.s, 2),
        fmt_f(c.s_own(), 2),
        fmt_f(own_band(c), 2),
    ]
}

const STAR_HEAD: [&str; 9] = [
    "M_star",
    "ls",
    "lr",
    "ln",
    "cap",
    "peak_open_usd",
    "S",
    "S_own",
    "own_band",
];

fn heads(parts: &[&str], more: &[String]) -> Vec<String> {
    parts
        .iter()
        .map(|s| s.to_string())
        .chain(more.iter().cloned())
        .collect()
}

fn put_s(out: &Path, name: &str, head: &[String], rows: &[Vec<String>]) -> Result<()> {
    let h: Vec<&str> = head.iter().map(String::as_str).collect();
    put(out, name, &h, rows)
}

/// The M2 line of `m` against `r` (a plateau test, F2).
fn m2_row(var: Var, rn: &str, m: &Cell, grid: &[&Cell], r: &Refs) -> Vec<String> {
    let (y, n) = y_of(grid, m);
    let gn = gain_of(m, r);
    let above = neighbours(grid, m)
        .iter()
        .filter(|x| x.2.s_own() > r.own)
        .count();
    let note = if n < 8 {
        format!("M2 on {n} of 8 neighbours, not bracketed")
    } else {
        "bracketed on every axis".to_string()
    };
    vec![
        var.name().to_string(),
        rn.to_string(),
        m.id.to_string(),
        format!("{n} of 8"),
        fmt_f(y, 2),
        fmt_f(gn.gain, 2),
        yn(gn.gain > y),
        format!("{above} of {n}"),
        yn(gn.holds),
        yn(gn.holds && gn.gain > y),
        note,
    ]
}

struct Triple<'a> {
    ls: f64,
    lr: f64,
    cap: f64,
    /// the cells at `ln` 9, 11, 13, 15
    by_ln: [Option<&'a Cell>; 4],
}

impl Triple<'_> {
    fn at(&self, i: usize) -> Option<&Cell> {
        self.by_ln.get(i).copied().flatten()
    }
}

fn triples<'a>(grid: &[&'a Cell]) -> Vec<Triple<'a>> {
    let mut out = Vec::new();
    for ls in lv(grid, 0) {
        for lr in lv(grid, 3) {
            for cap in lv(grid, 4) {
                let find = |ln: f64| {
                    grid.iter().copied().find(|c| {
                        same(axv(c, 0), ls)
                            && same(axv(c, 3), lr)
                            && same(axv(c, 4), cap)
                            && same(axv(c, 2), ln)
                    })
                };
                out.push(Triple {
                    ls,
                    lr,
                    cap,
                    by_ln: [
                        find(LN_LEVELS[0]),
                        find(LN_LEVELS[1]),
                        find(LN_LEVELS[2]),
                        find(LN_LEVELS[3]),
                    ],
                });
            }
        }
    }
    out
}

/// The paired differences `ln` 13 - 11 and 15 - 11 over the triples whose three cells all pass `var`.
fn m3_summary(tr: &[Triple], var: Var) -> Vec<String> {
    let (mut d13, mut d15) = (Vec::new(), Vec::new());
    for t in tr {
        if let (Some(a), Some(b), Some(c)) = (t.at(1), t.at(2), t.at(3)) {
            if var.ok(a) && var.ok(b) && var.ok(c) {
                d13.push(b.s_own() - a.s_own());
                d15.push(c.s_own() - a.s_own());
            }
        }
    }
    let pos = |d: &[f64]| d.iter().filter(|x| **x > 0.0).count();
    vec![
        var.name().to_string(),
        tr.len().to_string(),
        d13.len().to_string(),
        fmt_f(median(&d13), 2),
        pos(&d13).to_string(),
        fmt_f(median(&d15), 2),
        pos(&d15).to_string(),
    ]
}

/// The lots filled at rung index >= `DEEP_RUNG` per cell and phase, and every (cell, phase) seen in the dump pass's `fills.tsv`.
fn deep_fills(path: &Path) -> Result<BTreeMap<u32, BTreeMap<String, u64>>> {
    let f = std::fs::File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut lines = BufReader::new(f).lines();
    let head: Vec<String> = lines
        .next()
        .ok_or_else(|| anyhow!("fills.tsv: empty"))??
        .split('\t')
        .map(str::to_string)
        .collect();
    let ix = |n: &str| {
        head.iter()
            .position(|h| h == n)
            .ok_or_else(|| anyhow!("fills.tsv: no column {n}"))
    };
    let (ic, ip, ir) = (ix("cell")?, ix("phase")?, ix("rung")?);
    let mut out: BTreeMap<u32, BTreeMap<String, u64>> = BTreeMap::new();
    for line in lines {
        let line = line?;
        let t: Vec<&str> = line.split('\t').collect();
        let at = |i: usize| t.get(i).copied().unwrap_or("");
        let id: u32 = at(ic).parse().context("fills: cell")?;
        let rung: usize = at(ir).parse().context("fills: rung")?;
        *out.entry(id)
            .or_default()
            .entry(at(ip).to_string())
            .or_insert(0) += u64::from(rung >= DEEP_RUNG);
    }
    Ok(out)
}

/// The top-3-coin share of the cell's net over the tune months, in %: per phase `(c1 + c2 + c3) / net`, the median over the phases (`coin3.tsv`, span `tune`).
fn top3_share(c: &Cell, g: &Grid, coin3: &Tsv) -> f64 {
    let (Ok(ic), Ok(ip), Ok(is)) = (coin3.col("cell"), coin3.col("phase"), coin3.col("span"))
    else {
        return f64::NAN;
    };
    let (Ok(c1), Ok(c2), Ok(c3)) = (
        coin3.col("c1_net"),
        coin3.col("c2_net"),
        coin3.col("c3_net"),
    ) else {
        return f64::NAN;
    };
    let mut v = Vec::new();
    for (p, name) in g.parts.iter().enumerate() {
        let net: f64 = (0..g.blocks.len())
            .filter_map(|b| c.row(g, p, b))
            .map(|r| r.net)
            .sum();
        let id = c.id.to_string();
        let Some(r) = coin3
            .rows
            .iter()
            .find(|r| fld(r, ic) == id && fld(r, ip) == name && fld(r, is) == "tune")
        else {
            continue;
        };
        let top: f64 = [c1, c2, c3]
            .iter()
            .map(|&i| fld(r, i).parse::<f64>().unwrap_or(f64::NAN))
            .sum();
        v.push(top / net * 100.0);
    }
    median(&v)
}

/// The sum of the same-side cap refusals (`d_rej_cap`) of every cell over its book rows.
fn cap_refusals(edge: &Path) -> Result<HashMap<u32, f64>> {
    let bk = Tsv::read(&edge.join("book.tsv"))?;
    let (ic, ir) = (bk.col("cell")?, bk.col("d_rej_cap")?);
    let mut m: HashMap<u32, f64> = HashMap::new();
    for r in &bk.rows {
        let id: u32 = fld(r, ic).parse().context("book cell id")?;
        *m.entry(id).or_insert(0.0) += num(fld(r, ir))?;
    }
    Ok(m)
}

/// The margin / marks pass: per (cell, month) the worst phase of the marked drawdown, the cross-margin breaches and the isolated liquidations, from the dump pass's `marks.tsv` and `margin.tsv`.
fn m5_rows(dir: &Path, ids: &[u32], g: &Grid) -> Result<Vec<Vec<String>>> {
    let mk = Tsv::read(&dir.join("marks.tsv"))?;
    let mg = Tsv::read(&dir.join("margin.tsv"))?;
    let (kc, kb, kdr, kdc, kdw) = (
        mk.col("cell")?,
        mk.col("block")?,
        mk.col("dd_real_usd")?,
        mk.col("dd_mtm_close_usd")?,
        mk.col("dd_mtm_worst_usd")?,
    );
    let (gc, gb) = (mg.col("cell")?, mg.col("block")?);
    let opt = |n: &str| mg.col(n).ok();
    let (a1, a25, rmin) = (opt("A1_breach_s"), opt("A2.5_breach_s"), opt("ratio_min"));
    let bn: Vec<Option<usize>> = ["B2_n", "B3_n", "B5_n", "B10_n"]
        .iter()
        .map(|n| opt(n))
        .collect();
    let val = |r: &[String], i: Option<usize>| {
        i.map_or(f64::NAN, |i| fld(r, i).parse::<f64>().unwrap_or(f64::NAN))
    };
    let mut rows = Vec::new();
    for &id in ids {
        let sid = id.to_string();
        for b in &g.blocks {
            let m: Vec<&Vec<String>> = mk
                .rows
                .iter()
                .filter(|r| fld(r, kc) == sid && fld(r, kb) == b)
                .collect();
            let n: Vec<&Vec<String>> = mg
                .rows
                .iter()
                .filter(|r| fld(r, gc) == sid && fld(r, gb) == b)
                .collect();
            if m.is_empty() {
                continue;
            }
            let col = |i: usize| -> Vec<f64> {
                m.iter()
                    .map(|r| fld(r, i).parse::<f64>().unwrap_or(f64::NAN) / D0 * 100.0)
                    .collect()
            };
            let worst = |v: &[f64]| v.iter().copied().fold(f64::NAN, f64::max);
            let breached = |i: Option<usize>| n.iter().filter(|r| val(r, i) > 0.0).count();
            let lowest = n.iter().map(|r| val(r, rmin)).fold(f64::NAN, f64::min);
            let mut row = vec![
                sid.clone(),
                b.clone(),
                m.len().to_string(),
                fmt_f(worst(&col(kdr)), 2),
                fmt_f(worst(&col(kdc)), 2),
                fmt_f(worst(&col(kdw)), 2),
                format!("{} of {}", breached(a1), n.len()),
                format!("{} of {}", breached(a25), n.len()),
                fmt_f(lowest, 3),
            ];
            for &i in &bn {
                let v: Vec<f64> = n.iter().map(|r| val(r, i)).collect();
                row.push(fmt_f(median(&v), 1));
            }
            rows.push(row);
        }
    }
    Ok(rows)
}

/// A cell's month: % of the book's own peak open per 30 days (`net_pct30` x D0 / peak), the median over the phases.
fn month_own(c: &Cell, g: &Grid, b: usize) -> f64 {
    let v: Vec<f64> = (0..g.parts.len())
        .filter_map(|p| c.row(g, p, b))
        .map(|r| r.pct * D0 / c.peak)
        .collect();
    median(&v)
}

/// The rank of a value among the candidates' months (1 = highest; ties share the better rank).
fn rank_in(cs: &[&Cell], v: f64, g: &Grid, b: usize) -> usize {
    1 + cs.iter().filter(|x| month_own(x, g, b) > v).count()
}

/// M6 (F1): the month concentration; returns the label «chosen on November» for M*.
fn m6(
    a: &LadderArgs,
    g: &Grid,
    cs: &[&Cell],
    subjects: &[(String, &Cell)],
    star: &Cell,
    refs: [(&str, Option<&Cell>); 2],
) -> Result<bool> {
    let blocks = &g.blocks;
    let mut head: Vec<String> = ["subject", "cell", "S_own"].map(String::from).to_vec();
    for b in blocks {
        head.push(format!("own_pct_{b}"));
        head.push(format!("rank_{b}"));
    }
    head.push("lowest_block".to_string());
    let mut rows = Vec::new();
    let mut ranks_star: Vec<usize> = Vec::new();
    for (name, c) in subjects {
        let mut r = vec![name.clone(), c.id.to_string(), fmt_f(c.s_own(), 2)];
        for b in 0..blocks.len() {
            let v = month_own(c, g, b);
            let k = rank_in(cs, v, g, b);
            if c.id == star.id && name == "M*" {
                ranks_star.push(k);
            }
            r.push(fmt_f(v, 2));
            r.push(format!("{k} of {}", cs.len()));
        }
        r.push(c.min_block.clone());
        rows.push(r);
    }
    put_s(&a.out, "m6.tsv", &head, &rows)?;
    // the gain split by month
    let mut gh: Vec<String> = ["R", "S_own_gain"].map(String::from).to_vec();
    gh.extend(blocks.iter().map(|b| format!("gain_{b}")));
    let mut grows = Vec::new();
    for (rn, rc) in refs {
        let Some(rc) = rc else { continue };
        let mut r = vec![rn.to_string(), fmt_f(star.s_own() - rc.s_own(), 2)];
        for b in 0..blocks.len() {
            r.push(fmt_f(month_own(star, g, b) - month_own(rc, g, b), 2));
        }
        grows.push(r);
    }
    put_s(&a.out, "m6-gain.tsv", &gh, &grows)?;
    // the count of candidates whose lowest block is November, all and in the top 20 by S_own
    let nov = |c: &Cell| c.min_block.contains("November");
    let n_nov = cs.iter().filter(|c| nov(c)).count();
    let top20: Vec<&Cell> = by_own(cs).into_iter().take(20).collect();
    let n20 = top20.iter().filter(|c| nov(c)).count();
    // the label: M* in the top 5 for November and outside the top 20 in October or December
    let ni = blocks.iter().position(|b| b == NOV_BLOCK);
    let chosen = ni.is_some_and(|ni| {
        ranks_star.get(ni).is_some_and(|&k| k <= 5)
            && ranks_star
                .iter()
                .enumerate()
                .any(|(i, &k)| i != ni && k > 20)
    });
    put(
        &a.out,
        "m6-counts.tsv",
        &["item", "value"],
        &[
            vec!["candidates".to_string(), cs.len().to_string()],
            vec![
                "candidates whose lowest block is November".to_string(),
                n_nov.to_string(),
            ],
            vec![
                "top 20 by S_own whose lowest block is November".to_string(),
                format!("{n20} of {}", top20.len()),
            ],
            vec!["M* chosen on November".to_string(), yn(chosen)],
        ],
    )?;
    Ok(chosen)
}

/// `ladder-tables --run m`: the M1 - M6 tables over the rows of the edge stage (the generic tables were written before).
pub(super) fn run(
    a: &LadderArgs,
    cells: &[Cell],
    g: &Grid,
    (r373, r245): (&Refs, &Refs),
) -> Result<()> {
    let grid = grid_rows(cells);
    let get = |id: u32| cells.iter().find(|c| c.id == id);
    let c373 = get(ROW_373);
    let c245 = get(ROW_245);
    let mut m1 = Vec::new();
    let mut m2 = Vec::new();
    let mut m2n = Vec::new();
    let mut stars: Vec<(Var, &Cell)> = Vec::new();
    for var in VARS {
        let cs = cands(&grid, var);
        let Some(m) = best(&cs) else { continue };
        stars.push((var, m));
        for (rn, r) in [("373", r373), ("245", r245)] {
            let gn = gain_of(m, r);
            let mut row = vec![var.name().to_string()];
            row.extend(star_cols(m));
            row.extend([
                rn.to_string(),
                fmt_f(r.own, 2),
                fmt_f(r.band * D0 / r.peak, 2),
                fmt_f(gn.gain, 2),
                fmt_f(gn.bar, 2),
                yn(gn.holds),
            ]);
            m1.push(row);
            m2.push(m2_row(var, rn, m, &grid, r));
        }
        for (ax, dir, n) in neighbours(&grid, m) {
            m2n.push(vec![
                var.name().to_string(),
                m.id.to_string(),
                ax.to_string(),
                dir.to_string(),
                n.id.to_string(),
                fmt_f(n.s_own(), 2),
                yn(var.ok(n)),
            ]);
        }
    }
    let (_, star) = *stars
        .iter()
        .find(|(v, _)| *v == Var::With)
        .ok_or_else(|| anyhow!("no grid cell passes (a), (e), (p)"))?;
    let h1 = heads(
        &["variant"],
        &STAR_HEAD
            .iter()
            .map(|s| s.to_string())
            .chain(["R", "R_S_own", "R_own_band", "gain", "bar", "gain_gt_bar"].map(String::from))
            .collect::<Vec<_>>(),
    );
    put_s(&a.out, "m1.tsv", &h1, &m1)?;
    // the control rows: the centre, run L's rows re-run (equal to the stored S_own), run K's 2874
    let mut refs_rows = Vec::new();
    for (id, stored) in [
        (0, None),
        (ROW_373, Some(r373)),
        (241, None),
        (ROW_245, Some(r245)),
        (243, None),
    ] {
        if let Some(c) = get(id) {
            refs_rows.push(vec![
                id.to_string(),
                fmt_f(c.s, 4),
                fmt_f(c.s_own(), 2),
                fmt_f(c.peak, 0),
                c.flags.clone(),
                stored.map_or(String::new(), |r| fmt_f(r.own, 2)),
                stored.map_or(String::new(), |r| fmt_f(c.s_own() - r.own, 4)),
            ]);
        }
    }
    put(
        &a.out,
        "m1-refs.tsv",
        &[
            "cell",
            "S",
            "S_own",
            "peak_open_usd",
            "flags_abcdehp",
            "run_L_stored_S_own",
            "rerun_minus_stored",
        ],
        &refs_rows,
    )?;
    put(
        &a.out,
        "m2.tsv",
        &[
            "variant",
            "R",
            "M_star",
            "neighbours",
            "Y",
            "gain",
            "gain_gt_Y",
            "neighbours_above_R",
            "M1_holds",
            "holds_beyond_best_of_N",
            "note",
        ],
        &m2,
    )?;
    put(
        &a.out,
        "m2-neighbours.tsv",
        &[
            "variant",
            "M_star",
            "axis",
            "step",
            "cell",
            "S_own",
            "passes_variant",
        ],
        &m2n,
    )?;
    let y373 = c373.map(|c| (c, y_of(&grid, c)));
    put(
        &a.out,
        "m2-refs.tsv",
        &["R", "cell", "neighbours", "Y"],
        &[
            y373.map_or_else(
                || {
                    vec![
                        "373".to_string(),
                        "none".to_string(),
                        String::new(),
                        String::new(),
                    ]
                },
                |(c, (y, n))| {
                    vec![
                        "373".to_string(),
                        c.id.to_string(),
                        format!("{n} of 8"),
                        fmt_f(y, 2),
                    ]
                },
            ),
            vec![
                "245".to_string(),
                ROW_245.to_string(),
                "not on this grid".to_string(),
                String::new(),
            ],
        ],
    )?;
    // M3
    let tr = triples(&grid);
    let mut t_rows = Vec::new();
    for t in &tr {
        let own = |i: usize| t.at(i).map_or(String::new(), |c| fmt_f(c.s_own(), 2));
        let removed: Vec<String> = [2usize, 3]
            .iter()
            .filter_map(|&i| t.at(i))
            .filter(|c| Var::Without.ok(c) && !Var::With.ok(c))
            .map(|c| fmt_g(axv(c, 2), 3))
            .collect();
        let ok = |i: usize| yn(t.at(i).is_some_and(|c| Var::With.ok(c)));
        t_rows.push(vec![
            fmt_g(t.ls, 6),
            fmt_g(t.lr, 6),
            fmt_g(t.cap, 6),
            own(0),
            own(1),
            own(2),
            own(3),
            ok(1),
            ok(2),
            ok(3),
            removed.join(" "),
        ]);
    }
    put(
        &a.out,
        "m3-triples.tsv",
        &[
            "ls",
            "lr",
            "cap",
            "S_own_ln9",
            "S_own_ln11",
            "S_own_ln13",
            "S_own_ln15",
            "ln11_passes",
            "ln13_passes",
            "ln15_passes",
            "ln_removed_by_e",
        ],
        &t_rows,
    )?;
    let m3: Vec<Vec<String>> = VARS.iter().map(|v| m3_summary(&tr, *v)).collect();
    put(
        &a.out,
        "m3.tsv",
        &[
            "variant",
            "triples",
            "triples_with_ln11_13_15_candidates",
            "median_ln13_minus_ln11",
            "positive_ln13",
            "median_ln15_minus_ln11",
            "positive_ln15",
        ],
        &m3,
    )?;
    // F6: the lots at rung index >= 11 per phase of every `ln` 13 / 15 cell (the dump pass)
    let deep = match &a.fills {
        Some(f) => Some(deep_fills(f)?),
        None => None,
    };
    let wide: Vec<&Cell> = grid.iter().copied().filter(|c| axv(c, 2) > 12.5).collect();
    let mut dh: Vec<String> = ["cell", "ls", "lr", "ln", "cap"].map(String::from).to_vec();
    dh.extend(g.parts.iter().map(|p| format!("deep_lots_phase_{p}")));
    dh.push("deep_lots_total".to_string());
    let mut d_rows = Vec::new();
    let (mut seen, mut zero) = (0usize, 0usize);
    for c in &wide {
        let per = deep.as_ref().and_then(|d| d.get(&c.id));
        let mut r = vec![
            c.id.to_string(),
            fmt_g(axv(c, 0), 6),
            fmt_g(axv(c, 3), 6),
            fmt_g(axv(c, 2), 6),
            fmt_g(axv(c, 4), 6),
        ];
        let counts: Vec<Option<u64>> = g
            .parts
            .iter()
            .map(|p| per.and_then(|m| m.get(p)).copied())
            .collect();
        r.extend(
            counts
                .iter()
                .map(|x| x.map_or("n/a".to_string(), |v| v.to_string())),
        );
        if per.is_some() {
            seen += 1;
            let total: u64 = counts.iter().flatten().sum();
            zero += usize::from(total == 0);
            r.push(total.to_string());
        } else {
            r.push("n/a".to_string());
        }
        d_rows.push(r);
    }
    put_s(&a.out, "m3-deep.tsv", &dh, &d_rows)?;
    // M4
    let with_c = cands(&grid, Var::With);
    let top5: Vec<&Cell> = {
        let sorted = by_own(&with_c);
        distinct_top(&sorted, TOP_M)
    };
    let coin3 = Tsv::read(&a.edge.join("coin3.tsv")).ok();
    let refused = cap_refusals(&a.edge).unwrap_or_default();
    let mut mh: Vec<String> = [
        "rank",
        "cell",
        "d1_ls",
        "deepest_rung_units",
        "lr",
        "ln",
        "cap",
        "peak_open_usd",
        "S",
        "S_own",
        "top3_coin_share_pct",
        "cap_refusals",
    ]
    .map(String::from)
    .to_vec();
    for b in &g.blocks {
        mh.push(format!("positions_{b}"));
        mh.push(format!("pct_D0_{b}"));
        mh.push(format!("dd_real_pct_D0_{b}"));
    }
    let mut m4 = Vec::new();
    for (i, c) in top5.iter().enumerate() {
        let deepest = axv(c, 0) * axv(c, 3).powf(axv(c, 2) - 1.0);
        let mut r = vec![
            (i + 1).to_string(),
            c.id.to_string(),
            fmt_g(axv(c, 0), 6),
            fmt_g(deepest, 4),
            fmt_g(axv(c, 3), 6),
            fmt_g(axv(c, 2), 6),
            fmt_g(axv(c, 4), 6),
            fmt_f(c.peak, 0),
            fmt_f(c.s, 2),
            fmt_f(c.s_own(), 2),
            coin3
                .as_ref()
                .map_or(String::new(), |t| fo(top3_share(c, g, t), 1)),
            fmt_f(refused.get(&c.id).copied().unwrap_or(f64::NAN), 0),
        ];
        for b in 0..g.blocks.len() {
            let m = c.month(g, b);
            r.extend([fmt_f(m[0], 0), fmt_f(m[1], 2), fmt_f(m[5], 2)]);
        }
        m4.push(r);
    }
    put_s(&a.out, "m4.tsv", &mh, &m4)?;
    let mut e_rows = Vec::new();
    for (var, m) in &stars {
        let mut bracketed = 0;
        for &(name, ax) in &M_AX {
            let levels = lv(&grid, ax);
            let pos = levels.iter().position(|&x| same(x, axv(m, ax)));
            let edge = pos.and_then(|i| {
                if i == 0 {
                    Some("lowest")
                } else if i + 1 == levels.len() {
                    Some("highest")
                } else {
                    None
                }
            });
            bracketed += usize::from(edge.is_none());
            e_rows.push(vec![
                var.name().to_string(),
                m.id.to_string(),
                name.to_string(),
                fmt_g(axv(m, ax), 6),
                pos.map_or(String::new(), |i| format!("{} of {}", i + 1, levels.len())),
                edge.unwrap_or("inside").to_string(),
                if edge.is_none() {
                    "bracketed"
                } else {
                    "not bracketed"
                }
                .to_string(),
            ]);
        }
        e_rows.push(vec![
            var.name().to_string(),
            m.id.to_string(),
            "all".to_string(),
            String::new(),
            String::new(),
            String::new(),
            format!("bracketed on {bracketed} of 4 axes"),
        ]);
    }
    put(
        &a.out,
        "m4-edges.tsv",
        &[
            "variant", "M_star", "axis", "level", "position", "edge", "reading",
        ],
        &e_rows,
    )?;
    let mut cap_rows = Vec::new();
    for cap in CAP_ORDER {
        for ln in LN_LEVELS {
            let cs: Vec<&Cell> = grid
                .iter()
                .copied()
                .filter(|c| same(axv(c, 4), cap) && same(axv(c, 2), ln))
                .collect();
            let binds = cs
                .iter()
                .filter(|c| refused.get(&c.id).copied().unwrap_or(0.0) > 0.0)
                .count();
            let twins = cs
                .iter()
                .filter(|c| {
                    grid.iter().any(|t| {
                        same(axv(t, 4), 0.0)
                            && same(axv(t, 0), axv(c, 0))
                            && same(axv(t, 3), axv(c, 3))
                            && same(axv(t, 2), ln)
                            && t.fp == c.fp
                    })
                })
                .count();
            cap_rows.push(vec![
                fmt_g(cap, 3),
                fmt_g(ln, 3),
                cs.len().to_string(),
                binds.to_string(),
                if same(cap, 0.0) {
                    String::new()
                } else {
                    twins.to_string()
                },
            ]);
        }
    }
    put(
        &a.out,
        "m4-cap.tsv",
        &[
            "cap",
            "ln",
            "cells",
            "cells_with_cap_refusals",
            "same_book_as_cap_none_twin",
        ],
        &cap_rows,
    )?;
    // M5: the marks and margin pass of the top 3 by S_own, 373 and 245 (from the dump pass)
    let mut m5_ids: Vec<u32> = top5.iter().take(3).map(|c| c.id).collect();
    for c in [c373, c245].into_iter().flatten() {
        if !m5_ids.contains(&c.id) {
            m5_ids.push(c.id);
        }
    }
    let m5 = match a.fills.as_deref().and_then(Path::parent) {
        Some(dir) if dir.join("marks.tsv").exists() && dir.join("margin.tsv").exists() => {
            Some(m5_rows(dir, &m5_ids, g)?)
        }
        _ => None,
    };
    put(
        &a.out,
        "m5.tsv",
        &[
            "cell",
            "block",
            "phases",
            "dd_real_pct_D0_worst",
            "dd_mtm_close_pct_D0_worst",
            "dd_mtm_worst_pct_D0_worst",
            "cross_1pct_breach_phases",
            "cross_2_5pct_breach_phases",
            "ratio_min_lowest",
            "B2_n_med",
            "B3_n_med",
            "B5_n_med",
            "B10_n_med",
        ],
        &m5.unwrap_or_default(),
    )?;
    // M6
    let mut subjects: Vec<(String, &Cell)> = vec![("M*".to_string(), star)];
    for (n, c) in [("373", c373), ("245", c245)] {
        if let Some(c) = c {
            subjects.push((n.to_string(), c));
        }
    }
    for (i, c) in top5.iter().enumerate() {
        subjects.push((format!("top{}", i + 1), c));
    }
    let chosen = m6(
        a,
        g,
        &with_c,
        &subjects,
        star,
        [("373", c373), ("245", c245)],
    )?;
    // the thesis and its label (amendment, written before the numbers): M1 holds, M2 holds, M* has `ln` 13 or 15, M6 not «chosen on November»
    let gn = gain_of(star, r373);
    let (y, nn) = y_of(&grid, star);
    let parts = [
        ("M1 holds over 373 (gain > max(own bands, 4.73))", gn.holds),
        (
            "M2 holds (gain > Y: a plateau, not a best-of-N draw)",
            gn.gain > y,
        ),
        ("M* has ln 13 or 15 (M3)", axv(star, 2) > 12.5),
        ("M6 does not say chosen on November", !chosen),
    ];
    let failed: Vec<&str> = parts.iter().filter(|p| !p.1).map(|p| p.0).collect();
    let label = if failed.is_empty() {
        "supported on the tune months".to_string()
    } else {
        format!("not supported: {}", failed.join("; "))
    };
    let mut rd: Vec<Vec<String>> = parts
        .iter()
        .map(|p| vec![p.0.to_string(), yn(p.1), String::new()])
        .collect();
    rd.push(vec![
        "M* (WITH (e))".to_string(),
        star.id.to_string(),
        format!(
            "S_own {} gain {} bar {} Y {} neighbours {nn} of 8",
            fmt_f(star.s_own(), 2),
            fmt_f(gn.gain, 2),
            fmt_f(gn.bar, 2),
            fmt_f(y, 2)
        ),
    ]);
    rd.push(vec![
        "thesis label".to_string(),
        label.clone(),
        String::new(),
    ]);
    put(&a.out, "m-reading.tsv", &["item", "value", "detail"], &rd)?;
    // the counts
    let books: HashSet<&str> = grid.iter().map(|c| c.fp.as_str()).collect();
    let bases: HashSet<&str> = cells.iter().map(|c| c.base.as_str()).collect();
    let summary = vec![
        vec![
            "rows in the edge stage".to_string(),
            cells.len().to_string(),
        ],
        vec![
            "grid rows (ids 1 - 240)".to_string(),
            grid.len().to_string(),
        ],
        vec!["distinct base strings".to_string(), bases.len().to_string()],
        vec![
            "distinct books among the grid rows".to_string(),
            books.len().to_string(),
        ],
        vec![
            "grid candidates WITH (e)".to_string(),
            with_c.len().to_string(),
        ],
        vec![
            "grid candidates WITHOUT (e)".to_string(),
            cands(&grid, Var::Without).len().to_string(),
        ],
        vec!["ln 13 / 15 grid cells".to_string(), wide.len().to_string()],
        vec![
            "ln 13 / 15 cells with fills in the dump pass".to_string(),
            if deep.is_some() {
                seen.to_string()
            } else {
                "not computed: no fills.tsv yet".to_string()
            },
        ],
        vec![
            "ln 13 / 15 cells with 0 deep fills (rung index >= 11)".to_string(),
            if deep.is_some() {
                zero.to_string()
            } else {
                "not computed: no fills.tsv yet".to_string()
            },
        ],
    ];
    put(&a.out, "m-summary.tsv", &["item", "value"], &summary)?;
    // the dump pass: every `ln` 13 / 15 cell, the top 5 distinct books by S_own (WITH and WITHOUT), 373, 245 and both M*
    let mut ids: BTreeSet<u32> = wide.iter().map(|c| c.id).collect();
    ids.extend(top5.iter().map(|c| c.id));
    let top5_wo = {
        let sorted = by_own(&cands(&grid, Var::Without));
        distinct_top(&sorted, TOP_M)
    };
    ids.extend(top5_wo.iter().map(|c| c.id));
    ids.extend(stars.iter().map(|s| s.1.id));
    ids.extend([c373, c245].into_iter().flatten().map(|c| c.id));
    let text: String = ids.iter().map(|i| format!("{i}\n")).collect();
    write_file(&a.out.join("dump-ids.txt"), &text)?;
    println!(
        "ok m: M* {} S_own {} gain over 373 {} bar {} Y {} label: {label}",
        star.id,
        fmt_f(star.s_own(), 2),
        fmt_f(gn.gain, 2),
        fmt_f(gn.bar, 2),
        fmt_f(y, 2)
    );
    Ok(())
}

#[cfg(test)]
#[path = "ladder_m_tests.rs"]
mod tests;
