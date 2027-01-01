//! What `live` asks the account before anything may be sent, on the main thread, before the first thread starts: is it hedge mode,
//! and does it hold only what the state file knows.

use crate::address::Address;
use crate::parse::fixed;
use alpha_bot::types::{usd_of, Coin, Px, Qty, Side, Usd};
use alpha_bot_hands::ledger::Holding;
use alpha_bot_hands::state::{self, State};
use alpha_bot_wire::recover::{self, KEY_HEADER};
use alpha_bot_wire::{Coins, Writer};
use std::path::Path;

/// The flag without which coins the state file does not know stop the start.
pub const SELL_FLAG: &str = "--sell-the-coins-the-state-file-does-not-know";

/// A position of the account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub coin: Coin,
    pub name: String,
    pub side: Side,
    pub qty: Qty,
    /// At the entry price, $.
    pub cost: Usd,
}

/// One signed `GET` after another on a connection of the start's own.
pub fn reader(
    address: &Address,
    api_key: &[u8],
) -> Result<impl FnMut(&[u8]) -> Result<serde_json::Value, String>, String> {
    let header = format!("{KEY_HEADER}: {}\r\n", String::from_utf8_lossy(api_key));
    let mut client = address.rest().map_err(|e| format!("account: {e}"))?;
    Ok(move |path: &[u8]| {
        let path = std::str::from_utf8(path).map_err(|e| e.to_string())?;
        let (status, body) = client
            .request("GET", path, &header)
            .map_err(|e| format!("account: {e}"))?;
        if status != 200 {
            return Err(format!("account: the exchange answered {status}"));
        }
        serde_json::from_slice(&body).map_err(|e| format!("account: {e}"))
    })
}

/// The account's word: (hedge mode, positions). `now_ms` is the exchange's time.
pub fn account(
    address: &Address,
    writer: &Writer,
    api_key: &[u8],
    coins: &Coins,
    now_ms: u64,
) -> Result<(bool, Vec<Held>), String> {
    let mut get = reader(address, api_key)?;
    let mut out = Vec::new();
    recover::position_side(writer, now_ms, &mut out);
    let dual = get(&out)?["dualSidePosition"]
        .as_bool()
        .ok_or("account: no word on the position mode")?;
    out.clear();
    recover::positions(writer, now_ms, &mut out);
    let held = positions(&get(&out)?, coins)?;
    Ok((dual, held))
}

/// The positions that hold coins, of the body of `positionRisk`.
pub fn positions(body: &serde_json::Value, coins: &Coins) -> Result<Vec<Held>, String> {
    let rows = body.as_array().ok_or("account: positions are not a list")?;
    let mut held = Vec::new();
    for row in rows {
        let text = |k: &str| {
            row[k]
                .as_str()
                .ok_or(format!("account: a position without {k}"))
        };
        let number = |k: &str| -> Result<i64, String> {
            let t = text(k)?;
            fixed(t.trim_start_matches('-').as_bytes(), &mut 0).ok_or(format!("account: {k} {t}"))
        };
        let qty: Qty = number("positionAmt")?;
        if qty == 0 {
            continue;
        }
        let name = text("symbol")?.to_string();
        let side = match text("positionSide")? {
            "LONG" => Side::Long,
            "SHORT" => Side::Short,
            other => return Err(format!("account: a one-way position ({other}) in {name}")),
        };
        let coin = coins.find(name.as_bytes()).ok_or(format!(
            "account: {qty} of {name}, a contract the bot does not list: a man sells it"
        ))?;
        let entry: Px = number("entryPrice")?;
        held.push(Held {
            coin,
            name,
            side,
            qty,
            cost: usd_of(entry, qty),
        });
    }
    Ok(held)
}

/// May the bot start on this account? With `sell`, what the state file does not know is written into the state as held, and the
/// hands' start, finding disk and exchange agreed, sells it. Returns how many positions were taken in that way.
pub fn judge(
    dual: bool,
    there: &[Held],
    saved: &mut Option<State>,
    sell: bool,
) -> Result<usize, String> {
    if !dual {
        return Err(
            "the account is one-way: `prepare` turns hedge mode (long and short apart) on".into(),
        );
    }
    let known = |s: &Option<State>, h: &Held| -> Qty {
        s.iter()
            .flat_map(|s| s.ledger.holdings())
            .filter(|k| k.coin == h.coin && k.side == h.side)
            .map(|k| k.qty)
            .sum()
    };
    let strange: Vec<&Held> = there.iter().filter(|h| h.qty > known(saved, h)).collect();
    if strange.is_empty() {
        return Ok(0);
    }
    if !sell {
        let names: Vec<String> = strange
            .iter()
            .map(|h| format!("{} {:?}", h.name, h.side))
            .collect();
        return Err(format!(
            "the account holds coins the state file does not know: {}; {SELL_FLAG} sells them",
            names.join(", ")
        ));
    }
    let state = saved.get_or_insert_with(State::default);
    for h in &strange {
        let held = &mut state.ledger.held;
        let at = held
            .iter()
            .position(|k| k.qty != 0 && k.coin == h.coin && k.side == h.side)
            .or_else(|| held.iter().position(|k| k.qty == 0))
            .ok_or("more positions than the state file holds")?;
        if let Some(k) = held.get_mut(at) {
            *k = Holding {
                coin: h.coin,
                side: h.side,
                qty: h.qty,
                cost: h.cost,
            };
        }
    }
    Ok(strange.len())
}

/// The file that marks a state directory as one of `size rule`; it holds the deposit.
const RULE: &str = "size-rule.txt";

/// The brake and the launch line start at 0 with the first order of `size rule` (16A.14): its state directory is its own, and
/// flat orders do not go back into it. `deposit` = none for `size flat`.
pub fn own_dir(dir: &Path, deposit: Option<i64>) -> Result<(), String> {
    let marker = dir.join(RULE);
    match deposit {
        Some(usd) => {
            if dir.join(state::NAME).exists() && !marker.exists() {
                return Err(format!(
                    "{} holds the state of flat orders: size rule starts in a directory of its own, with an empty count",
                    dir.display()
                ));
            }
            std::fs::write(marker, format!("{usd}\n")).map_err(|e| format!("{RULE}: {e}"))
        }
        None if marker.exists() => Err(format!(
            "{} is a directory of size rule: flat orders have their own",
            dir.display()
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alpha_bot::types::E8;

    fn coins() -> Coins {
        Coins::listed(&[("BTCUSDT", 1_000, E8 / 10)])
    }

    #[test]
    fn size_rule_has_a_directory_of_its_own() {
        let dir = std::env::temp_dir().join(format!("alpha-bot-rule-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(state::NAME), "flat").unwrap();
        assert!(own_dir(&dir, None).is_ok());
        assert!(own_dir(&dir, Some(250)).is_err(), "flat orders' state");
        std::fs::remove_file(dir.join(state::NAME)).unwrap();
        assert!(own_dir(&dir, Some(250)).is_ok());
        std::fs::write(dir.join(state::NAME), "rule").unwrap();
        assert!(own_dir(&dir, Some(500)).is_ok(), "its own restart");
        assert!(own_dir(&dir, None).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn one_way_and_unknown_coins_stop_the_start() {
        let body = serde_json::json!([
            {"symbol":"BTCUSDT","positionSide":"LONG","positionAmt":"0.3","entryPrice":"10"},
            {"symbol":"BTCUSDT","positionSide":"SHORT","positionAmt":"0","entryPrice":"0"},
        ]);
        let there = positions(&body, &coins()).unwrap();
        assert_eq!((there.len(), there[0].cost), (1, 3 * E8));
        assert!(judge(false, &[], &mut None, true).is_err(), "one-way");
        assert_eq!(judge(true, &[], &mut None, false), Ok(0));
        let mut saved = None;
        assert!(judge(true, &there, &mut saved, false).is_err());
        assert!(saved.is_none());
        assert_eq!(judge(true, &there, &mut saved, true), Ok(1));
        assert_eq!(judge(true, &there, &mut saved, false), Ok(0), "known now");
        let both = serde_json::json!([{"symbol":"BTCUSDT","positionSide":"BOTH","positionAmt":"-1","entryPrice":"1"}]);
        assert!(positions(&both, &coins()).is_err());
        let other = serde_json::json!([{"symbol":"ZZZUSDT","positionSide":"LONG","positionAmt":"1","entryPrice":"1"}]);
        assert!(positions(&other, &coins()).is_err());
    }
}
