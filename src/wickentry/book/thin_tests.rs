use super::*;

fn depth(bids: f64, asks: f64) -> Depth {
    Depth {
        bids,
        asks,
        short: (false, false),
    }
}

#[test]
fn a_rise_eats_the_asks_and_a_fall_the_bids() {
    // S by hand: $ 10 000 of asks over a $ 10 000 000 day = 4 - 7, $ 1 000 of bids = 3 - 7
    let d = depth(1_000.0, 10_000.0);
    assert!((s_of(-1, d, 1e7).unwrap() + 3.0).abs() < 1e-12);
    assert!((s_of(1, d, 1e7).unwrap() + 4.0).abs() < 1e-12);
    assert_eq!(s_of(-1, depth(1_000.0, 0.0), 1e7), None);
    assert_eq!(s_of(1, d, 0.0), None);
}

#[test]
fn the_book_is_read_before_the_print_of_the_blow() {
    let l = Lot {
        t_blow: 100_000,
        t_order: 104_000,
        t_in: 104_500,
        ..Lot::default()
    };
    assert_eq!(moment(&l, 1_000), 99_000);
}

#[test]
fn an_old_or_empty_answer_is_unknown() {
    let path = std::env::temp_dir().join(format!("thin-books-{}.tsv", std::process::id()));
    let text = "T\tage\tb2\ta2\tb10\ta10\tcoin\n\
                1\t50\t10\t20\t30\t20\tAAA\n\
                2\t2001\t10\t20\t30\t40\tAAA\n\
                3\tNaN\tNaN\tNaN\tNaN\tNaN\tAAA\n";
    std::fs::write(&path, text).unwrap();
    let books = read_books(&path).unwrap();
    std::fs::remove_file(&path).ok();
    assert_eq!(books.len(), 1);
    let d = books[&("AAA".to_string(), 1)];
    assert_eq!((d.bids, d.asks, d.short), (10.0, 20.0, (false, true)));
}

#[test]
fn a_shuffle_stays_within_its_day() {
    let day = [1, 1, 1, 2, 2, 3];
    let s = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let mut rng = Rng(7);
    for _ in 0..20 {
        let new = shuffled(&day, &s, &mut rng);
        let sum = |v: &[f64], d: i64| -> f64 {
            v.iter().zip(&day).filter(|x| *x.1 == d).map(|x| *x.0).sum()
        };
        assert_eq!((sum(&new, 1), sum(&new, 2), sum(&new, 3)), (6.0, 9.0, 6.0));
    }
}
