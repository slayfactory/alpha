use super::*;

const T: i64 = 1_800_000_000_000;

/// A dummy sent 100 ms after `T` by our clock (the exchange's is 2 ms ahead), answered `round` ms later.
fn dummy(moment: &str, why: &str, stamp: i64, round: i64) -> String {
    let sent = (T + 100) * 1_000_000;
    let answer = sent + round * 1_000_000;
    format!(
        "AUSDT\tSHORT\t{moment}\t{why}\t{T}\t{sent}\t2000000\t{stamp}\t{stamp}\t{answer}\t1\texpired\t0\n"
    )
}

#[test]
fn waits_by_how_busy_the_coin_was() {
    let mut text = String::from("coin\tside\n");
    // calm: a round trip of 4 ms, the exchange done 4 ms after the send on its scale
    text += &dummy("stick", "-", T + 104, 4);
    text += &dummy("bounce", "-", T + 113, 4);
    text += &dummy("stick", "coin pace", 0, 0);
    let mut prints = String::new();
    for id in 0..12 {
        prints += &format!("p\t0\tBUSDT\t{}\t0\t0\t100\t1\t{id}\t0\n", T + 102);
    }
    let orders = format!(
        r#"{{"symbol":"BUSDT","clientOrderId":"r1-1","status":"FILLED","side":"SELL","positionSide":"LONG","timeInForce":"GTC","price":"0","avgPrice":"1","executedQty":"1","time":{},"updateTime":{}}}"#,
        T + 104,
        T + 110
    );
    // the account's list has the dummies too: no real order
    let of_dummy = format!(
        r#"{{"symbol":"BUSDT","clientOrderId":"d1-1","status":"EXPIRED","side":"SELL","positionSide":"SHORT","timeInForce":"IOC","price":"1.03","avgPrice":"0","executedQty":"0","time":{},"updateTime":{}}}"#,
        T + 104,
        T + 104
    );
    let orders = format!("{orders}\n{of_dummy}\n");
    let table = table(&text, &prints, &orders, None).unwrap();
    assert_eq!(
        table,
        "calm round trip 4.00 ms\n\
         kind\tprints_10ms\tn\twait_p50_ms\twait_p90_ms\twait_max_ms\n\
         stick\t0-10\t1\t0.00\t0.00\t0.00\n\
         bounce\t0-10\t1\t9.00\t9.00\t9.00\n\
         real exit\t10-50\t1\t6.00\t6.00\t6.00\n\
         not in the table: coin pace 1\n"
    );
}
