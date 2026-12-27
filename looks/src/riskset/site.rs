//! The set of the site: all three levers, grid 0, the fine step, four countings (the deposit fixed or following, leverage 1 or 2), as
//! the exporter reads them (`lev2/pairs.py`): `<out>/{f1,f2,r1/last,r2/last}/{lots,grid0}.tsv` and `take.tsv`.
//!
//! A counting as `book flight --lots` sizes it: f1 / f2 = the engine's size (leverage 2 = the run at `rd=1000`) under 500 / 1 000 $ of
//! buying power; r1 / r2 = the size follows the deposit: it risks `lev` % of the deposit at the stop, at most `lev` deposits and the $
//! that traded against the order in its second (`fills-cap.tsv` of the base), shared with the earlier lots of the coin and side of that
//! second. The size rule multiplies the order; the own-side exit price does not depend on the size.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use anyhow::{ensure, Context, Result};

use super::lots::{self, Lot, DAY_MS};
use super::money::{self, scale};
use super::{books, walk, Args};
use crate::exit_ahead::orders::{DEPOSIT, MAKER, TAKER};

const SHARE_MS: i64 = 1_000;
const KEYS: [(&str, &str, f64, bool); 4] = [
    ("f1", "f1", 1.0, false),
    ("f2", "f2", 2.0, false),
    ("r1", "r1/last", 1.0, true),
    ("r2", "r2/last", 2.0, true),
];

type Key = (String, i8, i64);

/// The columns of `lots.tsv` and each lot's row, to write a counting's table as the reader writes it.
struct Raw {
    head: Vec<String>,
    rows: HashMap<Key, Vec<String>>,
}

fn raw(dir: &Path) -> Result<Raw> {
    let path = dir.join("lots.tsv");
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text.lines();
    let head: Vec<String> = lines
        .next()
        .context("an empty lots.tsv")?
        .split('\t')
        .map(str::to_string)
        .collect();
    let at = |name: &str| {
        head.iter()
            .position(|h| h == name)
            .with_context(|| format!("no column {name}"))
    };
    let (phase, coin, sd, t_in) = (at("phase")?, at("coin")?, at("sd")?, at("t_in_ms")?);
    let mut rows = HashMap::new();
    for line in lines {
        let v: Vec<String> = line.split('\t').map(str::to_string).collect();
        let get = |i: usize| v.get(i).map(String::as_str).context("a short line");
        if get(phase)? != "0" {
            continue;
        }
        let key = (
            get(coin)?.to_string(),
            tsv::parse::<i8>(get(sd)?)?.signum(),
            tsv::parse(get(t_in)?)?,
        );
        rows.insert(key, v);
    }
    Ok(Raw { head, rows })
}

/// The matching $ of the base's lots at grid 0, by fill.
fn caps(base: &Raw, run: &Path) -> Result<HashMap<Key, f64>> {
    let (head, lines) = tsv::open(&run.join("fills-cap.tsv"))?;
    let at = tsv::places(&head, ["phase", "job", "coin", "pos", "lot", "m_in_usd"])?;
    let mut m: HashMap<[String; 4], f64> = HashMap::new();
    for line in lines {
        let line = line?;
        let [phase, job, coin, pos, lot, usd] = tsv::fields(&line, &at)?;
        if phase == "0" {
            m.insert([job, coin, pos, lot].map(str::to_string), tsv::parse(usd)?);
        }
    }
    let place = |name: &str| {
        base.head
            .iter()
            .position(|h| h == name)
            .with_context(|| format!("no column {name}"))
    };
    let ix = [place("job")?, place("coin")?, place("pos")?, place("lot")?];
    let mut out = HashMap::new();
    for (key, row) in &base.rows {
        let k = ix.map(|i| row.get(i).cloned().unwrap_or_default());
        if let Some(&usd) = m.get(&k) {
            out.insert(key.clone(), usd);
        }
    }
    Ok(out)
}

/// One lot of a counting.
struct Sized<'a> {
    l: &'a Lot,
    size: f64,
    planned: f64,
    dep: f64,
    pnl: f64,
    /// (when, $ freed, $ result)
    pieces: Vec<(i64, f64, f64)>,
    taken: f64,
}

fn fill<'a>(l: &'a Lot, size: f64, planned: f64, dep: f64, take: bool) -> Sized<'a> {
    let (mut pieces, mut taken, mut left) = (Vec::new(), 0.0, size * 0.5 / l.p_in);
    if take {
        for &(t, coins) in &l.quals {
            if left <= 0.0 {
                break;
            }
            let got = coins.min(left);
            left -= got;
            taken += got;
            let pnl = got * l.sign() * (l.lim - l.p_in) - got * (l.lim + l.p_in) * MAKER;
            pieces.push((t, got * l.p_in, pnl));
        }
    }
    let rest = (size - taken * l.p_in).max(0.0);
    pieces.push((l.t_out, rest, rest * l.net));
    Sized {
        l,
        size,
        planned,
        dep,
        pnl: pieces.iter().map(|p| p.2).sum(),
        pieces,
        taken,
    }
}

/// The lots a counting takes, in the order of the fills.
fn counting<'a>(
    lots: &'a [Lot],
    lev: f64,
    follows: bool,
    caps: &HashMap<Key, f64>,
    levers: bool,
    take: bool,
    uncapped: &mut usize,
) -> Vec<Sized<'a>> {
    let mut order: Vec<&Lot> = lots.iter().filter(|l| l.grid == 0 && l.fine).collect();
    order.sort_by(|a, b| (a.t_in, &a.coin).cmp(&(b.t_in, &b.coin)));
    let mut out: Vec<Sized> = Vec::new();
    // (when, $ freed, $ result) of the taken lots not yet closed
    let mut open: Vec<(i64, f64, f64)> = Vec::new();
    // (fill, coin, side, $)
    let mut recent: Vec<(i64, &str, i8, f64)> = Vec::new();
    let mut dep = DEPOSIT;
    for l in order {
        open.retain(|h| {
            let closed = h.0 <= l.t_in;
            if closed {
                dep += h.2;
            }
            !closed
        });
        recent.retain(|h| l.t_in - h.0 < SHARE_MS);
        let rule = if levers { scale(l) } else { 1.0 };
        let d = if follows { dep.max(0.0) } else { DEPOSIT };
        let (size, planned) = if follows {
            let lost = l.stop_share() + MAKER + TAKER;
            let want = (lev * d * 0.01 / lost).min(lev * d) * rule;
            let used: f64 = recent
                .iter()
                .filter(|h| h.1 == l.coin && h.2 == l.sd)
                .map(|h| h.3)
                .sum();
            let cap = caps.get(&(l.coin.clone(), l.sd, l.t_in));
            if cap.is_none() {
                *uncapped += 1;
            }
            (
                want.min(cap.map_or(f64::INFINITY, |m| (m - used).max(0.0))),
                want,
            )
        } else {
            (l.size * rule, l.size * rule)
        };
        let power = if follows { lev * d } else { lev * DEPOSIT };
        let held: f64 = open.iter().map(|h| h.1).sum();
        if size <= 1e-9 || held + size > power + 1e-9 {
            continue;
        }
        let s = fill(l, size, planned, d, levers && take);
        open.extend_from_slice(&s.pieces);
        recent.push((l.t_in, l.coin.as_str(), l.sd, size));
        out.push(s);
    }
    out
}

fn grid0(v: &[Sized]) -> String {
    let mut out = String::from("price\tside\ttrades\tusd\twins\tdd_mean\tworst_usd\n");
    for (side, sd) in [("all", 0i8), ("long", 1), ("short", -1)] {
        let mut of: Vec<&Sized> = v.iter().filter(|s| sd == 0 || s.l.sd == sd).collect();
        of.sort_by_key(|s| (s.l.t_out, s.l.t_in));
        let (mut cum, mut top, mut dd) = (0.0f64, 0.0f64, 0.0f64);
        for s in &of {
            cum += s.pnl;
            top = top.max(cum);
            dd = dd.max(top - cum);
        }
        let worst = of.iter().map(|s| s.pnl).fold(0.0, f64::min);
        let _ = writeln!(
            out,
            "cut_own\t{side}\t{}\t{cum}\t{}\t{dd}\t{worst}",
            of.len(),
            of.iter().filter(|s| s.pnl > 0.0).count()
        );
    }
    out
}

/// A counting's rows in the reader's columns: the lot's own row with its size, $, exit price and deposit of this counting.
fn table(v: &[Sized], raw: &Raw) -> Result<String> {
    let mut out = raw.head.join("\t");
    out.push('\n');
    for s in v {
        let l = s.l;
        let key = (l.coin.clone(), l.sd, l.t_in);
        let mut row = raw
            .rows
            .get(&key)
            .with_context(|| format!("{} {}: no row", l.coin, l.t_in))?
            .clone();
        let qty = s.size / l.p_in;
        let px = (s.taken * l.lim + (qty - s.taken) * l.p_out) / qty;
        let px = if s.taken > 0.0 { px } else { l.p_out };
        let model: f64 = {
            let at = raw
                .head
                .iter()
                .position(|h| h == "net_model")
                .context("net_model")?;
            tsv::parse(row.get(at).context("a short row")?)?
        };
        for (name, value) in [
            ("size_usd", s.size),
            ("usd_real", s.pnl),
            ("usd_model", s.size * model),
            ("net_real", s.pnl / s.size),
            ("p_out", px),
            ("planned_usd", s.planned),
            ("dep_usd", s.dep),
        ] {
            let at = raw
                .head
                .iter()
                .position(|h| h == name)
                .with_context(|| format!("no column {name}"))?;
            if let Some(cell) = row.get_mut(at) {
                *cell = value.to_string();
            }
        }
        out.push_str(&row.join("\t"));
        out.push('\n');
    }
    Ok(out)
}

pub fn run(a: &Args) -> Result<String> {
    let steps = lots::steps(&a.ticks)?;
    let (first, last) = (money::day_of(a.from), money::day_of(a.to));
    let mut said = String::new();
    let mut read = |dir: &Path, marked: bool| -> Result<Vec<Lot>> {
        let mut v = lots::read(dir, &steps, first, last, a.flight_ms)?;
        v.retain(|l| l.grid == 0);
        if marked {
            walk::prints(&mut v, &a.tape, last + 1, a.threads)?;
            let (hours, fetched, absent) = books::mark(&mut v, &a.store, a.threads, false)?;
            let _ = writeln!(
                said,
                "{}\tlots {}\tcoin_hours {hours}\tfetched {fetched}\tabsent {absent}",
                dir.display(),
                v.len()
            );
        }
        ensure!(!v.is_empty(), "no lot of grid 0 in {}", dir.display());
        Ok(v)
    };
    let one = read(&a.life, true)?;
    // the fixed 1x counting needs neither the 2x run nor the base's matching $
    let (two, caps) = if a.only_f1 {
        (None, HashMap::new())
    } else {
        let dir = a.life2.as_deref().context("--life2")?;
        let base_raw = raw(&a.base)?;
        let caps = caps(&base_raw, &a.base.join("runs/p0"))?;
        (Some((read(dir, true)?, raw(dir)?)), caps)
    };
    let raw_one = raw(&a.life)?;
    let mut take =
        String::from("coin\tsd\tt_in_ms\ttake_ms\ttake_px\ttake_usd\trest_px\tbehind_usd\tscale\n");
    let mut seen: HashMap<Key, ()> = HashMap::new();
    for (key, sub, lev, follows) in KEYS {
        if a.only_f1 && key != "f1" {
            continue;
        }
        let (lots, raw) = if key == "f2" || key == "r2" {
            let (lots, raw) = two.as_ref().context("--life2")?;
            (lots, raw)
        } else {
            (&one, &raw_one)
        };
        let mut uncapped = 0;
        let v = counting(lots, lev, follows, &caps, true, !a.no_take, &mut uncapped);
        let dir = a.out.join(sub);
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("lots.tsv"), table(&v, raw)?)?;
        std::fs::write(dir.join("grid0.tsv"), grid0(&v))?;
        for s in &v {
            let l = s.l;
            if s.taken > 0.0 && seen.insert((l.coin.clone(), l.sd, l.t_in), ()).is_none() {
                let at = s.pieces.first().map_or(0, |p| p.0);
                let _ = writeln!(
                    take,
                    "{}\t{}\t{}\t{at}\t{}\t{}\t{}\t{}\t{}",
                    l.coin,
                    l.sd,
                    l.t_in,
                    l.lim,
                    s.taken * l.p_in,
                    l.p_out,
                    l.behind.unwrap_or(f64::NAN),
                    scale(l),
                );
            }
        }
        let usd: f64 = v.iter().map(|s| s.pnl).sum();
        let span = v
            .iter()
            .map(|s| s.l.t_in.div_euclid(DAY_MS))
            .max()
            .unwrap_or(0);
        let _ = writeln!(
            said,
            "{key}\tlots {}\tusd {usd:.2}\tlast_day {span}\tlots_without_a_cap {uncapped}",
            v.len()
        );
    }
    std::fs::write(a.out.join("take.tsv"), take)?;
    Ok(said)
}
