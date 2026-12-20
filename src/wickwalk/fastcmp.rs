//! TK-1125 retune, F1: the entry engine's built-in exit (the fast path: the `kx0 .. mae0` columns of its fills file) against the one-position walker (`ctrl-live-onepos`, `alpha-wick walk`) on the SAME fills (`alpha-wick fastcmp`).
//!
//! * per fill: the rows of the two sides join by (coin, D, src, ie, k) where k counts the rows with the same first four; the exit time, price, `how`, net bps, mfe and mae are compared bit by bit (`bit-equal`), then within 1e-9 (`close`); every other row is listed;
//! * per coin: the money of the engine's fills (net bps of a 500 $ lot, in $) against the walker's rows and against the walker's position book (`pos.f64`, the average-cost book), to the cent;
//! * positions: the engine's positions of one window (the `position_walk` rule on the engine's exits: an open lot = an exit print at or after the next fill's print, an opposite fill reduces the position and belongs to it) against the walker's positions, joined by (coin, D, src, side, first entry): the fills, the last exit
//!   time and the money must agree.
//!
//! Output: `fastcmp.tsv` (one line per part), `fastcmp-diffs.txt` (the first lines of every kind of difference).

use super::agg::{read_f64_rows, ROW_COLS};
use super::num::{f64_from_i64, i64_from_f64, u32_from_f64, usize_from_f64};
use super::run::POS_COLS;
use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

const POS: f64 = 500.0;
/// the listing of differences per part and kind
const LIST_MAX: usize = 25;

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn close(a: f64, b: f64) -> bool {
    same(a, b) || (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs()))
}

/// One fill of the engine's file with its built-in exit.
struct EFill {
    coin: u32,
    d: i64,
    src: i64,
    ie: i64,
    sd: f64,
    t_in: i64,
    kx: i64,
    t_out: i64,
    p_out: f64,
    how: i64,
    net: f64,
    mfe: f64,
    mae: f64,
}

fn read_engine(path: &Path) -> Result<(Vec<EFill>, HashMap<u32, String>)> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text.lines();
    lines.next();
    let cols: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("{}: no column line", path.display()))?
        .split('\t')
        .collect();
    let ix = |n: &str| {
        cols.iter()
            .position(|c| *c == n)
            .ok_or_else(|| anyhow!("{}: no column {n}", path.display()))
    };
    let (ic, isym, id, is, isd, iie, itin) = (
        ix("coin")?,
        ix("sym")?,
        ix("D")?,
        ix("src")?,
        ix("sd")?,
        ix("ie")?,
        ix("t_in")?,
    );
    let (ikx, ito, ipo, ino, iho, imf, ima) = (
        ix("kx0")?,
        ix("t_out0")?,
        ix("p_out0")?,
        ix("net0")?,
        ix("how0")?,
        ix("mfe0")?,
        ix("mae0")?,
    );
    let mut syms = HashMap::new();
    let mut rows = Vec::new();
    for ln in lines.filter(|l| !l.is_empty()) {
        let f: Vec<&str> = ln.split('\t').collect();
        let g = |i: usize| -> Result<f64> {
            f.get(i)
                .ok_or_else(|| anyhow!("{}: a short row", path.display()))?
                .parse::<f64>()
                .map_err(Into::into)
        };
        let coin = u32_from_f64(g(ic)?);
        syms.insert(
            coin,
            f.get(isym).map(|s| (*s).to_string()).unwrap_or_default(),
        );
        rows.push(EFill {
            coin,
            d: i64_from_f64(g(id)?),
            src: i64_from_f64(g(is)?),
            ie: i64_from_f64(g(iie)?),
            sd: g(isd)?,
            t_in: i64_from_f64(g(itin)?),
            kx: i64_from_f64(g(ikx)?),
            t_out: i64_from_f64(g(ito)?),
            p_out: g(ipo)?,
            how: i64_from_f64(g(iho)?),
            net: g(ino)?,
            mfe: g(imf)?,
            mae: g(ima)?,
        });
    }
    Ok((rows, syms))
}

/// A position of one window as the walker counts it.
struct Ep {
    coin: u32,
    d: i64,
    src: i64,
    sd: f64,
    first_in: i64,
    n: usize,
    last_out: i64,
    net_usd: f64,
}

/// The positions of the fills, window by window: the rule of `wickwalk::position::position_walk`. Fills in the order of their entry print; a position is open while a lot has an exit print at or after the print of the next fill;
/// a fill with the position's side adds a lot, an opposite fill reduces the position by its oldest lot (it is a fill OF the position, the lot it closes is the one the engine netted: `engine::net_one_position`); a fill that
/// finds no open lot starts a new position. `n` counts every fill of the position, `last_out` is the latest exit time, `net_usd` the sum of the fills' net.
fn episodes(fills: &[EFill]) -> Vec<Ep> {
    let mut by_win: BTreeMap<(u32, i64, i64), Vec<&EFill>> = BTreeMap::new();
    for f in fills {
        by_win.entry((f.coin, f.d, f.src)).or_default().push(f);
    }
    let mut out = Vec::new();
    for ((coin, d, src), mut v) in by_win {
        v.sort_by_key(|f| f.ie);
        let mut open: Vec<i64> = Vec::new();
        let mut side = 0.0f64;
        let mut cur: Option<Ep> = None;
        for f in v {
            open.retain(|&kx| kx >= f.ie);
            if open.is_empty() {
                if let Some(e) = cur.take() {
                    out.push(e);
                }
                side = f.sd;
                cur = Some(Ep {
                    coin,
                    d,
                    src,
                    sd: f.sd,
                    first_in: f.t_in,
                    n: 0,
                    last_out: i64::MIN,
                    net_usd: 0.0,
                });
                open.push(f.kx);
            } else if f.sd.to_bits() == side.to_bits() {
                open.push(f.kx);
            } else {
                open.remove(0);
            }
            if let Some(e) = cur.as_mut() {
                e.n += 1;
                e.last_out = e.last_out.max(f.t_out);
                if f.net.is_finite() {
                    e.net_usd += f.net * POS * 1e-4;
                }
            }
        }
        if let Some(e) = cur.take() {
            out.push(e);
        }
    }
    out
}

/// What one part says.
#[derive(Default)]
struct PartOut {
    n_engine: usize,
    n_walker: usize,
    matched: usize,
    bit: usize,
    close: usize,
    diff: usize,
    coins: usize,
    coins_rows_off: usize,
    coins_pos_off: usize,
    max_d_rows: f64,
    max_d_pos: f64,
    eps_engine: usize,
    eps_walker: usize,
    eps_ok: usize,
    max_d_ep_money: f64,
    units_max_walker: f64,
    engine_usd: f64,
    walker_usd: f64,
}

/// `alpha-wick fastcmp`: `parts` = (label, the engine's fills file, the walk directory), `cell` = the `onepos` cell of the walk.
pub fn run_fastcmp(parts: &[(String, String, String)], cell: &str, out: &Path) -> Result<()> {
    std::fs::create_dir_all(out)?;
    let mut tsv = String::from("part\tfills_engine\tfills_walker\tmatched\tbit_equal\tclose_1e-9\tdifferent\tcoins\tcoins_rows_money_off_gt_0.005\tcoins_pos_money_off_gt_0.005\tmax_abs_d_coin_money_rows_usd\tmax_abs_d_coin_money_pos_usd\tpositions_engine\tpositions_walker\tpositions_equal\tmax_abs_d_position_money_usd\tmoney_engine_usd\tmoney_walker_pos_usd\tunits_max_walker\n");
    let mut diffs = String::new();
    for (label, fills, walk) in parts {
        let (ef, syms) = read_engine(Path::new(fills))?;
        let wd = Path::new(walk);
        let names: Vec<String> = std::fs::read_to_string(wd.join("cells.txt"))
            .with_context(|| format!("read {}/cells.txt", wd.display()))?
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect();
        let ci = names
            .iter()
            .position(|n| n == cell)
            .with_context(|| format!("cell {cell} is not in {walk}"))?;
        let rows = read_f64_rows::<ROW_COLS>(&wd.join("rows.f64"))?;
        let pos = if wd.join("pos.f64").exists() {
            read_f64_rows::<POS_COLS>(&wd.join("pos.f64"))?
        } else {
            Vec::new()
        };
        let mut o = PartOut {
            n_engine: ef.len(),
            ..PartOut::default()
        };
        // the walker's rows of the cell with the occurrence number of their key
        let mut seen: HashMap<(u32, i64, i64, i64), u32> = HashMap::new();
        let mut rw: HashMap<(u32, i64, i64, i64, u32), &[f64; ROW_COLS]> = HashMap::new();
        let mut walker_usd_rows: BTreeMap<u32, f64> = BTreeMap::new();
        for r in rows.iter().filter(|r| usize_from_f64(r[0]) == ci) {
            o.n_walker += 1;
            let k = (
                u32_from_f64(r[1]),
                i64_from_f64(r[2]),
                i64_from_f64(r[3]),
                i64_from_f64(r[4]),
            );
            let n = seen.entry(k).or_insert(0);
            rw.insert((k.0, k.1, k.2, k.3, *n), r);
            *n += 1;
            if !r[9].is_nan() {
                *walker_usd_rows.entry(k.0).or_insert(0.0) += r[9] * POS * 1e-4;
            }
        }
        let mut seen_e: HashMap<(u32, i64, i64, i64), u32> = HashMap::new();
        let mut engine_usd: BTreeMap<u32, f64> = BTreeMap::new();
        let (mut l_missing, mut l_diff) = (0usize, 0usize);
        for f in &ef {
            let k = (f.coin, f.d, f.src, f.ie);
            let n = seen_e.entry(k).or_insert(0);
            let k5 = (k.0, k.1, k.2, k.3, *n);
            *n += 1;
            if f.net.is_finite() {
                *engine_usd.entry(f.coin).or_insert(0.0) += f.net * POS * 1e-4;
            }
            let Some(r) = rw.get(&k5) else {
                o.diff += 1;
                if l_missing < LIST_MAX {
                    l_missing += 1;
                    let _ = writeln!(
                        diffs,
                        "{label}\t{}\tD {}\tie {}\tno walker row",
                        syms.get(&f.coin).map_or("?", String::as_str),
                        f.d,
                        f.ie
                    );
                }
                continue;
            };
            o.matched += 1;
            let pairs = [
                (f64_from_i64(f.t_out), r[6]),
                (f.p_out, r[7]),
                (f64_from_i64(f.how), r[8]),
                (f.net, r[9]),
                (f.mfe, r[10]),
                (f.mae, r[11]),
            ];
            if pairs.iter().all(|(a, b)| same(*a, *b)) {
                o.bit += 1;
            } else if pairs.iter().all(|(a, b)| close(*a, *b)) {
                o.close += 1;
            } else {
                o.diff += 1;
                if l_diff < LIST_MAX {
                    l_diff += 1;
                    let _ = writeln!(
                        diffs,
                        "{label}\t{}\tD {}\tie {}\tengine {:?}\twalker {:?}",
                        syms.get(&f.coin).map_or("?", String::as_str),
                        f.d,
                        f.ie,
                        pairs.iter().map(|p| p.0).collect::<Vec<_>>(),
                        pairs.iter().map(|p| p.1).collect::<Vec<_>>()
                    );
                }
            }
        }
        o.diff += o.n_walker.saturating_sub(o.matched);
        // money per coin: the engine's fills against the walker's rows and against its position book
        let mut walker_usd_pos: BTreeMap<u32, f64> = BTreeMap::new();
        for r in pos.iter().filter(|r| usize_from_f64(r[0]) == ci) {
            *walker_usd_pos.entry(u32_from_f64(r[1])).or_insert(0.0) += r[14];
            o.units_max_walker = o.units_max_walker.max(r[7]);
        }
        let all: std::collections::BTreeSet<u32> = engine_usd
            .keys()
            .chain(walker_usd_rows.keys())
            .chain(walker_usd_pos.keys())
            .copied()
            .collect();
        for coin in all {
            o.coins += 1;
            let e = engine_usd.get(&coin).copied().unwrap_or(0.0);
            let wr = walker_usd_rows.get(&coin).copied().unwrap_or(0.0);
            let wp = walker_usd_pos.get(&coin).copied().unwrap_or(0.0);
            o.engine_usd += e;
            o.walker_usd += wp;
            let (dr, dp) = ((e - wr).abs(), (e - wp).abs());
            o.max_d_rows = o.max_d_rows.max(dr);
            o.max_d_pos = o.max_d_pos.max(dp);
            if dr > 0.005 {
                o.coins_rows_off += 1;
            }
            if dp > 0.005 {
                o.coins_pos_off += 1;
            }
        }
        // positions: the engine's positions against the walker's positions
        let eps = episodes(&ef);
        o.eps_engine = eps.len();
        let mut wpos: HashMap<(u32, i64, i64, i64, i64), &[f64; POS_COLS]> = HashMap::new();
        for r in pos.iter().filter(|r| usize_from_f64(r[0]) == ci) {
            o.eps_walker += 1;
            wpos.insert(
                (
                    u32_from_f64(r[1]),
                    i64_from_f64(r[2]),
                    i64_from_f64(r[3]),
                    i64_from_f64(r[5]),
                    i64_from_f64(r[8]),
                ),
                r,
            );
        }
        let mut l_pos = 0usize;
        for e in &eps {
            let key = (e.coin, e.d, e.src, i64_from_f64(e.sd), e.first_in);
            let ok = wpos.get(&key).is_some_and(|r| {
                let d = (e.net_usd - r[14]).abs();
                o.max_d_ep_money = o.max_d_ep_money.max(d);
                usize_from_f64(r[6]) == e.n && i64_from_f64(r[9]) == e.last_out && d <= 0.005
            });
            if ok {
                o.eps_ok += 1;
            } else if l_pos < LIST_MAX {
                l_pos += 1;
                let w = wpos.get(&key).map(|r| (r[6], r[9], r[14]));
                let _ = writeln!(
                    diffs,
                    "{label}\t{}\tD {}\tposition first entry {}\tengine fills {} last exit {} net {:.4}\twalker {:?}",
                    syms.get(&e.coin).map_or("?", String::as_str),
                    e.d,
                    e.first_in,
                    e.n,
                    e.last_out,
                    e.net_usd,
                    w
                );
            }
        }
        let _ = writeln!(
            tsv,
            "{label}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\t{}\t{}\t{:.6}\t{:.4}\t{:.4}\t{}",
            o.n_engine,
            o.n_walker,
            o.matched,
            o.bit,
            o.close,
            o.diff,
            o.coins,
            o.coins_rows_off,
            o.coins_pos_off,
            o.max_d_rows,
            o.max_d_pos,
            o.eps_engine,
            o.eps_walker,
            o.eps_ok,
            o.max_d_ep_money,
            o.engine_usd,
            o.walker_usd,
            o.units_max_walker
        );
    }
    std::fs::write(out.join("fastcmp.tsv"), tsv)?;
    std::fs::write(out.join("fastcmp-diffs.txt"), diffs)?;
    Ok(())
}
