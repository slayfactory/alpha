//! The gate of the colour: the engine's reader on the live cell's own stored lots gives back their exits, lot by lot. Open days
//! alone; each grid's bars at its own offset, as its `cells.tsv` says.

use super::super::rec::{in_days, is_open};
use super::colour::{LIVE, WARM_MS};
use super::{tape, Args, GRIDS};
use crate::markevent::DAY_MS;
use alpha::wickentry::blowlist::grid_step;
use alpha::wickentry::macd::{macd_exit, MacdCfg, PosIn};
use alpha::wickentry::tape::CoinTape;
use alpha::wickentry::walk::Exit;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The stored `how` of a stop.
const STOP: &str = "4";

struct Stored {
    coin: String,
    side: f64,
    t_in: i64,
    p_in: f64,
    t_out: i64,
    p_out: f64,
    stop: bool,
}

#[derive(Default)]
struct Count {
    lots: usize,
    closed: usize,
    cold: usize,
    colour: usize,
    time: usize,
    price: usize,
    stops: usize,
    colour_first: usize,
    wrong: Vec<String>,
}

fn offset(dir: &std::path::Path) -> Result<i64> {
    let path = dir.join("cells.tsv");
    let text = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    let line = text
        .lines()
        .find(|l| l.starts_with("3404\t"))
        .context("no cell 3404")?;
    line.split([';', '\t'])
        .find_map(|x| x.strip_prefix("mo="))
        .context("cell 3404 has no mo=")?
        .parse()
        .context("mo=")
}

fn lots(dir: &std::path::Path) -> Result<Vec<Stored>> {
    let path = dir.join("fills.tsv");
    let text = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
    let col = |n: &str| {
        head.iter()
            .position(|h| *h == n)
            .with_context(|| format!("{n} in {}", path.display()))
    };
    let at = [
        col("cell")?,
        col("coin")?,
        col("sd")?,
        col("t_in_ms")?,
        col("p_in")?,
        col("t_out_ms")?,
        col("p_out")?,
        col("how")?,
    ];
    let mut out = Vec::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let get = |i: usize| {
            f.get(at.get(i).copied().unwrap_or(usize::MAX))
                .copied()
                .context("a short line of the live lots")
        };
        if get(0)? != "3404" {
            continue;
        }
        out.push(Stored {
            coin: get(1)?.to_string(),
            side: get(2)?.parse()?,
            t_in: get(3)?.parse()?,
            p_in: get(4)?.parse()?,
            t_out: get(5)?.parse()?,
            p_out: get(6)?.parse()?,
            stop: get(7)? == STOP,
        });
    }
    Ok(out)
}

fn one_lot(tape: &mut CoinTape, l: &Stored, off: i64, c: &mut Count) -> Result<()> {
    c.lots += 1;
    let (a, b) = (
        l.t_in.div_euclid(DAY_MS),
        (l.t_out + 60_000).div_euclid(DAY_MS),
    );
    if !(a..=b).all(|d| in_days(d) && is_open(d)) {
        c.closed += 1;
        return Ok(());
    }
    let (first, _) = tape::open_run(a);
    if l.t_in - WARM_MS < first * DAY_MS {
        c.cold += 1;
        return Ok(());
    }
    let day = tape::load(tape, l.t_in - WARM_MS, l.t_out + 60_000)?;
    let from = day.at(l.t_in);
    let ie = (from..day.t.len())
        .take_while(|&k| day.t.get(k) == Some(&l.t_in))
        .find(|&k| {
            day.p
                .get(k)
                .is_some_and(|&p| l.side * (p - l.p_in) <= l.p_in * 1e-12)
        })
        .with_context(|| format!("{} at {}: no fill print", l.coin, l.t_in))?;
    #[allow(clippy::cast_possible_truncation)]
    let pe8: Vec<i64> = day.p.iter().map(|p| (p * 1e8).round() as i64).collect();
    let tick = crate::markevent::f(grid_step(&pe8)) / 1e8;
    let pos = PosIn {
        t: &day.t,
        p: &day.p,
        ie,
        entry_p: l.p_in,
        sd: l.side,
        lat: super::way::LATENCY,
        tick,
        stop: 0.0,
        arm_t: i64::MIN,
        bm: Some(&day.sell),
    };
    let walked = Exit {
        kx: 0,
        kt: 0,
        xp: 0.0,
        how: 0,
        net: 0.0,
        mfe: 0.0,
        mae: 0.0,
        standing: None,
    };
    let cfg = MacdCfg {
        off_ms: off,
        lat_ms: super::way::LATENCY,
        slip: 2,
        ..LIVE
    };
    let (x, shape) = macd_exit(&pos, &cfg, Some(walked)).context("no walk")?;
    let got = (shape.t_sig > 0).then(|| day.t.get(x.kx).copied().unwrap_or(0));
    if l.stop {
        c.stops += 1;
        c.colour_first += usize::from(got.is_some_and(|t| t < l.t_out));
    } else {
        c.colour += 1;
        let same_time = got == Some(l.t_out);
        c.time += usize::from(same_time);
        c.price += usize::from(same_time && (x.xp - l.p_out).abs() <= tick / 2.0);
        if !same_time && c.wrong.len() < 10 {
            c.wrong.push(format!(
                "{} in {} stored out +{} reader {:?}",
                l.coin,
                l.t_in,
                l.t_out - l.t_in,
                got.map(|t| t - l.t_in)
            ));
        }
    }
    Ok(())
}

pub fn run(a: &Args) -> Result<String> {
    let mut out = String::from(
        "# The colour's gate: the engine's reader on cell 3404's stored lots (open days alone)\ngrid\toffset\tlots\tclosed-half day\twarm-up cut\tcolour exits\tsame print's time\tsame price\tstops\tcolour before the stop's exit\n",
    );
    let mut wrong = Vec::new();
    let (mut colour, mut same) = (0, 0);
    for g in GRIDS {
        let dir = a.fade.lots.join(format!("p{g}"));
        let off = offset(&dir)?;
        let mut by_coin: BTreeMap<String, Vec<Stored>> = BTreeMap::new();
        for l in lots(&dir)? {
            by_coin.entry(l.coin.clone()).or_default().push(l);
        }
        let mut c = Count::default();
        for (coin, list) in &by_coin {
            let mut tape = CoinTape::with_last_day(&a.fade.tape, coin, crate::markevent::LAST_DAY);
            for l in list {
                one_lot(&mut tape, l, off, &mut c)?;
            }
        }
        let _ = writeln!(
            out,
            "p{g}\t{off}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            c.lots, c.closed, c.cold, c.colour, c.time, c.price, c.stops, c.colour_first
        );
        colour += c.colour;
        same += c.time;
        wrong.extend(c.wrong);
    }
    let _ = writeln!(
        out,
        "gate: {same} of {colour} colour exits given back to the ms"
    );
    for w in wrong {
        let _ = writeln!(out, "{w}");
    }
    Ok(out)
}
