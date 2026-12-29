use super::{
    bars, both_ways, held, led_to, other_road, picks, version, Column, Cut, Mark, Num, Verdict,
    AS_IS, BARS_4, BARS_7, V4,
};
use Verdict::{Drop, Few, Keep};

/// The main road's bars (7 ms); the 4 ms set has its own test.
fn judge(mark: Mark, x: Num, y: Num) -> Verdict {
    super::judge(mark, x, y, &BARS_7)
}

fn num(usd: f64, fall: f64, rr: f64) -> Num {
    Num {
        usd,
        fall,
        rr,
        bad: fall * 1.5,
        cut: 1,
    }
}

#[test]
fn mark_a_keeps_drops_and_says_too_few() {
    let live = num(200.0, 14.0, 1.50);
    assert_eq!(judge(Mark::A, num(690.0, 14.0, 1.50), live), Keep);
    // its own floor, the difference, the fall and the ratio each hold the keep back
    assert_eq!(judge(Mark::A, num(689.9, 10.0, 1.7), live), Few);
    assert_eq!(
        judge(Mark::A, num(820.0, 10.0, 1.7), num(411.0, 14.0, 1.5)),
        Few
    );
    assert_eq!(judge(Mark::A, num(900.0, 14.1, 1.7), live), Few);
    assert_eq!(judge(Mark::A, num(900.0, 13.0, 1.49), live), Few);
    assert_eq!(
        judge(Mark::A, num(0.0, 10.0, 1.7), num(-900.0, 14.0, 1.5)),
        Drop
    );
    assert_eq!(judge(Mark::A, num(200.0, 10.0, 1.7), live), Drop);
    assert_eq!(judge(Mark::A, num(900.0, 18.1, 1.49), live), Drop);
    // over 4 points alone, the ratio not below: not a drop
    assert_eq!(judge(Mark::A, num(900.0, 18.1, 1.50), live), Few);
}

/// The bars follow the road the pass is read at: the same lots are kept at 7 ms and not at 4 ms.
#[test]
fn the_bars_follow_the_road() {
    let without = num(1_000.0, 10.0, 1.0);
    let x = num(1_300.0, 10.0, 1.0);
    assert_eq!(super::judge(Mark::B, x, without, bars(7)), Keep);
    assert_eq!(super::judge(Mark::B, x, without, bars(4)), Few);
    let four = [(Mark::C, 1_050.0), (Mark::D, 960.0), (Mark::E, 1_450.0)];
    for (mark, usd) in four {
        let y = num(usd, 10.0, 1.51);
        assert_eq!(super::judge(mark, y, without, &BARS_4), Keep, "{mark:?}");
    }
    let live = num(200.0, 14.0, 1.50);
    let at = |usd| super::judge(Mark::A, num(usd, 10.0, 1.7), live, &BARS_4);
    assert_eq!((at(820.0), at(819.9)), (Keep, Few));
    let between = num(700.0, 10.0, 1.7);
    assert_eq!(super::judge(Mark::A, between, live, &BARS_7), Keep);
    assert_eq!(super::judge(Mark::A, between, live, &BARS_4), Few);
}

#[test]
fn mark_b_the_still_coin() {
    let without = num(1_000.0, 10.0, 1.5);
    assert_eq!(judge(Mark::B, num(1_280.0, 14.0, 1.0), without), Keep);
    assert_eq!(judge(Mark::B, num(1_280.0, 14.1, 1.0), without), Few);
    assert_eq!(judge(Mark::B, num(1_279.9, 10.0, 1.5), without), Few);
    assert_eq!(judge(Mark::B, num(1_000.0, 9.0, 2.0), without), Drop);
}

#[test]
fn mark_c_the_better_limit() {
    let without = num(1_000.0, 10.0, 1.5);
    assert_eq!(judge(Mark::C, num(1_060.0, 10.0, 1.0), without), Keep);
    assert_eq!(judge(Mark::C, num(1_060.0, 10.1, 2.0), without), Few);
    assert_eq!(judge(Mark::C, num(1_059.9, 9.0, 2.0), without), Few);
    assert_eq!(judge(Mark::C, num(1_000.0, 9.0, 2.0), without), Drop);
}

#[test]
fn mark_d_the_third_at_one_and_a_half() {
    let without = num(1_000.0, 10.0, 1.5);
    assert_eq!(judge(Mark::D, num(960.0, 10.0, 1.51), without), Keep);
    assert_eq!(judge(Mark::D, num(959.9, 10.0, 1.51), without), Few);
    assert_eq!(judge(Mark::D, num(1_100.0, 10.0, 1.50), without), Few);
    assert_eq!(judge(Mark::D, num(1_100.0, 10.1, 1.49), without), Drop);
    assert_eq!(judge(Mark::D, num(1_100.0, 10.0, 1.49), without), Few);
}

#[test]
fn mark_f_keeps_or_drops_and_never_says_too_few() {
    let v4 = num(1_000.0, 10.0, 1.5);
    assert_eq!(judge(Mark::F, num(800.0, 8.0, 1.5), v4), Keep);
    // 799 x 15 / 12 is under 1 000
    assert_eq!(judge(Mark::F, num(799.0, 8.0, 1.5), v4), Drop);
    assert_eq!(judge(Mark::F, num(1_200.0, 10.1, 1.6), v4), Drop);
    assert_eq!(judge(Mark::F, num(1_200.0, 9.0, 1.49), v4), Drop);
    let worse_tail = Num {
        bad: 15.1,
        ..num(1_200.0, 9.0, 1.6)
    };
    assert_eq!(judge(Mark::F, worse_tail, v4), Drop);
    // the largest fall alone: the tail and the ratio are inside
    let deeper = Num {
        bad: 14.0,
        ..num(1_200.0, 10.1, 1.6)
    };
    assert_eq!(judge(Mark::F, deeper, v4), Drop);
}

#[test]
fn mark_e_autumns_choice() {
    let live = num(300.0, 14.0, 1.5);
    assert_eq!(judge(Mark::E, num(750.0, 30.0, 1.0), live), Keep);
    assert_eq!(judge(Mark::E, num(749.9, 10.0, 2.0), live), Few);
    assert_eq!(judge(Mark::E, num(300.0, 10.0, 2.0), live), Drop);
}

#[test]
fn a_keep_must_hold_every_way_and_a_mark_that_moves_with_the_rule_is_too_few() {
    assert_eq!(held(Keep, &[Keep, Keep]), Keep);
    assert_eq!(held(Keep, &[Keep, Few]), Few);
    assert_eq!(held(Keep, &[Drop]), Few);
    assert_eq!(held(Drop, &[Keep]), Drop);
    assert_eq!(held(Few, &[Keep]), Few);
    assert_eq!(both_ways(Keep, Keep), Keep);
    assert_eq!(both_ways(Keep, Few), Few);
    assert_eq!(both_ways(Drop, Keep), Few);
    assert_eq!(both_ways(Drop, Drop), Drop);
}

/// Row H against G, the critic's numbers: G + 670 $, 1.10 of G's $ per $ of bad case, risk / reward 1.8.
#[test]
fn mark_h_the_sticks() {
    let of = |usd: f64, bad: f64, rr: f64| Num {
        bad,
        ..num(usd, 7.0, rr)
    };
    let g = of(1_000.0, 10.0, 2.0);
    // keep: $ 1 670, $ per bad case 110 against 100
    assert_eq!(
        judge(Mark::H, of(1_670.0, 1_670.0 / 110.0 - 1e-6, 1.8), g),
        Keep
    );
    // one short of each: too few to say
    assert_eq!(judge(Mark::H, of(1_669.0, 10.0, 2.0), g), Few);
    assert_eq!(judge(Mark::H, of(1_700.0, 1_700.0 / 109.0, 2.0), g), Few);
    assert_eq!(judge(Mark::H, of(1_700.0, 10.0, 1.79), g), Few);
    // drop: $ not above G's, or $ per bad case below G's
    assert_eq!(judge(Mark::H, of(1_000.0, 5.0, 2.0), g), Drop);
    assert_eq!(judge(Mark::H, of(3_000.0, 31.0, 2.0), g), Drop);
}

#[test]
fn the_steps_lead_to_a_version_and_the_names_are_the_plans() {
    // too few in every step: set 2 as frozen
    assert_eq!(led_to(Few, Few, Few), V4);
    assert_eq!(led_to(Keep, Drop, Drop), V4);
    assert_eq!(led_to(Drop, Keep, Keep), version(false, true, true, false));
    assert_eq!(led_to(Drop, Few, Few).name(), "2n");
    assert_eq!(led_to(Keep, Keep, Keep).name(), "6");
    let names: Vec<String> = Column::all(false).into_iter().map(Column::name).collect();
    // with the sticks of H-633, SET and H stand after every other
    let with: Vec<String> = Column::all(true).into_iter().map(Column::name).collect();
    assert_eq!(
        (&with[..names.len()], &with[names.len()..]),
        (&names[..], &["SET", "H"].map(String::from)[..])
    );
    assert_eq!(
        names,
        [
            "1 live", "2", "3", "4 autumn", "5", "2n", "6", "7", "8", "9", "F", "2nF", "3F", "7F",
            "5F", "8F", "6F", "9F", "G"
        ]
    );
}

#[test]
fn the_draws_take_as_many_blocks_as_the_range_has() {
    // 29 June - 11 December 2025: 166 days from day 20 268
    let got = picks(20_268, 20_433);
    assert_eq!(got.len(), 4_000);
    assert!(got.iter().all(|p| p.len() == 56));
    assert_eq!(got, picks(20_268, 20_433));
}

#[test]
fn the_cut_of_10_and_11_october_takes_those_two_days_alone() {
    let cut = Cut {
        liquidation: true,
        ..AS_IS
    };
    let at = |day: i64, ms: i64| (20_268 + day) * 86_400_000 + ms;
    // 29 June 2025 is day 20 268; 10 October is 103 days later
    for (day, ms, stays) in [
        (102, 86_399_999, true),
        (103, 0, false),
        (104, 86_399_999, false),
        (105, 0, true),
    ] {
        assert_eq!(cut.keeps(at(day, ms), true), stays, "day {day}");
        assert!(AS_IS.keeps(at(day, ms), false));
    }
}

#[test]
fn mark_g_the_brake() {
    // set 2: 1 000 $ at a bad case of 10, so 100 $ per $ of bad case
    let of = |usd: f64, fall: f64, bad: f64, rr: f64| Num {
        bad,
        ..num(usd, fall, rr)
    };
    let two = of(1_000.0, 10.0, 10.0, 1.90);
    // keep: fall and bad case 0.9, $ per $ of bad case 1.10, risk / reward 0.10 under
    assert_eq!(judge(Mark::G, of(991.0, 9.0, 9.0, 1.801), two), Keep);
    // one of the four short: between
    assert_eq!(judge(Mark::G, of(989.0, 9.0, 9.0, 1.9), two), Few);
    assert_eq!(judge(Mark::G, of(1_100.0, 9.1, 9.0, 1.9), two), Few);
    assert_eq!(judge(Mark::G, of(1_100.0, 9.0, 9.1, 1.9), two), Few);
    assert_eq!(judge(Mark::G, of(991.0, 9.0, 9.0, 1.799), two), Few);
    // drop: the fall not smaller, or $ per $ of bad case below set 2's
    assert_eq!(judge(Mark::G, of(2_000.0, 10.0, 9.0, 1.9), two), Drop);
    assert_eq!(judge(Mark::G, of(899.0, 7.0, 9.0, 1.9), two), Drop);
    // set 2 not above zero, or no lot sent smaller: too few to say
    let lost = of(0.0, 10.0, 10.0, 1.90);
    assert_eq!(judge(Mark::G, of(991.0, 9.0, 9.0, 1.9), lost), Few);
    let mut idle = of(991.0, 9.0, 9.0, 1.9);
    idle.cut = 0;
    assert_eq!(judge(Mark::G, idle, two), Few);
}

#[test]
fn a_pass_at_another_delay_can_unsay_a_drop_and_never_keep() {
    assert_eq!(
        other_road(Keep),
        "too few to say: the road decides, nothing is adopted"
    );
    assert_eq!(other_road(Drop), "the drop stands");
    assert_eq!(other_road(Few), "the drop stands");
}
