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
