//! Tests of the liquidity ban (В-352): the median on a hand tape, the rules (daily and hourly blocks, the lookbacks, the bars, the wake), the ex-ante rule (a block's flag reads no minute of that block), the unknown window, the rule text,
//! the table round trip and the reader of the minute store, the gate of the tables.

use super::coinban::*;
use crate::breakout::bars42::{encode_day, store_bytes};

const HOUR_MS: i64 = 3_600_000;

/// A minute column of whole UTC days: day `d` holds `per_day[d]` in every minute.
fn flat(per_day: &[f64]) -> Vec<f64> {
    per_day
        .iter()
        .flat_map(|&v| std::iter::repeat_n(v, DAY_MIN))
        .collect()
}

/// A minute column of whole hours: hour `h` holds `per_hour[h]` in every minute.
fn hours(per_hour: &[f64]) -> Vec<f64> {
    per_hour
        .iter()
        .flat_map(|&v| std::iter::repeat_n(v, 60))
        .collect()
}

fn rule(spec: &str) -> CoinBan {
    CoinBan::parse(spec).unwrap()
}

/// The block starts of `n` blocks of `len` minutes from minute 0.
fn starts(n: usize, len: usize) -> Vec<usize> {
    (0..n).map(|i| i * len).collect()
}

/// The median of an even count is the mean of the two middle values (numpy's); the window is the `len` minutes BEFORE `end` (the minute `end` is not in it).
#[test]
fn median_is_numpys_and_reads_the_minutes_before() {
    // a day of 720 minutes of 100 $ and 720 of 300 $: the two middle values are 100 and 300 -> 200; the next day (9 $) is not read
    let mut q: Vec<f64> = vec![100.0; 720];
    q.extend(vec![300.0; 720]);
    q.extend(vec![9.0; DAY_MIN]);
    assert_eq!(median_usd(&q, DAY_MIN, DAY_MIN), 200.0);
    // two days of 5 and 7: the mean of the two middle values (5 + 7) / 2
    assert_eq!(
        median_usd(&flat(&[5.0, 7.0, 1e9]), 2 * DAY_MIN, 2 * DAY_MIN),
        6.0
    );
    // a ramp 0..4319: the mean of 2159 and 2160; an hour inside it: the minutes 60..119 -> 89.5
    let ramp: Vec<f64> = (0..DAY_MIN * 3).map(|i| i as f64).collect();
    assert_eq!(median_usd(&ramp, 3 * DAY_MIN, 3 * DAY_MIN), 2159.5);
    assert_eq!(median_usd(&ramp, 120, 60), 89.5);
}

/// Unknown windows are NaN: a window that starts before the series or runs past it, a minute the store lacks, a length of 0.
#[test]
fn an_unknown_window_is_nan() {
    let mut q = flat(&[5000.0; 8]);
    assert!(
        median_usd(&q, 3 * DAY_MIN, 7 * DAY_MIN).is_nan(),
        "starts before the series"
    );
    assert!(
        median_usd(&q, 9 * DAY_MIN, 7 * DAY_MIN).is_nan(),
        "runs past the series"
    );
    assert!(median_usd(&q, 5 * DAY_MIN, 0).is_nan());
    assert_eq!(median_usd(&q, 7 * DAY_MIN, 7 * DAY_MIN), 5000.0);
    // one minute of day 3 missing (the store's NaN): every window that holds it is unknown
    q[3 * DAY_MIN + 17] = f64::NAN;
    assert!(median_usd(&q, 7 * DAY_MIN, 7 * DAY_MIN).is_nan());
    assert!(
        median_usd(&q, 4 * DAY_MIN, 60).is_finite(),
        "an hour before the hole is whole"
    );
    assert_eq!(
        median_usd(&q, 8 * DAY_MIN, 4 * DAY_MIN),
        5000.0,
        "days 4..7 are whole"
    );
}

/// The rule text: `parse` and `spec` are inverse, the lookback units are minutes / hours / days, the critic's three rules keep their places.
#[test]
fn the_rule_text_round_trips() {
    assert_eq!(parse_lookback("90m").unwrap(), 90);
    assert_eq!(parse_lookback("6h").unwrap(), 360);
    assert_eq!(parse_lookback("7d").unwrap(), 10_080);
    assert!(
        parse_lookback("0h").is_err()
            && parse_lookback("7w").is_err()
            && parse_lookback("d").is_err()
    );
    let r = parse_rules(DEFAULT_RULES).unwrap();
    assert_eq!(
        r.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(),
        ["P", "S1", "S2"]
    );
    assert_eq!(
        r.iter()
            .map(|x| (x.cadence, x.lookback_min, x.min_usd, x.wake_usd))
            .collect::<Vec<_>>(),
        [
            (Cadence::Day, 10_080, 2000.0, 0.0),
            (Cadence::Day, 10_080, 1000.0, 0.0),
            (Cadence::Day, 10_080, 2000.0, 2000.0)
        ]
    );
    for x in &r {
        assert_eq!(&CoinBan::parse(&x.spec()).unwrap(), x);
    }
    assert_eq!(rule("h6h@1000=h:6h:1000").spec(), "h6h@1000=h:6h:1000");
    assert_eq!(rule("x=h:90m:500:1000").spec(), "x=h:90m:500:1000");
    for bad in [
        "P",
        "P=x:7d:2000",
        "P=d:7d:0",
        "P=d:7d",
        "P=d:7d:2000:-1",
        "=d:7d:2000",
        "a b=d:7d:2000",
        "P=d:7d:nan",
    ] {
        assert!(CoinBan::parse(bad).is_err(), "{bad}");
    }
    assert!(
        parse_rules("P=d:7d:2000,P=d:7d:1000").is_err(),
        "a name twice"
    );
    assert!(parse_rules("").is_err());
}

/// Daily blocks: P bans a coin whose median minute of the 7 days before is under 2 000 $; S1 at 1 000 $; the bar is strict (`<`); S2 lifts the ban when yesterday alone was 2 000 $ or more.
#[test]
fn the_daily_rules_on_a_hand_tape() {
    // days 0..6 quiet (500 $), day 7 busy (30 000 $), days 8 and 9 quiet again; the blocks are the 10 UTC days
    let mut per = vec![500.0; 7];
    per.extend([30_000.0, 500.0, 500.0]);
    let q = flat(&per);
    let st = starts(10, DAY_MIN);
    let p = ban_blocks(&q, &st, &rule("P=d:7d:2000"));
    let s1 = ban_blocks(&q, &st, &rule("S1=d:7d:1000"));
    let s2 = ban_blocks(&q, &st, &rule("S2=d:7d:2000:2000"));
    // days 0..6 have no 7 days before: unknown = banned
    assert!(p[..7].iter().all(|&b| b) && s1[..7].iter().all(|&b| b) && s2[..7].iter().all(|&b| b));
    // day 7: median of 7 quiet days = 500 -> P and S1 ban; S2: yesterday (day 6) was 500 -> banned
    assert!(p[7] && s1[7] && s2[7]);
    // day 8: the 7 days 1..7 hold one busy day -> median 500 -> P bans; yesterday (day 7) was 30 000 -> S2 lifts it
    assert!(p[8] && s1[8] && !s2[8]);
    // day 9: yesterday (day 8) quiet -> S2 bans again
    assert!(p[9] && s1[9] && s2[9]);
    // the bar is strict: a median of exactly 2 000 $ is not banned by P, nor 1 000 $ by S1
    let at = flat(&[2000.0; 8]);
    assert!(!ban_blocks(&at, &[7 * DAY_MIN], &rule("P=d:7d:2000"))[0]);
    assert!(!ban_blocks(&at, &[7 * DAY_MIN], &rule("S1=d:7d:1000"))[0]);
    assert!(ban_blocks(&flat(&[1999.99; 8]), &[7 * DAY_MIN], &rule("P=d:7d:2000"))[0]);
}

/// Hourly blocks: the lookback sets how fast the list moves. A 1-hour lookback follows the hour before, a 6-hour median cannot be lifted by one busy hour, the wake lifts the ban for the hour after a busy one.
#[test]
fn the_hourly_rules_on_a_hand_tape() {
    // 40 hours of 500 $ a minute with hour 30 busy (50 000 $)
    let mut per = vec![500.0; 40];
    per[30] = 50_000.0;
    let q = hours(&per);
    let st = starts(40, 60);
    let h1 = ban_blocks(&q, &st, &rule("h1=h:1h:2000"));
    let h6 = ban_blocks(&q, &st, &rule("h6=h:6h:2000"));
    let h6w = ban_blocks(&q, &st, &rule("h6w=h:6h:2000:2000"));
    // hour 0 has no hour before: unknown = banned; the 6-hour rule is unknown until hour 6
    assert!(h1[0] && h6[..6].iter().all(|&b| b));
    // the 1-hour rule follows the hour before: hours 1..30 banned (500 $), hour 31 free (hour 30 was busy), hour 32 banned again
    assert!(h1[1..=30].iter().all(|&b| b));
    assert!(!h1[31] && h1[32]);
    // one busy hour in six cannot lift the median: the 6-hour rule bans hours 6..39
    assert!(h6[6..].iter().all(|&b| b));
    // the wake: the hour after the busy one is free, the next is banned again
    assert!(h6w[30] && !h6w[31] && h6w[32]);
    // three busy hours in a row (30, 31, 32): the window of hour 34 (hours 28..33) holds 3 busy of 6 -> the two middle values are 500 and 50 000 -> 25 250 -> free;
    // hour 33 (hours 27..32) also holds 3 busy -> free; hour 32 (hours 26..31) holds 2 -> banned
    let mut per3 = vec![500.0; 40];
    for x in per3.iter_mut().skip(30).take(3) {
        *x = 50_000.0;
    }
    let h6c = ban_blocks(&hours(&per3), &st, &rule("h6=h:6h:2000"));
    assert!(h6c[32] && !h6c[33] && !h6c[34]);
}

/// Ex-ante: the flag of a block does not change when any minute of that block or a later one changes; it changes when a minute of its lookback changes enough to move the median.
#[test]
fn a_blocks_flag_reads_no_minute_of_that_block() {
    let st = starts(40, 60);
    let rules = [
        rule("h1=h:1h:2000"),
        rule("h6=h:6h:2000"),
        rule("h24=h:24h:2000:2000"),
    ];
    let mut per = vec![500.0; 40];
    let before: Vec<Vec<bool>> = rules
        .iter()
        .map(|r| ban_blocks(&hours(&per), &st, r))
        .collect();
    // hour 20 and every later hour turn busy: every block up to and including hour 20 reads nothing of them
    per.iter_mut().skip(20).for_each(|x| *x = 1e6);
    let q2 = hours(&per);
    for (r, b) in rules.iter().zip(&before) {
        let a = ban_blocks(&q2, &st, r);
        for h in 0..=20 {
            assert_eq!(b[h], a[h], "{} hour {h}", r.name);
        }
    }
    // the 1-hour rule sees the busy hour at hour 21
    assert!(!ban_blocks(&q2, &st, &rules[0])[21]);
}

/// The rows of a coin: daily rules hold their flag for the 24 hours of the day, hourly rules change inside the day; the columns carry the medians, the prior days held and the wake's measures.
#[test]
fn coin_rows_carry_the_measure_and_the_flags() {
    // days 100..=109: seven quiet days, then three busy ones
    let per = [
        500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 5000.0, 5000.0, 5000.0,
    ];
    let q = flat(&per);
    let rules = parse_rules("P=d:7d:2000,S2=d:7d:2000:2000,H1=h:1h:1000").unwrap();
    let rows = coin_rows("TESTUSDT", &q, 100, 107 * 24, 109 * 24, &rules);
    assert_eq!(rows.len(), 48);
    assert_eq!(rows[0].hour, 107 * 24);
    // day 107: P reads days 100..106 (500) -> banned all day; S2: yesterday (day 106) 500 -> banned all day; H1: hour 0 reads the quiet day 106 -> banned, the other hours read the busy day 107 -> free
    assert_eq!(rows[0].code, 0b111);
    for r in &rows[1..24] {
        assert_eq!(r.code, 0b011, "hour {}", r.hour);
    }
    // day 108: P reads days 101..107 (six quiet, one busy) -> median 500 -> banned; S2: yesterday (day 107) 5 000 -> lifted; H1 free
    for r in &rows[24..] {
        assert_eq!(r.code, 0b001, "hour {}", r.hour);
    }
    assert!(rows.iter().all(|r| r.have == 7));
    // the measures: lookbacks [60, 10080] at hour 0 of day 107, the hour and the day before
    assert_eq!(lookbacks_of(&rules), [60, 10_080]);
    assert_eq!((rows[0].meds[0], rows[0].meds[1]), (500.0, 500.0));
    assert_eq!((rows[0].prev_hour, rows[0].prev_day), (500.0, 500.0));
    assert_eq!(
        (rows[24].prev_hour, rows[24].prev_day, rows[25].prev_day),
        (5000.0, 5000.0, 5000.0)
    );
    // the series starts at day 100: the first 7 days of a table for day 100 have no window
    let early = coin_rows("TESTUSDT", &q, 100, 100 * 24, 101 * 24, &rules);
    assert!(early
        .iter()
        .all(|r| r.code & 0b11 == 0b11 && r.have == 0 && r.meds[1].is_nan()));
    // a day the store lacks makes the window unknown: banned, and `have` counts the days held
    let mut hole = q.clone();
    for x in hole.iter_mut().skip(2 * DAY_MIN).take(DAY_MIN) {
        *x = f64::NAN;
    }
    let rh = coin_rows("TESTUSDT", &hole, 100, 107 * 24, 108 * 24, &rules);
    assert!(rh
        .iter()
        .all(|r| r.have == 6 && r.code & 0b11 == 0b11 && r.meds[1].is_nan()));
}

/// The table round trip: `table_text` -> `read_table` gives the rules and the codes by hour; an hour outside the table or a coin without a row is banned; `cb` 0 never bans; the k-th rule is the k-th bit.
#[test]
fn the_table_reads_back_and_unknown_is_banned() {
    let rules = parse_rules(DEFAULT_RULES).unwrap();
    let mk = |hour: i64, code: u32| BanRow {
        coin: "AAAUSDT".into(),
        hour,
        have: 7,
        meds: vec![1500.0],
        prev_hour: 1.0,
        prev_day: 2.0,
        code,
    };
    let rows = vec![mk(480_000, 0b111), mk(480_001, 0b001), mk(480_002, 0)];
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("ban.tsv");
    std::fs::write(&f, table_text(&rows, &rules)).unwrap();
    let t = read_table(&f).unwrap();
    assert_eq!(t.rules, rules);
    let c = t.by_sym.get("AAAUSDT").unwrap();
    assert_eq!((c.hour0, c.codes.clone()), (480_000, vec![7, 1, 0]));
    let ms = |h: i64| h * HOUR_MS + 1234;
    assert!(c.banned(ms(480_000), 1) && c.banned(ms(480_000), 2) && c.banned(ms(480_000), 3));
    assert!(c.banned(ms(480_001), 1) && !c.banned(ms(480_001), 2) && !c.banned(ms(480_001), 3));
    assert!(!c.banned(ms(480_002), 1) && !c.banned(ms(480_002), 3));
    // outside the table: banned; off: never
    assert!(c.banned(ms(479_999), 1) && c.banned(ms(480_003), 3));
    assert!(!c.banned(ms(480_000), 0) && !c.banned(1, 0));
    // the rules line and the date
    let text = table_text(&rows, &rules);
    assert!(text.starts_with("#rules\tP=d:7d:2000\tS1=d:7d:1000\tS2=d:7d:2000:2000\n"));
    assert!(text.contains("\t2024-"));
    assert_eq!(iso(20_000), "2024-10-04");
    // a table whose flag columns are not the rules in order is refused
    let bad = text.replacen("\tS2\n", "\tS3\n", 1);
    std::fs::write(&f, bad).unwrap();
    assert!(read_table(&f).is_err());
}

/// `ban_sel` removes the seconds of a banned hour and only those; the other seconds stay; `None` (a coin without a row) bans every armed second.
#[test]
fn ban_sel_cuts_the_banned_hour_only() {
    let hour: i64 = 480_000;
    let w0 = (hour + 1) * HOUR_MS - 5_000; // 5 s before the end of `hour`: grid seconds 0..4 are in it, 5.. in the next hour
    let sel = vec![true; 12];
    let codes = BanCodes {
        hour0: hour,
        codes: vec![0b001, 0],
    };
    let (m, n) = ban_sel(&sel, Some(&codes), 1, w0);
    assert_eq!(n, 5);
    assert_eq!(&m[..5], &[false; 5]);
    assert_eq!(&m[5..], &[true; 7]);
    // rule 2 does not ban that hour (only the first bit is set)
    let (m2, n2) = ban_sel(&sel, Some(&codes), 2, w0);
    assert_eq!((n2, m2), (0, sel.clone()));
    // an unarmed second stays unarmed and is not counted
    let mut sel3 = sel.clone();
    sel3[1] = false;
    let (m3, n3) = ban_sel(&sel3, Some(&codes), 1, w0);
    assert_eq!(n3, 4);
    assert!(!m3[1]);
    // no row: everything armed is refused
    let (m4, n4) = ban_sel(&sel, None, 1, w0);
    assert_eq!((n4, m4.iter().any(|&b| b)), (12, false));
}

/// The reader of a minute store: the quote volume of the requested days in $ (the store's 1e-5 units), NaN for a day the store lacks and for a day outside the file.
#[test]
fn the_store_reader_gives_dollars_and_nan_for_missing_days() {
    let mut day = [0i64; 5 * DAY_MIN];
    // the decoded quote volume of minute i is (i % 7) $ in the store's 1e-5 units
    for (i, x) in day.iter_mut().enumerate().skip(4 * DAY_MIN) {
        *x = ((i - 4 * DAY_MIN) as i64 % 7) * 100_000;
    }
    for x in day.iter_mut().take(DAY_MIN) {
        *x = 1_000_000;
    }
    for x in day.iter_mut().skip(DAY_MIN).take(3 * DAY_MIN) {
        *x = 1_000_000;
    }
    let z = encode_day(&day, 3).unwrap();
    let bytes = store_bytes(&[(20_000, z.clone()), (20_002, z)], &[]);
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("TESTUSDT.m42");
    std::fs::write(&f, bytes).unwrap();
    let q = read_q_days(&f, 19_999, 20_003).unwrap().unwrap();
    assert_eq!(q.len(), 5 * DAY_MIN);
    let d = |k: usize| &q[k * DAY_MIN..(k + 1) * DAY_MIN];
    assert!(d(0).iter().all(|x| x.is_nan()), "19 999 is not in the file");
    assert!(d(2).iter().all(|x| x.is_nan()), "20 001 is missing");
    assert!(d(4).iter().all(|x| x.is_nan()));
    for k in [1usize, 3] {
        assert!(d(k).iter().all(|x| x.is_finite()), "day {k}");
    }
    assert_eq!(d(1)[..7], [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    // the same bytes on both days -> the same dollars
    assert_eq!(d(1), d(3));
    // a coin without a file
    assert!(
        read_q_days(&dir.path().join("NONEUSDT.m42"), 19_999, 20_003)
            .unwrap()
            .is_none()
    );
}

/// The tables on a hand dump: book `off`, five lots without a ban, the rule P keeps two of them; the gate counts what the table expects against what is missing and prints each difference (a lot filled just after midnight that was armed before it, a lot filled on a banned day that was armed the day before).
#[test]
fn the_gate_counts_expected_against_missing_and_prints_each_difference() {
    use super::coinban_tables::{cmd_tables, TablesArgs};
    const D: i64 = 20_000;
    let day = 86_400_000i64;
    // (coin, fill time, net $): 1 A on D banned and removed; 2 A on D + 1 free and kept; 3 B on D banned and removed;
    // 4 A on D + 1 free but removed (armed on D); 5 B on D + 1 banned but kept (armed on D - 1)
    let lots: [(&str, i64, f64); 5] = [
        ("AAAUSDT", D * day + 1000, 1.5),
        ("AAAUSDT", (D + 1) * day + 500, 2.0),
        ("BBBUSDT", D * day + 2000, -0.5),
        ("AAAUSDT", (D + 1) * day + 1000, 4.0),
        ("BBBUSDT", (D + 1) * day + 3000, 8.0),
    ];
    let mut f = String::from("# meta\ncell\tjob\tcoin\tt_in_ms\trung\tsd\tp_in\tnet_usd\n");
    for (ix, (c, t, n)) in lots.iter().enumerate() {
        let row = |cell: u32| format!("{cell}\t2026-10\t{c}\t{t}\t{ix}\t1\t1.5\t{n}\n");
        f.push_str(&row(0));
        f.push_str(&row(200_000));
        f.push_str(&row(300_000));
        if ix == 1 || ix == 4 {
            f.push_str(&row(100_000));
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    std::fs::write(p.join("fills.tsv"), f).unwrap();
    std::fs::write(
        p.join("book.tsv"),
        "# d0=10000\ncell\tpart\tblock\tdd\n0\t0\t2026-10\t12.5\n100000\t0\t2026-10\t7.5\n",
    )
    .unwrap();
    std::fs::write(
        p.join("marks.tsv"),
        "cell\tphase\tblock\tdd_mtm_close_usd\n0\t0\t2026-10\t20\n100000\t0\t2026-10\t9\n",
    )
    .unwrap();
    // A: day D banned under P (every hour), D + 1 free; B: banned on both days under P
    let rules = parse_rules(DEFAULT_RULES).unwrap();
    let rows_of = |coin: &str, codes: [u32; 2]| -> Vec<BanRow> {
        (0..48)
            .map(|i| BanRow {
                coin: coin.into(),
                hour: D * 24 + i,
                have: 7,
                meds: vec![0.0],
                prev_hour: 0.0,
                prev_day: 0.0,
                code: codes[usize::from(i >= 24)],
            })
            .collect()
    };
    let mut ban = rows_of("AAAUSDT", [1, 0]);
    ban.extend(rows_of("BBBUSDT", [1, 1]));
    std::fs::write(p.join("ban.tsv"), table_text(&ban, &rules)).unwrap();
    let out = p.join("out");
    let n = cmd_tables(&TablesArgs {
        dir: p.to_path_buf(),
        ban: p.join("ban.tsv"),
        out: out.clone(),
    })
    .unwrap();
    assert_eq!(
        n, 2,
        "one lot missing though not expected, one kept though expected"
    );
    let gate = std::fs::read_to_string(out.join("gate.tsv")).unwrap();
    let off_p: Vec<&str> = gate
        .lines()
        .find(|l| l.starts_with("off\tP\t"))
        .unwrap()
        .split('\t')
        .collect();
    // lots none 5, lots ruled 2, expected 3 (net 1.5 - 0.5 + 8.0 = 9.00), missing 3 (net 1.5 - 0.5 + 4.0 = 5.00), not expected 1, kept though 1, extra 0
    assert_eq!(
        &off_p[2..],
        &["5", "2", "3", "9.00", "3", "5.00", "1", "1", "0"]
    );
    let diff = std::fs::read_to_string(out.join("gate-diff.tsv")).unwrap();
    assert_eq!(diff.lines().count(), 3);
    assert!(diff.contains("off\tP\tmissing_not_expected\tAAAUSDT\t"));
    assert!(diff.contains("off\tP\tkept_though_expected\tBBBUSDT\t"));
    // the books table: lots, net and the worst-month drawdowns; the removed list names the coins that lost a lot
    let books = std::fs::read_to_string(out.join("books.tsv")).unwrap();
    let none: Vec<&str> = books
        .lines()
        .find(|l| l.starts_with("off\tnone\t"))
        .unwrap()
        .split('\t')
        .collect();
    assert_eq!(&none[2..6], &["5", "15.00", "12.50", "20.00"]);
    let ruled: Vec<&str> = books
        .lines()
        .find(|l| l.starts_with("off\tP\t"))
        .unwrap()
        .split('\t')
        .collect();
    assert_eq!(&ruled[2..6], &["2", "10.00", "7.50", "9.00"]);
    let lists = std::fs::read_to_string(out.join("removed-lists.txt")).unwrap();
    assert!(
        lists.contains("off P (2 coins; lots removed / all): AAA 2/3, BBB 1/2"),
        "{lists}"
    );
    let md = std::fs::read_to_string(out.join("tables.md")).unwrap();
    assert!(md.contains("**3 rows tried**"), "{md}");
}
