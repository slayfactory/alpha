//! The gate before the counts (PS-1516 point 4): the vendor's hours of one coin-day against Bybit's public day file we hold, `RPI` rows left IN. Rows, joined prints, first, last, high, low, size, the order
//! inside a millisecond, the blows and their extremes; the hours with blows and one calm hour printed apart, every difference named. The public site is not asked.

use super::reader::{day_trades, parse_day, vendor_prints, vendor_rows, Prints, Row as Fill};
use super::scan::{LevelRow, LevelScan, LEVEL};
use super::vendor::Vendor;
use crate::breakout::store::{SrcMeta, StoreOpts, TickStore};
use crate::breakout::xgrid::xcols::read_day_file;
use crate::wickentry::book::hour::{trades, TradeRow};
use crate::wickentry::book::HOUR_MS;
use crate::wickwalk::month::Month;
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::DAY_MS;
use anyhow::{anyhow, Context, Result};
use flate2::read::MultiGzDecoder;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::BufReader;
use std::path::PathBuf;

#[derive(clap::Args, Debug)]
pub struct GateArgs {
    #[arg(long)]
    pub sym: String,
    /// `YYYY-MM-DD`
    #[arg(long)]
    pub day: String,
    /// the held public file of that day (`<SYM><day>.csv.gz`)
    #[arg(long)]
    pub public: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
}

/// A fill as both sources hold it: time, taker sold, price x 1e8, size x 1e8.
type Key = (i64, bool, i64, u128);

fn size_e8(mant: u64, dec: u8) -> u128 {
    8u32.checked_sub(u32::from(dec))
        .map_or(u128::from(mant), |up| u128::from(mant) * 10u128.pow(up))
}

fn public_keys(rows: &[Fill]) -> Vec<Key> {
    rows.iter()
        .map(|r| (r.t, r.sell, r.px, size_e8(r.mant, r.dec)))
        .collect()
}

fn vendor_keys(rows: &[TradeRow]) -> Vec<Key> {
    rows.iter()
        .map(|r| (r.t, r.sell, r.px, size_e8(r.qty, r.dec)))
        .collect()
}

/// What one stretch of fills adds up to.
fn line(k: &[Key], p: &Prints) -> String {
    let px = k.iter().map(|x| x.2);
    format!(
        "rows {} prints {} first {} last {} high {} low {} size_e8 {}",
        k.len(),
        p.t.len(),
        k.first().map_or(0, |x| x.2),
        k.last().map_or(0, |x| x.2),
        px.clone().max().unwrap_or(0),
        px.min().unwrap_or(0),
        k.iter().map(|x| x.3).sum::<u128>()
    )
}

/// The cause of a difference between two sequences of fills.
#[must_use]
pub fn causes(public: &[Key], vendor: &[Key]) -> String {
    if public == vendor {
        return "equal, the order inside every ms too".into();
    }
    let mut left: BTreeMap<Key, i64> = BTreeMap::new();
    for &k in public {
        *left.entry(k).or_default() += 1;
    }
    for &k in vendor {
        *left.entry(k).or_default() -= 1;
    }
    let only = |sign: i64| -> Vec<Key> {
        left.iter()
            .filter(|(_, &n)| n * sign > 0)
            .flat_map(|(&k, &n)| {
                std::iter::repeat_n(k, usize::try_from(n.unsigned_abs()).unwrap_or(0))
            })
            .collect()
    };
    let (mut p, v) = (only(1), only(-1));
    if p.is_empty() && v.is_empty() {
        return "the same fills, another order inside a ms".into();
    }
    // the same fill a millisecond apart
    let mut shifted = 0usize;
    for &(t, sell, px, size) in &v {
        let near = p
            .iter()
            .position(|x| (x.1, x.2, x.3) == (sell, px, size) && (x.0 - t).abs() == 1);
        if let Some(i) = near {
            p.swap_remove(i);
            shifted += 1;
        }
    }
    format!(
        "trade time a ms apart {shifted}; only in the public file {} (a hole in the recording), only at the vendor {}",
        p.len(),
        v.len() - shifted
    )
}

fn blows(p: &Prints) -> Vec<(LevelRow, f64)> {
    let prices: Vec<f64> = p.px.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
    let mut scan = LevelScan::new(LEVEL);
    let mut out = Vec::new();
    scan.day(&p.t, &prices, i64::MAX / 2, 0, &mut out);
    out.into_iter()
        .map(|r| {
            // the most adverse price of the minute from the blow on
            let from = p.t.partition_point(|&t| t < r.t);
            let extreme =
                p.t.iter()
                    .zip(&prices)
                    .skip(from)
                    .take_while(|(&t, _)| t <= r.t + 60_000)
                    .map(|(_, &x)| x)
                    .fold(r.price, |a, x| if r.sd > 0 { a.min(x) } else { a.max(x) });
            (r, extreme)
        })
        .collect()
}

/// `alpha-wickentry bybit gate`.
#[allow(clippy::float_cmp)]
pub fn run(a: &GateArgs) -> Result<()> {
    fs::create_dir_all(&a.out)?;
    let d = Month::parse(&format!("{}:{}", a.day, a.day))?
        .ms0
        .div_euclid(DAY_MS);
    let gz = fs::read(&a.public).with_context(|| format!("read {}", a.public.display()))?;
    let public = parse_day(BufReader::new(MultiGzDecoder::new(gz.as_slice())), d)?;
    let vendor = Vendor::from_env(None)?;
    let hours: Vec<i64> = (d * 24..=(d + 1) * 24).collect();
    let mut rows: Vec<TradeRow> = Vec::new();
    let mut absent = 0usize;
    for (_, body) in vendor.files(&a.sym, &hours)? {
        match body {
            Some(body) => rows.extend(trades(&body)?),
            None => absent += 1,
        }
    }
    rows.retain(|r| r.t >= d * DAY_MS && r.t < (d + 1) * DAY_MS);
    let (rows, twice) = vendor_rows(rows);
    let prints = vendor_prints(&rows)?;
    let (pk, vk) = (public_keys(&public.raw), vendor_keys(&rows));
    let rpi_size: u128 = public
        .raw
        .iter()
        .filter(|r| r.rpi)
        .map(|r| size_e8(r.mant, r.dec))
        .sum();
    let all_size: u128 = pk.iter().map(|x| x.3).sum();
    println!(
        "== {} {}: vendor files absent {absent}, rows given twice {twice}, RPI share of the public size {} %",
        a.sym,
        a.day,
        rpi_size * 100 / all_size.max(1)
    );
    println!("day public  {}", line(&pk, &public.with_rpi));
    println!("day vendor  {}", line(&vk, &prints));
    println!("day: {}", causes(&pk, &vk));
    let (bp, bv) = (blows(&public.with_rpi), blows(&prints));
    let same = bp.len() == bv.len()
        && bp
            .iter()
            .zip(&bv)
            .all(|(x, y)| (x.0.t, x.0.sd, x.0.price) == (y.0.t, y.0.sd, y.0.price));
    let extremes = bp.iter().zip(&bv).filter(|(x, y)| x.1 == y.1).count();
    println!(
        "blows of 5 %: public {}, vendor {}, the list {}; extremes equal {extremes}; without the RPI rows {}",
        bp.len(),
        bv.len(),
        if same { "equal" } else { "DIFFERS" },
        blows(&public.prints).len()
    );
    let hour_of = |t: i64| t.div_euclid(HOUR_MS);
    let blow_hours: BTreeSet<i64> = bp.iter().map(|x| hour_of(x.0.t)).collect();
    // the calm hour: the middle one by rows of those without a blow
    let mut calm: Vec<(usize, i64)> = (d * 24..(d + 1) * 24)
        .filter(|h| !blow_hours.contains(h))
        .map(|h| (pk.iter().filter(|x| hour_of(x.0) == h).count(), h))
        .filter(|x| x.0 > 0)
        .collect();
    calm.sort_unstable();
    let mut shown: Vec<(i64, &str)> = blow_hours.iter().map(|&h| (h, "blows")).collect();
    shown.extend(calm.get(calm.len() / 2).map(|x| (x.1, "calm")));
    for (h, kind) in shown {
        let p: Vec<Key> = pk.iter().filter(|x| hour_of(x.0) == h).copied().collect();
        let v: Vec<Key> = vk.iter().filter(|x| hour_of(x.0) == h).copied().collect();
        let part: Vec<TradeRow> = rows.iter().filter(|r| hour_of(r.t) == h).copied().collect();
        let joined = vendor_prints(&part)?.t.len();
        let public_joined = public
            .with_rpi
            .t
            .iter()
            .filter(|&&t| hour_of(t) == h)
            .count();
        println!(
            "hour {:02} ({kind}): rows {} / {}, joined {public_joined} / {joined}: {}",
            h.rem_euclid(24),
            p.len(),
            v.len(),
            causes(&p, &v)
        );
    }
    // the day written as the store writes it, read back through the engine's decoder
    let store = TickStore::open(&StoreOpts {
        dir: a.out.join("store"),
        cap_gb: 1,
        min_free_gb: 1,
    })?;
    let meta = SrcMeta {
        size: u64::try_from(prints.t.len())?,
        mtime_s: 0,
        mtime_ns: 0,
    };
    let inexact = rows.iter().any(|r| r.px_inexact);
    store.write(&a.sym, &a.day, &meta, &day_trades(&prints, d, inexact)?);
    let engine = read_day_file(&store.path(&a.sym, &a.day), d)
        .ok_or_else(|| anyhow!("the engine refuses the day"))?;
    println!(
        "engine reads {} of {} prints",
        engine.t.len(),
        prints.t.len()
    );
    Ok(())
}
