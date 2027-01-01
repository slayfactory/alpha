//! The feed's two connections, one behind or cut, in made time: what the core is given, and when it is told of a gap or a loss.

use super::*;
use crate::ring::{ring, Consumer};
use std::sync::mpsc::{sync_channel, SyncSender};

const MS: i64 = NS_IN_MS;
const T0: i64 = 1_800_000_000_000;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Heard {
    Print(u16, u64),
    Gap(u16, bool),
    Hole(u16),
}

#[derive(Default)]
struct Ear(Vec<Heard>);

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
