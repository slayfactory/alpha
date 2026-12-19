//! TK-1125 per-coin protocol v6 (PS-1423, L-1021): `equity-<test>.csv`, the realised equity of S, of each coin's pick (PC) and of c* per coin and base (phase +0), composed from the `alpha-wick equity` outputs (Rust, rule В-339).
//!
//! Owner words: «ну окей. покажи что мы нашли. раз уж есть итог то показывай по каждой монете и эквити курв».
//! Columns `coin, base, t_ms, eq_S, eq_PC, eq_cstar`: % of the coin's capital (the ORIGINAL cap of the test month, G2), one line at every exit time of any of the three series, each series held at its last value; an empty cell: the pick has no stored series (N1 is re-walked in the records).

use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use super::percoinrun::OPTION_NAMES;

const S_NAME: &str = "stk-rgk0.25-offw";

/// The walker cell of an option and whether it lives in walk G (the gates) or walk A (S and the cuts); N1 has none.
fn cell_of(opt: &str) -> Option<(bool, String)> {
    match opt {
        "S" | "off" => Some((false, S_NAME.to_string())),
        "L1" | "L2" | "L3" | "L4" | "D1" | "D2" | "D3" | "D4" | "B1" | "B2" => {
            Some((true, opt.to_string()))
        }
        _ => {
            let i = OPTION_NAMES.iter().position(|n| *n == opt)?;
            let c = i.checked_sub(10)?;
            (c < 6).then(|| {
                let f = ["0.25", "0.5", "0.75"]
                    .get(c % 3)
                    .copied()
                    .unwrap_or("0.25");
                (false, format!("{S_NAME}-scut{}-f{f}", 1 + c / 3))
            })
        }
    }
}

fn load(path: &Path) -> Result<Value> {
    serde_json::from_slice(&fs::read(path).with_context(|| format!("read {}", path.display()))?)
        .with_context(|| format!("parse {}", path.display()))
}

fn coins_of<'a>(doc: &'a Value, label: &str, cell: &str) -> Vec<&'a Value> {
    doc.get("parts")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|p| p.get("label").and_then(Value::as_str) == Some(label))
        .filter_map(|p| p.get("cells")?.get(cell)?.get("coins")?.as_array())
        .flatten()
        .collect()
}

fn series(doc: &Value, label: &str, cell: &str, sym: &str) -> Option<Vec<(f64, f64)>> {
    let c = coins_of(doc, label, cell)
        .into_iter()
        .find(|c| c.get("sym").and_then(Value::as_str) == Some(sym))?;
    let t = c.get("t")?.as_array()?;
    let y = c.get("y")?.as_array()?;
    Some(
        t.iter()
            .zip(y)
            .filter_map(|(t, y)| Some((t.as_f64()?, y.as_f64()?)))
            .collect(),
    )
}

/// `alpha-wick percoin equitycsv`: see the module doc. `coin_table` is `coin-table-<test>.csv` of `percoin fit` (the pick of each coin of R); `cstar` is the name of c* (`off` = S).
pub fn equity_csv(
    eq_a: &Path,
    eq_g: &Path,
    coin_table: &Path,
    cstar: &str,
    out: &Path,
) -> Result<()> {
    let (a, g) = (load(eq_a)?, load(eq_g)?);
    let table =
        fs::read_to_string(coin_table).with_context(|| format!("read {}", coin_table.display()))?;
    let picks: std::collections::HashMap<String, String> = table
        .lines()
        .skip(1)
        .filter_map(|l| {
            let mut it = l.split(',');
            Some((it.next()?.to_string(), it.next()?.to_string()))
        })
        .collect();
    let get = |opt: &str, label: &str, sym: &str| -> Option<Vec<(f64, f64)>> {
        let (is_g, cell) = cell_of(opt)?;
        series(if is_g { &g } else { &a }, label, &cell, sym)
    };
    let syms: BTreeSet<String> = coins_of(&a, "r3-ph0", S_NAME)
        .into_iter()
        .chain(coins_of(&a, "r2-ph0", S_NAME))
        .filter(|c| c.get("n").and_then(Value::as_u64).unwrap_or(0) > 0)
        .filter_map(|c| c.get("sym").and_then(Value::as_str).map(str::to_string))
        .collect();
    let mut o = String::from("coin,base,t_ms,eq_S,eq_PC,eq_cstar\n");
    let mut lines = 0usize;
    for sym in &syms {
        for label in ["r3-ph0", "r2-ph0"] {
            let base = label.split('-').next().unwrap_or("");
            let opts = [
                "S".to_string(),
                picks.get(sym).cloned().unwrap_or_else(|| "off".into()),
                cstar.to_string(),
            ];
            let ser: Vec<Option<Vec<(f64, f64)>>> =
                opts.iter().map(|op| get(op, label, sym)).collect();
            let mut ts: Vec<f64> = ser.iter().flatten().flatten().map(|p| p.0).collect();
            ts.sort_by(f64::total_cmp);
            ts.dedup();
            let mut cur = [0.0f64; 3];
            let mut idx = [0usize; 3];
            for t in ts {
                let mut cols: Vec<String> = Vec::with_capacity(3);
                for (k, s) in ser.iter().enumerate() {
                    let Some(s) = s else {
                        cols.push(String::new());
                        continue;
                    };
                    while let (Some(i), Some(p)) =
                        (idx.get(k).copied(), idx.get(k).and_then(|&i| s.get(i)))
                    {
                        if p.0 > t {
                            break;
                        }
                        if let Some(c) = cur.get_mut(k) {
                            *c = p.1;
                        }
                        if let Some(x) = idx.get_mut(k) {
                            *x = i + 1;
                        }
                    }
                    cols.push(format!("{:.6}", cur.get(k).copied().unwrap_or(0.0)));
                }
                let _ = writeln!(o, "{sym},{base},{t:.0},{}", cols.join(","));
                lines += 1;
            }
        }
    }
    fs::write(out, o).with_context(|| format!("write {}", out.display()))?;
    println!(
        "{{\"cmd\":\"percoin equitycsv\",\"coins\":{},\"lines\":{lines}}}",
        syms.len()
    );
    Ok(())
}
