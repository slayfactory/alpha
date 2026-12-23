use super::{falls, lengths, losses, Lot, Spans};

fn lot(t_blow: i64, usd: f64) -> Lot {
    Lot {
        coin: "A".to_string(),
        sd: 1,
        t_blow,
        own_bps: usd,
        size: 1e4,
        ..Lot::default()
    }
}

#[test]
fn falls_are_the_lots_inside_one_span_two_and_more() {
    let mut spans: Spans = std::collections::HashMap::new();
    spans.insert(
        (0, "A".to_string(), 1),
        vec![(1_000, 5_000), (90_000, 95_000)],
    );
    // three lots in the first span (the edge counts), one in the second, one between the two
    let lots = [
        lot(1_000, -20.0),
        lot(3_000, -10.0),
        lot(5_000, 1.0),
        lot(50_000, -100.0),
        lot(92_000, -100.0),
    ];
    let f = falls(&spans, &lots.iter().collect::<Vec<_>>());
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(lengths(&f)[2], "3");
    let (worst, under) = losses(&f);
    assert!((worst - (-29.0 / super::R_USD)).abs() < 1e-9, "{worst}");
    assert!((under - 0.25).abs() < 1e-9, "{under}");
}
