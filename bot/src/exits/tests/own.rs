//! The own stops of a lot (`own_stop`, В-410; TK-1129): one line of the brief a test.

use super::*;
use crate::types::OwnStop;

const ENTRY: u32 = 1;
const THIRD: u32 = 2;
const REST: u32 = 3;
const TAKE_ID: u32 = 4;
/// The magma contract's tick: the stop's price is rounded towards the fill, a print that far beyond is through the level.
const TICK: Px = 1_000;

/// The magma lot with its two stops out: the bench, and their level.
fn armed() -> (Bench, Px) {
    armed_as(OwnStop::Market)
}

fn armed_as(kind: OwnStop) -> (Bench, Px) {
    let mut b = Bench::new(magma());
    b.out.clear();
    b.lot.arm(kind, ns(T0), &mut b.ids, &mut b.out);
    let acts = b.keep();
    let sent = sends(&acts);
    assert_eq!(sent.len(), 2, "{sent:?}");
    let level = sent[0].1;
    assert!(level > magma().px, "a short's stop lies above its price");
    assert_eq!(
        sent,
        vec![
            (Kind::OwnStop, level, coins(121.5)),
            (Kind::OwnStop, level, coins(243.0)),
        ]
    );
    (b, level)
}

fn cancels(acts: &[Act]) -> Vec<u32> {
    let mut ids: Vec<u32> = acts
        .iter()
        .filter_map(|a| match a {
            Act::Cancel { id, .. } => Some(id.0),
            _ => None,
        })
        .collect();
    ids.sort_unstable();
    ids
}

/// The bot's own sales among `acts` (the limit at the level or a market order), in coins.
fn sales(acts: &[Act]) -> Vec<Qty> {
    let sent = sends(acts).into_iter();
    sent.filter_map(|s| matches!(s.0, Kind::Market | Kind::StopLimit).then_some(s.2))
        .collect()
}

fn taken(b: &mut Bench) {
    b.say(THIRD, T0 + 5, Said::Accepted);
    b.say(REST, T0 + 5, Said::Accepted);
}

/// The third's take is off: its coins are free.
fn take_off(b: &mut Bench, ms: i64) -> Vec<Act> {
    let left = coins(121.5);
    b.say(TAKE_ID, ms, Said::Cancelled { left })
}

fn filled(b: &mut Bench) -> Vec<Act> {
    b.fill(ENTRY, T0 + 10, magma().px, magma().qty)
}

#[test]
fn before_the_exchange_has_taken_them_the_bot_sells_at_the_level_itself() {
    let (mut b, level) = armed();
    filled(&mut b);
    let acts = b.print(T0 + 100, level + TICK);
    // the take's coins come with its cancel's answer
    assert_eq!(sales(&acts), vec![coins(243.0)], "{acts:?}");
    assert_eq!(cancels(&acts), vec![THIRD, REST, TAKE_ID], "{acts:?}");
}

#[test]
fn a_taken_stop_is_waited_for_and_given_up_after_its_wait() {
    let (mut b, level) = armed();
    taken(&mut b);
    filled(&mut b);
    let acts = b.print(T0 + 100, level + TICK);
    assert!(sales(&acts).is_empty(), "{acts:?}");
    assert_eq!(cancels(&acts), vec![TAKE_ID], "{acts:?}");
    assert!(sales(&take_off(&mut b, T0 + 105)).is_empty());
    let acts = b.clock(T0 + 100 + OWN_STOP_WAIT_MS - 1);
    assert!(
        sales(&acts).is_empty() && cancels(&acts).is_empty(),
        "{acts:?}"
    );
    let acts = b.clock(T0 + 100 + OWN_STOP_WAIT_MS);
    assert!(sales(&acts).is_empty(), "the answer comes first: {acts:?}");
    assert_eq!(cancels(&acts), vec![THIRD, REST]);
    // the third is gone, so its coins go; the rest says «unknown order»: it has fired, and its fill is waited for
    let left = coins(121.5);
    let acts = b.say(THIRD, T0 + 180, Said::Cancelled { left });
    assert_eq!(sales(&acts), vec![left], "{acts:?}");
    let acts = b.say(REST, T0 + 180, Said::Rejected { code: -2011 });
    assert!(sales(&acts).is_empty(), "{acts:?}");
    let acts = b.clock(T0 + 400);
    assert!(sales(&acts).is_empty(), "{acts:?}");
    b.fill(REST, T0 + 130, level, coins(243.0));
    assert_eq!(b.lot.open(), coins(121.5));
}

#[test]
fn a_cancel_with_no_answer_holds_the_coins_one_wait_more() {
    let (mut b, level) = armed();
    taken(&mut b);
    filled(&mut b);
    b.print(T0 + 100, level + TICK);
    take_off(&mut b, T0 + 105);
    let first = T0 + 100 + OWN_STOP_WAIT_MS + 10;
    assert_eq!(cancels(&b.clock(first)), vec![THIRD, REST]);
    let acts = b.clock(first + OWN_STOP_WAIT_MS + 1);
    let sold: Qty = sales(&acts).iter().sum();
    assert_eq!(sold, magma().qty, "{acts:?}");
}

#[test]
fn an_entry_that_ends_with_nothing_takes_its_stops_with_it() {
    let (mut b, _) = armed();
    taken(&mut b);
    let acts = b.say(ENTRY, T0 + 50, Said::Cancelled { left: magma().qty });
    assert_eq!(cancels(&acts), vec![THIRD, REST], "{acts:?}");
    assert!(!b.lot.done(), "the stops are not confirmed yet");
    for id in [THIRD, REST] {
        let left = if id == THIRD { 121.5 } else { 243.0 };
        b.say(id, T0 + 60, Said::Cancelled { left: coins(left) });
    }
    assert!(b.lot.done());
}

#[test]
fn a_stop_refused_before_the_fill_arms_the_sale_again_and_a_new_one_follows_the_fill() {
    let (mut b, level) = armed();
    taken(&mut b);
    // touched with nothing held
    for (id, left) in [(THIRD, 121.5), (REST, 243.0)] {
        let acts = b.say(id, T0 + 8, Said::Cancelled { left: coins(left) });
        assert!(sends(&acts).is_empty(), "nothing to cover yet: {acts:?}");
    }
    let acts = filled(&mut b);
    let mut stops: Vec<Qty> = sends(&acts)
        .into_iter()
        .filter_map(|s| (s.0 == Kind::OwnStop).then_some(s.2))
        .collect();
    stops.sort_unstable();
    assert_eq!(stops, vec![coins(121.5), coins(243.0)], "{acts:?}");
    // the new ones are not taken yet: the level is the bot's
    let acts = b.print(T0 + 100, level + TICK);
    assert_eq!(sales(&acts), vec![coins(243.0)], "{acts:?}");
}

#[test]
fn the_third_sold_takes_only_the_thirds_stop_off() {
    let (mut b, _) = armed();
    taken(&mut b);
    let acts = filled(&mut b);
    let take = acts
        .iter()
        .find_map(|a| match a {
            Act::Send(o) if o.kind != Kind::OwnStop => Some((o.id.0, o.px, o.qty)),
            _ => None,
        })
        .expect("the third's take");
    let acts = b.fill(take.0, T0 + 500, take.1, take.2);
    assert_eq!(cancels(&acts), vec![THIRD], "{acts:?}");
    assert!(sales(&acts).is_empty());
}

#[test]
fn any_other_exit_cancels_both_and_sells_beside_the_cancel() {
    let (mut b, _) = armed();
    taken(&mut b);
    filled(&mut b);
    b.out.clear();
    b.lot.flatten(ns(T0 + 200), &mut b.ids, &mut b.out);
    let acts = b.keep();
    let off = cancels(&acts);
    assert!(off.contains(&THIRD) && off.contains(&REST), "{acts:?}");
    assert_eq!(sales(&acts), vec![coins(243.0)], "{acts:?}");
    assert_eq!(sales(&take_off(&mut b, T0 + 210)), vec![coins(121.5)]);
}

#[test]
fn a_touched_limit_stop_goes_to_market_100_ms_after_the_touch() {
    let (mut b, _) = armed_as(OwnStop::Limit);
    taken(&mut b);
    filled(&mut b);
    b.say(THIRD, T0 + 100, Said::Triggered);
    let acts = b.say(REST, T0 + 100, Said::Triggered);
    assert!(sales(&acts).is_empty(), "the limit waits: {acts:?}");
    take_off(&mut b, T0 + 105);
    let acts = b.clock(T0 + 199);
    assert!(
        sales(&acts).is_empty() && cancels(&acts).is_empty(),
        "{acts:?}"
    );
    assert_eq!(cancels(&b.clock(T0 + 200)), vec![THIRD, REST]);
    let mut sold = 0;
    for (id, left) in [(THIRD, 121.5), (REST, 243.0)] {
        let acts = b.say(id, T0 + 210, Said::Cancelled { left: coins(left) });
        sold += sales(&acts).iter().sum::<Qty>();
    }
    assert_eq!(sold, magma().qty);
}

#[test]
fn the_hands_word_that_a_stop_never_left_ends_it_and_nothing_more_is_sent() {
    let (mut b, _) = armed();
    // our own limit holds the entry back, and then each stop
    let acts = b.say(ENTRY, T0 + 1, Said::Rejected { code: -1015 });
    assert_eq!(cancels(&acts), vec![THIRD, REST], "{acts:?}");
    for id in [THIRD, REST] {
        let acts = b.say(id, T0 + 1, Said::Rejected { code: -1015 });
        assert!(acts.is_empty(), "{acts:?}");
    }
    for ms in (T0 + 100..T0 + 10_000).step_by(100) {
        let acts = b.clock(ms);
        assert!(acts.is_empty(), "{acts:?}");
    }
    assert!(b.lot.done());
}

/// `own_stop_out`: a short's stops stand above its level, on a whole tick outward, and at a print of the level the lot sells all
/// of it itself with no cancel.
#[test]
fn stood_out_a_shorts_stops_stand_above_and_the_level_is_the_lots_own() {
    let (_, level) = armed();
    let mut b = Bench::new(magma());
    b.out.clear();
    b.lot.stand_out(50);
    b.lot.arm(OwnStop::Market, ns(T0), &mut b.ids, &mut b.out);
    let sent = sends(&b.keep());
    // 0.5 % above, up to the tick
    let out = (level * 1_005 + 999 * TICK) / (1_000 * TICK) * TICK;
    assert_eq!(
        sent,
        vec![
            (Kind::OwnStop, out, coins(121.5)),
            (Kind::OwnStop, out, coins(243.0)),
        ]
    );
}
