use alpha_bot::types::{Side, E8};

use super::*;
use crate::grid::{Change, Grid};
use crate::rows::NoTape;

/// A store that holds a silence wherever it is asked, and nothing else.
struct Hush;

impl Tape for Hush {
    fn range(&mut self, _: &str, _: i64, _: i64) -> Option<(i64, i64)> {
        None
    }
    fn whole_before(&mut self, _: &str, _: i64) -> Option<bool> {
        None
    }
    fn first_from(&mut self, _: &str, _: i64) -> Option<i64> {
        None
    }
    fn silent(&mut self, _: i64, _: i64) -> Option<bool> {
        Some(true)
    }
}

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

/// A send of our replay: the order at 2, the blow it stands on named beside it.
fn send(coin: &str, ms: i64) -> Row {
    let mut r = row(RowKind::Send, coin, ms);
    r.flags = format!("ext:{}", rows::fixed(2 * E8));
    r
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
    let (sends, events, rows) = made(table, DAY, harm);
    Record::read(&[sends], &[events], &[rows]).unwrap()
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
    let out = compare_replay(&table(), &record, DAY, &mut NoTape, None);
    assert_eq!(out.count(|v| *v == Verdict::Equal), 12);
    assert_eq!(out.unexplained(), 2, "{}", out.text("replay"));
    assert_eq!(out.count(|v| *v == Verdict::Deaf("down".to_string())), 2);
    assert_eq!(out.refused_alike, 1);
    assert_eq!(record.ran(DAY), (23 * 60, 1));
    let engine: Vec<Row> = table()
        .into_iter()
        .filter(|r| r.kind == RowKind::Send)
        .collect();
    let out = compare_engine(&engine, &table(), &record, &mut NoTape, None);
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
            extreme: s.extreme,
            why: why.to_string(),
        }));
        let out = compare_replay(&table(), &record, DAY, &mut NoTape, None);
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
        extreme: s.extreme,
        why: "NotCrypto".to_string(),
    }));
    let out = compare_replay(&table, &record, DAY, &mut NoTape, None);
    assert_eq!(out.unexplained(), 1, "{}", out.text("replay"));
}

/// A day whose record has two lists and a wake: each blow is judged by the list in force at its own ms, and with no list
/// said the whole pool is in.
#[test]
fn a_day_of_two_lists_is_judged_by_each_in_its_time() {
    let at = DAY * DAY_MS;
    let events = format!(
        "{s}000000\tstart\tpid 1 commit abc\n\
         {a}000000\tleft out\tday=2026-12-31\tnames=AUSDT,LYNUSDT\tadded=AUSDT\tdropped=\n\
         {w}000000\twake\tAUSDT\t2 % within 60 s: 1 to 1.02\n\
         {b}000000\tleft out\tday=2027-01-01\tnames=BUSDT,LYNUSDT\tadded=BUSDT\tdropped=\n\
         {r}000000\tstart\tpid 2 commit abc\n",
        s = at + 1,
        a = at + 1_000,
        w = at + 2_000,
        b = at + 3_000,
        r = at + 4_000,
    );
    let record = Record::read(&[], &[events], &[]).unwrap();
    let out = |coin: &str, ms: i64| record.left_out(coin, at + ms);
    assert!(!out("AUSDT", 999) && out("AUSDT", 1_000) && out("AUSDT", 1_999));
    assert!(!out("AUSDT", 2_000) && !out("BUSDT", 2_999));
    assert!(out("BUSDT", 3_000) && !out("AUSDT", 3_000));
    assert!(!out("BUSDT", 4_000), "a start says nothing of the list");
    assert!(out("LYNUSDT", 0));
    assert_eq!(record.back_at("AUSDT", at + 2_500), Some(at + 2_000));
    assert_eq!(record.back_at("BUSDT", at + 4_500), None);
    assert!(record.out_all_day(DAY).is_empty());
}

#[test]
fn a_left_out_coin_is_named_and_a_live_send_on_it_is_not() {
    let at = DAY * DAY_MS + 3_600_000;
    let table = [send("LYNUSDT", at), send("AUSDT", at + 10)];
    let mut record = read(&table, NONE);
    let out = compare_replay(&table, &record, DAY, &mut NoTape, None);
    assert_eq!(out.unexplained(), 1, "{}", out.text("replay"));
    record.sends.remove(0);
    let out = compare_replay(&table, &record, DAY, &mut NoTape, None);
    assert_eq!(out.unexplained(), 0, "{}", out.text("replay"));
    assert!(out.text("replay").contains("left out of the live pool"));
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
    let (sends, events, rows) = made_by(&table, DAY, NONE, false);
    let mut record = Record::read(&[sends], &[events], &[rows]).unwrap();
    let kept = record.sends.pop().unwrap();
    record.kept.push(Kept {
        side: kept.side,
        ms: kept.ms,
        extreme: kept.extreme,
        why: "NoRoom".to_string(),
    });
    let out = compare_replay(&table, &record, DAY, &mut NoTape, None);
    assert_eq!(out.unexplained(), 0, "{}", out.text("replay"));
    // the same word with one lot open is not a name
    record.sends.remove(1);
    let out = compare_replay(
        &[table[0].clone(), table[1].clone(), table[4].clone()],
        &record,
        DAY,
        &mut NoTape,
        None,
    );
    assert_eq!(out.unexplained(), 1);
}

#[test]
fn a_send_equal_to_the_backtests_while_down_or_warming_up_is_an_error() {
    let at = DAY * DAY_MS + 12 * 3_600_000;
    let table = [send("AUSDT", at)];
    let (sends, events, rows) = made(&table, DAY, NONE);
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
        let rows = std::slice::from_ref(&rows);
        let record = Record::read(std::slice::from_ref(&sends), &[lines], rows).unwrap();
        let out = compare_replay(&table, &record, DAY, &mut NoTape, None);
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
    // the bot's own notes of the three blows: off the list its word is `Blind`
    let note = |t: i64, why: &str| {
        let p = 2 * E8;
        format!(
            "{}\tnote\tBounce {{ coin: Coin(0), side: Long, sig_ms: {t}, reference: {p}, extreme: {p}, sent: Err({why}) }}\n",
            ns(t)
        )
    };
    let noted = |why: &str| {
        let mut all = events.clone();
        all.push_str(&note(at + 50 * MINUTE_MS, why));
        Record::read(&[], &[all], &[]).unwrap()
    };
    let record = noted("Blind");
    // off the list: its step is 1 % of the price
    let mut still = send("AUSDT", at + 50 * MINUTE_MS);
    still.step = 2_000_000;
    let listed_long = send("BUSDT", at + 50 * MINUTE_MS);
    let after_silence = send("BUSDT", at + 101 * MINUTE_MS);
    let table = [still, listed_long, after_silence];
    let read = |record: &Record, tape: &mut dyn Tape| -> Vec<Verdict> {
        let out = compare_replay(&table, record, DAY, tape, None);
        out.items.iter().map(|i| i.verdict.clone()).collect()
    };
    // any other word of the bot wins and is said; with no note it is the backtest's alone
    let late = read(&noted("Late"), &mut Hush);
    assert_eq!(
        late.first(),
        Some(&Verdict::Unexplained(
            "the live core refused it: Late".to_string()
        ))
    );
    let silent = Record::read(&[], std::slice::from_ref(&events), &[]).unwrap();
    assert_eq!(
        read(&silent, &mut Hush).first(),
        Some(&Verdict::Unexplained("only the backtest".to_string()))
    );
    let verdicts = |tape: &mut dyn Tape| read(&record, tape);
    let deaf = |why: &str| Verdict::Deaf(why.to_string());
    let alone = Verdict::Unexplained("only the backtest".to_string());
    assert_eq!(
        verdicts(&mut Hush),
        [deaf("240 minutes"), alone.clone(), deaf("silence (store)")]
    );
    // the record's word of a silence the store does not hold is nothing
    assert_eq!(
        verdicts(&mut NoTape),
        [deaf("240 minutes"), alone.clone(), alone]
    );
}

fn all_named() -> BTreeSet<String> {
    named_builds("made\tthe test's build\n")
}

#[test]
fn the_total_counts_from_its_start_and_named_builds_alone() {
    let record = read(&table(), NONE);
    let replay = compare_replay(&table(), &record, DAY, &mut NoTape, None);
    let engine = compare_engine(&table()[..16], &table(), &record, &mut NoTape, None);
    let count = |old: &str| {
        let from = since(old).unwrap().0;
        let lines = count_lines("2027-01-02", from, &record, &engine, &replay);
        with_day(old, "2027-01-02", from, lines)
    };
    let start = with_start("", DAY * DAY_MS, "made", "the first").unwrap();
    let text = count(&count(&start));
    let said = total(&text, &all_named()).unwrap();
    assert!(said.contains("count toward 100: 16; left: 84"), "{said}");
    assert!(!said.contains("STOPS"));
    let said = total(&text, &BTreeSet::new()).unwrap();
    assert!(said.contains("count toward 100: 0; left: 100"), "{said}");
    assert!(said.contains("build made is not named"), "{said}");
    // a new start in the middle of the day: the old lines stay, its own count begins there
    let noon = DAY * DAY_MS + 12 * 3_600_000;
    let again = count(&with_start(&text, noon, "made", "a fault in the record").unwrap());
    assert!(again.contains(&format!("2027-01-02\t{}\t", DAY * DAY_MS)));
    let said = total(&again, &all_named()).unwrap();
    assert!(said.contains("count toward 100: 8; left: 92"), "{said}");
    assert!(with_start(&again, noon, "made", "again").is_err());
    assert!(with_start(&again, noon + 1, "made", " ").is_err());
}

#[test]
fn a_day_with_over_a_tenth_not_listened_to_does_not_count() {
    let harm = Harm {
        drop: 99,
        spoil: 99,
        hour: 12,
    };
    let record = read(&table(), harm);
    let replay = compare_replay(&table(), &record, DAY, &mut NoTape, None);
    let engine = compare_engine(&table()[..16], &table(), &record, &mut NoTape, None);
    let start = with_start("", DAY * DAY_MS, "made", "the first").unwrap();
    let lines = count_lines("2027-01-02", DAY * DAY_MS, &record, &engine, &replay);
    let said = total(
        &with_day(&start, "2027-01-02", DAY * DAY_MS, lines),
        &all_named(),
    )
    .unwrap();
    assert!(
        said.contains("not counted, 2 of 16 sends not listened to (12 %)"),
        "{said}"
    );
    assert!(said.contains("count toward 100: 0; left: 100"), "{said}");
}

#[test]
fn the_size_is_judged_when_money_is_asked() {
    let at = DAY * DAY_MS + 3_600_000;
    let table = [send("AUSDT", at)];
    let money = Some(Money { order_usd: None });
    let judge = |change: fn(&mut Sent)| {
        let mut record = read(&table, NONE);
        record.sends.iter_mut().for_each(change);
        let asked = compare_replay(&table, &record, DAY, &mut NoTape, money).unexplained();
        let not = compare_replay(&table, &record, DAY, &mut NoTape, None).unexplained();
        (asked, not)
    };
    assert_eq!(judge(|_| {}), (0, 0));
    assert_eq!(judge(|s| (s.full, s.sent) = (None, None)), (1, 0));
    assert_eq!(judge(|s| s.sent = s.sent.map(|v| v * 10)), (1, 0));
    assert_eq!(judge(|s| s.sent = s.sent.map(|v| v / 2)), (1, 0));
}

#[test]
fn a_lot_that_does_not_close_is_a_line_of_its_own_and_takes_no_room_by_its_rows() {
    let at = DAY * DAY_MS + 3_600_000;
    let mut ours = vec![
        send("AUSDT", at),
        row(RowKind::Fill, "AUSDT", at + 5),
        row(RowKind::Exit, "AUSDT", at + 9),
        send("BUSDT", at + 1_000),
    ];
    (ours[1].send_ms, ours[2].send_ms) = (at, at);
    let mut record = read(&ours, NONE);
    let later = record.sends.pop().unwrap();
    record.kept.push(Kept {
        side: later.side,
        ms: later.ms,
        extreme: later.extreme,
        why: "NoRoom".to_string(),
    });
    // the bot's rows: the first lot stands, three times over
    let mut stuck = ours[1].clone();
    stuck.coins *= 3;
    record.rows = vec![ours[0].clone(), stuck];
    let out = compare_replay(&ours, &record, DAY, &mut NoTape, None);
    let why: Vec<&Verdict> = out
        .items
        .iter()
        .map(|i| &i.verdict)
        .filter(|v| matches!(v, Verdict::Unexplained(_)))
        .collect();
    assert_eq!(out.unexplained(), 2, "{why:?}");
}

#[test]
fn a_hole_counts_only_where_the_archive_holds_what_the_bot_lacks() {
    let at = DAY * DAY_MS + 3_600_000;
    let table = [send("AUSDT", at), send("AUSDT", at + 30_000)];
    let (sends, events, rows) = made(&table, DAY, NONE);
    // the second send is gone, a hole is claimed, the first send's window jumps from id 10 to id 14
    let head: Vec<&str> = sends.lines().take(2).collect();
    let prints = format!(
        "p\t0\tAUSDT\t{a}\t0\t1\t1\t1\t10\t1\np\t0\tAUSDT\t{b}\t0\t1\t1\t1\t14\t1\n",
        a = at + 10_000,
        b = at + 25_000,
    );
    let sends = format!("{}\n{prints}", head.join("\n"));
    let events = format!("{events}{}000000\thole\tAUSDT\t3 ids lost\n", at + 27_000);
    let mut record = Record::read(&[sends], &[events], &[rows]).unwrap();
    let got = |r: &Record| compare_replay(&table, r, DAY, &mut NoTape, None).unexplained();
    assert_eq!(got(&record), 1);
    record.archive("AUSDT", "1,2.0,1.0,11,13,1,true\n").unwrap();
    assert_eq!(got(&record), 0);
}

/// The program's own line of a closed hole takes a missed send out only where the archive holds both its ends and ids between.
#[test]
fn a_written_hole_is_proven_by_the_archive_alone() {
    let at = DAY * DAY_MS + 3_600_000;
    let table = [send("AUSDT", at), send("AUSDT", at + 30_000)];
    let (sends, events, rows) = made(&table, DAY, NONE);
    let head: Vec<&str> = sends.lines().take(2).collect();
    let (a, b) = (at + 28_000, at + 30_000);
    let archive = format!("id,price,qty,quote_qty,time,is_buyer_maker\n10,2.0,1,2,{a},true\n12,2.0,1,2,{a},true\n14,2.5,1,2,{b},true\n");
    let line = |coin: &str, from: i64, to: i64, to_ms: i64| {
        format!(
            "{events}{b}000000\thole\t{coin} from={from} from_ms={a} from_px=200000000 to={to} to_ms={to_ms} to_px=250000000 lost={}\n",
            to - from - 1
        )
    };
    let got = |events: String| {
        let mut r =
            Record::read(&[head.join("\n")], &[events], std::slice::from_ref(&rows)).unwrap();
        r.archive("AUSDT", &archive).unwrap();
        r.archive("BUSDT", &archive.replace(",2.5,", ",3.0,"))
            .unwrap();
        let out = compare_replay(&table, &r, DAY, &mut NoTape, None);
        let proven = out.count(|v| *v == Verdict::Deaf("hole proven".to_string()));
        (proven, out.unexplained())
    };
    assert_eq!(got(line("AUSDT", 10, 14, b)), (1, 0));
    // an end that is not in the archive, a span doubled, no id between, another coin
    assert_eq!(got(line("AUSDT", 11, 14, b)), (0, 1));
    assert_eq!(got(line("AUSDT", 10, 14, b + 2_000)), (0, 1));
    assert_eq!(got(line("AUSDT", 10, 11, b)), (0, 1));
    assert_eq!(got(line("BUSDT", 10, 14, b)), (0, 1));
}

/// The line the program itself writes for a closed hole (`bot/live`, the same values as its own test) is read and proven.
/// The program's sockets are unix's, so the test is too.
#[test]
#[cfg(unix)]
fn the_programs_hole_line_is_the_readers() {
    let at = DAY * DAY_MS + 3_600_000;
    let table = [send("AUSDT", at)];
    let (sends, events, rows) = made(&table, DAY, NONE);
    let head: Vec<&str> = sends.lines().take(1).collect();
    let (from, to) = ((7, at - 20, 150_000_000), (10, at, 150_000_000));
    let line = alpha_bot_live::disk::hole_line(at * 1_000_000, "AUSDT", from, to);
    assert!(line.contains("from_px=1.50000000"), "{line}");
    let events = format!("{events}{line}\n");
    let mut r = Record::read(&[head.join("\n")], &[events], &[rows]).unwrap();
    let archive: String = (7..=10)
        .map(|id| format!("{id},1.5,1,1,{},true\n", if id < 10 { at - 20 } else { at }))
        .collect();
    r.archive("AUSDT", &archive).unwrap();
    let out = compare_replay(&table, &r, DAY, &mut NoTape, None);
    assert_eq!(
        out.count(|v| *v == Verdict::Deaf("hole proven".to_string())),
        1
    );
    assert_eq!(out.unexplained(), 0);
}

/// Every send made is held to the 500 $, the price and the record's own lines.
#[test]
fn a_made_send_is_held_to_the_room_the_price_and_the_line() {
    let at = DAY * DAY_MS + 3_600_000;
    // 200 $ each, the lots open: the third has no room
    let mut table = Vec::new();
    for (n, coin) in ["AUSDT", "BUSDT", "CUSDT"].into_iter().enumerate() {
        let ms = at + i64::try_from(n).unwrap() * 10_000;
        table.push(send(coin, ms));
        let mut fill = row(RowKind::Fill, coin, ms + 8);
        fill.send_ms = ms;
        table.push(fill);
    }
    let run = |keeps: bool| {
        let (sends, events, rows) = made_by(&table, DAY, NONE, keeps);
        let r = Record::read(&[sends], &[events], &[rows]).unwrap();
        let out = compare_replay(&table, &r, DAY, &mut NoTape, None);
        (out.room.unwrap(), out.unexplained())
    };
    assert_eq!(run(true), ((1, 0), 0));
    assert_eq!(run(false), ((1, 1), 1));

    let table = [send("AUSDT", at)];
    let (sends, events, rows) = made(&table, DAY, NONE);
    let got = |sends: &str, rows: Vec<Row>| {
        let mut r = Record::read(&[sends.to_string()], std::slice::from_ref(&events), &[]).unwrap();
        r.rows = rows;
        r.of_day(DAY);
        compare_replay(&table, &r, DAY, &mut NoTape, None).unexplained()
    };
    let clean = rows::read(&rows).unwrap();
    assert_eq!(got(&sends, clean.clone()), 0);
    let mut moved = clean.clone();
    moved[0].price += moved[0].step;
    assert_eq!(got(&sends, moved), 1);
    assert_eq!(got(&sends, Vec::new()), 1);
    // a stray stamp, a line cut short, another first word
    let line = sends.lines().nth(1).unwrap();
    for bad in [
        line.replace(&format!("{at}000000"), "0"),
        line.replace(&format!("{at}"), &format!("{}", at - 2 * DAY_MS)),
        "send\t0\tAUSDT".to_string(),
        "sent\t0".to_string(),
    ] {
        assert_eq!(got(&format!("{sends}{bad}\n"), clean.clone()), 1, "{bad}");
    }
}

/// A new start loses neither the unexplained of the count before nor a day nobody compared.
#[test]
fn the_total_says_what_a_new_start_left_behind() {
    let line = |date: &str, from: i64, build: &str, bad: usize| {
        format!("{date}\t{from}\t{build}\t1\t1\t1\t0\t0\t{bad}\t0\t1\t-\t-\n")
    };
    // 2026-04-14 and 2026-04-17
    let (one, two) = (20_557 * DAY_MS, 20_560 * DAY_MS);
    let mut text = with_start("", one, "abc", "first").unwrap();
    text += &line("2026-04-14", one, "abc", 2);
    text = with_start(&text, two, "abc", "again").unwrap();
    text += &line("2026-04-17", two, "xyz", 0);
    let said = total(&text, &named_builds("abc\tone")).unwrap();
    assert!(
        said.contains("a count was closed with 2 unexplained"),
        "{said}"
    );
    assert!(said.contains("day 2026-04-15 left out"), "{said}");
    assert!(said.contains("day 2026-04-16 left out"), "{said}");
    assert!(
        said.contains("STEP (a) STOPS: build xyz is not named"),
        "{said}"
    );
}

/// The dry run's own files of 31 December, from the count's start: 13 sends, the lots' rows beside them.
#[test]
fn the_programs_own_record_reads_back_with_extreme_beside_extreme() {
    const FROM: i64 = 1_798_750_172_441;
    let sends = include_str!("real/sends-2026-12-31.tsv").to_string();
    let events = include_str!("real/events-2026-12-31.log").to_string();
    let rows = include_str!("real/rows-2026-12-31.tsv").to_string();
    let mut record = Record::read(&[sends], &[events], &[rows]).unwrap();
    record.sends.retain(|s| s.ms >= FROM);
    record.kept.clear();
    assert_eq!(record.sends.len(), 13);
    assert_eq!(record.unused, Vec::<String>::new());
    // our rows as the replay writes them: the program's, with the blow of each send
    let ours: Vec<Row> = record
        .rows
        .iter()
        .cloned()
        .map(|mut r| {
            if r.kind == RowKind::Send {
                let s = record.sends.iter().find(|s| same(&r, s)).unwrap();
                // the order's price is the extreme's, by the step the rows name
                assert_eq!(
                    toward_extreme(r.side, s.extreme, r.step),
                    r.price,
                    "{}",
                    r.coin
                );
                r.flags = format!("ext:{}", rows::fixed(s.extreme));
            }
            r
        })
        .collect();
    let day = FROM / DAY_MS;
    let out = compare_replay(&ours, &record, day, &mut NoTape, None);
    assert_eq!(
        out.count(|v| *v == Verdict::Equal),
        13,
        "{}",
        out.text("replay")
    );
    assert_eq!(out.unexplained(), 0);
    let (again, ..) = made(&ours, day, NONE);
    let extremes = |text: &str| -> Vec<String> {
        let sent = text.lines().filter(|l| l.starts_with("send\t"));
        sent.filter_map(|l| after(l, "extreme ").map(str::to_string))
            .collect()
    };
    let all = extremes(include_str!("real/sends-2026-12-31.tsv"));
    assert_eq!(extremes(&again), all[1..]);
}

#[test]
fn an_exact_two_per_cent_beside_our_replay_is_name_7() {
    let at = DAY * DAY_MS + 3_600_000;
    let mut ours = vec![send("AUSDT", at)];
    ours[0].flags.push_str(" on2");
    let record = read(&ours, NONE);
    let out = compare_engine(&[send("AUSDT", at + 3)], &ours, &record, &mut NoTape, None);
    assert_eq!(out.unexplained(), 0, "{}", out.text("engine"));
}

#[test]
fn held_rows_are_printed_and_a_tick_that_is_not_the_exchanges_is_unexplained() {
    let at = DAY * DAY_MS + 3_600_000;
    let mut sent = send("AUSDT", at);
    sent.step = 150_000;
    let table = [sent];
    let (sends, events, rows) = made(&table, DAY, NONE);
    let mut theirs = rows::read(&rows).unwrap();
    // rounded by another step than ours, and the price that step gives
    theirs[0].step = 1_000;
    theirs[0].price = 2 * E8 + 100_000;
    let got = |ticks: &str| {
        let mut r = Record::read(
            std::slice::from_ref(&sends),
            std::slice::from_ref(&events),
            &[],
        )
        .unwrap();
        r.rows = theirs.clone();
        r.ticks(ticks).unwrap();
        r.of_day(DAY);
        // with no file the grid of the day's prints is the program's 1000
        compare_replay(&table, &r, DAY, &mut says(0), None).unexplained()
    };
    assert_eq!(got(""), 0);
    assert_eq!(got("AUSDT\t1000\n"), 0);
    // the record's rows name the 80 % step, not the tick: the price alone says which tick it was rounded by
    assert_eq!(got("AUSDT\t1000000\n"), 1);

    let mut r = Record::read(&[sends], &[events], &[]).unwrap();
    let mut no = row(RowKind::Held, "AUSDT", at);
    no.flags = "NoBook".to_string();
    r.rows = vec![row(RowKind::Held, "BUSDT", at - DAY_MS), no];
    let said = r.held_text(DAY);
    assert!(said.starts_with("held by the program: 1\n"), "{said}");
    assert!(said.contains("AUSDT") && said.contains("NoBook"), "{said}");
}

/// A store that says one thing of every coin's grid.
struct Says(Grid);

impl Tape for Says {
    fn grid(&mut self, _: &str, _: i64, tick: Option<i64>) -> Option<Grid> {
        let tick = tick.unwrap_or(self.0.day);
        Some(Grid { tick, ..self.0 })
    }
    fn range(&mut self, _: &str, _: i64, _: i64) -> Option<(i64, i64)> {
        None
    }
    fn whole_before(&mut self, _: &str, _: i64) -> Option<bool> {
        None
    }
    fn first_from(&mut self, _: &str, _: i64) -> Option<i64> {
        None
    }
}

/// A day of 1 000 prints on a grid of 1000, `off` of them off the saved tick.
fn says(off: usize) -> Says {
    Says(Grid {
        day: 1_000,
        off,
        prints: 1_000,
        ..Grid::default()
    })
}

/// A program that rounds by the replay's own step while the exchange's tick of the day is another: its price is ours, and wrong.
#[test]
fn a_price_by_our_step_and_not_by_the_saved_tick_is_unexplained() {
    let at = DAY * DAY_MS + 3_600_000;
    let mut sent = send("AUSDT", at);
    sent.price = toward_extreme(Side::Long, 2 * E8, sent.step);
    let table = [sent];
    let (sends, events, rows) = made(&table, DAY, NONE);
    let got = |ticks: &str| {
        let mut r = Record::read(
            std::slice::from_ref(&sends),
            std::slice::from_ref(&events),
            std::slice::from_ref(&rows),
        )
        .unwrap();
        r.ticks(ticks).unwrap();
        compare_replay(&table, &r, DAY, &mut NoTape, None).unexplained()
    };
    assert_eq!(got("AUSDT\t1000\n"), 0);
    assert_eq!(got("AUSDT\t1000000\n"), 1);
}

#[test]
fn a_day_with_no_tick_file_is_said_in_its_line_of_the_total() {
    let mut record = read(&table(), NONE);
    let start = with_start("", DAY * DAY_MS, "made", "the first").unwrap();
    let count = |record: &Record| {
        let replay = compare_replay(&table(), record, DAY, &mut NoTape, None);
        let engine = compare_engine(&table()[..16], &table(), record, &mut NoTape, None);
        let lines = count_lines("2027-01-02", DAY * DAY_MS, record, &engine, &replay);
        let text = with_day(&start, "2027-01-02", DAY * DAY_MS, lines);
        total(&text, &all_named()).unwrap()
    };
    let said = count(&record);
    assert!(
        said.contains("16 counted, 0 of 16 sends not listened to (0 %), NO TICK FILE"),
        "{said}"
    );
    assert!(said.contains("days with no tick file: 1"), "{said}");
    record.ticks("AUSDT\t1000\nBUSDT\t1000\n").unwrap();
    let said = count(&record);
    assert!(!said.contains("TICK FILE"), "{said}");
}

#[test]
fn strays_are_a_remark_and_a_twentieth_off_the_saved_tick_is_unexplained() {
    let mut record = read(&table(), NONE);
    record.ticks("CUSDT\t1000\n").unwrap();
    let run = |record: &Record, off| compare_replay(&table(), record, DAY, &mut says(off), None);
    let out = run(&record, 49);
    assert_eq!(out.unexplained(), 0);
    let said = out.text("replay");
    assert!(said.contains("1 coins saved, 1 held"), "{said}");
    assert!(
        said.contains("remark: CUSDT saved tick 0.00001000: 49 of 1000 prints (4.90 %)"),
        "{said}"
    );
    let out = run(&record, 50);
    assert_eq!(out.unexplained(), 1, "{}", out.text("replay"));
    let lines = count_lines("2027-01-02", DAY * DAY_MS, &record, &out, &out);
    assert_eq!(lines[0].split('\t').nth(9), Some("1"), "{lines:?}");
    // finer than the grid: said, and stops nothing
    record.ticks("CUSDT\t100\n").unwrap();
    let out = run(&record, 0);
    assert_eq!(out.unexplained(), 0);
    assert!(out.text("replay").contains("finer than the day's grid"));
}

/// The exchange made the tick coarser before the send: the file of the day's start holds the old one.
#[test]
fn a_send_after_a_change_is_held_to_the_new_tick_and_the_change_is_named() {
    let at = DAY * DAY_MS + 3_600_000;
    let price = |tick| toward_extreme(Side::Long, 2 * E8, tick);
    let mut sent = send("AUSDT", at);
    sent.price = price(1_000);
    let table = [sent];
    let (sends, events, rows) = made(&table, DAY, NONE);
    let run = |theirs: i64, ticks: &str, changed_at: i64| {
        let mut ours = rows::read(&rows).unwrap();
        ours[0].price = price(theirs);
        let mut record = Record::read(
            std::slice::from_ref(&sends),
            std::slice::from_ref(&events),
            &[],
        )
        .unwrap();
        record.rows = ours;
        record.ticks(ticks).unwrap();
        let change = Change {
            at: changed_at,
            before: 1_000,
            after: 1_000_000,
        };
        let mut tape = Says(Grid {
            change: Some(change),
            ..says(0).0
        });
        compare_replay(&table, &record, DAY, &mut tape, None)
    };
    let before = at - 60_000;
    let out = run(1_000_000, "AUSDT\t1000\n", before);
    assert_eq!(out.unexplained(), 0, "{}", out.text("replay"));
    let said = out.text("replay");
    assert!(
        said.contains("changed by the exchange at 00:59, 0.00001000 to 0.01000000"),
        "{said}"
    );
    // the old tick after the change, and the new one before it
    assert_eq!(run(1_000, "AUSDT\t1000\n", before).unexplained(), 1);
    assert_eq!(
        run(1_000_000, "AUSDT\t1000\n", at + 60_000).unexplained(),
        1
    );
}

/// No tick file: a price by the day's grid of the prints is named, any other is not.
#[test]
fn with_no_tick_file_a_price_by_the_grid_of_the_day_is_named() {
    let at = DAY * DAY_MS + 3_600_000;
    let price = |tick| toward_extreme(Side::Long, 2 * E8, tick);
    let mut sent = send("AUSDT", at);
    sent.price = price(1_000);
    let table = [sent];
    let (sends, events, rows) = made(&table, DAY, NONE);
    let run = |theirs: i64| {
        let mut ours = rows::read(&rows).unwrap();
        ours[0].price = theirs;
        let mut record = Record::read(
            std::slice::from_ref(&sends),
            std::slice::from_ref(&events),
            &[],
        )
        .unwrap();
        record.rows = ours;
        let mut tape = Says(Grid {
            day: 1_000_000,
            ..says(0).0
        });
        // our replay's price is by 1000, the grid of the day 0.01
        let mut table = table.clone();
        table[0].step = 100_000;
        compare_replay(&table, &record, DAY, &mut tape, None)
    };
    assert_eq!(run(price(1_000)).unexplained(), 0);
    let out = run(price(1_000_000));
    assert_eq!(out.unexplained(), 0, "{}", out.text("replay"));
    assert!(out.text("replay").contains("the grid of the day's prints"));
    assert_eq!(run(price(1_000) + 2_000_000).unexplained(), 1);
}

#[test]
fn behind_a_file_finer_than_the_grid_the_price_is_held_to_the_grid() {
    let at = DAY * DAY_MS + 3_600_000;
    let price = |tick| toward_extreme(Side::Long, 2 * E8, tick);
    let mut sent = send("AUSDT", at);
    sent.price = price(1_000);
    let table = [sent];
    let (sends, events, rows) = made(&table, DAY, NONE);
    let run = |theirs: i64| {
        let mut ours = rows::read(&rows).unwrap();
        ours[0].price = theirs;
        let mut record = Record::read(
            std::slice::from_ref(&sends),
            std::slice::from_ref(&events),
            &[],
        )
        .unwrap();
        record.rows = ours;
        record.ticks("AUSDT\t1000\n").unwrap();
        let mut tape = Says(Grid {
            day: 1_000_000,
            ..says(0).0
        });
        compare_replay(&table, &record, DAY, &mut tape, None)
    };
    let fine = run(price(1_000));
    assert_eq!(fine.unexplained(), 1, "{}", fine.text("replay"));
    let said = "by the day's grid, coarser than the saved tick, 0.01000000 it is";
    assert!(
        fine.text("replay").contains(said),
        "{}",
        fine.text("replay")
    );
    assert_eq!(run(price(1_000_000)).unexplained(), 0);
}

#[test]
fn the_real_accounts_rows_and_notes_hold_each_other() {
    let at = DAY * DAY_MS + 3_600_000;
    let p = 2 * E8;
    let note = |t: i64, order: u32| {
        format!(
            "{t}000000\tnote\tBounce {{ coin: Coin(0), side: Long, sig_ms: {t}, reference: {p}, extreme: {p}, sent: Ok(OrderId({order})) }}\n"
        )
    };
    let events = format!(
        "{}000000\tstart\tpid 1 commit abc\n{}{}",
        at - 2_000_000,
        note(at, 1),
        note(at + 10_000, 2)
    );
    let one = send("AUSDT", at);
    let unexplained = |rows: &[Row]| -> Vec<String> {
        let record =
            Record::read(&[], std::slice::from_ref(&events), &[rows::write(rows)]).unwrap();
        let out = compare_replay(std::slice::from_ref(&one), &record, DAY, &mut Hush, None);
        out.items
            .iter()
            .filter_map(|i| match &i.verdict {
                Verdict::Unexplained(why) => Some(why.clone()),
                _ => None,
            })
            .collect()
    };
    // the second note has no row of its send
    assert_eq!(
        unexplained(std::slice::from_ref(&one)),
        ["the bot's note says sent, no send row of it"]
    );
    // and the first blow has two rows
    let both = [one.clone(), one.clone(), send("BUSDT", at + 10_000)];
    assert!(unexplained(&both)
        .iter()
        .any(|w| w == "sent twice: two send rows of one blow"));
}
