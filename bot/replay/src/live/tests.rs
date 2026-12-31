use alpha_bot::types::{Side, E8};

use super::*;
use crate::rows::NoTape;

const DAY: i64 = 20_000;

fn row(kind: RowKind, coin: &str, ms: i64) -> Row {
    Row {
        grid: 0,
        coin: coin.to_string(),
        side: Side::Long,
        kind,
        ms,
        price: 2 * E8,
        coins: 100 * E8,
        attempt: 1,
        send_ms: ms,
        step: 1000,
        lot: E8,
        usd: 0,
        flags: String::new(),
    }
}

fn send(coin: &str, ms: i64) -> Row {
    row(RowKind::Send, coin, ms)
}

/// Two sends in every third hour of the day, and a refusal of our replay.
fn table() -> Vec<Row> {
    let mut all: Vec<Row> = (0..8)
        .flat_map(|k| {
            let at = DAY * DAY_MS + k * 3 * 3_600_000;
            [send("AUSDT", at + 5_000), send("BUSDT", at + 1_800_000)]
        })
        .collect();
    let mut no = row(RowKind::NoSend, "CUSDT", DAY * DAY_MS + 3_600_000);
    no.flags = "NotOurs".to_string();
    all.push(no);
    all
}

fn read(table: &[Row], harm: Harm) -> Record {
    let (sends, events) = made(table, DAY, harm);
    Record::read(&[sends], &[events], &[]).unwrap()
}

const NONE: Harm = Harm {
    drop: 99,
    spoil: 99,
    hour: 48,
};

#[test]
fn a_made_record_shows_the_three_harms_and_nothing_else() {
    let harm = Harm {
        drop: 2,
        spoil: 5,
        hour: 12,
    };
    let record = read(&table(), harm);
    let out = compare_replay(&table(), &record, DAY, &mut NoTape);
    assert_eq!(out.count(|v| *v == Verdict::Equal), 12);
    assert_eq!(out.unexplained(), 2, "{}", out.text("replay"));
    assert_eq!(out.count(|v| *v == Verdict::Deaf("down".to_string())), 2);
    assert_eq!(out.refused_alike, 1);
    assert_eq!(record.ran(DAY), (23 * 60, 1));
    let engine: Vec<Row> = table()
        .into_iter()
        .filter(|r| r.kind == RowKind::Send)
        .collect();
    let out = compare_engine(&engine, &table(), &record, &mut NoTape);
    assert_eq!(out.unexplained(), 2);
}

#[test]
fn a_record_that_refuses_everything_is_unexplained() {
    for why in [
        "Busy",
        "NoRoom",
        "Off",
        "NotOurs",
        "NotTraded",
        "Late",
        "Blind",
    ] {
        let mut record = read(&table(), NONE);
        let sends = std::mem::take(&mut record.sends);
        record.kept.extend(sends.iter().map(|s| Kept {
            side: s.side,
            ms: s.ms,
            price: s.price,
            why: why.to_string(),
        }));
        let out = compare_replay(&table(), &record, DAY, &mut NoTape);
        assert_eq!(out.unexplained(), 16, "{why}");
    }
}

#[test]
fn not_crypto_is_named_for_lynusdt_alone() {
    let at = DAY * DAY_MS + 3_600_000;
    let table = [send("LYNUSDT", at), send("AUSDT", at + 10)];
    let mut record = read(&table, NONE);
    let sends = std::mem::take(&mut record.sends);
    record.kept.extend(sends.iter().map(|s| Kept {
        side: s.side,
        ms: s.ms,
        price: s.price,
        why: "NotCrypto".to_string(),
    }));
    let out = compare_replay(&table, &record, DAY, &mut NoTape);
    assert_eq!(out.unexplained(), 1, "{}", out.text("replay"));
}

#[test]
fn no_room_is_named_only_where_the_open_lots_fill_the_500() {
    let at = DAY * DAY_MS + 3_600_000;
    // 200 $ filled and open, 200 $ more, then 200 $ that do not fit
    let table = [
        send("AUSDT", at),
        row(RowKind::Fill, "AUSDT", at + 5),
        send("BUSDT", at + 10),
        row(RowKind::Fill, "BUSDT", at + 15),
        send("CUSDT", at + 20),
    ];
    let mut table = table.to_vec();
    table[1].send_ms = at;
    table[3].send_ms = at + 10;
    let mut record = read(&table, NONE);
    let kept = record.sends.pop().unwrap();
    record.kept.push(Kept {
        side: kept.side,
        ms: kept.ms,
        price: kept.price,
        why: "NoRoom".to_string(),
    });
    let out = compare_replay(&table, &record, DAY, &mut NoTape);
    assert_eq!(out.unexplained(), 0, "{}", out.text("replay"));
    // the same word with one lot open is not a name
    record.sends.remove(1);
    let out = compare_replay(
        &[table[0].clone(), table[1].clone(), table[4].clone()],
        &record,
        DAY,
        &mut NoTape,
    );
    assert_eq!(out.unexplained(), 1);
}

#[test]
fn a_send_equal_to_the_backtests_while_down_or_warming_up_is_an_error() {
    let at = DAY * DAY_MS + 12 * 3_600_000;
    let table = [send("AUSDT", at)];
    let (sends, events) = made(&table, DAY, NONE);
    for (stop, start) in [(at - 600_000, at + 600_000), (at - 900_000, at - 300_000)] {
        let mut lines =
            format!("{stop}000000\tunit stopped\tx\n{start}000000\tstart\tpid 9 commit abc\n");
        for l in events.lines() {
            let ms = l.split_once('\t').unwrap().0.parse::<i64>().unwrap() / 1_000_000;
            if !(stop..start).contains(&ms) {
                lines += l;
                lines.push('\n');
            }
        }
        let record = Record::read(std::slice::from_ref(&sends), &[lines], &[]).unwrap();
        let out = compare_replay(&table, &record, DAY, &mut NoTape);
        assert_eq!(out.unexplained(), 1, "{}", out.text("replay"));
    }
}

#[test]
fn silences_and_the_240_minutes_have_their_own_clock() {
    let at = DAY * DAY_MS;
    let ns = |t: i64| format!("{t}000000");
    let mut events = format!("{}\tstart\tpid 1 commit abc\n", ns(at));
    for k in 1..200 {
        let silences = if k < 100 { 0 } else { 3 };
        let _ = writeln!(
            events,
            "{}\tcoins\tCensus {{ coins: 9, open: 8, minutes: 1, silences: {silences} }}",
            ns(at + k * MINUTE_MS)
        );
    }
    let record = Record::read(&[], &[events], &[]).unwrap();
    // off the list: its step is 1 % of the price
    let mut still = send("AUSDT", at + 50 * MINUTE_MS);
    still.step = 2_000_000;
    let listed_long = send("BUSDT", at + 50 * MINUTE_MS);
    let after_silence = send("BUSDT", at + 101 * MINUTE_MS);
    let table = [still, listed_long, after_silence];
    let out = compare_replay(&table, &record, DAY, &mut NoTape);
    let got: Vec<&Verdict> = out.items.iter().map(|i| &i.verdict).collect();
    assert_eq!(
        got,
        [
            &Verdict::Deaf("240 minutes".to_string()),
            &Verdict::Unexplained("only the backtest".to_string()),
            &Verdict::Deaf("silence".to_string()),
        ]
    );
}

#[test]
fn the_total_is_a_line_a_day_and_build_and_counts_toward_100() {
    let record = read(&table(), NONE);
    let replay = compare_replay(&table(), &record, DAY, &mut NoTape);
    let engine = compare_engine(&table()[..16], &table(), &record, &mut NoTape);
    let lines = count_lines("2027-01-02", &record, &engine, &replay);
    assert_eq!(lines.len(), 1);
    let text = with_day("", "2027-01-02", lines.clone());
    let text = with_day(&text, "2027-01-02", lines);
    let said = total(&text).unwrap();
    assert!(said.contains("count toward 100: 16; left: 84"), "{said}");
    assert!(!said.contains("STOPS"));
}

#[test]
fn an_exact_two_per_cent_beside_our_replay_is_name_7() {
    let at = DAY * DAY_MS + 3_600_000;
    let mut ours = vec![send("AUSDT", at)];
    ours[0].flags = "on2".to_string();
    let record = read(&ours, NONE);
    let out = compare_engine(&[send("AUSDT", at + 3)], &ours, &record, &mut NoTape);
    assert_eq!(out.unexplained(), 0, "{}", out.text("engine"));
}
