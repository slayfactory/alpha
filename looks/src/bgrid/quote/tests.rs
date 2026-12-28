//! The rules the page's main number rests on, on made-up tapes: our short sells at 100 over the market.

use super::*;

const FLIGHT: i64 = 4;

fn order(dropped: Option<&str>) -> Order {
    Order {
        cell: 7101,
        grid: 0,
        coin: "AAAUSDT".to_string(),
        sd: -1,
        t_blow: 900,
        t_bounce: 995,
        t_order: 1_000,
        t_gone: 5_000,
        gone: "filled".to_string(),
        price: 100.0,
        ref_price: 95.0,
        extreme: 100.0,
        rejected: 2,
        dropped: dropped.map(str::to_string),
    }
}

fn lot() -> Part {
    Part {
        grid: 0,
        coin: "AAAUSDT".to_string(),
        sd: -1,
        t_blow: 900,
        t_order: 1_000,
        t_in: 1_010,
        t_out: 3_000,
        p_in: 100.0,
        size: 100.0,
        net: 0.0,
        fine: true,
        step: 0.01,
    }
}

fn case(sends: &[(i64, f64)], part: Option<Part>) -> Case {
    let sends: Vec<Send> = sends
        .iter()
        .map(|&(arrive, price)| Send {
            arrive,
            price,
            ext: price,
        })
        .collect();
    Case {
        o: order(Some("0")),
        sends,
        step: 0.01,
        fine: true,
        part,
        stepless: false,
        from: 0,
        to: 5_000,
    }
}

fn tape(p: &[(i64, f64)]) -> Prints {
    Prints {
        p: p.to_vec(),
        hit: vec![false; p.len()],
    }
}

fn replay<'a>(case: &'a Case, prints: &'a Prints, pics: &'a Pictures) -> Replay<'a> {
    Replay {
        case,
        prints,
        off: 0.0,
        flight: FLIGHT,
        pics,
        rule: Rule2::Quote,
    }
}

/// A send the print said `print` of and the quote `quote`.
fn said(print: bool, quote: bool) -> Judged {
    Judged {
        print,
        quote: Some(quote),
        seen: Some(quote),
        hit: false,
        age: 0,
    }
}

#[test]
fn the_sends_are_the_dropped_pieces_and_the_one_that_stayed() {
    let o = order(Some("2;r,900,904,908,99.0,99.0;r,920,924,928,99.5,99.5"));
    let got: Vec<(i64, f64)> = sends(&o)
        .unwrap()
        .iter()
        .map(|s| (s.arrive, s.price))
        .collect();
    assert_eq!(got, [(904, 99.0), (924, 99.5), (1_000, 100.0)]);
    assert_eq!(forgotten(&o), 0);
    // the engine counted three refusals and kept one
    let mut cut = order(Some("9;c,800,804,808,98.0,98.0;r,920,924,928,99.5,99.5"));
    cut.rejected = 3;
    assert_eq!(forgotten(&cut), 2);
    assert!(sends(&order(Some("1;r,900,x,908,99.0,99.0"))).is_err());
    let none = sends(&order(None)).err().unwrap().to_string();
    assert!(none.contains("`dropped`"), "{none}");
}

#[test]
fn the_first_send_the_quote_passes_is_the_one_that_rests() {
    // send 1 at 99.0 arrives at 500, send 2 at 100.0 at 1 000; a print beyond 99.0 at 600
    let c = case(&[(500, 99.0), (1_000, 100.0)], Some(lot()));
    let pr = tape(&[(600, 99.5), (1_010, 100.5)]);
    let pics = Pictures::new();
    let r = replay(&c, &pr, &pics);
    let fate_of = |j: &[Judged]| fate(&c, j, &r, &mut Vec::new());
    // refused by the print, passed by the quote: the lot moves to send 1's price and fill
    let Fate::Moved(p) = fate_of(&[said(true, false), said(false, false)]) else {
        panic!("the lot does not move");
    };
    assert_eq!((p.t_order, p.t_in, p.p_in), (500, 600, 99.0));
    // passed only on the last send: the stored lot
    assert!(matches!(
        fate_of(&[said(true, true), said(false, false)]),
        Fate::Same
    ));
    // no send passes and no resend fills before the lot's exit
    let empty = tape(&[]);
    let r = replay(&c, &empty, &pics);
    let lost = fate(
        &c,
        &[said(true, true), said(true, true)],
        &r,
        &mut Vec::new(),
    );
    assert!(matches!(lost, Fate::Lost));
}

#[test]
fn a_replayed_send_waits_a_flight_after_the_refusal() {
    // refused at 1 000, known at 1 004, sent again and on the exchange at 1 008
    let c = case(&[(1_000, 100.0)], None);
    // a print beyond our price at 1 007, before the second send is there; the one that fills it at 1 010
    let pr = tape(&[(1_005, 99.0), (1_007, 100.5), (1_008, 99.5), (1_010, 100.2)]);
    let pics = Pictures::new();
    let got = replay(&c, &pr, &pics).run(2_000, &mut Vec::new());
    assert_eq!(got, Some((1_008, 100.0, 1_010)));
}

#[test]
fn a_new_extreme_holds_the_resend_until_the_next_bounce() {
    let c = case(&[(1_000, 100.0)], None);
    let pr = tape(&[
        (1_002, 101.0), // a new extreme before the refusal is known
        (1_006, 100.0), // 1 % back: no bounce yet
        (1_010, 98.9),  // 2.08 % back: the bounce, sent at once, there at 1 014
        (1_016, 98.0),
        (1_020, 101.5),
    ]);
    let pics = Pictures::new();
    let got = replay(&c, &pr, &pics).run(2_000, &mut Vec::new());
    assert_eq!(got, Some((1_014, 101.0, 1_020)));
}

#[test]
fn an_order_with_no_lot_fills_by_an_earlier_send_only() {
    let pr = tape(&[(600, 99.5), (1_010, 100.5)]);
    let c = case(&[(500, 99.0), (1_000, 100.0)], None);
    let pass = said(true, false);
    let refuse = said(true, true);
    assert_eq!(
        early(&c, &pr, &[pass, pass], Rule2::Quote),
        Some((500, 99.0, 600))
    );
    // passed only on the send that stayed: the stored order as it was
    assert_eq!(early(&c, &pr, &[refuse, pass], Rule2::Quote), None);
    // an order with a stored lot is `fate`'s
    let filled_already = case(&[(500, 99.0), (1_000, 100.0)], Some(lot()));
    assert_eq!(
        early(&filled_already, &pr, &[pass, pass], Rule2::Quote),
        None
    );
}

#[test]
fn the_list_takes_its_flights_from_the_cells_that_sent_so_live_s_copy_need_not_be_in_the_run() {
    let dir = std::env::temp_dir().join(format!("tk1125-flights-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("cells.tsv"),
        "cell\tbase\n2504\ta;bf=4;bx=4\n9108\ta;bo=-0.05;bf=8;bx=4\n",
    )
    .unwrap();
    // `--cell` puts live's 3404 first: no sends, and no row in the run
    let got = flights_of(&dir, &[(3404, false), (2504, true), (9108, true)]);
    assert_eq!(got.unwrap().into_iter().collect::<Vec<_>>(), [4, 8]);
    assert!(flights_of(&dir, &[(3404, true)]).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}
