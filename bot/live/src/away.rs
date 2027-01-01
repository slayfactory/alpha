//! What was sold while no bot listened (16A.14): coins the state file holds and the account does not were closed by the safety
//! program, a resting stop or an order whose fill was never heard. The account's trades say for how much; the record and the brake
//! take it in before the first order.

use alpha_bot::types::{Coin, Px, Qty, Side, Usd, E8};
use alpha_bot_hands::state::State;
use alpha_bot_wire::{recover, ClientId, Coins, Writer};
use serde_json::Value;

use crate::parse::fixed;
use crate::preflight::Held;

/// Binance's fees, millionths (`bot/src/exits.rs`).
const MAKER_PPM: i128 = 140;
const TAKER_PPM: i128 = 350;

/// One order's sales of coins the state still held.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gone {
    pub coin: Coin,
    pub side: Side,
    /// Of the last of its trades.
    pub ms: i64,
    /// The average.
    pub px: Px,
    pub qty: Qty,
    /// Realized by the exchange's count, less both commissions.
    pub usd: Usd,
    /// `guard`, `stop`, `bot` (an order of the bot's) or `unknown`.
    pub by: &'static str,
}

fn number(v: &Value) -> Option<i64> {
    let text = v.as_str()?;
    let size = fixed(text.trim_start_matches('-').as_bytes(), &mut 0)?;
    Some(if text.starts_with('-') { -size } else { size })
}

fn share(usd: i128, ppm: i128) -> i64 {
    i64::try_from(usd * ppm / 1_000_000).unwrap_or(0)
}

/// Coins of a lot that are gone with no sale to count them by: their result is in no record and in no brake.
fn unsold(coin: u16, name: &str, missing: Qty) {
    let coins = missing as f64 / E8 as f64;
    eprintln!("ALARM: {coins} coins gone, no sale found: coin {coin}, {name}");
}

/// What was sold while no bot listened.
pub struct Away {
    pub gone: Vec<Gone>,
    /// The first trade since the state's mark that is none of `gone`'s: a lot the state does not know, whose result is in no
    /// brake. The mark is not to be moved to it or past it.
    pub unseen_ms: Option<i64>,
}

/// `get` asks one signed `GET`.
pub fn sold(
    get: &mut dyn FnMut(&[u8]) -> Result<Value, String>,
    writer: &Writer,
    coins: &Coins,
    saved: &State,
    held: &[Held],
    now_ms: u64,
) -> Result<Away, String> {
    // the trades after the last one heard; with none ever, from the state's own time
    let mark = if saved.mark_ms > 0 {
        saved.mark_ms + 1
    } else {
        saved.written_ms
    };
    let since = u64::try_from(mark).unwrap_or(0);
    let mut all = Vec::new();
    // (symbol, trade id) of every sale counted in `all`
    let mut counted: Vec<(Vec<u8>, u64)> = Vec::new();
    for kept in saved.ledger.holdings() {
        let there: Qty = held
            .iter()
            .filter(|h| h.coin == kept.coin && h.side == kept.side)
            .map(|h| h.qty)
            .sum();
        let mut missing = kept.qty - there;
        if missing <= 0 {
            continue;
        }
        let Some(contract) = coins.get(kept.coin) else {
            unsold(kept.coin.0, "a coin not listed", missing);
            continue;
        };
        let mut out = Vec::new();
        recover::trades_since(writer, &contract.symbol, since, now_ms, &mut out);
        let body = get(&out)?;
        let rows = body.as_array().ok_or("account: trades are not a list")?;
        let closing = match kept.side {
            Side::Long => ("LONG", "SELL"),
            Side::Short => ("SHORT", "BUY"),
        };
        // (order, $ paid, the sales, their trade ids)
        let mut orders: Vec<(u64, i128, Gone, Vec<u64>)> = Vec::new();
        for row in rows {
            let side = (row["positionSide"].as_str(), row["side"].as_str());
            if side != (Some(closing.0), Some(closing.1)) {
                continue;
            }
            let field =
                |k: &str| number(&row[k]).ok_or_else(|| format!("account: a trade without {k}"));
            let (px, qty) = (field("price")?, field("qty")?);
            // A commission taken in BNB is no count of $: the taker's rate then, no cheaper than what is taken.
            let fee = match row["commissionAsset"].as_str() {
                Some("USDT") => field("commission")?,
                _ => share(i128::from(px) * i128::from(qty) / i128::from(E8), TAKER_PPM),
            };
            let usd = field("realizedPnl")?.saturating_sub(fee);
            let ms = row["time"]
                .as_i64()
                .ok_or("account: a trade without time")?;
            let order = row["orderId"]
                .as_u64()
                .ok_or("account: a trade without orderId")?;
            let paid = i128::from(px) * i128::from(qty) / i128::from(E8);
            let trade = row["id"].as_u64();
            match orders.iter_mut().find(|o| o.0 == order) {
                Some(o) => {
                    o.3.extend(trade);
                    o.1 += paid;
                    o.2.qty += qty;
                    o.2.usd += usd;
                    o.2.ms = o.2.ms.max(ms);
                }
                None => orders.push((
                    order,
                    paid,
                    Gone {
                        coin: kept.coin,
                        side: kept.side,
                        ms,
                        px,
                        qty,
                        usd,
                        by: "unknown",
                    },
                    trade.into_iter().collect(),
                )),
            }
        }
        // the newest first: older ones closed lots the state no longer holds
        orders.sort_by_key(|o| std::cmp::Reverse(o.2.ms));
        for (order, paid, mut gone, trades) in orders {
            if missing <= 0 {
                break;
            }
            let symbol = contract.symbol.as_bytes();
            counted.extend(trades.into_iter().map(|id| (symbol.to_vec(), id)));
            // the entry's commission of the coins counted here, at the maker's rate as the bot counts its own lots
            let paid_in = i128::from(kept.cost) * i128::from(gone.qty.min(missing))
                / i128::from(kept.qty.max(1));
            gone.usd = gone.usd.saturating_sub(share(paid_in, MAKER_PPM));
            missing -= gone.qty;
            gone.px = i64::try_from(paid * i128::from(E8) / i128::from(gone.qty.max(1)))
                .unwrap_or(gone.px);
            recover::order_by_number(writer, &contract.symbol, order, now_ms, &mut out);
            if let Ok(said) = get(&out) {
                if let Some(id) = said["clientOrderId"].as_str() {
                    gone.by = if id.starts_with('g') {
                        "guard"
                    } else if ClientId::read_stop(id.as_bytes()).is_some() {
                        "stop"
                    } else {
                        "bot"
                    };
                }
            }
            all.push(gone);
        }
        if missing > 0 {
            unsold(
                kept.coin.0,
                &String::from_utf8_lossy(contract.symbol.as_bytes()),
                missing,
            );
        }
    }
    all.sort_by_key(|g| g.ms);
    // the mark moves only with a sale counted: is every trade since it one of those?
    let mut unseen_ms = None;
    if !all.is_empty() {
        let mut out = Vec::new();
        recover::commissions_since(writer, since, now_ms, &mut out);
        let body = get(&out)?;
        let rows = body
            .as_array()
            .ok_or("account: commissions are not a list")?;
        for row in rows {
            let symbol = row["symbol"].as_str().unwrap_or("").as_bytes();
            let id = row["tradeId"]
                .as_u64()
                .or_else(|| row["tradeId"].as_str().and_then(|t| t.parse().ok()));
            if counted.iter().any(|c| c.0 == symbol && Some(c.1) == id) {
                continue;
            }
            let ms = row["time"]
                .as_i64()
                .ok_or("account: a commission without time")?;
            unseen_ms = Some(unseen_ms.map_or(ms, |at: i64| at.min(ms)));
        }
    }
    Ok(Away {
        gone: all,
        unseen_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use alpha_bot_hands::ledger::Holding;
    use alpha_bot_wire::{Account, Key};

    #[test]
    fn coins_gone_while_no_bot_listened_come_from_the_trades() {
        let coins = Coins::listed(&[("AUSDT", 1_000, E8)]);
        let mut der = vec![
            0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22,
            0x04, 0x20,
        ];
        der.extend([7; 32]);
        let key = Key::ed25519_pkcs8(&der).expect("a key");
        let writer = Writer::new(
            1,
            Account::new(b"MADEUPKEY", key, true).expect("an account"),
        );
        let mut saved = State {
            mark_ms: 500,
            ..State::default()
        };
        if let Some(k) = saved.ledger.held.first_mut() {
            *k = Holding {
                coin: Coin(0),
                side: Side::Long,
                qty: 30 * E8,
                cost: 60 * E8,
            };
        }
        let trades = serde_json::json!([
            // an earlier lot's sale, older than the 30 missing
            {"positionSide":"LONG","side":"SELL","price":"9","qty":"5","realizedPnl":"99","commission":"0","commissionAsset":"USDT","time":600,"orderId":1},
            {"positionSide":"LONG","side":"SELL","price":"1.8","qty":"10","realizedPnl":"-2","commission":"0.01","commissionAsset":"USDT","time":700,"orderId":2,"id":12},
            {"positionSide":"LONG","side":"SELL","price":"1.9","qty":"10","realizedPnl":"-1","commission":"0.01","commissionAsset":"USDT","time":701,"orderId":2,"id":13},
            {"positionSide":"LONG","side":"SELL","price":"1.7","qty":"10","realizedPnl":"-3","commission":"0.00001","commissionAsset":"BNB","time":800,"orderId":3,"id":14},
            // an entry and the other side
            {"positionSide":"LONG","side":"BUY","price":"2","qty":"30","realizedPnl":"0","commission":"0.01","commissionAsset":"USDT","time":900,"orderId":4},
            {"positionSide":"SHORT","side":"SELL","price":"2","qty":"30","realizedPnl":"0","commission":"0.01","commissionAsset":"USDT","time":900,"orderId":5}
        ]);
        let mut paid = vec![
            serde_json::json!({"symbol":"AUSDT","tradeId":"12","time":700}),
            serde_json::json!({"symbol":"AUSDT","tradeId":"13","time":701}),
            serde_json::json!({"symbol":"AUSDT","tradeId":"14","time":800}),
        ];
        let mut asked = Vec::new();
        let mut get = |path: &[u8]| {
            let path = String::from_utf8_lossy(path).into_owned();
            asked.push(path.clone());
            Ok(if path.contains("/income?") {
                serde_json::Value::from(paid.clone())
            } else if path.contains("userTrades") {
                trades.clone()
            } else if path.contains("orderId=3") {
                serde_json::json!({"clientOrderId":"g1-1"})
            } else {
                serde_json::json!({"clientOrderId":"s1-7"})
            })
        };
        let away = sold(&mut get, &writer, &coins, &saved, &[], 1_000).expect("read");
        assert!(asked[0].contains("startTime=501&"), "{asked:?}");
        assert_eq!(away.unseen_ms, None);
        let gone = away.gone;
        let brief: Vec<_> = gone.iter().map(|g| (g.by, g.qty, g.px, g.usd)).collect();
        assert_eq!(
            brief,
            [
                // -2 - 0.01 - 1 - 0.01, and the entry: 40 $ of the 60 paid at 0.014 %
                ("stop", 20 * E8, 185 * E8 / 100, -302_560_000),
                // -3 less 17 $ sold at 0.035 % (the commission was in BNB), and 20 $ of the entry at 0.014 %
                ("guard", 10 * E8, 170 * E8 / 100, -300_875_000),
            ]
        );
        // a trade of another coin in between, of a lot the state never had: the mark is not to pass it
        paid.insert(
            1,
            serde_json::json!({"symbol":"BUSDT","tradeId":"3","time":650}),
        );
        let mut get = |path: &[u8]| {
            let path = String::from_utf8_lossy(path);
            Ok(if path.contains("/income?") {
                serde_json::Value::from(paid.clone())
            } else if path.contains("userTrades") {
                trades.clone()
            } else {
                serde_json::json!({"clientOrderId":"s1-7"})
            })
        };
        let away = sold(&mut get, &writer, &coins, &saved, &[], 1_000).expect("read");
        assert_eq!(away.unseen_ms, Some(650));
    }
}
