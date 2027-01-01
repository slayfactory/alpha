//! Messages as the exchange's own pages and its official connectors write them (links on `kb/task/TK-1129/wire.md`). `ours` puts the bot's
//! own id and symbol into a sample; nothing else is touched.

#![allow(dead_code)]

/// The run's number in every id of these tests.
pub const START: u64 = 7;

/// `ORDER_TRADE_UPDATE` of the documentation.
pub const ORDER_UPDATE: &str = r#"{
    "e":"ORDER_TRADE_UPDATE","E":1568879465651,"T":1568879465650,
    "o":{"s":"BTCUSDT","c":"TEST","S":"SELL","o":"TRAILING_STOP_MARKET","f":"GTC","q":"0.001","p":"0","ap":"0","sp":"7103.04",
    "x":"NEW","X":"NEW","i":8886774,"l":"0","z":"0","L":"0","N":"USDT","n":"0","T":1568879465651,"t":0,"b":"0","a":"9.91",
    "m":false,"R":false,"wt":"CONTRACT_PRICE","ot":"TRAILING_STOP_MARKET","ps":"LONG","cp":false,"AP":"7476.89","cr":"5.0","rp":"0"}}"#;

/// `ACCOUNT_UPDATE` of the documentation.
pub const ACCOUNT_UPDATE: &str = r#"{"e":"ACCOUNT_UPDATE","E":1564745798939,"T":1564745798938,"a":{"m":"ORDER",
    "B":[{"a":"USDT","wb":"122624.12345678","cw":"100.12345678"},{"a":"BNB","wb":"1.00000000","cw":"0.00000000"}],
    "P":[{"s":"BTCUSDT","pa":"0","ep":"0.00000","cr":"200","up":"0","mt":"isolated","iw":"0.00000000","ps":"BOTH"},
    {"s":"BTCUSDT","pa":"20","ep":"6563.66500","cr":"0","up":"2850.21200","mt":"isolated","iw":"13200.70726908","ps":"LONG"},
    {"s":"BTCUSDT","pa":"-10","ep":"6563.86000","cr":"-45.04000000","up":"-1423.15600","mt":"isolated","iw":"6570.42511771","ps":"SHORT"}]}}"#;

/// The reply to `order.place` of the official connector, the id as the bot writes it.
pub const PLACE_REPLY: &str = r#"{"id":"n5","status":200,"result":{"orderId":325078477,"symbol":"BTCUSDT","status":"NEW",
    "clientOrderId":"r7-5","price":"43187.00","origQty":"0.100","executedQty":"0.000","cumQty":"0.000","timeInForce":"GTC",
    "type":"LIMIT","reduceOnly":false,"closePosition":false,"side":"BUY","positionSide":"BOTH","stopPrice":"0.00",
    "workingType":"CONTRACT_PRICE","priceProtect":false,"origType":"LIMIT","priceMatch":"NONE","selfTradePreventionMode":"EXPIRE_MAKER",
    "goodTillDate":0,"updateTime":1702555534435},"rateLimits":[{"rateLimitType":"ORDERS","interval":"SECOND","intervalNum":10,
    "limit":300,"count":1},{"rateLimitType":"ORDERS","interval":"MINUTE","intervalNum":1,"limit":1200,"count":2}]}"#;

/// The reply to `order.cancel`.
pub const CANCEL_REPLY: &str = r#"{"id":"x5","status":200,"result":{"clientOrderId":"r7-5","cumQty":"0","executedQty":"0.040",
    "orderId":325078477,"origQty":"0.100","origType":"LIMIT","price":"43187.00","reduceOnly":false,"side":"BUY","positionSide":"LONG",
    "status":"CANCELED","symbol":"BTCUSDT","timeInForce":"GTC","type":"LIMIT","updateTime":1702555534500},
    "rateLimits":[{"rateLimitType":"REQUEST_WEIGHT","interval":"MINUTE","intervalNum":1,"limit":2400,"count":1}]}"#;

/// The reply to `order.status`.
pub const STATUS_REPLY: &str = r#"{"id":"q5","status":200,"result":{"avgPrice":"43187.000000000000","clientOrderId":"r7-5",
    "cumQuote":"1727.48","executedQty":"0.040","orderId":325078477,"origQty":"0.100","origType":"LIMIT","price":"43187.00",
    "reduceOnly":false,"side":"BUY","positionSide":"LONG","status":"PARTIALLY_FILLED","closePosition":false,"symbol":"BTCUSDT",
    "time":1702555534435,"timeInForce":"GTC","type":"LIMIT","updateTime":1702555534480}}"#;

/// The reply to `v2/account.position`, one side of a coin held.
pub const POSITIONS_REPLY: &str = r#"{"id":"p","status":200,"result":[{"symbol":"BTCUSDT","positionSide":"SHORT","positionAmt":"-30",
    "entryPrice":"0.385","breakEvenPrice":"0.385077","markPrice":"0.41047590","unRealizedProfit":"0.76427700","liquidationPrice":"0",
    "isolatedMargin":"0","notional":"12.31427700","marginAsset":"USDT","isolatedWallet":"0","adl":2,"updateTime":1720736417660}],
    "rateLimits":[{"rateLimitType":"REQUEST_WEIGHT","interval":"MINUTE","intervalNum":1,"limit":2400,"count":20}]}"#;

pub const LISTEN_KEY_REPLY: &str = r#"{"id":"s","status":200,"result":{"listenKey":"xs0mRXdAKlIPDRFrlPcw0qI41Eh3ixNntmymGyhrhgqo7L6FuLaWArTD7RLP"},
    "rateLimits":[{"rateLimitType":"REQUEST_WEIGHT","interval":"MINUTE","intervalNum":1,"limit":2400,"count":2}]}"#;

pub const LOGON_REPLY: &str = r#"{"id":"l","status":200,"result":{"apiKey":"vmPUZE6mv9SD5VNHk4HlWFsOr6aKE2zvsw0MuIgwCIPy6utIco14y7Ju91duEh8A",
    "authorizedSince":1649729878532,"connectedSince":1649729873021,"returnRateLimits":false,"serverTime":1649729878630}}"#;

pub const REVOKED: &str = r#"{"id":null,"status":401,"error":{"code":-2015,"msg":"Invalid API-key, IP, or permissions for action."}}"#;

pub const EXPIRED: &str = r#"{"e":"listenKeyExpired","E":"1736996475556","listenKey":"WsCMN0a4KHUPTQuX6IUnqEZfB1inxmv1qR4kbf1LuEjur5VdbzqvyxqG9TSjVVxv"}"#;

/// `userTrades`.
pub const TRADE_LIST: &str = r#"[{"buyer":false,"commission":"-0.07819010","commissionAsset":"USDT","id":698759,"maker":true,
    "orderId":325078477,"price":"7819.01","qty":"0.002","quoteQty":"15.63802","realizedPnl":"-0.91539999","side":"SELL",
    "positionSide":"SHORT","symbol":"BTCUSDT","time":1569514978020}]"#;

/// `openOrders`.
pub const OPEN_ORDERS: &str = r#"[{"avgPrice":"0.00000","clientOrderId":"r7-5","cumQuote":"0","executedQty":"0","orderId":1917641,
    "origQty":"0.40","origType":"LIMIT","price":"9000","reduceOnly":false,"side":"BUY","positionSide":"LONG","status":"NEW",
    "symbol":"BTCUSDT","time":1579276756075,"timeInForce":"GTC","type":"LIMIT","updateTime":1579276756075},
    {"avgPrice":"0.00000","clientOrderId":"web_abc","executedQty":"0","orderId":1917642,"origQty":"1","status":"NEW",
    "symbol":"BTCUSDT","updateTime":1579276756075}]"#;

/// `ORDER_UPDATE` as an event of our order 5: `exec` / `status`; `[q, z, l, price]` = the order's coins, filled in all, this trade and its
/// price; `t` = the trade's id.
pub fn update(exec: &str, status: &str, tif: &str, [q, z, l, price]: [&str; 4], t: u64) -> String {
    ORDER_UPDATE
        .replace(r#""c":"TEST""#, r#""c":"r7-5""#)
        .replace(r#""f":"GTC""#, &format!(r#""f":"{tif}""#))
        .replace(r#""q":"0.001""#, &format!(r#""q":"{q}""#))
        .replace(
            r#""x":"NEW","X":"NEW""#,
            &format!(r#""x":"{exec}","X":"{status}""#),
        )
        .replace(
            r#""l":"0","z":"0","L":"0""#,
            &format!(r#""l":"{l}","z":"{z}","L":"{price}""#),
        )
        .replace(r#""t":0,"#, &format!(r#""t":{t},"#))
}

/// An error's reply.
pub fn error(id: &str, status: u32, code: i32) -> String {
    format!(
        r#"{{"id":"{id}","status":{status},"error":{{"code":{code},"msg":"text of the \"code\""}},"rateLimits":[]}}"#
    )
}

pub fn every_sample() -> Vec<String> {
    let mut all: Vec<String> = [
        ORDER_UPDATE,
        ACCOUNT_UPDATE,
        PLACE_REPLY,
        CANCEL_REPLY,
        STATUS_REPLY,
        POSITIONS_REPLY,
        LISTEN_KEY_REPLY,
        LOGON_REPLY,
        REVOKED,
        EXPIRED,
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    all.push(update(
        "TRADE",
        "PARTIALLY_FILLED",
        "GTX",
        ["0.100", "0.040", "0.040", "43187.00"],
        11,
    ));
    all.push(update(
        "CANCELED",
        "CANCELED",
        "GTX",
        ["0.100", "0.040", "0", "0"],
        0,
    ));
    all.push(error("n5", 400, -5022));
    all
}
