//! `book stick-share` (TK-1125, H-571): the share of the stick still left beyond the fill, over the site reader's lots. The page
//! `kb/task/TK-1125/mark-in-live.md`, «Scoreboard, second definition». After `/data/tk1125/stick-share/share.rs`, part A.
//!
//! Owner: «Целиком слишком амбициозно, но хотяб верхнюю/нижнюю треть четверть пятую хз на сколько хватит идеи».
//!
//! * Start = `ref` of the last row of the coin and side in the list of blows with `t0` at or before the fill, under `STICK_MS` back.
//! * Tip = the furthest price from the fill's print on until the price has come back by half (`half`) or the whole (`whole`) of the
//!   way from the start to the tip so far, `TIP_MS` at most. Both tips are printed (the critic on H-574).
//! * Share left = (tip - fill) / (tip - start).
//! * Further out = after this lot's fill the live cell filled the same grid, coin and side again within `TIP_MS`, more than 0.1 %
//!   further out (the critic's match on H-574: 60 s, over 0.1 %).

use anyhow::{ensure, Context, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::short::over_tape;
use super::{float, num, tsv, Table, GRIDS};
use crate::wickentry::tape::CoinTape;
use crate::wickwalk::num::f64_from_i64;

const STICK_MS: i64 = 600_000;
const TIP_MS: i64 = 60_000;
/// The fill's print is looked for this long from the lot's fill time.
const FILL_MS: i64 = 1_000;
/// The engine's code of a stop.
const STOP: u32 = 4;
const LEFT_OUT: &str = "LYNUSDT";
const CUTS: [f64; 3] = [1.0 / 5.0, 1.0 / 4.0, 1.0 / 3.0];
/// A share exactly on a cut (1 tick of 3) counts inside it, whatever the float error.
const TIE: f64 = 1e-9;
/// A later fill counts as further out by more than this part of the price.
const FURTHER: f64 = 0.001;
/// The two tips: the part of the way that must come back to end the stick.
const TIPS: [(&str, f64); 2] = [("half", 0.5), ("whole", 1.0)];

pub struct Args {
    pub sticks: PathBuf,
    pub tape: PathBuf,
    /// `set:name:path` of a `lots.tsv`
    pub lots: Vec<String>,
    pub threads: usize,
    pub out: PathBuf,
}

/// The furthest price in the way `dir` of the prints from the fill's on; `prints` begins with the fill's print.
#[must_use]
pub fn tip(prints: &[(i64, f64)], dir: f64, start: f64, fill: f64, back: f64) -> f64 {
    let Some(&(from, _)) = prints.first() else {
        return fill;
    };
    let mut tip = fill;
    for &(_, v) in prints.iter().take_while(|p| p.0 <= from + TIP_MS) {
        if dir * (v - tip) > 0.0 {
            tip = v;
        }
        if dir * (tip - v) >= dir * (tip - start) * back {
            break;
        }
    }
    tip
}

#[derive(Clone, Debug)]
struct One {
    coin: String,
    sd: i8,
    t_in: i64,
    t_out: i64,
    how: u32,
    price: f64,
    usd: f64,
    /// the stick's start; NaN = no stick
    start: f64,
    grid: String,
}

#[derive(Clone, Copy, Debug, Default)]
enum Left {
    #[default]
    NoStick,
    NoFill,
    /// the share under each of `TIPS`
    Share([f64; 2]),
}

fn left(tape: &mut CoinTape, l: &One) -> Left {
    if !l.start.is_finite() {
        return Left::NoStick;
    }
    let dir = -f64::from(l.sd);
    let (s, _, _) = tape.slice_usd_bm(l.t_in, l.t_in + FILL_MS + TIP_MS + 1, l.t_in);
    let prints: Vec<(i64, f64)> =
        s.t.iter()
            .zip(&s.pe8)
            .map(|(&t, &p)| (t, f64_from_i64(p) / 1e8))
            .collect();
    let Some(at) = prints
        .iter()
        .position(|&(t, v)| t >= l.t_in && dir * (v - l.price) >= 0.0)
        .filter(|&k| prints.get(k).is_some_and(|p| p.0 <= l.t_in + FILL_MS))
    else {
        return Left::NoFill;
    };
    let after = prints.get(at..).unwrap_or_default();
    Left::Share(TIPS.map(|(_, back)| {
        let tip = tip(after, dir, l.start, l.price, back);
        dir * (tip - l.price) / (dir * (tip - l.start))
    }))
}

/// (coin, side) -> `(t0, ref)` of every blow, by time.
type Sticks = HashMap<(String, i8), Vec<(i64, f64)>>;

fn read_sticks(path: &Path) -> Result<Sticks> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["coin", "sd", "t0", "ref"])?;
    let mut out = Sticks::new();
    for line in lines {
        let line = line?;
        let [coin, sd, t0, start] = tsv::fields(&line, &at)?;
        out.entry((coin.to_string(), tsv::parse(sd)?))
            .or_default()
            .push((tsv::parse(t0)?, start.parse().unwrap_or(f64::NAN)));
    }
    for v in out.values_mut() {
        v.sort_by_key(|x| x.0);
    }
    Ok(out)
}

fn read_lots(path: &Path, sticks: &Sticks) -> Result<Vec<One>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "coin", "sd", "t_in_ms", "t_out_ms", "how", "p_in", "usd_real", "phase",
        ],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [coin, sd, t_in, t_out, how, price, usd, grid] = tsv::fields(&line, &at)?;
        if coin == LEFT_OUT {
            continue;
        }
        let (sd, t_in): (i8, i64) = (tsv::parse(sd)?, tsv::parse(t_in)?);
        let start = sticks
            .get(&(coin.to_string(), sd))
            .and_then(|v| {
                v.iter()
                    .rev()
                    .find(|x| x.0 <= t_in && t_in - x.0 < STICK_MS)
            })
            .map_or(f64::NAN, |x| x.1);
        out.push(One {
            coin: coin.to_string(),
            sd,
            t_in,
            t_out: tsv::parse(t_out)?,
            how: tsv::parse(how)?,
            price: tsv::parse(price)?,
            usd: tsv::parse(usd)?,
            start,
            grid: grid.to_string(),
        });
    }
    Ok(out)
}

/// Live filled further out on the same stick after `l`: the same grid, coin and side, within `TIP_MS`, by over `FURTHER`.
fn further(l: &One, live: &[One]) -> bool {
    let dir = -f64::from(l.sd);
    live.iter().any(|x| {
        x.grid == l.grid
            && x.coin == l.coin
            && x.sd == l.sd
            && x.t_in > l.t_in
            && x.t_in - l.t_in <= TIP_MS
            && dir * (x.price - l.price) > l.price * FURTHER
    })
}

fn row(v: &[(&One, Left)], tip: usize, live: &[One]) -> Vec<String> {
    let share = |x: &Left| match x {
        Left::Share(s) => s.get(tip).copied(),
        _ => None,
    };
    let known: Vec<(&One, f64)> = v
        .iter()
        .filter_map(|(l, x)| share(x).map(|s| (*l, s)))
        .collect();
    let of100 = |n: usize, all: usize| num(100.0 * float(n) / float(all));
    let grid = |n: usize| num(float(n) / GRIDS);
    let r = |x: &mut dyn Iterator<Item = f64>| num(x.sum::<f64>() / 5.0 / GRIDS);
    let mut out = vec![
        grid(v.len()),
        r(&mut v.iter().map(|x| x.0.usd)),
        grid(known.len()),
    ];
    for cut in CUTS {
        let n = known.iter().filter(|x| x.1 <= cut + TIE).count();
        out.push(of100(n, known.len()));
        out.push(grid(n));
    }
    let third = CUTS[2] + TIE;
    out.push(r(&mut known
        .iter()
        .filter(|x| x.1 <= third)
        .map(|x| x.0.usd)));
    out.push(r(&mut known
        .iter()
        .filter(|x| x.1 > third)
        .map(|x| x.0.usd)));
    out.push(grid(known.iter().filter(|x| x.1 > third).count()));
    for n in [
        known.iter().filter(|x| x.1 <= 0.1 + TIE).count(),
        known.iter().filter(|x| x.1 > 0.25 + TIE).count(),
    ] {
        out.push(of100(n, known.len()));
        out.push(grid(n));
    }
    let stops = v
        .iter()
        .filter(|x| x.0.how == STOP && x.0.t_out - x.0.t_in <= 1_000)
        .count();
    out.push(of100(stops, v.len()));
    out.push(grid(stops));
    out.push(grid(
        v.iter().filter(|x| matches!(x.1, Left::NoStick)).count(),
    ));
    out.push(grid(
        v.iter().filter(|x| matches!(x.1, Left::NoFill)).count(),
    ));
    out.push(grid(v.iter().filter(|x| further(x.0, live)).count()));
    out
}

pub fn run(args: &Args) -> Result<()> {
    let sticks = read_sticks(&args.sticks)?;
    let mut t = Table::new(
        "gate-third.tsv",
        "set cell side tip lots r known of100_fifth fifth of100_quarter quarter of100_third third r_in_third r_rest rest of100_whole01 whole01 of100_over025 over025 of100_stop1s stop1s no_stick no_fill live_further",
    );
    let mut cells = Vec::new();
    for spec in &args.lots {
        let mut f = spec.splitn(3, ':');
        let (Some(set), Some(name), Some(path)) = (f.next(), f.next(), f.next()) else {
            anyhow::bail!("--lots {spec}: set:name:path");
        };
        let lots = read_lots(Path::new(path), &sticks).with_context(|| spec.clone())?;
        ensure!(!lots.is_empty(), "--lots {spec}: no lot");
        cells.push((set, name, lots));
    }
    for (set, name, lots) in &cells {
        let live = cells
            .iter()
            .find(|c| c.0 == *set && c.1 == "live")
            .with_context(|| format!("--lots: the set {set} has no live cell"))?;
        let got = over_tape(&args.tape, lots, |l| &l.coin, args.threads, left);
        let all: Vec<(&One, Left)> = lots.iter().zip(got).collect();
        for (side, sd) in [("all", 0i8), ("long", 1), ("short", -1)] {
            let v: Vec<(&One, Left)> = all
                .iter()
                .copied()
                .filter(|x| sd == 0 || x.0.sd == sd)
                .collect();
            for (tip, (tip_name, _)) in TIPS.iter().enumerate() {
                let mut fields = vec![
                    (*set).to_string(),
                    (*name).to_string(),
                    side.to_string(),
                    (*tip_name).to_string(),
                ];
                fields.extend(row(&v, tip, &live.2));
                t.push(&fields);
            }
        }
    }
    std::fs::create_dir_all(&args.out)?;
    t.write(&args.out)
}
