//! TK-1125 gap row 12 (prereg `kb/task/TK-1125/latency-msgs-prereg.md` § 7 and § 10, Chronicle PS-1422): the COUNT statement of the order latency (`alpha-wick latency`).
//!
//! Inputs (one spec file, tab separated, a `#` line is a comment): `lat <TAB> tag <TAB> fills file <TAB> walk dir <TAB> crossing file` — for every latency (4 is the baseline) and every part (`r3-ph0` ..): the entry engine's fills file, the walker run of the
//! `ctrl-live` cell over it (`rows.f64`, `cells.txt`) and the `cross-<tag>.tsv` of the entry run (the fills whose order met a print already through the level). Only `lat` differs between the parts of one tag.
//!
//! What it writes into `--out`, for the month `--label`:
//! * `ceiling-<label>.csv` (step 0): per coin, the stored baseline fills whose entry print lies at the offset u in [2, 4), [3, 4) or [4, 6) ms after a second boundary of the grid (the prints a 4 -> 2 / 3 / 6 ms move re-assigns), over the 8 parts;
//! * `events-<label>.csv`: the changed ROOT events of every latency against the baseline, paired by part: GAINED (a fill only at the other latency, origin HEAD), LOST (a fill only at 4 ms, origin TAIL), EXIT-MOVED (the entry is the same or moved, the
//!   exit moved; `what` says ENTRY or EXIT); the money of an event = the net $ of its chain at the other latency minus at 4 ms; the chain of an entry change = every fill of its (coin, window, side, rung) from the first changed one on, so the cascade of
//!   one change is booked to ONE root; an exit-only change before any entry change is its own root. Fills are matched by (coin, window start D, window source, side, rung, decision second);
//! * `coins-<label>.csv`: per latency and coin (all coins): the capital, the step-0 ceiling, the counts of events by class, the CROSSING counts, the money of the events as the mean over the parts (the 8 parts = 4 phase groups x the two bases) in $ and in % of the
//!   coin's capital, with and without CROSSING events, and the number of parts that carry an event;
//! * `summary-<label>.csv`: per latency the totals (events, coins with >= 1 and >= 5 events, the money sum in $);
//! * `monotone-<label>.csv`: the coins that carry an event at any latency, the latencies side by side (6, 4, 3, 2).
//!
//! The blind check (a stop, not a result): for every (part, coin) the sum of the chain money of its events equals the difference of the sums of all net $ at the two latencies, and a (part, coin) without an event has the difference exactly 0.
//! No test, no bar, no label of the per-coin ladder is computed here (prereg § 7, [c17], [c19]): the statement is the table.

use super::io::{read_f64, read_fills};
use super::kernel::POS;
use super::num::{f64_from_usize, i64_from_f64, u32_from_f64, usize_from_f64};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// The grid step, ms.
const STEP: i64 = 1000;

/// One fill of a part with its `ctrl-live` exit.
#[derive(Clone, Debug)]
pub struct Rec {
    pub coin: u32,
    pub d: i64,
    pub src: i64,
    pub sd: i64,
    pub rung: i64,
    pub sec: i64,
    pub ie: usize,
    pub t_in: i64,
    pub p_in: f64,
    pub t_out: i64,
    pub p_out: f64,
    pub how: i64,
    /// the net of the fill in $ (`net` bps x 1e-4 x 500 $)
    pub net: f64,
    pub cross: bool,
}

/// One part (a base at a phase) at one latency.
#[derive(Clone, Debug)]
pub struct Part {
    pub lat: i64,
    pub tag: String,
    pub phase: i64,
    pub syms: HashMap<u32, String>,
    pub recs: Vec<Rec>,
}

/// One changed root event of a part.
#[derive(Clone, Debug)]
pub struct Event {
    pub lat: i64,
    pub tag: String,
    pub phase: i64,
    pub coin: u32,
    pub class: &'static str,
    pub what: &'static str,
    pub origin: &'static str,
    pub cross: bool,
    pub sd: i64,
    pub rung: i64,
    pub t_ms: i64,
    pub n_base: usize,
    pub n_other: usize,
    pub d_usd: f64,
}

/// The spec line of a part.
pub struct SpecLine {
    pub lat: i64,
    pub tag: String,
    pub fills: PathBuf,
    pub dir: PathBuf,
    pub cross: PathBuf,
}

pub fn read_spec(path: &Path) -> Result<Vec<SpecLine>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut out = Vec::new();
    for ln in text.lines() {
        if ln.is_empty() || ln.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        let [lat, tag, fills, dir, cross] = f.as_slice() else {
            bail!("spec row {ln:?}: expected lat, tag, fills, walk dir, crossing file");
        };
        out.push(SpecLine {
            lat: lat.parse::<i64>().with_context(|| format!("lat {lat:?}"))?,
            tag: (*tag).to_string(),
            fills: PathBuf::from(fills),
            dir: PathBuf::from(dir),
            cross: PathBuf::from(cross),
        });
    }
    Ok(out)
}

type CrossKey = (u32, i64, i64, i64, i64, usize);

fn read_cross(path: &Path) -> Result<HashSet<CrossKey>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut set = HashSet::new();
    for (n, ln) in text.lines().enumerate().skip(1) {
        let f: Vec<&str> = ln.split('\t').collect();
        let [coin, d, src, sd, rung, ie] = f.as_slice() else {
            bail!("{}: row {} is not 6 fields", path.display(), n + 1);
        };
        set.insert((
            coin.parse::<u32>()?,
            d.parse::<i64>()?,
            src.parse::<i64>()?,
            sd.parse::<i64>()?,
            rung.parse::<i64>()?,
            ie.parse::<usize>()?,
        ));
    }
    Ok(set)
}

/// Load a part: the fills file joined to the `ctrl` rows of the walker run by (coin, D, src, ie); every fill must have exactly one row.
pub fn load_part(s: &SpecLine, ctrl: &str) -> Result<Part> {
    let ff = read_fills(&s.fills)?;
    let phase = i64_from_f64(ff.meta_f64("phase")?);
    let names: Vec<String> = fs::read_to_string(s.dir.join("cells.txt"))
        .with_context(|| format!("read {}/cells.txt", s.dir.display()))?
        .lines()
        .map(str::to_string)
        .collect();
    let ci = names
        .iter()
        .position(|n| n == ctrl)
        .ok_or_else(|| anyhow!("{}: the run has no cell {ctrl}", s.dir.display()))?;
    let rows = read_f64(&s.dir.join("rows.f64"), 13)?;
    let crossed = read_cross(&s.cross)?;
    type Key = (u32, i64, i64, usize);
    let mut ent: HashMap<Key, Vec<usize>> = HashMap::new();
    for (i, r) in ff.rows.iter().enumerate() {
        ent.entry((r.coin, i64_from_f64(r.d), i64_from_f64(r.src), r.ie))
            .or_default()
            .push(i);
    }
    let mut recs: Vec<Option<Rec>> = vec![None; ff.rows.len()];
    for r in &rows {
        let [c, coin, d, src, ie, _kx, t_out, p_out, how, net, ..] = r.as_slice() else {
            continue;
        };
        if usize_from_f64(*c) != ci {
            continue;
        }
        let key = (
            u32_from_f64(*coin),
            i64_from_f64(*d),
            i64_from_f64(*src),
            usize_from_f64(*ie),
        );
        let i = ent.get_mut(&key).and_then(Vec::pop).ok_or_else(|| {
            anyhow!(
                "{}: a row of coin {} ie {ie} has no fill left",
                s.tag,
                key.0
            )
        })?;
        let f = ff
            .rows
            .get(i)
            .ok_or_else(|| anyhow!("{}: fill {i} is missing", s.tag))?;
        let (sd, rung) = (i64_from_f64(f.sd), i64_from_f64(f.rung));
        let rec = Rec {
            coin: f.coin,
            d: key.1,
            src: key.2,
            sd,
            rung,
            sec: f.sec,
            ie: f.ie,
            t_in: f.t_in,
            p_in: f.p_in,
            t_out: i64_from_f64(*t_out),
            p_out: *p_out,
            how: i64_from_f64(*how),
            net: *net * 1e-4 * POS,
            cross: crossed.contains(&(f.coin, key.1, key.2, sd, rung, f.ie)),
        };
        if let Some(slot) = recs.get_mut(i) {
            *slot = Some(rec);
        }
    }
    let n = recs.len();
    let recs: Vec<Rec> = recs.into_iter().flatten().collect();
    if recs.len() != n {
        bail!(
            "{}: {} {ctrl} rows for {n} fills (the cell must keep every fill)",
            s.tag,
            recs.len()
        );
    }
    Ok(Part {
        lat: s.lat,
        tag: s.tag.clone(),
        phase,
        syms: ff.syms,
        recs,
    })
}

enum Item<'a> {
    Pair(&'a Rec, &'a Rec),
    Lost(&'a Rec),
    Gained(&'a Rec),
}

fn same_entry(a: &Rec, b: &Rec) -> bool {
    a.t_in == b.t_in && a.ie == b.ie && a.p_in.to_bits() == b.p_in.to_bits()
}

fn same_exit(a: &Rec, b: &Rec) -> bool {
    a.t_out == b.t_out && a.how == b.how && a.p_out.to_bits() == b.p_out.to_bits()
}

type GroupKey = (u32, i64, i64, i64, i64);

/// The changed root events of `other` against `base` (the same tag), and per coin the pair (difference of all net $, sum of the events' money) for the blind check.
pub fn events_of(
    base: &Part,
    other: &Part,
) -> Result<(Vec<Event>, BTreeMap<u32, (f64, f64, usize)>)> {
    let mut groups: BTreeMap<GroupKey, (Vec<&Rec>, Vec<&Rec>)> = BTreeMap::new();
    for r in &base.recs {
        groups
            .entry((r.coin, r.d, r.src, r.sd, r.rung))
            .or_default()
            .0
            .push(r);
    }
    for r in &other.recs {
        groups
            .entry((r.coin, r.d, r.src, r.sd, r.rung))
            .or_default()
            .1
            .push(r);
    }
    let mut events = Vec::new();
    let mut per_coin: BTreeMap<u32, (f64, f64, usize)> = BTreeMap::new();
    for (key, (mut a, mut b)) in groups {
        a.sort_by_key(|r| (r.sec, r.ie));
        b.sort_by_key(|r| (r.sec, r.ie));
        let mut items: Vec<Item> = Vec::with_capacity(a.len().max(b.len()));
        let (mut i, mut j) = (0usize, 0usize);
        loop {
            match (a.get(i), b.get(j)) {
                (Some(&x), Some(&y)) => {
                    if x.sec == y.sec {
                        items.push(Item::Pair(x, y));
                        i += 1;
                        j += 1;
                    } else if x.sec < y.sec {
                        items.push(Item::Lost(x));
                        i += 1;
                    } else {
                        items.push(Item::Gained(y));
                        j += 1;
                    }
                }
                (Some(&x), None) => {
                    items.push(Item::Lost(x));
                    i += 1;
                }
                (None, Some(&y)) => {
                    items.push(Item::Gained(y));
                    j += 1;
                }
                (None, None) => break,
            }
        }
        let total: f64 =
            b.iter().map(|r| r.net).sum::<f64>() - a.iter().map(|r| r.net).sum::<f64>();
        let root = items.iter().position(|it| match it {
            Item::Pair(x, y) => !same_entry(x, y),
            _ => true,
        });
        let mut ev_sum = 0.0;
        let mut n_ev = 0usize;
        let mk = |class: &'static str,
                  what: &'static str,
                  origin: &'static str,
                  cross: bool,
                  t_ms: i64,
                  n_base: usize,
                  n_other: usize,
                  d_usd: f64| Event {
            lat: other.lat,
            tag: other.tag.clone(),
            phase: other.phase,
            coin: key.0,
            class,
            what,
            origin,
            cross,
            sd: key.3,
            rung: key.4,
            t_ms,
            n_base,
            n_other,
            d_usd,
        };
        // exit-only changes before the first entry change: one root each
        for it in items.iter().take(root.unwrap_or(items.len())) {
            if let Item::Pair(x, y) = it {
                if !same_exit(x, y) || x.net.to_bits() != y.net.to_bits() {
                    let d = y.net - x.net;
                    ev_sum += d;
                    n_ev += 1;
                    events.push(mk(
                        "EXIT-MOVED",
                        "EXIT",
                        "-",
                        x.cross || y.cross,
                        y.t_in,
                        1,
                        1,
                        d,
                    ));
                }
            }
        }
        if let Some(r) = root {
            let mut sa = 0.0;
            let mut sb = 0.0;
            let (mut na, mut nb) = (0usize, 0usize);
            for it in items.iter().skip(r) {
                match it {
                    Item::Pair(x, y) => {
                        sa += x.net;
                        sb += y.net;
                        na += 1;
                        nb += 1;
                    }
                    Item::Lost(x) => {
                        sa += x.net;
                        na += 1;
                    }
                    Item::Gained(y) => {
                        sb += y.net;
                        nb += 1;
                    }
                }
            }
            let d = sb - sa;
            ev_sum += d;
            n_ev += 1;
            match items.get(r) {
                Some(Item::Lost(x)) => {
                    events.push(mk("LOST", "ENTRY", "TAIL", x.cross, x.t_in, na, nb, d))
                }
                Some(Item::Gained(y)) => {
                    events.push(mk("GAINED", "ENTRY", "HEAD", y.cross, y.t_in, na, nb, d))
                }
                Some(Item::Pair(x, y)) => events.push(mk(
                    "EXIT-MOVED",
                    "ENTRY",
                    "-",
                    x.cross || y.cross,
                    y.t_in,
                    na,
                    nb,
                    d,
                )),
                None => {}
            }
        }
        let e = per_coin.entry(key.0).or_insert((0.0, 0.0, 0));
        e.0 += total;
        e.1 += ev_sum;
        e.2 += n_ev;
    }
    for (coin, (total, ev_sum, n_ev)) in &per_coin {
        if *n_ev == 0 && total.to_bits() != 0.0f64.to_bits() {
            bail!(
                "blind check: part {} lat {} coin {coin} has no event but a difference of {total} $",
                other.tag,
                other.lat
            );
        }
        if (total - ev_sum).abs() > 1e-9 * total.abs().max(ev_sum.abs()).max(1.0) {
            bail!(
                "blind check: part {} lat {} coin {coin}: the events carry {ev_sum} $, the difference of the sums is {total} $",
                other.tag,
                other.lat
            );
        }
    }
    Ok((events, per_coin))
}

/// Step 0: the baseline fills whose entry print lies at the offset u after a second boundary of the grid in [lo, hi) ms (`u = (t_in - phase) mod 1000`).
pub fn ceiling_count(p: &Part, lo: i64, hi: i64) -> BTreeMap<u32, usize> {
    let mut m: BTreeMap<u32, usize> = BTreeMap::new();
    for r in &p.recs {
        let u = (r.t_in - p.phase).rem_euclid(STEP);
        if u >= lo && u < hi {
            *m.entry(r.coin).or_insert(0) += 1;
        }
    }
    m
}

/// The label of the month in a file name and a csv field is the caller's; the capital file is the one of `alpha-wick capital` (csv `coin,capital`).
#[allow(clippy::too_many_arguments)]
pub fn run(
    spec: &Path,
    caps: &Path,
    out: &Path,
    label: &str,
    ctrl: &str,
    base_lat: i64,
) -> Result<()> {
    let lines = read_spec(spec)?;
    let caps = crate::wickentry::io::read_caps(caps)?;
    fs::create_dir_all(out)?;
    let mut parts: BTreeMap<(i64, String), Part> = BTreeMap::new();
    for s in &lines {
        parts.insert((s.lat, s.tag.clone()), load_part(s, ctrl)?);
    }
    let tags: BTreeSet<String> = parts.keys().map(|(_, t)| t.clone()).collect();
    let lats: BTreeSet<i64> = parts.keys().map(|(l, _)| *l).collect();
    if !lats.contains(&base_lat) {
        bail!("the spec has no baseline latency {base_lat}");
    }
    for l in &lats {
        for t in &tags {
            if !parts.contains_key(&(*l, t.clone())) {
                bail!("the spec has no part {t} at latency {l}");
            }
        }
    }
    let n_parts = tags.len();
    // coin id -> symbol
    let mut sym: BTreeMap<u32, String> = BTreeMap::new();
    for p in parts.values() {
        for (c, s) in &p.syms {
            sym.insert(*c, s.clone());
        }
    }
    let name = |c: u32| sym.get(&c).cloned().unwrap_or_else(|| c.to_string());
    // step 0 over the baseline parts
    let mut ceil: BTreeMap<u32, [usize; 4]> = BTreeMap::new();
    let mut ceil_parts =
        String::from("month,part,fills,u_2_4,u_3_4,u_4_6,coins_2_4,coins_3_4,coins_4_6\n");
    for t in &tags {
        let Some(p) = parts.get(&(base_lat, t.clone())) else {
            continue;
        };
        let (c24, c34, c46) = (
            ceiling_count(p, 2, 4),
            ceiling_count(p, 3, 4),
            ceiling_count(p, 4, 6),
        );
        for r in &p.recs {
            ceil.entry(r.coin).or_insert([0; 4]);
        }
        for (k, m) in [&c24, &c34, &c46].into_iter().enumerate() {
            for (c, n) in m {
                if let Some(e) = ceil.get_mut(c) {
                    if let Some(x) = e.get_mut(k) {
                        *x += n;
                    }
                }
            }
        }
        for r in &p.recs {
            if let Some(e) = ceil.get_mut(&r.coin) {
                if let Some(x) = e.get_mut(3) {
                    *x += 1;
                }
            }
        }
        let _ = writeln!(
            ceil_parts,
            "{label},{t},{},{},{},{},{},{},{}",
            p.recs.len(),
            c24.values().sum::<usize>(),
            c34.values().sum::<usize>(),
            c46.values().sum::<usize>(),
            c24.len(),
            c34.len(),
            c46.len()
        );
    }
    let mut ceil_csv = String::from("month,coin,fills,u_2_4,u_3_4,u_4_6\n");
    for (c, v) in &ceil {
        let _ = writeln!(
            ceil_csv,
            "{label},{},{},{},{},{}",
            name(*c),
            v.get(3).copied().unwrap_or(0),
            v.first().copied().unwrap_or(0),
            v.get(1).copied().unwrap_or(0),
            v.get(2).copied().unwrap_or(0)
        );
    }
    fs::write(out.join(format!("ceiling-{label}.csv")), ceil_csv)?;
    fs::write(out.join(format!("ceiling-parts-{label}.csv")), ceil_parts)?;
    // the fills with an order that met a print already through the level (CROSSING), per latency and coin, all fills
    let mut cross_fills: BTreeMap<(i64, u32), (usize, usize)> = BTreeMap::new();
    for ((l, _), p) in &parts {
        for r in &p.recs {
            let e = cross_fills.entry((*l, r.coin)).or_insert((0, 0));
            e.0 += 1;
            e.1 += usize::from(r.cross);
        }
    }
    // the events of every latency against the baseline
    let mut all: Vec<Event> = Vec::new();
    // (lat, coin) -> per part money (sum of the events' $), with and without crossing events
    let mut money: BTreeMap<(i64, u32), (f64, f64)> = BTreeMap::new();
    let mut parts_with: BTreeMap<(i64, u32), BTreeSet<String>> = BTreeMap::new();
    for l in lats.iter().filter(|l| **l != base_lat) {
        for t in &tags {
            let (Some(b), Some(o)) = (
                parts.get(&(base_lat, t.clone())),
                parts.get(&(*l, t.clone())),
            ) else {
                continue;
            };
            let (ev, _) = events_of(b, o)?;
            for e in &ev {
                let m = money.entry((*l, e.coin)).or_insert((0.0, 0.0));
                m.0 += e.d_usd;
                if !e.cross {
                    m.1 += e.d_usd;
                }
                parts_with
                    .entry((*l, e.coin))
                    .or_default()
                    .insert(t.clone());
            }
            all.extend(ev);
        }
    }
    let mut ev_csv = String::from("month,lat,part,coin,class,what,origin,crossing,side,rung,t_utc,fills_base,fills_other,d_usd,d_pct_of_capital\n");
    for e in &all {
        let cap = caps.get(&name(e.coin)).copied().unwrap_or(0.0);
        let pct = if cap > 0.0 {
            100.0 * e.d_usd / cap
        } else {
            f64::NAN
        };
        let _ = writeln!(
            ev_csv,
            "{label},{},{},{},{},{},{},{},{},{},{},{},{},{:.6},{:.6}",
            e.lat,
            e.tag,
            name(e.coin),
            e.class,
            e.what,
            e.origin,
            u8::from(e.cross),
            e.sd,
            e.rung,
            utc_ms(e.t_ms),
            e.n_base,
            e.n_other,
            e.d_usd,
            pct
        );
    }
    fs::write(out.join(format!("events-{label}.csv")), ev_csv)?;
    // per latency and coin
    let np = f64_from_usize(n_parts);
    let mut coins_csv = String::from("month,lat,coin,capital_usd,fills_base,ceiling_u_2_4,ceiling_u_3_4,ceiling_u_4_6,events,events_distinct,lost,gained,exit_moved,crossing_events,crossing_fills_at_lat,fills_at_lat,parts_with_event,d_usd_mean_parts,d_pct_mean_parts,d_usd_mean_parts_ex_crossing,d_pct_mean_parts_ex_crossing\n");
    let mut sum_csv = String::from("month,lat,events,events_distinct,lost,gained,exit_moved,crossing_events,coins_with_ge1,coins_with_ge5,coins_total,d_usd_sum_over_coins_of_part_mean,d_usd_sum_ex_crossing\n");
    let mut mono: BTreeMap<u32, BTreeMap<i64, (usize, f64, f64)>> = BTreeMap::new();
    for l in lats.iter().filter(|l| **l != base_lat) {
        let (mut t_ev, mut t_dist, mut t_lost, mut t_gain, mut t_exit, mut t_cross) =
            (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
        let (mut c1, mut c5, mut cn) = (0usize, 0usize, 0usize);
        let (mut s_all, mut s_ex) = (0.0f64, 0.0f64);
        for c in ceil.keys() {
            let mine: Vec<&Event> = all.iter().filter(|e| e.lat == *l && e.coin == *c).collect();
            let n = mine.len();
            let dist: BTreeSet<(i64, String, i64, i64, i64, &str)> = mine
                .iter()
                .map(|e| (e.phase, name(e.coin), e.t_ms, e.sd, e.rung, e.class))
                .collect();
            let lost = mine.iter().filter(|e| e.class == "LOST").count();
            let gained = mine.iter().filter(|e| e.class == "GAINED").count();
            let exit = mine.iter().filter(|e| e.class == "EXIT-MOVED").count();
            let crossn = mine.iter().filter(|e| e.cross).count();
            let (m_all, m_ex) = money.get(&(*l, *c)).copied().unwrap_or((0.0, 0.0));
            let (d_all, d_ex) = (m_all / np, m_ex / np);
            let cap = caps.get(&name(*c)).copied().unwrap_or(0.0);
            let pc = |x: f64| if cap > 0.0 { 100.0 * x / cap } else { f64::NAN };
            let cf = cross_fills.get(&(*l, *c)).copied().unwrap_or((0, 0));
            let v = ceil.get(c).copied().unwrap_or([0; 4]);
            let pw = parts_with.get(&(*l, *c)).map_or(0, BTreeSet::len);
            let _ = writeln!(
                coins_csv,
                "{label},{l},{},{cap:.0},{},{},{},{},{n},{},{lost},{gained},{exit},{crossn},{},{},{pw},{d_all:.6},{:.6},{d_ex:.6},{:.6}",
                name(*c),
                v.get(3).copied().unwrap_or(0),
                v.first().copied().unwrap_or(0),
                v.get(1).copied().unwrap_or(0),
                v.get(2).copied().unwrap_or(0),
                dist.len(),
                cf.1,
                cf.0,
                pc(d_all),
                pc(d_ex)
            );
            t_ev += n;
            t_dist += dist.len();
            t_lost += lost;
            t_gain += gained;
            t_exit += exit;
            t_cross += crossn;
            cn += 1;
            if n >= 1 {
                c1 += 1;
            }
            if dist.len() >= 5 {
                c5 += 1;
            }
            s_all += d_all;
            s_ex += d_ex;
            if n > 0 {
                mono.entry(*c)
                    .or_default()
                    .insert(*l, (n, pc(d_all), pc(d_ex)));
            }
        }
        let _ = writeln!(
            sum_csv,
            "{label},{l},{t_ev},{t_dist},{t_lost},{t_gain},{t_exit},{t_cross},{c1},{c5},{cn},{s_all:.6},{s_ex:.6}"
        );
    }
    fs::write(out.join(format!("coins-{label}.csv")), coins_csv)?;
    fs::write(out.join(format!("summary-{label}.csv")), sum_csv)?;
    let mut mono_csv = String::from("month,coin");
    for l in &lats {
        if *l != base_lat {
            let _ = write!(mono_csv, ",events_L{l},d_pct_L{l},d_pct_ex_crossing_L{l}");
        }
    }
    mono_csv.push('\n');
    for (c, by) in &mono {
        let _ = write!(mono_csv, "{label},{}", name(*c));
        for l in &lats {
            if *l == base_lat {
                continue;
            }
            let (n, a, b) = by.get(l).copied().unwrap_or((0, 0.0, 0.0));
            let _ = write!(mono_csv, ",{n},{a:.6},{b:.6}");
        }
        mono_csv.push('\n');
    }
    fs::write(out.join(format!("monotone-{label}.csv")), mono_csv)?;
    let lat_list: Vec<String> = lats.iter().map(i64::to_string).collect();
    println!(
        "{{\"stage\":\"latency\",\"label\":\"{label}\",\"lats\":\"{}\",\"parts\":{n_parts},\"events\":{},\"coins\":{}}}",
        lat_list.join(","),
        all.len(),
        ceil.len()
    );
    Ok(())
}

fn utc_ms(ms: i64) -> String {
    let day = ms.div_euclid(86_400_000);
    let sod = ms.rem_euclid(86_400_000);
    format!(
        "{}T{:02}:{:02}:{:02}.{:03}Z",
        crate::breakout::xgrid::xcols::date_of_day(day),
        sod / 3_600_000,
        sod % 3_600_000 / 60_000,
        sod % 60_000 / 1000,
        sod % 1000
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(sec: i64, ie: usize, t_in: i64, t_out: i64, net: f64) -> Rec {
        Rec {
            coin: 1,
            d: 0,
            src: 1,
            sd: 1,
            rung: 3,
            sec,
            ie,
            t_in,
            p_in: 10.0,
            t_out,
            p_out: 10.5,
            how: 0,
            net,
            cross: false,
        }
    }

    fn part(lat: i64, recs: Vec<Rec>) -> Part {
        Part {
            lat,
            tag: "r3-ph0".into(),
            phase: 0,
            syms: HashMap::new(),
            recs,
        }
    }

    #[test]
    fn identical_parts_have_no_event_and_no_difference() {
        let a = part(
            4,
            vec![
                rec(5, 10, 5_100, 9_000, 1.5),
                rec(30, 40, 30_200, 31_000, -0.5),
            ],
        );
        let b = part(3, a.recs.clone());
        let (ev, pc) = events_of(&a, &b).unwrap();
        assert!(ev.is_empty());
        assert_eq!(pc.get(&1).copied(), Some((0.0, 0.0, 0)));
    }

    #[test]
    fn a_lost_fill_is_one_root_with_the_cascade_booked_to_it() {
        // at 4 ms the rung fills at second 5, exits, fills again at second 30; at 3 ms the first fill is gone and the second moves to second 29
        let a = part(
            4,
            vec![
                rec(5, 10, 5_100, 9_000, 1.5),
                rec(30, 40, 30_200, 31_000, -0.5),
            ],
        );
        let b = part(3, vec![rec(29, 39, 29_900, 31_000, 0.25)]);
        let (ev, pc) = events_of(&a, &b).unwrap();
        assert_eq!(ev.len(), 1);
        let e = ev.first().unwrap();
        assert_eq!(
            (e.class, e.origin, e.n_base, e.n_other),
            ("LOST", "TAIL", 2, 1)
        );
        assert!((e.d_usd - (0.25 - 1.0)).abs() < 1e-12);
        assert!((pc.get(&1).unwrap().0 - e.d_usd).abs() < 1e-12);
    }

    #[test]
    fn a_gained_fill_is_a_head_root_and_an_exit_move_alone_is_its_own_root() {
        let a = part(4, vec![rec(5, 10, 5_100, 9_000, 1.0)]);
        // the same entry, the exit moved by 2 ms: EXIT-MOVED / EXIT
        let b = part(2, vec![rec(5, 10, 5_100, 8_998, 1.25)]);
        let (ev, _) = events_of(&a, &b).unwrap();
        assert_eq!(ev.len(), 1);
        let e = ev.first().unwrap();
        assert_eq!(
            (e.class, e.what, e.n_base, e.n_other),
            ("EXIT-MOVED", "EXIT", 1, 1)
        );
        assert!((e.d_usd - 0.25).abs() < 1e-12);
        // a fill only at the lower latency
        let c = part(
            2,
            vec![
                rec(5, 10, 5_100, 9_000, 1.0),
                rec(60, 80, 60_001, 61_000, 0.5),
            ],
        );
        let (ev, _) = events_of(&a, &c).unwrap();
        assert_eq!(ev.len(), 1);
        let e = ev.first().unwrap();
        assert_eq!((e.class, e.origin), ("GAINED", "HEAD"));
        assert!((e.d_usd - 0.5).abs() < 1e-12);
    }

    #[test]
    fn the_ceiling_counts_the_prints_in_the_first_milliseconds_of_a_second() {
        // phase 250: a boundary at ...250; entry at 5_252 -> u = 2, at 5_253 -> u = 3, at 5_254 -> u = 4, at 5_250 -> u = 0
        let p = part(
            4,
            vec![
                rec(1, 1, 5_252, 6_000, 0.0),
                rec(2, 2, 5_253, 6_000, 0.0),
                rec(3, 3, 5_254, 6_000, 0.0),
                rec(4, 4, 5_250, 6_000, 0.0),
            ],
        );
        let p = Part { phase: 250, ..p };
        assert_eq!(ceiling_count(&p, 2, 4).get(&1).copied(), Some(2));
        assert_eq!(ceiling_count(&p, 3, 4).get(&1).copied(), Some(1));
        assert_eq!(ceiling_count(&p, 4, 6).get(&1).copied(), Some(1));
    }
}
