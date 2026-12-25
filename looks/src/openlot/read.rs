//! `mark-open --stage read`: the stored reader's tables of every way out, each cell set against live and against its control, lot by
//! lot. `ways/<name>/<set>/{lots,grids}.tsv`, sets `fine` (the headline) and `every`.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use anyhow::{Context, Result};

use super::rules::CELLS;
use crate::clock::stats::{banded, pairs, Key, Pair, Taken};

const GRIDS: f64 = 4.0;
const SETS: [&str; 2] = ["fine", "every"];
/// (word, the lots' column, the grids' price word)
const PRICES: [(&str, &str, &str); 2] = [
    ("tape", "usd_model", "model"),
    ("book", "usd_real", "cut_own"),
];
const SIDES: [(&str, i8); 3] = [("all", 0), ("long", 1), ("short", -1)];
/// The band's half-width to the difference seen 80 times of 100 by as many days (a model: normal, 2.8 standard errors).
const DETECT: f64 = 2.8 / 1.96;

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

/// One way's rows of `grids.tsv`, by price word and side.
fn grids(path: &Path) -> Result<HashMap<(String, String), HashMap<String, String>>> {
    let (head, lines) = tsv::open(path)?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let row: HashMap<String, String> = head
            .iter()
            .cloned()
            .zip(line.split('\t').map(str::to_string))
            .collect();
        let get = |k: &str| row.get(k).cloned().unwrap_or_default();
        out.insert((get("price"), get("side")), row);
    }
    Ok(out)
}

fn num(row: &HashMap<String, String>, name: &str) -> f64 {
    row.get(name)
        .and_then(|v| v.parse().ok())
        .unwrap_or(f64::NAN)
}

/// The diffs summed by a key of the pair.
fn by<K: Ord>(p: &[Pair], key: impl Fn(&Pair) -> K) -> BTreeMap<K, f64> {
    let mut out = BTreeMap::new();
    for x in p {
        *out.entry(key(x)).or_default() += x.diff();
    }
    out
}

/// The sum without the group that carries it most in its own direction.
fn without_largest<K: Ord>(p: &[Pair], key: impl Fn(&Pair) -> K) -> f64 {
    let total: f64 = p.iter().map(Pair::diff).sum();
    let groups = by(p, key);
    let top = groups
        .values()
        .copied()
        .max_by(|a, b| (a * total.signum()).total_cmp(&(b * total.signum())))
        .unwrap_or(0.0);
    (total - top) / GRIDS
}

/// One line: `rule` less `base`, lot by lot.
fn line(rule: &HashMap<Key, Taken>, base: &HashMap<Key, Taken>, side: i8) -> String {
    let p: Vec<Pair> = pairs(rule, base)
        .into_iter()
        .filter(|x| side == 0 || x.key.2 == side)
        .collect();
    let both = |x: &Pair| x.live.zip(x.other);
    let touched = p
        .iter()
        .filter(|x| both(x).is_some_and(|(a, b)| a.t_out != b.t_out))
        .count();
    let sum = |keep: &dyn Fn(&Pair) -> bool| {
        p.iter().filter(|x| keep(x)).map(Pair::diff).sum::<f64>() / GRIDS
    };
    // by the sign of the base's lot; `saved` also holds what the change adds on them
    let losers = sum(&|x| x.other.is_some_and(|t| t.usd < 0.0));
    let winners = sum(&|x| x.other.is_some_and(|t| t.usd > 0.0));
    let only = sum(&|x| x.other.is_none() || x.live.is_none());
    let d = banded(&p, false, GRIDS);
    let n = |c: usize| f64::from(u32::try_from(c).unwrap_or(u32::MAX)) / GRIDS;
    format!(
        "{:.2}\t{losers:.1}\t{winners:.1}\t{only:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}",
        n(touched),
        d.at,
        d.lo,
        d.hi,
        without_largest(&p, |x| x.key.1.clone()),
        without_largest(&p, |x| x.key.3.div_euclid(86_400_000)),
        (d.hi - d.lo) / 2.0 * DETECT,
    )
}

pub fn run(ways: &Path, out: &Path) -> Result<String> {
    std::fs::create_dir_all(out)?;
    let mut rows = String::from("set\tway\tside\tprice\tusd\tpct_of_500\tlots_a_grid\twon100\tplus_over_minus\tfall_usd\tsharpe\tworst_usd\tmfe_bps\tmae_bps\tusd_at_live_fall\tmonths\n");
    let mut diffs = String::from("set\tprice\tway\tagainst\tside\ttouched_a_grid\ton_losers_usd\ton_winners_usd\tdeposit_only_usd\tdiff_usd\tlo\thi\twithout_top_coin\twithout_top_day\tdetect80_usd\n");
    let mut names = vec!["live".to_string()];
    names.extend(CELLS.iter().map(|c| c.name().to_string()));
    names.extend(CELLS.iter().map(|c| format!("c{}", c.name())));
    for set in SETS {
        let dir = |w: &str| ways.join(w).join(set);
        let live_grids = grids(&dir("live").join("grids.tsv"))?;
        for name in &names {
            let g = grids(&dir(name).join("grids.tsv"))?;
            for (price, _, word) in PRICES {
                for (side, _) in SIDES {
                    let key = (word.to_string(), side.to_string());
                    let r = g
                        .get(&key)
                        .with_context(|| format!("{set} {name}: no row {word} {side}"))?;
                    let live = live_grids.get(&key).context("no live row")?;
                    let trades = num(r, "trades");
                    let _ = writeln!(
                        rows,
                        "{set}\t{name}\t{side}\t{price}\t{:.1}\t{:.1}\t{trades:.2}\t{:.1}\t{:.3}\t{:.1}\t{:.2}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{}",
                        num(r, "usd"),
                        num(r, "pct_of_500"),
                        100.0 * num(r, "wins") / trades,
                        num(r, "win_over_loss"),
                        num(r, "dd_mean"),
                        num(r, "sharpe"),
                        num(r, "worst_usd"),
                        num(r, "mfe_bps"),
                        num(r, "mae_bps"),
                        num(r, "usd") * num(live, "dd_mean") / num(r, "dd_mean"),
                        r.get("months").map_or("", String::as_str),
                    );
                }
            }
        }
        for (price, column, _) in PRICES {
            let read = |w: &str| lots(&dir(w).join("lots.tsv"), column);
            let live = read("live")?;
            for cell in CELLS {
                let n = cell.name();
                let c = format!("c{n}");
                let (rule, control) = (read(n)?, read(&c)?);
                for (side, sd) in SIDES {
                    for (way, against, a, b) in [
                        (n, "live", &rule, &live),
                        (c.as_str(), "live", &control, &live),
                        (n, c.as_str(), &rule, &control),
                    ] {
                        let _ = writeln!(
                            diffs,
                            "{set}\t{price}\t{way}\t{against}\t{side}\t{}",
                            line(a, b, sd)
                        );
                    }
                }
            }
        }
    }
    std::fs::write(out.join("rows.tsv"), &rows)?;
    std::fs::write(out.join("diffs.tsv"), &diffs)?;
    let said: String = diffs
        .lines()
        .filter(|l| l.starts_with("set") || (l.starts_with("fine\ttape") && l.contains("\tall\t")))
        .map(|l| format!("{l}\n"))
        .collect();
    Ok(said)
}
