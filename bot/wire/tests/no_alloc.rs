//! Both roads after the start: not one allocation. A counting allocator of this test's own.

mod samples;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use alpha_bot::types::{Act, Coin, Kind, Order, OrderId, Side};
use alpha_bot_wire::recover::List;
use alpha_bot_wire::send::{in_send_order, REQUEST_MAX};
use alpha_bot_wire::{
    limits::Room, Account, ClientId, Coins, Contract, Hearer, Key, Limits, Symbol, Writer,
};

struct Counting;

thread_local! {
    static COUNT: Cell<u64> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        System.alloc(l)
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l);
    }
}

#[global_allocator]
static A: Counting = Counting;

fn coins() -> Coins {
    Coins::new(vec![Contract {
        symbol: Symbol::new(b"BTCUSDT").unwrap(),
        tick: 1_000_000,
        step: 100_000,
    }])
}

/// The DER of a made-up Ed25519 key.
fn ed25519() -> Key {
    let mut der = vec![
        0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04,
        0x20,
    ];
    der.extend([7; 32]);
    Key::ed25519_pkcs8(&der).unwrap()
}

#[test]
fn nothing_is_allocated_after_the_start() {
    let mut writers: Vec<Writer> = [
        (Key::hmac(b"made-up"), false),
        (ed25519(), true),
        (ed25519(), false),
    ]
    .into_iter()
    .map(|(key, session)| {
        Writer::new(
            samples::START,
            Account::new(b"MADEUPKEY", key, session).unwrap(),
        )
    })
    .collect();
    let coins = coins();
    let mut hearer = Hearer::new(samples::START, coins.clone());
    let mut limits = Limits::new(Room::default());
    let mut out = Vec::with_capacity(REQUEST_MAX);
    let mut docs = samples::every_sample();
    // refusals, holds, a refused start, a cut reply
    for (id, code) in [("x5", -1015), ("n6", -1003), ("q5", -1001), ("p", -1007)] {
        docs.push(samples::error(id, 429, code));
    }
    docs.push(r#"{"id":"n7","status":200,"result":{"#.to_string());
    let old = ClientId { start: 3, n: 1 };
    let trades = samples::TRADE_LIST.as_bytes();
    let open = samples::OPEN_ORDERS.as_bytes();
    let order = |n, kind| {
        Act::Send(Order {
            id: OrderId(n),
            coin: Coin(0),
            side: Side::Short,
            kind,
            px: if kind == Kind::Market {
                0
            } else {
                4_318_700_000_000
            },
            qty: 4_000_000,
            sig_ms: 0,
            at_ms: 0,
        })
    };
    let mut told = 0_u64;
    let before = COUNT.with(Cell::get);
    for n in 1..5_000_u32 {
        for w in &mut writers {
            assert!(w.adopt(OrderId(9_000 + n % 100), old));
        }
        assert!(hearer.adopt(OrderId(9_000 + n % 100), old));
        limits.hold(i64::from(n));
        let acts = [
            order(n, Kind::Entry),
            order(n, Kind::Take),
            order(n, Kind::StopLimit),
            order(n, Kind::Market),
            Act::Cancel {
                id: OrderId(n),
                coin: Coin(0),
                sig_ms: 0,
            },
            Act::Ask {
                id: OrderId(n),
                coin: Coin(0),
                sig_ms: 0,
            },
        ];
        for w in &writers {
            for act in in_send_order(acts.iter()) {
                if limits.take(act, i64::from(n) * 100) {
                    w.act(act, &coins, 1_798_000_000_000, &mut out).unwrap();
                }
            }
            let _ = w.logon(1, &mut out);
            w.listen_key(&mut out);
            w.positions(1, 0, &mut out);
            alpha_bot_wire::recover::open_orders(w, 1, &mut out);
        }
        for doc in &docs {
            hearer.feed(doc.as_bytes(), 1, &mut |_| told += 1);
        }
        hearer.list(List::Trades, trades, &mut |_| told += 1);
        hearer.list(List::OpenOrders, open, &mut |_| told += 1);
        limits.told(Some(1), Some(2), i64::from(n));
    }
    assert_eq!(COUNT.with(Cell::get), before, "allocated after the start");
    assert!(told > 10_000);
}
