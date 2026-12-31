//! The second reading's tapes of the guard, in made time: an exchange that answers late, never or with a refusal.

use std::cell::RefCell;
use std::io;
use std::rc::Rc;

use alpha_bot::types::{Ns, E8, NS_IN_MS};
use alpha_bot_guard::{Answer, Guard, Lane, Mark, Rest, Said, Why};
use alpha_bot_hands::pulse::{self, Reply};
use alpha_bot_hands::Tick;
use alpha_bot_wire::{Account, Key, Symbol};

const T0: i64 = 1_800_000_000_000;
const MINUTE: i64 = 60_000;
const A: (&str, &str, &str) = ("AUSDT", "20.0", "LONG");

#[derive(Default)]
struct Ex {
    /// The exchange's own clock, ms: the monotonic one of the guard too.
    clock: i64,
    pos: Vec<(&'static str, &'static str, &'static str)>,
    orders: Vec<&'static str>,
    stops: Vec<&'static str>,
    refuse_lists: bool,
    refuse_close: bool,
    cancel_hangs: bool,
    /// Every request: when, its weight, what.
    asked: Vec<(i64, i64, String)>,
    closes: Vec<i64>,
    answers: Vec<(i64, Lane, io::Result<Answer>)>,
}

impl Ex {
    fn take(&mut self, method: &str, path: &str) -> io::Result<(u16, String)> {
        let param = |k: &str| {
            let after = path.split_once(k).map_or("", |p| p.1);
            after.split('&').next().unwrap_or("").to_string()
        };
        let ts: i64 = param("timestamp=").parse().unwrap();
        let weight = match () {
            () if path.contains("/openOrders") || path.contains("/openAlgoOrders") => 40,
            () if path.contains("positionRisk") => 5,
            () if method == "POST" => 0,
            () => 1,
        };
        self.asked
            .push((self.clock, weight, format!("{method} {path}")));
        if ts > self.clock + 1_000 || ts < self.clock - 5_000 {
            return Ok((400, r#"{"code":-1021}"#.into()));
        }
        let list = |v: &[&str]| {
            let rows: Vec<String> = v.iter().map(|s| format!(r#"{{"symbol":"{s}"}}"#)).collect();
            format!("[{}]", rows.join(","))
        };
        if path.contains("/openOrders") || path.contains("/openAlgoOrders") {
            if self.refuse_lists {
                return Ok((503, "{}".into()));
            }
            let algo = path.contains("Algo");
            return Ok((200, list(if algo { &self.stops } else { &self.orders })));
        }
        if path.contains("positionRisk") {
            let rows: Vec<String> = self.pos.iter().map(|(s, a, side)| format!(r#"{{"symbol":"{s}","positionSide":"{side}","positionAmt":"{a}","entryPrice":"1.0"}}"#)).collect();
            return Ok((200, format!("[{}]", rows.join(","))));
        }
        let symbol = param("symbol=");
        if method == "DELETE" {
            if self.cancel_hangs {
                return Err(io::ErrorKind::TimedOut.into());
            }
            if path.contains("algo") {
                self.stops.retain(|o| *o != symbol);
            } else {
                self.orders.retain(|o| *o != symbol);
            }
            return Ok((200, "{}".into()));
        }
        self.closes.push(self.clock);
        if self.refuse_close {
            return Ok((400, r#"{"code":-4000}"#.into()));
        }
        let side = param("positionSide=");
        self.pos.retain(|p| !(p.0 == symbol && p.2 == side));
        Ok((200, "{}".into()))
    }
}

struct R(Rc<RefCell<Ex>>);

impl Rest for R {
    fn start(&mut self, lane: Lane, method: &'static str, path: String) {
        let mut x = self.0.borrow_mut();
        let answer = x.take(method, &path).map(|(status, body)| Answer {
            status,
            body: body.into_bytes(),
            ..Answer::default()
        });
        // what hangs fails as the real connection does, after its wait
        let due = x.clock + if answer.is_ok() { 5 } else { 2_000 };
        x.answers.push((due, lane, answer));
    }

    fn done(&mut self) -> Option<(Lane, io::Result<Answer>)> {
        let mut x = self.0.borrow_mut();
        let now = x.clock;
        let i = x.answers.iter().position(|a| a.0 <= now)?;
        let (_, lane, answer) = x.answers.remove(i);
        Some((lane, answer))
    }
}

fn account() -> Account {
    let mut der = vec![
        0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04,
        0x20,
    ];
    der.extend([7; 32]);
    Account::new(b"MADEUPKEY", Key::ed25519_pkcs8(&der).unwrap(), true).unwrap()
}

struct W {
    x: Rc<RefCell<Ex>>,
    g: Guard<R>,
    said: Vec<(i64, Said)>,
    /// The local wall clock against the exchange's.
    step: i64,
    /// What the guard's file holds.
    mark: Option<Mark>,
    last: Option<Reply>,
    /// When the last pulse was given.
    spoke: i64,
}

impl W {
    fn new(f: impl FnOnce(&mut Ex)) -> W {
        let mut e = Ex {
            clock: T0,
            ..Ex::default()
        };
        f(&mut e);
        let x = Rc::new(RefCell::new(e));
        W {
            g: Guard::new(R(x.clone()), account(), 500 * E8),
            x,
            said: Vec::new(),
            step: 0,
            mark: None,
            last: None,
            spoke: 0,
        }
    }

    /// A pulse every 100 ms while the bot is `alive`, the guard's turn every 20 ms.
    fn run(&mut self, ms: i64, alive: bool, names: &[&[u8]]) {
        let end = self.x.borrow().clock + ms;
        while self.x.borrow().clock < end {
            let clock = self.x.borrow().clock;
            let mono: Ns = clock * NS_IN_MS;
            if alive && clock % 100 == 0 {
                let mut b = [0; pulse::BEAT_MAX];
                let names = names.iter().map(|n| Symbol::new(n).unwrap());
                let n = pulse::write(&mut b, mono, 9, names);
                self.last = self.g.beat(&b[..n], mono);
                self.spoke = clock;
            }
            let said = &mut self.said;
            let at = Tick {
                at: (clock + self.step) * NS_IN_MS,
                mono,
            };
            self.g.tick(at, &mut |s| said.push((clock, s)));
            if let Some(m) = self.g.unsaved() {
                self.mark = Some(m);
                self.g.saved();
            }
            self.x.borrow_mut().clock += 20;
        }
    }

    fn fired(&self) -> Vec<Why> {
        let of = |s: &(i64, Said)| match s.1 {
            Said::Fired(why) => Some(why),
            _ => None,
        };
        self.said.iter().filter_map(of).collect()
    }

    fn flat_said(&self) -> bool {
        self.said.iter().any(|s| s.1 == Said::Flat)
    }

    /// Ms from the last pulse to the last close.
    fn sold_after(&self) -> i64 {
        let x = self.x.borrow();
        assert!(x.pos.is_empty(), "not sold: {:?}", self.said);
        x.closes.last().unwrap() - self.spoke
    }

    /// The most weight taken in one of the exchange's minutes.
    fn weight(&self) -> i64 {
        let x = self.x.borrow();
        let of = |m: i64| {
            let asked = x.asked.iter().filter(|a| a.0 / MINUTE == m);
            asked.map(|a| a.1).sum::<i64>()
        };
        x.asked.iter().map(|a| of(a.0 / MINUTE)).max().unwrap_or(0)
    }
}

#[test]
fn a_step_of_the_wall_clock_fires_nothing() {
    for by in [900, 1_100, 3_000, -4_000] {
        let mut w = W::new(|x| x.pos = vec![A]);
        w.run(5_040, true, &[b"AUSDT"]);
        w.step = by;
        w.run(10_000, true, &[b"AUSDT"]);
        assert_eq!(w.fired(), [], "{by}");
    }
}

#[test]
fn a_clock_behind_still_sells_a_dead_bot() {
    let mut w = W::new(|x| x.pos = vec![A]);
    w.run(5_040, true, &[b"AUSDT"]);
    w.step = -4_000;
    w.run(500, true, &[b"AUSDT"]);
    w.run(20_000, false, &[]);
    assert_eq!(w.fired(), [Why::Silence]);
    assert!(w.sold_after() <= 1_100);
}

#[test]
fn refused_lists_hold_no_close() {
    let mut w = W::new(|x| {
        x.pos = vec![A];
        x.refuse_lists = true;
    });
    w.run(3_000, true, &[b"AUSDT"]);
    w.run(180_000, false, &[]);
    assert!(w.sold_after() <= 1_100);
    assert!(w.weight() <= 1_200, "{}", w.weight());
    // not flat while the lists do not answer: they are asked again, at the pace of the weight
    assert!(!w.flat_said());
}

#[test]
fn a_cancel_that_never_answers_holds_no_close() {
    let mut w = W::new(|x| {
        x.pos = vec![A];
        x.orders = vec!["BUSDT"];
        x.cancel_hangs = true;
    });
    w.run(3_000, true, &[b"AUSDT", b"BUSDT"]);
    w.run(600_000, false, &[]);
    assert!(w.sold_after() <= 1_100);
    assert!(w.weight() <= 1_200, "{}", w.weight());
}

#[test]
fn refused_closes_stay_inside_the_weight_and_flat_is_quiet() {
    let mut w = W::new(|x| {
        x.pos = vec![A];
        x.orders = vec!["AUSDT"];
        x.refuse_close = true;
    });
    w.run(3_000, true, &[b"AUSDT"]);
    w.run(200_000, false, &[]);
    assert!(w.weight() <= 1_200, "{}", w.weight());
    // tried at the pace of the positions, never held by the lists' count
    let closes = w.x.borrow().closes.clone();
    assert!(closes.len() > 350, "{}", closes.len());
    assert!(closes.windows(2).all(|c| c[1] - c[0] <= 600));
    w.x.borrow_mut().refuse_close = false;
    w.run(20_000, false, &[]);
    assert!(w.flat_said() && w.x.borrow().pos.is_empty());
    let from = w.x.borrow().asked.len();
    w.run(60_000, false, &[]);
    let after: Vec<String> = w.x.borrow().asked[from..]
        .iter()
        .map(|a| a.2.clone())
        .collect();
    assert!(after.len() <= 6, "{after:?}");
    assert!(after.iter().all(|a| a.contains("positionRisk")));
    // a coin that appears then is sold too
    w.x.borrow_mut().pos = vec![A];
    w.run(11_000, false, &[]);
    assert!(w.x.borrow().pos.is_empty());
}

#[test]
fn a_guard_started_again_sells_and_the_bot_hears_it() {
    let mut w = W::new(|x| {
        x.pos = vec![A];
        x.refuse_close = true;
    });
    w.run(3_000, true, &[b"AUSDT"]);
    w.run(3_000, false, &[]);
    let mark = w.mark.unwrap();
    assert_eq!((mark.fired, mark.run), (true, 9));
    // the guard's process is started again, the bot is dead
    w.g = Guard::new(R(w.x.clone()), account(), 500 * E8);
    w.g.restore(mark, w.x.borrow().clock * NS_IN_MS);
    w.x.borrow_mut().refuse_close = false;
    w.run(60_000, false, &[]);
    assert!(w.x.borrow().pos.is_empty());
    w.run(1_000, true, &[b"AUSDT"]);
    assert_eq!(w.last, Some(Reply::Fired));
}

#[test]
fn an_armed_guard_started_again_beside_a_dead_bot_sells() {
    let mut w = W::new(|x| x.pos = vec![A]);
    w.run(3_000, true, &[b"AUSDT"]);
    let mark = w.mark.unwrap();
    assert!(!mark.fired);
    let start = |w: &mut W| {
        w.g = Guard::new(R(w.x.clone()), account(), 500 * E8);
        w.g.restore(mark, w.x.borrow().clock * NS_IN_MS);
    };
    // beside a living bot it sells nothing
    start(&mut w);
    w.run(5_000, true, &[b"AUSDT"]);
    assert_eq!(w.fired(), []);
    start(&mut w);
    w.spoke = w.x.borrow().clock;
    w.run(5_000, false, &[]);
    assert_eq!(w.fired(), [Why::Silence]);
    assert!(w.sold_after() <= 1_100);
}

#[test]
fn two_coins_and_both_sides_leave_together() {
    let mut w = W::new(|x| {
        x.pos = vec![A, ("AUSDT", "-10.0", "SHORT"), ("BUSDT", "5", "LONG")];
        x.orders = vec!["AUSDT", "CUSDT"];
        x.stops = vec!["AUSDT"];
    });
    w.run(3_000, true, &[b"AUSDT", b"BUSDT"]);
    w.run(20_000, false, &[]);
    let x = w.x.borrow();
    assert_eq!(x.closes.len(), 3);
    assert_eq!(x.closes.iter().min(), x.closes.iter().max());
    assert!(x.pos.is_empty() && x.orders.is_empty() && x.stops.is_empty());
    assert!(w.flat_said());
    // the stop stood until the coins it covers were gone
    let stop = x.asked.iter().find(|a| a.2.contains("algoOpenOrders"));
    assert!(stop.unwrap().0 > x.closes[0]);
}

#[test]
fn the_mark_on_disk() {
    let dir = std::env::temp_dir().join(format!("guard-mark-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("mark");
    assert_eq!(Mark::load(&path).unwrap(), None);
    let mark = Mark {
        run: 12,
        fired: true,
        since_ms: T0,
    };
    mark.save(&path).unwrap();
    assert_eq!(Mark::load(&path).unwrap(), Some(mark));
    // a torn file is a fired one
    std::fs::write(&path, "alpha-bot guard 1\n12 0").unwrap();
    assert!(Mark::load(&path).unwrap().unwrap().fired);
    std::fs::remove_dir_all(&dir).unwrap();
}
