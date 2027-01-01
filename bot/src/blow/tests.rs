//! Spec 2.1 - 4.2, 12.1 - 12.2, 16A.8, 16A.9 and the trade of 17. Prices are made so that 5 % and 2 % are whole.

use super::*;
use crate::bars::{Bars, Macd};
use crate::types::{Coin, E8};

fn print(t_ms: i64, px: Px) -> Print {
    Print {
        coin: Coin(0),
        px,
        qty: E8,
        t_ms,
        id: 0,
        taker_buy: false,
    }
}

/// Heard at its own millisecond.
fn hear(b: &mut Blow, t: i64, px: Px) -> Bounces {
    b.on_print(&print(t, px), t * NS_IN_MS)
}

fn silence(b: &mut Blow, t: i64) -> Bounces {
    b.on_clock((t + 1) * NS_IN_MS)
}

fn quiet(out: Bounces) {
    assert_eq!(out, [None, None]);
}

fn long(sig_ms: i64, reference: Px, extreme: Px, blow_ms: i64) -> Bounces {
    [
        Some(Bounce {
            side: Side::Long,
            sig_ms,
            reference,
            extreme,
            blow_ms,
        }),
        None,
    ]
}

/// A long blow from 100 000 to 90 000 at `t`; 2 % back of it is 91 800.
fn fallen(t: i64) -> Blow {
    let mut b = Blow::new();
    quiet(hear(&mut b, t - 1_000, 100_000));
    quiet(hear(&mut b, t, 90_000));
    b
}

#[test]
fn the_reference_is_a_second_old_or_older() {
    // 999 ms old: no reference, no blow
    let mut b = Blow::new();
    quiet(hear(&mut b, 1, 100_000));
    quiet(hear(&mut b, 1_000, 90_000));
    quiet(hear(&mut b, 1_000, 95_000));
    quiet(silence(&mut b, 1_000));
    // exactly 1 000 ms old
    let mut b = fallen(1_000);
    quiet(hear(&mut b, 1_001, 91_800));
    assert_eq!(silence(&mut b, 1_001), long(1_001, 100_000, 90_000, 1_000));
    // the **last** print at or before, and a silent coin's is as old as it is
    let mut b = Blow::new();
    quiet(hear(&mut b, 0, 200_000));
    quiet(hear(&mut b, 0, 100_000));
    quiet(hear(&mut b, 9_000, 95_000));
    quiet(hear(&mut b, 9_001, 96_900));
    assert_eq!(silence(&mut b, 9_001), long(9_001, 100_000, 95_000, 9_000));
}

#[test]
fn five_and_two_percent_equal_count() {
    for (blow_px, back_px, found) in [
        (95_000, 96_900, true),
        (95_001, 96_902, false),
        (95_000, 96_899, false),
    ] {
        let mut b = Blow::new();
        quiet(hear(&mut b, 0, 100_000));
        quiet(hear(&mut b, 1_000, blow_px));
        quiet(hear(&mut b, 1_001, back_px));
        assert_eq!(
            silence(&mut b, 1_001)[0].is_some(),
            found,
            "{blow_px} {back_px}"
        );
    }
    // the short: 105 000, then 2 % of the extreme down
    for (blow_px, back_px, found) in [
        (105_000, 102_900, true),
        (104_999, 102_899, false),
        (105_000, 102_901, false),
    ] {
        let mut b = Blow::new();
        quiet(hear(&mut b, 0, 100_000));
        quiet(hear(&mut b, 1_000, blow_px));
        quiet(hear(&mut b, 1_001, back_px));
        let out = silence(&mut b, 1_001);
        assert_eq!(out[1].is_some(), found, "{blow_px} {back_px}");
        assert_eq!(out[0], None);
    }
}

#[test]
fn one_counted_blow_in_sixty_seconds_strictly_more() {
    // the first blow bounced and is over
    let calm = |b: &mut Blow| {
        quiet(hear(b, 1_001, 91_800));
        assert_eq!(silence(b, 1_001), long(1_001, 100_000, 90_000, 1_000));
    };
    // exactly 60 000 ms after it: not counted
    let mut b = fallen(1_000);
    calm(&mut b);
    quiet(hear(&mut b, 60_000, 92_000));
    quiet(hear(&mut b, 61_000, 80_000));
    quiet(hear(&mut b, 61_001, 85_000));
    quiet(silence(&mut b, 61_001));
    // 60 001 ms: counted
    let mut b = fallen(1_000);
    calm(&mut b);
    quiet(hear(&mut b, 60_001, 92_000));
    quiet(hear(&mut b, 61_001, 80_000));
    quiet(hear(&mut b, 61_002, 85_000));
    assert_eq!(
        silence(&mut b, 61_002),
        long(61_002, 92_000, 80_000, 61_001)
    );
}

#[test]
fn one_bounce_a_blow() {
    let mut b = fallen(1_000);
    quiet(hear(&mut b, 1_001, 92_000));
    assert_eq!(
        hear(&mut b, 1_002, 89_000),
        long(1_001, 100_000, 90_000, 1_000)
    );
    // a new low and a new way back inside the minute give nothing
    quiet(hear(&mut b, 1_003, 93_000));
    quiet(silence(&mut b, 1_003));
}

#[test]
fn the_extreme_can_be_older_than_the_blow() {
    let mut b = Blow::new();
    quiet(hear(&mut b, 0, 95_000));
    quiet(hear(&mut b, 600, 100_000));
    // 2.1 % under its own reference (95 000): no blow yet
    quiet(hear(&mut b, 1_100, 93_000));
    // the reference is now 100 000: 95 000 is the blow, the extreme is 93 000
    quiet(hear(&mut b, 1_600, 95_000));
    // the blow's print itself is 2 % back, and is no bounce
    quiet(silence(&mut b, 1_600));
    quiet(hear(&mut b, 1_601, 94_860));
    assert_eq!(silence(&mut b, 1_601), long(1_601, 100_000, 93_000, 1_600));
}

#[test]
fn a_whole_millisecond_is_read() {
    // a bounce print, then a new low in the same ms: the last print is measured from the new low
    let mut b = fallen(1_000);
    quiet(hear(&mut b, 1_001, 92_000));
    quiet(hear(&mut b, 1_001, 88_000));
    quiet(hear(&mut b, 1_001, 89_000));
    quiet(silence(&mut b, 1_001));
    quiet(hear(&mut b, 1_002, 89_759));
    quiet(silence(&mut b, 1_002));
    quiet(hear(&mut b, 1_003, 89_760));
    assert_eq!(silence(&mut b, 1_003), long(1_003, 100_000, 88_000, 1_000));
    // the blow's own ms can bounce by a print after the blow's
    let mut b = fallen(1_000);
    quiet(hear(&mut b, 1_000, 91_800));
    assert_eq!(silence(&mut b, 1_000), long(1_000, 100_000, 90_000, 1_000));
    // and its last print must be back too
    let mut b = fallen(1_000);
    quiet(hear(&mut b, 1_000, 91_800));
    quiet(hear(&mut b, 1_000, 91_000));
    quiet(silence(&mut b, 1_000));
}

#[test]
fn a_later_print_closes_and_does_not_move_the_judgement() {
    let mut b = fallen(1_000);
    quiet(hear(&mut b, 1_001, 91_800));
    // the closing print is already past the extreme: the order is still of 90 000
    assert_eq!(
        hear(&mut b, 1_005, 85_000),
        long(1_001, 100_000, 90_000, 1_000)
    );
}

#[test]
fn silence_of_one_ms_closes() {
    let mut b = fallen(1_000);
    assert_eq!(b.deadline(), None);
    let at = 5_000_000_000;
    quiet(b.on_print(&print(1_001, 91_800), at));
    assert_eq!(b.deadline(), Some(at + NS_IN_MS));
    quiet(b.on_clock(at + NS_IN_MS - 1));
    assert_eq!(
        b.on_clock(at + NS_IN_MS),
        long(1_001, 100_000, 90_000, 1_000)
    );
    assert_eq!(b.deadline(), None);
    // each print of the ms moves the clock
    let mut b = fallen(1_000);
    quiet(b.on_print(&print(1_001, 91_800), at));
    quiet(b.on_print(&print(1_001, 91_900), at + 900_000));
    assert_eq!(b.deadline(), Some(at + 1_900_000));
    quiet(b.on_clock(at + NS_IN_MS));
    // a print of the same ms heard after the silence finds it judged, on the prints in hand then
    assert_eq!(
        b.on_print(&print(1_001, 80_000), at + 1_900_000),
        long(1_001, 100_000, 90_000, 1_000)
    );
    // judged without a bounce: the same ms is not judged again
    let mut b = fallen(1_000);
    quiet(b.on_print(&print(1_001, 91_000), at));
    quiet(b.on_print(&print(1_001, 91_900), at + NS_IN_MS));
    quiet(b.on_clock(at + 9 * NS_IN_MS));
    quiet(b.on_print(&print(1_002, 91_000), at + 10 * NS_IN_MS));
}

#[test]
fn a_late_print_moves_the_extreme_and_not_the_last_price() {
    let mut b = fallen(1_000);
    quiet(hear(&mut b, 1_002, 90_700));
    quiet(b.on_print(&print(1_001, 89_000), 1_002 * NS_IN_MS));
    quiet(silence(&mut b, 1_002));
    quiet(hear(&mut b, 1_003, 90_780));
    assert_eq!(silence(&mut b, 1_003), long(1_003, 100_000, 89_000, 1_000));
}

#[test]
fn both_sides_of_a_wide_second() {
    let mut b = fallen(1_000);
    // 95 100 is over the reference of a second ago by 5.7 %; 93 000 is back from both ends
    quiet(hear(&mut b, 2_000, 95_100));
    quiet(hear(&mut b, 2_000, 93_000));
    let out = silence(&mut b, 2_000);
    assert_eq!(out[0].map(|x| x.extreme), Some(90_000));
    assert_eq!(
        out[1].map(|x| (x.extreme, x.blow_ms)),
        Some((95_100, 2_000))
    );
}

fn bar(b: &mut Blow, end_ms: i64, h: f64) {
    b.on_bar(&BarEnd {
        end_ms,
        hist: Some(h),
    });
}

/// The wave of the long blow at 1 000 ms ends with the bar that ends at 2 000.
fn wave_over() -> Blow {
    let mut b = Blow::new();
    quiet(hear(&mut b, 0, 100_000));
    bar(&mut b, 750, -2.0);
    quiet(hear(&mut b, 1_000, 90_000));
    bar(&mut b, 1_250, -1.0);
    bar(&mut b, 1_500, 1.0);
    bar(&mut b, 1_750, 3.0);
    bar(&mut b, 2_000, 2.0);
    b
}

#[test]
fn no_bounce_after_the_end_of_the_wave() {
    // a print exactly at end + 4 ms still counts
    let mut b = wave_over();
    quiet(hear(&mut b, 2_004, 91_800));
    assert_eq!(silence(&mut b, 2_004), long(2_004, 100_000, 90_000, 1_000));
    let mut b = wave_over();
    quiet(hear(&mut b, 2_005, 91_800));
    assert_eq!(b.deadline(), None);
    quiet(silence(&mut b, 2_005));
    // a new extreme after the end does not start it again
    quiet(hear(&mut b, 2_006, 89_000));
    quiet(hear(&mut b, 2_007, 92_000));
    quiet(silence(&mut b, 2_007));
}

#[test]
fn a_new_extreme_starts_the_wave_again() {
    // at end + 4 ms: started again, and it needs a new cross
    let mut b = wave_over();
    quiet(hear(&mut b, 2_004, 89_000));
    bar(&mut b, 2_250, 1.0);
    bar(&mut b, 2_500, 0.5);
    quiet(hear(&mut b, 3_000, 91_000));
    assert_eq!(silence(&mut b, 3_000), long(3_000, 100_000, 89_000, 1_000));
    // the cross and the weaker bar again end it
    let mut b = wave_over();
    quiet(hear(&mut b, 2_004, 89_000));
    bar(&mut b, 2_250, -1.0);
    bar(&mut b, 2_500, 1.0);
    bar(&mut b, 2_750, 0.5);
    quiet(hear(&mut b, 2_755, 91_000));
    quiet(silence(&mut b, 2_755));
    // in our favour at the new extreme: the old cross does not count for the new wave
    let mut b = Blow::new();
    quiet(hear(&mut b, 0, 100_000));
    quiet(hear(&mut b, 1_000, 90_000));
    bar(&mut b, 1_250, -1.0);
    bar(&mut b, 1_500, 1.0);
    quiet(hear(&mut b, 1_600, 89_000));
    bar(&mut b, 1_750, 0.5);
    quiet(hear(&mut b, 1_800, 91_000));
    assert_eq!(silence(&mut b, 1_800), long(1_800, 100_000, 89_000, 1_000));
}

#[test]
fn the_ring_holds_at_most_a_second() {
    let mut b = Blow::new();
    for t in 0..5_000 {
        quiet(hear(&mut b, t, 100_000 + t % 7));
        assert!(b.ring.head - b.ring.tail <= 1_001);
    }
    assert_eq!(b.ring.head - b.ring.tail, 1_001);
    // the reference is the print exactly 1 000 ms old
    assert_eq!(b.ring.reference(4_999), Some(100_000 + 3_999 % 7));
}

/// Spec 17: MAGMAUSDT short of 28 December 2026. Times are ms after 17:42:00 UTC.
#[test]
fn the_told_trade() {
    let mut b = Blow::new();
    let e8 = |p: i64| p * 1_000;
    quiet(hear(&mut b, 52_196, e8(98_501)));
    for (t, p) in [
        (53_182, 99_000),
        (53_188, 101_000),
        (53_195, 102_350),
        // 5 % above the reference is 1.0342605: the stick counts at 1.0351
        (53_196, 103_420),
        (53_196, 103_510),
        (53_197, 103_530),
    ] {
        quiet(hear(&mut b, t, e8(p)));
        assert_eq!(b.deadline(), None);
    }
    // the last print of the ms is more than 2 % back
    quiet(hear(&mut b, 53_197, e8(96_600)));
    assert_eq!(b.deadline(), Some(53_198 * NS_IN_MS));
    assert_eq!(
        hear(&mut b, 53_198, e8(104_000)),
        [
            None,
            Some(Bounce {
                side: Side::Short,
                sig_ms: 53_197,
                reference: e8(98_501),
                extreme: e8(103_530),
                blow_ms: 53_196,
            })
        ]
    );
}

/// `cargo test --release -p alpha-bot timing -- --ignored --nocapture`
#[test]
#[ignore = "a speed measurement"]
fn timing_of_bars_and_blow() {
    const N: usize = 10_000_000;
    let (mut x, mut t, mut px) = (0x2545_f491_4f6c_dd1d_u64, 0_i64, 100_000_000_i64);
    let tape: Vec<Print> = (0..N)
        .map(|i| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            if x % 4 == 0 {
                t += i64::try_from((x >> 8) % 24).unwrap();
            }
            px += i64::try_from((x >> 16) % 40_001).unwrap() - 20_000;
            px = px.clamp(50_000_000, 200_000_000);
            // a stick of 7 % now and then, for one print in two hundred
            let stick = if i % 200_000 < 1_000 { px / 14 } else { 0 };
            print(t, px - stick)
        })
        .collect();
    let mut bars = Bars::new(125);
    let (mut wave, mut exit) = (Macd::new(6, 52, 21), Macd::new(12, 104, 42));
    let mut blow = Blow::new();
    let (mut found, mut closed, mut sum) = (0_u32, 0_u32, 0.0_f64);
    let start = std::time::Instant::now();
    for p in &tape {
        bars.on_print(p.t_ms, p.px, |end, close| {
            closed += 1;
            blow.on_bar(&wave.push(end, close));
            sum += exit.push(end, close).hist.unwrap_or(0.0);
        });
        let out = blow.on_print(p, p.t_ms * NS_IN_MS);
        found += u32::from(out != [None, None]);
        std::hint::black_box(blow.deadline());
    }
    let ns = start.elapsed().as_nanos() / u128::try_from(N).unwrap();
    std::hint::black_box(sum);
    println!("{ns} ns a print; {closed} bars, {found} bounces, {t} ms of tape");
}

/// 16A.8: of two waiting blows the older sends; the newer sends when the older cannot, waits on when only the older sends, and is dropped
/// when both would.
#[test]
fn two_waiting_blows() {
    let none = BarEnd {
        end_ms: i64::MIN,
        hist: None,
    };
    let live = |reference, extreme| Live {
        blow_ms: 1_000,
        reference,
        extreme,
        wave: wave_from(Side::Long, 1_000, &[none; 2]),
        wave_end: None,
        after_ms: 5_000,
    };
    // the two extremes and the older's wave end; what sends, and whether one still waits
    for (older_low, newer_low, older_ended, sends, waits) in [
        (90_000, 90_000, None, 100_000, false),
        (90_000, 90_000, Some(0), 99_000, false),
        (91_000, 90_000, None, 99_000, true),
        (89_000, 91_000, None, 100_000, true),
    ] {
        let mut b = Blow::new();
        b.ring.push(5_000, 91_800);
        b.judged = false;
        let mut older = live(100_000, older_low);
        older.wave_end = older_ended;
        b.sides[0].live = Some(older);
        b.spare[0] = Some(live(99_000, newer_low));
        b.seconds = 1;
        let got = b.judge()[0].map(|x| x.reference);
        assert_eq!(got, Some(sends), "{older_low} {older_ended:?}");
        assert_eq!(
            b.sides[0].live.is_some(),
            waits,
            "{older_low} {older_ended:?}"
        );
        assert_eq!(b.seconds, 0);
    }
}

/// The move a trigger dummy asks for: 4 % from the reference of the newest ms, with the furthest print since.
#[test]
fn moved_reads_the_window() {
    let mut b = Blow::with_sticks();
    hear(&mut b, 0, 100_000 * E8);
    hear(&mut b, 1_500, 96_100 * E8);
    assert_eq!(b.moved(4), None);
    hear(&mut b, 1_600, 95_000 * E8);
    hear(&mut b, 1_700, 95_500 * E8);
    let want = (Side::Long, 100_000 * E8, 95_000 * E8, 95_500 * E8);
    assert_eq!(b.moved(4), Some(want));
}
