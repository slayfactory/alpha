//! TK-1125 H-582, items 4 (`kb/task/TK-1125/bounce-flight.md`): where the difference of a smaller bounce to the 2 % one sits, over `hold-granted.tsv` of every flight
//! (the lots that found room, one row a lot), and ten blows of one row print by print.
//!
//! * A blow is (coin, side, blow print); its $ is the sum over the four grids / 4. Difference = the row's $ less the 2 % row's at the same flight.
//! * Print by print: the prints that make a new extreme, the first bounce print (`br=w`: the engine's send) of 0.5 / 1 / 1.5 / 2 % from it, the fills and the exits of both rows.

use super::{BOUNCES, LAST_DAY};
use alpha::wickentry::tape::{CoinTape, ROOT};
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const BASE_KIND: &str = "b200";
const DAY_MS: i64 = 86_400_000;
const GRIDS: f64 = 4.0;
/// 1 October 2026 (epoch day); 1 November and 1 December, ms
const FIRST_DAY: i64 = 20_727;
const NOV_MS: i64 = 1_793_491_200_000;
const DEC_MS: i64 = 1_796_083_200_000;
/// Print by print at most this many lines a blow, and no print later than this after the blow.
const LINES: usize = 40;
const SHOW_MS: i64 = 30_000;

#[derive(clap::Args)]
pub struct Args {
    /// `hold-granted.tsv`, one per flight
    #[arg(long = "granted", num_args = 1.., required = true)]
    granted: Vec<PathBuf>,
    /// the rows shown print by print, `kind:flight`
    #[arg(long = "show", num_args = 1.., required = true)]
    show: Vec<String>,
    #[arg(long, default_value_t = 10)]
    blows: usize,
    #[arg(long, default_value = ROOT)]
    tape: PathBuf,
    #[arg(long)]
    out: PathBuf,
}

#[derive(Clone, Debug)]
pub struct Lot {
    set: String,
    kind: String,
    d: i64,
    phase: u32,
    coin: String,
    sd: f64,
    t_in: i64,
    t_out: i64,
    t_blow: i64,
    p_in: f64,
    usd: f64,
}

type Key = (String, bool, i64);

fn read(path: &Path) -> Result<Vec<Lot>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
    let names = [
        "set", "kind", "d_ms", "phase", "coin", "sd", "t_in", "t_out", "t_blow", "p_in", "usd",
    ];
    let mut places = [0usize; 11];
    for (place, name) in places.iter_mut().zip(names) {
        *place = super::column(&head, name)?;
    }
    let mut out = Vec::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let get = |k: usize| {
            places
                .get(k)
                .and_then(|&c| fields.get(c))
                .copied()
                .context("short row")
        };
        out.push(Lot {
            set: get(0)?.into(),
            kind: get(1)?.into(),
            d: get(2)?.parse()?,
            phase: get(3)?.parse()?,
            coin: get(4)?.into(),
            sd: get(5)?.parse()?,
            t_in: get(6)?.parse()?,
            t_out: get(7)?.parse()?,
            t_blow: get(8)?.parse()?,
            p_in: get(9)?.parse()?,
            usd: get(10)?.parse()?,
        });
    }
    Ok(out)
}

/// $ (grid mean) of the row less the 2 % row, by blow.
#[must_use]
pub fn by_blow<'a>(row: &[&'a Lot], base: &[&'a Lot]) -> BTreeMap<Key, f64> {
    let mut out: BTreeMap<Key, f64> = BTreeMap::new();
    for (lots, sign) in [(row, 1.0), (base, -1.0)] {
        for l in lots {
            *out.entry((l.coin.clone(), l.sd > 0.0, l.t_blow))
                .or_default() += sign * l.usd / GRIDS;
        }
    }
    out
}

/// The largest part (by its size in the direction of the total) and the total without it.
fn top<K: Ord + Clone>(parts: &BTreeMap<K, f64>) -> Option<(K, f64, f64)> {
    let total: f64 = parts.values().sum();
    let dir = if total < 0.0 { -1.0 } else { 1.0 };
    parts
        .iter()
        .max_by(|a, b| (dir * a.1).total_cmp(&(dir * b.1)))
        .map(|(k, &v)| (k.clone(), v, total - v))
}

fn concentration(lots: &[Lot], out: &mut String) -> Result<()> {
    writeln!(
        out,
        "set\tkind\td_ms\tdiff_usd\ttop_coin\ttop_coin_usd\twithout_coin\ttop3_coins_usd\ttop_day_from_1oct\ttop_day_usd\twithout_day\toct\tnov\tdec\tblows_better\tblows_worse\tblows_equal"
    )?;
    let rows: BTreeSet<(&str, &str, i64)> = lots
        .iter()
        .filter(|l| l.kind != BASE_KIND)
        .map(|l| (l.set.as_str(), l.kind.as_str(), l.d))
        .collect();
    for (set, kind, d) in rows {
        let pick = |k: &str| -> Vec<&Lot> {
            lots.iter()
                .filter(|l| l.set == set && l.kind == k && l.d == d)
                .collect()
        };
        let blows = by_blow(&pick(kind), &pick(BASE_KIND));
        let (mut coins, mut days, mut months) = (
            BTreeMap::<&str, f64>::new(),
            BTreeMap::<i64, f64>::new(),
            [0.0f64; 3],
        );
        for ((coin, _, t), &v) in &blows {
            *coins.entry(coin).or_default() += v;
            *days.entry(t.div_euclid(DAY_MS) - FIRST_DAY).or_default() += v;
            let m = usize::from(*t >= NOV_MS) + usize::from(*t >= DEC_MS);
            if let Some(x) = months.get_mut(m) {
                *x += v;
            }
        }
        let total: f64 = blows.values().sum();
        let coin = top(&coins).context("no coin")?;
        let day = top(&days).context("no day")?;
        let mut sorted: Vec<f64> = coins.values().copied().collect();
        sorted.sort_by(|a, b| {
            if total < 0.0 {
                a.total_cmp(b)
            } else {
                b.total_cmp(a)
            }
        });
        let three: f64 = sorted.iter().take(3).sum();
        let n = |keep: fn(f64) -> bool| blows.values().filter(|&&v| keep(v)).count();
        let [oct, nov, dec] = months;
        writeln!(
            out,
            "{set}\t{kind}\t{d}\t{total:.1}\t{}\t{:.1}\t{:.1}\t{three:.1}\t{}\t{:.1}\t{:.1}\t{oct:.1}\t{nov:.1}\t{dec:.1}\t{}\t{}\t{}",
            coin.0,
            coin.1,
            coin.2,
            day.0,
            day.1,
            day.2,
            n(|v| v > 0.005),
            n(|v| v < -0.005),
            n(|v| v.abs() <= 0.005),
        )?;
    }
    Ok(())
}

/// The lines of one blow: the tape's turns, with the fills and exits of `lots` (name, lot) among them.
fn tape_lines(tape: &mut CoinTape, sd: f64, t_blow: i64, lots: &[(&str, &Lot)]) -> String {
    let slice = tape.slice(t_blow - super::WINDOW_MS, t_blow + SHOW_MS, t_blow);
    let p: Vec<f64> = slice.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
    let mut extreme = f64::NAN;
    let mut marked = [false; 4];
    let mut events: Vec<(i64, String)> = Vec::new();
    for (k, (&t, &price)) in slice.t.iter().zip(&p).enumerate() {
        let new = extreme.is_nan() || super::beyond(extreme, price, sd);
        if new {
            extreme = price;
            marked = [false; 4];
        }
        if t < t_blow {
            continue;
        }
        if new || events.is_empty() {
            // a later extreme of the same ms replaces what that ms showed
            events.retain(|x| x.0 != t);
            events.push((t, format!("extreme {extreme}")));
            continue;
        }
        for (mark, &bounce) in marked.iter_mut().zip(&BOUNCES) {
            // the engine's bounce print: the whole ms makes no new extreme and ends that far back
            if !*mark
                && sd * (price / extreme - 1.0) >= bounce
                && super::whole_ms(&slice.t, &p, k, extreme, sd, bounce)
            {
                *mark = true;
                events.push((t, format!("{} % back: {price}", bounce * 100.0)));
            }
        }
    }
    for (name, l) in lots {
        events.push((l.t_in, format!("**{name} fill {}**", l.p_in)));
        events.push((l.t_out, format!("{name} out, $ {:.2}", l.usd)));
    }
    events.sort_by_key(|x| x.0);
    // equal times and texts once; a long blow keeps its fills and exits
    events.dedup();
    let mut out = String::new();
    let mut left = LINES;
    for (t, what) in events {
        let lot = what.contains("fill") || what.contains(" out, ");
        if left == 0 && !lot {
            continue;
        }
        left = left.saturating_sub(1);
        let _ = writeln!(out, "  {:+} ms  {what}", t - t_blow);
    }
    out
}

fn show(args: &Args, lots: &[Lot], spec: &str, out: &mut String) -> Result<()> {
    let (kind, d) = spec.split_once(':').context("--show kind:flight")?;
    let d: i64 = d.parse()?;
    let pick = |k: &str| -> Vec<&Lot> {
        lots.iter()
            .filter(|l| l.set == "all" && l.kind == k && l.d == d)
            .collect()
    };
    let (row, base) = (pick(kind), pick(BASE_KIND));
    ensure!(!row.is_empty() && !base.is_empty(), "{spec}: no lot");
    let mut blows: Vec<(Key, f64)> = by_blow(&row, &base).into_iter().collect();
    blows.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    writeln!(
        out,
        "\n## {kind} at {d} ms against the 2 % bounce: the {} blows that moved most (every contract, grid 0 lots shown)",
        args.blows
    )?;
    for ((coin, long, t_blow), diff) in blows.into_iter().take(args.blows) {
        let sd = if long { 1.0 } else { -1.0 };
        let mine = |v: &[&Lot]| -> Option<Lot> {
            v.iter()
                .filter(|l| l.coin == coin && (l.sd > 0.0) == long && l.t_blow == t_blow)
                .min_by_key(|l| l.phase)
                .map(|&l| l.clone())
        };
        let (a, b) = (mine(&row), mine(&base));
        let mut tape = CoinTape::with_last_day(&args.tape, &coin, LAST_DAY);
        let mut named: Vec<(&str, &Lot)> = Vec::new();
        named.extend(a.as_ref().map(|l| (kind, l)));
        named.extend(b.as_ref().map(|l| ("2%", l)));
        writeln!(
            out,
            "\n### {coin} {} blow at {t_blow}, difference $ {diff:+.2}\n```\n{}```",
            if long { "long" } else { "short" },
            tape_lines(&mut tape, sd, t_blow, &named)
        )?;
    }
    Ok(())
}

pub fn run(args: &Args) -> Result<()> {
    let mut lots = Vec::new();
    for path in &args.granted {
        lots.extend(read(path)?);
    }
    ensure!(!lots.is_empty(), "no lot");
    let mut conc = String::new();
    concentration(&lots, &mut conc)?;
    let mut moved = String::new();
    for spec in &args.show {
        show(args, &lots, spec, &mut moved)?;
    }
    std::fs::create_dir_all(&args.out)?;
    std::fs::write(args.out.join("concentration.tsv"), conc)?;
    std::fs::write(args.out.join("moved.md"), moved)?;
    Ok(())
}
