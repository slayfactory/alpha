//! `alpha-wickentry book meta features|model` (TK-1125, PS-1498 amended by PS-1499): the second model over the blows. Note: `kb/task/TK-1125/meta-label.md`.
//! Owner: «а че ты концепции лопеса де прадо и прочих ивент дривенов не разбираешь?» · «не только де прадо возьми».
//!
//! `features` reads the fills and the orders of a run and the tick store and writes the feature table and the gate tables; no result column is read.
//! `model` joins the real prices of `book walk`, prints the planted check and then reads the model.

mod ahead;
mod calm;
#[cfg(test)]
mod calm_tests;
mod features;
mod gate;
mod model;
mod reading;
mod step;
#[cfg(test)]
mod tests;

use super::tsv;
use crate::wickentry::tape::{CoinTape, DAY_MS};
use crate::wickwalk::num::{f64_from_i64, i64_from_f64};
use anyhow::{bail, Context, Result};
use clap::Subcommand;
use features::{btc_10s, company, marks, own, Signal, Stored, View};
use gate::Row;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// The last day read: 18 December 2026 (days since 1970). Later days stay closed.
const LAST_DAY: i64 = 20_805;
const BTC: &str = "BTCUSDT";
const LEFT_OUT: &str = "LYNUSDT";

#[derive(Subcommand)]
pub enum MetaCmd {
    /// the feature table of the events and the gate tables; no money is read
    Features {
        /// run directories with `fills.tsv` and `blow-orders.tsv`, one a grid
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        #[arg(long, default_value_t = 421)]
        cell: u32,
        /// `blows.tsv` of the stored blows of all coins (feature 10)
        #[arg(long)]
        blows: PathBuf,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        root: PathBuf,
        /// a directory: `features.tsv`, `gate-*.tsv`
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        /// a second reader's table to count the differences against
        #[arg(long)]
        compare: Option<PathBuf>,
    },
    /// what looks past the send, without money: the overshoot after the bounce beside random turns, a larger blow within 60 s
    Ahead {
        /// `features.tsv` of `book meta features`
        #[arg(long)]
        features: PathBuf,
        /// `blows.tsv` of the stored blows: adds the bar of the turns after smaller blows
        #[arg(long)]
        blows: Option<PathBuf>,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        root: PathBuf,
        /// a directory: `ahead.tsv`, `meta-overshoot.tsv`
        #[arg(long)]
        out: PathBuf,
    },
    /// is the model the price step: the refit with the shuffle also inside the step, the honest order, the plain rule
    Step {
        #[arg(long)]
        features: PathBuf,
        #[arg(long)]
        walk: PathBuf,
        #[arg(long, default_value_t = 421)]
        cell: u32,
        #[arg(long)]
        out: PathBuf,
    },
    /// PS-1509: the fine step and the ten minutes before the blow; without `--walk` the gate and the counts only
    Calm {
        /// run directories with `fills.tsv` and `blow-orders.tsv`, one a grid
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        /// the object of MAIN first, then the cells beside it
        #[arg(long = "cell", num_args = 1.., required = true)]
        cells: Vec<u32>,
        /// `features.tsv` of the pool
        #[arg(long)]
        features: PathBuf,
        /// `blows.tsv` of the stored blows of all coins
        #[arg(long)]
        blows: PathBuf,
        /// the folder with `2026-1*/ticks.tsv`
        #[arg(long)]
        ctx: PathBuf,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        root: PathBuf,
        /// `book walk` of the same fills; without it no money is read
        #[arg(long)]
        walk: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 3)]
        threads: usize,
    },
    /// join the money, print the planted check, then the reading
    Model {
        /// `features.tsv` of `book meta features`
        #[arg(long)]
        features: PathBuf,
        /// `book walk` of the same fills
        #[arg(long)]
        walk: PathBuf,
        /// `ahead.tsv` of `book meta ahead`
        #[arg(long)]
        ahead: PathBuf,
        /// run directories of the rule the site uses today (cell `--site-cell` with its coin list)
        #[arg(long = "site", num_args = 1.., required = true)]
        site: Vec<PathBuf>,
        #[arg(long, default_value_t = 401)]
        site_cell: u32,
        #[arg(long, default_value_t = 421)]
        cell: u32,
        #[arg(long)]
        out: PathBuf,
    },
}

pub fn run(cmd: MetaCmd) -> Result<()> {
    match cmd {
        MetaCmd::Features {
            runs,
            cell,
            blows,
            root,
            out,
            threads,
            compare,
        } => run_features(&runs, cell, &blows, &root, &out, threads).and_then(|rows| {
            if let Some(path) = compare {
                std::fs::write(out.join("gate-compare.tsv"), gate::compare(&rows, &path)?)?;
            }
            Ok(())
        }),
        MetaCmd::Calm {
            runs,
            cells,
            features,
            blows,
            ctx,
            root,
            walk,
            out,
            threads,
        } => {
            let paths = calm::Paths {
                runs,
                features,
                blows,
                ctx,
                root,
                walk,
                out,
            };
            calm::run(&paths, &cells, threads)
        }
        MetaCmd::Ahead {
            features,
            blows,
            root,
            out,
        } => ahead::run(&features, blows.as_deref(), &root, &out),
        MetaCmd::Step {
            features,
            walk,
            cell,
            out,
        } => step::run(&features, &walk, cell, &out),
        MetaCmd::Model {
            features,
            walk,
            ahead,
            site,
            site_cell,
            cell,
            out,
        } => {
            let mut listed = std::collections::BTreeSet::new();
            for run in &site {
                for o in orders(run, site_cell)? {
                    listed.insert((o.coin, o.sd, o.t_blow.div_euclid(1_000)));
                }
            }
            let paths = reading::Paths {
                features,
                walk,
                ahead,
                out,
            };
            reading::run(&paths, cell, &listed)
        }
    }
}

/// One filled order of a run.
struct Order {
    grid: u32,
    coin: String,
    sd: i8,
    t_blow: i64,
    t_send: i64,
    t_fill: i64,
    ext: i64,
    ref_p: i64,
    max1s: f64,
    resent: bool,
    price: i64,
    blow_pct: f64,
}

fn e8(s: &str) -> Result<i64> {
    Ok(i64_from_f64((tsv::parse::<f64>(s)? * 1e8).round()))
}

/// The filled orders of `cell` in one run directory; every fill of `fills.tsv` must have its order.
fn orders(run: &Path, cell: u32) -> Result<Vec<Order>> {
    let want = cell.to_string();
    let mut fills: BTreeMap<(String, i8, i64), u32> = BTreeMap::new();
    let path = run.join("fills.tsv");
    let (head, lines) = tsv::open(&path)?;
    let at = tsv::places(&head, ["cell", "phase", "coin", "sd", "t_in_ms"])?;
    for line in lines {
        let line = line?;
        let [c, phase, coin, sd, t] = tsv::fields(&line, &at)?;
        if c == want && coin != LEFT_OUT {
            let key = (coin.to_string(), tsv::parse(sd)?, tsv::parse(t)?);
            if fills.insert(key, tsv::parse(phase)?).is_some() {
                bail!("two fills of {coin} at {t} in {}", path.display());
            }
        }
    }
    let path = run.join("blow-orders.tsv");
    let (head, lines) = tsv::open(&path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "coin",
            "sd",
            "t_blow_ms",
            "t_bounce_ms",
            "t_gone_ms",
            "gone",
            "ref_price",
            "extreme",
            "max1s_pct",
            "rejected",
            "price",
            "blow_pct",
        ],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [c, coin, sd, blow, send, gone, why, ref_p, ext, max1s, rejected, price, blow_pct] =
            tsv::fields(&line, &at)?;
        if c != want || why != "filled" || coin == LEFT_OUT {
            continue;
        }
        let sd: i8 = tsv::parse(sd)?;
        let t_fill: i64 = tsv::parse(gone)?;
        let Some(grid) = fills.remove(&(coin.to_string(), sd, t_fill)) else {
            continue;
        };
        out.push(Order {
            grid,
            coin: coin.to_string(),
            sd,
            t_blow: tsv::parse(blow)?,
            t_send: tsv::parse(send)?,
            t_fill,
            ext: e8(ext)?,
            ref_p: e8(ref_p)?,
            max1s: tsv::parse(max1s)?,
            resent: tsv::parse::<u32>(rejected)? > 0,
            price: e8(price)?,
            blow_pct: tsv::parse(blow_pct)?,
        });
    }
    if !fills.is_empty() {
        bail!(
            "{}: {} fills without their order",
            path.display(),
            fills.len()
        );
    }
    Ok(out)
}

/// One event: its order, the `(grid, fill ms)` of its lots, whether the grids disagree.
type Event = (Order, Vec<(u32, i64)>, bool);

/// The events: coin, side, second of the blow. The first grid that has one gives its order.
fn events(all: Vec<Order>) -> Vec<Event> {
    let mut map: BTreeMap<(String, i8, i64), Event> = BTreeMap::new();
    for o in all {
        let key = (o.coin.clone(), o.sd, o.t_blow.div_euclid(1_000));
        match map.get_mut(&key) {
            Some((first, fills, differs)) => {
                fills.push((o.grid, o.t_fill));
                *differs |= (first.t_blow, first.t_send, first.ext) != (o.t_blow, o.t_send, o.ext);
            }
            None => {
                let fills = vec![(o.grid, o.t_fill)];
                map.insert(key, (o, fills, false));
            }
        }
    }
    map.into_values().collect()
}

/// The blows of `blows.tsv` of windows up to `window_ms`, ascending in time.
fn stored(path: &Path, window_ms: i64) -> Result<Vec<Stored>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["sym", "sd", "t_blow_ms", "window_ms"])?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [coin, sd, t, window] = tsv::fields(&line, &at)?;
        if tsv::parse::<i64>(window)? > window_ms {
            continue;
        }
        out.push(Stored {
            t: tsv::parse(t)?,
            sd: tsv::parse(sd)?,
            coin: coin.to_string(),
        });
    }
    out.sort_by_key(|x| x.t);
    Ok(out)
}

/// What one event lacks from the tape.
enum Failed {
    Marks,
    Reference,
}

/// Features of one event from the coin's and BTC's tapes.
fn one(
    tape: &mut CoinTape,
    btc: &mut CoinTape,
    root: &Path,
    o: &Order,
    all: &[Stored],
) -> Result<([Option<f64>; 11], i64, bool), Failed> {
    // 25 h before the blow up to the send: nothing later is loaded past the millisecond of the send
    let (slice, v, maker) =
        tape.slice_usd_bm(o.t_blow - DAY_MS - 3_600_000, o.t_send + 1, o.t_blow);
    let w = View {
        t: &slice.t,
        p: &slice.pe8,
        v: &v,
        maker: &maker,
    };
    let sig = Signal {
        sd: o.sd,
        t_blow: o.t_blow,
        t_send: o.t_send,
        ext: o.ext,
    };
    let m = marks(w, sig).ok_or(Failed::Marks)?;
    if w.p.get(m.jr) != Some(&o.ref_p) {
        return Err(Failed::Reference);
    }
    let back =
        w.t.get(m.jr)
            .map_or(0, |&t| (t - DAY_MS).div_euclid(DAY_MS));
    let date = crate::breakout::xgrid::xcols::date_of_day(back);
    let day_before = root
        .join(&o.coin)
        .join(format!("{}-{date}.tk", o.coin))
        .exists();
    let mut f = own(w, sig, m, day_before);
    let b = btc.slice(o.t_send - 120_000, o.t_send, o.t_send - 10_000);
    f[7] =
        b.ok.then(|| btc_10s(&b.t, &b.pe8, o.sd, o.t_send))
            .flatten();
    f[9] = Some(company(all, &o.coin, o.sd, o.t_send));
    let ms_ext = w.t.get(m.ke).map_or(0, |&t| (o.t_send - t).max(0));
    Ok((f, ms_ext, m.no_bounce))
}

fn run_features(
    runs: &[PathBuf],
    cell: u32,
    blows: &Path,
    root: &Path,
    out: &Path,
    threads: usize,
) -> Result<Vec<Row>> {
    let mut all = Vec::new();
    for run in runs {
        all.extend(orders(run, cell)?);
    }
    let lots = all.len();
    let events = events(all);
    let stored = stored(blows, i64::MAX)?;
    // one job a coin: its events ascend in time, so each day of the store is read once
    let mut jobs: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (k, e) in events.iter().enumerate() {
        jobs.entry(e.0.coin.as_str()).or_default().push(k);
    }
    for job in jobs.values_mut() {
        job.sort_by_key(|&k| events.get(k).map_or(0, |e| e.0.t_blow));
    }
    let jobs: Vec<(&str, Vec<usize>)> = jobs.into_iter().collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Row)>> = Mutex::new(Vec::new());
    let failed = [AtomicUsize::new(0), AtomicUsize::new(0)];
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| {
                let mut btc = CoinTape::with_last_day(root, BTC, LAST_DAY);
                while let Some((coin, job)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let mut tape = CoinTape::with_last_day(root, coin, LAST_DAY);
                    let mut rows = Vec::new();
                    for &k in job {
                        let Some((o, fills, differs)) = events.get(k) else {
                            continue;
                        };
                        match one(&mut tape, &mut btc, root, o, &stored) {
                            Ok((f, ms_ext, no_bounce)) => rows.push((
                                k,
                                Row {
                                    coin: o.coin.clone(),
                                    sd: o.sd,
                                    t_blow: o.t_blow,
                                    t_send: o.t_send,
                                    fills: fills.clone(),
                                    f,
                                    max1s: o.max1s,
                                    resend: o.resent,
                                    ms_ext,
                                    no_bounce,
                                    ext: o.ext,
                                    differs: *differs,
                                },
                            )),
                            Err(why) => {
                                let slot = usize::from(matches!(why, Failed::Reference));
                                if let Some(n) = failed.get(slot) {
                                    n.fetch_add(1, Ordering::Relaxed);
                                }
                                eprintln!("no features: {coin} {} sd {}", o.t_blow, o.sd);
                            }
                        }
                    }
                    if let Ok(mut all) = done.lock() {
                        all.extend(rows);
                    }
                }
            });
        }
    });
    let mut rows = done.into_inner().ok().context("a worker failed")?;
    rows.sort_by_key(|x| x.0);
    let rows: Vec<Row> = rows.into_iter().map(|x| x.1).collect();
    std::fs::create_dir_all(out)?;
    std::fs::write(out.join("features.tsv"), table(&rows))?;
    for (name, text) in gate::tables(&rows, &stored) {
        std::fs::write(out.join(name), text)?;
    }
    println!(
        "lots {lots} events {} rows {} without marks {} reference differs {}",
        events.len(),
        rows.len(),
        failed[0].load(Ordering::Relaxed),
        failed[1].load(Ordering::Relaxed)
    );
    Ok(rows)
}

/// The columns of `features.tsv`.
const HEAD: &str = "coin\tsd\tt_blow_ms\tt_send_ms\tfills\tf1\tf2\tf3\tf4\tf5\tf6\tf7\tf8\tf9\tf10\tf11\tmax1s_pct\tresend\tgrids_differ\tms_ext_send\tno_bounce\text_e8";

fn table(rows: &[Row]) -> String {
    let mut out = format!("{HEAD}\n");
    for r in rows {
        let fills: Vec<String> = r.fills.iter().map(|(g, t)| format!("{g}:{t}")).collect();
        let _ = write!(
            out,
            "{}\t{}\t{}\t{}\t{}",
            r.coin,
            r.sd,
            r.t_blow,
            r.t_send,
            fills.join(",")
        );
        for f in r.f {
            match f {
                Some(x) => {
                    let _ = write!(out, "\t{x}");
                }
                None => out.push_str("\tNA"),
            }
        }
        let _ = writeln!(
            out,
            "\t{}\t{}\t{}\t{}\t{}\t{}",
            r.max1s,
            u8::from(r.resend),
            u8::from(r.differs),
            r.ms_ext,
            u8::from(r.no_bounce),
            r.ext
        );
    }
    out
}

/// `features.tsv` back into rows.
fn read_table(path: &Path) -> Result<Vec<Row>> {
    let (head, lines) = tsv::open(path)?;
    if head.join("\t") != HEAD {
        bail!("{} is not a feature table", path.display());
    }
    let at: [usize; 22] = std::array::from_fn(|k| k);
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let c = tsv::fields(&line, &at)?;
        let mut f = [None; 11];
        for (slot, s) in f.iter_mut().zip(c.iter().skip(5)) {
            *slot = (*s != "NA").then(|| tsv::parse(s)).transpose()?;
        }
        let fills = c[4]
            .split(',')
            .map(|x| {
                let (g, t) = x
                    .split_once(':')
                    .with_context(|| format!("bad fill «{x}»"))?;
                Ok((tsv::parse(g)?, tsv::parse(t)?))
            })
            .collect::<Result<Vec<_>>>()?;
        out.push(Row {
            coin: c[0].to_string(),
            sd: tsv::parse(c[1])?,
            t_blow: tsv::parse(c[2])?,
            t_send: tsv::parse(c[3])?,
            fills,
            f,
            max1s: tsv::parse(c[16])?,
            resend: c[17] == "1",
            differs: c[18] == "1",
            ms_ext: tsv::parse(c[19])?,
            no_bounce: c[20] == "1",
            ext: tsv::parse(c[21])?,
        });
    }
    Ok(out)
}

/// Days of the store's clock as a number for the blocks.
fn day_of(t: i64) -> f64 {
    f64_from_i64(t.div_euclid(DAY_MS))
}
