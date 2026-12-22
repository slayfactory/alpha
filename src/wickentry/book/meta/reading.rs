//! `book meta model`: the real $ joined to the events, the planted check first, then the reading of PS-1498 amended by PS-1501, each side apart.

use super::gate::{median, Row};
use super::model::{best_third_cut, chance, label, plant, strata, sum_taken, Design, Item};
use super::{day_of, read_table};
use crate::wickentry::book::read::quantile;
use crate::wickentry::book::tsv;
use crate::wickentry::retune::natr::Rng;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, u32_from_f64, usize_from_f64};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const SHUFFLES: usize = 1_000;
const PLANT_DRAWS: usize = 200;
const PLANTED: [f64; 3] = [0.5, 0.6, 0.75];
const BAND_DRAWS: usize = 4_000;
const SEED_CHANCE: u64 = 1125;
const SEED_PLANT: u64 = 4925;
const SEED_BAND: u64 = 3211;
/// The feature the planted difference and the price step stand on (by number - 1).
const PLANT_BY: usize = 4;
const STEP: usize = 3;
/// The grids of the pool: an event counts by the share of them that have it.
const GRIDS: f64 = 4.0;
const DEPOSIT: f64 = 500.0;
/// 1 Oct - 18 Dec 2026.
const DAYS: usize = 79;
const DAY0_READ: f64 = 20_727.0;

/// The files of one reading.
pub struct Paths {
    pub features: PathBuf,
    pub walk: PathBuf,
    pub ahead: PathBuf,
    pub out: PathBuf,
}

pub(super) struct Money {
    usd: f64,
    net: f64,
    held_s: f64,
    walked: bool,
}

/// `(phase, coin, side, fill ms)` of one fill.
type FillKey = (u32, String, i8, i64);
pub(super) type Walked = BTreeMap<FillKey, Vec<Money>>;
/// `(coin, side, second of the blow)`.
type EventKey = (String, i8, i64);

fn key(r: &Row) -> EventKey {
    (r.coin.clone(), r.sd, r.t_blow.div_euclid(1_000))
}

/// The lots' prices of one cell.
pub(super) fn walk(path: &Path, cell: u32) -> Result<Walked> {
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
            "t_out_ms",
            "status",
            "net_usd",
            "real_net_usd",
        ],
    )?;
    let mut out = Walked::new();
    for line in lines {
        let line = line?;
        let [c, phase, coin, sd, t, t_out, status, net, real] = tsv::fields(&line, &at)?;
        if c != want {
            continue;
        }
        let walked = status == "walked";
        let net: f64 = tsv::parse(net)?;
        let t: i64 = tsv::parse(t)?;
        out.entry((tsv::parse(phase)?, coin.to_string(), tsv::parse(sd)?, t))
            .or_default()
            .push(Money {
                usd: if walked { tsv::parse(real)? } else { net },
                net,
                held_s: f64_from_i64(tsv::parse::<i64>(t_out)? - t) / 1e3,
                walked,
            });
    }
    Ok(out)
}

fn lots<'a>(r: &'a Row, walked: &'a Walked) -> impl Iterator<Item = &'a Money> {
    r.fills
        .iter()
        .filter_map(|&(g, t)| walked.get(&(g, r.coin.clone(), r.sd, t)))
        .flatten()
}

/// The $ of every event: the sum over its grids / 4 (the mean over the grids that have it times their number / 4); an unknown exit is the model price less the mean cost of the walked lots of its size bin.
pub(super) fn money(rows: &[Row], walked: &Walked) -> Result<(Vec<f64>, String)> {
    let mut sum = [0.0; 3];
    let mut n = [0usize; 3];
    let mut unknown = [0usize; 3];
    for r in rows {
        for &(g, t) in &r.fills {
            walked
                .get(&(g, r.coin.clone(), r.sd, t))
                .with_context(|| format!("no walk line: grid {g} {} {t}", r.coin))?;
        }
        for x in lots(r, walked) {
            if x.walked {
                if let (Some(s), Some(k)) = (sum.get_mut(r.bin()), n.get_mut(r.bin())) {
                    *s += x.net - x.usd;
                    *k += 1;
                }
            } else if let Some(k) = unknown.get_mut(r.bin()) {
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
            lots(r, walked)
                .map(|x| {
                    if x.walked {
                        x.usd
                    } else {
                        x.usd - cost(r.bin())
                    }
                })
                .sum::<f64>()
                / GRIDS
        })
        .collect();
    Ok((usd, report))
}

/// The label of the larger blow, by event.
fn ahead(path: &Path) -> Result<BTreeMap<EventKey, bool>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["coin", "sd", "t_blow_ms", "larger_60s"])?;
    let mut out = BTreeMap::new();
    for line in lines {
        let line = line?;
        let [coin, sd, t, larger] = tsv::fields(&line, &at)?;
        let t: i64 = tsv::parse(t)?;
        out.insert(
            (coin.to_string(), tsv::parse(sd)?, t.div_euclid(1_000)),
            larger == "1",
        );
    }
    Ok(out)
}

#[derive(Clone, Copy)]
pub(super) struct Ev<'a> {
    pub row: &'a Row,
    pub usd: f64,
    held_s: f64,
    larger: bool,
    /// the rule the site uses today filled it too
    listed: bool,
}

impl<'a> Ev<'a> {
    /// An event with its $ only.
    pub fn plain(row: &'a Row, usd: f64) -> Ev<'a> {
        Ev {
            row,
            usd,
            held_s: 0.0,
            larger: false,
            listed: false,
        }
    }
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
        if let Some(x) = days.get_mut(usize_from_f64(day_of(e.row.t_send) - DAY0_READ)) {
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

/// $ a trade of the taken less the rest, with 2.5 % and 97.5 % over draws of the blocks `block` gives.
pub(super) fn band(set: &[Ev], taken: &[bool], block: impl Fn(&Ev) -> String) -> (f64, f64, f64) {
    let mut blocks: BTreeMap<String, [f64; 4]> = BTreeMap::new();
    for (e, &t) in set.iter().zip(taken) {
        let b = blocks.entry(block(e)).or_insert([0.0; 4]);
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

fn by_coin(e: &Ev) -> String {
    e.row.coin.clone()
}

pub(super) fn by_three_days(e: &Ev) -> String {
    u32_from_f64((day_of(e.row.t_send) - DAY0_READ) / 3.0).to_string()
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

struct Side<'a> {
    name: &'static str,
    set: Vec<Ev<'a>>,
    items: Vec<Item>,
}

fn is(v: &[bool], k: usize) -> bool {
    v.get(k).copied().unwrap_or(false)
}

fn usd_of(items: &[Item]) -> Vec<f64> {
    items.iter().map(|x| x.usd).collect()
}

/// How often the chance test and the whole of «Candidate» fire on a planted difference.
fn planted(sides: &[Side]) -> String {
    let mut out = String::from(
        "side\tdiff_R\tdraws\tshare_p_below_0.05\tshare_p_below_0.025\tshare_all_of_candidate\n",
    );
    for side in sides {
        let items = &side.items;
        let design = Design::new(items);
        let strata = strata(items);
        let by_one = third_by_one(items, 0);
        for diff in PLANTED {
            let mut rng = Rng(SEED_PLANT);
            let (mut wide, mut narrow, mut all) = (0usize, 0usize, 0usize);
            for _ in 0..PLANT_DRAWS {
                let usd = plant(items, PLANT_BY, diff, &strata, &mut rng);
                let p = chance(&design, &usd, &strata, SHUFFLES, &mut rng);
                wide += usize::from(p < 0.05);
                if p >= 0.025 {
                    continue;
                }
                narrow += 1;
                let labels: Vec<f64> = usd.iter().map(|&x| label(x)).collect();
                let taken = design.take(&labels);
                let sum = |mask: &[bool]| {
                    usd.iter()
                        .zip(mask)
                        .filter_map(|(u, &t)| t.then_some(*u))
                        .sum::<f64>()
                };
                if sum(&taken) <= sum(&by_one) {
                    continue;
                }
                let drawn: Vec<Ev> = side
                    .set
                    .iter()
                    .zip(&usd)
                    .map(|(e, &usd)| Ev { usd, ..*e })
                    .collect();
                all += usize::from(band(&drawn, &taken, by_coin).1 > 0.0);
            }
            let share = |n: usize| f64_from_usize(n) / f64_from_usize(PLANT_DRAWS);
            let _ = writeln!(
                out,
                "{}\t{diff}\t{PLANT_DRAWS}\t{:.3}\t{:.3}\t{:.3}",
                side.name,
                share(wide),
                share(narrow),
                share(all)
            );
        }
    }
    out
}

/// What the rule needs of one side.
struct Tested {
    name: &'static str,
    p: f64,
    taken: f64,
    third: f64,
    lo: f64,
}

/// The rule of PS-1498 / PS-1501 with Holm over the two sides.
fn verdict(tests: &[Tested]) -> String {
    let mut order: Vec<&Tested> = tests.iter().collect();
    order.sort_by(|a, b| a.p.total_cmp(&b.p));
    let mut out = String::from(
        "side\tp_chance\tholm_pass\tsum_above_third_by_f1\tcoin_band_above_0\tverdict\n",
    );
    let mut open = true;
    for (k, t) in order.iter().enumerate() {
        open &= t.p < 0.05 / f64_from_usize(order.len() - k);
        let (above, off) = (t.taken > t.third, t.lo > 0.0);
        let word = match (open, above && off) {
            (true, true) => "Candidate",
            (true, false) => "Leans",
            _ => "Not seen",
        };
        let _ = writeln!(
            out,
            "{}\t{:.4}\t{open}\t{above}\t{off}\t{word}",
            t.name, t.p
        );
    }
    out
}

/// «Short spike or slow blow»: the print of the extreme to the send up to 4 ms against longer; no word in the rule.
fn spike(sides: &[Side]) -> String {
    let mut out = String::from("side\tmonth\tkind\tn\tsum_usd\tusd_a_trade\twins_pct\tavg_win\tavg_loss\theld_median_s\theld_mean_s\tdiff_a_trade\ttwo_point_eight_se\n");
    for side in sides {
        for (month, keep) in [
            ("all", None),
            ("2026-10", Some(0)),
            ("2026-11", Some(1)),
            ("2026-12", Some(2)),
        ] {
            let pick = |spike: bool| -> Vec<&Ev> {
                side.set
                    .iter()
                    .filter(|e| {
                        keep.is_none_or(|m| e.row.month() == m) && (e.row.ms_ext <= 4) == spike
                    })
                    .collect()
            };
            let stats = |v: &[&Ev]| {
                let n = f64_from_usize(v.len().max(1));
                let mean = v.iter().map(|e| e.usd).sum::<f64>() / n;
                let var = v
                    .iter()
                    .map(|e| (e.usd - mean) * (e.usd - mean))
                    .sum::<f64>()
                    / f64_from_usize(v.len().saturating_sub(1).max(1));
                (mean, var / n)
            };
            let (a, b) = (pick(true), pick(false));
            let (sa, sb) = (stats(&a), stats(&b));
            for (kind, v) in [("short_spike_0-4ms", &a), ("slow_blow", &b)] {
                let n = f64_from_usize(v.len().max(1));
                let sum: f64 = v.iter().map(|e| e.usd).sum();
                let mean = |x: Vec<f64>| x.iter().sum::<f64>() / f64_from_usize(x.len().max(1));
                let wins: Vec<f64> = v.iter().map(|e| e.usd).filter(|&x| x > 0.0).collect();
                let won = f64_from_usize(wins.len()) / n * 100.0;
                let losses: Vec<f64> = v.iter().map(|e| e.usd).filter(|&x| x <= 0.0).collect();
                let mut held: Vec<f64> = v.iter().map(|e| e.held_s).collect();
                let held_mean = held.iter().sum::<f64>() / n;
                let _ = writeln!(
                    out,
                    "{}\t{month}\t{kind}\t{}\t{sum:.2}\t{:.4}\t{won:.1}\t{:.3}\t{:.3}\t{:.2}\t{held_mean:.2}\t{:.4}\t{:.4}",
                    side.name,
                    v.len(),
                    sum / n,
                    mean(wins),
                    mean(losses),
                    median(&mut held),
                    sa.0 - sb.0,
                    2.8 * (sa.1 + sb.1).sqrt()
                );
            }
        }
    }
    out
}

/// The rows of the reading of one side.
fn rows_of(side: &Side, taken: &[bool], by_one: &[bool]) -> String {
    let honest = Design::honest(&side.items);
    let labels: Vec<f64> = side.items.iter().map(|x| label(x.usd)).collect();
    let forward = honest.take(&labels);
    let pick = |want: &dyn Fn(usize, &Ev) -> bool| -> Vec<&Ev> {
        side.set
            .iter()
            .enumerate()
            .filter(|(k, e)| want(*k, e))
            .map(|(_, e)| e)
            .collect()
    };
    let mut steps: Vec<f64> = side.set.iter().filter_map(|e| e.row.f[STEP]).collect();
    let step = median(&mut steps);
    let site = |k: usize, e: &Ev| {
        e.listed
            && side
                .items
                .get(k)
                .and_then(|x| x.f.first().copied().flatten())
                .is_some_and(|x| x >= 5.0)
    };
    // the best third by size among the site's own events, the cut from the other two months
    let own: Vec<Item> = side
        .items
        .iter()
        .enumerate()
        .zip(&side.set)
        .map(|((k, x), e)| Item {
            f: if site(k, e) { x.f.clone() } else { vec![None] },
            ..x.clone()
        })
        .collect();
    let site_third = third_by_one(&own, 0);
    let sets: Vec<(&str, Vec<&Ev>)> = vec![
        ("all", pick(&|_, _| true)),
        ("taken", pick(&|k, _| is(taken, k))),
        ("rest", pick(&|k, _| !is(taken, k))),
        ("third_by_f1", pick(&|k, _| is(by_one, k))),
        ("rest_of_third_by_f1", pick(&|k, _| !is(by_one, k))),
        ("site_rule", pick(&site)),
        ("site_rule_third_by_f1", pick(&|k, _| is(&site_third, k))),
        (
            "honest_taken_nov_dec",
            pick(&|k, e| is(&forward, k) && e.row.month() > 0),
        ),
        (
            "honest_rest_nov_dec",
            pick(&|k, e| !is(&forward, k) && e.row.month() > 0),
        ),
        (
            "taken_step_low",
            pick(&|k, e| is(taken, k) && e.row.f[STEP].is_some_and(|x| x <= step)),
        ),
        (
            "taken_step_high",
            pick(&|k, e| is(taken, k) && e.row.f[STEP].is_some_and(|x| x > step)),
        ),
        ("taken_larger_60s", pick(&|k, e| is(taken, k) && e.larger)),
        ("taken_no_larger", pick(&|k, e| is(taken, k) && !e.larger)),
        ("all_larger_60s", pick(&|_, e| e.larger)),
        ("all_no_larger", pick(&|_, e| !e.larger)),
    ];
    let mut out = String::new();
    for (name, s) in &sets {
        let _ = writeln!(out, "{}\t{name}\t{}", side.name, metrics(s));
    }
    out
}

/// Each feature alone in thirds of all the events of the side.
fn thirds(side: &Side) -> String {
    let mut out = String::new();
    for f in 0..11 {
        let value = |e: &Ev| e.row.f.get(f).copied().flatten();
        let mut known: Vec<&Ev> = side.set.iter().filter(|e| value(e).is_some()).collect();
        known.sort_by(|a, b| {
            value(a)
                .unwrap_or(f64::NAN)
                .total_cmp(&value(b).unwrap_or(f64::NAN))
        });
        for (t, chunk) in known.chunks(known.len().div_ceil(3).max(1)).enumerate() {
            let sum: f64 = chunk.iter().map(|e| e.usd).sum();
            let wins = chunk.iter().filter(|e| e.usd > 0.0).count();
            let n = f64_from_usize(chunk.len());
            let _ = writeln!(
                out,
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
    out
}

pub fn run(paths: &Paths, cell: u32, listed: &BTreeSet<EventKey>) -> Result<()> {
    let rows = read_table(&paths.features)?;
    let walked = walk(&paths.walk, cell)?;
    let (usd, cost) = money(&rows, &walked)?;
    let larger = ahead(&paths.ahead)?;
    let out = &paths.out;
    std::fs::create_dir_all(out)?;
    std::fs::write(out.join("meta-cost.tsv"), cost)?;
    let sides = [(-1i8, "rise"), (1, "fall")]
        .into_iter()
        .map(|(sd, name)| {
            let set = rows
                .iter()
                .zip(&usd)
                .filter(|(r, _)| r.sd == sd)
                .map(|(row, &usd)| {
                    let n = lots(row, &walked).count().max(1);
                    Ok(Ev {
                        row,
                        usd,
                        held_s: lots(row, &walked).map(|x| x.held_s).sum::<f64>()
                            / f64_from_usize(n),
                        larger: *larger.get(&key(row)).with_context(|| {
                            format!("no ahead line: {} {}", row.coin, row.t_blow)
                        })?,
                        listed: listed.contains(&key(row)),
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            let items = set
                .iter()
                .map(|e| Item {
                    month: e.row.month(),
                    bin: e.row.bin(),
                    usd: e.usd,
                    f: e.row.f.to_vec(),
                })
                .collect();
            Ok(Side { name, set, items })
        })
        .collect::<Result<Vec<_>>>()?;
    println!(
        "seeds: chance {SEED_CHANCE}, planted {SEED_PLANT}, band {SEED_BAND}; shuffles {SHUFFLES}"
    );
    let planted = planted(&sides);
    print!("{planted}");
    std::fs::write(out.join("meta-planted.tsv"), planted)?;

    let mut reading = format!("side\tset\t{METRICS}\n");
    let mut test = String::from("side\tp_chance\tsum_taken\tsum_third_by_f1\tdiff_a_trade\tcoins_lo\tcoins_hi\tdays_lo\tdays_hi\timputed\n");
    let mut events =
        String::from("side\tcoin\tt_send_ms\tmonth\tbin\tusd\ttaken\tthird_by_f1\tlisted\n");
    let mut alone = String::from("side\tfeature\tthird\tn\tsum_usd\tusd_a_trade\twins_pct\n");
    let mut tests = Vec::new();
    for side in &sides {
        let items = &side.items;
        let design = Design::new(items);
        let labels: Vec<f64> = items.iter().map(|x| label(x.usd)).collect();
        let taken = design.take(&labels);
        let by_one = third_by_one(items, 0);
        reading.push_str(&rows_of(side, &taken, &by_one));
        let mut rng = Rng(SEED_CHANCE);
        let p = chance(&design, &usd_of(items), &strata(items), SHUFFLES, &mut rng);
        let (diff, lo, hi) = band(&side.set, &taken, by_coin);
        let (_, days_lo, days_hi) = band(&side.set, &taken, by_three_days);
        let sums = (sum_taken(items, &taken), sum_taken(items, &by_one));
        let _ = writeln!(
            test,
            "{}\t{p:.4}\t{:.2}\t{:.2}\t{diff:.4}\t{lo:.4}\t{hi:.4}\t{days_lo:.4}\t{days_hi:.4}\t{}",
            side.name, sums.0, sums.1, design.imputed
        );
        tests.push(Tested {
            name: side.name,
            p,
            taken: sums.0,
            third: sums.1,
            lo,
        });
        for (k, e) in side.set.iter().enumerate() {
            let _ = writeln!(
                events,
                "{}\t{}\t{}\t{}\t{}\t{:.4}\t{}\t{}\t{}",
                side.name,
                e.row.coin,
                e.row.t_send,
                e.row.month(),
                e.row.bin(),
                e.usd,
                u8::from(is(&taken, k)),
                u8::from(is(&by_one, k)),
                u8::from(e.listed)
            );
        }
        alone.push_str(&thirds(side));
    }
    let verdict = verdict(&tests);
    let spike = spike(&sides);
    print!("{test}{verdict}{reading}");
    for (name, text) in [
        ("meta-test.tsv", test),
        ("meta-verdict.tsv", verdict),
        ("meta-reading.tsv", reading),
        ("meta-events.tsv", events),
        ("meta-thirds.tsv", alone),
        ("meta-spike.tsv", spike),
    ] {
        std::fs::write(out.join(name), text)?;
    }
    Ok(())
}
