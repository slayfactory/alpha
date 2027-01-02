use alpha_rows::table::Exit;

use super::*;
use crate::late::{AT_LEVEL, BELOW};

fn lot(stream: Stream, coin: &str, send_ms: i64, wait: i64, net: f64) -> Lot {
    let exit = Exit { t: send_ms, net };
    Lot {
        stream,
        grid: 0,
        coin: coin.to_owned(),
        sd: 1,
        send: send_ms,
        arrive: send_ms + wait,
        fill: send_ms + wait,
        line: false,
        size: 400.0,
        p_in: 1.0,
        price: 1.0,
        share: 0.0,
        limit: exit,
        market: exit,
        quals: Vec::new(),
        walk: None,
        book: true,
    }
}

#[test]
fn a_lot_takes_its_own_sends_difference_else_its_streams_mean() {
    // the engine's exits against the reader's: -2 and -4 % on version 4, +1 % on a stick
    let stored = [
        lot(Stream::V4, "a", 100, 4, 0.01),
        lot(Stream::V4, "b", 200, 4, 0.01),
        lot(Stream::S, "a", 300, 4, 0.02),
    ];
    let walked = [
        lot(Stream::V4, "a", 100, 4, 0.03),
        lot(Stream::V4, "b", 200, 4, 0.05),
        lot(Stream::S, "a", 300, 4, 0.01),
    ];
    let a = Anchor::new(&stored, &walked);
    assert!((a.mean[0] + 0.03).abs() < 1e-12);
    assert!((a.mean[1] - 0.01).abs() < 1e-12);
    // the exact 11 ms pass: its send is 3 ms after the signal, its wait 8
    let mut exact = lot(Stream::V4, "a", 103, 8, 0.05);
    a.apply(&mut exact);
    assert!((exact.limit.net - 0.03).abs() < 1e-12);
    let mut unseen = lot(Stream::S, "z", 900, 11, 0.05);
    a.apply(&mut unseen);
    assert!((unseen.limit.net - 0.06).abs() < 1e-12);
}

#[test]
fn a_stop_sold_at_its_level_takes_no_difference_and_one_below_only_a_worse_one() {
    let stored = [
        lot(Stream::V4, "a", 100, 4, -0.03),
        lot(Stream::V4, "b", 200, 4, 0.02),
    ];
    let walked = [
        lot(Stream::V4, "a", 100, 4, -0.01),
        lot(Stream::V4, "b", 200, 4, -0.01),
    ];
    let a = Anchor::new(&stored, &walked);
    let marked = |coin, send, mark| {
        let mut l = lot(Stream::V4, coin, send, 4, -0.012);
        l.market.t = mark;
        a.apply(&mut l);
        l.limit.net
    };
    assert!((marked("a", 100, AT_LEVEL) + 0.012).abs() < 1e-12);
    assert!((marked("a", 100, BELOW) + 0.032).abs() < 1e-12);
    assert!((marked("b", 200, BELOW) + 0.012).abs() < 1e-12);
    assert!((marked("b", 200, 100) - 0.018).abs() < 1e-12);
}

#[test]
fn the_anchor_is_the_engine_against_the_readers_own_sale() {
    let root = std::env::temp_dir().join(format!("xdoor-anchor-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let write = |dir: &str, arm: &str, net: f64| {
        let t = Table {
            ground: "g".to_owned(),
            first: 20_000,
            days: 1,
            flight: 4,
            lots: vec![lot(Stream::V4, "a", 100, 4, net)],
            books: true,
        };
        save(&t, &root.join(dir).join("p1").join(arm)).unwrap();
    };
    // the engine made 1 %, the reader's own sale 3 %, its limit stop 2 %
    write("ctl", "ctl-stored-c", 0.01);
    write("ctl", "ctl-walk-c", 0.03);
    write("ctl", "ctl-lim-c", 0.02);
    write("src", "x-c", 0.05);
    let path = |p: &str| root.join(p).to_string_lossy().into_owned();
    run(&[path("ctl"), path("src"), path("out"), "x-c".to_owned()]).unwrap();
    let got = lots(&root.join("out"), "x-c").unwrap();
    std::fs::remove_dir_all(&root).unwrap();
    assert!(
        (got[0].limit.net - 0.03).abs() < 1e-12,
        "{}",
        got[0].limit.net
    );
}
