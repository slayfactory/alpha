//! The feed's two connections, one behind or cut, in made time: what the core is given, and when it is told of a gap or a loss.

use super::*;
use crate::ring::{ring, Consumer};
use alpha_bot::coin::Rules;
use alpha_bot::types::E8;
use std::sync::mpsc::{sync_channel, SyncSender};

const MS: i64 = NS_IN_MS;
const T0: i64 = 1_800_000_000_000;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Heard {
    Print(u16, u64),
    Gap(u16, bool),
    Hole(u16),
    Renewed(u16),
}

#[derive(Default)]
struct Ear(Vec<Heard>, Option<u16>);

impl crate::core::Core for Ear {
    fn on(&mut self, t: Timed, _: &mut Out) {
        if let Event::Print(p) = t.ev {
            self.0.push(Heard::Print(p.coin.0, p.id));
        }
    }
    fn hole(&mut self, coin: Coin, _: i64) {
        self.0.push(Heard::Hole(coin.0));
    }
}

impl LiveCore for Ear {
    fn renew(&mut self, coin: Coin) {
        self.0.push(Heard::Renewed(coin.0));
    }
    fn busy(&self, coin: Coin) -> bool {
        self.1 == Some(coin.0)
    }
    fn gap(&mut self, coin: Coin, on: bool) {
        self.0.push(Heard::Gap(coin.0, on));
    }
}

struct World {
    engine: Engine<Ear>,
    records: Consumer<Rec>,
    _cmds: SyncSender<Cmd>,
}

impl World {
    fn new(hold_ms: Option<i64>) -> World {
        let mut sym = Symbols::default();
        for n in ["AUSDT", "BUSDT"] {
            sym.insert(n.as_bytes()).unwrap();
        }
        let (producer, records) = ring::<Rec>(1 << 16);
        let (cmds, rx) = sync_channel(4);
        let mut engine = Engine::new(sym, Ear::default(), producer, Arc::default(), rx, 2, false);
        if let Some(ms) = hold_ms {
            engine = engine.with_line(Line::new(ms, 1 << 12));
        }
        World {
            engine,
            records,
            _cmds: cmds,
        }
    }

    /// A print of `coin` stamped `t_ms` after [`T0`], heard `at_ms` after it.
    fn say(&mut self, coin: usize, id: u64, t_ms: i64, at_ms: i64) {
        let name = ["AUSDT", "BUSDT"][coin];
        let t = T0 + t_ms;
        let text = format!(
            r#"{{"stream":"x","data":{{"e":"trade","E":{t},"T":{t},"s":"{name}","t":{id},"p":"1.5","q":"1","X":"MARKET","m":true}}}}"#
        );
        let heard = (T0 + at_ms) * MS;
        self.turn(at_ms);
        let stamp = Stamp {
            rx_ns: heard,
            got_ns: heard,
        };
        self.engine.hub.message(0, text.as_bytes(), stamp);
    }

    fn turn(&mut self, at_ms: i64) {
        let now = (T0 + at_ms) * MS;
        self.engine.hub.holes(now);
        self.engine.hub.release(now);
    }

    fn heard(&self) -> &[Heard] {
        &self.engine.hub.core.0
    }

    fn withheld(&self) -> u64 {
        self.engine.hub.shared.withheld.load(Relaxed)
    }
}

/// Coin 0 every 10 ms; its ids 20 - 39 come 900 ms after the others; coin 1 goes on beside it.
#[test]
fn the_line_gives_late_prints_in_their_order() {
    let mut w = World::new(Some(2_000));
    let mut all: Vec<(i64, usize, u64, i64)> = Vec::new();
    for i in 0..100 {
        let late = (20..40).contains(&i);
        all.push((
            10 * i + if late { 900 } else { 4 },
            0,
            100 + i as u64,
            10 * i,
        ));
        all.push((10 * i + 5, 1, 500 + i as u64, 10 * i + 1));
    }
    all.sort_unstable();
    for (at, coin, id, t) in all {
        w.say(coin, id, t, at);
    }
    for ms in (2_000..6_000).step_by(100) {
        w.turn(ms);
    }
    let want: Vec<Heard> = (0..100)
        .flat_map(|i| [Heard::Print(0, 100 + i), Heard::Print(1, 500 + i)])
        .collect();
    assert_eq!(w.heard(), want);
    assert_eq!(w.withheld(), 0);
}

#[test]
fn one_milliseconds_ids_go_in_order_and_nothing_before_its_time() {
    let mut w = World::new(Some(2_000));
    for id in [10, 12, 11] {
        w.say(0, id, 0, 5);
    }
    w.turn(2_004);
    assert!(w.heard().is_empty());
    w.turn(2_005);
    let want = [10, 11, 12].map(|id| Heard::Print(0, id));
    assert_eq!(w.heard(), want);
}

#[test]
fn a_gap_holds_the_line_ten_seconds_and_is_then_a_hole() {
    let mut w = World::new(Some(2_000));
    w.say(0, 1, 0, 5);
    w.say(1, 1, 1, 6);
    // id 2 of coin 0 never comes
    w.say(0, 3, 20, 25);
    w.say(1, 2, 30, 35);
    for ms in (100..10_000).step_by(100) {
        w.turn(ms);
    }
    // what was before the gap has left; the other coin's later print waits with it
    assert_eq!(w.heard(), [Heard::Print(0, 1)]);
    w.turn(10_100);
    let after = &w.heard()[1..];
    assert_eq!(
        after,
        [
            Heard::Hole(0),
            Heard::Gap(0, false),
            Heard::Print(1, 1),
            Heard::Print(0, 3),
            Heard::Print(1, 2)
        ]
    );
}

#[test]
fn live_a_jump_stops_the_coin_before_the_print_is_judged() {
    let mut w = World::new(None);
    w.say(0, 1, 0, 5);
    w.say(0, 3, 20, 25);
    // filled in time, at the newer print's own ms: given, and the coin is free
    w.say(0, 2, 20, 30);
    assert_eq!(
        w.heard(),
        [
            Heard::Print(0, 1),
            Heard::Gap(0, true),
            Heard::Print(0, 3),
            Heard::Print(0, 2),
            Heard::Gap(0, false)
        ]
    );
}

#[test]
fn live_a_filled_print_that_must_be_withheld_is_a_hole() {
    let mut w = World::new(None);
    w.say(0, 1, 0, 5);
    w.say(0, 3, 20, 25);
    w.say(0, 2, 10, 30);
    assert_eq!(w.withheld(), 1);
    assert_eq!(w.heard()[3..], [Heard::Hole(0), Heard::Gap(0, false)]);
}

#[test]
fn live_a_gap_not_filled_in_two_seconds_is_a_hole() {
    let mut w = World::new(None);
    w.say(0, 1, 0, 5);
    w.say(0, 3, 20, 25);
    w.turn(2_000);
    assert_eq!(w.heard().len(), 3);
    w.turn(2_100);
    assert_eq!(w.heard()[3..], [Heard::Hole(0), Heard::Gap(0, false)]);
}

/// L2: with no word anywhere, both connections are asked anew, and the log says so.
#[test]
fn five_seconds_without_a_word_replaces_every_connection() {
    let mut w = World::new(None);
    w.engine.word_ns = now_ns() - 6 * 1_000_000_000;
    w.engine.step();
    assert_eq!(w.engine.hub.shared.want.load(Relaxed), 0b11);
    let mut told = false;
    while let Some(r) = w.records.pop() {
        told |= matches!(r, Rec::Deaf { secs: 6, .. });
    }
    assert!(told);
    w.engine.hub.shared.want.store(0, Relaxed);
    w.engine.checked_ns = 0;
    w.engine.step();
    assert_eq!(
        w.engine.hub.shared.want.load(Relaxed),
        0,
        "not again at once"
    );
}

#[test]
fn a_hole_is_one_line_with_the_prints_at_its_edges() {
    let mut w = World::new(None);
    w.say(0, 7, 0, 5);
    w.say(0, 10, 20, 25);
    w.turn(2_100);
    let mut lines = Vec::new();
    while let Some(r) = w.records.pop() {
        if let Rec::Hole {
            coin,
            from,
            to,
            at_ns,
        } = r
        {
            let name = ["AUSDT", "BUSDT"][usize::from(coin)];
            lines.push(crate::disk::hole_line(at_ns, name, from, to));
        }
    }
    let want = format!(
        "{}\thole\tAUSDT from=7 from_ms={T0} from_px=1.50000000 to=10 to_ms={} to_px=1.50000000 lost=2",
        (T0 + 2_100) * MS,
        T0 + 20
    );
    assert_eq!(lines, [want]);
}

/// The dry form, its delay line on: the gate hears the prints. Lines of a shut gate over four minutes, each print heard
/// `late_ms` after its stamp; the first minute is a part of one and is not judged.
fn shut_lines(late_ms: i64) -> usize {
    let mut w = World::new(Some(2_000));
    let shared = w.engine.hub.shared.clone();
    shared.rtt_limit_ns.store(5 * MS, Relaxed);
    shared.judged_only.store(true, Relaxed);
    let mut lines = 0;
    for i in 0..480 {
        let t = 500 * i;
        w.say(0, 1 + i as u64, t, t + late_ms);
        shared.offset_at_ns.store((T0 + t) * MS, Relaxed);
        w.engine.judge_clock((T0 + t + late_ms) * MS);
        while let Some(r) = w.records.pop() {
            lines += usize::from(matches!(r, Rec::WouldShut { .. }));
        }
    }
    lines
}

#[test]
fn the_dry_gate_with_the_line_hears_its_prints() {
    assert_eq!(shut_lines(1), 1);
    assert_eq!(shut_lines(8), 4);
}

/// Spec 17's told trade of one coin through the first thread and the dry core, with the prints of a contract our rules never
/// trade beside it (one a millisecond round the trade) or not: the rows, and the notes as (what, when written).
fn told(others: bool, full: bool) -> (Vec<String>, Vec<(String, i64)>) {
    const H: i64 = 60_000_000;
    // (T, coin, price in 1e-5, qty, taker buys)
    let mut tape: Vec<(i64, usize, i64, i64, bool)> = Vec::new();
    let start = H + 52_196 - 1_100_000;
    tape.extend(
        (start..H + 52_196)
            .step_by(250)
            .map(|t| (t, 0, 98_501, 1, true)),
    );
    for (ms, px, qty, buy) in [
        (52_196, 98_501, 1_000, true),
        (53_182, 99_000, 1_000, true),
        (53_195, 102_350, 1_000, true),
        (53_196, 103_420, 1, true),
        (53_196, 103_510, 1, true),
        (53_197, 103_530, 1, true),
        (53_197, 96_600, 1, false),
        (53_198, 104_000, 1_000, true),
        (53_200, 104_060, 1_000, true),
        (53_201, 104_130, 1_000, true),
        (53_204, 104_338, 1_000, true),
        (53_206, 104_487, 1_000, true),
        (53_212, 100_187, 1_000, false),
        (53_216, 100_100, 1_000, false),
    ] {
        tape.push((H + ms, 0, px, qty, buy));
    }
    let (mut t, mut px) = (H + 53_250, 100_000);
    while t < H + 70_000 {
        tape.push((t, 0, px, 1_000, t % 500 == 0));
        px = if t < H + 56_600 {
            px - 380
        } else {
            (px + 150).min(96_600)
        };
        t += 250;
    }
    if others {
        let quiet = (start..H + 70_000).step_by(100);
        let thick = H + 52_000..H + 54_000;
        tape.extend(quiet.chain(thick).map(|t| (t, 1, 100_000, 1, true)));
    }
    // of one millisecond the other contract's print comes first
    tape.sort_by_key(|p| (p.0, 1 - p.1));

    let mut sym = Symbols::default();
    for n in ["AUSDT", "BUSDC"] {
        sym.insert(n.as_bytes()).unwrap();
    }
    let (producer, mut records) = ring::<Rec>(1 << 16);
    let (_cmds, rx) = sync_channel(4);
    let core = crate::core::Dry::new(2, Default::default(), None);
    let mut engine = Engine::new(sym, core, producer, Arc::default(), rx, 2, false);
    if full {
        engine = engine.with_full([1]);
    }
    let mut rules = Rules::new(1_000, E8 / 10, 5 * E8, true, false, Some(1_000));
    engine.hub.core.rules(Coin(0), rules, false);
    rules.foreign = true;
    engine.hub.core.rules(Coin(1), rules, false);

    let (mut now, mut ids) = (start, [0u64; 2]);
    let (mut rows, mut notes) = (Vec::new(), Vec::new());
    for (t, coin, px, qty, buy) in tape {
        let heard = t + 2;
        while now < heard - 1 {
            now += 1;
            engine.hub.due(now * MS);
        }
        ids[coin] += 1;
        let text = format!(
            r#"{{"stream":"x","data":{{"e":"trade","E":{t},"T":{t},"s":"{}","t":{},"p":"{}.{:05}","q":"{qty}","X":"MARKET","m":{}}}}}"#,
            ["AUSDT", "BUSDC"][coin],
            ids[coin],
            px / 100_000,
            px % 100_000,
            !buy,
        );
        let stamp = Stamp {
            rx_ns: heard * MS,
            got_ns: heard * MS,
        };
        engine.hub.message(0, text.as_bytes(), stamp);
        while let Some(r) = records.pop() {
            match r {
                Rec::Note { note, why, at_ns } => notes.push((format!("{note:?} {why:?}"), at_ns)),
                Rec::Row(row) => rows.push(format!("{row:?}")),
                Rec::Print(p) => assert!(!full || p.coin == 0, "dropped before the core"),
                Rec::Risk(_) => {}
                other => rows.push(format!("{other:?}")),
            }
        }
    }
    (rows, notes)
}

#[test]
fn the_contracts_we_never_trade_change_nothing_of_ours() {
    // `lines ours` with the contract's prints reaching the core, and `lines full+ours`, where they are dropped before it
    for full in [false, true] {
        change_nothing(full);
    }
}

fn change_nothing(full: bool) {
    let (rows, notes) = told(false, full);
    let sends = rows.iter().filter(|l| l.contains("what: Send")).count();
    let exits = rows.iter().filter(|l| l.contains("what: Exit")).count();
    assert!(sends > 0 && exits > 0, "the tape trades: {rows:?}");
    let (with_rows, with_notes) = told(true, full);
    // every send, fill and exit, to the byte
    assert_eq!(with_rows, rows);
    let what = |n: &[(String, i64)]| n.iter().map(|(w, _)| w.clone()).collect::<Vec<_>>();
    assert_eq!(what(&with_notes), what(&notes));
    // The dry run's clock runs by the stamps: with no print of a traded coin to carry it, an act of the clock is written
    // later. Alone, one coin is silent for 250 ms at a time; of some hundreds of coins one prints every millisecond.
    for ((_, with), (_, alone)) in with_notes.iter().zip(&notes) {
        assert!((0..250 * MS).contains(&(alone - with)), "{alone} {with}");
    }
}

/// В-409: a left-out coin is given up only when it holds nothing; one that never left the feed keeps what it knows, one
/// that did starts anew and its next print is no gap.
#[test]
fn a_left_out_coin_is_given_up_when_it_holds_nothing() {
    let mut w = World::new(None);
    let freed = |w: &World| w.engine.hub.shared.freed.lock().unwrap().clone();
    let out = |w: &mut World, out| {
        w.engine.command(Cmd::Out { coin: Coin(0), out });
        w.engine.let_go();
    };
    w.say(0, 1, 0, 1);
    w.engine.hub.core.1 = Some(0);
    out(&mut w, true);
    assert!(freed(&w).is_empty(), "a lot is open");
    out(&mut w, false);
    assert!(!w.heard().contains(&Heard::Renewed(0)));
    out(&mut w, true);
    w.engine.hub.core.1 = None;
    w.engine.let_go();
    assert_eq!(freed(&w), [0]);
    out(&mut w, false);
    assert_eq!(w.heard().last(), Some(&Heard::Renewed(0)));
    w.say(0, 900, 5_000, 5_001);
    assert!(!w.heard().contains(&Heard::Gap(0, true)), "{:?}", w.heard());
}
