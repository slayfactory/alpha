use super::count::second_stick;
use super::read::{class, post, symbols, Block, Class, Tier};
use super::{halves, unread, APRIL_DAY};
use crate::upbitpast::fetch::encoded;
use std::collections::BTreeSet;

/// 2024-07-01 00:00 UTC
const RELEASE: i64 = 1_719_792_000_000;
const HOUR: i64 = 3_600_000;

fn table(symbol: &str, old_cap: &str, new_cap: &str) -> String {
    format!(
        "{symbol} (USDⓈ-M Perpetual Contract)\nPrevious Leverage and Margin Tiers\n| New Leverage and Margin Tiers\n|\n\
         Leverage Before Change\n| Position Before Change (Notional Value in USDT)\n| Maintenance Margin Rate Before Change\n\
         | Leverage After Change\n| Position After Change (Notional Value in USDT)\n| Maintenance Margin Rate After Change\n|\n\
         21 - 50x\n| 0 < Position ≤ 5,000\n| 1.50%\n| 21 - 50x\n| 0 < Position ≤ {new_cap}\n| 1.50%\n|\n\
         11 - 20x\n| 5,000 < Position ≤ {old_cap}\n| 2.50%\n| 11 - 20x\n| {new_cap} < Position ≤ 60,000\n| 2.50%\n|\n\
         N/A\n| 1x\n| 60,000 < Position ≤ 100,000\n| 50.00%\n|\n"
    )
}

#[test]
fn two_sentences_give_two_times_and_two_words() {
    let text = format!(
        "Binance Futures has updated the leverage and margin tiers of GALUSDT USDⓈ-M Perpetual Contracts at 2024-07-04 06:30 \
         (UTC), as per the tables below. Existing positions opened before the update will not be affected.\n\
         Binance Futures will also update BATUSDT USDⓈ-M Perpetual Contracts at 2024-07-05 at 06:30 (UTC) as per the tables \
         below. Please note that existing positions opened before the update will be affected.\n{}{}",
        table("GALUSDT", "50,000", "5,000"),
        table("BATUSDT", "25,000", "10,000"),
    );
    let p = post(&text, RELEASE);
    assert_eq!(p.blocks.len(), 2);
    let [gal, bat] = [&p.blocks[0], &p.blocks[1]];
    assert_eq!(gal.symbol, "GALUSDT");
    assert_eq!(gal.affected, Some(false));
    assert_eq!(bat.affected, Some(true));
    assert_eq!(bat.t.unwrap() - gal.t.unwrap(), 24 * HOUR);
    assert_eq!(gal.old.len(), 2);
    assert_eq!(gal.new.len(), 3);
    assert_eq!(
        gal.new[2],
        Tier {
            lev: 1,
            cap: 100_000,
            mmr: 5_000_000_000
        }
    );
}

#[test]
fn an_amended_time_and_a_bullet_word_are_read() {
    let text = format!(
        "Binance Futures will update the leverage and margin tiers of GALUSDT USDⓈ-M Perpetual Contracts at 2024-07-04 06:00 \
         (UTC), as per the tables below.\nExisting positions opened before the update will be affected;\n{}\
         Note: This announcement was amended to clarify that the effective time for the update is changed to 2024-07-04 06:50 \
         (UTC) instead of 2024-07-04 06:00 (UTC).",
        table("GALUSDT", "50,000", "5,000"),
    );
    let b = &post(&text, RELEASE).blocks[0];
    assert_eq!(b.affected, Some(true));
    assert_eq!(b.t.unwrap() % (24 * HOUR), 6 * HOUR + 50 * 60_000);
}

#[test]
fn a_time_before_its_contracts_and_a_time_before_the_release() {
    let text = format!(
        "2024-07-04 06:30 (UTC): GALUSDT (USDⓈ-M Perpetual Contract)\n2024-06-30 06:30 (UTC): BATUSDT (USDⓈ-M Perpetual \
         Contract)\n{}{}",
        table("GALUSDT", "50,000", "5,000"),
        table("BATUSDT", "25,000", "10,000"),
    );
    let p = post(&text, RELEASE);
    assert_eq!(p.blocks.len(), 2);
    assert!(p.blocks[0].t.unwrap() > RELEASE);
    assert!(p.blocks[1].t.unwrap() < RELEASE);
}

#[test]
fn a_timed_line_heads_its_table_and_a_timed_list_does_not() {
    let body = table("GALUSDT", "50,000", "5,000");
    let body = body.split_once('\n').unwrap().1;
    let text = format!(
        "Existing positions opened before the update will be affected;\n\
         • 2024-07-04 06:30 (UTC): GALUSDT (USDⓈ-M Perpetual Contract)\n{body}\
         At 2024-07-05 06:30 (UTC): USDⓈ-M BATUSDT Perpetual Contracts\n{}",
        table("BATUSDT", "25,000", "10,000"),
    );
    let p = post(&text, RELEASE);
    let got: Vec<&str> = p.blocks.iter().map(|b| b.symbol.as_str()).collect();
    assert_eq!(got, ["GALUSDT", "BATUSDT"]);
    assert_eq!(p.blocks[0].old.len(), 2);
    // the word stands before every time of the post
    assert_eq!(p.blocks[0].affected, Some(true));
    assert_eq!(p.blocks[1].t.unwrap() - p.blocks[0].t.unwrap(), 24 * HOUR);
}

#[test]
fn tighter_by_the_cap_at_the_old_top_leverage_or_the_rate_at_50k() {
    let tier = |lev, cap, mmr| Tier { lev, cap, mmr };
    let old = [tier(50, 10_000, 100), tier(20, 100_000, 200)];
    assert_eq!(
        class(&old, &[tier(50, 5_000, 100), tier(20, 100_000, 200)]),
        Class::Tighter
    );
    assert_eq!(
        class(&old, &[tier(25, 10_000, 100), tier(20, 100_000, 200)]),
        Class::Tighter
    );
    assert_eq!(
        class(&old, &[tier(75, 20_000, 100), tier(20, 100_000, 200)]),
        Class::Looser
    );
    assert_eq!(
        class(&old, &[tier(50, 20_000, 100), tier(20, 100_000, 300)]),
        Class::Mixed
    );
    assert_eq!(class(&old, &old), Class::Same);
    assert_eq!(class(&old, &[]), Class::Unread);
}

#[test]
fn days_alternate_and_april_stands_apart() {
    let days = BTreeSet::from([1, 5, APRIL_DAY, 30_000]);
    let h = halves(&days);
    assert_eq!(h.get(&1), Some(&"open"));
    assert_eq!(h.get(&5), Some(&"closed"));
    assert_eq!(h.get(&30_000), Some(&"open"));
    assert_eq!(h.get(&APRIL_DAY), None);
}

#[test]
fn a_second_of_five_percent_up_or_down() {
    assert_eq!(second_stick(&[0, 500, 900], &[100, 102, 106]), vec![900]);
    assert_eq!(second_stick(&[0, 800], &[100, 94]), vec![800]);
    assert!(second_stick(&[0, 1_500], &[100, 110]).is_empty());
    assert_eq!(
        symbols("TIAUSDT and 1000SHIBUSDC (USDⓈ-M)"),
        ["TIAUSDT", "1000SHIBUSDC"]
    );
}

#[test]
fn a_long_heading_keeps_its_table_and_a_name_without_one_is_said() {
    let names: Vec<String> = (0..20).map(|i| format!("COIN{i}USDT")).collect();
    let long = format!(
        "{}, and 币安人生USDT (USDⓈ-M Perpetual Contract)",
        names.join(", ")
    );
    assert!(long.len() > 160);
    let body = table("COSUSDT", "25,000", "10,000");
    let body = body.split_once('\n').unwrap().1;
    let text = format!(
        "Binance Futures will update the leverage and margin tiers of the following contracts at 2024-07-04 06:30 (UTC).\n\
         {}{long}\n{body}Funding of GONEUSDT stays.\n",
        table("GALUSDT", "50,000", "5,000"),
    );
    let p = post(&text, RELEASE);
    assert_eq!(p.blocks.len(), 22);
    assert_eq!(p.blocks[0].symbol, "GALUSDT");
    assert_eq!(p.blocks[0].new.len(), 3);
    assert_eq!(p.blocks[21].symbol, "币安人生USDT");
    assert_eq!(
        unread(&text, &p.blocks),
        BTreeSet::from(["GONEUSDT".to_string()])
    );
    assert_eq!(encoded("a/币USDT"), "a/%E5%B8%81USDT");
}

fn read_one(rows: &str) -> Block {
    let head = table("ARPAUSDT", "50,000", "5,000");
    let head = head.split("21 - 50x").next().unwrap();
    let text = format!(
        "Binance Futures will update the leverage and margin tiers of ARPAUSDT at 2024-07-04 06:30 (UTC).\n{head}{rows}"
    );
    post(&text, RELEASE).blocks.remove(0)
}

#[test]
fn a_blank_cell_over_several_rows_gives_no_side_to_the_other_cell() {
    // the old side starts lower: its blank stands over the three upper tiers of the new one
    let b = read_one(
        "NIL\n| 51 - 75x\n| 0 < Position ≤ 5,000\n| 1.00%\n|\n26 - 50x\n| 5,000 < Position ≤ 10,000\n| 1.50%\n|\n\
         21 - 25x\n| 10,000 < Position ≤ 25,000\n| 2.00%\n|\n11 - 20x\n| 0 < Position ≤ 5,000\n| 2.00%\n| 11 - 20x\n\
         | 25,000 < Position ≤ 50,000\n| 2.50%\n|\n6 - 10x\n| 5,000 < Position ≤ 25,000\n| 2.50%\n| 6 - 10x\n\
         | 50,000 < Position ≤ 125,000\n| 5.00%\n|\n",
    );
    assert!(!b.unsure);
    assert_eq!((b.old.len(), b.new.len()), (2, 5));
    assert_eq!(class(&b.old, &b.new), Class::Looser);
    // the new side is blank and not written at all: the chain of the old side takes the two upper rows
    let b = read_one(
        "10x\n| 0 < Position ≤ 1,000\n| 2.50%\n|\n|\n9x\n| 1,000 < Position ≤ 10,000\n| 3.50%\n|\n\
         8x\n| 10,000 < Position ≤ 20,000\n| 4.00%\n| 8x\n| 0 < Position ≤ 20,000\n| 4.00%\n|\n",
    );
    assert!(!b.unsure);
    assert_eq!((b.old.len(), b.new.len()), (3, 1));
    // a tier alone that touches neither side is not given one
    let b = read_one(
        "8x\n| 0 < Position ≤ 20,000\n| 4.00%\n| 8x\n| 0 < Position ≤ 20,000\n| 4.00%\n|\n\
         2x\n| 90,000 < Position ≤ 95,000\n| 9.00%\n|\n",
    );
    assert!(b.unsure);
}

#[test]
fn the_two_typing_slips_of_the_posts_are_read() {
    let b = read_one(
        "8x\n| 0 < Position ≤ 80,000\n| 0.65.00%\n| 8x\n| 0 < Position ≤ 80,000\n| 4.00%\n|\n\
         4x\n| 80,000 < Position ≤ 100,000\n| 9.00%\n| 4x\n| 800,000 < Position ≤ 100,000\n| 9.00%\n|\n",
    );
    assert!(!b.unsure);
    assert_eq!(b.old[0].mmr, 65_000_000);
    assert_eq!(b.new.len(), 2);
    // the other bound mistyped: 1x up to 500,000 after 2x up to 2,500,000
    let b = read_one(
        "2x\n| 0 < Position ≤ 2,500,000\n| 25.00%\n| 2x\n| 0 < Position ≤ 2,500,000\n| 25.00%\n|\n\
         1x\n| 2,500,000 < Position ≤ 500,000\n| 50.00%\n| 1x\n| 2,500,000 < Position ≤ 5,000,000\n| 50.00%\n|\n",
    );
    assert!(!b.unsure);
}
