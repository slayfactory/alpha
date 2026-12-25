//! `exit-clock read`: the stored reader's lots of every way out, set against the live one.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use alpha::wickentry::book::tsv;
use anyhow::{Context, Result};

use super::stats::{banded, pairs, word, Key, Pair, Taken, R_USD};

const GRIDS: f64 = 4.0;

pub struct Args {
    /// the directory of the live way out (`lots.tsv`, `grids.tsv`)
    pub live: PathBuf,
    /// `<name>/lots.tsv` for the clocks, 2/39/15 and the deals
    pub ways: PathBuf,
    pub deals: u32,
    pub out: PathBuf,
}

/// The word's price is the book's; the tape's print stands as a row beside.
const PRICES: [(&str, &str, &str); 2] = [
    ("book", "usd_real", "cut_own"),
    ("tape", "usd_model", "model"),
];

fn lots(path: &Path, column: &str) -> Result<HashMap<Key, Taken>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "phase", "coin", "sd", "t_in_ms", "pos", "lot", "t_out_ms", "how", column,
        ],
    )?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [phase, coin, sd, t_in, pos, lot, t_out, how, usd] = tsv::fields(&line, &at)?;
        out.insert(
            (
                tsv::parse(phase)?,
                coin.to_string(),
                tsv::parse(sd)?,
                tsv::parse(t_in)?,
                pos.to_string(),
                lot.to_string(),
            ),
            Taken {
                usd: tsv::parse(usd)?,
                t_out: tsv::parse(t_out)?,
                how: tsv::parse(how)?,
            },
        );
    }
    Ok(out)
}

fn total(m: &HashMap<Key, Taken>) -> f64 {
    m.values().map(|t| t.usd).sum::<f64>() / GRIDS
}

/// The rows of `grids.tsv` for both sides and each side, as the stored reader printed them.
fn grids(dir: &Path, name: &str, out: &mut String) -> Result<()> {
    let (head, lines) = tsv::open(&dir.join("grids.tsv"))?;
    let cols = [
        "price",
        "side",
        "usd",
        "trades",
        "wins",
        "win_over_loss",
        "dd_mean",
        "mfe_bps",
        "mae_bps",
        "months",
    ];
    let at = tsv::places(&head, cols)?;
    for line in lines {
        let line = line?;
        let [price, side, usd, trades, wins, pom, dd, mfe, mae, months] = tsv::fields(&line, &at)?;
        let Some((price, _, _)) = PRICES.iter().find(|x| x.2 == price) else {
            continue;
        };
        let won = 100.0 * tsv::parse::<f64>(wins)? / tsv::parse::<f64>(trades)?;
        let _ = writeln!(
            out,
            "{price}\t{name}\t{side}\t{usd}\t{trades}\t{won:.1}\t{pom}\t{dd}\t{mfe}\t{mae}\t{months}"
        );
    }
    Ok(())
}

/// The lots where the two part by more than 1 R, by what the live colour did.
fn parted(p: &[Pair]) -> [(usize, f64); 3] {
    let mut out = [(0, 0.0); 3];
    for x in p.iter().filter(|x| x.diff().abs() > R_USD) {
        let at = match (x.live, x.other) {
            (Some(a), Some(b)) if a.t_out < b.t_out => 0,
            (Some(a), Some(b)) if a.t_out > b.t_out => 1,
            _ => 2,
        };
        if let Some(c) = out.get_mut(at) {
            c.0 += 1;
            c.1 += x.diff() / GRIDS;
        }
    }
    out
}

pub fn run(a: &Args) -> Result<String> {
    std::fs::create_dir_all(&a.out)?;
    let mut rows =
        "price\tway\tside\tusd\ttrades\twon100\tplus_over_minus\tfall_usd\tmfe_bps\tmae_bps\tmonths\n"
            .to_string();
    grids(&a.live, "live", &mut rows)?;
    let names = ["clock8", "clock10", "clock12", "x2-39-15"];
    for name in names {
        grids(&a.ways.join(name), name, &mut rows)?;
    }
    let mut diffs = "price\tway\tside\tlive_usd\tway_usd\tdiff_usd\tlo\thi\tdiff_r_lot\tr_lo\tr_hi\tlots_a_grid\tleft_earlier_n\tleft_earlier_usd\theld_longer_n\theld_longer_usd\tother_n\tother_usd\n".to_string();
    let mut said = String::new();
    let mut dealt_rows = "price\tdeal\tusd\n".to_string();
    for (price, column, _) in PRICES {
        let live = lots(&a.live.join("lots.tsv"), column)?;
        let mut ten = None;
        for name in names {
            let other = lots(&a.ways.join(name).join("lots.tsv"), column)?;
            for (side, keep) in [("all", 0_i8), ("long", 1), ("short", -1)] {
                let p: Vec<Pair> = pairs(&live, &other)
                    .into_iter()
                    .filter(|x| keep == 0 || x.key.2 == keep)
                    .collect();
                let usd = banded(&p, false, GRIDS);
                let r = banded(&p, true, GRIDS);
                let c = parted(&p);
                let sum = |m: &HashMap<Key, Taken>| {
                    m.iter()
                        .filter(|(k, _)| keep == 0 || k.2 == keep)
                        .map(|(_, t)| t.usd)
                        .sum::<f64>()
                        / GRIDS
                };
                let _ = writeln!(
                    diffs,
                    "{price}\t{name}\t{side}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.4}\t{:.4}\t{:.4}\t{:.2}\t{}\t{:.1}\t{}\t{:.1}\t{}\t{:.1}",
                    sum(&live),
                    sum(&other),
                    usd.at,
                    usd.lo,
                    usd.hi,
                    r.at,
                    r.lo,
                    r.hi,
                    f64::from(u32::try_from(p.len())?) / GRIDS,
                    c[0].0,
                    c[0].1,
                    c[1].0,
                    c[1].1,
                    c[2].0,
                    c[2].1
                );
                if name == "clock10" && keep == 0 {
                    ten = Some((usd, r));
                }
            }
        }
        let (ten, ten_r) = ten.context("no 10 s clock")?;
        let mine = total(&live);
        let mut got = Vec::new();
        for n in 0..a.deals {
            let way = total(&lots(
                &a.ways.join(format!("deal{n:03}")).join("lots.tsv"),
                column,
            )?);
            let _ = writeln!(dealt_rows, "{price}\t{n}\t{way:.2}");
            got.push(way);
        }
        got.sort_by(f64::total_cmp);
        let below = got.iter().filter(|&&x| x < mine).count();
        let place = f64::from(u32::try_from(below)?) / f64::from(u32::try_from(got.len().max(1))?);
        let at = |q: usize| {
            got.get(got.len().saturating_sub(1) * q / 100)
                .copied()
                .unwrap_or(f64::NAN)
        };
        let _ = writeln!(
            said,
            "{price}: live {mine:.2} $, less clock10 {:.1} $ [{:.1}; {:.1}], {:.4} R a lot [{:.4}; {:.4}]; above {below} of {} dealt clocks (dealt min {:.0} p05 {:.0} median {:.0} p95 {:.0} max {:.0})",
            ten.at,
            ten.lo,
            ten.hi,
            ten_r.at,
            ten_r.lo,
            ten_r.hi,
            got.len(),
            at(0),
            at(5),
            at(50),
            at(95),
            at(100)
        );
        if price == "book" {
            let need = ((ten.hi - ten.lo) / 2.0 / ten.at.abs()).powi(2);
            let _ = writeln!(
                said,
                "word (book price): {}; lots to decide a difference of this size: {need:.1} times these",
                word(ten, place)
            );
        }
    }
    std::fs::write(a.out.join("rows.tsv"), rows)?;
    std::fs::write(a.out.join("diffs.tsv"), diffs)?;
    std::fs::write(a.out.join("dealt.tsv"), dealt_rows)?;
    std::fs::write(a.out.join("word.txt"), &said)?;
    Ok(said)
}
