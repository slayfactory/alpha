//! `book meta model`: the real $ joined to the events, the planted check first, then the reading of PS-1498, each side apart.

use super::gate::{median, Row};
use super::model::{best_third_cut, chance, label, plant, strata, sum_taken, Design, Item};
use super::{day_of, read_table};
use crate::wickentry::book::read::quantile;
use crate::wickentry::book::tsv;
use crate::wickentry::retune::natr::Rng;
use crate::wickwalk::num::f64_from_usize;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

const SHUFFLES: usize = 1_000;
const PLANT_DRAWS: usize = 200;
const PLANTED: [f64; 3] = [0.25, 0.5, 1.0];
const BAND_DRAWS: usize = 4_000;
const SEED_CHANCE: u64 = 1125;
const SEED_PLANT: u64 = 4925;
const SEED_BAND: u64 = 3211;
/// The feature the planted difference and the price step stand on (by number - 1).
const PLANT_BY: usize = 4;
const STEP: usize = 3;
const DEPOSIT: f64 = 500.0;
/// 1 Oct - 18 Dec 2026.
const DAYS: usize = 79;
const DAY0_READ: f64 = 20_727.0;

struct Money {
    usd: f64,
    net: f64,
    walked: bool,
}

/// `(phase, coin, side, fill ms)` of one fill.
type FillKey = (u32, String, i8, i64);
type Walked = BTreeMap<FillKey, Vec<Money>>;

/// `(phase, coin, side, fill ms)` -> the lots' prices of one cell.
fn walk(path: &Path, cell: u32) -> Result<Walked> {
    let want = cell.to_string();
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "coin",
            "sd",
            "t_in_ms",
            "status",
            "net_usd",
            "real_net_usd",
        ],
    )?;
    let mut out = Walked::new();
    for line in lines {
        let line = line?;
        let [c, phase, coin, sd, t, status, net, real] = tsv::fields(&line, &at)?;
        if c != want {
            continue;
        }
        let walked = status == "walked";
        let net: f64 = tsv::parse(net)?;
        out.entry((
            tsv::parse(phase)?,
            coin.to_string(),
            tsv::parse(sd)?,
            tsv::parse(t)?,
        ))
        .or_default()
        .push(Money {
            usd: if walked { tsv::parse(real)? } else { net },
            net,
            walked,
        });
    }
    Ok(out)
}

/// The $ of every event: the mean over its grids; an unknown exit is the model price less the mean cost of the walked lots of its size bin.
fn money(rows: &[Row], walked: &Walked) -> Result<(Vec<f64>, String)> {
    let mut lots = Vec::new();
    for r in rows {
        for &(g, t) in &r.fills {
            let m = walked
                .get(&(g, r.coin.clone(), r.sd, t))
                .with_context(|| format!("no walk line: grid {g} {} {t}", r.coin))?;
            lots.push((r.bin(), m));
        }
    }
    let mut sum = [0.0; 3];
    let mut n = [0usize; 3];
    let mut unknown = [0usize; 3];
    for (bin, m) in &lots {
        for x in *m {
            if x.walked {
                if let (Some(s), Some(k)) = (sum.get_mut(*bin), n.get_mut(*bin)) {
                    *s += x.net - x.usd;
                    *k += 1;
                }
            } else if let Some(k) = unknown.get_mut(*bin) {
                *k += 1;
            }
        }
    }
    let cost = |bin: usize| {
        sum.get(bin).copied().unwrap_or(0.0)
            / f64_from_usize(n.get(bin).copied().unwrap_or(0).max(1))
    };
    let mut report = String::from("size_bin\twalked_lots\tunknown_lots\tmean_cost_usd\n");
    for (bin, (w, u)) in n.iter().zip(&unknown).enumerate() {
        let _ = writeln!(report, "{bin}\t{w}\t{u}\t{:.4}", cost(bin));
    }
    let usd = rows
        .iter()
        .map(|r| {
            let mut grids: Vec<u32> = r.fills.iter().map(|x| x.0).collect();
            grids.sort_unstable();
            grids.dedup();
            let total: f64 = r
                .fills
                .iter()
                .filter_map(|&(g, t)| walked.get(&(g, r.coin.clone(), r.sd, t)))
                .flatten()
                .map(|x| {
                    if x.walked {
                        x.usd
                    } else {
                        x.usd - cost(r.bin())
                    }
                })
                .sum();
            total / f64_from_usize(grids.len().max(1))
        })
        .collect();
    Ok((usd, report))
}

struct Ev<'a> {
    row: &'a Row,
    usd: f64,
}

/// The metrics of a set of events on one 500 $ deposit.
fn metrics(set: &[&Ev]) -> String {
    let mut v: Vec<&Ev> = set.to_vec();
    v.sort_by_key(|e| e.row.t_send);
    let n = v.len();
    let sum: f64 = v.iter().map(|e| e.usd).sum();
    let wins: Vec<f64> = v.iter().map(|e| e.usd).filter(|&x| x > 0.0).collect();
    let losses: Vec<f64> = v.iter().map(|e| e.usd).filter(|&x| x <= 0.0).collect();
    let mean = |x: &[f64]| x.iter().sum::<f64>() / f64_from_usize(x.len().max(1));
    let worst = v.iter().fold(0.0f64, |a, e| a.min(e.usd));
    let (mut cum, mut peak, mut dd) = (0.0f64, 0.0f64, 0.0f64);
    let mut days = vec![0.0; DAYS];
    let mut months = [0.0; 3];
    let mut coins: BTreeMap<&str, f64> = BTreeMap::new();
    for e in &v {
        cum += e.usd;
        peak = peak.max(cum);
        dd = dd.max(peak - cum);
        let d = crate::wickwalk::num::usize_from_f64(day_of(e.row.t_send) - DAY0_READ);
        if let Some(x) = days.get_mut(d) {
            *x += e.usd;
        }
        if let Some(x) = months.get_mut(e.row.month()) {
            *x += e.usd;
        }
        *coins.entry(e.row.coin.as_str()).or_insert(0.0) += e.usd;
    }
    let day_mean = mean(&days);
    let sd = (days
        .iter()
        .map(|x| (x - day_mean) * (x - day_mean))
        .sum::<f64>()
        / f64_from_usize(DAYS - 1))
    .sqrt();
    let best_coin = coins.values().fold(0.0f64, |a, &x| a.max(x));
    let mut ordered: Vec<f64> = v.iter().map(|e| e.usd).collect();
    ordered.sort_by(|a, b| b.total_cmp(a));
    let without_ten: f64 = ordered.iter().skip(10).sum();
    format!(
        "{n}\t{sum:.2}\t{:.2}\t{:.4}\t{:.1}\t{:.3}\t{:.3}\t{worst:.2}\t{:.1}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{without_ten:.2}",
        sum / DEPOSIT * 100.0,
        sum / f64_from_usize(n.max(1)),
        f64_from_usize(wins.len()) / f64_from_usize(n.max(1)) * 100.0,
        mean(&wins),
        mean(&losses),
        dd / DEPOSIT * 100.0,
        day_mean / sd * 365.0_f64.sqrt(),
        months[0],
        months[1],
        months[2],
        sum - best_coin,
    )
}

const METRICS: &str = "n\tsum_usd\tpct_of_500\tusd_a_trade\twins_pct\tavg_win\tavg_loss\tworst\tdrawdown_pct\tsharpe\toct\tnov\tdec\twithout_best_coin\twithout_10_best";

/// $ a trade of the taken less the rest, 2.5 % and 97.5 % over 3-day blocks.
fn band(set: &[Ev], taken: &[bool]) -> (f64, f64, f64) {
    let mut blocks: BTreeMap<u32, [f64; 4]> = BTreeMap::new();
    for (e, &t) in set.iter().zip(taken) {
        let key = crate::wickwalk::num::u32_from_f64((day_of(e.row.t_send) - DAY0_READ) / 3.0);
        let b = blocks.entry(key).or_insert([0.0; 4]);
        let at = usize::from(!t) * 2;
        if let Some(x) = b.get_mut(at) {
            *x += e.usd;
        }
        if let Some(x) = b.get_mut(at + 1) {
            *x += 1.0;
        }
    }
    let blocks: Vec<[f64; 4]> = blocks.into_values().collect();
    let diff = |s: [f64; 4]| s[0] / s[1].max(1.0) - s[2] / s[3].max(1.0);
    let total = |ids: &mut dyn Iterator<Item = usize>| {
        let mut s = [0.0; 4];
        for k in ids {
            if let Some(b) = blocks.get(k) {
                for (x, y) in s.iter_mut().zip(b) {
                    *x += y;
                }
            }
        }
        s
    };
    let mut rng = Rng(SEED_BAND);
    let mut draws: Vec<f64> = (0..BAND_DRAWS)
        .map(|_| {
            diff(total(
                &mut (0..blocks.len()).map(|_| rng.below(blocks.len())),
            ))
        })
        .collect();
    draws.sort_by(f64::total_cmp);
    (
        diff(total(&mut (0..blocks.len()))),
        quantile(&draws, 25),
        quantile(&draws, 975),
    )
}

/// The best third by one feature alone, the cut from the other two months.
fn third_by_one(items: &[Item], k: usize) -> Vec<bool> {
    let value = |x: &Item| x.f.get(k).copied().flatten();
    let cuts: Vec<f64> = (0..3)
        .map(|m| {
            let mut v: Vec<f64> = items
                .iter()
                .filter(|x| x.month != m)
                .filter_map(value)
                .collect();
            best_third_cut(&mut v)
        })
        .collect();
    items
        .iter()
        .map(|x| value(x).is_some_and(|v| v >= cuts.get(x.month).copied().unwrap_or(f64::INFINITY)))
        .collect()
}

struct Side {
    name: &'static str,
    items: Vec<Item>,
}

pub fn run(features: &Path, walk_path: &Path, cell: u32, out: &Path) -> Result<()> {
    let rows = read_table(features)?;
    let (usd, cost) = money(&rows, &walk(walk_path, cell)?)?;
    std::fs::create_dir_all(out)?;
    std::fs::write(out.join("meta-cost.tsv"), cost)?;
    let sides: Vec<(Side, Vec<Ev>)> = [(-1i8, "rise"), (1, "fall")]
        .into_iter()
        .map(|(sd, name)| {
            let set: Vec<Ev> = rows
                .iter()
                .zip(&usd)
                .filter(|(r, _)| r.sd == sd)
                .map(|(row, &usd)| Ev { row, usd })
                .collect();
            let items = set
                .iter()
                .map(|e| Item {
                    month: e.row.month(),
                    bin: e.row.bin(),
                    usd: e.usd,
                    f: e.row.f.to_vec(),
                })
                .collect();
            (Side { name, items }, set)
        })
        .collect();
    println!(
        "seeds: chance {SEED_CHANCE}, planted {SEED_PLANT}, band {SEED_BAND}; shuffles {SHUFFLES}"
    );
    let planted = planted(&sides.iter().map(|x| &x.0).collect::<Vec<_>>());
    print!("{planted}");
    std::fs::write(out.join("meta-planted.tsv"), planted)?;

    let mut reading = format!("side\tset\t{METRICS}\n");
    let mut test =
        String::from("side\tp_chance\tsum_taken\tsum_third_by_f1\tdiff_a_trade\tlo\thi\timputed\n");
    let mut events = String::from("side\tcoin\tt_send_ms\tmonth\tbin\tusd\ttaken\tthird_by_f1\n");
    let mut thirds = String::from("side\tfeature\tthird\tn\tsum_usd\tusd_a_trade\twins_pct\n");
    for (side, set) in &sides {
        let items = &side.items;
        let design = Design::new(items);
        let labels: Vec<f64> = items.iter().map(|x| label(x.usd)).collect();
        let taken = design.take(&labels);
        let by_one = third_by_one(items, 0);
        let pick = |want: &dyn Fn(usize, &Ev) -> bool| -> Vec<&Ev> {
            set.iter()
                .enumerate()
                .filter(|(k, e)| want(*k, e))
                .map(|(_, e)| e)
                .collect()
        };
        let is = |v: &[bool], k: usize| v.get(k).copied().unwrap_or(false);
        let mut steps: Vec<f64> = set.iter().filter_map(|e| e.row.f[STEP]).collect();
        let step = median(&mut steps);
        let sets: [(&str, Vec<&Ev>); 7] = [
            ("all", pick(&|_, _| true)),
            ("taken", pick(&|k, _| is(&taken, k))),
            ("rest", pick(&|k, _| !is(&taken, k))),
            ("third_by_f1", pick(&|k, _| is(&by_one, k))),
            (
                "taken_step_low",
                pick(&|k, e| is(&taken, k) && e.row.f[STEP].is_some_and(|x| x <= step)),
            ),
            (
                "taken_step_high",
                pick(&|k, e| is(&taken, k) && e.row.f[STEP].is_some_and(|x| x > step)),
            ),
            ("rest_of_third_by_f1", pick(&|k, _| !is(&by_one, k))),
        ];
        for (name, s) in &sets {
            let _ = writeln!(reading, "{}\t{name}\t{}", side.name, metrics(s));
        }
        let mut rng = Rng(SEED_CHANCE);
        let p = chance(&design, &usd_of(items), &strata(items), SHUFFLES, &mut rng);
        let (diff, lo, hi) = band(set, &taken);
        let _ = writeln!(
            test,
            "{}\t{p:.4}\t{:.2}\t{:.2}\t{diff:.4}\t{lo:.4}\t{hi:.4}\t{}",
            side.name,
            sum_taken(items, &taken),
            sum_taken(items, &by_one),
            design.imputed
        );
        for (k, e) in set.iter().enumerate() {
            let _ = writeln!(
                events,
                "{}\t{}\t{}\t{}\t{}\t{:.4}\t{}\t{}",
                side.name,
                e.row.coin,
                e.row.t_send,
                e.row.month(),
                e.row.bin(),
                e.usd,
                u8::from(is(&taken, k)),
                u8::from(is(&by_one, k))
            );
        }
        for f in 0..11 {
            let mut known: Vec<&Ev> = set
                .iter()
                .filter(|e| e.row.f.get(f).is_some_and(Option::is_some))
                .collect();
            known.sort_by(|a, b| {
                let v = |e: &Ev| e.row.f.get(f).copied().flatten().unwrap_or(f64::NAN);
                v(a).total_cmp(&v(b))
            });
            let third = known.len().div_ceil(3).max(1);
            for (t, chunk) in known.chunks(third).enumerate() {
                let sum: f64 = chunk.iter().map(|e| e.usd).sum();
                let wins = chunk.iter().filter(|e| e.usd > 0.0).count();
                let n = f64_from_usize(chunk.len());
                let _ = writeln!(
                    thirds,
                    "{}\tf{}\t{}\t{}\t{sum:.2}\t{:.4}\t{:.1}",
                    side.name,
                    f + 1,
                    t + 1,
                    chunk.len(),
                    sum / n,
                    f64_from_usize(wins) / n * 100.0
                );
            }
        }
    }
    print!("{test}{reading}");
    for (name, text) in [
        ("meta-test.tsv", test),
        ("meta-reading.tsv", reading),
        ("meta-events.tsv", events),
        ("meta-thirds.tsv", thirds),
    ] {
        std::fs::write(out.join(name), text)?;
    }
    Ok(())
}

fn usd_of(items: &[Item]) -> Vec<f64> {
    items.iter().map(|x| x.usd).collect()
}

/// How often the chance test fires on a planted difference, each side.
fn planted(sides: &[&Side]) -> String {
    let mut out = String::from("side\tdiff_R\tdraws\tshare_p_below_0.05\tshare_p_below_0.025\n");
    for side in sides {
        let items = &side.items;
        let design = Design::new(items);
        let strata = strata(items);
        for diff in PLANTED {
            let mut rng = Rng(SEED_PLANT);
            let mut ps = Vec::with_capacity(PLANT_DRAWS);
            for _ in 0..PLANT_DRAWS {
                let usd = plant(items, PLANT_BY, diff, &strata, &mut rng);
                ps.push(chance(&design, &usd, &strata, SHUFFLES, &mut rng));
            }
            let share = |x: f64| {
                f64_from_usize(ps.iter().filter(|&&p| p < x).count()) / f64_from_usize(PLANT_DRAWS)
            };
            let _ = writeln!(
                out,
                "{}\t{diff}\t{PLANT_DRAWS}\t{:.3}\t{:.3}",
                side.name,
                share(0.05),
                share(0.025)
            );
        }
    }
    out
}
