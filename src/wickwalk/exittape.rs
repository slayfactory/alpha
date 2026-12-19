//! TK-1125 T1 raw-tape read (`alpha-wick exittape`, decision В-345, critic record `tk1125-critic-2026-12-19-exit-t1-result.md` F1 / F4): the cache holds prints only inside the windows, so a position that T1 carries over the
//! later windows is read again on the RAW tick store. The three groups the critic named are the point: the OPEN positions (the cache never saw the floor), the exits LIFTED by a later window's centre (`at_centre`) and the
//! exits crossed inside a gap (`gap_exit`); every other carried position is read too, as a control.
//!
//! Per (part, margin, position): (a) the first raw print that goes through the floor (the average entry plus the two maker fees plus the margin, more than half a tick through, as the walker fills) before the month end, and
//! when; (b) whether that print lies inside a cached window or in a gap, and what the cache booked instead; (c) the mark at the month end. The position is then walked on the continuous tape by the very rule of the cache
//! walk (`exitcarry::walk_tapes`): the order rests at `max(live centre, floor)`, the live centre is the Kalman grid of `grid_filter` run on the raw prints from two hours before the first position of the coin and month
//! (the grid of the part's phase), the fill is the first print more than half a tick through it, no fill before the month end = OPEN, marked at the last raw print (entry maker fee paid, no exit fee). The `$` of that walk
//! replaces the cache's `$` of the position.
//!
//! The positions come from `exitt1::carry_all` on the stored T1 rows, so they are the very rows of `exitt1-forced.tsv`; the tape is read only for the coin-time span of the positions of a coin and month (first `t_close`
//! minus the warm-up .. month end, plus 30 days for the informational «after the month» look).

use super::cache::{read_all, WinCache};
use super::exitaudit::{parse_eps, parse_fills, Tsv};
use super::exitcarry::{floor_of, walk_tapes, Carry, Start, Tape};
use super::exitfire::{self, FireRow, Scan};
use super::exitt1::{carry_all, Forced, WinIx};
use super::io::read_fills;
use super::kernel::{grid_filter, MK, POS, STEP};
use super::num::{f64_from_i64, f64_from_usize, i64_from_f64, usize_from_f64};
use super::run::WARM;
use super::tape::DAY_MS;
use crate::breakout::xgrid::xcols::{date_of_day, read_day_file};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Days after the month end that the informational look reads.
pub const AFTER_DAYS: i64 = 30;

/// What one position needs from the raw tape.
pub struct Spec<'a> {
    pub sd: f64,
    pub floor: f64,
    pub tick: f64,
    pub t_close: i64,
    /// the cache's own end of the carry (exit print or last cached print), ms
    pub t_end: i64,
    pub ms1: i64,
    pub after_ms: i64,
    /// (first print, last print) of the coin's later cached windows
    pub win: &'a [(i64, i64)],
}

/// What the raw tape says about one position (the first floor print, the mark, the silences).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Raw {
    /// first print from `t_close` on, before the month end, more than half a tick through the floor: (ms, price)
    pub t_floor: Option<(i64, f64)>,
    /// that print lies inside a cached window (`Some(true)`) or in a gap (`Some(false)`)
    pub in_window: Option<bool>,
    /// when no floor print in the month: the first one within `after_ms` after it (informational only)
    pub t_after: Option<(i64, f64)>,
    /// the last print before the month end
    pub mark: Option<(i64, f64)>,
    /// the raw price at the cache's own `t_end`, when a print has that very ms
    pub at_end: Option<f64>,
    /// longest silence between two raw prints from `t_close` to `end_t`, seconds
    pub max_gap_s: f64,
    /// prints read between `t_close` and `end_t`
    pub n_prints: usize,
}

fn in_any(win: &[(i64, i64)], x: i64) -> bool {
    win.iter().any(|&(a, b)| a <= x && x <= b)
}

/// The first floor print, the mark and the silences over the raw prints `t` / `p` (ascending); `end_t` = the end of the walked position (the silences are measured up to it).
pub fn scan(sp: &Spec, t: &[i64], p: &[f64], end_t: i64) -> Raw {
    let half = 0.5 * sp.tick;
    let j0 = t.partition_point(|&x| x < sp.t_close);
    let mut r = Raw::default();
    for (&tt, &pp) in t.iter().zip(p).skip(j0) {
        if tt == sp.t_end {
            r.at_end = Some(pp);
        }
        if tt >= sp.ms1 {
            if r.t_floor.is_none() && sp.sd * (pp - sp.floor) > half {
                r.t_after = Some((tt, pp));
            }
            if tt >= sp.after_ms || r.t_after.is_some() {
                break;
            }
            continue;
        }
        r.mark = Some((tt, pp));
        if r.t_floor.is_none() && sp.sd * (pp - sp.floor) > half {
            r.t_floor = Some((tt, pp));
            r.in_window = Some(in_any(sp.win, tt));
        }
    }
    let mut prev = sp.t_close;
    for &tt in t.iter().skip(j0).take_while(|&&tt| tt <= end_t) {
        r.n_prints += 1;
        r.max_gap_s = r.max_gap_s.max(f64_from_i64(tt - prev) / 1000.0);
        prev = tt;
    }
    r
}

/// `$` of the position's lots exited at `price`: two maker fees.
pub fn usd_at(sd: f64, avg_in: f64, n_fills: usize, price: f64) -> f64 {
    let cost = f64_from_usize(n_fills) * POS;
    cost * (sd * (price - avg_in) / avg_in * 1e4 - 2.0 * MK) / 1e4
}

/// `$` of the position's lots open at `price`: the entry maker fee paid, no exit fee.
pub fn usd_open(sd: f64, avg_in: f64, n_fills: usize, price: f64) -> f64 {
    let cost = f64_from_usize(n_fills) * POS;
    cost * (sd * (price - avg_in) / avg_in * 1e4 - MK) / 1e4
}

/// The position walked on the continuous raw tape by the rule of the cache walk: the prints `t` / `p` up to the month end, the live centre grid `c` (`w0` its first second); `None` when no print is left after `t_close`.
pub fn walk_raw(
    f: &Forced,
    floor: f64,
    tick: f64,
    t: &[i64],
    p: &[f64],
    c: &[f64],
    w0: i64,
) -> Option<Carry> {
    let j0 = t.partition_point(|&x| x < f.t_close);
    let tp = Tape {
        t: t.get(j0..)?,
        p: p.get(j0..)?,
        c,
        w0,
    };
    tp.t.first()?;
    let start = Start {
        last_price: f.avg_open,
        mae_usd: 0.0,
    };
    Some(walk_tapes(
        f.sd,
        f.avg_open,
        f.n_open,
        Some(floor),
        tick,
        f.t_close,
        f.t_close,
        start,
        &[tp],
    ))
}

/// Which of the three groups a carried position is in (`ctrl`: none, a control row).
pub fn groups_of(f: &Forced) -> String {
    let mut v = Vec::new();
    if !f.cr.reached {
        v.push("open");
    }
    if f.cr.at_centre {
        v.push("centre");
    }
    if f.cr.gap_exit {
        v.push("gap");
    }
    if v.is_empty() {
        "ctrl".to_string()
    } else {
        v.join("+")
    }
}

/// What the raw walk does to the cache's `$` of one carried position: `exit` (a fill before the month end), `open` (none: marked at the last raw print), `nodata` (no raw print: the cache's `$` stays).
pub fn kind_of(real: Option<&Carry>) -> &'static str {
    match real {
        Some(c) if c.reached => "exit",
        Some(_) => "open",
        None => "nodata",
    }
}

/// One analysed row.
pub struct TapeRow {
    pub part: String,
    pub m: i64,
    pub f: Forced,
    pub groups: String,
    pub phase: i64,
    pub tick: f64,
    pub floor: f64,
    pub ms1: i64,
    pub win: Vec<(i64, i64)>,
    pub raw: Raw,
    pub real: Option<Carry>,
    pub missing_days: usize,
    /// the fires of the depths of `--depths` on the carried prints (`exitfire`), when asked
    pub fires: Option<Scan>,
}

impl TapeRow {
    /// the `$` of the position after the raw read
    pub fn corrected_usd(&self) -> f64 {
        self.real.as_ref().map_or(self.f.cr.usd, |c| c.usd)
    }
}

/// The raw tape of one coin over `[a, b)`: prints in time order and the epoch days whose file is missing or unreadable.
pub(super) fn read_span(root: &Path, sym: &str, a: i64, b: i64) -> (Vec<i64>, Vec<f64>, Vec<i64>) {
    let (mut t, mut p, mut missing) = (Vec::new(), Vec::new(), Vec::new());
    for d in a.div_euclid(DAY_MS)..=(b - 1).div_euclid(DAY_MS) {
        let path = root.join(sym).join(format!("{sym}-{}.tk", date_of_day(d)));
        match path.exists().then(|| read_day_file(&path, d)).flatten() {
            Some(day) => {
                for (&tt, &pp) in day.t.iter().zip(&day.p) {
                    if tt >= a && tt < b {
                        t.push(tt);
                        p.push(f64_from_i64(pp) / 1e8);
                    }
                }
            }
            None => missing.push(d),
        }
    }
    (t, p, missing)
}

pub(super) fn phase_of(label: &str) -> Result<i64> {
    label
        .rsplit_once("-ph")
        .and_then(|(_, v)| v.parse::<i64>().ok())
        .ok_or_else(|| anyhow!("part label {label}: no -ph<ms> suffix"))
}

/// The carried positions of one part, per margin.
fn collect_part(
    label: &str,
    fills: &str,
    cache: &str,
    eqd: &Path,
    cell: &str,
    ms: &[i64],
) -> Result<Vec<TapeRow>> {
    let ff = read_fills(Path::new(fills))?;
    let ms1 = i64_from_f64(ff.meta_f64("ms1")?);
    let phase = phase_of(label)?;
    let coin_of: std::collections::HashMap<String, u32> =
        ff.syms.iter().map(|(c, s)| (s.clone(), *c)).collect();
    let mut file = fs::File::open(cache).with_context(|| format!("open {cache}"))?;
    let wins: Vec<WinCache> = read_all(&mut file)?;
    let ix = WinIx::new(&wins);
    let mut out = Vec::new();
    for &m in ms {
        let name = format!("{cell}-t1m{m}");
        let eps = parse_eps(&Tsv::parse(&fs::read_to_string(
            eqd.join(format!("episodes-{name}.tsv")),
        )?)?)?;
        let fl = parse_fills(&Tsv::parse(&fs::read_to_string(
            eqd.join(format!("fills-{name}.tsv")),
        )?)?)?;
        for f in carry_all(&eps, &fl, f64_from_i64(m), &ix, &coin_of)? {
            let coin = *coin_of
                .get(&f.sym)
                .ok_or_else(|| anyhow!("{} is not in the fills file", f.sym))?;
            let w = ix
                .get(coin, f.d)
                .ok_or_else(|| anyhow!("no cache window for {} D {}", f.sym, f.d))?;
            let win: Vec<(i64, i64)> = ix
                .later(coin, w.w0)
                .iter()
                .filter_map(|x| Some((*x.t.first()?, *x.t.last()?)))
                .collect();
            out.push(TapeRow {
                part: label.to_string(),
                m,
                groups: groups_of(&f),
                floor: floor_of(f.sd, f.avg_open, f64_from_i64(m), w.tick),
                phase,
                tick: w.tick,
                ms1,
                win,
                raw: Raw::default(),
                real: None,
                missing_days: 0,
                fires: None,
                f,
            });
        }
    }
    Ok(out)
}

/// What one coin-month job returns: per row index its `Raw`, its walk and the missing days inside its span.
type JobOut = Vec<(usize, Raw, Option<Carry>, usize, Option<Scan>)>;

/// One coin and month: read the raw tape once, run the live centre per phase, walk every row.
fn run_job(rows: &[&TapeRow], ids: &[usize], root: &Path, depths: &[f64]) -> JobOut {
    let Some(r0) = rows.first() else {
        return Vec::new();
    };
    let lo = rows.iter().map(|r| r.f.t_close).min().unwrap_or(0);
    let ms1 = r0.ms1;
    let after_ms = ms1 + AFTER_DAYS * DAY_MS;
    let a = lo - WARM;
    let (t, p, missing) = read_span(root, &r0.f.sym, a, after_ms);
    let mut grids: BTreeMap<i64, (i64, Vec<f64>)> = BTreeMap::new();
    for r in rows {
        grids.entry(r.phase).or_insert_with(|| {
            let w0 = a.div_euclid(STEP) * STEP + r.phase;
            let ns = usize_from_f64(f64_from_i64((ms1 - w0).div_euclid(STEP) + 1));
            let (_, c, _) = grid_filter(&t, &p, w0, ns);
            (w0, c)
        });
    }
    let j1 = t.partition_point(|&x| x < ms1);
    let tm = t.get(..j1).unwrap_or(&[]);
    let pm = p.get(..j1).unwrap_or(&[]);
    let mut out = Vec::new();
    for (r, &i) in rows.iter().zip(ids) {
        let (w0, c) = grids
            .get(&r.phase)
            .map_or((0, &[][..]), |(w, c)| (*w, c.as_slice()));
        let real = walk_raw(&r.f, r.floor, r.tick, tm, pm, c, w0);
        let end_t = real.as_ref().map_or(r.f.t_close, |c| c.t_end);
        let sp = Spec {
            sd: r.f.sd,
            floor: r.floor,
            tick: r.tick,
            t_close: r.f.t_close,
            t_end: r.f.cr.t_end,
            ms1,
            after_ms,
            win: &r.win,
        };
        let raw = scan(&sp, &t, &p, end_t);
        let d0 = r.f.t_close.div_euclid(DAY_MS);
        let d1 = end_t.max(r.f.t_close).div_euclid(DAY_MS);
        let miss = missing.iter().filter(|&&d| d >= d0 && d <= d1).count();
        let fires = if depths.is_empty() {
            None
        } else {
            let j0 = tm.partition_point(|&x| x < r.f.t_close);
            match (tm.get(j0..), pm.get(j0..)) {
                (Some(ts), Some(ps)) => {
                    exitfire::scan(r.f.sd, r.f.avg_open, r.tick, r.floor, ts, ps, c, w0, depths)
                }
                _ => None,
            }
        };
        out.push((i, raw, real, miss, fires));
    }
    out
}

/// Read every listed position on the raw tape, one job per coin and month, on `threads` threads.
fn read_rows(rows: &mut [TapeRow], root: &Path, threads: usize, depths: &[f64]) {
    let mut by: BTreeMap<(String, i64), Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        by.entry((r.f.sym.clone(), r.ms1)).or_default().push(i);
    }
    let jobs: Vec<Vec<usize>> = by.into_values().collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<JobOut> = Mutex::new(Vec::new());
    let shared: &[TapeRow] = rows;
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some(ids) = jobs.get(k) else { break };
                let rs: Vec<&TapeRow> = ids.iter().filter_map(|&i| shared.get(i)).collect();
                let res = run_job(&rs, ids, root, depths);
                if let Ok(mut g) = done.lock() {
                    g.extend(res);
                }
            });
        }
    });
    for (i, raw, real, miss, fires) in done.into_inner().unwrap_or_default() {
        if let Some(r) = rows.get_mut(i) {
            r.raw = raw;
            r.real = real;
            r.missing_days = miss;
            r.fires = fires;
        }
    }
}

pub const HEAD: &str = "part\tm\tsym\tside\td\tt_close\tn_open\tavg_in\ttick\tfloor\tgroups\tcache_reached\tcache_t_end\tcache_price\tcache_usd\twalker_usd\tgap_exit\tat_centre\tcache_gap_h\tcache_windows\traw_t_floor\traw_p_floor\tfloor_in\traw_t_after\traw_p_after\tmark_t\tmark_p\tmark_usd\traw_p_at_cache_end\treal_reached\treal_t_end\treal_price\treal_at_centre\treal_usd\treal_mae_usd\tmax_gap_h\tprints\tmissing_days\tkind\tusd_floor\tcorrected_usd\tdelta_usd\tdelta_without_usd\n";

fn opt_t(x: Option<(i64, f64)>) -> String {
    x.map_or("NA".to_string(), |v| v.0.to_string())
}

fn opt_p(x: Option<(i64, f64)>) -> String {
    x.map_or("NA".to_string(), |v| format!("{:.8}", v.1))
}

fn real_cols(real: Option<&Carry>) -> String {
    real.map_or("NA\tNA\tNA\tNA\tNA\tNA".to_string(), |c| {
        format!(
            "{}\t{}\t{:.8}\t{}\t{:.4}\t{:.4}",
            c.reached, c.t_end, c.end_price, c.at_centre, c.usd, c.mae_usd
        )
    })
}

pub fn row_line(r: &TapeRow) -> String {
    let f = &r.f;
    let mark_usd = r.raw.mark.map_or("NA".to_string(), |(_, pm)| {
        format!("{:.4}", usd_open(f.sd, f.avg_open, f.n_open, pm))
    });
    let floor_in = r
        .raw
        .in_window
        .map_or("NA", |b| if b { "window" } else { "gap" });
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.8}\t{:.8}\t{:.8}\t{}\t{}\t{}\t{:.8}\t{:.4}\t{:.4}\t{}\t{}\t{:.2}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:+.4}\t{:+.4}\n",
        r.part,
        r.m,
        f.sym,
        f.sd,
        f.d,
        f.t_close,
        f.n_open,
        f.avg_open,
        r.tick,
        r.floor,
        r.groups,
        f.cr.reached,
        f.cr.t_end,
        f.cr.end_price,
        f.cr.usd,
        f.walker_usd,
        f.cr.gap_exit,
        f.cr.at_centre,
        f.cr.gap_s / 3600.0,
        f.cr.n_windows,
        opt_t(r.raw.t_floor),
        opt_p(r.raw.t_floor),
        floor_in,
        opt_t(r.raw.t_after),
        opt_p(r.raw.t_after),
        opt_t(r.raw.mark),
        opt_p(r.raw.mark),
        mark_usd,
        r.raw.at_end.map_or("NA".to_string(), |v| format!("{v:.8}")),
        real_cols(r.real.as_ref()),
        r.raw.max_gap_s / 3600.0,
        r.raw.n_prints,
        r.missing_days,
        kind_of(r.real.as_ref()),
        usd_at(f.sd, f.avg_open, f.n_open, r.floor),
        r.corrected_usd(),
        r.corrected_usd() - f.cr.usd,
        f.walker_usd - f.cr.usd,
    )
}

fn check_text(rows: &[TapeRow], parts: usize, ms: &[i64]) -> String {
    let mut chk = String::new();
    let n_of = |k: &str| rows.iter().filter(|r| r.groups.contains(k)).count();
    let _ = writeln!(
        chk,
        "rows {} (parts {parts}, margins {ms:?}); groups: open {}, centre {}, gap {}, ctrl {}",
        rows.len(),
        n_of("open"),
        n_of("centre"),
        n_of("gap"),
        n_of("ctrl"),
    );
    let open_rows: Vec<&TapeRow> = rows.iter().filter(|r| !r.f.cr.reached).collect();
    let same = open_rows
        .iter()
        .filter(|r| {
            r.raw
                .at_end
                .is_some_and(|v| (v - r.f.cr.end_price).abs() <= 0.5 * r.tick)
        })
        .count();
    let none = open_rows.iter().filter(|r| r.raw.at_end.is_none()).count();
    let _ = writeln!(
        chk,
        "open rows {}: the raw print at the cache's last print has the cache's price in {same}, no raw print at that ms in {none}, differs in {}",
        open_rows.len(),
        open_rows.len() - same - none
    );
    let nodata = rows.iter().filter(|r| r.real.is_none()).count();
    let _ = writeln!(
        chk,
        "rows with no raw print in the span (cache `$` kept): {nodata}"
    );
    let late = rows
        .iter()
        .filter(|r| r.f.cr.reached)
        .filter(|r| r.raw.t_floor.is_none_or(|(tf, _)| tf > r.f.cr.t_end))
        .count();
    let _ = writeln!(
        chk,
        "cached exits with no raw floor print at or before the cache's exit time: {late}"
    );
    let holes = rows.iter().filter(|r| r.missing_days > 0).count();
    let _ = writeln!(
        chk,
        "rows with a missing day file inside their read span (t_close .. real end): {holes}"
    );
    chk
}

/// The reader: parts as `LABEL=FILLS:CACHE:EQUITYDIR`, the T1 margins, the tick store root; writes `exittape-rows.tsv` and `exittape-check.txt` in `out`; with `depths` (ascending, % adverse) also the fire count of `exitfire`.
pub fn run_exittape(
    parts: &[(String, String, String, String)],
    cell: &str,
    ms: &[i64],
    root: &Path,
    threads: usize,
    depths: &[f64],
    out: &Path,
) -> Result<()> {
    fs::create_dir_all(out)?;
    let mut rows: Vec<TapeRow> = Vec::new();
    for (label, fills, cache, eq) in parts {
        rows.extend(collect_part(label, fills, cache, Path::new(eq), cell, ms)?);
    }
    if rows.is_empty() {
        bail!("no carried position");
    }
    read_rows(&mut rows, root, threads, depths);
    let mut tsv = String::from(HEAD);
    for r in &rows {
        tsv.push_str(&row_line(r));
    }
    fs::write(out.join("exittape-rows.tsv"), tsv)?;
    fs::write(
        out.join("exittape-check.txt"),
        check_text(&rows, parts.len(), ms),
    )?;
    if !depths.is_empty() {
        write_fires(&rows, depths, out)?;
    }
    Ok(())
}

/// The fire files of `--depths`: the count (`exitdepth-fires-count.tsv` / `.md`), the legs, the fires and the check.
fn write_fires(rows: &[TapeRow], depths: &[f64], out: &Path) -> Result<()> {
    let fr: Vec<FireRow> = rows
        .iter()
        .filter_map(|r| {
            Some(FireRow {
                part: r.part.clone(),
                m: r.m,
                key: format!(
                    "{}|{}|{}|{}|{}|{}",
                    r.part.split('-').next().unwrap_or(""),
                    r.f.sym,
                    r.f.sd,
                    r.f.t_close,
                    r.f.avg_open,
                    r.f.n_open
                ),
                short: r.f.sd < 0.0,
                sc: r.fires.clone()?,
            })
        })
        .collect();
    let cells = exitfire::count(&fr, depths);
    let read = exitfire::readable(&fr, depths);
    fs::write(
        out.join("exitdepth-fires-count.tsv"),
        exitfire::count_tsv(&cells),
    )?;
    fs::write(
        out.join("exitdepth-fires-count.md"),
        exitfire::count_md(&cells, &read),
    )?;
    let mut legs = String::from(exitfire::LEGS_HEAD);
    let mut fires = String::from(exitfire::FIRES_HEAD);
    let (mut mism, mut with) = (0usize, 0usize);
    for r in rows {
        let Some(sc) = &r.fires else { continue };
        let lots = r.f.n_open;
        let head = format!(
            "{}\t{}\t{}\t{}\t{lots}\t{}",
            r.part, r.m, r.f.sym, r.f.sd, r.f.t_close
        );
        let back = sc.fill.is_some();
        let _ = writeln!(
            legs,
            "{head}\t{}\t{:.4}\t{:.4}\t{}\t{back}",
            sc.n_prints,
            sc.adv0,
            sc.worst,
            sc.fill.map_or("NA".to_string(), |f| f.1.to_string())
        );
        for (f, &d) in sc.fires.iter().zip(depths) {
            // the walk's own worst mark (price only) must reach the depth exactly when the sweep fires
            if let Some(real) = &r.real {
                let by_mae = -real.mae_usd / (f64_from_usize(lots) * POS) * 100.0 >= d;
                with += 1;
                mism += usize::from(by_mae != f.is_some());
            }
            if let Some(f) = f {
                let _ = writeln!(
                    fires,
                    "{head}\t{d}\t{}\t{}\t{:.8}\t{:.3}\t{}\t{back}",
                    f.idx,
                    f.t,
                    f.p,
                    f64_from_i64(f.t - r.f.t_close) / 1000.0,
                    f.idx == 0
                );
            }
        }
    }
    fs::write(out.join("exitdepth-fires-legs.tsv"), legs)?;
    fs::write(out.join("exitdepth-fires.tsv"), fires)?;
    let nodata = rows.iter().filter(|r| r.fires.is_none()).count();
    fs::write(
        out.join("exitdepth-fires-check.txt"),
        format!(
            "rows {}, with a carried print {}, without {nodata}; depths {depths:?}\nC2: the sweep's fire against the walk's worst mark (`real_mae_usd`, price only) reaching the depth: {mism} mismatches of {with} (row, depth) pairs\n",
            rows.len(),
            rows.len() - nodata
        ),
    )?;
    Ok(())
}
