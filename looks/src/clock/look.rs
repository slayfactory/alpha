//! `exit-clock look`: the closed bars of both MACDs around ten lots drawn by a hash, after the bar offset of the run is found by
//! replaying the live colour break on every lot the colour closed.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::PathBuf;

use alpha::wickentry::book::tsv;
use alpha::wickentry::macd::bar_end;
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{Context, Result};

use super::colour::{bars, break_at, BAR_MS, HIS_SET, LIVE_SET, OFFSETS};
use super::exit::{Prints, FLIGHT_MS, NEWS_MS};

/// ms drawn before the fill and after the live way out
const PAD_MS: i64 = 60_000;

pub struct Args {
    /// `lots.tsv` of the live way out
    pub lots: PathBuf,
    /// `lots.tsv` of the 10 s clock and of 2/39/15
    pub clock: PathBuf,
    pub his: PathBuf,
    pub ticks: PathBuf,
    pub out: PathBuf,
}

#[derive(Clone)]
struct Lot {
    phase: u32,
    coin: String,
    sd: f64,
    t_in: i64,
    t_out: i64,
    how: u8,
    usd: f64,
}

fn read(path: &PathBuf) -> Result<Vec<Lot>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "phase", "coin", "sd", "t_in_ms", "t_out_ms", "how", "usd_real",
        ],
    )?;
    lines
        .map(|line| {
            let line = line?;
            let [phase, coin, sd, t_in, t_out, how, usd] = tsv::fields(&line, &at)?;
            Ok(Lot {
                phase: tsv::parse(phase)?,
                coin: coin.to_string(),
                sd: tsv::parse(sd)?,
                t_in: tsv::parse(t_in)?,
                t_out: tsv::parse(t_out)?,
                how: tsv::parse(how)?,
                usd: tsv::parse(usd)?,
            })
        })
        .collect()
}

fn hash(l: &Lot) -> u64 {
    l.coin
        .bytes()
        .chain(l.t_in.to_le_bytes())
        .fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
}

fn tape_of(ticks: &PathBuf, l: &Lot) -> Result<(Vec<i64>, Vec<f64>, Vec<bool>)> {
    let until = l.t_out.max(l.t_in) + PAD_MS + 60_000;
    let mut tape = CoinTape::with_last_day(ticks, &l.coin, until.div_euclid(86_400_000));
    let (s, _, bm) = tape.slice_usd_bm(l.t_in - 1_100_000, until, l.t_in);
    anyhow::ensure!(!s.t.is_empty(), "{} at {}: no tape", l.coin, l.t_in);
    let p = s.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
    Ok((s.t, p, bm))
}

pub fn run(a: &Args) -> Result<String> {
    let lots = read(&a.lots)?;
    let by = |p: &PathBuf| -> Result<HashMap<(u32, String, i64), Lot>> {
        Ok(read(p)?
            .into_iter()
            .map(|l| ((l.phase, l.coin.clone(), l.t_in), l))
            .collect())
    };
    let (clock, his) = (by(&a.clock)?, by(&a.his)?);

    // which offset of the bars replays the live exits of each grid
    let mut hits: BTreeMap<(u32, i64), (usize, usize)> = BTreeMap::new();
    for l in lots.iter().filter(|l| l.how == 30 || l.how == 36) {
        let (t, p, bm) = tape_of(&a.ticks, l)?;
        let prints = Prints {
            t: &t,
            p: &p,
            bm: &bm,
        };
        for off in OFFSETS {
            let b = bars(&t, &p, off, LIVE_SET, l.t_in, l.t_out);
            let at = break_at(&b, off, l.sd, l.t_in)
                .and_then(|s| prints.own_from(l.sd, s.max(l.t_in + NEWS_MS) + FLIGHT_MS))
                .and_then(|k| t.get(k));
            let e = hits.entry((l.phase, off)).or_default();
            e.1 += 1;
            e.0 += usize::from(at == Some(&l.t_out));
        }
    }
    let mut best: BTreeMap<u32, (i64, usize, usize)> = BTreeMap::new();
    let mut said = String::from("phase\toffset\texits replayed\tof\n");
    for (&(phase, off), &(n, of)) in &hits {
        let _ = writeln!(said, "{phase}\t{off}\t{n}\t{of}");
        let e = best.entry(phase).or_insert((off, n, of));
        if n > e.1 {
            *e = (off, n, of);
        }
    }
    let off = best.get(&0).context("no grid 0")?.0;

    let mut draw: Vec<&Lot> = lots.iter().filter(|l| l.phase == 0).collect();
    draw.sort_by_key(|l| hash(l));
    let ten = draw
        .iter()
        .filter(|l| l.usd > 0.0)
        .take(5)
        .chain(draw.iter().filter(|l| l.usd <= 0.0).take(5));
    let mut rows = String::from(
        "lot\tcoin\tside\tfill_utc_ms\twon\tlive_usd\tlive_out_ms\tlive_how\tclock10_out_ms\tclock10_usd\this_out_ms\this_usd\tbar_end_from_fill_ms\tclose\thist_12_104_42\thist_2_39_15\n",
    );
    for (n, l) in ten.enumerate() {
        let (t, p, _) = tape_of(&a.ticks, l)?;
        let k = (l.phase, l.coin.clone(), l.t_in);
        let (c, h) = (clock.get(&k), his.get(&k));
        let until = l.t_out + PAD_MS;
        let live = bars(&t, &p, off, LIVE_SET, l.t_in, until);
        let other: HashMap<i64, f64> = bars(&t, &p, off, HIS_SET, l.t_in, until)
            .into_iter()
            .map(|(b, _, h)| (b, h))
            .collect();
        for (b, close, hist) in live {
            let end = bar_end(b, off, BAR_MS);
            if end < l.t_in - PAD_MS || end > until {
                continue;
            }
            let _ = writeln!(
                rows,
                "{}\t{}\t{}\t{}\t{}\t{:.3}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{close}\t{hist:.6e}\t{:.6e}",
                n + 1,
                l.coin,
                l.sd,
                l.t_in,
                u8::from(l.usd > 0.0),
                l.usd,
                l.t_out - l.t_in,
                l.how,
                c.map_or(String::new(), |x| (x.t_out - x.t_in).to_string()),
                c.map_or(String::new(), |x| format!("{:.3}", x.usd)),
                h.map_or(String::new(), |x| (x.t_out - x.t_in).to_string()),
                h.map_or(String::new(), |x| format!("{:.3}", x.usd)),
                end - l.t_in,
                other.get(&b).copied().unwrap_or(f64::NAN)
            );
        }
    }
    std::fs::write(&a.out, rows)?;
    Ok(said)
}
