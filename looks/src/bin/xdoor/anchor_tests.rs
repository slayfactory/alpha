use alpha_rows::table::Exit;

use super::*;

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
    a.apply(&mut exact, false);
    assert!((exact.limit.net - 0.03).abs() < 1e-12);
    let mut unseen = lot(Stream::S, "z", 900, 11, 0.05);
    a.apply(&mut unseen, false);
    assert!((unseen.limit.net - 0.06).abs() < 1e-12);
}

#[test]
fn where_the_exchanges_stop_closed_a_far_worse_engine_exit_is_not_applied() {
    let stored = [lot(Stream::V4, "a", 100, 4, -0.03)];
    let walked = [lot(Stream::V4, "a", 100, 4, -0.01)];
    let a = Anchor::new(&stored, &walked);
    let mut stopped = lot(Stream::V4, "a", 100, 4, -0.012);
    a.apply(&mut stopped, true);
    assert!((stopped.limit.net + 0.012).abs() < 1e-12);
    let every = Anchor {
        every: true,
        by: a.by.clone(),
        mean: a.mean,
    };
    every.apply(&mut stopped, true);
    assert!((stopped.limit.net + 0.032).abs() < 1e-12);
    let mut coloured = lot(Stream::V4, "a", 100, 4, -0.012);
    a.apply(&mut coloured, false);
    assert!((coloured.limit.net + 0.032).abs() < 1e-12);
}

#[test]
fn a_variants_arm_takes_the_bases_answer_and_its_twin() {
    let (base, own) = twins("maker-t100-v4").unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(
        (base.as_str(), own.as_str()),
        ("maker-lim-v4", "maker-own-v4")
    );
    assert!(twins("maker").is_err());
}
