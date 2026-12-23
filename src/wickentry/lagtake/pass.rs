//! `lagtake run`: coin by coin over 13 - 30 November, day by day; the files of a day are dropped when the day is done. A coin whose
//! lateness needs a class median (no calm prints) is run again at the end, when the medians of all measured bursts are known.

use super::data::{lag_of, prints, Vendor, BINANCE, BYBIT};
use super::sim::{
    cells, class, median, move_of, refs, run_day, Burst, Day, Fall, Prints, Rec, State, DAY_MS,
    DEC_1, HOUR_MS, MOVE, TAIL_MS,
};
use crate::wickentry::tape::{CoinTape, ROOT};
use anyhow::{ensure, Context, Result};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// 13 November 2026.
const FIRST_DAY: i64 = 20_770;
/// 30 November 2026: the last day this pass may open.
const LAST_DAY: i64 = 20_787;
/// The standing difference reads 10 minutes back: an hour's first 11 minutes need the hour before.
const HEAD_MS: i64 = 660_000;
const LEFT_OUT: &str = "LYNUSDT";

#[derive(clap::Args, Debug)]
pub struct Args {
    /// `bybit \t binance` names of the contracts both exchanges list (crypto only)
    #[arg(long)]
    pub names: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value = ROOT)]
    pub tick_root: PathBuf,
    #[arg(long, default_value_t = 6)]
    pub workers: usize,
    /// only these days of 13 - 30 November (epoch days)
    #[arg(long, value_delimiter = ',')]
    pub days: Vec<i64>,
    /// only these coins (Binance names)
    #[arg(long, value_delimiter = ',')]
    pub only: Vec<String>,
}

/// What one coin gives.
#[derive(Default)]
struct Coin {
    recs: Vec<(i64, Rec, bool)>,
    bursts: Vec<Burst>,
    days: usize,
    no_hour: usize,
    no_standing: usize,
    fallen: usize,
    need_fall: bool,
}

/// The Bybit hours a move at `t` asks for.
fn hours_of(t: i64, out: &mut BTreeSet<i64>) {
    let (h, o) = (t.div_euclid(HOUR_MS), t.rem_euclid(HOUR_MS));
    out.insert(h);
    if o < HEAD_MS {
        out.insert(h - 1);
    }
    if o > HOUR_MS - TAIL_MS && (h + 2) * HOUR_MS <= DEC_1 {
        out.insert(h + 1);
    }
}

/// The smallest step between two prices printed: a fine step is under 0.01 % of the price.
fn step(p: &Prints) -> f64 {
    let mut v = p.p.clone();
    v.sort_by(f64::total_cmp);
    v.windows(2)
        .map(|w| w[1] - w[0])
        .filter(|&d| d > 5e-9)
        .min_by(f64::total_cmp)
        .unwrap_or(f64::NAN)
}

fn coin(
    a: &Args,
    vendor: &Vendor,
    days: &[i64],
    bn_name: &str,
    by_name: &str,
    fall: Option<&Fall>,
) -> Result<Coin> {
    let cfgs = cells();
    let mut states = vec![State::default(); cfgs.len()];
    let mut tape = CoinTape::with_last_day(&a.tick_root, bn_name, LAST_DAY);
    let mut out = Coin::default();
    for &d in days {
        let (from, to) = (d * DAY_MS, (d + 1) * DAY_MS);
        let (lo, hi) = (from - HOUR_MS, (to + HOUR_MS).min(DEC_1));
        let (s, _, sell) = tape.slice_usd_bm(lo, hi, lo);
        let mut bn = Prints::default();
        for ((&t, &p), &sell) in s.t.iter().zip(&s.pe8).zip(&sell) {
            bn.push(t, p as f64 / 1e8, sell, 0.0, f64::NAN);
        }
        let mut hours = BTreeSet::new();
        for (i, r) in refs(&bn).into_iter().enumerate() {
            let t = bn.t[i];
            if t >= from && t < to && r.is_some_and(|r| move_of(&bn, r, i).abs() >= MOVE - 1e-12) {
                hours_of(t, &mut hours);
            }
        }
        if hours.is_empty() {
            states.iter_mut().for_each(State::quiet);
            continue;
        }
        out.days += 1;
        let hours: Vec<i64> = hours.into_iter().collect();
        let by_files = vendor.files(BYBIT, by_name, &hours)?;
        let have: BTreeSet<i64> = hours
            .iter()
            .zip(&by_files)
            .filter_map(|(&h, f)| f.is_some().then_some(h))
            .collect();
        let by = prints(&by_files).with_context(|| format!("{by_name} day {d}"))?;
        drop(by_files);
        // the Binance files only for the receive times; without a Bybit hour there is nothing to time
        let asked: Vec<i64> = if have.is_empty() {
            Vec::new()
        } else {
            hours.clone()
        };
        let vbn = prints(&vendor.files(BINANCE, bn_name, &asked)?)
            .with_context(|| format!("{bn_name} day {d}"))?;
        for i in 0..bn.len() {
            bn.lag[i] = lag_of(&vbn, bn.t[i], bn.p[i], bn.sell[i]);
        }
        let tick = step(&by);
        let day = Day {
            from,
            to,
            bn,
            vbn,
            by,
            have,
        };
        let got = run_day(&cfgs, &mut states, &day, fall);
        out.recs.extend(got.recs.into_iter().map(|r| {
            let fine = tick / r.o.en < 1e-4;
            (d, r, fine)
        }));
        out.bursts.extend(got.bursts);
        out.no_hour += got.no_hour;
        out.no_standing += got.no_standing;
        out.fallen += got.fallen;
        out.need_fall |= got.need_fall;
    }
    Ok(out)
}

/// Run the coins of `list`, `workers` at once; the results in the list's order.
fn many(
    a: &Args,
    vendor: &Vendor,
    days: &[i64],
    list: &[(String, String)],
    fall: Option<&Fall>,
) -> Result<Vec<Coin>> {
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Result<Coin>)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..a.workers.max(1) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some((bn, by)) = list.get(k) else { break };
                let r = coin(a, vendor, days, bn, by, fall);
                let bad = r.is_err();
                if let Ok(mut d) = done.lock() {
                    d.push((k, r));
                    if d.len() % 100 == 0 {
                        println!("coins done {} of {}", d.len(), list.len());
                    }
                }
                if bad {
                    next.store(list.len(), Ordering::Relaxed);
                }
            });
        }
    });
    let mut done = done
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    done.sort_by_key(|x| x.0);
    done.into_iter().map(|x| x.1).collect()
}

/// The medians of the measured lateness of the bursts by class of prints in 24 ms; an empty class takes all.
fn falls(bursts: &[&Burst]) -> Fall {
    let of = |pick: fn(&Burst) -> f64| {
        let all = |k: Option<usize>| {
            median(
                bursts
                    .iter()
                    .filter(|b| k.is_none_or(|k| class(b.p24) == k))
                    .map(|b| pick(b))
                    .filter(|x| x.is_finite())
                    .collect(),
            )
        };
        let any = all(None).unwrap_or(0.0);
        [0, 1, 2].map(|k| all(Some(k)).unwrap_or(any))
    };
    Fall {
        bn: of(|b| b.lat_bn),
        by: of(|b| b.lat_by),
    }
}

fn names(a: &Args) -> Result<Vec<(String, String)>> {
    let text =
        std::fs::read_to_string(&a.names).with_context(|| format!("read {}", a.names.display()))?;
    let mut v: Vec<(String, String)> = text
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(by, bn)| (bn.trim().to_string(), by.trim().to_string()))
        .filter(|(bn, _)| bn.as_str() != LEFT_OUT && (a.only.is_empty() || a.only.contains(bn)))
        .collect();
    v.sort();
    Ok(v)
}

pub const TRADES: &str = "cell\tcoin\tday\tt\tdir\tmove\tgap\tle\ten\tst\tarrive\tkind\tusd\tpx\thow\tcall\tx\tout\tmodel\tfollow\tback\tmfe\tmae\tstale\tsince\tcame\tbn_in\tbn_out\tlat_bn\tlat_by\tused\tp24\tfine";

pub fn run(a: &Args) -> Result<()> {
    let days: Vec<i64> = if a.days.is_empty() {
        (FIRST_DAY..=LAST_DAY).collect()
    } else {
        a.days.clone()
    };
    ensure!(
        days.iter().all(|d| (FIRST_DAY..=LAST_DAY).contains(d)),
        "only 13 - 30 November: December is not opened"
    );
    std::fs::create_dir_all(&a.out)?;
    let list = names(a)?;
    let vendor = Vendor::from_env()?;
    let started = std::time::Instant::now();
    let mut done = many(a, &vendor, &days, &list, None)?;
    let again: Vec<usize> = (0..done.len()).filter(|&i| done[i].need_fall).collect();
    let fall = falls(&done.iter().flat_map(|c| &c.bursts).collect::<Vec<_>>());
    println!(
        "coins run again with the class medians {} (Binance ms {:?}, Bybit ms {:?})",
        again.len(),
        fall.bn,
        fall.by
    );
    let list2: Vec<(String, String)> = again.iter().map(|&i| list[i].clone()).collect();
    for (&i, c) in again
        .iter()
        .zip(many(a, &vendor, &days, &list2, Some(&fall))?)
    {
        done[i] = c;
    }
    let cfgs = cells();
    let mut rows: Vec<(usize, i64, &str, i64, &Rec, bool)> = Vec::new();
    for (c, (name, _)) in done.iter().zip(&list) {
        rows.extend(
            c.recs
                .iter()
                .map(|(d, r, fine)| (r.cell, r.t, name.as_str(), *d, r, *fine)),
        );
    }
    rows.sort_by(|x, y| (x.0, x.1, x.2).cmp(&(y.0, y.1, y.2)));
    let mut out = format!("{TRADES}\n");
    for (cell, t, name, d, r, fine) in rows {
        let how = r.leave.map_or('-', |l| l.how);
        let l = |f: fn(&super::sim::Leave) -> f64| r.leave.as_ref().map_or(f64::NAN, f);
        writeln!(
            out,
            "{}\t{name}\t{d}\t{t}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{how}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            cfgs[cell].name,
            r.dir,
            r.mv,
            r.o.gap,
            r.o.le,
            r.o.en,
            r.st,
            r.o.arrive,
            r.fill.kind.name(),
            r.fill.usd,
            r.fill.px,
            r.leave.map_or(0, |l| l.call),
            r.leave.map_or(0, |l| l.x),
            l(|l| l.px),
            l(|l| l.model),
            l(|l| l.follow),
            l(|l| l.back),
            l(|l| l.mfe),
            l(|l| l.mae),
            u8::from(r.leave.is_some_and(|l| l.stale)),
            r.since,
            u8::from(r.came),
            r.bn_in,
            r.bn_out,
            r.lat_bn,
            r.lat_by,
            r.used,
            r.p24,
            u8::from(fine),
        )?;
    }
    std::fs::write(a.out.join("trades.tsv"), out)?;
    let mut bursts = String::from("coin\tt\tdir\tp24\tlat_bn\tlat_by\n");
    for (c, (name, _)) in done.iter().zip(&list) {
        for b in &c.bursts {
            writeln!(
                bursts,
                "{name}\t{}\t{}\t{}\t{}\t{}",
                b.t, b.dir, b.p24, b.lat_bn, b.lat_by
            )?;
        }
    }
    std::fs::write(a.out.join("bursts.tsv"), bursts)?;
    let sum = |f: fn(&Coin) -> usize| done.iter().map(f).sum::<usize>();
    let n = |x: &std::sync::atomic::AtomicU64| x.load(Ordering::Relaxed);
    let counts = format!(
        "key\tvalue\ncontracts read\t{}\ndays\t{}\ncoin-days with a 2.5 % move\t{}\nbursts without the Bybit hour\t{}\nbursts without a standing difference\t{}\nbursts that took a class median\t{}\ncoins run again\t{}\nBybit hour files asked\t{}\nBybit hours the vendor does not have\t{}\nBinance hour files asked\t{}\nBinance hours the vendor does not have\t{}\nbytes from the vendor\t{}\nseconds\t{}\n",
        list.len(),
        days.len(),
        sum(|c| c.days),
        sum(|c| c.no_hour),
        sum(|c| c.no_standing),
        sum(|c| c.fallen),
        again.len(),
        n(&vendor.bybit.asked),
        n(&vendor.bybit.missing),
        n(&vendor.binance.asked),
        n(&vendor.binance.missing),
        n(&vendor.bybit.bytes) + n(&vendor.binance.bytes),
        started.elapsed().as_secs(),
    );
    std::fs::write(a.out.join("counts.tsv"), &counts)?;
    print!("{counts}");
    Ok(())
}
