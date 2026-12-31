//! TK-1125: how long the robot's own work takes between a `@trade` frame and the order's bytes. A bench, not the robot:
//! no key, no exchange, no order. `robot-speed <tick-store> <date> <dir with cert.pem key.pem>`; Linux, x86-64.

mod clock;
mod decide;
mod hour;
mod live;
mod order;
mod parse;
mod tls;

use clock::{allocs, calibrate, pct_ns, pin, tsc};
use order::{ws_frame, Fields, Orders, Sign};
use std::hint::black_box;
use std::io::Write;
use std::sync::Arc;

#[global_allocator]
static A: clock::Counting = clock::Counting;

const N: usize = 1_000_000;
const M: usize = 100_000;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let h = hour::load(&a[1], &a[2]);
    pin(2);
    let cal = calibrate();
    println!(
        "data: {} coins, hour {} UTC, {} prints, {:.0} bytes a frame, busiest second {} prints",
        h.coins.len(),
        h.hour,
        h.len(),
        h.bytes.len() as f64 / h.len() as f64,
        h.sec.1
    );
    println!(
        "clock: {:.4} ns a tick, empty measurement {} ticks (taken off)",
        cal.0, cal.1
    );
    assert!(h.len() >= N);

    // 1. Frame -> trade, over the whole hour.
    let sym = parse::Symbols::new(&h.coins);
    let mut trades = vec![parse::Trade::default(); h.len()];
    let mut v = vec![0u32; h.len()];
    let before = allocs();
    for i in 0..h.len() {
        let s = tsc();
        let t = parse::hand(black_box(h.frame(i)), &sym);
        v[i] = (tsc() - s) as u32;
        trades[i] = t.expect("frame");
    }
    let hand_allocs = allocs() - before;
    let hand = pct_ns(&mut v, cal);
    let before = allocs();
    for i in 0..h.len() {
        let s = tsc();
        let t = parse::serde(black_box(h.frame(i)), &sym);
        v[i] = (tsc() - s) as u32;
        assert_eq!(t, Some(trades[i]), "frame {i}");
    }
    println!("1 hand parser ns 50/99/99.9: {hand:?}, allocations {hand_allocs}");
    println!(
        "1 serde_json  ns 50/99/99.9: {:?}, allocations {}, equal on all frames",
        pct_ns(&mut v, cal),
        allocs() - before
    );

    // 2. Trade -> decision, all coins in tape order.
    let mut state = decide::State::new(h.coins.len());
    let before = allocs();
    for (i, t) in trades.iter().enumerate() {
        let s = tsc();
        let d = state.on(black_box(t));
        black_box((d, state.hist(t.coin)));
        v[i] = (tsc() - s) as u32;
    }
    let got = allocs() - before;
    println!(
        "2 decision ns 50/99/99.9: {:?}, allocations {got} on {} events, blows {}, sends {}",
        pct_ns(&mut v, cal),
        trades.len(),
        state.blows,
        state.sends
    );

    // 3. Decision -> bytes, each part apart.
    let mut orders = Orders::new(&h.coins);
    let tls = tls::Tls::new(&a[3]);
    let fields: Vec<Fields> = (0..M)
        .map(|i| {
            let t = &trades[i * (trades.len() / M)];
            Fields {
                coin: t.coin,
                side: i & 1,
                px: t.px,
                qty: t.qty,
                time: t.t as u64,
                id: i as u64,
            }
        })
        .collect();
    let mut text = Vec::with_capacity(1024);
    let mut frame = Vec::with_capacity(1024);
    let part = |name: &str, f: &mut dyn FnMut(&Fields)| {
        let mut v = vec![0u32; M];
        let before = allocs();
        for (i, x) in fields.iter().enumerate() {
            let s = tsc();
            f(x);
            v[i] = (tsc() - s) as u32;
        }
        let got = allocs() - before;
        println!(
            "3 {name} ns 50/99/99.9: {:?}, allocations {got}",
            pct_ns(&mut v, cal)
        );
    };
    part("order text, signed form", &mut |x| {
        text.clear();
        orders.json(&mut text, x, true);
        black_box(&text);
    });
    for (name, how) in [
        ("order text + HMAC-SHA256", Sign::Hmac),
        ("order text + Ed25519", Sign::Ed25519),
        ("order text, session (no signature)", Sign::Session),
    ] {
        part(name, &mut |x| {
            text.clear();
            orders.build(&mut text, x, how);
            black_box(&text);
        });
    }
    for (name, how) in [("signed (HMAC)", Sign::Hmac), ("session", Sign::Session)] {
        text.clear();
        orders.build(&mut text, &fields[0], how);
        println!("3 {name}: {} bytes", text.len());
        part(&format!("WebSocket mask, {name}"), &mut |x| {
            ws_frame(&mut frame, black_box(&text), x.id as u32 | 1);
            black_box(&frame);
        });
        ws_frame(&mut frame, &text, 0x1234_5679);
        let (mut c, _s) = tls.pair();
        let mut out = Vec::with_capacity(4096);
        part(&format!("TLS 1.3 record, {name}"), &mut |_| {
            c.writer().write_all(black_box(&frame)).unwrap();
            out.clear();
            while c.wants_write() {
                c.write_tls(&mut out).unwrap();
            }
            black_box(&out);
        });
    }

    // 4. Loopback. The second is played 40 times; one frame in `every` is answered, so the orders are over 100 000.
    let reps = 40;
    let feed = Arc::new(live::Feed::new(&h, reps));
    let every = (feed.len() / 110_000).max(1);
    println!(
        "4 loopback: {} frames ({reps} seconds), 1 in {every} answered",
        feed.len()
    );
    // The control: orders as rare as a robot's, so that no order waits behind another one of the bench.
    for how in [Sign::Hmac, Sign::Ed25519, Sign::Session] {
        let mut s = live::run(&tls, &h, &feed, how, 500, true, true);
        println!(
            "4 rare: 1 in 500, {how:?}: n {}, arrival -> written {} ns",
            s.total.len(),
            live::line(&mut s.total)
        );
        for (name, v) in live::STAGES.iter().zip(s.stage.iter_mut()) {
            println!("    {name}: {}", live::line(v));
        }
    }
    for (paced, busy) in [(true, true), (true, false), (false, true), (false, false)] {
        for how in [Sign::Hmac, Sign::Ed25519, Sign::Session] {
            let mut s = live::run(&tls, &h, &feed, how, every, paced, busy);
            println!(
                "4 {} {} {how:?}: n {}, arrival -> written {} ns, server send -> written {} ns, sends decided {}",
                if paced { "true pace " } else { "full speed" },
                if busy { "busy-poll " } else { "tokio     " },
                s.total.len(),
                live::line(&mut s.total),
                live::line(&mut s.from_send),
                s.decisions
            );
            for (name, v) in live::STAGES.iter().zip(s.stage.iter_mut()) {
                println!("    {name}: {}", live::line(v));
            }
        }
    }
}
