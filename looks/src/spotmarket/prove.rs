//! The reuse proof: on days of the futures tick store, the blows of the detector used here against the orders of the engine's `blow_fills` under the live rule (every coin armed): one for one.

use super::{read, Args, DAY_MS, WIN_1S, X_LIVE};
use alpha::wickentry::blow::{blow_fills, BlowCfg, BlowCtx, BlowOrder};
use alpha::wickentry::blowlist::Detector;
use alpha::wickentry::tape::CoinTape;
use anyhow::{ensure, Context, Result};

pub fn detector(t: &[i64], p: &[f64], day: i64) -> Vec<(i8, i64)> {
    let mut det = Detector::new(X_LIVE, &WIN_1S);
    let (mut rows, mut moved) = (Vec::new(), Vec::new());
    det.day(
        t,
        p,
        (day + 1) * DAY_MS,
        day * DAY_MS,
        &mut rows,
        &mut moved,
    );
    let mut out: Vec<(i8, i64)> = rows.iter().map(|r| (r.sd, r.t)).collect();
    out.sort_unstable();
    out
}

pub fn engine(t: &[i64], p: &[f64]) -> Vec<(i8, i64)> {
    let cfg = BlowCfg {
        x: X_LIVE,
        bounce: 0.02,
        ..BlowCfg::OFF
    };
    let armed = |_: i64| true;
    let accept = |_: usize, _: f64, _: f64| true;
    let wave = |_: usize, _: f64| i64::MAX;
    let ctx = BlowCtx {
        marks: &[],
        crossed: &|_, _, _| false,
        armed: &armed,
        accept: &accept,
        wave: &wave,
        bars: (0, 1000),
        slip: 0.0,
    };
    let mut log: Vec<BlowOrder> = Vec::new();
    blow_fills(
        t,
        p,
        1e-8,
        0,
        t.len(),
        &cfg,
        &ctx,
        &mut [None; 2],
        &mut [Vec::new(), Vec::new()],
        &mut log,
    );
    let mut out: Vec<(i8, i64)> = log
        .iter()
        .map(|o| (if o.sd > 0.0 { 1 } else { -1 }, o.t_blow))
        .collect();
    out.sort_unstable();
    out
}

pub fn run(a: &Args) -> Result<()> {
    let mut text = String::from("symbol\tday\tprints\there\tengine\tequal\n");
    for item in a.days.split(',').filter(|x| !x.is_empty()) {
        let (sym, date) = item.split_once(':').context("SYM:YYYY-MM-DD")?;
        let day = read::day_of(date)?;
        ensure!(
            (super::FIRST_DAY..=super::LAST_DAY).contains(&day),
            "{date} is out of the window"
        );
        let s = CoinTape::with_last_day(&a.root, sym, super::LAST_DAY).slice(
            day * DAY_MS,
            (day + 1) * DAY_MS,
            day * DAY_MS,
        );
        ensure!(s.ok && !s.t.is_empty(), "{item}: no tape");
        #[allow(clippy::cast_precision_loss)]
        let p: Vec<f64> = s.pe8.iter().map(|&x| x as f64 / 1e8).collect();
        let (here, theirs) = (detector(&s.t, &p, day), engine(&s.t, &p));
        text.push_str(&format!(
            "{sym}\t{date}\t{}\t{}\t{}\t{}\n",
            p.len(),
            here.len(),
            theirs.len(),
            here == theirs
        ));
    }
    print!("{text}");
    std::fs::write(a.out.join("prove.tsv"), text)?;
    Ok(())
}
