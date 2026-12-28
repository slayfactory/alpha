use std::collections::HashMap;

use super::{base_of, classes, most_in_a_second, Made, Sent, Stick, Sum, Variant};

fn made(usd: f64, p_in: f64, flying: bool) -> Made {
    Made {
        usd,
        p_in,
        step: 0.01,
        flying,
    }
}

fn stick(sd: i8, t: i64) -> Stick {
    (0, "A".to_string(), sd, t)
}

#[test]
fn a_variant_is_read_and_set_beside_the_2_percent_of_its_range_and_delay() {
    let v: Vec<Variant> = ["8104:4:0.5", "8504:4:2", "8508:8:2", "8504:4:2"]
        .iter()
        .map(|s| Variant::parse(s).unwrap())
        .collect();
    let names = ["a", "a", "a", "b"];
    assert_eq!(base_of(&v, &names, 0).unwrap(), 1);
    assert_eq!(base_of(&v, &names, 2).unwrap(), 2);
    assert_eq!(base_of(&v, &names, 3).unwrap(), 3);
    assert!(Variant::parse("8104:4").is_err());
    assert!(base_of(&v[..1], &names[..1], 0).is_err());
}

#[test]
fn sticks_are_won_lost_and_priced_from_the_side_of_the_lot() {
    let base = HashMap::from([
        (stick(1, 1), made(5.0, 100.0, false)),
        (stick(-1, 2), made(3.0, 100.0, false)),
        (stick(1, 3), made(2.0, 100.0, false)),
    ]);
    let here = HashMap::from([
        // a long bought lower: better
        (stick(1, 1), made(6.0, 99.0, false)),
        // a short sold lower: worse
        (stick(-1, 2), made(1.0, 99.0, true)),
        (stick(1, 4), made(4.0, 100.0, false)),
    ]);
    let sent = HashMap::from([(
        stick(1, 3),
        Sent {
            sends: 2,
            refused: 2,
        },
    )]);
    let got: HashMap<&str, Sum> = classes(&here, &base, &sent).into_iter().collect();
    let sum = |sticks, at_base, here| Sum {
        sticks,
        at_base,
        here,
    };
    assert_eq!(got["lot here only"], sum(1, 0.0, 4.0));
    assert_eq!(got["both, better price here"], sum(1, 5.0, 6.0));
    assert_eq!(got["both, worse price here"], sum(1, 3.0, 1.0));
    assert_eq!(got["lot at 2 % only"], sum(1, 2.0, 0.0));
    assert_eq!(got["both, less $ here"], sum(1, 3.0, 1.0));
    assert_eq!(got["lots here flying at the arrival"], sum(1, 3.0, 1.0));
    assert_eq!(got["sticks refused at least once here"], sum(1, 2.0, 0.0));
    assert!(!got.contains_key("both, same price"));
}

#[test]
fn a_second_holds_the_sends_less_than_1000_ms_apart() {
    assert_eq!(most_in_a_second(&mut [2_000, 0, 999, 1_000]), 2);
    assert_eq!(most_in_a_second(&mut [2_000, 0, 999, 500]), 3);
    assert_eq!(most_in_a_second(&mut []), 0);
}

#[test]
fn a_variant_that_is_not_its_cells_bounce_and_flight_is_an_error() {
    let path = std::env::temp_dir().join(format!("h623-cells-{}.tsv", std::process::id()));
    std::fs::write(
        &path,
        "cell\tgroup\tbase\n8306\twait\tr2:1;bo=-0.05;bb=1;bf=6;ml=6\n",
    )
    .unwrap();
    let check = |s: &str| Variant::parse(s).unwrap().check_cells(&path);
    assert!(check("8306:6:1").is_ok());
    let said = check("8306:6:2").unwrap_err().to_string();
    assert!(said.contains("bb=1 bf=6"), "{said}");
    assert!(check("8306:4:1").is_err());
    assert!(check("8308:6:1").is_err());
    std::fs::remove_file(&path).unwrap();
}
