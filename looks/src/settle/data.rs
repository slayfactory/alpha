//! The public daily files of one contract: prints, the minutes of the index and of the mark, the funding moments.

use super::sim::{Bar, Data, Print};
use anyhow::{Context, Result};
use std::path::Path;

pub fn date(ms: i64) -> String {
    crate::notices::utc(ms).chars().take(10).collect()
}

/// The data lines of a csv (a newer file has a header, which starts with a letter).
fn lines(path: &Path) -> Result<Vec<Vec<String>>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    Ok(text
        .lines()
        .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
        .map(|l| l.split(',').map(str::to_string).collect())
        .collect())
}

fn prints(path: &Path, out: &mut Vec<Print>) -> Result<()> {
    for f in lines(path)? {
        let [_, p, q, _, _, t, bm, ..] = f.as_slice() else {
            anyhow::bail!("{}: a short line", path.display());
        };
        out.push(Print {
            t: t.parse()?,
            p: p.parse()?,
            q: q.parse()?,
            bm: bm.eq_ignore_ascii_case("true"),
        });
    }
    Ok(())
}

fn bars(path: &Path, out: &mut Vec<Bar>) -> Result<()> {
    for f in lines(path)? {
        let [t, o, h, l, c, ..] = f.as_slice() else {
            anyhow::bail!("{}: a short line", path.display());
        };
        out.push(Bar {
            t: t.parse()?,
            o: o.parse()?,
            h: h.parse()?,
            l: l.parse()?,
            c: c.parse()?,
        });
    }
    Ok(())
}

/// The exchange's answer `[{fundingTime, fundingRate, markPrice}]` as (time, rate, mark).
fn funding(path: &Path) -> Result<Vec<(i64, f64, f64)>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let rows: Vec<serde_json::Value> = serde_json::from_str(&text)?;
    rows.iter()
        .map(|r| {
            let num = |k: &str| {
                r.get(k)
                    .and_then(serde_json::Value::as_str)
                    .and_then(|s| s.parse::<f64>().ok())
            };
            let t = r
                .get("fundingTime")
                .and_then(serde_json::Value::as_i64)
                .context("fundingTime")?;
            let rate = num("fundingRate").context("fundingRate")?;
            Ok((t, rate, num("markPrice").unwrap_or_default()))
        })
        .collect()
}

/// The days named, of `{sym}-{kind}-{day}.csv` under `dir`, and `{sym}-funding.json`.
pub fn load(dir: &Path, sym: &str, days: &[String]) -> Result<Data> {
    let mut d = Data::default();
    for day in days {
        let file = |kind: &str| dir.join(format!("{sym}-{kind}-{day}.csv"));
        prints(&file("aggTrades"), &mut d.prints)?;
        bars(&file("indexPriceKlines"), &mut d.index)?;
        bars(&file("markPriceKlines"), &mut d.mark)?;
    }
    d.prints.sort_by_key(|p| p.t);
    d.index.sort_by_key(|b| b.t);
    d.mark.sort_by_key(|b| b.t);
    d.funding = funding(&dir.join(format!("{sym}-funding.json")))?;
    Ok(d)
}
