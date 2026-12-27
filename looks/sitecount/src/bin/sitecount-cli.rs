//! The page's counter run natively, for the checks. usage: sitecount-cli <feed.tsv> <specs.tsv> [<out dir>]
//! A spec: `name period lev money(f|p|c) cap reinvest% start market% half`; market 100 = the engine's fill cap alone. Printed a
//! spec: name, $, the largest fall $ and % (as the page's), risk / reward, trades, won %, the ms the deposit ended (or `-`).
//! With <out dir> the page's JSON of each counting is written to `<name>.json`.

use std::process::ExitCode;

use sitecount::count::{count, deal, falls, json, reward, How, Money};
use sitecount::feed;

fn run(args: &[String]) -> Result<(), String> {
    let [book, specs, rest @ ..] = args else {
        return Err("usage: sitecount-cli <feed.tsv> <specs.tsv> [<out dir>]".to_string());
    };
    let read = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let book = feed::read(&read(book)?)?;
    for line in read(specs)?.lines().filter(|l| !l.is_empty()) {
        let f: Vec<&str> = line.split_whitespace().collect();
        let [name, period, lev, money, cap, reinvest, start, market, half] = f.as_slice() else {
            return Err(format!("a spec of {} words", f.len()));
        };
        let num = |s: &str| s.parse::<f64>().map_err(|_| format!("not a number: {s}"));
        let (cap, reinvest, market) = (num(cap)?, num(reinvest)? / 100.0, num(market)? / 100.0);
        let money = match *money {
            "f" => Money::Fixed,
            "p" => Money::Partial { cap },
            "c" => Money::Full { reinvest },
            other => return Err(format!("money {other}")),
        };
        let how = How {
            period: period.parse().map_err(|_| "period".to_string())?,
            lev: num(lev)?,
            money,
            start: num(start)?,
            half: num(half)?,
            market: (market < 1.0).then_some(market),
        };
        let c = deal(&book.lots, &how, 0);
        let (dd, share) = falls(&c.pieces, how.start, how.money != Money::Fixed);
        let wins = c.taken.iter().filter(|t| t.pnl > 0.0).count();
        println!(
            "{name}\t{:.2}\t{dd:.2}\t{share:.2}\t{:.3}\t{}\t{:.1}\t{}",
            c.taken.iter().map(|t| t.pnl).sum::<f64>(),
            reward(&c),
            c.taken.len(),
            100.0 * count(wins) / count(c.taken.len().max(1)),
            c.dead.map_or_else(|| "-".to_string(), |t| t.to_string()),
        );
        if let Some(dir) = rest.first() {
            let path = format!("{dir}/{name}.json");
            std::fs::write(&path, json(&c, &book.lots, &book.coins))
                .map_err(|e| format!("{path}: {e}"))?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
