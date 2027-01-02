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

#[test]
fn trigger_dummies_by_the_crowd_before_the_touch() {
    let head = "coin\tside\tblow_bps\twhy\tsig_ms\tsent_ns\toffset_ns\ttrigger_e8\tlimit_e8\tqty_e8\treply_ns\tnew_ms\tnew_ns\ttouch_ms\ttouch_heard_ns\ttriggered_ms\ttriggered_ns\torder_ms\texpired_ms\texpired_ns\tstatus\tcode\tcancel_code\tprints_10ms\treading\n";
    let sent = T * 1_000_000;
    // taken 4 ms after the send, touched 1 s later, in the engine 7 ms after the touch
    let line = |why: &str, new: i64, touch: i64, order: i64, status: &str, reading: &str| {
        format!(
            "AUSDT\tLONG\t420\t{why}\t{T}\t{sent}\t0\t1\t1\t1\t0\t{new}\t0\t{touch}\t0\t{order}\t0\t{order}\t0\t0\t{status}\t0\t0\t5\t{reading}\n"
        )
    };
    let mut text = head.to_string();
    text += &line("-", T + 6, T + 1_000, T + 1_007, "expired", "crowd");
    text += &line("-", T + 5, 0, 0, "canceled", "-");
    text += &line("trigger too near", 0, 0, 0, "-", "-");
    // an ordinary dummy of the same coin at the bounce: sent 1 s later, done 11 ms after by the exchange
    let at = (T + 1_001) * 1_000_000;
    let shots = format!(
        "AUSDT\tSHORT\tbounce\t-\t{T}\t{at}\t0\t{}\t{}\t0\t1\texpired\t0\n",
        T + 1_012,
        T + 1_012
    );
    let table = triggers(&text, &shots, "", Some(2_000)).unwrap();
    assert_eq!(
        table,
        "trigger dummies (calm round trip 2.00 ms)\n\
         reading\tn\tnew_p50_ms\tnew_p90_ms\tnew_max_ms\ttriggered_n\tengine_p50_ms\tengine_p90_ms\tengine_max_ms\n\
         crowd\t1\t5.00\t5.00\t5.00\t1\t7.00\t7.00\t7.00\n\
         -\t1\t4.00\t4.00\t4.00\t0\t-\t-\t-\n\
         pairs of one bounce: 1\ta new order's door wait p50 p90 max 10.00\t10.00\t10.00\tafter a trigger 7.00\t7.00\t7.00\n\
         sent and not: expired 1\n\
         sent and not: never triggered 1\n\
         sent and not: trigger too near 1\n"
    );
}

#[test]
fn a_crowd_dummy_stands_in_its_band_by_the_records_last_column() {
    let line = |aggs: u32| dummy("crowd", "-", T + 104, 4).replace('\n', &format!("\t{aggs}\n"));
    let text = line(295) + &line(660) + &line(661);
    let table = table(&text, "", "", None).unwrap();
    assert!(table.contains("\ncrowd\taggs 295-660\t2\t"), "{table}");
    assert!(table.contains("\ncrowd\taggs 661+\t1\t"), "{table}");
}
