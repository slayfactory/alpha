//! TK-1125, H-490: who makes the blow, the TAPE marks (PS-1496 as amended by PS-1497). Owner: «возможно это работает алгос и нужно что то поискать в стакане» ·
//! «выяснить почему 5» · «проверь еще с ебаным шагом цены монеты».
//!
//! `t0` = the first moving print (`t_blow_ms`), `ref` = the last print at or before `t0 - 1000`, `E` = the extreme (column `extreme` of the engine's `blow-orders.tsv`; for a list without it, the running extreme
//! from `t0` until the first print 2 % back, at most 120 s). `sd` is OUR side (1 = buy after a fall, -1 = sell after a rise); the blow's way is `-sd` and its own side is the aggressor of that way.
//! Everything read is at or before `E`. Prices are integers (×1e8), quantities integers (×1e6).

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use anyhow::{Context, Result};

use crate::wickentry::blowlist::grid_step;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, i64_from_f64};
use crate::wickwalk::tape::{CoinTape, DAY_MS};

/// 18.12.2026 (an epoch day): the last open day; later days are closed.
pub const LAST_OPEN_DAY: i64 = 20_805;
/// prints of the minute below this: `twins` is unknown (PS-1497 point 5)
const TWINS_MIN_PRINTS: usize = 10;
/// history reached back for `twins` (61 minutes) and `h1` (60 minutes), ms
const BACK_MS: i64 = 3_800_000;
const EXT_WAIT_MS: i64 = 120_000;

pub const HEAD: &str = "coin\tsd\tt0\tref\text\tstatus\tt_e\tone\torders\tplace\ttwins\tw0\tn0\thm\thist_min\tm1\th1\twave\tstep_pct\tmax1s\tref_tape";

/// One blow of a list. `ref_px` / `ext` are the list's own strings (kept as the join key).
#[derive(Clone, Debug, PartialEq)]
pub struct Blow {
    pub coin: String,
    pub sd: i64,
    pub t0: i64,
    pub ref_col: String,
    pub ext_col: String,
    /// the list's bounce print, 0 = none
    pub t_bounce: i64,
}

/// The prints of one coin around a blow.
pub struct Tape<'a> {
    pub t: &'a [i64],
    pub p: &'a [i64],
    /// quantity ×1e6
    pub q: &'a [i64],
    /// the buyer was the maker: a sell hit the bid
    pub bm: &'a [bool],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Marks {
    pub status: &'static str,
    pub t_e: i64,
    pub one: f64,
    pub orders: usize,
    pub place: f64,
    pub twins: f64,
    pub w0: f64,
    pub n0: usize,
    pub hm: f64,
    pub hist_min: usize,
    pub m1: f64,
    pub h1: f64,
    pub wave: usize,
    pub max1s: f64,
    /// the reference price read from the tape (×1e8)
    pub ref_tape: i64,
}

/// The last print at or before `t`.
fn last_at(t: &[i64], at: i64) -> Option<usize> {
    t.partition_point(|&x| x <= at).checked_sub(1)
}

fn price(tp: &Tape<'_>, k: usize) -> i64 {
    tp.p.get(k).copied().unwrap_or(0)
}

fn time(tp: &Tape<'_>, k: usize) -> i64 {
    tp.t.get(k).copied().unwrap_or(i64::MAX)
}

/// The blow's own side: a rise is made by buyers (the maker sold), a fall by sellers.
fn own(tp: &Tape<'_>, k: usize, dir: i64) -> bool {
    tp.bm.get(k).copied().unwrap_or(false) == (dir < 0)
}

fn ratio(a: i64, b: i64) -> f64 {
    f64_from_i64(a) / f64_from_i64(b)
}

/// Share of the prints of the own side in `(a, b]` whose quantity stands three times or more among them, and their number.
pub fn twin_share(tp: &Tape<'_>, dir: i64, a: i64, b: i64) -> (f64, usize) {
    let s = tp.t.partition_point(|&x| x <= a);
    let e = tp.t.partition_point(|&x| x <= b);
    let mut qs: Vec<i64> = (s..e)
        .filter(|&k| own(tp, k, dir))
        .map(|k| tp.q.get(k).copied().unwrap_or(0))
        .collect();
    let n = qs.len();
    if n == 0 {
        return (f64::NAN, 0);
    }
    qs.sort_unstable();
    let mut twins = 0usize;
    for g in qs.chunk_by(|a, b| a == b) {
        if g.len() >= 3 {
            twins += g.len();
        }
    }
    (f64_from_usize(twins) / f64_from_usize(n), n)
}

/// `twins` of PS-1497 point 5: the minute ending at `t0 - 1000` over the mean of the 60 single minutes before it (minutes with 10 prints or more).
fn twins(tp: &Tape<'_>, dir: i64, t0: i64, m: &mut Marks) {
    let end = t0 - 1000;
    let (w0, n0) = twin_share(tp, dir, end - 60_000, end);
    let (mut sum, mut used) = (0.0, 0usize);
    for j in 1..=60 {
        let (w, n) = twin_share(tp, dir, end - 60_000 * (j + 1), end - 60_000 * j);
        if n >= TWINS_MIN_PRINTS {
            sum += w;
            used += 1;
        }
    }
    m.w0 = w0;
    m.n0 = n0;
    m.hist_min = used;
    m.hm = if used == 0 {
        f64::NAN
    } else {
        sum / f64_from_usize(used)
    };
    m.twins = if n0 >= TWINS_MIN_PRINTS && m.hm > 0.0 {
        w0 / m.hm
    } else {
        f64::NAN
    };
}

/// Bursts of the blow's side in the 60 s ending at `t0 - 1000`: prints with a one-second move of 2.5 % and more, a new burst after a second without one.
pub fn wave(tp: &Tape<'_>, dir: i64, t0: i64) -> usize {
    let (mut n, mut last) = (0usize, i64::MIN / 2);
    let mut k = tp.t.partition_point(|&x| x < t0 - 61_000);
    while time(tp, k) <= t0 - 1000 {
        if let Some(q) = last_at(tp.t, time(tp, k) - 1000) {
            let from = price(tp, q);
            if dir * (price(tp, k) - from) * 40 >= from {
                if time(tp, k) - last > 1000 {
                    n += 1;
                }
                last = time(tp, k);
            }
        }
        k += 1;
    }
    n
}

/// The extreme of a list without one: the running extreme from `t0` until the first print 2 % back from it, at most 120 s.
pub fn extreme_to_bounce(tp: &Tape<'_>, dir: i64, t0: i64) -> Option<i64> {
    let mut k = tp.t.partition_point(|&x| x < t0);
    let mut e = price(tp, k);
    if e == 0 {
        return None;
    }
    while time(tp, k) <= t0 + EXT_WAIT_MS {
        let p = price(tp, k);
        if dir * (p - e) > 0 {
            e = p;
        } else if dir * (e - p) * 50 >= e {
            break;
        }
        k += 1;
    }
    Some(e)
}

/// The marks of one blow; `ext` ×1e8 (`None`: by the bounce). The status says why a mark is unknown.
pub fn marks(tp: &Tape<'_>, sd: i64, t0: i64, ext: Option<i64>) -> Marks {
    let dir = -sd;
    let mut m = Marks {
        one: f64::NAN,
        place: f64::NAN,
        twins: f64::NAN,
        w0: f64::NAN,
        hm: f64::NAN,
        m1: f64::NAN,
        h1: f64::NAN,
        max1s: f64::NAN,
        ..Marks::default()
    };
    let Some(q) = last_at(tp.t, t0 - 1000) else {
        m.status = "no-ref";
        return m;
    };
    let rf = price(tp, q);
    m.ref_tape = rf;
    twins(tp, dir, t0, &mut m);
    m.wave = wave(tp, dir, t0);
    let back = |ms: i64| {
        last_at(tp.t, t0 - 1000 - ms).map_or(f64::NAN, |a| {
            100.0 * ratio(dir * (rf - price(tp, a)), price(tp, a))
        })
    };
    m.m1 = back(60_000);
    m.h1 = back(3_600_000);
    let Some(ext) = ext.or_else(|| extreme_to_bounce(tp, dir, t0)) else {
        m.status = "no-ext";
        return m;
    };
    let way = dir * (ext - rf);
    if way <= 0 {
        m.status = "no-way";
        return m;
    }
    let (mut run, mut best, mut before, mut k) = (rf, 0i64, rf, q + 1);
    let mut max1s = 0.0f64;
    while k < tp.t.len() && dir * (run - ext) < 0 {
        let ms = time(tp, k);
        let was = run;
        let mut any = false;
        // the millisecond of `E` is cut at the print that reaches it: what follows in it may stand past `E`, after our bounce
        while k < tp.t.len() && time(tp, k) == ms && dir * (run - ext) < 0 {
            let p = price(tp, k);
            if dir * (p - run) > 0 {
                run = p;
            }
            any |= own(tp, k, dir);
            if ms >= t0 {
                if let Some(a) = last_at(tp.t, ms - 1000) {
                    max1s = max1s.max(100.0 * ratio(dir * (p - price(tp, a)), price(tp, a)));
                }
            }
            k += 1;
        }
        if dir * (run - was) > best {
            best = dir * (run - was);
            before = was;
        }
        m.orders += usize::from(any);
        m.t_e = ms;
    }
    if dir * (run - ext) < 0 {
        m.status = "no-ext";
        return m;
    }
    m.status = "ok";
    m.one = ratio(best, way);
    m.place = ratio(dir * (before - rf), way);
    m.max1s = max1s;
    m
}

/// A tab table with a header: the rows and the place of each wanted column.
pub struct Table {
    pub cols: HashMap<String, usize>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn read(path: &Path) -> Result<Table> {
        let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
        Ok(Table::parse(&text))
    }

    pub fn parse(text: &str) -> Table {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let cols = lines
            .next()
            .unwrap_or("")
            .split('\t')
            .enumerate()
            .map(|(i, c)| (c.to_string(), i))
            .collect();
        let rows = lines
            .map(|l| l.split('\t').map(String::from).collect())
            .collect();
        Table { cols, rows }
    }

    /// The column of a row, empty when the table or the row lacks it.
    pub fn get<'a>(&self, row: &'a [String], col: &str) -> &'a str {
        self.cols
            .get(col)
            .and_then(|&i| row.get(i))
            .map_or("", String::as_str)
    }
}

pub fn int(s: &str) -> i64 {
    s.parse().unwrap_or(0)
}

pub fn real(s: &str) -> f64 {
    s.parse().unwrap_or(f64::NAN)
}

/// A price of a list, ×1e8.
pub fn e8(s: &str) -> Option<i64> {
    let x = real(s);
    (x.is_finite() && x > 0.0).then(|| i64_from_f64((x * 1e8).round()))
}

/// The blows of one list: coin from `sym` when there is one (`blows.tsv`, whose `coin` is a number), else `coin`; `cells` empty = every row.
pub fn blows_of(tab: &Table, cells: &[i64], drop: &str) -> Vec<Blow> {
    let coin = if tab.cols.contains_key("sym") {
        "sym"
    } else {
        "coin"
    };
    tab.rows
        .iter()
        .filter(|r| cells.is_empty() || cells.contains(&int(tab.get(r, "cell"))))
        .filter(|r| tab.get(r, coin) != drop)
        .map(|r| {
            let ext = tab.get(r, "extreme");
            Blow {
                coin: tab.get(r, coin).to_string(),
                sd: int(tab.get(r, "sd")),
                t0: int(tab.get(r, "t_blow_ms")),
                ref_col: if ext.is_empty() {
                    String::new()
                } else {
                    tab.get(r, "ref_price").to_string()
                },
                ext_col: ext.to_string(),
                t_bounce: int(tab.get(r, "t_bounce_ms")),
            }
        })
        .collect()
}

#[derive(clap::Args, Debug)]
pub struct Args {
    /// lists of blows with a header: `blow-orders.tsv` of a run, or `blows.tsv`
    #[arg(long = "list", required = true)]
    pub lists: Vec<PathBuf>,
    /// only the rows of these cells (a `blow-orders.tsv`); none = every row
    #[arg(long, value_delimiter = ',')]
    pub cells: Vec<i64>,
    #[arg(long, default_value = "LYNUSDT")]
    pub drop: String,
    #[arg(long, default_value = crate::wickwalk::tape::ROOT)]
    pub root: PathBuf,
    #[arg(long, default_value_t = 2)]
    pub threads: usize,
    #[arg(long)]
    pub out: PathBuf,
}

#[derive(clap::Args, Debug)]
pub struct GateArgs {
    /// the output of `who-marks`
    #[arg(long)]
    pub marks: PathBuf,
    /// the critic's rows (`m.0 .. m.5`)
    #[arg(long, required = true, num_args = 1..)]
    pub critic: Vec<PathBuf>,
}

fn line(b: &Blow, m: &Marks, step_pct: f64) -> String {
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.6}\t{}\t{:.6}\t{:.6}\t{:.6}\t{}\t{:.6}\t{}\t{:.4}\t{:.4}\t{}\t{:.6}\t{:.4}\t{}",
        b.coin,
        b.sd,
        b.t0,
        b.ref_col,
        b.ext_col,
        m.status,
        m.t_e,
        m.one,
        m.orders,
        m.place,
        m.twins,
        m.w0,
        m.n0,
        m.hm,
        m.hist_min,
        m.m1,
        m.h1,
        m.wave,
        step_pct,
        m.max1s,
        f64_from_i64(m.ref_tape) / 1e8,
    )
}

/// The blows of one coin, in time order, off one tape.
fn coin_lines(root: &Path, coin: &str, blows: &[Blow]) -> Vec<String> {
    let mut tape = CoinTape::with_last_day(root, coin, LAST_OPEN_DAY);
    // the price step of a day, x 1e8 (0 without one)
    let mut steps: BTreeMap<i64, i64> = BTreeMap::new();
    blows
        .iter()
        .map(|b| {
            // of the day BEFORE the blow: nothing of the blow's day after it is read
            let day = b.t0.div_euclid(DAY_MS) - 1;
            let step_e8 = *steps.entry(day).or_insert_with(|| {
                let s = tape.slice(day * DAY_MS, (day + 1) * DAY_MS, day * DAY_MS);
                if s.ok {
                    grid_step(&s.pe8)
                } else {
                    0
                }
            });
            let a = b.t0 - BACK_MS;
            let end = b.t_bounce.max(b.t0 + EXT_WAIT_MS) + 1;
            let (s, usd, bm) = tape.slice_usd_bm(a, end, a);
            let q: Vec<i64> = usd
                .iter()
                .zip(&s.pe8)
                .map(|(&v, &p)| i64_from_f64((v / (f64_from_i64(p) / 1e8) * 1e6).round()))
                .collect();
            let tp = Tape {
                t: &s.t,
                p: &s.pe8,
                q: &q,
                bm: &bm,
            };
            let mut m = marks(&tp, b.sd, b.t0, e8(&b.ext_col));
            if s.t.is_empty() {
                m.status = "no-tape";
            }
            let step = if step_e8 > 0 {
                100.0 * f64_from_i64(step_e8) / f64_from_i64(m.ref_tape)
            } else {
                f64::NAN
            };
            line(b, &m, step)
        })
        .collect()
}

/// The marks of every blow of the lists (each once), one pass a coin, coins in parallel.
pub fn run(args: &Args) -> Result<()> {
    let mut by: BTreeMap<String, Vec<Blow>> = BTreeMap::new();
    let mut listed = 0usize;
    for path in &args.lists {
        for b in blows_of(&Table::read(path)?, &args.cells, &args.drop) {
            listed += 1;
            by.entry(b.coin.clone()).or_default().push(b);
        }
    }
    for v in by.values_mut() {
        v.sort_by(|a, b| {
            (a.t0, a.sd, &a.ext_col, &a.ref_col).cmp(&(b.t0, b.sd, &b.ext_col, &b.ref_col))
        });
        v.dedup_by(|a, b| {
            (a.t0, a.sd, &a.ext_col, &a.ref_col) == (b.t0, b.sd, &b.ext_col, &b.ref_col)
        });
    }
    let coins: Vec<(&String, &Vec<Blow>)> = by.iter().collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<BTreeMap<usize, Vec<String>>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|s| {
        for _ in 0..args.threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some((coin, blows)) = coins.get(i) else {
                    break;
                };
                let lines = coin_lines(&args.root, coin, blows);
                if let Ok(mut d) = done.lock() {
                    d.insert(i, lines);
                }
            });
        }
    });
    let done = done.into_inner().unwrap_or_default();
    let mut out = String::from(HEAD);
    out.push('\n');
    let mut n = 0usize;
    for l in done.values().flatten() {
        n += 1;
        writeln!(out, "{l}")?;
    }
    std::fs::write(&args.out, out).with_context(|| args.out.display().to_string())?;
    println!(
        "who-marks: rows listed {listed}, blows {n}, coins {} -> {}",
        coins.len(),
        args.out.display()
    );
    Ok(())
}

/// Gate (a): my `one`, `orders`, `twins` parts against the critic's rows (`marks.rs` of the critic: 8 input fields `coin sd t_blow t_bounce ref ext max1s gone`, then `te one n_txt n_all lev mc mc0 m w1 n1 w0 n0 hm step flag`).
pub fn gate(args: &GateArgs) -> Result<()> {
    let tab = Table::read(&args.marks)?;
    let key = |coin: &str, sd: &str, t0: &str, ext: &str| {
        format!("{coin} {sd} {t0} {}", e8(ext).unwrap_or(0))
    };
    let by: HashMap<String, &Vec<String>> = tab
        .rows
        .iter()
        .map(|r| {
            let g = |c| tab.get(r, c);
            (key(g("coin"), g("sd"), g("t0"), g("ext")), r)
        })
        .collect();
    let names = ["one", "orders", "w0", "n0", "hm"];
    let at = [9usize, 11, 18, 19, 20];
    let (mut n, mut missing, mut off) = (0usize, 0usize, [0usize; 5]);
    for path in &args.critic {
        let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
        for l in text.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            let g = |i: usize| f.get(i).copied().unwrap_or("");
            n += 1;
            let k = key(g(0), g(1), g(2), g(5));
            let Some(r) = by.get(&k) else {
                missing += 1;
                println!("missing\t{k}");
                continue;
            };
            for (j, (&name, &i)) in names.iter().zip(&at).enumerate() {
                let (a, b) = (real(tab.get(r, name)), real(g(i)));
                let same = (a - b).abs() <= 1.5e-4 || (a.is_nan() && b.is_nan());
                if !same {
                    if let Some(c) = off.get_mut(j) {
                        *c += 1;
                    }
                    println!(
                        "differs\t{k}\t{name}\tmine {a}\tcritic {b}\tstatus {}",
                        tab.get(r, "status")
                    );
                }
            }
        }
    }
    println!("who-gate: critic rows {n}, missing here {missing}");
    for (name, c) in names.iter().zip(off) {
        println!("who-gate: {name} differs on {c}");
    }
    Ok(())
}
