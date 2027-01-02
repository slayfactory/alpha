use super::*;
use alpha_rows::table::Exit;

fn lot(send: i64, wait: i64, size: f64) -> Lot {
    let exit = Exit {
        t: send + 100,
        net: 0.01,
    };
    Lot {
        stream: Stream::V4,
        grid: 1,
        coin: "X".to_owned(),
        sd: 1,
        send,
        arrive: send + wait,
        fill: send + wait,
        line: false,
        size,
        p_in: 100.0,
        price: 102.0,
        share: 0.5,
        limit: exit,
        market: exit,
        quals: Vec::new(),
        walk: None,
        book: true,
    }
}

/// Two falls of one coin: at 10 000 in a calm second (100 prints), at 90 000 in a crowd (500).
fn moments() -> Moments {
    Moments::parse(concat!(
        "coin\tt\tfall\tread\tn10\n",
        "X\t10000\t1\t1\t100\n",
        "X\t90000\t1\t1\t500\n",
        "X\t90001\t0\t0\t7\n",
    ))
    .unwrap()
}

fn arms() -> Arms {
    let both = |wait: i64| vec![lot(10_000, wait, 100.0), lot(90_000, wait, 900.0)];
    Arms {
        ord4: both(4),
        ord11: both(11),
        ahead4: both(4),
        // a level lot (1 ms) at each fall, and the fallback sends
        ahead11: [both(1), both(11)].concat(),
    }
}

fn of(name: &str) -> Vec<(i64, i64, f64)> {
    forms(&arms(), &moments(), 1)
        .into_iter()
        .find(|(n, _)| *n == name)
        .unwrap()
        .1
        .iter()
        .map(|l| (l.send, l.arrive - l.send, l.size))
        .collect()
}

#[test]
fn the_ordinary_order_waits_by_the_crowd_and_the_forms_join_it_with_the_levels() {
    assert_eq!(of("ord"), [(10_000, 4, 100.0), (90_000, 11, 500.0)]);
    assert_eq!(of("ord15"), [(10_000, 4, 150.0), (90_000, 11, 750.0)]);
    let a = [
        (10_000, 1, 100.0),
        (10_000, 4, 100.0),
        (90_000, 1, 500.0),
        (90_000, 11, 500.0),
    ];
    assert_eq!(of("A"), a);
    assert_eq!(of("s2"), a);
    // B keeps the level only in the crowd
    assert_eq!(of("B"), a[1..]);
    assert_eq!(
        of("f11-A").iter().map(|x| x.1).collect::<Vec<_>>(),
        [1, 11, 1, 11]
    );
}

#[test]
fn an_order_of_equal_fall_is_read_between_its_sizes_and_stops_at_its_largest() {
    let p = |k: f64, fall: f64, usd: f64| Point { k, fall, usd };
    // two sizes with one fall: the smaller order is the one that reaches it
    let curve = [
        p(1.0, 5.0, 100.0),
        p(1.5, 8.0, 160.0),
        p(2.0, 9.0, 170.0),
        p(3.0, 9.0, 190.0),
    ];
    assert!((equal_fall(&curve, 6.5) - 130.0).abs() < 1e-9);
    assert!((equal_fall(&curve, 8.5) - 165.0).abs() < 1e-9);
    assert!((equal_fall(&curve, 12.0) - 190.0).abs() < 1e-9);
    assert!((equal_fall(&curve, 2.5) - 50.0).abs() < 1e-9);
}
