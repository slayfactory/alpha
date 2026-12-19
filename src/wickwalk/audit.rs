//! TK-1125 one position (owner: «Центр, как сейчас»): the count over the STORED rows of a `ctrl-live` walk that tells how much of «one exit for the whole position» the walker already does.
//!
//! A stack = the same-side fills of a coin that are open at one instant (an episode: a fill whose `t_in` is before the latest exit of the open same-side episode joins it; an exit at the entry instant closes first, as in `capital.rs`).
//! For every episode of two fills or more the audit asks one question: do all its fills exit at the same print and price (`t_out`, `p_out` equal to the bit)? What differs is sorted by the cause the code gives:
//! * the arrival-taker leg: `how` = 1 (the leg's exit order arrived with the market already beyond the stored target: a taker at the arrival print);
//! * the late add: the fill's order cannot have arrived (`t_in + 4 ms`) before the first exit of the episode, so it exits at a later print;
//! * a cross-window episode: its fills belong to two windows (two tapes, two centre grids) — the walker does not join windows;
//! * anything else = «unexplained» (the audit fails the claim).
//!
//! Also counted: the fills that touch an open fill of the OPPOSITE side of the coin (what a net position would reduce), the fills per episode, the arrival-taker legs and the end-of-tape legs.
//! Rows file: 13 columns (`agg.rs`); the fills file joins by (coin, D, src, ie).

use super::agg::{read_f64_rows, ROW_COLS};
use super::io::read_fills;
use super::num::{i64_from_f64, u32_from_f64, usize_from_f64};
use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

/// The order delay, ms (`run::LAT`).
const LAT: i64 = 4;

/// One fill of the audit: its identity, side, entry time and the stored exit.
#[derive(Clone, Debug)]
pub struct AFill {
    pub coin: u32,
    pub win: (i64, i64),
    pub sd: f64,
    pub t_in: i64,
    pub t_out: i64,
    pub p_out: f64,
    pub how: i64,
    pub ie: i64,
}

/// What the count says about one set of fills.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Audit {
    pub fills: usize,
    pub episodes: usize,
    /// episodes by number of fills: 1, 2, 3, 4, 5 and more
    pub by_size: [usize; 5],
    pub multi: usize,
    pub multi_fills: usize,
    /// multi-fill episodes whose fills all exit at the same print and price
    pub equal: usize,
    /// not equal, every difference an arrival-taker leg or a late add
    pub arrival_only: usize,
    /// not equal, the episode spans two windows
    pub cross_window: usize,
    pub unexplained: usize,
    pub taker_legs: usize,
    pub taker_in_multi: usize,
    pub late_legs: usize,
    pub tape_end_legs: usize,
    /// fills that touch an open fill of the opposite side of the coin
    pub opposite_touch: usize,
    /// fills of an episode that holds another window's fill
    pub cross_window_fills: usize,
    /// the unexplained and the cross-window episodes, one line each
    pub listing: Vec<String>,
}

/// One side of a coin: the open episode's fills and the latest exit among them.
struct Side<'a> {
    open: Vec<&'a AFill>,
    end: i64,
}

impl Side<'_> {
    fn new() -> Self {
        Self {
            open: Vec::new(),
            end: i64::MIN,
        }
    }
}

/// Group the fills of each coin into same-side episodes and classify them.
pub fn audit(fills: &[AFill]) -> Audit {
    let mut a = Audit {
        fills: fills.len(),
        ..Audit::default()
    };
    let mut by_coin: BTreeMap<u32, Vec<&AFill>> = BTreeMap::new();
    for f in fills {
        by_coin.entry(f.coin).or_default().push(f);
    }
    for (coin, mut v) in by_coin {
        v.sort_by_key(|f| (f.t_in, f.ie));
        // per side (long, short): the open episode's fills and the latest exit among them
        let (mut long, mut short) = (Side::new(), Side::new());
        let mut done: Vec<Vec<&AFill>> = Vec::new();
        for f in v {
            let (me, other) = if f.sd < 0.0 {
                (&mut short, &long)
            } else {
                (&mut long, &short)
            };
            if other.end > f.t_in {
                a.opposite_touch += 1;
            }
            if me.open.is_empty() || f.t_in >= me.end {
                if !me.open.is_empty() {
                    done.push(std::mem::take(&mut me.open));
                }
                me.end = f.t_out;
            } else {
                me.end = me.end.max(f.t_out);
            }
            me.open.push(f);
        }
        for side in [&mut long, &mut short] {
            if !side.open.is_empty() {
                done.push(std::mem::take(&mut side.open));
            }
        }
        for ep in done {
            classify(coin, &ep, &mut a);
        }
    }
    a
}

fn classify(coin: u32, ep: &[&AFill], a: &mut Audit) {
    a.episodes += 1;
    let n = ep.len();
    if let Some(c) = a.by_size.get_mut(n.min(5) - 1) {
        *c += 1;
    }
    let taker = ep.iter().filter(|f| f.how == 1).count();
    a.taker_legs += taker;
    a.tape_end_legs += ep.iter().filter(|f| f.how == 3).count();
    if n < 2 {
        return;
    }
    a.multi += 1;
    a.multi_fills += n;
    a.taker_in_multi += taker;
    let first = ep.first().map_or(0, |f| f.t_in);
    let wins: Vec<(i64, i64)> = {
        let mut w: Vec<(i64, i64)> = ep.iter().map(|f| f.win).collect();
        w.sort_unstable();
        w.dedup();
        w
    };
    let cross = wins.len() > 1;
    if cross {
        a.cross_window_fills += n;
    }
    let same = |x: &AFill, y: &AFill| x.t_out == y.t_out && x.p_out.to_bits() == y.p_out.to_bits();
    let Some(&f0) = ep.first() else { return };
    if ep.iter().all(|f| same(f, f0)) {
        a.equal += 1;
        return;
    }
    let t_min = ep
        .iter()
        .filter(|f| f.how != 1)
        .map(|f| f.t_out)
        .min()
        .unwrap_or(0);
    // the base group: the fills that are neither an arrival taker nor a late add
    let late = |f: &AFill| f.t_in + LAT > t_min;
    let base: Vec<&&AFill> = ep.iter().filter(|f| f.how != 1 && !late(f)).collect();
    a.late_legs += ep.iter().filter(|f| f.how != 1 && late(f)).count();
    let base_equal = base
        .first()
        .is_none_or(|b0| base.iter().all(|f| same(f, b0)));
    let line = |tag: &str| {
        format!(
            "{tag}\tcoin {coin}\tfirst entry {first}\tfills {n}\twindows {}\thow {:?}\tt_out {:?}",
            wins.len(),
            ep.iter().map(|f| f.how).collect::<Vec<_>>(),
            ep.iter().map(|f| f.t_out).collect::<Vec<_>>()
        )
    };
    if cross {
        a.cross_window += 1;
        a.listing.push(line("cross-window"));
    } else if base_equal {
        a.arrival_only += 1;
    } else {
        a.unexplained += 1;
        a.listing.push(line("UNEXPLAINED"));
    }
}

/// The fills of one cell of a walk directory, joined to the fills file.
pub fn read_cell_fills(fills: &Path, walk_dir: &Path, cell: &str) -> Result<Vec<AFill>> {
    let ff = read_fills(fills)?;
    let names: Vec<String> = std::fs::read_to_string(walk_dir.join("cells.txt"))?
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    let ci = names
        .iter()
        .position(|n| n == cell)
        .with_context(|| format!("cell {cell:?} is not in {}", walk_dir.display()))?;
    let rows = read_f64_rows::<ROW_COLS>(&walk_dir.join("rows.f64"))?;
    let key = |c: u32, d: i64, s: i64, ie: i64| (c, d, s, ie);
    let mut by_key: HashMap<(u32, i64, i64, i64), usize> = HashMap::with_capacity(ff.rows.len());
    for (i, r) in ff.rows.iter().enumerate() {
        by_key.insert(
            key(
                r.coin,
                i64_from_f64(r.d),
                i64_from_f64(r.src),
                i64::try_from(r.ie).unwrap_or(-1),
            ),
            i,
        );
    }
    let mut out = Vec::new();
    for r in rows.iter().filter(|r| usize_from_f64(r[0]) == ci) {
        let (c, d, s, ie) = (
            u32_from_f64(r[1]),
            i64_from_f64(r[2]),
            i64_from_f64(r[3]),
            i64_from_f64(r[4]),
        );
        let i = *by_key
            .get(&key(c, d, s, ie))
            .ok_or_else(|| anyhow!("row ({c}, {d}, {s}, {ie}) is not in the fills file"))?;
        let fr = ff.rows.get(i).ok_or_else(|| anyhow!("row index {i}"))?;
        if r[5].is_nan() || r[6].is_nan() {
            continue;
        }
        out.push(AFill {
            coin: c,
            win: (d, s),
            sd: fr.sd,
            t_in: fr.t_in,
            t_out: i64_from_f64(r[6]),
            p_out: r[7],
            how: i64_from_f64(r[8]),
            ie,
        });
    }
    Ok(out)
}

/// `alpha-wick e0audit`: the count of one or several parts (`label=fills:walkdir` pairs), one table row per part and a total.
pub fn run_e0audit(parts: &[(String, String, String)], cell: &str, out: &Path) -> Result<()> {
    std::fs::create_dir_all(out)?;
    let mut md = String::from("# E0 audit: do the fills of one stack exit at one print and price in the stored `ctrl-live` rows?\n\n");
    md.push_str(
        "| part | fills | stacks | stacks of 2+ fills | fills in them | equal exit | arrival legs only | cross-window | unexplained | arrival-taker legs (in 2+ stacks) | late adds | end-of-tape legs | fills touching an opposite open fill | fills in cross-window stacks |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    let mut tot = Audit::default();
    let mut listing = String::new();
    let mut json = String::new();
    for (label, fills, walk) in parts {
        let f = read_cell_fills(Path::new(fills), Path::new(walk), cell)?;
        let a = audit(&f);
        let _ = writeln!(
            md,
            "| {label} | {} | {} | {} | {} | {} | {} | {} | {} | {} ({}) | {} | {} | {} | {} |",
            a.fills,
            a.episodes,
            a.multi,
            a.multi_fills,
            a.equal,
            a.arrival_only,
            a.cross_window,
            a.unexplained,
            a.taker_legs,
            a.taker_in_multi,
            a.late_legs,
            a.tape_end_legs,
            a.opposite_touch,
            a.cross_window_fills
        );
        for l in &a.listing {
            let _ = writeln!(listing, "{label}\t{l}");
        }
        let _ = writeln!(
            json,
            "{{\"part\":\"{label}\",\"fills\":{},\"stacks\":{},\"multi\":{},\"equal\":{},\"arrival_only\":{},\"cross_window\":{},\"unexplained\":{},\"opposite_touch\":{},\"by_size\":{:?}}}",
            a.fills, a.episodes, a.multi, a.equal, a.arrival_only, a.cross_window, a.unexplained, a.opposite_touch, a.by_size
        );
        tot.fills += a.fills;
        tot.episodes += a.episodes;
        tot.multi += a.multi;
        tot.multi_fills += a.multi_fills;
        tot.equal += a.equal;
        tot.arrival_only += a.arrival_only;
        tot.cross_window += a.cross_window;
        tot.unexplained += a.unexplained;
        tot.taker_legs += a.taker_legs;
        tot.taker_in_multi += a.taker_in_multi;
        tot.late_legs += a.late_legs;
        tot.tape_end_legs += a.tape_end_legs;
        tot.opposite_touch += a.opposite_touch;
        tot.cross_window_fills += a.cross_window_fills;
        for (x, y) in tot.by_size.iter_mut().zip(a.by_size) {
            *x += y;
        }
    }
    let _ = writeln!(
        md,
        "| **total** | {} | {} | {} | {} | {} | {} | {} | {} | {} ({}) | {} | {} | {} | {} |",
        tot.fills,
        tot.episodes,
        tot.multi,
        tot.multi_fills,
        tot.equal,
        tot.arrival_only,
        tot.cross_window,
        tot.unexplained,
        tot.taker_legs,
        tot.taker_in_multi,
        tot.late_legs,
        tot.tape_end_legs,
        tot.opposite_touch,
        tot.cross_window_fills
    );
    let _ = writeln!(
        md,
        "\nStacks by number of fills (1, 2, 3, 4, 5+): {:?}. A stack = the same-side fills of a coin open at one instant; «equal exit» = the same exit print time and price to the bit.",
        tot.by_size
    );
    std::fs::write(out.join("e0audit.md"), md)?;
    std::fs::write(out.join("e0audit.txt"), listing)?;
    print!("{json}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(coin: u32, win: i64, sd: f64, t_in: i64, t_out: i64, p_out: f64, how: i64) -> AFill {
        AFill {
            coin,
            win: (win, 1),
            sd,
            t_in,
            t_out,
            p_out,
            how,
            ie: t_in,
        }
    }

    #[test]
    fn four_fills_one_exit_is_one_equal_stack() {
        let v: Vec<AFill> = (0..4)
            .map(|i| f(1, 0, 1.0, 1000 + i * 100, 5000, 10.0, 0))
            .collect();
        let a = audit(&v);
        assert_eq!((a.episodes, a.multi, a.equal, a.unexplained), (1, 1, 1, 0));
        assert_eq!(a.by_size, [0, 0, 0, 1, 0]);
    }

    #[test]
    fn an_arrival_taker_and_a_late_add_are_explained() {
        // fill 2 is an arrival taker at its own print; fill 3 enters 2 ms before the first exit, so its order cannot be in by then
        let v = vec![
            f(1, 0, 1.0, 1000, 5000, 10.0, 0),
            f(1, 0, 1.0, 2000, 2004, 9.9, 1),
            f(1, 0, 1.0, 4998, 5100, 10.1, 0),
        ];
        let a = audit(&v);
        assert_eq!(
            (a.multi, a.equal, a.arrival_only, a.unexplained),
            (1, 0, 1, 0)
        );
        assert_eq!((a.taker_legs, a.late_legs), (1, 1));
    }

    #[test]
    fn a_different_exit_with_no_cause_is_unexplained() {
        let v = vec![
            f(1, 0, 1.0, 1000, 5000, 10.0, 0),
            f(1, 0, 1.0, 1100, 6000, 10.2, 0),
        ];
        let a = audit(&v);
        assert_eq!((a.equal, a.arrival_only, a.unexplained), (0, 0, 1));
        assert_eq!(a.listing.len(), 1);
    }

    #[test]
    fn two_windows_and_an_opposite_fill_are_counted() {
        let v = vec![
            f(1, 0, 1.0, 1000, 5000, 10.0, 0),
            f(1, 7, 1.0, 2000, 5200, 10.1, 0),
            f(1, 7, -1.0, 3000, 3500, 12.0, 0),
            f(2, 0, 1.0, 1000, 2000, 5.0, 0),
            f(2, 0, 1.0, 2000, 3000, 5.0, 0),
        ];
        let a = audit(&v);
        assert_eq!(a.cross_window, 1);
        assert_eq!(a.cross_window_fills, 2);
        assert_eq!(
            a.opposite_touch, 1,
            "the short at 3000 meets the long open until 5200"
        );
        assert_eq!(
            a.multi, 1,
            "coin 2: the exit at 2000 closes first, the next entry is a new stack"
        );
    }
}
