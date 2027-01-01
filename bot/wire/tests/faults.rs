//! The faults of the verifier's record (`docs/research/reviews/tk1129-verifier-2026-12-31-wire.md`), each from its own sample. Where the
//! fault is what the core makes of an answer, the core's own lot hears it.

mod samples;

use alpha_bot::bars::Colour;
use alpha_bot::coin::Rules;
use alpha_bot::exits::{Ids, Lot, Plan};
use alpha_bot::size::stop_share;
use alpha_bot::types::{Act, Answer, Coin, Kind, Order, OrderId, Out, Said, Side, E8};
use alpha_bot_wire::limits::Room;
use alpha_bot_wire::recover::List;
use alpha_bot_wire::{
    Account, ClientId, Coins, Contract, Heard, Hearer, Key, Limits, Symbol, Unsendable, Writer,
};
use samples::*;

const T0: i64 = 1_702_555_534_000;
const MS: i64 = 1_000_000;

fn coins() -> Coins {
    Coins::new(vec![Contract {
        symbol: Symbol::new(b"BTCUSDT").unwrap(),
        tick: 1_000_000,
        step: 100_000,
    }])
}

fn hearer() -> Hearer {
    Hearer::new(START, coins())
}

/// What the docs tell, one after another, the counts of the limits left out.
fn hear(h: &mut Hearer, docs: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for doc in docs {
        h.feed(doc.as_bytes(), T0, &mut |heard| {
            if !matches!(heard, Heard::Count { .. }) {
                out.push(format!("{heard:?}"));
            }
        });
    }
    out
}

/// A lot of 0.100 BTC whose entry is order 1, sent at `T0`.
struct Bench {
    hearer: Hearer,
    lot: Lot,
    ids: Ids,
    out: Out,
}

impl Bench {
    fn new() -> Bench {
        let (mut ids, mut out) = (Ids::default(), Out::default());
        let plan = Plan {
            coin: Coin(0),
            side: Side::Long,
            px: 43_187 * E8,
            qty: E8 / 10,
            stop: stop_share(44_000 * E8, 43_000 * E8),
            rules: Rules::new(1_000_000, 100_000, 5 * E8, true, false, Some(1_000)),
            takes: true,
            sig_ms: T0,
        };
        let lot = Lot::send(plan, Colour::new(Side::Long, i64::MAX), &mut ids, &mut out);
        Bench {
            hearer: hearer(),
            lot,
            ids,
            out,
        }
    }

    /// One message, heard and given to the lot `at_ms` after the send.
    fn feed(&mut self, doc: &str, at_ms: i64) -> Vec<String> {
        let mut said = Vec::new();
        let mut answers: Vec<Answer> = Vec::new();
        self.hearer.feed(doc.as_bytes(), T0 + at_ms, &mut |heard| {
            if let Heard::Answer(a) = heard {
                answers.push(a);
            }
            if !matches!(heard, Heard::Count { .. }) {
                said.push(format!("{heard:?}"));
            }
        });
        for a in answers {
            self.out.clear();
            self.lot
                .on_answer(&a, (T0 + at_ms) * MS, &mut self.ids, &mut self.out);
        }
        said
    }

    fn accepted(&mut self) {
        let new = update("NEW", "NEW", "GTX", ["0.100", "0", "0", "0"], 0).replace("r7-5", "r7-1");
        self.feed(&new, 5);
    }
}

#[test]
fn f1_a_refused_cancel_kills_nothing() {
    for code in [-1003, -1001, -1015, -1021] {
        let mut b = Bench::new();
        b.accepted();
        b.lot.flatten((T0 + 100) * MS, &mut b.ids, &mut b.out);
        for k in 0..3 {
            b.feed(&error("x1", 429, code), 110 + k);
            assert!(!b.lot.done(), "{code} at the refusal {k}");
        }
    }
}

#[test]
fn f2_a_refused_question_is_a_question_to_ask_again() {
    for code in [-1003, -1001, -1015, -1021, -2019] {
        let mut h = hearer();
        let new = update("NEW", "NEW", "GTX", ["0.100", "0", "0", "0"], 0);
        hear(&mut h, &[&new]);
        let got = hear(&mut h, &[&error("q5", 429, code)]);
        assert!(!got.iter().any(|g| g.contains("Answer")), "{code}: {got:?}");
        assert!(
            got.contains(&"Ask(OrderId(5))".to_string()),
            "{code}: {got:?}"
        );
    }
}

#[test]
fn f4_what_is_not_known_is_asked_and_kills_nothing() {
    for doc in [
        r#"{"id":"n1","status":408,"error":{"code":-1,"msg":"x"}}"#,
        r#"{"id":"n1","status":503,"error":{"code":0,"msg":"Unknown error, please check your request or try again later."}}"#,
        r#"{"id":"n1","status":408}"#,
        r#"{"id":"n1","status":400,"error":{"code":-9999,"msg":"a new one"}}"#,
        r#"{"id":"n1","status":200,"result":{"orderId":32"#,
    ] {
        let mut b = Bench::new();
        let got = b.feed(doc, 40);
        assert!(
            got.contains(&"Ask(OrderId(1))".to_string()),
            "{doc}: {got:?}"
        );
        assert!(!got.iter().any(|g| g.contains("Answer")), "{doc}: {got:?}");
        assert!(!b.lot.done(), "{doc}");
    }
    // heard as resting, then a failure to its place
    let mut b = Bench::new();
    b.accepted();
    b.feed(&error("n1", 503, -1001), 50);
    assert!(!b.lot.done());
}

#[test]
fn f6_no_open_state_after_the_death_and_no_guessed_status() {
    let mut h = hearer();
    let gone = update(
        "CANCELED",
        "CANCELED",
        "GTX",
        ["0.100", "0.040", "0", "0"],
        0,
    );
    hear(&mut h, &[&gone]);
    let got = hear(&mut h, &[STATUS_REPLY]);
    assert!(got.is_empty(), "{got:?}");
    for doc in [
        STATUS_REPLY.replace(r#""status":"PARTIALLY_FILLED","#, ""),
        STATUS_REPLY.replace("PARTIALLY_FILLED", "PENDING_NEW_KIND"),
        PLACE_REPLY.replace(r#""status":"NEW","#, ""),
        update("SOMETHING_NEW", "NEW", "GTX", ["0.100", "0", "0", "0"], 0),
    ] {
        let got = hear(&mut hearer(), &[&doc]);
        assert!(got.contains(&"Broken".to_string()), "{doc}: {got:?}");
        assert!(!got.iter().any(|g| g.contains("Answer")), "{doc}: {got:?}");
    }
}

#[test]
fn f7_both_trades_of_the_states_millisecond_are_heard() {
    let row = |id: u64| {
        format!(
            r#"{{"id":{id},"orderId":325078477,"price":"43187.00","qty":"0.040","symbol":"BTCUSDT","maker":true,"time":1702555534480}}"#
        )
    };
    // the state of 0.040 at 1702555534480, then the list holds both trades of that ms
    let list = format!("[{},{}]", row(11), row(12));
    let mut h = hearer();
    hear(&mut h, &[STATUS_REPLY]);
    let mut got = Vec::new();
    h.list(List::Trades, list.as_bytes(), &mut |heard| {
        if let Heard::Answer(a) = heard {
            got.push(a.said);
        }
    });
    // a state hides no fill: the caller takes the larger of the trades' sum and the state's total
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(got
        .iter()
        .all(|g| matches!(g, Said::Filled { qty, .. } if *qty == E8 / 25)));
}

#[test]
fn f8_a_refused_start_is_told() {
    for doc in [
        error("l", 400, -4056),
        error("s", 503, -1001),
        error("p", 503, -1007),
        r#"{"id":"p","status":503}"#.to_string(),
    ] {
        let got = hear(&mut hearer(), &[&doc]);
        assert!(
            got.iter().any(|g| g.starts_with("Failed")),
            "{doc}: {got:?}"
        );
    }
}

/// The request of one act, as text.
fn request(w: &Writer, act: Act) -> String {
    let mut out = Vec::with_capacity(768);
    w.act(&act, &coins(), 1, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

fn writer(start: u64) -> Writer {
    let account = Account::new(b"key", Key::hmac(b"secret"), false).unwrap();
    Writer::new(start, account)
}

#[test]
fn f3_an_order_of_the_run_before_is_cancelled_by_its_own_text() {
    // this run is 8, the order on the exchange is r7-5
    let (mut w, mut h) = (writer(8), Hearer::new(8, coins()));
    let mut found = None;
    h.list(List::OpenOrders, OPEN_ORDERS.as_bytes(), &mut |heard| {
        if let Heard::Foreign {
            client: Some(c), ..
        } = heard
        {
            found = Some(c);
        }
    });
    let old = found.unwrap();
    assert_eq!(old, ClientId { start: 7, n: 5 });
    let id = OrderId(900);
    assert!(w.adopt(id, old) && h.adopt(id, old));
    assert_eq!(w.client(id), old);
    let coin = Coin(0);
    for act in [
        Act::Cancel {
            id,
            coin,
            sig_ms: 0,
        },
        Act::Ask {
            id,
            coin,
            sig_ms: 0,
        },
    ] {
        let text = request(&w, act);
        assert!(text.contains(r#""origClientOrderId":"r7-5""#), "{text}");
    }
    // its events, its row of the open orders and the replies are order 900's
    let got = hear(
        &mut h,
        &[&update(
            "CANCELED",
            "CANCELED",
            "GTX",
            ["0.100", "0", "0", "0"],
            0,
        )],
    );
    assert!(got[0].contains("id: OrderId(900)"), "{got:?}");
    let mut states = 0;
    h.list(List::OpenOrders, OPEN_ORDERS.as_bytes(), &mut |heard| {
        states += u32::from(matches!(heard, Heard::Foreign { client: None, .. }));
        assert!(!matches!(
            heard,
            Heard::Foreign {
                client: Some(_),
                ..
            }
        ));
    });
    assert_eq!(states, 1);
    // a new order of this run carries this run's number
    assert_eq!(w.client(OrderId(1)), ClientId { start: 8, n: 1 });
    assert!(!w.adopt(OrderId(0), old));
}

#[test]
fn a_name_the_requests_cannot_carry_is_not_traded_and_moves_no_coin() {
    let rows = [
        ("BTCUSDT", 1_000_000, 100_000),
        ("\u{9f99}\u{867e}USDT", 100, E8),
        ("ADAUSDT", 10_000, E8),
    ];
    let coins = Coins::listed(&rows);
    assert_eq!(coins.not_traded().len(), 1);
    assert_eq!(coins.not_traded()[0].0, Coin(1));
    assert_eq!(coins.find(b"ADAUSDT"), Some(Coin(2)));
    assert!(coins.get(Coin(1)).is_none());
    let mut out = Vec::with_capacity(768);
    let cancel = |coin| Act::Cancel {
        id: OrderId(1),
        coin,
        sig_ms: 0,
    };
    let w = writer(7);
    assert_eq!(
        w.act(&cancel(Coin(1)), &coins, 1, &mut out),
        Err(Unsendable::NotTraded)
    );
    assert_eq!(
        w.act(&cancel(Coin(3)), &coins, 1, &mut out),
        Err(Unsendable::UnknownCoin)
    );
    // a hand's order on it is heard as foreign, not as a broken message
    let event = update("NEW", "NEW", "GTX", ["0.100", "0", "0", "0"], 0)
        .replace("BTCUSDT", "\u{9f99}\u{867e}USDT")
        .replace("r7-5", "web_1");
    let got = hear(&mut Hearer::new(START, coins), &[&event]);
    assert_eq!(got, ["Foreign { coin: None, client: None }"]);
}

#[test]
fn after_too_many_the_entries_wait_as_long_as_said() {
    let said = |doc: &str| {
        let mut got = None;
        hearer().feed(doc.as_bytes(), T0, &mut |heard| {
            if let Heard::Hold { code, until_ms } = heard {
                got = Some((code, until_ms - T0));
            }
        });
        got
    };
    let banned = format!(
        r#"{{"id":"n1","status":418,"error":{{"code":-1003,"msg":"x","data":{{"serverTime":{T0},"retryAfter":{}}}}}}}"#,
        T0 + 120_000
    );
    assert_eq!(said(&banned), Some((-1003, 120_000)));
    assert_eq!(said(&error("n1", 429, -1003)), Some((-1003, 60_000)));
    assert_eq!(said(r#"{"id":"p","status":429}"#), Some((-1003, 60_000)));
    // the counts say which window is full
    let full = |count: u32| {
        format!(
            r#"{{"id":"n1","status":429,"error":{{"code":-1015}},"rateLimits":[{{"rateLimitType":"ORDERS","interval":"MINUTE","intervalNum":1,"limit":1200,"count":{count}}}]}}"#
        )
    };
    assert_eq!(said(&full(400)), Some((-1015, 10_000)));
    assert_eq!(said(&full(1200)), Some((-1015, 60_000)));
    let mut limits = Limits::new(Room::default());
    limits.hold(T0 + 10_000);
    let order = |kind| {
        Act::Send(Order {
            id: OrderId(1),
            coin: Coin(0),
            side: Side::Long,
            kind,
            px: 1,
            qty: 1,
            sig_ms: 0,
            at_ms: 0,
        })
    };
    assert!(!limits.take(&order(Kind::Entry), T0 + 9_999));
    for kind in [Kind::Take, Kind::StopLimit, Kind::Market] {
        assert!(limits.take(&order(kind), T0));
    }
    assert!(limits.take(&order(Kind::Entry), T0 + 10_000));
}
