use super::{carry_of, spans, Span};
use anyhow::Result;

fn ranges(days: &[(&str, &str)]) -> Result<Vec<Span>> {
    let words: Vec<String> = days
        .iter()
        .flat_map(|(from, to)| ["d", from, to, "w", "0", "0", "0"])
        .map(String::from)
        .collect();
    spans(&words)
}

#[test]
fn a_variant_is_carried_from_the_days_before_its_own_not_from_the_variant_beside_it() -> Result<()>
{
    let (early, late) = (("2026-02-01", "2026-07-31"), ("2026-10-01", "2026-12-18"));
    let s = ranges(&[early, early, late, late])?;
    let got = |i, variants| carry_of(&s, i, variants).map(|c| c.to.to_string());
    assert_eq!(got(0, true), None);
    assert_eq!(got(1, true), None);
    assert_eq!(got(3, true).as_deref(), Some("2026-07-31"));
    // without variants the range before is the one carried, whatever its days: the reader refuses an overlap itself
    assert_eq!(got(3, false).as_deref(), Some("2026-12-18"));
    Ok(())
}
