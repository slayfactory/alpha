//! The rows of the count on disk: every gap, every coin-day, the gaps of each threshold by way, month and coin.

use super::engine::{Gap, DS};
use super::Coin;
use alpha::breakout::xgrid::xcols::date_of_day;
use anyhow::Result;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

pub fn day_of(t: i64) -> i64 {
    t.div_euclid(86_400_000)
}

pub fn month_of(t: i64) -> String {
    date_of_day(day_of(t)).chars().take(7).collect()
}

fn opt<T: ToString>(x: Option<T>) -> String {
    x.map(|x| x.to_string()).unwrap_or_default()
}

fn way(g: &Gap) -> &'static str {
    if g.down {
        "down"
    } else {
        "up"
    }
}

pub fn write(out: &Path, coins: &[Coin]) -> Result<()> {
    let mut gaps = String::from("coin\td_pct\tway\tt_ms\tdate\tprice\tsd\tsd_samples\trows\tusd\tone_taker\tmove8\tmove100\tstood8\tstood100\trange_hit\tstick5\tmoved_at\tlate4\tlate8\tlate20\tback_ms\tusdt_came\tcut\ttick_pct\tdeep_age_ms\n");
    let mut days = String::from("coin\tdate\tcause\tprints\tusd\toff_tick\n");
    let mut by: BTreeMap<(usize, &str, String, &str), [usize; 3]> = BTreeMap::new();
    for coin in coins {
        let c = &coin.c;
        for g in &coin.gaps {
            let d = DS.get(g.d).copied().unwrap_or(0.0) * 100.0;
            let _ = writeln!(
                gaps,
                "{}\t{d}\t{}\t{}\t{}\t{}\t{:.6}\t{}\t{}\t{:.2}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.0}\t{:.0}\t{:.0}\t{}\t{}\t{}\t{:.5}\t{}",
                c.usdc, way(g), g.t, date_of_day(day_of(g.t)), g.price, g.sd, g.sd_n, g.rows, g.usd, u8::from(g.one_taker),
                opt(g.move8), opt(g.move100), u8::from(g.stood8()), u8::from(g.stood100()), u8::from(g.range_hit), u8::from(g.stick5),
                opt(g.moved_at), g.late[0], g.late[1], g.late[2], opt(g.back_ms), u8::from(g.usdt_came), u8::from(g.cut), c.tick / g.price * 100.0, g.deep_age
            );
            let n = by.entry((g.d, way(g), month_of(g.t), &c.usdc)).or_default();
            n[0] += 1;
            n[1] += usize::from(g.stood());
            n[2] += usize::from(g.stood() && g.usd >= 500.0);
        }
        for r in &coin.days {
            let _ = writeln!(
                days,
                "{}\t{}\t{}\t{}\t{:.0}\t{}",
                c.usdc,
                date_of_day(r.day),
                r.cause,
                r.prints,
                r.usd,
                r.off_tick
            );
        }
    }
    let mut table = String::from("d_pct\tway\tmonth\tcoin\tgaps\tstood\tstood_500usd\n");
    for ((d, way, month, sym), n) in &by {
        let d = DS.get(*d).copied().unwrap_or(0.0) * 100.0;
        let [all, stood, money] = n;
        let _ = writeln!(table, "{d}\t{way}\t{month}\t{sym}\t{all}\t{stood}\t{money}");
    }
    std::fs::write(out.join("gaps.tsv"), gaps)?;
    std::fs::write(out.join("coin_days.tsv"), days)?;
    std::fs::write(out.join("by_coin.tsv"), table)?;
    Ok(())
}
