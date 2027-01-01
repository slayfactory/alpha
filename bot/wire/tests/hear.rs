//! Replies and events on the documentation's samples: two roads give one answer, a question's reply holds its trades, the lists after a gap, and
//! broken bytes.

mod samples;

use alpha_bot::types::{Answer, Coin, OrderId, Said, Side, E8};
use alpha_bot_wire::recover::{self, List};
use alpha_bot_wire::{
    Account, ClientId, Coins, Contract, Heard, Hearer, Key, Position, Symbol, Writer,
};
use samples::*;

fn coins() -> Coins {
    let contract = |name: &[u8]| Contract {
        symbol: Symbol::new(name).unwrap(),
        tick: 1_000_000,
        step: 100_000,
    };
    Coins::new(vec![contract(b"BTCUSDT"), contract(b"ADAUSDT")])
}

fn hearer() -> Hearer {
    Hearer::new(START, coins())
}

/// What `docs` tell, one after another, the counts of the limits left out.
fn hear(h: &mut Hearer, docs: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for doc in docs {
        h.feed(doc.as_bytes(), 999, &mut |heard| {
            if !matches!(heard, Heard::Count { .. }) {
                out.push(format!("{heard:?}"));
            }
        });
    }
    out
}

fn answers(h: &mut Hearer, docs: &[&str]) -> Vec<(u32, i64, Said)> {
    let mut out = Vec::new();
    for doc in docs {
        h.feed(doc.as_bytes(), 999, &mut |heard| {
            if let Heard::Answer(Answer { id, stamp_ms, said }) = heard {
                out.push((id.0, stamp_ms, said));
            }
        });
    }
    out
}

/// 0.040 BTC.
const PART: i64 = E8 / 25;
const PRICE: i64 = 43_187 * E8;

fn filled() -> Said {
    Said::Filled {
        px: PRICE,
        qty: PART,
        maker: false,
    }
}

fn trade(t: u64, z: &str) -> String {
    update(
        "TRADE",
        "PARTIALLY_FILLED",
        "GTX",
        ["0.100", z, "0.040", "43187.00"],
        t,
    )
}

#[test]
fn accepted_once_by_either_road() {
    let new = update("NEW", "NEW", "GTX", ["0.100", "0", "0", "0"], 0);
    for docs in [[PLACE_REPLY, &new, &new], [&new, PLACE_REPLY, PLACE_REPLY]] {
        let got = answers(&mut hearer(), &docs);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!((got[0].0, got[0].2), (5, Said::Accepted));
    }
    // the reply's stamp is the exchange's updateTime
    assert_eq!(
        answers(&mut hearer(), &[PLACE_REPLY])[0].1,
        1_702_555_534_435
    );
}

#[test]
fn a_fill_once_by_its_trade_id() {
    let one = trade(11, "0.040");
    let two = trade(12, "0.080");
    let got = answers(&mut hearer(), &[&one, &one, &two, &one, PLACE_REPLY]);
    assert_eq!(
        got,
        [
            (5, 1_568_879_465_651, filled()),
            (5, 1_568_879_465_651, filled())
        ]
    );
}

#[test]
fn a_death_once_and_the_left_is_what_the_exchange_did_not_fill() {
    let canceled = update(
        "CANCELED",
        "CANCELED",
        "GTX",
        ["0.100", "0.040", "0", "0"],
        0,
    );
    let left = Said::Cancelled { left: 100_000 * 60 };
    for docs in [[CANCEL_REPLY, &canceled], [&canceled, CANCEL_REPLY]] {
        let got = answers(&mut hearer(), &docs);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].2, left);
    }
}

#[test]
fn a_post_only_refusal_by_either_road() {
    let expired = update("EXPIRED", "EXPIRED", "GTX", ["0.100", "0", "0", "0"], 0);
    let reply = error("n5", 400, -5022);
    for docs in [[reply.as_str(), &expired], [&expired, &reply]] {
        let got = answers(&mut hearer(), &docs);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].2, Said::Refused);
    }
    // the error has no stamp of the exchange: the caller's time
    assert_eq!(answers(&mut hearer(), &[&reply])[0].1, 999);
    // once it rested, an expiry is a cancellation
    let got = answers(&mut hearer(), &[PLACE_REPLY, &expired]);
    assert_eq!(got[1].2, Said::Cancelled { left: E8 / 10 });
}

#[test]
fn a_questions_reply_is_a_state_and_hides_no_trade() {
    let mut h = hearer();
    let got = answers(&mut h, &[STATUS_REPLY]);
    let state = Said::State {
        filled: PART,
        left: 100_000 * 60,
        px: PRICE,
        open: true,
    };
    assert_eq!(got, [(5, 1_702_555_534_480, state)]);
    // the trade the state holds, late on the stream: told all the same, once
    assert_eq!(answers(&mut h, &[&trade(11, "0.040")]).len(), 1);
    assert!(answers(&mut h, &[&trade(11, "0.040")]).is_empty());
    assert_eq!(answers(&mut h, &[&trade(12, "0.080")]).len(), 1);
}

#[test]
fn errors_say_what_the_table_says() {
    let mut h = hearer();
    let got = hear(
        &mut h,
        &[&error("x5", 400, -2011), &error("q6", 400, -2013)],
    );
    assert!(got[0].contains("Rejected { code: -2011 }"), "{got:?}");
    assert!(got[1].contains("Unknown"), "{got:?}");
    // status unknown: no answer about the order
    let got = hear(
        &mut h,
        &[&error("n8", 503, -1007), r#"{"id":"x9","status":503}"#],
    );
    assert_eq!(got, ["Ask(OrderId(8))", "Ask(OrderId(9))"]);
    // the account is not in hedge mode: the order is rejected and the bot stops
    let got = hear(&mut h, &[&error("n10", 400, -4061)]);
    assert_eq!(got[0], "Stop(-4061)");
    assert!(got[1].contains("Rejected { code: -4061 }"), "{got:?}");
    assert_eq!(hear(&mut h, &[REVOKED]), ["Stop(-2015)"]);
    // a rejected order dies once; a rejected cancel is told each time
    assert_eq!(
        answers(
            &mut h,
            &[&error("n11", 400, -4164), &error("n11", 400, -4164)]
        )
        .len(),
        1
    );
    assert_eq!(
        answers(
            &mut h,
            &[&error("x5", 400, -2011), &error("x5", 400, -2011)]
        )
        .len(),
        2
    );
}

#[test]
fn positions_of_the_stream_and_of_the_reply() {
    let mut h = hearer();
    let mut got = Vec::new();
    h.feed(ACCOUNT_UPDATE.as_bytes(), 0, &mut |x| got.push(x));
    let held = |side, coins, stamp_ms, px| {
        Heard::Position(Position {
            coin: Coin(0),
            side,
            coins,
            stamp_ms,
            px,
        })
    };
    assert_eq!(
        got,
        [
            held(Side::Long, 20 * E8, 1_564_745_798_938, 656_366_500_000),
            held(Side::Short, 10 * E8, 1_564_745_798_938, 656_386_000_000)
        ]
    );
    let mut got = Vec::new();
    h.feed(POSITIONS_REPLY.as_bytes(), 0, &mut |x| got.push(x));
    assert_eq!(
        got,
        [held(Side::Short, 30 * E8, 1_720_736_417_660, 38_500_000)]
    );
}

#[test]
fn the_keys_and_the_counts() {
    let mut h = hearer();
    let got = hear(&mut h, &[LISTEN_KEY_REPLY, LOGON_REPLY, EXPIRED]);
    assert!(got[0].starts_with("ListenKey("), "{got:?}");
    assert_eq!(&got[1..], ["LoggedOn", "StreamLost"]);
    let mut counts = Vec::new();
    h.feed(PLACE_REPLY.as_bytes(), 0, &mut |x| {
        if let Heard::Count { ten_s, minute } = x {
            counts.push((ten_s, minute));
        }
    });
    assert_eq!(counts, [(Some(1), Some(2))]);
}

#[test]
fn an_order_of_another_run_or_of_a_hand_is_foreign() {
    let mut h = hearer();
    let got = hear(
        &mut h,
        &[
            ORDER_UPDATE,
            &update("NEW", "NEW", "GTC", ["1", "0", "0", "0"], 0).replace("r7-5", "r6-5"),
        ],
    );
    assert_eq!(got[0], "Foreign { coin: Some(Coin(0)), client: None }");
    assert!(got[1].contains("start: 6"), "{got:?}");
    assert!(ClientId::read(b"r7-").is_none() && ClientId::read(b"x7-5").is_none());
}

#[test]
fn after_a_gap_the_lists_give_the_same_answers() {
    let mut h = hearer();
    let mut got = Vec::new();
    let open = OPEN_ORDERS.replacen(
        r#""avgPrice":"0.00000","clientOrderId":"r7-5","cumQuote":"0","executedQty":"0""#,
        r#""avgPrice":"7819.01","clientOrderId":"r7-5","cumQuote":"15.6","executedQty":"0.002""#,
        1,
    );
    h.list(List::OpenOrders, open.as_bytes(), &mut |x| {
        got.push(format!("{x:?}"))
    });
    assert!(
        got[0].contains("State { filled: 200000, left: 39800000, px: 781901000000, open: true }"),
        "{got:?}"
    );
    assert_eq!(got[1], "Foreign { coin: Some(Coin(0)), client: None }");
    // the list of trades names the exchange's order number, learnt from the open orders
    let list = TRADE_LIST.replace("325078477", "1917641");
    let mut got = Vec::new();
    for _ in 0..2 {
        h.list(List::Trades, list.as_bytes(), &mut |x| got.push(x));
    }
    let fill = Said::Filled {
        px: 781_901_000_000,
        qty: 200_000,
        maker: true,
    };
    // older than the state, and told all the same, once: the state hides nothing
    assert_eq!(
        got,
        [Heard::Answer(Answer {
            id: OrderId(5),
            stamp_ms: 1_569_514_978_020,
            said: fill
        })]
    );
    got.clear();
    let later = list
        .replace("1569514978020", "1579276756076")
        .replace("698759", "698760");
    h.list(List::Trades, later.as_bytes(), &mut |x| got.push(x));
    assert_eq!(
        got,
        [Heard::Answer(Answer {
            id: OrderId(5),
            stamp_ms: 1_579_276_756_076,
            said: fill
        })]
    );
    // the same trade on the stream is the same trade
    assert!(answers(&mut h, &[&trade(698_760, "0.082")]).is_empty());
    let mut got = Vec::new();
    h.list(List::Trades, TRADE_LIST.as_bytes(), &mut |x| {
        got.push(format!("{x:?}"))
    });
    assert_eq!(got, ["Foreign { coin: Some(Coin(0)), client: None }"]);
    for (body, want) in [
        ("[]", 0),
        (" [ ] ", 0),
        (r#"{"code":-1021,"msg":"x"}"#, 1),
        ("[", 1),
    ] {
        let mut got = Vec::new();
        h.list(List::Trades, body.as_bytes(), &mut |x| got.push(x));
        assert_eq!(got.len(), want, "{body}");
    }
}

#[test]
fn the_questions_after_a_restart() {
    let account = Account::new(b"MADEUPKEY", Key::hmac(b"made-up"), false).unwrap();
    let mut w = Writer::new(START, account);
    w.windows.other_ms = 0;
    let symbol = Symbol::new(b"BTCUSDT").unwrap();
    let mut out = Vec::new();
    let check = |out: &[u8], path: &str, query: &str| {
        let text = std::str::from_utf8(out).unwrap();
        let (got_path, rest) = text.split_once('?').unwrap();
        let (got_query, signature) = rest.split_once("&signature=").unwrap();
        assert_eq!((got_path, got_query), (path, query));
        let mut want = Vec::new();
        w.account().sign(query.as_bytes(), true, &mut want);
        assert_eq!(signature.as_bytes(), &want[..]);
    };
    recover::open_orders(&w, 5, &mut out);
    check(&out, "/fapi/v1/openOrders", "timestamp=5");
    recover::trades(&w, &symbol, Some(12), 5, &mut out);
    check(
        &out,
        "/fapi/v1/userTrades",
        "fromId=12&limit=1000&symbol=BTCUSDT&timestamp=5",
    );
    recover::trades(&w, &symbol, None, 5, &mut out);
    check(
        &out,
        "/fapi/v1/userTrades",
        "limit=1000&symbol=BTCUSDT&timestamp=5",
    );
    recover::positions(&w, 5, &mut out);
    check(&out, "/fapi/v3/positionRisk", "timestamp=5");
}

/// xorshift64*.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) % n as u64) as usize
    }
}

#[test]
fn a_cut_message_is_broken_and_names_at_most_its_order() {
    for doc in every_sample() {
        let doc = doc.trim();
        // a reply about an order: once its id is whole, the order is to be asked about
        let ask = ["n5", "x5", "q5"]
            .iter()
            .any(|id| doc.starts_with(&format!(r#"{{"id":"{id}""#)));
        for n in 0..doc.len() {
            let mut got = Vec::new();
            hearer().feed(&doc.as_bytes()[..n], 0, &mut |x| got.push(x));
            if ask && n >= r#"{"id":"n5""#.len() {
                assert_eq!(got, [Heard::Ask(OrderId(5)), Heard::Broken], "{n} of {doc}");
            } else {
                assert_eq!(got, [Heard::Broken], "cut at {n} of {doc}");
            }
        }
    }
}

#[test]
fn garbled_bytes_never_stop_the_reader() {
    let samples = every_sample();
    let mut rng = Rng(0x1129);
    let marks = br#"{}[]",:0123456789.-eRa\ "#;
    let mut h = hearer();
    for _ in 0..200_000 {
        let mut doc = samples[rng.below(samples.len())].clone().into_bytes();
        for _ in 0..=rng.below(4) {
            let at = rng.below(doc.len());
            match rng.below(3) {
                0 => doc[at] = marks[rng.below(marks.len())],
                1 => doc[at] = u8::try_from(rng.below(256)).unwrap(),
                _ => {
                    doc.remove(at);
                }
            }
        }
        h.feed(&doc, 0, &mut |_| {});
        h.list(List::Trades, &doc, &mut |_| {});
        h.list(List::OpenOrders, &doc, &mut |_| {});
    }
}

/// The same value with every object's fields turned round and one the reader does not know put first.
fn shuffled(v: &str) -> String {
    use alpha_bot_wire::json::{parse, Val};
    fn walk(v: Val, raw: &dyn Fn(Val) -> String) -> String {
        let fields: Vec<String> = v
            .fields()
            .map(|(k, x)| format!("\"{}\":{}", String::from_utf8_lossy(k), walk(x, raw)))
            .collect();
        if v.fields().next().is_some() {
            let turned: Vec<String> = fields.into_iter().rev().collect();
            return format!("{{\"zz\":{{\"q\":\"9\"}},{}}}", turned.join(","));
        }
        if v.items().next().is_some() {
            let items: Vec<String> = v.items().map(|(_, x)| walk(x, raw)).collect();
            return format!("[{}]", items.join(","));
        }
        raw(v)
    }
    fn leaf(v: Val) -> String {
        if let Some(t) = v.text() {
            format!("\"{}\"", String::from_utf8_lossy(t))
        } else if let Some(c) = v.code() {
            c.to_string()
        } else if let Some(n) = v.uint() {
            n.to_string()
        } else if let Some(b) = v.flag() {
            b.to_string()
        } else {
            "null".to_string()
        }
    }
    walk(parse(v.as_bytes()).unwrap(), &leaf)
}

#[test]
fn another_order_of_fields_and_unknown_ones_change_nothing() {
    for doc in every_sample() {
        let plain = hear(&mut hearer(), &[&doc]);
        let turned = hear(&mut hearer(), &[&shuffled(&doc)]);
        assert_eq!(plain, turned, "{doc}");
        assert!(!plain.contains(&"Broken".to_string()), "{doc}");
    }
}
