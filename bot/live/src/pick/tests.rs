//! The choice alone, on lags made from the recorded run of 22 connections (`kb/task/TK-1129/addresses/feed.md`).

use super::*;

/// p50 ms after the earliest of 22, links 0 .. 11 of the table: what each connection was like.
const P50_US: [u32; 12] = [115, 120, 183, 228, 324, 110, 85, 195, 199, 128, 223, 221];

fn address(i: usize) -> Option<SocketAddr> {
    Some(SocketAddr::from(([10, 0, 0, i as u8], 443)))
}

fn addresses(n: usize) -> Vec<Option<SocketAddr>> {
    (0..n).map(address).collect()
}

/// `split 2+ours` over ten coins, even coins in group 0: ours, the groups' first lines, then their second.
fn split() -> Vec<Place> {
    let all = 0x3ff;
    [(4, all), (0, 0x155), (2, 0x2aa), (1, 0x155), (3, 0x2aa)]
        .map(|(slot, coins)| Place {
            slot,
            coins,
            wanted: true,
        })
        .to_vec()
}

/// Prints of ten coins; line `l` of print `p` lags by `lag(l, p)`; the quickest of each print is put at nothing.
fn heard(lines: usize, prints: usize, lag: impl Fn(usize, usize) -> u32) -> Heard {
    let mut h = Heard {
        lines,
        coin: Vec::new(),
        lag: Vec::new(),
    };
    for p in 0..prints {
        h.coin.push((p % 10) as u8);
        let row: Vec<u32> = (0..lines).map(|l| lag(l, p)).collect();
        let first = row.iter().copied().min().unwrap_or(0);
        h.lag.extend(
            row.iter()
                .map(|&v| if v == MISSED_US { v } else { v - first }),
        );
    }
    h
}

/// A little noise that differs between lines and prints and is the same at every run.
fn noise(l: usize, p: usize) -> u32 {
    let x = (l as u64 * 7_919 + p as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    (x >> 40) as u32 % 40
}

#[test]
fn quick_candidates_take_the_places_of_slow_standing_lines() {
    // the standing five are as slow as the recorded run's slow links, the candidates are its first twelve
    let standing = [324, 228, 223, 221, 199];
    let h = heard(17, 4_000, |l, p| {
        let base = if l < 5 { standing[l] } else { P50_US[l - 5] };
        base + noise(l, p)
    });
    let got = choose(&h, &split(), &addresses(17), MARGIN_US);
    assert!(got.iter().all(Option::is_some), "{got:?}");
    // the quickest link of the table (85 µs) is `ours`
    assert_eq!(got[0], Some(5 + 6));
    // no candidate twice
    let mut used: Vec<usize> = got.iter().flatten().copied().collect();
    used.sort_unstable();
    used.dedup();
    assert_eq!(used.len(), 5);
}

#[test]
fn equal_lines_move_nothing() {
    for run in 0..20 {
        let h = heard(17, 2_000, |l, p| 150 + noise(l + 31 * run, p));
        let got = choose(&h, &split(), &addresses(17), MARGIN_US);
        assert_eq!(got, vec![None; 5], "run {run}");
    }
}

#[test]
fn dead_candidates_and_too_few_prints_move_nothing() {
    let dead = heard(
        17,
        4_000,
        |l, p| {
            if l < 5 {
                300 + noise(l, p)
            } else {
                MISSED_US
            }
        },
    );
    assert_eq!(
        choose(&dead, &split(), &addresses(17), MARGIN_US),
        vec![None; 5]
    );
    // a candidate that brought only nine prints of ten is not eligible, however quick
    let patchy = heard(6, 4_000, |l, p| {
        if l < 5 {
            300
        } else if p % 11 == 0 {
            MISSED_US
        } else {
            0
        }
    });
    assert_eq!(
        choose(&patchy, &split(), &addresses(6), MARGIN_US),
        vec![None; 5]
    );
    let few = heard(6, 100, |l, _| if l < 5 { 300 } else { 0 });
    assert_eq!(
        choose(&few, &split(), &addresses(6), MARGIN_US),
        vec![None; 5]
    );
}

#[test]
fn two_places_of_the_same_coins_are_never_given_one_address() {
    // every candidate is quick; all of them but one stand on the address of group 0's standing second line
    let h = heard(11, 4_000, |l, p| {
        if l < 5 {
            400 + noise(l, p)
        } else {
            100 + noise(l, p)
        }
    });
    let places = split();
    let mut at = addresses(11);
    let twin = at[3];
    for a in at.iter_mut().skip(5) {
        *a = twin;
    }
    at[10] = address(99);
    let got = choose(&h, &places, &at, MARGIN_US);
    let after = |i: usize| at[got[i].unwrap_or(i)];
    assert_ne!(after(1), after(3), "group 0");
    assert_ne!(after(2), after(4), "group 1");
    assert_eq!(got[1], Some(10), "the one candidate apart");
}

#[test]
fn a_place_not_asked_of_stays_and_its_line_counts_beside_the_others() {
    let mut places = split();
    for p in &mut places {
        p.wanted = p.slot == 1;
    }
    // `ours` already brings every print first: a better line for group 0 is no gain worth the margin
    let h = heard(6, 4_000, |l, _| {
        if l == 0 {
            0
        } else if l == 5 {
            100
        } else {
            300
        }
    });
    assert_eq!(choose(&h, &places, &addresses(6), MARGIN_US), vec![None; 5]);
    // quick where `ours` is not: it takes the place
    let h = heard(6, 4_000, |l, p| match (l, p % 2) {
        (5, 1) => 0,
        (0, 0) => 0,
        _ => 300,
    });
    let got = choose(&h, &places, &addresses(6), MARGIN_US);
    assert_eq!(got, vec![None, None, None, Some(5), None]);
}

#[test]
fn a_meter_counts_lags_from_the_first_copy_within_its_window() {
    let mut m = Meter::new(2);
    m.print(0, 1, 7, 5_000_000);
    m.print(1, 1, 7, 5_250_000);
    m.print(1, 2, 7, 6_000_000);
    m.print(0, 1, 9, 900);
    let h = m.heard(1_000, 10_000_000);
    assert_eq!(h.coin, [1, 2]);
    assert_eq!(h.lag, [0, 250, MISSED_US, 0]);
    assert_eq!(h.line(1, 0x2).0, 0.25);
    assert_eq!(h.line(0, 0x4).2, 0);
}

#[test]
fn an_address_goes_through_its_code() {
    let a = SocketAddr::from(([54, 168, 47, 137], 443));
    assert_eq!(decode(code(Some(a))), Some(a));
    assert_eq!(decode(code(None)), None);
}
