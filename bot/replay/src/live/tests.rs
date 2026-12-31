use alpha_bot::types::{Side, E8};

use super::*;

const DAY: i64 = 20_000;

fn send(coin: &str, ms: i64) -> Row {
    Row {
        grid: 0,
        coin: coin.to_string(),
        side: Side::Long,
        kind: RowKind::Send,
        ms,
        price: 2 * E8,
        coins: E8,
        attempt: 1,
        send_ms: ms,
        step: 1000,
        lot: E8,
        usd: 0,
        flags: String::new(),
    }
}

/// Two sends in every third hour of the day.
fn table() -> Vec<Row> {
    (0..8)
        .flat_map(|k| {
            let at = DAY * DAY_MS + k * 3 * 3_600_000;
            [send("AUSDT", at + 5_000), send("BUSDT", at + 1_800_000)]
        })
        .collect()
}

#[test]
fn a_made_record_shows_the_three_harms_and_nothing_else() {
    let harm = Harm {
        drop: 2,
        spoil: 5,
        hour: 12,
    };
    let (sends, events) = made(&table(), DAY, harm);
    let record = Record::read(&[sends], &[events]).unwrap();
    let out = compare(&table(), None, &record);
    assert_eq!((out.backtest, out.live, out.equal), (16, 13, 12));
    assert_eq!(out.unexplained.len(), 2, "{:?}", out.unexplained);
    assert!(out.unexplained[0].starts_with("price: backtest BUSDT"));
    assert!(out.unexplained[1].starts_with("only the backtest: AUSDT"));
    assert_eq!(out.deaf["down"].len(), 2);
    assert!(out.named.is_empty());
    assert_eq!(record.ran(DAY), (23 * 60, 1));
}

#[test]
fn the_live_programs_own_refusals_and_blind_times_are_named() {
    let at = DAY * DAY_MS;
    let ms = |k: i64| at + k * 1_000_000;
    let ns = |t: i64| t * 1_000_000;
    let mut events = format!("{}\tstart\tpid 1\n", ns(at));
    for k in 1..300 {
        let _ = writeln!(events, "{}\tcoins\tCensus {{}}", ns(at + k * MINUTE_MS));
    }
    for (k, why) in [(2, "NoRoom"), (3, "Blind")] {
        let _ = writeln!(
            events,
            "{}\tnote\tBounce {{ coin: Coin(1), side: Long, sig_ms: {}, reference: 1, extreme: {}, sent: Err({why}) }}",
            ns(ms(k)),
            ms(k),
            2 * E8
        );
    }
    let _ = writeln!(
        events,
        "{}\tblind\tAUSDT\tsig_ms {}\tSome(WarmUp {{ left_s: 4 }})",
        ns(ms(3)),
        ms(3)
    );
    let _ = writeln!(events, "{}\thole\tAUSDT\t3 ids lost", ns(ms(4)));
    let table = [
        send("AUSDT", at + 500_000),
        send("AUSDT", ms(2)),
        send("AUSDT", ms(3)),
        send("AUSDT", ms(4) - 1_000),
        send("BUSDT", ms(4)),
    ];
    let record = Record::read(&[], &[events]).unwrap();
    let out = compare(&table, None, &record);
    assert_eq!(total(&out.named), 1);
    assert_eq!(
        reasons(&out.deaf),
        "blind Some(WarmUp { left_s: 4 })=1; lost prints of the coin=1; warm-up after a start=1"
    );
    assert_eq!(out.unexplained.len(), 1);
}

#[test]
fn an_exact_two_per_cent_beside_our_replay_is_name_7() {
    let at = DAY * DAY_MS + 3_600_000;
    let mut ours = vec![send("AUSDT", at)];
    ours[0].flags = "on2".to_string();
    let (sends, events) = made(
        &ours,
        DAY,
        Harm {
            drop: 9,
            spoil: 9,
            hour: 5,
        },
    );
    let record = Record::read(&[sends], &[events]).unwrap();
    let out = compare(&[send("AUSDT", at + 3)], Some(&ours), &record);
    assert_eq!((out.unexplained.len(), total(&out.named)), (0, 1));
}
