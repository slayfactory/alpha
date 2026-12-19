//! TK-1125 one position: `ctrl-live` against its `onepos` twin on the SAME walk, per fill and per coin (`alpha-wick onecmp`).
//!
//! * per fill: the two cells' rows join by (coin, D, src, ie, k) where k counts the rows of one cell with the same first four (several rungs can fill at one print: one `ie`, different entry prices; both cells write the rows of a window in the order of the fills file); the exit print, time, price, `how`, net bps, mfe, mae are compared bit by bit (`bit-equal`), then within 1e-9 (`close`); every other row is listed with both values: a difference has to be
//!   explained fill by fill (`compare-fills.txt`);
//! * per coin (`compare-coin.csv`, in % of the coin's capital = the `cap` column of the fills file, $ last): net, largest MTM drawdown, largest realised drawdown of both cells, the fills, the stacks of `ctrl-live` (same-side episodes, `audit.rs`; `stacks_win` = the same with every window audited alone, the unit of a position),
//!   the positions of `onepos` and their money (`pos.f64`, which must equal the lots' money of the same cell: the average-cost book against the lot book);
//! * the summary (`compare.md`): the counts above per part and the coins that differ by more than a cent or by more than 0.001 pp of drawdown.
//!
//! Rows file: 13 columns, `m.f64`: 7 columns, `pos.f64`: `POS_COLS`.

use super::agg::{read_f64_rows, M_COLS, ROW_COLS};
use super::audit::{audit, AFill};
use super::io::read_fills;
use super::num::{i64_from_f64, u32_from_f64, usize_from_f64};
use super::run::POS_COLS;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

const POS: f64 = 500.0;

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// What the two cells say about one coin.
#[derive(Default, Clone, Debug)]
struct Coin {
    sym: String,
    cap: f64,
    fills_a: usize,
    fills_b: usize,
    net_a: f64,
    net_b: f64,
    dd_mtm_a: f64,
    dd_mtm_b: f64,
    dd_real_a: f64,
    dd_real_b: f64,
    stacks: usize,
    stacks_win: usize,
    positions: usize,
    pos_net: f64,
    units_max: f64,
}

/// `alpha-wick onecmp`: `parts` = (label, fills file, walk directory).
pub fn run_onecmp(parts: &[(String, String, String)], a: &str, b: &str, out: &Path) -> Result<()> {
    std::fs::create_dir_all(out)?;
    let mut md = String::from("# onepos against ctrl-live: the same walk, per fill and per coin\n\n| part | fills | bit-equal rows | close (1e-9) | different rows | coins | coins with |Δnet| > 0.005 $ | coins with |Δ MTM dd| > 0.001 pp | coins per-window stacks ≠ positions | coins with a cross-window stack | coins position $ ≠ lot $ (> 0.005) |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    let mut fills_txt = String::new();
    let mut csv = String::from("part,coin,cap_usd,fills_a,fills_b,stacks_a,stacks_win_a,positions_b,units_max_b,net_pct_a,net_pct_b,d_net_pp,mtm_dd_pct_a,mtm_dd_pct_b,d_mtm_dd_pp,real_dd_pct_a,real_dd_pct_b,net_usd_a,net_usd_b,d_net_usd,pos_net_usd_b\n");
    for (label, fills, walk) in parts {
        let ff = read_fills(Path::new(fills))?;
        let wd = Path::new(walk);
        let names: Vec<String> = std::fs::read_to_string(wd.join("cells.txt"))?
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect();
        let ia = names
            .iter()
            .position(|n| n == a)
            .with_context(|| format!("cell {a} is not in {walk}"))?;
        let ib = names
            .iter()
            .position(|n| n == b)
            .with_context(|| format!("cell {b} is not in {walk}"))?;
        let rows = read_f64_rows::<ROW_COLS>(&wd.join("rows.f64"))?;
        let m = read_f64_rows::<M_COLS>(&wd.join("m.f64"))?;
        let pos = if wd.join("pos.f64").exists() {
            read_f64_rows::<POS_COLS>(&wd.join("pos.f64"))?
        } else {
            Vec::new()
        };
        let key = |r: &[f64; ROW_COLS]| {
            (
                u32_from_f64(r[1]),
                i64_from_f64(r[2]),
                i64_from_f64(r[3]),
                i64_from_f64(r[4]),
            )
        };
        // the rows of one cell with the occurrence number of their key
        let keyed = |ci: usize| {
            let mut seen: HashMap<(u32, i64, i64, i64), u32> = HashMap::new();
            rows.iter()
                .filter(|r| usize_from_f64(r[0]) == ci)
                .map(|r| {
                    let k = key(r);
                    let o = seen.entry(k).or_insert(0);
                    let kk = (k.0, k.1, k.2, k.3, *o);
                    *o += 1;
                    (kk, r)
                })
                .collect::<Vec<_>>()
        };
        let rows_a = keyed(ia);
        let rows_b = keyed(ib);
        let rb: HashMap<(u32, i64, i64, i64, u32), &[f64; ROW_COLS]> =
            rows_b.iter().copied().collect();
        let mut coins: BTreeMap<u32, Coin> = BTreeMap::new();
        for fr in &ff.rows {
            let c = coins.entry(fr.coin).or_default();
            if c.sym.is_empty() {
                c.sym = ff.syms.get(&fr.coin).cloned().unwrap_or_default();
                c.cap = fr.cap;
            }
        }
        // the money of the second cell is summed over its own rows, not through the join
        for (k, r) in &rows_b {
            let c = coins.entry(k.0).or_default();
            c.fills_b += 1;
            if !r[9].is_nan() {
                c.net_b += r[9] * POS * 1e-4;
            }
        }
        let (mut n, mut bit, mut close, mut diff, mut matched) =
            (0usize, 0usize, 0usize, 0usize, 0usize);
        let mut afills: BTreeMap<u32, Vec<AFill>> = BTreeMap::new();
        for (k5, ra) in &rows_a {
            n += 1;
            let k = (k5.0, k5.1, k5.2, k5.3);
            let c = coins.entry(k.0).or_default();
            c.fills_a += 1;
            if !ra[9].is_nan() {
                c.net_a += ra[9] * POS * 1e-4;
            }
            let Some(rbb) = rb.get(k5) else {
                diff += 1;
                let _ = writeln!(
                    fills_txt,
                    "{label}\t{}\tD {}\tie {}\tno row in {b}",
                    c.sym, k.1, k.3
                );
                continue;
            };
            matched += 1;
            if ra.iter().zip(rbb.iter()).skip(5).all(|(x, y)| same(*x, *y)) {
                bit += 1;
            } else if ra
                .iter()
                .zip(rbb.iter())
                .skip(5)
                .all(|(x, y)| same(*x, *y) || (x - y).abs() < 1e-9)
            {
                close += 1;
            } else {
                diff += 1;
                let _ = writeln!(
                    fills_txt,
                    "{label}\t{}\tD {}\tie {}\ta {:?}\tb {:?}",
                    c.sym,
                    k.1,
                    k.3,
                    &ra[5..ROW_COLS],
                    &rbb[5..ROW_COLS]
                );
            }
            if !ra[6].is_nan() {
                afills.entry(k.0).or_default().push(AFill {
                    coin: k.0,
                    win: (k.1, k.2),
                    sd: ff
                        .rows
                        .iter()
                        .find(|f| {
                            f.coin == k.0
                                && i64_from_f64(f.d) == k.1
                                && i64_from_f64(f.src) == k.2
                                && i64::try_from(f.ie).unwrap_or(-1) == k.3
                        })
                        .map_or(1.0, |f| f.sd),
                    t_in: ff
                        .rows
                        .iter()
                        .find(|f| {
                            f.coin == k.0
                                && i64_from_f64(f.d) == k.1
                                && i64_from_f64(f.src) == k.2
                                && i64::try_from(f.ie).unwrap_or(-1) == k.3
                        })
                        .map_or(0, |f| f.t_in),
                    t_out: i64_from_f64(ra[6]),
                    p_out: ra[7],
                    how: i64_from_f64(ra[8]),
                    ie: k.3,
                });
            }
        }
        diff += rows_b.len().saturating_sub(matched);
        for r in &m {
            let (ci, coin) = (usize_from_f64(r[0]), u32_from_f64(r[1]));
            let c = coins.entry(coin).or_default();
            if ci == ia {
                c.dd_mtm_a = r[2];
                c.dd_real_a = r[3];
            } else if ci == ib {
                c.dd_mtm_b = r[2];
                c.dd_real_b = r[3];
            }
        }
        for r in pos.iter().filter(|r| usize_from_f64(r[0]) == ib) {
            let c = coins.entry(u32_from_f64(r[1])).or_default();
            c.positions += 1;
            c.pos_net += r[14];
            c.units_max = c.units_max.max(r[7]);
        }
        for (coin, v) in &afills {
            if let Some(c) = coins.get_mut(coin) {
                c.stacks = audit(v).episodes;
                // windows are walked one at a time (`ctrl-live` and `onepos` alike): a stack that spans two windows is two positions
                let mut by_win: BTreeMap<(i64, i64), Vec<AFill>> = BTreeMap::new();
                for f in v {
                    by_win.entry(f.win).or_default().push(f.clone());
                }
                c.stacks_win = by_win.values().map(|w| audit(w).episodes).sum();
            }
        }
        let pct = |x: f64, cap: f64| if cap > 0.0 { 100.0 * x / cap } else { f64::NAN };
        let (mut nc, mut d_net, mut d_dd, mut d_cnt, mut d_pos, mut d_cross) =
            (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
        for (coin, c) in &coins {
            if c.fills_a == 0 {
                continue;
            }
            nc += 1;
            let dnet = c.net_b - c.net_a;
            let ddd = pct(c.dd_mtm_b - c.dd_mtm_a, c.cap);
            if dnet.abs() > 0.005 {
                d_net += 1;
            }
            if ddd.abs() > 0.001 {
                d_dd += 1;
            }
            if c.stacks_win != c.positions {
                d_cnt += 1;
            }
            if c.stacks != c.stacks_win {
                d_cross += 1;
            }
            if (c.pos_net - c.net_b).abs() > 0.005 {
                d_pos += 1;
            }
            let _ = coin;
            let _ = writeln!(
                csv,
                "{label},{},{},{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.4},{:.4},{:.4},{:.4}",
                c.sym,
                c.cap,
                c.fills_a,
                c.fills_b,
                c.stacks,
                c.stacks_win,
                c.positions,
                c.units_max,
                pct(c.net_a, c.cap),
                pct(c.net_b, c.cap),
                pct(dnet, c.cap),
                pct(c.dd_mtm_a, c.cap),
                pct(c.dd_mtm_b, c.cap),
                ddd,
                pct(c.dd_real_a, c.cap),
                pct(c.dd_real_b, c.cap),
                c.net_a,
                c.net_b,
                dnet,
                c.pos_net
            );
        }
        let _ = writeln!(
            md,
            "| {label} | {n} | {bit} | {close} | {diff} | {nc} | {d_net} | {d_dd} | {d_cnt} | {d_cross} | {d_pos} |"
        );
    }
    std::fs::write(out.join("compare.md"), md)?;
    std::fs::write(out.join("compare-fills.txt"), fills_txt)?;
    std::fs::write(out.join("compare-coin.csv"), csv)?;
    Ok(())
}
